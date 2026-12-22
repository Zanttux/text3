//! Incremental syntax analysis: the syntax trees, highlight spans and
//! folds of one document, updated after an edit instead of recomputed.
//!
//! The previous [`Syntax`] keeps its text and its language layers (see
//! [`crate::layers`]). A new snapshot is compared with the old text
//! (common prefix and suffix), which gives one [`InputEdit`] covering
//! every change; the top tree is edited and parsed again, reusing the
//! unchanged parts. No edit history is needed, so the result cannot drift
//! from the text whatever happened in between (undo, reload, several
//! edits).
//!
//! Injections (JavaScript in HTML, Markdown's inline grammar and fenced
//! code, the HTML around PHP) are looked for again only where the
//! enclosing tree changed; an injected layer is parsed again
//! (incrementally) only when the edit or a change of its ranges reaches
//! it, and other layers are shifted. Highlights are computed only for the
//! region that may have changed: the edit and the ranges whose structure
//! changed in any layer, widened to the enclosing syntax nodes and whole
//! lines, merged over the layers like `tree_sitter_highlight` does. An
//! edit is widened to its nodes only in a layer whose patterns test the
//! text of such a node (`#match?`); in others (HTML around 1 MiB of
//! `<script>`, #685) only its lines are highlighted again. Spans outside
//! the region are kept and shifted. Folds are collected from the whole
//! top tree.
//!
//! An incremental result is exact for the trees it has (tested for trees
//! without syntax errors; inside error nodes Tree-sitter's changed ranges
//! can miss a change). The trees themselves can differ from a fresh parse
//! in broken or ambiguous code, so [`Syntax::is_fresh`] tells callers when
//! to analyse again from scratch to get the canonical result. Without
//! syntax errors they differ only where Tree-sitter's own incremental
//! parse does (#594: which node a JavaScript line comment after a
//! declaration without a semicolon belongs to, Markdown emphasis lost
//! after an edit); the tests reproduce each with Tree-sitter alone and
//! fail on any other difference.

use std::ops::{ControlFlow, Range};
use std::sync::atomic::{AtomicUsize, Ordering};

use tree_sitter::{InputEdit, ParseOptions, Parser, Point, Range as TsRange, Tree};

use crate::layers::{self, Ctx, Layer, whole_lines};
use crate::{HighlightError, Highlighter, Lang, Language, Span, folds};

/// Syntax state of one document: its text, language layers, highlight
/// spans and folds. Pass it back to [`Highlighter::analyze`] with the next
/// snapshot to update it incrementally.
#[derive(Clone)]
pub struct Syntax {
    lang: Language,
    text: String,
    /// The syntax trees; `None` for a language coloured by a lexer and
    /// for a large Markdown document analysed in chunks.
    top: Option<Layer>,
    /// A large Markdown document analysed in chunks, keeping no trees
    /// (#575).
    chunked: Option<Box<crate::chunked::Chunked>>,
    spans: Vec<Span>,
    folds: Vec<Range<usize>>,
    rehighlighted: Range<usize>,
    /// Parsed by reusing an earlier tree.
    incremental: bool,
    /// An update highlighted only [`AROUND`] each way of the edit,
    /// though its changes reach further (#693): the rest keeps its earlier
    /// colours until a fresh analysis.
    capped: bool,
}

/// In a text larger than this, an update highlights at most [`AROUND`]
/// bytes each way of the edit (#693).
pub(crate) const CAP_FROM: usize = 256 * 1024;

/// How far each way of an edit an update in a large text highlights,
/// however far its changes reach: a structural key inside one 1 MiB
/// function (the function body is the changed node's parent, an open
/// bracket turns the rest of the file into an error for a key) otherwise
/// highlighted the whole function again at every key, about 50 ms (#693).
/// The window being typed in stays exact; the rest keeps its earlier
/// colours until the analysis is settled (`may_differ_from_fresh`).
pub(crate) const AROUND: usize = 32 * 1024;

/// The bytes around `edit` (of the new text) an update highlights at
/// most, in whole lines: `around` ([`AROUND`]) each way.
pub(crate) fn cap_around(source: &[u8], edit: &InputEdit, around: usize) -> Range<usize> {
    whole_lines(
        source,
        edit.start_byte.saturating_sub(around)
            ..edit.new_end_byte.saturating_add(around).min(source.len()),
    )
}

/// `region` within `cap`, and whether that took anything off.
pub(crate) fn clamp(region: Range<usize>, cap: &Range<usize>) -> (Range<usize>, bool) {
    let clamped = region.start.max(cap.start)..region.end.min(cap.end);
    let cut = clamped != region;
    (clamped, cut)
}

impl std::fmt::Debug for Syntax {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Syntax")
            .field("lang", &self.lang)
            .field("len", &self.text.len())
            .field("spans", &self.spans.len())
            .field("rehighlighted", &self.rehighlighted)
            .finish_non_exhaustive()
    }
}

impl Syntax {
    /// The top layer's tree; `None` without trees.
    pub(crate) fn tree(&self) -> Option<&Tree> {
        self.top.as_ref().and_then(|t| t.tree.as_ref())
    }

    pub fn lang(&self) -> &Language {
        &self.lang
    }

    /// The result of a lexer: no trees, everything (re)highlighted.
    fn lexed(lang: Language, text: String, (spans, folds): (Vec<Span>, Vec<Range<usize>>)) -> Self {
        Self {
            lang,
            rehighlighted: 0..text.len(),
            text,
            top: None,
            chunked: None,
            spans,
            folds,
            incremental: false,
            capped: false,
        }
    }

    /// The analysed text.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Highlight spans, as from [`Highlighter::highlight`].
    pub fn spans(&self) -> &[Span] {
        &self.spans
    }

    /// Fold ranges, as from [`Highlighter::folds`].
    pub fn folds(&self) -> &[Range<usize>] {
        &self.folds
    }

    /// The byte range whose highlights were computed by the last update
    /// (the whole text after a full analysis; empty when the text did not
    /// change).
    pub fn rehighlighted(&self) -> Range<usize> {
        self.rehighlighted.clone()
    }

    /// Whether the trees were parsed from scratch. An incrementally
    /// updated tree is a valid parse of the text but not always the same
    /// one: in ambiguous or broken code, Tree-sitter can reuse old
    /// subtrees where a fresh parse would recover or decide differently.
    /// Callers that need the canonical result analyse the text again
    /// without `prev` (the syntax worker does when typing pauses).
    pub fn is_fresh(&self) -> bool {
        !self.incremental
    }

    /// After a fresh analysis of the same text found the same spans and
    /// folds: this result counts as fresh for [`Self::may_differ_from_fresh`]
    /// from now on (its Markdown inline layers are no longer marked as
    /// updated from older trees), so the next edit does not need settling
    /// for them again. Returns `false` when a layer has a syntax error, or
    /// had one since its last fresh parse in PowerShell, Diff or Tsx: its
    /// tree can still differ where the colours do not yet (#626), so it
    /// stays marked and callers keep the fresh analysis instead.
    #[must_use]
    pub fn confirm_settled(&mut self) -> bool {
        self.capped = false;
        let mut clean = self.top.as_mut().is_none_or(layers::clear_incremental);
        if let Some(c) = &mut self.chunked {
            clean &= c.confirm_settled();
            self.incremental = c.may_differ();
        }
        clean
    }

    /// Whether analysing the text again from scratch could give other
    /// spans or folds: an incremental result in which a layer has a syntax
    /// error (Tree-sitter's changed ranges can miss changes inside error
    /// nodes) or, in PowerShell, Diff or Tsx, had one since it was last
    /// parsed from scratch (what the error recovery built can outlast the
    /// error: node bounds, comment placement, #626), JavaScript (a comment's
    /// placement without any error, #594), or a Markdown inline layer
    /// updated from an older tree (Tree-sitter's emphasis quirk, #594;
    /// small inline layers are parsed from scratch, #576). Every other
    /// incremental result has the colours and folds of a fresh analysis
    /// (`stress_incremental_equals_fresh` checks this for every
    /// Tree-sitter grammar), so there is nothing to settle (#577). A large
    /// Markdown document analysed in chunks is parsed from scratch where
    /// it changed (#575), except in its chunks that keep trees: a large
    /// fenced block's content (#716) and other large blocks (#647), which
    /// may differ as above; and while it has a syntax error its chunks
    /// cannot keep, it may differ until settled (#680).
    pub fn may_differ_from_fresh(&self) -> bool {
        if let Some(c) = &self.chunked {
            return c.may_differ();
        }
        self.incremental
            && (self.capped || self.top.as_ref().is_none_or(layers::may_differ_from_fresh))
    }

    /// Free the syntax trees, keeping the text, spans and folds: the next
    /// analysis given this one parses from scratch. For a caller that is
    /// about to analyse the same text from scratch anyway and need not
    /// hold two sets of trees at once (#577).
    pub fn drop_trees(&mut self) {
        self.top = None;
        if let Some(c) = &mut self.chunked {
            c.drop_trees();
        }
    }

    /// Whether [`Self::drop_trees`] took the trees: the next analysis
    /// given this one parses from scratch. False for languages coloured
    /// by a lexer, which have no trees and are always lexed whole.
    pub fn trees_dropped(&self) -> bool {
        let lexed = match &self.lang {
            Language::Builtin(l) => l.lexer().is_some(),
            Language::User(_) => true,
        };
        self.top.is_none() && self.chunked.is_none() && !lexed
    }

    /// Whether this is a large Markdown document analysed in chunks
    /// (#575): no trees, every chunk an edit reaches parsed from scratch,
    /// so the result is that of a fresh analysis.
    pub fn is_chunked(&self) -> bool {
        self.chunked.is_some()
    }

    /// The chunks holding a large fenced block (#716).
    #[cfg(test)]
    pub(crate) fn fence_chunks(&self) -> usize {
        self.chunked.as_ref().map_or(0, |c| c.fence_count())
    }

    /// The chunks holding another block too large for a chunk (#647).
    #[cfg(test)]
    pub(crate) fn big_chunks(&self) -> usize {
        self.chunked.as_ref().map_or(0, |c| c.big_count())
    }

    /// The analyses of the chunks holding a large block.
    #[cfg(test)]
    pub(crate) fn big_syntaxes(&self) -> Vec<&Syntax> {
        self.chunked
            .as_ref()
            .map_or_else(Vec::new, |c| c.big_syntaxes())
    }

    /// The parts of block quotes that chunks start or end in (#760).
    #[cfg(test)]
    pub(crate) fn quote_cuts(&self) -> usize {
        self.chunked.as_ref().map_or(0, |c| c.quote_cut_count())
    }
}

/// One edit turning `old` into `new`: bytes `start..old_end` of `old`
/// became `start..new_end` of `new`. `None` when the texts are equal.
fn diff(old: &str, new: &str) -> Option<(usize, usize, usize)> {
    let (a, b) = (old.as_bytes(), new.as_bytes());
    let max = a.len().min(b.len());
    // Compare in blocks first (memcmp), then byte by byte.
    const BLOCK: usize = 256;
    let mut p = 0;
    while p + BLOCK <= max && a[p..p + BLOCK] == b[p..p + BLOCK] {
        p += BLOCK;
    }
    while p < max && a[p] == b[p] {
        p += 1;
    }
    if p == a.len() && p == b.len() {
        return None;
    }
    let rest = max - p;
    let mut s = 0;
    while s + BLOCK <= rest
        && a[a.len() - s - BLOCK..a.len() - s] == b[b.len() - s - BLOCK..b.len() - s]
    {
        s += BLOCK;
    }
    while s < rest && a[a.len() - s - 1] == b[b.len() - s - 1] {
        s += 1;
    }
    // Keep the edit on character boundaries; the shared prefix and
    // suffix have the same boundaries in both texts.
    while !new.is_char_boundary(p) {
        p -= 1;
    }
    let (mut old_end, mut new_end) = (a.len() - s, b.len() - s);
    while !new.is_char_boundary(new_end) || !old.is_char_boundary(old_end) {
        old_end += 1;
        new_end += 1;
    }
    Some((p, old_end, new_end))
}

fn count_lines(bytes: &[u8]) -> usize {
    bytes.iter().filter(|&&b| b == b'\n').count()
}

/// The point at byte `at` of `text`, given the point at byte `from`.
fn advance(text: &[u8], from: usize, at: Point, to: usize) -> Point {
    let part = &text[from..to];
    match part.iter().rposition(|&b| b == b'\n') {
        Some(i) => Point::new(at.row + count_lines(part), part.len() - i - 1),
        None => Point::new(at.row, at.column + part.len()),
    }
}

fn input_edit(old: &str, new: &str, (start, old_end, new_end): (usize, usize, usize)) -> InputEdit {
    let start_position = advance(new.as_bytes(), 0, Point::new(0, 0), start);
    InputEdit {
        start_byte: start,
        old_end_byte: old_end,
        new_end_byte: new_end,
        start_position,
        old_end_position: advance(old.as_bytes(), start, start_position, old_end),
        new_end_position: advance(new.as_bytes(), start, start_position, new_end),
    }
}

/// Parse `ranges` of `source` (all of it when empty), reusing `old`
/// (already edited) when given. Cancellable. `None` when Tree-sitter
/// refuses the ranges.
pub(crate) fn parse(
    parser: &mut Parser,
    language: &tree_sitter::Language,
    source: &[u8],
    ranges: &[TsRange],
    old: Option<&Tree>,
    cancel: Option<&AtomicUsize>,
) -> Result<Option<Tree>, HighlightError> {
    parser
        .set_language(language)
        .map_err(|e| HighlightError::Failed(e.to_string()))?;
    // An injected layer parsed from scratch is parsed as if it began the
    // text, then moved to its place. Tree-sitter counts the text before a
    // tree's first token (its padding) in what recovering from a syntax
    // error costs, lines too, so the same code with an error parsed into
    // different trees at different places (C `lazy` after 21 lines: a type
    // name, after 5: an identifier). Where a layer starts must not change
    // its colours: not after an edit before it, not in a chunk of a large
    // Markdown document (#682).
    let start = match (ranges.first(), old) {
        (Some(first), None) => (first.start_byte, first.start_point),
        _ => (0, Point::new(0, 0)),
    };
    let back = |p: Point| {
        if p.row == start.1.row {
            Some(Point::new(0, p.column.checked_sub(start.1.column)?))
        } else {
            Some(Point::new(p.row.checked_sub(start.1.row)?, p.column))
        }
    };
    // `None` when there is nothing to move, or for ranges that do not all
    // start at or after the first (never seen; the layer is then parsed
    // where it is).
    let moved: Option<Vec<TsRange>> = if start == (0, Point::new(0, 0)) {
        None
    } else {
        ranges
            .iter()
            .map(|r| {
                Some(TsRange {
                    start_byte: r.start_byte.checked_sub(start.0)?,
                    end_byte: r.end_byte.checked_sub(start.0)?,
                    start_point: back(r.start_point)?,
                    end_point: back(r.end_point)?,
                })
            })
            .collect()
    };
    let at = if moved.is_some() {
        start
    } else {
        (0, Point::new(0, 0))
    };
    let ranges = moved.as_deref().unwrap_or(ranges);
    if parser.set_included_ranges(ranges).is_err() {
        return Ok(None);
    }
    let mut cancelled = false;
    let mut progress = |_: &tree_sitter::ParseState| {
        if cancel.is_some_and(|c| c.load(Ordering::Acquire) != 0) {
            cancelled = true;
            ControlFlow::Break(())
        } else {
            ControlFlow::Continue(())
        }
    };
    let len = source.len();
    let tree = parser.parse_with_options(
        &mut |i, _| match i.checked_add(at.0) {
            Some(i) if i < len => &source[i..],
            _ => &[],
        },
        old,
        Some(ParseOptions::new().progress_callback(&mut progress)),
    );
    // The parser keeps partial state after an interruption.
    parser.reset();
    match tree {
        Some(mut tree) if at.0 > 0 || at.1 != Point::new(0, 0) => {
            // To its place: only the padding before the first token grows.
            tree.edit(&InputEdit {
                start_byte: 0,
                old_end_byte: 0,
                new_end_byte: at.0,
                start_position: Point::new(0, 0),
                old_end_position: Point::new(0, 0),
                new_end_position: at.1,
            });
            Ok(Some(tree))
        }
        Some(tree) => Ok(Some(tree)),
        None if cancelled => Err(HighlightError::Cancelled),
        None => Err(HighlightError::Failed("parsing failed".into())),
    }
}

/// `spans` (of the text before the edit) changed in place to those of
/// the text after it: outside `region` (of the text after it) kept and
/// shifted past the edit, with `fresh` spans for `region` in between.
/// Adjacent spans of one style are joined, as a full highlight produces
/// them. `spans` must be such a highlight's: sorted, apart, none empty and
/// no two adjacent of one style (then only the spans next to `region` can
/// change or join). In place, the only copy is the move of the spans after
/// the region: a new list of a 2 MiB document's spans (7 MiB) each
/// keystroke left freed blocks that macOS kept (#821).
pub(crate) fn splice_in_place(
    spans: &mut Vec<Span>,
    fresh: Vec<Span>,
    region: &Range<usize>,
    edit: &InputEdit,
) {
    let delta = edit.new_end_byte as isize - edit.old_end_byte as isize;
    // The region in old coordinates; it contains the whole edit.
    let old_end = (region.end as isize - delta) as usize;
    let before = spans.partition_point(|s| s.range.start < region.start);
    let after = spans.partition_point(|s| s.range.end <= old_end);
    // The spans replaced: the last one starting before the region (it may
    // reach into it), those in it, and the first one reaching past it
    // (the same span as the first when it covers the whole region).
    let from = before.saturating_sub(1);
    let to = (after + 1).min(spans.len()).max(before);
    let mut mid: Vec<Span> = Vec::with_capacity(fresh.len() + 2);
    let push = |out: &mut Vec<Span>, s: Span| {
        if s.range.is_empty() {
            return;
        }
        match out.last_mut() {
            Some(last) if last.style == s.style && last.range.end == s.range.start => {
                last.range.end = s.range.end;
            }
            _ => out.push(s),
        }
    };
    if let Some(s) = spans[from..before].first() {
        push(
            &mut mid,
            Span {
                range: s.range.start..s.range.end.min(region.start),
                style: s.style,
            },
        );
    }
    for s in fresh {
        push(&mut mid, s);
    }
    if let Some(s) = spans.get(after..to).and_then(<[Span]>::first) {
        let start = s.range.start.max(old_end);
        push(
            &mut mid,
            Span {
                range: (start as isize + delta) as usize..(s.range.end as isize + delta) as usize,
                style: s.style,
            },
        );
    }
    let tail = from + mid.len();
    // Room for the spans added, reserved exactly with a little headroom:
    // `splice` would double the capacity of a large list and keep the
    // slack (#824 review: 7 MiB more at 2 MiB of Markdown).
    let grow = mid.len().saturating_sub(to - from);
    if grow > spans.capacity() - spans.len() {
        spans.reserve_exact(grow.max(spans.len() / 64));
    }
    spans.splice(from..to, mid);
    if delta != 0 {
        for s in &mut spans[tail..] {
            s.range =
                (s.range.start as isize + delta) as usize..(s.range.end as isize + delta) as usize;
        }
    }
}

/// `old` spans (of the text before the edit) outside `region` (of the
/// text after it), shifted past the edit, with `fresh` spans for
/// `region` in between, as a new list: what [`splice_in_place`] does,
/// for checking it.
#[cfg(test)]
pub(crate) fn splice(
    old: &[Span],
    fresh: Vec<Span>,
    region: &Range<usize>,
    edit: &InputEdit,
) -> Vec<Span> {
    let delta = edit.new_end_byte as isize - edit.old_end_byte as isize;
    // The region in old coordinates; it contains the whole edit.
    let old_end = (region.end as isize - delta) as usize;
    let mut out: Vec<Span> = Vec::with_capacity(old.len() + fresh.len());
    let push = |out: &mut Vec<Span>, s: Span| {
        if s.range.is_empty() {
            return;
        }
        match out.last_mut() {
            Some(last) if last.style == s.style && last.range.end == s.range.start => {
                last.range.end = s.range.end;
            }
            _ => out.push(s),
        }
    };
    let before = old.partition_point(|s| s.range.start < region.start);
    for s in &old[..before] {
        push(
            &mut out,
            Span {
                range: s.range.start..s.range.end.min(region.start),
                style: s.style,
            },
        );
    }
    for s in fresh {
        push(&mut out, s);
    }
    let after = old.partition_point(|s| s.range.end <= old_end);
    for s in &old[after..] {
        let start = s.range.start.max(old_end);
        push(
            &mut out,
            Span {
                range: (start as isize + delta) as usize..(s.range.end as isize + delta) as usize,
                style: s.style,
            },
        );
    }
    out
}

/// [`Highlighter::analyze_paragraph`]'s result: the analysis, and the spans
/// of the region highlighted again ([`Syntax::rehighlighted`]).
pub(crate) type ParagraphUpdate = (Syntax, Vec<Span>);

impl Highlighter {
    /// `prev`, of a Markdown document with trees, updated for an edit in a
    /// line of a paragraph that cannot change the document's blocks
    /// ([`layers::paragraph_of`], #760): the block grammar, whose parse
    /// again takes in all of a huge paragraph, is not run, and the folds
    /// stay as they are (the edit adds and takes no line). With `around`,
    /// only that far each way of the edit is highlighted, and in a huge
    /// paragraph twice that parsed. `None` when the edit may change blocks.
    pub(crate) fn analyze_paragraph(
        &mut self,
        prev: &Syntax,
        text: &str,
        edit: &InputEdit,
        around: Option<usize>,
        cancel: Option<&AtomicUsize>,
    ) -> Result<Option<ParagraphUpdate>, HighlightError> {
        // A large paste is left to the usual update, as in
        // `Ctx::reparse_window`.
        let size = edit.old_end_byte.max(edit.new_end_byte) - edit.start_byte;
        if around.is_some_and(|a| size > a) {
            return Ok(None);
        }
        let typed = text.get(edit.start_byte..edit.new_end_byte);
        let found = prev.top.as_ref().zip(typed).and_then(|(top, typed)| {
            Some((top, layers::paragraph_of(top, &prev.text, typed, edit)?))
        });
        let Some((top, k)) = found else {
            return Ok(None);
        };
        #[cfg(test)]
        {
            self.paragraph_updates += 1;
        }
        let mut top = top.clone();
        let source = text.as_bytes();
        let Some((region, cut)) =
            layers::update_paragraph(self, source, cancel, &mut top, k, edit, around)?
        else {
            return Ok(None);
        };
        let (fresh, _) = layers::highlight(
            &mut top,
            &mut self.parser,
            &mut self.cursor,
            source,
            region.clone(),
            None,
            cancel,
        )?;
        let mut spans = prev.spans.clone();
        splice_in_place(&mut spans, fresh.clone(), &region, edit);
        let syn = Syntax {
            lang: prev.lang.clone(),
            text: text.to_owned(),
            top: Some(top),
            chunked: None,
            spans,
            folds: prev.folds.clone(),
            rehighlighted: region,
            incremental: true,
            // What `prev` had to settle in the tree or elsewhere is still
            // there, though the inline text is parsed from scratch here.
            capped: cut || prev.may_differ_from_fresh(),
        };
        Ok(Some((syn, fresh)))
    }

    /// Parse `source` with everything injected into it and highlight it
    /// from scratch.
    pub(crate) fn analyze_fresh(
        &mut self,
        lang: Lang,
        source: &[u8],
        cancel: Option<&AtomicUsize>,
    ) -> Result<(Layer, Vec<Span>), HighlightError> {
        let mut ctx = Ctx {
            hl: self,
            source,
            cancel,
            host_name: lang.name(),
            spots: Vec::new(),
            changed: std::collections::HashSet::new(),
            window: None,
            partial: false,
        };
        let mut top = ctx.build_top(lang)?;
        let (mut spans, _) = layers::highlight(
            &mut top,
            &mut self.parser,
            &mut self.cursor,
            source,
            0..source.len(),
            None,
            cancel,
        )?;
        // Kept until the next edit: without the spare room of growing
        // (5 MiB of spans and 11 MiB of layer lists at 2 MiB of Markdown,
        // #570). Edits splice into an exact-size list.
        layers::shrink(&mut top);
        spans.shrink_to_fit();
        Ok((top, spans))
    }

    /// `syn` settled by analysing again from scratch only the parts whose
    /// colours or folds could differ from an analysis of the whole text
    /// from scratch ([`Syntax::may_differ_from_fresh`]): for a large
    /// Markdown document in chunks, the large blocks updated from their
    /// trees (#577); the result equals such an analysis and is
    /// [`Syntax::rehighlighted`] where it was analysed again. With
    /// `free_first`, the trees of those parts in `syn` are freed first (two
    /// sets are not held at once; `syn` still counts as differing, and an
    /// edit in such a part analyses it again from scratch); else `syn` is
    /// left as it was. `None` when only an analysis of the whole text
    /// settles it (a document not in chunks, or with a syntax error its
    /// chunks cannot keep, #680): then the caller analyses it from
    /// scratch. Cancellable like [`Self::analyze`].
    pub fn settle_parts(
        &mut self,
        syn: &mut Syntax,
        free_first: bool,
        cancel: Option<&AtomicUsize>,
    ) -> Result<Option<Syntax>, HighlightError> {
        let Some(chunked) = syn.chunked.as_deref_mut() else {
            return Ok(None);
        };
        let Some(((chunked, spans, folds), region)) =
            self.chunked_settle(chunked, &syn.spans, &syn.text, free_first, cancel)?
        else {
            return Ok(None);
        };
        Ok(Some(Syntax {
            lang: syn.lang.clone(),
            text: syn.text.clone(),
            top: None,
            incremental: chunked.may_differ(),
            chunked: Some(Box::new(chunked)),
            spans,
            folds,
            rehighlighted: region,
            capped: false,
        }))
    }

    /// Highlight and fold `text`. With `prev`, the analysis of an earlier
    /// version of the same document, the trees are updated incrementally
    /// and only the region that may have changed is highlighted again.
    /// Without `prev` the result equals [`Self::highlight`] and
    /// [`Self::folds`]; with it, see the module documentation and
    /// [`Syntax::is_fresh`]. Cancellable like [`Self::highlight`]; `prev`
    /// is left untouched either way.
    pub fn analyze(
        &mut self,
        lang: impl Into<Language>,
        text: String,
        prev: Option<&Syntax>,
        cancel: Option<&AtomicUsize>,
    ) -> Result<Syntax, HighlightError> {
        self.analyze_language(lang.into(), text, prev, None, cancel)
    }

    /// [`Self::analyze`] from `prev`, reusing its spans: when the result
    /// updates them, they are changed in place and moved into it, and
    /// `prev` is left without spans. So on `Ok`, `prev` must be dropped or
    /// replaced by the result, never analysed from or shown again. When
    /// cancelled or failed, `prev` is left as it was.
    /// No second list of a large document's spans is made at each
    /// keystroke (#821).
    pub fn analyze_from(
        &mut self,
        lang: impl Into<Language>,
        text: String,
        prev: Option<&mut Syntax>,
        cancel: Option<&AtomicUsize>,
    ) -> Result<Syntax, HighlightError> {
        let Some(prev) = prev else {
            return self.analyze_language(lang.into(), text, None, None, cancel);
        };
        let mut spans = std::mem::take(&mut prev.spans);
        let out = self.analyze_language(lang.into(), text, Some(prev), Some(&mut spans), cancel);
        // Not moved into the result: given back.
        if !spans.is_empty() {
            prev.spans = spans;
        }
        out
    }

    /// [`Self::analyze`], not generic (one copy in the binary). With
    /// `own`, `prev`'s spans taken out of it ([`Self::analyze_from`]): an
    /// update moves them into the result, else they are left there.
    fn analyze_language(
        &mut self,
        lang: Language,
        text: String,
        prev: Option<&Syntax>,
        mut own: Option<&mut Vec<Span>>,
        cancel: Option<&AtomicUsize>,
    ) -> Result<Syntax, HighlightError> {
        let prev = prev.filter(|p| p.lang == lang);
        // `prev`'s spans to change in place: `own`, else a copy.
        let spans_of = |own: &mut Option<&mut Vec<Span>>, p: &Syntax| -> Vec<Span> {
            match own.as_deref_mut() {
                Some(own) => std::mem::take(own),
                None => p.spans.clone(),
            }
        };
        let change = match prev {
            Some(p) => match diff(&p.text, &text) {
                Some(d) => Some((p, input_edit(&p.text, &text, d))),
                None => {
                    return Ok(Syntax {
                        lang,
                        text,
                        top: p.top.clone(),
                        chunked: p.chunked.clone(),
                        spans: spans_of(&mut own, p),
                        folds: p.folds.clone(),
                        rehighlighted: 0..0,
                        incremental: p.incremental,
                        capped: p.capped,
                    });
                }
            },
            None => None,
        };
        let source = text.as_bytes();
        // Lexed languages have no tree to update: lex the whole text.
        let builtin = match &lang {
            Language::Builtin(l) => *l,
            Language::User(u) => {
                let lexed = u.with_spec(|spec| crate::lexer::lex(spec, source, cancel))?;
                return Ok(Syntax::lexed(lang, text, lexed));
            }
        };
        if let Some(spec) = builtin.lexer() {
            let lexed = crate::lexer::lex(spec, source, cancel)?;
            return Ok(Syntax::lexed(lang, text, lexed));
        }
        // Large Markdown documents: in chunks, keeping no trees (#575)
        // but for blocks too large for a chunk (#716, #647).
        if builtin == Lang::Markdown && text.len() >= self.md_chunks.0 {
            let chunked = match &change {
                Some((p, edit)) => match &p.chunked {
                    Some(prev) => {
                        let mut copy;
                        let spans = match own.as_deref_mut() {
                            Some(own) => own,
                            None => {
                                copy = p.spans.clone();
                                &mut copy
                            }
                        };
                        self.chunked_update(prev, spans, &p.text, &text, edit, cancel)?
                            .map(|(a, region)| (a, region, true))
                    }
                    None => None,
                },
                None => self
                    .chunked_fresh(&text, cancel)?
                    .map(|a| (a, 0..text.len(), false)),
            };
            if let Some(((chunked, mut spans, folds), region, updated)) = chunked {
                if !updated {
                    spans.shrink_to_fit();
                }
                return Ok(Syntax {
                    lang,
                    text,
                    top: None,
                    incremental: chunked.may_differ(),
                    chunked: Some(Box::new(chunked)),
                    spans,
                    folds,
                    rehighlighted: region,
                    capped: false,
                });
            }
        }
        let Some((p, edit, mut top)) = change.and_then(|(p, edit)| Some((p, edit, p.top.clone()?)))
        else {
            let (top, spans) = self.analyze_fresh(builtin, source, cancel)?;
            let mut folds = top
                .tree
                .as_ref()
                .map_or_else(Vec::new, |t| folds::collect(builtin, t.root_node(), source));
            folds.shrink_to_fit();
            return Ok(Syntax {
                lang,
                rehighlighted: 0..text.len(),
                text,
                top: Some(top),
                chunked: None,
                spans,
                folds,
                incremental: false,
                capped: false,
            });
        };
        let window = (source.len() > self.cap.0).then_some(self.cap.1);
        let mut ctx = Ctx {
            hl: self,
            source,
            cancel,
            host_name: builtin.name(),
            spots: Vec::new(),
            changed: std::collections::HashSet::new(),
            window,
            partial: false,
        };
        ctx.update_top(&mut top, &edit)?;
        let partial = ctx.partial;
        let spots = std::mem::take(&mut ctx.spots);
        let changed = std::mem::take(&mut ctx.changed);
        let folds = top
            .tree
            .as_ref()
            .map_or_else(Vec::new, |t| folds::collect(builtin, t.root_node(), source));
        let mut region = edit.start_byte..edit.new_end_byte;
        for s in spots {
            region.start = region.start.min(s.start);
            region.end = region.end.max(s.end);
        }
        let mut region = whole_lines(source, region);
        let full = 0..source.len();
        // A large text: no further than `AROUND` from the edit (#693).
        let (cap_from, around) = self.cap;
        let cap = (source.len() > cap_from).then(|| cap_around(source, &edit, around));
        // Until a fresh analysis or `confirm_settled`: colours left behind
        // by a capped update stay stale after later, smaller ones.
        let mut capped = p.capped || partial;
        if let Some(cap) = &cap {
            let (r, cut) = clamp(region, cap);
            region = r;
            capped |= cut;
        }
        // Only the region is highlighted again, however large: outside it,
        // small injected layers have no trees (`layers::DROP_TREE_MAX`), and
        // highlighting the whole document would parse them all again (a
        // paste of half of 2 MiB of Markdown took 26 % longer, #576).
        let (spans, rehighlighted) = loop {
            if region.start == 0 && region.end >= source.len() {
                let (spans, _) = layers::highlight(
                    &mut top,
                    &mut self.parser,
                    &mut self.cursor,
                    source,
                    full.clone(),
                    None,
                    cancel,
                )?;
                // Everything highlighted again: nothing stale is left.
                capped = false;
                break (spans, full);
            }
            let (fresh, extent) = layers::highlight(
                &mut top,
                &mut self.parser,
                &mut self.cursor,
                source,
                region.clone(),
                Some(&changed),
                cancel,
            )?;
            // A highlighted node reaching outside the region may have
            // changed outside it too, unless its layer is unchanged but
            // for the text the edit replaced (#685): widen and repeat.
            if extent.start < region.start || extent.end > region.end {
                let wider = whole_lines(
                    source,
                    region.start.min(extent.start)..region.end.max(extent.end),
                );
                let wider = match &cap {
                    Some(cap) => {
                        let (r, cut) = clamp(wider, cap);
                        capped |= cut;
                        r
                    }
                    None => wider,
                };
                if wider != region {
                    region = wider;
                    continue;
                }
            }
            let mut spans = spans_of(&mut own, p);
            splice_in_place(&mut spans, fresh, &region, &edit);
            break (spans, region);
        };
        Ok(Syntax {
            lang,
            text,
            top: Some(top),
            chunked: None,
            spans,
            folds,
            rehighlighted,
            incremental: true,
            capped,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layers::Grammar;
    use tree_sitter::QueryCursor;

    /// Deterministic pseudo-random numbers (xorshift).
    struct Rng(u64);
    impl Rng {
        fn next(&mut self) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0
        }
        fn below(&mut self, n: usize) -> usize {
            (self.next() % n.max(1) as u64) as usize
        }
    }

    /// [`sample`], with every other seed a Markdown text without inline
    /// HTML, so that its paragraphs keep no trees (#576) and its results
    /// count as equal to fresh ones (#577).
    fn sample_seeded(lang: Lang, seed: u64) -> String {
        if lang == Lang::Markdown && seed % 2 == 1 {
            let unit = "# Title {i}\n\nSome *text*, **strong**, `code` and a [link](x{i}).\n\n```rust\nfn f() {}\n```\n\n- item *{i}*\n- two\n\n> quote {i}\n\n";
            return (0..30)
                .map(|i| unit.replace("{i}", &i.to_string()))
                .collect();
        }
        sample(lang)
    }

    fn sample(lang: Lang) -> String {
        let unit = match lang {
            Lang::Rust => {
                "/// Doc {i}.\n#[derive(Debug)]\npub struct S{i} { a: u32, b: String }\n\nimpl S{i} {\n    fn f(&self, x: &str) -> Option<u32> {\n        // note\n        let v = vec![1, 2, 3];\n        if x == \"q{i}\" { return Some(self.a + 0x1f); }\n        println!(\"{}\", v.len()); /* block */ None\n    }\n}\n\n"
            }
            Lang::Json => {
                "  \"k{i}\": {\"a\": [1, 2.5, true, null], \"s\": \"text \\n {i}\", \"o\": {\"x\": false}},\n"
            }
            Lang::Python => {
                "class C{i}(Base):\n    \"\"\"Doc.\"\"\"\n    def f(self, x=1):\n        # c\n        if x > 2:\n            return f\"v{x}\"\n        return [i for i in range(3)]\n\n"
            }
            Lang::C => {
                "#include <stdio.h>\n/* c */\nstatic int f{i}(int x) {\n    if (x > 1) { return x * 2; }\n    printf(\"%d\\n\", x); // n\n    return 0;\n}\n\n"
            }
            Lang::Yaml => {
                "key{i}:\n  name: \"v\" # c\n  list:\n    - 1\n    - true\n  other: text\n"
            }
            Lang::Toml => {
                "[table{i}]\nkey = \"v\" # c\nnum = 1_000\narr = [1, 2]\ndate = 1979-05-27\n\n"
            }
            Lang::Css => {
                "/* c */\n.a{i} > b:hover { color: #fff; margin: 0 1px !important; }\n@media (max-width: 10px) { .x { top: 0; } }\n"
            }
            Lang::Go => {
                "// c\nfunc F{i}(x int) (string, error) {\n\tif x > 1 {\n\t\treturn \"s\", nil\n\t}\n\treturn fmt.Sprintf(\"%d\", x), nil\n}\n\n"
            }
            Lang::Bash => {
                "# c\nf{i}() {\n  local x=\"$1\"\n  if [ -n \"$x\" ]; then echo \"hi $x\"; fi\n}\n\n"
            }
            Lang::Lua => {
                "-- c\nlocal function f{i}(x)\n  if x then\n    return { a = 1, 'b' }\n  end\nend\n\n"
            }
            Lang::JavaScript => {
                "// c {i}\nconst a{i} = html`<p class=\"x\">${v}</p>`;\nconst r{i} = /a+b/g;\nfunction f{i}(x) { return html`<b>${x}</b>` + x; }\n\n"
            }
            Lang::TypeScript => {
                "// c\nexport class A{i} implements B {\n  private x: number = 1;\n  f(y: string): string { return `t${y}`; }\n}\n\n"
            }
            Lang::Html => {
                "<div class=\"a{i}\">\n  <p>t &amp; u</p>\n  <script>\n    const n = {i};\n    let s = `a${n}`;\n  </script>\n  <style>a { color: red; }</style>\n</div>\n"
            }
            Lang::Php => {
                "<p class=\"c{i}\">{i}</p>\n<?php\nfunction f{i}($a) {\n  return 'x' . $a; // c\n}\n$h = <<<HTML\n<b>{i}</b>\nHTML;\n?>\n<script>let a = {i};</script>\n<a href=\"<?php echo $u; ?>\">l</a>\n"
            }
            Lang::Markdown => {
                "# Title {i}\n\nSome *text* and `code` with <br> html.\n\n```rust\nfn f() {}\n```\n\n- item\n\n<div>\n<i>x</i>\n</div>\n\n```html\n<script>let x = 1;</script>\n```\n\n"
            }
            Lang::Cpp => {
                "#include <vector>\n// c\ntemplate <typename T>\nclass A{i} : public B {\npublic:\n    int f(const std::string& s) const { return s.size() + {i}; }\n};\n\n"
            }
            Lang::CSharp => {
                "// c\nnamespace N{i} {\n    public class A : B {\n        private int x = {i};\n        public string F(string s) => $\"v{s}\";\n    }\n}\n\n"
            }
            Lang::Java => {
                "// c\npublic class A{i} extends B {\n    private int x = {i};\n    @Override\n    public String f(String s) { return \"v\" + s; }\n}\n\n"
            }
            Lang::Ruby => {
                "# c\nclass A{i} < B\n  def f(x = 1)\n    return \"v#{x}\" if x > 2\n    [1, 2].map { |i| i * 2 }\n  end\nend\n\n"
            }
            Lang::Xml => {
                "<item id=\"{i}\">\n  <!-- c -->\n  <name>t &amp; u</name>\n  <![CDATA[x < y]]>\n</item>\n"
            }
            Lang::PowerShell => {
                "# c\nfunction Get-A{i} {\n    param([string]$x = 'v')\n    if ($x -eq \"q{i}\") { Write-Output \"hi $x\" }\n    return @(1, 2)\n}\n\n"
            }
            Lang::Makefile => {
                "# c\ntarget{i}: dep.c\n\t$(CC) -o $@ $< # build\n\nVAR{i} := value $(OTHER)\n\n"
            }
            Lang::Ini => "; c\n[section{i}]\nkey = value\nother=1\n\n",
            Lang::Diff => "@@ -1,3 +1,3 @@ fn x{i}\n context\n-old {i}\n+new {i}\n",
            Lang::Batch => {
                "REM c\nset X{i}=1\nif \"%X{i}%\"==\"1\" (\n  echo hi {i}\n)\n:label{i}\n\n"
            }
            Lang::R => {
                "# c\nf{i} <- function(x = 1) {\n  if (x > 2) return(paste0(\"v\", x))\n  c(1, 2, 3)\n}\n\n"
            }
            Lang::Zig => {
                "// c\nfn f{i}(x: u32) u32 {\n    if (x > 1) return x * 2;\n    return {i};\n}\n\n"
            }
            Lang::CMake => {
                "# c\nset(VAR{i} \"value\")\nif(VAR{i})\n  message(STATUS \"hi ${VAR{i}}\")\nendif()\n\n"
            }
            Lang::Tsx => {
                "// c\nexport function A{i}(p: Props) {\n  return <div className=\"x\">{p.name}</div>;\n}\n\n"
            }
            _ => "x{i}\n",
        };
        let mut s = String::new();
        if lang == Lang::Markdown {
            s.push_str("---\ntitle: x\n---\n\n");
        }
        if lang == Lang::Json {
            s.push_str("{\n");
        }
        if lang == Lang::Xml {
            s.push_str("<?xml version=\"1.0\"?>\n<root>\n");
        }
        if lang == Lang::Diff {
            s.push_str("--- a/f\n+++ b/f\n");
        }
        for i in 0..30 {
            s.push_str(&unit.replace("{i}", &i.to_string()));
        }
        if lang == Lang::Json {
            s.push_str("  \"end\": 0\n}\n");
        }
        if lang == Lang::Xml {
            s.push_str("</root>\n");
        }
        s
    }

    const TOKENS: [&str; 30] = [
        "x", " ", "\n", "{", "}", "(", ")", "[", "]", "\"", "'", "`", "/*", "*/", "//", "#", "<",
        ">", "</p>", ":", ",", ";", "fn ", "if ", "= ", "-", "ä", "🙂", "\n    ", "end",
    ];

    fn char_boundary(text: &str, at: usize) -> usize {
        let mut at = at.min(text.len());
        while !text.is_char_boundary(at) {
            at -= 1;
        }
        at
    }

    /// Byte offsets where lines start.
    fn line_starts(text: &str) -> Vec<usize> {
        std::iter::once(0)
            .chain(text.match_indices('\n').map(|(i, _)| i + 1))
            .filter(|&i| i < text.len())
            .collect()
    }

    /// Text that opens or closes injections.
    const INJECTING: [&str; 16] = [
        "```",
        "```rust\n",
        "\n```\n",
        "```py\n",
        "<script>",
        "</script>",
        "<style>",
        "<?php ",
        " ?>",
        "html`<b>${x}</b>`",
        "css`",
        "<b>",
        "*",
        "\n---\n",
        "<<<HTML\n",
        "<!--",
    ];

    fn mutate(rng: &mut Rng, lang: Lang, text: &mut String) {
        let at = char_boundary(text, rng.below(text.len() + 1));
        let lines = line_starts(text);
        let line = |i: usize| {
            let start = lines.get(i).copied().unwrap_or(text.len());
            let end = lines.get(i + 1).copied().unwrap_or(text.len());
            start..end
        };
        match rng.below(40) {
            0 => {
                // Paste a copy of some text elsewhere.
                let from = char_boundary(text, rng.below(text.len() + 1));
                let to = char_boundary(text, from + rng.below(300));
                let chunk = text[from..to].to_owned();
                text.insert_str(at, &chunk);
            }
            1 => {
                // Delete a larger block.
                let to = char_boundary(text, at + rng.below(400));
                text.replace_range(at..to, "");
            }
            2..=7 => {
                let to = char_boundary(text, at + 1 + rng.below(4));
                text.replace_range(at..to, "");
            }
            8..=9 => {
                let to = char_boundary(text, at + 1 + rng.below(6));
                text.replace_range(at..to, TOKENS[rng.below(TOKENS.len())]);
            }
            10..=11 => {
                // Duplicate a line somewhere else.
                let copy = text[line(rng.below(lines.len()))].to_owned();
                let to = line(rng.below(lines.len())).start;
                text.insert_str(to, &copy);
            }
            12..=13 => {
                let r = line(rng.below(lines.len()));
                text.replace_range(r, "");
            }
            14..=15 => {
                // Comment a line out, or back in.
                let r = line(rng.below(lines.len()));
                let prefix = lang.line_comment().unwrap_or("#");
                let body = text[r.clone()].to_owned();
                let indent = body.len() - body.trim_start().len();
                if body.trim_start().starts_with(prefix) {
                    text.replace_range(r.start + indent..r.start + indent + prefix.len(), "");
                } else {
                    text.insert_str(r.start + indent, prefix);
                }
            }
            16..=25 => {
                // Type inside a word, as most typing does.
                let word = text[at..]
                    .find(|c: char| c.is_alphanumeric())
                    .map_or(at, |i| at + i);
                text.insert(word, if rng.below(2) == 0 { 'z' } else { '7' });
            }
            36..=37 => text.insert_str(at, INJECTING[rng.below(INJECTING.len())]),
            38 => {
                // Open or close an injection at the start of a line.
                let r = line(rng.below(lines.len()));
                text.insert_str(r.start, INJECTING[rng.below(INJECTING.len())]);
            }
            _ => text.insert_str(at, TOKENS[rng.below(TOKENS.len())]),
        }
    }

    /// The node extent quirk explaining why layers with the same named
    /// nodes (`ranged_dump`: every node's kind and byte range) differ, or
    /// `None`: in PowerShell and Diff, Tree-sitter's incremental parse can
    /// give a node other bounds than a fresh parse, a space more or less
    /// (#626); every node's kind and order stay the same.
    fn extent_quirk(
        inc: &[layers::RangedLayer],
        fresh: &[layers::RangedLayer],
        src: &[u8],
    ) -> Option<Quirk> {
        // The bytes between two bounds of the same node are whitespace.
        let blank = |x: usize, y: usize| {
            let (lo, hi) = (x.min(y), x.max(y));
            src.get(lo..hi)
                .is_some_and(|b| b.iter().all(u8::is_ascii_whitespace))
        };
        if inc.len() != fresh.len() {
            return None;
        }
        let mut quirk = None;
        for (a, b) in inc.iter().zip(fresh) {
            if a == b {
                continue;
            }
            let kinds =
                |l: &[(String, usize, usize)]| l.iter().map(|n| n.0.clone()).collect::<Vec<_>>();
            if a.0 != b.0
                || !matches!(a.0, Grammar::Lang(Lang::PowerShell | Lang::Diff))
                || a.1.len() != b.1.len()
                || kinds(&a.1) != kinds(&b.1)
                || !a
                    .1
                    .iter()
                    .zip(&b.1)
                    .all(|(m, n)| blank(m.1, n.1) && blank(m.2, n.2))
            {
                return None;
            }
            quirk = Some(Quirk::NodeExtent);
        }
        quirk
    }

    /// Every grammar parsed with Tree-sitter (#577 review).
    const LANGS: [Lang; 29] = [
        Lang::Rust,
        Lang::Json,
        Lang::Python,
        Lang::C,
        Lang::Yaml,
        Lang::Toml,
        Lang::Css,
        Lang::Go,
        Lang::Bash,
        Lang::Lua,
        Lang::TypeScript,
        Lang::Cpp,
        Lang::CSharp,
        Lang::Java,
        Lang::Ruby,
        Lang::Xml,
        Lang::PowerShell,
        Lang::Makefile,
        Lang::Ini,
        Lang::Diff,
        Lang::Batch,
        Lang::R,
        Lang::Zig,
        Lang::CMake,
        Lang::Tsx,
        // With injections.
        Lang::Html,
        Lang::JavaScript,
        Lang::Php,
        Lang::Markdown,
    ];

    #[test]
    fn the_stress_test_covers_every_tree_sitter_grammar() {
        for lang in Lang::ALL.into_iter().filter(|l| l.lexer().is_none()) {
            assert!(LANGS.contains(&lang), "{lang:?}");
        }
    }

    /// Full highlights of the layers `syn` has.
    fn full_highlight(syn: &Syntax) -> Vec<Span> {
        let mut top = syn.top.clone().unwrap();
        let source = syn.text.as_bytes();
        layers::highlight(
            &mut top,
            &mut tree_sitter::Parser::new(),
            &mut QueryCursor::new(),
            source,
            0..source.len(),
            None,
            None,
        )
        .unwrap()
        .0
    }

    /// A tree-sitter quirk an incremental parse is known to show (#594):
    /// valid trees that differ from a fresh parse in a way our edit
    /// bookkeeping cannot cause. Each is reproduced with Tree-sitter alone
    /// in `known_quirks_come_from_tree_sitter_itself`.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum Quirk {
        /// JavaScript: a `//` comment right after a declaration without a
        /// semicolon, anywhere in the file, belongs to the declaration in
        /// a fresh parse and to the enclosing block after an edit before
        /// it (automatic semicolon insertion in the external scanner).
        /// The same comments, under another parent. Colours or folds can
        /// differ too (the end of a fold; 38 of 1696 release stress
        /// results, #577 review), so JavaScript results are always
        /// settled. Tsx does the same, but only after a syntax error
        /// (#626), so its results are settled only then.
        JsCommentPlacement,
        /// JavaScript: after a chain of edits, a `<!--` line is kept as an
        /// `html_comment` where a fresh parse finds an `ERROR` (the external
        /// scanner's state at the reused token); the rest of the tree is
        /// the same. Found by #577's wider stress run; Tree-sitter alone
        /// does the same (`testdata/js_html_comment_chain.txt`).
        JsHtmlComment,
        /// PowerShell and Diff: a node's bounds differ by whitespace from a
        /// fresh parse (an operator taking the space before it, a hunk
        /// header leaving out the space after it), the same node kinds in
        /// the same order (#626). Only after a syntax error is fixed;
        /// Tree-sitter alone does the same
        /// (`issue_626_quirks_come_from_tree_sitter_itself`). The colour
        /// of that whitespace differs.
        NodeExtent,
        /// Markdown inline: emphasis a fresh parse finds is lost after an
        /// edit after it (the inline scanner's delimiter state); the rest
        /// of the tree is the same. One inline layer at a time.
        MdEmphasis,
    }

    /// How many nodes of kind `kind` the s-expression has.
    fn count_nodes(sexp: &str, kind: &str) -> usize {
        sexp_without(sexp, &[], &[])
            .iter()
            .filter(|t| t.strip_prefix('(') == Some(kind))
            .count()
    }

    /// The s-expression's tokens, without the nodes named in `drop` and
    /// without the nodes named in `unwrap` (their children kept).
    fn sexp_without(sexp: &str, drop: &[&str], unwrap: &[&str]) -> Vec<String> {
        let spaced = sexp.replace('(', " ( ").replace(')', " ) ");
        let mut tokens = spaced.split_whitespace().peekable();
        let mut out = Vec::new();
        // For each open node: whether its closing parenthesis is kept.
        let mut open: Vec<bool> = Vec::new();
        while let Some(t) = tokens.next() {
            match t {
                "(" => {
                    let name = tokens.next().unwrap_or_default();
                    if drop.contains(&name) {
                        let mut depth = 1;
                        for t in tokens.by_ref() {
                            match t {
                                "(" => depth += 1,
                                ")" => depth -= 1,
                                _ => {}
                            }
                            if depth == 0 {
                                break;
                            }
                        }
                    } else if unwrap.contains(&name) {
                        open.push(false);
                    } else {
                        open.push(true);
                        out.push(format!("({name}"));
                    }
                }
                ")" => {
                    if open.pop().unwrap_or(true) {
                        out.push(")".into());
                    }
                }
                t => out.push(t.to_owned()),
            }
        }
        out
    }

    /// The known quirk explaining why the incremental layers `inc` differ
    /// from the fresh ones, or `None` when it is something new. Layers are
    /// compared by grammar, ranges and `to_sexp`, which has node kinds and
    /// fields but no positions (the layer ranges carry those).
    fn known_quirk(
        inc: &[(Grammar, Vec<Range<usize>>, String)],
        fresh: &[(Grammar, Vec<Range<usize>>, String)],
    ) -> Option<Quirk> {
        if inc.len() != fresh.len() {
            return None;
        }
        let mut quirk = None;
        let mut inline_layers = 0;
        for (a, b) in inc.iter().zip(fresh) {
            if a == b {
                continue;
            }
            if a.0 != b.0 || a.1 != b.1 {
                return None;
            }
            let this = match a.0 {
                Grammar::Lang(Lang::JavaScript | Lang::Tsx)
                    if count_nodes(&a.2, "comment") == count_nodes(&b.2, "comment")
                        && sexp_without(&a.2, &["comment"], &[])
                            == sexp_without(&b.2, &["comment"], &[]) =>
                {
                    Quirk::JsCommentPlacement
                }
                Grammar::Lang(Lang::JavaScript)
                    if count_nodes(&a.2, "html_comment") > count_nodes(&b.2, "html_comment")
                        && count_nodes(&b.2, "ERROR") > count_nodes(&a.2, "ERROR")
                        && sexp_without(&a.2, &["html_comment", "ERROR"], &[])
                            == sexp_without(&b.2, &["html_comment", "ERROR"], &[]) =>
                {
                    Quirk::JsHtmlComment
                }
                Grammar::MdInline => {
                    let unwrap = ["emphasis", "strong_emphasis"];
                    let drop = ["emphasis_delimiter"];
                    let emphasis =
                        |t: &str| count_nodes(t, "emphasis") + count_nodes(t, "strong_emphasis");
                    inline_layers += 1;
                    if inline_layers > 1
                        || emphasis(&a.2) >= emphasis(&b.2)
                        || count_nodes(&a.2, "emphasis_delimiter")
                            >= count_nodes(&b.2, "emphasis_delimiter")
                        || sexp_without(&a.2, &drop, &unwrap) != sexp_without(&b.2, &drop, &unwrap)
                    {
                        return None;
                    }
                    Quirk::MdEmphasis
                }
                _ => return None,
            };
            if quirk.is_some_and(|q| q != this) {
                return None;
            }
            quirk = Some(this);
        }
        quirk
    }

    /// Where `inc` and `fresh` first differ, for a failure message: the
    /// layer counts, the index and grammar of the layer, and both trees.
    fn layer_difference(
        inc: &[(Grammar, Vec<Range<usize>>, String)],
        fresh: &[(Grammar, Vec<Range<usize>>, String)],
    ) -> String {
        let i = inc
            .iter()
            .zip(fresh)
            .position(|(a, b)| a != b)
            .unwrap_or(inc.len().min(fresh.len()));
        let show = |l: Option<&(Grammar, Vec<Range<usize>>, String)>| {
            l.map(|l| trim(&format!("{:?} {:?} {}", l.0, l.1, l.2)).to_owned())
        };
        format!(
            "{} layers incremental, {} fresh; layer {i} differs:\nincremental {:?}\nfresh       {:?}",
            inc.len(),
            fresh.len(),
            show(inc.get(i)),
            show(fresh.get(i))
        )
    }

    /// Up to 60 bytes of `text` on each side of byte `at`.
    fn excerpt(text: &str, at: usize) -> &str {
        let start = char_boundary(text, at.saturating_sub(60));
        &text[start..char_boundary(text, at + 60)]
    }

    /// Counts per language from [`check_random_edits`].
    #[derive(Debug, Default)]
    struct Counts {
        partial: usize,
        /// Trees unlike a fresh parse, all from a known [`Quirk`].
        diverged: usize,
        /// Known-quirk results whose colours or folds differ too.
        quirk_colours: usize,
        /// Results of Markdown analysed in chunks (#575).
        chunked: usize,
        checked: usize,
    }

    /// Apply `steps` random edits per seed and language, analysing each
    /// version incrementally, and check after each:
    ///
    /// - the spans equal a full highlight of the same layers, so partial
    ///   highlighting and splicing lose nothing (asserted for trees
    ///   without syntax errors, where Tree-sitter's changed ranges are
    ///   complete);
    /// - when every layer equals a fresh analysis, spans and folds equal
    ///   the fresh ones and the spans equal `tree_sitter_highlight`'s;
    /// - for every third Markdown seed, analysed in tiny chunks (#575):
    ///   spans and folds equal an analysis of the whole document.
    ///
    /// Otherwise the chain sometimes goes on from the incremental result
    /// (more typing) and sometimes from a fresh analysis (the worker
    /// settling it). Every few steps the text goes back to its last
    /// version without syntax errors, as when a typo is fixed.
    fn check_random_edits(seeds: u64, steps: usize, deep: usize) -> Vec<(Lang, Counts)> {
        let mut h = Highlighter::new();
        h.set_deep(deep);
        let mut fresh = Highlighter::new();
        let mut out = Vec::new();
        for (n, lang) in LANGS.into_iter().enumerate() {
            let mut counts = Counts::default();
            for seed in 0..seeds {
                let mut rng = Rng(0x9e37_79b9_7f4a_7c15 ^ ((n as u64 + 1) * 0x1000_0001 + seed));
                let mut text = sample_seeded(lang, seed);
                let mut good = text.clone();
                // Every third Markdown seed in tiny chunks (#575), against
                // an analysis of the whole document; every other one of
                // those with blocks too large for a chunk now and then.
                use crate::chunked::{FROM, MAX, TARGET};
                match seed % 6 {
                    2 if lang == Lang::Markdown => h.set_markdown_chunks(0, 48, usize::MAX),
                    5 if lang == Lang::Markdown => h.set_markdown_chunks(0, 48, 160),
                    _ => h.set_markdown_chunks(FROM, TARGET, MAX),
                }
                let mut syn = h.analyze(lang, text.clone(), None, None).unwrap();
                for step in 0..steps {
                    if rng.below(2) == 0 {
                        text.clone_from(&good);
                    }
                    mutate(&mut rng, lang, &mut text);
                    let edited = diff(syn.text(), &text).map_or(0, |d| d.0);
                    syn = h.analyze(lang, text.clone(), Some(&syn), None).unwrap();
                    let at = format!("{lang:?} seed {seed} step {step}");
                    if syn.is_chunked() {
                        let new = fresh.analyze(lang, text.clone(), None, None).unwrap();
                        // With a syntax error in the document, flagged until
                        // the worker settles it (#680): then the analysis
                        // from scratch equals the whole document's.
                        let settled;
                        let got = if syn.may_differ_from_fresh() {
                            settled = h.analyze(lang, text.clone(), None, None).unwrap();
                            assert!(!settled.may_differ_from_fresh(), "{at}");
                            &settled
                        } else {
                            &syn
                        };
                        assert!(
                            got.spans() == new.spans(),
                            "{at}: chunked spans differ from the whole document's\n{}",
                            first_difference(got.spans(), new.spans(), &text)
                        );
                        assert_eq!(got.folds(), new.folds(), "{at}: chunked folds");
                        counts.chunked += 1;
                        counts.checked += 1;
                        if !new.top.as_ref().unwrap().has_error(text.as_bytes()) {
                            good.clone_from(&text);
                        }
                        continue;
                    }
                    let errors = syn.top.as_ref().unwrap().has_error(text.as_bytes());
                    if errors {
                        assert!(
                            syn.is_fresh() || syn.may_differ_from_fresh(),
                            "{at}: a syntax error in a result that counts as equal to fresh"
                        );
                    }
                    if !errors {
                        let full = full_highlight(&syn);
                        assert!(
                            syn.spans() == full.as_slice(),
                            "{at}: spans differ from a full highlight of the layers\n{}",
                            first_difference(syn.spans(), &full, &text)
                        );
                    }
                    let new = fresh.analyze(lang, text.clone(), None, None).unwrap();
                    // Settling skips results it trusts (#577): they must
                    // have the colours and folds of a fresh analysis.
                    if !syn.may_differ_from_fresh() {
                        assert!(
                            syn.spans() == new.spans(),
                            "{at}: a trusted result's colours differ from fresh\n{}",
                            first_difference(syn.spans(), new.spans(), &text)
                        );
                        assert_eq!(syn.folds(), new.folds(), "{at}: a trusted result's folds");
                    }
                    if errors {
                        // Best effort until settled: Tree-sitter's changed
                        // ranges can miss changes inside error nodes.
                        if rng.below(2) == 0 {
                            syn = new;
                        }
                    } else if new.top.as_ref().unwrap().fingerprint(text.as_bytes())
                        == syn.top.as_ref().unwrap().fingerprint(text.as_bytes())
                    {
                        let reference = fresh.reference(lang, text.as_bytes());
                        assert!(
                            new.spans() == reference.as_slice(),
                            "{at}: fresh spans differ from tree_sitter_highlight\n{}",
                            first_difference(new.spans(), &reference, &text)
                        );
                        if syn.spans() != new.spans() || syn.folds() != new.folds() {
                            // Same named nodes, other colours: only a
                            // known quirk may do that.
                            let src = text.as_bytes();
                            let quirk = extent_quirk(
                                &syn.top.as_ref().unwrap().ranged_dump(src),
                                &new.top.as_ref().unwrap().ranged_dump(src),
                                src,
                            );
                            assert!(
                                quirk.is_some(),
                                "{at}: spans differ from fresh\n{}",
                                first_difference(syn.spans(), new.spans(), &text)
                            );
                            assert!(
                                syn.may_differ_from_fresh(),
                                "{at}: a node extent quirk in a result that counts as equal to fresh"
                            );
                            counts.diverged += 1;
                            counts.quirk_colours += 1;
                        } else {
                            assert!(
                                syn.spans() == new.spans(),
                                "{at}: spans differ from fresh\n{}",
                                first_difference(syn.spans(), new.spans(), &text)
                            );
                            assert_eq!(syn.folds(), new.folds(), "{at}: folds");
                        }
                        counts.checked += 1;
                        if syn.rehighlighted().len() < text.len() {
                            counts.partial += 1;
                        }
                    } else {
                        let inc = syn.top.as_ref().unwrap().fingerprint(text.as_bytes());
                        let fresh = new.top.as_ref().unwrap().fingerprint(text.as_bytes());
                        match known_quirk(&inc, &fresh) {
                            None => panic!(
                                "{at}: the incremental tree is unlike a fresh parse in a new \
                                 way (#594). Minimise the edit; fix the edit or range \
                                 bookkeeping, or, when Tree-sitter alone does the same, \
                                 add a Quirk with that reproduction.\n{}\nnear the edit: {:?}",
                                layer_difference(&inc, &fresh),
                                excerpt(&text, edited)
                            ),
                            // The comment can move the end of a fold (#577
                            // review): JavaScript is untrusted, so settled.
                            Some(
                                Quirk::JsCommentPlacement
                                | Quirk::JsHtmlComment
                                | Quirk::NodeExtent,
                            ) => {
                                assert!(
                                    syn.may_differ_from_fresh(),
                                    "{at}: a JavaScript quirk in a result that counts as equal to fresh"
                                );
                                counts.diverged += 1;
                                if syn.spans() != new.spans() || syn.folds() != new.folds() {
                                    counts.quirk_colours += 1;
                                }
                            }
                            // Settling skips results it trusts (#577):
                            // this one's colours can differ, so it must
                            // not be trusted.
                            Some(Quirk::MdEmphasis) => {
                                assert!(
                                    syn.may_differ_from_fresh(),
                                    "{at}: an emphasis quirk in a result that counts as equal to fresh"
                                );
                                counts.diverged += 1;
                            }
                        }
                        if rng.below(2) == 0 {
                            syn = new;
                        }
                    }
                    if !errors {
                        good.clone_from(&text);
                    }
                }
            }
            out.push((lang, counts));
        }
        out
    }

    /// Which incremental results the syntax worker settles (#577): those
    /// with a syntax error in a layer, an untrusted grammar, or a Markdown
    /// inline layer updated from an older tree (#594's emphasis quirk);
    /// other clean updates have the colours and folds of a fresh analysis.
    #[test]
    fn results_that_may_differ_from_fresh() {
        let mut h = Highlighter::new();
        let update = |h: &mut Highlighter, lang: Lang, text: &str, from: &str, to: &str| {
            let first = h.analyze(lang, text.to_owned(), None, None).unwrap();
            assert!(!first.may_differ_from_fresh(), "a fresh analysis");
            let edited = text.replacen(from, to, 1);
            h.analyze(lang, edited, Some(&first), None).unwrap()
        };
        let rust = "fn a() -> u32 { 1 }\nstruct S { x: String }\n".repeat(20);
        let clean = update(&mut h, Lang::Rust, &rust, "{ 1 }", "{ 2 + 3 }");
        assert!(
            !clean.is_fresh() && !clean.may_differ_from_fresh(),
            "clean Rust edit"
        );
        let broken = update(&mut h, Lang::Rust, &rust, "{ 1 }", "{ 1 + }");
        assert!(broken.may_differ_from_fresh(), "a syntax error");
        // Markdown: paragraphs are parsed again from scratch (#576), so
        // the inline grammar's quirk cannot arise; one long paragraph
        // keeps its tree and can.
        let md = "# Title\n\nSome *text*.\n".repeat(20);
        let small = update(&mut h, Lang::Markdown, &md, "Some", "More");
        assert!(!small.may_differ_from_fresh(), "Markdown, small paragraphs");
        let long = format!("# Title\n\n{}\n", "Some *text* here. ".repeat(300));
        let mut long = update(&mut h, Lang::Markdown, &long, "Some", "More");
        assert!(
            long.may_differ_from_fresh(),
            "a 5 KiB paragraph keeps its tree"
        );
        // Once settling found it equal to a fresh analysis, it is not
        // flagged again until an edit updates the paragraph again.
        assert!(long.confirm_settled());
        assert!(!long.may_differ_from_fresh(), "confirmed by settling");
        // HTML with a script: JavaScript is untrusted (its comment quirk
        // can move the end of a fold); HTML alone is trusted.
        let html = "<p>Hi</p>\n<script>let a = 1;</script>\n".repeat(10);
        let html = update(&mut h, Lang::Html, &html, "Hi", "Ho");
        assert!(html.may_differ_from_fresh(), "JavaScript inside HTML");
        let plain = "<p>Hi</p>\n<b>x</b>\n".repeat(10);
        let plain = update(&mut h, Lang::Html, &plain, "Hi", "Ho");
        assert!(!plain.may_differ_from_fresh(), "HTML without scripts");
        // PowerShell, Diff and Tsx: trusted until a layer has a syntax
        // error, and from then on until it is parsed from scratch, even
        // once the error is fixed (#626).
        let ps = "function F { Write-Output 'a' }\n".repeat(10);
        let clean = update(&mut h, Lang::PowerShell, &ps, "'a'", "'b'");
        assert!(!clean.may_differ_from_fresh(), "clean PowerShell edit");
        let broken = update(&mut h, Lang::PowerShell, &ps, "'a' }", "'a'");
        assert!(broken.may_differ_from_fresh(), "a missing brace");
        let fixed = ps.replacen("'a'", "'c'", 1);
        let mut fixed = h
            .analyze(Lang::PowerShell, fixed, Some(&broken), None)
            .unwrap();
        assert!(fixed.may_differ_from_fresh(), "fixed after an error");
        assert!(!fixed.confirm_settled(), "keep the fresh analysis");
        assert!(
            fixed.may_differ_from_fresh(),
            "settling does not vouch for it"
        );
        let again = h
            .analyze(
                Lang::PowerShell,
                ps.replacen("'a'", "'d'", 1),
                Some(&fixed),
                None,
            )
            .unwrap();
        assert!(again.may_differ_from_fresh(), "until parsed from scratch");
        // The same in an injected layer that keeps its tree: PowerShell
        // in Markdown, above `DROP_TREE_MAX` (smaller ones are parsed from
        // scratch).
        let md = format!("# T\n\n```powershell\n{}```\n", ps.repeat(20));
        let broken = update(&mut h, Lang::Markdown, &md, "'a' }", "'a'");
        assert!(broken.may_differ_from_fresh(), "a missing brace in a fence");
        let fixed = h
            .analyze(
                Lang::Markdown,
                md.replacen("'a'", "'c'", 1),
                Some(&broken),
                None,
            )
            .unwrap();
        assert!(fixed.may_differ_from_fresh(), "fixed in a fence");
        let clean = update(&mut h, Lang::Markdown, &md, "'a'", "'b'");
        assert!(!clean.may_differ_from_fresh(), "clean edit in a fence");
        // A fence taken away and put back with the error fixed: its layer
        // is built again from scratch, with nothing left of the error.
        let plain = md
            .replacen("```powershell\n", "", 1)
            .replacen("'a' }", "'a'", 1);
        let plain = h
            .analyze(Lang::Markdown, plain, Some(&broken), None)
            .unwrap();
        let back = h
            .analyze(Lang::Markdown, md.clone(), Some(&plain), None)
            .unwrap();
        assert!(!back.may_differ_from_fresh(), "a fence built again");
        // Other grammars: settled while the error is there, not after the
        // fix (the stress test finds no difference after one), so a typo
        // fixed in Rust costs no settling.
        let broken = update(&mut h, Lang::Rust, &rust, "{ 1 }", "{ (1 }");
        assert!(broken.may_differ_from_fresh(), "an open parenthesis");
        let mut fixed = h
            .analyze(
                Lang::Rust,
                rust.replacen("{ 1 }", "{ 2 }", 1),
                Some(&broken),
                None,
            )
            .unwrap();
        assert!(!fixed.may_differ_from_fresh(), "Rust after the fix");
        assert!(fixed.confirm_settled());
        let css = "a { color: red; }\n".repeat(20);
        let css = update(&mut h, Lang::Css, &css, "red", "blue");
        assert!(!css.may_differ_from_fresh(), "clean CSS edit");
    }

    /// A layer keeps or drops its tree as edits take it across
    /// `DROP_TREE_MAX` or give it injections of its own or take them away;
    /// spans, folds and layers stay those of a fresh analysis (#576).
    #[test]
    fn injected_layers_keep_or_drop_trees_as_they_change() {
        use crate::layers::Grammar;
        let mut h = Highlighter::new();
        let mut fresh = Highlighter::new();
        // The first analyses (`h` and `fresh` are the edit's).
        let mut first = Highlighter::new();
        // Whether the injected layers of `g` have trees, in order.
        let trees = |syn: &Syntax, g: Grammar| -> Vec<bool> {
            syn.top
                .as_ref()
                .unwrap()
                .injected_trees()
                .into_iter()
                .filter(|(x, _)| *x == g)
                .map(|(_, t)| t)
                .collect()
        };
        let mut step = |lang: Lang, syn: &mut Syntax, text: &mut String, from: &str, to: &str| {
            let at = text.find(from).unwrap();
            text.replace_range(at..at + from.len(), to);
            *syn = h.analyze(lang, text.clone(), Some(syn), None).unwrap();
            let new = fresh.analyze(lang, text.clone(), None, None).unwrap();
            assert!(
                syn.spans() == new.spans(),
                "{to:.40?}: spans differ from fresh\n{}",
                first_difference(syn.spans(), new.spans(), text)
            );
            assert_eq!(syn.folds(), new.folds(), "{to:.40?}: folds");
            assert_eq!(
                syn.top.as_ref().unwrap().fingerprint(text.as_bytes()),
                new.top.as_ref().unwrap().fingerprint(text.as_bytes()),
                "{to:.40?}: layers"
            );
        };
        let rust = Grammar::Lang(Lang::Rust);
        let inline = Grammar::MdInline;
        let html = Grammar::Lang(Lang::Html);
        let js = Grammar::Lang(Lang::JavaScript);

        // Markdown: a fenced block growing across 4 KiB and back.
        let md = Lang::Markdown;
        let mut text = String::from("Intro *text* here.\n\n```rust\nfn f() {}\n```\n\nTail `x`.\n");
        let mut syn = first.analyze(md, text.clone(), None, None).unwrap();
        assert_eq!(trees(&syn, rust), vec![false]);
        let long = format!("fn f() {{}}\n{}", "let x = 1;\n".repeat(400));
        step(md, &mut syn, &mut text, "fn f() {}\n", &long);
        assert_eq!(
            trees(&syn, rust),
            vec![true],
            "4.4 KiB of code keeps its tree"
        );
        step(md, &mut syn, &mut text, &long, "fn f() {}\n");
        assert_eq!(trees(&syn, rust), vec![false], "small again");
        // HTML in a paragraph: the paragraph's layer has injections now
        // and keeps its tree; the tags' layers do not.
        step(md, &mut syn, &mut text, "*text*", "<b>text</b>");
        assert!(trees(&syn, inline)[0], "a paragraph with HTML");
        let tags = trees(&syn, html);
        assert!(!tags.is_empty() && tags.iter().all(|t| !t), "{tags:?}");
        step(md, &mut syn, &mut text, "<b>text</b>", "*text*");
        assert!(trees(&syn, inline).iter().all(|t| !t), "no HTML left");
        assert!(trees(&syn, html).is_empty());

        // HTML: a script growing across 4 KiB and back.
        let hl = Lang::Html;
        let mut text = String::from("<p>Hi</p>\n<script>\nlet a = 1;\n</script>\n<p>End</p>\n");
        let mut syn = first.analyze(hl, text.clone(), None, None).unwrap();
        assert_eq!(trees(&syn, js), vec![false]);
        let long = format!("let a = 1;\n{}", "let b = 22;\n".repeat(400));
        step(hl, &mut syn, &mut text, "let a = 1;\n", &long);
        assert_eq!(
            trees(&syn, js),
            vec![true],
            "4.8 KiB of script keeps its tree"
        );
        step(hl, &mut syn, &mut text, &long, "let a = 1;\n");
        assert_eq!(trees(&syn, js), vec![false], "small again");
    }

    /// The time `may_differ_from_fresh` takes on 2 MiB of Markdown (all
    /// layers walked once per result, #577): `cargo test --release -p
    /// text3-language bench_may_differ -- --ignored --nocapture`.
    #[test]
    #[ignore = "benchmark; run in release"]
    fn bench_may_differ() {
        let mut text = String::new();
        let mut i = 0;
        while text.len() < 2 << 20 {
            text.push_str(&format!(
                "## Section {i}\n\nSome *emphasis*, **strong** text, `code` and a [link](https://example.org/{i}).\n\n- item one\n- item two\n\n```rust\nfn f{i}() -> u32 {{ {i} }}\n```\n\n> quoted {i}\n\n"
            ));
            i += 1;
        }
        let mut h = Highlighter::new();
        let first = h.analyze(Lang::Markdown, text.clone(), None, None).unwrap();
        let edited = text.replacen("Section 5000", "Section 5000x", 1);
        let syn = h
            .analyze(Lang::Markdown, edited, Some(&first), None)
            .unwrap();
        let t = std::time::Instant::now();
        let mut n = 0;
        for _ in 0..100 {
            n += usize::from(std::hint::black_box(&syn).may_differ_from_fresh());
        }
        println!(
            "may_differ_from_fresh at 2 MiB of Markdown: {:.3} ms ({n})",
            t.elapsed().as_secs_f64() * 10.0
        );
    }

    /// In a large text an update highlights only around the edit, even
    /// when its changes reach further (#693): the window is exact, the
    /// result counts as one that may differ from fresh until it is settled,
    /// and a small text is not capped.
    #[test]
    fn large_texts_highlight_only_around_the_edit() {
        let unit = "fn f(x: u32) -> u32 { let y = x + 1; y * 2 } // note\n";
        let big: String = unit.repeat(CAP_FROM / unit.len() + 200);
        let small: String = unit.repeat(200);
        for (text, capped) in [(big, true), (small, false)] {
            let mut h = Highlighter::new();
            let syn = h.analyze(Lang::Rust, text.clone(), None, None).unwrap();
            // Opening a block comment turns the rest of the text into it.
            let at = text.len() / 2 / unit.len() * unit.len();
            let mut edited = text.clone();
            edited.insert_str(at, "/* ");
            let syn = h
                .analyze(Lang::Rust, edited.clone(), Some(&syn), None)
                .unwrap();
            let fresh = Highlighter::new()
                .analyze(Lang::Rust, edited.clone(), None, None)
                .unwrap();
            let window = syn.rehighlighted();
            assert!(window.contains(&at));
            let clip = |spans: &[Span]| -> Vec<Span> {
                spans
                    .iter()
                    .filter(|sp| sp.range.end > window.start && sp.range.start < window.end)
                    .map(|sp| Span {
                        range: sp.range.start.max(window.start)..sp.range.end.min(window.end),
                        style: sp.style,
                    })
                    .collect()
            };
            assert_eq!(
                clip(syn.spans()),
                clip(fresh.spans()),
                "the window is exact"
            );
            if capped {
                assert!(window.len() <= 2 * AROUND + 2 * unit.len() + 3);
                assert!(syn.capped && syn.may_differ_from_fresh(), "settled later");
                assert_ne!(syn.spans(), fresh.spans(), "the rest is not yet commented");
            } else {
                assert_eq!(syn.spans(), fresh.spans());
                assert!(!syn.capped);
            }
        }
    }

    /// Typing inside one function of 1 MiB of JavaScript (#693): a line of
    /// code with brackets typed key by key in the middle of the function's
    /// body. Prints the median and slowest key, the total, and the bytes a
    /// key highlighted again: `cargo test --release -p text3-language
    /// bench_typing_in_large_function -- --ignored --nocapture`.
    #[test]
    #[ignore = "benchmark; run in release"]
    fn bench_typing_in_large_function() {
        let mut body = String::new();
        let mut i = 0;
        while body.len() < 1 << 20 {
            body.push_str(&format!(
                "  const v{i} = compute(a, {i}); if (v{i} > 3) {{ total += v{i}; }} // note {i}\n"
            ));
            i += 1;
        }
        let text = format!("(function () {{\n  let total = 0;\n{body}  return total;\n}})();\n");
        let typed = "  if (alpha(beta) > 2) { gamma[delta] = { k: 1 }; }\n";
        let mut h = Highlighter::new();
        let mut syn = h
            .analyze(Lang::JavaScript, text.clone(), None, None)
            .unwrap();
        let mid = text.len() / 2;
        let at = mid + text[mid..].find('\n').unwrap() + 1;
        let mut text = text;
        let (mut times, mut bytes) = (Vec::new(), Vec::new());
        for (k, c) in typed.chars().enumerate() {
            text.insert(at + k, c);
            let t = std::time::Instant::now();
            syn = h
                .analyze(Lang::JavaScript, text.clone(), Some(&syn), None)
                .unwrap();
            times.push(t.elapsed().as_secs_f64() * 1e3);
            bytes.push(syn.rehighlighted().len());
        }
        let total: f64 = times.iter().sum();
        let big = bytes.iter().filter(|&&b| b > 2 * AROUND + 4096).count();
        times.sort_by(f64::total_cmp);
        bytes.sort_unstable();
        println!(
            "js, 1 MiB function: {} keys, median {:.2} ms, slowest {:.2} ms, total {:.0} ms, highlighted median {} B, most {} B, keys over the cap {big}",
            times.len(),
            times[times.len() / 2],
            times[times.len() - 1],
            total,
            bytes[bytes.len() / 2],
            bytes[bytes.len() - 1]
        );
        // The settled result: what the worker shows after a pause.
        let t = std::time::Instant::now();
        let fresh = Highlighter::new()
            .analyze(Lang::JavaScript, text.clone(), None, None)
            .unwrap();
        println!(
            "js, 1 MiB function: settling {:.0} ms, may differ {}, spans differ {}",
            t.elapsed().as_secs_f64() * 1e3,
            syn.may_differ_from_fresh(),
            fresh.spans() != syn.spans()
        );
    }

    /// One huge paragraph (#760): a key in it parses and highlights only a
    /// window around the edit (the inline layer over a few hundred bytes,
    /// not all of it), the result counts as capped until settled, and what
    /// it highlighted around the edit is what a fresh analysis gives.
    #[test]
    fn a_huge_paragraph_is_parsed_in_a_window() {
        let mut para = String::new();
        let mut i = 0;
        while para.len() < 40_000 {
            para.push_str(&format!(
                "word {i} with *emphasis*, <b>bold</b> and `code {i}` here\n"
            ));
            i += 1;
        }
        let doc = format!("# Title\n\n{para}\nafter\n");
        let mut h = Highlighter::new();
        h.set_cap(0, 200);
        let s0 = h.analyze(Lang::Markdown, doc.clone(), None, None).unwrap();
        assert!(!s0.may_differ_from_fresh());
        assert_eq!(s0.top.as_ref().unwrap().partial_layers(), 0);
        let at = doc.len() / 2;
        let at = at + doc[at..].find("here").unwrap();
        let mut text = doc.clone();
        text.insert_str(at, "x*y ");
        let s1 = h
            .analyze(Lang::Markdown, text.clone(), Some(&s0), None)
            .unwrap();
        assert_eq!(s1.top.as_ref().unwrap().partial_layers(), 1, "a window");
        assert!(s1.capped && s1.may_differ_from_fresh());
        assert!(s1.rehighlighted().len() < 2_000, "{:?}", s1.rehighlighted());
        let fresh = Highlighter::new()
            .analyze(Lang::Markdown, text.clone(), None, None)
            .unwrap();
        let near = |spans: &[Span]| -> Vec<Span> {
            spans
                .iter()
                .filter(|s| s.range.start + 100 >= at && s.range.end <= at + 100)
                .cloned()
                .collect()
        };
        assert!(!near(fresh.spans()).is_empty());
        assert_eq!(near(s1.spans()), near(fresh.spans()));
        // Typing on stays a window, and flagged.
        let mut s = s1;
        for k in 0..5 {
            text.insert(at + 5 + k, 'q');
            s = h
                .analyze(Lang::Markdown, text.clone(), Some(&s), None)
                .unwrap();
            assert_eq!(s.top.as_ref().unwrap().partial_layers(), 1);
            assert!(s.may_differ_from_fresh());
        }
        // The worker's fresh result is the same where it matters, and
        // settles it; typing on from there is a window again.
        let fresh = Highlighter::new()
            .analyze(Lang::Markdown, text.clone(), None, None)
            .unwrap();
        assert_eq!(near(s.spans()), near(fresh.spans()));
        let mut settled = fresh;
        text.insert(at, 'z');
        settled = h
            .analyze(Lang::Markdown, text.clone(), Some(&settled), None)
            .unwrap();
        assert!(settled.may_differ_from_fresh(), "a window again");
        // Edits next to the edge of the earlier window (twice the cap,
        // 400 bytes, each way): flagged and exact around each edit.
        for d in [380, 399, 400, 401, 420, 800] {
            let mut t = text.clone();
            let p = t[at + d..].find("here").unwrap() + at + d;
            t.insert_str(p, "k ");
            let w = h
                .analyze(Lang::Markdown, t.clone(), Some(&settled), None)
                .unwrap();
            assert!(w.may_differ_from_fresh(), "{d}");
            let f = Highlighter::new()
                .analyze(Lang::Markdown, t.clone(), None, None)
                .unwrap();
            let near_p = |spans: &[Span]| -> Vec<Span> {
                spans
                    .iter()
                    .filter(|s| s.range.start + 100 >= p && s.range.end <= p + 100)
                    .cloned()
                    .collect()
            };
            assert_eq!(near_p(w.spans()), near_p(f.spans()), "{d}");
        }
        // An edit that is too large for a window parses all of it.
        let big = "p ".repeat(300);
        text.insert_str(at, &big);
        let wide = h
            .analyze(Lang::Markdown, text.clone(), Some(&settled), None)
            .unwrap();
        assert_eq!(wide.top.as_ref().unwrap().partial_layers(), 0);
    }

    /// Random edits in one huge paragraph with a small window (#760): a
    /// result that is not flagged equals a fresh analysis, a flagged one
    /// is exact around the edit when the edits cannot pair delimiters
    /// across the window, and settling by a fresh analysis makes typing
    /// on exact or flagged again.
    #[test]
    fn huge_paragraph_edit_fuzz_is_flagged_or_equal_to_fresh() {
        let mut h = Highlighter::new();
        h.set_cap(0, 100);
        let mut fresh = Highlighter::new();
        let mut windows = 0;
        for seed in 0..3u64 {
            let mut rng = Rng(0x9e37_79b9_7f4a_7c15 ^ ((seed + 1) * 0x2545_f491));
            let mut para = String::new();
            let mut i = 0;
            while para.len() < 6_000 {
                para.push_str(&format!("w{i} *em {i}* <b>x</b> `c {i}` [l](u) tail\n"));
                i += 1;
            }
            let mut text = format!("# T\n\n{para}\nend\n");
            let mut syn = h.analyze(Lang::Markdown, text.clone(), None, None).unwrap();
            for step in 0..60 {
                let at = 10 + rng.below(text.len() - 20);
                let at = (0..=at).rev().find(|&b| text.is_char_boundary(b)).unwrap();
                match rng.below(4) {
                    // Letters only: cannot pair delimiters.
                    0 => text.insert_str(at, ["ab", "x", "yy z"][rng.below(3)]),
                    1 => {
                        let end = (at + 1 + rng.below(3)).min(text.len() - 5);
                        let end = (end..=text.len())
                            .find(|&b| text.is_char_boundary(b))
                            .unwrap();
                        text.replace_range(at..end, "");
                    }
                    2 => text.insert(at, '\n'),
                    _ => text.insert_str(at, ["*", "`", "[", "**", "_"][rng.below(5)]),
                }
                let before = syn.clone();
                syn = h
                    .analyze(Lang::Markdown, text.clone(), Some(&syn), None)
                    .unwrap();
                let at_s = format!("seed {seed} step {step}");
                let new = fresh
                    .analyze(Lang::Markdown, text.clone(), None, None)
                    .unwrap();
                if syn.top.as_ref().is_some_and(|t| t.partial_layers() > 0) {
                    windows += 1;
                    assert!(syn.may_differ_from_fresh(), "{at_s}: a window is flagged");
                } else if !syn.may_differ_from_fresh() {
                    assert!(
                        syn.spans() == new.spans(),
                        "{at_s}: an unflagged result differs from fresh\n{}",
                        first_difference(syn.spans(), new.spans(), &text)
                    );
                    assert_eq!(syn.folds(), new.folds(), "{at_s}: folds");
                }
                // The worker settles a flagged result now and then.
                if syn.may_differ_from_fresh() && rng.below(6) == 0 {
                    assert_eq!(syn.folds(), new.folds(), "{at_s}: folds");
                    if syn.spans() == new.spans() {
                        let _ = syn.confirm_settled();
                    } else {
                        syn = new;
                    }
                }
                drop(before);
            }
        }
        assert!(windows > 30, "{windows} windows");
    }

    /// The cap stays on the result until it is settled (#715 review): a
    /// comment opened in 600 KiB of Rust and closed 100 KiB below is
    /// capped, and a small key above it afterwards, which reaches no
    /// further, must not count as exact, or the stale colours past the
    /// window would never be settled.
    #[test]
    fn a_capped_result_stays_capped_until_settled() {
        let unit = "fn f(x: u32) -> u32 { let y = x + 1; y * 2 } // note\n";
        let mut text = unit.repeat(600 * 1024 / unit.len());
        let mut h = Highlighter::new();
        let mut syn = h.analyze(Lang::Rust, text.clone(), None, None).unwrap();
        let close = text.len() / 2 / unit.len() * unit.len() + 100 * 1024;
        let close = close / unit.len() * unit.len();
        text.insert_str(close, "*/\n");
        syn = h
            .analyze(Lang::Rust, text.clone(), Some(&syn), None)
            .unwrap();
        let open = text.len() / 2 / unit.len() * unit.len();
        text.insert_str(open, "/* ");
        syn = h
            .analyze(Lang::Rust, text.clone(), Some(&syn), None)
            .unwrap();
        assert!(syn.capped && syn.may_differ_from_fresh(), "capped");
        // A small key well above the comment.
        let above = open - 40 * unit.len() + 3;
        text.insert(above, 'z');
        syn = h
            .analyze(Lang::Rust, text.clone(), Some(&syn), None)
            .unwrap();
        let fresh = Highlighter::new()
            .analyze(Lang::Rust, text.clone(), None, None)
            .unwrap();
        assert!(syn.spans() != fresh.spans(), "still stale past the window");
        assert!(syn.capped && syn.may_differ_from_fresh(), "still capped");
        // Settled (the worker's fresh analysis): exact from then on.
        let mut settled = fresh;
        text.insert(above, 'q');
        settled = h
            .analyze(Lang::Rust, text.clone(), Some(&settled), None)
            .unwrap();
        assert!(!settled.capped && !settled.may_differ_from_fresh());
        // `confirm_settled` clears it too.
        syn.capped = true;
        let _ = syn.confirm_settled();
        assert!(!syn.capped);
    }

    /// Random edits in every grammar with a tiny cap (16 bytes each way
    /// from 0 bytes up, #715 review): a result is equal to a fresh analysis
    /// or counts as one that may differ; a capped one is exact in the
    /// window it highlighted, and a settled one is exact.
    #[test]
    fn capped_results_are_flagged_and_exact_once_settled() {
        let mut h = Highlighter::new();
        h.set_cap(0, 16);
        let mut fresh = Highlighter::new();
        let mut capped = 0;
        for (n, lang) in LANGS.into_iter().enumerate() {
            for seed in 0..2u64 {
                let mut rng = Rng(0xd1b5_4a32_d192_ed03 ^ ((n as u64 + 1) * 0x1000_0001 + seed));
                let mut text = sample(lang);
                let mut syn = h.analyze(lang, text.clone(), None, None).unwrap();
                for step in 0..60 {
                    mutate(&mut rng, lang, &mut text);
                    syn = h.analyze(lang, text.clone(), Some(&syn), None).unwrap();
                    let at = format!("{lang:?} seed {seed} step {step}");
                    let new = fresh.analyze(lang, text.clone(), None, None).unwrap();
                    if !syn.may_differ_from_fresh() {
                        assert!(
                            syn.spans() == new.spans(),
                            "{at}: an unflagged result differs from fresh\n{}",
                            first_difference(syn.spans(), new.spans(), &text)
                        );
                        assert_eq!(syn.folds(), new.folds(), "{at}: folds");
                        continue;
                    }
                    if syn.capped && !syn.is_chunked() {
                        capped += 1;
                        let errors = syn.top.as_ref().unwrap().has_error(text.as_bytes());
                        if !errors {
                            // The window it highlighted is exact.
                            let window = syn.rehighlighted();
                            let clip = |spans: &[Span]| -> Vec<Span> {
                                spans
                                    .iter()
                                    .filter(|s| {
                                        s.range.end > window.start && s.range.start < window.end
                                    })
                                    .map(|s| Span {
                                        range: s.range.start.max(window.start)
                                            ..s.range.end.min(window.end),
                                        style: s.style,
                                    })
                                    .collect()
                            };
                            let full = full_highlight(&syn);
                            assert_eq!(clip(syn.spans()), clip(&full), "{at}: the window");
                        }
                    }
                    // Settled now and then, as the worker does after a pause.
                    if rng.below(3) == 0 {
                        if syn.spans() == new.spans() && syn.folds() == new.folds() {
                            if !syn.confirm_settled() {
                                syn = new;
                            }
                        } else {
                            syn = new;
                        }
                        assert!(!syn.capped, "{at}: settled");
                    }
                }
            }
        }
        // Not vacuous (a diff's changes stay within its lines: not there).
        assert!(capped >= 200, "{capped} capped results");
    }

    /// A paste of just over half of a 2.1 MiB Markdown document, timed
    /// (#576): `cargo test --release -p text3-language bench_paste_half
    /// -- --ignored --nocapture`.
    #[test]
    #[ignore = "benchmark; run in release"]
    fn bench_paste_half_markdown() {
        let unit = |i: usize| {
            format!(
                "## Section {i}\n\nSome *emphasis*, **strong** text, `code` and a [link](https://example.org/{i}).\n\n- item one\n- item two\n\n```rust\nfn f{i}() -> u32 {{ {i} }}\n```\n\n> quoted {i}\n\n"
            )
        };
        let mut before = String::new();
        let mut i = 0;
        while before.len() < 1000 * 1024 {
            before.push_str(&unit(i));
            i += 1;
        }
        let mut paste = String::new();
        while paste.len() < 1100 * 1024 {
            paste.push_str(&unit(i));
            i += 1;
        }
        let mid = before[..before.len() / 2].rfind("## ").unwrap();
        let mut after = before.clone();
        after.insert_str(mid, &paste);
        let mut h = Highlighter::new();
        let mut times = Vec::new();
        for _ in 0..7 {
            let syn = h
                .analyze(Lang::Markdown, before.clone(), None, None)
                .unwrap();
            let t = std::time::Instant::now();
            let new = h
                .analyze(Lang::Markdown, after.clone(), Some(&syn), None)
                .unwrap();
            times.push(t.elapsed().as_secs_f64() * 1e3);
            std::hint::black_box(new);
        }
        times.sort_by(f64::total_cmp);
        println!(
            "paste of {} KiB into {} KiB of Markdown: median {:.1} ms, min {:.1} ms",
            paste.len() / 1024,
            before.len() / 1024,
            times[times.len() / 2],
            times[0]
        );
    }

    /// Typing 60 keys into 1 MiB of code injected into another language
    /// (#685): HTML with a `<script>`, Markdown with a fenced block (too
    /// large for a chunk, so analysed with trees), PHP whose HTML has a
    /// `<script>`. Prints the median and slowest key and how many bytes a
    /// key highlighted again: `cargo test --release -p text3-language
    /// bench_typing_in_injected -- --ignored --nocapture`.
    #[test]
    #[ignore = "benchmark; run in release"]
    fn bench_typing_in_injected() {
        let mut js = String::new();
        let mut i = 0;
        while js.len() < 1 << 20 {
            js.push_str(&format!(
                "function f{i}(x) {{ const s = `v${{x}}`; return s + {i}; }} // note {i}\n"
            ));
            i += 1;
        }
        let cases = [
            (
                "html, 1 MiB <script>",
                Lang::Html,
                format!(
                    "<!doctype html>\n<html>\n<body>\n<p>Hi</p>\n<script>\n{js}</script>\n</body>\n</html>\n"
                ),
            ),
            (
                "markdown, 1 MiB fence",
                Lang::Markdown,
                format!("# Title\n\nSome *text*.\n\n```js\n{js}```\n\nMore text.\n"),
            ),
            // The same code on its own, for comparison.
            ("js, 1 MiB", Lang::JavaScript, js.clone()),
            (
                "php, 1 MiB <script>",
                Lang::Php,
                format!("<?php\n$a = 1;\n?>\n<p><?= $a ?></p>\n<script>\n{js}</script>\n"),
            ),
        ];
        let typed = "let typed = compute(alpha, beta) + 42; // just typing here!\n";
        for (name, lang, text) in cases {
            let mut h = Highlighter::new();
            let mut syn = h.analyze(lang, text.clone(), None, None).unwrap();
            let mid = text.len() / 2;
            let at = mid + text[mid..].find('\n').unwrap() + 1;
            let mut text = text;
            let (mut times, mut bytes) = (Vec::new(), Vec::new());
            for (k, c) in typed.chars().enumerate() {
                text.insert(at + k, c);
                let t = std::time::Instant::now();
                syn = h.analyze(lang, text.clone(), Some(&syn), None).unwrap();
                times.push(t.elapsed().as_secs_f64() * 1e3);
                bytes.push(syn.rehighlighted().len());
            }
            times.sort_by(f64::total_cmp);
            bytes.sort_unstable();
            println!(
                "{name}: {} keys, median {:.2} ms, slowest {:.2} ms, highlighted median {} B, most {} B",
                times.len(),
                times[times.len() / 2],
                times[times.len() - 1],
                bytes[bytes.len() / 2],
                bytes[bytes.len() - 1]
            );
        }
    }

    /// Typing inside a large `<script>` or fenced block highlights the
    /// lines around the edit again, not the whole injected code (#685),
    /// with the colours of a fresh analysis.
    #[test]
    fn typing_in_large_injected_code_highlights_only_around_it() {
        let js: String = (0..600)
            .map(|i| format!("function f{i}(x) {{ return x + {i}; }} // note\n"))
            .collect();
        let cases = [
            (
                Lang::Html,
                format!("<html>\n<script>\n{js}</script>\n</html>\n"),
            ),
            (Lang::Markdown, format!("# T\n\n```js\n{js}```\n\nMore.\n")),
            (
                Lang::Php,
                format!("<?php\n$a = 1;\n?>\n<p><?= $a ?></p>\n<script>\n{js}</script>\n"),
            ),
        ];
        let mut h = Highlighter::new();
        let mut fresh = Highlighter::new();
        for (lang, text) in cases {
            let mut syn = h.analyze(lang, text.clone(), None, None).unwrap();
            let mut text = text;
            // In a name, in a comment, a new line, a space between words.
            for (find, at, typed) in [
                ("f300(", 2, "z"),
                ("// note\nfunction f301", 4, "d"),
                ("function f302", 0, "\n"),
                ("return x + 303", 6, " "),
            ] {
                let at = text.find(find).unwrap() + at;
                text.insert_str(at, typed);
                syn = h.analyze(lang, text.clone(), Some(&syn), None).unwrap();
                let new = fresh.analyze(lang, text.clone(), None, None).unwrap();
                assert!(
                    syn.spans() == new.spans(),
                    "{lang:?} {typed:?}: spans differ from fresh\n{}",
                    first_difference(syn.spans(), new.spans(), &text)
                );
                assert_eq!(syn.folds(), new.folds(), "{lang:?} {typed:?}: folds");
                let again = syn.rehighlighted().len();
                assert!(
                    again < 400,
                    "{lang:?} {typed:?}: {again} bytes highlighted again"
                );
            }
        }
        // Edits that change the injections themselves: the fence's
        // language, the script's `type`, two scripts merged into one.
        let half = js.len() / 2;
        let two = format!(
            "<html>\n<script>\n{}</script>\n<p>between</p>\n<script>\n{}</script>\n</html>\n",
            &js[..half],
            &js[half..]
        );
        let cases = [
            (
                Lang::Markdown,
                format!("# T\n\n```js\n{js}```\n\nMore.\n"),
                vec![("```js\n", "```py\n"), ("```py\n", "```rust\n")],
            ),
            (
                Lang::Html,
                format!("<html>\n<script>\n{js}</script>\n</html>\n"),
                vec![
                    ("<script>", "<script type=\"module\">"),
                    ("type=\"module\"", "type=\"text/plain\""),
                    ("<script type=\"text/plain\">", "<script>"),
                ],
            ),
            (
                Lang::Html,
                two,
                vec![("</script>\n<p>between</p>\n<script>\n", "")],
            ),
        ];
        for (lang, text, edits) in cases {
            let mut syn = h.analyze(lang, text.clone(), None, None).unwrap();
            let mut text = text;
            for (from, to) in edits {
                let at = text.find(from).unwrap();
                text.replace_range(at..at + from.len(), to);
                syn = h.analyze(lang, text.clone(), Some(&syn), None).unwrap();
                let new = fresh.analyze(lang, text.clone(), None, None).unwrap();
                assert!(
                    syn.spans() == new.spans(),
                    "{lang:?} {to:?}: spans differ from fresh\n{}",
                    first_difference(syn.spans(), new.spans(), &text)
                );
                assert_eq!(syn.folds(), new.folds(), "{lang:?} {to:?}: folds");
            }
        }
    }

    /// Small injected layers (Markdown's inline content per paragraph,
    /// fenced code) keep no syntax trees between analyses, and edits
    /// inside them, which parse them again from scratch, give the spans
    /// and folds of a fresh analysis (#576).
    #[test]
    fn small_injected_layers_keep_no_trees() {
        let mut text = String::new();
        for i in 0..40 {
            text.push_str(&format!(
                "# Head {i}\n\nSome *emphasis* and `code` {i}, a [link](x{i}).\n\n- item **{i}**\n\n```rust\nfn f{i}() {{}}\n```\n\n"
            ));
        }
        let mut h = Highlighter::new();
        let mut fresh = Highlighter::new();
        let mut syn = h.analyze(Lang::Markdown, text.clone(), None, None).unwrap();
        let (layers, without) = syn.top.as_ref().unwrap().tree_counts();
        assert!(layers > 150, "{layers} layers");
        assert_eq!(without, layers - 1, "only the top layer keeps its tree");
        // Edits inside paragraphs, a list item, a heading and code: open
        // and close emphasis, add and remove text, join two paragraphs.
        let edits: [(&str, &str); 7] = [
            (
                "Some *emphasis* and `code` 7",
                "Some **emphasis and `code` 7",
            ),
            ("- item **12**", "- item **12** more `x`"),
            ("# Head 20", "# Head *20*"),
            ("fn f30() {}", "fn f30() { let x = 1; }"),
            (
                "Some **emphasis and `code` 7",
                "Some *emphasis* and `code` 7",
            ),
            ("a [link](x3).\n\n- item", "a [link](x3).\n- item"),
            ("Some *emphasis* and `code` 39", "Some *emph"),
        ];
        for (from, to) in edits {
            let at = text.find(from).unwrap();
            text.replace_range(at..at + from.len(), to);
            syn = h
                .analyze(Lang::Markdown, text.clone(), Some(&syn), None)
                .unwrap();
            let new = fresh
                .analyze(Lang::Markdown, text.clone(), None, None)
                .unwrap();
            assert!(
                syn.spans() == new.spans(),
                "{to:?}: spans differ from fresh\n{}",
                first_difference(syn.spans(), new.spans(), &text)
            );
            assert_eq!(syn.folds(), new.folds(), "{to:?}: folds");
            assert_eq!(
                syn.top.as_ref().unwrap().fingerprint(text.as_bytes()),
                new.top.as_ref().unwrap().fingerprint(text.as_bytes()),
                "{to:?}: layers"
            );
            let (layers, without) = syn.top.as_ref().unwrap().tree_counts();
            assert_eq!(without, layers - 1, "{to:?}: trees dropped again");
        }
    }

    /// Spans as a highlight makes them: sorted, apart, none empty, no two
    /// adjacent of one style; up to `len` bytes.
    fn random_spans(rng: &mut Rng, len: usize) -> Vec<Span> {
        use crate::Style;
        let styles = [Style::Keyword, Style::String, Style::Comment];
        let mut out: Vec<Span> = Vec::new();
        let mut at = 0;
        while at < len {
            at += rng.below(3);
            let end = (at + 1 + rng.below(5)).min(len + 1);
            if at >= end || end > len {
                break;
            }
            let style = styles[rng.below(3)];
            match out.last() {
                Some(l) if l.style == style && l.range.end == at => {}
                _ => out.push(Span {
                    range: at..end,
                    style,
                }),
            }
            at = end;
        }
        out
    }

    /// The spans changed in place equal those of a new list, wherever the
    /// region and the edit fall: covering, touching or between spans, at
    /// either end, the region empty, the text growing or shrinking
    /// (#821).
    #[test]
    fn splice_in_place_equals_a_new_list() {
        let mut rng = Rng(0x821);
        for _ in 0..20_000 {
            let len = rng.below(40);
            let old = random_spans(&mut rng, len);
            // The edit, in old coordinates, and the region around it.
            let start = rng.below(len + 1);
            let old_end = start + rng.below(len - start + 1);
            let inserted = rng.below(6);
            let new_end = start + inserted;
            let new_len = len - (old_end - start) + inserted;
            let r_start = start - rng.below(start + 1);
            let r_end = (new_end + rng.below(new_len - new_end + 1)).min(new_len);
            let region = r_start..r_end;
            let fresh: Vec<Span> = random_spans(&mut rng, r_end - r_start)
                .into_iter()
                .map(|s| Span {
                    range: s.range.start + r_start..s.range.end + r_start,
                    style: s.style,
                })
                .collect();
            let edit = InputEdit {
                start_byte: start,
                old_end_byte: old_end,
                new_end_byte: new_end,
                start_position: Point::new(0, start),
                old_end_position: Point::new(0, old_end),
                new_end_position: Point::new(0, new_end),
            };
            let want = splice(&old, fresh.clone(), &region, &edit);
            let mut got = old.clone();
            splice_in_place(&mut got, fresh, &region, &edit);
            assert_eq!(got, want, "{old:?} {region:?} {edit:?}");
        }
    }

    /// Spans spliced in place keep about the capacity they need when the
    /// edit adds spans: no doubling of a large list (#824 review).
    #[test]
    fn splice_in_place_does_not_double_the_capacity() {
        let style = |i: usize| {
            if i.is_multiple_of(2) {
                crate::Style::Keyword
            } else {
                crate::Style::String
            }
        };
        let mut spans: Vec<Span> = (0..100_000)
            .map(|i| Span {
                range: i * 10..i * 10 + 5,
                style: style(i),
            })
            .collect();
        spans.shrink_to_fit();
        for k in 0..50 {
            // Eight spans typed into the gap after span 500 + k.
            let at = (500 + k) * 10 + 5;
            let fresh: Vec<Span> = (0..8)
                .map(|j| Span {
                    range: at + j * 2..at + j * 2 + 1,
                    style: style(j),
                })
                .collect();
            let edit = InputEdit {
                start_byte: at,
                old_end_byte: at,
                new_end_byte: at + 16,
                start_position: Point::new(0, at),
                old_end_position: Point::new(0, at),
                new_end_position: Point::new(0, at + 16),
            };
            let want = splice(&spans, fresh.clone(), &(at..at + 16), &edit);
            splice_in_place(&mut spans, fresh, &(at..at + 16), &edit);
            assert_eq!(spans, want);
            assert!(
                spans.capacity() <= spans.len() + spans.len() / 50,
                "{} spans, capacity {}",
                spans.len(),
                spans.capacity()
            );
        }
    }

    /// An analysis from a previous one whose spans it takes equals one
    /// from a borrowed previous one, in chunks or with trees, and leaves
    /// the previous one whole when cancelled (#821).
    #[test]
    fn analyze_from_equals_analyze() {
        for lang in [Lang::Markdown, Lang::Rust] {
            let mut h = Highlighter::new();
            h.set_markdown_chunks(0, 200, usize::MAX);
            let mut text = sample_seeded(lang, 1);
            let mut prev = h.analyze(lang, text.clone(), None, None).unwrap();
            assert_eq!(prev.is_chunked(), lang == Lang::Markdown);
            let mut rng = Rng(7);
            let (mut cancelled, mut exact) = (0, 0);
            for step in 0..40 {
                mutate(&mut rng, lang, &mut text);
                // Cancelled at once, as a newer key does in the worker:
                // the spans are given back, or the update was done and is
                // the result.
                let cancel = AtomicUsize::new(1);
                let before = prev.spans().to_vec();
                let got = match h.analyze_from(lang, text.clone(), Some(&mut prev), Some(&cancel)) {
                    Ok(got) => got,
                    Err(e) => {
                        assert_eq!(e, HighlightError::Cancelled);
                        cancelled += 1;
                        assert_eq!(prev.spans(), before, "{lang:?} {step}: cancelled");
                        let want = h.analyze(lang, text.clone(), Some(&prev), None).unwrap();
                        let got = h
                            .analyze_from(lang, text.clone(), Some(&mut prev), None)
                            .unwrap();
                        assert_eq!(got.spans(), want.spans(), "{lang:?} {step}");
                        assert_eq!(got.folds(), want.folds(), "{lang:?} {step}");
                        got
                    }
                };
                if !got.may_differ_from_fresh() {
                    exact += 1;
                    let fresh = h.analyze(lang, text.clone(), None, None).unwrap();
                    assert_eq!(got.spans(), fresh.spans(), "{lang:?} {step}: fresh");
                    assert_eq!(got.folds(), fresh.folds(), "{lang:?} {step}: fresh");
                }
                prev = got;
            }
            assert!(
                exact > 3,
                "{lang:?}: {exact} results compared with fresh ones"
            );
            assert!(cancelled > 0, "{lang:?}: no update was cancelled");
        }
    }

    #[test]
    fn incremental_equals_fresh_after_random_edits() {
        for (lang, c) in check_random_edits(2, 60, layers::DEEP) {
            // Not vacuous: many updates were checked and partial.
            assert!(c.partial >= 5, "{lang:?}: {c:?}");
        }
    }

    /// The same with every tree compared by `layers::cover_changes`, as
    /// trees nested deeper than `layers::DEEP` are (#692).
    #[test]
    fn incremental_equals_fresh_with_own_change_cover() {
        for (lang, c) in check_random_edits(2, 60, 0) {
            assert!(c.partial >= 5, "{lang:?}: {c:?}");
        }
    }

    /// With every tree compared by `layers::cover_changes`, results with
    /// syntax errors too have the colours of a full highlight of their
    /// layers: the cover holds every structural change, where Tree-sitter's
    /// changed ranges can miss some inside error nodes (#692).
    #[test]
    fn own_change_cover_is_exact_with_syntax_errors() {
        let mut h = Highlighter::new();
        h.set_deep(0);
        for (n, lang) in LANGS.into_iter().enumerate() {
            let mut errors = 0;
            for seed in 0..2u64 {
                let mut rng = Rng(0x5851_f42d_4c95_7f2d ^ ((n as u64 + 1) * 0x1000_0001 + seed));
                let mut text = sample(lang);
                let mut syn = h.analyze(lang, text.clone(), None, None).unwrap();
                for step in 0..40 {
                    mutate(&mut rng, lang, &mut text);
                    syn = h.analyze(lang, text.clone(), Some(&syn), None).unwrap();
                    if syn.is_chunked() || !syn.top.as_ref().unwrap().has_error(text.as_bytes()) {
                        continue;
                    }
                    errors += 1;
                    let full = full_highlight(&syn);
                    assert!(
                        syn.spans() == full.as_slice(),
                        "{lang:?} seed {seed} step {step}: spans differ from a full highlight\n{}",
                        first_difference(syn.spans(), &full, &text)
                    );
                }
            }
            // Not vacuous: random edits break the code often.
            assert!(errors >= 5, "{lang:?}: {errors} results with errors");
        }
    }

    /// A syntax error that nests a file 4 000 levels deep (an open `(`
    /// right before a function): the changes are found without
    /// Tree-sitter's changed ranges, only around the edit, with the colours
    /// of a full highlight (#692).
    #[test]
    fn a_deep_tree_is_compared_without_tree_sitter() {
        let body: String = (0..1500)
            .map(|i| {
                format!("function f{i}(x) {{ const s = `v${{x}}`; return s + {i}; }} // note {i}\n")
            })
            .collect();
        let mut text = format!("(function () {{\n{body}}})();\n");
        let at = text.find("function f500").unwrap();
        let mut h = Highlighter::new();
        let mut syn = h
            .analyze(Lang::JavaScript, text.clone(), None, None)
            .unwrap();
        let (mut was_deep, mut checked) = (false, 0);
        for (k, c) in "let typed = compute(alpha, beta".chars().enumerate() {
            text.insert(at + k, c);
            syn = h
                .analyze(Lang::JavaScript, text.clone(), Some(&syn), None)
                .unwrap();
            let tree = syn.top.as_ref().unwrap().tree.as_ref().unwrap();
            let now_deep = layers::deeper_than(tree, layers::DEEP);
            assert!(syn.may_differ_from_fresh(), "{c:?}: settled later");
            assert!(syn.spans() == full_highlight(&syn), "{c:?}: spans");
            // In a deep tree, typing a name changes it only there.
            if was_deep && now_deep && c.is_alphanumeric() {
                let again = syn.rehighlighted().len();
                assert!(again < 1000, "{c:?}: {again} bytes highlighted again");
                checked += 1;
            }
            was_deep = now_deep;
        }
        assert!(checked >= 4, "the error nests the file deeper than DEEP");
    }

    /// Typing `(` and 20 more characters before a function in 1 MiB of
    /// code (#692): the `(` stays open, and in JavaScript inside one
    /// function the error nests the rest of the file 14 000 levels deep.
    /// Prints the median, slowest and total time of the 21 keys:
    /// `cargo test --release -p text3-language bench_typing_after_open_paren
    /// -- --ignored --nocapture`.
    #[test]
    #[ignore = "benchmark; run in release"]
    fn bench_typing_after_open_paren() {
        type Unit = fn(usize) -> String;
        let cases: [(&str, Lang, Unit, &str, &str); 6] = [
            (
                "javascript, in one function",
                Lang::JavaScript,
                |i| {
                    format!(
                        "function f{i}(x) {{ const s = `v${{x}}`; return s + {i}; }} // note {i}\n"
                    )
                },
                "(function () {\n",
                "})();\n",
            ),
            (
                "javascript",
                Lang::JavaScript,
                |i| {
                    format!(
                        "function f{i}(x) {{ const s = `v${{x}}`; return s + {i}; }} // note {i}\n"
                    )
                },
                "",
                "",
            ),
            (
                "typescript",
                Lang::TypeScript,
                |i| {
                    format!(
                        "function f{i}(x: number): string {{ const s = `v${{x}}`; return s + {i}; }} // note {i}\n"
                    )
                },
                "(function () {\n",
                "})();\n",
            ),
            (
                "c",
                Lang::C,
                |i| {
                    format!(
                        "static int f{i}(int x) {{ int s = x * 2; return s + {i}; }} // note {i}\n"
                    )
                },
                "",
                "",
            ),
            (
                "rust",
                Lang::Rust,
                |i| format!("fn f{i}(x: u32) -> u32 {{ let s = x * 2; s + {i} }} // note {i}\n"),
                "",
                "",
            ),
            (
                "python",
                Lang::Python,
                |i| format!("def f{i}(x):\n    s = x * 2\n    return s + {i}  # note {i}\n"),
                "",
                "",
            ),
        ];
        for (name, lang, unit, head, tail) in cases {
            let mut body = String::new();
            let mut i = 0;
            while body.len() < 1 << 20 {
                body.push_str(&unit(i));
                i += 1;
            }
            let mut text = format!("{head}{body}{tail}");
            let mid = text.len() / 2;
            let at = mid + text[mid..].find('\n').unwrap() + 1;
            text.insert_str(at, "let typed = compute");
            let at = at + "let typed = compute".len();
            let mut h = Highlighter::new();
            let mut syn = h.analyze(lang, text.clone(), None, None).unwrap();
            let mut times = Vec::new();
            for (k, c) in "(alpha, beta, gamma, ".chars().enumerate() {
                text.insert(at + k, c);
                let t = std::time::Instant::now();
                syn = h.analyze(lang, text.clone(), Some(&syn), None).unwrap();
                times.push(t.elapsed().as_secs_f64() * 1e3);
            }
            let total: f64 = times.iter().sum();
            times.sort_by(f64::total_cmp);
            println!(
                "{name}: {} keys, median {:.0} ms, slowest {:.0} ms, total {:.0} ms",
                times.len(),
                times[times.len() / 2],
                times[times.len() - 1],
                total
            );
        }
    }

    /// The same with many more edits: `cargo test --release -p
    /// text3-language -- --ignored stress --nocapture`. Like the quick
    /// run, it fails on a tree unlike a fresh parse that is not a known
    /// [`Quirk`]; the known ones are counted (on 2026-12-04: JavaScript
    /// 81, Markdown 7, every other language 0).
    #[test]
    #[ignore = "slow; run in release"]
    fn stress_incremental_equals_fresh() {
        for (lang, c) in check_random_edits(20, 300, layers::DEEP) {
            eprintln!(
                "{lang:?}: {} checked ({} in chunks), {} partial, {} trees unlike a fresh parse (known quirks; {} with other colours or folds)",
                c.checked, c.chunked, c.partial, c.diverged, c.quirk_colours
            );
        }
    }

    /// [`stress_incremental_equals_fresh`] with every tree compared by
    /// `layers::cover_changes` (#692); runs with it.
    #[test]
    #[ignore = "slow; run in release"]
    fn stress_own_change_cover_equals_fresh() {
        for (lang, c) in check_random_edits(20, 300, 0) {
            eprintln!(
                "{lang:?} (own cover): {} checked, {} partial, {} trees unlike a fresh parse ({} with other colours or folds)",
                c.checked, c.partial, c.diverged, c.quirk_colours
            );
        }
    }

    /// Parse `a`, apply `edit` and parse `b` reusing the tree, with
    /// Tree-sitter alone: the incremental and the fresh tree of `b`.
    fn tree_sitter_only(
        lang: tree_sitter::Language,
        a: &str,
        edit: &InputEdit,
        b: &str,
    ) -> (String, String) {
        let mut p = Parser::new();
        p.set_language(&lang).unwrap();
        let mut old = p.parse(a, None).unwrap();
        old.edit(edit);
        let inc = p.parse(b, Some(&old)).unwrap();
        p.reset();
        let fresh = p.parse(b, None).unwrap();
        (inc.root_node().to_sexp(), fresh.root_node().to_sexp())
    }

    /// An insertion at `start` (byte, row, column) of `len` bytes
    /// ending at `end` (row, column).
    fn insertion(start: (usize, usize, usize), len: usize, end: (usize, usize)) -> InputEdit {
        let at = Point::new(start.1, start.2);
        InputEdit {
            start_byte: start.0,
            old_end_byte: start.0,
            new_end_byte: start.0 + len,
            start_position: at,
            old_end_position: at,
            new_end_position: Point::new(end.0, end.1),
        }
    }

    /// The minimised edits behind the known divergences (#594). Each one
    /// is Tree-sitter's own: its incremental parse alone, given the edit
    /// written out here, gives the same tree as ours, unlike its fresh
    /// parse, and [`known_quirk`] names it. When a grammar update makes
    /// the trees equal, this fails: drop the quirk so the stress test
    /// catches it coming back.
    #[test]
    fn known_quirks_come_from_tree_sitter_itself() {
        let js = Grammar::Lang(Lang::JavaScript);
        let cases = [
            (
                // A line comment after a declaration without a semicolon,
                // more code after it, a line inserted above (as in the
                // stress test's `const r26 = /a+b/g//;`).
                Lang::JavaScript,
                "const r = /a+b/g//;\nfunction f(x) {}\n",
                insertion((0, 0, 0), 1, (1, 0)),
                "\nconst r = /a+b/g//;\nfunction f(x) {}\n",
                js,
                Quirk::JsCommentPlacement,
            ),
            (
                // The same at the end of the file, without a newline.
                Lang::JavaScript,
                "const r=g//",
                insertion((0, 0, 0), 1, (1, 0)),
                "\nconst r=g//",
                js,
                Quirk::JsCommentPlacement,
            ),
            (
                // Emphasis after a space; a character typed after it.
                Lang::Markdown,
                " */*",
                insertion((4, 0, 4), 1, (0, 5)),
                " */*<",
                Grammar::MdInline,
                Quirk::MdEmphasis,
            ),
        ];
        let mut h = Highlighter::new();
        for (lang, a, edit, b, layer, quirk) in cases {
            let grammar = match layer {
                Grammar::MdInline => tree_sitter_md::INLINE_LANGUAGE.into(),
                _ => tree_sitter_javascript::LANGUAGE.into(),
            };
            let (ts_inc, ts_fresh) = tree_sitter_only(grammar, a, &edit, b);
            assert_ne!(
                ts_inc, ts_fresh,
                "{quirk:?}: fixed upstream? drop the quirk"
            );
            // Our edit is the one written out above.
            assert_eq!(input_edit(a, b, diff(a, b).unwrap()), edit, "{quirk:?}");
            let prev = h.analyze(lang, a.into(), None, None).unwrap();
            let syn = h.analyze(lang, b.into(), Some(&prev), None).unwrap();
            let fresh = h.analyze(lang, b.into(), None, None).unwrap();
            let inc = syn.top.as_ref().unwrap().fingerprint(b.as_bytes());
            let new = fresh.top.as_ref().unwrap().fingerprint(b.as_bytes());
            let ours = |fp: &[(Grammar, Vec<Range<usize>>, String)]| {
                fp.iter().find(|l| l.0 == layer).unwrap().2.clone()
            };
            if layer == Grammar::MdInline {
                // Small inline layers keep no trees between analyses and
                // are parsed again from scratch when an edit reaches them
                // (#576): Tree-sitter's quirk does not reach ours.
                assert_eq!(ours(&inc), ts_fresh, "{quirk:?}: ours is the fresh tree");
                assert_eq!(inc, new, "{quirk:?}: no difference left");
                continue;
            }
            assert_eq!(ours(&inc), ts_inc, "{quirk:?}: ours is Tree-sitter's");
            assert_eq!(ours(&new), ts_fresh, "{quirk:?}");
            assert_eq!(known_quirk(&inc, &new), Some(quirk));
            if quirk == Quirk::JsCommentPlacement {
                assert_eq!(syn.spans(), fresh.spans(), "{quirk:?}: same colours");
                assert_eq!(syn.folds(), fresh.folds(), "{quirk:?}");
            }
        }
    }

    /// The `html_comment` quirk needs a chain of edits; its reproduction
    /// is the recorded chain (#577 review): Tree-sitter alone, updating
    /// from the first version's fresh tree, keeps the `<!--` line as an
    /// `html_comment` where a fresh parse of the last one finds an
    /// `ERROR`, and our analysis does the same.
    #[test]
    fn js_html_comment_comes_from_tree_sitter_itself() {
        let all = include_str!("testdata/js_html_comment_chain.txt");
        let texts: Vec<&str> = all.split("\n~~~~ next version ~~~~\n").collect();
        assert_eq!(texts.len(), 3);
        let js: tree_sitter::Language = tree_sitter_javascript::LANGUAGE.into();
        let mut p = Parser::new();
        p.set_language(&js).unwrap();
        let mut tree = p.parse(texts[0], None).unwrap();
        let mut h = Highlighter::new();
        let mut syn = h
            .analyze(Lang::JavaScript, texts[0].into(), None, None)
            .unwrap();
        for w in texts.windows(2) {
            tree.edit(&input_edit(w[0], w[1], diff(w[0], w[1]).unwrap()));
            tree = p.parse(w[1], Some(&tree)).unwrap();
            syn = h
                .analyze(Lang::JavaScript, w[1].into(), Some(&syn), None)
                .unwrap();
        }
        let last = texts[2];
        p.reset();
        let ts_fresh = p.parse(last, None).unwrap().root_node().to_sexp();
        let ts_inc = tree.root_node().to_sexp();
        assert_ne!(ts_inc, ts_fresh, "fixed upstream? drop the quirk");
        let fresh = h
            .analyze(Lang::JavaScript, last.into(), None, None)
            .unwrap();
        let inc = syn.top.as_ref().unwrap().fingerprint(last.as_bytes());
        let new = fresh.top.as_ref().unwrap().fingerprint(last.as_bytes());
        assert_eq!(inc[0].2, ts_inc, "ours is Tree-sitter's");
        assert_eq!(new[0].2, ts_fresh);
        assert_eq!(known_quirk(&inc, &new), Some(Quirk::JsHtmlComment));
        // JavaScript results are always settled.
        assert!(syn.may_differ_from_fresh());
    }

    /// The quirks behind #626, minimised from the release stress test's
    /// cases: each needs a syntax error that a later edit fixes. With
    /// Tree-sitter alone, given the edits written out here (so our edit
    /// bookkeeping is not involved), the tree after the fix has other node
    /// bounds (PowerShell, Diff) or another comment placement (Tsx) than a
    /// fresh parse; our analysis gives Tree-sitter's tree and is settled
    /// because a layer had an error since its last fresh parse.
    #[test]
    fn issue_626_quirks_come_from_tree_sitter_itself() {
        let insert = |at: usize, s: &str| InputEdit {
            start_byte: at,
            old_end_byte: at,
            new_end_byte: at + s.len(),
            start_position: Point::new(0, at),
            old_end_position: Point::new(0, at),
            new_end_position: Point::new(0, at + s.len()),
        };
        let cases: [(Lang, &[&str], Vec<InputEdit>, Quirk); 3] = [
            (
                // The backtick (an error) replaced by `""}}`, a line break
                // and `{f(`: `-eq`
                // takes the space before it (21..25 instead of 22..25),
                // and that space has the operator's colour.
                Lang::PowerShell,
                &[
                    "{('')\nf(x){`$x -eq\"\"){\"\"}()}",
                    "{('')\nf(x){\"\"}}\n{f($x -eq\"\"){\"\"}()}",
                ],
                vec![InputEdit {
                    start_byte: 11,
                    old_end_byte: 12,
                    new_end_byte: 19,
                    start_position: Point::new(1, 5),
                    old_end_position: Point::new(1, 6),
                    new_end_position: Point::new(2, 3),
                }],
                Quirk::NodeExtent,
            ),
            (
                // A hunk header completed: `location` leaves out the space
                // after `@@` (0..8 instead of 0..9).
                Lang::Diff,
                &["@@1@@ ", "@@-3+1@@ "],
                vec![insert(2, "-3+")],
                Quirk::NodeExtent,
            ),
            (
                // A line being typed (`<o`, then `<`) replaced by a
                // function: the second `//` comment stays in the first
                // function's body instead of the program. Like
                // JavaScript's comment placement (#594), but only after an
                // error.
                Lang::Tsx,
                &[
                    "function A(){return</>}//\n//\n<o",
                    "function A(){return</>}//\n//\n<",
                    "function A(){return</>}//\n//\nexport function A(){</>}//",
                ],
                vec![
                    InputEdit {
                        start_byte: 30,
                        old_end_byte: 31,
                        new_end_byte: 30,
                        start_position: Point::new(2, 1),
                        old_end_position: Point::new(2, 2),
                        new_end_position: Point::new(2, 1),
                    },
                    InputEdit {
                        start_byte: 29,
                        old_end_byte: 30,
                        new_end_byte: 55,
                        start_position: Point::new(2, 0),
                        old_end_position: Point::new(2, 1),
                        new_end_position: Point::new(2, 26),
                    },
                ],
                Quirk::JsCommentPlacement,
            ),
        ];
        let ranged = |t: &tree_sitter::Tree| {
            let mut out = Vec::new();
            layers::ranged_nodes(t.root_node(), &mut out);
            out
        };
        for (lang, texts, edits, quirk) in cases {
            let (language, _) = lang.grammar().unwrap();
            let mut p = Parser::new();
            p.set_language(&language).unwrap();
            let mut tree = p.parse(texts[0], None).unwrap();
            assert!(tree.root_node().has_error(), "{lang:?}: starts broken");
            let mut h = Highlighter::new();
            let mut syn = h.analyze(lang, texts[0].into(), None, None).unwrap();
            for (w, edit) in texts.windows(2).zip(&edits) {
                // Our edit is the one written out above.
                assert_eq!(&input_edit(w[0], w[1], diff(w[0], w[1]).unwrap()), edit);
                tree.edit(edit);
                tree = p.parse(w[1], Some(&tree)).unwrap();
                syn = h.analyze(lang, w[1].into(), Some(&syn), None).unwrap();
            }
            let last = texts[texts.len() - 1];
            p.reset();
            let ts_fresh = p.parse(last, None).unwrap();
            assert!(
                !tree.root_node().has_error() && !ts_fresh.root_node().has_error(),
                "{lang:?}: fixed"
            );
            assert_ne!(
                ranged(&tree),
                ranged(&ts_fresh),
                "{lang:?}: fixed upstream? drop the quirk"
            );
            let fresh = h.analyze(lang, last.into(), None, None).unwrap();
            let src = last.as_bytes();
            let ours = syn.top.as_ref().unwrap().ranged_dump(src);
            assert_eq!(ours[0].1, ranged(&tree), "{lang:?}: ours is Tree-sitter's");
            let named = (
                syn.top.as_ref().unwrap().fingerprint(src),
                fresh.top.as_ref().unwrap().fingerprint(src),
            );
            let found = known_quirk(&named.0, &named.1).or_else(|| {
                extent_quirk(&ours, &fresh.top.as_ref().unwrap().ranged_dump(src), src)
            });
            assert_eq!(found, Some(quirk), "{lang:?}");
            assert!(
                syn.spans() != fresh.spans() || syn.folds() != fresh.folds(),
                "{lang:?}: colours or folds differ"
            );
            assert!(syn.may_differ_from_fresh(), "{lang:?}: settled");
        }
    }

    /// An edit that changes a pattern's match from a node before the
    /// changed range: in R, `f <- function(…)` colours `f` as a function;
    /// typing into `function` (the right-hand side on the next line, the
    /// changed range reaching over several statements) must take that
    /// colour away (#626).
    #[test]
    fn a_change_reaching_over_statements_rehighlights_their_start() {
        let a = "x <- 1\nf25 <- \n    function(x = 1) {\n  x\n}\ny <- 2\n";
        let b = a.replacen("function", "funcztion", 1);
        let mut h = Highlighter::new();
        let prev = h.analyze(Lang::R, a.into(), None, None).unwrap();
        let syn = h.analyze(Lang::R, b.clone(), Some(&prev), None).unwrap();
        let fresh = h.analyze(Lang::R, b.clone(), None, None).unwrap();
        assert!(
            syn.spans() == fresh.spans(),
            "{}",
            first_difference(syn.spans(), fresh.spans(), &b)
        );
    }

    /// Only a difference of that kind is a known quirk.
    #[test]
    fn other_differences_are_not_known_quirks() {
        let js = |s: &str| {
            vec![(
                Grammar::Lang(Lang::JavaScript),
                std::iter::once(0..9).collect(),
                s.to_owned(),
            )]
        };
        let a = js("(program (expression_statement (identifier)) (comment))");
        let b = js("(program (expression_statement (identifier) (comment)))");
        assert_eq!(known_quirk(&a, &b), Some(Quirk::JsCommentPlacement));
        let c = js("(program (expression_statement (number)) (comment))");
        assert_eq!(known_quirk(&a, &c), None, "another node");
        let md = |s: &str| {
            vec![(
                Grammar::MdInline,
                std::iter::once(0..9).collect(),
                s.to_owned(),
            )]
        };
        let e = md("(inline (emphasis (emphasis_delimiter) (code_span)))");
        assert_eq!(
            known_quirk(&md("(inline (code_span))"), &e),
            Some(Quirk::MdEmphasis)
        );
        assert_eq!(known_quirk(&md("(inline)"), &e), None, "lost the code span");
        let moved = vec![(
            Grammar::MdInline,
            std::iter::once(1..9).collect(),
            "(inline)".to_owned(),
        )];
        assert_eq!(known_quirk(&md("(inline)"), &moved), None, "other ranges");
        assert_eq!(
            known_quirk(&e, &md("(inline (code_span))")),
            None,
            "emphasis added, not lost"
        );
        let two = |x: &str| [md(x), md(x)].concat();
        assert_eq!(
            known_quirk(&two("(inline (code_span))"), &two(&e[0].2)),
            None,
            "two inline layers at once"
        );
        let d = js("(program (expression_statement (identifier) (comment) (comment)))");
        assert_eq!(known_quirk(&a, &d), None, "a comment more");
        assert_eq!(known_quirk(&a, &md("(inline)")), None, "other grammar");
        // Node bounds: only whitespace between the two bounds of a node.
        let ps = |op: (usize, usize)| {
            vec![(
                Grammar::Lang(Lang::PowerShell),
                vec![("program".to_owned(), 0, 9), ("op".to_owned(), op.0, op.1)],
            )]
        };
        let src = b"$x -eq 1;";
        assert_eq!(
            extent_quirk(&ps((2, 6)), &ps((3, 6)), src),
            Some(Quirk::NodeExtent),
            "the space before `-eq`"
        );
        assert_eq!(
            extent_quirk(&ps((3, 6)), &ps((4, 6)), src),
            None,
            "a bound moved over `-`, not a space"
        );
        assert_eq!(
            extent_quirk(&ps((3, 6)), &ps((3, 8)), src),
            None,
            "the end moved over ` 1`"
        );
    }

    /// At most 2,000 bytes of `s`, for a failure message.
    fn trim(s: &str) -> &str {
        &s[..char_boundary(s, 2000)]
    }

    fn first_difference(a: &[Span], b: &[Span], text: &str) -> String {
        let i = a
            .iter()
            .zip(b)
            .position(|(x, y)| x != y)
            .unwrap_or(a.len().min(b.len()));
        let show = |s: Option<&Span>| {
            s.map(|s| {
                format!(
                    "{:?} {:?} {:?}",
                    s.range,
                    s.style,
                    text.get(s.range.clone())
                )
            })
        };
        format!(
            "incremental {:?}\nfresh       {:?}",
            show(a.get(i)),
            show(b.get(i))
        )
    }

    #[test]
    fn fresh_analysis_matches_tree_sitter_highlight_for_every_language() {
        let mut h = Highlighter::new();
        // Lexed languages have no Tree-sitter reference (lexer tests).
        for lang in Lang::ALL.into_iter().filter(|l| l.lexer().is_none()) {
            let text = sample(lang);
            let syn = h.analyze(lang, text.clone(), None, None).unwrap();
            let spans = Highlighter::new().reference(lang, text.as_bytes());
            assert!(
                syn.spans() == spans.as_slice(),
                "{lang:?}\n{}",
                first_difference(syn.spans(), &spans, &text)
            );
        }
    }

    #[test]
    fn small_edit_rehighlights_only_nearby_lines() {
        let mut h = Highlighter::new();
        let mut text = sample(Lang::Rust);
        let syn = h.analyze(Lang::Rust, text.clone(), None, None).unwrap();
        let at = text.find("q5").unwrap();
        text.insert(at, 'z');
        let next = h
            .analyze(Lang::Rust, text.clone(), Some(&syn), None)
            .unwrap();
        let r = next.rehighlighted();
        assert!(r.contains(&at) && r.len() < 400, "{r:?}");
        // Unchanged text: nothing to do.
        let same = h
            .analyze(Lang::Rust, text.clone(), Some(&next), None)
            .unwrap();
        assert_eq!(same.rehighlighted(), 0..0);
        assert_eq!(same.spans(), next.spans());
        // Another language: analysed from scratch.
        let other = h.analyze(Lang::C, text.clone(), Some(&next), None).unwrap();
        assert_eq!(other.rehighlighted(), 0..text.len());
    }

    #[test]
    fn cancelled_update_leaves_previous_state_usable() {
        let mut h = Highlighter::new();
        let text = sample(Lang::Rust).repeat(20);
        let syn = h.analyze(Lang::Rust, text.clone(), None, None).unwrap();
        let flag = AtomicUsize::new(1);
        let edited = format!("{text}fn tail() {{}}\n");
        assert_eq!(
            h.analyze(Lang::Rust, edited.clone(), Some(&syn), Some(&flag))
                .unwrap_err(),
            HighlightError::Cancelled
        );
        let next = h
            .analyze(Lang::Rust, edited.clone(), Some(&syn), None)
            .unwrap();
        let spans = h.highlight(Lang::Rust, edited.as_bytes(), None).unwrap();
        assert_eq!(next.spans(), spans.as_slice());
    }

    #[test]
    fn diff_finds_one_edit_on_char_boundaries() {
        assert_eq!(diff("abc", "abc"), None);
        assert_eq!(diff("abc", "abxc"), Some((2, 2, 3)));
        assert_eq!(diff("abc", "ac"), Some((1, 2, 1)));
        assert_eq!(diff("", "x"), Some((0, 0, 1)));
        // "ä" and "ö" share their first byte; the edit covers whole chars.
        assert_eq!(diff("aä", "aö"), Some((1, 3, 3)));
        let long = "x".repeat(1000);
        assert_eq!(
            diff(&format!("{long}a{long}"), &format!("{long}{long}")),
            Some((1000, 1001, 1000))
        );
        let e = input_edit(
            "a\nb\nc",
            "a\nbX\n\nc",
            diff("a\nb\nc", "a\nbX\n\nc").unwrap(),
        );
        assert_eq!(e.start_position, Point::new(1, 1));
        assert_eq!(e.old_end_position, Point::new(1, 1));
        assert_eq!(e.new_end_position, Point::new(2, 0));
    }
}
