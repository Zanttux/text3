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
        || WORDS
            .iter()
            .any(|w| first_word(line).eq_ignore_ascii_case(w))
}

/// Whether nothing but a line end after `line` would make it a batch end: it
/// is `GO` with a count or comment, or `/`.
pub(crate) fn ends_batch(line: &str) -> bool {
    let line = line.trim_ascii();
    if line == "/" {
        return true;
    }
    let word = first_word(line);
    let rest = line[word.len()..].trim_ascii_start();
    word.eq_ignore_ascii_case("go")
        && (rest.starts_with("--")
            || rest.starts_with("/*")
            || rest.chars().all(|c| c.is_ascii_digit() || c == ';'))
}
