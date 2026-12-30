//! Soft wrapping: splitting long lines into display rows.
//!
//! Wrapping is computed here, not by the text renderer, so that rows,
//! hit testing and caret placement always agree. Widths are in monospace
//! columns per grapheme cluster (#624): most characters take 1, East
//! Asian wide characters 2, an emoji sequence (`❤️`, `👍🏽`, a family, a
//! flag, a keycap) 2 as a whole, accents nothing on their own. Tabs reach
//! the next configured stop from each display row's start. Lines break after whitespace when possible,
//! otherwise between clusters, never inside one. Whitespace may hang past
//! the edge.

use std::ops::Range;
use std::sync::atomic::{AtomicBool, Ordering};

use ropey::{Rope, RopeSlice};
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

use crate::folding::FoldMap;
use crate::selection::line_content_end;

fn width(c: char) -> usize {
    match c {
        '\t' => 4,
        c => c.width().unwrap_or(0),
    }
}

/// What a line is wrapped by: a grapheme cluster, its length in chars,
/// its columns, and whether it is whitespace.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Unit {
    chars: usize,
    width: usize,
    space: bool,
    tab: bool,
}

impl Unit {
    fn of_char(c: char) -> Self {
        Unit {
            chars: 1,
            width: width(c),
            space: c.is_whitespace(),
            tab: c == '\t',
        }
    }

    /// [`Unit::of_char`] for a [`simple`] char: Latin letters and signs
    /// without a table lookup (one column; only U+00A0 is whitespace).
    #[inline(always)]
    fn of_simple(c: char) -> Self {
        let u = c as u32;
        if (0xA0..0x300).contains(&u) {
            Unit {
                chars: 1,
                width: 1,
                space: u == 0xA0,
                tab: false,
            }
        } else if matches!(u,
            0x4E00..=0x9FFF | 0x3041..=0x3096 | 0x309B..=0x309F | 0x30A1..=0x30FF
            | 0xAC00..=0xD7A3 | 0xFF01..=0xFF60 | 0x3000..=0x3029)
        {
            // Han, kana, Hangul syllables, fullwidth forms, CJK
            // punctuation: two columns; the ideographic space is space.
            Unit {
                chars: 1,
                width: 2,
                space: u == 0x3000,
                tab: false,
            }
        } else {
            Unit::of_char(c)
        }
    }

    /// A cluster of several chars, as Unicode's width rules give it: an
    /// emoji presentation sequence, a skin tone, a ZWJ sequence, a flag or
    /// a keycap 2, a letter with accents 1 (as print measures it, #620).
    fn of_str(s: &str) -> Self {
        let mut it = s.chars();
        match (it.next(), it.next()) {
            (Some(c), None) => Unit::of_char(c),
            _ => Unit {
                chars: s.chars().count(),
                width: s.width(),
                space: s.chars().all(char::is_whitespace),
                tab: false,
            },
        }
    }
}

/// A char that never joins a grapheme cluster with its neighbours when
/// they are such chars too: ASCII (a line holds no CR to join an LF) and
/// the letters, punctuation and syllables of the common scripts (Latin
/// with its extended and additional blocks, Greek with Greek Extended,
/// Cyrillic, CJK, kana, Hangul syllables, fullwidth forms), leaving out
/// every combining mark, joiner, selector, regional indicator and jamo
/// among them (`simple_chars_never_join` checks this).
fn simple(c: char) -> bool {
    let u = c as u32;
    if u < 0x300 {
        // ASCII, Latin-1 (but the soft hyphen), Latin extended, IPA and
        // spacing modifiers.
        return u != 0xAD;
    }
    if u < 0x530 {
        // Greek and Cyrillic, without the combining marks before and
        // among them.
        return u >= 0x370 && !(0x483..=0x489).contains(&u);
    }
    matches!(u,
        0x4E00..=0x9FFF | 0xAC00..=0xD7A3
        | 0x1E00..=0x1FFF
        | 0x2010..=0x2027 | 0x2030..=0x205E
        | 0x3000..=0x3029 | 0x3030..=0x303F
        | 0x3041..=0x3096 | 0x309B..=0x309F | 0x30A1..=0x30FF
        | 0xFF01..=0xFF60)
}

/// Char ranges of the display rows of one line (without its line break).
/// Always at least one range; an empty line gives `[0..0]`.
pub fn wrap_line(chars: impl Iterator<Item = char>, cols: usize) -> Vec<Range<usize>> {
    wrap_line_tab(chars, cols, 4)
}

/// [`wrap_line`] with tab stops every `tab` display columns.
pub fn wrap_line_tab(
    chars: impl Iterator<Item = char>,
    cols: usize,
    tab: usize,
) -> Vec<Range<usize>> {
    let text: String = chars.collect();
    let mut rows = Vec::new();
    let last = wrap_from(std::iter::once(text.as_str()), 0, cols, tab, |r| {
        rows.push(r);
        true
    });
    rows.extend(last);
    rows
}

/// Hand the grapheme clusters of a line's text (from a cluster start, in
/// pieces: `chunks`) to `f` in order, until it returns false (then false).
/// ASCII and other [`simple`] chars go through one at a time; only runs
/// around other chars are segmented, at most about 1 KiB at a time, the
/// last cluster of a piece waiting for the next as it may go on there. A
/// cluster longer than that (thousands of marks on one letter) comes in
/// pieces, so time stays linear (#624).
#[inline(always)]
fn units<'a>(chunks: impl Iterator<Item = &'a str>, sink: &mut impl Sink) -> bool {
    // Chars that may join others, not segmented yet.
    let mut run = String::new();
    let mut chunks = chunks.peekable();
    while let Some(chunk) = chunks.next() {
        let bytes = chunk.as_bytes();
        // The first char of the next chunk.
        let after = chunks.peek().and_then(|c| c.chars().next());
        let wide_next = after.is_some_and(|c| !c.is_ascii());
        let after_simple = after.is_none_or(simple);
        let mut k = 0;
        while k < bytes.len() {
            // Most text: ASCII, each char a cluster alone but the last
            // before other chars (a mark may follow it).
            if run.is_empty() && bytes[k] < 0x80 {
                let mut e = k + 1;
                while e < bytes.len() && bytes[e] < 0x80 {
                    e += 1;
                }
                // The char after the run: when it joins nothing, neither
                // does the run's last.
                let joins = if e < bytes.len() {
                    !chunk[e..].chars().next().is_some_and(simple)
                } else {
                    wide_next && !after_simple
                };
                let end = if joins { e - 1 } else { e };
                if !sink.ascii(&bytes[k..end]) {
                    return false;
                }
                k = end;
                if k == e {
                    continue;
                }
            }
            match other_chars(chunk, k, (after, after_simple), &mut run, sink) {
                Some(next) => k = next,
                None => return false,
            }
        }
    }
    clusters(&mut run, false, sink)
}

/// The columns of an ASCII char and whether it is whitespace.
#[inline(always)]
fn ascii_unit(b: u8) -> Unit {
    let (width, space) = match b {
        b'!'..=b'~' => (1, false),
        b' ' => (1, true),
        b'\t' => (4, true),
        b'\n' | 0x0B | 0x0C | b'\r' => (0, true),
        _ => (0, false),
    };
    Unit {
        chars: 1,
        width,
        space,
        tab: b == b'\t',
    }
}

/// What [`units`] hands clusters to: one at a time, or a run of ASCII
/// chars (each a cluster) at once.
trait Sink {
    /// False stops [`units`].
    fn unit(&mut self, u: Unit) -> bool;

    #[inline(always)]
    fn ascii(&mut self, bytes: &[u8]) -> bool {
        bytes.iter().all(|&b| self.unit(ascii_unit(b)))
    }
}

/// A [`Sink`] calling a closure for each cluster.
struct Each<F>(F);

impl<F: FnMut(Unit) -> bool> Sink for Each<F> {
    #[inline(always)]
    fn unit(&mut self, u: Unit) -> bool {
        (self.0)(u)
    }
}

/// Count display columns without making a wrapped row. A target lets a
/// clipped view stop before the cluster covering its left edge.
struct Columns {
    col: usize,
    chars: usize,
    target: usize,
    tab: usize,
}

impl Columns {
    fn take(&mut self, u: Unit, width: usize) -> bool {
        if self.col.saturating_add(width) > self.target {
            return false;
        }
        self.col += width;
        self.chars += u.chars;
        true
    }
}

impl Sink for Columns {
    fn unit(&mut self, u: Unit) -> bool {
        let width = if u.tab {
            self.tab - self.col % self.tab
        } else {
            u.width
        };
        self.take(u, width)
    }

    fn ascii(&mut self, bytes: &[u8]) -> bool {
        bytes.iter().all(|&b| {
            let u = ascii_unit(b);
            let width = if u.tab {
                self.tab - self.col % self.tab
            } else {
                u.width
            };
            self.take(u, width)
        })
    }
}

/// Character offset and display column just before `target` columns of a
/// line. Tabs reach stops of `tab` columns from the line's start.
pub fn prefix_at_column(text: RopeSlice<'_>, target: usize, tab: usize) -> (usize, usize) {
    let mut m = Columns {
        col: 0,
        chars: 0,
        target,
        tab: tab.max(1),
    };
    units(text.chunks(), &mut m);
    (m.chars, m.col)
}

/// Sparse display-column checkpoints for one long, unwrapped line. Building
/// this once gives clipped views a bounded scan when the viewport moves.
#[derive(Debug)]
pub struct ColumnIndex {
    points: Vec<(usize, usize)>,
    width: usize,
}

impl ColumnIndex {
    pub fn new(text: RopeSlice<'_>, tab: usize) -> Self {
        struct Checkpoints {
            col: usize,
            chars: usize,
            tab: usize,
            points: Vec<(usize, usize)>,
        }
        impl Sink for Checkpoints {
            fn unit(&mut self, u: Unit) -> bool {
                self.col += if u.tab {
                    self.tab - self.col % self.tab
                } else {
                    u.width
                };
                self.chars += u.chars;
                if self.chars - self.points.last().expect("initial checkpoint").0 >= 4096 {
                    self.points.push((self.chars, self.col));
                }
                true
            }

            fn ascii(&mut self, bytes: &[u8]) -> bool {
                if bytes.iter().all(|b| (b' '..=b'~').contains(b)) {
                    self.col += bytes.len();
                    self.chars += bytes.len();
                    if self.chars - self.points.last().expect("initial checkpoint").0 >= 4096 {
                        self.points.push((self.chars, self.col));
                    }
                } else {
                    for &b in bytes {
                        self.unit(ascii_unit(b));
                    }
                }
                true
            }
        }
        let mut scan = Checkpoints {
            col: 0,
            chars: 0,
            tab: tab.max(1),
            points: vec![(0, 0)],
        };
        units(text.chunks(), &mut scan);
        Self {
            points: scan.points,
            width: scan.col,
        }
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn prefix_at(&self, text: RopeSlice<'_>, target: usize, tab: usize) -> (usize, usize) {
        let (chars, col) = self.points[self.points.partition_point(|p| p.1 <= target) - 1];
        let mut scan = Columns {
            col,
            chars,
            target,
            tab: tab.max(1),
        };
        units(text.slice(chars..).chunks(), &mut scan);
        (scan.chars, scan.col)
    }
}

/// Display column after `text`, given the column before it. Used to place
/// a tab in a laid-out row without expanding the document's characters.
pub fn columns_after(text: &str, start_col: usize, tab: usize) -> usize {
    let mut m = Columns {
        col: start_col,
        chars: 0,
        target: usize::MAX,
        tab: tab.max(1),
    };
    units(std::iter::once(text), &mut m);
    m.col
}

/// [`units`] for the chars from byte `k` of `chunk` that are not plain
/// ASCII (or ASCII before them), one after another until ASCII comes with
/// nothing waiting to be segmented; `after` is the next chunk's first
/// char and whether it is [`simple`]. Returns where it stopped, or `None`
/// when `f` stopped.
#[inline(always)]
fn other_chars(
    chunk: &str,
    mut k: usize,
    (after, after_simple): (Option<char>, bool),
    run: &mut String,
    f: &mut impl Sink,
) -> Option<usize> {
    /// Segmented at most this many bytes at a time.
    const PIECE: usize = 1024;
    let mut cs = chunk[k..].chars();
    let Some(mut c) = cs.next() else {
        return Some(chunk.len());
    };
    let mut c_simple = simple(c);
    loop {
        k += c.len_utf8();
        let n = cs.next();
        let (next, next_simple) = match n {
            Some(n) => (Some(n), simple(n)),
            None => (after, after_simple),
        };
        let boundary = c_simple && next_simple;
        if run.is_empty() && boundary {
            if !f.unit(Unit::of_simple(c)) {
                return None;
            }
        } else {
            run.push(c);
            if boundary || next.is_none() {
                if !clusters(run, false, f) {
                    return None;
                }
            } else if run.len() >= PIECE && !clusters(run, true, f) {
                return None;
            }
        }
        match n {
            Some(n) if !n.is_ascii() || !run.is_empty() => {
                c = n;
                c_simple = next_simple;
            }
            _ => return Some(k),
        }
    }
}

/// Hand the grapheme clusters of `run` to `f` and empty it; with
/// `keep_last` the last cluster stays (it may go on), unless it is all of
/// `run` (then it comes in pieces).
#[inline(never)]
fn clusters(run: &mut String, keep_last: bool, f: &mut impl Sink) -> bool {
    let mut kept = 0;
    let mut gs = run.graphemes(true).peekable();
    while let Some(g) = gs.next() {
        if keep_last && gs.peek().is_none() && g.len() < run.len() {
            kept = g.len();
            break;
        }
        if !f.unit(Unit::of_str(g)) {
            return false;
        }
    }
    let done = run.len() - kept;
    run.drain(..done);
    true
}

/// The rows [`wrap_line`] makes from char `from` of a line on, given the
/// line's text from there in pieces (`chunks`): `from` must be a row
/// start where the wrap is fresh ([`fresh_at`]), or 0. `emit` gets every
/// row but the last; when it returns false the wrap stops there (`None`).
/// Otherwise the last row comes back.
fn wrap_from<'a>(
    chunks: impl Iterator<Item = &'a str>,
    from: usize,
    cols: usize,
    tab: usize,
    mut emit: impl FnMut(Range<usize>) -> bool,
) -> Option<Range<usize>> {
    let mut w = Wrapper {
        cols: cols.max(1),
        tab: tab.max(1),
        start: from,
        col: 0,
        i: from,
        brk: None,
        emit: &mut emit,
    };
    if !units(chunks, &mut w) {
        return None;
    }
    Some(w.start..w.i)
}

/// Grapheme clusters in a line's `text` (from a cluster start): what the
/// status bar counts as columns (#624).
pub fn clusters_in(text: RopeSlice<'_>) -> usize {
    if text.len_bytes() == text.len_chars() {
        return text.len_chars();
    }
    let mut n = 0;
    units(
        text.chunks(),
        &mut Each(|_| {
            n += 1;
            true
        }),
    );
    n
}

/// Of a line that is not all ASCII, at most this many chars before the
/// caret are counted by cluster for its column; the rest count one each
/// (a caret megabytes into a line: the status bar stays fast).
const COLUMN_SCAN: usize = 1 << 18;

/// The line of char `idx` and its column there: the grapheme clusters
/// before it on its line, as the caret steps over them (a `❤️` or a
/// family emoji is one), not the chars (#624).
pub fn line_column(rope: &Rope, idx: usize) -> (usize, usize) {
    let idx = idx.min(rope.len_chars());
    let line = rope.char_to_line(idx);
    let start = rope.line_to_char(line);
    let scan = start.max(idx.saturating_sub(COLUMN_SCAN));
    (line, scan - start + clusters_in(rope.slice(scan..idx)))
}

/// The char offset in `line` of column `col` as [`line_column`] counts
/// columns (the line's end when it has fewer).
pub fn char_column(rope: &Rope, line: usize, col: usize) -> usize {
    if line >= rope.len_lines() {
        return 0;
    }
    let slice = rope.line(line);
    let text = slice.slice(..content_len(slice));
    chars_in_clusters(text, col)
}

/// Chars in the first `n` grapheme clusters of a line's `text` (all of
/// it when it has fewer): where column `n` (as [`clusters_in`] counts
/// them) starts.
pub fn chars_in_clusters(text: RopeSlice<'_>, n: usize) -> usize {
    if text.len_bytes() == text.len_chars() {
        return n.min(text.len_chars());
    }
    let (mut left, mut chars) = (n, 0);
    units(
        text.chunks(),
        &mut Each(|u: Unit| {
            if left == 0 {
                return false;
            }
            left -= 1;
            chars += u.chars;
            true
        }),
    );
    chars
}

/// Where [`wrap_from`] is in a line, and who gets the rows.
struct Wrapper<'e, E> {
    cols: usize,
    tab: usize,
    /// The current row's first char.
    start: usize,
    /// Its columns so far.
    col: usize,
    /// The next char.
    i: usize,
    /// Just after the row's last whitespace, and the columns there.
    brk: Option<(usize, usize)>,
    emit: &'e mut E,
}

impl<E: FnMut(Range<usize>) -> bool> Wrapper<'_, E> {
    /// End the current row before the cluster at `i` (after its last
    /// whitespace when it has some); false when `emit` stopped the wrap.
    #[inline(never)]
    fn break_row(&mut self) -> bool {
        match self.brk.filter(|(b, _)| *b > self.start) {
            Some((b, bcol)) => {
                if !(self.emit)(self.start..b) {
                    return false;
                }
                self.start = b;
                self.col -= bcol;
            }
            None => {
                if !(self.emit)(self.start..self.i) {
                    return false;
                }
                self.start = self.i;
                self.col = 0;
            }
        }
        self.brk = None;
        true
    }
}

impl<E: FnMut(Range<usize>) -> bool> Sink for Wrapper<'_, E> {
    /// Add a cluster; false when `emit` stopped the wrap.
    #[inline(always)]
    fn unit(&mut self, u: Unit) -> bool {
        let width = if u.tab {
            self.tab - self.col % self.tab
        } else {
            u.width
        };
        #[cfg(test)]
        WRAPPED.with(|w| w.set(w.get() + u.chars));
        if u.space {
            self.col += width;
            self.i += u.chars;
            self.brk = Some((self.i, self.col));
            return true;
        }
        if self.col + width > self.cols && self.i > self.start && !self.break_row() {
            return false;
        }
        self.col += width;
        self.i += u.chars;
        true
    }

    /// A run of ASCII chars, the row's state in locals (most text).
    #[inline(always)]
    fn ascii(&mut self, bytes: &[u8]) -> bool {
        let cols = self.cols;
        let (mut start, mut col, mut i, mut brk) = (self.start, self.col, self.i, self.brk);
        #[cfg(test)]
        let i0 = i;
        for &b in bytes {
            let mut u = ascii_unit(b);
            if b == b'\t' {
                u.width = self.tab - col % self.tab;
            }
            if u.space {
                col += u.width;
                i += 1;
                brk = Some((i, col));
                continue;
            }
            if col + u.width > cols && i > start {
                (self.start, self.col, self.i, self.brk) = (start, col, i, brk);
                if !self.break_row() {
                    #[cfg(test)]
                    WRAPPED.with(|w| w.set(w.get() + i - i0));
                    return false;
                }
                (start, col, brk) = (self.start, self.col, self.brk);
            }
            col += u.width;
            i += 1;
        }
        (self.start, self.col, self.i, self.brk) = (start, col, i, brk);
        #[cfg(test)]
        WRAPPED.with(|w| w.set(w.get() + i - i0));
        true
    }
}

#[cfg(test)]
thread_local! {
    /// Chars [`wrap_from`] read on this thread (tests).
    static WRAPPED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Whether the wrap of a line (`text`, without its break) is in the same
/// state at row start `at` as a wrap begun there: true after a break in
/// the middle of a word (the row before ends without whitespace), and
/// after whitespace when the word starting at `at` fits a row. (A longer
/// word may have been measured from before the break.) The rows from such
/// a start depend only on the text from it on (#553).
fn fresh_at(text: RopeSlice, at: usize, cols: usize) -> bool {
    if at == 0 || at > text.len_chars() {
        return at == 0;
    }
    if !text.char(at - 1).is_whitespace() {
        return true;
    }
    // `at` starts a cluster: its word's clusters, up to whitespace.
    let (mut w, mut fits) = (0, true);
    units(
        text.slice(at..).chunks(),
        &mut Each(|u: Unit| {
            if u.space {
                return false;
            }
            w += u.width;
            fits = w <= cols.max(1);
            fits
        }),
    );
    fits
}

/// One display row: `start..end` chars of document line `line`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Row {
    pub line: usize,
    pub start: usize,
    pub end: usize,
    /// The last row of its line (where the line break and fold marker go).
    pub last: bool,
}

/// Documents wrap up to this many chars: rows are stored in 32 bits (the
/// top bit of a row's line marks its last row).
pub const MAX_CHARS: usize = (u32::MAX >> 1) as usize;
const LAST: u32 = 1 << 31;

/// One stored row, 12 bytes (a large document has about a million).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Packed {
    /// Document line; [`LAST`] set on the last row of the line.
    line: u32,
    start: u32,
    end: u32,
}

impl Packed {
    fn line(self) -> usize {
        (self.line & !LAST) as usize
    }

    fn last(self) -> bool {
        self.line & LAST != 0
    }
}

/// Display rows of a document with folds and soft wrapping.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RowMap {
    rows: Vec<Packed>,
    /// Per document line from `line0`, the index of its first row (hidden
    /// lines: the first row of the line they are folded into).
    first: Vec<u32>,
    /// The first line the map covers: 0, or the start of a window
    /// ([`RowMap::build_lines`]).
    line0: usize,
    /// Rows not wrapped yet (#633): see [`Pending`].
    pending: Option<Pending>,
    tab: usize,
}

/// After an edit that moved every later row of a long line (text without
/// whitespace, a repeated sentence), only the rows up to a little past
/// the edit are wrapped at once; from char `at` of `line` (a row start
/// where the wrap is fresh) to the line's end the rows are the old ones
/// moved by the edit: they cover the text but are not yet where the
/// wrap breaks it. [`RowMap::finish`] wraps them a part at a time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Pending {
    line: usize,
    at: usize,
}

/// Chars wrapped past an edit at once before the rest of the line is
/// left to [`RowMap::finish`]: rows well past any view.
const EDIT_AHEAD: usize = 1 << 16;

/// Rows and `first` entries being made for a run of lines.
struct Builder {
    rows: Vec<Packed>,
    first: Vec<u32>,
    /// The first row of the last visible line so far (absolute).
    last_visible: u32,
    /// The absolute index of `rows[0]`.
    base: usize,
}

/// Chars of a line without its line break (as [`line_content_end`]).
fn content_len(slice: RopeSlice) -> usize {
    let len = slice.len_chars();
    if len >= 2 && slice.char(len - 2) == '\r' && slice.char(len - 1) == '\n' {
        len - 2
    } else if len >= 1
        && matches!(
            slice.char(len - 1),
            '\n' | '\r' | '\u{0B}' | '\u{0C}' | '\u{85}' | '\u{2028}' | '\u{2029}'
        )
    {
        len - 1
    } else {
        len
    }
}

/// Whether `text` fits one row of `cols` without looking at each char:
/// ASCII (one byte per char) without tabs is at most one column a char.
fn fits_one_row(text: RopeSlice, cols: usize) -> bool {
    let len = text.len_chars();
    len <= cols && text.len_bytes() == len && text.chunks().all(|c| !c.as_bytes().contains(&b'\t'))
}

impl Builder {
    /// Push the rows of `line` (none when hidden) and its `first` entry.
    fn line(&mut self, rope: &Rope, folds: &FoldMap, cols: usize, tab: usize, line: usize) {
        self.line_slice(rope.line(line), folds, cols, tab, line);
    }

    /// [`Builder::line`] with the line's text (`slice`, with its break).
    fn line_slice(
        &mut self,
        slice: RopeSlice,
        folds: &FoldMap,
        cols: usize,
        tab: usize,
        line: usize,
    ) {
        if folds.is_hidden(line) {
            self.first.push(self.last_visible);
            return;
        }
        self.last_visible = (self.base + self.rows.len()) as u32;
        self.first.push(self.last_visible);
        let text = slice.slice(..content_len(slice));
        // Most lines of most files: one row, no per-char wrapping (#290).
        if fits_one_row(text, cols.max(1)) {
            self.rows.push(Packed {
                line: line as u32 | LAST,
                start: 0,
                end: text.len_chars() as u32,
            });
            return;
        }
        self.wrapped(text, cols, tab, line);
    }

    /// Push the rows of `line`, whose text without its break is `text`,
    /// wrapping it char by char.
    fn wrapped(&mut self, text: RopeSlice, cols: usize, tab: usize, line: usize) {
        let mut segs = Vec::new();
        let last = wrap_from(text.chunks(), 0, cols, tab, |r| {
            segs.push(r);
            true
        });
        segs.extend(last);
        let n = segs.len();
        for (k, r) in segs.into_iter().enumerate() {
            self.rows.push(Packed {
                line: line as u32 | if k + 1 == n { LAST } else { 0 },
                start: r.start as u32,
                end: r.end as u32,
            });
        }
    }
}

/// The span edited by `edits` (each a replaced char range in the text as
/// it was then, and the chars put there), as `(start, old end, new end)`:
/// the text before `start` and after the ends is unchanged.
fn edited_span(edits: &[(Range<usize>, usize)]) -> Option<(usize, usize, usize)> {
    let mut span: Option<(usize, usize, isize)> = None; // (lo, hi now, delta)
    for (r, n) in edits {
        let change = *n as isize - (r.end - r.start) as isize;
        span = Some(match span {
            None => (r.start, r.start + n, change),
            Some((lo, hi, delta)) => {
                let hi = hi.max(r.end);
                (
                    lo.min(r.start),
                    (hi as isize + change) as usize,
                    delta + change,
                )
            }
        });
    }
    span.map(|(lo, hi, delta)| (lo, (hi as isize - delta) as usize, hi))
}

/// Scans from `at` (a line's start) through the rope's chunks, pushing
/// each line's rows into `b`, until the line `stop` starts or the text
/// ends. Returns the chars and width of the last line so far (its rows
/// are not pushed: at the end of the text, the caller ends it), or
/// `None` once `cancel` is set (looked at once a line).
fn scan(
    b: &mut Builder,
    at: &mut LineEnd,
    stop: usize,
    cancel: &AtomicBool,
) -> Option<(usize, usize)> {
    let rope = at.rope;
    // The line last checked against `stop` and `cancel`.
    let mut seen = usize::MAX;
    // The chunks from the one holding `at.start`, and where in it to start.
    let (chunks, chunk_byte, _, _) = rope.chunks_at_char(at.start);
    let mut skip = rope.char_to_byte(at.start) - chunk_byte;
    // The line's chars so far, and an upper bound of their width:
    // ASCII as it is drawn (controls count one column and take none),
    // any other char its own width but at least 1. A cluster of
    // several chars takes at most that: only a zero-width selector or
    // keycap mark adds a column to the char before it (`❤️`: 1 + 1),
    // and an emoji sequence is 2 in all (#624).
    let (mut chars, mut width) = (0usize, 0usize);
    // Ropey never splits a "\r\n" pair between two chunks (its
    // chunks keep CRLF whole), so a "\r" is read with what follows it
    // in the same chunk.
    let mut last: Option<u8> = None;
    'chunks: for chunk in chunks {
        let bytes = chunk.as_bytes();
        debug_assert!(
            !(last == Some(b'\r') && bytes.first() == Some(&b'\n')),
            "Ropey split a CRLF pair between chunks"
        );
        last = bytes.last().copied();
        let mut i = std::mem::take(&mut skip);
        while i < bytes.len() {
            if at.line != seen {
                if at.line >= stop {
                    break 'chunks;
                }
                if cancel.load(Ordering::Relaxed) {
                    return None;
                }
                seen = at.line;
            }
            if let Some(w) = bytes.get(i..i + 8)
                && plain8(u64::from_le_bytes(w.try_into().unwrap_or_default()))
            {
                chars += 8;
                width += 8;
                i += 8;
                continue;
            }
            let c = bytes[i];
            if c < 0x80 {
                i += 1;
                match c {
                    b'\n' | 0x0B | 0x0C => {}
                    b'\r' => {
                        if bytes.get(i) == Some(&b'\n') {
                            i += 1;
                            at.end(b, chars, width, 2);
                            (chars, width) = (0, 0);
                            continue;
                        }
                    }
                    b'\t' => {
                        chars += 1;
                        width += at.tab;
                        continue;
                    }
                    _ => {
                        chars += 1;
                        width += 1;
                        continue;
                    }
                }
                at.end(b, chars, width, 1);
                (chars, width) = (0, 0);
            } else {
                // `i` is at a char boundary: only whole chars and
                // ASCII bytes are stepped over.
                let ch = chunk[i..].chars().next().unwrap_or_default();
                i += ch.len_utf8().max(1);
                if matches!(ch, '\u{85}' | '\u{2028}' | '\u{2029}') {
                    at.end(b, chars, width, 1);
                    (chars, width) = (0, 0);
                } else {
                    chars += 1;
                    width += ch.width().unwrap_or(0).max(1);
                }
            }
        }
    }
    Some((chars, width))
}

/// Documents from this many chars are wrapped in parts on several threads
/// ([`RowMap::build`], #312). A part has at least a quarter of it (2 Mi
/// chars, about half a millisecond of ASCII on an Apple M5 and 1.5 ms in
/// the Windows VM), so starting its thread (tens of microseconds) is
/// small beside its work. Smaller documents are wrapped on one thread as
/// before.
const SPLIT_CHARS: usize = 8 << 20;

/// How many parts [`RowMap::build`] wraps `rope` in: one for a document
/// under [`SPLIT_CHARS`] or with folds, else one per core but one (the
/// UI thread keeps a core), up to 8.
fn split_parts(rope: &Rope, folds: &FoldMap) -> usize {
    if rope.len_chars() < SPLIT_CHARS || !folds.hidden().is_empty() {
        return 1;
    }
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
    cores
        .saturating_sub(1)
        .min(8)
        .min(rope.len_chars() / (SPLIT_CHARS / 4))
        .max(1)
}

/// A split build is running ([`RowMap::build_unless`]): only one at a
/// time in the process, so builds for several windows or quickly
/// changing widths never add up to dozens of busy threads; the others
/// scan on their own thread as before.
static SPLITTING: AtomicBool = AtomicBool::new(false);

/// Holds [`SPLITTING`] while a split build runs (also through a panic).
struct Splitting;

impl Splitting {
    fn take() -> Option<Self> {
        SPLITTING
            .compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed)
            .is_ok()
            .then_some(Self)
    }
}

impl Drop for Splitting {
    fn drop(&mut self) {
        SPLITTING.store(false, Ordering::Release);
    }
}

/// Where [`RowMap::build`]'s scan is: the line being read.
struct LineEnd<'a> {
    rope: &'a Rope,
    hidden: &'a [Range<usize>],
    cols: usize,
    tab: usize,
    /// The first hidden range not before `line`.
    h: usize,
    line: usize,
    /// Char index of the line's start.
    start: usize,
}

impl LineEnd<'_> {
    /// The line ends after `chars` chars of at most `width` columns and a
    /// line break of `brk` chars: push its rows and go to the next line.
    fn end(&mut self, b: &mut Builder, chars: usize, width: usize, brk: usize) {
        let line = self.line;
        while self.hidden.get(self.h).is_some_and(|r| r.end <= line) {
            self.h += 1;
        }
        if self.hidden.get(self.h).is_some_and(|r| r.start <= line) {
            b.first.push(b.last_visible);
        } else {
            b.last_visible = b.rows.len() as u32;
            b.first.push(b.last_visible);
            if width <= self.cols {
                b.rows.push(Packed {
                    line: line as u32 | LAST,
                    start: 0,
                    end: chars as u32,
                });
            } else {
                let text = self.rope.slice(self.start..self.start + chars);
                b.wrapped(text, self.cols, self.tab, line);
            }
        }
        self.line += 1;
        self.start += chars + brk;
    }
}

/// Bytes that end a run of plain ASCII in [`RowMap::build`]'s scan: the
/// controls up to `\r` (line breaks and the tab among them) and every
/// byte of a multi-byte character.
const fn plain8(w: u64) -> bool {
    // A byte under 0x0E borrows (sets its top bit) when 0x0E is taken
    // away; any byte from 0x80 has it already. Borrows only ever run up
    // from a byte that is flagged anyway, so the answer is exact.
    (w.wrapping_sub(0x0E0E_0E0E_0E0E_0E0E) | w) & 0x8080_8080_8080_8080 == 0
}

/// Where a line's old rows (`rows`) take over from old char `from` on,
/// moved by `delta` (the new text has `len` chars): the first old row
/// starting there or later (it and the rest stay, moved), and before it a
/// row for the rest of the one `from` falls in (#633).
fn waiting_from(
    rows: &[Packed],
    line: usize,
    from: usize,
    delta: isize,
    len: usize,
) -> (usize, Vec<Packed>) {
    let at = (from as isize + delta) as usize;
    let j = rows.partition_point(|r| (r.start as usize) < from);
    let next = rows
        .get(j)
        .map_or(len, |r| (r.start as isize + delta) as usize);
    let filler = (next > at || j == rows.len()).then(|| Packed {
        line: line as u32 | if j == rows.len() { LAST } else { 0 },
        start: at as u32,
        end: next.max(at) as u32,
    });
    (j, filler.into_iter().collect())
}

impl RowMap {
    /// Wrap `rope` at `cols` columns; lines hidden by `folds` get no rows.
    /// Documents over [`MAX_CHARS`] are not supported.
    ///
    /// One pass over the rope's chunks, eight bytes at a time through
    /// plain ASCII, without looking up any line (#547): a line whose
    /// width is known to fit gets its one row at once, and only the
    /// lines that may not fit are wrapped char by char. The rows are the
    /// same as wrapping every line ([`wrap_line`]).
    pub fn build(rope: &Rope, folds: &FoldMap, cols: usize) -> Self {
        Self::build_tab(rope, folds, cols, 4)
    }

    /// [`RowMap::build`] with tab stops every `tab` display columns.
    pub fn build_tab(rope: &Rope, folds: &FoldMap, cols: usize, tab: usize) -> Self {
        Self::build_unless_tab(rope, folds, cols, tab, &AtomicBool::new(false)).unwrap_or_default()
    }

    /// [`RowMap::build`], given up (`None`) once `cancel` is set: a wrap
    /// for a width or text no longer wanted stops within a line (#312).
    /// The flag is read between lines, so one very long line is wrapped
    /// to its end first.
    /// A large document without folds is wrapped in parts on several
    /// threads, one such build at a time ([`split_parts`]).
    pub fn build_unless(
        rope: &Rope,
        folds: &FoldMap,
        cols: usize,
        cancel: &AtomicBool,
    ) -> Option<Self> {
        Self::build_unless_tab(rope, folds, cols, 4, cancel)
    }

    /// [`RowMap::build_unless`] with tab stops every `tab` display columns.
    pub fn build_unless_tab(
        rope: &Rope,
        folds: &FoldMap,
        cols: usize,
        tab: usize,
        cancel: &AtomicBool,
    ) -> Option<Self> {
        let cols = cols.max(1);
        let tab = tab.max(1);
        let parts = split_parts(rope, folds);
        if parts > 1
            && let Some(_one) = Splitting::take()
        {
            return Self::build_split_tab(rope, cols, tab, parts, cancel);
        }
        Self::build_whole_tab(rope, folds, cols, tab, cancel)
    }

    #[cfg(test)]
    fn build_whole(rope: &Rope, folds: &FoldMap, cols: usize, cancel: &AtomicBool) -> Option<Self> {
        Self::build_whole_tab(rope, folds, cols, 4, cancel)
    }

    /// [`RowMap::build`] in one scan on this thread.
    fn build_whole_tab(
        rope: &Rope,
        folds: &FoldMap,
        cols: usize,
        tab: usize,
        cancel: &AtomicBool,
    ) -> Option<Self> {
        let lines = rope.len_lines();
        let mut b = Builder {
            // One row per line plus one per `cols` chars: room for the
            // wrapped rows without the vector doubling as it grows.
            rows: Vec::with_capacity(lines + rope.len_chars() / cols),
            first: Vec::with_capacity(lines),
            last_visible: 0,
            base: 0,
        };
        let mut at = LineEnd {
            rope,
            hidden: folds.hidden(),
            cols,
            tab,
            h: 0,
            line: 0,
            start: 0,
        };
        let (chars, width) = scan(&mut b, &mut at, usize::MAX, cancel)?;
        at.end(&mut b, chars, width, 0);
        debug_assert_eq!(b.first.len(), lines);
        Some(Self {
            rows: b.rows,
            first: b.first,
            line0: 0,
            pending: None,
            tab,
        })
    }

    /// [`RowMap::build`] of a large document without folds in `parts`
    /// runs of lines of about the same size, each scanned on a thread of
    /// its own, then joined (#312): the same rows, sooner. While they are
    /// joined the runs' rows and the joined ones are both held: about
    /// twice the rows' memory for a moment (docs/BENCHMARKS.md).
    #[cfg(test)]
    fn build_split(rope: &Rope, cols: usize, parts: usize, cancel: &AtomicBool) -> Option<Self> {
        Self::build_split_tab(rope, cols, 4, parts, cancel)
    }

    fn build_split_tab(
        rope: &Rope,
        cols: usize,
        tab: usize,
        parts: usize,
        cancel: &AtomicBool,
    ) -> Option<Self> {
        let lines = rope.len_lines();
        // Each run starts at a line: the one holding its share of chars.
        let mut starts: Vec<usize> = (0..parts)
            .map(|k| rope.char_to_line(rope.len_chars() / parts * k))
            .collect();
        starts.dedup();
        starts[0] = 0;
        let run = |from: usize, to: usize| -> Option<Builder> {
            // Room for one row a line: most lines; a run with wrapped
            // lines grows.
            let n = to.min(lines) - from;
            let mut b = Builder {
                rows: Vec::with_capacity(n),
                first: Vec::with_capacity(n),
                last_visible: 0,
                base: 0,
            };
            let mut at = LineEnd {
                rope,
                hidden: &[],
                cols,
                tab,
                h: 0,
                line: from,
                start: rope.line_to_char(from),
            };
            let (chars, width) = scan(&mut b, &mut at, to, cancel)?;
            if to == usize::MAX {
                at.end(&mut b, chars, width, 0);
            }
            Some(b)
        };
        let ends: Vec<usize> = starts
            .iter()
            .skip(1)
            .copied()
            .chain(std::iter::once(usize::MAX))
            .collect();
        let built: Option<Vec<Builder>> = std::thread::scope(|scope| {
            let mut jobs = Vec::new();
            for (&from, &to) in starts.iter().zip(&ends).skip(1) {
                jobs.push(
                    std::thread::Builder::new()
                        .name("text3-wrap-part".into())
                        .spawn_scoped(scope, move || run(from, to)),
                );
            }
            let mut out = vec![run(starts[0], ends[0])];
            for (job, (&from, &to)) in jobs.into_iter().zip(starts.iter().zip(&ends).skip(1)) {
                // A run whose thread could not start, or failed, is
                // scanned here instead.
                out.push(match job.map(|j| j.join()) {
                    Ok(Ok(b)) => b,
                    _ => run(from, to),
                });
            }
            out.into_iter().collect()
        });
        let built = built?;
        // A build no longer wanted stops before the join: the split slot is
        // free sooner for the one that replaced it.
        if cancel.load(Ordering::Relaxed) {
            return None;
        }
        let total = built.iter().map(|b| b.rows.len()).sum::<usize>();
        let mut rows = Vec::with_capacity(total);
        let mut first = Vec::with_capacity(lines);
        // Each run's vectors go as soon as they are copied.
        for b in built {
            let base = rows.len() as u32;
            first.extend(b.first.iter().map(|f| f + base));
            rows.extend_from_slice(&b.rows);
        }
        debug_assert_eq!(first.len(), lines);
        Some(Self {
            rows,
            first,
            line0: 0,
            pending: None,
            tab,
        })
    }

    /// The rows of the lines `lines` only (a window around the view while
    /// the whole document is wrapped on a thread, #547): row 0 is the
    /// first row of `lines.start`, which should not be hidden by `folds`.
    pub fn build_lines(rope: &Rope, folds: &FoldMap, cols: usize, lines: Range<usize>) -> Self {
        Self::build_lines_tab(rope, folds, cols, 4, lines)
    }

    /// [`RowMap::build_lines`] with tab stops every `tab` display columns.
    pub fn build_lines_tab(
        rope: &Rope,
        folds: &FoldMap,
        cols: usize,
        tab: usize,
        lines: Range<usize>,
    ) -> Self {
        let tab = tab.max(1);
        let lines = lines.start.min(rope.len_lines())..lines.end.min(rope.len_lines());
        let mut b = Builder {
            rows: Vec::with_capacity(lines.len()),
            first: Vec::with_capacity(lines.len()),
            last_visible: 0,
            base: 0,
        };
        for line in lines.clone() {
            b.line(rope, folds, cols, tab, line);
        }
        Self {
            rows: b.rows,
            first: b.first,
            line0: lines.start,
            pending: None,
            tab,
        }
    }

    /// The lines the map has rows for.
    pub fn lines(&self) -> Range<usize> {
        self.line0..self.line0 + self.first.len()
    }

    /// Bring a map built for `old` (with `old_folds`) up to date with `new`
    /// after `edits` (as [`crate::Document::edits_since`] lists them),
    /// wrapping again only the lines they touched. Returns false, leaving
    /// the map alone, when that is not possible (folds changed away from
    /// the edit, or the edits don't fit the texts); then build it afresh.
    pub fn update(
        &mut self,
        old: &Rope,
        old_folds: &FoldMap,
        new: &Rope,
        new_folds: &FoldMap,
        cols: usize,
        edits: &[(Range<usize>, usize)],
    ) -> bool {
        let Some((lo, old_hi, new_hi)) = edited_span(edits) else {
            return old_folds == new_folds;
        };
        let (old_lines, new_lines) = (old.len_lines(), new.len_lines());
        if old_hi > old.len_chars()
            || new_hi > new.len_chars()
            || old.len_chars() - old_hi != new.len_chars() - new_hi
            || self.first.len() != old_lines
            || self.line0 != 0
            || new.len_chars() > MAX_CHARS
        {
            return false;
        }
        // An edit inside one long line, the folds and line count as they
        // were: only the rows around it (#553). Before the widening below,
        // which would take in the next or previous line at the line's ends.
        if old_lines == new_lines && old_folds == new_folds {
            let line = old.char_to_line(lo);
            if old.char_to_line(old_hi) == line
                && !new_folds.is_hidden(line)
                && self.update_in_line(old, new, new_folds, cols, line, (lo, old_hi, new_hi))
            {
                return true;
            }
        }
        // Any other edit: rows still waiting (#633) are wrapped first, on
        // the text they belong to.
        if self.pending.is_some() {
            self.finish(old, old_folds, cols, usize::MAX);
        }
        // One char more on each side: a line break next to the edit may
        // join with it ("\r" + "\n").
        let before = lo.saturating_sub(1);
        let mut a = old.char_to_line(before).min(new.char_to_line(before));
        let mut old_end = old.char_to_line((old_hi + 1).min(old.len_chars()));
        let mut new_end = new.char_to_line((new_hi + 1).min(new.len_chars()));
        if old_lines - old_end != new_lines - new_end {
            return false;
        }
        let shift = new_end as isize - old_end as isize;
        // Take in every fold that reaches into the edited lines.
        loop {
            let mut grew = false;
            for (folds, end) in [(old_folds, &mut old_end), (new_folds, &mut new_end)] {
                for r in folds.hidden() {
                    if r.start <= *end && r.end > a {
                        if r.start < a {
                            a = r.start;
                            grew = true;
                        }
                        if r.end - 1 > *end {
                            *end = r.end - 1;
                            grew = true;
                        }
                    }
                }
            }
            // Keep both ends the same distance from the end of the text.
            let o = (new_end as isize - shift).max(old_end as isize) as usize;
            if o != old_end {
                old_end = o;
                grew = true;
            }
            let n = (old_end as isize + shift) as usize;
            if n != new_end {
                new_end = n;
                grew = true;
            }
            if old_end >= old_lines || new_end >= new_lines {
                return false;
            }
            if !grew {
                break;
            }
        }
        // Folds away from the edit must be the same, moved by `shift`.
        let outside = |folds: &FoldMap, end: usize, by: isize| -> Vec<Range<usize>> {
            folds
                .hidden()
                .iter()
                .filter(|r| r.end <= a || r.start > end)
                .map(|r| {
                    if r.start > end {
                        (r.start as isize + by) as usize..(r.end as isize + by) as usize
                    } else {
                        r.clone()
                    }
                })
                .collect()
        };
        if outside(old_folds, old_end, shift) != outside(new_folds, new_end, 0) {
            return false;
        }
        // An edit inside one long line whose folds changed: only the rows
        // around it (#553).
        if a == old_end
            && a == new_end
            && !new_folds.is_hidden(a)
            && self.update_in_line(old, new, new_folds, cols, a, (lo, old_hi, new_hi))
        {
            return true;
        }
        let row_a = self.rows.partition_point(|r| r.line() < a);
        let row_end = self.rows.partition_point(|r| r.line() <= old_end);
        let mut b = Builder {
            rows: Vec::new(),
            first: Vec::with_capacity(new_end + 1 - a),
            last_visible: if a > 0 { self.first[a - 1] } else { 0 },
            base: row_a,
        };
        for line in a..=new_end {
            b.line(new, new_folds, cols, self.tab, line);
        }
        let (rows, first, last_visible) = (b.rows, b.first, b.last_visible);
        let row_shift = rows.len() as isize - (row_end - row_a) as isize;
        self.rows.splice(row_a..row_end, rows);
        if shift != 0 {
            for r in &mut self.rows[row_a + (row_end - row_a).saturating_add_signed(row_shift)..] {
                r.line = (r.line as i64 + shift as i64) as u32;
            }
        }
        self.first.splice(a..=old_end, first);
        let after = new_end + 1;
        if row_shift != 0 {
            for f in &mut self.first[after..] {
                *f = (*f as isize + row_shift) as u32;
            }
        }
        // Hidden lines right after the edit point at its last visible row.
        for (line, f) in self.first.iter_mut().enumerate().skip(after) {
            if !new_folds.is_hidden(line) {
                break;
            }
            *f = last_visible;
        }
        true
    }

    /// [`RowMap::update`] for an edit (`lo..old_hi` replaced, now
    /// `lo..new_hi`) inside `line`, which stays one visible line (`folds`
    /// are the new text's): wraps again from
    /// a fresh row start before the edit until a row after it starts where
    /// an old row did (moved by the edit), with the same fresh state; the
    /// rows from there on are the old ones, moved. Typing in a wrapped
    /// line of megabytes took tens of ms a key when the whole line was
    /// wrapped again. False (nothing changed) for short lines or an edit
    /// that reaches the line's break.
    fn update_in_line(
        &mut self,
        old: &Rope,
        new: &Rope,
        folds: &FoldMap,
        cols: usize,
        line: usize,
        (lo, old_hi, new_hi): (usize, usize, usize),
    ) -> bool {
        /// Shorter lines are wrapped whole, as before.
        const LONG: usize = 4096;
        let ls = new.line_to_char(line);
        if old.line_to_char(line) != ls || lo < ls {
            return false;
        }
        let (old_line, new_line) = (old.line(line), new.line(line));
        let old_text = old_line.slice(..content_len(old_line));
        let new_text = new_line.slice(..content_len(new_line));
        let (lo, old_hi, new_hi) = (lo - ls, old_hi - ls, new_hi - ls);
        if old_hi > old_text.len_chars()
            || new_hi > new_text.len_chars()
            || old_text.len_chars().max(new_text.len_chars()) < LONG
        {
            return false;
        }
        // Rows waiting to be wrapped: in another line, or where this edit
        // is, wrap them first (rare: typing goes on before them).
        match self.pending {
            Some(p) if p.line != line || lo >= p.at => {
                self.finish(old, folds, cols, usize::MAX);
            }
            _ => {}
        }
        // Old rows from here on are not where the wrap breaks the text.
        let exact = self
            .pending
            .filter(|p| p.line == line)
            .map_or(usize::MAX, |p| p.at);
        let delta = new_hi as isize - old_hi as isize;
        let r0 = self.first[line] as usize;
        let r1 = self.rows.partition_point(|r| r.line() <= line);
        if r0 >= r1 || self.rows[r0].line() != line {
            return false;
        }
        let rows = &self.rows[r0..r1];
        // The row with the edit's start, and the one before it (a word
        // made shorter may move up to it), back to a fresh start.
        let k = rows.partition_point(|r| r.start as usize <= lo).max(1) - 1;
        let mut s = k.saturating_sub(1);
        while s > 0 && !fresh_at(old_text, rows[s].start as usize, cols) {
            s -= 1;
        }
        let from = rows[s].start as usize;
        let mut made: Vec<Packed> = Vec::new();
        // Where the old rows take over: at old row `j` (moved by the
        // edit), or from char `b` on as rows still to wrap.
        enum Stop {
            Resync(usize),
            Later(usize),
        }
        let mut stop = None;
        let last = wrap_from(new_text.slice(from..).chunks(), from, cols, self.tab, |r| {
            let b = r.end;
            // A break past the edit, where an old row that is in place
            // started and both wraps are fresh: the rest is the old
            // rows, moved.
            if b > new_hi {
                let old_b = (b as isize - delta) as usize;
                if old_b < exact
                    && let Ok(j) = rows.binary_search_by_key(&(old_b as u32), |r| r.start)
                    && j > s
                    && fresh_at(new_text, b, cols)
                {
                    made.push(Packed {
                        line: line as u32,
                        start: r.start as u32,
                        end: r.end as u32,
                    });
                    stop = Some(Stop::Resync(j));
                    return false;
                }
                // Far enough past the edit: the rest waits (#633).
                if b > new_hi + EDIT_AHEAD && fresh_at(new_text, b, cols) {
                    made.push(Packed {
                        line: line as u32,
                        start: r.start as u32,
                        end: r.end as u32,
                    });
                    stop = Some(Stop::Later(b));
                    return false;
                }
            }
            made.push(Packed {
                line: line as u32,
                start: r.start as u32,
                end: r.end as u32,
            });
            true
        });
        let (end, tail, pending) = match (last, stop) {
            (Some(r), _) => {
                made.push(Packed {
                    line: line as u32 | LAST,
                    start: r.start as u32,
                    end: r.end as u32,
                });
                (r1, Vec::new(), None)
            }
            (None, Some(Stop::Resync(j))) => {
                // Rows still to wrap move with the edit.
                (
                    r0 + j,
                    Vec::new(),
                    self.pending.map(|p| (p.at as isize + delta) as usize),
                )
            }
            (None, Some(Stop::Later(b))) => {
                // The old rows from there on stay, moved by the edit, with
                // a row for the rest of the one the place falls in.
                let old_b = (b as isize - delta) as usize;
                let (j, filler) = waiting_from(rows, line, old_b, delta, new_text.len_chars());
                (r0 + j, filler, Some(b))
            }
            (None, None) => return false,
        };
        made.extend(tail);
        let replaced = end - (r0 + s);
        let row_shift = made.len() as isize - replaced as isize;
        self.rows.splice(r0 + s..end, made);
        let moved_from = (end as isize + row_shift) as usize;
        let moved_to = (r1 as isize + row_shift) as usize;
        if delta != 0 {
            for r in &mut self.rows[moved_from..moved_to] {
                r.start = (r.start as isize + delta) as u32;
                r.end = (r.end as isize + delta) as u32;
            }
        }
        self.pending = pending.map(|at| Pending { line, at });
        self.shift_after(line, r0, row_shift, folds);
        true
    }

    /// Rows of the lines after `line` (whose first row is `r0`) moved by
    /// `row_shift`; hidden lines right after it point at its first row.
    fn shift_after(&mut self, line: usize, r0: usize, row_shift: isize, folds: &FoldMap) {
        if row_shift == 0 {
            return;
        }
        for f in &mut self.first[line + 1..] {
            *f = (*f as isize + row_shift) as u32;
        }
        for l in line + 1..self.first.len() {
            if !folds.is_hidden(l) {
                break;
            }
            self.first[l] = r0 as u32;
        }
    }

    /// Rows are waiting to be wrapped ([`RowMap::finish`]).
    pub fn is_pending(&self) -> bool {
        self.pending.is_some()
    }

    /// Wrap rows left waiting by an edit (#633), about `budget` chars of
    /// them (`usize::MAX`: all), stopping at a fresh row start. `rope`
    /// and `folds` are the text and folds the map is of. True when none
    /// are left.
    pub fn finish(&mut self, rope: &Rope, folds: &FoldMap, cols: usize, budget: usize) -> bool {
        let Some(p) = self.pending else {
            return true;
        };
        let slice = rope.line(p.line);
        let text = slice.slice(..content_len(slice));
        let r0 = self.first[p.line] as usize;
        let r1 = self.rows.partition_point(|r| r.line() <= p.line);
        let rows = &self.rows[r0..r1];
        let k = rows.partition_point(|r| (r.start as usize) < p.at);
        let line = p.line;
        let limit = p.at.saturating_add(budget);
        let mut made: Vec<Packed> = Vec::new();
        let mut later = None;
        let last = wrap_from(text.slice(p.at..).chunks(), p.at, cols, self.tab, |r| {
            made.push(Packed {
                line: line as u32,
                start: r.start as u32,
                end: r.end as u32,
            });
            if r.end > limit && fresh_at(text, r.end, cols) {
                later = Some(r.end);
                return false;
            }
            true
        });
        match (last, later) {
            (Some(r), _) => {
                made.push(Packed {
                    line: line as u32 | LAST,
                    start: r.start as u32,
                    end: r.end as u32,
                });
                self.pending = None;
            }
            (None, Some(b)) => {
                let (j, filler) = waiting_from(rows, line, b, 0, text.len_chars());
                made.extend(filler);
                let row_shift = made.len() as isize - (j - k) as isize;
                self.rows.splice(r0 + k..r0 + j, made);
                self.pending = Some(Pending { line, at: b });
                self.shift_after(line, r0, row_shift, folds);
                return false;
            }
            (None, None) => unreachable!("the wrap stops only for a later start"),
        }
        let replaced = r1 - (r0 + k);
        let row_shift = made.len() as isize - replaced as isize;
        self.rows.splice(r0 + k..r1, made);
        self.shift_after(line, r0, row_shift, folds);
        self.pending.is_none()
    }

    pub fn len(&self) -> usize {
        self.rows.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    pub fn row(&self, r: usize) -> Option<Row> {
        self.rows.get(r).map(|p| Row {
            line: p.line(),
            start: p.start as usize,
            end: p.end as usize,
            last: p.last(),
        })
    }

    /// The char index where the display row containing `head` starts or
    /// (with `to_end`) ends. A wrapped row ends before its wrap point
    /// (usually the space it broke after). `head`'s line must be one of
    /// the map's [`RowMap::lines`].
    pub fn row_edge(&self, rope: &Rope, head: usize, to_end: bool) -> usize {
        let line = rope.char_to_line(head.min(rope.len_chars()));
        let start = rope.line_to_char(line);
        let Some(row) = self.row(self.row_of(line, head - start)) else {
            return head;
        };
        match (to_end, row.last) {
            (false, _) => start + row.start,
            (true, true) => line_content_end(rope, line),
            (true, false) => (start + row.end).saturating_sub(1).max(start + row.start),
        }
    }

    /// The row showing column `col` (chars from the line start) of `line`.
    /// A position at a row boundary belongs to the later row, except at
    /// the end of the line. `line` must be one of the map's
    /// [`RowMap::lines`].
    pub fn row_of(&self, line: usize, col: usize) -> usize {
        debug_assert!(
            self.lines().contains(&line),
            "line {line} outside the map's lines {:?}",
            self.lines()
        );
        let Some(f) = self
            .first
            .get(line.wrapping_sub(self.line0))
            .map(|&f| f as usize)
        else {
            return self.rows.len().saturating_sub(1);
        };
        let mut r = f;
        while let Some(row) = self.row(r) {
            if row.line != line || row.last || col < row.end {
                break;
            }
            r += 1;
        }
        r
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn row_edges() {
        // Rows at 10 columns: "aaaa bbbb " | "cccc dddd " | "ee"
        let rope = Rope::from_str("x\naaaa bbbb cccc dddd ee\n");
        let m = RowMap::build(&rope, &FoldMap::default(), 10);
        let at = |c: usize| 2 + c; // line 1 starts at char 2
        assert_eq!(m.row_edge(&rope, at(12), false), at(10));
        assert_eq!(m.row_edge(&rope, at(12), true), at(19), "before the space");
        assert_eq!(m.row_edge(&rope, at(10), false), at(10), "row start stays");
        assert_eq!(m.row_edge(&rope, at(3), true), at(9));
        assert_eq!(
            m.row_edge(&rope, at(21), true),
            at(22),
            "last row: line end"
        );
        assert_eq!(m.row_edge(&rope, at(21), false), at(20));
        assert_eq!(m.row_edge(&rope, 0, true), 1, "unwrapped line");
    }

    use super::*;

    #[test]
    fn configured_tab_stops_control_columns_and_rows() {
        let rope = Rope::from_str("ab\tcd\n");
        for (tab, after_tab, rows) in [(1, 3, 1), (2, 4, 2), (3, 3, 1), (4, 4, 2), (8, 8, 2)] {
            assert_eq!(columns_after("ab\t", 0, tab), after_tab, "tab {tab}");
            assert_eq!(prefix_at_column(rope.slice(..5), after_tab, tab).0, 3);
            let map = RowMap::build_tab(&rope, &FoldMap::default(), 5, tab);
            assert_eq!(map.row_of(0, 4), rows - 1, "tab {tab}");
            assert_eq!(wrap_line_tab("ab\tcd".chars(), 5, tab).len(), rows);
        }
    }

    #[test]
    fn long_line_column_index_matches_full_scan() {
        let text = format!("{}é\t{}\tend", "a\t".repeat(2050), "b".repeat(4097));
        let rope = Rope::from_str(&text);
        for tab in [1, 2, 3, 4, 8] {
            let slice = rope.slice(..);
            let index = ColumnIndex::new(slice, tab);
            assert_eq!(index.width(), columns_after(&text, 0, tab));
            for target in [0, 1, 10, 4095, 4096, 8000, 16000, index.width()] {
                assert_eq!(
                    index.prefix_at(slice, target, tab),
                    prefix_at_column(slice, target, tab)
                );
            }
        }
        let tabs = Rope::from_str(&"\t".repeat(4097));
        assert_eq!(ColumnIndex::new(tabs.slice(..), 8).width(), 4097 * 8);
    }

    /// #312: a document wrapped in parts on several threads has exactly the
    /// rows of one scan, whatever its line breaks (LF, CRLF, CR, VT, FF,
    /// NEL, LS, PS), wide and wrapped lines, tabs and part count; a part
    /// boundary may fall anywhere, also in one long line.
    #[test]
    fn a_split_build_has_the_rows_of_one_scan() {
        let never = AtomicBool::new(false);
        let pieces = [
            "plain line\n",
            "crlf line\r\n",
            "cr line\r",
            "tab\there\n",
            "a long line that wraps several times at narrow widths, with words and spaces\n",
            "nowhitespaceatallinthisverylonglinesoitbreaksanywhere\n",
            "wide 日本語のテキスト and 👨‍👩‍👧 emoji\n",
            "vt\u{0B}ff\u{0C}nel\u{85}ls\u{2028}ps\u{2029}",
            "\n",
            "",
        ];
        let mut seed = 0x2545_f491_4f6c_dd1du64;
        let mut next = || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };
        for round in 0..60 {
            let mut text = String::new();
            for _ in 0..(next() % 400) {
                text.push_str(pieces[(next() % pieces.len() as u64) as usize]);
            }
            if round % 7 == 0 {
                text.push_str(&"x".repeat(5000));
            }
            let rope = Rope::from_str(&text);
            for cols in [1, 7, 40, 200] {
                let whole = RowMap::build_whole(&rope, &FoldMap::default(), cols, &never).unwrap();
                for parts in 2..=6 {
                    assert_eq!(
                        RowMap::build_split(&rope, cols, parts, &never).unwrap(),
                        whole,
                        "round {round}, {cols} cols, {parts} parts"
                    );
                }
            }
        }
    }

    /// #312 review: a build given up by its `cancel` flag gives nothing
    /// (whole or in parts), and only one split build runs at a time.
    #[test]
    fn a_cancelled_build_stops_and_splits_run_one_at_a_time() {
        let rope = Rope::from_str(&"some words on a line\n".repeat(2000));
        let set = AtomicBool::new(true);
        let none = FoldMap::default();
        assert_eq!(RowMap::build_whole(&rope, &none, 10, &set), None);
        assert_eq!(RowMap::build_split(&rope, 10, 3, &set), None);
        let held = Splitting::take().expect("no split build runs in the tests");
        assert!(Splitting::take().is_none(), "one at a time");
        drop(held);
        assert!(Splitting::take().is_some(), "free again");
    }

    /// Only large documents without folds are split, into at most 8 parts
    /// of at least a quarter of [`SPLIT_CHARS`].
    #[test]
    fn only_large_unfolded_documents_are_split() {
        let none = FoldMap::default();
        assert_eq!(split_parts(&Rope::from_str("small\n"), &none), 1);
        let big = Rope::from_str(&"0123456789 abcd\n".repeat(SPLIT_CHARS / 16));
        let parts = split_parts(&big, &none);
        assert!((1..=4).contains(&parts), "{parts}");
        assert_eq!(split_parts(&big, &FoldMap::new(vec![1..3, 5..6])), 1);
    }

    fn wrap(s: &str, cols: usize) -> Vec<&str> {
        let chars: Vec<char> = s.chars().collect();
        wrap_line(s.chars(), cols)
            .into_iter()
            .map(|r| {
                let a: usize = chars[..r.start].iter().map(|c| c.len_utf8()).sum();
                let b: usize = chars[..r.end].iter().map(|c| c.len_utf8()).sum();
                &s[a..b]
            })
            .collect()
    }

    #[test]
    fn wraps_at_words_then_anywhere() {
        assert_eq!(wrap("", 10), vec![""]);
        assert_eq!(wrap("short", 10), vec!["short"]);
        assert_eq!(wrap("hello world again", 11), vec!["hello world ", "again"]);
        assert_eq!(
            wrap("hello world again", 8),
            vec!["hello ", "world ", "again"]
        );
        assert_eq!(wrap("abcdefghij", 4), vec!["abcd", "efgh", "ij"]);
        assert_eq!(wrap("a   b", 2), vec!["a   ", "b"], "spaces hang");
        // Wide characters take two columns.
        assert_eq!(wrap("日本語テキスト", 6), vec!["日本語", "テキス", "ト"]);
    }

    /// Rows from the whole line's grapheme clusters, as `wrap_from`
    /// should make them.
    fn reference_rows(line: &str, cols: usize) -> Vec<String> {
        let cols = cols.max(1);
        let mut rows = Vec::new();
        let (mut row, mut col) = (String::new(), 0usize);
        let mut brk: Option<(usize, usize)> = None; // (bytes, col)
        for g in line.graphemes(true) {
            let u = Unit::of_str(g);
            let width = if u.tab { 4 - col % 4 } else { u.width };
            if u.space {
                row.push_str(g);
                col += width;
                brk = Some((row.len(), col));
                continue;
            }
            if col + width > cols && !row.is_empty() {
                match brk.filter(|(b, _)| *b > 0) {
                    Some((b, bcol)) => {
                        let rest = row.split_off(b);
                        rows.push(std::mem::replace(&mut row, rest));
                        col -= bcol;
                    }
                    None => {
                        rows.push(std::mem::take(&mut row));
                        col = 0;
                    }
                }
                brk = None;
            }
            row.push_str(g);
            col += width;
        }
        rows.push(row);
        rows
    }

    /// Emoji sequences take two columns as a whole and rows never split
    /// a grapheme cluster (#624).
    #[test]
    fn emoji_sequences_are_one_cluster_of_two_columns() {
        let heart = "\u{2764}\u{fe0f}"; // ❤️
        let thumb = "👍🏽";
        let family = "👨\u{200d}👩\u{200d}👧";
        let keycap = "1\u{fe0f}\u{20e3}";
        let flag = "🇫🇮";
        for e in [heart, thumb, family, keycap, flag] {
            // Two columns: "ab" + it fills 4, a third char goes on.
            let line = format!("ab{e}cd");
            assert_eq!(
                wrap(&line, 4),
                vec![format!("ab{e}"), "cd".to_owned()],
                "{e:?}"
            );
            assert_eq!(
                wrap(&line, 3),
                vec!["ab".to_owned(), format!("{e}c"), "d".to_owned()],
                "{e:?}"
            );
        }
        // Text presentation (VS15) stays one column; an accent adds none.
        assert_eq!(wrap("ab\u{2764}\u{fe0e}c", 4), vec!["ab\u{2764}\u{fe0e}c"]);
        assert_eq!(wrap("abe\u{301}d", 4), vec!["abe\u{301}d"]);
        // Flags pair from the line's start: three regional indicators are
        // a flag and one more.
        assert_eq!(wrap("🇫🇮🇸", 2), vec!["🇫🇮", "🇸"]);
    }

    /// The status bar's column counts grapheme clusters; Go to Line's
    /// column finds the same place (#624).
    #[test]
    fn columns_count_clusters() {
        let text = "x\n1 \u{2764}\u{fe0f} 👨\u{200d}👩\u{200d}👧 e\u{301}!\r\nabc";
        let rope = Rope::from_str(text);
        let line1 = rope.line_to_char(1);
        // Chars of line 1: "1", " ", ❤ FE0F, " ", 👨 ZWJ 👩 ZWJ 👧, " ", e U+301, "!".
        let at = |chars: usize| line_column(&rope, line1 + chars);
        assert_eq!(at(0), (1, 0));
        assert_eq!(at(2), (1, 2));
        assert_eq!(at(4), (1, 3), "after ❤️: one column");
        assert_eq!(at(10), (1, 5), "after the family: one column");
        assert_eq!(at(13), (1, 7), "after é: one column");
        assert_eq!(at(14), (1, 8));
        for (col, chars) in [(0, 0), (3, 4), (5, 10), (7, 13), (8, 14), (99, 14)] {
            assert_eq!(char_column(&rope, 1, col), chars, "column {col}");
        }
        // ASCII lines: columns are chars.
        assert_eq!(line_column(&rope, rope.line_to_char(2) + 2), (2, 2));
        assert_eq!(char_column(&rope, 2, 2), 2);
        assert_eq!(char_column(&rope, 9, 2), 0);
    }

    /// `RowMap::build` times for #624 (run with `cargo test -p text3-core
    /// --release --locked build_time_probe -- --ignored --nocapture`):
    /// one line of 10 MB (ASCII words, no whitespace, Finnish, Japanese)
    /// at 120 columns, and 40 MB of lines up to 80 columns (Cyrillic,
    /// Greek, Japanese) at 100 columns; medians of 9.
    #[test]
    #[ignore = "measurement"]
    fn build_time_probe() {
        let mut words = String::new();
        let mut n = 0usize;
        while words.len() < 10 << 20 {
            let mut k = n + 26 * 26;
            while k > 0 {
                words.push(char::from(b'a' + (k % 26) as u8));
                k /= 26;
            }
            words.push(' ');
            n += 1;
        }
        let long = [
            ("10 MB line, ASCII words", words),
            (
                "10 MB line, no whitespace",
                "0123456789abcdef".repeat(650_000),
            ),
            (
                "10 MB line, Finnish",
                "Hyvää päivää, tämä on pitkä suomenkielinen rivi jossa on ääkkösiä. "
                    .repeat(150_000),
            ),
            (
                "10 MB line, Japanese",
                "日本語のテキストです。これは長い行で、折り返しのテストに使います。"
                    .repeat(110_000),
            ),
        ];
        let lines = |sentence: &str| {
            let mut text = String::new();
            let mut line = String::new();
            while text.len() < 40 << 20 {
                for w in sentence.split(' ') {
                    if line.chars().count() + w.chars().count() >= 80 {
                        text.push_str(line.trim_end());
                        text.push('\n');
                        line.clear();
                    }
                    line.push_str(w);
                    line.push(' ');
                }
            }
            text
        };
        let short = [
            (
                "40 MB of lines, Cyrillic",
                lines(
                    "Съешь же ещё этих мягких французских булок, да выпей чаю. Широкая электрификация южных губерний даст мощный толчок подъёму сельского хозяйства.",
                ),
            ),
            (
                "40 MB of lines, Greek",
                lines(
                    "Ξεσκεπάζω την ψυχοφθόρα βδελυγμία. Τάχιστη αλώπηξ βαφής ψημένη γη, δρασκελίζει υπέρ νωθρού κυνός.",
                ),
            ),
            (
                "40 MB of lines, Japanese",
                lines(
                    "いろはにほへと ちりぬるを わかよたれそ つねならむ うゐのおくやま けふこえて あさきゆめみし ゑひもせす 日本語の 文章 です",
                ),
            ),
        ];
        for (name, text, cols) in long
            .into_iter()
            .map(|(n, t)| (n, t, 120))
            .chain(short.into_iter().map(|(n, t)| (n, t, 100)))
        {
            let rope = Rope::from_str(&text);
            let mut times = Vec::new();
            for _ in 0..9 {
                let t = std::time::Instant::now();
                let m = RowMap::build(&rope, &FoldMap::default(), cols);
                times.push(t.elapsed().as_secs_f64() * 1e3);
                assert!(m.len() > 1);
            }
            times.sort_by(f64::total_cmp);
            eprintln!("BUILD {name}: {:.1} ms", times[4]);
        }
    }

    /// A `simple` char never joins a neighbour that is simple too: so
    /// such runs need no segmentation (#624).
    #[test]
    fn simple_chars_never_join() {
        let simples: Vec<char> = ('\0'..='\u{FFFF}')
            .filter(|&c| simple(c) && c != '\r')
            .collect();
        let probes = [
            'a', ' ', '\t', 'ä', 'Ж', 'Ω', 'ἀ', 'ạ', '日', 'カ', 'ー', 'ゝ', '가', '，', '、', '—',
            '\u{a0}', '\u{3000}',
        ];
        let mut s = String::new();
        for &c in &simples {
            for &n in probes.iter().chain([c].iter()) {
                for (x, y) in [(c, n), (n, c)] {
                    s.clear();
                    s.push(x);
                    s.push(y);
                    assert_eq!(s.graphemes(true).count(), 2, "{x:?} {y:?}");
                }
            }
        }
    }

    /// `RowMap::build` wraps a long line spread over many rope chunks as
    /// the whole line's clusters say (chunk edges inside runs that join).
    #[test]
    fn long_lines_across_chunks_follow_the_clusters() {
        let pieces = [
            "a",
            "word ",
            " ",
            "日本",
            "e\u{301}",
            "\u{2764}\u{fe0f}",
            "👍🏽",
            "🇫",
            "🇮",
            "👨\u{200d}👩\u{200d}👧",
            "\u{1100}\u{1161}",
            "\u{11a8}",
            "Ж ",
            "\u{915}\u{903}",
            "\u{fe0f}",
            "ä",
        ];
        let mut rnd = rng(0x0624_c4a7);
        for round in 0..12 {
            let mut line = String::new();
            while line.len() < 6000 {
                line.push_str(pieces[rnd(pieces.len())]);
            }
            let rope = Rope::from_str(&format!("{line}\nend"));
            assert!(rope.chunks().count() > 3);
            let cols = [3, 8, 40, 100][round % 4];
            let map = RowMap::build(&rope, &FoldMap::default(), cols);
            let rows: Vec<String> = (0..map.len())
                .filter_map(|r| map.row(r))
                .filter(|r| r.line == 0)
                .map(|r| rope.slice(r.start..r.end).to_string())
                .collect();
            assert_eq!(rows, reference_rows(&line, cols), "round {round}");
        }
    }

    /// `RowMap::build`'s one-row check never counts a cluster narrower
    /// than it is: each char its own width but at least one column.
    #[test]
    fn one_row_bound_covers_every_cluster() {
        let samples = [
            "\u{2764}\u{fe0f}",
            "\u{2764}\u{fe0e}",
            "👍🏽",
            "👨\u{200d}👩\u{200d}👧",
            "👨\u{200d}🦰",
            "1\u{fe0f}\u{20e3}",
            "#\u{20e3}",
            "🇫🇮",
            "e\u{301}",
            "\u{1100}\u{1161}\u{11a8}",
            "\u{915}\u{903}",
            "\u{600}1",
            "日\u{200d}本",
            "\u{1f3f3}\u{fe0f}\u{200d}\u{1f308}",
            "\u{a9}\u{fe0f}",
            "a\u{fe0f}",
        ];
        for s in samples {
            for g in s.graphemes(true) {
                let bound: usize = g
                    .chars()
                    .map(|c| {
                        if c.is_ascii() {
                            width(c)
                        } else {
                            c.width().unwrap_or(0).max(1)
                        }
                    })
                    .sum();
                assert!(Unit::of_str(g).width <= bound, "{g:?}");
            }
        }
    }

    /// The Latin and CJK shortcuts measure as the tables do.
    #[test]
    fn simple_latin_measures_as_the_tables() {
        for c in ('\u{A0}'..'\u{FFFF}').filter(|&c| simple(c)) {
            assert_eq!(Unit::of_simple(c), Unit::of_char(c), "{c:?}");
        }
    }

    /// The wrap agrees with one made from the line's grapheme clusters as
    /// `unicode-segmentation` splits the whole line, on random text full
    /// of sequences, accents, wide chars and ASCII, at many widths.
    #[test]
    fn rows_follow_the_whole_lines_clusters() {
        let pieces = [
            "a",
            "bb ",
            "word ",
            " ",
            "\t",
            "日本",
            "é",
            "e\u{301}",
            "\u{2764}\u{fe0f}",
            "\u{2764}\u{fe0e}",
            "👍🏽",
            "👨\u{200d}👩\u{200d}👧",
            "1\u{fe0f}\u{20e3}",
            "🇫",
            "🇮",
            "\u{200d}",
            "\u{fe0f}",
            "\u{301}",
            "x\u{200d}y",
            "ä ö ",
            // Hangul jamo (L, V, T), a Prepend char, a spacing mark, a
            // joiner between Han, Greek Extended, kana marks.
            "\u{1100}",
            "\u{1161}",
            "\u{11a8}",
            "\u{1100}\u{1161}\u{11a8}",
            "\u{600}1",
            "\u{915}\u{903}",
            "\u{903}",
            "日\u{200d}本",
            "ἀ",
            "ゝ",
            "ー",
            "Ж",
        ];
        let mut rnd = rng(0x0624_0624);
        for round in 0..300 {
            let mut line = String::new();
            for _ in 0..rnd(80) {
                line.push_str(pieces[rnd(pieces.len())]);
            }
            let cols = [1, 2, 3, 5, 8, 13, 40][round % 7];
            let got: Vec<String> = wrap_line(line.chars(), cols)
                .into_iter()
                .map(|r| line.chars().skip(r.start).take(r.end - r.start).collect())
                .collect();
            assert_eq!(got, reference_rows(&line, cols), "{line:?} at {cols}");
        }
        // Thousands of marks on one letter come in pieces, quickly.
        let marks = format!("a{}b c", "\u{301}".repeat(3000));
        let rows = wrap_line(marks.chars(), 10);
        assert_eq!(rows.last().unwrap().end, marks.chars().count());
    }

    #[test]
    fn segments_cover_the_line_exactly() {
        let s = "The quick brown fox jumps over the lazy dog, again and again.";
        for cols in 1..70 {
            let rows = wrap_line(s.chars(), cols);
            assert_eq!(rows[0].start, 0);
            assert_eq!(rows.last().unwrap().end, s.chars().count());
            for w in rows.windows(2) {
                assert_eq!(w[0].end, w[1].start, "contiguous at {cols}");
                assert!(w[0].end > w[0].start, "non-empty at {cols}");
            }
        }
    }

    #[test]
    fn row_map_with_folds() {
        let rope = Rope::from_str("aaaa bbbb\nx\n  y\n  z\nlast line here\n");
        let folds = FoldMap::new(std::iter::once(3..4).collect());
        let m = RowMap::build(&rope, &folds, 5);
        let rows: Vec<(usize, usize, usize, bool)> = (0..m.len())
            .map(|r| m.row(r).map(|r| (r.line, r.start, r.end, r.last)).unwrap())
            .collect();
        assert_eq!(
            rows,
            vec![
                (0, 0, 5, false),
                (0, 5, 9, true),
                (1, 0, 1, true),
                (2, 0, 3, true),
                (4, 0, 5, false),
                (4, 5, 10, false),
                (4, 10, 14, true),
                (5, 0, 0, true),
            ]
        );
        assert_eq!(m.row_of(0, 4), 0);
        assert_eq!(m.row_of(0, 5), 1, "boundary belongs to the next row");
        assert_eq!(m.row_of(0, 9), 1, "line end stays on the last row");
        assert_eq!(m.row_of(3, 0), 3, "hidden line maps to its fold's row");
        assert_eq!(m.row_of(4, 14), 6);
    }

    /// Folds as the editor keeps them: header positions that follow edits,
    /// each hiding the next two lines.
    fn folds_at(rope: &Rope, headers: &[usize]) -> FoldMap {
        let lines = rope.len_lines();
        FoldMap::new(
            headers
                .iter()
                .map(|&p| rope.char_to_line(p.min(rope.len_chars())) + 1)
                .map(|l| l.min(lines)..(l + 2).min(lines))
                .collect(),
        )
    }

    #[test]
    fn build_matches_wrapping_every_line_char_by_char() {
        // The one-row shortcut (#290) must give the same rows as wrapping.
        let text = "short\n\tTab\r\nexactly ten\n0123456789\nlong line that wraps here\n\
                    \u{4e2d}\u{6587}\u{5b57}\u{7b26}\u{4e32}\u{957f}\n\n\r\nlast";
        let rope = Rope::from_str(text);
        let folds = FoldMap::default();
        for cols in [1, 4, 10, 11, 80] {
            let map = RowMap::build(&rope, &folds, cols);
            let mut want = Vec::new();
            for line in 0..rope.len_lines() {
                let start = rope.line_to_char(line);
                let end = line_content_end(&rope, line);
                let segs = wrap_line(rope.slice(start..end).chars(), cols);
                let n = segs.len();
                for (k, r) in segs.into_iter().enumerate() {
                    want.push(Row {
                        line,
                        start: r.start,
                        end: r.end,
                        last: k + 1 == n,
                    });
                }
            }
            let got: Vec<Row> = (0..map.len()).filter_map(|r| map.row(r)).collect();
            assert_eq!(got, want, "cols {cols}");
        }
    }

    /// Edits inside long lines wrap again only the rows around them and
    /// end in the same rows as a full wrap (#553): words longer than a
    /// row, runs of whitespace, tabs, wide and zero-width chars, edits at
    /// row edges, edits that join or split lines, and folded lines after
    /// the long one.
    #[test]
    fn edits_in_long_lines_equal_a_full_build() {
        let mut rnd = rng(0x05ee_d553);
        let pieces = [
            "a",
            "bb ",
            "word ",
            "  ",
            "\t",
            "日本",
            "e\u{301}",
            "longerwordthatwraps",
            "averyveryveryverylongwordthatislongerthananyrowofthis ",
            "x",
            " ",
            "ä ö ",
            "\u{2764}\u{fe0f}",
            "👍🏽 ",
            "👨\u{200d}👩\u{200d}👧",
            "🇫🇮",
            "\u{fe0f}",
        ];
        let piece = |rnd: &mut dyn FnMut(usize) -> usize| pieces[rnd(pieces.len())];
        let mut fast = 0;
        for round in 0..24 {
            let cols = [3, 7, 12, 40, 80, 120][round % 6];
            let mut text = String::new();
            for l in 0..3 {
                // Line 1 is long; the others short.
                let n = if l == 1 { 1500 + rnd(1500) } else { rnd(8) };
                for _ in 0..n {
                    text.push_str(piece(&mut rnd));
                }
                text.push('\n');
            }
            text.push_str("tail\n  folded a\n  folded b\n");
            let mut rope = Rope::from_str(&text);
            let lines = rope.len_lines();
            // With folds, the long line is a fold's header: the lines right
            // after it are hidden (and must follow its rows).
            let folds = if round % 2 == 1 {
                folds_at(&rope, &[rope.line_to_char(1)])
            } else {
                FoldMap::default()
            };
            let mut map = RowMap::build(&rope, &folds, cols);
            for _ in 0..40 {
                let line = if rnd(8) == 0 { rnd(lines) } else { 1 };
                let ls = rope.line_to_char(line);
                let len = rope.line(line).len_chars();
                let s = ls + rnd(len + 1);
                let e = (s + rnd(30)).min(rope.len_chars());
                let mut ins = String::new();
                for _ in 0..rnd(4) {
                    ins.push_str(piece(&mut rnd));
                }
                match rnd(20) {
                    0 => ins.push('\n'),
                    1 => ins.push('\r'),
                    _ => {}
                }
                let mut new = rope.clone();
                new.remove(s..e);
                new.insert(s, &ins);
                let n = ins.chars().count();
                let new_folds = if new.len_lines() == lines && round % 2 == 1 {
                    folds_at(&new, &[new.line_to_char(1)])
                } else {
                    FoldMap::default()
                };
                let fresh = RowMap::build(&new, &new_folds, cols);
                WRAPPED.with(|w| w.set(0));
                if map.update(&rope, &folds, &new, &new_folds, cols, &[(s..e, n)]) {
                    assert_eq!(
                        map, fresh,
                        "round {round}, {cols} columns, {s}..{e} -> {ins:?}"
                    );
                    if line == 1 && WRAPPED.with(|w| w.get()) < len / 2 {
                        fast += 1;
                    }
                } else {
                    map = fresh;
                }
                if new.len_lines() != lines {
                    // Keep the shape: back to the old text.
                    map = RowMap::build(&rope, &folds, cols);
                    continue;
                }
                rope = new;
            }
        }
        assert!(fast > 600, "{fast} of 960 edits wrapped only around them");
    }

    /// Typing in a wrapped line of a megabyte of words reads a few rows of
    /// it, not the whole line (#553).
    #[test]
    fn typing_in_a_huge_line_wraps_a_few_rows() {
        let mut rnd = rng(553);
        let mut line = String::new();
        while line.len() < 1 << 20 {
            for _ in 0..1 + rnd(12) {
                line.push(char::from(b'a' + rnd(26) as u8));
            }
            line.push(if rnd(9) == 0 { ',' } else { ' ' });
            if rnd(15) == 0 {
                line.push(' ');
            }
        }
        let rope = Rope::from_str(&line);
        let none = FoldMap::default();
        let mut map = RowMap::build(&rope, &none, 80);
        for at in [0, 5, 500_000, line.len() - 3, line.len()] {
            for ins in ["x", " ", "word ", ""] {
                let mut new = rope.clone();
                let e = if ins.is_empty() {
                    (at + 1).min(line.len())
                } else {
                    at
                };
                new.remove(at..e);
                new.insert(at, ins);
                WRAPPED.with(|w| w.set(0));
                assert!(map.update(&rope, &none, &new, &none, 80, &[(at..e, ins.len())]));
                let read = WRAPPED.with(|w| w.get());
                assert!(read < 1000, "{read} chars wrapped for {ins:?} at {at}");
                assert_eq!(map, RowMap::build(&new, &none, 80), "{ins:?} at {at}");
                map = RowMap::build(&rope, &none, 80);
            }
        }
    }

    /// Edits at the first and last char of a long line between other
    /// lines (LF and CRLF) wrap only the rows around them; one that takes
    /// the line break joins lines and still ends in a full wrap's rows.
    #[test]
    fn edits_at_a_long_lines_ends_wrap_a_few_rows() {
        let mut rnd = rng(0x0553_00ed);
        let mut long = String::new();
        while long.len() < 1 << 20 {
            for _ in 0..1 + rnd(12) {
                long.push(char::from(b'a' + rnd(26) as u8));
            }
            long.push(' ');
        }
        let none = FoldMap::default();
        for brk in ["\n", "\r\n"] {
            let text = format!("short{brk}{long}{brk}after{brk}");
            let rope = Rope::from_str(&text);
            let start = rope.line_to_char(1);
            let end = start + long.chars().count();
            // (range replaced, text, wraps only a few rows)
            let edits: [(Range<usize>, &str, bool); 7] = [
                (start..start, "x", true),
                (start..start + 1, "", true),
                (start..start + 1, "Q", true),
                (end..end, "x", true),
                (end - 1..end, "", true),
                (end - 1..end, " word", true),
                // Delete at the end takes the line break: lines join.
                (end..end + brk.len(), "", false),
            ];
            for (range, ins, few) in edits {
                let mut map = RowMap::build(&rope, &none, 80);
                let mut new = rope.clone();
                new.remove(range.clone());
                new.insert(range.start, ins);
                WRAPPED.with(|w| w.set(0));
                assert!(map.update(&rope, &none, &new, &none, 80, &[(range.clone(), ins.len())]));
                let read = WRAPPED.with(|w| w.get());
                assert!(
                    !few || read < 1000,
                    "{read} chars wrapped for {range:?} {ins:?}"
                );
                assert_eq!(
                    map,
                    RowMap::build(&new, &none, 80),
                    "{brk:?} {range:?} {ins:?}"
                );
            }
        }
    }

    /// Finish all waiting rows of `m`, a part at a time.
    fn finish_all(m: &mut RowMap, rope: &Rope, folds: &FoldMap, cols: usize) -> usize {
        let mut steps = 0;
        while !m.finish(rope, folds, cols, 50_000) {
            steps += 1;
            assert!(steps < 10_000);
        }
        steps
    }

    /// An edit that moves every later row of a long line (minified JSON,
    /// a repeated sentence) wraps only a little past it at once; the rest
    /// waits and is wrapped a part at a time, ending in a full wrap's
    /// rows (#633). Typing on meanwhile keeps the waiting rows waiting.
    #[test]
    fn rows_after_an_edit_wait_and_finish() {
        let none = FoldMap::default();
        let mut json = String::from("[");
        let mut n = 0;
        while json.len() < 1 << 20 {
            json.push_str(&format!(
                "{{\"id\":{n},\"name\":\"item{n}\",\"tags\":[\"a\",\"b\"]}},"
            ));
            n += 1;
        }
        json.push_str("{}]");
        let sentence = "Lorem ipsum dolor sit amet, consectetur adipiscing elit. ".repeat(18_000);
        for (name, line) in [("json", json), ("sentence", sentence)] {
            let text = format!("first\n{line}\nlast\n");
            let mut rope = Rope::from_str(&text);
            let start = rope.line_to_char(1);
            let mut map = RowMap::build(&rope, &none, 100);
            // Typing a few chars near the line's start, one at a time.
            for k in 0..5 {
                let at = start + 10 + k;
                let mut new = rope.clone();
                new.insert(at, "x");
                WRAPPED.with(|w| w.set(0));
                assert!(
                    map.update(&rope, &none, &new, &none, 100, &[(at..at, 1)]),
                    "{name}"
                );
                let read = WRAPPED.with(|w| w.get());
                assert!(read < 2 * EDIT_AHEAD, "{name}: {read} chars wrapped");
                rope = new;
            }
            assert!(map.is_pending(), "{name}: nothing waits");
            // Rows near the edit are already the full wrap's.
            let fresh = RowMap::build(&rope, &none, 100);
            let first = map.first[1] as usize;
            for r in first..first + 50 {
                assert_eq!(map.row(r), fresh.row(r), "{name}: row {r}");
            }
            let steps = finish_all(&mut map, &rope, &none, 100);
            assert!(steps > 3, "{name}: finished in {steps}");
            assert_eq!(map, fresh, "{name}");
        }
    }

    /// Rows waiting in a long line, then an edit on a short line, Enter in
    /// the long line and an edit that joins lines: each updates in place
    /// (the waiting rows wrapped first) and equals a full build.
    #[test]
    fn other_edits_while_rows_wait_update_in_place() {
        let none = FoldMap::default();
        let long = "0123456789abcdef".repeat(40_000);
        let base = Rope::from_str(&format!("short line\n{long}\nlast\n"));
        let start = base.line_to_char(1);
        let edits: [(std::ops::Range<usize>, &str); 4] = [
            (2..2, "x"),
            (start + 500..start + 500, "\n"),
            (start - 1..start, ""),
            (start + 300_000..start + 300_000, "\n"),
        ];
        for (range, ins) in edits {
            let mut rope = base.clone();
            let mut map = RowMap::build(&rope, &none, 80);
            let mut new = rope.clone();
            new.insert(start + 10, "y");
            assert!(map.update(
                &rope,
                &none,
                &new,
                &none,
                80,
                &[(start + 10..start + 10, 1)]
            ));
            assert!(map.is_pending());
            rope = new;
            let mut new = rope.clone();
            new.remove(range.clone());
            new.insert(range.start, ins);
            let n = ins.chars().count();
            assert!(
                map.update(&rope, &none, &new, &none, 80, &[(range.clone(), n)]),
                "{range:?} {ins:?}"
            );
            let mut map2 = map.clone();
            finish_all(&mut map2, &new, &none, 80);
            assert_eq!(map2, RowMap::build(&new, &none, 80), "{range:?} {ins:?}");
        }
    }

    /// Edits, waiting rows and parts of the finishing in random order,
    /// with folds after the long line and edits on other lines: once
    /// finished, the rows are a full wrap's.
    #[test]
    fn waiting_rows_survive_random_edits() {
        let mut rnd = rng(0x0633_0633);
        let none = FoldMap::default();
        for round in 0..6 {
            let unit = [
                "0123456789abcdef",
                "ab cd ef gh ",
                "{\"k\":1,\"v\":[2,3]},",
                "日本語",
            ][round % 4];
            let mut text = String::from("head\n");
            text.push_str(&unit.repeat(300_000 / unit.len()));
            text.push_str("\ntail\n  a\n  b\n");
            let mut rope = Rope::from_str(&text);
            let folds = if round % 2 == 1 {
                folds_at(&rope, &[rope.line_to_char(1)])
            } else {
                none.clone()
            };
            let cols = [7, 40, 100][round % 3];
            let mut map = RowMap::build(&rope, &folds, cols);
            for _ in 0..60 {
                match rnd(4) {
                    0 => {
                        map.finish(&rope, &folds, cols, 1 + rnd(40_000));
                    }
                    _ => {
                        let line = if rnd(10) == 0 {
                            rnd(rope.len_lines())
                        } else {
                            1
                        };
                        let ls = rope.line_to_char(line);
                        let len = rope.line(line).len_chars().saturating_sub(1);
                        let s = ls + rnd(len + 1);
                        let e = (s + rnd(4)).min(ls + len);
                        let ins = ["x", "", "yy", " ", "\u{2764}\u{fe0f}", "\n"][rnd(6)];
                        let mut new = rope.clone();
                        new.remove(s..e);
                        new.insert(s, ins);
                        if new.len_lines() != rope.len_lines() {
                            continue;
                        }
                        let n = ins.chars().count();
                        if !map.update(&rope, &folds, &new, &folds, cols, &[(s..e, n)]) {
                            map = RowMap::build(&new, &folds, cols);
                        }
                        rope = new;
                    }
                }
            }
            finish_all(&mut map, &rope, &folds, cols);
            assert_eq!(map, RowMap::build(&rope, &folds, cols), "round {round}");
        }
    }

    /// Text where an edit moves every row after it (one repeated sentence,
    /// or no whitespace at all) is wrapped again to the line's end, and
    /// still ends in a full wrap's rows.
    #[test]
    fn edits_that_move_every_later_row_still_match() {
        let none = FoldMap::default();
        for line in [
            "Lorem ipsum dolor sit amet, consectetur adipiscing elit. ".repeat(200),
            "0123456789abcdef".repeat(800),
        ] {
            let rope = Rope::from_str(&line);
            for at in [0, 3, 6000, line.len()] {
                let mut map = RowMap::build(&rope, &none, 80);
                let mut new = rope.clone();
                new.insert(at, "x");
                assert!(map.update(&rope, &none, &new, &none, 80, &[(at..at, 1)]));
                assert_eq!(map, RowMap::build(&new, &none, 80), "at {at}");
            }
        }
    }

    #[test]
    fn updates_equal_a_full_build_after_random_edits() {
        use crate::{Change, Document, Transaction};
        let mut seed = 0x2545_f491_4f6c_dd1du64;
        let mut rnd = move |n: usize| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed % n.max(1) as u64) as usize
        };
        let pieces = [
            "a",
            "bb ",
            "word ",
            "\n",
            "\r\n",
            "\r",
            "\t",
            "日本",
            "  ",
            "longerword",
        ];
        let mut updated = 0;
        for round in 0..40 {
            let cols = [3, 7, 12, 40][round % 4];
            let with_folds = round % 2 == 1;
            let mut text = String::new();
            for _ in 0..rnd(60) {
                text.push_str(pieces[rnd(pieces.len())]);
            }
            let mut doc = Document::from_saved_text(&text);
            let mut headers: Vec<usize> = if with_folds {
                (0..3).map(|_| rnd(doc.len_chars() + 1)).collect()
            } else {
                Vec::new()
            };
            let mut rope = doc.rope().clone();
            let mut folds = folds_at(&rope, &headers);
            let mut map = RowMap::build(&rope, &folds, cols);
            let mut rev = doc.revision();
            for _ in 0..30 {
                match rnd(6) {
                    0 if doc.can_undo() => {
                        doc.undo();
                    }
                    1 if doc.can_redo() => {
                        doc.redo();
                    }
                    _ => {
                        let len = doc.len_chars();
                        let s = rnd(len + 1);
                        let e = (s + rnd(6)).min(len);
                        let mut ins = String::new();
                        for _ in 0..rnd(3) {
                            ins.push_str(pieces[rnd(pieces.len())]);
                        }
                        doc.apply(&Transaction::single(Change::replace(s..e, ins)))
                            .unwrap();
                    }
                }
                assert!(doc.map_since(rev, &mut headers));
                let new_folds = folds_at(doc.rope(), &headers);
                let edits = doc.edits_since(rev).unwrap();
                let fresh = RowMap::build(doc.rope(), &new_folds, cols);
                if map.update(&rope, &folds, doc.rope(), &new_folds, cols, &edits) {
                    updated += 1;
                    assert_eq!(
                        map,
                        fresh,
                        "round {round}, {cols} columns: {:?}",
                        doc.text()
                    );
                } else {
                    map = fresh;
                }
                rope = doc.rope().clone();
                folds = new_folds;
                rev = doc.revision();
            }
        }
        assert!(
            updated > 900,
            "most edits update in place ({updated} of 1200)"
        );
    }

    #[test]
    fn a_fold_toggle_away_from_the_edit_needs_a_build() {
        let old = Rope::from_str("a\nb\nc\nd\ne\n");
        let new = Rope::from_str("ax\nb\nc\nd\ne\n");
        let none = FoldMap::default();
        let mut m = RowMap::build(&old, &none, 10);
        let folded = FoldMap::new(std::iter::once(3..5).collect());
        assert!(!m.update(&old, &none, &new, &folded, 10, &[(1..1, 1)]));
        assert_eq!(m, RowMap::build(&old, &none, 10), "left alone");
        assert!(m.update(&old, &none, &new, &none, 10, &[(1..1, 1)]));
        assert_eq!(m, RowMap::build(&new, &none, 10));
    }

    /// The rows as wrapping each line of `rope.lines()` gives them (the
    /// build before #547), to check the scanning build against.
    fn build_by_lines(rope: &Rope, folds: &FoldMap, cols: usize) -> RowMap {
        let mut b = Builder {
            rows: Vec::new(),
            first: Vec::new(),
            last_visible: 0,
            base: 0,
        };
        for (line, slice) in rope.lines().enumerate() {
            b.line_slice(slice, folds, cols, 4, line);
        }
        RowMap {
            rows: b.rows,
            first: b.first,
            line0: 0,
            pending: None,
            tab: 4,
        }
    }

    /// Text of random pieces: every line break Ropey knows, tabs,
    /// controls, wide and combining characters, long words and spaces.
    fn random_text(rnd: &mut impl FnMut(usize) -> usize, pieces: usize) -> String {
        const PIECES: [&str; 24] = [
            "a",
            "bb ",
            "word ",
            "\n",
            "\r\n",
            "\r",
            "\u{0B}",
            "\u{0C}",
            "\u{85}",
            "\u{2028}",
            "\u{2029}",
            "\t",
            "\u{1}",
            "\u{7f}",
            "日本",
            "é",
            "e\u{301}",
            "  ",
            "longerwordthatwraps",
            "0123456789abcdef",
            "ä ö ",
            "\u{1F600}",
            "x\ty",
            "        ",
        ];
        let mut text = String::new();
        for _ in 0..pieces {
            text.push_str(PIECES[rnd(PIECES.len())]);
        }
        text
    }

    fn rng(mut seed: u64) -> impl FnMut(usize) -> usize {
        move |n: usize| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed % n.max(1) as u64) as usize
        }
    }

    #[test]
    fn scanning_build_matches_wrapping_each_line() {
        let mut rnd = rng(0x9e37_79b9_7f4a_7c15);
        for round in 0..300 {
            // Long texts span many chunks; ropes grown by inserts cut
            // them in other places.
            let n = [3, 40, 400, 3000][round % 4];
            let text = random_text(&mut rnd, n);
            let rope = if round % 3 == 0 {
                let mut r = Rope::new();
                let mut rest = text.as_str();
                while !rest.is_empty() {
                    let mut k = (1 + rnd(40)).min(rest.len());
                    while !rest.is_char_boundary(k) {
                        k += 1;
                    }
                    let at = if rnd(2) == 0 {
                        r.len_chars()
                    } else {
                        rnd(r.len_chars() + 1)
                    };
                    r.insert(at, &rest[..k]);
                    rest = &rest[k..];
                }
                r
            } else {
                Rope::from_str(&text)
            };
            let lines = rope.len_lines();
            let folds = if round % 2 == 1 {
                FoldMap::new(
                    (0..rnd(4))
                        .map(|_| {
                            let a = 1 + rnd(lines);
                            a..(a + 1 + rnd(3)).min(lines)
                        })
                        .filter(|r| r.start < r.end)
                        .collect(),
                )
            } else {
                FoldMap::default()
            };
            for cols in [1, 2, 5, 8, 13, 80] {
                assert_eq!(
                    RowMap::build(&rope, &folds, cols),
                    build_by_lines(&rope, &folds, cols),
                    "round {round}, {cols} columns: {:?}",
                    rope.to_string()
                );
            }
        }
    }

    #[test]
    fn a_window_has_the_rows_of_its_lines() {
        let mut rnd = rng(0x2545_f491_4f6c_dd1d);
        for round in 0..100 {
            let rope = Rope::from_str(&random_text(&mut rnd, 300));
            let lines = rope.len_lines();
            let folds = if round % 2 == 1 {
                FoldMap::new(vec![2..4, 9..12])
            } else {
                FoldMap::default()
            };
            let cols = [3, 7, 20][round % 3];
            let full = RowMap::build(&rope, &folds, cols);
            let a = rnd(lines);
            if folds.is_hidden(a) {
                continue;
            }
            let b = a + rnd(lines - a + 1);
            let w = RowMap::build_lines(&rope, &folds, cols, a..b);
            assert_eq!(w.lines(), a..b);
            let base = full.row_of(a, 0);
            let end = if b < lines {
                full.row_of(b, 0)
            } else {
                full.len()
            };
            let end = if b < lines && folds.is_hidden(b) {
                // `b` is folded into a line of the window.
                full.rows.partition_point(|r| r.line() < b)
            } else {
                end
            };
            let want: Vec<Row> = (base..end).filter_map(|r| full.row(r)).collect();
            let got: Vec<Row> = (0..w.len()).filter_map(|r| w.row(r)).collect();
            assert_eq!(got, want, "round {round}: lines {a}..{b}");
            for line in a..b {
                for col in [0, 1, 5, 30] {
                    assert_eq!(
                        base + w.row_of(line, col),
                        full.row_of(line, col),
                        "round {round}: line {line} col {col}"
                    );
                }
            }
        }
    }

    #[test]
    #[ignore]
    fn probe_build_time() {
        // Log lines as `scripts/bench/workloads.py` writes them (one row
        // each at 110 columns), 100 MB: #547.
        let mut text = String::new();
        let mut n = 0usize;
        while text.len() < 100 << 20 {
            let s = n % 86400;
            text.push_str(&format!(
                "{n:09} 2026-01-01T{:02}:{:02}:{:02} INFO  worker-{:02} request id={:06} took {} ms ok\n",
                s / 3600,
                s / 60 % 60,
                s % 60,
                n % 16,
                n * 7919 % 100_003,
                n % 977
            ));
            n += 1;
        }
        let rope = Rope::from_str(&text);
        for _ in 0..5 {
            let t = std::time::Instant::now();
            let m = RowMap::build(&rope, &FoldMap::default(), 110);
            let fast = t.elapsed();
            let t = std::time::Instant::now();
            let old = build_by_lines(&rope, &FoldMap::default(), 110);
            eprintln!(
                "100MB log build: {fast:?} (line by line {:?}), rows {}",
                t.elapsed(),
                m.len()
            );
            assert_eq!(m, old);
        }

        let line = "2026-11-28T09:00:14Z INFO api request handled in 12 ms for user 42 with a long tail of words to wrap around\n";
        let text = line.repeat(50_000_000 / line.len());
        let rope = Rope::from_str(&text);
        let t = std::time::Instant::now();
        let m = RowMap::build(&rope, &FoldMap::default(), 80);
        let fast = t.elapsed();
        let t = std::time::Instant::now();
        let old = build_by_lines(&rope, &FoldMap::default(), 80);
        eprintln!(
            "50MB build, every line wrapped: {fast:?} (line by line {:?}), rows {}",
            t.elapsed(),
            m.len()
        );
        assert_eq!(m, old);
        let mut m = m;
        let none = FoldMap::default();
        for (name, at, ins) in [("type", 25_000_000, "x"), ("enter", 25_000_000, "\n")] {
            let mut new = rope.clone();
            new.insert(at, ins);
            let t = std::time::Instant::now();
            assert!(m.update(&rope, &none, &new, &none, 80, &[(at..at, 1)]));
            eprintln!("50MB {name} update: {:?}", t.elapsed());
            m = RowMap::build(&rope, &none, 80);
        }
    }
}
