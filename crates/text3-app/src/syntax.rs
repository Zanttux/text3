//! Background syntax highlighting. The UI thread submits a document
//! snapshot tagged with its revision; a worker thread highlights it and
//! sends back char-range spans and syntax fold ranges. Newer submissions
//! cancel running work. Each submission also gets a sequence number that
//! its result carries, so a result is recognisable as that of a given
//! request even when two requests share a revision (the language changed,
//! #509).
//!
//! The worker keeps the last analysis ([`Syntax`]) of a few recently
//! highlighted documents and updates it incrementally from the next
//! snapshot (see [`Highlighter::analyze`]). An incremental result can
//! differ from a fresh one in broken or ambiguous code, so once no request
//! has come for [`SETTLE_AFTER`], the worker analyses such a document
//! again from scratch (a large Markdown document in chunks only where it
//! may differ, #577) and sends that result under the same revision if it
//! differs. When it does not, the incremental state is kept: Tree-sitter
//! updates an incrementally parsed tree faster than a fresh one (about
//! 50 ms against 10 ms for the first keystroke in 500 KB of Markdown).
//!
//! The worker calls a wake function (the window's repaint) after each
//! result it sends and when its thread ends, so the window draws a frame
//! to take the result instead of polling while it waits (#512): a result
//! that comes late, such as a settled one, shows without input, and a
//! request that gets no result (the worker failed or stopped) leaves the
//! window idle.

use std::collections::{HashMap, HashSet};
use std::ops::Range;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, TryRecvError, channel};
use std::thread;
use std::time::{Duration, Instant};

use text3_core::Revision;
use text3_language::{HighlightError, Highlighter, Language, Span, Style, Syntax};

use crate::workspace::TabId;

/// Documents larger than this are not highlighted (plain text).
pub const MAX_BYTES: usize = 8 * 1024 * 1024;

/// Analyses kept for incremental updates, least recently used dropped.
const KEEP: usize = 4;

/// Text of the kept analyses of tabs neither shown nor analysed last, at
/// most: their syntax trees take far more than the text (about 150 bytes
/// a byte of Markdown, 300 MiB at 2 MiB, #570). Others beyond it are
/// dropped, least recently used first, once settled; their next edit is
/// analysed from scratch (about 140 ms a MiB of Rust, 500 ms a MiB of
/// Markdown, on this thread), and newer edits of the same tab do not
/// interrupt that (see [`SyntaxWorker::submit`]).
const KEEP_OTHERS_BYTES: usize = 1 << 20;

/// From this much text, [`settle`] frees the incremental analysis's
/// trees before its fresh parse, so two full sets are never held at once:
/// typing into a 4 MB Rust file right after opening it peaked 100 MiB
/// higher than that (`type-4mb-rs`, #578, #577). If an edit interrupts
/// the settling, the next analysis parses from scratch.
const SETTLE_FREES_FROM: usize = 1 << 20;

/// Idle time after which incremental results that may differ from fresh
/// ones are replaced by fresh ones; longer for large files
/// ([`settle_delay`]).
pub const SETTLE_AFTER: Duration = Duration::from_millis(300);

/// The idle time before settling an analysis of `len` bytes: at least
/// [`SETTLE_AFTER`], 2 s a MiB above that, at most 10 s. A fresh analysis
/// takes about 0.5 s a MiB of Markdown, so in a large file the pauses of
/// ordinary typing no longer cost one each (1 s of CPU at 2 MiB, #577).
fn settle_delay(len: usize) -> Duration {
    let scaled = Duration::from_secs_f64(2.0 * len as f64 / f64::from(1u32 << 20));
    scaled.clamp(SETTLE_AFTER, Duration::from_secs(10))
}

/// Once this much text's analyses were freed (a tab closed, an analysis
/// evicted, trees dropped for settling, a failed analysis; not one
/// replaced by its update, which shares most of its trees), the worker
/// asks the allocator to give the memory back when it is next idle
/// (`text3_platform::release_free_memory`, glibc: RSS otherwise stays at
/// its peak, #577).
const RELEASE_FROM: usize = 1 << 20;

/// The memory of replaced analyses that typing reuses (the text's
/// buffer here, the folds' in [`Highlighter::recycle`]) is freed after a
/// pause this long (#821).
const SPARE_FOR: Duration = Duration::from_secs(2);

/// At most one such release in this long: `malloc_trim` walks the whole
/// heap (#577 review).
const RELEASE_EVERY: Duration = Duration::from_secs(30);

/// A highlight in chars. 12 bytes: a 2 MiB Markdown file has about
/// 300 000 of them, kept per tab (#570). Highlighted text is at most
/// [`MAX_BYTES`], so its char offsets fit in `u32`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CharSpan {
    pub range: Range<u32>,
    pub style: Style,
}

/// [`Highlighted::spans`] put in place of `removed` spans from `at` on in
/// the spans of result `base`, and the spans after them moved by `shift`
/// chars (the change in the text's length).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpanPatch {
    pub base: u64,
    pub at: usize,
    pub removed: usize,
    pub shift: i64,
}

impl SpanPatch {
    /// Apply to `spans`, those of result [`Self::base`], in place;
    /// `false` (and `spans` unchanged) when they cannot be its.
    pub fn apply(&self, spans: &mut Vec<CharSpan>, put: Vec<CharSpan>) -> bool {
        let Some(end) = self
            .at
            .checked_add(self.removed)
            .filter(|&e| e <= spans.len())
        else {
            return false;
        };
        // Room reserved exactly, with a little headroom: `splice` would
        // double the capacity of a large list.
        let grow = put.len().saturating_sub(self.removed);
        if grow > spans.capacity() - spans.len() {
            spans.reserve_exact(grow.max(spans.len() / 64));
        }
        let tail = self.at + put.len();
        spans.splice(self.at..end, put);
        if self.shift != 0 {
            let shift = |c: u32| char_offset((i64::from(c) + self.shift).max(0) as usize);
            for s in &mut spans[tail..] {
                s.range = shift(s.range.start)..shift(s.range.end);
            }
        }
        true
    }
}

impl CharSpan {
    /// The first char.
    pub fn start(&self) -> usize {
        self.range.start as usize
    }

    /// The char after the last.
    pub fn end(&self) -> usize {
        self.range.end as usize
    }
}

#[derive(Debug)]
struct Request {
    tab: TabId,
    revision: Revision,
    seq: u64,
    lang: Language,
    /// Converted to a string on the worker thread.
    rope: ropey::Rope,
    /// The [`Highlighted::id`] of the spans the window holds for the tab,
    /// and whether it holds that result's folds too.
    have: Option<(u64, bool)>,
}

#[derive(Debug)]
enum Msg {
    Highlight(Request),
    /// The tab closed: drop what the worker keeps for it.
    Forget(TabId),
    /// The tabs on screen (the active one and the split's panes): their
    /// analyses are kept whatever their size.
    Shown(Vec<TabId>),
}

#[derive(Debug)]
pub struct Highlighted {
    pub tab: TabId,
    pub revision: Revision,
    /// The sequence number [`SyntaxWorker::submit`] gave the request.
    pub seq: u64,
    /// This result's spans, for [`SpanPatch::base`]: a number no other
    /// result has.
    pub id: u64,
    /// All the spans, or with `patch` the ones it puts in.
    pub spans: Vec<CharSpan>,
    /// The change to the spans of an earlier result, when the request
    /// said the window holds them ([`SyntaxWorker::submit_from`]): a
    /// keystroke then sends the few spans it changed instead of all of a
    /// large document's (3.6 MiB at 2 MiB of Markdown, #821).
    pub patch: Option<SpanPatch>,
    /// Fold ranges in document lines (see
    /// [`text3_language::Highlighter::folds`]), or `None` when the syntax
    /// tree cannot provide them and indentation folding applies.
    pub folds: Option<Vec<Range<usize>>>,
    /// With `patch`: the folds are those of result [`SpanPatch::base`],
    /// and `folds` is `None` (no copy of a large document's folds at
    /// every key, #821).
    pub folds_same: bool,
}

#[derive(Debug)]
pub struct SyntaxWorker {
    tx: Sender<Msg>,
    rx: Receiver<Highlighted>,
    cancel: Arc<AtomicUsize>,
    /// The tab (plus one; 0: none) the worker is analysing from scratch
    /// after letting go of its analysis itself (dropped for the
    /// [`KEEP_OTHERS_BYTES`] budget, or its trees freed for settling, see
    /// [`SETTLE_FREES_FROM`]): a newer request for the same tab does not
    /// interrupt that, or typing in such a tab would restart a 1 s parse
    /// with every key and show no new colours until typing stops (#570).
    /// The newest text is analysed incrementally right after. A tab's
    /// first analysis is interrupted by its newer requests as before.
    fresh: Arc<AtomicU64>,
    /// The last sequence number given out.
    seq: u64,
    /// The shown tabs last sent.
    shown: Vec<TabId>,
    /// The worker thread failed to start or has ended: no result comes.
    stopped: bool,
}

/// How the worker analyses a document: [`Highlighter::analyze_from`]
/// (an update takes the previous analysis's spans), or a stand-in in
/// tests ([`SyntaxWorker::start_with`]).
pub type Analyze = fn(
    &mut Highlighter,
    Language,
    String,
    Option<&mut Syntax>,
    &AtomicUsize,
) -> Result<Syntax, HighlightError>;

fn analyze(
    highlighter: &mut Highlighter,
    lang: Language,
    text: String,
    prev: Option<&mut Syntax>,
    cancel: &AtomicUsize,
) -> Result<Syntax, HighlightError> {
    highlighter.analyze_from(lang, text, prev, Some(cancel))
}

/// Calls the wake function when the worker thread ends, also by a panic
/// (after the thread's channels are closed, so the woken frame sees that).
struct WakeOnExit<'a>(&'a dyn Fn());

impl Drop for WakeOnExit<'_> {
    fn drop(&mut self) {
        (self.0)();
    }
}

impl SyntaxWorker {
    /// Start the worker thread. It calls `wake` after each result it
    /// sends and when it ends: the window's repaint, so that a frame
    /// takes the result.
    pub fn start(wake: impl Fn() + Send + 'static) -> Self {
        Self::with_budget(wake, KEEP_OTHERS_BYTES, analyze)
    }

    /// [`Self::start`] with another analysis (tests: one that fails,
    /// panics or differs when settled).
    #[doc(hidden)]
    pub fn start_with(wake: impl Fn() + Send + 'static, analyze: Analyze) -> Self {
        Self::with_budget(wake, KEEP_OTHERS_BYTES, analyze)
    }

    /// [`Self::start_with`] with `budget` bytes for [`KEEP_OTHERS_BYTES`].
    fn with_budget(wake: impl Fn() + Send + 'static, budget: usize, analyze: Analyze) -> Self {
        let (tx, jobs) = channel::<Msg>();
        let (out, rx) = channel();
        let cancel = Arc::new(AtomicUsize::new(0));
        let fresh = Arc::new(AtomicU64::new(0));
        let worker = Worker {
            jobs,
            out,
            cancel: cancel.clone(),
            fresh: fresh.clone(),
            budget,
        };
        let spawned = thread::Builder::new()
            .name("text3-syntax".into())
            .spawn(move || {
                let _exit = WakeOnExit(&wake);
                run(worker, &wake, analyze);
            });
        let stopped = match spawned {
            Ok(_) => false,
            Err(e) => {
                eprintln!("text3: syntax highlighting disabled: {e}");
                true
            }
        };
        Self {
            tx,
            rx,
            cancel,
            fresh,
            seq: 0,
            shown: Vec::new(),
            stopped,
        }
    }

    /// The tabs on screen; sent to the worker when they change.
    pub fn set_shown(&mut self, tabs: &[TabId]) {
        if self.shown != tabs {
            self.shown = tabs.to_vec();
            let _ = self.tx.send(Msg::Shown(self.shown.clone()));
        }
    }

    /// Queue a snapshot for highlighting; cancels work in progress, except
    /// a from-scratch analysis of the same tab (see [`Self::fresh`]).
    /// Returns the request's sequence number, which its results carry
    /// (later requests get larger numbers), or `None` when no result will
    /// come: for text above [`MAX_BYTES`], which is not highlighted, and
    /// once the worker has stopped ([`Self::stopped`]).
    pub fn submit(
        &mut self,
        tab: TabId,
        revision: Revision,
        lang: impl Into<Language>,
        rope: ropey::Rope,
    ) -> Option<u64> {
        self.submit_from(tab, revision, lang, rope, None)
    }

    /// [`Self::submit`] for a tab whose spans from result `have.0`
    /// ([`Highlighted::id`]) the caller holds, and its folds if `have.1`:
    /// the result may then be a [`SpanPatch`] of them, without the folds
    /// when they are the same ([`Highlighted::folds_same`]).
    pub fn submit_from(
        &mut self,
        tab: TabId,
        revision: Revision,
        lang: impl Into<Language>,
        rope: ropey::Rope,
        have: Option<(u64, bool)>,
    ) -> Option<u64> {
        if rope.len_bytes() > MAX_BYTES || self.stopped {
            return None;
        }
        self.seq += 1;
        if self.fresh.load(Ordering::Acquire) != tab.wrapping_add(1) {
            self.cancel.store(1, Ordering::Release);
        }
        let sent = self.tx.send(Msg::Highlight(Request {
            tab,
            revision,
            seq: self.seq,
            lang: lang.into(),
            rope,
            have,
        }));
        if sent.is_err() {
            self.stopped = true;
            return None;
        }
        Some(self.seq)
    }

    /// Forget a closed tab's syntax state; stops its from-scratch
    /// analysis (which newer requests for it do not, see [`Self::fresh`]).
    pub fn forget(&self, tab: TabId) {
        // The message first: the interrupted request goes back to the
        // queue, and the worker finds the message before taking it again.
        let _ = self.tx.send(Msg::Forget(tab));
        if self.fresh.load(Ordering::Acquire) == tab.wrapping_add(1) {
            self.cancel.store(1, Ordering::Release);
        }
    }

    /// The results sent since the last poll, oldest first.
    pub fn poll(&mut self) -> Vec<Highlighted> {
        let mut done = Vec::new();
        loop {
            match self.rx.try_recv() {
                Ok(h) => done.push(h),
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    self.stopped = true;
                    break;
                }
            }
        }
        done
    }

    /// Whether the worker thread failed to start or has ended (a panic):
    /// requests get no results, and their tabs stay plain.
    pub fn stopped(&self) -> bool {
        self.stopped
    }
}

/// What the worker keeps of a highlighted document.
struct Kept {
    revision: Revision,
    seq: u64,
    syntax: Syntax,
    /// Whether syntax folds apply (Tree-sitter's lines are the editor's).
    folds_apply: bool,
    /// Whether the result equals a fresh analysis.
    settled: bool,
    /// For least-recently-used eviction.
    used: u64,
    /// The [`Highlighted::id`] of the result last sent for these spans.
    sent: u64,
    /// The text's length in chars.
    chars: usize,
}

/// The worker thread's ends of the channels and flags.
struct Worker {
    jobs: Receiver<Msg>,
    out: Sender<Highlighted>,
    cancel: Arc<AtomicUsize>,
    fresh: Arc<AtomicU64>,
    /// [`KEEP_OTHERS_BYTES`], smaller in tests.
    budget: usize,
}

fn run(w: Worker, wake: &dyn Fn(), analyze: Analyze) {
    let Worker {
        jobs,
        out,
        cancel,
        fresh,
        budget,
    } = w;
    let mut highlighter = Highlighter::new();
    // Latest pending request per tab, so bursts of edits collapse.
    let mut pending: HashMap<TabId, Request> = HashMap::new();
    let mut kept: HashMap<TabId, Kept> = HashMap::new();
    let mut shown: HashSet<TabId> = HashSet::new();
    // Tabs whose analysis the budget dropped, until a new one is in.
    let mut evicted: HashSet<TabId> = HashSet::new();
    let mut clock = 0u64;
    // The last `Highlighted::id` given out.
    // The text buffer of the analysis last replaced, for the next
    // request's text (#821).
    let mut spare: Option<String> = None;
    // Text of the analyses freed since memory was last given back.
    let mut freed = 0usize;
    // When memory was last given back.
    let mut released: Option<Instant> = None;
    // Bytes of analyses the message freed.
    let take = |msg: Msg,
                pending: &mut HashMap<TabId, Request>,
                kept: &mut HashMap<TabId, Kept>,
                shown: &mut HashSet<TabId>,
                evicted: &mut HashSet<TabId>|
     -> usize {
        match msg {
            Msg::Highlight(r) => {
                pending.insert(r.tab, r);
                0
            }
            Msg::Forget(tab) => {
                pending.remove(&tab);
                evicted.remove(&tab);
                kept.remove(&tab).map_or(0, |k| k.syntax.text().len())
            }
            Msg::Shown(tabs) => {
                *shown = tabs.into_iter().collect();
                0
            }
        }
    };
    loop {
        loop {
            match jobs.try_recv() {
                Ok(m) => freed += take(m, &mut pending, &mut kept, &mut shown, &mut evicted),
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => return,
            }
        }
        if pending.is_empty() {
            // Idle: wait for work; after a pause, settle an incremental
            // result that may differ from a fresh one, and give freed
            // memory back.
            let unsettled = kept
                .iter()
                .filter(|(_, k)| !k.settled)
                .max_by_key(|(_, k)| k.used)
                .map(|(&tab, k)| (tab, k.syntax.text().len()));
            let settle_in = unsettled.map(|(_, len)| settle_delay(len));
            // Giving memory back waits for a pause too, and for
            // `RELEASE_EVERY` after the last time.
            let release_in = (freed >= RELEASE_FROM).then(|| {
                released.map_or(SETTLE_AFTER, |t| {
                    RELEASE_EVERY.saturating_sub(t.elapsed()).max(SETTLE_AFTER)
                })
            });
            // And so does freeing the buffers kept for the next key.
            let spare_in = (spare.is_some() || highlighter.has_spare()).then_some(SPARE_FOR);
            let wait = [settle_in, release_in, spare_in]
                .into_iter()
                .flatten()
                .min();
            // The timeout counts from the latest message: every request,
            // and every keystroke with it, starts the pause over.
            let got = match wait {
                Some(d) => jobs.recv_timeout(d),
                None => jobs.recv().map_err(|_| RecvTimeoutError::Disconnected),
            };
            match got {
                Ok(m) => freed += take(m, &mut pending, &mut kept, &mut shown, &mut evicted),
                Err(RecvTimeoutError::Timeout) => {
                    if spare_in == wait {
                        spare = None;
                        highlighter.release_spare();
                    }
                    if let Some((tab, _)) = unsettled.filter(|_| settle_in == wait) {
                        cancel.store(0, Ordering::Release);
                        let Some((sent, f)) = settle(
                            &mut highlighter,
                            &mut kept,
                            tab,
                            &out,
                            &cancel,
                            SETTLE_FREES_FROM,
                            analyze,
                        ) else {
                            return;
                        };
                        if sent {
                            wake();
                        }
                        freed += f;
                        freed += evict_marking(&mut kept, budget, &shown, &mut evicted);
                    }
                    let due = released.is_none_or(|t| t.elapsed() >= RELEASE_EVERY);
                    if freed >= RELEASE_FROM && due {
                        text3_platform::release_free_memory();
                        released = Some(Instant::now());
                        freed = 0;
                    }
                }
                Err(RecvTimeoutError::Disconnected) => return,
            }
            continue;
        }
        let Some(&tab) = pending.keys().next() else {
            continue;
        };
        let Some(req) = pending.remove(&tab) else {
            continue;
        };
        // The analysis does not update one of another language (it parses
        // from scratch then); the language matters here only for `let_go`.
        let kept_syntax = kept.get(&req.tab).map(|k| &k.syntax);
        let same = kept_syntax.filter(|p| *p.lang() == req.lang);
        // From scratch after the worker let go of this tab's analysis:
        // newer requests for it wait (see `SyntaxWorker::fresh`); set
        // before the flag is cleared, so a request for it in between does
        // not set it. A first analysis stays interruptible.
        let let_go = evicted.contains(&req.tab) || same.is_some_and(|p| p.trees_dropped());
        let scratch = if same.is_none_or(|p| p.trees_dropped()) && let_go {
            req.tab.wrapping_add(1)
        } else {
            0
        };
        fresh.store(scratch, Ordering::Release);
        cancel.store(0, Ordering::Release);
        // The result whose spans the window holds, if it is the kept
        // analysis's, and that text's length in chars.
        let base = kept
            .get(&req.tab)
            .filter(|k| req.have.is_some_and(|(id, _)| id == k.sent))
            .map(|k| (k.sent, k.chars));
        // An update moves the kept analysis's spans into the result, which
        // replaces it below (#821): on `Ok`, `kept` gets the result before
        // anything reads the old analysis again.
        let prev = kept
            .get_mut(&req.tab)
            .map(|k| &mut k.syntax)
            .filter(|p| !p.trees_dropped());
        // In the buffer of the analysis replaced last, if any and not far
        // larger than the text: the result keeps it. A new buffer has room
        // for typing too: one of the exact size would move to a new 2 MiB
        // block at the next key, and macOS keeps the old one's pages (#821).
        let len = req.rope.len_bytes();
        let mut text = spare
            .take()
            .filter(|b| b.capacity() <= len + len / 32)
            .unwrap_or_default();
        text3_core::rope_text_into(&req.rope, &mut text);
        let analysed = analyze(&mut highlighter, req.lang.clone(), text, prev, &cancel);
        fresh.store(0, Ordering::Release);
        match analysed {
            Ok(syntax) => {
                // Tree-sitter counts lines by `\n` only; skip syntax folds
                // when the document also breaks lines elsewhere (lone
                // `\r`, Unicode separators).
                let folds_apply = req.rope.len_lines() == line_count(syntax.text());
                let id = next_id();
                let chars = req.rope.len_chars();
                // A change of the spans the window holds, when it holds the
                // kept analysis's (#821).
                let put = base.zip(syntax.span_splice()).and_then(|(base, splice)| {
                    let put = syntax.spans().get(splice.at..splice.at + splice.inserted)?;
                    Some((base, splice, put))
                });
                let (spans, patch) = match put {
                    Some(((base, before), splice, put)) => {
                        let patch = SpanPatch {
                            base,
                            at: splice.at,
                            removed: splice.removed,
                            shift: chars as i64 - before as i64,
                        };
                        let (byte, chr) = put.first().map_or((0, 0), |s| {
                            (s.range.start, req.rope.byte_to_char(s.range.start))
                        });
                        (char_spans_from(syntax.text(), put, byte, chr), Some(patch))
                    }
                    None => (to_char_spans(syntax.text(), syntax.spans()), None),
                };
                // The folds of that result too: not sent again.
                let folds_same = patch.is_some()
                    && req.have.is_some_and(|(_, folds)| folds)
                    && folds_apply
                    && kept
                        .get(&req.tab)
                        .is_some_and(|k| k.folds_apply && k.syntax.folds() == syntax.folds());
                let result = Highlighted {
                    tab: req.tab,
                    revision: req.revision,
                    seq: req.seq,
                    id,
                    spans,
                    patch,
                    folds: (folds_apply && !folds_same).then(|| syntax.folds().to_vec()),
                    folds_same,
                };
                if out.send(result).is_err() {
                    return;
                }
                wake();
                clock += 1;
                // Settled unless a fresh analysis could differ (#577).
                let settled = !syntax.may_differ_from_fresh();
                // The replaced analysis shares most of its trees with this
                // one: not counted as freed.
                let replaced = kept.insert(
                    req.tab,
                    Kept {
                        revision: req.revision,
                        seq: req.seq,
                        settled,
                        syntax,
                        folds_apply,
                        used: clock,
                        sent: id,
                        chars,
                    },
                );
                spare = replaced.map(|k| highlighter.recycle(k.syntax));
                evicted.remove(&req.tab);
                freed += evict_marking(&mut kept, budget, &shown, &mut evicted);
            }
            // Interrupted by a newer submission: retry unless superseded.
            Err(HighlightError::Cancelled) => {
                pending.entry(req.tab).or_insert(req);
            }
            // An empty result: the tab shows plain text (and folds by
            // indentation) instead of waiting for one that never comes.
            Err(HighlightError::Failed(e)) => {
                eprintln!("text3: highlighting failed: {e}");
                freed += kept.remove(&req.tab).map_or(0, |k| k.syntax.text().len());
                let id = next_id();
                let result = Highlighted {
                    tab: req.tab,
                    revision: req.revision,
                    seq: req.seq,
                    id,
                    spans: Vec::new(),
                    patch: None,
                    folds: None,
                    folds_same: false,
                };
                if out.send(result).is_err() {
                    return;
                }
                wake();
            }
        }
    }
}

/// [`evict`], noting the tabs whose analyses went in `evicted`; the bytes
/// of text whose analyses went.
fn evict_marking(
    kept: &mut HashMap<TabId, Kept>,
    budget: usize,
    shown: &HashSet<TabId>,
    evicted: &mut HashSet<TabId>,
) -> usize {
    let before: Vec<(TabId, usize)> = kept
        .iter()
        .map(|(&t, k)| (t, k.syntax.text().len()))
        .collect();
    evict(kept, budget, shown);
    let mut gone = 0;
    for (t, len) in before {
        if !kept.contains_key(&t) {
            evicted.insert(t);
            gone += len;
        }
    }
    gone
}

/// Drop analyses of tabs neither `shown` nor analysed last: the least
/// recently used beyond [`KEEP`] in all, then settled ones while their
/// text is above `budget` bytes. An unsettled one stays until it is
/// settled (or beyond `KEEP`). Shown tabs and the latest are always kept.
fn evict(kept: &mut HashMap<TabId, Kept>, budget: usize, shown: &HashSet<TabId>) {
    let Some(latest) = kept.values().map(|k| k.used).max() else {
        return;
    };
    let others = |kept: &HashMap<TabId, Kept>| -> Vec<(TabId, u64, usize, bool)> {
        let mut v: Vec<_> = kept
            .iter()
            .filter(|(t, k)| k.used != latest && !shown.contains(t))
            .map(|(&t, k)| (t, k.used, k.syntax.text().len(), k.settled))
            .collect();
        v.sort_by_key(|o| o.1);
        v
    };
    for (tab, ..) in others(kept) {
        if kept.len() <= KEEP {
            break;
        }
        kept.remove(&tab);
    }
    let rest = others(kept);
    let mut bytes: usize = rest.iter().map(|o| o.2).sum();
    for (tab, _, len, settled) in rest {
        if bytes <= budget {
            break;
        }
        if settled {
            kept.remove(&tab);
            bytes -= len;
        }
    }
}

/// A new result id, unique in the process: the window names the spans
/// it holds by it (#821).
fn next_id() -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

/// Analyse `tab`'s kept text from scratch and send the result if it
/// differs from the incremental one: in a large Markdown document in
/// chunks, only the blocks that may differ
/// (`Highlighter::settle_parts`, #577). From `frees_from` bytes of text
/// the incremental trees are freed first and the fresh analysis is kept
/// ([`SETTLE_FREES_FROM`]). Returns `None` when the receiving side is
/// gone, else whether a result was sent and the bytes of text whose
/// analysis was freed.
fn settle(
    highlighter: &mut Highlighter,
    kept: &mut HashMap<TabId, Kept>,
    tab: TabId,
    out: &Sender<Highlighted>,
    cancel: &AtomicUsize,
    frees_from: usize,
    analyze: Analyze,
) -> Option<(bool, usize)> {
    let Some(k) = kept.get_mut(&tab) else {
        return Some((false, 0));
    };
    let lang = k.syntax.lang().clone();
    let len = k.syntax.text().len();
    let frees = len >= frees_from;
    // A large Markdown document in chunks: only the blocks that may
    // differ, from scratch (#577), their trees freed first from
    // `frees_from` on. Else the whole text. Below it, an interrupted
    // settling leaves the analysis as it was, so the next key in such a
    // block still updates it from its trees.
    let parts = match highlighter.settle_parts(&mut k.syntax, frees, Some(cancel)) {
        Ok(parts) => parts,
        // Freed or not, the analysis still counts as unsettled.
        Err(HighlightError::Cancelled) => return Some((false, if frees { len } else { 0 })),
        Err(HighlightError::Failed(e)) => {
            eprintln!("text3: highlighting failed: {e}");
            None
        }
    };
    // From `frees_from` on, all trees go when settling in parts did not
    // (it may have freed some): the fresh analysis replaces the result.
    let large = parts.is_none() && frees;
    if large {
        k.syntax.drop_trees();
    }
    // The text whose analysis is freed: the parts analysed again, else
    // the incremental one.
    let gone = parts.as_ref().map_or(len, |p| p.rehighlighted().len());
    let analysed = match parts {
        Some(p) => Ok(p),
        None => analyze(highlighter, lang, k.syntax.text().to_owned(), None, cancel),
    };
    let mut sent = false;
    match analysed {
        Ok(fresh) => {
            if fresh.spans() != k.syntax.spans() || fresh.folds() != k.syntax.folds() {
                let id = next_id();
                let result = Highlighted {
                    tab,
                    revision: k.revision,
                    seq: k.seq,
                    id,
                    spans: to_char_spans(fresh.text(), fresh.spans()),
                    patch: None,
                    folds: k.folds_apply.then(|| fresh.folds().to_vec()),
                    folds_same: false,
                };
                out.send(result).ok()?;
                k.sent = id;
                sent = true;
                k.syntax = fresh;
            } else if large || fresh.is_chunked() {
                // A large Markdown document in chunks keeps no trees: the
                // older result is worth nothing over the fresh one, which
                // also knows whether a syntax error is still there (#704
                // review: else a fixed one kept the document flagged).
                k.syntax = fresh;
            } else {
                // Same result: below `frees_from`, the incremental state is
                // kept for its faster updates, and counts as fresh from now
                // on (no settling again for layers it confirmed, #577).
                // A tree that had a syntax error since its last fresh
                // parse cannot be confirmed (#626): keep the fresh trees
                // so the next edit is not settled again for it.
                if !k.syntax.confirm_settled() {
                    k.syntax = fresh;
                }
            }
            k.settled = true;
            // One of the two analyses was freed.
            Some((sent, gone))
        }
        // A request came in; it is served first (from scratch when the
        // trees were freed) and settling starts over.
        Err(HighlightError::Cancelled) => Some((false, if large { len } else { 0 })),
        Err(HighlightError::Failed(e)) => {
            eprintln!("text3: highlighting failed: {e}");
            kept.remove(&tab);
            Some((false, len))
        }
    }
}

/// Lines as Tree-sitter counts them.
fn line_count(text: &str) -> usize {
    text.bytes().filter(|&b| b == b'\n').count() + 1
}

// Char offsets of highlighted text fit in `CharSpan`'s `u32`.
const _: () = assert!(MAX_BYTES <= u32::MAX as usize);

/// A char offset of highlighted text (at most [`MAX_BYTES`]) as `u32`.
fn char_offset(c: usize) -> u32 {
    debug_assert!(c <= MAX_BYTES, "highlighted text above MAX_BYTES");
    u32::try_from(c).unwrap_or(u32::MAX)
}

/// Convert ascending byte-range spans into char ranges in one pass.
pub fn to_char_spans(text: &str, spans: &[Span]) -> Vec<CharSpan> {
    char_spans_from(text, spans, 0, 0)
}

/// [`to_char_spans`] for spans from byte `byte` of `text` on, which is
/// char `chr`: those of a [`SpanPatch`], without counting the chars of
/// the whole text.
fn char_spans_from(text: &str, spans: &[Span], byte: usize, chr: usize) -> Vec<CharSpan> {
    let (mut byte, mut chr) = (byte, chr);
    let mut out = Vec::with_capacity(spans.len());
    for s in spans {
        if s.range.start < byte {
            continue; // not ascending; skip defensively
        }
        chr += text[byte..s.range.start].chars().count();
        let start = chr;
        chr += text[s.range.clone()].chars().count();
        byte = s.range.end;
        out.push(CharSpan {
            range: char_offset(start)..char_offset(chr),
            style: s.style,
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};
    use text3_language::Lang;

    fn wait(worker: &mut SyntaxWorker) -> Highlighted {
        let t = Instant::now();
        loop {
            if let Some(h) = worker.poll().into_iter().last() {
                return h;
            }
            assert!(t.elapsed() < Duration::from_secs(10), "no result");
            thread::sleep(Duration::from_millis(5));
        }
    }

    #[test]
    fn highlights_in_background_with_char_offsets() {
        let mut w = SyntaxWorker::start(|| {});
        // "ä" is two bytes; the keyword after it must start at char 2.
        w.submit(7, Revision(3), Lang::Rust, "//ä\nfn x() {}".into());
        let h = wait(&mut w);
        assert_eq!((h.tab, h.revision), (7, Revision(3)));
        let kw = h.spans.iter().find(|s| s.style == Style::Keyword).unwrap();
        assert_eq!(kw.range, 4..6);
    }

    /// A kept analysis of `bytes` of Rust, last used at `used`.
    fn kept_rust(hl: &mut Highlighter, bytes: usize, used: u64, settled: bool) -> Kept {
        let text = "fn f() {}\n".repeat(bytes / 10);
        Kept {
            revision: Revision(1),
            seq: used,
            syntax: hl.analyze(Lang::Rust, text, None, None).unwrap(),
            folds_apply: true,
            settled,
            used,
            sent: 0,
            chars: 0,
        }
    }

    /// Analyses of other tabs above the text budget are dropped, least
    /// recently used first; the latest and unsettled ones stay (#570).
    #[test]
    fn kept_analyses_of_other_tabs_have_a_text_budget() {
        let mut hl = Highlighter::new();
        let mut kept = HashMap::new();
        kept.insert(1, kept_rust(&mut hl, 600, 1, true));
        kept.insert(2, kept_rust(&mut hl, 600, 2, false));
        kept.insert(3, kept_rust(&mut hl, 600, 3, true));
        kept.insert(4, kept_rust(&mut hl, 5000, 4, true));
        let none = HashSet::new();
        evict(&mut kept, 1000, &none);
        let mut left: Vec<TabId> = kept.keys().copied().collect();
        left.sort();
        // Tab 1 (oldest, settled) and tab 3 go; tab 2 is unsettled; tab 4
        // is the latest, however large.
        assert_eq!(left, vec![2, 4]);
        // A newer one: tab 4 is no longer the latest and goes; tab 2's
        // 600 bytes are within the budget.
        kept.insert(5, kept_rust(&mut hl, 100, 5, true));
        evict(&mut kept, 1000, &none);
        let mut left: Vec<TabId> = kept.keys().copied().collect();
        left.sort();
        assert_eq!(left, vec![2, 5]);
        // Beyond KEEP the least recently used goes, settled or not.
        kept.insert(6, kept_rust(&mut hl, 100, 6, true));
        kept.insert(7, kept_rust(&mut hl, 100, 7, true));
        kept.insert(8, kept_rust(&mut hl, 100, 8, true));
        evict(&mut kept, usize::MAX, &none);
        assert_eq!(kept.len(), KEEP);
        assert!(!kept.contains_key(&2));
    }

    /// Tabs on screen (the split's panes) keep their analyses however
    /// large, whichever was analysed last (#570).
    #[test]
    fn shown_tabs_keep_their_analyses() {
        let mut hl = Highlighter::new();
        let mut kept = HashMap::new();
        kept.insert(1, kept_rust(&mut hl, 5000, 1, true));
        kept.insert(2, kept_rust(&mut hl, 5000, 2, true));
        kept.insert(3, kept_rust(&mut hl, 5000, 3, true));
        // Tabs 1 and 2 in a split, tab 3 analysed last (highlighted again
        // after a language change, say).
        let shown: HashSet<TabId> = [1, 2].into();
        evict(&mut kept, 0, &shown);
        assert_eq!(kept.len(), 3);
        // Tab 2 leaves the screen: it goes, the others stay.
        let shown: HashSet<TabId> = [1].into();
        evict(&mut kept, 0, &shown);
        let mut left: Vec<TabId> = kept.keys().copied().collect();
        left.sort();
        assert_eq!(left, vec![1, 3]);
        // More shown tabs than KEEP: all stay.
        for t in 4..=7 {
            kept.insert(t, kept_rust(&mut hl, 100, t, true));
        }
        let shown: HashSet<TabId> = [1, 3, 4, 5, 6].into();
        evict(&mut kept, 0, &shown);
        let mut left: Vec<TabId> = kept.keys().copied().collect();
        left.sort();
        assert_eq!(left, vec![1, 3, 4, 5, 6, 7]);
    }

    /// Typing in a large tab whose analysis was dropped: each keystroke
    /// used to cancel the from-scratch analysis, so no colours came until
    /// typing stopped. Now results come while typing, and the final one
    /// equals a fresh highlight of the final text (#570).
    #[test]
    fn typing_in_a_dropped_tab_gets_colours_while_typing() {
        let text = bench::markdown_source(64 * 1024);
        // Nothing of other tabs is kept: tab 1 is dropped once tab 2 is
        // analysed.
        let mut w = SyntaxWorker::with_budget(|| {}, 0, analyze);
        let mut rope = ropey::Rope::from_str(&text);
        let wait_seq = |w: &mut SyntaxWorker, seq: u64| {
            let t = Instant::now();
            loop {
                if let Some(h) = w.poll().into_iter().find(|h| h.seq == seq) {
                    return h;
                }
                assert!(t.elapsed() < Duration::from_secs(60), "no result");
                thread::sleep(Duration::from_millis(2));
            }
        };
        let s = w
            .submit(1, Revision(0), Lang::Markdown, rope.clone())
            .unwrap();
        wait_seq(&mut w, s);
        let s = w
            .submit(2, Revision(0), Lang::Rust, "fn x() {}".into())
            .unwrap();
        wait_seq(&mut w, s);
        // Type into tab 1 faster than it can be analysed from scratch
        // until a result for it comes in.
        let started = Instant::now();
        let mut rev = 0;
        let got = loop {
            rev += 1;
            rope.insert(rope.len_chars() / 2, "x");
            w.submit(1, Revision(rev), Lang::Markdown, rope.clone());
            thread::sleep(Duration::from_millis(5));
            if let Some(h) = w.poll().into_iter().find(|h| h.tab == 1) {
                break h;
            }
            assert!(
                started.elapsed() < Duration::from_secs(60),
                "no colours while typing ({rev} keys)"
            );
        };
        assert!(
            got.revision < Revision(rev),
            "a result while typing went on"
        );
        // The last keystroke's result equals a fresh highlight.
        rev += 1;
        rope.insert(0, "y");
        let last = w
            .submit(1, Revision(rev), Lang::Markdown, rope.clone())
            .unwrap();
        let mine = wait_seq(&mut w, last);
        let mut fresh = SyntaxWorker::start(|| {});
        let s = fresh
            .submit(9, Revision(0), Lang::Markdown, rope.clone())
            .unwrap();
        assert_eq!(mine.spans, wait_seq(&mut fresh, s).spans);
    }

    /// A tab's first analysis is interrupted by newer requests for it, as
    /// before #578: typing into a file right after opening it gives no
    /// colours until typing pauses, and holds no half-built trees
    /// (`type-4mb-rs`); only the latest text is analysed.
    #[test]
    fn typing_during_a_first_analysis_interrupts_it() {
        let text = bench::markdown_source(64 * 1024);
        // How long a first analysis takes here.
        let mut probe = SyntaxWorker::start(|| {});
        let t = Instant::now();
        probe.submit(1, Revision(0), Lang::Markdown, text.as_str().into());
        wait(&mut probe);
        let took = t.elapsed();
        // Type much faster than that, for several times as long.
        let mut w = SyntaxWorker::start(|| {});
        let mut rope = ropey::Rope::from_str(&text);
        let typing = (took * 4).max(Duration::from_millis(400));
        let started = Instant::now();
        let mut rev = 0;
        let mut got = Vec::new();
        while started.elapsed() < typing {
            rev += 1;
            rope.insert(rope.len_chars() / 2, "x");
            w.submit(1, Revision(rev), Lang::Markdown, rope.clone());
            thread::sleep(Duration::from_millis(2));
            got.extend(w.poll());
        }
        assert!(
            got.is_empty(),
            "a result while typing (first analysis {took:?}): {:?}",
            got.iter().map(|h| h.revision).collect::<Vec<_>>()
        );
        // Then the latest text, and only it, is analysed.
        let h = wait(&mut w);
        assert_eq!(h.revision, Revision(rev));
    }

    /// A Markdown document in chunks with a syntax error in the document
    /// (#680): typed into, flagged; once the error is gone and the result
    /// settled, an edit far from it is no longer flagged (#704 review).
    #[test]
    fn a_fixed_syntax_error_stops_flagging_chunked_markdown() {
        let mut hl = Highlighter::new();
        let (out, _rx) = channel();
        let go = AtomicUsize::new(0);
        let mut doc = String::new();
        let mut i = 0;
        while doc.len() < 300 * 1024 {
            doc.push_str(&format!("## Part {i}\n\nSome *text* and `code {i}`.\n\n"));
            i += 1;
        }
        let at = doc[..doc.len() / 2].rfind("## ").unwrap();
        let broken = format!("{}| `y |\n|--\n**b\n\n{}", &doc[..at], &doc[at..]);
        let first = hl.analyze(Lang::Markdown, doc.clone(), None, None).unwrap();
        assert!(first.is_chunked() && !first.may_differ_from_fresh());
        let typed = hl
            .analyze(Lang::Markdown, broken, Some(&first), None)
            .unwrap();
        assert!(
            typed.is_chunked() && typed.may_differ_from_fresh(),
            "flagged"
        );
        // The broken table deleted again: still flagged until settled.
        let fixed = hl
            .analyze(Lang::Markdown, doc.clone(), Some(&typed), None)
            .unwrap();
        assert!(fixed.may_differ_from_fresh());
        let mut kept = HashMap::from([(
            1,
            Kept {
                revision: Revision(3),
                seq: 3,
                syntax: fixed,
                folds_apply: true,
                settled: false,
                used: 1,
                sent: 0,
                chars: 0,
            },
        )]);
        // Below the size from which settling frees the trees first.
        assert!(settle(&mut hl, &mut kept, 1, &out, &go, usize::MAX, analyze).is_some());
        let k = kept.remove(&1).unwrap();
        assert!(k.settled && !k.syntax.may_differ_from_fresh());
        // A key far from where the error was: not flagged.
        let far = format!("x{doc}");
        let next = hl
            .analyze(Lang::Markdown, far, Some(&k.syntax), None)
            .unwrap();
        assert!(
            next.is_chunked() && !next.may_differ_from_fresh(),
            "not flagged"
        );
    }

    /// Settling a large file frees the incremental trees before its fresh
    /// parse, so it never holds two sets, and keeps the fresh analysis; a
    /// small file keeps its incremental trees until the fresh result is
    /// in (#578, #577).
    #[test]
    fn settling_a_large_file_holds_one_set_of_trees() {
        let mut hl = Highlighter::new();
        let (out, _rx) = channel();
        let text = "fn f() { let x = 1; }\n".repeat(200);
        let unsettled = |hl: &mut Highlighter| {
            let first = hl.analyze(Lang::Rust, text.clone(), None, None).unwrap();
            let edited = text.replacen("x = 1", "x = 2", 1);
            let syntax = hl.analyze(Lang::Rust, edited, Some(&first), None).unwrap();
            assert!(!syntax.is_fresh() && !syntax.trees_dropped());
            Kept {
                revision: Revision(2),
                seq: 2,
                syntax,
                folds_apply: true,
                settled: false,
                used: 1,
                sent: 0,
                chars: 0,
            }
        };
        // Interrupted right away: the large file's trees are already gone
        // (the next analysis parses from scratch), the small file's not.
        let stop = AtomicUsize::new(1);
        for (frees_from, dropped) in [(0, true), (usize::MAX, false)] {
            let mut kept = HashMap::from([(1, unsettled(&mut hl))]);
            assert!(settle(&mut hl, &mut kept, 1, &out, &stop, frees_from, analyze).is_some());
            let k = &kept[&1];
            assert_eq!(k.syntax.trees_dropped(), dropped, "frees from {frees_from}");
            assert!(!k.settled);
        }
        // Not interrupted: settled; the large file keeps the fresh analysis,
        // the small one its incremental one (same spans).
        let go = AtomicUsize::new(0);
        for (frees_from, fresh) in [(0, true), (usize::MAX, false)] {
            let mut kept = HashMap::from([(1, unsettled(&mut hl))]);
            assert!(settle(&mut hl, &mut kept, 1, &out, &go, frees_from, analyze).is_some());
            let k = &kept[&1];
            assert!(k.settled && !k.syntax.trees_dropped());
            assert_eq!(k.syntax.is_fresh(), fresh, "frees from {frees_from}");
        }
    }

    /// A small file whose trees had a syntax error since their last fresh
    /// parse keeps the fresh analysis when settling finds the same
    /// colours: the incremental trees can still differ where colours do
    /// not yet, and the next edit is not settled again for them (#626).
    #[test]
    fn settling_after_a_fixed_error_keeps_the_fresh_trees() {
        let mut hl = Highlighter::new();
        let (out, _rx) = channel();
        let text = "function F() { g('a'); }\n".repeat(20);
        let first = hl.analyze(Lang::Tsx, text.clone(), None, None).unwrap();
        let broken = text.replacen("'a'); }", "'a')", 1);
        let broken = hl.analyze(Lang::Tsx, broken, Some(&first), None).unwrap();
        let fixed = text.replacen("'a'", "'b'", 1);
        let syntax = hl.analyze(Lang::Tsx, fixed, Some(&broken), None).unwrap();
        assert!(syntax.may_differ_from_fresh());
        let mut kept = HashMap::from([(
            1,
            Kept {
                revision: Revision(3),
                seq: 3,
                syntax,
                folds_apply: true,
                settled: false,
                used: 1,
                sent: 0,
                chars: 0,
            },
        )]);
        let go = AtomicUsize::new(0);
        assert_eq!(
            settle(&mut hl, &mut kept, 1, &out, &go, usize::MAX, analyze),
            Some((false, text.len())),
            "same colours: nothing sent"
        );
        let k = &kept[&1];
        assert!(k.settled && k.syntax.is_fresh());
        assert!(!k.syntax.may_differ_from_fresh());
    }

    /// Closing a tab stops the from-scratch analysis of its dropped
    /// analysis, which its own requests do not interrupt: no result comes
    /// for it (#576 review of #578).
    #[test]
    fn closing_a_tab_stops_its_fresh_analysis() {
        /// How often an analysis of the edit started.
        static STARTS: AtomicUsize = AtomicUsize::new(0);
        /// The analysis, but one of a text starting with `x` (the edit)
        /// holds until it is cancelled (at most 60 s), so it cannot end
        /// before the tab is closed however slow the machine (#640).
        fn held(
            h: &mut Highlighter,
            lang: Language,
            text: String,
            prev: Option<&mut Syntax>,
            cancel: &AtomicUsize,
        ) -> Result<Syntax, HighlightError> {
            if text.starts_with('x') {
                STARTS.fetch_add(1, Ordering::AcqRel);
                let t = Instant::now();
                while cancel.load(Ordering::Acquire) == 0 && t.elapsed() < Duration::from_secs(60) {
                    thread::sleep(Duration::from_millis(1));
                }
            }
            analyze(h, lang, text, prev, cancel)
        }
        let text = bench::markdown_source(256 * 1024);
        // Tab 1 analysed, then dropped once tab 2 is (no budget).
        let mut w = SyntaxWorker::with_budget(|| {}, 0, held);
        // Every result until the one numbered `seq`.
        let until_seq = |w: &mut SyntaxWorker, seq: u64| {
            let t = Instant::now();
            let mut got = Vec::new();
            while !got.iter().any(|h: &Highlighted| h.seq == seq) {
                assert!(t.elapsed() < Duration::from_secs(60), "no result");
                got.extend(w.poll());
                thread::sleep(Duration::from_millis(2));
            }
            got
        };
        let s = w
            .submit(1, Revision(0), Lang::Markdown, text.as_str().into())
            .unwrap();
        until_seq(&mut w, s);
        let s = w
            .submit(2, Revision(0), Lang::Rust, "fn x() {}".into())
            .unwrap();
        until_seq(&mut w, s);
        // An edit in tab 1: analysed from scratch, not interruptible by
        // tab 1's own requests.
        let edited = format!("x{text}");
        w.submit(1, Revision(1), Lang::Markdown, edited.as_str().into());
        let t = Instant::now();
        while w.fresh.load(Ordering::Acquire) != 2 {
            assert!(t.elapsed() < Duration::from_secs(60), "analysis started");
            thread::sleep(Duration::from_micros(100));
        }
        w.forget(1);
        // Only the cancel can end it.
        while w.fresh.load(Ordering::Acquire) != 0 {
            assert!(t.elapsed() < Duration::from_secs(60), "analysis ended");
            thread::sleep(Duration::from_micros(100));
        }
        // Not taken up again: the worker reads the close before it picks
        // its next request, and a later one for tab 2 is answered; were
        // tab 1's taken up again, it would have started (and hold).
        let s = w
            .submit(2, Revision(1), Lang::Rust, "fn y() {}".into())
            .unwrap();
        let got = until_seq(&mut w, s);
        assert_eq!(STARTS.load(Ordering::Acquire), 1, "analysed again");
        assert!(
            got.iter().all(|h| h.tab != 1),
            "a result for the closed tab"
        );
    }

    /// Counts the wakes a worker gives.
    fn counter() -> (Arc<AtomicUsize>, impl Fn() + Send + 'static) {
        let woken = Arc::new(AtomicUsize::new(0));
        let w = woken.clone();
        (woken, move || {
            w.fetch_add(1, Ordering::SeqCst);
        })
    }

    fn until(what: &str, mut done: impl FnMut() -> bool) {
        let t = Instant::now();
        while !done() {
            assert!(t.elapsed() < Duration::from_secs(10), "waited for {what}");
            thread::sleep(Duration::from_millis(5));
        }
    }

    /// Each result wakes the window once; a fresh result needs no
    /// settling, so nothing more comes (#512).
    #[test]
    fn a_result_wakes_the_window_once() {
        let (woken, wake) = counter();
        let mut w = SyntaxWorker::start(wake);
        let seq = w.submit(1, Revision(1), Lang::Rust, "fn x() {}".into());
        let h = wait(&mut w);
        assert_eq!(Some(h.seq), seq);
        until("the wake", || woken.load(Ordering::SeqCst) == 1);
        thread::sleep(SETTLE_AFTER * 2);
        assert_eq!(woken.load(Ordering::SeqCst), 1);
        assert!(w.poll().is_empty());
    }

    /// A failed highlight answers its request with no spans, so the tab
    /// shows plain text instead of waiting, and wakes the window (#512).
    #[test]
    fn a_failed_highlight_sends_an_empty_result() {
        let (woken, wake) = counter();
        let mut w = SyntaxWorker::start_with(wake, |_, _, _, _, _| {
            Err(HighlightError::Failed("test".into()))
        });
        let seq = w.submit(3, Revision(2), Lang::Rust, "fn x() {}".into());
        let h = wait(&mut w);
        assert_eq!((h.tab, h.revision, Some(h.seq)), (3, Revision(2), seq));
        assert!(h.spans.is_empty() && h.folds.is_none());
        until("the wake", || woken.load(Ordering::SeqCst) == 1);
        assert!(!w.stopped());
    }

    /// A worker that panics wakes the window as it ends; from then on it
    /// counts as stopped and takes no requests (#512).
    #[test]
    fn a_panicked_worker_wakes_once_and_takes_no_more_requests() {
        let (woken, wake) = counter();
        let mut w =
            SyntaxWorker::start_with(wake, |_, _, _, _, _| panic!("test: highlighter panics"));
        assert!(
            w.submit(1, Revision(1), Lang::Rust, "fn x() {}".into())
                .is_some()
        );
        until("the wake", || woken.load(Ordering::SeqCst) == 1);
        assert!(w.poll().is_empty());
        assert!(w.stopped());
        assert_eq!(
            w.submit(1, Revision(2), Lang::Rust, "fn y() {}".into()),
            None
        );
        assert_eq!(woken.load(Ordering::SeqCst), 1);
    }

    /// Typing in a document grows no text buffer: the first texts have
    /// room for the keys after them, so the worker goes on with the two it
    /// made first. Exact ones grew at the next key; in a large document
    /// they moved to a new block, and macOS kept the old one's pages
    /// (#821).
    #[test]
    fn typing_grows_no_text_buffer() {
        static ROOM: std::sync::Mutex<Vec<usize>> = std::sync::Mutex::new(Vec::new());
        let mut w = SyntaxWorker::start_with(
            || {},
            |highlighter, lang, text, prev, cancel| {
                ROOM.lock().unwrap().push(text.capacity());
                analyze(highlighter, lang, text, prev, cancel)
            },
        );
        let mut text = "{\n\"a\": 1\n}\n".repeat(1000);
        for r in 1..=8 {
            w.submit(1, Revision(r), Lang::Json, text.as_str().into());
            assert_eq!(wait(&mut w).revision, Revision(r));
            text.push(' ');
        }
        let room = ROOM.lock().unwrap().clone();
        assert_eq!(room.len(), 8);
        for (i, room_now) in room.iter().enumerate() {
            assert_eq!(*room_now, room[i % 2], "text {i} grew its buffer");
        }
    }

    /// Large files settle after longer pauses: ordinary typing pauses no
    /// longer cost a fresh analysis each (#577).
    #[test]
    fn large_files_settle_after_longer_pauses() {
        assert_eq!(settle_delay(10 * 1024), SETTLE_AFTER);
        assert_eq!(settle_delay(150 * 1024), SETTLE_AFTER);
        assert_eq!(settle_delay(1 << 20), Duration::from_secs(2));
        assert_eq!(settle_delay(2 << 20), Duration::from_secs(4));
        assert_eq!(settle_delay(8 << 20), Duration::from_secs(10));
    }

    /// Spans are 12 bytes (char offsets as `u32`), so a large file's
    /// highlights take half of what `usize` ranges did (#570).
    #[test]
    fn char_spans_are_compact() {
        assert_eq!(std::mem::size_of::<CharSpan>(), 12);
        let text = "ä fn";
        let spans = to_char_spans(
            text,
            &[Span {
                range: 3..5,
                style: Style::Keyword,
            }],
        );
        assert_eq!(spans[0].range, 2..4);
        assert_eq!((spans[0].start(), spans[0].end()), (2, 4));
    }

    #[test]
    fn folds_come_with_spans() {
        let mut w = SyntaxWorker::start(|| {});
        w.submit(1, Revision(1), Lang::Json, "{\n}\n".into());
        assert_eq!(wait(&mut w).folds, Some(vec![]), "nothing to hide");
        w.submit(
            1,
            Revision(2),
            Lang::Json,
            "{\n  \"a\": 1,\n  \"b\": 2\n}\n".into(),
        );
        assert_eq!(
            wait(&mut w).folds.as_deref(),
            Some(std::slice::from_ref(&(0..3)))
        );
        // A lone CR is a line break for the editor but not for Tree-sitter.
        w.submit(
            1,
            Revision(3),
            Lang::Json,
            "{\r  \"a\": 1,\n  \"b\": 2\n}\n".into(),
        );
        assert_eq!(wait(&mut w).folds, None);
    }

    fn fresh(lang: Lang, text: &str) -> Vec<CharSpan> {
        let spans = Highlighter::new()
            .highlight(lang, text.as_bytes(), None)
            .unwrap();
        to_char_spans(text, &spans)
    }

    /// The last result for `rev` once the worker has settled it.
    fn settled(worker: &mut SyntaxWorker, rev: Revision) -> Highlighted {
        let mut last = None;
        let t = Instant::now();
        while t.elapsed() < SETTLE_AFTER * 3 || last.is_none() {
            for h in worker.poll() {
                if h.revision == rev {
                    last = Some(h);
                }
            }
            assert!(t.elapsed() < Duration::from_secs(10), "no result");
            thread::sleep(Duration::from_millis(5));
        }
        last.unwrap()
    }

    #[test]
    fn edits_update_incrementally_and_match_a_fresh_highlight() {
        let mut w = SyntaxWorker::start(|| {});
        let base = "fn a() -> u32 { 1 }\n// c\nstruct S { x: String }\n".repeat(50);
        let mut rope = ropey::Rope::from_str(&base);
        w.submit(1, Revision(1), Lang::Rust, rope.clone());
        wait(&mut w);
        // Typing that passes through invalid code (`"` opens a string),
        // then deleting it again.
        let at = rope.line_to_char(20);
        let mut rev = 1;
        for (insert, text) in [(true, "let"), (true, " \""), (false, ""), (true, "ä")] {
            rev += 1;
            if insert {
                rope.insert(at, text);
            } else {
                rope.remove(at + 3..at + 5);
            }
            w.submit(1, Revision(rev), Lang::Rust, rope.clone());
            let h = settled(&mut w, Revision(rev));
            assert_eq!(h.spans, fresh(Lang::Rust, &rope.to_string()), "rev {rev}");
        }
        // A closed tab's state is dropped; highlighting it again works.
        w.forget(1);
        w.submit(1, Revision(rev + 1), Lang::Rust, rope.clone());
        assert_eq!(wait(&mut w).spans, fresh(Lang::Rust, &rope.to_string()));
    }

    /// What the window holds for a tab: the result its spans came from,
    /// the spans and the folds.
    type Held = (u64, Vec<CharSpan>, Option<Vec<Range<usize>>>);

    /// [`Held`] after taking each result in order, as the window does:
    /// all of them, or a patch of the spans held and maybe the same folds.
    /// Waits for the result of `rev`; whether it was a patch, and whether
    /// its folds were the same.
    fn take_until(w: &mut SyntaxWorker, rev: Revision, held: &mut Held) -> (bool, bool) {
        let t = Instant::now();
        loop {
            for h in w.poll() {
                let patched = match h.patch {
                    Some(p) => {
                        assert_eq!(p.base, held.0, "a patch of the spans held");
                        assert!(p.apply(&mut held.1, h.spans));
                        true
                    }
                    None => {
                        assert!(!h.folds_same, "same folds only with a patch");
                        held.1 = h.spans;
                        false
                    }
                };
                if h.folds_same {
                    assert!(h.folds.is_none());
                } else {
                    held.2 = h.folds;
                }
                held.0 = h.id;
                if h.revision == rev {
                    return (patched, h.folds_same);
                }
            }
            assert!(t.elapsed() < Duration::from_secs(20), "no result");
            thread::sleep(Duration::from_millis(2));
        }
    }

    /// Typing sends the window a patch of the spans it holds, and no copy
    /// of unchanged folds, not all of a large document's (#821); what it
    /// holds then equals the whole lists sent without that: Rust (one
    /// tree) and a Markdown document in chunks, with multi-byte chars
    /// before and after the edits, line breaks and deletions.
    #[test]
    fn typing_sends_patches_of_the_spans_held() {
        let rust = "/// ä 😀\nfn a() -> u32 {\n    1\n} // c\nstruct S { x: String }\n".repeat(200);
        let md = "# Hä 😀\n\nSome *emphasis* and `code` ü.\n\n- item\n- two\n\n```rust\nfn f() {}\n```\n\n"
            .repeat(300 * 1024 / 75);
        for (lang, text) in [(Lang::Rust, rust), (Lang::Markdown, md)] {
            let mut w = SyntaxWorker::start(|| {});
            let mut whole = SyntaxWorker::start(|| {});
            let mut rope = ropey::Rope::from_str(&text);
            let (mut held, mut reference): (Held, Held) = Default::default();
            w.submit_from(1, Revision(0), lang, rope.clone(), None);
            whole.submit(1, Revision(0), lang, rope.clone());
            assert_eq!(take_until(&mut w, Revision(0), &mut held), (false, false));
            take_until(&mut whole, Revision(0), &mut reference);
            let mut rng = 0x9e37_79b9_7f4a_7c15_u64;
            let (mut patches, mut same) = (0, 0);
            for rev in 1..=40 {
                rng ^= rng << 13;
                rng ^= rng >> 7;
                rng ^= rng << 17;
                let at = (rng >> 8) as usize % rope.len_chars();
                let typed = ["a", "ä", "😀", "\n", "# ", "`", " *x* ", "\n\n"];
                if rng.is_multiple_of(5) {
                    let end = (at + 1 + (rng >> 40) as usize % 3).min(rope.len_chars());
                    rope.remove(at..end);
                } else {
                    rope.insert(at, typed[(rng >> 32) as usize % typed.len()]);
                }
                let rev = Revision(rev);
                w.submit_from(1, rev, lang, rope.clone(), Some((held.0, true)));
                whole.submit(1, rev, lang, rope.clone());
                let (patched, folds_same) = take_until(&mut w, rev, &mut held);
                patches += usize::from(patched);
                same += usize::from(folds_same);
                assert_eq!(take_until(&mut whole, rev, &mut reference), (false, false));
                assert_eq!(held.1, reference.1, "{lang:?} {rev:?}");
                assert_eq!(held.2, reference.2, "{lang:?} {rev:?}");
            }
            assert!(patches >= 35, "{lang:?}: {patches} patches");
            assert!(same >= 10, "{lang:?}: {same} with the same folds");
        }
    }

    /// A large Markdown document in chunks is settled where it may differ
    /// (#577): a comment opened at the top of a large fenced block is
    /// highlighted only around the edit at first (#693), and the settled
    /// result, analysing the block again, has the colours of a fresh one.
    #[test]
    fn a_large_markdown_document_settles_its_large_block() {
        let mut w = SyntaxWorker::start(|| {});
        let mut doc = String::new();
        let mut i = 0;
        while doc.len() < 200 << 10 {
            doc.push_str(&format!("## Part {i}\n\nSome *text* and `code {i}`.\n\n"));
            i += 1;
        }
        doc.push_str("```rust\n");
        while doc.len() < 300 << 10 {
            doc.push_str(&format!("fn f{i}(x: u32) -> u32 {{ x + {i} }}\n"));
            i += 1;
        }
        doc.push_str("```\n\nThe end.\n");
        let mut rope = ropey::Rope::from_str(&doc);
        w.submit(1, Revision(1), Lang::Markdown, rope.clone());
        wait(&mut w);
        let at = rope.byte_to_char(doc.find("```rust\n").unwrap() + 8);
        rope.insert(at, "/* ");
        w.submit(1, Revision(2), Lang::Markdown, rope.clone());
        // The first result and the settled one, however late this polls.
        let mut got = Vec::new();
        let t = Instant::now();
        while got.len() < 2 {
            got.extend(w.poll().into_iter().filter(|h| h.revision == Revision(2)));
            assert!(t.elapsed() < Duration::from_secs(10), "no settled result");
            thread::sleep(Duration::from_millis(5));
        }
        let fresh = fresh(Lang::Markdown, &rope.to_string());
        assert_ne!(got[0].spans, fresh, "highlighted around the edit first");
        assert_eq!(got[1].spans, fresh);
        // The same edit settles in parts: the block, not the document.
        let mut hl = Highlighter::new();
        let s0 = hl.analyze(Lang::Markdown, doc, None, None).unwrap();
        let mut s1 = hl
            .analyze(Lang::Markdown, rope.to_string(), Some(&s0), None)
            .unwrap();
        assert!(s1.may_differ_from_fresh());
        let parts = hl
            .settle_parts(&mut s1, false, None)
            .unwrap()
            .expect("settled in parts");
        assert!(parts.rehighlighted().len() < rope.len_bytes() / 2);
        assert_eq!(to_char_spans(parts.text(), parts.spans()), fresh);
    }

    #[test]
    fn latest_submission_wins() {
        let mut w = SyntaxWorker::start(|| {});
        let big = "fn f() {}\n".repeat(20_000);
        w.submit(1, Revision(1), Lang::Rust, ropey::Rope::from_str(&big));
        w.submit(1, Revision(2), Lang::Rust, "fn g() {}".into());
        let t = Instant::now();
        let mut last = None;
        while t.elapsed() < Duration::from_secs(10) {
            for h in w.poll() {
                last = Some(h.revision);
            }
            if last == Some(Revision(2)) {
                break;
            }
            thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(last, Some(Revision(2)));
    }
}

/// Typing latency in large files: time from submitting a one-character
/// edit to its highlight result. Release build:
/// `cargo test --release -p text3-app --lib -- --ignored --nocapture bench_`
#[cfg(test)]
mod bench {
    use super::*;
    use std::time::{Duration, Instant};
    use text3_language::Lang;

    /// About `bytes` of varied Rust source.
    pub(crate) fn rust_source(bytes: usize) -> String {
        let mut s =
            String::from("//! Synthetic benchmark source.\nuse std::collections::HashMap;\n\n");
        let mut i = 0usize;
        while s.len() < bytes {
            s.push_str(&format!(
                "/// Item {i}.\n#[derive(Debug, Clone)]\npub struct Item{i} {{\n    name: String,\n    count: u32,\n}}\n\nimpl Item{i} {{\n    pub fn new(name: &str) -> Self {{\n        let mut m: HashMap<&str, u32> = HashMap::new();\n        m.insert(\"k{i}\", {i});\n        // Count the entries.\n        Self {{ name: format!(\"{{name}}-{i}\"), count: m.len() as u32 + 0x{i:x} }}\n    }}\n}}\n\n"
            ));
            i += 1;
        }
        s
    }

    pub(crate) fn json_source(bytes: usize) -> String {
        let mut s = String::from("{\n  \"items\": [\n");
        let mut i = 0usize;
        while s.len() < bytes {
            s.push_str(&format!(
                "    {{\"id\": {i}, \"name\": \"item {i}\", \"ok\": {}, \"tags\": [\"a\", \"b\"], \"ratio\": {i}.5, \"next\": null}},\n",
                i.is_multiple_of(2)
            ));
            i += 1;
        }
        s.push_str("    {}\n  ]\n}\n");
        s
    }

    pub(crate) fn markdown_source(bytes: usize) -> String {
        let mut s = String::new();
        let mut i = 0usize;
        while s.len() < bytes {
            s.push_str(&format!(
                "# Section {i}\n\nSome *emphasis*, **strong** and `code {i}` with a [link](https://example.com/{i}).\n\n- item one\n- item two\n\n```rust\nfn f{i}() -> u32 {{ {i} }}\n```\n\n> A quote.\n\n"
            ));
            i += 1;
        }
        s
    }

    pub(crate) fn html_source(bytes: usize) -> String {
        let mut s =
            String::from("<!DOCTYPE html>\n<html>\n<head><title>Bench</title></head>\n<body>\n");
        let mut i = 0usize;
        while s.len() < bytes {
            s.push_str(&format!(
                "<section id=\"s{i}\" class=\"item\">\n  <h2>Item {i}</h2>\n  <p>Some <b>bold</b> text &amp; a <a href=\"/x/{i}\">link</a>.</p>\n  <script>\n    const n{i} = {i};\n    function f{i}(x) {{ return `v${{x}}` + n{i}; }}\n  </script>\n  <style>\n    .item > h2 {{ color: #{:03x}; margin: 0 1px; }}\n  </style>\n  <!-- comment {i} -->\n</section>\n",
                i % 4096
            ));
            i += 1;
        }
        s.push_str("</body>\n</html>\n");
        s
    }

    pub(crate) fn php_source(bytes: usize) -> String {
        let mut s = String::from("<!DOCTYPE html>\n<html>\n<body>\n");
        let mut i = 0usize;
        while s.len() < bytes {
            s.push_str(&format!(
                "<div class=\"row\" id=\"r{i}\">\n  <p>Row {i}: <?php echo htmlspecialchars($rows[{i}]); ?></p>\n<?php\n/** Doc {i}. */\nfunction row{i}(array $a): string {{\n    $x = $a['k{i}'] ?? 0; // note\n    return sprintf('%d', $x + {i});\n}}\n?>\n  <script>let r{i} = {i};</script>\n</div>\n"
            ));
            i += 1;
        }
        s.push_str("</body>\n</html>\n");
        s
    }

    fn python_source(bytes: usize) -> String {
        let mut s = String::from("import os\n\n");
        let mut i = 0usize;
        while s.len() < bytes {
            s.push_str(&format!(
                "class Item{i}:\n    \"\"\"Item {i}.\"\"\"\n\n    def __init__(self, name):\n        self.name = f\"{{name}}-{i}\"  # note\n        self.count = len(os.sep) + {i}\n\n"
            ));
            i += 1;
        }
        s
    }

    fn powershell_source(bytes: usize) -> String {
        let mut s = String::new();
        let mut i = 0usize;
        while s.len() < bytes {
            s.push_str(&format!(
                "# Item {i}\nfunction Get-Item{i} {{\n    param($x)\n    if ($x -eq {i}) {{ Write-Output \"v{i}\" }}\n}}\n\n"
            ));
            i += 1;
        }
        s
    }

    fn tsx_source(bytes: usize) -> String {
        let mut s = String::new();
        let mut i = 0usize;
        while s.len() < bytes {
            s.push_str(&format!(
                "// c\nexport function A{i}(p: Props) {{\n  return <div className=\"x\">{{p.name}}</div>;\n}}\n\n"
            ));
            i += 1;
        }
        s
    }

    fn wait_for(w: &mut SyntaxWorker, rev: Revision) -> Highlighted {
        let t = Instant::now();
        loop {
            for h in w.poll() {
                if h.revision == rev {
                    return h;
                }
            }
            assert!(t.elapsed() < Duration::from_secs(60), "no result");
            thread::sleep(Duration::from_micros(200));
        }
    }

    fn run(name: &str, lang: Lang, text: &str) {
        let mut w = SyntaxWorker::start(|| {});
        let mut rope = ropey::Rope::from_str(text);
        let t = Instant::now();
        w.submit(1, Revision(0), lang, rope.clone());
        // As the window asks, holding the spans and folds of the last
        // result (a patch then comes back, #821).
        let mut have = wait_for(&mut w, Revision(0)).id;
        let first = t.elapsed();
        let mid = rope.len_chars() / 2;
        let mut times = Vec::new();
        for i in 1..=30u64 {
            // Alternate typing a character and deleting it again.
            if !i.is_multiple_of(2) {
                rope.insert(mid, "x");
            } else {
                rope.remove(mid..mid + 1);
            }
            let t = Instant::now();
            w.submit_from(1, Revision(i), lang, rope.clone(), Some((have, true)));
            have = wait_for(&mut w, Revision(i)).id;
            times.push(t.elapsed());
        }
        // A keystroke after a pause, once the worker has settled.
        thread::sleep(SETTLE_AFTER * 4);
        if let Some(h) = w.poll().pop() {
            have = h.id;
        }
        rope.insert(mid, "y");
        let t = Instant::now();
        w.submit_from(1, Revision(31), lang, rope.clone(), Some((have, true)));
        wait_for(&mut w, Revision(31));
        let paused = t.elapsed();
        times.sort();
        let ms = |d: Duration| d.as_secs_f64() * 1000.0;
        println!(
            "{name}: {} KB, first {:.1} ms, edit median {:.2} ms, p95 {:.2} ms, max {:.2} ms (n={}), after a pause {:.2} ms",
            text.len() / 1024,
            ms(first),
            ms(times[times.len() / 2]),
            ms(times[times.len() * 95 / 100]),
            ms(times[times.len() - 1]),
            times.len(),
            ms(paused)
        );
    }

    /// CPU time of this process in seconds (`ps`, 10 ms steps).
    fn cpu_secs() -> f64 {
        let out = std::process::Command::new("/bin/ps")
            .args(["-o", "time=", "-p", &std::process::id().to_string()])
            .output()
            .unwrap();
        // "[[dd-]hh:]mm:ss.cc"
        let t = String::from_utf8_lossy(&out.stdout).trim().to_owned();
        t.split(':').fold(0.0, |acc, part| {
            acc * 60.0 + part.parse::<f64>().unwrap_or(0.0)
        })
    }

    /// CPU spent while typing pauses (#577): keystrokes 100 ms apart, each
    /// waited for, then a pause; the CPU used during the pause (the worker
    /// settling). Five letters typed, or (`typo`) a `(` typed at the start
    /// of a line and deleted twice: a syntax error made and fixed (#626).
    /// `cargo test --release -p text3-app --lib -- --ignored --nocapture
    /// bench_settle_cpu`
    #[test]
    #[ignore = "benchmark; run in release"]
    fn bench_settle_cpu() {
        let cases: [(&str, Lang, String, bool); 9] = [
            (
                "markdown 2 MiB",
                Lang::Markdown,
                markdown_source(2 << 20),
                false,
            ),
            (
                "markdown 256 KiB",
                Lang::Markdown,
                markdown_source(256 << 10),
                false,
            ),
            ("rust 1 MiB", Lang::Rust, rust_source(1 << 20), false),
            ("rust 1 MiB, typo", Lang::Rust, rust_source(1 << 20), true),
            (
                "python 512 KiB",
                Lang::Python,
                python_source(512 << 10),
                false,
            ),
            (
                "python 512 KiB, typo",
                Lang::Python,
                python_source(512 << 10),
                true,
            ),
            (
                "powershell 512 KiB",
                Lang::PowerShell,
                powershell_source(512 << 10),
                false,
            ),
            (
                "powershell 512 KiB, typo",
                Lang::PowerShell,
                powershell_source(512 << 10),
                true,
            ),
            ("tsx 512 KiB, typo", Lang::Tsx, tsx_source(512 << 10), true),
        ];
        for (name, lang, text, typo) in cases {
            let mut w = SyntaxWorker::start(|| {});
            let mut rope = ropey::Rope::from_str(&text);
            w.submit(1, Revision(0), lang, rope.clone());
            wait_for(&mut w, Revision(0));
            let mut rev = 0u64;
            let mut line = format!("{name}:");
            let line_start = rope.line_to_char(rope.char_to_line(rope.len_chars() / 2));
            for pause in [1.0f64, 3.0, 6.0] {
                for k in 0..if typo { 4 } else { 5 } {
                    rev += 1;
                    if !typo {
                        rope.insert(rope.len_chars() / 2, "x");
                    } else if k % 2 == 0 {
                        rope.insert(line_start, "(");
                    } else {
                        rope.remove(line_start..line_start + 1);
                    }
                    w.submit(1, Revision(rev), lang, rope.clone());
                    wait_for(&mut w, Revision(rev));
                    thread::sleep(Duration::from_millis(100));
                }
                let c0 = cpu_secs();
                thread::sleep(Duration::from_secs_f64(pause));
                let used = cpu_secs() - c0;
                let _ = w.poll();
                line.push_str(&format!(" pause {pause:.0} s: {:.0} ms CPU,", used * 1e3));
            }
            println!("{}", line.trim_end_matches(','));
        }
    }

    #[test]
    #[ignore = "benchmark; run in release"]
    fn bench_one_char_edit() {
        run("rust", Lang::Rust, &rust_source(1024 * 1024));
        run("json", Lang::Json, &json_source(512 * 1024));
        run("markdown", Lang::Markdown, &markdown_source(512 * 1024));
        run("markdown", Lang::Markdown, &markdown_source(2 << 20));
        run("html", Lang::Html, &html_source(512 * 1024));
        run("php", Lang::Php, &php_source(512 * 1024));
    }
}
