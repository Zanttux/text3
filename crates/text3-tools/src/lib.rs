//! Pure, deterministic text transformations. Every function takes text and
//! returns new text (or an error); the app applies the result as one
//! undoable edit. Nothing here touches the network or the filesystem.

pub mod case;
pub mod changes;
pub mod convert;
pub mod csv;
pub mod diff;
pub mod json;
pub mod markup;
pub mod recipe;
pub mod sequence;
pub mod xml;
pub mod yaml;

/// Which line ending to convert to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Newline {
    Lf,
    CrLf,
}

/// Split into lines, keeping each line's own terminator separately.
fn lines_with_breaks(text: &str) -> Vec<(&str, &str)> {
    let mut out = Vec::new();
    let mut rest = text;
    while !rest.is_empty() {
        match rest.find(['\n', '\r']) {
            Some(i) => {
                let brk = if rest[i..].starts_with("\r\n") { 2 } else { 1 };
                out.push((&rest[..i], &rest[i..i + brk]));
                rest = &rest[i + brk..];
            }
            None => {
                out.push((rest, ""));
                rest = "";
            }
        }
    }
    out
}

/// The break used between lines when lines move around: the first one in
/// the text, or `\n` when there is none.
fn dominant_break(text: &str) -> &str {
    lines_with_breaks(text)
        .into_iter()
        .map(|(_, b)| b)
        .find(|b| !b.is_empty())
        .unwrap_or("\n")
}

/// Rebuild text from line contents, keeping whether it ended with a break.
fn join(lines: &[&str], brk: &str, trailing: bool) -> String {
    let mut s = lines.join(brk);
    if trailing && !lines.is_empty() {
        s.push_str(brk);
    }
    s
}

fn ends_with_break(text: &str) -> bool {
    text.ends_with('\n') || text.ends_with('\r')
}

/// Sort lines by Unicode scalar order (stable; case-sensitive).
pub fn sort_lines(text: &str, descending: bool) -> String {
    let mut lines: Vec<&str> = lines_with_breaks(text)
        .into_iter()
        .map(|(l, _)| l)
        .collect();
    lines.sort();
    if descending {
        lines.reverse();
    }
    join(&lines, dominant_break(text), ends_with_break(text))
}

/// Sort lines as [`sort_lines`] does, without regard to case. Lines that
/// differ only in case keep their order.
pub fn sort_lines_ignoring_case(text: &str) -> String {
    let mut lines: Vec<&str> = lines_with_breaks(text)
        .into_iter()
        .map(|(l, _)| l)
        .collect();
    lines.sort_by_cached_key(|l| l.to_lowercase());
    join(&lines, dominant_break(text), ends_with_break(text))
}

/// Sort lines without regard to case and with numbers by their value:
/// `file2` before `file10`. Equal lines keep their order.
pub fn sort_lines_natural(text: &str) -> String {
    let mut lines: Vec<(String, &str)> = lines_with_breaks(text)
        .into_iter()
        .map(|(l, _)| (l.to_lowercase(), l))
        .collect();
    lines.sort_by(|a, b| natural_order(&a.0, &b.0));
    let lines: Vec<&str> = lines.into_iter().map(|(_, l)| l).collect();
    join(&lines, dominant_break(text), ends_with_break(text))
}

/// Digits 0 to 9 compare as whole numbers of any length, the rest by
/// Unicode scalar order.
fn natural_order(mut a: &str, mut b: &str) -> std::cmp::Ordering {
    /// Take the number at the start, without leading zeros.
    fn number<'a>(s: &mut &'a str) -> &'a str {
        let end = s.find(|c: char| !c.is_ascii_digit()).unwrap_or(s.len());
        let (n, rest) = s.split_at(end);
        *s = rest;
        n.trim_start_matches('0')
    }
    loop {
        let (Some(x), Some(y)) = (a.chars().next(), b.chars().next()) else {
            return a.len().cmp(&b.len());
        };
        let order = if x.is_ascii_digit() && y.is_ascii_digit() {
            let (m, n) = (number(&mut a), number(&mut b));
            m.len().cmp(&n.len()).then_with(|| m.cmp(n))
        } else {
            a = &a[x.len_utf8()..];
            b = &b[y.len_utf8()..];
            x.cmp(&y)
        };
        if order.is_ne() {
            return order;
        }
    }
}

/// Reverse the order of lines, keeping line ending style and final break.
pub fn reverse_lines(text: &str) -> String {
    let mut lines: Vec<&str> = lines_with_breaks(text)
        .into_iter()
        .map(|(l, _)| l)
        .collect();
    lines.reverse();
    join(&lines, dominant_break(text), ends_with_break(text))
}

/// Remove repeated lines, keeping the first occurrence and the order.
pub fn unique_lines(text: &str) -> String {
    let mut seen = std::collections::HashSet::new();
    let lines: Vec<&str> = lines_with_breaks(text)
        .into_iter()
        .map(|(l, _)| l)
        .filter(|l| seen.insert(*l))
        .collect();
    join(&lines, dominant_break(text), ends_with_break(text))
}

/// Remove lines that are empty or contain only spaces and tabs; every other line
/// keeps its text and its own line break.
pub fn remove_empty_lines(text: &str) -> String {
    lines_with_breaks(text)
        .into_iter()
        .filter(|(l, _)| !l.bytes().all(|b| b == b' ' || b == b'\t'))
        .map(|(l, b)| format!("{l}{b}"))
        .collect()
}

/// Remove spaces and tabs at the end of every line; breaks are unchanged.
pub fn trim_trailing_whitespace(text: &str) -> String {
    lines_with_breaks(text)
        .into_iter()
        .map(|(l, b)| format!("{}{b}", l.trim_end_matches([' ', '\t'])))
        .collect()
}

/// Convert every line break (LF, CRLF, lone CR) to `to`.
pub fn convert_newlines(text: &str, to: Newline) -> String {
    let brk = match to {
        Newline::Lf => "\n",
        Newline::CrLf => "\r\n",
    };
    lines_with_breaks(text)
        .into_iter()
        .map(|(l, b)| {
            if b.is_empty() {
                l.to_owned()
            } else {
                format!("{l}{brk}")
            }
        })
        .collect()
}

/// Rewrite the leading spaces and tabs of every line as tabs (`to_tabs`)
/// or spaces. A tab in the old indentation counts to the next stop of
/// `tab` columns, as it is drawn (#568), so converting to spaces keeps
/// each line where it was; converting to tabs makes every `indent`
/// columns one tab. Columns that do not fill a whole indent stay spaces.
pub fn convert_indentation(text: &str, to_tabs: bool, indent: usize, tab: usize) -> String {
    let (width, tab) = (indent.clamp(1, 16), tab.clamp(1, 16));
    lines_with_breaks(text)
        .into_iter()
        .map(|(l, b)| {
            let rest = l.trim_start_matches([' ', '\t']);
            let lead = &l[..l.len() - rest.len()];
            let cols = lead.chars().fold(
                0,
                |c, ch| {
                    if ch == '\t' { c + tab - c % tab } else { c + 1 }
                },
            );
            let new = if to_tabs {
                format!("{}{}", "\t".repeat(cols / width), " ".repeat(cols % width))
            } else {
                " ".repeat(cols)
            };
            format!("{new}{rest}{b}")
        })
        .collect()
}

pub fn upper_case(text: &str) -> String {
    text.to_uppercase()
}

pub fn lower_case(text: &str) -> String {
    text.to_lowercase()
}

#[cfg(test)]
mod tests {
    #[test]
    fn natural_sort_reads_numbers_and_ignores_case() {
        use super::sort_lines_natural as n;
        assert_eq!(
            n("file10\r\nFile2\r\nfile1\r\nZebra\r\napple"),
            "apple\r\nfile1\r\nFile2\r\nfile10\r\nZebra"
        );
        assert_eq!(n("1.10\n1.9\n1\n"), "1\n1.9\n1.10\n");
        // Zeros in front do not count; equal lines keep their order.
        assert_eq!(n("a02\na1\na2\nA2"), "a1\na02\na2\nA2");
        let long = "x99999999999999999999999\nx100000000000000000000000";
        assert_eq!(n(long), long, "longer than any integer type");
        assert_eq!(n(""), "");
    }

    #[test]
    fn sort_ignoring_case_is_stable() {
        use super::sort_lines_ignoring_case as s;
        assert_eq!(s("b\nB\na\nÄ\nä\nC\n"), "a\nb\nB\nC\nÄ\nä\n");
        assert_eq!(s("file10\nfile2"), "file10\nfile2");
    }

    #[test]
    fn indentation_converts_both_ways() {
        use super::convert_indentation as c;
        let spaces = "fn a() {\n    if x {\n        y\n      }\r\n}";
        let tabs = "fn a() {\n\tif x {\n\t\ty\n\t  }\r\n}";
        assert_eq!(c(spaces, true, 4, 4), tabs);
        assert_eq!(c(tabs, false, 4, 4), spaces);
        // A tab after spaces only fills up to the next stop.
        assert_eq!(c("  \tx", false, 4, 4), "    x");
        // Text after the indentation, blank lines and breaks are kept.
        assert_eq!(c("a  \t b\n\n", true, 2, 2), "a  \t b\n\n");
        // Tabs count at the width they are drawn, not the indent width
        // (#568): a stray tab in a file indented by 2 spaces, drawn 8
        // wide, stays 8 columns.
        let mixed = "a:\n  b\n\tc\n  \td\n";
        assert_eq!(c(mixed, false, 2, 8), "a:\n  b\n        c\n        d\n");
        // To tabs: every indent's columns are one tab.
        assert_eq!(c(mixed, true, 2, 8), "a:\n\tb\n\t\t\t\tc\n\t\t\t\td\n");
        assert_eq!(c("\tx\n", true, 4, 4), "\tx\n", "unchanged");
    }

    use super::*;

    #[test]
    fn sort_and_unique_keep_line_ending_style_and_final_break() {
        assert_eq!(sort_lines("b\r\na\r\nc\r\n", false), "a\r\nb\r\nc\r\n");
        assert_eq!(sort_lines("b\na\nc", true), "c\nb\na");
        assert_eq!(unique_lines("x\ny\nx\nz\ny"), "x\ny\nz");
        assert_eq!(sort_lines("", false), "");
        assert_eq!(sort_lines("Ä\na\nB", false), "B\na\nÄ", "code point order");
    }

    #[test]
    fn remove_empty_lines_keeps_text_and_breaks() {
        assert_eq!(remove_empty_lines("a\n\n  \t \nb\n"), "a\nb\n");
        assert_eq!(remove_empty_lines("a\r\n\r\n\tb\r\n"), "a\r\n\tb\r\n");
        assert_eq!(remove_empty_lines("a\r\n \n\tb\n\t\r\nc"), "a\r\n\tb\nc");
        assert_eq!(remove_empty_lines("\n  \r\n\t"), "");
        assert_eq!(remove_empty_lines("a\n\nb"), "a\nb");
        assert_eq!(remove_empty_lines(""), "");
    }

    #[test]
    fn reverse_lines_keeps_line_ending_style_and_final_break() {
        assert_eq!(reverse_lines("a\nb\nc\n"), "c\nb\na\n");
        assert_eq!(reverse_lines("a\r\nb\r\nc\r\n"), "c\r\nb\r\na\r\n");
        assert_eq!(reverse_lines("a\nb\nc"), "c\nb\na");
        assert_eq!(reverse_lines(""), "");
        assert_eq!(reverse_lines("only\n"), "only\n");
        assert_eq!(reverse_lines("only"), "only");
        for text in ["a\nb\nc\n", "a\r\nb\r\nc", "x\n\ny\n"] {
            assert_eq!(reverse_lines(&reverse_lines(text)), text);
        }
    }

    #[test]
    fn trim_and_newline_conversion() {
        assert_eq!(trim_trailing_whitespace("a \t\r\nb  \nc "), "a\r\nb\nc");
        assert_eq!(convert_newlines("a\r\nb\rc\nd", Newline::Lf), "a\nb\nc\nd");
        assert_eq!(convert_newlines("a\nb\n", Newline::CrLf), "a\r\nb\r\n");
    }

    #[test]
    fn case_is_unicode_aware() {
        assert_eq!(upper_case("äöå straße"), "ÄÖÅ STRASSE");
        assert_eq!(lower_case("ÄÖ"), "äö");
    }
}
