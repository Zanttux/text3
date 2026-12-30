//! Case styles for names and headings (#1134): `total price` as Title
//! Case, camelCase, PascalCase, snake_case, kebab-case or CONSTANT_CASE.
//!
//! A name is a run of words with spaces, `_` or `-` (one kind at a time)
//! between them. Words
//! also part inside a run: before a capital after a small letter or digit
//! (`totalPrice2Pay` is total, Price2, Pay) and before the last capital of
//! several when a small letter follows (`HTTPServer` is HTTP, Server).
//! Everything else stays: line breaks, indentation, punctuation, and
//! spaces, `_` and `-` that are not between two words. The mappings are
//! Unicode's own, the same in every language.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Style {
    Title,
    Camel,
    Pascal,
    Snake,
    Kebab,
    Constant,
}

impl Style {
    pub const ALL: [Self; 6] = [
        Self::Title,
        Self::Camel,
        Self::Pascal,
        Self::Snake,
        Self::Kebab,
        Self::Constant,
    ];
}

fn is_mark(c: char) -> bool {
    matches!(c, '\u{300}'..='\u{36F}' | '\u{1AB0}'..='\u{1AFF}' | '\u{1DC0}'..='\u{1DFF}'
        | '\u{20D0}'..='\u{20FF}' | '\u{FE20}'..='\u{FE2F}')
}

fn in_word(c: char) -> bool {
    c.is_alphanumeric() || is_mark(c)
}

fn is_separator(c: char) -> bool {
    matches!(c, ' ' | '_' | '-')
}

/// `text` with every name in it in `style`.
pub fn convert(text: &str, style: Style) -> String {
    if style == Style::Title {
        return title(text);
    }
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find(in_word) {
        out.push_str(&rest[..start]);
        rest = &rest[start..];
        let mut words = Vec::new();
        loop {
            let end = rest.find(|c| !in_word(c)).unwrap_or(rest.len());
            split_run(&rest[..end], &mut words);
            rest = &rest[end..];
            // One kind only: ` --` and ` - ` part names.
            let next = match rest.chars().next().filter(|c| is_separator(*c)) {
                Some(c) => rest.trim_start_matches(c),
                None => rest,
            };
            if next.len() == rest.len() || !next.starts_with(in_word) {
                break;
            }
            rest = next;
        }
        for (i, w) in words.iter().enumerate() {
            match style {
                Style::Snake | Style::Constant if i > 0 => out.push('_'),
                Style::Kebab if i > 0 => out.push('-'),
                _ => {}
            }
            match style {
                Style::Constant => out.push_str(&w.to_uppercase()),
                Style::Pascal => capitalize(w, &mut out),
                Style::Camel if i > 0 => capitalize(w, &mut out),
                _ => out.push_str(&w.to_lowercase()),
            }
        }
    }
    out.push_str(rest);
    out
}

/// The words of a run without separators.
fn split_run<'a>(run: &'a str, words: &mut Vec<&'a str>) {
    // Marks belong to the letter before them.
    let letters: Vec<(usize, char)> = run.char_indices().filter(|(_, c)| !is_mark(*c)).collect();
    let mut start = 0;
    for i in 1..letters.len() {
        let (before, (at, c)) = (letters[i - 1].1, letters[i]);
        let small_follows = letters.get(i + 1).is_some_and(|(_, n)| n.is_lowercase());
        if c.is_uppercase() && (!before.is_uppercase() || small_follows) {
            words.push(&run[start..at]);
            start = at;
        }
    }
    words.push(&run[start..]);
}

/// The first letter capital, the others small. A capital that is there
/// stays as it is written.
fn capitalize(word: &str, out: &mut String) {
    let Some(first) = word.chars().next() else {
        return;
    };
    let small = word.to_lowercase();
    let first_small: String = first.to_lowercase().collect();
    // The whole word is made small at once: a final Σ depends on it.
    let tail = small.strip_prefix(&first_small).unwrap_or("");
    let mut upper = first.to_uppercase();
    match upper.next() {
        // ß is SS: Ss at the start of a word.
        Some(u) if !first.is_uppercase() => {
            out.push(u);
            out.extend(upper.flat_map(char::to_lowercase));
        }
        _ => out.push(first),
    }
    out.push_str(tail);
}

/// Each word with a capital; what is between the words stays. An
/// apostrophe between letters is part of the word.
fn title(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find(in_word) {
        out.push_str(&rest[..start]);
        rest = &rest[start..];
        let mut end = 0;
        let mut chars = rest.char_indices().peekable();
        while let Some((at, c)) = chars.next() {
            let inside = matches!(c, '\'' | '\u{2019}')
                && chars.peek().is_some_and(|(_, n)| n.is_alphabetic());
            if !in_word(c) && !inside {
                break;
            }
            end = at + c.len_utf8();
        }
        capitalize(&rest[..end], &mut out);
        rest = &rest[end..];
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all(text: &str) -> [String; 6] {
        Style::ALL.map(|s| convert(text, s))
    }

    #[test]
    fn a_name_in_every_style_from_every_style() {
        let want = [
            "Total Price",
            "totalPrice",
            "TotalPrice",
            "total_price",
            "total-price",
            "TOTAL_PRICE",
        ];
        assert_eq!(all("total price"), want);
        for name in &want[1..] {
            assert_eq!(all(name)[1..], want[1..], "{name}");
        }
    }

    #[test]
    fn words_part_at_capitals_and_digits_stay() {
        let snake = |t| convert(t, Style::Snake);
        assert_eq!(snake("HTTPServer2"), "http_server2");
        assert_eq!(snake("totalPrice2Pay"), "total_price2_pay");
        assert_eq!(snake("parseURL"), "parse_url");
        assert_eq!(snake("XMLHttpRequest"), "xml_http_request");
        assert_eq!(snake("utf8 text 2"), "utf8_text_2");
        assert_eq!(convert("version 2 final", Style::Camel), "version2Final");
    }

    #[test]
    fn what_is_not_between_words_stays() {
        let camel = |t| convert(t, Style::Camel);
        assert_eq!(
            camel("  first name,\tlast-name;\r\n"),
            "  firstName,\tlastName;\r\n"
        );
        assert_eq!(
            camel("_private_name --dry-run x_"),
            "_privateName --dryRunX_"
        );
        assert_eq!(
            camel("one \n two"),
            "one \n two",
            "nothing joins across lines"
        );
        assert_eq!(camel("Left Side - Right Side"), "leftSide - rightSide");
        assert_eq!(camel("a.b_c(d e)"), "a.bC(dE)");
        for s in Style::ALL {
            for same in ["", " \n", "-_-", "日本語", "→ …"] {
                assert_eq!(convert(same, s), same, "{s:?}");
            }
        }
    }

    #[test]
    fn title_case_keeps_everything_between_words() {
        let t = |t| convert(t, Style::Title);
        assert_eq!(t("don't  STOP — l’été_a"), "Don't  Stop — L’été_A");
        assert_eq!(t("'quoted' 2nd x-ray"), "'Quoted' 2nd X-Ray");
    }

    #[test]
    fn letters_of_other_languages() {
        assert_eq!(
            all("älä öljyä")[..3],
            ["Älä Öljyä", "älä\u{d6}ljyä", "ÄläÖljyä"]
        );
        assert_eq!(convert("ß straße", Style::Title), "Ss Straße");
        assert_eq!(convert("straße x", Style::Constant), "STRASSE_X");
        assert_eq!(convert("İSTANBUL", Style::Title), "İstanbul");
        assert_eq!(convert("ΟΔΟΣ", Style::Title), "Οδος");
        // A decomposed é is one letter.
        assert_eq!(
            convert("e\u{301}te\u{301} fini", Style::Pascal),
            "E\u{301}te\u{301}Fini"
        );
        assert_eq!(convert("aE\u{301}b", Style::Snake), "a_e\u{301}b");
    }
}
