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
use unicode_width::UnicodeWidthChar;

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

/// Columns a printed character takes (tabs aside): 2 for a wide one, 0
/// for one that combines with the character before it (accents, ZWJ,
/// variation selectors), else 1. Drawing code places characters by it.
pub fn char_width(c: char) -> usize {
    c.width().unwrap_or(0)
}

/// Char ranges of the printed rows of one line, at most `limit` of them.
/// Same rule as [`crate::wrap::wrap_line`] (break after whitespace, else
/// anywhere; whitespace may hang past the edge), but tabs advance to the
/// next tab stop of `tab` columns from the row's start. Wrapping again
/// from a row's start gives the same rows.
pub fn wrap_rows(
    chars: impl Iterator<Item = char>,
    cols: usize,
    tab: usize,
    limit: usize,
) -> Vec<Range<usize>> {
    let (cols, tab) = (cols.max(1), tab.max(1));
    let mut rows = Vec::new();
    let (mut start, mut col, mut i) = (0usize, 0usize, 0usize);
    let mut brk: Option<(usize, usize)> = None;
    for c in chars {
        let w = width(c, col, tab);
        if c.is_whitespace() {
            col += w;
            i += 1;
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
                return rows;
            }
        }
        col += w;
        i += 1;
    }
    rows.push(start..i);
    rows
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
    let mut add = |p: usize, chars: &mut dyn Iterator<Item = char>| {
        for r in wrap_rows(chars, text_cols, tab, usize::MAX) {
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
                add(p, &mut line.chars().take(len));
            }
        }
        Extent::Pieces(pieces) => {
            for (p, piece) in pieces.iter().enumerate() {
                add(p, &mut piece_chars(rope, piece, 0));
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
/// of one style, and every wide character on its own (a fallback font
/// does not keep the editor font's advance, so they are placed one by
/// one). Tabs become spaces up to the next tab stop of `tab` columns;
/// zero-width characters stay with the character before them.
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
    let mut narrow_open = false;
    for (i, c) in chars.enumerate() {
        let w = width(c, col, tab);
        let s = style(first + i);
        if w == 0 {
            if let Some(last) = out.last_mut() {
                last.text.push(c);
            }
            continue;
        }
        let text: String = if c == '\t' {
            " ".repeat(w)
        } else {
            c.to_string()
        };
        let narrow = c == '\t' || w == 1;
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

#[cfg(test)]
mod tests {
    use super::*;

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
