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
//! A block quote at the top level is cut the same way at its paragraphs
//! (#760): where a paragraph starts right in the quote after a blank
//! quote line (`>`), nothing else is open, and the text from there on
//! parses as a quote of its own but for the quote's node. Its fold
//! reaches over the chunks and is made from their parts ([`QuotePart`]).
//!
//! A paragraph cannot be cut. In a block too large for a chunk, an edit in
//! a paragraph's line that cannot change the blocks moves the block tree
//! instead of parsing it again, and parses the inline text only around the
//! edit ([`Highlighter::paragraph_update`], #760).
//!
//! Folds: those inside a chunk come from its parse; Markdown's heading
//! sections reach over chunks and are folded from the list of headings
//! ([`folds::markdown_sections`]).

use std::ops::Range;
use std::sync::atomic::AtomicUsize;

use tree_sitter::{InputEdit, Node, Point, Range as TsRange};

use crate::layers::{self, Layer};
use crate::{HighlightError, Highlighter, Lang, Span, folds};

/// Markdown documents from this size are analysed in chunks.
pub(crate) const FROM: usize = 256 * 1024;

/// The size a chunk is cut at, at the next block start.
pub(crate) const TARGET: usize = 8 * 1024;

/// The largest chunk: an edit in it parses it again (about 15 ms at this
/// size). A larger block is a chunk of its own with its trees: a fenced
/// block's content parsed by its language (#716), any other block (a long
/// list or table, a fence left open while typing) as a document of its
/// own (#647).
pub(crate) const MAX: usize = 4 * TARGET;

/// A key in a paragraph of a large block highlights this part of
/// `incremental::AROUND` each way of it, 8 KiB, more than a screen, and
/// parses twice that (#760): Markdown's inline grammar takes about 0.3 ms
/// a KiB, whatever was parsed before. The rest is settled later.
const PARAGRAPH_PART: usize = 4;

/// A document with a syntax error its chunks cannot keep is parsed from
/// this many chunks before the error, not from its start (#577), and only
/// when the error leaves them alone. Tree-sitter may take blocks before an
/// error into it; it weighs that by the text taken in, so an error that
/// stops short of these does not reach further back in the whole document.
/// (Compared on random documents: with 2 chunks and more, no difference.)
const BEFORE_ERROR: usize = 3;

/// A chunk holding a fenced block too large for a chunk (#716): the
/// block grammar parses the chunk without the block's content, and the
/// content is parsed by its own language, as in the whole document. Its
/// trees are kept, so typing in the content parses only that again.
#[derive(Clone)]
struct Fence {
    /// Where the chunk starts.
    start: usize,
    /// The content: from the line after the opening line to the closing
    /// line.
    hole: Range<usize>,
    /// The fence's character and length: a line of at least as many of
    /// it closes the block.
    mark: (u8, usize),
    /// The block grammar's layer, the content's injected into it; `None`
    /// once dropped ([`Chunked::drop_trees`]).
    layer: Option<Box<Layer>>,
    /// The content was parsed again from its tree since the chunk was
    /// analysed from scratch.
    updated: bool,
    /// The content's layer and colours were taken over from a result that
    /// could differ from an analysis from scratch (#728 review, fuzz seed
    /// 7): so can this one, until settled.
    inherited: bool,
    /// An update of the content highlighted only `incremental::AROUND`
    /// each way of the edit, as in a large text with trees (#693): the
    /// rest keeps its earlier colours until the result is settled.
    capped: bool,
}

impl Fence {
    /// Whether its colours could differ from an analysis from scratch.
    fn may_differ(&self) -> bool {
        self.inherited
            || self.capped
            || (self.updated
                && self
                    .layer
                    .as_deref()
                    .is_some_and(layers::may_differ_from_fresh))
    }
}

impl std::fmt::Debug for Fence {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Fence")
            .field("start", &self.start)
            .field("hole", &self.hole)
            .field("updated", &self.updated)
            .field("inherited", &self.inherited)
            .field("capped", &self.capped)
            .finish_non_exhaustive()
    }
}

/// A chunk holding a block too large for a chunk, with no place in it
/// where a block starts at the top level: a long list, table, quote or
/// HTML block (#647). It is analysed as a document of its own, with the
/// line after it as other chunks are, and its trees are kept, so an edit
/// in it parses only that again, from its trees, instead of the whole
/// document keeping trees.
#[derive(Debug, Clone)]
struct Big {
    /// Where the chunk starts.
    start: usize,
    /// The chunk and the line after it (when one follows), analysed with
    /// trees. Shared: a result is copied for every edit elsewhere, and a
    /// deep copy of a large block's analysis took milliseconds (#760).
    syn: std::sync::Arc<crate::Syntax>,
}

/// What is kept of a document analysed in chunks.
#[derive(Debug, Clone)]
pub(crate) struct Chunked {
    /// Where each chunk starts; the first at 0.
    starts: Vec<usize>,
    /// The folds inside chunks, in document lines.
    other: Vec<Range<usize>>,
    /// The top-level heading sections, in document lines.
    headings: Vec<folds::Heading>,
    /// The parts of top-level block quotes cut by chunks (#760), in
    /// document lines and order: the quotes are folded from them.
    quotes: Vec<QuotePart>,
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
    /// With [`Self::has_error`]: the chunks before this one's start are as
    /// in a document without the error, each analysed alone and
    /// found whole; settling goes on from here (#577). 0 when none are.
    clean: usize,
    /// The chunks holding a large fenced block, by start.
    fences: Vec<Fence>,
    /// The chunks holding another block too large for a chunk, by start.
    bigs: Vec<Big>,
}

/// Buffers of a replaced analysis that the next update of a large
/// Markdown document fills instead of allocating its own
/// ([`Highlighter::recycle`], #821).
#[derive(Default)]
pub(crate) struct Spare {
    /// For the folds.
    pub(crate) folds: Vec<Range<usize>>,
    /// For the line index the folds are found with.
    pub(crate) lines: Vec<u32>,
    /// For [`Chunked`]'s lists of the same names.
    other: Vec<Range<usize>>,
    headings: Vec<folds::Heading>,
    quotes: Vec<QuotePart>,
}

impl Spare {
    /// Keep the lists of `old` for the next update.
    pub(crate) fn keep(&mut self, old: Chunked) {
        self.other = old.other;
        self.headings = old.headings;
        self.quotes = old.quotes;
    }

    /// Whether it holds any memory.
    pub(crate) fn holds(&self) -> bool {
        self.folds.capacity() > 0
            || self.lines.capacity() > 0
            || self.other.capacity() > 0
            || self.headings.capacity() > 0
            || self.quotes.capacity() > 0
    }
}

/// `spare`, emptied, with room for `n` items: a spare list far larger
/// than that (another document's) is not kept in the result.
pub(crate) fn reuse<T>(spare: &mut Vec<T>, n: usize) -> Vec<T> {
    let mut v = std::mem::take(spare);
    v.clear();
    if v.capacity() > 2 * n + 64 {
        v = Vec::new();
    }
    if v.capacity() < n {
        v.reserve_exact(n);
    }
    v
}

impl Chunked {
    /// A copy whose lists of folds, headings and quote parts are made in
    /// `spare`'s buffers (#821).
    fn clone_with(&self, spare: &mut Spare) -> Self {
        let mut other = reuse(&mut spare.other, self.other.len());
        other.extend_from_slice(&self.other);
        let mut headings = reuse(&mut spare.headings, self.headings.len());
        headings.extend_from_slice(&self.headings);
        let mut quotes = reuse(&mut spare.quotes, self.quotes.len());
        quotes.extend_from_slice(&self.quotes);
        Self {
            starts: self.starts.clone(),
            other,
            headings,
            quotes,
            has_error: self.has_error,
            approximate: self.approximate,
            clean: self.clean,
            fences: self.fences.clone(),
            bigs: self.bigs.clone(),
        }
    }

    /// Nothing analysed yet.
    fn empty() -> Self {
        Self {
            starts: Vec::new(),
            other: Vec::new(),
            headings: Vec::new(),
            quotes: Vec::new(),
            has_error: false,
            approximate: false,
            clean: 0,
            fences: Vec::new(),
            bigs: Vec::new(),
        }
    }

    /// Only the chunks before the one starting at `at`, on line `row`, as
    /// a document without a syntax error so far.
    fn truncate(&mut self, at: usize, row: usize) {
        self.starts.retain(|&s| s < at);
        self.other.retain(|f| f.start < row);
        self.headings.retain(|h| h.row < row);
        self.quotes.retain(|q| q.row < row);
        self.fences.retain(|f| f.start < at);
        self.bigs.retain(|g| g.start < at);
        self.has_error = false;
        self.approximate = false;
        self.clean = 0;
    }

    /// Whether an analysis from scratch could give other colours or folds:
    /// [`Chunked::approximate`], or a fenced block's content updated from
    /// its tree in a way that can differ from a fresh parse (as in a
    /// document with trees, `layers::may_differ_from_fresh`).
    pub(crate) fn may_differ(&self) -> bool {
        self.approximate
            || self.bigs.iter().any(|g| g.syn.may_differ_from_fresh())
            || self.fences.iter().any(Fence::may_differ)
    }

    /// After an analysis from scratch found the same colours and folds.
    /// `false` when a fenced block's layer has a syntax error, as
    /// [`crate::Syntax::confirm_settled`].
    pub(crate) fn confirm_settled(&mut self) -> bool {
        self.approximate = false;
        let mut clean = true;
        for f in &mut self.fences {
            if let Some(l) = &mut f.layer {
                let ok = layers::clear_incremental(l);
                clean &= ok;
                f.updated &= !ok;
            }
            f.inherited = false;
            f.capped = false;
        }
        for g in &mut self.bigs {
            clean &= std::sync::Arc::make_mut(&mut g.syn).confirm_settled();
        }
        clean
    }

    #[cfg(test)]
    pub(crate) fn fence_count(&self) -> usize {
        self.fences.len()
    }

    #[cfg(test)]
    pub(crate) fn big_count(&self) -> usize {
        self.bigs.len()
    }

    #[cfg(test)]
    pub(crate) fn bigs_at_starts(&self) -> bool {
        self.bigs.iter().all(|g| self.starts.contains(&g.start))
    }

    #[cfg(test)]
    pub(crate) fn big_syntaxes(&self) -> Vec<&crate::Syntax> {
        self.bigs.iter().map(|g| &*g.syn).collect()
    }

    #[cfg(test)]
    pub(crate) fn quote_cut_count(&self) -> usize {
        self.quotes.len()
    }

    /// Free the fenced blocks' trees: an edit in such a block then
    /// analyses its chunk again from scratch.
    pub(crate) fn drop_trees(&mut self) {
        for f in &mut self.fences {
            f.layer = None;
        }
        for g in &mut self.bigs {
            std::sync::Arc::make_mut(&mut g.syn).drop_trees();
        }
    }
}

/// What is kept of a document analysed in chunks, its spans and folds.
type Analysis = (Chunked, Vec<Span>, Vec<Range<usize>>);

/// The part in one chunk of a block quote at the top level that a chunk
/// starts or ends in (#760). The quote's fold reaches over chunks, so it
/// is left out of the chunks' folds and made from its parts
/// ([`Chunked::folds`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct QuotePart {
    /// The line it starts on.
    row: usize,
    /// It goes on from the part before it: the chunk starts in the quote.
    cont: bool,
    /// The first line shown after the quote's fold, when the quote ends in
    /// this chunk; `None` when it goes on in the next one.
    end: Option<usize>,
}

/// The parts of block quotes at the top level that a chunk of `root` (in
/// its own bytes and lines, from `from` to `to`) starts or ends in, which
/// `cut_start` and `cut_end` tell, moved by `rows`, and those quotes'
/// nodes ([`Node::id`]): the chunk's own folds leave them out, so the
/// folds of what starts on their first line are as in the whole document
/// (a table on a chunk's first line). `source` is the text `root` was
/// parsed from.
fn cut_quotes(
    root: Node<'_>,
    source: &[u8],
    from: usize,
    to: usize,
    (cut_start, cut_end): (bool, bool),
    rows: usize,
) -> (Vec<QuotePart>, Vec<usize>) {
    if !cut_start && !cut_end {
        return (Vec::new(), Vec::new());
    }
    // The quotes at the top level.
    let mut quotes = Vec::new();
    let mut stack = vec![root];
    while let Some(n) = stack.pop() {
        let mut c = n.walk();
        for child in n.children(&mut c) {
            match child.kind() {
                "section" if child.end_byte() > from && child.start_byte() <= to => {
                    stack.push(child)
                }
                "block_quote" if child.end_byte() > from && child.start_byte() <= to => {
                    quotes.push(child)
                }
                _ => {}
            }
        }
    }
    quotes.sort_by_key(Node::start_byte);
    let first = quotes
        .iter()
        .find(|q| cut_start && q.start_byte() == from)
        .copied();
    let last = quotes
        .iter()
        .find(|q| cut_end && q.start_byte() < to && q.end_byte() > to)
        .copied();
    let mut nodes: Vec<Node<'_>> = [first, last].into_iter().flatten().collect();
    nodes.dedup();
    let parts = nodes
        .iter()
        .map(|&q| QuotePart {
            row: q.start_position().row + rows,
            cont: first == Some(q),
            end: (last != Some(q)).then(|| folds::markdown_fold_end(q, source) + rows),
        })
        .collect();
    (parts, nodes.iter().map(Node::id).collect())
}

/// One chunk's analysis, in document bytes and lines.
struct Piece {
    end: usize,
    spans: Vec<Span>,
    other: Vec<Range<usize>>,
    headings: Vec<folds::Heading>,
    quotes: Vec<QuotePart>,
    fence: Option<Fence>,
    big: Option<Big>,
}

/// Whether the chunk from `start` to `end` starts and ends in a block
/// quote, at a paragraph in it ([`quote_paragraph_at`]): a place a chunk
/// starts at the top level never starts with `>` ([`next_boundary`]).
fn cuts(text: &[u8], start: usize, end: usize) -> (bool, bool) {
    (
        start > 0 && text.get(start) == Some(&b'>'),
        end < text.len() && text.get(end) == Some(&b'>'),
    )
}

/// A fence opening on the line at `at` at column 0 (one indented takes
/// its indent off its content lines; those stay whole-document chunks):
/// its character and length.
fn fence_opener(text: &[u8], at: usize) -> Option<(u8, usize)> {
    let c = *text.get(at)?;
    if c != b'`' && c != b'~' {
        return None;
    }
    let n = text[at..].iter().take_while(|&&b| b == c).count();
    let end = line_end(text, at);
    // A backtick fence's info string has no backtick.
    (n >= 3 && !(c == b'`' && text[at + n..end].contains(&b'`'))).then_some((c, n))
}

/// Whether the line at `at` could close a fence of `mark`: up to three
/// spaces, at least as many of its character, blanks.
fn fence_closer(text: &[u8], at: usize, (c, n): (u8, usize)) -> bool {
    let line = &text[at..line_end(text, at)];
    let spaces = line.iter().take(4).take_while(|&&b| b == b' ').count();
    if spaces > 3 {
        return false;
    }
    let rest = &line[spaces..];
    let k = rest.iter().take_while(|&&b| b == c).count();
    k >= n && rest[k..].iter().all(u8::is_ascii_whitespace)
}

/// Whether a line in `text[from..to]` (whole lines) might close a fence of
/// `mark`'s character, generously: three of it after any blanks.
fn may_close(text: &[u8], from: usize, to: usize, c: u8) -> bool {
    let mut at = from;
    while at < to {
        let end = line_end(text, at);
        let line = text[at..end].trim_ascii_start();
        if line.len() >= 3 && line[..3].iter().all(|&b| b == c) {
            return true;
        }
        at = end;
    }
    false
}

/// A fenced block found by [`find_fence`].
struct Found {
    /// Where its opening line starts.
    open: usize,
    /// Its fence's character and length.
    mark: (u8, usize),
    /// Its content: the lines up to its closing line.
    hole: Range<usize>,
    /// The end of its closing line.
    close_end: usize,
}

/// The first fence opening at column 0 at a line start in `from..to`;
/// `None` without one, or when it is not closed.
fn find_fence(text: &[u8], from: usize, to: usize) -> Option<Found> {
    let mut at = from;
    if at > 0 && text.get(at - 1) != Some(&b'\n') {
        at = line_end(text, at);
    }
    while at < to.min(text.len()) {
        if let Some(mark) = fence_opener(text, at) {
            let c0 = line_end(text, at);
            let mut l = c0;
            while l < text.len() {
                if fence_closer(text, l, mark) {
                    let close_end = line_end(text, l);
                    // Lines are read up to `\n` here; a lone `\r` also ends
                    // a line for Markdown, and could hide the real closing
                    // line inside one of ours. Such a block keeps the trees.
                    if bare_cr(&text[at..close_end]) {
                        return None;
                    }
                    // A closing line without a line break at the end.
                    return (text.get(close_end - 1) == Some(&b'\n')).then_some(Found {
                        open: at,
                        mark,
                        hole: c0..l,
                        close_end,
                    });
                }
                l = line_end(text, l);
            }
            return None;
        }
        at = line_end(text, at);
    }
    None
}

/// The point (row, column in bytes) of byte `at`, counting from `from` on
/// row `row`.
fn point(text: &[u8], from: usize, row: usize, at: usize) -> Point {
    let part = &text[from..at];
    let rows = lines(part);
    let column = match part.iter().rposition(|&b| b == b'\n') {
        Some(i) => part.len() - i - 1,
        None => {
            let line_start = text[..from]
                .iter()
                .rposition(|&b| b == b'\n')
                .map_or(0, |i| i + 1);
            at - line_start
        }
    };
    Point::new(row + rows, column)
}

fn ts_range(text: &[u8], from: usize, row: usize, r: Range<usize>) -> TsRange {
    TsRange {
        start_byte: r.start,
        end_byte: r.end,
        start_point: point(text, from, row, r.start),
        end_point: point(text, from, row, r.end),
    }
}

/// Whether `text` has a `\r` that is not followed by `\n`.
fn bare_cr(text: &[u8]) -> bool {
    text.iter()
        .enumerate()
        .any(|(i, &b)| b == b'\r' && text.get(i + 1) != Some(&b'\n'))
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

/// Whether the line starting at `at` is a block quote's line that may
/// start a paragraph (#760): `> ` and a character that does not start
/// another block (a blank, a nested quote, a heading, a fence, HTML, a
/// table, a bullet). The chunk's parse decides ([`quote_paragraph_at`]);
/// this only leaves out places it would refuse.
fn quote_text_line(text: &[u8], at: usize) -> bool {
    if !text[at..].starts_with(b"> ") {
        return false;
    }
    match text.get(at + 2) {
        None => false,
        Some(c) if c.is_ascii_whitespace() => false,
        Some(b'>' | b'#' | b'`' | b'~' | b'<' | b'|') => false,
        Some(b'-' | b'+' | b'*') => !matches!(text.get(at + 3), Some(b' ' | b'\t')),
        Some(_) => true,
    }
}

/// Whether `line` (without its line break) is a blank line of a block
/// quote: `>` and blanks.
fn blank_quote_line(line: &[u8]) -> bool {
    line.first() == Some(&b'>') && line[1..].iter().all(u8::is_ascii_whitespace)
}

/// The first line start at or after `from` (and after 0 and any front
/// matter) where a block may start at the top level: an ATX heading, or a
/// letter or digit after a blank line (not `---` or `+++`, which would
/// open front matter in a chunk of its own). Or where a paragraph may
/// start in a block quote at the top level (#760): a quote's line of text
/// (`> ` and a letter or digit) after a blank one (`>`), so a large quote
/// is analysed in chunks too ([`block_start_at`]).
fn next_boundary(text: &[u8], from: usize) -> Option<usize> {
    next_boundary_in(text, from, true)
}

/// [`next_boundary`], with a block quote's paragraphs only when `quotes`.
fn next_boundary_in(text: &[u8], from: usize, quotes: bool) -> Option<usize> {
    let mut at = from.max(1).max(front_matter_end(text));
    if at >= text.len() {
        return None;
    }
    if text.get(at - 1) != Some(&b'\n') {
        at = line_end(text, at);
    }
    // Whether the line before `at` is blank, or a blank quote line.
    let before = text[..at - 1]
        .iter()
        .rposition(|&b| b == b'\n')
        .map_or(0, |i| i + 1);
    let mut blank = text[before..at - 1].iter().all(u8::is_ascii_whitespace);
    let mut blank_quote = blank_quote_line(&text[before..at - 1]);
    while at < text.len() {
        // Not on a last line without a line break: Tree-sitter parses a
        // text of one such line on its own as an error (`# B`).
        let last = line_end(text, at) == text.len() && text.last() != Some(&b'\n');
        if !last
            && (heading_line(text, at)
                || (blank && text[at].is_ascii_alphanumeric())
                || (quotes && blank_quote && quote_text_line(text, at)))
        {
            return Some(at);
        }
        let end = line_end(text, at);
        let line = &text[at..end];
        blank = line.iter().all(u8::is_ascii_whitespace);
        blank_quote = blank_quote_line(line.strip_suffix(b"\n").unwrap_or(line));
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
            // Not a section in a quote or list (#760: a quote's line
            // starts with its marker, a block of the quote's section).
            return at_top(node);
        }
        node = parent;
    }
    false
}

/// Whether `node` is in the document or in its heading sections only.
fn at_top(node: Node<'_>) -> bool {
    let mut up = node.parent();
    while let Some(p) = up {
        match p.kind() {
            "document" => return true,
            "section" => up = p.parent(),
            _ => return false,
        }
    }
    false
}

/// Whether the parse of a chunk finds a paragraph starting on the line at
/// byte `at` in a block quote at the top level, right after the quote's
/// marker (#760). Nothing else is open there: the text from there on
/// parses the same as a quote of its own, whatever came before in the
/// quote, but for the quote's own node (its extent, and its marker on the
/// first line, coloured as the other lines' markers are). Not a list,
/// heading or other block: those could fold on that line, where the
/// quote's own fold starts in a chunk of its own.
fn quote_paragraph_at(root: Node<'_>, at: usize) -> bool {
    let Some(marker) = root.descendant_for_byte_range(at, at) else {
        return false;
    };
    marker.start_byte() == at
        && matches!(marker.kind(), "block_continuation" | "block_quote_marker")
        && marker
            .parent()
            .is_some_and(|q| q.kind() == "block_quote" && at_top(q))
        && marker
            .next_sibling()
            .is_some_and(|p| p.kind() == "paragraph" && p.start_byte() == marker.end_byte())
}

/// Whether a chunk can end at byte `at` of its parse: a block starts there
/// at the top level ([`top_block_at`]), or, on a quote's line (`quote`: it
/// starts with `>`), a paragraph in a block quote at the top level
/// ([`quote_paragraph_at`]).
fn block_start_at(root: Node<'_>, at: usize, quote: bool) -> bool {
    top_block_at(root, at) || (quote && quote_paragraph_at(root, at))
}

/// Whether the line at `at` of `text` is a quote's line.
fn quote_line(text: &[u8], at: usize) -> bool {
    text.get(at) == Some(&b'>')
}

/// Where to look for the next place a chunk can end after one refused at
/// byte `at` of a parse: after the block at the top level, or in a block
/// quote at the top level, that holds `at` (#823 review: a large quote's
/// heading section or list, refused at every paragraph in it, was looked
/// up a paragraph at a time on every key). No place inside such a block
/// can be one ([`block_start_at`]). Never before `at + 1`.
fn after_refused(root: Node<'_>, at: usize) -> usize {
    refused_block(root, at).map_or(at + 1, |b| b.end.max(at + 1))
}

/// The block [`after_refused`] skips.
fn refused_block(root: Node<'_>, at: usize) -> Option<Range<usize>> {
    let mut node = root.descendant_for_byte_range(at, at)?;
    while let Some(parent) = node.parent() {
        let holds = match parent.kind() {
            // A section or quote at the top level has places inside.
            "document" => !matches!(node.kind(), "section" | "block_quote"),
            "section" if at_top(parent) => !matches!(node.kind(), "section" | "block_quote"),
            "block_quote" if at_top(parent) => true,
            _ => false,
        };
        if holds {
            return Some(node.byte_range());
        }
        node = parent;
    }
    None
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

/// Whether `syn` (a large block chunk's analysis, from `start` to `end`)
/// no longer holds a stretch longer than `max` without a place where a
/// block starts at the top level: usual chunks could then cut it.
fn cuttable(text: &[u8], start: usize, end: usize, max: usize, syn: &crate::Syntax) -> bool {
    let Some(tree) = syn.tree() else {
        return false;
    };
    let root = tree.root_node();
    let mut last = start;
    let mut at = start + 1;
    while let Some(b) = next_boundary(text, at).filter(|&b| b < end) {
        if block_start_at(root, b - start, quote_line(text, b)) {
            if b - last > max {
                return false;
            }
            last = b;
            at = b + 1;
        } else {
            at = start + after_refused(root, b - start);
        }
    }
    end - last <= max
}

/// What an update can take over from the chunks before it (#716): the
/// fenced blocks' trees and the spans, of the text before `edit`.
#[derive(Clone, Copy)]
struct Reuse<'a> {
    fences: &'a [Fence],
    bigs: &'a [Big],
    spans: &'a [Span],
    edit: &'a InputEdit,
}

impl<'a> Reuse<'a> {
    /// The earlier fenced block whose content, untouched by the edit, is
    /// now `hole`.
    fn fence(self, hole: &Range<usize>) -> Option<&'a Fence> {
        let e = self.edit;
        self.fences.iter().find(|f| {
            let moved = if e.old_end_byte <= f.hole.start {
                let d = |b: usize| b - e.old_end_byte + e.new_end_byte;
                d(f.hole.start)..d(f.hole.end)
            } else if e.start_byte >= f.hole.end {
                f.hole.clone()
            } else {
                return false;
            };
            f.layer.is_some() && moved == *hole
        })
    }

    /// The earlier large block chunk that started where `start` is now,
    /// unless the edit reached its first line: its analysis, to be
    /// updated from its trees (#647). Not one whose trees were freed (by
    /// settling, #577): that is analysed from scratch.
    fn big(self, start: usize) -> Option<&'a crate::Syntax> {
        let e = self.edit;
        self.bigs
            .iter()
            .filter(|g| g.syn.tree().is_some())
            .find(|g| {
                // Not an edit on its first line: that may end the block
                // (an unclosed fence closed again).
                let first_line = line_end(g.syn.text().as_bytes(), 0);
                let moved = if e.old_end_byte <= g.start {
                    g.start - e.old_end_byte + e.new_end_byte
                } else if e.start_byte >= g.start + first_line {
                    g.start
                } else {
                    return false;
                };
                moved == start
            })
            .map(|g| &*g.syn)
    }

    /// The spans of `old` (in the text before the edit), moved to `new`.
    fn spans_of(&self, old: &Range<usize>, new: &Range<usize>) -> Vec<Span> {
        let from = self.spans.partition_point(|s| s.range.end <= old.start);
        self.spans[from..]
            .iter()
            .take_while(|s| s.range.start < old.end)
            .map(|s| Span {
                range: s.range.start.max(old.start) - old.start + new.start
                    ..s.range.end.min(old.end) - old.start + new.start,
                style: s.style,
            })
            .collect()
    }
}

/// What became of a chunk's parse.
enum Parsed {
    Piece(Piece),
    /// No block starts at the top level where it was to end.
    NotHere,
    /// A syntax error the chunk cannot keep (see [`broken`]).
    Error,
    /// The fence taken for a large fenced block is not one at the top
    /// level, as the chunk's parse shows.
    NoFence,
}

/// A chunk, or why there is none.
enum Step {
    Piece(Piece),
    /// [`Parsed::Error`].
    Broken,
    /// Larger than [`MAX`] even as a chunk of its own (it is not followed
    /// by a block start at the top level anywhere): the document keeps its
    /// trees.
    TooBig,
}

/// The block grammar's parse of a chunk's text from its start to `upto`,
/// without colours or injections: where a block starts at the top level,
/// to skip the places a chunk cannot end at (#805).
#[derive(Default)]
struct Probe {
    tree: Option<tree_sitter::Tree>,
    upto: usize,
    /// After a refusal that stopped trying a large quote's paragraphs
    /// ([`Highlighter::not_top`]): a place from here beyond the probe is
    /// tried at once, not parsed again first.
    skipped_to: Option<usize>,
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
                || !block_start_at(root, len, quote_line(text, end))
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
        let (quotes, skip) = cut_quotes(root, source, 0, len, cuts(text, start, end), start_line);
        let other = folds::collect_with(Lang::Markdown, root, source, true, &skip)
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
            quotes,
            fence: None,
            big: None,
        }))
    }

    /// [`Self::piece`] for a chunk holding a block too large for a chunk
    /// (#647): analysed as a document of its own with its trees kept, from
    /// `prev` (the same chunk's analysis before an edit) when given.
    #[allow(clippy::too_many_arguments)]
    fn big_piece(
        &mut self,
        text: &[u8],
        start: usize,
        end: usize,
        start_line: usize,
        lenient: bool,
        prev: Option<&crate::Syntax>,
        cancel: Option<&AtomicUsize>,
    ) -> Result<Parsed, HighlightError> {
        let ahead = if end < text.len() {
            line_end(text, end)
        } else {
            end
        };
        let source = std::str::from_utf8(&text[start..ahead])
            .map_err(|_| HighlightError::Failed("not at a character boundary".into()))?;
        // As one document with trees, never in chunks itself.
        #[cfg(test)]
        {
            self.big_bytes += source.len();
        }
        let (chunks, cap) = (self.md_chunks, self.cap);
        self.md_chunks.0 = usize::MAX;
        // Capped by the document's size, not the chunk's (#805): in a
        // large document, an update highlights only around the edit, as in
        // the document's other chunks and fenced blocks.
        if text.len() > cap.0 {
            self.cap.0 = 0;
        }
        let syn = self.analyze(Lang::Markdown, source.to_owned(), prev, cancel);
        (self.md_chunks, self.cap) = (chunks, cap);
        let syn = syn?;
        let source = source.as_bytes();
        let Some(tree) = syn.tree() else {
            return Err(HighlightError::Failed("parsing failed".into()));
        };
        let root = tree.root_node();
        let open_end = ahead == text.len() && text.last() != Some(&b'\n');
        if !lenient && broken(root, source.len(), open_end) {
            return Ok(Parsed::Error);
        }
        let len = end - start;
        if end < text.len()
            && !lenient
            && (end < front_matter_end(text)
                || (start == 0 && opens_front_matter(text) && !has_front_matter(root))
                || !block_start_at(root, len, quote_line(text, end))
                || (start == 0 && opens_with_break(root) && !heading_line(text, end)))
        {
            return Ok(Parsed::NotHere);
        }
        let end_line = if end < text.len() {
            lines(&source[..len])
        } else {
            usize::MAX
        };
        let spans = syn
            .spans()
            .iter()
            .filter(|s| s.range.start < len)
            .map(|s| Span {
                range: s.range.start + start..s.range.end.min(len) + start,
                style: s.style,
            })
            .collect();
        let (quotes, skip) = cut_quotes(root, source, 0, len, cuts(text, start, end), start_line);
        let other = folds::collect_with(Lang::Markdown, root, source, true, &skip)
            .into_iter()
            .filter(|f| f.start < end_line)
            .map(|f| f.start + start_line..f.end + start_line)
            .collect();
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
            quotes,
            fence: None,
            big: Some(Big {
                start,
                syn: std::sync::Arc::new(syn),
            }),
        }))
    }

    /// [`Self::piece`] for a chunk holding the fenced block opening at
    /// `open` with the content `hole` (#716): the block grammar parses the
    /// chunk without the content, and the content is parsed by its own
    /// language; both trees are kept. In document bytes and lines.
    #[allow(clippy::too_many_arguments)]
    fn fence_piece(
        &mut self,
        text: &[u8],
        start: usize,
        end: usize,
        start_line: usize,
        (open, mark, hole): (usize, (u8, usize), Range<usize>),
        lenient: bool,
        reuse: Option<Reuse<'_>>,
        cancel: Option<&AtomicUsize>,
    ) -> Result<Parsed, HighlightError> {
        let ahead = if end < text.len() {
            line_end(text, end)
        } else {
            end
        };
        let md = vec![
            ts_range(text, start, start_line, start..hole.start),
            ts_range(text, start, start_line, hole.end..ahead),
        ];
        let content = ts_range(text, start, start_line, hole.clone());
        let close_end = line_end(text, hole.end);
        let Some(mut top) = layers::build_fence_chunk(self, text, cancel, md)? else {
            return Ok(Parsed::NoFence);
        };
        let Some(tree) = top.tree.as_ref() else {
            return Ok(Parsed::NoFence);
        };
        let root = tree.root_node();
        // The fenced block, at the top level, from its opening to its
        // closing line.
        let block = {
            let mut n = root.descendant_for_byte_range(open, open);
            while let Some(x) = n.filter(|x| x.kind() != "fenced_code_block") {
                n = x.parent().filter(|p| p.start_byte() == open);
            }
            n
        };
        // A syntax error the chunk cannot keep, as for other chunks.
        let open_end = ahead == text.len() && text.last() != Some(&b'\n');
        if !lenient && broken(root, ahead, open_end) {
            return Ok(Parsed::Error);
        }
        let Some(block) = block.filter(|b| {
            b.start_byte() == open
                && b.end_byte() == close_end
                && b.parent()
                    .is_some_and(|p| lenient || matches!(p.kind(), "document" | "section"))
        }) else {
            return Ok(Parsed::NoFence);
        };
        // Its language, as the injection query takes it.
        let language = {
            let mut c = block.walk();
            block
                .children(&mut c)
                .find(|n| n.kind() == "info_string")
                .and_then(|i| {
                    let mut c = i.walk();
                    i.children(&mut c).find(|n| n.kind() == "language")
                })
                .and_then(|l| l.utf8_text(text).ok())
                .map(str::to_owned)
        };
        // The content's layer of before an edit elsewhere, shifted, with
        // its spans; else parsed from scratch.
        let earlier = reuse.and_then(|r| Some((r, r.fence(&hole)?)));
        let mut reused = None;
        if let Some(language) = language {
            let old = earlier.and_then(|(r, f)| Some((r, f, f.layer.as_deref()?)));
            match old {
                Some((r, f, old))
                    if layers::reuse_fence(self, &mut top, old, r.edit, content, &language) =>
                {
                    reused = Some((r, f));
                }
                _ => {
                    if !layers::inject_fence(
                        self,
                        text,
                        cancel,
                        &mut top,
                        content,
                        open..close_end,
                        &language,
                    )? {
                        return Ok(Parsed::NoFence);
                    }
                }
            }
        }
        let Some(tree) = top.tree.as_ref() else {
            return Ok(Parsed::NoFence);
        };
        let root = tree.root_node();
        if end < text.len()
            && !lenient
            && (end < front_matter_end(text)
                || (start == 0 && opens_front_matter(text) && !has_front_matter(root))
                || !block_start_at(root, end, quote_line(text, end))
                || (start == 0 && opens_with_break(root) && !heading_line(text, end)))
        {
            return Ok(Parsed::NotHere);
        }
        let end_line = if end < text.len() {
            start_line + lines(&text[start..end])
        } else {
            usize::MAX
        };
        let spans = match reused {
            // The content's colours are as they were: highlighted around it
            // only.
            Some((r, f)) => {
                let mut spans = Vec::new();
                for part in [start..hole.start, hole.end..end] {
                    if !part.is_empty() {
                        let (s, _) = layers::highlight(
                            &mut top,
                            &mut self.parser,
                            &mut self.cursor,
                            text,
                            part.clone(),
                            None,
                            cancel,
                        )?;
                        append(&mut spans, s);
                    }
                    if part.start == start {
                        append(&mut spans, r.spans_of(&f.hole, &hole));
                    }
                }
                spans
            }
            None => {
                layers::highlight(
                    &mut top,
                    &mut self.parser,
                    &mut self.cursor,
                    text,
                    start..end,
                    None,
                    cancel,
                )?
                .0
            }
        };
        let Some(tree) = top.tree.as_ref() else {
            return Ok(Parsed::NoFence);
        };
        let root = tree.root_node();
        let (quotes, skip) = cut_quotes(root, text, start, end, cuts(text, start, end), 0);
        let other = folds::collect_with(Lang::Markdown, root, text, true, &skip)
            .into_iter()
            .filter(|f| f.start < end_line)
            .collect();
        let headings = folds::markdown_headings(root, end)
            .into_iter()
            .filter(|h| h.row < end_line && (start == 0 || h.level != folds::NO_HEADING))
            .collect();
        Ok(Parsed::Piece(Piece {
            end,
            spans,
            other,
            headings,
            quotes,
            big: None,
            fence: Some(Fence {
                start,
                hole,
                mark,
                layer: Some(Box::new(top)),
                updated: reused.is_some_and(|(_, f)| f.updated),
                inherited: reused.is_some_and(|(_, f)| f.may_differ()),
                capped: false,
            }),
        }))
    }

    /// The chunk starting at `start`: cut at the first block start after
    /// [`TARGET`] bytes, not after `stop` (when given, the chunk ends at
    /// `stop`, or after it at one of `later`, where old chunks start that
    /// stay, when that is near enough). A place the chunk cannot end at
    /// takes in more, twice as much each time. `None` when the chunk would
    /// be larger than [`MAX`] or has a syntax error.
    #[allow(clippy::too_many_arguments)]
    fn chunk(
        &mut self,
        text: &[u8],
        start: usize,
        start_line: usize,
        stop: Option<(usize, &[usize])>,
        lenient: bool,
        reuse: Option<Reuse<'_>>,
        cancel: Option<&AtomicUsize>,
    ) -> Result<Step, HighlightError> {
        let (_, target, max) = self.md_chunks;
        // Off once a block in a large quote reaches past the probe by more
        // than `max` from where it starts ([`Self::not_top`]): no chunk can
        // end in it, and its paragraphs are not tried one by one.
        let quotes = std::cell::Cell::new(true);
        let boundary = |at: usize| next_boundary_in(text, at, quotes.get()).unwrap_or(text.len());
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
        // An edit in a large block chunk (#647): that chunk again from its
        // trees, when it still ends where it did.
        // Not when the block has become small enough to cut (an unclosed
        // fence closed again): then chunks as usual.
        if let Some(prev) = reuse.and_then(|r| r.big(start))
            && let Some((stop, _)) = stop
            && stop > start
            && let Parsed::Piece(p) =
                self.big_piece(text, start, stop, start_line, lenient, Some(prev), cancel)?
            && !p
                .big
                .as_ref()
                .is_some_and(|g| cuttable(text, start, p.end, max, &g.syn))
        {
            return Ok(Step::Piece(p));
        }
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
        // Once a place is refused, the block grammar's parse alone skips
        // those where no block starts at the top level (#805): one block
        // start at a time near `max` in a loose list analysed a chunk
        // again for each item.
        let mut probe = Probe::default();
        let mut refused = false;
        while end - start <= max {
            let skip = match refused {
                true => self.not_top(&mut probe, text, start, end, lenient, cancel)?,
                false => None,
            }
            .map(|(next, q)| {
                quotes.set(quotes.get() && q);
                next
            });
            let here = match skip {
                Some(_) => Parsed::NotHere,
                None => self.piece(text, start, end, start_line, lenient, cancel)?,
            };
            let skip = skip.unwrap_or(end + 1);
            match here {
                Parsed::Piece(p) => return Ok(Step::Piece(p)),
                Parsed::NotHere | Parsed::NoFence => {
                    refused = true;
                    let next = allowed((end + (end - start).max(1)).max(skip));
                    // Near `max`, one block start at a time.
                    end = if next - start > max {
                        allowed(skip)
                    } else {
                        next
                    };
                }
                Parsed::Error => return Ok(Step::Broken),
            }
        }
        let big_from = end;
        // A fenced block too large for a chunk: a chunk of its own, the
        // block grammar parsing it without the content (#716).
        // Not in front matter: its closing line may be in the block's
        // content, which the chunk's parse leaves out. Whatever else comes
        // before a fence is read from the lines before it, as in the
        // whole document; a block that runs on to a line in the content
        // (an HTML comment) makes the parse find no fence there.
        let after_front_matter = front_matter_end(text).max(start);
        if let Some(Found {
            open,
            mark,
            hole,
            close_end,
        }) = find_fence(text, after_front_matter, start + max)
        {
            let mut end = allowed(close_end);
            while end - start - hole.len() <= max {
                let fence = (open, mark, hole.clone());
                match self
                    .fence_piece(text, start, end, start_line, fence, lenient, reuse, cancel)?
                {
                    Parsed::Piece(p) => return Ok(Step::Piece(p)),
                    Parsed::NotHere => end = allowed(end + 1),
                    Parsed::Error => return Ok(Step::Broken),
                    Parsed::NoFence => break,
                }
                if end >= text.len() && end - start - hole.len() > max {
                    break;
                }
            }
        }
        // Any other block too large for a chunk (a long list, table or
        // quote): a chunk of its own with its trees (#647), cut at the
        // first place a block starts at the top level, looking twice as
        // far each time.
        let prev = reuse.and_then(|r| r.big(start));
        let mut end = big_from;
        loop {
            // As above (#805): a block that cannot be cut otherwise had its
            // whole analysis with trees run for every place tried, about
            // twice the document in all, before the one that is kept.
            let skip = match refused {
                true => self.not_top(&mut probe, text, start, end, lenient, cancel)?,
                false => None,
            }
            .map(|(next, q)| {
                quotes.set(quotes.get() && q);
                next
            });
            let here = match skip {
                Some(_) => Parsed::NotHere,
                None => {
                    // The probe's tree (up to about twice the block) is not
                    // kept alive beside the block's own trees; it is parsed
                    // again in the rare case this place is refused too.
                    probe.tree = None;
                    self.big_piece(text, start, end, start_line, lenient, prev, cancel)?
                }
            };
            let skip = skip.unwrap_or(end + 1);
            match here {
                Parsed::Piece(p) => return Ok(Step::Piece(p)),
                Parsed::NotHere if end < text.len() => {
                    refused = true;
                    end = allowed((end + (end - start)).max(skip));
                }
                Parsed::Error => return Ok(Step::Broken),
                Parsed::NotHere | Parsed::NoFence => return Ok(Step::TooBig),
            }
        }
    }

    /// Whether no block starts at the top level at `end` in
    /// `text[start..]`, read from the block grammar's parse alone (`probe`,
    /// parsed again twice as far when it does not reach the line at `end`):
    /// a chunk cannot end there (#805). Then where to look for the next
    /// place ([`after_refused`]); `None` to try `end`. Never at the end of
    /// the text, nor when `lenient`: a chunk may then end anywhere a block
    /// may start. Nor at the place beyond the probe tried after a refusal
    /// that stopped trying a large quote's paragraphs: it is tried at once.
    /// With the next place, whether those paragraphs may still be places.
    fn not_top(
        &mut self,
        probe: &mut Probe,
        text: &[u8],
        start: usize,
        end: usize,
        lenient: bool,
        cancel: Option<&AtomicUsize>,
    ) -> Result<Option<(usize, bool)>, HighlightError> {
        let (_, _, max) = self.md_chunks;
        if lenient || end >= text.len() {
            return Ok(None);
        }
        let ahead = line_end(text, end);
        let skipped = probe.skipped_to.take().is_some_and(|s| end >= s);
        if probe.tree.is_none() || ahead > probe.upto {
            if skipped {
                return Ok(None);
            }
            let far = (start + 2 * (probe.upto.max(start) - start)).min(text.len());
            let upto = ahead.max(line_end(text, far));
            probe.tree = self.parse_blocks(&text[start..upto], &[], cancel)?;
            probe.upto = upto;
        }
        let Some(root) = probe.tree.as_ref().map(tree_sitter::Tree::root_node) else {
            return Ok(None);
        };
        if block_start_at(root, end - start, quote_line(text, end)) {
            return Ok(None);
        }
        let block = refused_block(root, end - start);
        let next = block
            .as_ref()
            .map_or(end + 1, |b| (start + b.end).max(end + 1));
        // The block may run on after the probe when only blanks follow it
        // there: then nothing is known past it, and the next place is
        // looked for as before (a long list).
        let reaches = text[next.min(probe.upto)..probe.upto]
            .iter()
            .all(u8::is_ascii_whitespace);
        if !reaches {
            return Ok(Some((next, true)));
        }
        // Such a block in a quote, already longer than a chunk: no chunk
        // ends in it, so the quote's paragraphs are not tried further, and
        // the next place is tried at once (#823 review: the probe was
        // parsed again twice as far for each).
        if quote_line(text, end) && block.is_some_and(|b| probe.upto - (start + b.start) > max) {
            probe.skipped_to = Some(end + 1);
            return Ok(Some((end + 1, false)));
        }
        Ok(Some((end + 1, true)))
    }

    /// A Markdown document analysed in chunks from scratch: what is kept,
    /// its spans and its folds; `None` when a chunk would be larger than
    /// [`MAX`] or has a syntax error.
    pub(crate) fn chunked_fresh(
        &mut self,
        text: &str,
        cancel: Option<&AtomicUsize>,
    ) -> Result<Option<Analysis>, HighlightError> {
        let done = self.chunks_from(Chunked::empty(), Vec::new(), 0, text, cancel)?;
        Ok(done.map(|(analysis, _)| analysis))
    }

    /// The rest of `text` from `at` analysed in chunks from scratch, after
    /// the chunks before it: `kept` and their `spans`. Also from where on
    /// the text was analysed: before `at` when a syntax error is found
    /// there. `None` as [`Self::chunked_fresh`].
    fn chunks_from(
        &mut self,
        mut kept: Chunked,
        mut spans: Vec<Span>,
        mut at: usize,
        text: &str,
        cancel: Option<&AtomicUsize>,
    ) -> Result<Option<(Analysis, usize)>, HighlightError> {
        let b = text.as_bytes();
        let from = at;
        let mut line = lines(&b[..at]);
        // At least one chunk, also of an empty text.
        while at < b.len() || kept.starts.is_empty() {
            let p = match self.chunk(b, at, line, None, false, None, cancel)? {
                Step::Piece(p) => p,
                Step::TooBig => return Ok(None),
                Step::Broken => {
                    if let Some((done, start)) = self.tail(&mut kept, &mut spans, b, at, cancel)? {
                        return Ok(Some((done, start.min(from))));
                    }
                    return Ok(self.whole(text, cancel)?.map(|a| (a, 0)));
                }
            };
            kept.starts.push(at);
            append(&mut spans, p.spans);
            kept.other.extend(p.other);
            kept.headings.extend(p.headings);
            kept.quotes.extend(p.quotes);
            kept.fences.extend(p.fence);
            kept.bigs.extend(p.big);
            line += lines(&b[at..p.end]);
            at = p.end;
        }
        let folds = kept.folds(b);
        Ok(Some(((kept, spans, folds), from)))
    }

    /// `prev` (of the text before `edit`) updated for `text`: the chunks
    /// the edit reaches analysed again, and the previous chunk too when
    /// the edit is on a chunk's first line. Also the region analysed
    /// again. `None` when a chunk would be larger than [`MAX`] or has a
    /// syntax error. `prev_spans` are changed in place and moved into the
    /// result; left as they were when there is none (#821).
    pub(crate) fn chunked_update(
        &mut self,
        prev: &Chunked,
        prev_spans: &mut Vec<Span>,
        old: &str,
        text: &str,
        edit: &InputEdit,
        cancel: Option<&AtomicUsize>,
    ) -> Result<Option<(Analysis, Range<usize>)>, HighlightError> {
        let (old_b, b) = (old.as_bytes(), text.as_bytes());
        if let Some(done) = self.fence_update(prev, prev_spans, old_b, b, edit, cancel)? {
            return Ok(Some(done));
        }
        if let Some(done) = self.paragraph_update(prev, prev_spans, old, text, edit, cancel)? {
            return Ok(Some(done));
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
        // With such an error in the document, the chunks the edit reaches
        // are analysed all the same (#680), and the result is approximate.
        // In the chunks before the error, strictly at first: those stay
        // as in a document without it (#577).
        let mut lenient = prev.has_error && start >= prev.clean;
        let mut clean = prev.clean;
        let mut kept = Chunked {
            starts: starts[..first].to_vec(),
            other: Vec::new(),
            headings: Vec::new(),
            quotes: Vec::new(),
            has_error: false,
            approximate: false,
            clean: 0,
            fences: prev
                .fences
                .iter()
                .filter(|f| f.start < start)
                .cloned()
                .collect(),
            bigs: prev
                .bigs
                .iter()
                .filter(|g| g.start < start)
                .cloned()
                .collect(),
        };
        let mut fresh: Vec<Span> = Vec::new();
        let (mut other, mut headings, mut quotes) = (Vec::new(), Vec::new(), Vec::new());
        let (mut at, mut line) = (start, start_line);
        loop {
            let ends: &[usize] = if later.is_empty() { &[] } else { &later };
            let reuse = Reuse {
                fences: &prev.fences,
                bigs: &prev.bigs,
                spans: prev_spans,
                edit,
            };
            let p = match self.chunk(
                b,
                at,
                line,
                Some((stop, ends)),
                lenient,
                Some(reuse),
                cancel,
            )? {
                Step::Piece(p) => p,
                Step::TooBig if lenient || !prev.has_error => return Ok(None),
                // A new such error: this chunk and the rest leniently.
                Step::Broken | Step::TooBig => {
                    lenient = true;
                    clean = at;
                    continue;
                }
            };
            kept.starts.push(at);
            append(&mut fresh, p.spans);
            other.extend(p.other);
            headings.extend(p.headings);
            quotes.extend(p.quotes);
            kept.fences.extend(p.fence);
            kept.bigs.extend(p.big);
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
            // Their fenced blocks, shifted.
            for f in prev.fences.iter().filter(|f| f.start >= old_end) {
                let mut f = f.clone();
                f.start = shift(f.start);
                f.hole = shift(f.hole.start)..shift(f.hole.end);
                if let Some(l) = &mut f.layer {
                    layers::shift(l, edit);
                }
                kept.fences.push(f);
            }
            // Their large blocks: analysed alone, only their place moves.
            for g in prev.bigs.iter().filter(|g| g.start >= old_end) {
                let mut g = g.clone();
                g.start = shift(g.start);
                kept.bigs.push(g);
            }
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
        // Each list made at its size at once (#821: a filtered chain
        // grew it by doubling, 2 MiB a keystroke in 2 MiB).
        // In the lists of a replaced analysis when there is one.
        kept.other = reuse(&mut self.spare.other, prev.other.len() + other.len());
        kept.other.extend(
            prev.other
                .iter()
                .filter(|f| f.start < old_start_line)
                .cloned()
                .chain(other)
                .chain(
                    prev.other
                        .iter()
                        .filter(|f| f.start >= old_end_line)
                        .map(|f| moved(f.start)..moved(f.end)),
                ),
        );
        kept.headings = reuse(
            &mut self.spare.headings,
            prev.headings.len() + headings.len(),
        );
        kept.headings.extend(
            prev.headings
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
                ),
        );
        kept.quotes = reuse(&mut self.spare.quotes, prev.quotes.len() + quotes.len());
        kept.quotes.extend(
            prev.quotes
                .iter()
                .filter(|q| q.row < old_start_line)
                .copied()
                .chain(quotes)
                .chain(
                    prev.quotes
                        .iter()
                        .filter(|q| q.row >= old_end_line)
                        .map(|q| QuotePart {
                            row: moved(q.row),
                            end: q.end.map(moved),
                            ..*q
                        }),
                ),
        );
        if prev.has_error && !lenient {
            // No error up to `at`; the one the document has is after it.
            clean = if prev.clean > edit.old_end_byte {
                shift(prev.clean).max(at)
            } else {
                at
            };
        }
        kept.has_error = lenient || prev.has_error;
        kept.approximate = kept.has_error;
        kept.clean = clean;
        let region = start..at;
        self.spliced = Some(crate::incremental::splice_in_place(
            prev_spans, fresh, &region, edit,
        ));
        let spans = std::mem::take(prev_spans);
        let folds = self.update_folds(&kept, b);
        Ok(Some(((kept, spans, folds), region)))
    }

    /// `prev` (of `text`) settled (#577): the chunks whose colours or
    /// folds could differ from an analysis from scratch (large fenced or
    /// other blocks updated from their trees) analysed again from scratch,
    /// as an edit at their start would with nothing to reuse, and the rest
    /// kept. Every other chunk was parsed from scratch when it last
    /// changed, so the result is that of an analysis of the whole text
    /// from scratch, at the cost of the blocks that may differ instead of
    /// the document. With `free_first`, their trees in `prev` are freed
    /// first, so two sets are not held at once; `prev` then still counts
    /// as differing, and an edit in such a block analyses it again from
    /// scratch. Without, `prev` is left as it was (a cancelled settling
    /// loses nothing). With a syntax error in the document its chunks
    /// cannot keep (#680), everything from the first chunk on that is not
    /// clean ([`Chunked::clean`]) or may differ is analysed again. Also the
    /// region analysed again. `None` when only an analysis of the whole
    /// text settles it: there is no such chunk before it, or the result is
    /// still approximate after this.
    pub(crate) fn chunked_settle(
        &mut self,
        prev: &mut Chunked,
        prev_spans: &[Span],
        text: &str,
        free_first: bool,
        cancel: Option<&AtomicUsize>,
    ) -> Result<Option<(Analysis, Range<usize>)>, HighlightError> {
        let mut differing: Vec<usize> = Vec::new();
        for f in &mut prev.fences {
            if f.may_differ() {
                differing.push(f.start);
                if free_first {
                    // Still differing without its layer, until replaced.
                    f.inherited = true;
                    f.layer = None;
                }
            }
        }
        for g in &mut prev.bigs {
            if g.syn.may_differ_from_fresh() {
                differing.push(g.start);
                if free_first {
                    // Still differs without trees (an incremental result);
                    // an edit no longer updates it (`Reuse::big`).
                    std::sync::Arc::make_mut(&mut g.syn).drop_trees();
                }
            }
        }
        differing.sort_unstable();
        if prev.approximate || prev.has_error {
            let from = differing.first().map_or(prev.clean, |&d| d.min(prev.clean));
            if from == 0 {
                return Ok(None);
            }
            let mut kept = prev.clone();
            // All of the text (its last line may have no line break) when
            // nothing is left to analyse.
            let row = if from < text.len() {
                lines(&text.as_bytes()[..from])
            } else {
                usize::MAX
            };
            kept.truncate(from, row);
            let mut spans = prev_spans.to_vec();
            clip_spans(&mut spans, from);
            let done = self.chunks_from(kept, spans, from, text, cancel)?;
            return Ok(done.map(|((kept, mut spans, folds), start)| {
                spans.shrink_to_fit();
                ((kept, spans, folds), start..text.len())
            }));
        }
        let mut cur = prev.clone();
        // Nothing of theirs to reuse: analysed from scratch.
        for f in &mut cur.fences {
            if differing.contains(&f.start) {
                f.layer = None;
            }
        }
        cur.bigs.retain(|g| !differing.contains(&g.start));
        let mut spans = prev_spans.to_vec();
        let mut done: Option<Range<usize>> = None;
        let b = text.as_bytes();
        for at in differing {
            if done.as_ref().is_some_and(|d| at < d.end) {
                continue;
            }
            let p = point(b, 0, 0, at);
            let edit = InputEdit {
                start_byte: at,
                old_end_byte: at,
                new_end_byte: at,
                start_position: p,
                old_end_position: p,
                new_end_position: p,
            };
            let Some(((kept, s, _), region)) =
                self.chunked_update(&cur, &mut spans, text, text, &edit, cancel)?
            else {
                return Ok(None);
            };
            cur = kept;
            spans = s;
            done = Some(match done {
                Some(d) => d.start.min(region.start)..d.end.max(region.end),
                None => region,
            });
        }
        if cur.may_differ() {
            return Ok(None);
        }
        let folds = cur.folds(b);
        Ok(Some(((cur, spans, folds), done.unwrap_or(0..0))))
    }

    /// An edit inside a large fenced block's content that adds no line
    /// that could close it (#716): only the content's layer is parsed
    /// again, from its tree, and highlighted where it changed. `None` when
    /// the edit is elsewhere (or the block's trees were dropped).
    /// `prev_spans` as in [`Self::chunked_update`].
    fn fence_update(
        &mut self,
        prev: &Chunked,
        prev_spans: &mut Vec<Span>,
        old: &[u8],
        text: &[u8],
        edit: &InputEdit,
        cancel: Option<&AtomicUsize>,
    ) -> Result<Option<(Analysis, Range<usize>)>, HighlightError> {
        let Some(k) = prev.fences.iter().position(|f| {
            f.layer.is_some() && f.hole.start <= edit.start_byte && edit.old_end_byte < f.hole.end
        }) else {
            return Ok(None);
        };
        let mark = prev.fences[k].mark;
        let lines_from = text[..edit.start_byte]
            .iter()
            .rposition(|&b| b == b'\n')
            .map_or(0, |i| i + 1);
        // A lone `\r` ends a line too: the lines read here end at `\n`.
        let to = line_end(text, edit.new_end_byte);
        if bare_cr(&text[lines_from..to]) || may_close(text, lines_from, to, mark.0) {
            return Ok(None);
        }
        let delta = |s: usize| s - edit.old_end_byte + edit.new_end_byte;
        let mut kept = prev.clone_with(&mut self.spare);
        for s in &mut kept.starts {
            if *s > edit.start_byte {
                *s = delta(*s);
            }
        }
        let chunk_start = kept.fences[k].start;
        let chunk_end = kept
            .starts
            .iter()
            .copied()
            .find(|&s| s > chunk_start)
            .unwrap_or(text.len());
        for (i, f) in kept.fences.iter_mut().enumerate() {
            if i == k {
                f.hole.end = delta(f.hole.end);
                f.updated = true;
            } else if f.start > edit.start_byte {
                f.start = delta(f.start);
                f.hole = delta(f.hole.start)..delta(f.hole.end);
                if let Some(l) = &mut f.layer {
                    layers::shift(l, edit);
                }
            }
        }
        // Analysed alone: only the place of a large block after it moves.
        for g in &mut kept.bigs {
            if g.start > edit.start_byte {
                g.start = delta(g.start);
            }
        }
        let Some(top) = kept.fences[k].layer.as_deref_mut() else {
            return Ok(None);
        };
        let Some(spots) = layers::update_fence_chunk(self, text, cancel, top, edit)? else {
            return Ok(None);
        };
        let mut region = edit.start_byte..edit.new_end_byte;
        for s in spots {
            region.start = region.start.min(s.start);
            region.end = region.end.max(s.end);
        }
        // In a large text, no further than `AROUND` from the edit, as
        // with trees (#693): an open bracket in 1 MiB of fenced code
        // otherwise highlighted the rest of the fence at every key.
        let (cap_from, around) = self.cap;
        let cap =
            (text.len() > cap_from).then(|| crate::incremental::cap_around(text, edit, around));
        let mut cut = false;
        let mut clip = |r: Range<usize>| {
            let r = r.start.max(chunk_start)..r.end.min(chunk_end);
            match &cap {
                Some(c) => {
                    let (r, c) = crate::incremental::clamp(r, c);
                    cut |= c;
                    r
                }
                None => r,
            }
        };
        let mut region = clip(layers::whole_lines(text, region));
        let fresh = loop {
            let (fresh, extent) = layers::highlight_injected(
                top,
                &mut self.parser,
                &mut self.cursor,
                text,
                region.clone(),
                cancel,
            )?;
            // A highlighted node reaching outside the region may have
            // changed outside it too: widen and repeat (within the chunk).
            if extent.start >= region.start && extent.end <= region.end {
                break fresh;
            }
            let wider = clip(layers::whole_lines(
                text,
                region.start.min(extent.start)..region.end.max(extent.end),
            ));
            if wider == region {
                break fresh;
            }
            region = wider;
        };
        if cut {
            kept.fences[k].capped = true;
        }
        // How far an error elsewhere reaches may change with any text.
        kept.approximate |= kept.has_error;
        if kept.clean > edit.start_byte {
            kept.clean = delta(kept.clean);
        }
        self.spliced = Some(crate::incremental::splice_in_place(
            prev_spans, fresh, &region, edit,
        ));
        let spans = std::mem::take(prev_spans);
        // Rows after the edit move by the lines it added or took away; the
        // block's fold reaches over it.
        let row = lines(&text[..edit.start_byte]);
        let added = lines(&text[edit.start_byte..edit.new_end_byte]);
        let removed = lines(&old[edit.start_byte..edit.old_end_byte]);
        let moved = |l: usize| (l + added).saturating_sub(removed);
        for f in &mut kept.other {
            if f.start > row {
                *f = moved(f.start)..moved(f.end);
            } else if f.end > row {
                f.end = moved(f.end);
            }
        }
        for q in &mut kept.quotes {
            if q.row > row {
                q.row = moved(q.row);
            }
            if let Some(e) = &mut q.end
                && *e > row
            {
                *e = moved(*e);
            }
        }
        for h in &mut kept.headings {
            if h.row > row {
                h.row = moved(h.row);
            }
            if let Some(l) = &mut h.last
                && *l > row
            {
                *l = moved(*l);
            }
        }
        let folds = self.update_folds(&kept, text);
        Ok(Some(((kept, spans, folds), region)))
    }

    /// An edit in a line of a paragraph in a large block's chunk that cannot
    /// change the blocks (#760): only the paragraph's inline text around it
    /// is parsed again ([`Self::analyze_paragraph`]); chunks, headings and
    /// folds stay where they are, but for the bytes the edit adds. `None`
    /// when the edit is another. `prev_spans` as in
    /// [`Self::chunked_update`].
    fn paragraph_update(
        &mut self,
        prev: &Chunked,
        prev_spans: &mut Vec<Span>,
        old: &str,
        text: &str,
        edit: &InputEdit,
        cancel: Option<&AtomicUsize>,
    ) -> Result<Option<(Analysis, Range<usize>)>, HighlightError> {
        if prev.approximate || prev.has_error {
            return Ok(None);
        }
        let chunk = prev.starts.partition_point(|&s| s <= edit.start_byte);
        let Some(&start) = chunk.checked_sub(1).and_then(|c| prev.starts.get(c)) else {
            return Ok(None);
        };
        let end = prev.starts.get(chunk).copied().unwrap_or(old.len());
        let Some(k) = prev.bigs.iter().position(|g| g.start == start) else {
            return Ok(None);
        };
        if edit.old_end_byte >= end {
            return Ok(None);
        }
        // Its text, with the line after it. That line may have changed
        // since: then the usual update, which compares the texts.
        let ahead = if end < old.len() {
            line_end(old.as_bytes(), end)
        } else {
            end
        };
        let syn = &prev.bigs[k].syn;
        if old.get(start..ahead) != Some(syn.text()) {
            return Ok(None);
        }
        let delta = |b: usize| b - edit.old_end_byte + edit.new_end_byte;
        let Some(source) = text.get(start..delta(ahead)) else {
            return Ok(None);
        };
        // The edit in the chunk's own bytes and lines (it starts a line).
        let row = lines(&old.as_bytes()[..start]);
        let up = |p: Point| Point::new(p.row - row, p.column);
        let own = InputEdit {
            start_byte: edit.start_byte - start,
            old_end_byte: edit.old_end_byte - start,
            new_end_byte: edit.new_end_byte - start,
            start_position: up(edit.start_position),
            old_end_position: up(edit.old_end_position),
            new_end_position: up(edit.new_end_position),
        };
        let around = (text.len() > self.cap.0).then_some(self.cap.1 / PARAGRAPH_PART);
        let Some((syn, mut fresh)) = self.analyze_paragraph(syn, source, &own, around, cancel)?
        else {
            return Ok(None);
        };
        for s in &mut fresh {
            s.range = s.range.start + start..s.range.end + start;
        }
        let region = syn.rehighlighted();
        let region = region.start + start..region.end + start;
        let mut kept = prev.clone_with(&mut self.spare);
        for s in &mut kept.starts[chunk..] {
            *s = delta(*s);
        }
        for f in kept.fences.iter_mut().filter(|f| f.start > start) {
            f.start = delta(f.start);
            f.hole = delta(f.hole.start)..delta(f.hole.end);
            if let Some(l) = &mut f.layer {
                layers::shift(l, edit);
            }
        }
        for g in kept.bigs.iter_mut().filter(|g| g.start > start) {
            g.start = delta(g.start);
        }
        kept.bigs[k].syn = std::sync::Arc::new(syn);
        self.spliced = Some(crate::incremental::splice_in_place(
            prev_spans, fresh, &region, edit,
        ));
        let spans = std::mem::take(prev_spans);
        let folds = self.update_folds(&kept, text.as_bytes());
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
        let Some(tree) = self.parse_blocks(b, &[], cancel)? else {
            return Ok(None);
        };
        let root = tree.root_node();
        let mut folds = folds::collect(Lang::Markdown, root, b);
        let mut starts = vec![0];
        self.cut_after(root, b, &mut starts);
        let kept = Chunked {
            starts,
            other: folds::collect_with(Lang::Markdown, root, b, true, &[]),
            headings: folds::markdown_headings(root, b.len()),
            has_error: true,
            ..Chunked::empty()
        };
        let full = vec![layers::FULL];
        let mut spans = layers::highlight_tree(self, b, cancel, full, tree, 0..b.len())?;
        spans.shrink_to_fit();
        folds.shrink_to_fit();
        Ok(Some((kept, spans, folds)))
    }

    /// The block grammar's parse of `ranges` of `text` (all of it when
    /// empty), without what is injected.
    fn parse_blocks(
        &mut self,
        text: &[u8],
        ranges: &[TsRange],
        cancel: Option<&AtomicUsize>,
    ) -> Result<Option<tree_sitter::Tree>, HighlightError> {
        let config = self
            .config(layers::Grammar::Lang(Lang::Markdown))
            .ok_or_else(|| HighlightError::Failed("Markdown query did not compile".into()))?;
        let language = &config.hc.language;
        crate::incremental::parse(&mut self.parser, language, text, ranges, None, cancel)
    }

    /// Cut `b` into chunks after the last of `starts`, where `root` (its
    /// tree, with a syntax error the chunks cannot keep) has a block at
    /// the top level, else at the next place one may start.
    fn cut_after(&self, root: Node<'_>, b: &[u8], starts: &mut Vec<usize>) {
        let (_, target, max) = self.md_chunks;
        let mut at = starts.last().copied().unwrap_or(0);
        while let Some(first) = next_boundary(b, at + target.max(1)) {
            // The first place the whole tree confirms within `max`, else
            // the first candidate.
            let mut end = first;
            let mut c = Some(first);
            while let Some(x) = c.filter(|&x| x - at <= max) {
                let after_break = at > 0 || !opens_with_break(root) || heading_line(b, x);
                if block_start_at(root, x, quote_line(b, x)) && after_break {
                    end = x;
                    break;
                }
                c = next_boundary(b, after_refused(root, x));
            }
            starts.push(end);
            at = end;
        }
    }

    /// A document whose chunk at `broken` has a syntax error the chunks
    /// cannot keep, after the chunks `kept` (with `spans`) without one:
    /// analysed whole as by [`Self::whole`], but parsed only from a chunk
    /// at least [`BEFORE_ERROR`] chunks before the error (a heading's, else
    /// a paragraph's, outside block quotes), under the headings it is in,
    /// and highlighted only from the error's chunk on (#577). The text
    /// before parses as it did in chunks, unless the error takes some of it
    /// in: that shows in the chunks parsed before it, and then `None`, as
    /// when there is no such chunk. `kept` and `spans` are taken into the
    /// result, else of no more use. Also where the text highlighted starts.
    fn tail(
        &mut self,
        kept: &mut Chunked,
        spans: &mut Vec<Span>,
        b: &[u8],
        broken: usize,
        cancel: Option<&AtomicUsize>,
    ) -> Result<Option<(Analysis, usize)>, HighlightError> {
        // Where chunks start up to the error's.
        kept.starts.push(broken);
        let Some(last) = kept.starts.len().checked_sub(BEFORE_ERROR + 1) else {
            return Ok(None);
        };
        let latest = |f: &dyn Fn(usize) -> bool| (1..=last).rev().find(|&i| f(kept.starts[i]));
        let Some(first) = latest(&|s| heading_line(b, s))
            // A block at the top level starts at every chunk so far: so does
            // a paragraph's (not one in a quote).
            .or_else(|| latest(&|s| !quote_line(b, s)))
        else {
            return Ok(None);
        };
        let start = kept.starts[first];
        let row = lines(&b[..start]);
        // The headings whose sections `start` is in: of a higher level than
        // its own, with no heading in between that ends them.
        let mut above = if heading_line(b, start) {
            b[start..].iter().take_while(|&&c| c == b'#').count()
        } else {
            usize::from(folds::NO_HEADING)
        };
        let mut open: Vec<folds::Heading> = Vec::new();
        for h in kept.headings.iter().rev().filter(|h| h.row < row) {
            if usize::from(h.level) < above {
                above = usize::from(h.level);
                open.push(*h);
            }
        }
        open.reverse();
        let mut ranges = Vec::with_capacity(open.len() + 1);
        let (mut at, mut at_row) = (0, 0);
        for h in &open {
            while at_row < h.row {
                at = line_end(b, at);
                at_row += 1;
            }
            ranges.push(ts_range(b, at, at_row, at..line_end(b, at)));
        }
        ranges.push(ts_range(b, start, row, start..b.len()));
        let Some(tree) = self.parse_blocks(b, &ranges, cancel)? else {
            return Ok(None);
        };
        let root = tree.root_node();
        // The last chunk that starts before the error, where a block does
        // in this tree too.
        let error = first_error(root).unwrap_or(b.len());
        let Some(k) = (first + BEFORE_ERROR..kept.starts.len()).rev().find(|&i| {
            let s = kept.starts[i];
            s <= error && !quote_line(b, s) && block_start_at(root, s, false)
        }) else {
            return Ok(None);
        };
        let headings = folds::markdown_headings(root, b.len());
        let place = |h: &folds::Heading| (h.row, h.level);
        let found = headings.iter().filter(|h| h.row < row).map(place);
        if !open.iter().map(place).eq(found) {
            return Ok(None);
        }
        // Chunks as they were before `clean`, and this tree from there on.
        let clean = kept.starts[k];
        let clean_row = lines(&b[..clean]);
        let mut kept = std::mem::replace(kept, Chunked::empty());
        let mut spans = std::mem::take(spans);
        kept.truncate(clean, clean_row);
        clip_spans(&mut spans, clean);
        kept.starts.push(clean);
        self.cut_after(root, b, &mut kept.starts);
        kept.has_error = true;
        kept.clean = clean;
        kept.other.extend(
            folds::collect_with(Lang::Markdown, root, b, true, &[])
                .into_iter()
                .filter(|f| f.start >= clean_row),
        );
        // Sections before `clean` that the error ends: folded so here, but
        // not kept so, for when it is gone.
        let before = kept.headings.clone();
        for h in &mut kept.headings {
            // The text before the first heading starts this tree's section
            // where no heading is open.
            let at = if h.level == folds::NO_HEADING && open.is_empty() {
                row
            } else {
                h.row
            };
            if let Ok(i) = headings.binary_search_by_key(&at, |t| t.row)
                && headings[i].level == h.level
            {
                h.last = headings[i].last;
            }
        }
        let after = headings.iter().filter(|h| h.row >= clean_row);
        kept.headings.extend(after.clone().copied());
        let folds = kept.folds(b);
        kept.headings = before;
        kept.headings.extend(after.copied());
        let rest = layers::highlight_tree(self, b, cancel, ranges, tree, clean..b.len())?;
        append(&mut spans, rest);
        spans.shrink_to_fit();
        #[cfg(test)]
        {
            self.tails += 1;
        }
        Ok(Some(((kept, spans, folds), clean)))
    }
}

/// Where the first syntax error of a tree starts.
fn first_error(root: Node<'_>) -> Option<usize> {
    let mut node = root;
    loop {
        if node.is_error() || node.is_missing() {
            return Some(node.start_byte());
        }
        let mut c = node.walk();
        let next = node.children(&mut c).find(Node::has_error)?;
        node = next;
    }
}

/// Only the spans of the text before `end`.
fn clip_spans(spans: &mut Vec<Span>, end: usize) {
    spans.truncate(spans.partition_point(|s| s.range.start < end));
    if let Some(l) = spans.last_mut() {
        l.range.end = l.range.end.min(end);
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

impl Highlighter {
    /// `chunked`'s folds after an update, in the buffers of an earlier
    /// result ([`Highlighter::recycle`]) when there is one: the list of
    /// folds and the line index are not made again at every keystroke
    /// (2.7 MiB a key at 2 MiB of Markdown, #821).
    fn update_folds(&mut self, chunked: &Chunked, text: &[u8]) -> Vec<Range<usize>> {
        let most = chunked.other.len() + chunked.headings.len() + chunked.quotes.len();
        let had = self.spare.folds.capacity();
        let mut out = reuse(&mut self.spare.folds, most);
        let recycled = had > 0 && out.capacity() == had;
        chunked.folds_into(text, &mut out, &mut self.spare.lines);
        // Made here: without the room a fold for each heading and quote
        // part leaves.
        if !recycled {
            out.shrink_to_fit();
        }
        out
    }
}

impl Chunked {
    /// The document's folds: those inside chunks and the heading
    /// sections.
    fn folds(&self, text: &[u8]) -> Vec<Range<usize>> {
        let mut out = Vec::new();
        self.folds_into(text, &mut out, &mut Vec::new());
        out.shrink_to_fit();
        out
    }

    /// [`Self::folds`] into `out`, with `lines` for the line index.
    fn folds_into(&self, text: &[u8], out: &mut Vec<Range<usize>>, lines: &mut Vec<u32>) {
        // At most a fold for each of these: made at that size at once
        // (#821).
        out.clear();
        let most = self.other.len() + self.headings.len() + self.quotes.len();
        if out.capacity() < most {
            out.reserve_exact(most);
        }
        out.extend_from_slice(&self.other);
        folds::markdown_sections(&self.headings, text, out, lines);
        // The quotes cut by chunks, from their parts (#760).
        let mut open: Option<usize> = None;
        for q in &self.quotes {
            let first = match open {
                Some(first) if q.cont => first,
                _ => q.row,
            };
            match q.end {
                Some(end) => {
                    if end > first + 1 {
                        out.push(first..end);
                    }
                    open = None;
                }
                None => open = Some(first),
            }
        }
        folds::sort_folds(out);
    }
}

#[cfg(test)]
mod tests {
    use crate::{Highlighter, Lang};

    /// What the syntax worker settles `syn` to once typing pauses: the
    /// parts that may differ analysed again from scratch (#577), else the
    /// whole text.
    fn settle(h: &mut Highlighter, syn: &crate::Syntax) -> crate::Syntax {
        let mut s = syn.clone();
        match h.settle_parts(&mut s, true, None).unwrap() {
            Some(settled) => settled,
            None => h
                .analyze(Lang::Markdown, syn.text().into(), None, None)
                .unwrap(),
        }
    }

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
                let settled = settle(&mut h, &syn);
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

    /// A fenced block larger than a chunk is a chunk of its own, whose
    /// content keeps its tree (#716): typing in it parses only that again,
    /// and every result has the whole document's colours and folds (or is
    /// flagged until settled, then has them).
    #[test]
    fn a_large_fence_is_a_chunk_of_its_own() {
        // Over `layers::DROP_TREE_MAX`, so the content keeps its tree.
        let code: String = (0..200)
            .map(|i| format!("fn f{i}(x: u32) -> u32 {{ x + {i} }}\n"))
            .collect();
        let doc = |lang: &str, code: &str| {
            format!("# A\n\ntext *a*\n\n```{lang}\n{code}```\n\n## B\n\nmore `b`\n\n# C\n\nend\n")
        };
        let mut h = Highlighter::new();
        h.set_markdown_chunks(0, 16, 64);
        let mut whole = Highlighter::new();
        let mut step = |h: &mut Highlighter, t: &str, prev: Option<&crate::Syntax>| {
            let syn = h.analyze(Lang::Markdown, t.into(), prev, None).unwrap();
            let fresh = whole.analyze(Lang::Markdown, t.into(), None, None).unwrap();
            if syn.may_differ_from_fresh() {
                let settled = settle(h, &syn);
                assert!(!settled.may_differ_from_fresh(), "{t:?}");
                assert_eq!(settled.spans(), fresh.spans(), "settled spans: {t:?}");
                assert_eq!(settled.folds(), fresh.folds(), "settled folds: {t:?}");
            } else {
                assert_eq!(syn.spans(), fresh.spans(), "spans: {t:?}");
                assert_eq!(syn.folds(), fresh.folds(), "folds: {t:?}");
            }
            syn
        };
        let fences = |s: &crate::Syntax| s.fence_chunks();
        let mut text = doc("rust", &code);
        let mut syn = step(&mut h, &text, None);
        assert!(syn.is_chunked());
        assert_eq!(fences(&syn), 1, "the fence is a chunk of its own");
        // Typing in the content: only the content's layer again.
        let edits: [(&str, &str); 8] = [
            ("x + 50 }", "x + 550 }"),
            ("fn f70(", "fn f70z("),
            ("x + 30 }\n", "x + 30 }\n\nlet y = 2;\n"),
            ("fn f90(x: u32)", "fn f90(x: u32, "),
            ("fn f90(x: u32, ", "fn f90(x: u32)"),
            ("let y = 2;\n", ""),
            ("x + 10 }", "x + 10 } /* open"),
            ("x + 10 } /* open", "x + 10 }"),
        ];
        for (k, (from, to)) in edits.into_iter().enumerate() {
            let at = text.find(from).unwrap();
            text.replace_range(at..at + from.len(), to);
            syn = step(&mut h, &text, Some(&syn));
            assert_eq!(fences(&syn), 1, "{to:?}");
            // Around the edit, but for a comment opened or closed, which
            // changes the rest of the content.
            if k < 6 {
                let again = syn.rehighlighted().len();
                assert!(again < 200, "{to:?}: {again} bytes highlighted again");
            }
        }
        // Text before the block moves it; typing in it again.
        for (from, to) in [
            ("text *a*", "text *aa* and more"),
            ("x + 20 }", "x + 220 }"),
        ] {
            let at = text.find(from).unwrap();
            text.replace_range(at..at + from.len(), to);
            syn = step(&mut h, &text, Some(&syn));
            assert_eq!(fences(&syn), 1, "{to:?}");
        }
        // A line that closes the block early (the old closing line then
        // opens a block to the end, too large for a chunk: a chunk of its
        // own, #647) and taken back; another language; the closing line gone
        // and back. From scratch in between, as the worker settles.
        for (from, to) in [
            ("fn f60(", "```\nfn f60("),
            ("```\nfn f60(", "fn f60("),
            ("```rust\n", "```py\n"),
            ("```py\n", "```rust\n"),
            ("```\n\n## B", "\n## B"),
            ("\n## B", "```\n\n## B"),
        ] {
            let at = text.find(from).unwrap();
            text.replace_range(at..at + from.len(), to);
            syn = step(&mut h, &text, Some(&syn));
            if !syn.is_chunked() {
                syn = step(&mut h, &text, None);
            }
        }
        // JavaScript: its results are settled (#594), then exact.
        let js: String = (0..200)
            .map(|i| format!("const v{i} = `t${{{i}}}`; // c\n"))
            .collect();
        let mut text = doc("js", &js);
        let mut syn = step(&mut h, &text, None);
        assert_eq!(fences(&syn), 1);
        for (from, to) in [("v30 =", "v330 ="), ("// c\nconst v50", "// c\nconst v50x")] {
            let at = text.find(from).unwrap();
            text.replace_range(at..at + from.len(), to);
            syn = step(&mut h, &text, Some(&syn));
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
    const ADVERSARIAL: [&str; 59] = [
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
        // Block quotes whose paragraphs start otherwise than with a letter
        // (#823 review), and with CRLF line breaks.
        "> **a**\n>\n> [b](u)\n>\n> \"c\"\n>\n> é ü\n>\n> 🙂 d\n>\n> ***\n>\n> -e\n>\n> _f_\n",
        "> a\r\n>\r\n> b *c\r\n> d*\r\n>\r\n> - e\r\n>\r\n> f\r\n\r\nafter\r\n",
        // Block quotes whose paragraphs a chunk may start at (#760):
        // emphasis and code over lines, lists, fences, HTML, nested
        // quotes, lazy lines, setext headings, blanks after `>`, a
        // reference definition, the quote's last lines.
        "> a *b\n> c* d\n>\n> e `f\n> g` h\n>\n> i\n\nafter\n",
        "> a\n>\n> - item\n>\n> b\n>\n> 1. x\n>\n> c\n>\n> 2024. y\n",
        "> a\n>\n> ```\n> code\n>\n> b\n> ```\n>\n> c\n",
        "> a\n>\n> b\nlazy\n>\n> c\n> ---\n>\n> d\n> ===\n",
        "# S\n\n> # H\n>\n> a\n>\n> > nested\n> >\n> > n2\n>\n> b\n",
        "> a\n>\n> <div>\n> x\n>\n> y\n> </div>\n>\n> z\n",
        "> a\n>   \n> b\n>\t\n> c\n>\n>     code\n>\n> d\n",
        "> [a]: u\n>\n> [a] b\n>\n> c\n>\n> | t | u |\n> |---|---|\n>\n> e\n",
        "> a\n>\n> b\n>\n",
        "- > a\n  >\n  > b\n\n> c\n>\n> d\n}\n",
        "> a\n>\n> b\n</x>\n\n> c\n>\n> d\n```\n",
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

    /// A large block quote is analysed in chunks cut at its paragraphs
    /// (#760), with no trees kept, and typing in it analyses a chunk or two
    /// again; the colours and folds (the quote's own fold reaching over
    /// all its chunks) are the whole document's.
    #[test]
    fn a_large_quote_is_cut_at_its_paragraphs() {
        let mut doc = String::from("# Title\n\nIntro.\n\n");
        for i in 0..40 {
            doc.push_str(&format!(
                "> Paragraph {i} with *emphasis*, `code {i}`\n> and a [link](u{i}).\n>\n"
            ));
        }
        doc.push_str("> End.\n\nAfter.\n");
        let mut texts = vec![doc.clone()];
        let mid = doc.find("> Paragraph 20").unwrap();
        for (k, typed) in ["x", " *y", "`", "\n>\n> # H", "\n>\n> - z"]
            .iter()
            .enumerate()
        {
            let mut t = texts[k].clone();
            t.insert_str(mid + 12, typed);
            texts.push(t);
        }
        let refs: Vec<&str> = texts.iter().map(String::as_str).collect();
        check(256, &refs);
        let mut h = Highlighter::new();
        h.set_markdown_chunks(0, 256, 1024);
        let syn = h.analyze(Lang::Markdown, doc, None, None).unwrap();
        assert!(syn.is_chunked());
        assert_eq!(syn.big_chunks(), 0, "no chunk keeps trees");
        assert!(syn.quote_cuts() > 2, "cut at the quote's paragraphs");
    }

    /// A heading in a quote opens a section to the quote's end: a chunk
    /// does not start in it (found by the fuzz, #760). Neither does it at
    /// a line whose next line makes it a table (its fold is the
    /// document's).
    #[test]
    fn a_quote_is_not_cut_in_its_heading_sections_or_tables() {
        check(
            1,
            &[
                "> # S\n>\n> > a\n> >\n> > b\n> </x>\n>\n> after\n>\n> text\n>\n> # A\n>\n> te|\n>   |--\n>\n",
            ],
        );
        check(
            1,
            &["> a\n>\n> b\n\n| 1 \n>\n> b  | c\n> --|--\n> d | e\n>\n> # A\n>\n> e\n>"],
        );
    }

    /// Random documents from pieces of [`ADVERSARIAL`] and random edits
    /// (whole pieces in or out, single characters, the last line break
    /// gone), each analysed from the one before in tiny chunks and
    /// checked against the whole document.
    #[test]
    fn edit_fuzz_in_tiny_chunks() {
        let (chunked, with_errors, trees, approximate, fenced, in_parts, quoted) =
            edit_fuzz(0x2545_f491_4f6c_dd1d, 60, Fuzz::Plain);
        // Most results are in chunks (60 × 25 in all), some with syntax
        // errors the chunks keep.
        println!(
            "{chunked} results in chunks ({with_errors} with syntax errors, {approximate} to settle, {in_parts} of them in parts, {fenced} with a fenced block of its own, {quoted} cut in a block quote), {trees} with trees"
        );
        assert!(quoted > 20, "{quoted} results cut in a block quote");
        assert!(chunked > 1000, "{chunked} results in chunks");
        assert!(in_parts > 20, "{in_parts} results settled in parts");
        assert!(
            fenced > 20,
            "{fenced} results with a fenced block of its own"
        );
        assert!(
            with_errors > 10,
            "{with_errors} chunked results with syntax errors"
        );
    }

    /// [`edit_fuzz_in_tiny_chunks`], every other edit from the result
    /// settled in parts (#577): later edits from it are as exact.
    #[test]
    fn edit_fuzz_from_results_settled_in_parts() {
        let (chunked, .., in_parts, _) = edit_fuzz(0x9e37_79b9_7f4a_7c15, 60, Fuzz::FromSettled);
        assert!(chunked > 1000, "{chunked} results in chunks");
        assert!(in_parts > 20, "{in_parts} results settled in parts");
    }

    /// [`edit_fuzz_in_tiny_chunks`], every edit after a result to settle
    /// from that result once settling it in place freed its large blocks'
    /// trees, and was cancelled or discarded (#577 review).
    #[test]
    fn edit_fuzz_after_settling_cancelled_in_place() {
        let (chunked, .., in_parts, _) = edit_fuzz(0x3039, 60, Fuzz::InPlace);
        assert!(chunked > 1000, "{chunked} results in chunks");
        assert!(in_parts > 20, "{in_parts} results settled in parts");
    }

    /// A lone `\r` ends a line for Markdown: `x\r````` closes the block
    /// there, not at the later `````` line, so the block is not taken as a
    /// chunk of its own (found by `long_edit_fuzz`, round 2651).
    #[test]
    fn a_lone_carriage_return_keeps_a_fence_whole() {
        let text = b"````js\nconst a = 1;\nx\r````\n```\n# no\n````\n";
        assert!(super::find_fence(text, 0, text.len()).is_none());
        let crlf = b"````js\r\nconst a = 1;\r\n````\r\nafter\r\n";
        let found = super::find_fence(crlf, 0, crlf.len()).expect("CRLF is a line break");
        assert_eq!(&crlf[found.hole.clone()], b"const a = 1;\r\n");
    }

    /// A lone `\r` typed into a large fence's content can close it
    /// there (#728 review): the edit is not taken as one inside the
    /// content.
    #[test]
    fn a_lone_carriage_return_typed_into_a_fence_can_close_it() {
        let mut h = Highlighter::new();
        h.set_markdown_chunks(0, 16, 64);
        let mut whole = Highlighter::new();
        let code: String = (0..40)
            .map(|i| format!("fn f{i}() {{ let x = {i}; }}\n"))
            .collect();
        let doc = format!("# T\n\n```rust\n{code}```\n\nafter *em*\n");
        let syn = h.analyze(Lang::Markdown, doc.clone(), None, None).unwrap();
        assert_eq!(syn.fence_chunks(), 1);
        let text = doc.replacen("fn f20(", "//\r```\nfn f20(", 1);
        let syn = h
            .analyze(Lang::Markdown, text.clone(), Some(&syn), None)
            .unwrap();
        let fresh = whole.analyze(Lang::Markdown, text, None, None).unwrap();
        if !syn.may_differ_from_fresh() {
            assert_eq!(syn.spans(), fresh.spans());
            assert_eq!(syn.folds(), fresh.folds());
        }
    }

    /// An edit in a large fence's content that another injected layer
    /// also reaches (seed 0xae9940244c0ed75c, round 333): the update took
    /// the first layer reaching the edit, a YAML layer injected into the
    /// whole chunk, for the content's own and parsed it as the content.
    #[test]
    fn a_fence_update_takes_the_contents_own_layer() {
        let mut h = Highlighter::new();
        h.set_markdown_chunks(0, 1, 160);
        let mut whole = Highlighter::new();
        let t0 = "***\nkey: v\n\n~~~ py\ndef g(x):\n    return x  # n\ndef g(x):\n    return x  # n\ndef g(x):\n    return x  # n\ndef g(x):\n    return x  # n\ndef g(x):\n    return x  # n\ndef g(x):\n    return x  # n\ndef g(x):\n    return x  # n\n~~~\nafter\n\nax\n\ntext\n\n---\n\ni**\n# B   y\n\n[^1]: note\n\n> quote\nlazy\n\nafter\n\nb\nSub\n---";
        let t1 = "***\nkey: v\n\n~~~ py\ndef g(x):\n    return x  # n\ndef g(x):\n    n\ndef g(x):\n    return x  # n\ndef g(x):\n    return x  # n\ndef g(x):\n    return x  # n\ndef g(x):\n    return x  # n\n~~~\nafter\n\nax\n\ntext\n\n---\n\ni**\n# B   y\n\n[^1]: note\n\n> quote\nlazy\n\nafter\n\nb\nSub\n---";
        let s0 = h.analyze(Lang::Markdown, t0.into(), None, None).unwrap();
        assert_eq!(s0.fence_chunks(), 1);
        let s1 = h
            .analyze(Lang::Markdown, t1.into(), Some(&s0), None)
            .unwrap();
        let fresh = whole
            .analyze(Lang::Markdown, t1.into(), None, None)
            .unwrap();
        assert!(s1.may_differ_from_fresh() || s1.spans() == fresh.spans());
        assert!(s1.may_differ_from_fresh() || s1.folds() == fresh.folds());
    }

    /// A fenced block's content in a large text is highlighted only
    /// around the edit, as with trees (#693): a block comment opened in
    /// the middle of 300 KiB of fenced Rust turns the rest of the fence
    /// into a comment, but the update colours only `AROUND` each way of
    /// the edit. The window is exact, and the result may differ from a
    /// fresh analysis until it is settled, also after a later small edit.
    #[test]
    fn a_large_fence_is_highlighted_only_around_the_edit() {
        use crate::Span;
        use crate::incremental::{AROUND, CAP_FROM};
        use std::ops::Range;
        let unit = "fn f(x: u32) -> u32 { let y = x + 1; y * 2 } // note\n";
        let code = unit.repeat(CAP_FROM / unit.len() + 400);
        let doc = format!("# Title\n\nSome text.\n\n```rust\n{code}```\n\nMore text.\n");
        let mut h = Highlighter::new();
        let s0 = h.analyze(Lang::Markdown, doc.clone(), None, None).unwrap();
        assert_eq!(s0.fence_chunks(), 1);
        let fence_at = doc.find("```rust\n").unwrap() + 8;
        let at = fence_at + code.len() / 2 / unit.len() * unit.len();
        let mut edited = doc.clone();
        edited.insert_str(at, "/* ");
        let s1 = h
            .analyze(Lang::Markdown, edited.clone(), Some(&s0), None)
            .unwrap();
        assert_eq!(s1.fence_chunks(), 1, "updated in the fence's chunk");
        let window = s1.rehighlighted();
        assert!(window.contains(&at));
        assert!(
            window.len() <= 2 * AROUND + 2 * unit.len() + 3,
            "{window:?}"
        );
        let fresh = Highlighter::new()
            .analyze(Lang::Markdown, edited.clone(), None, None)
            .unwrap();
        let clip = |spans: &[Span], w: &Range<usize>| -> Vec<Span> {
            spans
                .iter()
                .filter(|sp| sp.range.end > w.start && sp.range.start < w.end)
                .map(|sp| Span {
                    range: sp.range.start.max(w.start)..sp.range.end.min(w.end),
                    style: sp.style,
                })
                .collect()
        };
        assert_eq!(clip(s1.spans(), &window), clip(fresh.spans(), &window));
        assert!(s1.may_differ_from_fresh(), "settled later");
        assert_ne!(s1.spans(), fresh.spans(), "the rest is not yet commented");
        // A small edit far above keeps it to be settled.
        let mut again = edited.clone();
        again.insert(fence_at + 10, 'x');
        let s2 = h
            .analyze(Lang::Markdown, again.clone(), Some(&s1), None)
            .unwrap();
        assert!(s2.may_differ_from_fresh(), "still capped");
    }

    /// Seed 7 failed at round 2811 (#728 review): a fenced block's
    /// layer and colours, taken over from a result that could differ from
    /// an analysis from scratch, were reported as not differing. In
    /// release, about 25 s: `cargo test --release -p text3-language --lib
    /// edit_fuzz_seed_7 -- --ignored`.
    #[test]
    #[ignore = "slow; run in release"]
    fn edit_fuzz_seed_7() {
        edit_fuzz(7, 2812, Fuzz::Plain);
    }

    /// [`edit_fuzz_in_tiny_chunks`] at length, reproducibly:
    /// `TEXT3_FUZZ_SEED=<u64, 0x… or decimal> TEXT3_FUZZ_ROUNDS=<n>
    /// cargo test --release -p text3-language --lib long_edit_fuzz --
    /// --ignored --nocapture` (docs/TESTING.md); `TEXT3_FUZZ_FROM_SETTLED=1`
    /// goes on from results settled in parts, `TEXT3_FUZZ_IN_PLACE=1` from
    /// results whose settling freed their trees ([`Fuzz::InPlace`]).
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
        let mode = if std::env::var_os("TEXT3_FUZZ_FROM_SETTLED").is_some() {
            Fuzz::FromSettled
        } else if std::env::var_os("TEXT3_FUZZ_IN_PLACE").is_some() {
            Fuzz::InPlace
        } else {
            Fuzz::Plain
        };
        let (chunked, with_errors, trees, approximate, fenced, in_parts, quoted) =
            edit_fuzz(seed, rounds, mode);
        println!(
            "seed {seed:#x}, {rounds} rounds: {chunked} results in chunks ({with_errors} with syntax errors, {approximate} to settle, {in_parts} of them in parts, {fenced} with a fenced block of its own, {quoted} cut in a block quote), {trees} with trees"
        );
    }

    /// What [`edit_fuzz`] goes on from after a result to settle (#577).
    #[derive(Clone, Copy, PartialEq)]
    enum Fuzz {
        /// The result itself, settled only in a copy.
        Plain,
        /// On every other step the result settled in parts, as the worker
        /// keeps it.
        FromSettled,
        /// The result after settling it in parts in place, freeing its
        /// large blocks' trees, then cancelled (every third step) or
        /// discarded: what the worker keeps when a request interrupts it.
        InPlace,
    }

    /// Results in chunks (with syntax errors among them) and with trees,
    /// and how many were settled in parts ([`Fuzz`]).
    fn edit_fuzz(
        seed: u64,
        rounds: usize,
        mode: Fuzz,
    ) -> (usize, usize, usize, usize, usize, usize, usize) {
        // Fenced blocks larger than a chunk of the rounds that limit them
        // (#716): their content, the lines that might close them, and
        // what follows them.
        let large = [
            format!(
                "```rust\n{}```\n\n",
                "fn f(x: u32) -> u32 { x + 1 } // n\n".repeat(6)
            ),
            format!(
                "~~~ py\n{}~~~\nafter\n\n",
                "def g(x):\n    return x  # n\n".repeat(7)
            ),
            format!(
                "````js\n{}````\n# H\n",
                "const s = `t${a}`; // ``` x\n".repeat(7)
            ),
        ];
        let pieces: Vec<&str> = ADVERSARIAL
            .iter()
            .flat_map(|t| t.split_inclusive("\n\n"))
            .chain(large.iter().map(String::as_str))
            .collect();
        let chars = [
            "\n", "#", " ", "`", "*", "-", ">", "<", "x", "\n\n", "```\n", "# H\n", "> ", "\n>\n> ",
        ];
        let mut rng = Rng(seed);
        let mut h = Highlighter::new();
        let mut whole = Highlighter::new();
        let (mut chunked, mut with_errors, mut trees, mut approximate) = (0, 0, 0, 0);
        // Results with a fenced block a chunk of its own (#716).
        let mut fenced = 0;
        // Results settled in parts (#577).
        let mut in_parts = 0;
        // Results with a chunk starting or ending in a block quote (#760).
        let mut quoted = 0;
        let (language, _) = Lang::Markdown.grammar().unwrap();
        let mut parser = tree_sitter::Parser::new();
        parser.set_language(&language).unwrap();
        for round in 0..rounds {
            // Every other round with blocks too large for a chunk: a fenced
            // block then is a chunk of its own (#716), so is any other
            // (#647).
            let max = if round % 2 == 1 { 160 } else { usize::MAX };
            h.set_markdown_chunks(0, [1, 16, 64][round % 3], max);
            let mut text: String = (0..12).map(|_| pieces[rng.below(pieces.len())]).collect();
            // Two rounds in four one block quote (#760): chunks start and
            // end at its paragraphs; in one of them (blocks limited) a
            // quote too large for a chunk is a chunk of its own, beside the
            // fenced block inserted below.
            let in_quote = round % 4 >= 2;
            if in_quote {
                text = text
                    .split_inclusive('\n')
                    .map(|l| {
                        if l.trim().is_empty() {
                            format!(">{l}")
                        } else {
                            format!("> {l}")
                        }
                    })
                    .collect();
            }
            if max < usize::MAX {
                // One fenced block larger than a chunk, at a block start: in
                // a quote, after one of its blank lines, which the fence
                // line ends (#823 review).
                let after = if in_quote { "\n>\n" } else { "\n\n" };
                let at = text
                    .match_indices(after)
                    .nth(rng.below(6))
                    .map_or(0, |(i, _)| i + after.len());
                text.insert_str(at, &large[round / 2 % large.len()]);
            }
            let mut prev: Option<crate::Syntax> = None;
            // As the worker does (#821): each replaced result recycled,
            // its text's buffer taking the next text.
            let mut spare_text = String::new();
            for step in 0..25 {
                let before = prev.as_ref().map(|p| p.text().to_owned());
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
                // As the worker does on every other step (#821): the
                // previous result's spans moved into the update
                // (`analyze_from`), after an update cancelled at once,
                // which leaves them as they were (or, done before it saw
                // the flag, is the result). Else from a borrowed one.
                let mut syn = match prev.as_mut().filter(|_| step % 2 == 0) {
                    Some(p) => {
                        let spans = p.spans().to_vec();
                        let stop = std::sync::atomic::AtomicUsize::new(1);
                        let mut input = std::mem::take(&mut spare_text);
                        input.clear();
                        input.push_str(&text);
                        match h.analyze_from(Lang::Markdown, input, Some(&mut *p), Some(&stop)) {
                            Ok(done) => done,
                            Err(crate::HighlightError::Cancelled) => {
                                assert_eq!(p.spans(), spans, "given back when cancelled");
                                h.analyze_from(Lang::Markdown, text.clone(), Some(p), None)
                                    .unwrap()
                            }
                            Err(e) => panic!("{e:?}"),
                        }
                    }
                    None => h
                        .analyze(Lang::Markdown, text.clone(), prev.as_ref(), None)
                        .unwrap(),
                };
                let fresh = whole
                    .analyze(Lang::Markdown, text.clone(), None, None)
                    .unwrap();
                let at = format!(
                    "seed {seed:#x} round {round} step {step} (target {}, max {max}): {text:?}\nfrom {before:?}",
                    [1, 16, 64][round % 3]
                );
                // A syntax error the chunks cannot keep keeps the trees
                // (`Parsed::Error`) until the next analysis from scratch.
                if syn.is_chunked() {
                    // What the next edit starts from: on every other step
                    // a result settled in parts, as the worker keeps it.
                    let mut next = None;
                    // Flagged until settled with a syntax error the chunks
                    // cannot keep (#680): then the analysis from scratch
                    // equals the whole document's.
                    if syn.may_differ_from_fresh() {
                        let settled = settle(&mut h, &syn);
                        if settled.rehighlighted().len() < text.len() {
                            in_parts += 1;
                            if mode == Fuzz::FromSettled && step % 2 == 1 {
                                next = Some(settled.clone());
                            }
                        }
                        // In chunks, unless a block is too large for one
                        // (in rounds that limit them): then with trees.
                        assert!(
                            settled.is_chunked() || max < usize::MAX,
                            "settled in chunks, {at}"
                        );
                        assert!(!settled.may_differ_from_fresh(), "{at}");
                        assert_eq!(settled.spans(), fresh.spans(), "settled spans, {at}");
                        assert_eq!(settled.folds(), fresh.folds(), "settled folds, {at}");
                        approximate += 1;
                        if mode == Fuzz::InPlace {
                            let stop =
                                std::sync::atomic::AtomicUsize::new(usize::from(step % 3 == 0));
                            match h.settle_parts(&mut syn, true, Some(&stop)) {
                                Ok(_) | Err(crate::HighlightError::Cancelled) => {}
                                Err(e) => panic!("{e:?}, {at}"),
                            }
                            // Freed or not, it is still to settle.
                            assert!(syn.may_differ_from_fresh(), "{at}");
                        }
                    } else {
                        assert_eq!(syn.spans(), fresh.spans(), "spans, {at}");
                        assert_eq!(syn.folds(), fresh.folds(), "folds, {at}");
                    }
                    chunked += 1;
                    fenced += usize::from(syn.fence_chunks() > 0);
                    quoted += usize::from(syn.quote_cuts() > 0);
                    if parser.parse(&text, None).unwrap().root_node().has_error() {
                        with_errors += 1;
                    }
                    if let Some(old) = prev.replace(next.unwrap_or(syn)) {
                        spare_text = h.recycle(old);
                    }
                } else {
                    trees += 1;
                    if let Some(old) = prev.take() {
                        spare_text = h.recycle(old);
                    }
                }
            }
        }
        (
            chunked,
            with_errors,
            trees,
            approximate,
            fenced,
            in_parts,
            quoted,
        )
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

    /// Typing 60 characters into a 1 MiB fenced block of JavaScript or
    /// Rust in Markdown (#716), and before it: time per key, the first
    /// analysis, and the heap with the analysis held. `cargo test --release
    /// -p text3-language --lib bench_typing_in_large_fence -- --ignored
    /// --nocapture`.
    #[test]
    #[ignore = "benchmark; run in release"]
    fn bench_typing_in_large_fence() {
        let mut js = String::new();
        let mut rust = String::new();
        let mut i = 0;
        while js.len() < 1 << 20 {
            js.push_str(&format!(
                "function f{i}(x) {{ const s = `v${{x}}`; return s + {i}; }} // note {i}\n"
            ));
            rust.push_str(&format!(
                "fn f{i}(x: u32) -> u32 {{ let s = x * 2; s + {i} }} // note {i}\n"
            ));
            i += 1;
        }
        let typed = "let typed = compute(alpha, beta) + 42; // just typing here!\n";
        for (name, lang, code) in [("js", "js", &js), ("rust", "rust", &rust)] {
            let doc = format!("# Title\n\nSome *text*.\n\n```{lang}\n{code}```\n\nMore text.\n");
            for (place, at) in [
                ("in the fence", {
                    let mid = doc.len() / 2;
                    mid + doc[mid..].find('\n').unwrap() + 1
                }),
                ("before it", doc.find("Some").unwrap()),
            ] {
                let base = heap_mib();
                let mut h = Highlighter::new();
                let t = std::time::Instant::now();
                let mut syn = h.analyze(Lang::Markdown, doc.clone(), None, None).unwrap();
                let first = t.elapsed().as_secs_f64() * 1e3;
                let held = heap_mib() - base;
                let mut text = doc.clone();
                let mut times = Vec::new();
                for (k, c) in typed.chars().enumerate() {
                    text.insert(at + k, c);
                    let t = std::time::Instant::now();
                    syn = h
                        .analyze(Lang::Markdown, text.clone(), Some(&syn), None)
                        .unwrap();
                    times.push(t.elapsed().as_secs_f64() * 1e3);
                }
                let after = heap_mib() - base;
                let total: f64 = times.iter().sum();
                times.sort_by(f64::total_cmp);
                println!(
                    "{name}, {place}: first {first:.0} ms (in chunks {}), {} keys median {:.1} ms, slowest {:.1} ms, total {total:.0} ms; heap held {held:.1} MiB, after typing {after:.1} MiB",
                    syn.is_chunked(),
                    times.len(),
                    times[times.len() / 2],
                    times[times.len() - 1],
                );
            }
        }
    }

    /// Typing into a large list and a large table, each about 256 KiB
    /// in 2 MiB of Markdown (#647): time per key, the first analysis, and
    /// the heap held. `cargo test --release -p text3-language --lib
    /// bench_typing_in_large_block -- --ignored --nocapture`.
    #[test]
    #[ignore = "benchmark; run in release"]
    fn bench_typing_in_large_block() {
        let mut list = String::new();
        let mut table = String::from("| name | value | note |\n|---|---|---|\n");
        let mut i = 0;
        while list.len() < 256 << 10 {
            list.push_str(&format!("- item {i} with *emphasis* and `code {i}`\n"));
            table.push_str(&format!("| row {i} | *{i}* | `note {i}` |\n"));
            i += 1;
        }
        let mut filler = String::new();
        let mut j = 0;
        while filler.len() < 1 << 20 {
            filler.push_str(&format!(
                "## Section {j}\n\nSome *emphasis*, **strong** and `code {j}`.\n\n"
            ));
            j += 1;
        }
        let typed = "typed *text* here";
        for (name, block) in [("list", &list), ("table", &table)] {
            let doc = format!("{filler}{block}\n{filler}");
            let mid = filler.len() + block.len() / 2;
            let in_block = mid + doc[mid..].find('\n').unwrap() - 1;
            for (place, at) in [
                ("in the block", in_block),
                ("before it", doc.find("Some").unwrap()),
            ] {
                let base = heap_mib();
                let mut h = Highlighter::new();
                let t = std::time::Instant::now();
                let mut syn = h.analyze(Lang::Markdown, doc.clone(), None, None).unwrap();
                let first = t.elapsed().as_secs_f64() * 1e3;
                let held = heap_mib() - base;
                let mut text = doc.clone();
                let mut times = Vec::new();
                for (k, c) in typed.chars().enumerate() {
                    text.insert(at + k, c);
                    let t = std::time::Instant::now();
                    syn = h
                        .analyze(Lang::Markdown, text.clone(), Some(&syn), None)
                        .unwrap();
                    times.push(t.elapsed().as_secs_f64() * 1e3);
                }
                let after = heap_mib() - base;
                times.sort_by(f64::total_cmp);
                println!(
                    "{name}, {place}: first {first:.0} ms (in chunks {}), {} keys median {:.1} ms, slowest {:.1} ms; heap held {held:.1} MiB, after typing {after:.1} MiB",
                    syn.is_chunked(),
                    times.len(),
                    times[times.len() / 2],
                    times[times.len() - 1],
                );
            }
        }
    }

    /// Typing in a 512 KiB fenced block next to a 256 KiB list (#760):
    /// each key copied the list chunk's analysis with the result. `cargo
    /// test --release -p text3-language --lib bench_fence_beside_large_block
    /// -- --ignored --nocapture`.
    #[test]
    #[ignore = "benchmark; run in release"]
    fn bench_fence_beside_large_block() {
        let mut list = String::new();
        let mut code = String::new();
        let mut i = 0;
        while list.len() < 256 << 10 {
            list.push_str(&format!("- item {i} with *emphasis* and `code {i}`\n"));
            i += 1;
        }
        while code.len() < 512 << 10 {
            code.push_str(&format!("let x{i} = {i};\n"));
            i += 1;
        }
        let doc = format!("# A\n\n{list}\n# B\n\n```rust\n{code}```\n\nend\n");
        let mid = doc.find("```rust").unwrap() + code.len() / 2;
        let at = mid + doc[mid..].find('\n').unwrap() + 1;
        let mut h = Highlighter::new();
        let mut syn = h.analyze(Lang::Markdown, doc.clone(), None, None).unwrap();
        let mut text = doc.clone();
        let mut times = Vec::new();
        for (k, c) in "let typed = 1; // x".chars().enumerate() {
            text.insert(at + k, c);
            let t = std::time::Instant::now();
            syn = h
                .analyze(Lang::Markdown, text.clone(), Some(&syn), None)
                .unwrap();
            times.push(t.elapsed().as_secs_f64() * 1e3);
        }
        times.sort_by(f64::total_cmp);
        println!(
            "fence beside a list: fences {}, large blocks {}, {} keys median {:.2} ms, slowest {:.2} ms",
            syn.fence_chunks(),
            syn.big_chunks(),
            times.len(),
            times[times.len() / 2],
            times[times.len() - 1]
        );
    }

    /// Typing into a document that is one 2 MiB block quote (#760): time
    /// per key, the first analysis, and the heap held. `cargo test
    /// --release -p text3-language --lib bench_typing_in_large_quote --
    /// --ignored --nocapture`.
    #[test]
    #[ignore = "benchmark; run in release"]
    fn bench_typing_in_large_quote() {
        // Paragraphs (separated by blank quote lines), one paragraph, the
        // paragraphs in a heading's section inside the quote, a loose
        // numbered list in the quote (#823 review): none of the last two
        // can be cut, and the places refused should cost little.
        for (name, head, sep, item) in [
            ("paragraphs", "", ">\n", ""),
            ("one paragraph", "", "", ""),
            ("one line", "", "", ""),
            ("in a heading section", "> # Notes\n>\n", ">\n", ""),
            ("loose numbered list", "", ">\n", "1. "),
        ] {
            let mut doc = String::from(head);
            let mut i = 0;
            let more = if item.is_empty() { "" } else { "   " };
            while doc.len() < 2 << 20 {
                doc.push_str(&format!(
                "> {item}Paragraph {i} with *emphasis*, `code {i}` and a [link](u{i}).\n> {more}More text on a second line.\n{sep}"
            ));
                i += 1;
            }
            if name == "one line" {
                doc = doc.trim_end().replace("\n> ", " ") + "\n";
            }
            let mid = doc.len() / 2;
            let at = mid + doc[mid..].find("More text").unwrap();
            let typed = "typed *text* here";
            let base = heap_mib();
            let mut h = Highlighter::new();
            let t = std::time::Instant::now();
            let mut syn = h.analyze(Lang::Markdown, doc.clone(), None, None).unwrap();
            let first = t.elapsed().as_secs_f64() * 1e3;
            let held = heap_mib() - base;
            let mut text = doc.clone();
            let mut times = Vec::new();
            for (k, c) in typed.chars().enumerate() {
                text.insert(at + k, c);
                let t = std::time::Instant::now();
                syn = h
                    .analyze(Lang::Markdown, text.clone(), Some(&syn), None)
                    .unwrap();
                times.push(t.elapsed().as_secs_f64() * 1e3);
            }
            times.sort_by(f64::total_cmp);
            println!(
                "quote, {name}: first {first:.0} ms (in chunks {}, large blocks {}), {} keys median {:.1} ms, slowest {:.1} ms; heap held {held:.1} MiB",
                syn.is_chunked(),
                syn.big_chunks(),
                times.len(),
                times[times.len() / 2],
                times[times.len() - 1],
            );
        }
    }

    /// Opening a document that is one 5 MB list, and its first key (#805):
    /// a tight bullet list (no place where a block could start) and a
    /// loose numbered list (one at every item, none at the top level).
    /// `cargo test --release -p text3-language --lib bench_open_large_list
    /// -- --ignored --nocapture`.
    #[test]
    #[ignore = "benchmark; run in release"]
    fn bench_open_large_list() {
        for (name, sep) in [("bullet", ""), ("loose numbered", "\n")] {
            let mut doc = String::from("# List\n\n");
            let mut i = 0;
            while doc.len() < 5_000_000 {
                let mark = if sep.is_empty() { "-" } else { "1." };
                doc.push_str(&format!(
                    "{mark} item {i} with *emphasis* and `code {i}`\n{sep}"
                ));
                i += 1;
            }
            let mid = doc.len() / 2;
            let at = mid + doc[mid..].find('\n').unwrap() - 1;
            let mut h = Highlighter::new();
            let t = std::time::Instant::now();
            let syn = h.analyze(Lang::Markdown, doc.clone(), None, None).unwrap();
            let open = t.elapsed().as_secs_f64() * 1e3;
            let mut text = doc.clone();
            text.insert(at, 'x');
            let t = std::time::Instant::now();
            let syn = h.analyze(Lang::Markdown, text, Some(&syn), None).unwrap();
            let key = t.elapsed().as_secs_f64() * 1e3;
            println!(
                "5 MB list, {name}: open {open:.0} ms, first key {key:.1} ms (in chunks {}, large blocks {})",
                syn.is_chunked(),
                syn.big_chunks(),
            );
        }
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

    /// A block larger than a chunk may be, with no place inside where a
    /// block starts at the top level (a long list, an unclosed fence), is
    /// a chunk of its own with its trees (#647): the rest of the document
    /// stays in chunks, and typing in it updates it from its trees.
    #[test]
    fn a_block_too_large_for_a_chunk_is_a_chunk_of_its_own() {
        let mut h = Highlighter::new();
        h.set_markdown_chunks(0, 16, 64);
        let mut whole = Highlighter::new();
        let short = format!("# A\n\ntext\n\n{}", "# B\n\nmore *text*\n\n".repeat(8));
        let short = short.as_str();
        let list = format!("# A\n\n{}\n# B\n\ntext\n", "- item *x*\n".repeat(20));
        let open = short.replacen("text\n\n# B", "```\ntext\n\n# B", 1);
        let mut analyze = |h: &mut Highlighter, t: &str, prev| {
            let syn = h.analyze(Lang::Markdown, t.into(), prev, None).unwrap();
            let fresh = whole.analyze(Lang::Markdown, t.into(), None, None).unwrap();
            assert_eq!(syn.spans(), fresh.spans(), "{t:?}");
            assert_eq!(syn.folds(), fresh.folds(), "{t:?}");
            assert!(syn.is_chunked(), "{t:?}");
            syn
        };
        let syn = analyze(&mut h, &list, None);
        assert_eq!(syn.big_chunks(), 1);
        // Typing in the list, from its trees; and before it.
        let typed = list.replacen("- item *x*\n", "- item *x* typed\n", 7);
        let syn = analyze(&mut h, &typed, Some(&syn));
        assert_eq!(syn.big_chunks(), 1);
        let before = typed.replacen("# A", "# A and more", 1);
        let syn = analyze(&mut h, &before, Some(&syn));
        assert_eq!(syn.big_chunks(), 1);
        let syn = analyze(&mut h, short, None);
        assert_eq!(syn.big_chunks(), 0);
        // A fence opened while typing runs to the end: a chunk of its own.
        let syn = analyze(&mut h, &open, Some(&syn));
        assert_eq!(syn.big_chunks(), 1);
        let syn = analyze(&mut h, short, Some(&syn));
        assert_eq!(syn.big_chunks(), 0);
    }

    /// One huge paragraph in a block quote (#760): a key parses and
    /// highlights a window of the inline layer around it, the result is
    /// flagged, equals a fresh analysis around the edit, and settling the
    /// chunk gives the fresh analysis.
    #[test]
    fn a_huge_paragraph_in_a_quote_is_windowed_and_settled() {
        let line = "> word with *emphasis*, `code` and a [link](u) in a line\n";
        let quote = line.repeat(500);
        let filler = "# B\n\nmore *text*\n\n".repeat(150);
        let doc = format!("# A\n\n{quote}\n{filler}");
        let mut h = Highlighter::new();
        h.set_markdown_chunks(0, 16, 64);
        h.set_cap(1000, 300);
        let s0 = h.analyze(Lang::Markdown, doc.clone(), None, None).unwrap();
        assert_eq!(s0.big_chunks(), 1);
        let at = doc.find("> word").unwrap() + 250 * line.len() + 10;
        let mut text = doc.clone();
        let mut s = s0;
        for (k, c) in "ab *c* d".chars().enumerate() {
            text.insert(at + k, c);
            s = h
                .analyze(Lang::Markdown, text.clone(), Some(&s), None)
                .unwrap();
            assert_eq!(s.big_chunks(), 1);
            assert!(s.may_differ_from_fresh(), "{k}");
        }
        let fresh = Highlighter::new()
            .analyze(Lang::Markdown, text.clone(), None, None)
            .unwrap();
        let near = |spans: &[crate::Span]| -> Vec<crate::Span> {
            spans
                .iter()
                .filter(|x| x.range.start + 150 >= at && x.range.end <= at + 150)
                .cloned()
                .collect()
        };
        assert!(!near(fresh.spans()).is_empty());
        assert_eq!(near(s.spans()), near(fresh.spans()));
        let settled = h
            .settle_parts(&mut s, true, None)
            .unwrap()
            .expect("in parts");
        assert_eq!(settled.spans(), fresh.spans());
        assert_eq!(settled.folds(), fresh.folds());
        assert!(!settled.may_differ_from_fresh());
    }

    /// Every named node of a Markdown block tree: kind, bytes and points.
    fn nodes(tree: &tree_sitter::Tree) -> Vec<(String, tree_sitter::Range)> {
        let mut out = Vec::new();
        let mut stack = vec![tree.root_node()];
        while let Some(n) = stack.pop() {
            out.push((n.kind().to_owned(), n.range()));
            let mut walk = n.walk();
            stack.extend(n.named_children(&mut walk));
        }
        out
    }

    /// Random edits in paragraphs of large blocks (#760): where the block
    /// grammar is not run again, its tree, only moved, has the named nodes of
    /// a fresh parse of the text, and the folds are those of a fresh
    /// analysis; so are the colours, or the result is flagged and settles
    /// to them. With and without a window.
    fn fuzz_paragraph_edits(seeds: std::ops::Range<u64>, steps: usize) -> (usize, usize) {
        let bits = [
            "a", "b c", " ", "  ", "*", "**", "`", "```", "~~~", "[", "]", "[x]: y", "(", "|", "-",
            "---", "=", "===", "#", "# ", ">", "> ", "<", "<b>", "</b>", "<!--", "1", "1. ", "2) ",
            ".", ":", "\\", "&amp;", "+ ", "- ", "é", "漢字", "\u{a0}", "\t", "$", "!", "\n", "\r",
            "\r\n",
        ];
        let line_bits = [
            "word and *some* text",
            "*em* first",
            "**b** `c`",
            "`code` x",
            "[link](u) y",
            "[label]: not one",
            "12 monkeys",
            "#tag here",
            "a | b",
            "x | y | z",
            "(note) z",
            "\"q\" w",
            "ä non-ascii",
            "<i>t</i> u",
            "last \\",
            "two  ",
            "~sub~ v",
            "-dash",
        ];
        let after = [
            "\n",
            "===\n\n",
            "--- | ---\n1 | 2\n\n",
            "|-|\n\n",
            "```\ncode\n```\n\n",
            "# H\n\n",
            "- item\n\n",
            "\nx\n\n",
        ];
        let (language, _) = Lang::Markdown.grammar().unwrap();
        let mut parser = tree_sitter::Parser::new();
        parser.set_language(&language).unwrap();
        let mut whole = Highlighter::new();
        let (mut quick, mut exact, mut drifted) = (0, 0, 0);
        for seed in seeds {
            let mut rng = Rng(0x9e37_79b9_7f4a_7c15 ^ ((seed + 1) * 0x2545_f491));
            let mut h = Highlighter::new();
            h.set_markdown_chunks(0, 16, 64);
            if seed % 2 == 0 {
                h.set_cap(0, 160);
            }
            // The first line's and the other lines' markers.
            let (first, rest) = [
                ("", ""),
                ("> ", "> "),
                ("> ", ""),
                ("- ", "  "),
                ("1. ", "   "),
                ("> - ", ">   "),
                ("> > ", "> > "),
                ("- > ", "  > "),
            ][rng.below(8)];
            let eol = if seed % 5 == 4 { "\r\n" } else { "\n" };
            let mut text = String::from(if seed % 3 == 0 { "" } else { "# T\n\n" });
            for _ in 0..3 {
                for l in 0..8 {
                    text.push_str(if l == 0 { first } else { rest });
                    text.push_str(line_bits[rng.below(line_bits.len())]);
                    text.push_str(if seed % 7 == 6 && l > 0 { " " } else { eol });
                }
                if seed % 7 == 6 {
                    text.push_str(eol);
                }
                text.push_str(rest);
                text.push_str(after[rng.below(after.len())]);
            }
            if seed % 4 == 3 {
                text.truncate(text.trim_end().len());
            }
            let mut syn = h.analyze(Lang::Markdown, text.clone(), None, None).unwrap();
            for step in 0..steps {
                let before = text.clone();
                let mut at = rng.below(text.len() + 1);
                while !text.is_char_boundary(at) {
                    at -= 1;
                }
                let mut end = at;
                if rng.below(3) == 0 {
                    end = (at + 1 + rng.below(4)).min(text.len());
                    while !text.is_char_boundary(end) {
                        end += 1;
                    }
                }
                let new = if end > at && rng.below(2) == 0 {
                    ""
                } else {
                    bits[rng.below(bits.len())]
                };
                text.replace_range(at..end, new);
                // The usual update can leave nodes at other places than a
                // fresh parse (Tree-sitter's, always flagged): a tree that
                // had such before this edit still has them after it.
                let mut parse = |g: &crate::Syntax| nodes(&parser.parse(g.text(), None).unwrap());
                let mut as_parsed = |s: &crate::Syntax| -> bool {
                    s.big_syntaxes()
                        .into_iter()
                        .all(|g| nodes(g.tree().unwrap()) == parse(g))
                };
                let was_parsed = as_parsed(&syn);
                let count = h.paragraph_updates;
                syn = h
                    .analyze(Lang::Markdown, text.clone(), Some(&syn), None)
                    .unwrap();
                let at = format!("seed {seed} step {step}: {before:?}\nto {text:?}");
                let fresh = whole
                    .analyze(Lang::Markdown, text.clone(), None, None)
                    .unwrap();
                if h.paragraph_updates > count {
                    quick += 1;
                    if was_parsed {
                        assert_eq!(syn.folds(), fresh.folds(), "folds, {at}");
                        assert!(as_parsed(&syn), "blocks, {at}");
                    }
                    drifted += usize::from(!was_parsed);
                    if !syn.may_differ_from_fresh() {
                        exact += 1;
                        assert_eq!(syn.spans(), fresh.spans(), "spans, {at}");
                        assert_eq!(syn.folds(), fresh.folds(), "folds, {at}");
                    }
                    let settled = settle(&mut h, &syn);
                    assert_eq!(settled.spans(), fresh.spans(), "settled spans, {at}");
                    assert_eq!(settled.folds(), fresh.folds(), "settled folds, {at}");
                }
                if !syn.is_chunked() || rng.below(8) == 0 {
                    syn = h.analyze(Lang::Markdown, text.clone(), None, None).unwrap();
                }
            }
        }
        assert!(drifted * 20 <= quick, "{drifted} of {quick}");
        (quick, exact)
    }

    #[test]
    fn paragraph_edits_without_the_block_grammar_equal_a_fresh_parse() {
        let (quick, exact) = fuzz_paragraph_edits(0..60, 40);
        assert!(quick > 200 && exact > 50, "{quick} quick, {exact} exact");
    }

    /// Edits in a paragraph's line that do change the blocks or folds
    /// (#760, several found by the stress test): they take the
    /// usual update and give the fresh analysis.
    #[test]
    fn paragraph_edits_that_change_blocks_are_not_shortcut() {
        let tail = "word and more text\n".repeat(8);
        for (before, after) in [
            // A marker in a quote's line without one.
            ("> word\na b\n", "> word\n>b\n"),
            // A line that closes the quote's fold.
            ("> word\na b\n", "> word\n]a b\n"),
            // More blanks after a marker.
            ("> word\n> a b\n", "> word\n>  a b\n"),
            // A link definition.
            (">   [l]: a b\n>    c\n", ">   [l]: ab\n>    c\n"),
            // A table's header, by its number of cells.
            ("word\nx y\n--|--\n", "word\nx | y\n--|--\n"),
            ("word\nab c\n", "word\n# ab c\n"),
            ("word\n1x c\n", "word\n1. c\n"),
            ("word\nab c\n", "word\n<!-- c\n"),
        ] {
            let (a, b) = (
                format!("{before}{tail}\nend\n"),
                format!("{after}{tail}\nend\n"),
            );
            let mut h = Highlighter::new();
            h.set_markdown_chunks(0, 16, 64);
            let syn = h.analyze(Lang::Markdown, a, None, None).unwrap();
            assert_eq!(syn.big_chunks(), 1, "{before:?}");
            let syn = h
                .analyze(Lang::Markdown, b.clone(), Some(&syn), None)
                .unwrap();
            assert_eq!(h.paragraph_updates, 0, "{after:?}");
            let fresh = Highlighter::new()
                .analyze(Lang::Markdown, b, None, None)
                .unwrap();
            let settled = settle(&mut h, &syn);
            assert_eq!(settled.folds(), fresh.folds(), "{after:?}");
            assert_eq!(settled.spans(), fresh.spans(), "{after:?}");
        }
    }

    /// The same, wide: `cargo test --release -p text3-language --lib
    /// stress_paragraph_edits -- --ignored --nocapture`.
    #[test]
    #[ignore = "slow; run in release"]
    fn stress_paragraph_edits() {
        println!("{:?}", fuzz_paragraph_edits(1000..9000, 60));
    }

    /// A paragraph that is one huge line (#760): a key parses and
    /// highlights a part of the line around it, exact there, and settles
    /// to the fresh analysis.
    #[test]
    fn a_huge_line_is_windowed_and_settled() {
        let word = "wörd *emph* and `code` <b>b</b> ";
        let mut text = format!("# A\n\n{}\n\nend\n", word.repeat(400).trim_end());
        let mut h = Highlighter::new();
        h.set_markdown_chunks(0, 16, 64);
        h.set_cap(1000, 1200);
        let mut syn = h.analyze(Lang::Markdown, text.clone(), None, None).unwrap();
        let at = text.find("wörd").unwrap() + 200 * word.len();
        for (k, c) in "ab *c* d ".chars().enumerate() {
            text.insert(at + k, c);
            syn = h
                .analyze(Lang::Markdown, text.clone(), Some(&syn), None)
                .unwrap();
            assert_eq!(h.paragraph_updates, k + 1);
            assert!(syn.may_differ_from_fresh());
            assert!(syn.rehighlighted().len() < 1200);
        }
        let fresh = Highlighter::new()
            .analyze(Lang::Markdown, text.clone(), None, None)
            .unwrap();
        let near = |s: &crate::Syntax| -> Vec<crate::Span> {
            s.spans()
                .iter()
                .filter(|x| x.range.start + 150 >= at && x.range.end <= at + 150)
                .cloned()
                .collect()
        };
        assert!(near(&fresh).len() > 5);
        assert_eq!(near(&syn), near(&fresh));
        let settled = settle(&mut h, &syn);
        assert_eq!(settled.spans(), fresh.spans());
        assert_eq!(settled.folds(), fresh.folds());
    }

    /// A large block chunk is capped by the document's size, not its own
    /// (#805): a fence in a quote, smaller than the cap but in a document
    /// larger than it, is highlighted only around the edit, as #767 did
    /// for the whole document; the rest is settled later.
    #[test]
    fn a_large_block_in_a_large_document_is_highlighted_only_around_the_edit() {
        let unit = "> fn f(x: u32) -> u32 { let y = x + 1; y * 2 } // note\n";
        let quote = format!("> ```rust\n{}> ```\n", unit.repeat(40));
        let filler = "# B\n\nmore *text*\n\n".repeat(150);
        let doc = format!("# A\n\n{quote}\n{filler}");
        let mut h = Highlighter::new();
        h.set_markdown_chunks(0, 16, 64);
        // The quote is under the cap, the document over it.
        h.set_cap(quote.len() + 200, 100);
        assert!(doc.len() > quote.len() + 200);
        let s0 = h.analyze(Lang::Markdown, doc.clone(), None, None).unwrap();
        assert_eq!(s0.big_chunks(), 1);
        let at = doc.find("> fn").unwrap() + 20 * unit.len() + 2;
        let mut edited = doc.clone();
        edited.insert_str(at, "/* ");
        let s1 = h
            .analyze(Lang::Markdown, edited.clone(), Some(&s0), None)
            .unwrap();
        assert_eq!(s1.big_chunks(), 1, "updated in the block's chunk");
        let fresh = Highlighter::new()
            .analyze(Lang::Markdown, edited.clone(), None, None)
            .unwrap();
        // Around the edit as from scratch; the rest not yet commented.
        let near = |spans: &[crate::Span]| -> Vec<crate::Span> {
            spans
                .iter()
                .filter(|s| s.range.start >= at - 50 && s.range.end <= at + 50)
                .cloned()
                .collect()
        };
        assert_eq!(near(s1.spans()), near(fresh.spans()));
        assert!(s1.may_differ_from_fresh(), "settled later");
        assert!(s1.spans() != fresh.spans(), "capped around the edit");
        // Settled by analysing the block's chunk again (and the one
        // before it), not the document (#577).
        let mut s1 = s1;
        let settled = h
            .settle_parts(&mut s1, true, None)
            .unwrap()
            .expect("in parts");
        assert_eq!(settled.spans(), fresh.spans());
        assert_eq!(settled.folds(), fresh.folds());
        assert!(!settled.may_differ_from_fresh());
        assert_eq!(settled.big_chunks(), 1);
        let region = settled.rehighlighted();
        assert!(region.contains(&at), "{region:?}");
        assert!(region.end < doc.len() / 2, "{region:?} of {}", doc.len());
        // Until replaced, the result whose trees were freed still counts
        // as differing; typing goes on from the settled one.
        assert!(s1.may_differ_from_fresh());
        edited.insert(at, 'x');
        let s2 = h
            .analyze(Lang::Markdown, edited.clone(), Some(&settled), None)
            .unwrap();
        let fresh = Highlighter::new()
            .analyze(Lang::Markdown, edited, None, None)
            .unwrap();
        assert!(s2.may_differ_from_fresh() || s2.spans() == fresh.spans());
    }

    /// Settling cancelled after it freed a large block's trees (#577
    /// review): later edits around and in the block analyse it from
    /// scratch and stay exact or flagged; without freeing, the result is
    /// left as it was.
    #[test]
    fn a_cancelled_settling_leaves_a_usable_result() {
        let unit = "> fn f(x: u32) -> u32 { let y = x + 1; y * 2 } // note\n";
        let quote = format!("> ```rust\n{}> ```\n", unit.repeat(40));
        let filler = "# B\n\nmore *text*\n\n".repeat(150);
        let doc = format!("# A\n\n{quote}\n{filler}");
        let mut h = Highlighter::new();
        h.set_markdown_chunks(0, 16, 64);
        h.set_cap(quote.len() + 200, 100);
        let s0 = h.analyze(Lang::Markdown, doc.clone(), None, None).unwrap();
        let at = doc.find("> fn").unwrap() + 20 * unit.len() + 2;
        let mut text = doc.clone();
        text.insert_str(at, "/* ");
        let s1 = h
            .analyze(Lang::Markdown, text.clone(), Some(&s0), None)
            .unwrap();
        assert!(s1.may_differ_from_fresh());
        let stop = std::sync::atomic::AtomicUsize::new(1);
        // Without freeing: as it was.
        let mut kept = s1.clone();
        assert!(matches!(
            h.settle_parts(&mut kept, false, Some(&stop)),
            Err(crate::HighlightError::Cancelled)
        ));
        assert_eq!(kept.spans(), s1.spans());
        assert!(kept.may_differ_from_fresh());
        // Freeing first.
        let mut freed = s1.clone();
        assert!(matches!(
            h.settle_parts(&mut freed, true, Some(&stop)),
            Err(crate::HighlightError::Cancelled)
        ));
        assert!(freed.may_differ_from_fresh(), "still to settle");
        for prev in [kept, freed] {
            let mut t = text.clone();
            let mut syn = prev;
            // Before the block, on the first line after it (its chunk
            // analysed again, its text unchanged), and in it.
            let after = t.find("# B").unwrap();
            for (k, edit) in [(0, "x"), (after + 1, "z"), (at + 4, "y")] {
                t.insert_str(k, edit);
                syn = h
                    .analyze(Lang::Markdown, t.clone(), Some(&syn), None)
                    .unwrap();
                let fresh = Highlighter::new()
                    .analyze(Lang::Markdown, t.clone(), None, None)
                    .unwrap();
                assert_eq!(syn.big_chunks(), 1, "{edit:?}");
                if !syn.may_differ_from_fresh() {
                    assert_eq!(syn.spans(), fresh.spans(), "{edit:?}");
                }
                let settled = settle(&mut h, &syn);
                assert_eq!(settled.spans(), fresh.spans(), "{edit:?}");
                assert_eq!(settled.folds(), fresh.folds(), "{edit:?}");
            }
        }
    }

    /// Found by the in-place fuzz (#577 review): after a cancelled
    /// settling freed a large block's trees, an edit before the block that
    /// analyses its chunk again with its text unchanged took the freed
    /// analysis as one to update and failed ("parsing failed"): the tab
    /// lost its colours.
    #[test]
    fn a_large_block_whose_trees_were_freed_is_analysed_from_scratch() {
        let block = "# A\n\n````js\nconst s = `t${a}`; // ``` x\nconst s = `t${a}`; // ``` x\nconst s = `t${a}`; //- ``` x\nconst s = `t${a}`; // ``` x\nconst s = `t${a}`; // ``` x\nconst s = `t${a}`; // ``` x\nconst s = `t${a}`; // ``` x\na\n\n````\n# H\nb";
        let head = "#\n\nd\n---\ntitle: x\nc\n\n~~~ py\ndef g(x):\n    return x  # n\n#def g(x):\n    return x  # n\nxdef g(x):\n    return x  # n\ndef g(x):\n    return x  # n\ndef g(x):\n    r    code\n\n";
        let before = format!(
            "#\n\n[\nc]: <>y> \"t\"\n# H\na\n\nax```\n\n\nafter\n\nc\n\n{}{block}",
            &head[3..]
        );
        let after = format!("{head}{block}");
        let mut h = Highlighter::new();
        h.set_markdown_chunks(0, 1, 160);
        // The JavaScript block updated from its trees: to settle (#594).
        let first = before.replacen("//- ```", "// ```", 1);
        let s0 = h.analyze(Lang::Markdown, first, None, None).unwrap();
        let mut s1 = h
            .analyze(Lang::Markdown, before.clone(), Some(&s0), None)
            .unwrap();
        assert_eq!(s1.big_chunks(), 1);
        assert!(s1.may_differ_from_fresh());
        let stop = std::sync::atomic::AtomicUsize::new(1);
        assert!(matches!(
            h.settle_parts(&mut s1, true, Some(&stop)),
            Err(crate::HighlightError::Cancelled)
        ));
        let s2 = h
            .analyze(Lang::Markdown, after.clone(), Some(&s1), None)
            .unwrap();
        let fresh = Highlighter::new()
            .analyze(Lang::Markdown, after, None, None)
            .unwrap();
        let settled = settle(&mut h, &s2);
        assert_eq!(settled.spans(), fresh.spans());
        assert_eq!(settled.folds(), fresh.folds());
    }

    /// A large fenced block whose update was capped (#693) in a document
    /// of many chunks is settled by analysing its chunk again from
    /// scratch, not the whole document (#577); a JavaScript block, whose
    /// updates are always settled (#594), too. The other large blocks
    /// keep their trees.
    #[test]
    fn a_large_fence_is_settled_alone() {
        let rust: String = (0..200)
            .map(|i| format!("fn f{i}(x: u32) -> u32 {{ x + {i} }}\n"))
            .collect();
        let js: String = (0..200)
            .map(|i| format!("const v{i} = `t${{{i}}}`; // c\n"))
            .collect();
        let filler = "## Part\n\nSome *text* and `code`.\n\n".repeat(300);
        let doc = format!("{filler}```rust\n{rust}```\n\n{filler}```js\n{js}```\n\n{filler}");
        let mut h = Highlighter::new();
        h.set_markdown_chunks(0, 64, 256);
        h.set_cap(0, 200);
        let s0 = h.analyze(Lang::Markdown, doc.clone(), None, None).unwrap();
        assert_eq!(s0.fence_chunks(), 2);
        assert!(!s0.may_differ_from_fresh());
        for (typed, near) in [("/* ", "fn f100("), ("let y = 1; ", "const v100")] {
            let at = doc.find(near).unwrap();
            let mut text = doc.clone();
            text.insert_str(at, typed);
            let mut s1 = h
                .analyze(Lang::Markdown, text.clone(), Some(&s0), None)
                .unwrap();
            assert!(s1.may_differ_from_fresh(), "{typed:?}");
            let fresh = Highlighter::new()
                .analyze(Lang::Markdown, text.clone(), None, None)
                .unwrap();
            let settled = h
                .settle_parts(&mut s1, true, None)
                .unwrap()
                .expect("in parts");
            assert_eq!(settled.spans(), fresh.spans(), "{typed:?}");
            assert_eq!(settled.folds(), fresh.folds(), "{typed:?}");
            assert!(!settled.may_differ_from_fresh(), "{typed:?}");
            assert_eq!(settled.fence_chunks(), 2, "{typed:?}");
            let region = settled.rehighlighted();
            assert!(region.contains(&at), "{typed:?}: {region:?}");
            // The block's chunk and the one before it.
            assert!(
                region.len() < rust.len().max(js.len()) + 1024,
                "{typed:?}: {region:?} of {}",
                text.len()
            );
            assert!(s1.may_differ_from_fresh(), "until replaced");
        }
    }

    /// A syntax error the chunks cannot keep (#680) is settled from near
    /// it on, not by analysing the whole document again (#577), as is the
    /// same text once the error is gone, with the folds of the sections the
    /// error had ended; a further edit before the error keeps that.
    #[test]
    fn a_syntax_error_is_settled_from_near_it() {
        let part = |i: usize| format!("## Part {i}\n\nSome *text* and `code`.\n\n- item\n\n");
        let doc: String = std::iter::once("# Title\n\nintro\n\n".to_owned())
            .chain((0..200).map(part))
            .collect();
        let at = doc.find("## Part 150").unwrap();
        let mut h = Highlighter::new();
        h.set_markdown_chunks(0, 64, 1024);
        let mut syn = h.analyze(Lang::Markdown, doc.clone(), None, None).unwrap();
        let error = "| `y |\n|--\n**b\n\n";
        let broken = format!("{}{error}{}", &doc[..at], &doc[at..]);
        let early = broken.replacen("Part 20\n", "Part *20*\n", 1);
        let fixed = early.replacen(error, "", 1);
        for (name, text, tails) in [
            ("broken", &broken, 1),
            ("edited before the error", &early, 2),
            ("fixed", &fixed, 2),
        ] {
            syn = h
                .analyze(Lang::Markdown, text.clone(), Some(&syn), None)
                .unwrap();
            assert!(syn.may_differ_from_fresh(), "{name}");
            let settled = h
                .settle_parts(&mut syn, true, None)
                .unwrap()
                .expect("in parts");
            let fresh = Highlighter::new()
                .analyze(Lang::Markdown, text.clone(), None, None)
                .unwrap();
            assert_eq!(settled.spans(), fresh.spans(), "{name}");
            assert_eq!(settled.folds(), fresh.folds(), "{name}");
            assert!(!settled.may_differ_from_fresh(), "{name}");
            assert_eq!(h.tails, tails, "{name}");
            let region = settled.rehighlighted();
            assert!(
                region.start > at - 1024,
                "{name}: {region:?}, error at {at}"
            );
            syn = settled;
        }
        // The error gone: nothing is left to settle after the next key.
        let next = format!("x{fixed}");
        let syn = h.analyze(Lang::Markdown, next, Some(&syn), None).unwrap();
        assert!(!syn.may_differ_from_fresh());
    }

    /// Without a heading near it (none at all, or only a title in the
    /// first chunk), a syntax error is still settled from near it, from a
    /// paragraph's start (#577).
    #[test]
    fn a_syntax_error_is_settled_from_near_it_without_headings() {
        let part = |i: usize| format!("Part {i}\n\nSome *text* and `code`.\n\n- item\n\n");
        for head in ["", "# Title\n\n", "## Sub\n\nx\n\n# Title\n\n"] {
            let doc: String = std::iter::once(head.to_owned())
                .chain((0..200).map(part))
                .collect();
            let at = doc.find("Part 150").unwrap();
            let mut h = Highlighter::new();
            h.set_markdown_chunks(0, 64, 1024);
            let mut syn = h.analyze(Lang::Markdown, doc.clone(), None, None).unwrap();
            let error = "| `y |\n|--\n**b\n\n";
            let broken = format!("{}{error}{}", &doc[..at], &doc[at..]);
            let early = broken.replacen("Part 20\n", "Part *20*\n", 1);
            for (name, text) in [("broken", &broken), ("edited before", &early)] {
                syn = h
                    .analyze(Lang::Markdown, text.clone(), Some(&syn), None)
                    .unwrap();
                let settled = h
                    .settle_parts(&mut syn, true, None)
                    .unwrap()
                    .unwrap_or_else(|| panic!("{head:?} {name}: not in parts"));
                let fresh = Highlighter::new()
                    .analyze(Lang::Markdown, text.clone(), None, None)
                    .unwrap();
                assert_eq!(settled.spans(), fresh.spans(), "{head:?} {name}");
                assert_eq!(settled.folds(), fresh.folds(), "{head:?} {name}");
                let region = settled.rehighlighted();
                assert!(
                    region.start > at - 1024,
                    "{head:?} {name}: {region:?}, error at {at}"
                );
                syn = settled;
            }
            assert!(h.tails >= 2, "{head:?}: {}", h.tails);
        }
    }

    /// Typing in a large fenced block moves the large blocks after it too:
    /// their places stayed where they were, and settling then analysed from
    /// the middle of a chunk (#577).
    #[test]
    fn typing_in_a_fenced_block_moves_the_large_blocks_after_it() {
        let code = "let x = 1;\n".repeat(20);
        let list = "1. item *x*\n\n".repeat(20);
        let doc = format!("# A\n\n```rust\n{code}```\n\n{list}# B\n\ntext\n");
        let mut h = Highlighter::new();
        h.set_markdown_chunks(0, 16, 64);
        let syn = h.analyze(Lang::Markdown, doc.clone(), None, None).unwrap();
        assert_eq!((syn.fence_chunks(), syn.big_chunks()), (1, 1));
        let mut text = doc.clone();
        text.insert_str(doc.find("x = 1").unwrap(), "yy");
        let syn = h.analyze(Lang::Markdown, text, Some(&syn), None).unwrap();
        assert_eq!(syn.big_chunks(), 1);
        assert!(syn.big_chunks_at_starts());
    }

    /// Large enough random documents that a syntax error is parsed from
    /// near it on (#577), and random edits from results settled so: equal
    /// to the whole document's analysis. As [`long_edit_fuzz`] for the
    /// seed and rounds.
    #[test]
    fn errors_parsed_from_near_them_equal_the_whole_document() {
        let var = |k: &str| std::env::var(k).ok()?.parse::<u64>().ok();
        let mut rng = Rng(var("TEXT3_FUZZ_SEED").unwrap_or(0x5bd1_e995));
        let rounds = var("TEXT3_FUZZ_ROUNDS").unwrap_or(60);
        let pieces: Vec<&str> = ADVERSARIAL
            .iter()
            .flat_map(|t| t.split_inclusive("\n\n"))
            .collect();
        let clean = ["text *a*\n\n", "- b\n\n", "> c\n\n", "`d` e\n\n"];
        let errors = ["| `y |\n|--\n**b\n\n", "- | a |\n  |--\n\n"];
        let mut h = Highlighter::new();
        let mut whole = Highlighter::new();
        for round in 0..rounds {
            let max = if round % 2 == 1 { 160 } else { usize::MAX };
            h.set_markdown_chunks(0, [1, 16, 64][round as usize % 3], max);
            // Every third round without headings, but perhaps a title.
            let flat = round % 3 == 0;
            let mut text = String::new();
            if flat && rng.below(2) == 0 {
                text.push_str("# T\n\n");
            }
            for i in 0..30 {
                text.push_str(match rng.below(4) {
                    0 if flat => {
                        ["Plain.\n\n", "1 one\n\n", "Setext\n===\n\n", "- x\n\ny\n\n"][rng.below(4)]
                    }
                    0 => ["# A\n\n", "## B\n\n", "### C\n", " ## D\n\n"][rng.below(4)],
                    1 if i > 15 => match pieces[rng.below(pieces.len())] {
                        p if flat && p.contains('#') => "text *a*\n\n",
                        p => p,
                    },
                    _ => clean[rng.below(clean.len())],
                });
            }
            let mut prev: Option<crate::Syntax> = None;
            for step in 0..12 {
                let mut i = rng.below(text.len() + 1);
                while !text.is_char_boundary(i) {
                    i -= 1;
                }
                let line = text[..i].rfind('\n').map_or(0, |i| i + 1);
                match rng.below(6) {
                    0 => text.insert_str(line, errors[rng.below(errors.len())]),
                    1 => text.insert_str(line, pieces[rng.below(pieces.len())]),
                    2 => {
                        for e in errors {
                            text = text.replacen(e, "", 1);
                        }
                    }
                    3 => {
                        let end = text[i..]
                            .char_indices()
                            .nth(12)
                            .map_or(text.len(), |c| i + c.0);
                        text.replace_range(i..end, "");
                    }
                    _ => text.insert_str(i, ["x", "\n", "# ", "`", "\n\n"][rng.below(5)]),
                }
                let syn = h
                    .analyze(Lang::Markdown, text.clone(), prev.as_ref(), None)
                    .unwrap();
                let fresh = whole
                    .analyze(Lang::Markdown, text.clone(), None, None)
                    .unwrap();
                let settled = match syn.may_differ_from_fresh() {
                    true => settle(&mut h, &syn),
                    false => syn.clone(),
                };
                let at = format!("round {round} step {step}: {text:?}");
                assert_eq!(settled.spans(), fresh.spans(), "{at}");
                assert_eq!(settled.folds(), fresh.folds(), "{at}");
                prev = Some(if step % 3 == 0 { syn } else { settled }).filter(|s| s.is_chunked());
            }
        }
        println!("{} parsed from near the error", h.tails);
        assert!(
            h.tails as u64 > rounds,
            "{} parsed from near the error",
            h.tails
        );
    }

    /// A block that cannot be cut, with many places where a block could
    /// start but none at the top level (a loose numbered list), is found
    /// with the block grammar alone (#805): the full analysis runs once
    /// for the block's chunk, not for every place tried, about twice the
    /// document in all.
    #[test]
    fn an_uncuttable_block_is_analysed_once() {
        let list = "1. item *x*\n\n".repeat(400);
        for doc in [
            format!("# A\n\n{list}"),
            format!("# A\n\n{list}# B\n\ntext\n"),
        ] {
            let mut h = Highlighter::new();
            h.set_markdown_chunks(0, 16, 64);
            let syn = h.analyze(Lang::Markdown, doc.clone(), None, None).unwrap();
            let fresh = Highlighter::new()
                .analyze(Lang::Markdown, doc.clone(), None, None)
                .unwrap();
            assert_eq!(syn.spans(), fresh.spans());
            assert_eq!(syn.folds(), fresh.folds());
            assert_eq!(syn.big_chunks(), 1);
            assert!(
                h.big_bytes < doc.len() + doc.len() / 4,
                "{} bytes analysed for {}",
                h.big_bytes,
                doc.len()
            );
        }
    }

    /// What settling costs once typing pauses in 2 MiB of Markdown
    /// (#577), typing where the result can differ from a fresh one: an
    /// error in a 512 KiB fenced Rust block, an open comment in it
    /// (highlighted only around the edit), JavaScript in a fenced block,
    /// a broken table after a 256 KiB list, in the middle of the document,
    /// and one at its start (errors the chunks cannot keep, #680: settled
    /// from near them on). For each: whether the worker settles
    /// it, the time an analysis from scratch takes, and the time settling
    /// in parts takes (`Highlighter::settle_parts`) and what it analyses;
    /// then the next key from the result with its trees and with them
    /// freed (a settling interrupted). `cargo test --release -p text3-language --lib bench_settle --
    /// --ignored --nocapture`.
    #[test]
    #[ignore = "benchmark; run in release"]
    fn bench_settle() {
        let mut filler = String::new();
        let mut i = 0;
        while filler.len() < 640 << 10 {
            filler.push_str(&format!(
                "## Section {i}\n\nSome *emphasis*, **strong** and `code {i}`.\n\n- item\n\n```rust\nfn f{i}() {{}}\n```\n\n"
            ));
            i += 1;
        }
        let (mut rust, mut js, mut list) = (String::new(), String::new(), String::new());
        while rust.len() < 512 << 10 {
            rust.push_str(&format!("let x{i} = f({i}); // note {i}\n"));
            js.push_str(&format!("const x{i} = f({i}); // note {i}\n"));
            list.push_str(&format!("- item {i} with *emphasis* and `code {i}`\n"));
            i += 1;
        }
        list.truncate(256 << 10);
        list.truncate(list.rfind('\n').unwrap() + 1);
        let fence = |lang: &str, code: &str| format!("{filler}```{lang}\n{code}```\n\n{filler}");
        let in_block = |doc: &str| {
            let mid = doc.len() / 2;
            mid + doc[mid..].find('\n').unwrap() + 1
        };
        let rust_doc = fence("rust", &rust);
        let list_doc = format!("{filler}{list}\n{filler}{filler}");
        let cases = [
            (
                "error in a Rust fence",
                rust_doc.clone(),
                in_block(&rust_doc),
                "let = ;",
            ),
            (
                "comment opened in a Rust fence",
                rust_doc.clone(),
                in_block(&rust_doc),
                "/* ",
            ),
            (
                "JavaScript fence",
                fence("js", &js),
                in_block(&fence("js", &js)),
                "let y = 1;",
            ),
            (
                "error in a list",
                list_doc.clone(),
                in_block(&list_doc),
                "| a |\n|--\n",
            ),
            (
                "broken table",
                rust_doc.clone(),
                40,
                "\n\n| `y |\n|--\n**b\n",
            ),
        ];
        for (name, doc, at, typed) in &cases {
            let mut h = Highlighter::new();
            let mut syn = h.analyze(Lang::Markdown, doc.clone(), None, None).unwrap();
            let mut text = doc.clone();
            for (k, c) in typed.char_indices() {
                text.insert(at + k, c);
                syn = h
                    .analyze(Lang::Markdown, text.clone(), Some(&syn), None)
                    .unwrap();
            }
            let flagged = syn.may_differ_from_fresh();
            let t = std::time::Instant::now();
            let fresh = h.analyze(Lang::Markdown, text.clone(), None, None).unwrap();
            let whole = t.elapsed().as_secs_f64() * 1e3;
            let kept = syn.clone();
            let t = std::time::Instant::now();
            let parts = h.settle_parts(&mut syn, true, None).unwrap();
            let in_parts = t.elapsed().as_secs_f64() * 1e3;
            let region = parts.as_ref().map_or(0, |p| p.rehighlighted().len());
            // The next key after a settling interrupted with the trees kept
            // (below `SETTLE_FREES_FROM`) and freed (from it on).
            let mut next = text.clone();
            next.insert(*at, 'x');
            let mut key = |prev: &crate::Syntax| {
                let t = std::time::Instant::now();
                h.analyze(Lang::Markdown, next.clone(), Some(prev), None)
                    .unwrap();
                t.elapsed().as_secs_f64() * 1e3
            };
            let (key_kept, key_freed) = (key(&kept), key(&syn));
            assert!(
                parts
                    .as_ref()
                    .is_none_or(|p| p.spans() == fresh.spans() && p.folds() == fresh.folds())
            );
            println!(
                "{name}: {} KiB, fences {}, large blocks {}; flagged {flagged}, from scratch {whole:.0} ms; in parts {} ({} KiB) {in_parts:.0} ms; next key {key_kept:.0} ms, trees freed {key_freed:.0} ms",
                doc.len() >> 10,
                fresh.fence_chunks(),
                fresh.big_chunks(),
                parts.is_some(),
                region >> 10,
            );
        }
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
