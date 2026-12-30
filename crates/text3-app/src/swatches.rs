//! Colour values in the text of a line (#1158), for the bar the editor
//! draws under each. Only where a colour is likely: a value of a style
//! sheet or of an attribute, or a whole string.

use std::ops::Range;

use text3_language::{Lang, Style};

/// Whether colours are looked for in files of `lang`.
pub fn in_language(lang: Lang) -> bool {
    use Lang::*;
    matches!(
        lang,
        Css | Html | Xml | Json | Toml | Yaml | JavaScript | TypeScript | Tsx
    )
}

/// How far beside a value the text it stands in is read.
pub const BESIDE: usize = 200;

/// Red, green, blue and how opaque.
pub type Rgba = [u8; 4];

/// The colour values in `text`, a line or a part of one: where each is in
/// chars, and its colour. `style` tells how a char is highlighted.
pub fn find(
    text: &[char],
    lang: Lang,
    style: impl Fn(usize) -> Option<Style>,
) -> Vec<(Range<usize>, Rgba)> {
    let mut found = Vec::new();
    let mut i = 0;
    while i < text.len() {
        let value = match text[i] {
            '#' => hex(text, i),
            'r' | 'R' | 'h' | 'H' => function(text, i),
            _ => None,
        };
        // `my-rgb(…)`, `a#abc` and `&#123;` are something else.
        let joined = |c: &char| is_word(*c) || matches!(c, '-' | '&' | '#' | '.' | '$');
        let value = value.filter(|_| !text[..i].last().is_some_and(joined));
        let place = value.and_then(|(end, _)| {
            let from = i.saturating_sub(BESIDE);
            let near = &text[from..(end + BESIDE).min(text.len())];
            place(near, i - from..end - from, lang, style(i))
        });
        match value.zip(place) {
            Some(((end, [a, r, g, b]), Place::OpacityFirst)) if matches!(end - i, 5 | 9) => {
                found.push((i..end, [r, g, b, a]));
                i = end;
            }
            Some(((end, color), _)) => {
                found.push((i..end, color));
                i = end;
            }
            None => i += 1,
        }
    }
    found
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// `#rgb`, `#rgba`, `#rrggbb` or `#rrggbbaa` at `at`, and where it ends.
fn hex(text: &[char], at: usize) -> Option<(usize, Rgba)> {
    let digits: Vec<u8> = text[at + 1..]
        .iter()
        .take(9)
        .map_while(|c| c.to_digit(16).map(|d| d as u8))
        .collect();
    let end = at + 1 + digits.len();
    if text.get(end).is_some_and(|c| is_word(*c) || *c == '-') {
        return None;
    }
    let mut color = [0, 0, 0, 255];
    let size = match digits.len() {
        3 | 4 => 1,
        6 | 8 => 2,
        _ => return None,
    };
    for (to, d) in color.iter_mut().zip(digits.chunks(size)) {
        *to = d[0] * 16 + d[size - 1];
    }
    Some((end, color))
}

/// `rgb(…)`, `rgba(…)`, `hsl(…)` or `hsla(…)` with numbers at `at`, and
/// where it ends.
fn function(text: &[char], at: usize) -> Option<(usize, Rgba)> {
    let name: String = text[at..]
        .iter()
        .take_while(|c| **c != '(')
        .take(5)
        .collect();
    let rgb = match name.to_ascii_lowercase().as_str() {
        "rgb" | "rgba" => true,
        "hsl" | "hsla" => false,
        _ => return None,
    };
    let from = at + name.len() + 1;
    let len = text.get(from..)?.iter().take(80).position(|&c| c == ')')?;
    let inside: String = text[from..from + len].iter().collect();
    let parts: Vec<&str> = inside
        .split(|c: char| c.is_whitespace() || matches!(c, ',' | '/'))
        .filter(|p| !p.is_empty())
        .collect();
    if !matches!(parts.len(), 3 | 4) {
        return None;
    }
    // A number, and whether it is a percentage.
    let number = |part: &str| {
        let (digits, percent) = part.strip_suffix('%').map_or((part, false), |d| (d, true));
        let n: f32 = digits.parse().ok()?;
        n.is_finite().then_some((n, percent))
    };
    let byte = |share: f32| (share.clamp(0.0, 1.0) * 255.0).round() as u8;
    let mut color = [0, 0, 0, 255];
    if let Some(alpha) = parts.get(3) {
        let (n, percent) = number(alpha)?;
        color[3] = byte(if percent { n / 100.0 } else { n });
    }
    if rgb {
        for (to, part) in color.iter_mut().zip(&parts[..3]) {
            let (n, percent) = number(part)?;
            *to = byte(n / if percent { 100.0 } else { 255.0 });
        }
    } else {
        let (hue, percent) = number(parts[0].strip_suffix("deg").unwrap_or(parts[0]))?;
        if percent {
            return None;
        }
        let share = |part| Some((number(part)?.0 / 100.0).clamp(0.0, 1.0));
        let (s, l) = (share(parts[1])?, share(parts[2])?);
        // The formula of the CSS Color specification.
        for (to, n) in color.iter_mut().zip([0.0, 8.0, 4.0]) {
            let k = (n + hue.rem_euclid(360.0) / 30.0) % 12.0;
            let part = (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0);
            *to = byte(l - s * l.min(1.0 - l) * part);
        }
    }
    Some((from + len + 1, color))
}

/// Where a colour stands.
#[derive(Clone, Copy)]
enum Place {
    /// `#rrggbbaa`, as in style sheets.
    Usual,
    /// `#aarrggbb`, as in Android's and XAML's files.
    OpacityFirst,
}

/// Whether the value at `at` stands where `lang` has colours, and which.
fn place(text: &[char], at: Range<usize>, lang: Lang, highlight: Option<Style>) -> Option<Place> {
    if highlight == Some(Style::Comment) {
        return None;
    }
    let before = &text[..at.start];
    let (prev, next) = (before.last().copied(), text.get(at.end).copied());
    let quoted = |c: char| matches!(c, '"' | '\'' | '`');
    let usual = |yes: bool| yes.then_some(Place::Usual);
    match lang {
        Lang::Css => usual(style_value(text, at, 0)),
        Lang::Html | Lang::Xml => {
            if let Some((quote, name)) = attribute(before) {
                if name == "style" {
                    return usual(style_value(text, at, quote + 1));
                }
                // `android:tint`, and `Background` in XAML.
                let named = name.contains(':') || name.starts_with(char::is_uppercase);
                let name = name.rsplit(':').next()?.to_ascii_lowercase();
                let known = ["fill", "stroke", "content", "value", "values", "from", "to"];
                let ends = ["color", "background", "foreground", "tint", "brush"];
                if !known.contains(&name.as_str()) && !ends.iter().any(|e| name.ends_with(e)) {
                    return None;
                }
                return Some(if lang == Lang::Xml && named {
                    Place::OpacityFirst
                } else {
                    Place::Usual
                });
            }
            if lang == Lang::Xml {
                // `<color name="a">#abc</color>`
                return (prev == Some('>') && next == Some('<')).then_some(Place::OpacityFirst);
            }
            // Text has no highlighting, a style sheet has.
            usual(highlight.is_some() && style_value(text, at, 0))
        }
        Lang::Json | Lang::Toml | Lang::Yaml => usual(prev.is_some_and(quoted) && prev == next),
        _ => usual(highlight == Some(Style::String) && in_string(text, at)),
    }
}

/// Whether the value at `at` in a string of a script is a colour: all of
/// the string or a part as in a style sheet, not a selector or `#123` in a
/// sentence.
fn in_string(text: &[char], at: Range<usize>) -> bool {
    if text[at.start] != '#' {
        return true;
    }
    let before = &text[..at.start];
    let quote = before.iter().rposition(|c| matches!(c, '"' | '\'' | '`'));
    let Some(quote) = quote else {
        // The string started on a line above.
        return style_value(text, at, 0);
    };
    let inside: String = before[quote + 1..].iter().collect();
    let inside = inside.trim_end();
    let last = inside.rsplit([' ', '(', ',']).next().unwrap_or_default();
    let line = ["solid", "dashed", "dotted", "double"].contains(&last);
    let mut after = text[at.end..].iter().skip_while(|c| c.is_whitespace());
    if inside.is_empty() {
        let sentence = after.next().is_some_and(|c| c.is_alphabetic());
        !sentence && !names_an_element(&before[..quote])
    } else {
        // `0 1px #abc`, `1px solid #abc`, `a(#abc, #def`, `color: #abc`.
        let size = last.starts_with(|c: char| c.is_ascii_digit() || c == '#');
        line || size || inside.ends_with([':', ',', '('])
    }
}

/// The attribute whose value `before` ends in: where its quote is, and its
/// name.
fn attribute(before: &[char]) -> Option<(usize, String)> {
    let quote = before.iter().rposition(|c| matches!(c, '"' | '\''))?;
    let (name, equals) = word_before(&before[..quote]);
    (equals == Some('=')).then_some((quote, name))
}

/// The last sign of `text`, spaces aside, and the word before it.
fn word_before(text: &[char]) -> (String, Option<char>) {
    let mut back = text.iter().rev().skip_while(|c| c.is_whitespace());
    let sign = back.next().copied();
    let word: Vec<char> = back
        .skip_while(|c| c.is_whitespace())
        .take_while(|c| is_word(**c) || matches!(c, '-' | ':' | '$'))
        .copied()
        .collect();
    (word.into_iter().rev().collect(), sign)
}

/// Whether the string after `before` is a selector or the name of an
/// element: `$("#add")`, `href="#bad"`.
fn names_an_element(before: &[char]) -> bool {
    let (mut word, sign) = word_before(before);
    if sign == Some('(')
        && word.is_empty()
        && let Some(open) = before.iter().rposition(|&c| c == '<')
    {
        // `querySelector<HTMLElement>(`
        word = word_before(&[&before[..open], &['(']].concat()).0;
    }
    match sign {
        Some('(') => matches!(
            word.as_str(),
            "$" | "$$"
                | "jQuery"
                | "querySelector"
                | "querySelectorAll"
                | "closest"
                | "matches"
                | "find"
                | "get"
                | "click"
                | "locator"
                | "waitForSelector"
        ),
        Some('=') => matches!(word.as_str(), "href" | "id" | "to" | "htmlFor" | "hash"),
        _ => false,
    }
}

/// Whether the value at `at` is in a value of a style sheet that starts at
/// `from`: after a colon, not in a selector or a `url(…)`.
fn style_value(text: &[char], at: Range<usize>, from: usize) -> bool {
    if text[at.start] != '#' {
        return true;
    }
    let ends = |c: &char| matches!(c, '{' | ';' | '}');
    let before = &text[from..at.start];
    let before = &before[before.iter().rposition(ends).map_or(0, |i| i + 1)..];
    let open = before.iter().rposition(|c| matches!(c, '(' | ')'));
    let url = open.is_some_and(|i| before[i] == '(' && word_before(&before[..=i]).0 == "url");
    let mut after = text[at.end..].iter();
    // A list of selectors may go on in the next line: `a:hover #add,`.
    let selector = match after.clone().find(|c| ends(c)) {
        Some(c) => *c == '{',
        None => {
            let pseudo = before.iter().skip_while(|c| **c != ':').nth(1);
            after.rfind(|c| !c.is_whitespace()) == Some(&',')
                && pseudo.is_some_and(|c| c.is_alphabetic() || *c == ':')
        }
    };
    before.contains(&':') && !url && !selector
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The values found, with their colours as `rrggbbaa`.
    fn found(lang: Lang, line: &str) -> Vec<String> {
        let spans = text3_language::Highlighter::new()
            .highlight(lang, line.as_bytes(), None)
            .unwrap();
        let spans = text3_app::syntax::to_char_spans(line, &spans);
        let style = |i: usize| {
            let at = spans.iter().find(|s| s.range.contains(&(i as u32)));
            at.map(|s| s.style)
        };
        let text: Vec<char> = line.chars().collect();
        find(&text, lang, style)
            .into_iter()
            .map(|(r, [r8, g, b, a])| {
                let value: String = text[r].iter().collect();
                format!("{value} {r8:02x}{g:02x}{b:02x}{a:02x}")
            })
            .collect()
    }

    fn check(lang: Lang, cases: &[(&str, &[&str])]) {
        for (line, want) in cases {
            assert_eq!(found(lang, line), *want, "{lang:?} {line}");
        }
    }

    #[test]
    fn style_sheets_have_colours_as_values() {
        check(
            Lang::Css,
            &[
                ("a { color: #fff; }", &["#fff ffffffff"]),
                ("a{color:#1a2B3c}", &["#1a2B3c 1a2b3cff"]),
                (
                    "a { color: #f008; border: 1px solid #00ff0080 }",
                    &["#f008 ff000088", "#00ff0080 00ff0080"],
                ),
                ("  --main: rgb(255, 0, 10);", &["rgb(255, 0, 10) ff000aff"]),
                (
                    "  color: rgb(100% 0% 0% / 50%);",
                    &["rgb(100% 0% 0% / 50%) ff000080"],
                ),
                ("  color: rgba(1,2,3,.5);", &["rgba(1,2,3,.5) 01020380"]),
                (
                    "  color: hsl(120, 100%, 50%);",
                    &["hsl(120, 100%, 50%) 00ff00ff"],
                ),
                (
                    "  color: hsla(240deg 100% 50% / 1);",
                    &["hsla(240deg 100% 50% / 1) 0000ffff"],
                ),
                (
                    "  background: linear-gradient(#000, #fff 50%);",
                    &["#000 000000ff", "#fff ffffffff"],
                ),
                // No colours.
                ("#add { x: y }", &[]),
                ("a:hover #bad, #add {", &[]),
                ("a { color: #ffff0 }", &[]),
                ("a { color: #ggg }", &[]),
                ("a { mask: url(#abc) }", &[]),
                ("a { color: rgb(var(--x), 1, 2) }", &[]),
                ("a { color: rgb(1, 2) }", &[]),
                ("a { color: rgb(1, 2, 3", &[]),
                ("a { color: red; b: var(--c) }", &[]),
                ("  x: my-rgb(1, 2, 3);", &[]),
                ("a:hover #add,", &[]),
                ("  color: rgb(1,\t2,\t3);", &["rgb(1,\t2,\t3) 010203ff"]),
                ("  background: linear-gradient(#abc,", &["#abc aabbccff"]),
                ("/* see: #123 */", &[]),
            ],
        );
    }

    #[test]
    fn markup_has_them_in_attributes_and_style_sheets() {
        for lang in [Lang::Html, Lang::Xml] {
            check(
                lang,
                &[
                    (
                        "<path fill=\"#abc\" stroke='#123456'/>",
                        &["#abc aabbccff", "#123456 123456ff"],
                    ),
                    (
                        "<p style=\"color: #abc; x: url(#abc)\"></p>",
                        &["#abc aabbccff"],
                    ),
                    (
                        "<stop stop-color=\"rgb(1,2,3)\"/>",
                        &["rgb(1,2,3) 010203ff"],
                    ),
                    ("<a href=\"#bad\" id=\"#abc\">b</a>", &[]),
                    ("<p>Issue: #123, rgb(1,2,3)</p>", &[]),
                    ("<use xlink:href=\"#abc\"/>", &[]),
                ],
            );
        }
        check(
            Lang::Html,
            &[("<style>a { color: #abc }</style>", &["#abc aabbccff"])],
        );
        check(
            Lang::Xml,
            &[("<color name=\"a\">#FF0000</color>", &["#FF0000 ff0000ff"])],
        );
    }

    #[test]
    fn android_and_xaml_write_the_opacity_first() {
        check(
            Lang::Xml,
            &[
                (
                    "<color name=\"a\">#80FF0000</color>",
                    &["#80FF0000 ff000080"],
                ),
                ("<View android:background=\"#8f00\"/>", &["#8f00 ff000088"]),
                (
                    "<View app:tint=\"#FF000000\" a=\"#abc\"/>",
                    &["#FF000000 000000ff"],
                ),
                ("<Grid Background=\"#80FF0000\"/>", &["#80FF0000 ff000080"]),
                ("<rect fill=\"#ff000080\"/>", &["#ff000080 ff000080"]),
                ("<rect style=\"fill: #ff000080\"/>", &["#ff000080 ff000080"]),
            ],
        );
        check(
            Lang::Html,
            &[("<p bgcolor=\"#f008\"></p>", &["#f008 ff000088"])],
        );
    }

    #[test]
    fn a_long_line_of_values_is_read_in_a_moment() {
        let line: Vec<char> = "#abc ".repeat(40_000).chars().collect();
        let t = std::time::Instant::now();
        find(&line, Lang::Css, |_| None);
        // Each value looks a little to its sides only; the whole line for
        // each of them would take minutes here.
        assert!(t.elapsed().as_secs() < 5, "{:?}", t.elapsed());
    }

    #[test]
    fn data_files_have_them_as_whole_strings() {
        check(
            Lang::Json,
            &[
                (
                    "{\"a\": \"#abc\", \"b\": \"rgb(1, 2, 3)\"}",
                    &["#abc aabbccff", "rgb(1, 2, 3) 010203ff"],
                ),
                ("{\"a\": \"see #abc\", \"b\": \"#abc!\"}", &[]),
            ],
        );
        check(
            Lang::Toml,
            &[("a = '#abcdef'  # \"#abc", &["#abcdef abcdefff"])],
        );
        check(
            Lang::Yaml,
            &[("a: \"#abc\"", &["#abc aabbccff"]), ("a: #abc", &[])],
        );
    }

    #[test]
    fn scripts_have_them_in_strings_that_are_no_selectors() {
        for lang in [Lang::JavaScript, Lang::TypeScript, Lang::Tsx] {
            check(
                lang,
                &[
                    (
                        "const a = \"#abc\", b = '1px solid #123456';",
                        &["#abc aabbccff", "#123456 123456ff"],
                    ),
                    ("f(`rgb(1, 2, 3)`)", &["rgb(1, 2, 3) 010203ff"]),
                    ("x = rgb(1, 2, 3); this.#abc = 1;", &[]),
                    (
                        "cy.get('#add').click(\"#bad\"); location.hash = '#abc'",
                        &[],
                    ),
                    ("log('fixed #123'); s = '#123 is done';", &[]),
                    (
                        "a = '0 1px #000, 0 0 rgb(1,2,3)';",
                        &["#000 000000ff", "rgb(1,2,3) 010203ff"],
                    ),
                    (
                        "a = `color: #333; background: #444`;",
                        &["#333 333333ff", "#444 444444ff"],
                    ),
                    ("fill('#abc')", &["#abc aabbccff"]),
                    ("$('#add'); d.querySelector(\"#bad\"); // '#abc'", &[]),
                ],
            );
        }
        check(
            Lang::TypeScript,
            &[("d.querySelector<HTMLElement>(\"#add\");", &[])],
        );
        check(
            Lang::Tsx,
            &[
                ("x = <a href=\"#bad\" color=\"#abc\"/>;", &["#abc aabbccff"]),
                ("x = <a style={{ color: \"#abc\" }}/>;", &["#abc aabbccff"]),
            ],
        );
    }

    #[test]
    fn lines_without_a_colour_and_other_text_are_harmless() {
        for lang in Lang::ALL.into_iter().filter(|l| in_language(*l)) {
            for line in [
                "",
                "#",
                "ä: #",
                "rgb",
                "rgb(",
                "\"#",
                "x: #é00;",
                "hsl(1e999,1%,1%)",
            ] {
                let _ = found(lang, line);
            }
        }
        assert!(!in_language(Lang::Markdown) && !in_language(Lang::Python));
    }

    #[test]
    #[ignore = "a measurement"]
    fn cost_of_a_view() {
        let dense = "  border: 1px solid #1a2b3c; background: linear-gradient(rgb(1, 2, 3), #fff);";
        let plain = "    let shown = highlights.iter().map(|h| h.start).collect::<Vec<_>>();     ";
        for (name, line) in [("dense", dense), ("plain", plain)] {
            let line: Vec<char> = line.chars().collect();
            let t = std::time::Instant::now();
            for _ in 0..60 * 200 {
                std::hint::black_box(find(&line, Lang::Css, |_| None));
            }
            println!("{name}: {:?} for 60 lines", t.elapsed() / 200);
        }
    }
}
