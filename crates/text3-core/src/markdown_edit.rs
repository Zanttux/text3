//! Markdown formatting commands on Markdown source: wrap the selections in
//! inline markers (bold, italic, code) and toggle line prefixes (headings,
//! lists, quotes). Each produces one transaction; running a command again
//! undoes its formatting.

use std::ops::Range;

use ropey::Rope;

use crate::selection::{Selection, Selections, line_content_end};
use crate::transaction::{Change, Transaction};

/// Wrap each selection in `marker` (e.g. `**`), or remove it when the
/// selection is already wrapped (markers just inside or just outside the
/// selection). An empty selection gets an empty pair with the caret inside.
pub fn toggle_wrap(rope: &Rope, sels: &Selections, marker: &str) -> (Transaction, Selections) {
    // `**`/`__` are both bold and `*`/`_` both italic when removing; new
    // markers are always `marker`.
    let alt: &str = match marker {
        "**" => "__",
        "*" => "_",
        m => m,
    };
    let sels = &word_selections(rope, sels);
    let len = rope.len_chars();
    let mut edits: Vec<(Range<usize>, String)> = Vec::new();
    // The selection each edit leaves, as (anchor offset, head offset)
    // relative to the edit's new start, computed after the edits.
    let mut shapes: Vec<(usize, usize, bool)> = Vec::new();
    for s in sels.iter() {
        let r = s.range();
        let text: String = rope.slice(r.clone()).into();
        let n = r.end - r.start;
        let forward = s.head >= s.anchor;
        let m = marker.chars().count();
        // Which marker spelling wraps this selection, if any: inside it or
        // just around it. For italic inside bold (`***x***`) the single
        // marker nearest the text is the italic one.
        let wrapped_in = |mk: &str| {
            text.chars().count() >= 2 * m
                && text.starts_with(mk)
                && text.ends_with(mk)
                && !(m == 1 && text.starts_with(&mk.repeat(2)) && !text.starts_with(&mk.repeat(3)))
        };
        let around = |mk: &str| {
            r.start >= m
                && r.end + m <= len
                && rope.slice(r.start - m..r.start) == mk
                && rope.slice(r.end..r.end + m) == mk
                && (m == 2
                    || !(r.start >= 2
                        && rope.slice(r.start - 2..r.start) == mk.repeat(2)
                        && !(r.start >= 3 && rope.slice(r.start - 3..r.start) == mk.repeat(3))))
        };
        let inside = [marker, alt].into_iter().find(|mk| n > 0 && wrapped_in(mk));
        let outside = [marker, alt].into_iter().find(|mk| around(mk));
        if inside.is_some() {
            let inner: String = text.chars().skip(m).take(n - 2 * m).collect();
            let k = inner.chars().count();
            edits.push((r, inner));
            shapes.push((0, k, forward));
        } else if outside.is_some() {
            edits.push((r.start - m..r.end + m, text));
            shapes.push((0, n, forward));
        } else {
            edits.push((r, format!("{marker}{text}{marker}")));
            shapes.push((m, m + n, forward));
        }
    }
    apply(edits, shapes)
}

/// Turn each selection into a link `[text]()` with the caret in the
/// parentheses for the address; an empty selection gives `[]()` with the
/// caret in the brackets. No placeholder words go into the document.
pub fn link(rope: &Rope, sels: &Selections) -> (Transaction, Selections) {
    let mut edits = Vec::new();
    let mut shapes = Vec::new();
    for s in sels.iter() {
        let r = s.range();
        let text: String = rope.slice(r.clone()).into();
        let n = text.chars().count();
        edits.push((r, format!("[{text}]()")));
        if n == 0 {
            shapes.push((1, 1, true));
        } else {
            shapes.push((n + 3, n + 3, true));
        }
    }
    apply(edits, shapes)
}

/// Empty selections inside a word select that word, so Bold on a caret
/// formats the word under it.
fn word_selections(rope: &Rope, sels: &Selections) -> Selections {
    let len = rope.len_chars();
    let is_word = |i: usize| i < len && rope.char(i).is_alphanumeric();
    let next = sels
        .iter()
        .map(|s| {
            if !s.range().is_empty() || !(is_word(s.head) && s.head > 0 && is_word(s.head - 1)) {
                return *s;
            }
            let mut a = s.head;
            while a > 0 && is_word(a - 1) {
                a -= 1;
            }
            let mut b = s.head;
            while is_word(b) {
                b += 1;
            }
            Selection::new(a, b)
        })
        .collect();
    Selections::new(next, 0, usize::MAX)
}

fn apply(
    edits: Vec<(Range<usize>, String)>,
    shapes: Vec<(usize, usize, bool)>,
) -> (Transaction, Selections) {
    let mut tx = Transaction::new();
    for (r, t) in edits.iter().rev() {
        tx.push(Change::replace(r.clone(), t.clone()));
    }
    let mut delta: isize = 0;
    let mut next = Vec::with_capacity(edits.len());
    for ((r, t), (a, b, forward)) in edits.iter().zip(shapes) {
        let start = r.start.saturating_add_signed(delta);
        let (anchor, head) = if forward {
            (start + a, start + b)
        } else {
            (start + b, start + a)
        };
        next.push(Selection::new(anchor, head));
        delta += t.chars().count() as isize - (r.end - r.start) as isize;
    }
    (tx, Selections::new(next, 0, usize::MAX))
}

/// A Markdown line prefix.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineKind {
    Heading(u8),
    Bullet,
    Numbered,
    Task,
    Quote,
}

/// The prefix of `line` (after its indentation) belonging to `kind`, if
/// it has one: its length in chars.
fn prefix_len(line: &str, kind: LineKind) -> Option<usize> {
    let t = line.trim_start_matches([' ', '\t']);
    match kind {
        LineKind::Heading(_) => {
            let h = t.chars().take_while(|c| *c == '#').count();
            (1..=6).contains(&h).then_some(()).and_then(|()| {
                let rest = &t[h..];
                if rest.starts_with(' ') {
                    Some(h + 1)
                } else if rest.is_empty() {
                    Some(h)
                } else {
                    None
                }
            })
        }
        LineKind::Task => ["- [ ] ", "- [x] ", "- [X] "]
            .iter()
            .find(|p| t.starts_with(**p))
            .map(|p| p.len()),
        LineKind::Bullet => ["- ", "* ", "+ "]
            .iter()
            .find(|p| t.starts_with(**p))
            .filter(|_| prefix_len(line, LineKind::Task).is_none())
            .map(|p| p.len()),
        LineKind::Numbered => {
            let d = t.chars().take_while(char::is_ascii_digit).count();
            (d > 0 && t[d..].starts_with(". ")).then_some(d + 2)
        }
        LineKind::Quote => t
            .starts_with("> ")
            .then_some(2)
            .or(t.starts_with('>').then_some(1)),
    }
}

fn heading_level(line: &str) -> Option<u8> {
    prefix_len(line, LineKind::Heading(1)).map(|_| {
        line.trim_start_matches([' ', '\t'])
            .chars()
            .take_while(|c| *c == '#')
            .count() as u8
    })
}

/// Lines touched by the selections, each once, ascending.
fn touched(rope: &Rope, sels: &Selections) -> Vec<usize> {
    let mut lines: Vec<usize> = Vec::new();
    for s in sels.iter() {
        let r = s.range();
        let first = rope.char_to_line(r.start);
        let mut last = rope.char_to_line(r.end);
        if last > first && rope.line_to_char(last) == r.end {
            last -= 1;
        }
        lines.extend(first..=last);
    }
    lines.sort_unstable();
    lines.dedup();
    lines
}

/// The next heading level for the touched lines: none → 1 → 2 → 3 → none,
/// from the first non-blank line. `None` removes headings.
pub fn next_heading(rope: &Rope, sels: &Selections) -> Option<u8> {
    let line = touched(rope, sels).into_iter().find_map(|l| {
        let start = rope.line_to_char(l);
        let t = rope.slice(start..line_content_end(rope, l)).to_string();
        (!t.trim().is_empty()).then_some(t)
    })?;
    match heading_level(&line) {
        None => Some(1),
        Some(n) if n < 3 => Some(n + 1),
        Some(_) => None,
    }
}

/// Make every touched non-blank line a heading of `level`, or plain text
/// with `None`.
pub fn set_heading(rope: &Rope, sels: &Selections, level: Option<u8>) -> (Transaction, Selections) {
    match level {
        Some(n) => {
            // Setting replaces any other level; toggle_lines would remove a
            // heading already at `n`, which a cycle never asks for.
            let lines = touched(rope, sels);
            let mut edits = Vec::new();
            for l in lines {
                let start = rope.line_to_char(l);
                let t = rope.slice(start..line_content_end(rope, l)).to_string();
                if t.trim().is_empty() {
                    continue;
                }
                let indent = t.chars().take_while(|c| *c == ' ' || *c == '\t').count();
                let old = prefix_len(&t, LineKind::Heading(1)).unwrap_or(0);
                let at = start + indent;
                edits.push((
                    at..at + old,
                    format!("{} ", "#".repeat(n.clamp(1, 6) as usize)),
                ));
            }
            line_tx(sels, edits)
        }
        None => {
            let lines = touched(rope, sels);
            let mut edits = Vec::new();
            for l in lines {
                let start = rope.line_to_char(l);
                let t = rope.slice(start..line_content_end(rope, l)).to_string();
                if let Some(old) = prefix_len(&t, LineKind::Heading(1)) {
                    let at = start + t.chars().take_while(|c| *c == ' ' || *c == '\t').count();
                    edits.push((at..at + old, String::new()));
                }
            }
            line_tx(sels, edits)
        }
    }
}

fn line_tx(sels: &Selections, edits: Vec<(Range<usize>, String)>) -> (Transaction, Selections) {
    let mut tx = Transaction::new();
    for (r, t) in edits.iter().rev() {
        tx.push(Change::replace(r.clone(), t.clone()));
    }
    let next = sels
        .iter()
        .map(|s| Selection::new(tx.map_pos(s.anchor), tx.map_pos(s.head)))
        .collect();
    (tx, Selections::new(next, 0, usize::MAX))
}

/// Toggle `kind` on every touched non-blank line: if all of them have it
/// (a heading: of that level), remove it; otherwise set it, replacing a
/// different list marker or heading level. Numbers count 1, 2, 3.
pub fn toggle_lines(rope: &Rope, sels: &Selections, kind: LineKind) -> (Transaction, Selections) {
    let lines: Vec<(usize, String)> = touched(rope, sels)
        .into_iter()
        .map(|l| {
            let start = rope.line_to_char(l);
            (
                start,
                rope.slice(start..line_content_end(rope, l)).to_string(),
            )
        })
        .filter(|(_, t)| !t.trim().is_empty())
        .collect();
    let has = |t: &str| match kind {
        LineKind::Heading(n) => heading_level(t) == Some(n),
        k => prefix_len(t, k).is_some(),
    };
    let remove = !lines.is_empty() && lines.iter().all(|(_, t)| has(t));
    let others = [
        LineKind::Heading(1),
        LineKind::Task,
        LineKind::Bullet,
        LineKind::Numbered,
        LineKind::Quote,
    ];
    let mut edits: Vec<(Range<usize>, String)> = Vec::new();
    for (k, (start, t)) in lines.iter().enumerate() {
        let indent = t.chars().take_while(|c| *c == ' ' || *c == '\t').count();
        let at = start + indent;
        // The marker already there: this kind's, or another list/heading
        // marker it replaces (quotes stack with anything, so not replaced).
        let old = if kind == LineKind::Quote {
            prefix_len(t, LineKind::Quote)
                .filter(|_| remove)
                .unwrap_or(0)
        } else {
            others
                .iter()
                .filter(|o| **o != LineKind::Quote)
                .find_map(|o| prefix_len(t, *o))
                .unwrap_or(0)
        };
        let new = if remove {
            String::new()
        } else {
            match kind {
                LineKind::Heading(n) => format!("{} ", "#".repeat(n.clamp(1, 6) as usize)),
                LineKind::Bullet => "- ".into(),
                LineKind::Task => "- [ ] ".into(),
                LineKind::Numbered => format!("{}. ", k + 1),
                LineKind::Quote => "> ".into(),
            }
        };
        edits.push((at..at + old, new));
    }
    line_tx(sels, edits)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(
        text: &str,
        sel: (usize, usize),
        f: impl Fn(&Rope, &Selections) -> (Transaction, Selections),
    ) -> (String, (usize, usize)) {
        let mut rope = Rope::from_str(text);
        let sels = Selections::single(Selection::new(sel.0, sel.1));
        let (tx, next) = f(&rope, &sels);
        tx.apply(&mut rope).unwrap();
        let p = next.primary();
        (rope.to_string(), (p.anchor, p.head))
    }

    #[test]
    fn bold_wraps_and_unwraps() {
        let b = |r: &Rope, s: &Selections| toggle_wrap(r, s, "**");
        assert_eq!(run("a word b", (2, 6), b), ("a **word** b".into(), (4, 8)));
        // Again on the same text: markers just outside are removed.
        assert_eq!(run("a **word** b", (4, 8), b), ("a word b".into(), (2, 6)));
        // Markers inside the selection are removed too.
        assert_eq!(run("a **word** b", (2, 10), b), ("a word b".into(), (2, 6)));
        // A caret in a word formats the word.
        assert_eq!(run("a word b", (4, 4), b), ("a **word** b".into(), (4, 8)));
        // Elsewhere: a pair with the caret inside, and back.
        assert_eq!(run("a ", (2, 2), b), ("a ****".into(), (4, 4)));
        assert_eq!(run("a ****", (4, 4), b), ("a ".into(), (2, 2)));
        // __ counts as bold when removing.
        assert_eq!(run("__w__", (2, 3), b), ("w".into(), (0, 1)));
        // Italic inside bold.
        let i = |r: &Rope, s: &Selections| toggle_wrap(r, s, "*");
        assert_eq!(run("***w***", (3, 4), i), ("**w**".into(), (2, 3)));
        assert_eq!(run("**w**", (2, 3), i), ("***w***".into(), (3, 4)));
    }

    #[test]
    fn link_selects_the_url() {
        assert_eq!(
            run("see docs", (4, 8), link),
            ("see [docs]()".into(), (11, 11))
        );
        assert_eq!(run("x", (1, 1), link), ("x[]()".into(), (2, 2)));
    }

    #[test]
    fn line_prefixes_toggle_and_replace() {
        let t = "one\n\ntwo\n";
        let all = (0, 8);
        let bullet = |r: &Rope, s: &Selections| toggle_lines(r, s, LineKind::Bullet);
        let num = |r: &Rope, s: &Selections| toggle_lines(r, s, LineKind::Numbered);
        assert_eq!(
            run(t, all, bullet).0,
            "- one\n\n- two\n",
            "blank line untouched"
        );
        assert_eq!(run("- one\n\n- two\n", (0, 12), bullet).0, t);
        assert_eq!(
            run("- one\n- two\n", (0, 11), num).0,
            "1. one\n2. two\n",
            "replaces bullets"
        );
        let cycle = |r: &Rope, s: &Selections| set_heading(r, s, next_heading(r, s));
        assert_eq!(run("Title", (0, 0), cycle).0, "# Title");
        assert_eq!(run("# Title", (2, 2), cycle).0, "## Title");
        assert_eq!(run("### Title", (4, 4), cycle).0, "Title");
        let quote = |r: &Rope, s: &Selections| toggle_lines(r, s, LineKind::Quote);
        assert_eq!(
            run("- a", (0, 0), quote).0,
            "> - a",
            "quotes stack on lists"
        );
        let task = |r: &Rope, s: &Selections| toggle_lines(r, s, LineKind::Task);
        assert_eq!(
            run("  - a", (3, 3), task).0,
            "  - [ ] a",
            "keeps indentation"
        );
    }
}
