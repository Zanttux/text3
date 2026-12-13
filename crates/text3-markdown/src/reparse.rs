//! Parsing again only the blocks an edit touched (#765). Parsing a whole
//! 2 MiB document takes some 35 ms, so the preview followed each
//! keystroke that much later.
//!
//! The lines before the edit are the same in both texts, and so are the
//! top-level blocks that start there, but for the last one or two: the
//! edit may continue the block it follows (a list item, a paragraph that
//! becomes a heading or table). The text is parsed again from the start
//! of the block before the one the edit is in (not from a table: its
//! first line may have been parsed as a paragraph's last), up to a
//! little past the edit, until a top-level block starts in the unchanged lines after the
//! edit, at the line an old block started, equal to that block, and the
//! next old block starts too. From such a block on the parser goes the
//! same way through the same lines, so the old blocks stand, moved by
//! the lines the edit added or removed. When no block matches (an opened
//! code fence runs to the end), the part grows until it reaches the end.
//!
//! The whole document is parsed again when the parser looks beyond a
//! block's lines: with a link reference definition (`[label]: url`, it
//! changes links anywhere) in either text; when the edit may make or
//! end front matter (its closing line can be anywhere); and with tables
//! of many cells (the parser stops filling in missing cells after half
//! a million in the whole document).

use std::ops::Range;
use std::sync::Arc;

use crate::{Block, BlockKind, parse_part};

/// The parser fills in at most this many table cells in a document
/// (comrak's `MAX_AUTOCOMPLETED_CELLS`, raised to the document's size).
const FILLED_CELLS: usize = 500_000;

/// How an edit changed a document's top-level blocks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Splice {
    /// The old blocks that are replaced.
    pub range: Range<usize>,
    /// The blocks in their place.
    pub blocks: Vec<Block>,
    /// How many lines down the blocks after `range` moved (up when
    /// negative).
    pub lines: isize,
}

impl Splice {
    /// The new document's blocks: `old` with this change. Copies no
    /// text: the blocks share their kinds with `old` and `self`.
    pub fn apply(&self, old: &[Block]) -> Vec<Block> {
        let mut out = Vec::with_capacity(old.len() - self.range.len() + self.blocks.len());
        out.extend_from_slice(&old[..self.range.start]);
        out.extend_from_slice(&self.blocks);
        out.extend(old[self.range.end..].iter().map(|b| Block {
            kind: Arc::clone(&b.kind),
            line: b.line.wrapping_add_signed(self.lines),
        }));
        out
    }
}

/// How the blocks of `new` differ from `blocks`, the blocks of `old`,
/// found by parsing only the part of `new` around the edit; equal to
/// [`crate::parse`]`(new)` once applied. `None` when only parsing the
/// whole of `new` is right (a link reference definition).
pub fn reparse(old: &str, blocks: &[Block], new: &str) -> Option<Splice> {
    let (o, n) = (old.as_bytes(), new.as_bytes());
    let same = prefix(o, n);
    if same == o.len() && same == n.len() {
        return Some(Splice {
            range: 0..0,
            blocks: Vec::new(),
            lines: 0,
        });
    }
    let same_end = suffix(o, n, o.len().min(n.len()) - same);
    // The edit as whole lines: after a line feed a line starts in both
    // texts (a carriage return may yet be followed by one).
    let p = o[..same]
        .iter()
        .rposition(|&b| b == b'\n')
        .map_or(0, |i| i + 1);
    let (qo, qn) = match o[o.len() - same_end..].iter().position(|&b| b == b'\n') {
        Some(i) => (o.len() - same_end + i + 1, n.len() - same_end + i + 1),
        None => (o.len(), n.len()),
    };
    // No "]:" spans the bounds: each follows a line feed.
    if [&old[..p], &old[p..qo], &new[p..qn], &old[qo..]]
        .iter()
        .any(|t| t.contains("]:"))
    {
        return None;
    }
    let first = 1 + breaks(&o[..p]);
    // Front matter whose closing line the edit may move; or text that
    // may become front matter.
    let front = |t: &str| t.trim_start_matches('\u{feff}').starts_with("---");
    if (front(old) || front(new))
        && !(matches!(
            blocks.first().map(|b| &*b.kind),
            Some(BlockKind::FrontMatter(_))
        ) && blocks.get(1).is_some_and(|b| b.line <= first))
    {
        return None;
    }
    let old_cells = cells(blocks);
    if old_cells > FILLED_CELLS {
        return None;
    }
    let old_lines = breaks(&o[p..qo]);
    let lines = breaks(&n[p..qn]) as isize - old_lines as isize;
    // The old line where the unchanged lines after the edit start.
    let after = first + old_lines;

    // From the block before the one the edit starts in.
    let mut from = blocks
        .partition_point(|b| b.line <= first)
        .saturating_sub(2);
    // A table's first line may have gone on a paragraph when parsed: a
    // table starts from that paragraph's last line once the next line
    // turns out to be the table's delimiter row.
    while from > 0
        && (blocks[from].line >= first || matches!(&*blocks[from].kind, BlockKind::Table { .. }))
    {
        from -= 1;
    }
    let (start_line, start) = if from == 0 {
        (1, 0)
    } else {
        let l = blocks[from].line;
        (l, back(n, p, first - l))
    };
    // The parser drops a byte order mark that starts its text: a part
    // starting at one inside the document would lose it.
    if start > 0 && new[start..].starts_with('\u{feff}') {
        return None;
    }
    // The old blocks wholly in the unchanged lines after the edit.
    let tail = if qo == o.len() {
        blocks.len()
    } else {
        blocks.partition_point(|b| b.line < after)
    };

    let mut ahead = 2usize;
    loop {
        let end_block = tail.saturating_add(ahead).min(blocks.len());
        let end = if end_block == blocks.len() {
            n.len()
        } else {
            forward(n, qn, blocks[end_block].line - after)
        };
        let mut part = parse_part(&new[start..end], start == 0);
        for b in &mut part {
            b.line += start_line - 1;
        }
        if end_block == blocks.len() {
            return within_cells(
                old_cells,
                blocks,
                Splice {
                    range: from..blocks.len(),
                    blocks: part,
                    lines,
                },
            );
        }
        for k in tail..end_block.saturating_sub(1) {
            let at = |b: &Block| b.line.wrapping_add_signed(lines);
            let Ok(i) = part.binary_search_by_key(&at(&blocks[k]), |b| b.line) else {
                continue;
            };
            if part.get(i + 1).map(|b| b.line) == Some(at(&blocks[k + 1]))
                && part[i].kind == blocks[k].kind
            {
                part.truncate(i);
                return within_cells(
                    old_cells,
                    blocks,
                    Splice {
                        range: from..k,
                        blocks: part,
                        lines,
                    },
                );
            }
        }
        ahead = ahead.saturating_mul(8);
    }
}

/// `splice` unless the new document has so many table cells that the
/// parser may have stopped filling them in.
fn within_cells(old_cells: usize, old: &[Block], splice: Splice) -> Option<Splice> {
    let new_cells = old_cells - cells(&old[splice.range.clone()]) + cells(&splice.blocks);
    (new_cells <= FILLED_CELLS).then_some(splice)
}

/// How many table cells `blocks` have, those in quotes and lists too.
fn cells(blocks: &[Block]) -> usize {
    blocks
        .iter()
        .map(|b| match &*b.kind {
            BlockKind::Table { header, rows, .. } => {
                header.len() + rows.iter().map(Vec::len).sum::<usize>()
            }
            BlockKind::Quote(q) => cells(q),
            BlockKind::List { items, .. } => items.iter().map(|i| cells(&i.blocks)).sum(),
            _ => 0,
        })
        .sum()
}

/// How many leading bytes `a` and `b` share.
fn prefix(a: &[u8], b: &[u8]) -> usize {
    const RUN: usize = 256;
    let n = a.len().min(b.len());
    let mut i = 0;
    while i + RUN <= n && a[i..i + RUN] == b[i..i + RUN] {
        i += RUN;
    }
    while i < n && a[i] == b[i] {
        i += 1;
    }
    i
}

/// How many trailing bytes `a` and `b` share, at most `max`.
fn suffix(a: &[u8], b: &[u8], max: usize) -> usize {
    const RUN: usize = 256;
    let (la, lb) = (a.len(), b.len());
    let mut i = 0;
    while i + RUN <= max && a[la - i - RUN..la - i] == b[lb - i - RUN..lb - i] {
        i += RUN;
    }
    while i < max && a[la - i - 1] == b[lb - i - 1] {
        i += 1;
    }
    i
}

/// How many line breaks `t` has: line feeds, carriage returns and pairs
/// of them, as the parser counts lines. `t` does not split a pair.
fn breaks(t: &[u8]) -> usize {
    let feeds = t.iter().filter(|&&b| b == b'\n').count();
    if !t.contains(&b'\r') {
        return feeds;
    }
    let lone = t
        .iter()
        .enumerate()
        .filter(|&(i, &b)| b == b'\r' && t.get(i + 1) != Some(&b'\n'))
        .count();
    feeds + lone
}

/// The start of the line `lines` lines above the line starting at `at`.
fn back(t: &[u8], mut at: usize, lines: usize) -> usize {
    for _ in 0..lines {
        if at == 0 {
            break;
        }
        let mut i = at - 1;
        if t[i] == b'\n' && i > 0 && t[i - 1] == b'\r' {
            i -= 1;
        }
        while i > 0 && !matches!(t[i - 1], b'\n' | b'\r') {
            i -= 1;
        }
        at = i;
    }
    at
}

/// The start of the line `lines` lines below the line starting at `at`
/// (the end of `t` when there are fewer).
fn forward(t: &[u8], mut at: usize, lines: usize) -> usize {
    for _ in 0..lines {
        let Some(i) = t[at..].iter().position(|&b| matches!(b, b'\n' | b'\r')) else {
            return t.len();
        };
        at += i + 1;
        if t[at - 1] == b'\r' && t.get(at) == Some(&b'\n') {
            at += 1;
        }
    }
    at
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse;

    /// `new` parsed by reparsing equals its whole parse.
    #[track_caller]
    fn check(old: &str, new: &str) -> Option<Splice> {
        let blocks = parse(old);
        let splice = reparse(old, &blocks, new)?;
        assert_eq!(
            splice.apply(&blocks),
            parse(new),
            "\nold: {old:?}\nnew: {new:?}\nsplice: {:?}",
            splice.range
        );
        Some(splice)
    }

    fn doc(sections: usize) -> String {
        (0..sections)
            .map(|i| format!("## Part {i}\n\nText of part {i}, *some* of it.\n\n- a\n- b\n\n"))
            .collect()
    }

    #[test]
    fn typing_parses_a_few_blocks_again() {
        let old = doc(100);
        let at = old.find("Text of part 50").unwrap();
        let new = format!("{}x{}", &old[..at], &old[at..]);
        let s = check(&old, &new).unwrap();
        assert!(s.range.len() <= 4, "{:?}", s.range);
        assert!(s.blocks.len() <= 4);
        assert_eq!(s.lines, 0);
    }

    #[test]
    fn a_new_line_moves_the_blocks_below() {
        let old = doc(100);
        let at = old.find("Text of part 50").unwrap();
        let new = format!("{}\n\n{}", &old[..at], &old[at..]);
        let s = check(&old, &new).unwrap();
        assert_eq!(s.lines, 2);
        assert!(s.range.len() <= 4, "{:?}", s.range);
    }

    #[test]
    fn an_opened_fence_runs_to_the_end() {
        let old = doc(30);
        let at = old.find("## Part 10").unwrap();
        let new = format!("{}```\n{}", &old[..at], &old[at..]);
        let s = check(&old, &new).unwrap();
        assert_eq!(s.range.end, parse(&old).len());
        // And closing it again ends the code there.
        check(&new, &old).unwrap();
    }

    #[test]
    fn edits_that_change_the_block_above() {
        let cases = [
            // A paragraph becomes a heading.
            ("a\n\nb\n\nc\nd\n\ne\n\nf\n", "c\nd\n", "c\nd\n===\n"),
            // A paragraph becomes a table.
            ("a\n\nb\n\n| x | y |\nz\n", "z\n", "|---|---|\n"),
            // A list item goes on after a blank line.
            ("a\n\n- b\n\n- c\n\nd\n\ne\n", "d\n", "  d\n"),
            // A quote goes on lazily.
            ("a\n\n> b\nc\n\nd\n", "\nd\n", "d\n"),
            // A block's first line no longer starts one.
            ("a\n\nb\n# c\n\nd\n", "# c", "c"),
            // An HTML comment opened and running on.
            ("a\n\nb\n\nc\n\nd\n", "\nc\n", "\n<!--\nc\n"),
            ("x\n\n<!--\na\n\nb\n-->\n\nc\n", "-->", "->"),
        ];
        for (old, from, to) in cases {
            let new = old.replacen(from, to, 1);
            assert_ne!(new, old);
            check(old, &new);
            check(&new, old);
        }
    }

    #[test]
    fn front_matter_is_only_at_the_start() {
        let old = "---\na: 1\n---\n# T\n\n---\nb: 2\n---\n\ntext\n";
        assert!(check(old, &old.replace("text", "texts")).is_some());
        // Edits in front matter, and of what may become front matter.
        assert_eq!(
            reparse(old, &parse(old), &old.replace("a: 1", "a: 12")),
            None
        );
        let open = "---\na\n\nb\n\nc\n";
        assert_eq!(
            reparse(open, &parse(open), &open.replace("c\n", "---\n")),
            None
        );
        let no = "x\n\nb\n\nc\n";
        assert_eq!(reparse(no, &parse(no), &no.replace("x\n", "---\n")), None);
    }

    #[test]
    fn many_table_cells_ask_for_a_whole_parse() {
        let wide = format!("|{}\n|{}\n", "a|".repeat(1000), "-|".repeat(1000));
        let old = format!("{wide}{}\nx\n", "b\n".repeat(600));
        let new = old.replace("\nx\n", "\ny\n");
        assert_eq!(reparse(&old, &parse(&old), &new), None);
        let few = format!("{}\nx\n", "b\n".repeat(100));
        let old = format!("{wide}{few}");
        assert!(check(&old, &old.replace("\nx\n", "\ny\n")).is_some());
    }

    #[test]
    fn line_endings_of_every_kind() {
        for eol in ["\r\n", "\r"] {
            let old = doc(20).replace('\n', eol);
            let at = old.find("Text of part 10").unwrap();
            check(&old, &format!("{}x{eol}{eol}{}", &old[..at], &old[at..]));
            check(&old, &format!("{}x{}", &old[..at], &old[at + 1..]));
        }
        // A carriage return made a pair, and parted again.
        let old = "a\r\rb\r\rc\r\rd\r";
        check(old, "a\r\rb\r\n\rc\r\rd\r");
        check("a\r\rb\r\n\rc\r\rd\r", old);
    }

    #[test]
    fn a_byte_order_mark_inside_the_text_is_kept() {
        let old = "a\n\n\u{feff}b\n\nc\n";
        check(old, "a\n\n\u{feff}b\n\nc!\n");
        check(old, "a!\n\n\u{feff}b\n\nc\n");
        check(old, "a\n\n\u{feff}b!\n\nc\n");
    }

    #[test]
    fn link_definitions_ask_for_a_whole_parse() {
        let old = "[a]: /x\n\n[a]\n";
        assert_eq!(reparse(old, &parse(old), "[a]: /y\n\n[a]\n"), None);
        assert_eq!(reparse("x\n\n[a]\n", &parse("x\n\n[a]\n"), old), None);
        // Nothing changed.
        let s = check(old, old).unwrap();
        assert_eq!(s.range, 0..0);
    }

    #[test]
    fn nested_blocks_count_lines_from_their_container() {
        let b = parse("x\n\n> a\n>\n> b\n\n- c\n\n  d\n");
        let crate::BlockKind::Quote(q) = &*b[1].kind else {
            unreachable!()
        };
        assert_eq!((b[1].line, q[0].line, q[1].line), (3, 0, 2));
        let crate::BlockKind::List { items, .. } = &*b[2].kind else {
            unreachable!()
        };
        assert_eq!((b[2].line, items[0].blocks[1].line), (7, 2));
    }

    /// Random edits of random documents built from the constructs whose
    /// ends depend on later lines: every reparse equals the whole parse.
    /// `TEXT3_FUZZ_SEED` and `TEXT3_FUZZ_ROUNDS` pick other runs.
    #[test]
    fn edit_fuzz() {
        let pieces = [
            "# Heading\n",
            "Heading\n===\n",
            "text\n",
            "more text\n",
            "\n",
            "\n\n",
            "---\n",
            "***\n",
            "- item\n",
            "  - nested\n",
            "1. one\n",
            "2. two\n",
            "    indented code\n",
            "> quote\n",
            "> > deeper\n",
            "```\n",
            "```rust\n",
            "~~~\n",
            "<div>\n",
            "</div>\n",
            "<!--\n",
            "-->\n",
            "| a | b |\n",
            "|---|:-:|\n",
            "| 1 | 2 |\n",
            "[x]\n",
            "* [ ] task\n",
            "\t- tab\n",
            "ä🙂 *em* **strong** `c`\n",
            "\r\n",
            "\r",
            "===\n",
            "  ",
            "a]",
            ":",
            // Containers inside containers, and fences inside them.
            "- > quote in an item\n",
            "> - item in a quote\n",
            "  ```\n",
            "> ```\n",
            "   - deep\n",
            "1) paren\n",
            "+ plus\n",
            "<pre>\n",
            "</pre>\n",
            "    \n",
            // HTML blocks of types 1, 3, 4, 5 and 7.
            "<script>\n",
            "</script>\n",
            "<?php\n",
            "?>\n",
            "<!DOCTYPE html>\n",
            "<![CDATA[\n",
            "]]>\n",
            "<custom-tag attr>\n",
            // Tables whose rows have other column counts than the head.
            "| a | b | c |\n",
            "|---|---|---|\n",
            "| only |\n",
            "|---|\n",
            "| 1 | 2 | 3 | 4 |\n",
            "a | b\n",
            "--|--\n",
        ];
        // Edits that make or unmake a link definition (or front matter)
        // ask for a whole parse: rare, so most edits are still reparsed.
        let rare = [
            "[x]: /url\n",
            "[ref]: <http://a.org> \"t\"\n",
            "]: /url\n",
            "[x]",
            "---\ntitle: x\n---\n",
            "---\r\ntitle: x\r\n---\r\n",
        ];
        // Documents may start with a byte order mark or front matter.
        let starts = [
            "",
            "\u{feff}",
            "---\ntitle: x\n---\n",
            "\u{feff}---\r\nt: 1\r\n---\r\n",
        ];
        let seed = std::env::var("TEXT3_FUZZ_SEED")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(0x765u64);
        let rounds: usize = std::env::var("TEXT3_FUZZ_ROUNDS")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(3000);
        let mut r = seed | 1;
        let mut next = move |n: usize| {
            r ^= r << 13;
            r ^= r >> 7;
            r ^= r << 17;
            (r % n.max(1) as u64) as usize
        };
        let mut text = String::new();
        let mut reparsed = 0;
        let mut fallbacks = 0;
        for round in 0..rounds {
            if round % 200 == 0 {
                let size = if round % 1000 == 0 { 600 } else { 60 };
                text = starts[next(starts.len())].to_string();
                text.extend((0..size).map(|_| pieces[next(pieces.len())]));
            }
            let old = text.clone();
            let mut at = next(text.len() + 1);
            while !text.is_char_boundary(at) {
                at -= 1;
            }
            if next(25) == 0 {
                let at = if next(2) == 0 { 0 } else { at };
                text.insert_str(at, rare[next(rare.len())]);
                // Made and unmade, then the document goes on without it.
                let _ = check(&old, &text);
                let _ = check(&text, &old);
                text = old;
                fallbacks += 1;
                continue;
            }
            match next(6) {
                0 => text.insert_str(at, pieces[next(pieces.len())]),
                // A multi-line paste.
                5 => {
                    let paste: String = (0..2 + next(5))
                        .map(|_| pieces[next(pieces.len())])
                        .collect();
                    text.insert_str(at, &paste);
                }
                // Split a block, or join two: a line break made or taken.
                3 => text.insert(at, '\n'),
                4 => {
                    if let Some(i) = text[at..].find('\n') {
                        text.remove(at + i);
                    }
                }
                1 => {
                    let mut end = (at + next(12)).min(text.len());
                    while !text.is_char_boundary(end) {
                        end += 1;
                    }
                    text.replace_range(at..end, "");
                }
                _ => {
                    let mut end = (at + next(6)).min(text.len());
                    while !text.is_char_boundary(end) {
                        end += 1;
                    }
                    text.replace_range(at..end, pieces[next(pieces.len())]);
                }
            }
            if check(&old, &text).is_some() {
                reparsed += 1;
            }
        }
        // Most edits are reparsed, not left to a whole parse.
        assert!(fallbacks > rounds / 50, "{fallbacks}");
        assert!(reparsed * 2 > rounds, "{reparsed} of {rounds}");
    }
}
