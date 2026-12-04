//! Page layout for printing (ADR 0005, spike): which part of which line
//! goes on which row of which page. Pure: the drawing backend measures the
//! font and the paper, turns them into columns and rows, and asks here.

use std::ops::Range;

use crate::wrap::wrap_line;

/// One printed row: chars `chars` of document line `line` (0-based).
/// `first` marks the line's first row, which carries the line number.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrintRow {
    pub line: usize,
    pub chars: Range<usize>,
    pub first: bool,
}

/// Every printed row, split into pages of `rows_per_page`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pages {
    pub rows: Vec<PrintRow>,
    pub rows_per_page: usize,
    /// Columns taken by line numbers and the space after them (0 without).
    pub gutter: usize,
}

impl Pages {
    /// Number of pages; an empty document still prints one page.
    pub fn count(&self) -> usize {
        self.rows.len().div_ceil(self.rows_per_page).max(1)
    }

    /// Rows of page `n` (0-based); empty past the end.
    pub fn page(&self, n: usize) -> &[PrintRow] {
        let start = (n * self.rows_per_page).min(self.rows.len());
        let end = (start + self.rows_per_page).min(self.rows.len());
        &self.rows[start..end]
    }
}

/// Columns for line numbers up to `line_count` plus one space.
pub fn gutter_width(line_count: usize) -> usize {
    line_count.max(1).ilog10() as usize + 2
}

/// Lays `lines` (without line breaks; tabs already expanded) out on pages
/// of `cols` columns and `rows_per_page` rows. With `line_numbers` the
/// gutter is taken from `cols`.
pub fn paginate<'a>(
    lines: impl ExactSizeIterator<Item = &'a str>,
    cols: usize,
    rows_per_page: usize,
    line_numbers: bool,
) -> Pages {
    let gutter = if line_numbers {
        gutter_width(lines.len())
    } else {
        0
    };
    let text_cols = cols.saturating_sub(gutter).max(1);
    let mut rows = Vec::new();
    for (line, text) in lines.enumerate() {
        for (i, chars) in wrap_line(text.chars(), text_cols).into_iter().enumerate() {
            rows.push(PrintRow {
                line,
                chars,
                first: i == 0,
            });
        }
    }
    Pages {
        rows,
        rows_per_page: rows_per_page.max(1),
        gutter,
    }
}

/// Splits `text` (one printed row) into pieces placed from column
/// `start`: runs of one-column characters, and every other character on
/// its own (a fallback font does not keep the editor font's advance).
/// Returns (column, byte range) pairs.
pub fn cells(text: &str, start: usize) -> Vec<(usize, Range<usize>)> {
    use unicode_width::UnicodeWidthChar;
    let mut out: Vec<(usize, Range<usize>)> = Vec::new();
    let mut col = start;
    let mut narrow = false;
    for (i, c) in text.char_indices() {
        let w = c.width().unwrap_or(0);
        let end = i + c.len_utf8();
        match out.last_mut() {
            Some(last) if w == 1 && narrow => last.1.end = end,
            _ => out.push((col, i..end)),
        }
        narrow = w == 1;
        col += w;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wraps_and_splits_pages() {
        let lines = ["one two three four", "", "x"];
        let p = paginate(lines.iter().copied(), 12, 2, true);
        // Gutter: "3" + space = 2 columns, 10 left for text.
        assert_eq!(p.gutter, 2);
        let spans: Vec<_> = p
            .rows
            .iter()
            .map(|r| (r.line, r.chars.clone(), r.first))
            .collect();
        assert_eq!(
            spans,
            vec![
                (0, 0..8, true),
                (0, 8..18, false),
                (1, 0..0, true),
                (2, 0..1, true),
            ]
        );
        assert_eq!(p.count(), 2);
        assert_eq!(p.page(1).len(), 2);
        assert!(p.page(2).is_empty());
    }

    #[test]
    fn empty_document_prints_one_page() {
        let p = paginate([""].iter().copied(), 80, 60, false);
        assert_eq!(p.count(), 1);
        assert_eq!(p.gutter, 0);
    }

    #[test]
    fn wide_characters_take_two_columns() {
        // Six CJK characters are 12 columns: five fit in 10, one wraps.
        let p = paginate(["日本語の文章"].iter().copied(), 10, 60, false);
        let ranges: Vec<_> = p.rows.iter().map(|r| r.chars.clone()).collect();
        assert_eq!(ranges, vec![0..5, 5..6]);
    }

    #[test]
    fn cells_place_wide_characters_alone() {
        assert_eq!(
            cells("ab日本c", 4),
            vec![(4, 0..2), (6, 2..5), (8, 5..8), (10, 8..9)]
        );
        assert!(cells("", 0).is_empty());
    }

    #[test]
    fn gutter_grows_with_line_count() {
        assert_eq!(gutter_width(0), 2);
        assert_eq!(gutter_width(9), 2);
        assert_eq!(gutter_width(10), 3);
        assert_eq!(gutter_width(12_345), 6);
    }

    #[test]
    #[ignore]
    fn probe_paginate_100_mb() {
        let line = "2026-11-28T09:00:14Z INFO api request handled in 12 ms for user 42 with a long tail of words to wrap around";
        let lines: Vec<&str> = std::iter::repeat_n(line, 100_000_000 / line.len()).collect();
        let t = std::time::Instant::now();
        let p = paginate(lines.iter().copied(), 80, 60, true);
        eprintln!(
            "100 MB: {} rows, {} pages in {:?}",
            p.rows.len(),
            p.count(),
            t.elapsed()
        );
    }
}
