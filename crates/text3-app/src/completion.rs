//! Word completion (#465): the words of open documents and a language's
//! keywords, looked up by the word being typed.
//!
//! A [`WordIndex`] holds a document's distinct words (as double-click
//! selects them, [`text3_core::words`]) with how often each occurs, sorted
//! as typed and in lower case, so a prefix lookup is two binary searches.
//! Indexes are built by an [`Indexer`] thread once typing has paused for
//! [`SETTLE_AFTER`], the idle time syntax highlighting settles after;
//! the UI thread only looks words up ([`candidates`]), never waits for an
//! index and has no list while none is ready. Nothing is indexed until a
//! tab is typed in or Complete Word is used: no thread, no memory before.

use std::collections::{HashMap, HashSet};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Weak};
use std::thread;
use std::time::Duration;

use text3_core::Revision;
use text3_core::words;
use text3_language::{Lang, Language, UserLanguage};

pub use crate::syntax::SETTLE_AFTER;
use crate::workspace::TabId;

/// Distinct words kept from one document (the first ones in it).
pub const MAX_DOC_WORDS: usize = 50_000;
/// Distinct words kept from the other open tabs together.
pub const MAX_OTHER_WORDS: usize = 200_000;
/// Suggestions in one list.
pub const MAX_ITEMS: usize = 50;
/// Word characters typed before the list opens by itself.
pub const AUTO_MIN_CHARS: usize = 3;
/// Longer words (hashes, encoded data) are not suggested.
const MAX_WORD_BYTES: usize = 100;

#[derive(Debug, Clone, Copy)]
struct Word {
    at: u32,
    len: u32,
    count: u32,
    chars: u32,
}

#[derive(Debug, Clone, Copy)]
struct Lower {
    at: u32,
    len: u32,
    word: u32,
}

/// The distinct words of a text with their counts, sorted for prefix
/// lookups as typed and case-insensitively.
#[derive(Debug, Default)]
pub struct WordIndex {
    text: String,
    words: Vec<Word>,
    lower_text: String,
    lower: Vec<Lower>,
    /// Word indices by count (most first), then alphabetically: the
    /// order suggestions come in, for prefixes that match many words.
    by_count: Vec<u32>,
    /// Each word's position in `lower`.
    lower_of: Vec<u32>,
    /// The keywords of a case-insensitive language (#504): offered in the
    /// prefix's case ([`typed_case`]), and left out where the current
    /// document has the same word in any case.
    fold_case: bool,
}

impl WordIndex {
    /// The words of `text`, at most `cap` distinct ones (the first in the
    /// text). Words of one character, starting with a digit or longer
    /// than [`MAX_WORD_BYTES`] are left out.
    pub fn build(text: &str, cap: usize) -> Self {
        let mut counts: HashMap<&str, u32> = HashMap::new();
        words::for_each(text, |w| {
            if !suggestible(w) {
                return;
            }
            if let Some(n) = counts.get_mut(w) {
                *n = n.saturating_add(1);
            } else if counts.len() < cap {
                counts.insert(w, 1);
            }
        });
        Self::from_counts(counts.into_iter())
    }

    /// The words of a rope, line by line (words never span lines),
    /// leaving out the words at the byte ranges `skip` (the ones being
    /// typed at the carets: a half-typed word is never suggested back).
    pub fn build_rope(rope: &ropey::Rope, cap: usize, skip: &[std::ops::Range<usize>]) -> Self {
        let mut counts: HashMap<Box<str>, u32> = HashMap::new();
        let mut add = |w: &str| {
            if !suggestible(w) {
                return;
            }
            if let Some(n) = counts.get_mut(w) {
                *n = n.saturating_add(1);
            } else if counts.len() < cap {
                counts.insert(w.into(), 1);
            }
        };
        let mut at = 0;
        for line in rope.lines() {
            let len = line.len_bytes();
            let owned;
            let text = match line.as_str() {
                Some(t) => t,
                None => {
                    owned = line.to_string();
                    &owned
                }
            };
            let skipped = |w: &str| {
                let from = at + (w.as_ptr() as usize - text.as_ptr() as usize);
                skip.iter()
                    .any(|r| r.start < from + w.len() && from < r.end)
            };
            words::for_each(text, |w| {
                if skip.is_empty() || !skipped(w) {
                    add(w);
                }
            });
            at += len;
        }
        Self::from_counts(counts.iter().map(|(w, &n)| (&**w, n)))
    }

    /// A language's keywords (count 0: they follow the documents' words).
    /// `fold_case` for a language whose words match in any case (#504).
    pub fn keywords<'a>(list: impl IntoIterator<Item = &'a str>, fold_case: bool) -> Self {
        Self {
            fold_case,
            ..Self::from_counts(list.into_iter().filter(|w| suggestible(w)).map(|w| (w, 0)))
        }
    }

    fn from_counts<'a>(counts: impl Iterator<Item = (&'a str, u32)>) -> Self {
        let mut list: Vec<(&str, u32)> = counts.collect();
        list.sort_unstable_by(|a, b| a.0.cmp(b.0));
        list.dedup_by(|a, b| a.0 == b.0);
        let mut text = String::with_capacity(list.iter().map(|w| w.0.len()).sum());
        let mut lower_text = String::with_capacity(text.capacity());
        let mut words = Vec::with_capacity(list.len());
        let mut lower = Vec::with_capacity(list.len());
        for (i, (w, count)) in list.iter().enumerate() {
            words.push(Word {
                at: text.len() as u32,
                len: w.len() as u32,
                count: *count,
                chars: w.chars().count() as u32,
            });
            text.push_str(w);
            let l = w.to_lowercase();
            lower.push(Lower {
                at: lower_text.len() as u32,
                len: l.len() as u32,
                word: i as u32,
            });
            lower_text.push_str(&l);
        }
        let lt = &lower_text;
        lower.sort_by(|a, b| slice(lt, a.at, a.len).cmp(slice(lt, b.at, b.len)));
        let mut lower_of = vec![0; words.len()];
        for (pos, l) in lower.iter().enumerate() {
            lower_of[l.word as usize] = pos as u32;
        }
        let mut by_count: Vec<u32> = (0..words.len() as u32).collect();
        by_count.sort_by(|&a, &b| {
            words[b as usize]
                .count
                .cmp(&words[a as usize].count)
                .then(a.cmp(&b))
        });
        Self {
            text,
            words,
            lower_text,
            lower,
            by_count,
            lower_of,
            fold_case: false,
        }
    }

    /// Distinct words.
    pub fn len(&self) -> usize {
        self.words.len()
    }

    pub fn is_empty(&self) -> bool {
        self.words.is_empty()
    }

    fn word(&self, i: usize) -> &str {
        let w = self.words[i];
        slice(&self.text, w.at, w.len)
    }

    /// Indices of the words starting with `prefix`, as typed.
    fn exact(&self, prefix: &str) -> std::ops::Range<usize> {
        let from = self
            .words
            .partition_point(|w| slice(&self.text, w.at, w.len) < prefix);
        let to = from
            + self.words[from..]
                .partition_point(|w| slice(&self.text, w.at, w.len).starts_with(prefix));
        from..to
    }

    /// Positions in `lower` of the words starting with `prefix` (lower case).
    fn folded(&self, prefix: &str) -> std::ops::Range<usize> {
        let lt = &self.lower_text;
        let from = self
            .lower
            .partition_point(|l| slice(lt, l.at, l.len) < prefix);
        let to = from
            + self.lower[from..].partition_point(|l| slice(lt, l.at, l.len).starts_with(prefix));
        from..to
    }

    /// Whether a word of `src` (at `pos` in its `lower`) is one of this
    /// index's words at `within` (positions in `lower`, the ones holding
    /// the prefix) in any case: a binary search, no allocation.
    fn has_folded(&self, within: std::ops::Range<usize>, src: &WordIndex, pos: usize) -> bool {
        let l = src.lower[pos];
        let key = slice(&src.lower_text, l.at, l.len);
        let lt = &self.lower_text;
        self.lower[within]
            .binary_search_by(|x| slice(lt, x.at, x.len).cmp(key))
            .is_ok()
    }
}

/// The case a case-insensitive language's keyword is offered in (#504).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Case {
    /// As the language spells it.
    Spelled,
    Upper,
    Lower,
}

/// The case of a typed word (ASCII, as the lexers match case): two or
/// more capitals and no lower-case letter (`SEL`, `NOT_N`) is upper case,
/// two or more letters and no capital is lower case; one letter, a
/// single capital (it may start a capitalised word) or mixed case keeps
/// the language's spelling.
fn typed_case(prefix: &str) -> Case {
    let (mut upper, mut lower) = (0, 0);
    for b in prefix.bytes() {
        upper += usize::from(b.is_ascii_uppercase());
        lower += usize::from(b.is_ascii_lowercase());
    }
    match (upper, lower) {
        (2.., 0) => Case::Upper,
        (0, 2..) => Case::Lower,
        _ => Case::Spelled,
    }
}

/// A word's bytes in `case` (ASCII), without allocating.
fn shown(w: &str, case: Case) -> impl Iterator<Item = u8> + Clone + '_ {
    w.bytes().map(move |b| match case {
        Case::Spelled => b,
        Case::Upper => b.to_ascii_uppercase(),
        Case::Lower => b.to_ascii_lowercase(),
    })
}

fn slice(text: &str, at: u32, len: u32) -> &str {
    &text[at as usize..(at + len) as usize]
}

fn suggestible(w: &str) -> bool {
    w.len() <= MAX_WORD_BYTES && !w.starts_with(char::is_numeric) && w.chars().nth(1).is_some()
}

/// Whether a word typed so far (the text between a word's start and the
/// caret) can be completed: not empty, not starting with a digit.
pub fn completes(prefix: &str) -> bool {
    !prefix.is_empty() && !prefix.starts_with(char::is_numeric)
}

/// Up to [`MAX_ITEMS`] words longer than `prefix` that complete it, from
/// `sources` (the current document, the other open tabs, the language's
/// keywords): words starting with `prefix` as typed first, then ignoring
/// case, then (with `fuzzy`) the current document's words holding its
/// characters in order. Within
/// each group by source, then how often the word occurs, then
/// alphabetically; a word is listed once.
///
/// The keywords of a case-insensitive language (SQL, a user language with
/// `case_sensitive = false`) follow the prefix's case (#504, [`typed_case`]);
/// a keyword the current document (the first source) has in any case is
/// left out, so the document's spelling is listed. Other tabs, often in
/// other languages, do not count. Case is mapped only on the words
/// returned.
pub fn candidates<'a>(sources: &[&'a WordIndex], prefix: &str, fuzzy: bool) -> Vec<String> {
    let n = prefix.chars().count() as u32;
    if !completes(prefix) {
        return Vec::new();
    }
    let lower = prefix.to_lowercase();
    let case = typed_case(prefix);
    // Each word with the case it is offered in.
    let mut out: Vec<(&str, Case)> = Vec::new();
    let mut taken: HashSet<&str> = HashSet::new();
    // One group of one source: its words by count, then alphabetically.
    // `range` holds the group's words (word indices, or positions in the
    // case-folded order with `folded`). A large range is not collected:
    // the source's words by count are walked until the list is full.
    let group = |src: &'a WordIndex,
                 range: std::ops::Range<usize>,
                 folded: bool,
                 out: &mut Vec<(&'a str, Case)>,
                 taken: &mut HashSet<&'a str>| {
        let upper = if src.fold_case { case } else { Case::Spelled };
        // The current document's words holding the prefix in any case,
        // which hide a re-cased keyword.
        let doc = sources[0];
        let hiding = if src.fold_case && !std::ptr::eq(doc, src) {
            doc.folded(&lower)
        } else {
            0..0
        };
        let room = MAX_ITEMS - out.len();
        let word_of = |i: usize| {
            if folded {
                src.lower[i].word as usize
            } else {
                i
            }
        };
        let fits = |w: usize, taken: &HashSet<&str>, out: &[(&str, Case)]| {
            src.words[w].chars > n
                && if upper == Case::Spelled {
                    !taken.contains(src.word(w))
                } else {
                    // Re-cased: listed once as shown (another tab's
                    // `select` does not hide `SELECT`). At most 50 items.
                    let word = src.word(w);
                    !out.iter()
                        .any(|&(o, c)| o.len() == word.len() && shown(o, c).eq(shown(word, upper)))
                }
                && (hiding.is_empty()
                    || !doc.has_folded(hiding.clone(), src, src.lower_of[w] as usize))
        };
        if range.len() > 8 * room {
            for &w in &src.by_count {
                if out.len() >= MAX_ITEMS {
                    break;
                }
                let w = w as usize;
                let pos = if folded { src.lower_of[w] as usize } else { w };
                if range.contains(&pos) && fits(w, taken, out) {
                    taken.insert(src.word(w));
                    out.push((src.word(w), upper));
                }
            }
            return;
        }
        let mut bucket: Vec<(u32, &str)> = range
            .map(word_of)
            .filter(|&w| fits(w, taken, out))
            .map(|w| (src.words[w].count, src.word(w)))
            .collect();
        let order = |a: &(u32, &str), b: &(u32, &str)| b.0.cmp(&a.0).then(a.1.cmp(b.1));
        if bucket.len() > room {
            bucket.select_nth_unstable_by(room - 1, order);
            bucket.truncate(room);
        }
        bucket.sort_unstable_by(order);
        for (_, w) in bucket {
            taken.insert(w);
            out.push((w, upper));
        }
    };
    for src in sources {
        if out.len() >= MAX_ITEMS {
            break;
        }
        group(src, src.exact(prefix), false, &mut out, &mut taken);
    }
    for src in sources {
        if out.len() >= MAX_ITEMS {
            break;
        }
        group(src, src.folded(&lower), true, &mut out, &mut taken);
    }
    // Fuzzy (on demand): the current document only, so Complete Word
    // stays quick with many tabs open.
    if fuzzy && let Some(src) = sources.first() {
        let mut bucket: Vec<(u32, &str)> = (0..src.len())
            .filter(|&w| src.words[w].chars > n && !taken.contains(src.word(w)))
            .filter(|&w| crate::fuzzy::matches(prefix, src.word(w)))
            .map(|w| (src.words[w].count, src.word(w)))
            .collect();
        let room = MAX_ITEMS - out.len();
        let order = |a: &(u32, &str), b: &(u32, &str)| b.0.cmp(&a.0).then(a.1.cmp(b.1));
        if bucket.len() > room && room > 0 {
            bucket.select_nth_unstable_by(room - 1, order);
        }
        bucket.truncate(room);
        bucket.sort_unstable_by(order);
        out.extend(bucket.into_iter().map(|(_, w)| (w, Case::Spelled)));
    }
    // ASCII case, as the lexers match case (a keyword stays coloured).
    out.into_iter()
        .map(|(w, case)| match case {
            Case::Spelled => w.to_owned(),
            Case::Upper => w.to_ascii_uppercase(),
            Case::Lower => w.to_ascii_lowercase(),
        })
        .collect()
}

/// A document to index.
#[derive(Debug)]
pub struct Job {
    pub tab: TabId,
    pub revision: Revision,
    pub rope: ropey::Rope,
    /// Its language, for the keywords: a bundled one or a user-defined
    /// one (#494), shared, never copied.
    pub lang: Option<Language>,
    /// Complete Word is waiting for it: do not wait for typing to pause.
    pub now: bool,
    /// Byte ranges of the words at the carets, left out.
    pub skip: Vec<std::ops::Range<usize>>,
}

/// A finished index.
#[derive(Debug)]
pub struct Indexed {
    pub tab: TabId,
    pub revision: Revision,
    pub words: Arc<WordIndex>,
    pub keywords: Arc<WordIndex>,
}

/// The background thread building indexes.
#[derive(Debug)]
pub struct Indexer {
    tx: Sender<Job>,
    rx: Receiver<Indexed>,
}

impl Indexer {
    /// Start the thread. `wake` is called after an index asked for with
    /// [`Job::now`] is ready.
    pub fn start(wake: impl Fn() + Send + 'static) -> Self {
        let (tx, jobs) = channel::<Job>();
        let (out, rx) = channel();
        let spawned = thread::Builder::new()
            .name("text3-words".into())
            .spawn(move || run(jobs, out, wake));
        if let Err(e) = spawned {
            eprintln!("text3: word completion disabled: {e}");
        }
        Self { tx, rx }
    }

    /// Queue a document; a newer one for the same tab replaces it.
    pub fn submit(&self, job: Job) {
        let _ = self.tx.send(job);
    }

    pub fn poll(&self) -> Vec<Indexed> {
        self.rx.try_iter().collect()
    }
}

/// The keyword indexes made so far, built on the indexer thread once per
/// language: bundled ones for good, user-defined ones (#494) while their
/// rules live. A user language read again is a new `Arc`, so its new words
/// get a new index; the old entry goes once nothing holds the old rules.
#[derive(Default)]
struct Keywords {
    builtin: HashMap<Lang, Arc<WordIndex>>,
    /// Held weakly: the cache never keeps a reloaded language's rules.
    /// The `Weak` keeps the allocation, so its address is not reused.
    user: Vec<(Weak<UserLanguage>, Arc<WordIndex>)>,
    none: Arc<WordIndex>,
}

impl Keywords {
    fn of(&mut self, lang: Option<&Language>) -> Arc<WordIndex> {
        // Free the indexes of languages no tab or job holds any more.
        self.user.retain(|(w, _)| w.strong_count() > 0);
        match lang {
            None => self.none.clone(),
            Some(Language::Builtin(l)) => self
                .builtin
                .entry(*l)
                .or_insert_with(|| {
                    Arc::new(WordIndex::keywords(
                        l.keywords().iter().map(String::as_str),
                        l.case_insensitive(),
                    ))
                })
                .clone(),
            Some(Language::User(u)) => {
                if let Some((_, idx)) = self
                    .user
                    .iter()
                    .find(|(w, _)| std::ptr::eq(w.as_ptr(), Arc::as_ptr(u)))
                {
                    return idx.clone();
                }
                let idx = Arc::new(WordIndex::keywords(u.words(), u.case_insensitive()));
                self.user.push((Arc::downgrade(u), idx.clone()));
                idx
            }
        }
    }
}

fn run(jobs: Receiver<Job>, out: Sender<Indexed>, wake: impl Fn()) {
    let mut pending: HashMap<TabId, Job> = HashMap::new();
    let mut keywords = Keywords::default();
    let add = |pending: &mut HashMap<TabId, Job>, mut job: Job| {
        if let Some(old) = pending.remove(&job.tab) {
            job.now |= old.now;
        }
        pending.insert(job.tab, job);
    };
    loop {
        if pending.is_empty() {
            match jobs.recv() {
                Ok(j) => add(&mut pending, j),
                Err(_) => return,
            }
        }
        // Wait until typing pauses (at once for Complete Word).
        loop {
            let wait = if pending.values().any(|j| j.now) {
                Duration::ZERO
            } else {
                SETTLE_AFTER
            };
            match jobs.recv_timeout(wait) {
                Ok(j) => add(&mut pending, j),
                Err(RecvTimeoutError::Timeout) => break,
                Err(RecvTimeoutError::Disconnected) => return,
            }
        }
        let mut woke = false;
        // Complete Word's document first.
        let mut batch: Vec<Job> = pending.drain().map(|(_, j)| j).collect();
        batch.sort_by_key(|j| !j.now);
        for job in batch {
            let words = Arc::new(WordIndex::build_rope(&job.rope, MAX_DOC_WORDS, &job.skip));
            let keywords = keywords.of(job.lang.as_ref());
            let sent = out.send(Indexed {
                tab: job.tab,
                revision: job.revision,
                words,
                keywords,
            });
            if sent.is_err() {
                return;
            }
            if job.now && !woke {
                wake();
                woke = true;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn index(text: &str) -> WordIndex {
        WordIndex::build(text, MAX_DOC_WORDS)
    }

    #[test]
    fn index_counts_distinct_words_and_skips_short_and_numeric() {
        let idx = index("let value = value + 1; x 2nd Value _tmp");
        let all: Vec<(&str, u32)> = (0..idx.len())
            .map(|i| (idx.word(i), idx.words[i].count))
            .collect();
        assert_eq!(
            all,
            [("Value", 1), ("_tmp", 1), ("let", 1), ("value", 2)],
            "byte order, counted; `x`, `1` and `2nd` left out"
        );
        let rope = ropey::Rope::from_str("let value = value + 1; x 2nd Value _tmp");
        let r = WordIndex::build_rope(&rope, MAX_DOC_WORDS, &[]);
        assert_eq!(r.text, idx.text, "rope and text agree");
    }

    #[test]
    fn index_keeps_the_first_words_up_to_the_cap() {
        let idx = WordIndex::build("aa bb cc aa dd", 2);
        assert_eq!(idx.len(), 2);
        assert_eq!(idx.words[0].count, 2, "aa still counted after the cap");
        assert_eq!(idx.word(1), "bb");
    }

    /// The order of #465: exact-case prefix, then any case, then fuzzy
    /// (on demand); in each group by source, count, then alphabetically.
    #[test]
    fn candidates_are_ordered_and_deterministic() {
        let doc = index("config configure configure Config_x CONFIGURED cfg_x conf");
        let other = index("configuration config confide");
        let kw = WordIndex::keywords(["const", "continue"], false);
        let sources = [&doc, &other, &kw];
        assert_eq!(
            candidates(&sources, "conf", false),
            [
                "configure",     // doc, as typed, 2×
                "config",        // doc, as typed, 1×, alphabetical
                "confide",       // other tab, as typed
                "configuration", // other tab
                "CONFIGURED",    // doc, any case (sorted by count, then byte order)
                "Config_x",
            ]
        );
        // `conf` itself (no longer than the prefix) is never offered.
        assert!(!candidates(&sources, "conf", true).contains(&"conf".to_owned()));
        // Fuzzy only on demand, after every prefix match.
        let fuzzy = candidates(&sources, "cfg", true);
        assert_eq!(fuzzy.first().map(String::as_str), Some("cfg_x"));
        assert!(fuzzy.contains(&"config".to_owned()));
        assert!(!candidates(&sources, "cfg", false).contains(&"config".to_owned()));
        // Keywords come last.
        assert_eq!(candidates(&sources, "cont", false), ["continue"]);
        // Nothing for a word starting with a digit or an empty one.
        assert!(candidates(&sources, "1co", true).is_empty());
        assert!(candidates(&sources, "", true).is_empty());
        // The same input, the same list.
        assert_eq!(
            candidates(&sources, "co", true),
            candidates(&sources, "co", true)
        );
    }

    #[test]
    fn candidates_stop_at_fifty_and_list_each_word_once() {
        let text: String = (0..500).map(|i| format!("item{i} ")).collect();
        let doc = index(&text);
        let again = index(&text);
        let got = candidates(&[&doc, &again], "item", true);
        assert_eq!(got.len(), MAX_ITEMS);
        let unique: HashSet<&String> = got.iter().collect();
        assert_eq!(unique.len(), MAX_ITEMS);
        // Same counts: alphabetical (byte order).
        let mut sorted = got.clone();
        sorted.sort();
        assert_eq!(got, sorted);
    }

    #[test]
    fn indexer_builds_after_a_pause_and_at_once_on_demand() {
        let (woke_tx, woke_rx) = channel();
        let indexer = Indexer::start(move || {
            let _ = woke_tx.send(());
        });
        let rope = ropey::Rope::from_str("fn alpha() { alphabet }");
        indexer.submit(Job {
            tab: 1,
            revision: Revision(0),
            rope: rope.clone(),
            lang: Some(Lang::Rust.into()),
            now: true,
            skip: Vec::new(),
        });
        woke_rx
            .recv_timeout(Duration::from_secs(10))
            .expect("woken for Complete Word");
        let got = indexer.poll();
        assert_eq!(got.len(), 1);
        let words: &WordIndex = &got[0].words;
        assert_eq!(candidates(&[words], "alp", false), ["alpha", "alphabet"]);
        assert!(candidates(&[&got[0].keywords], "mat", false).contains(&"match".to_owned()));
        // Typing: built once typing has paused, without waking.
        indexer.submit(Job {
            tab: 2,
            revision: Revision(0),
            rope,
            lang: None,
            now: false,
            skip: Vec::new(),
        });
        let t0 = std::time::Instant::now();
        let got = loop {
            let got = indexer.poll();
            if !got.is_empty() || t0.elapsed() > Duration::from_secs(10) {
                break got;
            }
            thread::sleep(Duration::from_millis(10));
        };
        assert!(t0.elapsed() >= SETTLE_AFTER - Duration::from_millis(20));
        assert_eq!(got.len(), 1);
        assert!(got[0].keywords.is_empty());
        assert!(woke_rx.try_recv().is_err(), "no repaint for typing");
    }

    /// A user-defined language's words are its keywords (#494), built
    /// once per loaded language; a language read again gets its new words
    /// and the cache never keeps the old rules alive. Bundled languages
    /// keep theirs.
    #[test]
    fn user_language_keywords_are_offered_and_follow_a_reload() {
        let user = |text: &str| Arc::new(text3_language::user::parse(text).unwrap());
        let mut kw = Keywords::default();
        let pascal = user(
            "name = Pascal\ncase_sensitive = false\nkeywords = Begin procedure\ntypes = integer\nconstants = nil\nfunctions = writeln\n",
        );
        let lang = Language::User(pascal.clone());
        let idx = kw.of(Some(&lang));
        assert_eq!(candidates(&[&idx], "pro", false), ["procedure"]);
        assert_eq!(candidates(&[&idx], "Beg", false), ["Begin"], "as spelled");
        for (prefix, word) in [("int", "integer"), ("ni", "nil"), ("wri", "writeln")] {
            assert_eq!(candidates(&[&idx], prefix, false), [word]);
        }
        assert!(
            Arc::ptr_eq(&idx, &kw.of(Some(&lang))),
            "built once per language, not per job"
        );
        // Read again with other words: a new `Arc`, a new index.
        let reloaded = user("name = Pascal\nkeywords = program\n");
        let new = kw.of(Some(&Language::User(reloaded.clone())));
        assert_eq!(candidates(&[&new], "pro", false), ["program"]);
        let old = Arc::downgrade(&pascal);
        drop((lang, pascal));
        assert!(old.upgrade().is_none(), "the cache keeps no old rules");
        kw.of(None);
        assert_eq!(kw.user.len(), 1, "the old entry goes on any lookup");
        // Bundled and no language: as before.
        let rust = kw.of(Some(&Lang::Rust.into()));
        assert!(candidates(&[&rust], "mat", false).contains(&"match".to_owned()));
        assert!(kw.of(None).is_empty());
    }

    /// Keywords of a case-insensitive language follow the typed case and
    /// never repeat a word of the current document in another case; other
    /// tabs do not count (#504).
    #[test]
    fn case_insensitive_keywords_follow_the_typed_case() {
        let sql = kw_of(Lang::Sql);
        // Upper-case SQL: capitals; the document's own spelling wins.
        let doc = index("SELECT name FROM users WHERE id = 1");
        let src = [&doc, &sql];
        assert_eq!(candidates(&src, "PRO", false), ["PROCEDURE"]);
        assert_eq!(candidates(&src, "SEL", false), ["SELECT"]);
        assert_eq!(candidates(&src, "sel", false), ["SELECT"], "no `select`");
        assert_eq!(candidates(&src, "WHE", false), ["WHERE", "WHEN"]);
        // Lower case gives lower case; one letter, a single capital or
        // mixed case the language's spelling (SQL's is lower case).
        for p in ["pro", "Pro", "pRO", "P", "p"] {
            assert!(
                candidates(&[&sql], p, false).contains(&"procedure".to_owned()),
                "{p}"
            );
        }
        // Lower-case code: the keyword is the document's word.
        let lower = index("select name from users where id = 1");
        assert_eq!(candidates(&[&lower, &sql], "SEL", false), ["select"]);
        assert_eq!(candidates(&[&lower, &sql], "sel", false), ["select"]);
        // Another tab (a Python file) never blocks the keyword's case.
        let python = index("rows = db.select(query)\nProcedure = 1");
        assert_eq!(candidates(&[&doc, &python, &sql], "UPD", false), ["UPDATE"]);
        let empty = index("");
        assert_eq!(
            candidates(&[&empty, &python, &sql], "SEL", false),
            ["select", "SELECT"],
            "the tab's word as typed elsewhere, then the keyword in capitals"
        );
        // Fuzzy words never change case.
        let got = candidates(&[&python, &sql], "PROC", true);
        assert_eq!(got, ["Procedure"]);

        // A user language keeps the file's capitalisation.
        let pascal = Arc::new(
            text3_language::user::parse(
                "name = Pascal\ncase_sensitive = false\nkeywords = BEGIN END Procedure\n",
            )
            .unwrap(),
        );
        let kw = Keywords::default().of(Some(&Language::User(pascal)));
        for (prefix, word) in [
            ("beg", "begin"),
            ("BEG", "BEGIN"),
            ("Beg", "BEGIN"),
            ("bEG", "BEGIN"),
            ("b", "BEGIN"),
            ("pro", "procedure"),
            ("PRO", "PROCEDURE"),
            ("Pro", "Procedure"),
            ("P", "Procedure"),
        ] {
            assert_eq!(candidates(&[&kw], prefix, false), [word], "{prefix}");
        }
        let doc = index("begin x := 1 end");
        assert_eq!(candidates(&[&doc, &kw], "BEG", false), ["begin"]);
        assert_eq!(candidates(&[&doc, &kw], "EN", false), ["end"], "no `END`");

        // Case-sensitive languages: as before, never re-cased or merged.
        let rust = kw_of(Lang::Rust);
        let doc = index("Match MATCHES");
        assert_eq!(
            candidates(&[&doc, &rust], "MA", false),
            ["MATCHES", "Match", "match"]
        );
    }

    #[test]
    fn typed_case_is_ascii() {
        assert_eq!(typed_case("SEL"), Case::Upper);
        assert_eq!(typed_case("NOT_N"), Case::Upper);
        assert_eq!(typed_case("sel"), Case::Lower);
        assert_eq!(typed_case("s_1"), Case::Spelled, "one letter");
        for p in ["S", "Sel", "sEL", "ÄÖ", "äö"] {
            assert_eq!(typed_case(p), Case::Spelled, "{p}");
        }
    }

    fn kw_of(lang: Lang) -> WordIndex {
        let list = lang.keywords();
        WordIndex::keywords(list.iter().map(String::as_str), lang.case_insensitive())
    }

    /// Lookup time per keystroke (#465 G2: at most 0.1 ms p95 in a
    /// 50 k-word index). Run with `--release --ignored --nocapture`.
    #[test]
    #[ignore = "measurement; run with --release --ignored --nocapture"]
    fn lookup_times() {
        // 50 000 distinct identifiers with shared prefixes, like code.
        let parts = [
            "get", "set", "config", "value", "handle", "request", "buffer", "token", "parse",
            "render",
        ];
        let mut text = String::new();
        let mut n = 0usize;
        'outer: for a in parts {
            for b in parts {
                for i in 0..600 {
                    text.push_str(&format!("{a}_{b}{i} "));
                    n += 1;
                    if n == MAX_DOC_WORDS {
                        break 'outer;
                    }
                }
            }
        }
        let t = std::time::Instant::now();
        let doc = index(&text);
        println!("built {} words in {:?}", doc.len(), t.elapsed());
        let kw = WordIndex::keywords(Lang::Rust.keywords().iter().map(String::as_str), false);
        let sources = [&doc, &kw];
        let prefixes = [
            "get", "get_", "get_c", "con", "conf", "val", "han", "req", "buf", "tok", "par", "ren",
            "Get", "xyz", "set_v",
        ];
        let mut times = Vec::new();
        for _ in 0..100 {
            for p in prefixes {
                let t = std::time::Instant::now();
                std::hint::black_box(candidates(&sources, p, false));
                times.push(t.elapsed().as_secs_f64() * 1e3);
            }
        }
        times.sort_by(f64::total_cmp);
        let at = |q: f64| times[((times.len() - 1) as f64 * q).round() as usize];
        println!(
            "auto lookup: p50 {:.4} ms  p95 {:.4} ms  max {:.4} ms",
            at(0.5),
            at(0.95),
            times[times.len() - 1]
        );
        let t = std::time::Instant::now();
        std::hint::black_box(candidates(&sources, "cfg", true));
        println!("on-demand lookup with fuzzy: {:?}", t.elapsed());
        // Five tabs of 50 000 words each (the 50 k + 200 k budgets), the
        // shortest prefixes matching thousands of words in every tab.
        let tabs: Vec<WordIndex> = (0..5)
            .map(|k| {
                let text: String = text.split(' ').map(|w| format!("{w}{k} ")).collect();
                index(&text)
            })
            .collect();
        let mut many: Vec<&WordIndex> = tabs.iter().collect();
        many.push(&kw);
        let mut times = Vec::new();
        for _ in 0..20 {
            for p in prefixes {
                let t = std::time::Instant::now();
                std::hint::black_box(candidates(&many, p, false));
                times.push(t.elapsed().as_secs_f64() * 1e3);
            }
        }
        times.sort_by(f64::total_cmp);
        let at2 = |q: f64| times[((times.len() - 1) as f64 * q).round() as usize];
        println!(
            "250 k words in 5 tabs: p50 {:.4} ms  p95 {:.4} ms  max {:.4} ms",
            at2(0.5),
            at2(0.95),
            times[times.len() - 1]
        );
        let t = std::time::Instant::now();
        std::hint::black_box(candidates(&many, "cfg", true));
        println!("on demand with fuzzy, 250 k words: {:?}", t.elapsed());
        // The prefixes type-4mb-rs types (its 4 MB file: ~30 k words).
        let mut code = String::new();
        for n in 0..17_000 {
            code.push_str(&format!(
                "/// Handles request {n}.\npub fn handle_request_{n}(config: &Config, value_{}: u32) -> Result<(), Error> {{\n    let timeout_{} = config.timeout_ms * {};\n    request_handler.process(value_{}, timeout_{})?;\n    Ok(())\n}}\n\n",
                n % 5000, n % 3000, n % 977, n % 5000, n % 3000
            ));
        }
        let doc = index(&code);
        let sources = [&doc, &kw];
        let mut times = Vec::new();
        for _ in 0..100 {
            for p in [
                "req", "requ", "reque", "pro", "proc", "val", "valu", "value", "value_", "value_4",
                "tim", "time", "timeo", "timeout_", "con", "conf",
            ] {
                let t = std::time::Instant::now();
                std::hint::black_box(candidates(&sources, p, false));
                times.push(t.elapsed().as_secs_f64() * 1e3);
            }
        }
        times.sort_by(f64::total_cmp);
        let at = |q: f64| times[((times.len() - 1) as f64 * q).round() as usize];
        println!(
            "type-4mb-rs prefixes ({} words): p50 {:.4} ms  p95 {:.4} ms",
            doc.len(),
            at(0.5),
            at(0.95)
        );
        // A case-insensitive language with 4 000 keywords (#504) and 30
        // other tabs of 20 000 words each, against the same keywords
        // without case folding (the lookup before #504).
        let kw_words: Vec<String> = parts
            .iter()
            .flat_map(|a| (0..400).map(move |i| format!("{a}{i}")))
            .collect();
        let doc = index(&kw_words[..2000].join(" ").to_uppercase());
        let tabs: Vec<WordIndex> = (0..30)
            .map(|k| {
                let text: String = (0..20_000).map(|i| format!("w{k}_{i} get{i} ")).collect();
                WordIndex::build(&text, MAX_DOC_WORDS)
            })
            .collect();
        for fold in [false, true] {
            let kw = WordIndex::keywords(kw_words.iter().map(String::as_str), fold);
            let mut many: Vec<&WordIndex> = vec![&doc];
            many.extend(tabs.iter());
            many.push(&kw);
            let mut times = Vec::new();
            for _ in 0..20 {
                for p in [
                    "get", "GET", "Get", "get1", "GET12", "par", "PARSE3", "ren", "REN", "tok",
                    "TOK", "Tok", "val", "VAL", "han", "HAN",
                ] {
                    let t = std::time::Instant::now();
                    std::hint::black_box(candidates(&many, p, false));
                    times.push(t.elapsed().as_secs_f64() * 1e3);
                }
            }
            times.sort_by(f64::total_cmp);
            let at = |q: f64| times[((times.len() - 1) as f64 * q).round() as usize];
            println!(
                "4 000 keywords, fold_case {fold}, 31 tabs ({} k words): p50 {:.4} ms  p95 {:.4} ms  max {:.4} ms",
                many.iter().map(|i| i.len()).sum::<usize>() / 1000,
                at(0.5),
                at(0.95),
                times[times.len() - 1]
            );
        }
    }
}
