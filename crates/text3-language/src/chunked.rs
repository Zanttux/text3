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

use crate::{HighlightError, Highlighter, Lang, Span, Syntax, folds};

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
#[derive(Debug, Clone)]
pub(crate) struct Chunked {
    /// Where each chunk starts; the first at 0, the last at the tail's
    /// start when there is one.
    starts: Vec<usize>,
    /// The folds inside chunks, in document lines.
    other: Vec<Range<usize>>,
    /// The top-level heading sections, in document lines.
    headings: Vec<folds::Heading>,
    /// From the first chunk with a syntax error on: analysed whole, with
    /// its trees (#647).
    tail: Option<Box<Tail>>,
}

/// The rest of a document from a chunk with a syntax error on. How
/// Tree-sitter recovers from an error depends on the text after it (a
/// broken table can take in everything after it), so the chunks cannot be
/// cut there; the text before it is not touched (a chunk starts where the
/// parser is at the top level either way). It keeps its trees, so typing
/// in it updates them instead of parsing it again.
#[derive(Debug, Clone)]
pub(crate) struct Tail {
    /// Its first byte and line in the document.
    start: usize,
    line: usize,
    syntax: Syntax,
}

impl Chunked {
    /// Whether the tail was updated from older trees.
    pub(crate) fn incremental(&self) -> bool {
        self.tail.as_ref().is_some_and(|t| !t.syntax.is_fresh())
    }

    /// See [`Syntax::may_differ_from_fresh`]: only the tail can.
    pub(crate) fn may_differ_from_fresh(&self) -> bool {
        self.tail
            .as_ref()
            .is_some_and(|t| t.syntax.may_differ_from_fresh())
    }

    /// See [`Syntax::confirm_settled`].
    pub(crate) fn confirm_settled(&mut self) {
        if let Some(t) = &mut self.tail {
            t.syntax.confirm_settled();
        }
    }

    /// Whether a tail keeps trees.
    pub(crate) fn has_tail(&self) -> bool {
        self.tail.is_some()
    }
}

/// What is kept of a document analysed in chunks, its spans and folds.
type Analysis = (Chunked, Vec<Span>, Vec<Range<usize>>);

/// One chunk's analysis, in document bytes and lines.
struct Piece {
    end: usize,
    spans: Vec<Span>,
    other: Vec<Range<usize>>,
    headings: Vec<folds::Heading>,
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

/// The character of a line that may open or close front matter: three or
/// more `-` or `+` and blanks around them (looser than the grammar, which
/// takes ` ---` too; a chunk's own parse decides, see [`Highlighter::piece`]).
fn delimiter(line: &[u8]) -> Option<u8> {
    let t = line.trim_ascii();
    let c = *t.first()?;
    (t.len() >= 3 && matches!(c, b'-' | b'+') && t.iter().all(|&b| b == c)).then_some(c)
}

/// Whether the first line may open front matter.
fn opens_front_matter(text: &[u8]) -> bool {
    delimiter(&text[..line_end(text, 0)]).is_some()
}

/// Where front matter at the start ends at the earliest: after the first
/// later line that may close it; the whole text when there is none (it
/// may still be one, so no chunk ends inside it); 0 without one. Its
/// meaning depends on that later line, which a chunk's parse up to a
/// heading inside it would not see.
fn front_matter_end(text: &[u8]) -> usize {
    let opener = line_end(text, 0);
    let Some(c) = delimiter(&text[..opener]) else {
        return 0;
    };
    let mut at = opener;
    while at < text.len() {
        let end = line_end(text, at);
        if delimiter(&text[at..end]) == Some(c) {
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
        // Not on a last line without a line break: Tree-sitter parses a
        // text of one such line on its own as an error (`# B`).
        let last = line_end(text, at) == text.len() && text.last() != Some(&b'\n');
        if !last && (heading_line(text, at) || (blank && text[at].is_ascii_alphanumeric())) {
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

/// Whether a document starts with a thematic break: blocks from there to
/// another one before the first heading are YAML (the upstream injection
/// query), so the first chunk ends at a heading only.
fn opens_with_break(root: Node<'_>) -> bool {
    root.named_child(0)
        .filter(|s| s.kind() == "section")
        .and_then(|s| s.named_child(0))
        .is_some_and(|n| n.kind() == "thematic_break")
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

/// Whether a parse starts with front matter. A text whose first line may
/// open it ends its first chunk only after it (#647: ` ---` opens it too).
fn has_front_matter(root: Node<'_>) -> bool {
    root.named_child(0)
        .is_some_and(|n| matches!(n.kind(), "minus_metadata" | "plus_metadata"))
}

/// Whether a parse has an error node starting before byte `until` (not
/// only a missing node, as at the end of a text without a final line
/// break).
fn has_error_node(root: Node<'_>, until: usize) -> bool {
    if !root.has_error() {
        return false;
    }
    let mut stack = vec![root];
    while let Some(n) = stack.pop() {
        if n.is_error() && n.start_byte() < until {
            return true;
        }
        let mut c = n.walk();
        stack.extend(n.children(&mut c).filter(|c| c.has_error()));
    }
    false
}

/// What became of a chunk's parse.
enum Parsed {
    Piece(Piece),
    /// No block starts at the top level where it was to end.
    NotHere,
    /// A syntax error in the chunk: the rest of the document is its
    /// [`Tail`].
    Broken,
    /// A syntax error in the last chunk of a text without a final line
    /// break: Tree-sitter recovers from it differently with and without
    /// the text before (a missing line break in the whole document, an
    /// error node in the chunk), so the document keeps its trees.
    Error,
}

/// A chunk, or why there is none.
enum Step {
    Piece(Piece),
    /// See [`Parsed::Broken`].
    Broken,
    /// Too large, or [`Parsed::Error`]: the document keeps its trees.
    Trees,
}

impl Highlighter {
    /// Analyse `text[start..end]` with the line at `end` (unless `end` is
    /// the end).
    fn piece(
        &mut self,
        text: &[u8],
        start: usize,
        end: usize,
        start_line: usize,
        cancel: Option<&AtomicUsize>,
    ) -> Result<Parsed, HighlightError> {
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
        if has_error_node(root, len) {
            let open_end = end == text.len() && text.last() != Some(&b'\n');
            return Ok(if open_end {
                Parsed::Error
            } else {
                Parsed::Broken
            });
        }
        if end < text.len()
            && (end < front_matter_end(text)
                || (start == 0 && opens_front_matter(text) && !has_front_matter(root))
                || !top_block_at(root, len)
                || (start == 0 && opens_with_break(root) && !heading_line(text, end)))
        {
            return Ok(Parsed::NotHere);
        }
        // The lines that are this chunk's (all of them for the last one,
        // which may end without a line break).
        let end_line = if end < text.len() {
            lines(&source[..len])
        } else {
            usize::MAX
        };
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
        let headings = chunk_headings(root, len, start, start_line, end_line);
        Ok(Parsed::Piece(Piece {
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
    /// takes in more, twice as much each time.
    fn chunk(
        &mut self,
        text: &[u8],
        start: usize,
        start_line: usize,
        stop: Option<(usize, &[usize])>,
        cancel: Option<&AtomicUsize>,
    ) -> Result<Step, HighlightError> {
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
        // Too far: the last block start within `max` (before `stop`).
        if end - start > max {
            let limit = (start + max).min(stop.map_or(usize::MAX, |s| s.0.max(start + 1)));
            let mut at = start + 1;
            while let Some(b) = next_boundary(text, at).filter(|&b| b <= limit) {
                end = b;
                at = b + 1;
            }
        }
        while end - start <= max {
            match self.piece(text, start, end, start_line, cancel)? {
                Parsed::Piece(p) => return Ok(Step::Piece(p)),
                Parsed::NotHere => {
                    let next = allowed(end + (end - start).max(1));
                    // Near `max`, one block start at a time.
                    end = if next - start > max {
                        allowed(end + 1)
                    } else {
                        next
                    };
                }
                Parsed::Broken => return Ok(Step::Broken),
                Parsed::Error => return Ok(Step::Trees),
            }
        }
        Ok(Step::Trees)
    }

    /// `text[start..]` analysed whole, with trees, from `prev` (its
    /// earlier version) when given: a [`Tail`], its spans in the document,
    /// and its folds and headings in document lines.
    #[allow(clippy::type_complexity)]
    fn tail(
        &mut self,
        text: &str,
        start: usize,
        line: usize,
        prev: Option<&Syntax>,
        cancel: Option<&AtomicUsize>,
    ) -> Result<(Tail, Vec<Span>, Vec<Range<usize>>, Vec<folds::Heading>), HighlightError> {
        // With trees: not in chunks again.
        let chunks = self.md_chunks;
        self.md_chunks.0 = usize::MAX;
        let syntax = self.analyze(Lang::Markdown, text[start..].to_string(), prev, cancel);
        self.md_chunks = chunks;
        let syntax = syntax?;
        let source = syntax.text().as_bytes();
        let Some(root) = syntax.tree_root() else {
            return Err(HighlightError::Failed("parsing failed".into()));
        };
        let other = folds::collect_with(Lang::Markdown, root, source, true)
            .into_iter()
            .map(|f| f.start + line..f.end + line)
            .collect();
        let headings = chunk_headings(root, source.len(), start, line, usize::MAX);
        let spans = syntax
            .spans()
            .iter()
            .map(|s| Span {
                range: s.range.start + start..s.range.end + start,
                style: s.style,
            })
            .collect();
        Ok((
            Tail {
                start,
                line,
                syntax,
            },
            spans,
            other,
            headings,
        ))
    }

    /// A Markdown document analysed in chunks from scratch: what is kept,
    /// its spans and its folds; `None` when a chunk would be larger than
    /// [`MAX`] or has a syntax error.
    pub(crate) fn chunked_fresh(
        &mut self,
        text: &str,
        cancel: Option<&AtomicUsize>,
    ) -> Result<Option<Analysis>, HighlightError> {
        let b = text.as_bytes();
        // Without parsing: a stretch longer than `max` with no place a
        // block may start (a long list or table) cannot be cut.
        let max = self.md_chunks.2;
        let mut last = 0;
        while last < b.len() {
            let next = next_boundary(b, last + 1).unwrap_or(b.len());
            if next - last > max {
                return Ok(None);
            }
            last = next;
        }
        let mut kept = Chunked {
            starts: Vec::new(),
            other: Vec::new(),
            headings: Vec::new(),
            tail: None,
        };
        let mut spans: Vec<Span> = Vec::new();
        let (mut at, mut line) = (0, 0);
        loop {
            let p = match self.chunk(b, at, line, None, cancel)? {
                Step::Piece(p) => p,
                Step::Trees => return Ok(None),
                Step::Broken => {
                    let (tail, s, other, headings) = self.tail(text, at, line, None, cancel)?;
                    kept.starts.push(at);
                    append(&mut spans, s);
                    kept.other.extend(other);
                    kept.headings.extend(headings);
                    kept.tail = Some(Box::new(tail));
                    break;
                }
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
    /// the edit is on a chunk's first line; the tail updated when the edit
    /// is in it after its first line. Also the region analysed again.
    /// `None` when a chunk would be larger than [`MAX`].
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
        if let Some(t) = &prev.tail
            && edit.start_byte >= line_end(old_b, t.start)
        {
            let (tail, tail_spans, other, headings) =
                self.tail(text, t.start, t.line, Some(&t.syntax), cancel)?;
            let region = tail.syntax.rehighlighted();
            let region = region.start + t.start..region.end + t.start;
            let before = prev_spans.partition_point(|s| s.range.start < t.start);
            let mut spans = prev_spans[..before].to_vec();
            // A span joined over the tail's start ends there.
            if let Some(last) = spans.last_mut() {
                last.range.end = last.range.end.min(t.start);
            }
            append(&mut spans, tail_spans);
            let kept = Chunked {
                starts: prev.starts.clone(),
                other: prev
                    .other
                    .iter()
                    .filter(|f| f.start < t.line)
                    .cloned()
                    .chain(other)
                    .collect(),
                headings: prev
                    .headings
                    .iter()
                    .filter(|h| h.row < t.line)
                    .copied()
                    .chain(headings)
                    .collect(),
                tail: Some(Box::new(tail)),
            };
            let folds = kept.folds(b);
            return Ok(Some(((kept, spans, folds), region)));
        }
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
            tail: None,
        };
        let mut fresh: Vec<Span> = Vec::new();
        let (mut other, mut headings) = (Vec::new(), Vec::new());
        let (mut at, mut line) = (start, start_line);
        // A new tail from a chunk with a syntax error.
        let mut new_tail = None;
        loop {
            let ends: &[usize] = if later.is_empty() { &[] } else { &later };
            let p = match self.chunk(b, at, line, Some((stop, ends)), cancel)? {
                Step::Piece(p) => p,
                Step::Trees => return Ok(None),
                Step::Broken => {
                    let (tail, s, o, h) = self.tail(text, at, line, None, cancel)?;
                    kept.starts.push(at);
                    append(&mut fresh, s);
                    other.extend(o);
                    headings.extend(h);
                    new_tail = Some(Box::new(tail));
                    at = b.len();
                    break;
                }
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
        // The old chunks from `at` on stay (and the old tail with them).
        let reused = if new_tail.is_some() {
            None
        } else {
            later.iter().position(|&s| s == at)
        };
        let keep_tail = reused.is_some();
        let old_end = match reused {
            Some(k) => starts[last + 1 + k],
            None => old_b.len(),
        };
        if let Some(k) = reused {
            kept.starts.extend_from_slice(&later[k..]);
        }
        let old_start_line = start_line;
        // None of the old folds and headings stay when the new chunks
        // reach the end (its last line may have no line break).
        let old_end_line = match reused {
            Some(_) => lines(&old_b[..old_end]),
            None => usize::MAX,
        };
        let new_end_line = line;
        let moved = |l: usize| (l + new_end_line).saturating_sub(old_end_line);
        // The old tail stays with the old chunks, its start moved.
        kept.tail = new_tail.or_else(|| {
            let t = prev.tail.as_ref().filter(|_| keep_tail)?;
            Some(Box::new(Tail {
                start: *later.last()?,
                line: moved(t.line),
                syntax: t.syntax.clone(),
            }))
        });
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
            .filter(|h| h.row < old_start_line)
            .copied()
            .chain(headings)
            .chain(
                prev.headings
                    .iter()
                    .filter(|h| h.row >= old_end_line)
                    .map(|h| folds::Heading {
                        row: moved(h.row),
                        last: h.last.map(moved),
                        ..*h
                    }),
            )
            .collect();
        let region = start..at;
        let spans = crate::incremental::splice(prev_spans, fresh, &region, edit);
        let folds = kept.folds(b);
        Ok(Some(((kept, spans, folds), region)))
    }
}

/// The top-level heading sections of a chunk's (or the tail's) parse, up
/// to byte `len` and line `end_line` of it, in document lines. Text before
/// the first heading is a section of its own only at the start of the
/// document (or after a syntax error).
fn chunk_headings(
    root: Node<'_>,
    len: usize,
    start: usize,
    start_line: usize,
    end_line: usize,
) -> Vec<folds::Heading> {
    folds::markdown_headings(root, len)
        .into_iter()
        .filter(|h| h.row < end_line && (start == 0 || h.level != folds::NO_HEADING || h.row > 0))
        .map(|h| folds::Heading {
            row: h.row + start_line,
            last: h.last.map(|l| l + start_line),
            ..h
        })
        .collect()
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
            assert!(!fresh.is_chunked());
            assert_eq!(syn.spans(), fresh.spans(), "spans of text {i}: {t:?}");
            assert_eq!(syn.folds(), fresh.folds(), "folds of text {i}: {t:?}");
            if !syn.is_chunked() {
                // Only a syntax error at the end of a text without a final
                // line break keeps the trees (`Parsed::Error`).
                assert!(!t.ends_with('\n'), "trees for text {i}: {t:?}");
                prev = None;
                continue;
            }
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

    /// Text without a final line break: the last line's heading, folds
    /// and spans (#642 review).
    #[test]
    fn the_last_line_without_a_line_break() {
        check(1, &["# A\n\ntext\n\n# B"]);
        check(1, &["intro\n\npara\n\n## I"]);
        check(1, &["# A\n\ntext\n\n# B\n\n- a\n- b"]);
        check(
            4,
            &[
                "# A\n\ntext\n\n# B",
                "# A\n\ntext\n\n# Bc",
                "# A\n\ntext\n\n# Bc\n",
            ],
        );
    }

    /// A thematic break on the first line (`***`, `___`, `---`) parses as
    /// a section of its own (#642 review).
    #[test]
    fn a_thematic_break_on_the_first_line() {
        check(
            1,
            &["___\n<span>\n\nSome `code` and [l](u)\n```rust\n```\n***\n"],
        );
        check(1, &["***\n\ntext\n\n# A\n\nmore\n"]);
        check(1, &["- - -\n\ntext\n\n## A\n\nmore\n"]);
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

    /// Markdown that is easy to get wrong at a chunk's edge, one
    /// construct per document (#642 review).
    const ADVERSARIAL: [&str; 39] = [
        // Setext headings, also right after a blank line.
        "intro\n\nTitle\n=====\n\ntext\n\nSub\n---\n\nmore\n",
        "a\n\nb\n---\nc\n\n---\n\nd\n",
        // HTML blocks of the seven kinds.
        "a\n\n<script>\nx\n\ny\n</script>\n\nb\n",
        "a\n\n<!-- c\n\n# no\n-->\n\nb\n",
        "a\n\n<?php\n\nx ?>\n\nb\n",
        "a\n\n<!DOCTYPE html>\n\nb\n",
        "a\n\n<![CDATA[\n\nx\n]]>\n\nb\n",
        "a\n\n<div>\nx\n\nb\n</div>\n\nc\n",
        "a\n\n<custom-tag>\nx\n\nb\n",
        // Link reference definitions, used before and after.
        "[a] and [b][c]\n\n[a]: http://x\n\nmore [a]\n\n[c]: <y> \"t\"\n",
        // Lazy continuation in quotes and lists.
        "> quote\nlazy\n\nafter\n\n> q\n> # h\nlazy\n",
        "- item\nlazy\n\nafter\n",
        // List continuation over blank lines.
        "- a\n\n  b\n\n  c\n\nd\n\n1. x\n\n   y\n\nz\n",
        "- a\n\n      code\n\nb\n",
        // Indented and tab code blocks.
        "a\n\n    code\n\n    # not\n\nb\n",
        "a\n\n\tcode\n\n\t# not\n\nb\n",
        // Fences with headings inside, unclosed, tildes.
        "# A\n\n```md\n# not\n\ntext\n```\n\n# B\n",
        "# A\n\n~~~\n# not\n\nx\n~~~~\n\n# B\n",
        "# A\n\n```\n# never closed\n\ntext\n",
        "# A\n\n````\n```\n# no\n````\n\nb\n",
        // Tables.
        "a\n\n| x | y |\n|---|---|\n| 1 | 2 |\n\nb | c\n--|--\nd | e\n\nf\n",
        // Footnotes.
        "text[^1]\n\n[^1]: note\n\n    more\n\nafter\n",
        // Front matter, YAML and TOML.
        "---\ntitle: x\n\nlist:\n  - a\n---\n\n# A\n\ntext\n",
        "+++\ntitle = \"x\"\n\n[t]\n+++\n\n# A\n\ntext\n",
        // Front matter opened by an indented line (#647).
        " ---\n\nintro\n\n# A #\n\nafter\n\nlist:\n * - a\n---\n\n> # A\n\ny\n",
        // Syntax errors (#647): a broken table, the error ending sections.
        "# A\n\ntext\n\n## B\n\nx a *b\n\n| `y |\n|--\n```\n**b\n*\n# C ###\n# D\n\nmore\n",
        "a\n<\n<>\n\n[t](u)\n``| \n\nx a *b\n\n| `y |\n|--\n```\n**b\n*\n# C ###\n# A\n\na\n\nx\n]]`>\n\n>text[^1]\n\n```md\n#x not<\n\ntext\n",
        "# A\n\n| a | b |\n|--\n| c |\n\nafter\n\n## B\n\n| x |\n|-|-|-|\n\nend\n",
        // A syntax error in the last line without a final line break.
        "$$\nx\n\nax\n\n-c\nx\"\n\n---\n\n## I<!-- c\n>\na\n\n## ",
        // A thematic break first, then YAML up to the next one.
        "***\nkey: v\n\nmore\n***\n\ntext\n\n# A\n\nb\n",
        "___\n<span>\n\nSome `code` and [l](u)\n```rust\n```\n***\n",
        // Math.
        "a\n\n$$\nx\n\ny\n$$\n\nb $c$ d\n",
        // CRLF.
        "# A\r\n\r\ntext\r\n\r\n## B\r\n\r\nmore *em*\r\n\r\nend\r\n",
        // Emphasis and code over blank lines.
        "a *b\n\nc* d\n\n`e\n\nf` g\n\n**h\n\ni**\n",
        // Headings: closing hashes, empty, seven hashes, indented.
        "# A #\n\n#\n\n####### no\n\n   # B\n\n# C ###\n",
        "- a\n  - b\n # B\ntext\n\nmore\n# C\nx\n",
        // Block quotes with headings and blank lines.
        "> # A\n>\n> b\n\nc\n\n> d\n\n# E\n",
        // No final line break.
        "# A\n\ntext\n\n# B",
        "intro\n\npara\n\n## I",
    ];

    #[test]
    fn adversarial_documents_in_tiny_chunks() {
        for t in ADVERSARIAL {
            for target in [1, 8, 32] {
                check(target, &[t]);
            }
        }
        // All of them in one document.
        let all: String = ADVERSARIAL.concat();
        for target in [1, 64, 512] {
            check(target, &[&all]);
        }
    }

    /// Random documents from pieces of [`ADVERSARIAL`] and random edits
    /// (whole pieces in or out, single characters, the last line break
    /// gone), each analysed from the one before in tiny chunks and
    /// checked against the whole document.
    #[test]
    fn edit_fuzz_in_tiny_chunks() {
        let pieces: Vec<&str> = ADVERSARIAL
            .iter()
            .flat_map(|t| t.split_inclusive("\n\n"))
            .collect();
        let chars = [
            "\n", "#", " ", "`", "*", "-", ">", "<", "x", "\n\n", "```\n", "# H\n",
        ];
        let mut rng = Rng(0x2545_f491_4f6c_dd1d);
        let mut h = Highlighter::new();
        let mut whole = Highlighter::new();
        let (mut errors, mut trees, mut tails, mut unsettled) = (0, 0, 0, 0);
        let (language, _) = Lang::Markdown.grammar().unwrap();
        let mut parser = tree_sitter::Parser::new();
        parser.set_language(&language).unwrap();
        for round in 0..60 {
            h.set_markdown_chunks(0, [1, 16, 64][round % 3], usize::MAX);
            let mut text: String = (0..12).map(|_| pieces[rng.below(pieces.len())]).collect();
            let mut prev = None;
            for step in 0..25 {
                let at = |rng: &mut Rng, t: &str| {
                    let mut i = rng.below(t.len() + 1);
                    while !t.is_char_boundary(i) {
                        i -= 1;
                    }
                    i
                };
                match rng.below(5) {
                    0 => {
                        let i = at(&mut rng, &text);
                        text.insert_str(i, pieces[rng.below(pieces.len())]);
                    }
                    1 if !text.is_empty() => {
                        let i = at(&mut rng, &text);
                        let j = at(&mut rng, &text);
                        let (i, j) = (i.min(j), i.max(j).min(i.min(j) + 40));
                        let j = (j..=text.len())
                            .find(|&j| text.is_char_boundary(j))
                            .unwrap();
                        text.replace_range(i..j, "");
                    }
                    2 => {
                        while text.ends_with('\n') {
                            text.pop();
                        }
                    }
                    _ => {
                        let i = at(&mut rng, &text);
                        text.insert_str(i, chars[rng.below(chars.len())]);
                    }
                }
                let syn = h
                    .analyze(Lang::Markdown, text.clone(), prev.as_ref(), None)
                    .unwrap();
                let fresh = whole
                    .analyze(Lang::Markdown, text.clone(), None, None)
                    .unwrap();
                let at = format!("round {round} step {step}: {text:?}");
                // Syntax errors stay in chunks too (#647), but for one in
                // the last chunk of a text without a final line break
                // (trees, kept while typing goes on).
                let was_chunked = prev.as_ref().is_none_or(|p: &crate::Syntax| p.is_chunked());
                assert!(
                    syn.is_chunked() || !text.ends_with('\n') || !was_chunked,
                    "{at}"
                );
                if !syn.is_chunked() {
                    trees += 1;
                    prev = None;
                    continue;
                }
                // A tail updated from older trees with a syntax error may
                // differ until the worker settles it: analysed again from
                // scratch, it must not.
                if syn.may_differ_from_fresh() {
                    let settled = h.analyze(Lang::Markdown, text.clone(), None, None).unwrap();
                    assert_eq!(settled.spans(), fresh.spans(), "settled spans, {at}");
                    assert_eq!(settled.folds(), fresh.folds(), "settled folds, {at}");
                    unsettled += 1;
                } else {
                    assert_eq!(syn.spans(), fresh.spans(), "spans, {at}");
                    assert_eq!(syn.folds(), fresh.folds(), "folds, {at}");
                }
                if parser.parse(&text, None).unwrap().root_node().has_error() {
                    errors += 1;
                }
                if syn.has_tail() {
                    tails += 1;
                }
                prev = Some(syn);
            }
        }
        // Some of them with syntax errors (60 × 25 results in all).
        println!(
            "{errors} results with syntax errors, {tails} with a tail ({unsettled} to settle), {trees} with trees"
        );
        assert!(errors > 5, "{errors} results with syntax errors");
    }

    #[test]
    #[ignore = "temporary"]
    fn tmp_typing_errors() {
        // Type each sample one byte at a time into the middle of a document
        // and report which states have errors, and where.
        let samples = [
            "| a | b |\n|---|---|\n| 1 | 2 |\n",
            "| Name | `code` |\n|------|--------|\n| x | `y` |\n",
            "Some `code` and **bold** and [link](http://x) and <span>x</span>.\n",
            "```rust\nfn f() {}\n```\n",
            "- item\n  - nested\n1. one\n",
            "> quote\n> more\n",
            "<div>\n<p>x</p>\n</div>\n",
            "# Heading\n\nSetext\n======\n",
            "[ref]: http://x \"t\"\n",
            "Text[^1]\n\n[^1]: note\n",
            "$$\nx\n$$\n",
        ];
        let (language, _) = Lang::Markdown.grammar().unwrap();
        let mut p = tree_sitter::Parser::new();
        p.set_language(&language).unwrap();
        let before = "# A\n\nSome text.\n\n## B\n\nMore text here.\n\n";
        let after = "\n\n## C\n\nEnd text.\n";
        for s in samples {
            let mut states = std::collections::BTreeMap::new();
            for i in 1..=s.len() {
                if !s.is_char_boundary(i) { continue; }
                let t = format!("{before}{}{after}", &s[..i]);
                let tree = p.parse(&t, None).unwrap();
                let mut stack = vec![tree.root_node()];
                while let Some(n) = stack.pop() {
                    if n.is_error() || n.is_missing() {
                        let mut chain = vec![if n.is_error() { "ERROR".to_string() } else { format!("MISSING {}", n.kind()) }];
                        let mut a = n.parent();
                        while let Some(x) = a { chain.push(x.kind().to_string()); a = x.parent(); }
                        *states.entry(chain.join("<")).or_insert(0) += 1;
                        continue;
                    }
                    let mut c = n.walk();
                    stack.extend(n.children(&mut c).filter(|c| c.has_error()));
                }
            }
            println!("{:?}: {:?}", &s[..s.len().min(24)], states);
        }
    }

    struct Rng(u64);
    impl Rng {
        fn below(&mut self, n: usize) -> usize {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            (self.0 % n.max(1) as u64) as usize
        }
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
