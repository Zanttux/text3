//! What the programs that send queries read as commands of their own, a line
//! at a time: `sqlcmd` and `GO`, SQL*Plus, `psql` and the `mysql` client.

/// First words that may make a line a command.
const WORDS: [&str; 30] = [
    "accept",
    "btitle",
    "clear",
    "column",
    "connect",
    "define",
    "delimiter",
    "describe",
    "disconnect",
    "ed",
    "exec",
    "execute",
    "exit",
    "go",
    "host",
    "pause",
    "print",
    "prompt",
    "quit",
    "rem",
    "remark",
    "reset",
    "show",
    "source",
    "spool",
    "start",
    "ttitle",
    "undefine",
    "use",
    "whenever",
];

fn first_word(line: &str) -> &str {
    let end = line
        .find(|c: char| !(c.is_alphanumeric() || c == '_'))
        .unwrap_or(line.len());
    &line[..end]
}

/// Whether the first letter is one a word of [`WORDS`] begins with.
fn may_be_word(line: &str) -> bool {
    line.bytes()
        .next()
        .is_some_and(|b| b"abcdeghpqrstuw".contains(&b.to_ascii_lowercase()))
}

/// Whether a line, or a piece that would start one, looks like a command.
pub(crate) fn is_command(line: &str) -> bool {
    let line = line.trim_ascii();
    let dot = line
        .strip_prefix('.')
        .is_some_and(|rest| !rest.starts_with(|c: char| c.is_ascii_digit()));
    line == "/"
        || line.starts_with(['\\', ':', '@'])
        || line.starts_with("!!")
        || dot
        || may_be_word(line) && {
            let word = first_word(line);
            WORDS.iter().any(|w| word.eq_ignore_ascii_case(w))
        }
}

/// The first line, counted from 1, that a client program may read as its
/// command and that leaves a quotation mark open. Where a string then starts
/// for that program is not known, so no reading is relied on.
pub(crate) fn open_quote(text: &str) -> Option<usize> {
    let mut rest = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut number = 1;
    // Whether this line could begin a statement, or is data of COPY.
    let (mut begins, mut data) = (true, false);
    loop {
        let end = rest.find(['\n', '\r']).unwrap_or(rest.len());
        let line = &rest[..end];
        let trimmed = line.trim_ascii();
        if data {
            data = line != "\\.";
        } else if !trimmed.is_empty() {
            // SET in the middle of a statement is SQL's own.
            let command = is_command(line)
                || (trimmed.starts_with('!') && !trimmed.starts_with("!="))
                || (begins && first_word(trimmed).eq_ignore_ascii_case("set"));
            // A line of SQL with a `\` must be open however its strings escape.
            let open = |escapes| ends_open(trimmed, command, escapes);
            if open(false) && (command || open(true)) {
                return Some(number);
            }
            let tail = |n: usize| &trimmed.as_bytes()[trimmed.len().saturating_sub(n)..];
            data = first_word(trimmed).eq_ignore_ascii_case("copy")
                && tail(11).eq_ignore_ascii_case(b"from stdin;");
            if !trimmed.starts_with("--") {
                begins = command || trimmed.ends_with(';');
            }
        }
        if end == rest.len() {
            return None;
        }
        number += 1;
        rest = &rest[end
            + if rest[end..].starts_with("\r\n") {
                2
            } else {
                1
            }..];
    }
}

/// Whether a line that is a command, or has a `\` outside quotes, ends
/// inside quotation marks. `escapes` makes a `\` in them escape.
fn ends_open(line: &str, mut command: bool, escapes: bool) -> bool {
    let bytes = line.as_bytes();
    let mut quote = None;
    let mut i = 0;
    while i < bytes.len() {
        let byte = bytes[i];
        match quote {
            Some(_) if escapes && byte == b'\\' => i += 1,
            Some(open) if byte == open => quote = None,
            Some(_) => {}
            None if matches!(byte, b'\'' | b'"' | b'`') => quote = Some(byte),
            // `\'` is what is left of a string with escapes, no command.
            None if byte == b'\\' => {
                command |= !matches!(bytes.get(i + 1), Some(b'\'' | b'"' | b'`'));
            }
            // A comment to the end of the line, in a line of SQL.
            None if !command && bytes[i..].starts_with(b"-- ") => break,
            None => {}
        }
        i += 1;
    }
    command && quote.is_some()
}
