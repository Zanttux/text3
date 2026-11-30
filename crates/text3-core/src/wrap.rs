//! Soft wrapping: splitting long lines into display rows.
//!
//! Wrapping is computed here, not by the text renderer, so that rows,
//! hit testing and caret placement always agree. Widths are in monospace
//! columns: most characters take 1, East Asian wide characters 2, a tab
//! 4 (as the renderer draws it). Lines break after whitespace when
//! possible, otherwise anywhere. Whitespace may hang past the edge.

use std::ops::Range;

use ropey::{Rope, RopeSlice};
use unicode_width::UnicodeWidthChar;

use crate::folding::FoldMap;
use crate::selection::line_content_end;

fn width(c: char) -> usize {
    match c {
        '\t' => 4,
        c => c.width().unwrap_or(0),
    }
}

/// Char ranges of the display rows of one line (without its line break).
/// Always at least one range; an empty line gives `[0..0]`.
pub fn wrap_line(chars: impl Iterator<Item = char>, cols: usize) -> Vec<Range<usize>> {
    let cols = cols.max(1);
    let mut rows = Vec::new();
    let (mut start, mut col, mut i) = (0usize, 0usize, 0usize);
    // Char index just after the last whitespace in the current row.
    let mut brk: Option<(usize, usize)> = None; // (index, col at that point)
    for c in chars {
        let w = width(c);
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
                    col -= bcol;
                }
                None => {
                    rows.push(start..i);
                    start = i;
                    col = 0;
                }
            }
            brk = None;
        }
        col += w;
        i += 1;
    }
    rows.push(start..i);
    rows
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
    /// Per document line, the index of its first row (hidden lines: the
    /// first row of the line they are folded into).
    first: Vec<u32>,
}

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
    fn line(&mut self, rope: &Rope, folds: &FoldMap, cols: usize, line: usize) {
        self.line_slice(rope.line(line), folds, cols, line);
    }

    /// [`Builder::line`] with the line's text (`slice`, with its break).
    fn line_slice(&mut self, slice: RopeSlice, folds: &FoldMap, cols: usize, line: usize) {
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
        let segs = wrap_line(text.chars(), cols);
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

impl RowMap {
    /// Wrap `rope` at `cols` columns; lines hidden by `folds` get no rows.
    /// Documents over [`MAX_CHARS`] are not supported.
    pub fn build(rope: &Rope, folds: &FoldMap, cols: usize) -> Self {
        let lines = rope.len_lines();
        let mut b = Builder {
            // One row per line plus one per `cols` chars: room for the
            // wrapped rows without the vector doubling as it grows.
            rows: Vec::with_capacity(lines + rope.len_chars() / cols.max(1)),
            first: Vec::with_capacity(lines),
            last_visible: 0,
            base: 0,
        };
        // One pass over the lines (no lookup per line).
        for (line, slice) in rope.lines().enumerate() {
            b.line_slice(slice, folds, cols, line);
        }
        Self {
            rows: b.rows,
            first: b.first,
        }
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
            || new.len_chars() > MAX_CHARS
        {
            return false;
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

        let row_a = self.rows.partition_point(|r| r.line() < a);
        let row_end = self.rows.partition_point(|r| r.line() <= old_end);
        let mut b = Builder {
            rows: Vec::new(),
            first: Vec::with_capacity(new_end + 1 - a),
            last_visible: if a > 0 { self.first[a - 1] } else { 0 },
            base: row_a,
        };
        for line in a..=new_end {
            b.line(new, new_folds, cols, line);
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
    /// (usually the space it broke after).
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
    /// the end of the line.
    pub fn row_of(&self, line: usize, col: usize) -> usize {
        let Some(f) = self.first.get(line).map(|&f| f as usize) else {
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

    #[test]
    #[ignore]
    fn probe_build_time() {
        let line = "2026-11-28T09:00:14Z INFO api request handled in 12 ms for user 42 with a long tail of words to wrap around\n";
        let text = line.repeat(50_000_000 / line.len());
        let rope = Rope::from_str(&text);
        let t = std::time::Instant::now();
        let m = RowMap::build(&rope, &FoldMap::default(), 80);
        eprintln!("50MB build: {:?}, rows {}", t.elapsed(), m.len());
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
