//! Character, word and line counts (the status bar's count item).
//!
//! The rules, chosen to match what the editor shows and moves by:
//!
//! - **Characters** are extended grapheme clusters (UAX #29), the unit the
//!   caret moves by: `e` + combining accent is one, a ZWJ emoji family is
//!   one, a CJK ideograph is one. Line breaks are not characters; a CRLF
//!   pair, LF, CR, VT, FF, NEL, LS and PS each end a line (the same breaks
//!   the editor numbers lines by).
//! - **Characters without spaces** leave out every cluster that starts
//!   with a whitespace character (spaces, tabs, no-break and ideographic
//!   spaces).
//! - **Words** are UAX #29 word segments that contain a letter or digit,
//!   so punctuation and spaces are not words and `don't` or `3.14` is one.
//!   Text written without spaces follows the same rules: each CJK
//!   ideograph and each hiragana character is a word of its own (as word
//!   processors count East Asian text), a katakana run is one word, Korean
//!   is split at spaces, and Thai, Lao, Khmer and Burmese runs without
//!   spaces count as one word each (no dictionary segmentation).
//! - **Lines**: a document has one line more than it has line breaks, as
//!   numbered in the gutter. A selection counts the lines it touches: a
//!   selection that ends right after a line break does not count the empty
//!   line after it.
//!
//! Counting walks the text line by line and checks `cancel` between lines,
//! so a caller on another thread can stop it early.

use std::borrow::Cow;
use std::ops::Range;

use ropey::{Rope, RopeSlice};
use unicode_segmentation::UnicodeSegmentation;

/// Counts of a document or of the selected text.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Counts {
    /// Grapheme clusters, line breaks excluded.
    pub chars: u64,
    /// Grapheme clusters that do not start with whitespace.
    pub non_space: u64,
    pub words: u64,
    pub lines: u64,
}

/// What one pass over a piece of text found.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Pass {
    chars: u64,
    non_space: u64,
    words: u64,
    breaks: u64,
    ends_with_break: bool,
}

/// Whether a grapheme cluster is a line break (ropey's set, CRLF as one).
fn is_break(g: &str) -> bool {
    matches!(
        g,
        "\r\n" | "\n" | "\r" | "\u{000B}" | "\u{000C}" | "\u{0085}" | "\u{2028}" | "\u{2029}"
    )
}

fn pass(slice: RopeSlice<'_>, cancel: &dyn Fn() -> bool) -> Option<Pass> {
    let mut p = Pass::default();
    for line in slice.lines() {
        if cancel() {
            return None;
        }
        if line.len_bytes() == 0 {
            continue;
        }
        let text: Cow<'_, str> = match line.as_str() {
            Some(s) => Cow::Borrowed(s),
            None => Cow::Owned(line.to_string()),
        };
        let mut last_break = false;
        for g in text.graphemes(true) {
            last_break = is_break(g);
            if last_break {
                p.breaks += 1;
                continue;
            }
            p.chars += 1;
            if !g.chars().next().is_some_and(char::is_whitespace) {
                p.non_space += 1;
            }
        }
        p.ends_with_break = last_break;
        p.words += text.unicode_words().count() as u64;
    }
    Some(p)
}

/// Counts for a whole document. `None` when `cancel` returned true.
pub fn document(rope: &Rope, cancel: &dyn Fn() -> bool) -> Option<Counts> {
    let p = pass(rope.slice(..), cancel)?;
    Some(Counts {
        chars: p.chars,
        non_space: p.non_space,
        words: p.words,
        lines: p.breaks + 1,
    })
}

/// Counts for selected char ranges, summed (multiple selections).
/// Empty ranges count nothing. `None` when `cancel` returned true.
pub fn ranges(rope: &Rope, ranges: &[Range<usize>], cancel: &dyn Fn() -> bool) -> Option<Counts> {
    let len = rope.len_chars();
    let mut out = Counts::default();
    for r in ranges {
        let (start, end) = (r.start.min(len), r.end.min(len));
        if start >= end {
            continue;
        }
        let p = pass(rope.slice(start..end), cancel)?;
        out.chars += p.chars;
        out.non_space += p.non_space;
        out.words += p.words;
        out.lines += p.breaks + u64::from(!p.ends_with_break);
    }
    Some(out)
}

/// The lines an edit changed, as line ranges of the text before and after
/// it (#749). Counting is line by line, so a document's counts after an
/// edit are its counts before, less those of `old` in the text before,
/// plus those of `new` in the text after ([`update`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Changed {
    pub old: Range<usize>,
    pub new: Range<usize>,
}

/// The char range of the text after `edits` that holds everything they
/// changed: each edit is the char range it replaced (in the text as it was
/// then) and how many chars it put there, in order, as
/// `Document::edits_since` gives them. `None` for no edits.
pub(crate) fn edited_hull(edits: &[(Range<usize>, usize)]) -> Option<Range<usize>> {
    let mut hull: Option<Range<usize>> = None;
    for (range, inserted) in edits {
        let put = range.start..range.start + inserted;
        // Where a position of the text before this edit is after it.
        let map = |p: usize| {
            if p <= range.start {
                p
            } else if p >= range.end {
                p - range.len() + inserted
            } else {
                put.end
            }
        };
        hull = Some(match hull {
            None => put,
            Some(h) => map(h.start).min(put.start)..map(h.end).max(put.end),
        });
    }
    hull
}

/// The lines that `edits` (as for [`edited_hull`]) changed in turning
/// `before` into `after`: from the line holding the first edited char to
/// the line holding the last, taking whichever of the two texts starts
/// that line earlier and ends it later, so a CR that an edit joins to an
/// LF (or splits from it) is in them. `None` when more than `max_bytes`
/// of either text would be counted again (the limit holds for each text,
/// so up to twice `max_bytes` are read in all). The text before the
/// first and after the last edited char is the same in both, which is all
/// this relies on.
pub fn changed_lines(
    before: &Rope,
    after: &Rope,
    edits: &[(Range<usize>, usize)],
    max_bytes: usize,
) -> Option<Changed> {
    let hull = edited_hull(edits).unwrap_or(0..0);
    let (old_len, new_len) = (before.len_chars(), after.len_chars());
    if hull.end > new_len || new_len - hull.end > old_len || hull.start > old_len {
        return None;
    }
    // The same text before `hull.start` and after the hull's end in both;
    // a CR at either edge may end a line in one and join an LF in the
    // other: the wider line span of the two.
    let old_end = old_len - (new_len - hull.end);
    let start = before
        .char_to_line(hull.start)
        .min(after.char_to_line(hull.start));
    let tail = |r: &Rope, at: usize| r.len_lines().saturating_sub(r.char_to_line(at) + 1);
    let tail = tail(before, old_end).min(tail(after, hull.end));
    let (old, new) = (
        start..before.len_lines() - tail,
        start..after.len_lines() - tail,
    );
    let bytes = |r: &Rope, l: &Range<usize>| r.line_to_byte(l.end) - r.line_to_byte(l.start);
    (bytes(before, &old) <= max_bytes && bytes(after, &new) <= max_bytes)
        .then_some(Changed { old, new })
}

/// The whole lines `lines` of `rope`.
pub fn lines_slice(rope: &Rope, lines: Range<usize>) -> RopeSlice<'_> {
    rope.slice(rope.line_to_char(lines.start)..rope.line_to_char(lines.end))
}

/// `counts` of the document `before`, updated for `after` by counting
/// only the lines in `changed` again (#749): the same result as
/// [`document`] of `after`.
pub fn update(counts: Counts, before: &Rope, after: &Rope, changed: &Changed) -> Counts {
    let never = || false;
    let pass_of =
        |r: &Rope, l: &Range<usize>| pass(lines_slice(r, l.clone()), &never).unwrap_or_default();
    let (old, new) = (pass_of(before, &changed.old), pass_of(after, &changed.new));
    debug_assert!(
        counts.chars >= old.chars
            && counts.non_space >= old.non_space
            && counts.words >= old.words
            && counts.lines > old.breaks,
        "counts {counts:?} are not of `before`"
    );
    let apply = |total: u64, minus: u64, plus: u64| total.saturating_sub(minus) + plus;
    Counts {
        chars: apply(counts.chars, old.chars, new.chars),
        non_space: apply(counts.non_space, old.non_space, new.non_space),
        words: apply(counts.words, old.words, new.words),
        lines: apply(counts.lines, old.breaks, new.breaks),
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::single_range_in_vec_init)]
mod tests {
    use super::*;

    fn never() -> bool {
        false
    }

    fn doc(text: &str) -> Counts {
        document(&Rope::from_str(text), &never).unwrap()
    }

    fn c(chars: u64, non_space: u64, words: u64, lines: u64) -> Counts {
        Counts {
            chars,
            non_space,
            words,
            lines,
        }
    }

    #[test]
    fn ascii() {
        assert_eq!(doc(""), c(0, 0, 0, 1));
        assert_eq!(doc("Hello, world!"), c(13, 12, 2, 1));
        assert_eq!(doc("one two\tthree\n"), c(13, 11, 3, 2));
        // Apostrophes and decimals stay inside words; punctuation alone is
        // not a word.
        assert_eq!(doc("don't stop 3.14 -- ok").words, 4);
    }

    #[test]
    fn combining_marks_and_emoji_are_one_character() {
        // e + COMBINING ACUTE ACCENT.
        assert_eq!(doc("cafe\u{301}"), c(4, 4, 1, 1));
        // Family: man ZWJ woman ZWJ girl; a flag; a skin-tone modifier.
        let family = "\u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467}";
        assert_eq!(doc(family).chars, 1);
        assert_eq!(doc("\u{1F1EB}\u{1F1EE}").chars, 1);
        assert_eq!(doc("\u{1F44D}\u{1F3FD}").chars, 1);
        // Emoji are not words.
        assert_eq!(doc(&format!("hi {family}")).words, 1);
    }

    #[test]
    fn cjk_counts_each_ideograph_as_a_word() {
        // 4 ideographs, an ideographic full stop (not a word).
        assert_eq!(doc("我爱北京。"), c(5, 5, 4, 1));
        // Hiragana one by one, katakana runs as one word.
        assert_eq!(doc("これはテストです").words, 6);
        // Korean words are separated by spaces; the ideographic space is
        // whitespace.
        assert_eq!(doc("안녕 하세요"), c(6, 5, 2, 1));
        assert_eq!(doc("日本\u{3000}語"), c(4, 3, 3, 1));
    }

    #[test]
    fn crlf_is_one_line_break() {
        assert_eq!(doc("a\r\nb\r\n"), c(2, 2, 2, 3));
        assert_eq!(doc("a\nb"), doc("a\r\nb"));
        assert_eq!(doc("a\rb").lines, 2);
        assert_eq!(doc("\r\n\r\n").chars, 0);
        // A CRLF that straddles rope chunks is still one break.
        let mut rope = Rope::from_str(&"x".repeat(5000));
        rope.insert(2500, "\r\n");
        let n = document(&rope, &never).unwrap();
        assert_eq!((n.chars, n.lines), (5000, 2));
    }

    #[test]
    fn selections_are_summed() {
        let rope = Rope::from_str("one two\nthree four\nfive\n");
        // "two" and "three four\n" (ends after a break: one line).
        let got = ranges(&rope, &[4..7, 8..19], &never).unwrap();
        assert_eq!(got, c(13, 12, 3, 2));
        // Empty ranges (carets) count nothing; out-of-range ends clamp.
        assert_eq!(ranges(&rope, &[3..3], &never).unwrap(), Counts::default());
        assert_eq!(ranges(&rope, &[19..999], &never).unwrap(), c(4, 4, 1, 1));
        // A selection across two lines without the final break: 2 lines.
        assert_eq!(ranges(&rope, &[0..12], &never).unwrap().lines, 2);
        // A word cut by the selection edge counts as a word.
        assert_eq!(ranges(&rope, &[1..2], &never).unwrap().words, 1);
    }

    #[test]
    fn cancel_stops_counting() {
        let rope = Rope::from_str("a\nb\n");
        assert_eq!(document(&rope, &|| true), None);
        assert_eq!(ranges(&rope, &[0..2], &|| true), None);
        assert_eq!(ranges(&rope, &[], &|| true), Some(Counts::default()));
    }

    /// #749: counting only the changed lines gives the full count, for
    /// edits anywhere in a text of many chunks, including ones that join
    /// or split a CRLF and ones that add or remove line breaks.
    #[test]
    fn counting_changed_lines_matches_a_full_count() {
        let mut text = String::new();
        for i in 0..3000 {
            text.push_str(match i % 5 {
                0 => "plain words here\n",
                1 => "e\u{301}t\u{e9} \u{65e5}\u{672c}\u{8a9e} don't 3.14\r\n",
                2 => "\n",
                3 => "tabs\tand  spaces \u{2028}",
                _ => "\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467} family\r",
            });
        }
        let base = Rope::from_str(&text);
        assert!(base.chunks().count() > 50, "many chunks");
        let edits: Vec<(usize, usize, &str)> = vec![
            (0, 0, "m"),
            (0, 1, ""),
            (5, 0, "\n"),
            (17, 0, "x"),
            (17, 1, ""),
            (40_000, 0, "\r"),
            (40_000, 3, "\n\nnew lines\n"),
            (base.len_chars() / 2, 0, "\u{301}"),
            (base.len_chars() - 1, 1, ""),
            (base.len_chars(), 0, " end"),
            (1000, 200, "replaced"),
        ];
        for (at, del, ins) in edits {
            let at = at.min(base.len_chars());
            let del = del.min(base.len_chars() - at);
            let mut after = base.clone();
            after.remove(at..at + del);
            after.insert(at, ins);
            let before_counts = document(&base, &never).unwrap();
            let edits = [(at..at + del, ins.chars().count())];
            let changed = changed_lines(&base, &after, &edits, 64 * 1024)
                .unwrap_or_else(|| panic!("small edit at {at}"));
            assert!(
                changed.old.len() <= 20 && changed.new.len() <= 8,
                "{changed:?}"
            );
            assert_eq!(
                update(before_counts, &base, &after, &changed),
                document(&after, &never).unwrap(),
                "edit at {at}, -{del} +{ins:?}"
            );
        }
        // CR then LF typed next to each other: one break.
        let crlf = Rope::from_str("a\rb");
        let mut joined = crlf.clone();
        joined.remove(2..3);
        joined.insert(2, "\n");
        let ch = changed_lines(&crlf, &joined, &[(2..3, 1)], 1024).unwrap();
        assert_eq!(
            update(doc("a\rb"), &crlf, &joined, &ch),
            document(&joined, &never).unwrap()
        );
    }

    /// A change of more than `max_bytes` of lines is left to a full
    /// count; no edits change nothing.
    #[test]
    fn large_changes_are_left_to_a_full_count() {
        let a = Rope::from_str(&"line\n".repeat(50_000));
        let mut b = a.clone();
        b.remove(0..200_000);
        assert_eq!(changed_lines(&a, &b, &[(0..200_000, 0)], 64 * 1024), None);
        let ch = changed_lines(&a, &a.clone(), &[], 1024).unwrap();
        assert!(ch.old.len() <= 2, "{ch:?}");
        assert_eq!(
            update(doc(&a.to_string()), &a, &a, &ch),
            doc(&a.to_string())
        );
    }
}
