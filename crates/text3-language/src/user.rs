//! Languages the user defines in `.language` files (#467): the same
//! table-driven lexer as the bundled lightweight languages
//! ([`crate::lexer`]), with the rules read from a small `key = value`
//! file instead of compiled in. Nothing in the file is executed and there
//! are no regular expressions: at each byte the lexer tries at most
//! 4 + 2 + 4 delimiter prefixes and looks a word up with one binary
//! search per list, the same work as for the bundled languages.
//!
//! The format, one setting per line (whole-line `#` comments only, since
//! `#` is a common comment marker value; list values are separated by
//! spaces), is documented with an example on the wiki page
//! docs/wiki/Make-your-own-language.md; tests check that page against
//! [`KEYS`] and [`parse`].

use std::path::Path;
use std::sync::Arc;

use crate::lexer::{CommentAt, Escape, Folds, Spec, Str};
use crate::{Lang, Style};

/// Characters in a name.
pub const NAME_MAX: usize = 32;
pub const MAX_EXTENSIONS: usize = 32;
pub const MAX_FILENAMES: usize = 16;
pub const MAX_LINE_COMMENTS: usize = 4;
pub const MAX_BLOCK_COMMENTS: usize = 2;
pub const MAX_STRINGS: usize = 4;
pub const MAX_FOLD_OPENERS: usize = 16;
pub const MAX_WORD_CHARS: usize = 8;
/// Bytes in a comment or string delimiter.
const DELIMITER_MAX: usize = 8;
/// Bytes in a word of a word list.
const WORD_MAX: usize = 64;
/// Bytes in an extension or file name.
const EXTENSION_MAX: usize = 16;
const FILENAME_MAX: usize = 64;

/// Every key a `.language` file may use, in the order the wiki lists
/// them.
pub const KEYS: [&str; 17] = [
    "name",
    "extensions",
    "filenames",
    "case_sensitive",
    "line_comment",
    "line_comment_at",
    "block_comment",
    "nested_comments",
    "string",
    "keywords",
    "types",
    "constants",
    "functions",
    "folds",
    "fold_open",
    "fold_close",
    "word_chars",
];

/// Keys that may be given more than once (each line adds one).
const REPEATABLE: [&str; 2] = ["block_comment", "string"];

/// What is wrong with a `.language` file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErrorKind {
    /// The line is not `key = value`.
    Format,
    /// A key this format does not have.
    UnknownKey(String),
    /// A value that is not allowed for the key, or a key given twice.
    Value(String),
    /// More entries than the key allows.
    Limit { key: String, max: usize },
    /// The name is missing, or another language already has it.
    Name,
}

/// An error and the line it is on (1-based; 0 for the file as a whole).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    pub line: usize,
    pub kind: ErrorKind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct UserStr {
    open: String,
    close: String,
    escape: Escape,
    multiline: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum UserFolds {
    None,
    Braces,
    Parens,
    Words(Vec<String>, String),
}

/// A language read from a `.language` file. It owns its rules, so
/// reading the folder again frees the old ones once no tab uses them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserLanguage {
    name: String,
    /// Lower case, without the dot.
    extensions: Vec<String>,
    /// Lower case.
    filenames: Vec<String>,
    case_insensitive: bool,
    line_comments: Vec<String>,
    comment_at: CommentAt,
    block_comments: Vec<(String, String)>,
    nested_comments: bool,
    /// Longer openers first.
    strings: Vec<UserStr>,
    /// Sorted, deduplicated; lower case when case-insensitive.
    keywords: Vec<String>,
    types: Vec<String>,
    constants: Vec<String>,
    functions: Vec<String>,
    /// Case-insensitive only: the words of every list as the file spells
    /// them (the first spelling of each lower-case form), for word
    /// completion (#504). Empty otherwise: the lists are spelled as
    /// written.
    spelled: Vec<String>,
    folds: UserFolds,
    ident_extra: Vec<u8>,
}

impl UserLanguage {
    /// The name shown in the language menu and the status bar.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The first `line_comment`, used by Toggle Line Comment.
    pub fn line_comment(&self) -> Option<&str> {
        self.line_comments.first().map(String::as_str)
    }

    /// Whether `q` alone opens and closes one of its strings.
    pub fn quotes_with(&self, q: char) -> bool {
        let is = |s: &str| s.chars().eq([q]);
        self.strings.iter().any(|s| is(&s.open) && is(&s.close))
    }

    /// Extensions it claims, lower case, without the dot.
    pub fn extensions(&self) -> &[String] {
        &self.extensions
    }

    /// Exact file names it claims, lower case.
    pub fn filenames(&self) -> &[String] {
        &self.filenames
    }

    /// Its words for word completion (#494): keywords (fold words
    /// included), constants, types and functions, borrowed, as the file
    /// spells them (#504). A word may be in more than one list; in a
    /// case-insensitive language each lower-case form comes once.
    pub fn words(&self) -> impl Iterator<Item = &str> {
        let lists: [&[String]; 4] = if self.case_insensitive {
            [&self.spelled, &[], &[], &[]]
        } else {
            [
                &self.keywords,
                &self.constants,
                &self.types,
                &self.functions,
            ]
        };
        lists.into_iter().flatten().map(String::as_str)
    }

    /// Whether its words are matched ignoring (ASCII) case.
    pub fn case_insensitive(&self) -> bool {
        self.case_insensitive
    }

    /// Run `f` with this language's rules as a lexer [`Spec`]. The word
    /// lists are borrowed into short vectors of `&str` for the call
    /// (bounded by the 64 KB file size; microseconds next to lexing).
    pub(crate) fn with_spec<R>(&self, f: impl FnOnce(&Spec<'_>) -> R) -> R {
        fn strs(v: &[String]) -> Vec<&str> {
            v.iter().map(String::as_str).collect()
        }
        let line_comments = strs(&self.line_comments);
        let block_comments: Vec<(&str, &str)> = self
            .block_comments
            .iter()
            .map(|(o, c)| (o.as_str(), c.as_str()))
            .collect();
        let strings: Vec<Str<'_>> = self
            .strings
            .iter()
            .map(|s| Str {
                open: &s.open,
                close: &s.close,
                escape: s.escape,
                multiline: s.multiline,
                style: Style::String,
            })
            .collect();
        let keywords = strs(&self.keywords);
        let types = strs(&self.types);
        let constants = strs(&self.constants);
        let functions = strs(&self.functions);
        let openers = match &self.folds {
            UserFolds::Words(open, _) => strs(open),
            _ => Vec::new(),
        };
        let folds = match &self.folds {
            UserFolds::None => Folds::None,
            UserFolds::Braces => Folds::Braces,
            UserFolds::Parens => Folds::Parens,
            UserFolds::Words(_, close) => Folds::Words(&openers, close),
        };
        let spec = Spec {
            line_comments: &line_comments,
            comment_at: self.comment_at,
            block_comments: &block_comments,
            nested_comments: self.nested_comments,
            strings: &strings,
            keywords: &keywords,
            constants: &constants,
            types: &types,
            functions: &functions,
            case_insensitive: self.case_insensitive,
            ident_extra: &self.ident_extra,
            folds,
            ..Spec::BASE
        };
        f(&spec)
    }
}

/// Whether `name` collides with a bundled language's (ignoring case).
pub fn is_builtin_name(name: &str) -> bool {
    Lang::ALL
        .iter()
        .any(|l| l.name().to_lowercase() == name.to_lowercase())
}

/// The user language for `path`: an exact file name first, then an
/// extension, each in the order of `langs` (the files' name order).
/// Built-in detection comes after this (see the wiki page).
pub fn detect<'a>(langs: &'a [Arc<UserLanguage>], path: &Path) -> Option<&'a Arc<UserLanguage>> {
    if langs.is_empty() {
        return None;
    }
    let name = path.file_name()?.to_str()?.to_lowercase();
    if let Some(l) = langs.iter().find(|l| l.filenames.contains(&name)) {
        return Some(l);
    }
    let ext = name.rsplit_once('.')?.1;
    langs.iter().find(|l| l.extensions.iter().any(|e| e == ext))
}

/// Bidi controls and characters that show nothing (soft hyphen, the
/// Mongolian vowel separator, Hangul fillers, tags), which could make two
/// names look alike or reorder the menu's text.
pub fn bidi_or_invisible(c: char) -> bool {
    matches!(
        c,
        '\u{00AD}'
            | '\u{061C}'
            | '\u{115F}'
            | '\u{1160}'
            | '\u{180E}'
            | '\u{200B}'..='\u{200F}'
            | '\u{202A}'..='\u{202E}'
            | '\u{2060}'..='\u{2069}'
            | '\u{3164}'
            | '\u{FEFF}'
            | '\u{FFA0}'
            | '\u{E0000}'..='\u{E007F}'
    )
}

fn ident_start(b: u8) -> bool {
    b.is_ascii_alphabetic() || b == b'_' || b >= 0x80
}

/// One identifier as the lexer reads it.
fn is_word(w: &str, extra: &[u8]) -> bool {
    let b = w.as_bytes();
    !b.is_empty()
        && b.len() <= WORD_MAX
        && ident_start(b[0])
        && b[1..]
            .iter()
            .all(|&c| c.is_ascii_alphanumeric() || c == b'_' || c >= 0x80 || extra.contains(&c))
}

fn is_delimiter(d: &str) -> bool {
    (1..=DELIMITER_MAX).contains(&d.len())
}

fn flag(v: &str) -> Option<bool> {
    match v {
        "true" => Some(true),
        "false" => Some(false),
        _ => None,
    }
}

/// Parse a `.language` file. The first problem is reported with its
/// line.
pub fn parse(text: &str) -> Result<UserLanguage, ParseError> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut lang = UserLanguage {
        name: String::new(),
        extensions: Vec::new(),
        filenames: Vec::new(),
        case_insensitive: false,
        line_comments: Vec::new(),
        comment_at: CommentAt::Anywhere,
        block_comments: Vec::new(),
        nested_comments: false,
        strings: Vec::new(),
        keywords: Vec::new(),
        types: Vec::new(),
        constants: Vec::new(),
        functions: Vec::new(),
        spelled: Vec::new(),
        folds: UserFolds::None,
        ident_extra: Vec::new(),
    };
    let mut seen: Vec<&str> = Vec::new();
    // Word lists and their lines, checked once `word_chars` is known.
    let mut lists: Vec<(&str, usize)> = Vec::new();
    let mut fold_open: Option<(Vec<String>, usize)> = None;
    let mut fold_close: Option<(String, usize)> = None;
    let mut nested_line = 0;
    for (n, raw) in text.lines().enumerate() {
        let line = n + 1;
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let err = |kind| ParseError { line, kind };
        let Some((k, v)) = trimmed.split_once('=') else {
            return Err(err(ErrorKind::Format));
        };
        let (k, v) = (k.trim(), v.trim());
        let Some(&key) = KEYS.iter().find(|&&key| key == k) else {
            return Err(err(ErrorKind::UnknownKey(k.to_owned())));
        };
        let value = || err(ErrorKind::Value(key.to_owned()));
        let limit = |max| {
            err(ErrorKind::Limit {
                key: key.to_owned(),
                max,
            })
        };
        if !REPEATABLE.contains(&key) {
            if seen.contains(&key) {
                return Err(value());
            }
            seen.push(key);
        }
        let words: Vec<&str> = v.split_whitespace().collect();
        match key {
            "name" => {
                let count = v.chars().count();
                if count > NAME_MAX || v.chars().any(|c| c.is_control() || bidi_or_invisible(c)) {
                    return Err(value());
                }
                lang.name = v.to_owned();
            }
            "extensions" => {
                if words.len() > MAX_EXTENSIONS {
                    return Err(limit(MAX_EXTENSIONS));
                }
                for w in words {
                    let w = w.strip_prefix('.').unwrap_or(w);
                    if w.is_empty() || w.len() > EXTENSION_MAX || w.contains(['.', '/', '\\']) {
                        return Err(value());
                    }
                    lang.extensions.push(w.to_lowercase());
                }
            }
            "filenames" => {
                if words.len() > MAX_FILENAMES {
                    return Err(limit(MAX_FILENAMES));
                }
                for w in words {
                    if w.len() > FILENAME_MAX || w.contains(['/', '\\']) {
                        return Err(value());
                    }
                    lang.filenames.push(w.to_lowercase());
                }
            }
            "case_sensitive" => lang.case_insensitive = !flag(v).ok_or_else(value)?,
            "nested_comments" => {
                lang.nested_comments = flag(v).ok_or_else(value)?;
                nested_line = line;
            }
            "line_comment" => {
                if words.len() > MAX_LINE_COMMENTS {
                    return Err(limit(MAX_LINE_COMMENTS));
                }
                if !words.iter().all(|w| is_delimiter(w)) {
                    return Err(value());
                }
                lang.line_comments = words.iter().map(|w| (*w).to_owned()).collect();
            }
            "line_comment_at" => {
                lang.comment_at = match v {
                    "anywhere" => CommentAt::Anywhere,
                    "space" => CommentAt::Space,
                    "start" => CommentAt::Start,
                    _ => return Err(value()),
                };
            }
            "block_comment" => {
                if lang.block_comments.len() == MAX_BLOCK_COMMENTS {
                    return Err(limit(MAX_BLOCK_COMMENTS));
                }
                let [open, close] = words[..] else {
                    return Err(value());
                };
                if !is_delimiter(open) || !is_delimiter(close) {
                    return Err(value());
                }
                lang.block_comments
                    .push((open.to_owned(), close.to_owned()));
            }
            "string" => {
                if lang.strings.len() == MAX_STRINGS {
                    return Err(limit(MAX_STRINGS));
                }
                let (open, close, flags) = match words[..] {
                    [open, close, ref flags @ ..] if flags.len() <= 2 => (open, close, flags),
                    _ => return Err(value()),
                };
                if !is_delimiter(open) || !is_delimiter(close) {
                    return Err(value());
                }
                let mut escape = None;
                let mut multiline = false;
                for &f in flags {
                    match f {
                        "backslash" if escape.is_none() => escape = Some(Escape::Backslash),
                        "doubled" if escape.is_none() => escape = Some(Escape::Doubled),
                        "multiline" if !multiline => multiline = true,
                        _ => return Err(value()),
                    }
                }
                // Longer openers first (`"""` before `"`), else in file order.
                let at = lang
                    .strings
                    .iter()
                    .position(|s| s.open.len() < open.len())
                    .unwrap_or(lang.strings.len());
                lang.strings.insert(
                    at,
                    UserStr {
                        open: open.to_owned(),
                        close: close.to_owned(),
                        escape: escape.unwrap_or(Escape::None),
                        multiline,
                    },
                );
            }
            "keywords" | "types" | "constants" | "functions" => {
                let list = words.iter().map(|w| (*w).to_owned()).collect();
                match key {
                    "keywords" => lang.keywords = list,
                    "types" => lang.types = list,
                    "constants" => lang.constants = list,
                    _ => lang.functions = list,
                }
                lists.push((key, line));
            }
            "folds" => {
                lang.folds = match v {
                    "braces" => UserFolds::Braces,
                    "parens" => UserFolds::Parens,
                    "none" => UserFolds::None,
                    _ => return Err(value()),
                };
            }
            "fold_open" => {
                if words.len() > MAX_FOLD_OPENERS {
                    return Err(limit(MAX_FOLD_OPENERS));
                }
                if words.is_empty() {
                    return Err(value());
                }
                fold_open = Some((words.iter().map(|w| (*w).to_owned()).collect(), line));
            }
            "fold_close" => {
                let [w] = words[..] else {
                    return Err(value());
                };
                fold_close = Some((w.to_owned(), line));
            }
            _ => {
                // word_chars
                if words.len() > MAX_WORD_CHARS {
                    return Err(limit(MAX_WORD_CHARS));
                }
                let mut extra = Vec::new();
                for w in words {
                    match w.as_bytes() {
                        [c] if c.is_ascii_punctuation() => extra.push(*c),
                        _ => return Err(value()),
                    }
                }
                lang.ident_extra = extra;
            }
        }
    }
    // A comment that opens and closes with the same mark cannot nest:
    // every mark would open another level.
    if lang.nested_comments && lang.block_comments.iter().any(|(o, c)| o == c) {
        return Err(ParseError {
            line: nested_line,
            kind: ErrorKind::Value("nested_comments".to_owned()),
        });
    }
    if lang.name.is_empty() {
        return Err(ParseError {
            line: 0,
            kind: ErrorKind::Name,
        });
    }
    let extra = lang.ident_extra.clone();
    let bad_word = |key: &str, line: usize| ParseError {
        line,
        kind: ErrorKind::Value(key.to_owned()),
    };
    for (key, line) in lists {
        let list = match key {
            "keywords" => &lang.keywords,
            "types" => &lang.types,
            "constants" => &lang.constants,
            _ => &lang.functions,
        };
        if !list.iter().all(|w| is_word(w, &extra)) {
            return Err(bad_word(key, line));
        }
    }
    match (fold_open, fold_close) {
        (Some((open, line)), Some((close, close_line))) => {
            if !open.iter().all(|w| is_word(w, &extra)) {
                return Err(bad_word("fold_open", line));
            }
            if !is_word(&close, &extra) {
                return Err(bad_word("fold_close", close_line));
            }
            // The lexer folds on keywords: fold words are keywords.
            lang.keywords.extend(open.iter().cloned());
            lang.keywords.push(close.clone());
            lang.folds = UserFolds::Words(open, close);
        }
        (Some((_, line)), None) => return Err(bad_word("fold_open", line)),
        (None, Some((_, line))) => return Err(bad_word("fold_close", line)),
        (None, None) => {}
    }
    let ci = lang.case_insensitive;
    if ci {
        // Completion offers the file's spelling (#504); the lexer looks
        // words up in lower case.
        let mut seen = std::collections::HashSet::new();
        let all = [
            &lang.keywords,
            &lang.constants,
            &lang.types,
            &lang.functions,
        ];
        for w in all.into_iter().flatten() {
            if seen.insert(w.to_ascii_lowercase()) {
                lang.spelled.push(w.clone());
            }
        }
    }
    let tidy = |list: &mut Vec<String>| {
        if ci {
            for w in list.iter_mut() {
                w.make_ascii_lowercase();
            }
        }
        list.sort_unstable();
        list.dedup();
    };
    tidy(&mut lang.keywords);
    tidy(&mut lang.types);
    tidy(&mut lang.constants);
    tidy(&mut lang.functions);
    if let UserFolds::Words(open, close) = &mut lang.folds
        && ci
    {
        for w in open.iter_mut() {
            w.make_ascii_lowercase();
        }
        close.make_ascii_lowercase();
    }
    Ok(lang)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Highlighter, Language};

    const PASCAL: &str = "# Text³ language definition
name = Pascal
extensions = pas pp dpr lpr
filenames =
case_sensitive = false
line_comment = //
block_comment = { }
block_comment = (* *)
string = ' ' doubled
keywords = begin end if then else while do for to downto repeat until procedure function var const type program uses
types = integer real boolean char string
constants = true false nil
functions = writeln readln length
fold_open = begin case record try
fold_close = end
";

    fn styled(lang: &UserLanguage, src: &str) -> Vec<(String, Style)> {
        let syntax = Highlighter::new()
            .analyze(
                Language::User(Arc::new(lang.clone())),
                src.to_owned(),
                None,
                None,
            )
            .unwrap();
        syntax
            .spans()
            .iter()
            .map(|s| (src[s.range.clone()].to_owned(), s.style))
            .collect()
    }

    fn folds(lang: &UserLanguage, src: &str) -> Vec<std::ops::Range<usize>> {
        Highlighter::new()
            .analyze(
                Language::User(Arc::new(lang.clone())),
                src.to_owned(),
                None,
                None,
            )
            .unwrap()
            .folds()
            .to_vec()
    }

    fn err(text: &str) -> ParseError {
        parse(text).unwrap_err()
    }

    fn with(body: &str) -> String {
        format!("name = T\n{body}\n")
    }

    #[test]
    fn the_pascal_example_parses_with_every_key() {
        let l = parse(PASCAL).unwrap();
        assert_eq!(l.name(), "Pascal");
        assert_eq!(l.extensions(), ["pas", "pp", "dpr", "lpr"]);
        assert!(l.filenames().is_empty());
        assert!(l.case_insensitive);
        assert_eq!(l.line_comment(), Some("//"));
        assert_eq!(l.block_comments.len(), 2);
        assert_eq!(l.strings[0].escape, Escape::Doubled);
        assert!(l.keywords.is_sorted());
        assert!(
            l.keywords.contains(&"record".to_owned()),
            "fold words are keywords"
        );
        assert!(matches!(&l.folds, UserFolds::Words(o, c) if o.len() == 4 && c == "end"));
        // Word completion's words: every list, fold words included (#494).
        let words: Vec<&str> = l.words().collect();
        for w in ["procedure", "record", "integer", "nil", "writeln"] {
            assert!(words.contains(&w), "{w}: {words:?}");
        }
    }

    /// Completion keeps the file's capitalisation in a case-insensitive
    /// language, one spelling per word (#504); the lexer still matches
    /// any case. A case-sensitive language's lists are used as written.
    #[test]
    fn completion_words_keep_the_file_spelling() {
        let l = parse(
            "name = P\ncase_sensitive = false\nkeywords = BEGIN End begin\ntypes = Integer\nfold_open = begin\nfold_close = END\n",
        )
        .unwrap();
        let mut words: Vec<&str> = l.words().collect();
        words.sort_unstable();
        assert_eq!(words, ["BEGIN", "End", "Integer"]);
        assert_eq!(l.keywords, ["begin", "end"], "lexer lists in lower case");
        let styled = styled(&l, "Begin x END");
        assert_eq!(styled[0], ("Begin".to_owned(), Style::Keyword));
        let c = parse("name = C\nkeywords = Foo foo\n").unwrap();
        assert_eq!(c.words().collect::<Vec<_>>(), ["Foo", "foo"]);
        assert!(!c.case_insensitive() && l.case_insensitive());
    }

    #[test]
    fn defaults() {
        let l = parse("name = Tiny").unwrap();
        assert!(!l.case_insensitive);
        assert!(!l.nested_comments);
        assert_eq!(l.line_comment(), None);
        assert!(l.strings.is_empty() && l.block_comments.is_empty());
        assert_eq!(l.folds, UserFolds::None);
        assert!(l.ident_extra.is_empty());
    }

    #[test]
    fn errors_carry_their_kind_and_line() {
        assert_eq!(
            err("name = T\n\nnot a pair"),
            ParseError {
                line: 3,
                kind: ErrorKind::Format
            }
        );
        assert_eq!(
            err("name = T\ncolour = red").kind,
            ErrorKind::UnknownKey("colour".into())
        );
        // Comments only at the start of a line.
        assert_eq!(
            err("name = T\ncase_sensitive = true # yes").kind,
            ErrorKind::Value("case_sensitive".into())
        );
        assert_eq!(err("extensions = x").kind, ErrorKind::Name);
        assert_eq!(err("extensions = x").line, 0);
        assert_eq!(err("name =").kind, ErrorKind::Name);
    }

    #[test]
    fn repeated_keys_only_where_allowed() {
        assert_eq!(
            err(&with("keywords = a\nkeywords = b")),
            ParseError {
                line: 3,
                kind: ErrorKind::Value("keywords".into())
            }
        );
        assert_eq!(
            err("name = A\nname = B").kind,
            ErrorKind::Value("name".into())
        );
        let l = parse(&with("string = \" \" backslash\nstring = ' '")).unwrap();
        assert_eq!(l.strings.len(), 2);
    }

    #[test]
    fn limits() {
        let n = |k: &str, count: usize, w: &str| {
            with(&format!(
                "{k} = {}",
                (0..count)
                    .map(|i| format!("{w}{i}"))
                    .collect::<Vec<_>>()
                    .join(" ")
            ))
        };
        assert!(parse(&n("extensions", 32, "e")).is_ok());
        assert_eq!(
            err(&n("extensions", 33, "e")).kind,
            ErrorKind::Limit {
                key: "extensions".into(),
                max: 32
            }
        );
        assert!(parse(&n("filenames", 16, "f")).is_ok());
        assert!(matches!(
            err(&n("filenames", 17, "f")).kind,
            ErrorKind::Limit { max: 16, .. }
        ));
        assert!(parse(&n("line_comment", 4, "/")).is_ok());
        assert!(matches!(
            err(&n("line_comment", 5, "/")).kind,
            ErrorKind::Limit { max: 4, .. }
        ));
        let blocks = "block_comment = { }\nblock_comment = (* *)";
        assert!(parse(&with(blocks)).is_ok());
        assert_eq!(
            err(&with(&format!("{blocks}\nblock_comment = /* */"))),
            ParseError {
                line: 4,
                kind: ErrorKind::Limit {
                    key: "block_comment".into(),
                    max: 2
                }
            }
        );
        let strings = "string = ' '\nstring = \" \"\nstring = ` `\nstring = \"\"\" \"\"\"";
        assert!(parse(&with(strings)).is_ok());
        assert!(matches!(
            err(&with(&format!("{strings}\nstring = ~ ~"))).kind,
            ErrorKind::Limit { max: 4, .. }
        ));
        let opens = |c| {
            with(&format!(
                "fold_open = {}\nfold_close = end",
                (0..c)
                    .map(|i| format!("b{i}"))
                    .collect::<Vec<_>>()
                    .join(" ")
            ))
        };
        assert!(parse(&opens(16)).is_ok());
        assert!(matches!(
            err(&opens(17)).kind,
            ErrorKind::Limit { max: 16, .. }
        ));
        assert!(matches!(
            err(&with("word_chars = - ? ! $ % & * + /")).kind,
            ErrorKind::Limit { max: 8, .. }
        ));
    }

    #[test]
    fn delimiters_and_words_are_checked() {
        let value = |body: &str| err(&with(body)).kind;
        let v = |k: &str| ErrorKind::Value(k.into());
        assert_eq!(value("line_comment = 123456789"), v("line_comment"));
        assert_eq!(value("block_comment = /*"), v("block_comment"));
        assert_eq!(value("block_comment = /* */ x"), v("block_comment"));
        assert_eq!(value("string = '"), v("string"));
        assert_eq!(value("string = ' ' raw"), v("string"));
        assert_eq!(value("string = ' ' backslash doubled"), v("string"));
        assert_eq!(value("keywords = if 9lives"), v("keywords"));
        assert_eq!(value("types = a-b"), v("types"));
        assert_eq!(
            value(&format!("functions = {}", "f".repeat(65))),
            v("functions")
        );
        assert_eq!(value("constants = a.b"), v("constants"));
        assert_eq!(value("extensions = tar.gz"), v("extensions"));
        assert_eq!(value("filenames = a/b"), v("filenames"));
        assert_eq!(value("folds = brackets"), v("folds"));
        assert_eq!(value("fold_open = begin"), v("fold_open"));
        assert_eq!(value("fold_close = end"), v("fold_close"));
        assert_eq!(value("fold_open = a\nfold_close = b c"), v("fold_close"));
        assert_eq!(value("word_chars = ab"), v("word_chars"));
        assert_eq!(value("case_sensitive = yes"), v("case_sensitive"));
        assert_eq!(value("nested_comments = 1"), v("nested_comments"));
        // Words may use `word_chars`, given before or after the list.
        assert!(parse(&with("keywords = null? set!\nword_chars = ? !")).is_ok());
        assert!(parse(&with("word_chars = -\nkeywords = let-values")).is_ok());
        // Non-ASCII letters are word characters, as in the lexer.
        assert!(parse(&with("keywords = jos niin")).is_ok());
        assert!(parse(&with("keywords = für")).is_ok());
        // A leading dot on an extension is forgiven.
        assert_eq!(parse(&with("extensions = .M")).unwrap().extensions(), ["m"]);
    }

    #[test]
    fn names_must_be_printable_and_short() {
        assert!(parse(&format!("name = {}", "n".repeat(32))).is_ok());
        assert!(parse(&format!("name = {}", "ä".repeat(32))).is_ok());
        let v = ErrorKind::Value("name".into());
        assert_eq!(err(&format!("name = {}", "n".repeat(33))).kind, v);
        assert_eq!(err("name = A\u{202E}B").kind, v);
        assert_eq!(err("name = A\u{200B}B").kind, v);
        assert_eq!(err("name = A\u{7}B").kind, v);
        for c in ['\u{AD}', '\u{180E}', '\u{3164}', '\u{E0041}'] {
            assert_eq!(err(&format!("name = A{c}B")).kind, v, "{c:?}");
        }
        assert!(is_builtin_name("sql"));
        assert!(is_builtin_name("Objective-C"));
        assert!(!is_builtin_name("Pascal"));
    }

    #[test]
    fn nested_comments_need_different_marks() {
        assert_eq!(
            err(&with("block_comment = %% %%\nnested_comments = true")),
            ParseError {
                line: 3,
                kind: ErrorKind::Value("nested_comments".into())
            }
        );
        // Either order of the lines.
        assert_eq!(
            err(&with("nested_comments = true\nblock_comment = ### ###")).line,
            2
        );
        assert!(parse(&with("block_comment = %% %%")).is_ok());
        assert!(parse(&with("block_comment = %{ }%\nnested_comments = true")).is_ok());
    }

    #[test]
    fn a_bom_is_skipped() {
        assert_eq!(parse("\u{feff}name = B").unwrap().name(), "B");
    }

    #[test]
    fn every_token_kind_is_coloured() {
        let l = parse(&with(
            "keywords = let
types = Int
constants = none
functions = print
line_comment = // --
block_comment = (* *)
nested_comments = true
string = \" \" backslash
string = ' ' doubled
string = ` `
string = [[ ]] multiline",
        ))
        .unwrap();
        let src = "let x: Int = none; print(\"a\\\"b\") 'it''s' `r\\` (* a (* b *) c *) [[m\nn]] 0x1F 2.5e-3 // c\n-- d";
        let s = styled(&l, src);
        let has = |t: &str, st| assert!(s.contains(&(t.into(), st)), "{t}: {s:?}");
        has("let", Style::Keyword);
        has("Int", Style::Type);
        has("none", Style::Constant);
        has("print", Style::Function);
        has("\"a\\\"b\"", Style::String);
        has("'it''s'", Style::String);
        has("`r\\`", Style::String);
        has("(* a (* b *) c *)", Style::Comment);
        has("[[m\nn]]", Style::String);
        has("0x1F", Style::Number);
        has("2.5e-3", Style::Number);
        has("// c", Style::Comment);
        has("-- d", Style::Comment);
        assert!(!s.iter().any(|(t, _)| t == "x"), "{s:?}");
    }

    #[test]
    fn case_insensitive_words_and_unnested_comments() {
        let l = parse(PASCAL).unwrap();
        let s = styled(&l, "BEGIN WriteLn(x) { a { b } c END");
        assert!(s.contains(&("BEGIN".into(), Style::Keyword)), "{s:?}");
        assert!(s.contains(&("WriteLn".into(), Style::Function)), "{s:?}");
        // Without nested_comments the first `}` closes the comment.
        assert!(s.contains(&("{ a { b }".into(), Style::Comment)), "{s:?}");
        assert!(s.contains(&("END".into(), Style::Keyword)), "{s:?}");
        // A single-line string ends at the line end.
        let s = styled(&l, "s := 'open\nx");
        assert!(s.contains(&("'open".into(), Style::String)), "{s:?}");
    }

    /// `line_comment_at` (#1123): where a line comment may start.
    #[test]
    fn line_comments_only_where_the_language_allows_them() {
        let src = "# a\n  # b\nP=x#1\nC=#f0 # c\nq=1\t# d\n";
        let comments = |rule: &str| {
            let l = parse(&with(&format!("line_comment = #\n{rule}"))).unwrap();
            let s = styled(&l, src).into_iter();
            s.filter(|(_, st)| *st == Style::Comment)
                .map(|(t, _)| t)
                .collect::<Vec<_>>()
        };
        let anywhere = ["# a", "# b", "#1", "#f0 # c", "# d"];
        assert_eq!(comments(""), anywhere);
        assert_eq!(comments("line_comment_at = anywhere"), anywhere);
        assert_eq!(
            comments("line_comment_at = space"),
            ["# a", "# b", "# c", "# d"]
        );
        assert_eq!(comments("line_comment_at = start"), ["# a", "# b"]);
        for bad in ["", "end", "start space"] {
            let e = err(&with(&format!("line_comment_at = {bad}")));
            assert_eq!(e.kind, ErrorKind::Value("line_comment_at".into()), "{bad}");
        }
    }

    #[test]
    fn case_sensitive_by_default() {
        let l = parse(&with("keywords = if")).unwrap();
        let s = styled(&l, "if IF");
        assert_eq!(s, vec![("if".into(), Style::Keyword)]);
    }

    #[test]
    fn folds_on_braces_parens_and_words() {
        let braces = parse(&with("folds = braces")).unwrap();
        assert_eq!(folds(&braces, "a {\n b\n c\n}\n"), vec![0..3]);
        let parens = parse(&with("folds = parens")).unwrap();
        assert_eq!(folds(&parens, "a (\n b\n c\n)\n"), vec![0..3]);
        let words = parse(PASCAL).unwrap();
        assert_eq!(
            folds(&words, "begin\n  if x then\n  begin\n    y\n  end\nEND.\n"),
            vec![0..5, 2..4]
        );
        let none = parse(&with("folds = none")).unwrap();
        assert!(folds(&none, "a {\n b\n c\n}\n").is_empty());
    }

    #[test]
    fn unclosed_multiline_runs_to_the_end() {
        let l = parse(&with("string = [[ ]] multiline\nblock_comment = /* */")).unwrap();
        let s = styled(&l, "x [[ a\nb");
        assert!(s.contains(&("[[ a\nb".into(), Style::String)), "{s:?}");
        let s = styled(&l, "x /* a\nb");
        assert!(s.contains(&("/* a\nb".into(), Style::Comment)), "{s:?}");
    }

    #[test]
    fn longer_string_openers_first() {
        let l = parse(&with("string = \" \"\nstring = \"\"\" \"\"\" multiline")).unwrap();
        let s = styled(&l, "\"\"\"a\n\"b\"\"\"");
        assert_eq!(s, vec![("\"\"\"a\n\"b\"\"\"".into(), Style::String)]);
    }

    #[test]
    fn detection_prefers_file_names_then_extensions_in_file_order() {
        let a = Arc::new(parse("name = A\nextensions = m x\nfilenames = Buildfile").unwrap());
        let b = Arc::new(parse("name = B\nextensions = m y").unwrap());
        let c = Arc::new(parse("name = C\nfilenames = special.m").unwrap());
        let langs = vec![a, b, c];
        let d = |p: &str| detect(&langs, Path::new(p)).map(|l| l.name().to_owned());
        assert_eq!(
            d("dir/f.M").as_deref(),
            Some("A"),
            "first by file name wins"
        );
        assert_eq!(d("f.y").as_deref(), Some("B"));
        assert_eq!(
            d("special.m").as_deref(),
            Some("C"),
            "file name before extension"
        );
        assert_eq!(d("BUILDFILE").as_deref(), Some("A"));
        assert_eq!(d("f.rs"), None);
        assert_eq!(d("noext"), None);
        assert_eq!(detect(&[], Path::new("f.m")), None);
    }

    /// Lexing the same text again gives the same result with no state
    /// kept between calls.
    #[test]
    fn spans_are_ordered_on_char_boundaries() {
        let l = parse(PASCAL).unwrap();
        for src in [
            "",
            "'",
            "{",
            "(*",
            "ä'ö",
            "begin\u{feff}end",
            "x := 'ä''ö';\r\n",
        ] {
            let s = Highlighter::new()
                .analyze(
                    Language::User(Arc::new(l.clone())),
                    src.to_owned(),
                    None,
                    None,
                )
                .unwrap();
            let mut last = 0;
            for sp in s.spans() {
                assert!(sp.range.start >= last && sp.range.end > sp.range.start);
                assert!(src.is_char_boundary(sp.range.start) && src.is_char_boundary(sp.range.end));
                last = sp.range.end;
            }
        }
    }

    /// The largest spec a 64 KB file allows, on 1 MB of text: compare with
    /// `lexer_throughput` (SQL).
    /// `cargo test --release -p text3-language user_lexer_throughput -- --ignored --nocapture`
    #[test]
    #[ignore = "benchmark"]
    fn user_lexer_throughput() {
        let words = |prefix: &str, n: usize| {
            (0..n)
                .map(|i| format!("{prefix}{i:05}"))
                .collect::<Vec<_>>()
                .join(" ")
        };
        // About 2,000 words in each of the four lists: just under 64 KB.
        let file = format!(
            "name = Big\ncase_sensitive = false\nline_comment = // -- ; #\nblock_comment = /* */\nblock_comment = (* *)\nstring = \"\"\" \"\"\" multiline\nstring = \" \" backslash\nstring = ' ' doubled\nstring = ` `\nkeywords = {}\ntypes = {}\nconstants = {}\nfunctions = {}\nfold_open = begin case record try\nfold_close = end\n",
            words("kw", 1900),
            words("ty", 1900),
            words("co", 1900),
            words("fn", 1900)
        );
        assert!(file.len() <= 64 * 1024, "{}", file.len());
        let l = Language::User(Arc::new(parse(&file).unwrap()));
        let unit = "begin kw00042 x := ty01000(co00007, 'it''s', \"a\\\"b\") -- c\n  fn01899(1.5e3) /* b */ (* p *) end;\n";
        let src = unit.repeat(1024 * 1024 / unit.len());
        let mut h = Highlighter::new();
        let t = std::time::Instant::now();
        let s = h.analyze(l, src.clone(), None, None).unwrap();
        let secs = t.elapsed().as_secs_f64();
        println!(
            "user spec ({} bytes): {} spans, {:.1} ms for {:.1} MB ({:.0} MB/s)",
            file.len(),
            s.spans().len(),
            secs * 1e3,
            src.len() as f64 / 1e6,
            src.len() as f64 / 1e6 / secs
        );
    }
}
