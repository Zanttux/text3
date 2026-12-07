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
    /// The top-level heading sections, in document lines.
    headings: Vec<folds::Heading>,
    /// The document had a syntax error its chunks cannot keep (see
    /// [`broken`]) when it was last analysed (#680): its spans and folds
    /// were then those of the whole document, analysed with trees that
    /// were dropped at once. Until an analysis from scratch finds none,
    /// an edit is analysed in chunks all the same, [`Self::approximate`].
    has_error: bool,
    /// Analysed in chunks though the document has such an error: the
    /// colours and folds may differ from the whole document's until the
    /// worker analyses it again from scratch (it settles results that
    /// [`crate::Syntax::may_differ_from_fresh`]).
    approximate: bool,
}

impl Chunked {
    /// See [`Chunked::approximate`].
    pub(crate) fn approximate(&self) -> bool {
        self.approximate
    }

    /// After an analysis from scratch found the same colours and folds.
    pub(crate) fn confirm_settled(&mut self) {
        self.approximate = false;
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

/// `line` (with its line break) without the line break and the blanks
/// before it, if it ends in one.
fn delimiter_body(line: &[u8]) -> Option<&[u8]> {
    let line = line
        .strip_suffix(b"\n")
        .or_else(|| line.strip_suffix(b"\r"))?;
    let line = line.strip_suffix(b"\r").unwrap_or(line);
    Some(line.trim_ascii_end())
}

/// The character of a first line that opens front matter, as
/// tree-sitter-md's scanner takes it: up to three spaces, exactly `---`
/// or `+++`, blanks, a line break (#678 review).
fn opener(line: &[u8]) -> Option<u8> {
    let body = delimiter_body(line)?;
    let spaces = body.iter().take_while(|&&b| b == b' ').count();
    match &body[spaces.min(body.len())..] {
        b"---" if spaces <= 3 => Some(b'-'),
        b"+++" if spaces <= 3 => Some(b'+'),
        _ => None,
    }
}

/// Whether `line` (with its line break) closes front matter opened by
/// `c`: exactly three of it at the line's start, blanks, a line break.
fn closer(line: &[u8], c: u8) -> bool {
    delimiter_body(line).is_some_and(|b| b.len() == 3 && b.iter().all(|&x| x == c))
}

/// Whether the first line opens front matter.
fn opens_front_matter(text: &[u8]) -> bool {
    opener(&text[..line_end(text, 0)]).is_some()
}

/// Whether a parse starts with front matter. A text whose first line may
/// open it ends its first chunk only after it (#647: ` ---` opens it too).
fn has_front_matter(root: Node<'_>) -> bool {
    root.named_child(0)
        .is_some_and(|n| matches!(n.kind(), "minus_metadata" | "plus_metadata"))
}

/// Where front matter at the start ends: after the first later line that
/// closes it; the whole text when there is none (it may still be one, so
/// no chunk ends inside it); 0 without one. Its meaning depends on that
/// later line, which a chunk's parse up to a heading inside it would not
/// see (the first chunk's parse confirms it, [`has_front_matter`]).
fn front_matter_end(text: &[u8]) -> usize {
    let first = line_end(text, 0);
    let Some(c) = opener(&text[..first]) else {
        return 0;
    };
    let mut at = first;
    while at < text.len() {
        let end = line_end(text, at);
        if closer(&text[at..end], c) {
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

/// Whether a parse of `len` bytes has a syntax error the chunk cannot
/// keep. Tree-sitter recovers from most errors differently with the text
/// around them (an error in the document takes in the sections before it
/// or the rest of the text after it, one in a table in a list item or in
/// a table's delimiter row the rest of the document too, #647, #678
/// review). Only an error in a table's data row, in a table in the
/// document or a heading's section, stays there (a row being typed);
/// so does the missing line break at the
/// end of a text without one, except in the last chunk (`open_end`),
/// whose parse alone can make it an error.
fn broken(root: Node<'_>, len: usize, open_end: bool) -> bool {
    if !root.has_error() {
        return false;
    }
    if root.is_error() {
        return true;
    }
    // Whether `n` is in a table row (a data row, not the header or the
    // delimiter row) and in errors only, up to the document or a
    // heading's section. An error in a table's header or delimiter row
    // can make the table run on over blank lines and take in what follows
    // (#678 review).
    let in_table = |n: Node<'_>| {
        let mut row = false;
        let mut up = n.parent();
        while let Some(p) = up {
            match p.kind() {
                "document" | "section" => return row,
                "pipe_table_row" | "pipe_table_cell" => row = true,
                "pipe_table" if row => {}
                _ if p.is_error() => {}
                _ => return false,
            }
            up = p.parent();
        }
        false
    };
    let mut stack = vec![root];
    while let Some(n) = stack.pop() {
        if n.is_error() && (open_end || !in_table(n)) {
            return true;
        }
        let at_end = n.start_byte() >= len && !open_end;
        if n.is_missing() && !at_end && !in_table(n) {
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
    /// A syntax error the chunk cannot keep (see [`broken`]).
    Error,
}

/// A chunk, or why there is none.
enum Step {
    Piece(Piece),
    /// [`Parsed::Error`].
    Broken,
    /// Larger than [`MAX`]: the document keeps its trees.
    TooBig,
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
        lenient: bool,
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
        let open_end = ahead == text.len() && text.last() != Some(&b'\n');
        if !lenient && broken(root, source.len(), open_end) {
            return Ok(Parsed::Error);
        }
        let len = end - start;
        // Leniently (the result is approximate anyway, #680), any place a
        // block may start ends a chunk: an error that takes in the rest of
        // the text would otherwise make one chunk of it.
        if end < text.len()
            && !lenient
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
        // Text before the first heading is a section of its own only at
        // the start of the document.
        let headings = folds::markdown_headings(root, len)
            .into_iter()
            .filter(|h| h.row < end_line && (start == 0 || h.level != folds::NO_HEADING))
            .map(|h| folds::Heading {
                row: h.row + start_line,
                last: h.last.map(|l| l + start_line),
                ..h
            })
            .collect();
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
    /// takes in more, twice as much each time. `None` when the chunk would
    /// be larger than [`MAX`] or has a syntax error.
    fn chunk(
        &mut self,
        text: &[u8],
        start: usize,
        start_line: usize,
        stop: Option<(usize, &[usize])>,
        lenient: bool,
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
            match self.piece(text, start, end, start_line, lenient, cancel)? {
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
                Parsed::Error => return Ok(Step::Broken),
            }
        }
        Ok(Step::TooBig)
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
            has_error: false,
            approximate: false,
        };
        let mut spans: Vec<Span> = Vec::new();
        let (mut at, mut line) = (0, 0);
        loop {
            let p = match self.chunk(b, at, line, None, false, cancel)? {
                Step::Piece(p) => p,
                Step::TooBig => return Ok(None),
                Step::Broken => return self.whole(text, cancel),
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
    /// again. `None` when a chunk would be larger than [`MAX`] or has a
    /// syntax error.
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
        // With such an error in the document, the chunks the edit reaches
        // are analysed all the same (#680), and the result is approximate.
        let mut lenient = prev.has_error;
        let mut kept = Chunked {
            starts: starts[..first].to_vec(),
            other: Vec::new(),
            headings: Vec::new(),
            has_error: false,
            approximate: false,
        };
        let mut fresh: Vec<Span> = Vec::new();
        let (mut other, mut headings) = (Vec::new(), Vec::new());
        let (mut at, mut line) = (start, start_line);
        loop {
            let ends: &[usize] = if later.is_empty() { &[] } else { &later };
            let p = match self.chunk(b, at, line, Some((stop, ends)), lenient, cancel)? {
                Step::Piece(p) => p,
                Step::TooBig => return Ok(None),
                // A new such error: this chunk and the rest leniently.
                Step::Broken => {
                    lenient = true;
                    continue;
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
        // None of the old folds and headings stay when the new chunks
        // reach the end (its last line may have no line break).
        let old_end_line = match reused {
            Some(_) => lines(&old_b[..old_end]),
            None => usize::MAX,
        };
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
        kept.has_error = lenient;
        kept.approximate = lenient;
        let region = start..at;
        let spans = crate::incremental::splice(prev_spans, fresh, &region, edit);
        let folds = kept.folds(b);
        Ok(Some(((kept, spans, folds), region)))
    }

    /// A document with a syntax error its chunks cannot keep, analysed
    /// whole from scratch for its spans and folds, as without chunks; its
    /// trees are dropped once those are taken (#680). The chunks for later
    /// edits are cut where the whole document's tree has a block at the
    /// top level, else (after an error that takes in the rest) at the next
    /// place one may start. `None` when the trees cannot be parsed.
    fn whole(
        &mut self,
        text: &str,
        cancel: Option<&AtomicUsize>,
    ) -> Result<Option<Analysis>, HighlightError> {
        let b = text.as_bytes();
        let (top, mut spans) = self.analyze_fresh(Lang::Markdown, b, cancel)?;
        let Some(tree) = top.tree.as_ref() else {
            return Ok(None);
        };
        let root = tree.root_node();
        let mut folds = folds::collect(Lang::Markdown, root, b);
        let (_, target, max) = self.md_chunks;
        let mut starts = vec![0];
        let mut at = 0;
        while let Some(first) = next_boundary(b, at + target.max(1)) {
            // The first place the whole tree confirms within `max`, else
            // the first candidate.
            let mut end = first;
            let mut c = Some(first);
            while let Some(x) = c.filter(|&x| x - at <= max) {
                let after_break = at > 0 || !opens_with_break(root) || heading_line(b, x);
                if top_block_at(root, x) && after_break {
                    end = x;
                    break;
                }
                c = next_boundary(b, x + 1);
            }
            starts.push(end);
            at = end;
        }
        let kept = Chunked {
            starts,
            other: folds::collect_with(Lang::Markdown, root, b, true),
            headings: folds::markdown_headings(root, b.len()),
            has_error: true,
            approximate: false,
        };
        spans.shrink_to_fit();
        folds.shrink_to_fit();
        Ok(Some((kept, spans, folds)))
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
            assert!(!fresh.is_chunked());
            // In chunks whatever the syntax errors (#680), and equal to the
            // whole document's analysis, or flagged until settled: then
            // the analysis from scratch is.
            assert!(syn.is_chunked(), "trees for text {i}: {t:?}");
            if syn.may_differ_from_fresh() {
                assert!(has_top_error(t) || prev.is_some(), "text {i}: {t:?}");
                let settled = h.analyze(Lang::Markdown, (*t).into(), None, None).unwrap();
                assert!(settled.is_chunked() && !settled.may_differ_from_fresh());
                assert_eq!(
                    settled.spans(),
                    fresh.spans(),
                    "settled spans of text {i}: {t:?}"
                );
                assert_eq!(
                    settled.folds(),
                    fresh.folds(),
                    "settled folds of text {i}: {t:?}"
                );
            } else {
                assert_eq!(syn.spans(), fresh.spans(), "spans of text {i}: {t:?}");
                assert_eq!(syn.folds(), fresh.folds(), "folds of text {i}: {t:?}");
                assert!(syn.is_fresh());
            }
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

    /// Code injected into a fence with a syntax error colours as in the
    /// whole document: Tree-sitter's recovery counts the text before a
    /// layer, so injected layers are parsed as if they began the text
    /// (#682).
    #[test]
    fn injected_code_parses_where_it_is_in_the_document() {
        let t = "z\nafter\n\nmore\n# C\nx\nz\nend\n[^1]: note\n\nend\n# B\n\nlist:\n * - a\n---\n\n\tcode\n\ny\n```` h\nlazy";
        for target in [1, 16, 64] {
            check(target, &[t]);
        }
        let mut long = String::new();
        for i in 0..60 {
            long.push_str(&format!(
                "## Part {i}\n\nSome *text*.\n\n```c\nint x{i} = ;\nlazy {i}\n```\n\n"
            ));
        }
        check(64, &[&long, &long[..long.len() - 5]]);
    }

    /// The same injected code with a syntax error colours the same at
    /// the start of a document and 21 lines down, relative to where it
    /// is (#682): a C fence left open at the end of the text (`lazy`, a
    /// type name 21 lines down before the fix) and an HTML `<script>`.
    #[test]
    fn injected_errors_colour_the_same_at_any_line() {
        let fill = "text\n\n".repeat(10) + "x\n";
        assert_eq!(fill.matches('\n').count(), 21);
        for (block, after) in [
            ("```h\nlazy", ""),
            ("<script>\nx y\nlet = ;\n</script>\n", "\nend\n"),
        ] {
            let mut h = Highlighter::new();
            let mut relative = |t: String| {
                let at = t.find(block).unwrap();
                let syn = h.analyze(Lang::Markdown, t.clone(), None, None).unwrap();
                syn.spans()
                    .iter()
                    .filter(|s| s.range.start >= at && s.range.end <= at + block.len())
                    .map(|s| (s.range.start - at..s.range.end - at, s.style))
                    .collect::<Vec<_>>()
            };
            let top = relative(format!("{block}{after}"));
            let down = relative(format!("{fill}\n{block}{after}"));
            assert!(!top.is_empty(), "{block:?}");
            assert_eq!(top, down, "{block:?}");
        }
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

    /// Whether the whole text parses with a syntax error the chunks cannot
    /// keep (see [`super::broken`]).
    fn has_top_error(t: &str) -> bool {
        let (language, _) = Lang::Markdown.grammar().unwrap();
        let mut p = tree_sitter::Parser::new();
        p.set_language(&language).unwrap();
        let tree = p.parse(t, None).unwrap();
        super::broken(tree.root_node(), t.len(), !t.ends_with('\n'))
    }

    /// A table typed one character at a time into a large document stays
    /// in chunks, though its rows are syntax errors on the way (#647).
    #[test]
    fn typing_a_table_stays_in_chunks() {
        let table = "| Name | `code` |\n|------|--------|\n| x | `y` |\n";
        let mut doc = String::new();
        for i in 0..40 {
            doc.push_str(&format!("## Part {i}\n\nSome *text* and `code`.\n\n"));
        }
        let at = doc.len() / 2;
        let at = doc[..at].rfind("## ").unwrap();
        let texts: Vec<String> = (0..=table.len())
            .map(|n| format!("{}{}\n{}", &doc[..at], &table[..n], &doc[at..]))
            .collect();
        let refs: Vec<&str> = texts.iter().map(String::as_str).collect();
        let errors = refs.iter().filter(|t| {
            let (language, _) = Lang::Markdown.grammar().unwrap();
            let mut p = tree_sitter::Parser::new();
            p.set_language(&language).unwrap();
            p.parse(t, None).unwrap().root_node().has_error()
        });
        assert!(
            errors.count() > 0,
            "the table makes syntax errors on the way"
        );
        let mut h = Highlighter::new();
        h.set_markdown_chunks(0, 64, usize::MAX);
        let mut whole = Highlighter::new();
        let mut prev = None;
        for t in refs {
            let syn = h
                .analyze(Lang::Markdown, t.into(), prev.as_ref(), None)
                .unwrap();
            let fresh = whole.analyze(Lang::Markdown, t.into(), None, None).unwrap();
            assert!(syn.is_chunked(), "{t:?}");
            assert_eq!(syn.spans(), fresh.spans(), "{t:?}");
            assert_eq!(syn.folds(), fresh.folds(), "{t:?}");
            prev = Some(syn);
        }
    }

    /// Markdown that is easy to get wrong at a chunk's edge, one
    /// construct per document (#642 review).
    const ADVERSARIAL: [&str; 46] = [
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
        // Syntax errors (#647): in a table row (kept in the chunk), in the
        // document (taking in what follows, so the trees are kept).
        "# A\n\n| a | b |\n|---|---|\n| 1 \n\nafter\n\n## B\n\n| x | `y\n|--|--|\n\nend\n",
        "# A\n\ntext\n\n## B\n\nx a *b\n\n| `y |\n|--\n```\n**b\n*\n# C ###\n# D\n\nmore\n",
        "# A\n\nafter\n\n| `y |\n|--\n```\nend\na\n\nx\n]]`>\n\n> # A\n\ntext\n\n\tcode\n\n## I<!-- c\n>\na\n\n---\n\n",
        // A table in a list item with an error takes in the rest (#678
        // review), tables in quotes and list items.
        "- | a |\n  |--\n\nlist:\n\n| a | b |\n-c\nx\"\n\n|----|---|\n\t# not\n\n# B\n\nz\nend\n",
        "> | a | b |\n> |---|---|\n> | 1 \n\nafter\n\n# B\n\nz\n",
        "- | x | y |\n  |---|---|\n  | 1 | 2 |\n\nafter\n\n## C\n\nz\n",
        // An error in a delimiter row: the table takes in the rest.
        "| x | y |\n|---|---# H\n|\n| 1 | 2 |\n\nte|\n  |--\n\n- | a\n\nd\n---\ntitle: x\n",
        // First lines that do not open front matter.
        "-----\n\ntext\n\n# A\n\nmore\n---\n\nend\n",
        "\t---\n\ntext\n\n# A\n\n++++\n\n    ---\nb\n---\n\nend\n",
        // Injected code with a syntax error, after many lines (#682).
        "z\nafter\n\nmore\n# C\nx\nz\nend\n[^1]: note\n\nend\n# B\n\nlist:\n * - a\n---\n\n\tcode\n\ny\n```` h\nlazy",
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
        let (chunked, with_errors, trees, approximate) = edit_fuzz(0x2545_f491_4f6c_dd1d, 60);
        // Most results are in chunks (60 × 25 in all), some with syntax
        // errors the chunks keep.
        println!(
            "{chunked} results in chunks ({with_errors} with syntax errors, {approximate} to settle), {trees} with trees"
        );
        assert!(chunked > 1000, "{chunked} results in chunks");
        assert!(
            with_errors > 10,
            "{with_errors} chunked results with syntax errors"
        );
    }

    /// [`edit_fuzz_in_tiny_chunks`] at length, reproducibly:
    /// `TEXT3_FUZZ_SEED=<u64, 0x… or decimal> TEXT3_FUZZ_ROUNDS=<n>
    /// cargo test --release -p text3-language --lib long_edit_fuzz --
    /// --ignored --nocapture` (docs/TESTING.md).
    #[test]
    #[ignore = "slow; run in release with a seed and rounds"]
    fn long_edit_fuzz() {
        let var = |k: &str, d: u64| {
            std::env::var(k).ok().map_or(d, |v| {
                v.strip_prefix("0x").map_or_else(
                    || v.replace('_', "").parse().unwrap(),
                    |h| u64::from_str_radix(&h.replace('_', ""), 16).unwrap(),
                )
            })
        };
        let seed = var("TEXT3_FUZZ_SEED", 0x2545_f491_4f6c_dd1d);
        let rounds = var("TEXT3_FUZZ_ROUNDS", 3000) as usize;
        let (chunked, with_errors, trees, approximate) = edit_fuzz(seed, rounds);
        println!(
            "seed {seed:#x}, {rounds} rounds: {chunked} results in chunks ({with_errors} with syntax errors, {approximate} to settle), {trees} with trees"
        );
    }

    /// Results in chunks (with syntax errors among them) and with trees.
    fn edit_fuzz(seed: u64, rounds: usize) -> (usize, usize, usize, usize) {
        let pieces: Vec<&str> = ADVERSARIAL
            .iter()
            .flat_map(|t| t.split_inclusive("\n\n"))
            .collect();
        let chars = [
            "\n", "#", " ", "`", "*", "-", ">", "<", "x", "\n\n", "```\n", "# H\n",
        ];
        let mut rng = Rng(seed);
        let mut h = Highlighter::new();
        let mut whole = Highlighter::new();
        let (mut chunked, mut with_errors, mut trees, mut approximate) = (0, 0, 0, 0);
        let (language, _) = Lang::Markdown.grammar().unwrap();
        let mut parser = tree_sitter::Parser::new();
        parser.set_language(&language).unwrap();
        for round in 0..rounds {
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
                // A syntax error the chunks cannot keep keeps the trees
                // (`Parsed::Error`) until the next analysis from scratch.
                if syn.is_chunked() {
                    // Flagged until settled with a syntax error the chunks
                    // cannot keep (#680): then the analysis from scratch
                    // equals the whole document's.
                    if syn.may_differ_from_fresh() {
                        let settled = h.analyze(Lang::Markdown, text.clone(), None, None).unwrap();
                        assert!(settled.is_chunked(), "settled in chunks, {at}");
                        assert!(!settled.may_differ_from_fresh(), "{at}");
                        assert_eq!(settled.spans(), fresh.spans(), "settled spans, {at}");
                        assert_eq!(settled.folds(), fresh.folds(), "settled folds, {at}");
                        approximate += 1;
                    } else {
                        assert_eq!(syn.spans(), fresh.spans(), "spans, {at}");
                        assert_eq!(syn.folds(), fresh.folds(), "folds, {at}");
                    }
                    chunked += 1;
                    if parser.parse(&text, None).unwrap().root_node().has_error() {
                        with_errors += 1;
                    }
                    prev = Some(syn);
                } else {
                    trees += 1;
                    prev = None;
                }
            }
        }
        (chunked, with_errors, trees, approximate)
    }

    /// The process heap in MiB from macOS's `heap` (NaN elsewhere).
    fn heap_mib() -> f64 {
        let Ok(out) = std::process::Command::new("/usr/bin/heap")
            .arg(std::process::id().to_string())
            .output()
        else {
            return f64::NAN;
        };
        let text = String::from_utf8_lossy(&out.stdout);
        text.lines()
            .rfind(|l| l.starts_with("All zones:") && l.ends_with("bytes)"))
            .and_then(|l| {
                l.rsplit('(')
                    .next()?
                    .split_whitespace()
                    .next()?
                    .parse::<f64>()
                    .ok()
            })
            .map_or(f64::NAN, |b| b / 1048576.0)
    }

    /// Typing a syntax error into 2 MiB of Markdown (#647): time per
    /// keystroke and heap with the analysis held, typing a table (errors
    /// inside its rows on the way) and a broken table (an error in the
    /// document, which keeps the trees). `cargo test --release -p
    /// text3-language --lib bench_markdown_syntax_error -- --ignored
    /// --nocapture`.
    #[test]
    #[ignore = "benchmark; run in release"]
    fn bench_markdown_syntax_error() {
        let mut doc = String::new();
        let mut i = 0;
        while doc.len() < 2 << 20 {
            doc.push_str(&format!(
                "## Section {i}\n\nSome *emphasis*, **strong** and `code {i}` with a [link](https://example.com/{i}).\n\n- item one\n- item two\n\n```rust\nfn f{i}() -> u32 {{ {i} }}\n```\n\n> A quote.\n\n"
            ));
            i += 1;
        }
        let at = doc[..doc.len() / 2].rfind("## ").unwrap();
        for (name, typed) in [
            (
                "table",
                "| a | b |\n|---|---|\n| 1 | 2 |\n| Name | `code` |\n",
            ),
            ("broken table", "| `y |\n|--\n**b\n"),
            ("open fence", "```\ncode\n"),
        ] {
            let mut h = Highlighter::new();
            let mut syn = h.analyze(Lang::Markdown, doc.clone(), None, None).unwrap();
            let base = heap_mib();
            let mut times = Vec::new();
            let mut peak = base;
            for n in 1..=typed.len() {
                let text = format!("{}{}\n\n{}", &doc[..at], &typed[..n], &doc[at..]);
                let t = std::time::Instant::now();
                syn = h.analyze(Lang::Markdown, text, Some(&syn), None).unwrap();
                times.push(t.elapsed().as_secs_f64() * 1e3);
                peak = peak.max(heap_mib());
            }
            let end = heap_mib();
            let mut sorted = times.clone();
            sorted.sort_by(f64::total_cmp);
            // The worker's check once typing pauses: from scratch.
            let flagged = syn.may_differ_from_fresh();
            let text = syn.text().to_owned();
            let t = std::time::Instant::now();
            let settled = h.analyze(Lang::Markdown, text, None, None).unwrap();
            let settle_ms = t.elapsed().as_secs_f64() * 1e3;
            drop(syn);
            let after_settle = heap_mib();
            println!(
                "{name}: {} keys, median {:.1} ms, max {:.1} ms; heap before {base:.1} MiB, peak {peak:.1}, after {end:.1}; flagged {flagged}, settled in {settle_ms:.0} ms (in chunks {}), heap then {after_settle:.1}",
                times.len(),
                sorted[sorted.len() / 2],
                sorted[sorted.len() - 1],
                settled.is_chunked()
            );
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
