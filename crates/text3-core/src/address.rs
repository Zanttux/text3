//! Web and mail addresses written in a text (#1194), found around one place
//! in it. The text may come from anyone: an address is only `http://`,
//! `https://` or `mailto:`, it ends at anything that does not show, and one
//! too long to see whole is not offered. Own rules; nothing is resolved.

use ropey::Rope;

/// The longest address offered, in characters.
pub const MAX_ADDRESS: usize = 2048;

/// How far the start and the end of the run of text around a place are
/// looked for, so that a 10 MB line costs no more than a short one.
const WINDOW: usize = 2 * MAX_ADDRESS;

/// Past this many characters the destination is said too: its start may
/// be out of sight.
const LONG: usize = 100;

/// The characters of a destination shown, counted from its end: the end
/// names the owner of a host.
const SHOWN: usize = 80;

/// The address around char `at`, if there is one. With `caret` the place is
/// between characters, so right after an address is still at it; without,
/// it is the character under the pointer.
pub fn address_at(rope: &Rope, at: usize, caret: bool) -> Option<String> {
    if at > rope.len_chars() {
        return None;
    }
    // The run of text around `at` that could be in an address. A run whose
    // ends are not seen may hold the middle of a longer address.
    let mut start = at;
    let mut back = rope.chars_at(at);
    while let Some(c) = back.prev() {
        if ends_address(c) {
            break;
        }
        start -= 1;
        if at - start > WINDOW {
            return None;
        }
    }
    let mut end = at;
    for c in rope.chars_at(at) {
        if ends_address(c) {
            break;
        }
        end += 1;
        if end - at > WINDOW {
            return None;
        }
    }
    let run: Vec<char> = rope.slice(start..end).chars().collect();
    let (from, body) = (0..run.len()).find_map(|i| {
        let body = i + scheme_len(&run[i..])?;
        let in_word = i > 0 && continues_a_word(run[i - 1]);
        (!in_word).then_some((i, body))
    })?;
    let to = from + trimmed_len(&run[from..]);
    let empty = body >= to || (body - from > 7 && matches!(run[body], '/' | '\\' | '?' | '#'));
    let at = at - start;
    let inside = from <= at && (at < to || (caret && at == to));
    (!empty && inside && to - from <= MAX_ADDRESS).then(|| run[from..to].iter().collect())
}

/// The length of the scheme (with its `//`) `text` starts with.
fn scheme_len(text: &[char]) -> Option<usize> {
    ["http://", "https://", "mailto:"]
        .into_iter()
        .find(|scheme| {
            text.len() >= scheme.len()
                && scheme
                    .chars()
                    .zip(text)
                    .all(|(a, b)| a == b.to_ascii_lowercase())
        })
        .map(str::len)
}

/// Whether a scheme right after `c` is the end of a longer word. Chinese,
/// Japanese and Korean text is written up to an address without a space.
fn continues_a_word(c: char) -> bool {
    let cjk = matches!(c, '\u{3040}'..='\u{30ff}' | '\u{3400}'..='\u{9fff}'
        | '\u{ac00}'..='\u{d7a3}' | '\u{f900}'..='\u{faff}' | '\u{ff00}'..='\u{ffef}'
        | '\u{20000}'..='\u{3ffff}');
    matches!(c, '+' | '-' | '.' | '_') || (c.is_alphanumeric() && !cjk)
}

/// The length of `run` without the punctuation and the unmatched closing
/// brackets at its end.
fn trimmed_len(run: &[char]) -> usize {
    const PAIRS: [(char, char); 3] = [('(', ')'), ('[', ']'), ('{', '}')];
    // How many more of each kind are closed than opened.
    let mut extra = [0isize; 3];
    for c in run {
        for (n, (open, close)) in extra.iter_mut().zip(PAIRS) {
            *n += isize::from(*c == close) - isize::from(*c == open);
        }
    }
    let mut len = run.len();
    while let Some(&c) = run[..len].last() {
        if let Some(i) = PAIRS.iter().position(|p| p.1 == c) {
            if extra[i] <= 0 {
                break;
            }
            extra[i] -= 1;
        } else if !matches!(c, '.' | ',' | ';' | ':' | '!' | '?') {
            break;
        }
        len -= 1;
    }
    len
}

/// Whether an address cannot go on past `c`: what does not show, brackets
/// written around one, and quotes.
fn ends_address(c: char) -> bool {
    c.is_whitespace()
        || is_hidden(c)
        || matches!(
            c,
            '<' | '>' | '"' | '\'' | '`' | '«' | '»' | '‹' | '›' | '\u{2018}'
                ..='\u{201f}' | '「' | '」' | '『' | '』'
        )
}

/// Whether `c` does not show, or changes the order of what shows: controls,
/// line breaks, direction marks and overrides, characters without width and
/// blanks that are not the space (Unicode's default ignorable and format
/// characters).
pub fn is_hidden(c: char) -> bool {
    c.is_control()
        || (c.is_whitespace() && c != ' ')
        || matches!(c, '\u{ad}' | '\u{34f}' | '\u{600}'..='\u{605}' | '\u{61c}' | '\u{6dd}'
            | '\u{70f}' | '\u{890}'..='\u{891}' | '\u{8e2}' | '\u{115f}'..='\u{1160}'
            | '\u{17b4}'..='\u{17b5}' | '\u{180b}'..='\u{180f}' | '\u{200b}'..='\u{200f}'
            | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{2800}' | '\u{3164}'
            | '\u{fe00}'..='\u{fe0f}' | '\u{feff}' | '\u{ffa0}' | '\u{fff0}'..='\u{fffb}'
            | '\u{110bd}' | '\u{110cd}' | '\u{13430}'..='\u{1345f}'
            | '\u{1bca0}'..='\u{1bca3}' | '\u{1d173}'..='\u{1d17a}'
            | '\u{e0000}'..='\u{e0fff}')
}

fn push_code(out: &mut String, c: char) {
    use std::fmt::Write as _;
    let _ = write!(out, "[U+{:04X}]", u32::from(c));
}

/// `address` as it can be read: what does not show is written out.
pub fn readable(address: &str) -> String {
    let mut out = String::with_capacity(address.len());
    for c in address.chars() {
        if is_hidden(c) {
            push_code(&mut out, c);
        } else {
            out.push(c);
        }
    }
    out
}

/// Where `address` really leads, when the address alone could be read
/// otherwise: a name before `@`, a backslash, letters outside ASCII (they
/// are written as code points), percent escapes or great length. Read as
/// the URL Standard reads an authority.
pub fn destination(address: &str) -> Option<String> {
    // Tabs and line breaks are dropped from an address before it is read.
    let address: String = address
        .trim()
        .chars()
        .filter(|c| !matches!(c, '\t' | '\r' | '\n'))
        .collect();
    let (scheme, rest) = address.split_once(':')?;
    let mail = scheme.eq_ignore_ascii_case("mailto");
    let web = scheme.eq_ignore_ascii_case("http") || scheme.eq_ignore_ascii_case("https");
    let (host, named) = if web {
        let rest = rest.trim_start_matches(['/', '\\']);
        let authority = rest.split(['/', '\\', '?', '#']).next().unwrap_or(rest);
        match authority.rsplit_once('@') {
            Some((_, host)) => (host, true),
            None => (authority, address.contains('\\')),
        }
    } else if mail {
        (rest.split('?').next().unwrap_or(rest), false)
    } else {
        return None;
    };
    let escaped = !host.is_ascii() || host.contains('%');
    if !(named || escaped || address.chars().count() > LONG) || (mail && !escaped) {
        return None;
    }
    let mut out = String::new();
    for c in percent_decoded(host).chars() {
        if c.is_ascii_graphic() {
            out.push(c);
        } else {
            push_code(&mut out, c);
        }
    }
    let n = out.chars().count();
    if n > SHOWN {
        out = std::iter::once('…')
            .chain(out.chars().skip(n - SHOWN))
            .collect();
    }
    Some(out)
}

/// `text` with its `%xx` escapes read.
fn percent_decoded(text: &str) -> String {
    let bytes = text.as_bytes();
    let hex = |b: u8| char::from(b).to_digit(16);
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let pair = bytes.get(i + 1..i + 3).filter(|_| bytes[i] == b'%');
        match pair.and_then(|p| Some(hex(p[0])? * 16 + hex(p[1])?)) {
            Some(v) => {
                out.push(v as u8);
                i += 3;
            }
            None => {
                out.push(bytes[i]);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(text: &str, at: usize) -> Option<String> {
        address_at(&Rope::from_str(text), at, false)
    }

    /// The address at the first character of `needle` in `text`.
    fn on(text: &str, needle: &str) -> Option<String> {
        let byte = text.find(needle).expect("needle in text");
        at(text, text[..byte].chars().count())
    }

    fn only(text: &str) -> Option<String> {
        let found: Vec<_> = (0..text.chars().count())
            .filter_map(|i| at(text, i))
            .collect();
        assert!(found.windows(2).all(|w| w[0] == w[1]), "{found:?}");
        found.into_iter().next()
    }

    #[test]
    fn found_at_every_character_and_not_beside_it() {
        let text = "go to https://a.example/x now";
        let url = Some("https://a.example/x".to_owned());
        let rope = Rope::from_str(text);
        for i in 0..=text.len() {
            assert_eq!(
                at(text, i),
                url.clone().filter(|_| (6..25).contains(&i)),
                "{i}"
            );
            assert_eq!(
                address_at(&rope, i, true),
                url.clone().filter(|_| (6..=25).contains(&i)),
                "caret {i}"
            );
        }
        assert_eq!(at(text, 500), None);
        assert_eq!(address_at(&Rope::new(), 0, true), None);
    }

    #[test]
    fn the_three_schemes_in_any_case() {
        for url in [
            "http://a.example",
            "HTTPS://A.example/Q?x=1&y=2#f",
            "MailTo:someone@a.example",
            "http://[::1]:8080/",
        ] {
            assert_eq!(only(&format!("x {url} y")).as_deref(), Some(url));
        }
    }

    #[test]
    fn nothing_else_is_an_address() {
        for text in [
            "file:///etc/passwd",
            "javascript:alert(1)",
            "data:text/html,x",
            "ftp://a.example",
            "a.example/x",
            "//a.example/x",
            "https:/a.example",
            "https://",
            "https:///",
            "mailto:",
            "xhttps://a.example",
            "git+http://a.example",
            "x-mailto:a@a.example",
            "svn.http://a.example",
            "äbchttps://a.example",
        ] {
            assert_eq!(only(text), None, "{text}");
        }
        // Text before it that is not part of a word does not count against it.
        for text in [
            "url=http://a.example",
            "See:http://a.example",
            "見るhttp://a.example",
        ] {
            assert_eq!(only(text).as_deref(), Some("http://a.example"), "{text}");
        }
    }

    #[test]
    fn trailing_punctuation_and_unbalanced_brackets_are_left_out() {
        for tail in [".", ",", ";", ":", "!", "?", ")", "]", "}", ").", "?!)]}."] {
            let text = format!("see https://a.example/x{tail} then");
            assert_eq!(
                only(&text).as_deref(),
                Some("https://a.example/x"),
                "{tail}"
            );
        }
        assert_eq!(
            only("(see https://a.example/b_(c))").as_deref(),
            Some("https://a.example/b_(c)")
        );
        assert_eq!(
            only("[https://a.example/{a}[1]]").as_deref(),
            Some("https://a.example/{a}[1]")
        );
    }

    #[test]
    fn it_ends_at_what_does_not_show() {
        for end in [
            ' ',
            '\t',
            '\n',
            '\r',
            '\u{0}',
            '\u{7f}',
            '\u{85}',
            '\u{a0}',
            '\u{2028}',
            '\u{3000}',
            '<',
            '>',
            '"',
            '\'',
            '`',
            '“',
            '”',
            '‘',
            '’',
            '«',
            '»',
            '「',
            '」',
            '\u{ad}',
            '\u{34f}',
            '\u{61c}',
            '\u{180e}',
            '\u{200b}',
            '\u{200c}',
            '\u{200d}',
            '\u{200e}',
            '\u{200f}',
            '\u{202a}',
            '\u{202e}',
            '\u{2060}',
            '\u{2066}',
            '\u{2069}',
            '\u{2800}',
            '\u{3164}',
            '\u{fe0f}',
            '\u{feff}',
            '\u{ffa0}',
            '\u{e0041}',
        ] {
            let text = format!("https://a.example{end}evil.example");
            assert_eq!(
                on(&text, "https").as_deref(),
                Some("https://a.example"),
                "{end:?}"
            );
            assert_eq!(on(&text, "evil"), None, "{end:?}");
        }
    }

    #[test]
    fn several_on_a_line_and_across_line_breaks() {
        let text = "ä https://a.example/ö, <http://b.example> ja mailto:c@d.example.\r\nhttps://e.example\r\n";
        assert_eq!(
            on(text, "https://a").as_deref(),
            Some("https://a.example/ö")
        );
        assert_eq!(on(text, "b.example").as_deref(), Some("http://b.example"));
        assert_eq!(on(text, "c@d").as_deref(), Some("mailto:c@d.example"));
        assert_eq!(on(text, "e.example").as_deref(), Some("https://e.example"));
        assert_eq!(on(text, " ja"), None);
        // An address inside another is the outer one.
        let text = "https://a.example/?u=https://b.example";
        assert_eq!(on(text, "b.").as_deref(), Some(text));
    }

    #[test]
    fn one_too_long_to_see_whole_is_not_offered() {
        let head = "https://a.example/";
        let fits = format!("{head}{}", "a".repeat(MAX_ADDRESS - head.len()));
        assert_eq!(on(&format!("x {fits} y"), "https").as_deref(), Some(&*fits));
        let long = format!("{fits}a");
        for i in [0, 100, MAX_ADDRESS] {
            assert_eq!(at(&long, i), None, "{i}");
        }
        // A run of text longer than the window: an address inside it may be
        // the end of one that began before what was looked at.
        let run = format!(
            "https://a.example/?{}=http://b.example",
            "a".repeat(3 * WINDOW)
        );
        assert_eq!(on(&run, "b."), None);
        assert_eq!(on(&run, "https"), None);
        // A very long line costs no more and offers what is there.
        let line = format!(
            "{}https://c.example {}",
            "word ".repeat(1_000_000),
            "x".repeat(5_000_000)
        );
        assert_eq!(on(&line, "c.example").as_deref(), Some("https://c.example"));
        assert_eq!(at(&line, line.len() - 10), None);
    }

    #[test]
    fn what_does_not_show_is_written_out() {
        assert_eq!(readable("https://a.example/ö b"), "https://a.example/ö b");
        assert_eq!(
            readable("https://a.example/\u{202e}\u{200b}\tx"),
            "https://a.example/[U+202E][U+200B][U+0009]x"
        );
    }

    #[test]
    fn the_destination_is_said_when_the_address_could_mislead() {
        for plain in [
            "https://a.example/x@y?q=ö",
            "http://a.example:8080",
            "mailto:someone@a.example",
            "#anchor",
        ] {
            assert_eq!(destination(plain), None, "{plain}");
        }
        for (address, host) in [
            ("https://apple.com@evil.example/x", "evil.example"),
            ("https://apple.com:443@evil.example", "evil.example"),
            ("https://a@b@evil.example:81?x", "evil.example:81"),
            ("https://evil.example\\@apple.com", "evil.example\\"),
            ("https://\u{430}pple.com/x", "[U+0430]pple.com"),
            ("https://%D0%B0pple.com", "[U+0430]pple.com"),
            ("https://%61pple.com", "apple.com"),
            ("HTTPS:////user@evil.example", "evil.example"),
            ("mailto:\u{430}@apple.com?subject=x", "[U+0430]@apple.com"),
        ] {
            let host = host.trim_end_matches('\\');
            assert_eq!(destination(address).as_deref(), Some(host), "{address}");
        }
        let long = format!("https://a.example/{}", "x".repeat(200));
        assert_eq!(destination(&long).as_deref(), Some("a.example"));
        let long = format!("https://apple.com.{}evil.example", "a.".repeat(80));
        let shown = destination(&long).unwrap();
        assert!(
            shown.starts_with('…') && shown.ends_with("evil.example"),
            "{shown}"
        );
        assert!(shown.chars().count() <= 81);
    }
}
