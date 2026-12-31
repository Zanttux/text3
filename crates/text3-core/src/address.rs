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
    let at = at - start;
    // Address by address: what follows a closing bracket or a `|` may hold
    // another.
    let mut next = 0;
    loop {
        let (from, body) = (next..run.len()).find_map(|i| {
            let body = i + scheme_len(&run[i..])?;
            let in_word = i > 0 && continues_a_word(run[i - 1]);
            (!in_word).then_some((i, body))
        })?;
        if from > at {
            return None;
        }
        next = from + cut_len(&run[from..]);
        let to = from + trimmed_len(&run[from..next]);
        if at < to || (caret && at == to) {
            let empty =
                body >= to || (body - from > 7 && matches!(run[body], '/' | '\\' | '?' | '#'));
            return (!empty && to - from <= MAX_ADDRESS).then(|| run[from..to].iter().collect());
        }
    }
}

/// The length of `run` up to the first `]` or `)` that nothing in it
/// opened, or a `|` that is a table's rule: the end of what was written
/// around the address. Inside a query a `|` is part of it.
fn cut_len(run: &[char]) -> usize {
    let (mut round, mut square) = (0usize, 0usize);
    let mut query = false;
    for (i, c) in run.iter().enumerate() {
        let open = match c {
            '(' => {
                round += 1;
                continue;
            }
            '[' => {
                square += 1;
                continue;
            }
            '?' => {
                query = true;
                continue;
            }
            '|' => {
                let after = &run[i + 1..];
                let rule = matches!(after.first(), None | Some('|')) || scheme_len(after).is_some();
                if rule || !query {
                    return i;
                }
                continue;
            }
            ')' => &mut round,
            ']' => &mut square,
            _ => continue,
        };
        match open.checked_sub(1) {
            Some(left) => *open = left,
            None => return i,
        }
    }
    run.len()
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
/// written around one and quotes.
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
fn is_hidden(c: char) -> bool {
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
    fn a_bar_belongs_to_a_query_and_not_to_a_table() {
        let fonts = "https://a.example/css?family=Lato|Inter";
        assert_eq!(only(fonts).as_deref(), Some(fonts));
        assert_eq!(on(&format!("|{fonts}|"), "Lato").as_deref(), Some(fonts));
        assert_eq!(on(&format!("|{fonts}||x"), "Lato").as_deref(), Some(fonts));
        let two = "|https://a.example/?q=1|https://b.example/|";
        assert_eq!(on(two, "q=1").as_deref(), Some("https://a.example/?q=1"));
        assert_eq!(on(two, "b.").as_deref(), Some("https://b.example/"));
        assert_eq!(
            on("https://a.example/x|y", "x|").as_deref(),
            Some("https://a.example/x")
        );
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
    fn what_is_written_around_an_address_ends_it() {
        for (text, needle, want) in [
            (
                "[https://a.example](https://a.example)",
                "a.",
                "https://a.example",
            ),
            (
                "[https://a.example](https://b.example)",
                "b.",
                "https://b.example",
            ),
            (
                "[![x](https://a/i.png)](https://b)",
                "i.png",
                "https://a/i.png",
            ),
            ("[![x](https://a/i.png)](https://b)", "://b", "https://b"),
            ("|https://a.example|", "a.", "https://a.example"),
            (
                "|https://a.example|https://b.example|",
                "b.",
                "https://b.example",
            ),
            (
                "(https://a.example/b_(c))x",
                "a.",
                "https://a.example/b_(c)",
            ),
            ("https://a.example/x]tail", "a.", "https://a.example/x"),
        ] {
            assert_eq!(on(text, needle).as_deref(), Some(want), "{text}");
        }
        assert_eq!(on("(https://a.example)tail", "tail"), None);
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
}
