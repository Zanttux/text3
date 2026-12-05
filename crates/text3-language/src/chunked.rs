//! Large Markdown documents analysed in chunks, keeping no syntax trees
//! (#575).
//!
//! Tree-sitter's Markdown block grammar makes a token of every word, so a
//! document's tree takes about 100 bytes a byte of text (198 MiB at 2 MiB),
//! and keeping it is what lets an edit update the tree instead of parsing
//! everything again. A Markdown document is a sequence of blocks, though:
//! where one starts at the top level (in no list, quote, fence or HTML
//! block), the text from there on parses the same whatever came before.
//! So a large document is analysed in chunks of about [`TARGET`] bytes,
//! each starting at such a block (an ATX heading, or a line of text after
//! a blank line), parsed on its own and dropped once its spans and folds
//! are taken; an edit analyses the chunks it reaches again. A chunk only
//! ends where its own parse (with the next line) finds a block starting at
//! the top level, else it takes in more text, so a list, quote, fence or
//! HTML block runs on as it would in the whole document.
//!
//! Folds: those inside a chunk come from its parse; Markdown's heading
//! sections reach over chunks and are folded from the list of headings
//! ([`folds::markdown_sections`]).

use std::ops::Range;
use std::sync::atomic::AtomicUsize;

use tree_sitter::{InputEdit, Node};

use crate::{HighlightError, Highlighter, Lang, Span, folds};

/// Markdown documents from this size are analysed in chunks.
pub(crate) const FROM: usize = 256 * 1024;

/// The size a chunk is cut at, at the next block start.
pub(crate) const TARGET: usize = 8 * 1024;

/// The largest chunk: an edit in it parses it again (about 15 ms at this
/// size). A document with a larger block (a long list or table, or a
/// fence left open while typing) keeps its trees instead, as smaller
/// Markdown does, until its next analysis from scratch.
pub(crate) const MAX: usize = 4 * TARGET;

/// What is kept of a document analysed in chunks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Chunked {
    /// Where each chunk starts; the first at 0.
    starts: Vec<usize>,
    /// The folds inside chunks, in document lines.
    other: Vec<Range<usize>>,
    /// The top-level heading sections: document line and level.
    headings: Vec<(usize, u8)>,
}

/// What is kept of a document analysed in chunks, its spans and folds.
type Analysis = (Chunked, Vec<Span>, Vec<Range<usize>>);

/// One chunk's analysis, in document bytes and lines.
struct Piece {
    end: usize,
    spans: Vec<Span>,
    other: Vec<Range<usize>>,
    headings: Vec<(usize, u8)>,
}

/// Where the line containing `at` ends (after its line break).
fn line_end(text: &[u8], at: usize) -> usize {
    text[at.min(text.len())..]
        .iter()
        .position(|&b| b == b'\n')
        .map_or(text.len(), |i| at + i + 1)
}

/// Whether a line starting at `at` begins with an ATX heading marker at
/// column 0: one to six `#` and a blank or the line's end.
fn heading_line(text: &[u8], at: usize) -> bool {
    let hashes = text[at..]
        .iter()
        .take(7)
        .take_while(|&&b| b == b'#')
        .count();
    (1..=6).contains(&hashes)
        && matches!(
            text.get(at + hashes),
            None | Some(b' ' | b'\t' | b'\n' | b'\r')
        )
}

/// Where a front matter block at the start may end: after the first later
/// line that is its delimiter (`---` or `+++`); the whole text when there
/// is none (it may still be one, so no chunk ends inside it); 0 without
/// one. Its meaning depends on that later line, which a chunk's parse up
/// to a heading inside it would not see.
fn front_matter_end(text: &[u8]) -> usize {
    let opener = line_end(text, 0);
    let delimiter = match text[..opener].trim_ascii_end() {
        d @ (b"---" | b"+++") => d,
        _ => return 0,
    };
    let mut at = opener;
    while at < text.len() {
        let end = line_end(text, at);
        if text[at..end].trim_ascii_end() == delimiter {
            return end;
        }
        at = end;
    }
    text.len()
}

/// The first line start at or after `from` (and after 0 and any front
/// matter) where a block may start at the top level: an ATX heading, or a
/// letter or digit after a blank line (not `---` or `+++`, which would
/// open front matter in a chunk of its own).
fn next_boundary(text: &[u8], from: usize) -> Option<usize> {
    let mut at = from.max(1).max(front_matter_end(text));
    if at >= text.len() {
        return None;
    }
    if text.get(at - 1) != Some(&b'\n') {
        at = line_end(text, at);
    }
    // Whether the line before `at` is blank.
    let mut blank = text[..at - 1]
        .iter()
        .rev()
        .take_while(|&&b| b != b'\n')
        .all(u8::is_ascii_whitespace);
    while at < text.len() {
        if heading_line(text, at) || (blank && text[at].is_ascii_alphanumeric()) {
            return Some(at);
        }
        let end = line_end(text, at);
        blank = text[at..end].iter().all(u8::is_ascii_whitespace);
        at = end;
    }
    None
}

fn lines(text: &[u8]) -> usize {
    text.iter().filter(|&&b| b == b'\n').count()
}

/// Whether the parse of a chunk finds a block starting at byte `at` at the
/// top level: in the document or a heading's section.
fn top_block_at(root: Node<'_>, at: usize) -> bool {
    let Some(mut node) = root.descendant_for_byte_range(at, at) else {
        return false;
    };
    while node.start_byte() == at {
        let Some(parent) = node.parent() else {
            return false;
        };
        if matches!(parent.kind(), "document" | "section") {
            return true;
        }
        node = parent;
    }
    false
}

impl Highlighter {
    /// Analyse `text[start..end]` with the line at `end` (unless `end` is
    /// the end): `None` when no block starts there at the top level, so
    /// the chunk cannot end there.
    fn piece(
        &mut self,
        text: &[u8],
        start: usize,
        end: usize,
        start_line: usize,
        cancel: Option<&AtomicUsize>,
    ) -> Result<Option<Piece>, HighlightError> {
        let ahead = if end < text.len() {
            line_end(text, end)
        } else {
            end
        };
        let source = &text[start..ahead];
        let (top, spans) = self.analyze_fresh(Lang::Markdown, source, cancel)?;
        let Some(tree) = top.tree.as_ref() else {
            return Err(HighlightError::Failed("parsing failed".into()));
        };
        let root = tree.root_node();
        let len = end - start;
        if end < text.len() && (end < front_matter_end(text) || !top_block_at(root, len)) {
            return Ok(None);
        }
        let end_line = lines(&source[..len]);
        let spans = spans
            .into_iter()
            .filter(|s| s.range.start < len)
            .map(|s| Span {
                range: s.range.start + start..s.range.end.min(len) + start,
                style: s.style,
            })
            .collect();
        let other = folds::collect_with(Lang::Markdown, root, source, true)
            .into_iter()
            .filter(|f| f.start < end_line)
            .map(|f| f.start + start_line..f.end + start_line)
            .collect();
        // Text before the first heading is a section of its own only at
        // the start of the document.
        let headings = folds::markdown_headings(root)
            .into_iter()
            .filter(|h| h.0 < end_line && (start == 0 || h.1 != folds::NO_HEADING))
            .map(|(l, level)| (l + start_line, level))
            .collect();
        Ok(Some(Piece {
            end,
            spans,
            other,
            headings,
        }))
    }

    /// The chunk starting at `start`: cut at the first block start after
    /// [`TARGET`] bytes, not after `stop` (when given, the chunk ends at
    /// `stop`, or after it at one of `later`, where old chunks start that
    /// stay, when that is near enough). A place the chunk cannot end at
    /// takes in more, twice as much each time. `None` when the chunk would
    /// be larger than [`MAX`].
    fn chunk(
        &mut self,
        text: &[u8],
        start: usize,
        start_line: usize,
        stop: Option<(usize, &[usize])>,
        cancel: Option<&AtomicUsize>,
    ) -> Result<Option<Piece>, HighlightError> {
        let (_, target, max) = self.md_chunks;
        let boundary = |at: usize| next_boundary(text, at).unwrap_or(text.len());
        // The first end allowed at or after `at`: a block start, before
        // `stop` when given, else `stop`, or after it an old chunk's start
        // when the chunk stays within `max`.
        let allowed = |at: usize| -> usize {
            match stop {
                None => boundary(at),
                Some((stop, _)) if at <= stop => boundary(at).min(stop),
                Some((_, later)) => {
                    let old = later
                        .iter()
                        .copied()
                        .find(|&b| b >= at)
                        .unwrap_or(text.len());
                    if old - start <= max {
                        old
                    } else {
                        boundary(at).min(old)
                    }
                }
            }
        };
        let want = start + target.max(1);
        let mut end = match stop {
            Some((stop, _)) if want > stop && stop > start => stop,
            _ => allowed(want),
        };
        while end - start <= max {
            if let Some(p) = self.piece(text, start, end, start_line, cancel)? {
                return Ok(Some(p));
            }
            end = allowed(end + (end - start).max(1));
        }
        Ok(None)
    }

    /// A Markdown document analysed in chunks from scratch: what is kept,
    /// its spans and its folds; `None` when a chunk would be larger than
    /// [`MAX`].
    pub(crate) fn chunked_fresh(
        &mut self,
        text: &str,
        cancel: Option<&AtomicUsize>,
    ) -> Result<Option<Analysis>, HighlightError> {
        let b = text.as_bytes();
        let mut kept = Chunked {
            starts: Vec::new(),
            other: Vec::new(),
            headings: Vec::new(),
        };
        let mut spans: Vec<Span> = Vec::new();
        let (mut at, mut line) = (0, 0);
        loop {
            let Some(p) = self.chunk(b, at, line, None, cancel)? else {
                return Ok(None);
            };
            kept.starts.push(at);
            append(&mut spans, p.spans);
            kept.other.extend(p.other);
            kept.headings.extend(p.headings);
            line += lines(&b[at..p.end]);
            at = p.end;
            if at >= b.len() {
                break;
            }
        }
        let folds = kept.folds(b);
        Ok(Some((kept, spans, folds)))
    }

    /// `prev` (of the text before `edit`) updated for `text`: the chunks
    /// the edit reaches analysed again, and the previous chunk too when
    /// the edit is on a chunk's first line. Also the region analysed
    /// again. `None` when a chunk would be larger than [`MAX`].
    pub(crate) fn chunked_update(
        &mut self,
        prev: &Chunked,
        prev_spans: &[Span],
        old: &str,
        text: &str,
        edit: &InputEdit,
        cancel: Option<&AtomicUsize>,
    ) -> Result<Option<(Analysis, Range<usize>)>, HighlightError> {
        let (old_b, b) = (old.as_bytes(), text.as_bytes());
        let starts = &prev.starts;
        let mut first = starts.partition_point(|&s| s <= edit.start_byte).max(1) - 1;
        if first > 0 && edit.start_byte < line_end(old_b, starts[first]) {
            first -= 1;
        }
        let last = (starts.partition_point(|&s| s <= edit.old_end_byte).max(1) - 1).max(first);
        let start = starts[first];
        let shift = |s: usize| s - edit.old_end_byte + edit.new_end_byte;
        // Where later chunks start, in the new text.
        let later: Vec<usize> = starts[last + 1..].iter().map(|&s| shift(s)).collect();
        let stop = later.first().copied().unwrap_or(b.len());
        let start_line = lines(&b[..start]);
        let mut kept = Chunked {
            starts: starts[..first].to_vec(),
            other: Vec::new(),
            headings: Vec::new(),
        };
        let mut fresh: Vec<Span> = Vec::new();
        let (mut other, mut headings) = (Vec::new(), Vec::new());
        let (mut at, mut line) = (start, start_line);
        loop {
            let ends: &[usize] = if later.is_empty() { &[] } else { &later };
            let Some(p) = self.chunk(b, at, line, Some((stop, ends)), cancel)? else {
                return Ok(None);
            };
            kept.starts.push(at);
            append(&mut fresh, p.spans);
            other.extend(p.other);
            headings.extend(p.headings);
            line += lines(&b[at..p.end]);
            at = p.end;
            if at >= b.len() || (at >= stop && later.contains(&at)) {
                break;
            }
        }
        // The old chunks from `at` on stay.
        let reused = later.iter().position(|&s| s == at);
        let old_end = match reused {
            Some(k) => starts[last + 1 + k],
            None => old_b.len(),
        };
        if let Some(k) = reused {
            kept.starts.extend_from_slice(&later[k..]);
        }
        let old_start_line = start_line;
        let old_end_line = lines(&old_b[..old_end]);
        let new_end_line = line;
        let moved = |l: usize| (l + new_end_line).saturating_sub(old_end_line);
        kept.other = prev
            .other
            .iter()
            .filter(|f| f.start < old_start_line)
            .cloned()
            .chain(other)
            .chain(
                prev.other
                    .iter()
                    .filter(|f| f.start >= old_end_line)
                    .map(|f| moved(f.start)..moved(f.end)),
            )
            .collect();
        kept.headings = prev
            .headings
            .iter()
            .filter(|h| h.0 < old_start_line)
            .copied()
            .chain(headings)
            .chain(
                prev.headings
                    .iter()
                    .filter(|h| h.0 >= old_end_line)
                    .map(|&(l, level)| (moved(l), level)),
            )
            .collect();
        let region = start..at;
        let spans = crate::incremental::splice(prev_spans, fresh, &region, edit);
        let folds = kept.folds(b);
        Ok(Some(((kept, spans, folds), region)))
    }
}

/// Add spans after the last one, joining one of the same style that
/// touches it.
fn append(out: &mut Vec<Span>, spans: Vec<Span>) {
    for s in spans {
        match out.last_mut() {
            Some(l) if l.style == s.style && l.range.end == s.range.start => {
                l.range.end = s.range.end
            }
            _ => out.push(s),
        }
    }
}

impl Chunked {
    /// The document's folds: those inside chunks and the heading
    /// sections.
    fn folds(&self, text: &[u8]) -> Vec<Range<usize>> {
        let mut out = self.other.clone();
        out.extend(folds::markdown_sections(&self.headings, text));
        folds::sort_folds(&mut out);
        out.shrink_to_fit();
        out
    }
}

#[cfg(test)]
mod tests {
    use crate::{Highlighter, Lang};

    /// Analyse `texts` one after the other in chunks of about `target`
    /// bytes, each from the one before, and check each against an
    /// analysis of the whole document.
    fn check(target: usize, texts: &[&str]) {
        let mut h = Highlighter::new();
        h.set_markdown_chunks(0, target, usize::MAX);
        let mut whole = Highlighter::new();
        let mut prev = None;
        for (i, t) in texts.iter().enumerate() {
            let syn = h
                .analyze(Lang::Markdown, (*t).into(), prev.as_ref(), None)
                .unwrap();
            let fresh = whole
                .analyze(Lang::Markdown, (*t).into(), None, None)
                .unwrap();
            assert!(syn.is_chunked() && !fresh.is_chunked());
            assert_eq!(syn.spans(), fresh.spans(), "spans of text {i}: {t:?}");
            assert_eq!(syn.folds(), fresh.folds(), "folds of text {i}: {t:?}");
            assert!(syn.is_fresh() && !syn.may_differ_from_fresh());
            prev = Some(syn);
        }
    }

    #[test]
    fn chunks_end_only_where_a_block_starts_at_the_top_level() {
        // A fence, an HTML block and front matter run over headings.
        check(1, &["# A\n\n```\n# not\n## a heading\n```\n# B\n*x*\n"]);
        check(1, &["# A\n<div>\n\n# B\n</div>\n\n# C\n"]);
        check(1, &["<!--\n# no\n-->\n# A\n"]);
        check(1, &["---\ntitle: x\n# no\n---\n# A\n\n## B\ntext\n"]);
        check(1, &["---\nunclosed\n# A\ntext\n"]);
        // Quotes and lists keep their headings inside.
        check(1, &["> # q\n> ## r\n- # l\n  # m\n# A\n"]);
        // Text after a blank line: lists, quotes, fences and setext
        // headings around it, and `---` or `+++` that would open front
        // matter in a chunk of their own.
        check(
            1,
            &[
                "intro *a*\n\n- one\n\n  two\n\n- three\n\nafter\n\n> q\n\nb\n===\n\n```\nx\n\ny\n```\n\n    code\n\n    more\n\n---\nz\n---\n\n+++\nw\n+++\n\n1. n\n\n2. m\n\n<div>\n\nk\n</div>\n\nend\n",
            ],
        );
    }

    #[test]
    fn edits_reach_over_chunks() {
        let a = "# A\n\ntext *em*\n\n## B\n\nmore `code`\n\n# C\n\nlast\n";
        check(
            1,
            &[
                a,
                // A fence opened before a heading swallows the rest.
                "# A\n\ntext *em*\n```\n## B\n\nmore `code`\n\n# C\n\nlast\n",
                // Closed again.
                "# A\n\ntext *em*\n```\n## B\n```\nmore `code`\n\n# C\n\nlast\n",
                // A heading is no longer one, then a new one is typed.
                "# A\n\ntext *em*\n```\n## B\n```\nmore `code`\n\n#C\n\nlast\n",
                "# A\n\ntext *em*\n```\n## B\n```\nmore `code`\n# D\n#C\n\nlast\n",
                // Everything but a line deleted.
                "last\n",
                a,
            ],
        );
    }

    #[test]
    fn sections_fold_over_chunks() {
        let mut t = String::from("intro\n\n# Title\n\n");
        for i in 0..40 {
            t.push_str(&format!(
                "## Part {i}\n\nSome *text* and `code`.\n\n### Sub\n\n- a\n- b\n\n"
            ));
        }
        let edited = t.replacen("## Part 7", "Part 7", 1);
        check(64, &[&t, &edited, &t]);
    }

    /// A block larger than a chunk may be keeps the trees, as smaller
    /// Markdown does, until the next analysis from scratch.
    #[test]
    fn a_block_too_large_for_a_chunk_keeps_the_trees() {
        let mut h = Highlighter::new();
        h.set_markdown_chunks(0, 16, 64);
        let mut whole = Highlighter::new();
        let short = format!("# A\n\ntext\n\n{}", "# B\n\nmore *text*\n\n".repeat(8));
        let short = short.as_str();
        let list = format!("# A\n\n{}\n# B\n", "- item\n".repeat(20));
        let open = short.replacen("text\n\n# B", "```\ntext\n\n# B", 1);
        let mut analyze = |h: &mut Highlighter, t: &str, prev| {
            let syn = h.analyze(Lang::Markdown, t.into(), prev, None).unwrap();
            let fresh = whole.analyze(Lang::Markdown, t.into(), None, None).unwrap();
            assert_eq!(syn.spans(), fresh.spans(), "{t:?}");
            assert_eq!(syn.folds(), fresh.folds(), "{t:?}");
            syn
        };
        let syn = analyze(&mut h, &list, None);
        assert!(!syn.is_chunked());
        let syn = analyze(&mut h, short, None);
        assert!(syn.is_chunked());
        // A fence opened while typing: the trees, and kept while typing.
        let syn = analyze(&mut h, &open, Some(&syn));
        assert!(!syn.is_chunked());
        let syn = analyze(&mut h, short, Some(&syn));
        assert!(!syn.is_chunked());
        // From scratch (the worker settling), in chunks again.
        let syn = analyze(&mut h, short, None);
        assert!(syn.is_chunked());
    }

    /// Typing in Markdown analysed whole (trees kept) and in chunks, from
    /// 128 KiB to 2 MiB: the first analysis and the median of 30
    /// one-character edits in the middle (#575). `cargo test --release -p
    /// text3-language --lib bench_markdown_chunks -- --ignored --nocapture`.
    #[test]
    #[ignore = "benchmark; run in release"]
    fn bench_markdown_chunks() {
        let ms = |t: std::time::Instant| t.elapsed().as_secs_f64() * 1e3;
        for kib in [128, 256, 512, 2048] {
            let mut text = String::new();
            let mut i = 0;
            while text.len() < kib * 1024 {
                text.push_str(&format!(
                    "# Section {i}\n\nSome *emphasis*, **strong** and `code {i}` with a [link](https://example.com/{i}).\n\n- item one\n- item two\n\n```rust\nfn f{i}() -> u32 {{ {i} }}\n```\n\n> A quote.\n\n"
                ));
                i += 1;
            }
            let at = text[..text.len() / 2].rfind("Some").unwrap() + 4;
            for (name, from) in [("whole", usize::MAX), ("chunks", 0)] {
                let mut h = Highlighter::new();
                h.set_markdown_chunks(from, super::TARGET, super::MAX);
                let t = std::time::Instant::now();
                let mut syn = h.analyze(Lang::Markdown, text.clone(), None, None).unwrap();
                let first = ms(t);
                let mut cur = text.clone();
                let mut times = Vec::new();
                for k in 0..30 {
                    cur.insert(at + k, 'x');
                    let t = std::time::Instant::now();
                    syn = h
                        .analyze(Lang::Markdown, cur.clone(), Some(&syn), None)
                        .unwrap();
                    times.push(ms(t));
                }
                times.sort_by(f64::total_cmp);
                println!(
                    "{kib} KiB {name}: first {first:.0} ms, edit median {:.2} ms, max {:.2} ms",
                    times[15], times[29]
                );
            }
        }
    }
}
