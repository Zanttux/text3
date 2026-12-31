//! Multi-cursor selections and the editing commands that act on them.
//!
//! Selections belong to a view, not the document, so two views of one
//! document can have different cursors. Commands produce a [`Transaction`]
//! plus the resulting selections; the caller applies both.

use std::ops::Range;
use std::sync::atomic::{AtomicBool, Ordering};

use ropey::{Rope, RopeSlice};

use crate::grapheme;
use crate::transaction::{Change, Transaction};

/// Logical (line, column) of a char offset. Each grapheme occupies one
/// column; tabs advance to the next tab stop. Line endings have no width.
pub fn logical_position(rope: &Rope, at: usize, tab_width: usize) -> (usize, usize) {
    let at = at.min(rope.len_chars());
    let line = rope.char_to_line(at);
    let end = at.min(line_content_end(rope, line));
    let mut pos = rope.line_to_char(line);
    let mut col = 0;
    while pos < end {
        let next = grapheme::next_boundary(rope, pos);
        if next > end {
            break;
        }
        col += if rope.char(pos) == '\t' {
            tab_width.max(1) - col % tab_width.max(1)
        } else {
            1
        };
        pos = next;
    }
    (line, col)
}

/// Rectangular selections in char indices, ordered from anchor line to head
/// line (the last pair is the primary caret). Columns use graphemes and tab
/// stops, as in [`logical_position`]. A column inside a tab snaps to its start;
/// short lines clamp before their line ending, without inserting virtual space.
/// Horizontal direction is preserved in each (anchor, head) pair.
pub fn rectangular_selections(
    rope: &Rope,
    anchor: (usize, usize),
    head: (usize, usize),
    tab_width: usize,
) -> Vec<(usize, usize)> {
    let last = rope.len_lines() - 1;
    let (a, h) = (anchor.0.min(last), head.0.min(last));
    let tab = tab_width.max(1);
    let at_column = |line, goal| {
        let mut at = rope.line_to_char(line);
        let end = line_content_end(rope, line);
        let mut col = 0;
        while at < end && col < goal {
            let width = if rope.char(at) == '\t' {
                tab - col % tab
            } else {
                1
            };
            if width > goal - col {
                break;
            }
            col += width;
            at = grapheme::next_boundary(rope, at);
        }
        at
    };
    let mut pairs: Vec<_> = (a.min(h)..=a.max(h))
        .map(|line| (at_column(line, anchor.1), at_column(line, head.1)))
        .collect();
    if h < a {
        pairs.reverse();
    }
    pairs
}

/// A selection from `anchor` to `head` (the caret), in char indices.
/// `anchor == head` is a plain cursor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Selection {
    pub anchor: usize,
    pub head: usize,
}

impl Selection {
    pub fn cursor(at: usize) -> Self {
        Self {
            anchor: at,
            head: at,
        }
    }

    pub fn new(anchor: usize, head: usize) -> Self {
        Self { anchor, head }
    }

    pub fn range(&self) -> Range<usize> {
        self.anchor.min(self.head)..self.anchor.max(self.head)
    }

    pub fn is_empty(&self) -> bool {
        self.anchor == self.head
    }
}

/// A non-empty, sorted set of non-overlapping selections.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Selections {
    items: Vec<Selection>,
    primary: usize,
}

impl Selections {
    /// Where the primary selection is in document order.
    pub fn primary_index(&self) -> usize {
        self.primary
    }

    pub fn single(sel: Selection) -> Self {
        Self {
            items: vec![sel],
            primary: 0,
        }
    }

    /// Build from arbitrary selections: clamps to `len`, sorts, merges
    /// overlaps. `primary` indexes the input; an empty input yields a
    /// cursor at 0.
    pub fn new(items: Vec<Selection>, primary: usize, len: usize) -> Self {
        if items.is_empty() {
            return Self::single(Selection::cursor(0));
        }
        let primary_sel = items.get(primary).copied().unwrap_or(items[0]);
        let mut items: Vec<Selection> = items
            .into_iter()
            .map(|s| Selection::new(s.anchor.min(len), s.head.min(len)))
            .collect();
        items.sort_by_key(|s| (s.range().start, s.range().end));
        let mut merged: Vec<Selection> = Vec::with_capacity(items.len());
        for s in items {
            match merged.last_mut() {
                // Overlapping, or two cursors at the same spot.
                Some(last) if s.range().start < last.range().end || (s.range() == last.range()) => {
                    let r = last.range().start..last.range().end.max(s.range().end);
                    let forward = last.head >= last.anchor;
                    *last = if forward {
                        Selection::new(r.start, r.end)
                    } else {
                        Selection::new(r.end, r.start)
                    };
                }
                _ => merged.push(s),
            }
        }
        let p = primary_sel.anchor.min(len);
        let primary = merged
            .iter()
            .position(|s| s.range().contains(&p) || s.range().end == p)
            .unwrap_or(0);
        Self {
            items: merged,
            primary,
        }
    }

    pub fn iter(&self) -> impl Iterator<Item = &Selection> {
        self.items.iter()
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        false
    }

    pub fn primary(&self) -> Selection {
        self.items[self.primary]
    }
}

/// The most cursors [`all_occurrences`] and [`line_end_cursors`] make.
pub const MAX_CURSORS: usize = 10_000;

/// Every occurrence of the text `keep` selects, without overlaps, `keep`
/// itself staying the primary; `None` when there are more than
/// [`MAX_CURSORS`].
pub fn all_occurrences(rope: &Rope, keep: Selection) -> Option<Selections> {
    let ranges = crate::search::occurrences(rope, keep.range(), MAX_CURSORS)?;
    let primary = ranges.partition_point(|r| r.start < keep.range().start);
    let mut items: Vec<Selection> = ranges
        .into_iter()
        .map(|r| Selection::new(r.start, r.end))
        .collect();
    items[primary] = keep;
    // Already sorted and apart. [`Selections::new`] would take a match
    // that ends where the primary begins for the primary.
    Some(Selections { items, primary })
}

/// A cursor at the end of each line the selections touch; `None` when
/// that is more than [`MAX_CURSORS`].
pub fn line_end_cursors(rope: &Rope, sels: &Selections) -> Option<Selections> {
    let mut items: Vec<Selection> = Vec::new();
    let mut primary = 0;
    // The first line without its cursor.
    let mut next = 0;
    for (i, s) in sels.iter().enumerate() {
        let r = s.range();
        let first = rope.char_to_line(r.start);
        let mut last = rope.char_to_line(r.end);
        // A selection that ends at column 0 leaves that line out.
        if last > first && r.end == rope.line_to_char(last) {
            last -= 1;
        }
        let from = first.max(next);
        if items.len() + (last + 1).saturating_sub(from) > MAX_CURSORS {
            return None;
        }
        items.extend((from..=last).map(|l| Selection::cursor(line_content_end(rope, l))));
        next = next.max(last + 1);
        if i == sels.primary {
            // The primary stays on its head's line. The lines from
            // `first` to `next` are the last ones pushed.
            let line = rope.char_to_line(s.head).min(last);
            primary = items.len() - (next - line);
        }
    }
    Some(Selections { items, primary })
}

/// Replace every selection with `text`; carets land after the insertion.
pub fn insert(sels: &Selections, text: &str) -> (Transaction, Selections) {
    replace_each(sels, |s| (s.range(), text.to_owned()))
}

/// Put `open` before and `close` after each selection, which stays selected;
/// a cursor ends up between them.
pub fn surround(sels: &Selections, open: char, close: char) -> (Transaction, Selections) {
    let all: Vec<Selection> = sels.iter().copied().collect();
    let mut tx = Transaction::new();
    for s in all.iter().rev() {
        let r = s.range();
        tx.push(Change::insert(r.end, close));
        tx.push(Change::insert(r.start, open));
    }
    let moved = all.iter().enumerate().map(|(k, s)| {
        let by = 2 * k + 1;
        Selection::new(s.anchor + by, s.head + by)
    });
    (
        tx,
        Selections::new(moved.collect(), sels.primary, usize::MAX),
    )
}

/// Replace selection `k` (in document order) with `texts[k]`; selections
/// beyond the texts get the last one (Insert Text or Numbers).
pub fn insert_each(sels: &Selections, texts: &[String]) -> (Transaction, Selections) {
    let mut k = 0;
    replace_each(sels, |s| {
        let text = texts.get(k).or(texts.last()).cloned().unwrap_or_default();
        k += 1;
        (s.range(), text)
    })
}

/// Enter: replace each selection with `newline` followed by the leading
/// whitespace of its line (up to the selection start), so the new line keeps
/// the indentation.
pub fn newline_indented(
    rope: &Rope,
    sels: &Selections,
    newline: &str,
) -> (Transaction, Selections) {
    replace_each(sels, |s| {
        let start = s.range().start;
        let line = rope.char_to_line(start);
        let line_start = rope.line_to_char(line);
        let indent: String = rope
            .slice(line_start..start)
            .chars()
            .take_while(|c| *c == ' ' || *c == '\t')
            .collect();
        (s.range(), format!("{newline}{indent}"))
    })
}

const BRACKETS: [(char, char); 3] = [('(', ')'), ('[', ']'), ('{', '}')];

/// The kind of a bracket character and whether it opens.
fn bracket(c: char) -> Option<(usize, bool)> {
    BRACKETS
        .iter()
        .enumerate()
        .find_map(|(kind, &(open, close))| (c == open || c == close).then_some((kind, c == open)))
}

/// The bracket a command and the highlight start from: the one after the
/// caret at `pos`, else the one before it.
fn bracket_at(rope: &Rope, pos: usize) -> Option<usize> {
    [Some(pos), pos.checked_sub(1)]
        .into_iter()
        .flatten()
        .find(|&i| i < rope.len_chars() && bracket(rope.char(i)).is_some())
}

/// Characters a bracket search may still look at.
struct Budget<'a> {
    left: usize,
    cancelled: Option<&'a AtomicBool>,
}

impl Budget<'_> {
    fn spend(&mut self) -> Result<(), BracketStop> {
        let asked_to_stop = |c: &AtomicBool| c.load(Ordering::Relaxed);
        if self.left == 0
            || (self.left.is_multiple_of(4096) && self.cancelled.is_some_and(asked_to_stop))
        {
            return Err(BracketStop::Limit);
        }
        self.left -= 1;
        Ok(())
    }
}

/// The first bracket of `kind` at or after `from` that closes one opened
/// before `from`; `None` when the text has none.
fn closer_after(
    rope: &Rope,
    from: usize,
    kind: usize,
    budget: &mut Budget,
) -> Result<Option<usize>, BracketStop> {
    let (open, close) = BRACKETS[kind];
    let mut depth = 0usize;
    for (offset, ch) in rope.chars_at(from).enumerate() {
        budget.spend()?;
        if ch == open {
            depth += 1;
        } else if ch == close {
            if depth == 0 {
                return Ok(Some(from + offset));
            }
            depth -= 1;
        }
    }
    Ok(None)
}

/// The partner of the bracket at `at`: only brackets of its own kind
/// count, and strings and comments are not told apart from other text.
fn partner(rope: &Rope, at: usize, budget: &mut Budget) -> Result<Option<usize>, BracketStop> {
    let Some((kind, opens)) = bracket(rope.char(at)) else {
        return Ok(None);
    };
    budget.spend()?;
    if opens {
        return closer_after(rope, at + 1, kind, budget);
    }
    let (open, close) = BRACKETS[kind];
    let mut depth = 0usize;
    let mut chars = rope.chars_at(at);
    let mut i = at;
    while let Some(ch) = chars.prev() {
        budget.spend()?;
        i -= 1;
        if ch == close {
            depth += 1;
        } else if ch == open {
            if depth == 0 {
                return Ok(Some(i));
            }
            depth -= 1;
        }
    }
    Ok(None)
}

/// The bracket matching the one at or just before `pos` (`()[]{}`), as
/// (this bracket, its match) char indices. Naive about strings and
/// comments; gives up after `limit` chars.
pub fn matching_bracket(rope: &Rope, pos: usize, limit: usize) -> Option<(usize, usize)> {
    let at = bracket_at(rope, pos)?;
    let mut budget = Budget {
        left: limit,
        cancelled: None,
    };
    let other = partner(rope, at, &mut budget).ok()??;
    Some((at, other))
}

/// A bracket pair found for a caret.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BracketPair {
    pub open: usize,
    pub close: usize,
    /// The bracket the caret goes before: the partner of the one next to
    /// it, or the closing one of the pair around it.
    pub to: usize,
}

/// Why [`bracket_pairs`] found nothing to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BracketStop {
    /// A caret has no matching bracket.
    NoPair,
    /// The search looked at `limit` characters, or was cancelled.
    Limit,
}

/// The pair around a caret with no bracket next to it: the nearest opening
/// bracket before it whose closing one comes after it. An opening bracket
/// that is never closed is not a pair and is passed over.
fn pair_around(rope: &Rope, caret: usize, budget: &mut Budget) -> Result<BracketPair, BracketStop> {
    let mut depth = [0usize; 3];
    // Kinds with nothing left to close them after the caret.
    let mut unclosed = [false; 3];
    let mut chars = rope.chars_at(caret);
    let mut i = caret;
    while let Some(ch) = chars.prev() {
        budget.spend()?;
        i -= 1;
        let Some((kind, opens)) = bracket(ch) else {
            continue;
        };
        if !opens {
            depth[kind] += 1;
        } else if depth[kind] > 0 {
            depth[kind] -= 1;
        } else if !unclosed[kind] {
            if let Some(close) = closer_after(rope, caret, kind, budget)? {
                return Ok(BracketPair {
                    open: i,
                    close,
                    to: close,
                });
            }
            unclosed[kind] = true;
            if unclosed == [true; 3] {
                break;
            }
        }
    }
    Err(BracketStop::NoPair)
}

/// The bracket pair of every caret, or why there is none: one caret without
/// a pair leaves them all without. Looks at `limit` characters at most, all
/// carets together, and takes what it looked at off `limit`. The bracket next to a caret is chosen and matched as by
/// [`matching_bracket`], which the highlight uses.
pub fn bracket_pairs(
    rope: &Rope,
    carets: &[usize],
    limit: &mut usize,
    cancelled: &AtomicBool,
) -> Result<Vec<BracketPair>, BracketStop> {
    let mut budget = Budget {
        left: *limit,
        cancelled: Some(cancelled),
    };
    let found = carets
        .iter()
        .map(|&caret| {
            let caret = caret.min(rope.len_chars());
            let Some(at) = bracket_at(rope, caret) else {
                return pair_around(rope, caret, &mut budget);
            };
            let to = partner(rope, at, &mut budget)?.ok_or(BracketStop::NoPair)?;
            Ok(BracketPair {
                open: at.min(to),
                close: at.max(to),
                to,
            })
        })
        .collect();
    *limit = budget.left;
    found
}

/// Backspace: delete each selection, or the grapheme before each cursor.
pub fn delete_backward(rope: &Rope, sels: &Selections) -> (Transaction, Selections) {
    replace_each(sels, |s| {
        if s.is_empty() {
            (grapheme::prev_boundary(rope, s.head)..s.head, String::new())
        } else {
            (s.range(), String::new())
        }
    })
}

/// Delete: delete each selection, or the grapheme after each cursor.
pub fn delete_forward(rope: &Rope, sels: &Selections) -> (Transaction, Selections) {
    replace_each(sels, |s| {
        if s.is_empty() {
            (s.head..grapheme::next_boundary(rope, s.head), String::new())
        } else {
            (s.range(), String::new())
        }
    })
}

/// Move each caret one grapheme. With `extend`, keep anchors (Shift+Arrow);
/// without, a non-empty selection collapses to its edge in that direction.
pub fn move_horizontal(rope: &Rope, sels: &Selections, forward: bool, extend: bool) -> Selections {
    let moved = sels
        .iter()
        .map(|s| {
            if !extend && !s.is_empty() {
                let r = s.range();
                return Selection::cursor(if forward { r.end } else { r.start });
            }
            let head = if forward {
                grapheme::next_boundary(rope, s.head)
            } else {
                grapheme::prev_boundary(rope, s.head)
            };
            if extend {
                Selection::new(s.anchor, head)
            } else {
                Selection::cursor(head)
            }
        })
        .collect();
    Selections::new(moved, sels.primary, rope.len_chars())
}

/// Char index where `line`'s content ends, before its line break.
pub fn line_content_end(rope: &Rope, line: usize) -> usize {
    let start = rope.line_to_char(line);
    let slice = rope.line(line);
    let mut len = slice.len_chars();
    // Strip CRLF as a unit, or any single break char ropey recognises.
    if len >= 2 && slice.char(len - 2) == '\r' && slice.char(len - 1) == '\n' {
        len -= 2;
    } else if len >= 1
        && matches!(
            slice.char(len - 1),
            '\n' | '\r' | '\u{0B}' | '\u{0C}' | '\u{85}' | '\u{2028}' | '\u{2029}'
        )
    {
        len -= 1;
    }
    start + len
}

/// Where a line starts, where its content ends (before the line break) and
/// where the next line starts, in chars.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LineSpan {
    pub start: usize,
    pub content_end: usize,
    pub end: usize,
}

impl LineSpan {
    /// The span of a line starting at char `start` with `text` (its line
    /// break included).
    fn of(start: usize, text: RopeSlice) -> Self {
        let len = text.len_chars();
        let last = (len >= 1).then(|| text.char(len - 1));
        // Strip CRLF as a unit, or any single break char ropey recognises,
        // as `line_content_end` does.
        let content = if len >= 2 && last == Some('\n') && text.char(len - 2) == '\r' {
            len - 2
        } else if last.is_some_and(|c| {
            matches!(
                c,
                '\n' | '\r' | '\u{0B}' | '\u{0C}' | '\u{85}' | '\u{2028}' | '\u{2029}'
            )
        }) {
            len - 1
        } else {
            len
        };
        Self {
            start,
            content_end: start + content,
            end: start + len,
        }
    }
}

/// [`LineSpan`] of `line`: `line_to_char`, [`line_content_end`] and the
/// next line's start in one go.
pub fn line_span(rope: &Rope, line: usize) -> LineSpan {
    LineAt::of(rope, line).span
}

/// A line's span and its text, line break included.
#[derive(Debug, Clone, Copy)]
pub struct LineAt<'a> {
    pub span: LineSpan,
    pub text: RopeSlice<'a>,
}

impl<'a> LineAt<'a> {
    /// Line `line` of `rope` (below `rope.len_lines()`).
    pub fn of(rope: &'a Rope, line: usize) -> Self {
        let text = rope.line(line);
        Self {
            span: LineSpan::of(rope.line_to_char(line), text),
            text,
        }
    }
}

/// Lines asked for from top to bottom, as a view draws its rows (#311):
/// the line after the last one asked for starts where that one ends, so
/// its start needs no lookup, and the rows of one wrapped line share
/// one answer. Any other line is looked up. Work per line stays
/// independent of the line's length (no scan to its end), so a very long
/// line clipped to the visible columns stays cheap.
#[derive(Debug)]
pub struct LineWalker<'a> {
    rope: &'a Rope,
    last: Option<(usize, LineAt<'a>)>,
}

impl<'a> LineWalker<'a> {
    pub fn new(rope: &'a Rope) -> Self {
        Self { rope, last: None }
    }

    /// Line `line` (below `rope.len_lines()`).
    pub fn get(&mut self, line: usize) -> LineAt<'a> {
        let at = match self.last {
            Some((l, at)) if l == line => return at,
            Some((l, prev)) if l + 1 == line => {
                let text = self.rope.line(line);
                LineAt {
                    span: LineSpan::of(prev.span.end, text),
                    text,
                }
            }
            _ => LineAt::of(self.rope, line),
        };
        self.last = Some((line, at));
        at
    }
}

/// Zero-based (line, char column) of `char_idx`.
pub fn line_col(rope: &Rope, char_idx: usize) -> (usize, usize) {
    let idx = char_idx.min(rope.len_chars());
    let line = rope.char_to_line(idx);
    (line, idx - rope.line_to_char(line))
}

/// Up/Down by one line, keeping the char column where possible and never
/// landing inside a grapheme cluster. Past the first or last line the caret
/// goes to the document start or end.
pub fn move_vertical(rope: &Rope, sels: &Selections, down: bool, extend: bool) -> Selections {
    let goals: Vec<usize> = sels.iter().map(|s| line_col(rope, s.head).1).collect();
    move_vertical_to(rope, sels, down, extend, &goals)
}

/// Columns of each caret, for use as goal columns across vertical moves.
pub fn columns(rope: &Rope, sels: &Selections) -> Vec<usize> {
    sels.iter().map(|s| line_col(rope, s.head).1).collect()
}

/// Up/Down aiming for `goals[i]` (char column) for selection `i`, so a
/// caret passing through a short line returns to its column afterwards.
pub fn move_vertical_to(
    rope: &Rope,
    sels: &Selections,
    down: bool,
    extend: bool,
    goals: &[usize],
) -> Selections {
    move_vertical_by(rope, sels, down, extend, goals, 1)
}

/// Like [`move_vertical_to`], but `lines` lines at once (Page Up/Down).
/// A caret already on the first or last line goes to the document start
/// or end; one closer to the edge than `lines` stops on the edge line.
pub fn move_vertical_by(
    rope: &Rope,
    sels: &Selections,
    down: bool,
    extend: bool,
    goals: &[usize],
    lines: usize,
) -> Selections {
    let lines = lines.max(1);
    let last_line = rope.len_lines().saturating_sub(1);
    let moved = sels
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let (line, col) = line_col(rope, s.head);
            let col = goals.get(i).copied().unwrap_or(col);
            let head = match (down, line) {
                (false, 0) => 0,
                (true, l) if l >= last_line => rope.len_chars(),
                _ => {
                    let target = if down {
                        line.saturating_add(lines).min(last_line)
                    } else {
                        line.saturating_sub(lines)
                    };
                    let start = rope.line_to_char(target);
                    let mut at = (start + col).min(line_content_end(rope, target));
                    if !grapheme::is_boundary(rope, at) {
                        at = grapheme::prev_boundary(rope, at);
                    }
                    at
                }
            };
            if extend {
                Selection::new(s.anchor, head)
            } else {
                Selection::cursor(head)
            }
        })
        .collect();
    Selections::new(moved, sels.primary, rope.len_chars())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CharClass {
    Space,
    LineBreak,
    Word,
    Punct,
}

fn class_at(rope: &Rope, idx: usize) -> CharClass {
    match rope.char(idx) {
        '\n' | '\r' | '\u{0B}' | '\u{0C}' | '\u{85}' | '\u{2028}' | '\u{2029}' => {
            CharClass::LineBreak
        }
        c if c.is_whitespace() => CharClass::Space,
        c if crate::words::is_word_char(c) => CharClass::Word,
        _ => CharClass::Punct,
    }
}

/// The next word boundary from `from`, stepping by grapheme clusters.
/// Forward: skip spaces, then one run of word or punctuation characters.
/// A line break is a stop of its own. Backward mirrors this.
pub fn word_boundary(rope: &Rope, from: usize, forward: bool) -> usize {
    let len = rope.len_chars();
    let mut i = from.min(len);
    let step = |i: usize| {
        if forward {
            grapheme::next_boundary(rope, i)
        } else {
            grapheme::prev_boundary(rope, i)
        }
    };
    // Class of the grapheme we are about to cross.
    let peek = |i: usize| -> Option<CharClass> {
        if forward {
            (i < len).then(|| class_at(rope, i))
        } else {
            (i > 0).then(|| class_at(rope, grapheme::prev_boundary(rope, i)))
        }
    };
    while peek(i) == Some(CharClass::Space) {
        i = step(i);
    }
    match peek(i) {
        None => i,
        Some(CharClass::LineBreak) if i == from.min(len) => step(i),
        Some(CharClass::LineBreak) => i,
        Some(run) => {
            while peek(i) == Some(run) {
                i = step(i);
            }
            i
        }
    }
}

/// The run containing character index `at`: letters, digits and `_`,
/// whitespace excluding line breaks, or punctuation. Classify each whole
/// grapheme by its first character, so combining marks and emoji stay intact.
/// Line breaks and end of text return an empty range at the clamped index
/// (the start of CRLF when `at` points to its LF).
pub fn run_at_char(rope: &Rope, at: usize) -> Range<usize> {
    let len = rope.len_chars();
    let mut at = at.min(len);
    if at == len {
        return at..at;
    }
    if !grapheme::is_boundary(rope, at) {
        at = grapheme::prev_boundary(rope, at);
    }
    let class = class_at(rope, at);
    if class == CharClass::LineBreak {
        return at..at;
    }
    let mut start = at;
    while start > 0 {
        let prev = grapheme::prev_boundary(rope, start);
        if class_at(rope, prev) != class {
            break;
        }
        start = prev;
    }
    let mut end = at;
    while end < len && class_at(rope, end) == class {
        end = grapheme::next_boundary(rope, end);
    }
    start..end
}

/// Whether `range` is one whole word (see [`run_at_char`]). It reads the
/// range and the characters beside it only, however long the run is.
pub fn is_whole_word(rope: &Rope, range: Range<usize>) -> bool {
    let word = |at| class_at(rope, at) == CharClass::Word;
    let mut at = range.start;
    while at < range.end && word(at) {
        at = grapheme::next_boundary(rope, at);
    }
    !range.is_empty() && at == range.end && stands_alone(rope, range)
}

/// Whether nothing beside `range`, which holds a word's letters, belongs
/// to the same word.
pub fn stands_alone(rope: &Rope, range: Range<usize>) -> bool {
    let word = |at| class_at(rope, at) == CharClass::Word;
    grapheme::is_boundary(rope, range.start)
        && grapheme::is_boundary(rope, range.end)
        && (range.start == 0 || !word(grapheme::prev_boundary(rope, range.start)))
        && (range.end >= rope.len_chars() || !word(range.end))
}

/// Triple-click: the whole line containing `at`, including its line break
/// (CRLF as a unit).
pub fn line_at(rope: &Rope, at: usize) -> Range<usize> {
    let len = rope.len_chars();
    let line = rope.char_to_line(at.min(len));
    let start = rope.line_to_char(line);
    let end = if line + 1 < rope.len_lines() {
        rope.line_to_char(line + 1)
    } else {
        len
    };
    start..end
}

/// Alt/Ctrl+Arrow: move each caret to the next word boundary.
pub fn move_word(rope: &Rope, sels: &Selections, forward: bool, extend: bool) -> Selections {
    let moved = sels
        .iter()
        .map(|s| {
            let head = word_boundary(rope, s.head, forward);
            if extend {
                Selection::new(s.anchor, head)
            } else {
                Selection::cursor(head)
            }
        })
        .collect();
    Selections::new(moved, sels.primary, rope.len_chars())
}

/// Alt/Ctrl+Backspace or Delete: delete the selection, or to the word
/// boundary in that direction.
pub fn delete_word(rope: &Rope, sels: &Selections, forward: bool) -> (Transaction, Selections) {
    replace_each(sels, |s| {
        if !s.is_empty() {
            return (s.range(), String::new());
        }
        let b = word_boundary(rope, s.head, forward);
        (s.head.min(b)..s.head.max(b), String::new())
    })
}

/// Home/End: move to the start or content end of the caret's line.
pub fn move_line_edge(rope: &Rope, sels: &Selections, end: bool, extend: bool) -> Selections {
    let moved = sels
        .iter()
        .map(|s| {
            let line = rope.char_to_line(s.head.min(rope.len_chars()));
            let head = if end {
                line_content_end(rope, line)
            } else {
                rope.line_to_char(line)
            };
            if extend {
                Selection::new(s.anchor, head)
            } else {
                Selection::cursor(head)
            }
        })
        .collect();
    Selections::new(moved, sels.primary, rope.len_chars())
}

/// Where Home goes from `head` (#1195): to the first character of the line
/// that is not a space or a tab, and from there to the line's start. A line
/// of only blanks has just its start.
pub fn line_home(rope: &Rope, head: usize) -> usize {
    let line = rope.char_to_line(head.min(rope.len_chars()));
    let start = rope.line_to_char(line);
    let blanks = rope
        .line(line)
        .chars()
        .take_while(|c| matches!(c, ' ' | '\t'));
    let text = start + blanks.count();
    if head == text || text == line_content_end(rope, line) {
        start
    } else {
        text
    }
}

/// Every caret to its [`line_home`].
pub fn move_line_home(rope: &Rope, sels: &Selections, extend: bool) -> Selections {
    let moved = sels
        .iter()
        .map(|s| {
            let head = line_home(rope, s.head);
            Selection::new(if extend { s.anchor } else { head }, head)
        })
        .collect();
    Selections::new(moved, sels.primary, rope.len_chars())
}

pub fn select_all(rope: &Rope) -> Selections {
    Selections::single(Selection::new(0, rope.len_chars()))
}

/// The selected text of every non-empty selection, joined by `\n`.
pub fn selected_text(rope: &Rope, sels: &Selections) -> String {
    sels.iter()
        .filter(|s| !s.is_empty())
        .map(|s| rope.slice(s.range()).to_string())
        .collect::<Vec<_>>()
        .join("\n")
}

/// Apply one replacement per selection. Changes are emitted from the end of
/// the document backwards so each range is valid in original coordinates.
fn replace_each(
    sels: &Selections,
    mut f: impl FnMut(&Selection) -> (Range<usize>, String),
) -> (Transaction, Selections) {
    // Derived ranges can overlap even though selections do not: a cursor
    // right after a selection backspaces into it. Coalesce so every change
    // is valid and the user's intent (delete both) holds.
    let mut edits: Vec<(Range<usize>, String)> = Vec::with_capacity(sels.len());
    for (range, text) in sels.iter().map(&mut f) {
        match edits.last_mut() {
            Some((last, last_text)) if range.start < last.end => {
                last.start = last.start.min(range.start);
                last.end = last.end.max(range.end);
                last_text.push_str(&text);
            }
            _ => edits.push((range, text)),
        }
    }
    let mut tx = Transaction::new();
    for (range, text) in edits.iter().rev() {
        tx.push(Change::replace(range.clone(), text.clone()));
    }
    let mut delta: isize = 0;
    let mut carets = Vec::with_capacity(edits.len());
    for (range, text) in &edits {
        let inserted = text.chars().count();
        let start = range.start.saturating_add_signed(delta);
        carets.push(Selection::cursor(start + inserted));
        delta += inserted as isize - range.len() as isize;
    }
    // Carets are computed in post-edit coordinates; no clamping needed.
    (tx, Selections::new(carets, sels.primary, usize::MAX))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Document;

    #[test]
    fn rectangle_equal_lines_and_replacement() {
        let rope = Rope::from_str("abcd\nefgh\nijkl");
        let pairs = rectangular_selections(&rope, (0, 1), (2, 3), 4);
        assert_eq!(pairs, vec![(1, 3), (6, 8), (11, 13)]);
        let (text, _) = run(
            &rope.to_string(),
            pairs
                .into_iter()
                .map(|(a, h)| Selection::new(a, h))
                .collect(),
            |_, sels| insert(sels, "X"),
        );
        assert_eq!(text, "aXd\neXh\niXl");
    }

    #[test]
    fn rectangle_short_and_empty_lines() {
        let rope = Rope::from_str("abcd\nx\n\nwxyz\n");
        assert_eq!(
            rectangular_selections(&rope, (0, 2), (4, 4), 4),
            vec![(2, 4), (6, 6), (7, 7), (10, 12), (13, 13)]
        );
        assert_eq!(
            rectangular_selections(&Rope::new(), (5, 8), (0, 9), 4),
            vec![(0, 0)]
        );
    }

    #[test]
    fn rectangle_tabs_use_stops_and_snap_inside_tabs() {
        let rope = Rope::from_str("a\tbc\n\tx");
        assert_eq!(
            rectangular_selections(&rope, (0, 2), (1, 5), 4),
            vec![(1, 3), (5, 7)]
        );
        assert_eq!(logical_position(&rope, 2, 4), (0, 4));
        assert_eq!(logical_position(&rope, 6, 4), (1, 4));
        assert_eq!(
            rectangular_selections(&rope, (0, 2), (0, 3), 0),
            vec![(2, 3)]
        );
    }

    #[test]
    fn rectangle_excludes_crlf() {
        let rope = Rope::from_str("abc\r\nx\r\n\r\nxyz");
        assert_eq!(
            rectangular_selections(&rope, (0, 1), (3, 99), 4),
            vec![(1, 3), (6, 6), (8, 8), (11, 13)]
        );
    }

    #[test]
    fn rectangle_upward_and_leftward_preserves_primary_corner() {
        let rope = Rope::from_str("abcd\nefgh\nijkl");
        assert_eq!(
            rectangular_selections(&rope, (2, 3), (0, 1), 4),
            vec![(13, 11), (8, 6), (3, 1)]
        );
        assert_eq!(
            rectangular_selections(&rope, (1, 2), (0, 2), 4),
            vec![(7, 7), (2, 2)]
        );
    }

    #[test]
    fn rectangle_emoji_and_combining_marks_are_whole_graphemes() {
        let rope = Rope::from_str("a👨‍👩‍👧b\nx👍🏽z\ne\u{301}xy");
        let pairs = rectangular_selections(&rope, (0, 1), (2, 2), 4);
        let texts: Vec<_> = pairs
            .iter()
            .map(|&(a, h)| {
                assert!(grapheme::is_boundary(&rope, a));
                assert!(grapheme::is_boundary(&rope, h));
                rope.slice(a..h).to_string()
            })
            .collect();
        assert_eq!(texts, vec!["👨‍👩‍👧", "👍🏽", "x"]);
        assert_eq!(logical_position(&rope, 6, 4), (0, 2));
        assert_eq!(logical_position(&rope, 3, 4), (0, 1));
    }

    fn run(
        text: &str,
        sels: Vec<Selection>,
        cmd: impl Fn(&Rope, &Selections) -> (Transaction, Selections),
    ) -> (String, Vec<Selection>) {
        let mut doc = Document::from_saved_text(text);
        let sels = Selections::new(sels, 0, doc.len_chars());
        let (tx, next) = cmd(doc.rope(), &sels);
        doc.apply(&tx).unwrap();
        (doc.text(), next.iter().copied().collect())
    }

    #[test]
    fn enter_keeps_indentation() {
        let rope = Rope::from_str("fn f() {\n    let a = 1;\n}");
        let sels = Selections::single(Selection::cursor(23)); // end of "let a = 1;"
        let (tx, next) = newline_indented(&rope, &sels, "\n");
        let mut r = rope.clone();
        tx.apply(&mut r).unwrap();
        assert_eq!(r.to_string(), "fn f() {\n    let a = 1;\n    \n}");
        assert_eq!(next.primary().head, 28);
        // Caret inside the indentation: only the part before it is copied.
        let sels = Selections::single(Selection::cursor(11));
        let (tx, _) = newline_indented(&rope, &sels, "\n");
        let mut r = rope.clone();
        tx.apply(&mut r).unwrap();
        assert_eq!(r.to_string(), "fn f() {\n  \n    let a = 1;\n}");
    }

    #[test]
    fn finds_matching_brackets() {
        let rope = Rope::from_str("f(a[1], {b: (2)})");
        assert_eq!(
            matching_bracket(&rope, 1, 1000),
            Some((1, 16)),
            "after the caret"
        );
        assert_eq!(
            matching_bracket(&rope, 17, 1000),
            Some((16, 1)),
            "before the caret"
        );
        assert_eq!(matching_bracket(&rope, 3, 1000), Some((3, 5)));
        assert_eq!(matching_bracket(&rope, 8, 1000), Some((8, 15)));
        assert_eq!(matching_bracket(&rope, 0, 1000), None);
        assert_eq!(
            matching_bracket(&Rope::from_str("(()"), 0, 1000),
            None,
            "unbalanced"
        );
        assert_eq!(matching_bracket(&rope, 1, 5), None, "limit");
    }

    fn pairs(text: &str, carets: &[usize]) -> Result<Vec<(usize, usize, usize)>, BracketStop> {
        let rope = Rope::from_str(text);
        let found = bracket_pairs(&rope, carets, &mut 1000, &AtomicBool::new(false))?;
        Ok(found.iter().map(|p| (p.open, p.close, p.to)).collect())
    }

    #[test]
    fn bracket_pairs_start_from_the_highlighted_bracket() {
        // Every caret position of adjacent, empty, nested and broken text:
        // where the highlight shows a pair, the command goes to its other
        // bracket.
        for text in ["(a)(b)", "()", "((x))", "a[{(}])", "(]", "x)(y", "\"(\" )"] {
            let rope = Rope::from_str(text);
            for caret in 0..=rope.len_chars() {
                if let Some((this, other)) = matching_bracket(&rope, caret, 1000) {
                    let expected = (this.min(other), this.max(other), other);
                    assert_eq!(pairs(text, &[caret]), Ok(vec![expected]), "{text} {caret}");
                }
            }
        }
        assert_eq!(pairs("(a)(b)", &[0, 3]), Ok(vec![(0, 2, 2), (3, 5, 5)]));
        // After the first pair, the bracket after the caret wins.
        assert_eq!(pairs("(a)(b)", &[3]), Ok(vec![(3, 5, 5)]));
        assert_eq!(pairs("(a)(b)", &[2]), Ok(vec![(0, 2, 0)]));
        assert_eq!(pairs("()", &[1]), Ok(vec![(0, 1, 0)]));
        // A second press returns: from before the target, back to before
        // the first bracket.
        assert_eq!(pairs("((x))", &[0]), Ok(vec![(0, 4, 4)]));
        assert_eq!(pairs("((x))", &[4]), Ok(vec![(0, 4, 0)]));
        // Strings and comments are not told apart, as in the highlight.
        assert_eq!(pairs("\"(\" x)", &[1]), Ok(vec![(1, 5, 5)]));
    }

    #[test]
    fn bracket_pairs_go_to_the_pair_around_the_caret() {
        let text = "before {a(b[c]d)e} after";
        assert_eq!(pairs(text, &[13]), Ok(vec![(11, 13, 11)]));
        assert_eq!(pairs(text, &[15]), Ok(vec![(9, 15, 9)]));
        assert_eq!(pairs("{ab [c] d}", &[2]), Ok(vec![(0, 9, 9)]));
        assert_eq!(pairs("{ [c] xy }", &[7]), Ok(vec![(0, 9, 9)]));
        assert_eq!(pairs(text, &[0]), Err(BracketStop::NoPair));
        assert_eq!(pairs(text, &[24]), Err(BracketStop::NoPair));
        // An opening bracket never closed is passed over; stray closing
        // ones of another kind do not hide the pair around.
        assert_eq!(pairs("{ ( xy }", &[5]), Ok(vec![(0, 7, 7)]));
        assert_eq!(pairs("( ] xy )", &[5]), Ok(vec![(0, 7, 7)]));
        assert_eq!(pairs("([ xy )]", &[4]), Ok(vec![(1, 7, 7)]));
    }

    #[test]
    fn unmatched_brackets_have_no_pair() {
        for (text, caret) in [
            ("(]", 0),
            ("(]", 1),
            ("(]", 2),
            (")", 0),
            ("(", 1),
            (")a(", 1),
            ("a (broken", 6),
            ("broken) a", 8),
            ("] xy [", 3),
            ("", 0),
        ] {
            assert_eq!(pairs(text, &[caret]), Err(BracketStop::NoPair), "{text}");
        }
        // One caret without a pair leaves them all without.
        assert_eq!(pairs("() ab", &[0, 4]), Err(BracketStop::NoPair));
    }

    #[test]
    fn bracket_pairs_share_one_limit_and_can_be_cancelled() {
        let rope = Rope::from_str(&format!("({})", "x".repeat(10_000)));
        let go = AtomicBool::new(false);
        let run = |carets: &[usize], mut limit| {
            bracket_pairs(&rope, carets, &mut limit, &go).map(|p| p.len())
        };
        assert_eq!(run(&[0], 10_002), Ok(1));
        assert_eq!(run(&[0], 10_001), Err(BracketStop::Limit));
        assert_eq!(run(&[0, 0], 30_000), Ok(2));
        assert_eq!(run(&[0, 0], 15_000), Err(BracketStop::Limit));
        assert_eq!(run(&[5_000], 30_000), Ok(1));
        assert_eq!(run(&[5_000], 6_000), Err(BracketStop::Limit));
        let mut left = 25_000;
        assert!(bracket_pairs(&rope, &[0], &mut left, &go).is_ok());
        assert_eq!(left, 25_000 - 10_002, "what was looked at is taken off");
        go.store(true, Ordering::Relaxed);
        assert_eq!(run(&[0], 20_000), Err(BracketStop::Limit));
    }

    #[test]
    fn multi_cursor_insert() {
        let (text, sels) = run(
            "ab\ncd",
            vec![Selection::cursor(1), Selection::cursor(4)],
            |_, s| insert(s, "XY"),
        );
        assert_eq!(text, "aXYb\ncXYd");
        assert_eq!(sels, vec![Selection::cursor(3), Selection::cursor(8)]);
    }

    #[test]
    fn insert_replaces_selection() {
        let (text, sels) = run("hello world", vec![Selection::new(11, 6)], |_, s| {
            insert(s, "there")
        });
        assert_eq!(text, "hello there");
        assert_eq!(sels, vec![Selection::cursor(11)]);
    }

    #[test]
    fn backspace_removes_whole_grapheme_and_crlf() {
        let (text, sels) = run(
            "ae\u{301}\r\nb",
            vec![Selection::cursor(3), Selection::cursor(5)],
            delete_backward,
        );
        assert_eq!(text, "ab");
        assert_eq!(sels, vec![Selection::cursor(1)], "cursors merged");
        let (text, _) = run("x👨‍👩‍👧", vec![Selection::cursor(6)], delete_backward);
        assert_eq!(text, "x");
    }

    #[test]
    fn backspace_with_cursor_touching_selection_end() {
        // Selection 1..3 and a cursor at 3: both deletions overlap.
        let (text, sels) = run(
            "abcd",
            vec![Selection::new(1, 3), Selection::cursor(3)],
            delete_backward,
        );
        assert_eq!(text, "ad");
        assert_eq!(sels, vec![Selection::cursor(1)]);
    }

    #[test]
    fn backspace_at_start_and_delete_at_end_are_noops() {
        let (text, _) = run("ab", vec![Selection::cursor(0)], delete_backward);
        assert_eq!(text, "ab");
        let (text, _) = run("ab", vec![Selection::cursor(2)], delete_forward);
        assert_eq!(text, "ab");
    }

    #[test]
    fn delete_forward_multi_cursor() {
        let (text, sels) = run(
            "abcd",
            vec![Selection::cursor(0), Selection::cursor(2)],
            delete_forward,
        );
        assert_eq!(text, "bd");
        assert_eq!(sels, vec![Selection::cursor(0), Selection::cursor(1)]);
    }

    #[test]
    fn movement_by_grapheme_and_collapse() {
        let rope = Rope::from_str("ae\u{301}b");
        let s = Selections::single(Selection::cursor(1));
        let r = move_horizontal(&rope, &s, true, false);
        assert_eq!(r.primary(), Selection::cursor(3));
        let r = move_horizontal(&rope, &s, true, true);
        assert_eq!(r.primary(), Selection::new(1, 3));
        let sel = Selections::single(Selection::new(0, 3));
        assert_eq!(
            move_horizontal(&rope, &sel, false, false).primary(),
            Selection::cursor(0)
        );
        assert_eq!(
            move_horizontal(&rope, &sel, true, false).primary(),
            Selection::cursor(3)
        );
    }

    #[test]
    fn selections_merge_and_clamp() {
        let s = Selections::new(
            vec![
                Selection::new(5, 2),
                Selection::new(3, 8),
                Selection::cursor(50),
                Selection::cursor(50),
            ],
            0,
            10,
        );
        let v: Vec<_> = s.iter().copied().collect();
        assert_eq!(v, vec![Selection::new(8, 2), Selection::cursor(10)]);
        assert_eq!(s.primary(), Selection::new(8, 2));
    }

    #[test]
    fn vertical_movement_clamps_and_respects_crlf() {
        let rope = Rope::from_str("abcd\r\nx\r\nefgh");
        let s = Selections::single(Selection::cursor(3)); // line 0 col 3
        let d = move_vertical(&rope, &s, true, false);
        assert_eq!(
            d.primary(),
            Selection::cursor(7),
            "clamped before CRLF on 'x'"
        );
        let d2 = move_vertical(&rope, &d, true, false);
        assert_eq!(line_col(&rope, d2.primary().head), (2, 1));
        assert_eq!(
            move_vertical(&rope, &d2, true, false).primary(),
            Selection::cursor(13)
        );
        assert_eq!(
            move_vertical(&rope, &s, false, true).primary(),
            Selection::new(3, 0)
        );
    }

    #[test]
    fn vertical_movement_by_several_lines_stops_at_edges() {
        let rope = Rope::from_str("abcd\nx\nefgh\nijkl\nmn");
        let s = Selections::single(Selection::cursor(3)); // line 0 col 3
        let goals = columns(&rope, &s);
        let d = move_vertical_by(&rope, &s, true, false, &goals, 2);
        assert_eq!(line_col(&rope, d.primary().head), (2, 3));
        // Fewer lines left than asked: the last line, at the goal column.
        let d = move_vertical_by(&rope, &d, true, false, &goals, 5);
        assert_eq!(line_col(&rope, d.primary().head), (4, 2));
        // Already on the last line: the document end.
        let d = move_vertical_by(&rope, &d, true, true, &goals, 5);
        assert_eq!(
            d.primary(),
            Selection::new(rope.len_chars(), rope.len_chars())
        );
        let u = move_vertical_by(&rope, &d, false, false, &goals, 3);
        assert_eq!(line_col(&rope, u.primary().head), (1, 1));
        let u = move_vertical_by(&rope, &u, false, true, &goals, 3);
        assert_eq!(line_col(&rope, u.primary().head), (0, 3));
        assert_eq!(u.primary().anchor, 6);
        let u = move_vertical_by(&rope, &u, false, false, &goals, 3);
        assert_eq!(u.primary(), Selection::cursor(0));
        // Zero lines is treated as one.
        let z = move_vertical_by(&rope, &s, true, false, &goals, 0);
        assert_eq!(line_col(&rope, z.primary().head), (1, 1));
    }

    #[test]
    fn vertical_movement_snaps_to_grapheme_boundary() {
        // Column 2 on line 1 falls between 'e' and its combining accent.
        let rope = Rope::from_str("abc\nxe\u{301}y");
        let s = Selections::single(Selection::cursor(2));
        assert_eq!(
            move_vertical(&rope, &s, true, false).primary(),
            Selection::cursor(5)
        );
    }

    #[test]
    fn home_end_and_select_all() {
        let rope = Rope::from_str("one\r\ntwo");
        let s = Selections::single(Selection::cursor(1));
        assert_eq!(
            move_line_edge(&rope, &s, true, false).primary(),
            Selection::cursor(3)
        );
        let s = Selections::single(Selection::cursor(7));
        assert_eq!(
            move_line_edge(&rope, &s, false, true).primary(),
            Selection::new(7, 5)
        );
        assert_eq!(select_all(&rope).primary(), Selection::new(0, 8));
        assert_eq!(selected_text(&rope, &select_all(&rope)), "one\r\ntwo");
    }

    #[test]
    fn home_goes_to_the_text_then_to_the_line_start() {
        // #1195
        let rope = Rope::from_str("x\n \t ab  \r\n   \n\nä b");
        // Line 1 starts at 2, its text at 5.
        for (from, to) in [(7, 5), (5, 2), (2, 5), (3, 5), (0, 0), (1, 0)] {
            assert_eq!(line_home(&rope, from), to, "from {from}");
        }
        let blanks = rope.line_to_char(2);
        for from in blanks..=blanks + 3 {
            assert_eq!(line_home(&rope, from), blanks, "a line of only blanks");
        }
        let empty = rope.line_to_char(3);
        assert_eq!(line_home(&rope, empty), empty);
        assert_eq!(line_home(&rope, rope.len_chars()), rope.line_to_char(4));
        assert_eq!(line_home(&Rope::new(), 0), 0);
    }

    #[test]
    fn home_moves_each_caret_by_itself_and_extends() {
        let rope = Rope::from_str("  ab\n  cd");
        let s = Selections::new(vec![Selection::cursor(2), Selection::cursor(9)], 1, 9);
        let heads = |s: &Selections| s.iter().map(|s| (s.anchor, s.head)).collect::<Vec<_>>();
        assert_eq!(heads(&move_line_home(&rope, &s, false)), [(0, 0), (7, 7)]);
        assert_eq!(heads(&move_line_home(&rope, &s, true)), [(2, 0), (9, 7)]);
    }

    #[test]
    fn line_content_end_handles_all_breaks() {
        let rope = Rope::from_str("a\nb\r\nc\rd");
        assert_eq!(line_content_end(&rope, 0), 1);
        assert_eq!(line_content_end(&rope, 1), 3);
        assert_eq!(line_content_end(&rope, 2), 6);
        assert_eq!(line_content_end(&rope, 3), 8);
    }

    /// What `line_span` and `LineWalker` must answer, from the single
    /// lookups the view used before #311.
    fn single_lookups(rope: &Rope, line: usize) -> LineSpan {
        LineSpan {
            start: rope.line_to_char(line),
            content_end: line_content_end(rope, line),
            end: rope.line_to_char(line) + rope.line(line).len_chars(),
        }
    }

    #[test]
    fn line_span_agrees_with_the_single_lookups() {
        let many = "many\nshort\r\nlines\n".repeat(400);
        let long_line = format!("{}\r\nshort\n{}", "ab".repeat(2500), "é".repeat(3000));
        let texts = [
            "",
            "a",
            "a\nb\r\nc\rd",
            "\n\n",
            "\r\n",
            "x\r\n",
            "one\u{85}two\u{2028}three\u{2029}four\u{0B}five\u{0C}six",
            "é\r\n\r\nz\n",
            "\r\r\n\n",
            many.as_str(),
            // Lines longer than a chunk (about 1 KB), so they span chunks.
            long_line.as_str(),
        ];
        let mut ropes: Vec<Rope> = texts.iter().map(|t| Rope::from_str(t)).collect();
        // Built by edits instead: chunk edges fall elsewhere, also between
        // a CR and its LF.
        let mut edited = Rope::new();
        for i in 0..600 {
            let piece = match i % 5 {
                0 => "line\r",
                1 => "\nnext ",
                2 => "\r",
                3 => "é\u{2028}",
                _ => "words and more words ",
            };
            let at = if i % 7 == 0 {
                edited.len_chars() / 2
            } else {
                edited.len_chars()
            };
            edited.insert(at, piece);
        }
        edited.insert(edited.len_chars() / 3, &"z".repeat(3500));
        ropes.push(edited);
        for rope in &ropes {
            let n = rope.len_lines();
            for line in 0..n {
                assert_eq!(
                    line_span(rope, line),
                    single_lookups(rope, line),
                    "line {line}"
                );
                assert_eq!(LineAt::of(rope, line).text, rope.line(line));
            }
            // Every line top to bottom, then repeats, steps of one and 17,
            // and back up.
            let mut walk = LineWalker::new(rope);
            let order = (0..n).chain([
                0,
                0,
                1,
                3,
                3,
                4,
                21,
                22,
                2,
                0,
                500,
                517,
                516,
                900,
                n - 1,
                n - 1,
            ]);
            for line in order.filter(|&l| l < n) {
                let at = walk.get(line);
                assert_eq!(at.span, single_lookups(rope, line), "line {line} of {n}");
                assert_eq!(at.text, rope.line(line), "line {line} of {n}");
            }
        }
    }

    #[test]
    fn word_boundaries() {
        let rope = Rope::from_str("foo_bar  baz.qux()\r\nnext é\u{301}x");
        let fwd: Vec<usize> = std::iter::successors(Some(0), |&i| {
            let n = word_boundary(&rope, i, true);
            (n != i).then_some(n)
        })
        .collect();
        // foo_bar| baz|.|qux|()|CRLF|next| é́x|
        assert_eq!(fwd, vec![0, 7, 12, 13, 16, 18, 20, 24, 28]);
        let back: Vec<usize> = std::iter::successors(Some(28), |&i| {
            let n = word_boundary(&rope, i, false);
            (n != i).then_some(n)
        })
        .collect();
        assert_eq!(back, vec![28, 25, 20, 18, 16, 13, 12, 9, 0]);
    }

    #[test]
    fn delete_word_backward_and_forward() {
        let rope = Rope::from_str("hello big world");
        let s = Selections::single(Selection::cursor(9));
        let (tx, next) = delete_word(&rope, &s, false);
        let mut doc = crate::Document::from_saved_text("hello big world");
        doc.apply(&tx).unwrap();
        assert_eq!(doc.text(), "hello  world");
        assert_eq!(next.primary(), Selection::cursor(6));
        let (tx, _) = delete_word(doc.rope(), &next, true);
        doc.apply(&tx).unwrap();
        assert_eq!(doc.text(), "hello ");
    }

    #[test]
    fn a_whole_word_is_the_run_at_its_start() {
        let rope = Rope::from_str("net = net_1; e\u{301}n ne\u{301}t\r\n(a) 👩‍👩‍👧 yö");
        let len = rope.len_chars();
        for start in 0..=len {
            for end in start..=len {
                let run = run_at_char(&rope, start) == (start..end);
                let word = start < end && class_at(&rope, start) == CharClass::Word;
                assert_eq!(
                    is_whole_word(&rope, start..end),
                    run && word && grapheme::is_boundary(&rope, start),
                    "{start}..{end}"
                );
            }
        }
    }

    #[test]
    fn run_at_char_selects_words_runs_and_graphemes() {
        let w = |t: &str, at: usize| {
            let rope = Rope::from_str(t);
            rope.slice(run_at_char(&rope, at)).to_string()
        };
        // ASCII: inside and at the start of a word.
        assert_eq!(w("foo bar_1 baz", 5), "bar_1");
        assert_eq!(w("foo bar_1 baz", 4), "bar_1");
        assert_eq!(w("foo bar_1 baz", 9), " ");
        // Start and end of text.
        assert_eq!(w("foo bar", 0), "foo");
        assert_eq!(run_at_char(&Rope::from_str("foo bar"), 7), 7..7);
        // Finnish letters are word characters.
        assert_eq!(w("hyvää yötä", 2), "hyvää");
        assert_eq!(w("hyvää yötä", 8), "yötä");
        // Punctuation and whitespace runs select just that run.
        assert_eq!(w("a := b", 2), ":=");
        assert_eq!(w("a    b", 3), "    ");
        assert_eq!(w("a.b", 1), ".");
        assert_eq!(w("a b", 1), " ");
        assert_eq!(w("(.)", 1), "(.)");
        // Emoji and combining marks stay whole.
        assert_eq!(w("hi 👍🏽 ok", 4), "👍🏽");
        assert_eq!(w("hi 👍🏽 ok", 3), "👍🏽");
        assert_eq!(w("cafe\u{301} x", 2), "cafe\u{301}");
        assert_eq!(w("cafe\u{301} x", 4), "cafe\u{301}");
        let fam = "👨\u{200d}👩\u{200d}👧";
        assert_eq!(w(&format!("a {fam} b"), 3), fam);
        // Line breaks are never selected.
        assert_eq!(run_at_char(&Rope::from_str("a\n\nb"), 2), 2..2);
        assert_eq!(run_at_char(&Rope::from_str("ab\r\ncd"), 2), 2..2);
        assert_eq!(run_at_char(&Rope::from_str("ab\r\ncd"), 3), 2..2);
        assert_eq!(w("ab\r\ncd", 4), "cd");
        assert_eq!(run_at_char(&Rope::from_str(""), 0), 0..0);
        // Past the end is clamped.
        assert_eq!(run_at_char(&Rope::from_str("abc"), 99), 3..3);
    }

    #[test]
    fn line_at_includes_the_line_break() {
        let rope = Rope::from_str("one\r\ntwo\nthree");
        let l = |at| rope.slice(line_at(&rope, at)).to_string();
        assert_eq!(l(0), "one\r\n");
        assert_eq!(l(3), "one\r\n");
        assert_eq!(l(5), "two\n");
        assert_eq!(l(9), "three");
        assert_eq!(l(14), "three");
        assert_eq!(line_at(&Rope::from_str("a\n"), 2), 2..2);
        assert_eq!(line_at(&Rope::from_str(""), 0), 0..0);
    }
}

#[cfg(test)]
mod every_tests {
    use super::*;

    fn ends(text: &str, sels: &[(usize, usize)], primary: usize) -> Selections {
        let rope = Rope::from_str(text);
        let items = sels.iter().map(|&(a, h)| Selection::new(a, h)).collect();
        let sels = Selections::new(items, primary, rope.len_chars());
        line_end_cursors(&rope, &sels).unwrap()
    }

    fn heads(s: &Selections) -> Vec<usize> {
        assert!(s.iter().all(Selection::is_empty));
        s.iter().map(|s| s.head).collect()
    }

    #[test]
    fn a_cursor_at_the_end_of_every_selected_line() {
        // CRLF: before the CR. An empty line keeps its cursor.
        let text = "a\u{e4}\r\n\r\ncc\r\ndd";
        assert_eq!(heads(&ends(text, &[(1, 9)], 0)), [2, 4, 8]);
        assert_eq!(heads(&ends(text, &[(9, 1)], 0)), [2, 4, 8], "backwards");
        // The last line has no break.
        assert_eq!(heads(&ends(text, &[(0, 12)], 0)), [2, 4, 8, 12]);
    }

    #[test]
    fn a_selection_ending_at_column_0_leaves_that_line_out() {
        assert_eq!(heads(&ends("ab\ncd\nef", &[(0, 6)], 0)), [2, 5]);
        // A cursor at column 0 is no selection: its own line's end.
        assert_eq!(heads(&ends("ab\ncd\nef", &[(3, 3)], 0)), [5]);
        // All of a text that ends in a break.
        assert_eq!(heads(&ends("ab\ncd\n", &[(0, 6)], 0)), [2, 5]);
        assert_eq!(heads(&ends("", &[(0, 0)], 0)), [0]);
    }

    #[test]
    fn several_selections_give_one_cursor_a_line() {
        let text = "one two\nthree\nfour\nfive";
        let s = ends(text, &[(0, 3), (4, 7), (10, 16), (20, 20)], 1);
        assert_eq!(heads(&s), [7, 13, 18, 23]);
        assert_eq!(s.primary().head, 7, "on the primary's line");
        let s = ends(text, &[(0, 3), (4, 7), (10, 16), (20, 20)], 2);
        assert_eq!(s.primary().head, 18, "where its head was");
    }

    #[test]
    fn ten_thousand_lines_and_one_more() {
        let rope = Rope::from_str(&"x\n".repeat(MAX_CURSORS + 1));
        let lines = |n: usize| Selections::single(Selection::new(0, 2 * n));
        assert_eq!(
            line_end_cursors(&rope, &lines(MAX_CURSORS)).unwrap().len(),
            MAX_CURSORS
        );
        assert_eq!(line_end_cursors(&rope, &lines(MAX_CURSORS + 1)), None);
    }

    #[test]
    fn the_primary_stays_beside_an_adjacent_match() {
        let rope = Rope::from_str("abababab");
        for primary in [Selection::new(4, 6), Selection::new(6, 4)] {
            let s = all_occurrences(&rope, primary).unwrap();
            assert_eq!(s.len(), 4);
            assert_eq!(s.primary(), primary);
        }
    }
}
