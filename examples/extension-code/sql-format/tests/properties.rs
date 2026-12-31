//! Made-up queries from a seeded generator: whatever comes out, the tokens
//! are those that went in and a second run changes nothing.

mod checker;

use checker::{Token, tokens};
use sql_format::{LineEnding, Options, format};

/// A seeded generator of our own (xorshift), so that a failure repeats.
struct Seeded(u64);

impl Seeded {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }
}

const PIECES: &[&str] = &[
    "select",
    "SELECT",
    "from",
    "From",
    "where",
    "and",
    "or",
    "between",
    "case",
    "when",
    "then",
    "else",
    "end",
    "join",
    "left",
    "inner",
    "outer",
    "cross",
    "on",
    "group",
    "order",
    "by",
    "having",
    "limit",
    "union",
    "all",
    "with",
    "as",
    "insert",
    "into",
    "values",
    "update",
    "set",
    "delete",
    "conflict",
    "distinct",
    "returning",
    "for",
    "a",
    "b",
    "t",
    "x1",
    "y_2",
    "ä",
    "1",
    "42",
    ".",
    ",",
    ",",
    ",",
    "(",
    "(",
    "(",
    ")",
    ")",
    ")",
    ";",
    "=",
    "<",
    ">",
    "+",
    "-",
    "*",
    "/",
    "%",
    "<=",
    "<>",
    "!=",
    "::",
    "->",
    "->>",
    "#>",
    "@>",
    "||",
    ":=",
    ":",
    "@",
    "?",
    "'a  b'",
    "'from\n  select'",
    "'it''s'",
    "\"Where  it\"",
    "`group  by`",
    "[order  by]",
    "$q$ from  ' $q$",
    "/* and\n  or */",
    "/* (select */",
    "-- from  where (",
    "-- ",
];

const GAPS: &[&str] = &[" ", " ", " ", "  ", "\n", "\r\n", "\n\n\n", "\t", ""];

fn query(seed: &mut Seeded) -> String {
    let mut text = String::new();
    let first = ["select", "with", "update", "insert", "delete", "(select"];
    text.push_str(first[seed.below(first.len())]);
    for _ in 0..seed.below(40) {
        let piece = PIECES[seed.below(PIECES.len())];
        // Without a gap only where two pieces cannot make another token.
        let mut gap = GAPS[seed.below(GAPS.len())];
        let alone = |c: Option<char>| c.is_some_and(|c| "(),;".contains(c));
        if gap.is_empty() && !alone(text.chars().last()) && !alone(piece.chars().next()) {
            gap = " ";
        }
        if text.lines().last().is_some_and(|line| line.contains("-- ")) && !gap.contains('\n') {
            gap = "\n";
        }
        text.push_str(gap);
        text.push_str(piece);
    }
    text
}

fn bare(text: &str) -> String {
    text.chars().filter(|c| !c.is_ascii_whitespace()).collect()
}

fn texts(tokens: &[Token]) -> Vec<&str> {
    tokens.iter().map(|t| t.text.as_str()).collect()
}

#[test]
fn tokens_stay_and_a_second_run_changes_nothing() {
    let mut seed = Seeded(0x1014_2026_1231);
    let mut formatted = 0;
    let rounds = 20_000;
    for round in 0..rounds {
        let input = query(&mut seed);
        let options = Options {
            tab_width: seed.below(9) as u32,
            line_ending: [LineEnding::Lf, LineEnding::CrLf, LineEnding::Cr][seed.below(3)],
        };
        let Ok(once) = format(&input, options) else {
            continue;
        };
        formatted += 1;
        let (before, after) = (tokens(&input), tokens(&once));
        assert_eq!(
            texts(&before),
            texts(&after),
            "round {round}: {input:?} {once:?}"
        );
        assert_eq!(bare(&input), bare(&once), "round {round}: {input:?}");
        // A line break between two strings joins them in standard SQL.
        for (i, pair) in before.windows(2).enumerate() {
            if pair.iter().all(|t| t.text.starts_with('\'')) {
                assert_eq!(
                    pair[1].after_break,
                    after[i + 1].after_break,
                    "{input:?} {once:?}"
                );
            }
        }
        assert_eq!(
            format(&once, options).as_ref(),
            Ok(&once),
            "round {round}: {input:?}"
        );
    }
    assert!(formatted > rounds * 9 / 10, "only {formatted} formatted");
}

/// Any characters at all: no panic, and the same two properties.
#[test]
fn any_text_is_safe() {
    let letters: Vec<char> = "ab 1\n\r\t'\"`[]()$#-/*\\,;.=<>:GOqE_ä\u{feff}\u{a0}"
        .chars()
        .collect();
    let words = [
        "select ",
        "copy ",
        " from stdin",
        "\nDELIMITER ",
        "\\.\n",
        "/*",
        "*/",
        "$$",
    ];
    let mut seed = Seeded(7);
    let options = Options {
        tab_width: 4,
        line_ending: LineEnding::Lf,
    };
    for _ in 0..100_000 {
        let mut input = String::from("select ");
        for _ in 0..seed.below(24) {
            if seed.below(6) == 0 {
                input.push_str(words[seed.below(words.len())]);
            } else {
                input.push(letters[seed.below(letters.len())]);
            }
        }
        if let Ok(once) = format(&input, options) {
            assert_eq!(bare(&input), bare(&once), "{input:?}");
            assert_eq!(
                format(&once, options).as_ref(),
                Ok(&once),
                "{input:?} {once:?}"
            );
        }
    }
}
