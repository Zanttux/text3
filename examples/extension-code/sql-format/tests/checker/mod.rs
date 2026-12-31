//! A tokenizer for checking only, written apart from the formatter's. It
//! reads a text as one dialect would, so that the formatter's caution about
//! all of them at once is not the measure of itself.

/// One way of reading. `brackets`: `[` opens a name, not a subscript.
#[derive(Debug, Clone, Copy)]
pub struct Dialect {
    pub hash: bool,
    pub spaced_dash: bool,
    pub nested: bool,
    pub backslash: bool,
    pub brackets: bool,
    /// `\` and `rem` and `prompt` lines are a client's, to the line's end.
    pub client: bool,
}

pub fn dialects() -> impl Iterator<Item = Dialect> {
    (0..64).map(|n| Dialect {
        hash: n & 1 != 0,
        spaced_dash: n & 2 != 0,
        nested: n & 4 != 0,
        backslash: n & 8 != 0,
        brackets: n & 16 != 0,
        client: n & 32 == 0,
    })
}

const OPERATORS: [&str; 17] = [
    "->>", "#>>", "<=>", "<=", ">=", "<>", "!=", "::", "->", "#>", "@>", "<@", "||", ":=", "<<",
    ">>", "&&",
];

fn line_len(text: &str) -> usize {
    text.find(['\n', '\r']).unwrap_or(text.len())
}

fn word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_' || c == '$' || !c.is_ascii()
}

/// Past the closing quote, the one at the start not counted.
fn quoted(text: &str, quote: char, escapes: bool) -> Option<usize> {
    let mut chars = text.char_indices().skip(1).peekable();
    while let Some((at, c)) = chars.next() {
        if escapes && c == '\\' {
            chars.next();
        } else if c == quote {
            if chars.peek().is_some_and(|&(_, next)| next == quote) {
                chars.next();
            } else {
                return Some(at + 1);
            }
        }
    }
    None
}

fn block(text: &str, nested: bool) -> Option<usize> {
    let mut depth = 1;
    let mut at = 2;
    while at < text.len() {
        let rest = &text.as_bytes()[at..];
        if rest.starts_with(b"*/") {
            at += 2;
            depth -= 1;
            if depth == 0 {
                return Some(at);
            }
        } else if nested && rest.starts_with(b"/*") {
            at += 2;
            depth += 1;
        } else {
            at += 1;
        }
    }
    None
}

/// The length of the piece at the start of `rest`, or nothing where this
/// dialect finds it unclosed or cannot read it.
fn length(rest: &str, dialect: Dialect, before: &str) -> Option<usize> {
    let first = rest.chars().next()?;
    let second = rest.chars().nth(1);
    if let Some(after) = rest.strip_prefix("--") {
        let spaced = after
            .chars()
            .next()
            .is_none_or(|c| c.is_ascii_whitespace() || c.is_ascii_control());
        return Some(if dialect.spaced_dash && !spaced {
            1
        } else {
            line_len(rest)
        });
    }
    if (dialect.hash && (first == '#' || rest.starts_with("//")))
        || (dialect.client && first == '\\' && !matches!(second, Some('\'' | '"' | '`')))
    {
        return Some(line_len(rest));
    }
    if rest.starts_with("/*") {
        return block(rest, dialect.nested);
    }
    // No dialect has a `*/` that closes nothing.
    if rest.starts_with("*/") && !rest.starts_with("*/*") {
        return None;
    }
    if let Some(op) = OPERATORS.iter().find(|op| rest.starts_with(**op)) {
        // `#>` is a comment where `#` begins one.
        return Some(op.len());
    }
    match first {
        '\'' => {
            let e = before.eq_ignore_ascii_case("e");
            quoted(rest, '\'', dialect.backslash || e)
        }
        '"' => quoted(rest, '"', dialect.backslash),
        '`' => quoted(rest, '`', false),
        '[' if dialect.brackets => quoted(rest, ']', false),
        // A subscript is one piece: all of it, brackets inside included.
        '[' => {
            let mut depth = 0;
            let mut at = 0;
            let mut word = "";
            while at < rest.len() {
                let inner = &rest[at..];
                let c = inner.chars().next()?;
                let len = match c {
                    '[' => {
                        depth += 1;
                        1
                    }
                    ']' => {
                        depth -= 1;
                        if depth == 0 {
                            return Some(at + 1);
                        }
                        1
                    }
                    c if c.is_ascii_whitespace() => 1,
                    _ => piece(rest, at, dialect, word)?,
                };
                word = if at + len <= rest.len() {
                    &rest[at..at + len]
                } else {
                    ""
                };
                at += len;
            }
            None
        }
        ']' => None,
        '$' => {
            let tag = 1 + rest[1..]
                .find(|c| !word_char(c) || c == '$')
                .unwrap_or(rest.len() - 1);
            let digit = second.is_some_and(|c| c.is_ascii_digit());
            if !digit && rest[tag..].starts_with('$') {
                let mark = &rest[..=tag];
                rest[mark.len()..].find(mark).map(|at| at + 2 * mark.len())
            } else {
                Some(word(rest))
            }
        }
        c if word_char(c) => {
            let len = word(rest);
            let q = &rest[..len];
            let after = &rest[len..];
            let mark = after.chars().nth(1);
            if (q.eq_ignore_ascii_case("q") || q.eq_ignore_ascii_case("nq"))
                && after.starts_with('\'')
                && let Some(mark) = mark.filter(char::is_ascii_graphic)
            {
                let close = match mark {
                    '[' => ']',
                    '(' => ')',
                    '{' => '}',
                    '<' => '>',
                    other => other,
                };
                let end = format!("{close}'");
                return after[2..].find(&end).map(|at| len + 2 + at + 2);
            }
            Some(len)
        }
        c => Some(c.len_utf8()),
    }
}

fn word(rest: &str) -> usize {
    rest.find(|c| !word_char(c)).unwrap_or(rest.len())
}

/// The length of the piece at `at`, a client's `rem` line included.
fn piece(text: &str, at: usize, dialect: Dialect, before: &str) -> Option<usize> {
    let rest = &text[at..];
    let starts_line = text[..at]
        .trim_end_matches([' ', '\t', '\u{b}', '\u{c}', '\u{feff}'])
        .chars()
        .next_back()
        .is_none_or(|c| c == '\n' || c == '\r');
    let first_word = &rest[..word(rest)];
    let remark = ["rem", "remark", "prompt"]
        .iter()
        .any(|w| first_word.eq_ignore_ascii_case(w));
    if dialect.client && starts_line && remark {
        Some(line_len(rest))
    } else {
        length(rest, dialect, before)
    }
}

/// One token, and whether a line break stands before it.
#[derive(Debug, PartialEq, Eq)]
pub struct Token<'a> {
    pub text: &'a str,
    pub after_break: bool,
}

pub fn tokens(text: &str, dialect: Dialect) -> Option<Vec<Token<'_>>> {
    let mut out = Vec::new();
    let mut rest = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut after_break = false;
    let mut before = "";
    while let Some(first) = rest.chars().next() {
        if first.is_ascii_whitespace() || first == '\u{b}' {
            after_break |= first == '\n' || first == '\r';
            rest = &rest[1..];
            before = "";
            continue;
        }
        let len = piece(text, text.len() - rest.len(), dialect, before)?;
        before = &rest[..len];
        out.push(Token {
            text: before,
            after_break,
        });
        after_break = false;
        rest = &rest[len..];
    }
    Some(out)
}

/// Whether a client program could take `line` for a command of its own.
pub fn is_command(line: &str) -> bool {
    let line = line.trim_ascii();
    let word = line
        .split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .next()
        .unwrap_or("");
    line == "/"
        || line.starts_with(['\\', ':', '@'])
        || line.starts_with("!!")
        || [
            "go",
            "ed",
            "exit",
            "quit",
            "reset",
            "rem",
            "spool",
            "prompt",
            "host",
            "start",
            "exec",
            "use",
            "source",
            "delimiter",
        ]
        .iter()
        .any(|w| word.eq_ignore_ascii_case(w))
}

/// The dialects that read `before` find the same tokens in `after`, byte for
/// byte, strings on their lines; and no line of `after` is a command that
/// was none. Gives the number of dialects that could read it.
#[track_caller]
pub fn same(before: &str, after: &str) -> usize {
    let mut read = 0;
    // Only the dialects that the text can tell apart.
    let lower = before.to_ascii_lowercase();
    let has = |part: &str| lower.contains(part);
    let apart = [
        has("#") || has("//"),
        has("--"),
        has("/*"),
        has("\\"),
        has("["),
        has("\\") || has("rem") || has("prompt"),
    ];
    let mask = apart
        .iter()
        .enumerate()
        .fold(0, |mask, (n, &on)| mask | usize::from(on) << n);
    for (_, dialect) in dialects().enumerate().filter(|(n, _)| n & !mask == 0) {
        let Some(old) = tokens(before, dialect) else {
            continue;
        };
        read += 1;
        let new = tokens(after, dialect)
            .unwrap_or_else(|| panic!("{dialect:?} cannot read {after:?} from {before:?}"));
        let texts = |t: &[Token]| t.iter().map(|t| t.text.to_string()).collect::<Vec<_>>();
        assert_eq!(
            texts(&old),
            texts(&new),
            "{dialect:?}: {before:?} {after:?}"
        );
        for (i, pair) in old.windows(2).enumerate() {
            if pair.iter().all(|t| t.text.starts_with('\'')) {
                assert_eq!(
                    pair[1].after_break,
                    new[i + 1].after_break,
                    "{before:?} {after:?}"
                );
            }
        }
    }
    let lines = |text: &str| {
        text.split(['\n', '\r'])
            .filter(|line| is_command(line))
            .map(|line| line.trim_ascii().to_string())
            .collect::<Vec<_>>()
    };
    let old = lines(before);
    for line in lines(after) {
        assert!(
            old.contains(&line),
            "a new command {line:?}: {before:?} {after:?}"
        );
    }
    read
}
