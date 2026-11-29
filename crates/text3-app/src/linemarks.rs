//! Line bookmarks (roadmap "Could"): marked lines of one document that
//! follow edits. Not to be confused with `bookmarks`, the macOS
//! security-scoped bookmarks for file access.
//!
//! A mark is kept as the char positions of its line's start and of the
//! next line's start, mapped through the document's recent edits
//! ([`Document::map_since`]). When both collapse to one point the whole
//! line was deleted, and so is its mark; marks that end up on one line
//! merge.

use text3_core::{Document, Revision};

#[derive(Debug, Clone, Default)]
pub struct LineMarks {
    rev: Option<Revision>,
    /// (line start, next line start), ascending by line.
    marks: Vec<(usize, usize)>,
}

fn span(doc: &Document, line: usize) -> (usize, usize) {
    let rope = doc.rope();
    let line = line.min(rope.len_lines().saturating_sub(1));
    let start = rope.line_to_char(line);
    let end = if line + 1 < rope.len_lines() {
        rope.line_to_char(line + 1)
    } else {
        rope.len_chars()
    };
    (start, end)
}

impl LineMarks {
    /// The marked lines for the document's current text, without storing
    /// them (for saving the session from a shared reference).
    pub fn current(&self, doc: &Document) -> Vec<usize> {
        let mut m = self.clone();
        m.lines(doc)
    }

    /// Bring the marks up to the document's current text.
    fn sync(&mut self, doc: &Document) {
        let rev = doc.revision();
        if self.rev == Some(rev) {
            return;
        }
        let old = self.marks.clone();
        let mut flat: Vec<usize> = old.iter().flat_map(|(a, b)| [*a, *b]).collect();
        let known = self.rev.is_some_and(|r| doc.map_since(r, &mut flat));
        let len = doc.len_chars();
        let rope = doc.rope();
        let mut lines: Vec<usize> = Vec::new();
        for (k, (a, b)) in old.iter().enumerate() {
            let (na, nb) = if known {
                (flat[2 * k], flat[2 * k + 1])
            } else {
                (*a, *b)
            };
            if known && a != b && na == nb {
                continue; // its whole line was deleted
            }
            lines.push(rope.char_to_line(na.min(len)));
        }
        lines.sort_unstable();
        lines.dedup();
        self.marks = lines.into_iter().map(|l| span(doc, l)).collect();
        self.rev = Some(rev);
    }

    /// The marked lines (0-based), ascending.
    pub fn lines(&mut self, doc: &Document) -> Vec<usize> {
        self.sync(doc);
        let rope = doc.rope();
        self.marks
            .iter()
            .map(|(a, _)| rope.char_to_line(*a))
            .collect()
    }

    /// Mark `line`, or unmark it if marked; returns whether it is marked now.
    pub fn toggle(&mut self, doc: &Document, line: usize) -> bool {
        let mut lines = self.lines(doc);
        let added = match lines.binary_search(&line) {
            Ok(i) => {
                lines.remove(i);
                false
            }
            Err(i) => {
                lines.insert(i, line);
                true
            }
        };
        self.set_lines(doc, &lines);
        added
    }

    /// Replace the marks (restored from a session); lines past the end
    /// are dropped.
    pub fn set_lines(&mut self, doc: &Document, lines: &[usize]) {
        let n = doc.rope().len_lines();
        let mut ls: Vec<usize> = lines.iter().copied().filter(|l| *l < n).collect();
        ls.sort_unstable();
        ls.dedup();
        self.marks = ls.into_iter().map(|l| span(doc, l)).collect();
        self.rev = Some(doc.revision());
    }

    pub fn clear(&mut self) {
        self.marks.clear();
    }

    pub fn is_empty(&self) -> bool {
        self.marks.is_empty()
    }

    /// The next (or previous) marked line after `from`, wrapping around:
    /// (line, wrapped).
    pub fn step(&mut self, doc: &Document, from: usize, forward: bool) -> Option<(usize, bool)> {
        let lines = self.lines(doc);
        if forward {
            match lines.iter().find(|l| **l > from) {
                Some(l) => Some((*l, false)),
                None => lines.first().map(|l| (*l, true)),
            }
        } else {
            match lines.iter().rev().find(|l| **l < from) {
                Some(l) => Some((*l, false)),
                None => lines.last().map(|l| (*l, true)),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use text3_core::{Change, Transaction};

    fn doc(text: &str) -> Document {
        Document::from_saved_text(text)
    }

    #[test]
    fn marks_follow_inserted_and_deleted_lines() {
        let mut d = doc("a\nb\nc\nd\n");
        let mut m = LineMarks::default();
        assert!(m.toggle(&d, 1));
        assert!(m.toggle(&d, 3));
        // A line inserted above moves both down.
        d.apply(&Transaction::single(Change::insert(0, "new\n")))
            .unwrap();
        assert_eq!(m.lines(&d), [2, 4]);
        // Deleting line "b" entirely removes its mark.
        let b = d.rope().line_to_char(2);
        d.apply(&Transaction::single(Change::delete(b..b + 2)))
            .unwrap();
        assert_eq!(m.lines(&d), [3]);
        // Undo brings the line back, and its mark stays gone only as far as
        // the positions say: the "d" mark is where it was.
        assert!(d.undo());
        assert_eq!(m.lines(&d).last(), Some(&4));
        // Typing inside a marked line keeps it.
        let at = d.rope().line_to_char(4);
        d.apply(&Transaction::single(Change::insert(at, "x")))
            .unwrap();
        assert_eq!(m.lines(&d).last(), Some(&4));
    }

    #[test]
    fn joining_marked_lines_keeps_one_and_steps_wrap() {
        let mut d = doc("one\ntwo\nthree\n");
        let mut m = LineMarks::default();
        m.toggle(&d, 0);
        m.toggle(&d, 1);
        // Backspace at the start of "two" joins it to "one".
        d.apply(&Transaction::single(Change::delete(3..4))).unwrap();
        assert_eq!(m.lines(&d), [0]);
        m.toggle(&d, 1);
        assert_eq!(m.step(&d, 0, true), Some((1, false)));
        assert_eq!(m.step(&d, 1, true), Some((0, true)), "wraps to the first");
        assert_eq!(m.step(&d, 0, false), Some((1, true)), "wraps to the last");
        m.set_lines(&d, &[0, 99]);
        assert_eq!(m.lines(&d), [0], "lines past the end are dropped");
    }
}
