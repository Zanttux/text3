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
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::Duration;

use text3_core::Revision;
use text3_core::words;
use text3_language::Lang;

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
    /// The words the last fuzzy lookup in this index matched (Complete
    /// Word, #478): None until one is made.
    fuzzy: Mutex<Option<FuzzyPool>>,
}

/// The words of an index holding a prefix's characters in order (and
/// longer than it). A longer prefix, or a shorter one back to this one
/// (Backspace in an open Complete Word list), is looked up in these
/// instead of in every word again: every word holding the longer
/// prefix's characters in order holds this one's.
#[derive(Debug)]
struct FuzzyPool {
    prefix: String,
    words: Vec<u32>,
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
    pub fn keywords(list: &[String]) -> Self {
        Self::from_counts(
            list.iter()
                .map(String::as_str)
                .filter(|w| suggestible(w))
                .map(|w| (w, 0)),
        )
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
            fuzzy: Mutex::default(),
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

    /// The words holding `prefix`'s characters in order, longer than it.
    fn fuzzy_scan(&self, prefix: &str) -> FuzzyPool {
        let n = prefix.chars().count() as u32;
        let words = (0..self.len())
            .filter(|&w| self.words[w].chars > n && crate::fuzzy::matches(prefix, self.word(w)))
            .map(|w| w as u32)
            .collect();
        FuzzyPool {
            prefix: prefix.to_owned(),
            words,
        }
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
/// alphabetically; a word is listed once. A fuzzy lookup scans every word
/// of the current document once and keeps the matches in its index: the
/// same prefix typed on or deleted back to it (#478) filters those.
pub fn candidates<'a>(sources: &[&'a WordIndex], prefix: &str, fuzzy: bool) -> Vec<String> {
    let n = prefix.chars().count() as u32;
    if !completes(prefix) {
        return Vec::new();
    }
    let lower = prefix.to_lowercase();
    let mut out: Vec<&str> = Vec::new();
    let mut taken: HashSet<&str> = HashSet::new();
    // One group of one source: its words by count, then alphabetically.
    // `range` holds the group's words (word indices, or positions in the
    // case-folded order with `folded`). A large range is not collected:
    // the source's words by count are walked until the list is full.
    let group = |src: &'a WordIndex,
                 range: std::ops::Range<usize>,
                 folded: bool,
                 out: &mut Vec<&'a str>,
                 taken: &mut HashSet<&'a str>| {
        let room = MAX_ITEMS - out.len();
        let word_of = |i: usize| {
            if folded {
                src.lower[i].word as usize
            } else {
                i
            }
        };
        let fits = |w: usize, taken: &HashSet<&str>| {
            src.words[w].chars > n && !taken.contains(src.word(w))
        };
        if range.len() > 8 * room {
            for &w in &src.by_count {
                if out.len() >= MAX_ITEMS {
                    break;
                }
                let w = w as usize;
                let pos = if folded { src.lower_of[w] as usize } else { w };
                if range.contains(&pos) && fits(w, taken) {
                    taken.insert(src.word(w));
                    out.push(src.word(w));
                }
            }
            return;
        }
        let mut bucket: Vec<(u32, &str)> = range
            .map(word_of)
            .filter(|&w| fits(w, taken))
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
            out.push(w);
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
        let mut kept = src.fuzzy.lock().unwrap_or_else(PoisonError::into_inner);
        let pool = match kept.take() {
            Some(pool) if prefix.starts_with(&pool.prefix) => pool,
            _ => src.fuzzy_scan(prefix),
        };
        let mut bucket: Vec<(u32, &str)> = pool
            .words
            .iter()
            .map(|&w| w as usize)
            .filter(|&w| src.words[w].chars > n && !taken.contains(src.word(w)))
            .filter(|&w| crate::fuzzy::matches(prefix, src.word(w)))
            .map(|w| (src.words[w].count, src.word(w)))
            .collect();
        *kept = Some(pool);
        drop(kept);
        let room = MAX_ITEMS - out.len();
        let order = |a: &(u32, &str), b: &(u32, &str)| b.0.cmp(&a.0).then(a.1.cmp(b.1));
        if bucket.len() > room && room > 0 {
            bucket.select_nth_unstable_by(room - 1, order);
        }
        bucket.truncate(room);
        bucket.sort_unstable_by(order);
        out.extend(bucket.into_iter().map(|(_, w)| w));
    }
    out.into_iter().map(str::to_owned).collect()
}

/// A document to index.
#[derive(Debug)]
pub struct Job {
    pub tab: TabId,
    pub revision: Revision,
    pub rope: ropey::Rope,
    /// Its language, for the keywords.
    pub lang: Option<Lang>,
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
    pub lang: Option<Lang>,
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

fn run(jobs: Receiver<Job>, out: Sender<Indexed>, wake: impl Fn()) {
    let mut pending: HashMap<TabId, Job> = HashMap::new();
    let mut keywords: HashMap<Lang, Arc<WordIndex>> = HashMap::new();
    let none = Arc::new(WordIndex::default());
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
            let keywords = match job.lang {
                Some(lang) => keywords
                    .entry(lang)
                    .or_insert_with(|| Arc::new(WordIndex::keywords(&lang.keywords())))
                    .clone(),
                None => none.clone(),
            };
            let sent = out.send(Indexed {
                tab: job.tab,
                revision: job.revision,
                words,
                lang: job.lang,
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
        let kw = WordIndex::keywords(&["const".into(), "continue".into()]);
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

    fn pool_of(idx: &WordIndex) -> Option<(String, usize)> {
        let kept = idx.fuzzy.lock().unwrap();
        kept.as_ref().map(|p| (p.prefix.clone(), p.words.len()))
    }

    /// #478: Backspace in a Complete Word list looks its word up in the
    /// fuzzy matches kept when the list opened instead of scanning every
    /// word again, and lists the same words as a fresh scan.
    #[test]
    fn fuzzy_lookups_reuse_the_last_scan_and_match_a_fresh_one() {
        let text = "config configure confide const console cfg_x context conflict \
                    cascade c_fg Config_Big CFG_UPPER";
        let doc = index(text);
        let kw = WordIndex::keywords(&["const".into(), "continue".into()]);
        assert_eq!(pool_of(&doc), None, "nothing kept before a fuzzy lookup");
        candidates(&[&doc, &kw], "co", false);
        assert_eq!(pool_of(&doc), None, "prefix lookups keep nothing");
        // Opened at "cf", typed on and deleted back, in any order.
        for p in ["cf", "cfg", "cfgu", "cfg", "cfx", "cf", "cfi"] {
            let fresh = index(text);
            assert_eq!(
                candidates(&[&doc, &kw], p, true),
                candidates(&[&fresh, &kw], p, true),
                "{p}"
            );
            assert_eq!(pool_of(&doc).map(|p| p.0), Some("cf".to_owned()), "{p}");
        }
        // Shorter than the kept prefix, or not extending it as typed:
        // scanned once for the new prefix, which is kept instead.
        for (p, kept) in [("c", "c"), ("cfg", "c"), ("Cfg", "Cfg"), ("x", "x")] {
            let fresh = index(text);
            assert_eq!(
                candidates(&[&doc, &kw], p, true),
                candidates(&[&fresh, &kw], p, true),
                "{p}"
            );
            assert_eq!(pool_of(&doc).map(|p| p.0), Some(kept.to_owned()), "{p}");
        }
        // Only the current document's words are kept.
        candidates(&[&doc, &kw], "co", true);
        assert_eq!(pool_of(&kw), None);
        let all = (0..doc.len()).filter(|&w| doc.word(w).len() > 2).count();
        assert!(pool_of(&doc).is_some_and(|(_, n)| n < all));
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
            lang: Some(Lang::Rust),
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
        let kw = WordIndex::keywords(&Lang::Rust.keywords());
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
        // #478: Complete Word at "cf", then typing on and Backspace back.
        let fresh = index(&text);
        let sources = [&fresh, &kw];
        let t = std::time::Instant::now();
        std::hint::black_box(candidates(&sources, "cf", true));
        println!("Complete Word at cf (scan): {:?}", t.elapsed());
        let mut times = Vec::new();
        for _ in 0..20 {
            for p in ["cfg", "cfgv", "cfgva", "cfgv", "cfg", "cf"] {
                let t = std::time::Instant::now();
                std::hint::black_box(candidates(&sources, p, true));
                times.push(t.elapsed().as_secs_f64() * 1e3);
            }
        }
        times.sort_by(f64::total_cmp);
        let at = |q: f64| times[((times.len() - 1) as f64 * q).round() as usize];
        println!(
            "on demand, typed on and Backspace back to cf: p50 {:.4} ms  p95 {:.4} ms",
            at(0.5),
            at(0.95)
        );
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
    }
}
