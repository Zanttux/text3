//! Whole-line operations over the lines touched by each selection:
//! delete, duplicate, move up/down, indent/outdent and line comments. Each
//! produces one transaction.

use std::ops::Range;

use ropey::Rope;

use crate::selection::{Selection, Selections, line_content_end};
use crate::transaction::{Change, Transaction};

/// Inclusive line spans covered by the selections, merged (overlapping or
/// adjacent) and ascending.
/// A selection ending at the start of a line does not include that line.
fn blocks(rope: &Rope, sels: &Selections) -> Vec<(usize, usize)> {
    let mut out: Vec<(usize, usize)> = Vec::new();
    for s in sels.iter() {
        let r = s.range();
        let first = rope.char_to_line(r.start);
        let mut last = rope.char_to_line(r.end);
        if last > first && rope.line_to_char(last) == r.end {
            last -= 1;
        }
        match out.last_mut() {
            // Adjacent blocks merge too: they act as one block, and their
            // edits would otherwise touch the same line break.
            Some(prev) if first <= prev.1 + 1 => prev.1 = prev.1.max(last),
            _ => out.push((first, last)),
        }
    }
    out
}

fn last_line(rope: &Rope) -> usize {
    rope.len_lines().saturating_sub(1)
}

/// Char range of lines `a..=b` including the final line break, if any.
fn span(rope: &Rope, a: usize, b: usize) -> Range<usize> {
    let end = if b >= last_line(rope) {
        rope.len_chars()
    } else {
        rope.line_to_char(b + 1)
    };
    rope.line_to_char(a)..end
}

fn text(rope: &Rope, r: &Range<usize>) -> String {
    rope.slice(r.clone()).to_string()
}

/// Split `s` into content and trailing line break.
fn split_break(s: &str) -> (&str, &str) {
    for br in [
        "\r\n", "\n", "\r", "\u{0B}", "\u{0C}", "\u{85}", "\u{2028}", "\u{2029}",
    ] {
        if let Some(c) = s.strip_suffix(br) {
            return (c, &s[c.len()..]);
        }
    }
    (s, "")
}

/// One edit per block plus how carets inside the block move.
struct BlockEdit {
    range: Range<usize>,
    text: String,
    /// Shift (in chars, may be negative) applied to carets in the block.
    shift: isize,
    /// Where carets go instead of shifting (used by delete).
    collapse_to: Option<usize>,
    block: Range<usize>,
}

fn apply_blocks(sels: &Selections, edits: Vec<BlockEdit>) -> (Transaction, Selections) {
    let mut tx = Transaction::new();
    for e in edits.iter().rev() {
        tx.push(Change::replace(e.range.clone(), e.text.clone()));
    }
    // Map each caret: shift by the net size change of earlier edits, plus
    // its own block's shift.
    let map = |p: usize| -> usize {
        let mut delta: isize = 0;
        for e in &edits {
            let in_block = p >= e.block.start && p <= e.block.end;
            if in_block {
                if let Some(c) = e.collapse_to {
                    return c.saturating_add_signed(delta);
                }
                // Keep carets inside the replaced region: a caret on the
                // block's end can otherwise overshoot when the trailing
                // line break changes hands.
                let new_end = e.range.start + e.text.chars().count();
                let local = p
                    .saturating_add_signed(e.shift)
                    .clamp(e.range.start, new_end);
                return local.saturating_add_signed(delta);
            }
            if p < e.range.start {
                break;
            }
            delta += e.text.chars().count() as isize - e.range.len() as isize;
        }
        p.saturating_add_signed(delta)
    };
    let next = sels
        .iter()
        .map(|s| Selection::new(map(s.anchor), map(s.head)))
        .collect();
    (tx, Selections::new(next, 0, usize::MAX))
}

pub fn delete_lines(rope: &Rope, sels: &Selections) -> (Transaction, Selections) {
    remove_lines(rope, sels, false)
}

/// Remove just what [`copied_lines`] copies: the empty last line has no
/// text of its own, so the break before it stays (#1191).
pub fn cut_lines(rope: &Rope, sels: &Selections) -> (Transaction, Selections) {
    remove_lines(rope, sels, true)
}

fn remove_lines(rope: &Rope, sels: &Selections, cut: bool) -> (Transaction, Selections) {
    let len = rope.len_chars();
    let keep_last_break = cut && rope.line_to_char(last_line(rope)) == len;
    let edits = blocks(rope, sels)
        .into_iter()
        .filter_map(|(a, b)| {
            let block = span(rope, a, b);
            if cut && block.is_empty() {
                return None;
            }
            // Deleting the last line also removes the break before it.
            let remove_previous_break = b >= last_line(rope) && a > 0 && !keep_last_break;
            let range = if remove_previous_break {
                line_content_end(rope, a - 1)..len
            } else {
                block.clone()
            };
            let collapse = if remove_previous_break {
                rope.line_to_char(a - 1)
            } else {
                range.start
            };
            Some(BlockEdit {
                range,
                text: String::new(),
                shift: 0,
                collapse_to: Some(collapse),
                block,
            })
        })
        .collect();
    apply_blocks(sels, edits)
}

/// Text of each line containing a caret, once and in document order.
/// The existing line break belongs to the line; the final line may have none.
pub fn copied_lines(rope: &Rope, sels: &Selections) -> Option<String> {
    if rope.len_chars() == 0 {
        return None;
    }
    let mut out = String::new();
    for (a, b) in blocks(rope, sels) {
        out.push_str(&text(rope, &span(rope, a, b)));
    }
    (!out.is_empty()).then_some(out)
}

/// Insert a linewise clipboard above each caret's line, leaving each caret
/// at its former position within that line. One transaction is one undo step.
pub fn paste_lines(
    rope: &Rope,
    sels: &Selections,
    copied: &str,
    newline: &str,
) -> (Transaction, Selections) {
    let mut insert = copied.to_owned();
    if split_break(&insert).1.is_empty() {
        insert.push_str(newline);
    }
    let width = insert.chars().count();
    let mut starts: Vec<usize> = sels
        .iter()
        .map(|s| rope.line_to_char(rope.char_to_line(s.head)))
        .collect();
    starts.sort_unstable();
    starts.dedup();
    let mut tx = Transaction::new();
    for &at in starts.iter().rev() {
        tx.push(Change::insert(at, insert.clone()));
    }
    let next = sels
        .iter()
        .map(|s| {
            let shift = width * starts.partition_point(|&at| at <= s.head);
            Selection::cursor(s.head + shift)
        })
        .collect();
    (tx, Selections::new(next, 0, usize::MAX))
}

/// Copy the touched lines below themselves; carets move into the copy.
pub fn duplicate_lines(rope: &Rope, sels: &Selections, newline: &str) -> (Transaction, Selections) {
    let edits = blocks(rope, sels)
        .into_iter()
        .map(|(a, b)| {
            let block = span(rope, a, b);
            let t = text(rope, &block);
            let (content, br) = split_break(&t);
            let (at, insert) = if br.is_empty() {
                (block.end, format!("{newline}{content}"))
            } else {
                (block.end, t.clone())
            };
            let shift = insert.chars().count() as isize;
            BlockEdit {
                range: at..at,
                text: insert,
                shift,
                collapse_to: None,
                block,
            }
        })
        .collect();
    apply_blocks(sels, edits)
}

/// Swap the touched lines with the line above (`down == false`) or below.
/// Blocks already at the document edge stay put.
pub fn move_lines(rope: &Rope, sels: &Selections, down: bool) -> (Transaction, Selections) {
    let last = last_line(rope);
    let edits = blocks(rope, sels)
        .into_iter()
        .filter(|&(a, b)| if down { b < last } else { a > 0 })
        .map(|(a, b)| {
            let block = span(rope, a, b);
            let bt = text(rope, &block);
            if down {
                let other = span(rope, b + 1, b + 1);
                let ot = text(rope, &other);
                let (oc, obr) = split_break(&ot);
                let new = if obr.is_empty() {
                    // The line below is the last line: it gains the block's
                    // break, the block loses it.
                    let (bc, bbr) = split_break(&bt);
                    format!("{oc}{bbr}{bc}")
                } else {
                    format!("{ot}{bt}")
                };
                let shift = if obr.is_empty() {
                    (oc.chars().count() + split_break(&bt).1.chars().count()) as isize
                } else {
                    ot.chars().count() as isize
                };
                BlockEdit {
                    range: block.start..other.end,
                    text: new,
                    shift,
                    collapse_to: None,
                    block,
                }
            } else {
                let other = span(rope, a - 1, a - 1);
                let ot = text(rope, &other);
                let (oc, obr) = split_break(&ot);
                let (bc, bbr) = split_break(&bt);
                let new = if bbr.is_empty() {
                    // The block is the last line: it gains the break.
                    format!("{bc}{obr}{oc}")
                } else {
                    format!("{bt}{ot}")
                };
                BlockEdit {
                    range: other.start..block.end,
                    text: new,
                    shift: -(ot.chars().count() as isize),
                    collapse_to: None,
                    block,
                }
            }
        })
        .collect();
    apply_blocks(sels, edits)
}

/// Per-line edits (in document order) as one transaction; selections
/// follow the text.
fn line_edits(sels: &Selections, edits: Vec<(Range<usize>, String)>) -> (Transaction, Selections) {
    let mut tx = Transaction::new();
    for (r, t) in edits.into_iter().rev() {
        tx.push(Change::replace(r, t));
    }
    let next = sels
        .iter()
        .map(|s| Selection::new(tx.map_pos(s.anchor), tx.map_pos(s.head)))
        .collect();
    (tx, Selections::new(next, 0, usize::MAX))
}

/// Lines touched by the selections (each once), with their start char and
/// content (without the line break).
fn touched_lines(rope: &Rope, sels: &Selections) -> Vec<(usize, String)> {
    blocks(rope, sels)
        .into_iter()
        .flat_map(|(a, b)| a..=b)
        .map(|l| {
            let start = rope.line_to_char(l);
            (
                start,
                rope.slice(start..line_content_end(rope, l)).to_string(),
            )
        })
        .collect()
}

/// Join the lines each selection touches into one, or a single touched
/// line with the next (#1133). Selections whose lines overlap make one line
/// together. The spaces and tabs at each seam become one space, or nothing
/// where a side is empty. The break that ends the text stays.
pub fn join_lines(rope: &Rope, sels: &Selections) -> (Transaction, Selections) {
    // The empty line after a last break is no line to join.
    let end = last_line(rope);
    let last = if rope.line_to_char(end) == rope.len_chars() {
        end.saturating_sub(1)
    } else {
        end
    };
    let mut joins: Vec<(usize, usize)> = Vec::new();
    for s in sels.iter() {
        for (a, b) in blocks(rope, &Selections::single(*s)) {
            let b = if a == b { b + 1 } else { b }.min(last);
            match joins.last_mut() {
                Some(prev) if a <= prev.1 => prev.1 = prev.1.max(b),
                _ => joins.push((a, b)),
            }
        }
    }
    let blank = |c: &char| matches!(c, ' ' | '\t');
    // Where a line's text starts and ends, without the blanks around it.
    let content = |line: usize| {
        let (start, end) = (rope.line_to_char(line), line_content_end(rope, line));
        let lead = rope.slice(start..end).chars().take_while(blank).count();
        let mut tail = 0;
        let mut chars = rope.chars_at(end);
        while tail < end - start - lead && chars.prev().is_some_and(|c| blank(&c)) {
            tail += 1;
        }
        (start + lead, end - tail)
    };
    // One change for each joined line: Undo puts a caret at every change.
    let mut changes = Vec::new();
    // What the seams take out, for the selections: (range, chars put in,
    // chars the text before has lost).
    let mut seams: Vec<(Range<usize>, usize, usize)> = Vec::new();
    let mut lost = 0;
    for (a, b) in joins.into_iter().filter(|(a, b)| a < b) {
        let first = content(a);
        let mut any = first.0 < first.1;
        let from = if any { first.1 } else { rope.line_to_char(a) };
        let (mut end, mut text) = (from, String::new());
        for line in a + 1..=b {
            let (start, stop) = content(line);
            let filled = start < stop;
            if !filled && line < b {
                continue;
            }
            let (to, gap) = match filled {
                true => (start, usize::from(any)),
                false => (line_content_end(rope, line), 0),
            };
            seams.push((end..to, gap, lost));
            lost += to - end - gap;
            text.push_str(&" "[..gap]);
            if filled {
                text.extend(rope.slice(start..stop).chunks());
                any = true;
            }
            end = if filled { stop } else { to };
        }
        changes.push(Change::replace(from..end, text));
    }
    let map = |p: usize| {
        let after = seams.partition_point(|(r, ..)| r.start < p);
        match after.checked_sub(1).map(|i| &seams[i]) {
            None => p,
            Some((r, _, lost)) if p < r.end => r.start - lost,
            Some((r, gap, lost)) => p + gap - r.len() - lost,
        }
    };
    let next = sels
        .iter()
        .map(|s| Selection::new(map(s.anchor), map(s.head)))
        .collect();
    let mut tx = Transaction::new();
    for c in changes.into_iter().rev() {
        tx.push(c);
    }
    (tx, Selections::new(next, 0, usize::MAX))
}

/// Insert `indent` at the start of every non-blank touched line.
pub fn indent_lines(rope: &Rope, sels: &Selections, indent: &str) -> (Transaction, Selections) {
    let edits = touched_lines(rope, sels)
        .into_iter()
        .filter(|(_, t)| !t.trim().is_empty())
        .map(|(start, _)| (start..start, indent.to_owned()))
        .collect();
    line_edits(sels, edits)
}

/// Remove one level of indentation (a tab, or up to `tab` spaces) from the
/// start of every touched line.
pub fn outdent_lines(rope: &Rope, sels: &Selections, tab: usize) -> (Transaction, Selections) {
    let edits = touched_lines(rope, sels)
        .into_iter()
        .filter_map(|(start, t)| {
            let n = if t.starts_with('\t') {
                1
            } else {
                t.chars().take(tab.max(1)).take_while(|c| *c == ' ').count()
            };
            (n > 0).then(|| (start..start + n, String::new()))
        })
        .collect();
    line_edits(sels, edits)
}

/// Comment the touched lines out with `prefix` (e.g. `//`), or, if every
/// non-blank one already is, remove the prefix (and one following space).
/// The prefix goes at the smallest indentation so the block stays aligned.
pub fn toggle_comment(rope: &Rope, sels: &Selections, prefix: &str) -> (Transaction, Selections) {
    let lines: Vec<(usize, String)> = touched_lines(rope, sels)
        .into_iter()
        .filter(|(_, t)| !t.trim().is_empty())
        .collect();
    let indent_of = |t: &str| t.chars().take_while(|c| *c == ' ' || *c == '\t').count();
    let all_commented = !lines.is_empty()
        && lines
            .iter()
            .all(|(_, t)| t.trim_start_matches([' ', '\t']).starts_with(prefix));
    let edits = if all_commented {
        lines
            .iter()
            .map(|(start, t)| {
                let at = start + indent_of(t);
                let rest: String = t
                    .chars()
                    .skip(indent_of(t) + prefix.chars().count())
                    .collect();
                let n = prefix.chars().count() + usize::from(rest.starts_with(' '));
                (at..at + n, String::new())
            })
            .collect()
    } else {
        let col = lines.iter().map(|(_, t)| indent_of(t)).min().unwrap_or(0);
        lines
            .iter()
            .map(|(start, _)| (start + col..start + col, format!("{prefix} ")))
            .collect()
    };
    line_edits(sels, edits)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Document;

    fn run(
        text: &str,
        sels: Vec<Selection>,
        f: impl Fn(&Rope, &Selections) -> (Transaction, Selections),
    ) -> (String, Vec<Selection>) {
        let mut doc = Document::from_saved_text(text);
        let s = Selections::new(sels, 0, doc.len_chars());
        let (tx, next) = f(doc.rope(), &s);
        doc.apply(&tx).unwrap();
        let out = doc.text();
        if out != text {
            assert!(doc.undo());
            assert_eq!(doc.text(), text, "undo restores");
        }
        (out, next.iter().copied().collect())
    }

    fn apply(
        text: &str,
        sel: (usize, usize),
        f: impl Fn(&Rope, &Selections) -> (Transaction, Selections),
    ) -> (String, Selection) {
        let mut rope = Rope::from_str(text);
        let sels = Selections::single(Selection::new(sel.0, sel.1));
        let (tx, next) = f(&rope, &sels);
        tx.apply(&mut rope).unwrap();
        (rope.to_string(), next.primary())
    }

    /// Undo of a join of many lines is one change: it took minutes with one
    /// for each line, and left a caret at every one.
    #[test]
    fn a_join_of_many_lines_is_undone_at_once() {
        let text = "word\n".repeat(200_000);
        let mut doc = crate::Document::from_saved_text(&text);
        let all = Selections::single(Selection::new(0, text.len()));
        let (tx, next) = join_lines(doc.rope(), &all);
        assert_eq!(next.primary().range(), 0..text.len());
        assert_eq!(tx.changes().len(), 1);
        doc.apply(&tx).unwrap();
        assert_eq!(doc.len_chars(), text.len());
        let start = std::time::Instant::now();
        assert!(doc.undo());
        assert!(start.elapsed() < std::time::Duration::from_secs(5));
        assert_eq!(doc.text(), text);
    }

    #[test]
    fn lines_join_with_one_space_at_each_seam() {
        let join = |text: &str, ranges: &[(usize, usize)]| {
            let rope = Rope::from_str(text);
            let items = ranges.iter().map(|&(a, b)| Selection::new(a, b)).collect();
            let sels = Selections::new(items, 0, rope.len_chars());
            let (tx, next) = join_lines(&rope, &sels);
            let mut doc = crate::Document::from_saved_text(text);
            doc.apply(&tx).unwrap();
            let heads: Vec<_> = next.iter().map(|s| (s.anchor, s.head)).collect();
            (doc.text(), heads)
        };
        let text = |t: &str, r: &[(usize, usize)]| join(t, r).0;
        // A caret joins its line with the next, and stays in its text.
        assert_eq!(
            join("  one \t\r\n\ttwo\r\nx", &[(3, 3)]),
            ("  one two\r\nx".into(), vec![(3, 3)])
        );
        // A selection joins the lines it touches, not the next one.
        assert_eq!(text("a\nb\n  c\nd", &[(0, 6)]), "a b c\nd");
        assert_eq!(text("a\nb\nc", &[(0, 4)]), "a b\nc", "ends at a line start");
        // Empty lines leave no spaces behind.
        assert_eq!(text("a\n\n \nb", &[(0, 6)]), "a b");
        assert_eq!(text(" \nb", &[(0, 0)]), "b");
        assert_eq!(text("a\n  \nb", &[(0, 0)]), "a\nb");
        // Several carets: each its own pair, one edit.
        assert_eq!(text("a\nb\nc\nd\ne", &[(0, 0), (4, 4)]), "a b\nc d\ne");
        // Carets on lines next to each other: their pairs overlap.
        assert_eq!(text("a\nb\nc\nd", &[(0, 0), (2, 2)]), "a b c\nd");
        assert_eq!(text("a\nb\nc\nd", &[(0, 0), (2, 2), (4, 4)]), "a b c d");
        // Selections move with their text; in a seam, to its start.
        let (t, at) = join("a \n  bc\nd\ne", &[(2, 2), (5, 6), (11, 11)]);
        assert_eq!(
            (t.as_str(), at),
            ("a bc d\ne", vec![(1, 1), (2, 3), (8, 8)])
        );
        // The break at the end of the text stays.
        for t in ["a\nb\n", "a\r\nb \r\n"] {
            let last = t.find('b').unwrap();
            assert_eq!(text(t, &[(last, last)]), t);
            assert_eq!(text(t, &[(last, t.len())]), t);
        }
        assert_eq!(text("a\nb\n", &[(0, 4)]), "a b\n");
        // Nothing to join.
        for (t, at) in [("", 0), ("a", 0), ("a\nb ", 2)] {
            assert_eq!(text(t, &[(at, at)]), t);
        }
    }

    #[test]
    fn indent_and_outdent_selected_lines() {
        let text = "a\n\n  b\nc\n";
        let (t, s) = apply(text, (0, 7), |r, s| indent_lines(r, s, "    "));
        assert_eq!(
            t, "    a\n\n      b\nc\n",
            "blank line untouched, c not selected"
        );
        assert_eq!((s.anchor, s.head), (4, 15));
        let (t, _) = apply(&t, (0, 15), |r, s| outdent_lines(r, s, 4));
        assert_eq!(t, "a\n\n  b\nc\n");
        let (t, _) = apply("\tx\n  y\n", (0, 6), |r, s| outdent_lines(r, s, 4));
        assert_eq!(t, "x\ny\n");
    }

    #[test]
    fn toggles_line_comments_at_common_indent() {
        let src = "fn f() {\n    let a = 1;\n\n        b();\n}\n";
        let (t, _) = apply(src, (9, 38), |r, s| toggle_comment(r, s, "//"));
        assert_eq!(t, "fn f() {\n    // let a = 1;\n\n    //     b();\n}\n");
        let len = t.chars().count();
        let (back, _) = apply(&t, (9, len - 2), |r, s| toggle_comment(r, s, "//"));
        assert_eq!(back, src, "toggling twice restores the text");
        let (t, _) = apply("x = 1\n# y\n", (0, 9), |r, s| toggle_comment(r, s, "#"));
        assert_eq!(t, "# x = 1\n# # y\n", "mixed: comment all");
    }

    #[test]
    fn delete_middle_and_last_line() {
        let (t, s) = run("a\nbb\nc", vec![Selection::cursor(3)], delete_lines);
        assert_eq!(t, "a\nc");
        assert_eq!(s, vec![Selection::cursor(2)]);
        let (t, s) = run("a\r\nb", vec![Selection::cursor(3)], delete_lines);
        assert_eq!(t, "a");
        assert_eq!(s, vec![Selection::cursor(0)]);
        let (t, _) = run("only", vec![Selection::cursor(2)], delete_lines);
        assert_eq!(t, "");
    }

    #[test]
    fn cut_mixed_carets_keeps_the_break_before_an_empty_eof_line() {
        let rope = Rope::from_str("a\nb\n");
        let sels = Selections::new(
            vec![Selection::cursor(0), Selection::cursor(4)],
            0,
            rope.len_chars(),
        );
        assert_eq!(copied_lines(&rope, &sels).as_deref(), Some("a\n"));
        let (tx, _) = cut_lines(&rope, &sels);
        let mut after = rope;
        tx.apply(&mut after).unwrap();
        assert_eq!(after.to_string(), "b\n");

        let (t, _) = run(
            "a\nb\n",
            vec![Selection::cursor(2), Selection::cursor(4)],
            cut_lines,
        );
        assert_eq!(
            t, "a\n",
            "adjacent caret lines merge without losing a break"
        );
    }

    #[test]
    fn duplicate_keeps_line_endings_and_moves_caret_into_copy() {
        let (t, s) = run("ab\r\ncd", vec![Selection::cursor(1)], |r, s| {
            duplicate_lines(r, s, "\r\n")
        });
        assert_eq!(t, "ab\r\nab\r\ncd");
        assert_eq!(s, vec![Selection::cursor(5)]);
        let (t, s) = run("ab\ncd", vec![Selection::cursor(4)], |r, s| {
            duplicate_lines(r, s, "\n")
        });
        assert_eq!(t, "ab\ncd\ncd");
        assert_eq!(s, vec![Selection::cursor(7)]);
    }

    #[test]
    fn move_down_and_up_including_last_line() {
        let (t, s) = run("a\nb\nc\n", vec![Selection::cursor(0)], |r, s| {
            move_lines(r, s, true)
        });
        assert_eq!(t, "b\na\nc\n");
        assert_eq!(s, vec![Selection::cursor(2)]);
        // Moving onto the last line without a trailing break.
        let (t, s) = run("a\r\nb", vec![Selection::cursor(1)], |r, s| {
            move_lines(r, s, true)
        });
        assert_eq!(t, "b\r\na");
        assert_eq!(s, vec![Selection::cursor(4)]);
        // Moving the last line up.
        let (t, s) = run("a\nb", vec![Selection::cursor(3)], |r, s| {
            move_lines(r, s, false)
        });
        assert_eq!(t, "b\na");
        assert_eq!(s, vec![Selection::cursor(1)]);
        // Edges are no-ops.
        let (t, _) = run("a\nb", vec![Selection::cursor(0)], |r, s| {
            move_lines(r, s, false)
        });
        assert_eq!(t, "a\nb");
    }

    #[test]
    fn multi_line_selection_moves_as_block() {
        // Lines "b" and "c" selected (ending at start of "d" excludes it).
        let (t, s) = run("a\nb\nc\nd", vec![Selection::new(2, 6)], |r, s| {
            move_lines(r, s, false)
        });
        assert_eq!(t, "b\nc\na\nd");
        assert_eq!(s, vec![Selection::new(0, 4)]);
    }

    #[test]
    fn multiple_cursors_on_separate_lines() {
        let (t, _) = run(
            "1\n2\n3\n4",
            vec![Selection::cursor(0), Selection::cursor(4)],
            |r, s| duplicate_lines(r, s, "\n"),
        );
        assert_eq!(t, "1\n1\n2\n3\n3\n4");
    }
}
