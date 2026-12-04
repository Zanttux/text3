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
//! again from scratch and sends that result under the same revision if it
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

use std::collections::HashMap;
use std::ops::Range;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, TryRecvError, channel};
use std::thread;
use std::time::Duration;

use text3_core::Revision;
use text3_language::{HighlightError, Highlighter, Language, Span, Style, Syntax};

use crate::workspace::TabId;

/// Documents larger than this are not highlighted (plain text).
pub const MAX_BYTES: usize = 8 * 1024 * 1024;

/// Analyses kept for incremental updates, least recently used dropped.
const KEEP: usize = 4;

/// Idle time after which incremental results are replaced by fresh ones.
pub const SETTLE_AFTER: Duration = Duration::from_millis(300);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CharSpan {
    pub range: Range<usize>,
    pub style: Style,
}

#[derive(Debug)]
struct Request {
    tab: TabId,
    revision: Revision,
    seq: u64,
    lang: Language,
    /// Converted to a string on the worker thread.
    rope: ropey::Rope,
}

#[derive(Debug)]
enum Msg {
    Highlight(Request),
    /// The tab closed: drop what the worker keeps for it.
    Forget(TabId),
}

#[derive(Debug)]
pub struct Highlighted {
    pub tab: TabId,
    pub revision: Revision,
    /// The sequence number [`SyntaxWorker::submit`] gave the request.
    pub seq: u64,
    pub spans: Vec<CharSpan>,
    /// Fold ranges in document lines (see
    /// [`text3_language::Highlighter::folds`]), or `None` when the syntax
    /// tree cannot provide them and indentation folding applies.
    pub folds: Option<Vec<Range<usize>>>,
}

/// How the worker analyses a document: [`Highlighter::analyze`], or a
/// stand-in in tests ([`SyntaxWorker::start_with`]).
pub type Analyze = fn(
    &mut Highlighter,
    Language,
    String,
    Option<&Syntax>,
    &AtomicUsize,
) -> Result<Syntax, HighlightError>;

fn analyze(
    highlighter: &mut Highlighter,
    lang: Language,
    text: String,
    prev: Option<&Syntax>,
    cancel: &AtomicUsize,
) -> Result<Syntax, HighlightError> {
    highlighter.analyze(lang, text, prev, Some(cancel))
}

/// Calls the wake function when the worker thread ends, also by a panic
/// (after the thread's channels are closed, so the woken frame sees that).
struct WakeOnExit<'a>(&'a dyn Fn());

impl Drop for WakeOnExit<'_> {
    fn drop(&mut self) {
        (self.0)();
    }
}

#[derive(Debug)]
pub struct SyntaxWorker {
    tx: Sender<Msg>,
    rx: Receiver<Highlighted>,
    cancel: Arc<AtomicUsize>,
    /// The last sequence number given out.
    seq: u64,
    /// The worker thread failed to start or has ended: no result comes.
    stopped: bool,
}

impl SyntaxWorker {
    /// Start the worker thread. It calls `wake` after each result it
    /// sends and when it ends: the window's repaint, so that a frame
    /// takes the result.
    pub fn start(wake: impl Fn() + Send + 'static) -> Self {
        Self::start_with(wake, analyze)
    }

    /// [`Self::start`] with another analysis (tests: one that fails,
    /// panics or differs when settled).
    #[doc(hidden)]
    pub fn start_with(wake: impl Fn() + Send + 'static, analyze: Analyze) -> Self {
        let (tx, jobs) = channel::<Msg>();
        let (out, rx) = channel();
        let cancel = Arc::new(AtomicUsize::new(0));
        let flag = cancel.clone();
        let spawned = thread::Builder::new()
            .name("text3-syntax".into())
            .spawn(move || {
                let _exit = WakeOnExit(&wake);
                run(jobs, out, &flag, &wake, analyze);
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
            seq: 0,
            stopped,
        }
    }

    /// Queue a snapshot for highlighting; cancels work in progress.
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
        if rope.len_bytes() > MAX_BYTES || self.stopped {
            return None;
        }
        self.seq += 1;
        self.cancel.store(1, Ordering::Relaxed);
        let sent = self.tx.send(Msg::Highlight(Request {
            tab,
            revision,
            seq: self.seq,
            lang: lang.into(),
            rope,
        }));
        if sent.is_err() {
            self.stopped = true;
            return None;
        }
        Some(self.seq)
    }

    /// Forget a closed tab's syntax state.
    pub fn forget(&self, tab: TabId) {
        let _ = self.tx.send(Msg::Forget(tab));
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
}

fn run(
    jobs: Receiver<Msg>,
    out: Sender<Highlighted>,
    cancel: &AtomicUsize,
    wake: &dyn Fn(),
    analyze: Analyze,
) {
    let mut highlighter = Highlighter::new();
    // Latest pending request per tab, so bursts of edits collapse.
    let mut pending: HashMap<TabId, Request> = HashMap::new();
    let mut kept: HashMap<TabId, Kept> = HashMap::new();
    let mut clock = 0u64;
    let take = |msg: Msg,
                pending: &mut HashMap<TabId, Request>,
                kept: &mut HashMap<TabId, Kept>| {
        match msg {
            Msg::Highlight(r) => {
                pending.insert(r.tab, r);
            }
            Msg::Forget(tab) => {
                pending.remove(&tab);
                kept.remove(&tab);
            }
        }
    };
    loop {
        loop {
            match jobs.try_recv() {
                Ok(m) => take(m, &mut pending, &mut kept),
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => return,
            }
        }
        if pending.is_empty() {
            // Idle: wait for work; after a pause, settle an incremental
            // result.
            let unsettled = kept
                .iter()
                .filter(|(_, k)| !k.settled)
                .max_by_key(|(_, k)| k.used)
                .map(|(&tab, _)| tab);
            let Some(tab) = unsettled else {
                match jobs.recv() {
                    Ok(m) => take(m, &mut pending, &mut kept),
                    Err(_) => return,
                }
                continue;
            };
            match jobs.recv_timeout(SETTLE_AFTER) {
                Ok(m) => take(m, &mut pending, &mut kept),
                Err(RecvTimeoutError::Timeout) => {
                    cancel.store(0, Ordering::Relaxed);
                    match settle(&mut highlighter, &mut kept, tab, &out, cancel, analyze) {
                        Some(true) => wake(),
                        Some(false) => {}
                        None => return,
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
        cancel.store(0, Ordering::Relaxed);
        let prev = kept.get(&req.tab).map(|k| &k.syntax);
        match analyze(
            &mut highlighter,
            req.lang.clone(),
            req.rope.to_string(),
            prev,
            cancel,
        ) {
            Ok(syntax) => {
                // Tree-sitter counts lines by `\n` only; skip syntax folds
                // when the document also breaks lines elsewhere (lone
                // `\r`, Unicode separators).
                let folds_apply = req.rope.len_lines() == line_count(syntax.text());
                let result = Highlighted {
                    tab: req.tab,
                    revision: req.revision,
                    seq: req.seq,
                    spans: to_char_spans(syntax.text(), syntax.spans()),
                    folds: folds_apply.then(|| syntax.folds().to_vec()),
                };
                if out.send(result).is_err() {
                    return;
                }
                wake();
                clock += 1;
                kept.insert(
                    req.tab,
                    Kept {
                        revision: req.revision,
                        seq: req.seq,
                        settled: syntax.is_fresh(),
                        syntax,
                        folds_apply,
                        used: clock,
                    },
                );
                while kept.len() > KEEP {
                    let Some(oldest) = kept.iter().min_by_key(|(_, k)| k.used).map(|(&t, _)| t)
                    else {
                        break;
                    };
                    kept.remove(&oldest);
                }
            }
            // Interrupted by a newer submission: retry unless superseded.
            Err(HighlightError::Cancelled) => {
                pending.entry(req.tab).or_insert(req);
            }
            // An empty result: the tab shows plain text (and folds by
            // indentation) instead of waiting for one that never comes.
            Err(HighlightError::Failed(e)) => {
                eprintln!("text3: highlighting failed: {e}");
                kept.remove(&req.tab);
                let result = Highlighted {
                    tab: req.tab,
                    revision: req.revision,
                    seq: req.seq,
                    spans: Vec::new(),
                    folds: None,
                };
                if out.send(result).is_err() {
                    return;
                }
                wake();
            }
        }
    }
}

/// Analyse `tab`'s kept text from scratch and send the result if it
/// differs from the incremental one. Returns `None` when the receiving
/// side is gone, else whether a result was sent.
fn settle(
    highlighter: &mut Highlighter,
    kept: &mut HashMap<TabId, Kept>,
    tab: TabId,
    out: &Sender<Highlighted>,
    cancel: &AtomicUsize,
    analyze: Analyze,
) -> Option<bool> {
    let Some(k) = kept.get_mut(&tab) else {
        return Some(false);
    };
    let lang = k.syntax.lang().clone();
    let mut sent = false;
    match analyze(highlighter, lang, k.syntax.text().to_owned(), None, cancel) {
        Ok(fresh) => {
            if fresh.spans() != k.syntax.spans() || fresh.folds() != k.syntax.folds() {
                let result = Highlighted {
                    tab,
                    revision: k.revision,
                    seq: k.seq,
                    spans: to_char_spans(fresh.text(), fresh.spans()),
                    folds: k.folds_apply.then(|| fresh.folds().to_vec()),
                };
                out.send(result).ok()?;
                sent = true;
                k.syntax = fresh;
            }
            // Same result: the incremental state is kept for its faster
            // updates.
            k.settled = true;
        }
        // A request came in; it is served first and settling starts over.
        Err(HighlightError::Cancelled) => {}
        Err(HighlightError::Failed(e)) => {
            eprintln!("text3: highlighting failed: {e}");
            kept.remove(&tab);
        }
    }
    Some(sent)
}

/// Lines as Tree-sitter counts them.
fn line_count(text: &str) -> usize {
    text.bytes().filter(|&b| b == b'\n').count() + 1
}

/// Convert ascending byte-range spans into char ranges in one pass.
pub fn to_char_spans(text: &str, spans: &[Span]) -> Vec<CharSpan> {
    let (mut byte, mut chr) = (0usize, 0usize);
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
            range: start..chr,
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
        wait_for(&mut w, Revision(0));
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
            w.submit(1, Revision(i), lang, rope.clone());
            wait_for(&mut w, Revision(i));
            times.push(t.elapsed());
        }
        // A keystroke after a pause, once the worker has settled.
        thread::sleep(SETTLE_AFTER * 4);
        let _ = w.poll();
        rope.insert(mid, "y");
        let t = Instant::now();
        w.submit(1, Revision(31), lang, rope.clone());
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

    #[test]
    #[ignore = "benchmark; run in release"]
    fn bench_one_char_edit() {
        run("rust", Lang::Rust, &rust_source(1024 * 1024));
        run("json", Lang::Json, &json_source(512 * 1024));
        run("markdown", Lang::Markdown, &markdown_source(512 * 1024));
        run("html", Lang::Html, &html_source(512 * 1024));
        run("php", Lang::Php, &php_source(512 * 1024));
    }
}
