//! Display columns along a line that is not wrapped (#1141): tabs reach
//! the next stop, other clusters take their width as in [`crate::wrap`].
//! [`LongLines`] keeps the columns of very long lines and follows edits, so
//! neither drawing nor typing costs time in a line's length.

use crate::selection::line_content_end;
use crate::wrap::{Sink, Unit, ascii_unit, units};
use crate::{Document, Revision};
use ropey::RopeSlice;
use std::ops::Range;

/// The column after a tab at column `col`.
fn stop(col: usize, tab: usize) -> usize {
    col + tab - col % tab
}

/// Counts chars and columns up to column `target`.
struct Count {
    chars: usize,
    col: usize,
    target: usize,
    tab: usize,
}

impl Sink for Count {
    fn unit(&mut self, u: Unit) -> bool {
        let col = if u.tab {
            stop(self.col, self.tab)
        } else {
            self.col + u.width
        };
        if col > self.target {
            return false;
        }
        self.col = col;
        self.chars += u.chars;
        true
    }
}

/// The chars of `text` before column `target`, and the column they end at.
/// `text` starts at column 0.
pub fn prefix_at_column(text: RopeSlice<'_>, target: usize, tab: usize) -> (usize, usize) {
    let mut c = Count {
        chars: 0,
        col: 0,
        target,
        tab: tab.max(1),
    };
    units(text.chunks(), &mut c);
    (c.chars, c.col)
}

/// The column after `text`, which starts at column `col`.
pub fn columns_after(text: &str, col: usize, tab: usize) -> usize {
    let mut c = Count {
        chars: 0,
        col,
        target: usize::MAX,
        tab: tab.max(1),
    };
    units(std::iter::once(text), &mut c);
    c.col
}

/// Chars between two places whose column is kept.
const STEP: usize = 4096;
/// An edit can change how the chars this near to it join.
const NEAR: usize = 64;

/// A place in a line: `chars` before it, which take `col` columns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Place {
    chars: usize,
    col: usize,
    /// There is a tab between the place before and this one.
    tabs: bool,
}

/// The columns of one long line, at places along it.
#[derive(Debug, PartialEq, Eq)]
pub struct ColumnIndex {
    tab: usize,
    /// The first is the line's start, the last its end.
    places: Vec<Place>,
}

struct Scan {
    at: Place,
    tab: usize,
    /// The next place is kept here or later.
    next: usize,
    places: Vec<Place>,
}

impl Scan {
    fn keep(&mut self) {
        self.places.push(self.at);
        self.at.tabs = false;
        self.next = self.at.chars + STEP;
    }
}

impl Sink for Scan {
    fn unit(&mut self, u: Unit) -> bool {
        self.at.tabs |= u.tab;
        self.at.col = if u.tab {
            stop(self.at.col, self.tab)
        } else {
            self.at.col + u.width
        };
        self.at.chars += u.chars;
        if self.at.chars >= self.next {
            self.keep();
        }
        true
    }

    fn ascii(&mut self, bytes: &[u8]) -> bool {
        for (i, piece) in bytes.split(|b| *b == b'\t').enumerate() {
            if i > 0 {
                self.unit(ascii_unit(b'\t'));
            }
            if piece.iter().all(|b| (b' '..=b'~').contains(b)) {
                self.at.col += piece.len();
                self.at.chars += piece.len();
                if self.at.chars >= self.next {
                    self.keep();
                }
            } else {
                for &b in piece {
                    self.unit(ascii_unit(b));
                }
            }
        }
        true
    }
}

/// The places after `from` up to the end of `text`, which starts there.
fn scan(text: RopeSlice<'_>, from: Place, tab: usize) -> Vec<Place> {
    let at = Place {
        tabs: false,
        ..from
    };
    let mut s = Scan {
        at,
        tab,
        next: from.chars + STEP,
        places: Vec::new(),
    };
    units(text.chunks(), &mut s);
    if s.at.chars > s.places.last().map_or(from.chars, |p| p.chars) {
        s.keep();
    }
    s.places
}

impl ColumnIndex {
    /// For the line `text` (without its break), with a stop every `tab`
    /// columns.
    pub fn new(text: RopeSlice<'_>, tab: usize) -> Self {
        let tab = tab.max(1);
        let start = Place {
            chars: 0,
            col: 0,
            tabs: false,
        };
        let mut places = vec![start];
        places.extend(scan(text, start, tab));
        Self { tab, places }
    }

    fn end(&self) -> Place {
        self.places[self.places.len() - 1]
    }

    /// Columns of the whole line.
    pub fn width(&self) -> usize {
        self.end().col
    }

    /// The chars of the line `text` before column `target`, and the column
    /// they end at.
    pub fn prefix_at(&self, text: RopeSlice<'_>, target: usize) -> (usize, usize) {
        let from = self.places[self.places.partition_point(|p| p.col <= target) - 1];
        let mut c = Count {
            chars: from.chars,
            col: from.col,
            target,
            tab: self.tab,
        };
        units(text.slice(from.chars..).chunks(), &mut c);
        (c.chars, c.col)
    }

    /// The column of the char at `at` of the line `text`.
    pub fn column_of(&self, text: RopeSlice<'_>, at: usize) -> usize {
        let at = at.min(text.len_chars());
        let from = self.places[self.places.partition_point(|p| p.chars <= at) - 1];
        let mut c = Count {
            chars: from.chars,
            col: from.col,
            target: usize::MAX,
            tab: self.tab,
        };
        units(text.slice(from.chars..at).chunks(), &mut c);
        c.col
    }

    /// The line is `text` now: its chars `old` were replaced, by those up
    /// to `new_end`. Reads the text near the edit and up to the next tab;
    /// what comes after moves as a whole.
    fn update(&mut self, text: RopeSlice<'_>, old: Range<usize>, new_end: usize) {
        let near = old.start.saturating_sub(NEAR);
        let kept = self.places.partition_point(|p| p.chars <= near).max(1);
        let after = self
            .places
            .partition_point(|p| p.chars < old.end + NEAR)
            .max(kept);
        let later = self.places.split_off(after);
        self.places.truncate(kept);
        let moved = |chars: usize| chars - old.end + new_end;
        let from = self.end();
        let to = later.first().map_or(text.len_chars(), |p| moved(p.chars));
        self.places
            .extend(scan(text.slice(from.chars..to), from, self.tab));
        for pair in later.windows(2) {
            let (was, p) = (pair[0], pair[1]);
            let from = self.end();
            let to = moved(p.chars);
            // As far from the next stop as before, or no stop comes.
            if !p.tabs || from.col % self.tab == was.col % self.tab {
                self.places.push(Place {
                    chars: to,
                    col: from.col + p.col - was.col,
                    tabs: p.tabs,
                });
            } else {
                self.places
                    .extend(scan(text.slice(from.chars..to), from, self.tab));
            }
        }
    }
}

/// The columns of the very long lines shown last.
#[derive(Debug, Default)]
pub struct LongLines {
    /// The text and tab width `lines` are for, and the text's length.
    of: Option<(Revision, usize, usize)>,
    /// Each with the char its line starts at.
    lines: Vec<(usize, ColumnIndex)>,
}

impl LongLines {
    /// With more very long lines than this in view, they are read again
    /// each frame.
    const MAX: usize = 64;

    /// The columns of `line` of `doc`, with a stop every `tab` columns.
    pub fn index(&mut self, doc: &Document, line: usize, tab: usize) -> &ColumnIndex {
        let rope = doc.rope();
        let now = (doc.revision(), tab, rope.len_chars());
        if self.of != Some(now) {
            let before = self.of.replace(now);
            if !before.is_some_and(|b| self.follow(doc, b, tab)) {
                self.lines.clear();
            }
        }
        let start = rope.line_to_char(line);
        let at = self.lines.iter().position(|(s, _)| *s == start);
        let at = at.unwrap_or_else(|| {
            if self.lines.len() == Self::MAX {
                self.lines.remove(0);
            }
            let text = rope.slice(start..line_content_end(rope, line));
            self.lines.push((start, ColumnIndex::new(text, tab)));
            self.lines.len() - 1
        });
        &self.lines[at].1
    }

    /// Brings the lines from the text they are for to that of `doc`.
    fn follow(&mut self, doc: &Document, before: (Revision, usize, usize), tab: usize) -> bool {
        let (since, old_tab, old_len) = before;
        let Some(edits) = doc.edits_since(since).filter(|_| old_tab == tab) else {
            return false;
        };
        let Some(hull) = crate::stats::edited_hull(&edits) else {
            return true;
        };
        let rope = doc.rope();
        // The text after the edits is the same in both.
        let old_end = old_len - (rope.len_chars() - hull.end);
        let moved = |at: usize| at - old_end + hull.end;
        self.lines.retain_mut(|(start, index)| {
            let end = *start + index.end().chars;
            if old_end < *start {
                *start = moved(*start);
                return true;
            }
            if end < hull.start {
                return true;
            }
            if hull.start < *start || end < old_end {
                return false;
            }
            let line = rope.char_to_line(*start);
            if rope.line_to_char(line) != *start || line_content_end(rope, line) != moved(end) {
                return false;
            }
            let text = rope.slice(*start..moved(end));
            index.update(
                text,
                hull.start - *start..old_end - *start,
                hull.end - *start,
            );
            true
        });
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Change, Transaction};
    use ropey::Rope;

    #[test]
    fn a_long_line_has_the_columns_of_a_full_count() {
        let text = format!("{}é漢\t{}\tend", "a\t".repeat(2050), "b".repeat(4097));
        let rope = Rope::from_str(&text);
        let line = rope.slice(..);
        for tab in [1, 2, 3, 4, 8] {
            let index = ColumnIndex::new(line, tab);
            assert_eq!(index.width(), columns_after(&text, 0, tab));
            for target in [0, 1, 10, 4095, 4096, 8000, 16000, index.width()] {
                assert_eq!(
                    index.prefix_at(line, target),
                    prefix_at_column(line, target, tab)
                );
            }
            for at in [0, 1, 2, 4095, 4096, 4101, 4102, 8000, rope.len_chars() + 9] {
                let before: String = text.chars().take(at).collect();
                assert_eq!(index.column_of(line, at), columns_after(&before, 0, tab));
            }
        }
        assert_eq!(ColumnIndex::new(Rope::new().slice(..), 4).width(), 0);
    }

    /// Edits of every kind anywhere: the kept columns are those of the text
    /// read afresh.
    #[test]
    fn long_lines_follow_edits() {
        let mut seed = 7u64;
        let mut random = |n: usize| {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (seed >> 33) as usize % n
        };
        let long = "some words\tand 漢字 e\u{301}, ".repeat(900) + &"no tabs here ".repeat(900);
        let start = format!("first\n{long}\r\nx\n{long}\t\nlast");
        for tab in [1, 3, 4, 8] {
            let mut doc = Document::from_saved_text(&start);
            let mut lines = LongLines::default();
            for round in 0..250 {
                for line in [1, 3] {
                    if line >= doc.rope().len_lines() {
                        continue;
                    }
                    let rope = doc.rope().clone();
                    let text = rope.slice(rope.line_to_char(line)..line_content_end(&rope, line));
                    let index = lines.index(&doc, line, tab);
                    let fresh = ColumnIndex::new(text, tab);
                    assert_eq!(index.end().chars, fresh.end().chars, "{tab} {round} {line}");
                    for at in [0, random(40_000), usize::MAX] {
                        let (a, b) = (index.column_of(text, at), fresh.column_of(text, at));
                        assert_eq!(a, b, "tab {tab}, round {round}, line {line}, {at}");
                    }
                    assert_eq!(index.width(), fresh.width());
                }
                let len = doc.rope().len_chars();
                let at = random(len + 1);
                let put = ["x", "\t", "", "漢", "\u{301}", "a\tb\tc", "\n", "\r"];
                let put = put[if round % 9 == 0 { random(8) } else { random(6) }];
                let range = at..(at + [0, 1, 3, 5000][random(4)]).min(len);
                // Deletions win in time: put it all back.
                let text = if len < 9000 { &start } else { put }.into();
                let mut tx = Transaction::single(Change { range, text });
                if random(3) == 0 {
                    tx.push(Change::insert(at / 2, "y\t"));
                }
                doc.apply(&tx).unwrap();
            }
        }
    }

    #[test]
    fn an_edit_reads_only_the_text_near_it() {
        let mut doc = Document::from_saved_text(&"value\t= item;\t".repeat(200_000));
        let mut lines = LongLines::default();
        lines.index(&doc, 0, 8);
        doc.apply(&Transaction::single(Change::insert(1000, "x")))
            .unwrap();
        let t = std::time::Instant::now();
        lines.index(&doc, 0, 8);
        let update = t.elapsed();
        let t = std::time::Instant::now();
        LongLines::default().index(&doc, 0, 8);
        let afresh = t.elapsed();
        assert!(update * 5 < afresh, "{update:?} of {afresh:?}");
    }

    #[test]
    #[ignore = "a measurement"]
    fn cost_of_the_first_read() {
        let texts = [
            ("tabs", "value\t= item + count;\t"),
            ("no tabs", "value = item + count; "),
        ];
        for (name, text) in texts {
            let doc = Document::from_saved_text(&text.repeat((100 << 20) / text.len()));
            let t = std::time::Instant::now();
            LongLines::default().index(&doc, 0, 8);
            println!("{name}: {:?} for 100 MB", t.elapsed());
        }
    }
}
