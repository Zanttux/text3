//! Display columns along a line that is not wrapped (#1141): tabs reach
//! the next stop, other clusters take their width as in [`crate::wrap`].
//! [`LongLines`] keeps the columns of very long lines and follows edits, so
//! neither drawing nor typing costs time in a line's length.

use crate::selection::line_content_end;
use crate::wrap::{Sink, Unit, ascii_unit, units};
use crate::{Document, Revision};
use ropey::{Rope, RopeSlice};
use std::collections::HashMap;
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
/// Chars read at a time.
const PART: usize = 2 * STEP;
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

/// The columns of one long line, at places along the part read so far.
#[derive(Debug)]
struct ColumnIndex {
    tab: usize,
    /// Chars of the whole line.
    len: usize,
    /// The first is the line's start; the last is how far it was read.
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
    fn new(len: usize, tab: usize) -> Self {
        let start = Place {
            chars: 0,
            col: 0,
            tabs: false,
        };
        Self {
            tab,
            len,
            places: vec![start],
        }
    }

    /// How far the line was read.
    fn end(&self) -> Place {
        self.places[self.places.len() - 1]
    }

    /// Reads on in the line `text`, as long as `more` is needed.
    fn read(&mut self, text: RopeSlice<'_>, more: impl Fn(Place) -> bool) {
        while self.end().chars < self.len && more(self.end()) {
            let from = self.end();
            let mut to = (from.chars + PART).min(self.len);
            // Not between chars that may join.
            let joins = |at: usize| !(text.char(at - 1).is_ascii() && text.char(at).is_ascii());
            while to < self.len && joins(to) {
                to += 1;
            }
            self.places
                .extend(scan(text.slice(from.chars..to), from, self.tab));
        }
    }

    /// Columns of the whole line; what was not read yet counts one for each
    /// char.
    fn width(&self) -> usize {
        let end = self.end();
        end.col + self.len - end.chars
    }

    fn count(&self, text: RopeSlice<'_>, from: Place, target: usize) -> (usize, usize) {
        let mut c = Count {
            chars: from.chars,
            col: from.col,
            target,
            tab: self.tab,
        };
        units(text.slice(from.chars..).chunks(), &mut c);
        (c.chars, c.col)
    }

    fn prefix_at(&mut self, text: RopeSlice<'_>, target: usize) -> (usize, usize) {
        self.read(text, |end| end.col <= target);
        let from = self.places[self.places.partition_point(|p| p.col <= target) - 1];
        self.count(text, from, target)
    }

    fn column_of(&mut self, text: RopeSlice<'_>, at: usize) -> usize {
        let at = at.min(self.len);
        self.read(text, |end| end.chars < at);
        let from = self.places[self.places.partition_point(|p| p.chars <= at) - 1];
        self.count(text.slice(..at), from, usize::MAX).1
    }

    /// The line is `text` now: its chars `old` were replaced, by those up
    /// to `new_end`. Reads the text near the edit and up to the next tab;
    /// what comes after moves as a whole.
    fn update(&mut self, text: RopeSlice<'_>, old: Range<usize>, new_end: usize) {
        self.len = text.len_chars();
        let near = old.start.saturating_sub(NEAR);
        let kept = self.places.partition_point(|p| p.chars <= near).max(1);
        let after = self
            .places
            .partition_point(|p| p.chars < old.end + NEAR)
            .max(kept);
        let later = self.places.split_off(after);
        self.places.truncate(kept);
        let moved = |chars: usize| chars - old.end + new_end;
        for (i, p) in later.iter().enumerate() {
            let (from, to) = (self.end(), moved(p.chars));
            match i.checked_sub(1).map(|i| later[i]) {
                // As far from the next stop as before, or no stop comes.
                Some(was) if !p.tabs || from.col % self.tab == was.col % self.tab => {
                    self.places.push(Place {
                        chars: to,
                        col: from.col + p.col - was.col,
                        tabs: p.tabs,
                    });
                }
                _ => self
                    .places
                    .extend(scan(text.slice(from.chars..to), from, self.tab)),
            }
        }
    }
}

/// A line of a document.
#[derive(Debug, Clone, Copy)]
pub struct Line<'a> {
    /// The char it starts at.
    pub start: usize,
    /// Its text without its break.
    pub text: RopeSlice<'a>,
}

impl<'a> Line<'a> {
    pub fn of(rope: &'a Rope, line: usize) -> Self {
        let start = rope.line_to_char(line);
        let text = rope.slice(start..line_content_end(rope, line));
        Self { start, text }
    }
}

/// The columns of the very long lines shown last. Each is read as far as it
/// was needed.
#[derive(Debug, Default)]
pub struct LongLines {
    /// The text and tab width `lines` are for.
    of: Option<(Revision, usize)>,
    /// By the char the line starts at.
    lines: HashMap<usize, ColumnIndex>,
}

impl LongLines {
    /// More than the rows of any window; all are forgotten past this.
    const MAX: usize = 4096;

    /// The chars of the line before column `target`, and the column they end
    /// at, with a stop every `tab` columns.
    pub fn prefix_at(
        &mut self,
        doc: &Document,
        line: Line<'_>,
        tab: usize,
        target: usize,
    ) -> (usize, usize) {
        self.index(doc, line, tab).prefix_at(line.text, target)
    }

    /// The column of the char at `at` of the line.
    pub fn column_of(&mut self, doc: &Document, line: Line<'_>, tab: usize, at: usize) -> usize {
        self.index(doc, line, tab).column_of(line.text, at)
    }

    /// Columns of the line; the part that was not needed yet counts one for
    /// each char.
    pub fn width(&mut self, doc: &Document, line: Line<'_>, tab: usize) -> usize {
        self.index(doc, line, tab).width()
    }

    fn index(&mut self, doc: &Document, line: Line<'_>, tab: usize) -> &mut ColumnIndex {
        let tab = tab.max(1);
        let now = (doc.revision(), tab);
        if self.of != Some(now) {
            let before = self.of.replace(now);
            let edits = before
                .filter(|(_, t)| *t == tab)
                .and_then(|(since, _)| doc.edits_since(since));
            match edits {
                Some(edits) => self.follow(doc.rope(), &edits),
                None => self.lines.clear(),
            }
        }
        if self.lines.len() >= Self::MAX && !self.lines.contains_key(&line.start) {
            self.lines.clear();
        }
        let new = || ColumnIndex::new(line.text.len_chars(), tab);
        self.lines.entry(line.start).or_insert_with(new)
    }

    /// Brings the lines to the text `rope`, after `edits`.
    fn follow(&mut self, rope: &Rope, edits: &[(Range<usize>, usize)]) {
        if edits.is_empty() {
            return;
        }
        let mut own = Vec::new();
        for (mut start, mut index) in std::mem::take(&mut self.lines) {
            let mut end = start + index.len;
            own.clear();
            let kept = edits.iter().all(|(range, put)| {
                if range.end < start {
                    start = start - range.len() + put;
                } else if range.start <= end {
                    if range.start < start || range.end > end {
                        return false;
                    }
                    own.push((range.start - start..range.end - start, *put));
                } else {
                    return true;
                }
                end = end - range.len() + put;
                true
            });
            if !kept {
                continue;
            }
            // An edit may also break the line, or join it to the next.
            let line = rope.char_to_line(start);
            if rope.line_to_char(line) != start || line_content_end(rope, line) != end {
                continue;
            }
            if let Some(hull) = crate::stats::edited_hull(&own) {
                // The text after the edits is the same in both.
                let old_end = index.len - (end - start - hull.end);
                index.update(rope.slice(start..end), hull.start..old_end, hull.end);
            }
            self.lines.insert(start, index);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Change, Transaction};

    #[test]
    fn a_long_line_has_the_columns_of_a_full_count() {
        let text = format!("{}é漢\t{}\tend", "a\t".repeat(9000), "b".repeat(20_000));
        let doc = Document::from_saved_text(&text);
        let line = doc.rope().slice(..);
        for tab in [1, 2, 3, 4, 8] {
            let mut long = LongLines::default();
            for target in [0, 1, 10, 4095, 4096, 8000, 16000, usize::MAX] {
                let want = prefix_at_column(line, target, tab);
                assert_eq!(
                    long.prefix_at(&doc, Line::of(doc.rope(), 0), tab, target),
                    want
                );
            }
            assert_eq!(
                long.width(&doc, Line::of(doc.rope(), 0), tab),
                columns_after(&text, 0, tab)
            );
            let mut long = LongLines::default();
            for at in [0, 1, 2, 4095, 4096, 18_001, 18_002, 18_003, 90_000] {
                let before: String = text.chars().take(at).collect();
                let want = columns_after(&before, 0, tab);
                assert_eq!(long.column_of(&doc, Line::of(doc.rope(), 0), tab, at), want);
            }
        }
        assert_eq!(
            LongLines::default().width(&Document::new(), Line::of(Document::new().rope(), 0), 4),
            0
        );
    }

    #[test]
    fn a_line_is_read_as_far_as_needed() {
        let doc = Document::from_saved_text(&"a\t".repeat(100_000));
        let mut long = LongLines::default();
        assert_eq!(
            long.prefix_at(&doc, Line::of(doc.rope(), 0), 8, 80),
            (20, 80)
        );
        let read = |long: &LongLines| long.lines[&0].end().chars;
        assert_eq!(read(&long), PART);
        assert_eq!(
            long.width(&doc, Line::of(doc.rope(), 0), 8),
            PART * 4 + 200_000 - PART
        );
        assert_eq!(
            long.column_of(&doc, Line::of(doc.rope(), 0), 8, 40_000),
            160_000
        );
        assert!((40_000..=40_000 + PART).contains(&read(&long)));
        // Also with more long lines than fit in a window.
        let many = Document::from_saved_text(&format!("{}\n", "a\t".repeat(50_000)).repeat(200));
        for _ in 0..2 {
            for line in 0..200 {
                long.prefix_at(&many, Line::of(many.rope(), line), 8, 80);
            }
        }
        assert_eq!(long.lines.len(), 200);
        assert!(long.lines.values().all(|l| l.end().chars == PART));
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
                    let len = text.len_chars();
                    for at in [0, random(40_000), len] {
                        if at == len && random(4) > 0 {
                            continue; // often read in part only
                        }
                        let before = text.slice(..at.min(len)).to_string();
                        let want = columns_after(&before, 0, tab);
                        let got = lines.column_of(&doc, Line::of(doc.rope(), line), tab, at);
                        assert_eq!(got, want, "tab {tab}, round {round}, line {line}, {at}");
                    }
                    let index = &lines.lines[&rope.line_to_char(line)];
                    assert_eq!(index.len, len);
                    assert!(index.end().chars <= len);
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

    /// Two lines with a caret each keep what was read of them.
    #[test]
    fn an_edit_reads_only_the_text_near_it() {
        let line = "value\t= item;\t".repeat(200_000);
        let mut doc = Document::from_saved_text(&format!("{line}\n{line}"));
        let len = line.len();
        let mut lines = LongLines::default();
        let mut both = |doc: &Document| {
            let t = std::time::Instant::now();
            let cols = [0, 1].map(|l| lines.column_of(doc, Line::of(doc.rope(), l), 8, usize::MAX));
            (cols, t.elapsed())
        };
        let (before, afresh) = both(&doc);
        let mut tx = Transaction::single(Change::insert(len + 1 + 996, "x"));
        tx.push(Change::insert(996, "x"));
        doc.apply(&tx).unwrap();
        let (after, update) = both(&doc);
        assert_eq!(before, after, "the x fits before the next stop");
        assert!(update * 5 < afresh, "{update:?} of {afresh:?}");
    }
}
