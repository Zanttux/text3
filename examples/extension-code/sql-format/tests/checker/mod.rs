//! A tokenizer for checking only, written apart from the formatter's and
//! cutting differently: it takes the longest operator, where the formatter
//! takes punctuation one character at a time. It knows just what the
//! generator writes.

const OPERATORS: [&str; 17] = [
    "->>", "#>>", "<=>", "<=", ">=", "<>", "!=", "::", "->", "#>", "@>", "<@", "||", ":=", "<<",
    ">>", "&&",
];

/// One token, and whether a line break stands before it.
#[derive(Debug, PartialEq, Eq)]
pub struct Token {
    pub text: String,
    pub after_break: bool,
}

pub fn tokens(text: &str) -> Vec<Token> {
    let mut out = Vec::new();
    let mut rest = text;
    let mut after_break = false;
    while let Some(first) = rest.chars().next() {
        if first.is_ascii_whitespace() {
            after_break |= first == '\n' || first == '\r';
            rest = &rest[1..];
            continue;
        }
        let len = length(rest, first);
        out.push(Token {
            text: rest[..len].to_string(),
            after_break,
        });
        after_break = false;
        rest = &rest[len..];
    }
    out
}

fn through(rest: &str, from: usize, end: &str) -> usize {
    rest[from..]
        .find(end)
        .map_or(rest.len(), |at| from + at + end.len())
}

fn length(rest: &str, first: char) -> usize {
    if rest.starts_with("--") {
        return rest.find(['\n', '\r']).unwrap_or(rest.len());
    }
    if rest.starts_with("/*") {
        return through(rest, 2, "*/");
    }
    if let Some(op) = OPERATORS.iter().find(|op| rest.starts_with(**op)) {
        return op.len();
    }
    match first {
        // A doubled quote makes two tokens side by side; input and output
        // are cut alike, and the test without white space covers the join.
        '\'' | '"' | '`' => through(rest, 1, &rest[..1]),
        '[' => through(rest, 1, "]"),
        '$' if rest.starts_with("$q$") => through(rest, 3, "$q$"),
        c if c.is_alphanumeric() || c == '_' => rest
            .find(|c: char| !(c.is_alphanumeric() || c == '_'))
            .unwrap_or(rest.len()),
        c => c.len_utf8(),
    }
}
