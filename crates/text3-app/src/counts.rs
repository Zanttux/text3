//! The status bar's character and word count, computed off the UI thread.
//!
//! Each frame the shell asks [`Counter::view`] for the active tab's counts.
//! Results are cached by document revision (and, for the selection, by the
//! selected ranges); anything missing is queued for a worker thread, and
//! the last result is shown until the new one arrives, so typing never
//! waits for a count. The worker has one slot for the document and one for
//! the selection: a newer request replaces a queued one and cancels a
//! running one of the same kind (checked between lines).
//!
//! Text over [`LAZY_BYTES`] is counted only on demand: the status bar shows
//! "—" until the counts summary is opened for that tab, after which the tab
//! keeps its counts up to date like a small one.
//!
//! The worker calls a wake function (the window's repaint) after each
//! result, so the status bar shows it on the next frame without polling
//! while counting runs (#512).
//!
//! See [`text3_core::stats`] for what counts as a character, word or line.

use std::collections::HashMap;
use std::ops::Range;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Condvar, Mutex};
use std::thread;

use text3_core::Revision;
use text3_core::stats::{self, Counts};
use text3_io::{EncodedLen, TextEncoding};

use crate::workspace::TabId;

/// An edit: the char range it replaced and the number of chars it put
/// there (`Document::edits_since`).
pub type Edit = (Range<usize>, usize);

/// Text larger than this is counted only on demand (UTF-8 bytes for the
/// document, chars for the selection).
pub const LAZY_BYTES: usize = 8 * 1024 * 1024;

/// Counts of one text plus its size in the file's encoding (`None` when a
/// character cannot be encoded in it).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stats {
    pub counts: Counts,
    pub bytes: Option<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Doc,
    Sel,
}

/// What a result is valid for.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Key {
    tab: TabId,
    revision: Revision,
    encoding: TextEncoding,
    /// Selected char ranges (empty for the document).
    ranges: Vec<Range<usize>>,
}

#[derive(Debug)]
struct Job {
    key: Key,
    generation: u64,
    rope: ropey::Rope,
}

#[derive(Debug, Default)]
struct Slots {
    doc: Option<Job>,
    sel: Option<Job>,
    closed: bool,
}

#[derive(Debug, Default)]
struct Shared {
    slots: Mutex<Slots>,
    wake: Condvar,
    doc_gen: AtomicU64,
    sel_gen: AtomicU64,
}

impl Shared {
    fn generation(&self, kind: Kind) -> &AtomicU64 {
        match kind {
            Kind::Doc => &self.doc_gen,
            Kind::Sel => &self.sel_gen,
        }
    }
}

#[derive(Debug)]
struct Done {
    kind: Kind,
    key: Key,
    stats: Stats,
    /// The text counted: the next revision's counts are updated from it.
    rope: ropey::Rope,
}

/// What the status bar shows for the active tab.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct View {
    /// The document's counts (possibly of an earlier revision while the
    /// current one is counted); `None` when not counted yet.
    pub doc: Option<Stats>,
    /// The selection's counts when there is a non-empty selection.
    pub sel: Option<Stats>,
    /// Whether any text is selected.
    pub selected: bool,
    /// Counting is in progress (results are stale or missing).
    pub pending: bool,
    /// The text is over [`LAZY_BYTES`] and waits for the summary to open.
    pub deferred: bool,
}

#[derive(Debug, Default)]
struct TabState {
    doc: Option<(Key, Stats)>,
    /// The text `doc` counts (a clone, which shares the editor's
    /// unchanged chunks): the lines an edit changed are counted again in
    /// it and in the edited text (#749).
    doc_rope: Option<ropey::Rope>,
    sel: Option<(Key, Stats)>,
    /// A large document whose counts the user asked for.
    on_demand: bool,
}

/// The count cache and its worker thread.
#[derive(Debug)]
pub struct Counter {
    shared: Arc<Shared>,
    rx: Receiver<Done>,
    tabs: HashMap<TabId, TabState>,
    /// Latest key submitted per kind (only the latest can finish).
    in_flight: [Option<Key>; 2],
}

impl Drop for Counter {
    fn drop(&mut self) {
        if let Ok(mut s) = self.shared.slots.lock() {
            s.closed = true;
        }
        // Stop a running count too.
        self.shared.doc_gen.fetch_add(1, Ordering::Relaxed);
        self.shared.sel_gen.fetch_add(1, Ordering::Relaxed);
        self.shared.wake.notify_all();
    }
}

fn slot(kind: Kind) -> usize {
    match kind {
        Kind::Doc => 0,
        Kind::Sel => 1,
    }
}

impl Counter {
    /// Start the worker thread. It calls `wake` after each result it
    /// sends: the window's repaint, so that a frame takes the result.
    pub fn start(wake: impl Fn() + Send + 'static) -> Self {
        let shared = Arc::new(Shared::default());
        let (tx, rx) = channel();
        let worker = shared.clone();
        let spawned = thread::Builder::new()
            .name("text3-counts".into())
            .spawn(move || run(&worker, &tx, &wake));
        if let Err(e) = spawned {
            eprintln!("text3: character count disabled: {e}");
        }
        Self {
            shared,
            rx,
            tabs: HashMap::new(),
            in_flight: [None, None],
        }
    }

    /// Take finished counts into the cache.
    pub fn poll(&mut self) {
        while let Ok(d) = self.rx.try_recv() {
            self.take(d);
        }
    }

    fn take(&mut self, d: Done) {
        let i = slot(d.kind);
        let latest = self.in_flight[i].as_ref() == Some(&d.key);
        if latest {
            self.in_flight[i] = None;
        }
        let t = self.tabs.entry(d.key.tab).or_default();
        match d.kind {
            Kind::Doc => {
                // Counts of an earlier revision than the ones already
                // worked out in a frame (#749) are no use.
                let newer = t
                    .doc
                    .as_ref()
                    .is_some_and(|(k, _)| k.revision > d.key.revision);
                if latest || !newer {
                    t.doc = Some((d.key, d.stats));
                    t.doc_rope = Some(d.rope);
                }
            }
            Kind::Sel => t.sel = Some((d.key, d.stats)),
        }
    }

    /// The counts to show for `tab`, queueing whatever is out of date.
    /// `edits(since, max)` gives the edits made since a revision (as
    /// `Document::edits_since`), or `None` when they are not known or put
    /// in more than `max` bytes of text, for counting a small edit at once;
    /// `ranges` are the selections' char ranges; `demand` is true while
    /// the counts summary is open (counts large text too).
    #[allow(clippy::too_many_arguments)]
    pub fn view(
        &mut self,
        tab: TabId,
        rope: &ropey::Rope,
        revision: Revision,
        edits: &dyn Fn(Revision, usize) -> Option<Vec<Edit>>,
        encoding: TextEncoding,
        ranges: impl IntoIterator<Item = Range<usize>>,
        demand: bool,
    ) -> View {
        self.poll();
        let ranges: Vec<Range<usize>> = ranges.into_iter().filter(|r| !r.is_empty()).collect();
        let selected = !ranges.is_empty();
        let large = rope.len_bytes() > LAZY_BYTES;
        let sel_large = ranges.iter().map(|r| r.len()).sum::<usize>() > LAZY_BYTES;
        let state = self.tabs.entry(tab).or_default();
        if demand && (large || sel_large) {
            state.on_demand = true;
        }
        let allowed = |big: bool| !big || state.on_demand;
        let doc_key = Key {
            tab,
            revision,
            encoding,
            ranges: Vec::new(),
        };
        let mut want: Vec<(Kind, Key)> = Vec::new();
        let doc_fresh = state.doc.as_ref().is_some_and(|(k, _)| *k == doc_key);
        let doc_ok = allowed(large);
        if !doc_ok {
            // Not counted until asked for: no older text to keep.
            state.doc_rope = None;
        }
        if !doc_fresh && doc_ok {
            // An edit: counted at once from the last counts, when it
            // changed few lines (#749); otherwise in the background.
            let mut known = true;
            let quick =
                state
                    .doc
                    .as_ref()
                    .zip(state.doc_rope.as_ref())
                    .and_then(|(last, before)| {
                        let edits = edits(last.0.revision, INLINE_BYTES);
                        known = edits.is_some();
                        updated(last, before, &edits?, &doc_key, rope)
                    });
            if !known {
                // The edits since are no longer known (another text in
                // this tab, or too much since): the old text is no use.
                state.doc_rope = None;
            }
            if let Some(stats) = quick {
                state.doc = Some((doc_key, stats));
                state.doc_rope = Some(rope.clone());
                // A count of an older text of this tab, still running or
                // queued, is no use any more.
                if self.in_flight[0].as_ref().is_some_and(|k| k.tab == tab) {
                    self.in_flight[0] = None;
                    self.shared.doc_gen.fetch_add(1, Ordering::Relaxed);
                    if let Ok(mut s) = self.shared.slots.lock() {
                        s.doc = None;
                    }
                }
            } else {
                want.push((Kind::Doc, doc_key));
            }
        }
        let sel_ok = allowed(sel_large);
        if selected {
            let sel_key = Key {
                tab,
                revision,
                encoding,
                ranges: ranges.clone(),
            };
            let sel_fresh = state.sel.as_ref().is_some_and(|(k, _)| *k == sel_key);
            if !sel_fresh && sel_ok {
                want.push((Kind::Sel, sel_key));
            }
        }
        // Results for this tab, or none: another tab's numbers never show.
        let doc = state.doc.as_ref().filter(|_| doc_ok).map(|(_, s)| *s);
        let sel = state
            .sel
            .as_ref()
            .filter(|_| selected && sel_ok)
            .map(|(_, s)| *s);
        let view = View {
            doc,
            sel,
            selected,
            pending: !want.is_empty(),
            deferred: !doc_ok || (selected && !sel_ok),
        };
        for (kind, key) in want {
            self.submit(kind, key, rope);
        }
        view
    }

    fn submit(&mut self, kind: Kind, key: Key, rope: &ropey::Rope) {
        let i = slot(kind);
        if self.in_flight[i].as_ref() == Some(&key) {
            return;
        }
        self.in_flight[i] = Some(key.clone());
        // Cancel a running count of the same kind.
        let generation = self.shared.generation(kind).fetch_add(1, Ordering::Relaxed) + 1;
        let job = Job {
            key,
            generation,
            rope: rope.clone(),
        };
        if let Ok(mut s) = self.shared.slots.lock() {
            match kind {
                Kind::Doc => s.doc = Some(job),
                Kind::Sel => s.sel = Some(job),
            }
        }
        self.shared.wake.notify_one();
    }

    /// Drop a closed tab's counts.
    pub fn forget(&mut self, tab: TabId) {
        self.tabs.remove(&tab);
    }

    /// Wait for queued counts to finish (tests). The deadline only turns
    /// a hung counter into a failure: counting 8 MiB takes about a second
    /// in a debug build, but 20 s ran out twice on a macOS runner under
    /// the whole workspace's tests (as #701), so it is 120 s, and running
    /// out says so instead of leaving the caller's checks to fail.
    #[cfg(test)]
    fn settle(&mut self) {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(120);
        while self.in_flight.iter().any(Option::is_some) {
            assert!(
                std::time::Instant::now() < deadline,
                "counts still running after 120 s"
            );
            if let Ok(d) = self.rx.recv_timeout(std::time::Duration::from_millis(50)) {
                self.take(d);
            }
        }
    }
}

fn run(shared: &Shared, out: &Sender<Done>, wake: &dyn Fn()) {
    loop {
        let (kind, job) = {
            let Ok(mut s) = shared.slots.lock() else {
                return;
            };
            loop {
                if s.closed {
                    return;
                }
                // The selection first: it is usually small and changes most.
                if let Some(j) = s.sel.take() {
                    break (Kind::Sel, j);
                }
                if let Some(j) = s.doc.take() {
                    break (Kind::Doc, j);
                }
                s = match shared.wake.wait(s) {
                    Ok(s) => s,
                    Err(_) => return,
                };
            }
        };
        let generation = shared.generation(kind);
        let cancel = || generation.load(Ordering::Relaxed) != job.generation;
        // A cancelled count sends nothing: the newer request that
        // cancelled it sends (and wakes) instead.
        let Some(stats) = count(&job.rope, &job.key, &cancel) else {
            continue;
        };
        let done = Done {
            kind,
            key: job.key,
            stats,
            rope: job.rope,
        };
        if out.send(done).is_err() {
            return;
        }
        wake();
    }
}

/// The most text, in the lines an edit changed, that is counted again in
/// the key's frame (#749): the limit holds for the lines as they were and
/// as they are, so at most twice this is read, about 0.25 ms on an Apple
/// M5 at the worst (lines of several KiB, `typing_with_counts_frame_times`
/// in frame_bench.rs). More (a paste, Replace All, a reload, a long line)
/// is counted in the background, as before #749.
pub(crate) const INLINE_BYTES: usize = 4 * 1024;

/// The counts of `rope` (`key`), worked out from the counts `last` of
/// `before` by counting only the lines `edits` changed, or `None` when that
/// would mean more than [`INLINE_BYTES`] or the size in the file's
/// encoding cannot be updated that way.
fn updated(
    last: &(Key, Stats),
    before: &ropey::Rope,
    edits: &[Edit],
    key: &Key,
    rope: &ropey::Rope,
) -> Option<Stats> {
    let (last_key, last_stats) = last;
    if last_key.tab != key.tab
        || last_key.encoding != key.encoding
        || !key.ranges.is_empty()
        || !EncodedLen::additive(key.encoding)
    {
        return None;
    }
    let last_bytes = last_stats.bytes?;
    let changed = stats::changed_lines(before, rope, edits, INLINE_BYTES)?;
    let size = |r: &ropey::Rope, lines: &Range<usize>| {
        let mut len = EncodedLen::new(key.encoding, false);
        for chunk in stats::lines_slice(r, lines.clone()).chunks() {
            len.feed(chunk);
        }
        len.finish()
    };
    let bytes = match (size(before, &changed.old), size(rope, &changed.new)) {
        // Less than the lines held: the last size was not of `before`.
        (Some(old), Some(new)) => Some(last_bytes.checked_sub(old)? + new),
        // A character the encoding lacks: so does the whole text.
        (Some(_), None) => None,
        (None, _) => return None,
    };
    Some(Stats {
        counts: stats::update(last_stats.counts, before, rope, &changed),
        bytes,
    })
}

/// Count the document (no ranges) or the ranges of `rope`.
fn count(rope: &ropey::Rope, key: &Key, cancel: &dyn Fn() -> bool) -> Option<Stats> {
    let whole = key.ranges.is_empty();
    let counts = if whole {
        stats::document(rope, cancel)?
    } else {
        stats::ranges(rope, &key.ranges, cancel)?
    };
    let mut len = EncodedLen::new(key.encoding, whole);
    let len_chars = rope.len_chars();
    let full = std::iter::once(0..len_chars);
    let parts: Vec<Range<usize>> = if whole {
        full.collect()
    } else {
        key.ranges.clone()
    };
    for r in parts {
        let r = r.start.min(len_chars)..r.end.min(len_chars);
        for (i, chunk) in rope.slice(r).chunks().enumerate() {
            if i.is_multiple_of(256) && cancel() {
                return None;
            }
            len.feed(chunk);
        }
    }
    Some(Stats {
        counts,
        bytes: len.finish(),
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::single_range_in_vec_init)]
mod tests {
    use super::*;

    fn rev(n: u64) -> Revision {
        Revision(n)
    }

    impl Counter {
        /// `view` without the edits since: counted in the background.
        fn view_plain(
            &mut self,
            tab: TabId,
            rope: &ropey::Rope,
            revision: Revision,
            encoding: TextEncoding,
            ranges: impl IntoIterator<Item = Range<usize>>,
            demand: bool,
        ) -> View {
            self.view(tab, rope, revision, &|_, _| None, encoding, ranges, demand)
        }
    }

    #[test]
    fn counts_document_and_selection_in_the_background() {
        let mut c = Counter::start(|| {});
        let rope = ropey::Rope::from_str("Hello wörld\r\nsecond line\r\n");
        let v = c.view_plain(1, &rope, rev(1), TextEncoding::Utf8Bom, [], false);
        // Nothing yet: queued.
        assert!(v.pending && v.doc.is_none() && !v.selected);
        c.settle();
        let v = c.view_plain(1, &rope, rev(1), TextEncoding::Utf8Bom, [], false);
        assert!(!v.pending && !v.deferred);
        let doc = v.doc.unwrap();
        assert_eq!(doc.counts.chars, 22);
        assert_eq!(doc.counts.words, 4);
        assert_eq!(doc.counts.lines, 3);
        // UTF-8 with BOM: the text's bytes plus three.
        assert_eq!(doc.bytes, Some(rope.len_bytes() as u64 + 3));
        // Two selections (a caret is ignored): "Hello" and "second".
        let sels = [0..5, 13..19, 3..3];
        let v = c.view_plain(1, &rope, rev(1), TextEncoding::Utf8Bom, sels.clone(), false);
        assert!(v.selected && v.pending);
        c.settle();
        let v = c.view_plain(1, &rope, rev(1), TextEncoding::Utf8Bom, sels, false);
        let sel = v.sel.unwrap();
        assert_eq!((sel.counts.chars, sel.counts.words), (11, 2));
        // A part of a file has no BOM.
        assert_eq!(sel.bytes, Some(11));
        assert_eq!(v.doc, Some(doc));
    }

    /// #749: a small edit is counted at once, from the last counts and
    /// only the lines it changed; a large one keeps the old count until
    /// the background count arrives.
    #[test]
    fn small_edits_are_counted_at_once_large_ones_in_the_background() {
        let mut c = Counter::start(|| {});
        let mut rope = ropey::Rope::from_str("one two");
        c.view_plain(1, &rope, rev(1), TextEncoding::Utf8, [], false);
        c.settle();
        rope.insert(7, " three");
        let since = |e: Vec<Edit>| move |_: Revision, _: usize| Some(e.clone());
        let v = c.view(
            1,
            &rope,
            rev(2),
            &since(vec![(7..7, 6)]),
            TextEncoding::Utf8,
            [],
            false,
        );
        assert!(!v.pending, "counted in the frame");
        assert_eq!(v.doc.unwrap().counts.words, 3);
        assert_eq!(v.doc.unwrap().bytes, Some(13));
        // Replace All, a paste, a reload: more than a frame's worth.
        let big = "\nfour".repeat(INLINE_BYTES / 5 + 1);
        let end = rope.len_chars();
        rope.insert(end, &big);
        let edit = vec![(end..end, big.chars().count())];
        let v = c.view(
            1,
            &rope,
            rev(3),
            &since(edit),
            TextEncoding::Utf8,
            [],
            false,
        );
        assert!(v.pending);
        assert_eq!(v.doc.unwrap().counts.words, 3, "the old count meanwhile");
        c.settle();
        let v = c.view_plain(1, &rope, rev(3), TextEncoding::Utf8, [], false);
        assert_eq!(
            v.doc.unwrap().counts.words,
            3 + (INLINE_BYTES / 5 + 1) as u64
        );
        // And the next small edit is counted at once from that.
        rope.insert(0, "zero ");
        let v = c.view(
            1,
            &rope,
            rev(4),
            &since(vec![(0..0, 5)]),
            TextEncoding::Utf8,
            [],
            false,
        );
        assert!(!v.pending);
        assert_eq!(
            v.doc.unwrap().counts.words,
            4 + (INLINE_BYTES / 5 + 1) as u64
        );
        // Another tab never shows this tab's numbers.
        let v = c.view_plain(2, &rope, rev(4), TextEncoding::Utf8, [], false);
        assert_eq!(v.doc, None);
        c.forget(1);
        let v = c.view_plain(1, &rope, rev(4), TextEncoding::Utf8, [], false);
        assert_eq!(v.doc, None);
    }

    /// #749 review: a real document driven through `view` as the status
    /// bar does: each count, in the frame or from the background, equals a
    /// full count. Typing, a column edit (one transaction of several
    /// changes), undo and redo, a grouped undo, several edits between two
    /// counts, more edits than the document's log keeps, a large paste;
    /// CRLF line breaks.
    #[test]
    fn a_document_counted_by_its_edits_matches_full_counts() {
        use text3_core::{Change, Document, Transaction};
        let enc = TextEncoding::Utf8;
        let full = |doc: &Document| {
            let key = Key {
                tab: 1,
                revision: doc.revision(),
                encoding: enc,
                ranges: Vec::new(),
            };
            count(doc.rope(), &key, &|| false).unwrap()
        };
        // As the status bar asks; `at_once`: counted in the frame.
        let check = |c: &mut Counter, doc: &Document, at_once: bool, what: &str| {
            let edits = |since: Revision, max: usize| {
                (doc.inserted_bytes_since(since)? <= max)
                    .then(|| doc.edits_since(since))
                    .flatten()
            };
            let v = c.view(1, doc.rope(), doc.revision(), &edits, enc, [], false);
            assert_eq!(!v.pending, at_once, "{what}");
            if v.pending {
                c.settle();
            }
            let v = c.view(1, doc.rope(), doc.revision(), &edits, enc, [], false);
            assert!(!v.pending, "{what}");
            assert_eq!(v.doc.unwrap(), full(doc), "{what}");
        };
        let apply = |doc: &mut Document, changes: &[(std::ops::Range<usize>, &str)]| {
            let mut tx = Transaction::new();
            for (r, t) in changes {
                tx.push(Change::replace(r.clone(), *t));
            }
            doc.apply(&tx).unwrap();
        };
        let mut c = Counter::start(|| {});
        let mut doc = Document::from_saved_text(&"one two\r\nthree four\r\n".repeat(300));
        check(&mut c, &doc, false, "first count");
        apply(&mut doc, &[(5..5, "x")]);
        check(&mut c, &doc, true, "typing");
        // A column edit: "|" at the start of lines 2, 3 and 4, in one go.
        let line = |doc: &Document, n: usize| doc.rope().line_to_char(n);
        let (a, b, d) = (line(&doc, 2), line(&doc, 3) + 1, line(&doc, 4) + 2);
        apply(&mut doc, &[(a..a, "|"), (b..b, "|"), (d..d, "|")]);
        check(&mut c, &doc, true, "column edit");
        assert!(doc.undo());
        check(&mut c, &doc, true, "undo");
        assert!(doc.redo());
        check(&mut c, &doc, true, "redo");
        // Three edits grouped into one undo step, counted once.
        let mark = doc.undo_mark();
        apply(&mut doc, &[(0..3, "ONE")]);
        apply(&mut doc, &[(9..9, "\r\n")]);
        apply(&mut doc, &[(30..40, "")]);
        doc.merge_undo_since(mark);
        check(&mut c, &doc, true, "three edits between two counts");
        assert!(doc.undo());
        check(&mut c, &doc, true, "grouped undo");
        // More edits than the log keeps: counted in the background.
        for i in 0..600 {
            apply(&mut doc, &[(i..i, "y")]);
        }
        check(&mut c, &doc, false, "600 edits");
        apply(&mut doc, &[(0..0, &"pasted words\r\n".repeat(1000))]);
        check(&mut c, &doc, false, "a large paste");
        apply(&mut doc, &[(0..0, "z")]);
        check(&mut c, &doc, true, "typing after it");
    }

    /// #749: a background count of an older text that finishes after an
    /// edit was counted at once does not replace the newer counts.
    #[test]
    fn a_late_background_count_does_not_replace_newer_counts() {
        let mut c = Counter::start(|| {});
        let mut rope = ropey::Rope::from_str(&"word\n".repeat(INLINE_BYTES));
        c.view_plain(1, &rope, rev(1), TextEncoding::Utf8, [], false);
        // Before that finishes: an edit, counted from nothing yet, so queued.
        rope.insert(0, "a ");
        c.view_plain(1, &rope, rev(2), TextEncoding::Utf8, [], false);
        c.settle();
        rope.insert(0, "b ");
        let edits = |_: Revision, _: usize| Some(vec![(0..0, 2)]);
        let v = c.view(1, &rope, rev(3), &edits, TextEncoding::Utf8, [], false);
        assert!(!v.pending);
        let words = INLINE_BYTES as u64 + 2;
        assert_eq!(v.doc.unwrap().counts.words, words);
        // An old result arriving now (as a race would deliver it).
        c.take(Done {
            kind: Kind::Doc,
            key: Key {
                tab: 1,
                revision: rev(1),
                encoding: TextEncoding::Utf8,
                ranges: Vec::new(),
            },
            stats: Stats {
                counts: Counts::default(),
                bytes: Some(0),
            },
            rope: ropey::Rope::new(),
        });
        let v = c.view_plain(1, &rope, rev(3), TextEncoding::Utf8, [], false);
        assert_eq!(v.doc.unwrap().counts.words, words);
    }

    /// #749: the size in the file's encoding is updated with the counts
    /// where it adds up part by part, and counted in the background where
    /// it does not (ISO-2022-JP) or was unknown (a character the encoding
    /// lacks, which an edit may have removed).
    #[test]
    fn the_size_in_the_encoding_follows_an_edit() {
        let full = |rope: &ropey::Rope, enc| {
            let mut c = Counter::start(|| {});
            c.view_plain(9, rope, rev(1), enc, [], false);
            c.settle();
            c.view_plain(9, rope, rev(1), enc, [], false).doc.unwrap()
        };
        let cases = [
            (TextEncoding::Utf16LeBom, true),
            (TextEncoding::Legacy(encoding_rs::SHIFT_JIS), true),
            (TextEncoding::Utf8Bom, true),
            (TextEncoding::Legacy(encoding_rs::ISO_2022_JP), false),
        ];
        for (enc, at_once) in cases {
            let mut c = Counter::start(|| {});
            let mut rope = ropey::Rope::from_str("abc 日本語\nline two\n");
            c.view_plain(1, &rope, rev(1), enc, [], false);
            c.settle();
            rope.insert(4, "漢字 ");
            let edits = |_: Revision, _: usize| Some(vec![(4..4, 3)]);
            let v = c.view(1, &rope, rev(2), &edits, enc, [], false);
            assert_eq!(!v.pending, at_once, "{enc:?}");
            c.settle();
            let v = c.view_plain(1, &rope, rev(2), enc, [], false);
            assert_eq!(v.doc.unwrap(), full(&rope, enc), "{enc:?}");
        }
        // Windows-1252 lacks 日: unknown size until the character is gone.
        let enc = TextEncoding::Legacy(encoding_rs::WINDOWS_1252);
        let mut c = Counter::start(|| {});
        let mut rope = ropey::Rope::from_str("abc 日\n");
        c.view_plain(1, &rope, rev(1), enc, [], false);
        c.settle();
        assert_eq!(
            c.view_plain(1, &rope, rev(1), enc, [], false)
                .doc
                .unwrap()
                .bytes,
            None
        );
        rope.remove(4..5);
        let edits = |_: Revision, _: usize| Some(vec![(4..5, 0)]);
        let v = c.view(1, &rope, rev(2), &edits, enc, [], false);
        assert!(v.pending, "not from an unknown size");
        c.settle();
        let v = c.view_plain(1, &rope, rev(2), enc, [], false);
        assert_eq!(v.doc.unwrap().bytes, Some(5));
    }

    #[test]
    fn large_text_waits_for_the_summary() {
        let mut c = Counter::start(|| {});
        let rope = ropey::Rope::from_str(&"word ".repeat(LAZY_BYTES / 5 + 1));
        assert!(rope.len_bytes() > LAZY_BYTES);
        let v = c.view_plain(1, &rope, rev(1), TextEncoding::Utf8, [], false);
        assert!(v.deferred && !v.pending && v.doc.is_none());
        // A small selection in it is still counted right away.
        let v = c.view_plain(1, &rope, rev(1), TextEncoding::Utf8, [0..9], false);
        assert!(v.deferred && v.pending);
        c.settle();
        let v = c.view_plain(1, &rope, rev(1), TextEncoding::Utf8, [0..9], false);
        assert_eq!(v.sel.unwrap().counts.words, 2);
        assert_eq!(v.doc, None);
        // Opening the summary counts it, and the tab stays counted.
        let v = c.view_plain(1, &rope, rev(1), TextEncoding::Utf8, [], true);
        assert!(v.pending && !v.deferred);
        c.settle();
        let v = c.view_plain(1, &rope, rev(2), TextEncoding::Utf8, [], false);
        assert!(!v.deferred);
        assert_eq!(v.doc.unwrap().counts.words, (LAZY_BYTES / 5 + 1) as u64);
    }

    /// A finished count wakes the window once (#512): the status bar
    /// shows it without polling while counting runs.
    #[test]
    fn a_finished_count_wakes_the_window_once() {
        let woken = Arc::new(AtomicU64::new(0));
        let w = woken.clone();
        let mut c = Counter::start(move || {
            w.fetch_add(1, Ordering::SeqCst);
        });
        let rope = ropey::Rope::from_str("one two");
        assert!(
            c.view_plain(1, &rope, rev(1), TextEncoding::Utf8, [], false)
                .pending
        );
        c.settle();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while woken.load(Ordering::SeqCst) == 0 {
            assert!(std::time::Instant::now() < deadline, "no wake");
            thread::sleep(std::time::Duration::from_millis(5));
        }
        let v = c.view_plain(1, &rope, rev(1), TextEncoding::Utf8, [], false);
        assert!(!v.pending);
        assert_eq!(v.doc.unwrap().counts.words, 2);
        thread::sleep(std::time::Duration::from_millis(50));
        assert_eq!(woken.load(Ordering::SeqCst), 1, "one result, one wake");
    }

    #[test]
    fn unencodable_text_has_no_byte_count() {
        let rope = ropey::Rope::from_str("a世");
        let key = Key {
            tab: 1,
            revision: rev(1),
            encoding: TextEncoding::Legacy(encoding_rs::WINDOWS_1252),
            ranges: Vec::new(),
        };
        let s = count(&rope, &key, &|| false).unwrap();
        assert_eq!((s.counts.chars, s.bytes), (2, None));
        let key = Key {
            encoding: TextEncoding::Utf16LeBom,
            ..key
        };
        assert_eq!(count(&rope, &key, &|| false).unwrap().bytes, Some(6));
    }
}
