//! The closing tag for a tag being typed in markup (#1156). Only looked for
//! when `>` is typed, in a bounded part of the text around it.

use ropey::Rope;
use text3_language::Lang;

/// The tag being typed is looked for this many characters back.
const TAG: usize = 10_000;
/// Its pair, and what it stands in, this many to each side.
const AROUND: usize = 20_000;
/// How many `<` are tried.
const TRIES: usize = 50;

/// HTML elements that have no closing tag.
const VOID: [&str; 14] = [
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "param", "source",
    "track", "wbr",
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Html,
    Php,
    Xml,
    Jsx,
}

/// How a tag goes on after its name.
#[derive(PartialEq, Eq)]
enum End {
    /// The text ends inside it, where `>` would end it.
    Open,
    /// At a `>`, or at a `/>` when it has no content.
    Closed { empty: bool },
    /// Not a tag, or the text ends inside a value.
    Not,
}

/// The closing tag that goes after a `>` typed at `at`, and where its
/// opening tag starts; `None` where none is to be put in.
pub(crate) fn closing_tag(rope: &Rope, at: usize, lang: Lang) -> Option<(usize, String)> {
    let kind = match lang {
        Lang::Html => Kind::Html,
        Lang::Php => Kind::Php,
        Lang::Xml => Kind::Xml,
        Lang::JavaScript | Lang::Tsx => Kind::Jsx,
        _ => return None,
    };
    let from = at.saturating_sub(TAG);
    let text: Vec<char> = rope.slice(from..at).chars().collect();
    let starts = (0..text.len()).rev().filter(|&i| text[i] == '<');
    let (open, name) = starts
        .take(TRIES)
        .find_map(|i| Some((i, open_tag(&text, i, kind)?)))?;
    let open = from + open;
    let markup = matches!(kind, Kind::Html | Kind::Php);
    if markup && VOID.iter().any(|v| name.eq_ignore_ascii_case(v)) {
        return None;
    }
    let before = rope.slice(open.saturating_sub(AROUND)..open);
    let before: Vec<char> = before.chars().collect();
    let after = rope.slice(at..(at + AROUND).min(rope.len_chars()));
    let after: Vec<char> = after.chars().collect();
    if in_code(&before, kind) || closed(&before, &after, &name, kind) {
        return None;
    }
    Some((open, format!("</{name}>")))
}

/// The name of the tag that starts at `i` and that a `>` at the end of
/// `text` would end; empty for the fragment `<>` of JSX.
fn open_tag(text: &[char], i: usize, kind: Kind) -> Option<String> {
    let name: String = text[i + 1..].iter().take_while(|c| in_name(**c)).collect();
    let rest = &text[i + 1 + name.chars().count()..];
    if kind == Kind::Jsx {
        // `f<T`, `a[0]<b`: type arguments or a comparison.
        let operand = |c: &char| c.is_alphanumeric() || matches!(c, '_' | '$' | ')' | ']');
        if text[..i].last().is_some_and(operand) {
            return None;
        }
        if name.is_empty() {
            let before: String = text[i.saturating_sub(100)..i].iter().collect();
            let before = before.trim_end();
            let value =
                before.ends_with("return") || !before.chars().last().is_some_and(|c| operand(&c));
            return (rest.is_empty() && value).then_some(name);
        }
        let word: String = rest
            .iter()
            .skip_while(|c| c.is_whitespace())
            .take(8)
            .collect();
        if word.trim_end() == "extends" {
            return None;
        }
    }
    let first = name.chars().next()?;
    ((first.is_alphabetic() || matches!(first, '_' | ':')) && tag_end(rest, kind) == End::Open)
        .then_some(name)
}

fn in_name(c: char) -> bool {
    c.is_alphanumeric() || matches!(c, '-' | '_' | ':' | '.')
}

/// Reads on after a tag's name.
fn tag_end(text: &[char], kind: Kind) -> End {
    if text
        .first()
        .is_some_and(|c| !c.is_whitespace() && !matches!(c, '/' | '>'))
    {
        return End::Not;
    }
    let (mut i, mut last) = (0, ' ');
    while let Some(&c) = text.get(i) {
        let end = match c {
            '>' => return End::Closed { empty: last == '/' },
            '"' | '\'' => text[i + 1..]
                .iter()
                .position(|&q| q == c)
                .map(|n| i + n + 1),
            '{' if kind == Kind::Jsx => braces_end(text, i),
            '<' if kind == Kind::Php && text.get(i + 1) == Some(&'?') => {
                find(&text[i..], "?>").map(|n| i + n + 1)
            }
            '<' => None,
            // A name, or `=` before a value in quotes or braces.
            _ if kind == Kind::Jsx && !c.is_whitespace() => {
                let part = in_name(c) && last != '=' || matches!(c, '$' | '=' | '/');
                part.then_some(i)
            }
            _ => Some(i),
        };
        let Some(end) = end else {
            return End::Not;
        };
        if !c.is_whitespace() {
            last = c;
        }
        i = end + 1;
    }
    if last == '/' || kind == Kind::Jsx && last == '=' {
        End::Not
    } else {
        End::Open
    }
}

/// Where the braces that start at `i` end, strings in them left out.
fn braces_end(text: &[char], mut i: usize) -> Option<usize> {
    let mut depth = 0;
    while let Some(&c) = text.get(i) {
        match c {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
            '"' | '\'' | '`' => {
                let mut escaped = false;
                let end = text[i + 1..].iter().position(|&q| {
                    let stop = !escaped && (q == c || q == '\n' && c != '`');
                    escaped = !escaped && q == '\\';
                    stop
                });
                // An apostrophe in the text of an element ends nowhere.
                match end {
                    Some(n) if text[i + 1 + n] == c => i += n + 1,
                    Some(_) => {}
                    None if c == '\'' => {}
                    None => return None,
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}

fn find(text: &[char], what: &str) -> Option<usize> {
    let n = what.chars().count();
    text.windows(n)
        .position(|w| w.iter().copied().eq(what.chars()))
}

/// The last place of `what`, in any case of ASCII letters.
fn find_last(text: &[char], what: &str) -> Option<usize> {
    let n = what.chars().count();
    let same = |w: &[char]| {
        w.iter()
            .zip(what.chars())
            .all(|(a, b)| a.eq_ignore_ascii_case(&b))
    };
    text.windows(n).rposition(same)
}

/// Whether the end of `before` is no markup: a comment, a script or a style
/// sheet, PHP code, or character data.
fn in_code(before: &[char], kind: Kind) -> bool {
    let inside = |(open, close): &(&str, &str)| {
        find_last(before, open).is_some_and(|o| find_last(before, close).is_none_or(|c| c < o))
    };
    let regions: &[(&str, &str)] = match kind {
        Kind::Html => &[
            ("<!--", "-->"),
            ("<script", "</script"),
            ("<style", "</style"),
        ],
        Kind::Php => &[
            ("<?", "?>"),
            ("<!--", "-->"),
            ("<script", "</script"),
            ("<style", "</style"),
        ],
        Kind::Xml => &[("<!--", "-->"), ("<![CDATA[", "]]>")],
        // The highlighting tells comments and strings.
        Kind::Jsx => &[],
    };
    regions.iter().any(inside)
}

/// Whether the tag between `before` and `after` has its closing tag: more
/// of them come after it than tags of that name are open before it.
fn closed(before: &[char], after: &[char], name: &str, kind: Kind) -> bool {
    let mut open = 0usize;
    tags(before, name, kind, |closing| {
        open = if closing {
            open.saturating_sub(1)
        } else {
            open + 1
        };
    });
    let (mut inner, mut left) = (0usize, 0usize);
    tags(after, name, kind, |closing| match (closing, inner) {
        (false, _) => inner += 1,
        (true, 0) => left += 1,
        (true, _) => inner -= 1,
    });
    left > open
}

/// Calls `each` for every tag called `name` in `text`, with whether it is a
/// closing one. Tags without content and those in comments are left out.
fn tags(text: &[char], name: &str, kind: Kind, mut each: impl FnMut(bool)) {
    let any_case = matches!(kind, Kind::Html | Kind::Php);
    let len = name.chars().count();
    let named = |at: &[char]| {
        let same = at.len() >= len
            && at
                .iter()
                .zip(name.chars())
                .all(|(&a, b)| a == b || any_case && a.eq_ignore_ascii_case(&b));
        same && match at.get(len) {
            Some(&c) if len == 0 => c == '>',
            Some(&c) => !in_name(c),
            None => false,
        }
    };
    let mut i = 0;
    while i < text.len() {
        let rest = &text[i..];
        i += 1;
        if rest[0] != '<' {
            continue;
        }
        if rest.starts_with(&['<', '!', '-', '-']) {
            i += find(rest, "-->").unwrap_or(rest.len());
        } else if rest.get(1) == Some(&'/') {
            if named(&rest[2..]) {
                each(true);
            }
        } else if named(&rest[1..])
            && matches!(
                tag_end(&rest[1 + len..], kind),
                End::Closed { empty: false }
            )
        {
            each(false);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The closing tag for `>` typed at `|`.
    fn close(lang: Lang, marked: &str) -> Option<String> {
        let at = marked.chars().position(|c| c == '|').unwrap();
        closing_tag(&Rope::from_str(&marked.replacen('|', "", 1)), at, lang).map(|c| c.1)
    }

    fn check(lang: Lang, cases: &[(&str, &str)]) {
        for &(marked, tag) in cases {
            let want = (!tag.is_empty()).then(|| tag.to_owned());
            assert_eq!(close(lang, marked), want, "{lang:?} {marked}");
        }
    }

    #[test]
    fn html_tags_close_by_name() {
        check(
            Lang::Html,
            &[
                ("<div|", "</div>"),
                ("<DIV|", "</DIV>"),
                ("<my-item class=\"a > b\" hidden |", "</my-item>"),
                ("<a\n  href='x'\n|", "</a>"),
                ("<button @click=\"go\" :x=\"1\" (y)=\"z\"|", "</button>"),
                ("<p>a <b|</p>", "</b>"),
                ("<script|", "</script>"),
                // Nothing to close.
                ("<br|", ""),
                ("<INPUT type=text|", ""),
                ("<div /|", ""),
                ("</div|", ""),
                ("<!DOCTYPE html|", ""),
                ("<!-- <b|", ""),
                ("<div title=\"a|", ""),
                ("a |", ""),
                ("<div> a |", ""),
                ("a < b |", ""),
                ("|", ""),
                // Code in the page.
                ("<script>if (a <b |", ""),
                ("<STYLE>a <b|", ""),
                ("<script>x</script><b|", "</b>"),
            ],
        );
    }

    #[test]
    fn a_tag_that_is_closed_already_is_left() {
        check(
            Lang::Html,
            &[
                ("<div|</div>", ""),
                ("<div| <p>x</p>\n</div>", ""),
                ("<div| <div>x</div>\n</DIV>", ""),
                // That one closes the tag around it.
                ("<div><div|</div>", "</div>"),
                ("<div>\n<div>a</div>\n<div|\n</div>", "</div>"),
                ("<div><div|</div></div>", ""),
                ("<div|<div/></div>", ""),
                ("<div|<!-- </div> -->", "</div>"),
                ("<b|</body>", "</b>"),
            ],
        );
    }

    #[test]
    fn xml_names_are_taken_as_they_are() {
        check(
            Lang::Xml,
            &[
                ("<link|", "</link>"),
                ("<svg:path d='M0'|", "</svg:path>"),
                ("<nimi_ä.1|", "</nimi_ä.1>"),
                ("<A|</a>", "</A>"),
                ("<?xml version=\"1.0\"?|", ""),
                ("<![CDATA[ <b|", ""),
                ("<a><![CDATA[ x ]]><b|</a>", "</b>"),
            ],
        );
    }

    #[test]
    fn jsx_is_told_from_comparisons_and_type_arguments() {
        for lang in [Lang::JavaScript, Lang::Tsx] {
            check(
                lang,
                &[
                    ("return <div|", "</div>"),
                    ("x = <Input|", "</Input>"),
                    (
                        "(<Menu.Item key=\"a\" {...rest} on={() => a > b}|",
                        "</Menu.Item>",
                    ),
                    ("<A x={<B|", "</B>"),
                    ("<A x={<B/>}|", "</A>"),
                    ("<A x={\"}\"}|", "</A>"),
                    ("x = <|", "</>"),
                    // Not a tag.
                    ("<A x={() =|", ""),
                    ("<A x={a |", ""),
                    ("Array<string|", ""),
                    ("f<T|", ""),
                    ("a[0]<b |", ""),
                    ("if (a <b && c |", ""),
                    ("(<T,|", ""),
                    ("= <T extends X|", ""),
                    ("() =|", ""),
                    ("a <|", ""),
                    ("a<|", ""),
                    ("<div /|", ""),
                ],
            );
        }
        check(Lang::TypeScript, &[("x = <div|", "")]);
        check(Lang::Markdown, &[("<div|", "")]);
    }

    #[test]
    fn php_closes_tags_outside_its_code_only() {
        check(
            Lang::Php,
            &[
                ("<div|", "</div>"),
                ("<br|", ""),
                ("<?php echo 1; ?>\n<p class=\"<?= $a > 1 ?>\"|", "</p>"),
                ("<p <?= $a ?>|", "</p>"),
                ("<?php if ($a <b |", ""),
                ("<p <?= $a-|", ""),
                ("<?php $x-|", ""),
                ("<?php ?|", ""),
            ],
        );
    }

    #[test]
    fn a_long_text_is_read_in_part() {
        let far = format!("<div {} |", "a ".repeat(50_000));
        assert_eq!(close(Lang::Html, &far), None);
        let text = format!(
            "{}<b|{}",
            "<b>x</b>\n".repeat(50_000),
            "<b>x</b>\n".repeat(50_000)
        );
        assert_eq!(close(Lang::Html, &text).as_deref(), Some("</b>"));
    }

    #[test]
    #[ignore = "a measurement"]
    fn cost_of_a_tag() {
        let row = "<li class=\"a\"><b>x</b> text</li>\n".repeat(20_000);
        let text = format!("{row}<li{row}");
        let rope = Rope::from_str(&text);
        let at = row.chars().count() + 3;
        for lang in [Lang::Html, Lang::Tsx, Lang::Php] {
            let t = std::time::Instant::now();
            for _ in 0..200 {
                std::hint::black_box(closing_tag(&rope, at, lang));
            }
            println!("{lang:?}: {:?} a tag", t.elapsed() / 200);
        }
    }
}
