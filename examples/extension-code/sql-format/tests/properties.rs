//! Made-up queries from a seeded generator: in every dialect the tokens that
//! come out are those that went in, and a second run changes nothing.

mod checker;

use sql_format::{LineEnding, Options, format};

const QUERIES: usize = 4_000;
const TEXTS: usize = 20_000;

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
    "[1]",
    "$q$ from  ' $q$",
    "/* and\n  or */",
    "/* (select */",
    "/* see src/* */",
    "/* a /* b */",
    "/* x */ y */",
    "-- from  where (",
    "-- ",
    "-- don't",
    "#",
    "# don't",
    "serial#",
    "--x",
    "--1",
    "'a\\'",
    "'it\\'s  x'",
    "\"b\\\"  c\"",
    "' , '",
    "'",
    "go",
    "exit",
    "spool",
    "@f",
    ":r",
    "\\gset",
    "\\;",
    "\\G",
    "rem",
    "prompt",
    "\nrem it's\n",
    "$a$",
    "$a$",
    "e'",
    "q'<'>'",
    "q'[x]'",
    "[a-b]",
    "\ngo\n",
    "\nGO /* end */\n",
    "\ngo;\n",
    "\n/\n",
    "\n:setvar x 1\n",
    "\nspool off\n",
    "\n@file\n",
];

/// Lines of client programs, most of them with an open quote: mostly
/// refused, so they have their own share of the queries.
const LINES: &[&str] = &[
    "\n\\echo it's done\n",
    "\n\\! echo it's\n",
    "\n\\echo 'a  b'\n",
    "\nspool it's\n",
    "\nprompt it's\n",
    "\nset x it's\n",
    "\n:r it's\n",
    "\n@it's\n",
];

const GAPS: &[&str] = &[" ", " ", " ", "  ", "\n", "\r\n", "\n\n\n", "\t", "", ""];

fn query(seed: &mut Seeded) -> String {
    let mut text = String::new();
    let first = ["select", "with", "update", "insert", "delete", "(select"];
    text.push_str(first[seed.below(first.len())]);
    for _ in 0..seed.below(30) {
        text.push_str(GAPS[seed.below(GAPS.len())]);
        text.push_str(PIECES[seed.below(PIECES.len())]);
    }
    text
}

fn options(seed: &mut Seeded) -> Options {
    Options {
        tab_width: seed.below(9) as u32,
        line_ending: [LineEnding::Lf, LineEnding::CrLf, LineEnding::Cr][seed.below(3)],
    }
}

/// Whether `input` was formatted, having checked what came out.
fn check(input: &str, options: Options) -> bool {
    let Ok(once) = format(input, options) else {
        return false;
    };
    let read = checker::same(input, &once);
    assert!(read > 0 || once == input, "no dialect reads {input:?}");
    assert_eq!(format(&once, options).as_ref(), Ok(&once), "{input:?}");
    true
}

#[test]
fn lines_of_client_programs_are_safe() {
    let mut seed = Seeded(1213);
    for _ in 0..QUERIES {
        let mut input = query(&mut seed);
        for _ in 0..1 + seed.below(3) {
            input.push_str(LINES[seed.below(LINES.len())]);
            input.push_str(PIECES[seed.below(PIECES.len())]);
        }
        check(&input, options(&mut seed));
    }
}

#[test]
fn made_up_queries_keep_their_tokens_in_every_dialect() {
    let mut seed = Seeded(0x1014_2026_1231);
    let formatted = (0..QUERIES)
        .filter(|_| {
            let input = query(&mut seed);
            check(&input, options(&mut seed))
        })
        .count();
    assert!(formatted > QUERIES / 2, "only {formatted} formatted");
    println!("formatted {formatted}");
}

/// Any characters at all, white space counted.
#[test]
fn any_text_is_safe() {
    let letters: Vec<char> = "ab 1\n\n\r\t'\"`[]()$#-/*\\,;.=<>:@!GOqE_ä\u{feff}\u{a0}"
        .chars()
        .collect();
    let words = [
        "select ", " from ", "\ngo", "go\n", "\nset ", "\\.\n", "/*", "*/", "$$", "-- ", "exit ",
        "\nrem ", "$a$",
    ];
    let mut seed = Seeded(7);
    for _ in 0..TEXTS {
        let mut input = String::from("select ");
        for _ in 0..seed.below(24) {
            if seed.below(5) == 0 {
                input.push_str(words[seed.below(words.len())]);
            } else {
                input.push(letters[seed.below(letters.len())]);
            }
        }
        check(&input, options(&mut seed));
    }
}
