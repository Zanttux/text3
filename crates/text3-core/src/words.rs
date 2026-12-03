//! Words as double-click selects them (#113): runs of letters, digits and
//! `_`, each grapheme classified by its first character so combining marks
//! stay with their letter. Word completion (#465) finds the word being
//! typed before a caret and collects a document's words with these.

use ropey::Rope;
use unicode_segmentation::UnicodeSegmentation;

use crate::grapheme;

/// Whether `c` starts a word grapheme: a letter, a digit or `_`.
pub fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

fn word_at(rope: &Rope, idx: usize) -> bool {
    idx < rope.len_chars() && is_word_char(rope.char(idx))
}

/// The start of the run of word graphemes that ends at `at` (`at` itself
/// when no word character precedes it), or `None` when the run is longer
/// than `limit` graphemes (encoded data: not looked at any further).
pub fn start_before(rope: &Rope, at: usize, limit: usize) -> Option<usize> {
    let mut start = at.min(rope.len_chars());
    let mut n = 0;
    while start > 0 {
        let prev = grapheme::prev_boundary(rope, start);
        if !word_at(rope, prev) {
            break;
        }
        if n == limit {
            return None;
        }
        n += 1;
        start = prev;
    }
    Some(start)
}

/// The end of the run of word graphemes that starts at `at` (`at` itself
/// when no word character follows), or `None` past `limit` graphemes.
pub fn end_after(rope: &Rope, at: usize, limit: usize) -> Option<usize> {
    let len = rope.len_chars();
    let mut end = at.min(len);
    let mut n = 0;
    while end < len && word_at(rope, end) {
        if n == limit {
            return None;
        }
        n += 1;
        end = grapheme::next_boundary(rope, end);
    }
    Some(end)
}

/// Whether a word grapheme starts at `at`: a caret there sits inside or
/// at the start of a word.
pub fn continues_at(rope: &Rope, at: usize) -> bool {
    word_at(rope, at)
}

/// Calls `f` with every word of `text`, in order.
pub fn for_each<'a>(text: &'a str, mut f: impl FnMut(&'a str)) {
    // ASCII runs need no grapheme segmentation: a byte below 0x80 is a
    // whole grapheme unless a combining mark follows, and the mark (not
    // ASCII) sends the rest of the run through the slow path below.
    let bytes = text.as_bytes();
    let mut i = 0;
    let mut start: Option<usize> = None;
    while i < bytes.len() {
        let b = bytes[i];
        if b < 0x80 {
            let word = b.is_ascii_alphanumeric() || b == b'_';
            match (word, start) {
                (true, None) => start = Some(i),
                (false, Some(s)) => {
                    f(&text[s..i]);
                    start = None;
                }
                _ => {}
            }
            i += 1;
            continue;
        }
        // A non-ASCII stretch: segment from the current word's start (or
        // here) to the next ASCII non-word byte by graphemes.
        let from = start.unwrap_or(i);
        let mut to = i;
        while to < bytes.len() && !(bytes[to] < 0x80 && !is_ascii_word(bytes[to])) {
            to += 1;
        }
        let mut run: Option<usize> = None;
        for (at, g) in text[from..to].grapheme_indices(true) {
            let word = g.chars().next().is_some_and(is_word_char);
            match (word, run) {
                (true, None) => run = Some(from + at),
                (false, Some(s)) => {
                    f(&text[s..from + at]);
                    run = None;
                }
                _ => {}
            }
        }
        if let Some(s) = run {
            f(&text[s..to]);
        }
        start = None;
        i = to;
    }
    if let Some(s) = start {
        f(&text[s..]);
    }
}

fn is_ascii_word(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all(text: &str) -> Vec<String> {
        let mut out = Vec::new();
        for_each(text, |w| out.push(w.to_owned()));
        out
    }

    #[test]
    fn words_split_like_double_click() {
        assert_eq!(
            all("let x_1 = foo.bar(2);"),
            ["let", "x_1", "foo", "bar", "2"]
        );
        assert_eq!(all("  "), Vec::<String>::new());
        assert_eq!(all("end"), ["end"]);
        // Non-ASCII letters, a combining acute (e + U+0301) and CJK.
        assert_eq!(
            all("Grüße cafe\u{301}s 漢字-x"),
            ["Grüße", "cafe\u{301}s", "漢字", "x"]
        );
        // Emoji and punctuation are not words.
        assert_eq!(all("a🙂b"), ["a", "b"]);
        // The same as the double-click run at each word.
        let text = "fn naïve_x(y: u8) {}";
        let rope = Rope::from_str(text);
        for w in all(text) {
            let at = text[..text.find(&w).unwrap()].chars().count();
            let run = crate::selection::run_at_char(&rope, at);
            assert_eq!(rope.slice(run).to_string(), w);
        }
    }

    #[test]
    fn start_before_and_inside() {
        let rope = Rope::from_str("x.fooBar baz");
        assert_eq!(start_before(&rope, 8, 99), Some(2), "after fooBar");
        assert_eq!(
            start_before(&rope, 5, 99),
            Some(2),
            "inside: the part before"
        );
        assert_eq!(
            start_before(&rope, 2, 99),
            Some(2),
            "after the dot: no word"
        );
        assert_eq!(start_before(&rope, 0, 99), Some(0));
        assert_eq!(start_before(&rope, 8, 6), Some(2), "exactly the limit");
        assert_eq!(start_before(&rope, 8, 5), None, "longer than the limit");
        assert_eq!(end_after(&rope, 5, 99), Some(8), "the rest of fooBar");
        assert_eq!(end_after(&rope, 8, 99), Some(8));
        assert_eq!(end_after(&rope, 2, 3), None, "longer than the limit");
        assert!(continues_at(&rope, 5));
        assert!(!continues_at(&rope, 8));
        assert!(!continues_at(&rope, 12), "end of text");
        let rope = Rope::from_str("cafe\u{301}");
        assert_eq!(start_before(&rope, 5, 99), Some(0), "combining mark stays");
    }
}
