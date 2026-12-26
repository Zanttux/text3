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
    /// The lines of the other version (the committed one) this change
    /// replaces, for Stage and Discard (#929); empty for added lines.
    pub base: Range<usize>,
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
                old_index,
                new_index,
                new_len,
            } => Change {
                lines: new_index..new_index + new_len,
                kind: MarkKind::Added,
                base: old_index..old_index,
            },
            DiffOp::Delete {
                old_index,
                old_len,
                new_index,
            } => Change {
                lines: new_index..new_index,
                kind: MarkKind::Deleted,
                base: old_index..old_index + old_len,
            },
            DiffOp::Replace {
                old_index,
                old_len,
                new_index,
                new_len,
            } => Change {
                lines: new_index..new_index + new_len,
                kind: MarkKind::Changed,
                base: old_index..old_index + old_len,
            },
        };
        out.push(change);
    }
    out
}

/// The change the caret on `line` is in: one whose lines contain it, or
/// the line Next/Previous Change reaches for it (a deletion is reached on
/// the line after it). The first such change.
pub fn at_line(changes: &[Change], line_count: usize, line: usize) -> Option<usize> {
    changes
        .iter()
        .position(|c| c.lines.contains(&line) || c.line(line_count) == line)
}

/// Terminator style of `text`: the first line break in it, else `\n`.
fn first_break(text: &str) -> &str {
    match text.find(['\n', '\r']) {
        Some(i) if text[i..].starts_with("\r\n") => "\r\n",
        Some(i) => &text[i..i + 1],
        None => "\n",
    }
}

/// `text` as (line, its terminator) pairs the way [`lines`] counts them,
/// after a leading byte-order mark (returned apart). The last pair has no
/// terminator.
fn segments(text: &str) -> (&str, Vec<(&str, &str)>) {
    let (bom, rest) = match text.strip_prefix('\u{feff}') {
        Some(r) => (&text[..text.len() - r.len()], r),
        None => ("", text),
    };
    let mut out = Vec::new();
    let mut rest = rest;
    while let Some(i) = rest.find([
        '\n', '\r', '\u{0b}', '\u{0c}', '\u{85}', '\u{2028}', '\u{2029}',
    ]) {
        let brk = if rest[i..].starts_with("\r\n") {
            2
        } else {
            rest[i..].chars().next().map_or(1, char::len_utf8)
        };
        out.push((&rest[..i], &rest[i..i + brk]));
        rest = &rest[i + brk..];
    }
    out.push((rest, ""));
    (bom, out)
}

/// `index` with the changes it has against `current` that touch `change`
/// (a change against another version, e.g. `HEAD`) made the same as in
/// `current`: the text to write to the Git index to stage that change.
/// Everything else in `index` is kept byte for byte, and new lines get the
/// line break `index` uses. None when nothing of `change` differs from
/// `index`, i.e. it is already staged.
pub fn staged_text(index: &str, current: &str, change: &Change) -> Option<String> {
    let touches = |c: &Change| {
        let hi = |r: &Range<usize>| if r.end > r.start { r.end - 1 } else { r.start };
        c.lines.start <= hi(&change.lines) && change.lines.start <= hi(&c.lines)
    };
    let hunks: Vec<Change> = changes(index, current)
        .into_iter()
        .filter(|c| touches(c))
        .collect();
    if hunks.is_empty() {
        return None;
    }
    let brk = first_break(index);
    let (bom, old) = segments(index);
    let (_, new) = segments(current);
    let mut out: Vec<(&str, &str)> = Vec::new();
    let mut at = 0;
    for h in &hunks {
        out.extend_from_slice(&old[at..h.base.start]);
        for &(line, _) in &new[h.lines.clone()] {
            out.push((line, brk));
        }
        at = h.base.end;
    }
    out.extend_from_slice(&old[at..]);
    // Every line but the last ends in a break, the last in none.
    let last = out.len().saturating_sub(1);
    let mut text = String::from(bom);
    for (i, (line, term)) in out.iter().enumerate() {
        text.push_str(line);
        if i < last {
            text.push_str(if term.is_empty() { brk } else { term });
        }
    }
    Some(text)
}

/// The edit that makes the lines of `change` in a document the lines of
/// the other version again (Discard Change): the char range to replace
/// and its new text. `start_of(l)` is the char index where line `l`
/// begins, `lines` the document's line count, `chars` its length,
/// `sep_before` the line break ending its line `change.lines.start - 1`,
/// `brk` the break new lines get, `base` the other version's lines.
pub fn discard_edit(
    change: &Change,
    base: &[&str],
    lines: usize,
    chars: usize,
    start_of: impl Fn(usize) -> usize,
    sep_before: &str,
    brk: &str,
) -> (Range<usize>, String) {
    let (s, e) = (change.lines.start, change.lines.end);
    let from = &base[change.base.clone()];
    if e < lines {
        let text: String = from.iter().flat_map(|l| [*l, brk]).collect();
        return (start_of(s)..start_of(e), text);
    }
    // The change reaches the end, which has no break of its own.
    let joined = from.join(brk);
    if s == 0 {
        (0..chars, joined)
    } else if s == lines {
        (chars..chars, format!("{brk}{joined}"))
    } else if from.is_empty() {
        (start_of(s) - sep_before.chars().count()..chars, joined)
    } else {
        (
            start_of(s) - sep_before.chars().count()..chars,
            format!("{sep_before}{joined}"),
        )
    }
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

    /// Apply Discard to the change at `k`, as the editor does.
    fn discard(base: &str, cur: &str, k: usize) -> String {
        let list = changes(base, cur);
        let b = lines(base);
        let chars: Vec<char> = cur.chars().collect();
        let mut starts = vec![0usize];
        let mut i = 0;
        while i < chars.len() {
            if chars[i] == '\r' && chars.get(i + 1) == Some(&'\n') {
                i += 1;
            }
            if matches!(chars[i], '\n' | '\r') {
                starts.push(i + 1);
            }
            i += 1;
        }
        let c = &list[k];
        let sep: String = if c.lines.start > 0 {
            chars[starts[c.lines.start - 1]
                ..starts.get(c.lines.start).copied().unwrap_or(chars.len())]
                .iter()
                .filter(|ch| matches!(ch, '\n' | '\r'))
                .collect()
        } else {
            String::new()
        };
        let (r, text) = discard_edit(c, &b, starts.len(), chars.len(), |l| starts[l], &sep, "\n");
        let mut out: String = chars[..r.start].iter().collect();
        out.push_str(&text);
        out.extend(&chars[r.end..]);
        out
    }

    /// Every pair of small texts: discarding or staging change after
    /// change ends at the other version, and a staged change is not
    /// staged again.
    #[test]
    fn discard_and_stage_reach_the_other_version() {
        let pieces = [
            "", "a", "b", "a\nb", "a\n", "a\nb\n", "b\na\n", "a\nc\nb", "x\n\ny", "\n",
        ];
        for base in pieces {
            for cur in pieces {
                let mut t = cur.to_string();
                for _ in 0..8 {
                    if changes(base, &t).is_empty() {
                        break;
                    }
                    t = discard(base, &t, 0);
                }
                assert_eq!(t, base, "discard {cur:?} -> {base:?}");
            }
        }
        for base in pieces {
            for cur in pieces {
                let mut idx = base.to_string();
                for _ in 0..8 {
                    let list = changes(&idx, cur);
                    let Some(c) = list.first() else { break };
                    idx = staged_text(&idx, cur, c).expect("a change differs");
                }
                assert_eq!(idx, cur, "stage {base:?} -> {cur:?}");
            }
        }
    }

    #[test]
    fn stage_one_of_two_changes_keeps_the_rest_of_the_index() {
        let base = "a\nb\nc\nd\ne\n";
        let cur = "A\nb\nc\nd\nE\n";
        let list = changes(base, cur);
        assert_eq!(list.len(), 2);
        assert_eq!(
            staged_text(base, cur, &list[1]).as_deref(),
            Some("a\nb\nc\nd\nE\n")
        );
        // Already staged: nothing differs for it.
        assert_eq!(staged_text("a\nb\nc\nd\nE\n", cur, &list[1]), None);
        // CRLF index stays CRLF, a BOM stays.
        let crlf = "\u{feff}a\r\nb\r\n";
        let c = changes(crlf, "a\nB\n");
        assert_eq!(
            staged_text(crlf, "a\nB\n", &c[0]).as_deref(),
            Some("\u{feff}a\r\nB\r\n")
        );
        assert_eq!(at_line(&list, 6, 0), Some(0));
        assert_eq!(at_line(&list, 6, 2), None);
        assert_eq!(at_line(&list, 6, 4), Some(1));
    }
}
