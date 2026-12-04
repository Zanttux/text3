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

/// Text of the kept analyses other than the latest one, at most: their
/// syntax trees take far more than the text (about 150 bytes a byte of
/// Markdown, 300 MiB at 2 MiB, #570). Others beyond it are dropped, least
/// recently used first, once settled; their next edit is analysed from
/// scratch (about 140 ms a MiB of Rust, 500 ms a MiB of Markdown, on this
/// thread).
const KEEP_OTHERS_BYTES: usize = 1 << 20;

/// Idle time after which incremental results are replaced by fresh ones.
pub const SETTLE_AFTER: Duration = Duration::from_millis(300);

/// A highlight in chars. 12 bytes: a 2 MiB Markdown file has about
/// 300 000 of them, kept per tab (#570). Highlighted text is at most
/// [`MAX_BYTES`], so its char offsets fit in `u32`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CharSpan {
    pub range: Range<u32>,
    pub style: Style,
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

#[derive(Debug)]
pub struct SyntaxWorker {
    tx: Sender<Msg>,
    rx: Receiver<Highlighted>,
    cancel: Arc<AtomicUsize>,
    /// The last sequence number given out.
    seq: u64,
}

impl Default for SyntaxWorker {
    fn default() -> Self {
        Self::start()
    }
}

impl SyntaxWorker {
    pub fn start() -> Self {
        let (tx, jobs) = channel::<Msg>();
        let (out, rx) = channel();
        let cancel = Arc::new(AtomicUsize::new(0));
        let flag = cancel.clone();
        let spawned = thread::Builder::new()
            .name("text3-syntax".into())
            .spawn(move || run(jobs, out, flag));
        if let Err(e) = spawned {
            eprintln!("text3: syntax highlighting disabled: {e}");
        }
        Self {
            tx,
            rx,
            cancel,
            seq: 0,
        }
    }

    /// Queue a snapshot for highlighting; cancels work in progress.
    /// Returns the request's sequence number, which its results carry
    /// (later requests get larger numbers), or `None` for text above
    /// [`MAX_BYTES`], which is not highlighted.
    pub fn submit(
        &mut self,
        tab: TabId,
        revision: Revision,
        lang: impl Into<Language>,
        rope: ropey::Rope,
    ) -> Option<u64> {
        if rope.len_bytes() > MAX_BYTES {
            return None;
        }
        self.seq += 1;
        self.cancel.store(1, Ordering::Relaxed);
        let _ = self.tx.send(Msg::Highlight(Request {
            tab,
            revision,
            seq: self.seq,
            lang: lang.into(),
            rope,
        }));
        Some(self.seq)
    }

    /// Forget a closed tab's syntax state.
    pub fn forget(&self, tab: TabId) {
        let _ = self.tx.send(Msg::Forget(tab));
    }

    pub fn poll(&self) -> Vec<Highlighted> {
        self.rx.try_iter().collect()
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

fn run(jobs: Receiver<Msg>, out: Sender<Highlighted>, cancel: Arc<AtomicUsize>) {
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
                    if !settle(&mut highlighter, &mut kept, tab, &out, &cancel) {
                        return;
                    }
                    evict(&mut kept, KEEP_OTHERS_BYTES);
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
        match highlighter.analyze(req.lang.clone(), req.rope.to_string(), prev, Some(&cancel)) {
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
                evict(&mut kept, KEEP_OTHERS_BYTES);
            }
            // Interrupted by a newer submission: retry unless superseded.
            Err(HighlightError::Cancelled) => {
                pending.entry(req.tab).or_insert(req);
            }
            Err(HighlightError::Failed(e)) => {
                eprintln!("text3: highlighting failed: {e}");
                kept.remove(&req.tab);
            }
        }
    }
}

/// Drop the least recently used analyses beyond [`KEEP`], then settled
/// ones other than the latest while the others' text is above `budget`
/// bytes. An unsettled one stays until it is settled (or beyond `KEEP`).
fn evict(kept: &mut HashMap<TabId, Kept>, budget: usize) {
    while kept.len() > KEEP {
        let Some(oldest) = kept.iter().min_by_key(|(_, k)| k.used).map(|(&t, _)| t) else {
            break;
        };
        kept.remove(&oldest);
    }
    let Some(latest) = kept.values().map(|k| k.used).max() else {
        return;
    };
    let mut others: usize = kept
        .values()
        .filter(|k| k.used != latest)
        .map(|k| k.syntax.text().len())
        .sum();
    while others > budget {
        let Some((tab, len)) = kept
            .iter()
            .filter(|(_, k)| k.used != latest && k.settled)
            .min_by_key(|(_, k)| k.used)
            .map(|(&t, k)| (t, k.syntax.text().len()))
        else {
            break;
        };
        kept.remove(&tab);
        others -= len;
    }
}

/// Analyse `tab`'s kept text from scratch and send the result if it
/// differs from the incremental one. Returns false when the receiving
/// side is gone.
fn settle(
    highlighter: &mut Highlighter,
    kept: &mut HashMap<TabId, Kept>,
    tab: TabId,
    out: &Sender<Highlighted>,
    cancel: &AtomicUsize,
) -> bool {
    let Some(k) = kept.get_mut(&tab) else {
        return true;
    };
    let lang = k.syntax.lang().clone();
    match highlighter.analyze(lang, k.syntax.text().to_owned(), None, Some(cancel)) {
        Ok(fresh) => {
            if fresh.spans() != k.syntax.spans() || fresh.folds() != k.syntax.folds() {
                let result = Highlighted {
                    tab,
                    revision: k.revision,
                    seq: k.seq,
                    spans: to_char_spans(fresh.text(), fresh.spans()),
                    folds: k.folds_apply.then(|| fresh.folds().to_vec()),
                };
                if out.send(result).is_err() {
                    return false;
                }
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
    true
}

/// Lines as Tree-sitter counts them.
fn line_count(text: &str) -> usize {
    text.bytes().filter(|&b| b == b'\n').count() + 1
}

/// A char offset of highlighted text (at most [`MAX_BYTES`]) as `u32`.
fn char_offset(c: usize) -> u32 {
    u32::try_from(c).unwrap_or(u32::MAX)
}

/// Convert ascending byte-range spans into char ranges in one pass.
fn to_char_spans(text: &str, spans: &[Span]) -> Vec<CharSpan> {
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

    fn wait(worker: &SyntaxWorker) -> Highlighted {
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
        let mut w = SyntaxWorker::start();
        // "ä" is two bytes; the keyword after it must start at char 2.
        w.submit(7, Revision(3), Lang::Rust, "//ä\nfn x() {}".into());
        let h = wait(&w);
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
        evict(&mut kept, 1000);
        let mut left: Vec<TabId> = kept.keys().copied().collect();
        left.sort();
        // Tab 1 (oldest, settled) and tab 3 go; tab 2 is unsettled; tab 4
        // is the latest, however large.
        assert_eq!(left, vec![2, 4]);
        // A newer one: tab 4 is no longer the latest and goes; tab 2's
        // 600 bytes are within the budget.
        kept.insert(5, kept_rust(&mut hl, 100, 5, true));
        evict(&mut kept, 1000);
        let mut left: Vec<TabId> = kept.keys().copied().collect();
        left.sort();
        assert_eq!(left, vec![2, 5]);
        // Beyond KEEP the least recently used goes, settled or not.
        kept.insert(6, kept_rust(&mut hl, 100, 6, true));
        kept.insert(7, kept_rust(&mut hl, 100, 7, true));
        kept.insert(8, kept_rust(&mut hl, 100, 8, true));
        evict(&mut kept, usize::MAX);
        assert_eq!(kept.len(), KEEP);
        assert!(!kept.contains_key(&2));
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
        let mut w = SyntaxWorker::start();
        w.submit(1, Revision(1), Lang::Json, "{\n}\n".into());
        assert_eq!(wait(&w).folds, Some(vec![]), "nothing to hide");
        w.submit(
            1,
            Revision(2),
            Lang::Json,
            "{\n  \"a\": 1,\n  \"b\": 2\n}\n".into(),
        );
        assert_eq!(
            wait(&w).folds.as_deref(),
            Some(std::slice::from_ref(&(0..3)))
        );
        // A lone CR is a line break for the editor but not for Tree-sitter.
        w.submit(
            1,
            Revision(3),
            Lang::Json,
            "{\r  \"a\": 1,\n  \"b\": 2\n}\n".into(),
        );
        assert_eq!(wait(&w).folds, None);
    }

    fn fresh(lang: Lang, text: &str) -> Vec<CharSpan> {
        let spans = Highlighter::new()
            .highlight(lang, text.as_bytes(), None)
            .unwrap();
        to_char_spans(text, &spans)
    }

    /// The last result for `rev` once the worker has settled it.
    fn settled(worker: &SyntaxWorker, rev: Revision) -> Highlighted {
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
        let mut w = SyntaxWorker::start();
        let base = "fn a() -> u32 { 1 }\n// c\nstruct S { x: String }\n".repeat(50);
        let mut rope = ropey::Rope::from_str(&base);
        w.submit(1, Revision(1), Lang::Rust, rope.clone());
        wait(&w);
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
            let h = settled(&w, Revision(rev));
            assert_eq!(h.spans, fresh(Lang::Rust, &rope.to_string()), "rev {rev}");
        }
        // A closed tab's state is dropped; highlighting it again works.
        w.forget(1);
        w.submit(1, Revision(rev + 1), Lang::Rust, rope.clone());
        assert_eq!(wait(&w).spans, fresh(Lang::Rust, &rope.to_string()));
    }

    #[test]
    fn latest_submission_wins() {
        let mut w = SyntaxWorker::start();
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

    fn wait_for(w: &SyntaxWorker, rev: Revision) -> Highlighted {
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
        let mut w = SyntaxWorker::start();
        let mut rope = ropey::Rope::from_str(text);
        let t = Instant::now();
        w.submit(1, Revision(0), lang, rope.clone());
        wait_for(&w, Revision(0));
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
            wait_for(&w, Revision(i));
            times.push(t.elapsed());
        }
        // A keystroke after a pause, once the worker has settled.
        thread::sleep(SETTLE_AFTER * 4);
        let _ = w.poll();
        rope.insert(mid, "y");
        let t = Instant::now();
        w.submit(1, Revision(31), lang, rope.clone());
        wait_for(&w, Revision(31));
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
        run("markdown", Lang::Markdown, &markdown_source(2 << 20));
        run("html", Lang::Html, &html_source(512 * 1024));
        run("php", Lang::Php, &php_source(512 * 1024));
    }
}
