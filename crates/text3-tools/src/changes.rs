//! Change marks: which lines of a document were added, changed or
//! deleted relative to another version of it (the committed one, #466).
//!
//! Both sides are split into lines the way the editor's text buffer
//! counts them (CR LF, LF, CR, VT, FF, NEL, LS and PS end a line), without
//! their terminators, and a leading byte-order mark is ignored: a file
//! checked out with CR LF and edited with LF, or saved with a BOM the
//! committed version lacks, shows no marks for that alone.

use std::ops::Range;
use std::time::{Duration, Instant};

use similar::{Algorithm, DiffOp, capture_diff_slices_deadline};

/// How long a diff may search before a coarser (still correct) result.
const DEADLINE: Duration = Duration::from_millis(500);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MarkKind {
    /// Lines that are new.
    Added,
    /// Lines that replace others.
    Changed,
    /// Lines were removed before `lines.start` (an empty range; at the
    /// line count when removed at the end).
    Deleted,
}

/// One run of changed lines in the current text (0-based lines).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    pub lines: Range<usize>,
    pub kind: MarkKind,
}

impl Change {
    /// The line a change is shown and reached at: its first line, or for
    /// a deletion the line after it (the last line at the end).
    pub fn line(&self, line_count: usize) -> usize {
        self.lines.start.min(line_count.saturating_sub(1))
    }
}

/// The lines of `text` without their terminators, as the editor numbers
/// them (a text ending in a line break has an empty last line).
pub fn lines(text: &str) -> Vec<&str> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut out = Vec::new();
    let mut rest = text;
    loop {
        match rest.find([
            '\n', '\r', '\u{0b}', '\u{0c}', '\u{85}', '\u{2028}', '\u{2029}',
        ]) {
            Some(i) => {
                out.push(&rest[..i]);
                let brk = if rest[i..].starts_with("\r\n") {
                    2
                } else {
                    rest[i..].chars().next().map_or(1, char::len_utf8)
                };
                rest = &rest[i + brk..];
            }
            None => {
                out.push(rest);
                return out;
            }
        }
    }
}

/// `text` with every CR LF, CR and LF replaced by `brk`, so a committed
/// version compares with a document that uses other line ends (Compare
/// with Committed Version).
pub fn with_line_breaks(text: &str, brk: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(i) = rest.find(['\n', '\r']) {
        out.push_str(&rest[..i]);
        out.push_str(brk);
        let n = if rest[i..].starts_with("\r\n") { 2 } else { 1 };
        rest = &rest[i + n..];
    }
    out.push_str(rest);
    out
}

/// The changes that turn `base` into `current`, in line order.
pub fn changes(base: &str, current: &str) -> Vec<Change> {
    let a = lines(base);
    let b = lines(current);
    let deadline = Some(Instant::now() + DEADLINE);
    let mut out: Vec<Change> = Vec::new();
    for op in capture_diff_slices_deadline(Algorithm::Myers, &a, &b, deadline) {
        let change = match op {
            DiffOp::Equal { .. } => continue,
            DiffOp::Insert {
                new_index, new_len, ..
            } => Change {
                lines: new_index..new_index + new_len,
                kind: MarkKind::Added,
            },
            DiffOp::Delete { new_index, .. } => Change {
                lines: new_index..new_index,
                kind: MarkKind::Deleted,
            },
            DiffOp::Replace {
                new_index, new_len, ..
            } => Change {
                lines: new_index..new_index + new_len,
                kind: MarkKind::Changed,
            },
        };
        out.push(change);
    }
    out
}

/// The kind of mark line `line` gets (deletions are not a line's own).
pub fn kind_at(changes: &[Change], line: usize) -> Option<MarkKind> {
    let i = changes.partition_point(|c| c.lines.end <= line && c.lines.start < line);
    changes[i..]
        .iter()
        .take_while(|c| c.lines.start <= line)
        .find(|c| c.lines.contains(&line))
        .map(|c| c.kind)
}

/// Whether lines were deleted just before line `line` (at `line_count`:
/// at the end).
pub fn deleted_before(changes: &[Change], line: usize) -> bool {
    let i = changes.partition_point(|c| c.lines.start < line);
    changes[i..]
        .iter()
        .take_while(|c| c.lines.start == line)
        .any(|c| c.kind == MarkKind::Deleted)
}

/// The strongest mark among `lines` (a folded block shown as one row):
/// changed if any line changed or was deleted inside, else added.
pub fn kind_in(changes: &[Change], lines: Range<usize>) -> Option<MarkKind> {
    let i = changes.partition_point(|c| c.lines.end < lines.start);
    let mut found = None;
    for c in changes[i..]
        .iter()
        .take_while(|c| c.lines.start < lines.end)
    {
        let inside = match c.kind {
            MarkKind::Deleted => c.lines.start > lines.start && c.lines.start < lines.end,
            _ => c.lines.start < lines.end && c.lines.end > lines.start,
        };
        if inside {
            match c.kind {
                MarkKind::Added => found = found.or(Some(MarkKind::Added)),
                _ => return Some(MarkKind::Changed),
            }
        }
    }
    found
}

/// The change Next (`forward`) or Previous Change goes to from line
/// `from`, and whether it wrapped around the document.
pub fn step(
    changes: &[Change],
    line_count: usize,
    from: usize,
    forward: bool,
) -> Option<(usize, bool)> {
    if changes.is_empty() {
        return None;
    }
    let at = |i: usize| changes[i].line(line_count);
    if forward {
        match (0..changes.len()).find(|&i| at(i) > from) {
            Some(i) => Some((i, false)),
            None => Some((0, true)),
        }
    } else {
        match (0..changes.len()).rev().find(|&i| at(i) < from) {
            Some(i) => Some((i, false)),
            None => Some((changes.len() - 1, true)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(base: &str, current: &str) -> Vec<(Range<usize>, MarkKind)> {
        changes(base, current)
            .into_iter()
            .map(|c| (c.lines, c.kind))
            .collect()
    }

    #[test]
    fn added_changed_and_deleted_lines() {
        let base = "a\nb\nc\nd\ne\n";
        assert_eq!(kinds(base, base), []);
        assert_eq!(
            kinds(base, "a\nnew\nb\nc\nd\ne\n"),
            [(1..2, MarkKind::Added)]
        );
        assert_eq!(kinds(base, "a\nB\nc\nd\ne\n"), [(1..2, MarkKind::Changed)]);
        assert_eq!(kinds(base, "a\nd\ne\n"), [(1..1, MarkKind::Deleted)]);
        assert_eq!(
            kinds(base, "a\nb\nc\n"),
            [(3..3, MarkKind::Deleted)],
            "deleted at the end: before the empty last line"
        );
        assert_eq!(
            kinds(base, "x\na\nb\nC\nd\n"),
            [
                (0..1, MarkKind::Added),
                (3..4, MarkKind::Changed),
                (5..5, MarkKind::Deleted)
            ]
        );
    }

    #[test]
    fn line_endings_and_bom_are_not_changes() {
        let lf = "one\ntwo\nthree\n";
        assert_eq!(kinds("one\r\ntwo\r\nthree\r\n", lf), [], "CR LF checkout");
        assert_eq!(kinds(lf, "one\r\ntwo\r\nthree\r\n"), []);
        assert_eq!(kinds("one\rtwo\rthree\r", lf), [], "old Mac line ends");
        assert_eq!(kinds(lf, "\u{feff}one\ntwo\nthree\n"), [], "BOM");
        assert_eq!(
            kinds("one\r\ntwo\r\nthree\r\n", "one\ntwo!\nthree\n"),
            [(1..2, MarkKind::Changed)],
            "only the edited line in a CR LF checkout"
        );
        // Lines as the editor counts them, Unicode breaks included.
        assert_eq!(lines("a\u{2028}b\r\nc"), ["a", "b", "c"]);
        assert_eq!(lines("a\n"), ["a", ""]);
        assert_eq!(with_line_breaks("a\nb\r\nc\rd", "\r\n"), "a\r\nb\r\nc\r\nd");
        assert_eq!(with_line_breaks("a\r\nb\r\n", "\n"), "a\nb\n");
    }

    #[test]
    fn marks_per_line_and_in_folds() {
        let c = changes("a\nb\nc\nd\ne\nf\n", "a\nx\nb\nC\ne\nf\n");
        // a, x (added), b, C (replaces c and d), e, f.
        assert_eq!(kind_at(&c, 0), None);
        assert_eq!(kind_at(&c, 1), Some(MarkKind::Added));
        assert_eq!(kind_at(&c, 3), Some(MarkKind::Changed));
        assert_eq!(kind_at(&c, 4), None);
        let d = changes("a\nb\nc\nd\n", "a\nd\n");
        assert!(deleted_before(&d, 1));
        assert!(!deleted_before(&d, 0) && !deleted_before(&d, 2));
        // A fold over lines 0..=4 hides the change at 3: the row shows it.
        assert_eq!(kind_in(&c, 0..5), Some(MarkKind::Changed));
        assert_eq!(kind_in(&c, 0..3), Some(MarkKind::Added));
        assert_eq!(kind_in(&c, 4..6), None);
        assert_eq!(kind_in(&d, 0..3), Some(MarkKind::Changed), "deleted inside");
        assert_eq!(
            kind_in(&d, 1..3),
            None,
            "deleted before the fold's first line"
        );
    }

    #[test]
    fn next_and_previous_wrap() {
        let c = changes("a\nb\nc\nd\ne\nf\ng\n", "a\nB\nc\nd\ne\nF\ng\nh\n");
        let n = 9;
        assert_eq!(step(&c, n, 0, true), Some((0, false)));
        assert_eq!(step(&c, n, 1, true), Some((1, false)));
        assert_eq!(step(&c, n, 5, true), Some((2, false)));
        assert_eq!(step(&c, n, 7, true), Some((0, true)), "wraps to the first");
        assert_eq!(step(&c, n, 7, false), Some((1, false)));
        assert_eq!(step(&c, n, 1, false), Some((2, true)), "wraps to the last");
        assert_eq!(step(&[], n, 1, false), None);
        // A deletion at the end is reached on the last line.
        let end = changes("a\nb\n", "a\n");
        assert_eq!(end[0].line(2), 1);
    }
}
