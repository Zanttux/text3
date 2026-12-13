//! Page layout for printing (docs/adr/0005-printing.md): which part of
//! which line goes on which row of which page. Pure and UI-independent:
//! the platform's print backend measures the font and the paper, turns
//! them into columns and rows, and asks here.
//!
//! Lines wrap at word boundaries like the editor's Word Wrap
//! ([`crate::wrap`]), always, whatever the editor's wrap setting; tabs
//! expand to tab stops; only a line's first row carries its number. Only
//! the first row of each page is stored, so a 100 MB document keeps a few
//! hundred kilobytes, and a page's rows are wrapped again when it is
//! drawn.

use std::ops::Range;

use ropey::Rope;
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

use crate::selection::line_content_end;

/// One printed line: chars `chars` (within the line) of document line
/// `line`. A whole document prints each line whole; a selection prints
/// the selected part of each line it covers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Piece {
    pub line: usize,
    pub chars: Range<usize>,
}

/// What gets printed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Extent {
    /// Every line of the document.
    All,
    /// Parts of lines, in document order (a selection).
    Pieces(Vec<Piece>),
}

impl Extent {
    /// The pieces of `selections` (char ranges of the document, any
    /// order): one per line each selection covers, in document order.
    /// Several selections each start on a new line. Empty selections are
    /// left out.
    pub fn selection(rope: &Rope, selections: &[Range<usize>]) -> Self {
        let mut sorted: Vec<Range<usize>> = selections
            .iter()
            .filter(|r| r.start < r.end)
            .map(|r| r.start.min(rope.len_chars())..r.end.min(rope.len_chars()))
            .collect();
        sorted.sort_by_key(|r| (r.start, r.end));
        let mut pieces = Vec::new();
        for r in sorted {
            let first = rope.char_to_line(r.start);
            let last = rope.char_to_line(r.end);
            for line in first..=last {
                let start = rope.line_to_char(line);
                let end = line_content_end(rope, line);
                let from = r.start.max(start);
                let to = r.end.min(end);
                // A selection ending at the start of a line does not print
                // that line.
                if line == last && line != first && r.end == start {
                    break;
                }
                pieces.push(Piece {
                    line,
                    chars: from.saturating_sub(start)..to.max(from) - start,
                });
            }
        }
        Self::Pieces(pieces)
    }

    fn len(&self, rope: &Rope) -> usize {
        match self {
            Self::All => printed_lines(rope),
            Self::Pieces(p) => p.len(),
        }
    }

    fn piece(&self, rope: &Rope, i: usize) -> Piece {
        match self {
            Self::All => Piece {
                line: i,
                chars: 0..line_content_end(rope, i) - rope.line_to_char(i),
            },
            Self::Pieces(p) => p[i].clone(),
        }
    }

    /// The largest line number printed (1-based).
    fn last_number(&self, rope: &Rope) -> usize {
        match self {
            Self::All => printed_lines(rope),
            Self::Pieces(p) => p.last().map_or(1, |p| p.line + 1),
        }
    }
}

/// Lines of the document, without the empty one after a final line
/// break (it has no number in print, as in other editors).
fn printed_lines(rope: &Rope) -> usize {
    let n = rope.len_lines();
    if n > 1 && rope.line(n - 1).len_chars() == 0 {
        n - 1
    } else {
        n
    }
}

/// Where a page starts: piece `piece`, `offset` chars into it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct PageStart {
    piece: usize,
    offset: usize,
}

/// One printed row: chars `chars` of document line `line`. `first` marks
/// the first row of a piece, which carries the line number.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrintRow {
    pub line: usize,
    pub chars: Range<usize>,
    pub first: bool,
}

/// A document laid out on pages.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Layout {
    extent: Extent,
    starts: Vec<PageStart>,
    /// Columns for text (after the gutter).
    pub text_cols: usize,
    pub rows_per_page: usize,
    /// Columns taken by line numbers and the space after them (0 without).
    pub gutter: usize,
    pub tab: usize,
}

/// Columns for line numbers up to `last` plus one space.
pub fn gutter_width(last: usize) -> usize {
    last.max(1).ilog10() as usize + 2
}

fn width(c: char, col: usize, tab: usize) -> usize {
    match c {
        '\t' => tab - col % tab,
        c => char_width(c),
    }
}

/// One grapheme cluster: a character, or a sequence of them.
enum Unit {
    Char(char),
    Seq(String),
}

/// What rows are made of: a grapheme cluster, or a character where each
/// is one (an ASCII line).
trait Grapheme {
    /// Columns at column `col` with tab stops every `tab`.
    fn width(&self, col: usize, tab: usize) -> usize;
    /// Length in chars.
    fn chars(&self) -> usize;
    fn is_whitespace(&self) -> bool;
}

impl Grapheme for char {
    fn width(&self, col: usize, tab: usize) -> usize {
        width(*self, col, tab)
    }

    fn chars(&self) -> usize {
        1
    }

    fn is_whitespace(&self) -> bool {
        char::is_whitespace(*self)
    }
}

impl Grapheme for Unit {
    /// A character as [`width`]; a sequence as Unicode's width rules give
    /// it (#620): an emoji presentation sequence (`❤` + VS16), a skin
    /// tone, a ZWJ sequence, a flag or a keycap takes 2, a letter with
    /// accents 1.
    fn width(&self, col: usize, tab: usize) -> usize {
        match self {
            Unit::Char(c) => width(*c, col, tab),
            Unit::Seq(s) => s.width(),
        }
    }

    fn chars(&self) -> usize {
        match self {
            Unit::Char(_) => 1,
            Unit::Seq(s) => s.chars().count(),
        }
    }

    fn is_whitespace(&self) -> bool {
        match self {
            Unit::Char(c) => c.is_whitespace(),
            Unit::Seq(s) => s.chars().all(char::is_whitespace),
        }
    }
}

/// The grapheme clusters of a stream of chars. ASCII text goes through
/// one character at a time; only runs around other characters are
/// segmented, about 1 KiB at most at once (a long line is never held
/// whole), the last cluster of a chunk waiting for the next one as it
/// may go on there. A cluster longer than that comes in pieces of about
/// 1 KiB, so time stays linear.
struct Clusters<I> {
    chars: I,
    next: Option<char>,
    buf: String,
    queue: std::collections::VecDeque<Unit>,
}

impl<I: Iterator<Item = char>> Clusters<I> {
    fn new(mut chars: I) -> Self {
        let next = chars.next();
        Self {
            chars,
            next,
            buf: String::new(),
            queue: std::collections::VecDeque::new(),
        }
    }
}

/// Nothing joins `c` to the cluster after it: ASCII after ASCII always
/// breaks, but CR LF.
fn alone(c: char, next: Option<char>) -> bool {
    c.is_ascii() && c != '\r' && next.is_none_or(|n| n.is_ascii())
}

impl<I: Iterator<Item = char>> Iterator for Clusters<I> {
    type Item = Unit;

    fn next(&mut self) -> Option<Unit> {
        const CHUNK: usize = 1024;
        if let Some(u) = self.queue.pop_front() {
            return Some(u);
        }
        loop {
            let c = self.next?;
            self.next = self.chars.next();
            if self.buf.is_empty() && alone(c, self.next) {
                return Some(Unit::Char(c));
            }
            self.buf.push(c);
            let ends = alone(c, self.next) || self.next.is_none();
            if !ends && self.buf.len() < CHUNK {
                continue;
            }
            let mut done = 0;
            let mut it = self.buf.graphemes(true).peekable();
            while let Some(g) = it.next() {
                if !ends && it.peek().is_none() {
                    break;
                }
                let mut cs = g.chars();
                self.queue.push_back(match (cs.next(), cs.next()) {
                    (Some(c), None) => Unit::Char(c),
                    _ => Unit::Seq(g.to_owned()),
                });
                done += g.len();
            }
            if done == 0 && !ends {
                // One cluster of a kilobyte and more (a pile of combining
                // marks): pass it on in pieces rather than segment it
                // again with every character, which takes quadratic time.
                let piece = std::mem::take(&mut self.buf);
                self.queue.push_back(Unit::Seq(piece));
            }
            self.buf.drain(..done);
            if let Some(u) = self.queue.pop_front() {
                return Some(u);
            }
        }
    }
}

/// Columns a printed character takes on its own (tabs aside): 2 for a
/// wide one, 0 for one that combines with the character before it, and
/// 1 otherwise. A sequence is measured as a whole ([`Unit`]); drawing
/// code places characters by [`char_advances`].
fn char_width(c: char) -> usize {
    c.width().unwrap_or(0)
}

/// Char ranges of the printed rows of one line, at most `limit` of them.
/// Same rule as [`crate::wrap::wrap_line`] (break after whitespace, else
/// anywhere; whitespace may hang past the edge), but tabs advance to the
/// next tab stop of `tab` columns from the row's start, and widths are
/// those of grapheme clusters, which rows never split (an emoji sequence
/// takes two columns, #620). Wrapping again from a row's start gives the
/// same rows.
pub fn wrap_rows(
    chars: impl Iterator<Item = char>,
    cols: usize,
    tab: usize,
    limit: usize,
) -> Vec<Range<usize>> {
    let mut rows = Vec::new();
    wrap_units(Clusters::new(chars), cols, tab, limit, &mut rows);
    rows
}

/// [`wrap_rows`] of clusters (or of characters, each one a cluster),
/// into `rows`.
fn wrap_units<G: Grapheme>(
    units: impl Iterator<Item = G>,
    cols: usize,
    tab: usize,
    limit: usize,
    rows: &mut Vec<Range<usize>>,
) {
    let (cols, tab) = (cols.max(1), tab.max(1));
    let (mut start, mut col, mut i) = (0usize, 0usize, 0usize);
    let mut brk: Option<(usize, usize)> = None;
    for g in units {
        let (w, n) = (g.width(col, tab), g.chars());
        if g.is_whitespace() {
            col += w;
            i += n;
            brk = Some((i, col));
            continue;
        }
        if col + w > cols && i > start {
            match brk.filter(|(b, _)| *b > start) {
                Some((b, bcol)) => {
                    rows.push(start..b);
                    start = b;
                    // Only non-whitespace (no tabs) follows the break.
                    col -= bcol;
                }
                None => {
                    rows.push(start..i);
                    start = i;
                    col = 0;
                }
            }
            brk = None;
            if rows.len() >= limit {
                return;
            }
        }
        col += w;
        i += n;
    }
    rows.push(start..i);
}

/// Chars of the line break at the end of `line` (0, 1, or 2 for CRLF).
fn line_break_len(line: ropey::RopeSlice<'_>) -> usize {
    let n = line.len_chars();
    if n >= 2 && line.char(n - 2) == '\r' && line.char(n - 1) == '\n' {
        2
    } else if n >= 1
        && matches!(
            line.char(n - 1),
            '\n' | '\r' | '\u{0B}' | '\u{0C}' | '\u{85}' | '\u{2028}' | '\u{2029}'
        )
    {
        1
    } else {
        0
    }
}

/// Whether `line` is all ASCII (each character its own cluster).
fn is_ascii(line: ropey::RopeSlice<'_>) -> bool {
    line.chunks().all(|c| c.is_ascii())
}

fn piece_chars<'a>(
    rope: &'a Rope,
    piece: &Piece,
    offset: usize,
) -> impl Iterator<Item = char> + 'a {
    let start = piece.chars.start + offset;
    let len = piece.chars.end.saturating_sub(start);
    rope.line(piece.line).chars_at(start).take(len)
}

/// Lays `extent` of `rope` out on pages of `cols` × `rows`. With
/// `line_numbers` the gutter is taken from `cols`.
pub fn paginate(
    rope: &Rope,
    extent: Extent,
    cols: usize,
    rows: usize,
    tab: usize,
    line_numbers: bool,
) -> Layout {
    let gutter = if line_numbers {
        gutter_width(extent.last_number(rope))
    } else {
        0
    };
    let text_cols = cols.saturating_sub(gutter).max(1);
    let rows_per_page = rows.max(1);
    let tab = tab.max(1);
    let mut starts = vec![PageStart {
        piece: 0,
        offset: 0,
    }];
    let mut used = 0;
    // Most lines are ASCII (all of them in most large documents), with
    // every character a cluster. One buffer for every line's rows.
    let all_ascii = rope.len_bytes() == rope.len_chars();
    let mut rows = Vec::new();
    let mut add = |p: usize, line: ropey::RopeSlice<'_>, chars: &mut dyn Iterator<Item = char>| {
        rows.clear();
        if all_ascii || is_ascii(line) {
            wrap_units(chars, text_cols, tab, usize::MAX, &mut rows);
        } else {
            wrap_units(Clusters::new(chars), text_cols, tab, usize::MAX, &mut rows);
        }
        for r in &rows {
            if used == rows_per_page {
                starts.push(PageStart {
                    piece: p,
                    offset: r.start,
                });
                used = 0;
            }
            used += 1;
        }
    };
    match &extent {
        // One pass over the lines (a lookup per line is 6x slower).
        Extent::All => {
            for (p, line) in rope.lines().take(printed_lines(rope)).enumerate() {
                let len = line.len_chars() - line_break_len(line);
                add(p, line, &mut line.chars().take(len));
            }
        }
        Extent::Pieces(pieces) => {
            for (p, piece) in pieces.iter().enumerate() {
                add(p, rope.line(piece.line), &mut piece_chars(rope, piece, 0));
            }
        }
    }
    Layout {
        extent,
        starts,
        text_cols,
        rows_per_page,
        gutter,
        tab,
    }
}

impl Layout {
    /// Number of pages; an empty document still prints one page.
    pub fn pages(&self) -> usize {
        self.starts.len()
    }

    /// Rows of page `n` (0-based), wrapped again from the page's start;
    /// empty past the end. `rope` must be the one laid out.
    pub fn page_rows(&self, rope: &Rope, n: usize) -> Vec<PrintRow> {
        let Some(&start) = self.starts.get(n) else {
            return Vec::new();
        };
        let mut out = Vec::with_capacity(self.rows_per_page);
        let mut piece = start.piece;
        let mut offset = start.offset;
        while out.len() < self.rows_per_page && piece < self.extent.len(rope) {
            let p = self.extent.piece(rope, piece);
            let left = self.rows_per_page - out.len();
            for r in wrap_rows(
                piece_chars(rope, &p, offset),
                self.text_cols,
                self.tab,
                left,
            )
            .into_iter()
            .take(left)
            {
                out.push(PrintRow {
                    line: p.line,
                    chars: p.chars.start + offset + r.start..p.chars.start + offset + r.end,
                    first: offset + r.start == 0,
                });
            }
            piece += 1;
            offset = 0;
        }
        out
    }
}

/// One piece of a printed row: text from column `col` in style `style`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cell<S> {
    pub col: usize,
    pub text: String,
    pub style: S,
}

/// Splits a row (`chars`, the first at char index `first` of its line)
/// into cells placed from column `start`: runs of one-column characters
/// of one style, and every wide character or emoji sequence on its own (a
/// fallback font does not keep the editor font's advance, so they are
/// placed one by one). Tabs become spaces up to the next tab stop of
/// `tab` columns; zero-width characters stay with the character before
/// them. Widths are per grapheme cluster (#620).
pub fn cells<S: Copy + PartialEq>(
    chars: impl Iterator<Item = char>,
    first: usize,
    start: usize,
    tab: usize,
    style: impl Fn(usize) -> S,
) -> Vec<Cell<S>> {
    let tab = tab.max(1);
    let mut out: Vec<Cell<S>> = Vec::new();
    let mut col = 0usize;
    let mut i = 0usize;
    let mut narrow_open = false;
    for g in Clusters::new(chars) {
        let (w, n) = (g.width(col, tab), g.chars());
        let s = style(first + i);
        i += n;
        if w == 0 {
            if let Some(last) = out.last_mut() {
                match &g {
                    Unit::Char(c) => last.text.push(*c),
                    Unit::Seq(t) => last.text.push_str(t),
                }
            }
            continue;
        }
        let narrow = w == 1 || matches!(g, Unit::Char('\t'));
        let text = match g {
            Unit::Char('\t') => " ".repeat(w),
            Unit::Char(c) => c.to_string(),
            Unit::Seq(t) => t,
        };
        match out.last_mut() {
            Some(last) if narrow && narrow_open && last.style == s => last.text.push_str(&text),
            _ => out.push(Cell {
                col: start + col,
                text,
                style: s,
            }),
        }
        narrow_open = narrow;
        col += w;
    }
    out
}

/// Columns each character of a cell's `text` (from [`cells`]) moves the
/// pen on, for drawing code that places characters one by one: a
/// cluster's width on its first character, 0 on the rest, by the rule
/// [`cells`] lays them out with (an emoji sequence 2, an accent 0).
pub fn char_advances(text: &str) -> Vec<usize> {
    let mut out = Vec::with_capacity(text.len());
    for g in Clusters::new(text.chars()) {
        out.push(g.width(0, 1));
        out.extend(std::iter::repeat_n(0, g.chars() - 1));
    }
    out
}

/// The height of a printed row, in points, for a font of `size` points:
/// the font's own line height (ascender − descender + line gap from its
/// `hhea` table, in units of `head`'s units per em) rounded up to a whole
/// point (#677). Every system prints with this row, so a document breaks
/// into the same pages on macOS, Linux and Windows: before, each rounded
/// its own text system's line height up in its own unit, and Windows'
/// DirectWrite in DIPs (1/96 in) printed Fira Code at 12.75 pt rows
/// against 13 pt on macOS. `hhea` is what Core Text and Pango read for
/// these fonts. `index` picks the face of a collection (`ttcf`). `None`
/// when the data is not a font with those tables.
pub fn row_height(font: &[u8], index: u32, size: f64) -> Option<f64> {
    let tables = font_tables(font, index)?;
    let head = tables.get(b"head")?;
    let hhea = tables.get(b"hhea")?;
    let units_per_em = f64::from(be_u16(font, head + 18)?);
    let ascender = f64::from(be_i16(font, hhea + 4)?);
    // Below the baseline whatever its sign: a few fonts store it positive.
    let descender = f64::from(be_i16(font, hhea + 6)?).abs();
    let line_gap = f64::from(be_i16(font, hhea + 8)?).max(0.0);
    if units_per_em <= 0.0 || ascender + descender <= 0.0 {
        return None;
    }
    let natural = (ascender + descender + line_gap) * size / units_per_em;
    (natural > 0.0).then(|| whole_points(natural))
}

/// A line height in points rounded up to a whole point, at least one:
/// the rule of [`row_height`], also for a font only the system can
/// measure. Up to a thousandth of a point over a whole point (float noise
/// in a scaled metric, such as Core Text's 13.0001) stays on it.
pub fn whole_points(natural: f64) -> f64 {
    (natural - 1e-3).ceil().max(1.0)
}

/// Offsets of the tables of face `index` of an OpenType file or
/// collection, by tag.
fn font_tables(font: &[u8], index: u32) -> Option<std::collections::HashMap<[u8; 4], usize>> {
    let start = if font.get(..4)? == b"ttcf" {
        if index >= be_u32(font, 8)? {
            return None;
        }
        let at = 12 + 4 * usize::try_from(index).ok()?;
        usize::try_from(be_u32(font, at)?).ok()?
    } else {
        0
    };
    let count = usize::from(be_u16(font, start + 4)?);
    let mut tables = std::collections::HashMap::new();
    for i in 0..count {
        let record = start + 12 + 16 * i;
        let tag: [u8; 4] = font.get(record..record + 4)?.try_into().ok()?;
        let offset = usize::try_from(be_u32(font, record + 8)?).ok()?;
        tables.insert(tag, offset);
    }
    Some(tables)
}

fn be_u16(b: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_be_bytes(
        b.get(at..at.checked_add(2)?)?.try_into().ok()?,
    ))
}

fn be_i16(b: &[u8], at: usize) -> Option<i16> {
    Some(i16::from_be_bytes(
        b.get(at..at.checked_add(2)?)?.try_into().ok()?,
    ))
}

fn be_u32(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_be_bytes(
        b.get(at..at.checked_add(4)?)?.try_into().ok()?,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A minimal OpenType file: `head` and `hhea` only.
    fn tiny_font(units_per_em: u16, ascender: i16, descender: i16, gap: i16) -> Vec<u8> {
        let mut f = vec![0, 1, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0];
        let head_at = 12 + 2 * 16;
        let hhea_at = head_at + 54;
        for (tag, at, len) in [(b"head", head_at, 54u32), (b"hhea", hhea_at, 36)] {
            f.extend_from_slice(tag);
            f.extend_from_slice(&[0; 4]);
            f.extend_from_slice(&u32::try_from(at).unwrap().to_be_bytes());
            f.extend_from_slice(&len.to_be_bytes());
        }
        f.resize(hhea_at + 36, 0);
        f[head_at + 18..head_at + 20].copy_from_slice(&units_per_em.to_be_bytes());
        f[hhea_at + 4..hhea_at + 6].copy_from_slice(&ascender.to_be_bytes());
        f[hhea_at + 6..hhea_at + 8].copy_from_slice(&descender.to_be_bytes());
        f[hhea_at + 8..hhea_at + 10].copy_from_slice(&gap.to_be_bytes());
        f
    }

    #[test]
    fn the_row_is_the_fonts_own_line_rounded_up_to_a_point() {
        // 2400 units at 1950 per em: 12.31 pt at 10 pt (Fira Code's line).
        let fira = tiny_font(1950, 1800, -600, 0);
        assert_eq!(row_height(&fira, 0, 10.0), Some(13.0));
        // A whole point stays whole (IBM Plex Mono: 1025 / -275 / 0).
        let plex = tiny_font(1000, 1025, -275, 0);
        assert_eq!(row_height(&plex, 0, 10.0), Some(13.0));
        // The line gap counts; a negative one does not.
        assert_eq!(
            row_height(&tiny_font(1000, 800, -200, 150), 0, 10.0),
            Some(12.0)
        );
        assert_eq!(
            row_height(&tiny_font(1000, 800, -200, -150), 0, 10.0),
            Some(10.0)
        );
        assert_eq!(whole_points(10.49), 11.0);
        assert_eq!(whole_points(13.000_000_1), 13.0);
        assert_eq!(whole_points(13.0009), 13.0);
        assert_eq!(whole_points(13.002), 14.0);
        assert_eq!(whole_points(0.2), 1.0);
        // A descender stored positive is still below the baseline.
        assert_eq!(
            row_height(&tiny_font(1000, 800, 200, 0), 0, 10.0),
            Some(10.0)
        );
        // No height at all: no row from the font.
        assert_eq!(row_height(&tiny_font(1000, 0, 0, 0), 0, 10.0), None);
        assert_eq!(row_height(&tiny_font(1000, 0, 0, 300), 0, 10.0), None);
    }

    #[test]
    fn a_collection_face_and_bad_data() {
        let face = tiny_font(1000, 900, -300, 0);
        // A collection of two faces whose second is `face`.
        let mut ttc = b"ttcf".to_vec();
        ttc.extend_from_slice(&[0, 1, 0, 0, 0, 0, 0, 2]);
        let first = 20u32;
        ttc.extend_from_slice(&first.to_be_bytes());
        ttc.extend_from_slice(&first.to_be_bytes());
        let base = ttc.len();
        // Table offsets in a collection are from the file's start.
        let mut moved = face.clone();
        for i in 0..2 {
            let r = 12 + 16 * i + 8;
            let at = u32::from_be_bytes(moved[r..r + 4].try_into().unwrap());
            moved[r..r + 4].copy_from_slice(&(at + u32::try_from(base).unwrap()).to_be_bytes());
        }
        ttc.extend_from_slice(&moved);
        assert_eq!(row_height(&ttc, 1, 10.0), Some(12.0));
        assert_eq!(row_height(&ttc, 0, 10.0), Some(12.0));
        // Past the collection's two faces, where the bytes after the
        // offsets would read as a third.
        assert_eq!(row_height(&ttc, 2, 10.0), None);
        assert_eq!(row_height(&ttc, 5, 10.0), None);
        assert_eq!(row_height(b"not a font", 0, 10.0), None);
        assert_eq!(row_height(&face[..40], 0, 10.0), None);
        assert_eq!(row_height(&tiny_font(0, 900, -300, 0), 0, 10.0), None);
    }

    /// The fonts Text³ ships: the row Core Text's line height gives on
    /// macOS (ascent + descent + leading at 10 pt, rounded up). Hack,
    /// egui's built-in font, is checked in text3-app. The five that set
    /// `USE_TYPO_METRICS` (OS/2 `fsSelection` bit 7), which DirectWrite
    /// and Pango may follow, have typo metrics equal to `hhea`, so the
    /// rule picks no other line height than theirs; Source Code Pro does
    /// not set it.
    #[test]
    fn the_shipped_fonts_rows() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/fonts");
        let typo = |data: &[u8]| {
            let t = font_tables(data, 0).unwrap();
            let os2 = t[b"OS/2"];
            let hhea = t[b"hhea"];
            let i = |at: usize| be_i16(data, at).unwrap();
            let uses = be_u16(data, os2 + 62).unwrap() & 0x80 != 0;
            let typo = i(os2 + 68) - i(os2 + 70) + i(os2 + 72);
            let hhea = i(hhea + 4) - i(hhea + 6) + i(hhea + 8);
            (uses, typo == hhea)
        };
        for (file, uses_typo) in [
            ("CascadiaCode", true),
            ("FiraCode", true),
            ("IBMPlexMono", true),
            ("Inconsolata", true),
            ("JetBrainsMono", true),
            ("SourceCodePro", false),
        ] {
            let data = std::fs::read(dir.join(format!("{file}-Regular.ttf"))).unwrap();
            let (uses, same) = typo(&data);
            assert_eq!(uses, uses_typo, "{file}: USE_TYPO_METRICS");
            if uses {
                assert!(same, "{file}: typo metrics differ from hhea");
            }
        }
        for (file, row) in [
            ("CascadiaCode", 12.0),
            ("FiraCode", 13.0),
            ("IBMPlexMono", 13.0),
            ("Inconsolata", 11.0),
            ("JetBrainsMono", 14.0),
            ("SourceCodePro", 13.0),
        ] {
            let data = std::fs::read(dir.join(format!("{file}-Regular.ttf"))).unwrap();
            assert_eq!(row_height(&data, 0, 10.0), Some(row), "{file}");
        }
    }

    fn rows(rope: &Rope, l: &Layout) -> Vec<Vec<(usize, Range<usize>, bool)>> {
        (0..l.pages())
            .map(|p| {
                l.page_rows(rope, p)
                    .into_iter()
                    .map(|r| (r.line, r.chars, r.first))
                    .collect()
            })
            .collect()
    }

    #[test]
    fn wraps_numbers_first_rows_and_splits_pages() {
        let rope = Rope::from_str("one two three four\n\nx");
        let l = paginate(&rope, Extent::All, 12, 2, 4, true);
        // Gutter: "3" + space = 2 columns, 10 left for text.
        assert_eq!(l.gutter, 2);
        assert_eq!(l.pages(), 2);
        assert_eq!(
            rows(&rope, &l),
            vec![
                vec![(0, 0..8, true), (0, 8..18, false)],
                vec![(1, 0..0, true), (2, 0..1, true)],
            ]
        );
    }

    #[test]
    fn no_character_is_lost() {
        let text = "fn main() {\r\n\tlet s = \"日本語のテキスト\";\r\n    println!(\"{s} {}\", 1 + 2 + 3 + 4 + 5 + 6 + 7);\r\n}\r\n";
        let rope = Rope::from_str(text);
        for cols in [3, 7, 20, 80] {
            for per_page in [1, 2, 5] {
                let l = paginate(&rope, Extent::All, cols, per_page, 4, cols > 10);
                let mut back = String::new();
                let mut last_line = None;
                for p in 0..l.pages() {
                    for r in l.page_rows(&rope, p) {
                        if last_line.is_some_and(|x| x != r.line) {
                            back.push('\n');
                        }
                        assert_eq!(r.first, last_line != Some(r.line));
                        last_line = Some(r.line);
                        back.extend(
                            rope.line(r.line)
                                .chars()
                                .skip(r.chars.start)
                                .take(r.chars.len()),
                        );
                    }
                }
                assert_eq!(
                    back,
                    text.replace("\r\n", "\n").trim_end_matches('\n'),
                    "{cols}×{per_page}"
                );
            }
        }
    }

    #[test]
    fn empty_document_prints_one_page() {
        let rope = Rope::from_str("");
        let l = paginate(&rope, Extent::All, 80, 60, 4, false);
        assert_eq!(l.pages(), 1);
        assert_eq!(rows(&rope, &l), vec![vec![(0, 0..0, true)]]);
    }

    #[test]
    fn wide_characters_take_two_columns() {
        let rope = Rope::from_str("日本語の文章");
        let l = paginate(&rope, Extent::All, 10, 60, 4, false);
        assert_eq!(
            rows(&rope, &l),
            vec![vec![(0, 0..5, true), (0, 5..6, false)]]
        );
    }

    #[test]
    fn tabs_advance_to_tab_stops() {
        assert_eq!(wrap_rows("a\tb".chars(), 80, 4, usize::MAX), vec![0..3]);
        // "a" + tab to 4 + "bcd" = 7 columns: fits 7, not 6.
        assert_eq!(wrap_rows("a\tbcd".chars(), 7, 4, usize::MAX), vec![0..5]);
        assert_eq!(
            wrap_rows("a\tbcd".chars(), 6, 4, usize::MAX),
            vec![0..2, 2..5]
        );
        let c = cells("a\tb".chars(), 0, 3, 8, |_| 0u8);
        assert_eq!(
            c,
            vec![Cell {
                col: 3,
                text: "a       b".into(),
                style: 0
            }]
        );
    }

    #[test]
    fn a_long_line_restarts_mid_line_on_each_page() {
        let line = "word ".repeat(1000);
        let rope = Rope::from_str(&line);
        let l = paginate(&rope, Extent::All, 21, 3, 4, false);
        // 20 columns hold four words (the space hangs): 250 rows.
        assert_eq!(l.pages(), 84);
        let last = l.page_rows(&rope, 83);
        assert_eq!(last.len(), 1);
        assert_eq!(last[0].chars, 4980..5000);
        assert!(!last[0].first);
    }

    #[test]
    fn selections_keep_their_line_numbers() {
        let rope = Rope::from_str("zero\none\ntwo\nthree\nfour\n");
        // "ne\ntw" and all of "four", given out of order.
        let four = rope.line_to_char(4);
        let ext = Extent::selection(&rope, &[four..four + 4, 6..11, 3..3]);
        assert_eq!(
            ext,
            Extent::Pieces(vec![
                Piece {
                    line: 1,
                    chars: 1..3
                },
                Piece {
                    line: 2,
                    chars: 0..2
                },
                Piece {
                    line: 4,
                    chars: 0..4
                },
            ])
        );
        let l = paginate(&rope, ext, 80, 60, 4, true);
        // Numbers up to 5: gutter 2.
        assert_eq!(l.gutter, 2);
        assert_eq!(
            rows(&rope, &l),
            vec![vec![(1, 1..3, true), (2, 0..2, true), (4, 0..4, true)]]
        );
        // A selection ending at a line start leaves that line out.
        let end = rope.line_to_char(2);
        assert_eq!(
            Extent::selection(&rope, std::slice::from_ref(&(5..end))),
            Extent::Pieces(vec![Piece {
                line: 1,
                chars: 0..3
            }])
        );
    }

    #[test]
    fn cells_split_by_width_and_style() {
        let c = cells("ab日本c\u{301}d".chars(), 10, 4, 4, |i| i >= 15);
        let got: Vec<_> = c
            .iter()
            .map(|c| (c.col, c.text.as_str(), c.style))
            .collect();
        assert_eq!(
            got,
            vec![
                (4, "ab", false),
                (6, "日", false),
                (8, "本", false),
                (10, "c\u{301}", false),
                (11, "d", true),
            ]
        );
    }

    /// Emoji sequences are one cluster of two columns, as a terminal or
    /// the system's text views show them (#620): VS16 makes a text-style
    /// character wide, skin tones and ZWJ families stay one picture, and
    /// VS15 keeps a character narrow.
    #[test]
    fn emoji_sequences_take_two_columns() {
        let text =
            "a\u{2764}\u{fe0f}b👍🏽c👨\u{200d}👩\u{200d}👧d1\u{fe0f}\u{20e3}e\u{2764}\u{fe0e}f";
        let c = cells(text.chars(), 0, 0, 4, |_| ());
        let got: Vec<_> = c.iter().map(|c| (c.col, c.text.as_str())).collect();
        assert_eq!(
            got,
            vec![
                (0, "a"),
                (1, "\u{2764}\u{fe0f}"),
                (3, "b"),
                (4, "👍🏽"),
                (6, "c"),
                (7, "👨\u{200d}👩\u{200d}👧"),
                (9, "d"),
                (10, "1\u{fe0f}\u{20e3}"),
                (12, "e\u{2764}\u{fe0e}f"),
            ]
        );
        // Rows break between clusters, never inside one.
        let hearts = "\u{2764}\u{fe0f}".repeat(3);
        assert_eq!(
            wrap_rows(hearts.chars(), 4, 4, usize::MAX),
            vec![0..4, 4..6]
        );
        let family = "👨\u{200d}👩\u{200d}👧".repeat(2);
        assert_eq!(
            wrap_rows(family.chars(), 2, 4, usize::MAX),
            vec![0..5, 5..10]
        );
        let rope = Rope::from_str(&format!("{hearts} ok\n"));
        let l = paginate(&rope, Extent::All, 5, 60, 4, false);
        assert_eq!(
            rows(&rope, &l),
            vec![vec![(0, 0..4, true), (0, 4..9, false)]]
        );
    }

    /// Per-character advances add up to the cell's columns (#623).
    #[test]
    fn char_advances_follow_the_clusters() {
        assert_eq!(char_advances("ab"), [1, 1]);
        assert_eq!(char_advances("e\u{301}x"), [1, 0, 1]);
        assert_eq!(char_advances("\u{2764}\u{fe0f}"), [2, 0]);
        assert_eq!(char_advances("👍🏽"), [2, 0]);
        assert_eq!(char_advances("👨\u{200d}👩\u{200d}👧"), [2, 0, 0, 0, 0]);
        assert_eq!(char_advances("日"), [2]);
        let text = "a\u{2764}\u{fe0f}b👍🏽c👨\u{200d}👩\u{200d}👧d e\u{301}";
        let c = cells(text.chars(), 0, 0, 4, |_| ());
        for (a, b) in c.iter().zip(c.iter().skip(1)) {
            let advance: usize = char_advances(&a.text).iter().sum();
            assert_eq!(a.col + advance, b.col, "{:?}", a.text);
        }
    }

    proptest::proptest! {
        /// An ASCII line wraps the same by characters (the fast way
        /// `paginate` takes) as by clusters.
        #[test]
        fn ascii_lines_wrap_the_same_by_characters(
            text in "[a-z \t\r.(]{0,60}",
            cols in 1usize..12,
        ) {
            let mut by_char = Vec::new();
            wrap_units(text.chars(), cols, 4, usize::MAX, &mut by_char);
            proptest::prop_assert_eq!(by_char, wrap_rows(text.chars(), cols, 4, usize::MAX));
        }
    }

    /// A cluster longer than the chunks the text is read in stays in one
    /// row and one cell.
    #[test]
    fn a_very_long_cluster_stays_one() {
        let long = format!("a{}b", "\u{301}".repeat(3000));
        assert_eq!(
            wrap_rows(long.chars(), 1, 4, usize::MAX),
            vec![0..3001, 3001..3002]
        );
        let c = cells(long.chars(), 0, 0, 4, |_| ());
        assert_eq!(c.len(), 1);
        assert_eq!(c[0].text, long);
    }

    /// Wraps, cuts into cells and paginates one cluster of `marks`
    /// combining marks, checking the results; returns the time it took.
    fn one_cluster(marks: usize) -> std::time::Duration {
        let long = format!("a{}b", "\u{301}".repeat(marks));
        let rope = Rope::from_str(&long);
        let start = std::time::Instant::now();
        assert_eq!(
            wrap_rows(long.chars(), 1, 4, usize::MAX),
            vec![0..marks + 1, marks + 1..marks + 2]
        );
        assert_eq!(cells(long.chars(), 0, 0, 4, |_| ()).len(), 1);
        assert_eq!(paginate(&rope, Extent::All, 80, 60, 4, true).pages(), 1);
        start.elapsed()
    }

    /// A megabyte-long cluster takes linear time, not quadratic (#623
    /// review: 48,000 marks took 6 s). Measured as scaling, not against a
    /// wall clock (#701: a shared macOS runner took 2.2 s for what an M5
    /// does in 0.2 s): 8 times the marks may take at most 32 times as
    /// long (linear: about 8; quadratic: 64). Three rounds, each timing
    /// the small and the large size one after the other; the round with
    /// the lowest ratio counts, so a runner stall or the other tests'
    /// load in one round cannot fail it, while a quadratic regression
    /// shows in every round. The first small size alone must finish
    /// within 5 s, about 200 times its usual time in a debug build, so a
    /// quadratic regression fails there (it would take about 10 s)
    /// instead of running for minutes.
    #[test]
    fn a_megabyte_cluster_wraps_at_once() {
        const SMALL: usize = 62_500;
        const LARGE: usize = 8 * SMALL; // 500,000 marks: 1 MB of UTF-8.
        let mut ratios = Vec::new();
        for round in 0..3 {
            let small = one_cluster(SMALL);
            if round == 0 {
                assert!(
                    small < std::time::Duration::from_secs(5),
                    "{SMALL} marks took {small:?}"
                );
            }
            let large = one_cluster(LARGE);
            ratios.push((
                large.as_secs_f64() / small.as_secs_f64().max(1e-6),
                small,
                large,
            ));
        }
        let (ratio, small, large) = ratios
            .into_iter()
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .expect("three rounds");
        assert!(
            ratio < 32.0,
            "8x the marks took {ratio:.1}x as long ({small:?} -> {large:?})"
        );
    }

    #[test]
    fn gutter_grows_with_the_last_number() {
        assert_eq!(gutter_width(0), 2);
        assert_eq!(gutter_width(9), 2);
        assert_eq!(gutter_width(10), 3);
        assert_eq!(gutter_width(12_345), 6);
    }

    #[test]
    #[ignore]
    fn probe_paginate_100_mb() {
        let line = "2026-11-28T09:00:14Z INFO api request handled in 12 ms for user 42 with a long tail of words to wrap around\n";
        let rope = Rope::from_str(&line.repeat(100_000_000 / line.len()));
        let t = std::time::Instant::now();
        let l = paginate(&rope, Extent::All, 80, 60, 4, true);
        let el = t.elapsed();
        let t = std::time::Instant::now();
        let rows = l.page_rows(&rope, l.pages() / 2);
        eprintln!(
            "100 MB: {} pages in {el:?} ({} KB of page starts), a page's rows in {:?} ({} rows)",
            l.pages(),
            l.starts.len() * std::mem::size_of::<PageStart>() / 1024,
            t.elapsed(),
            rows.len()
        );
    }
}
