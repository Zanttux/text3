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
    Tsx,
}

impl Kind {
    fn jsx(self) -> bool {
        matches!(self, Self::Jsx | Self::Tsx)
    }

    fn any_case(self) -> bool {
        matches!(self, Self::Html | Self::Php)
    }
}

/// How a tag goes on after its name.
#[derive(PartialEq, Eq)]
enum End {
    /// The text ends inside it, where `>` would end it.
    Open,
    /// At the `>` at `at`; `empty` for a `/>`, which has no content.
    Closed { empty: bool, at: usize },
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
        Lang::JavaScript => Kind::Jsx,
        Lang::Tsx => Kind::Tsx,
        _ => return None,
    };
    let from = at.saturating_sub(TAG);
    let text: Vec<char> = rope.slice(from..at).chars().collect();
    let starts = (0..text.len()).rev().filter(|&i| text[i] == '<');
    let (open, name) = starts
        .take(TRIES)
        .find_map(|i| Some((i, open_tag(&text, i, kind)?)))?;
    let open = from + open;
    // `<BR>` is `<br>`, but `<Link>` is a component (a Vue file, #1172).
    let capitals = !name.contains(|c: char| c.is_ascii_lowercase());
    let any_case = kind.any_case() && capitals;
    let void = |v: &str| name == v || any_case && name.eq_ignore_ascii_case(v);
    if kind != Kind::Xml && VOID.iter().any(|v| void(v)) {
        return None;
    }
    let before = rope.slice(open.saturating_sub(AROUND)..open);
    let before: Vec<char> = before.chars().collect();
    let after = rope.slice(at..(at + AROUND).min(rope.len_chars()));
    let after: Vec<char> = after.chars().collect();
    // How many of that name are open here, and how many end after it.
    let mut opened = 0usize;
    let markup = tags(&before, &name, kind, |closing| {
        opened = if closing {
            opened.saturating_sub(1)
        } else {
            opened + 1
        };
    });
    let (mut inner, mut ended) = (0usize, 0usize);
    tags(&after, &name, kind, |closing| match (closing, inner) {
        (false, _) => inner += 1,
        (true, 0) => ended += 1,
        (true, _) => inner -= 1,
    });
    (markup && ended <= opened).then(|| (open, format!("</{name}>")))
}

/// The name of the tag that starts at `i` and that a `>` at the end of
/// `text` would end; empty for the fragment `<>` of JSX.
fn open_tag(text: &[char], i: usize, kind: Kind) -> Option<String> {
    let name: String = text[i + 1..].iter().take_while(|c| in_name(**c)).collect();
    let rest = &text[i + 1 + name.chars().count()..];
    if kind.jsx() {
        if text[..i].last().is_some_and(is_operand) || kind == Kind::Tsx && in_type(text, i, &name)
        {
            return None;
        }
        if name.is_empty() {
            let before: String = text[i.saturating_sub(100)..i].iter().collect();
            let before = before.trim_end();
            let value = before.ends_with("return")
                || !before.chars().last().is_some_and(|c| is_operand(&c));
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

/// Before a `<`: `f<T`, `a[0]<b` are type arguments or a comparison.
fn is_operand(c: &char) -> bool {
    c.is_alphanumeric() || matches!(c, '_' | '$' | ')' | ']')
}

/// Whether the `<name` at `i` is the parameter of a type: named with one
/// capital letter, or on the line of a `type` or an `interface`.
fn in_type(text: &[char], i: usize, name: &str) -> bool {
    let line = text[..i]
        .iter()
        .rposition(|&c| c == '\n')
        .map_or(0, |n| n + 1);
    let line: String = text[line..i].iter().take(200).collect();
    let mut words = line
        .split_whitespace()
        .skip_while(|w| matches!(*w, "export" | "declare"));
    let mut letters = name.chars();
    letters.next().is_some_and(char::is_uppercase) && letters.next().is_none()
        || matches!(words.next(), Some("type" | "interface"))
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
    // In a value without quotes a `/` is part of it.
    let mut value = false;
    while let Some(&c) = text.get(i) {
        let end = match c {
            '>' => {
                let empty = last == '/' && !value;
                return End::Closed { empty, at: i };
            }
            '"' | '\'' => text[i + 1..]
                .iter()
                .position(|&q| q == c)
                .map(|n| i + n + 1),
            '{' if kind.jsx() => braces_end(text, i),
            '<' if kind == Kind::Php && text.get(i + 1) == Some(&'?') => {
                find(&text[i..], "?>").map(|n| i + n + 1)
            }
            '<' => None,
            // A name, or `=` before a value in quotes or braces.
            _ if kind.jsx() && !c.is_whitespace() => {
                let part = in_name(c) && last != '=' || matches!(c, '$' | '=' | '/');
                part.then_some(i)
            }
            _ => Some(i),
        };
        let Some(end) = end else {
            return End::Not;
        };
        if c.is_whitespace() {
            value = false;
        } else {
            value |= last == '=' && end == i;
            last = c;
        }
        i = end + 1;
    }
    if last == '/' && !value || kind.jsx() && last == '=' {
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

/// Reads the markup `text` and calls `each` for every tag called `name`,
/// with whether it is a closing one. Tags without content are left out, and
/// those in comments, scripts, style sheets, PHP code and character data.
/// Returns whether the text ends outside of all these. In JSX the
/// highlighting tells comments and strings.
fn tags(text: &[char], name: &str, kind: Kind, mut each: impl FnMut(bool)) -> bool {
    let len = name.chars().count();
    let named = |at: &[char]| {
        starts_with(at, name, kind.any_case())
            && match at.get(len) {
                Some(&c) if len == 0 => c == '>',
                Some(&c) => !in_name(c),
                None => false,
            }
    };
    let regions: &[(&str, &str)] = match kind {
        Kind::Html => &[("<!--", "-->")],
        Kind::Php => &[("<?", "?>"), ("<!--", "-->")],
        Kind::Xml => &[("<!--", "-->"), ("<![CDATA[", "]]>")],
        Kind::Jsx | Kind::Tsx => &[],
    };
    let mut i = 0;
    while i < text.len() {
        let rest = &text[i..];
        if rest[0] != '<' {
            i += 1;
            continue;
        }
        if let Some((open, close)) = regions.iter().find(|r| starts_with(rest, r.0, false)) {
            let Some(end) = find(&rest[open.len()..], close) else {
                return false;
            };
            i += open.len() + end + close.len();
            continue;
        }
        if rest.get(1) == Some(&'/') {
            if named(&rest[2..]) {
                each(true);
            }
            i += 2;
            continue;
        }
        let own = rest[1..].iter().take_while(|c| in_name(**c)).count();
        let type_argument = kind.jsx() && text[..i].last().is_some_and(is_operand);
        i += 1;
        if type_argument || own == 0 && len > 0 {
            continue;
        }
        let End::Closed { empty, at } = tag_end(&rest[1 + own..], kind) else {
            continue;
        };
        if !empty && named(&rest[1..]) {
            each(false);
        }
        // On after the tag; an element may be in the braces of a JSX one.
        if !kind.jsx() {
            i += own + at + 1;
        }
        let raw = ["script", "style"]
            .into_iter()
            .find(|raw| kind.any_case() && own == raw.len() && starts_with(&rest[1..], raw, true));
        if let Some(raw) = raw.filter(|_| !empty) {
            let closing = format!("</{raw}");
            let end = (i..text.len()).find(|&k| starts_with(&text[k..], &closing, true));
            let Some(end) = end else {
                return false;
            };
            i = end;
        }
    }
    true
}

fn starts_with(text: &[char], what: &str, any_case: bool) -> bool {
    let mut at = text.iter();
    what.chars().all(|b| {
        at.next()
            .is_some_and(|a| *a == b || any_case && a.eq_ignore_ascii_case(&b))
    })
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
                // Only a tag starts it, not a comment or a value.
                ("<!-- load <script> later -->\n<div|", "</div>"),
                ("<a title=\"<script>\"></a><div|", "</div>"),
                ("<div title=\"<!--\"><b|", "</b>"),
                ("<scripts><b|", "</b>"),
                ("<script src='a'></script><style>a</style><b|", "</b>"),
                ("<a href=/path/|", "</a>"),
                ("<a hidden/|", ""),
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
                    ("<Ab x={<Bc|", "</Bc>"),
                    ("<Ab x={<Bc/>}|", "</Ab>"),
                    ("<Ab x={\"}\"}|", "</Ab>"),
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
        // A type argument is no tag that is open.
        check(
            Lang::Tsx,
            &[
                ("const x: Array<Item> = [];\nreturn <Item|</Item>;", ""),
                ("<br|", ""),
                ("<Link|", "</Link>"),
                // Type parameters.
                ("type F = <T|(a: T) => T;", ""),
                ("{ <T|(a: T): T }", ""),
                ("x: Foo <T|", ""),
                ("export type F = <Item|", ""),
                ("  interface F { <Item|", ""),
            ],
        );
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
