//! The two small languages behind Vim mode's `/` and `:` prompts (#960):
//! which match a search lands on, and what a `:` command line means.
//! Pure functions, so the rules are tested without a window.

use std::ops::Range;

use crate::search::Matches;

/// The index of the `count`th match from `caret` in the given direction,
/// wrapping past either end of the document. `ranges` are ascending and
/// non-overlapping, as `Matches` keeps them. A match that starts at the
/// caret is not "next": a search always moves. `None` without matches.
pub fn match_from(
    ranges: &[Range<usize>],
    caret: usize,
    backward: bool,
    count: usize,
) -> Option<usize> {
    let n = ranges.len();
    if n == 0 {
        return None;
    }
    let first = if backward {
        // The last match that starts before the caret, else wrap.
        ranges
            .iter()
            .rposition(|r| r.start < caret)
            .unwrap_or(n - 1)
    } else {
        ranges.iter().position(|r| r.start > caret).unwrap_or(0)
    };
    let step = count.max(1) - 1;
    Some(if backward {
        (first + n - step % n) % n
    } else {
        (first + step) % n
    })
}

/// Where an operator's search ends (#1269): as [`match_from`], but `None`
/// also when the list was cut short and the answer lies past its end, as a
/// wrong one would change text.
pub fn operator_match(m: &Matches, caret: usize, backward: bool, count: usize) -> Option<usize> {
    let i = match_from(&m.ranges, caret, backward, count)?;
    let at = m.ranges[i].start;
    if m.truncated {
        let wrapped = if backward { at >= caret } else { at <= caret };
        let unseen = backward && m.ranges.last().is_some_and(|r| r.start < caret);
        if wrapped || unseen || count > m.ranges.len() {
            return None;
        }
    }
    Some(at)
}

/// A `:` command line, read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ex {
    /// `:w`.
    Write,
    /// `:q`: close the tab (asking first when it has unsaved changes).
    Quit,
    /// `:wq` and `:x`.
    WriteQuit,
    /// `:e` (open the file dialog) or `:e path`.
    Edit(Option<String>),
    /// `:N`: go to the 1-based line.
    Line(usize),
    /// Not a command this editor has; the text as typed.
    Unknown(String),
}

/// Read a command line (without its `:`). Only commands that map onto
/// existing editor commands are known; `:q!` and `:w path` are not,
/// because a silent discard or a second save path is never a side effect
/// of a typo.
pub fn parse_ex(line: &str) -> Ex {
    let line = line.trim();
    let (name, arg) = match line.split_once(char::is_whitespace) {
        Some((n, a)) => (n, a.trim()),
        None => (line, ""),
    };
    if !name.is_empty() && name.bytes().all(|b| b.is_ascii_digit()) && arg.is_empty() {
        // A count too big for usize still means "the end".
        return Ex::Line(name.parse().unwrap_or(usize::MAX));
    }
    match (name, arg.is_empty()) {
        ("w" | "write", true) => Ex::Write,
        ("q" | "quit", true) => Ex::Quit,
        ("wq" | "x" | "xit" | "exit", true) => Ex::WriteQuit,
        ("e" | "edit", true) => Ex::Edit(None),
        ("e" | "edit", false) => Ex::Edit(Some(arg.to_owned())),
        _ => Ex::Unknown(line.to_owned()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(v: &[usize]) -> Vec<Range<usize>> {
        v.iter().map(|&s| s..s + 1).collect()
    }

    #[test]
    fn forward_goes_past_the_caret_and_wraps() {
        let m = r(&[2, 8, 14]);
        assert_eq!(match_from(&m, 0, false, 1), Some(0));
        assert_eq!(match_from(&m, 2, false, 1), Some(1));
        assert_eq!(match_from(&m, 14, false, 1), Some(0), "wraps to the top");
        assert_eq!(match_from(&m, 2, false, 2), Some(2));
        assert_eq!(match_from(&m, 2, false, 3), Some(0));
    }

    #[test]
    fn backward_goes_before_the_caret_and_wraps() {
        let m = r(&[2, 8, 14]);
        assert_eq!(match_from(&m, 20, true, 1), Some(2));
        assert_eq!(match_from(&m, 14, true, 1), Some(1));
        assert_eq!(match_from(&m, 2, true, 1), Some(2), "wraps to the bottom");
        assert_eq!(match_from(&m, 20, true, 2), Some(1));
        assert_eq!(match_from(&m, 20, true, 4), Some(2));
    }

    #[test]
    fn no_matches_is_none() {
        assert_eq!(match_from(&[], 0, false, 1), None);
        assert_eq!(match_from(&[], 0, true, 1), None);
    }

    #[test]
    fn an_operator_never_guesses_past_a_cut_list() {
        let mut m = Matches {
            ranges: r(&[2, 8, 14]),
            truncated: false,
        };
        assert_eq!(operator_match(&m, 14, false, 1), Some(2), "wraps");
        assert_eq!(operator_match(&m, 20, true, 1), Some(14));
        m.truncated = true;
        assert_eq!(operator_match(&m, 2, false, 2), Some(14));
        assert_eq!(operator_match(&m, 2, false, 3), None);
        assert_eq!(operator_match(&m, 14, false, 1), None);
        assert_eq!(operator_match(&m, 14, true, 2), Some(2));
        assert_eq!(operator_match(&m, 14, true, 3), None);
        assert_eq!(operator_match(&m, 20, true, 1), None);
        assert_eq!(operator_match(&m, 2, true, 1), None);
    }

    #[test]
    fn commands_map_to_what_exists() {
        assert_eq!(parse_ex("w"), Ex::Write);
        assert_eq!(parse_ex(" q "), Ex::Quit);
        assert_eq!(parse_ex("wq"), Ex::WriteQuit);
        assert_eq!(parse_ex("x"), Ex::WriteQuit);
        assert_eq!(parse_ex("e"), Ex::Edit(None));
        assert_eq!(
            parse_ex("e  some dir/a.txt "),
            Ex::Edit(Some("some dir/a.txt".into()))
        );
        assert_eq!(parse_ex("42"), Ex::Line(42));
        assert_eq!(parse_ex("99999999999999999999999"), Ex::Line(usize::MAX));
    }

    #[test]
    fn nothing_discards_or_guesses() {
        assert_eq!(parse_ex("q!"), Ex::Unknown("q!".into()));
        assert_eq!(parse_ex("w other.txt"), Ex::Unknown("w other.txt".into()));
        assert_eq!(parse_ex("s/a/b/"), Ex::Unknown("s/a/b/".into()));
        assert_eq!(parse_ex("wat"), Ex::Unknown("wat".into()));
        assert_eq!(parse_ex(""), Ex::Unknown(String::new()));
    }
}
