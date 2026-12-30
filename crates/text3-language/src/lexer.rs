//! A small table-driven lexer for languages whose Tree-sitter grammars
//! are too large to bundle (SQL alone would add about 13 MB). It colours
//! keywords, strings, comments, numbers and a few language-specific
//! tokens, and folds on brackets or keyword pairs, the way Scintilla
//! lexers do. It has no syntax tree: symbols are not listed and the whole
//! text is lexed again after an edit (about 70 MB/s on SQL on an Apple
//! M5, `lexer_throughput`: 15 ms for a 1 MB file, in the background).

use std::ops::Range;
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::{HighlightError, Span, Style};

/// How a string's delimiter is escaped inside it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Escape {
    /// `\"`.
    Backslash,
    /// `` `" `` (PowerShell).
    Backtick,
    /// `''` (SQL).
    Doubled,
    /// Raw strings.
    None,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct Str<'a> {
    pub open: &'a str,
    pub close: &'a str,
    pub escape: Escape,
    /// May span lines; otherwise an unclosed string ends at the line end.
    pub multiline: bool,
    pub style: Style,
}

const fn s(
    open: &'static str,
    close: &'static str,
    escape: Escape,
    multiline: bool,
) -> Str<'static> {
    Str {
        open,
        close,
        escape,
        multiline,
        style: Style::String,
    }
}

/// What opens and closes a fold.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Folds<'a> {
    None,
    /// `{ … }`.
    Braces,
    /// `( … )`.
    Parens,
    /// Keyword pairs, as Elixir's `do … end`.
    Words(&'a [&'a str], &'a str),
}

/// Where a line comment may start, outside strings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CommentAt {
    Anywhere,
    /// First on a line or after white space (`#` in a `.env` file).
    Space,
    /// Only spaces before it on its line (`#` in a Dockerfile).
    Start,
}

/// One language's lexical rules: the bundled ones below are `'static`,
/// a user's `.language` file borrows from its owner (crate::user). Word
/// lists are sorted (byte order) and, for case-insensitive languages,
/// lower case.
#[derive(Debug)]
pub(crate) struct Spec<'a> {
    pub line_comments: &'a [&'a str],
    pub comment_at: CommentAt,
    pub block_comments: &'a [(&'a str, &'a str)],
    pub nested_comments: bool,
    /// Longer openers first (`"""` before `"`).
    pub strings: &'a [Str<'a>],
    pub keywords: &'a [&'a str],
    pub constants: &'a [&'a str],
    pub types: &'a [&'a str],
    /// Words coloured as functions (a user's `functions` list).
    pub functions: &'a [&'a str],
    pub case_insensitive: bool,
    /// `String`, `NSView`, `Enum.map`: capitalised words are types.
    pub capitalized_types: bool,
    /// `name(` is a function call.
    pub calls: bool,
    /// `@name`: attributes or annotations (`Some(Style::Attribute)`), or
    /// Objective-C's `@interface` keywords.
    pub at_words: Option<Style>,
    /// `#if`, `#import`, `#selector` are keywords.
    pub hash_words: bool,
    /// Variable sigils: `$x`, `@list`, `%hash`, `${VAR}`.
    pub sigils: &'a [u8],
    /// Elixir atoms (`:ok`) and keyword keys (`do:`).
    pub atoms: bool,
    /// Characters an identifier may contain after its start (`x'`, `ok?`).
    pub ident_extra: &'a [u8],
    /// R's raw strings: `r"(…)"`, `R'[…]'`, `r"--{…}--"`.
    pub r_raw_strings: bool,
    /// Perl's POD blocks (`=pod` … `=cut`) are comments.
    pub pod: bool,
    pub folds: Folds<'a>,
}

impl Spec<'static> {
    pub(crate) const BASE: Spec<'static> = Spec {
        line_comments: &[],
        comment_at: CommentAt::Anywhere,
        block_comments: &[],
        nested_comments: false,
        strings: &[],
        keywords: &[],
        constants: &[],
        types: &[],
        functions: &[],
        case_insensitive: false,
        capitalized_types: false,
        calls: false,
        at_words: None,
        hash_words: false,
        sigils: &[],
        atoms: false,
        ident_extra: &[],
        r_raw_strings: false,
        pod: false,
        folds: Folds::None,
    };
}

/// Check for cancellation every this many bytes.
const CANCEL_EVERY: usize = 1 << 16;

fn ident_start(b: u8) -> bool {
    b.is_ascii_alphabetic() || b == b'_' || b >= 0x80
}

fn ident_continue(spec: &Spec, b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b >= 0x80 || spec.ident_extra.contains(&b)
}

fn in_list(list: &[&str], word: &str) -> bool {
    list.binary_search(&word).is_ok()
}

/// Spans and fold ranges (lines, as [`crate::Highlighter::folds`]) of
/// `source`.
pub(crate) fn lex(
    spec: &Spec,
    source: &[u8],
    cancel: Option<&AtomicUsize>,
) -> Result<(Vec<Span>, Vec<Range<usize>>), HighlightError> {
    let mut l = Lexer {
        spec,
        src: source,
        pos: 0,
        line: 0,
        line_start: true,
        spans: Vec::new(),
        open: Vec::new(),
        folds: Vec::new(),
        lower: String::new(),
    };
    let mut next_check = CANCEL_EVERY;
    while l.pos < source.len() {
        if l.pos >= next_check {
            next_check = l.pos + CANCEL_EVERY;
            if cancel.is_some_and(|c| c.load(Ordering::Acquire) != 0) {
                return Err(HighlightError::Cancelled);
            }
        }
        l.step();
    }
    let mut folds = l.folds;
    // The outermost fold per start line, sorted by start.
    folds.sort_by(|a, b| a.start.cmp(&b.start).then(b.end.cmp(&a.end)));
    folds.dedup_by_key(|f| f.start);
    Ok((l.spans, folds))
}

struct Lexer<'a> {
    spec: &'a Spec<'a>,
    src: &'a [u8],
    pos: usize,
    /// Line of `pos`.
    line: usize,
    /// Only spaces since the last line break.
    line_start: bool,
    spans: Vec<Span>,
    /// Lines of the fold openers not closed yet.
    open: Vec<usize>,
    folds: Vec<Range<usize>>,
    /// Scratch for case-insensitive word lookups.
    lower: String,
}

impl Lexer<'_> {
    fn at(&self, s: &str) -> bool {
        self.src[self.pos..].starts_with(s.as_bytes())
    }

    fn peek(&self, ahead: usize) -> Option<u8> {
        self.src.get(self.pos + ahead).copied()
    }

    /// Move to `end`, counting lines, and colour what was passed.
    fn emit(&mut self, end: usize, style: Option<Style>) {
        let start = self.pos;
        let end = end.min(self.src.len());
        let newlines = self.src[start..end].iter().filter(|&&b| b == b'\n').count();
        if newlines > 0 {
            self.line += newlines;
            self.line_start = self.src[start..end]
                .iter()
                .rev()
                .take_while(|&&b| b != b'\n')
                .all(|b| b.is_ascii_whitespace());
        } else if end > start {
            self.line_start = false;
        }
        if let Some(style) = style
            && end > start
        {
            self.spans.push(Span {
                range: start..end,
                style,
            });
        }
        self.pos = end;
    }

    fn open_fold(&mut self) {
        self.open.push(self.line);
    }

    fn close_fold(&mut self) {
        if let Some(start) = self.open.pop()
            && self.line >= start + 2
        {
            self.folds.push(start..self.line);
        }
    }

    fn line_end(&self) -> usize {
        self.src[self.pos..]
            .iter()
            .position(|&b| b == b'\n')
            .map_or(self.src.len(), |i| self.pos + i)
    }

    fn step(&mut self) {
        let spec = self.spec;
        let b = self.src[self.pos];
        if b == b'\n' {
            self.pos += 1;
            self.line += 1;
            self.line_start = true;
            return;
        }
        if b == b' ' || b == b'\t' || b == b'\r' {
            // A run of spaces keeps `line_start` as it was.
            while matches!(self.src.get(self.pos), Some(b' ' | b'\t' | b'\r')) {
                self.pos += 1;
            }
            return;
        }
        // Perl POD: `=word` at a line start up to a `=cut` line.
        if spec.pod
            && self.line_start
            && b == b'='
            && self.peek(1).is_some_and(|c| c.is_ascii_alphabetic())
            && (self.pos == 0 || self.src[self.pos - 1] == b'\n')
        {
            let rest = &self.src[self.pos..];
            let mut end = self.src.len();
            let mut i = 0;
            while let Some(nl) = rest[i..].iter().position(|&c| c == b'\n') {
                let next = i + nl + 1;
                if rest[next..].starts_with(b"=cut") {
                    let after = rest[next..]
                        .iter()
                        .position(|&c| c == b'\n')
                        .map_or(rest.len(), |p| next + p);
                    end = self.pos + after;
                    break;
                }
                i = next;
            }
            self.emit(end, Some(Style::Comment));
            return;
        }
        for &(open, close) in spec.block_comments {
            if self.at(open) {
                let end = self.block_comment_end(open, close);
                self.emit(end, Some(Style::Comment));
                return;
            }
        }
        let comment = match spec.comment_at {
            CommentAt::Anywhere => true,
            CommentAt::Space => self.pos == 0 || self.src[self.pos - 1].is_ascii_whitespace(),
            CommentAt::Start => self.line_start,
        };
        if comment {
            for &lc in spec.line_comments {
                if self.at(lc) {
                    let end = self.line_end();
                    self.emit(end, Some(Style::Comment));
                    return;
                }
            }
        }
        if spec.r_raw_strings
            && matches!(b, b'r' | b'R')
            && !self.after_ident()
            && let Some(end) = self.r_raw_end()
        {
            self.emit(end, Some(Style::String));
            return;
        }
        for st in spec.strings {
            if self.at(st.open) {
                let end = self.string_end(st);
                self.emit(end, Some(st.style));
                return;
            }
        }
        if b.is_ascii_digit()
            || (b == b'.'
                && self.peek(1).is_some_and(|c| c.is_ascii_digit())
                && !self.after_ident())
        {
            let end = self.number_end();
            self.emit(end, Some(Style::Number));
            return;
        }
        if ident_start(b) {
            self.word();
            return;
        }
        if let Some(style) = spec.at_words
            && b == b'@'
            && self.peek(1).is_some_and(ident_start)
        {
            let end = self.ident_end(self.pos + 1);
            self.emit(end, Some(style));
            return;
        }
        if spec.hash_words && b == b'#' && self.peek(1).is_some_and(ident_start) {
            let end = self.ident_end(self.pos + 1);
            self.emit(end, Some(Style::Keyword));
            return;
        }
        if spec.sigils.contains(&b) {
            match self.peek(1) {
                Some(c) if ident_start(c) => {
                    let end = self.ident_end(self.pos + 1);
                    self.emit(end, Some(Style::Variable));
                    return;
                }
                // `${VAR}` (shell-like), `$#array` (Perl).
                Some(b'{') if b == b'$' => {
                    let end = self.src[self.pos..]
                        .iter()
                        .position(|&c| c == b'}' || c == b'\n')
                        .map_or(self.src.len(), |i| {
                            self.pos + i + usize::from(self.src[self.pos + i] == b'}')
                        });
                    self.emit(end, Some(Style::Variable));
                    return;
                }
                Some(b'#') if b == b'$' => {
                    let end = self.ident_end(self.pos + 2);
                    self.emit(end, Some(Style::Variable));
                    return;
                }
                _ => {}
            }
        }
        if spec.atoms && b == b':' && self.peek(1).is_some_and(ident_start) && !self.after_ident() {
            let end = self.ident_end(self.pos + 1);
            self.emit(end, Some(Style::Constant));
            return;
        }
        match (spec.folds, b) {
            (Folds::Braces, b'{') | (Folds::Parens, b'(') => self.open_fold(),
            (Folds::Braces, b'}') | (Folds::Parens, b')') => self.close_fold(),
            _ => {}
        }
        // Anything else is one plain ASCII character: bytes from 0x80 up
        // start words.
        self.emit(self.pos + 1, None);
    }

    /// The previous byte belongs to a word (`a.5` is not a number, `x :y`
    /// is an atom but `x:y` is not).
    fn after_ident(&self) -> bool {
        self.pos > 0 && ident_continue(self.spec, self.src[self.pos - 1])
    }

    fn ident_end(&self, from: usize) -> usize {
        let mut end = from;
        while end < self.src.len() && ident_continue(self.spec, self.src[end]) {
            end += 1;
        }
        end
    }

    fn word(&mut self) {
        let spec = self.spec;
        let end = self.ident_end(self.pos);
        // Within the source, ends at ASCII bytes: always a char boundary.
        let word = std::str::from_utf8(&self.src[self.pos..end]).unwrap_or("");
        let key = if spec.case_insensitive {
            self.lower.clear();
            self.lower.push_str(word);
            self.lower.make_ascii_lowercase();
            self.lower.as_str()
        } else {
            word
        };
        let next = self.src.get(end).copied();
        let style = if spec.atoms && next == Some(b':') && self.src.get(end + 1) != Some(&b':') {
            // Elixir keyword keys: `do: x`, `name: "a"`.
            Some(Style::Constant)
        } else if in_list(spec.keywords, key) {
            Some(Style::Keyword)
        } else if in_list(spec.constants, key) {
            Some(Style::Constant)
        } else if in_list(spec.types, key) {
            Some(Style::Type)
        } else if in_list(spec.functions, key) || (spec.calls && next == Some(b'(')) {
            Some(Style::Function)
        } else if spec.capitalized_types && word.as_bytes()[0].is_ascii_uppercase() {
            Some(Style::Type)
        } else {
            None
        };
        if let Folds::Words(opens, close) = spec.folds
            && style == Some(Style::Keyword)
        {
            if opens.contains(&key) {
                self.open_fold();
            } else if key == close {
                self.close_fold();
            }
        }
        self.emit(end, style);
    }

    fn block_comment_end(&self, open: &str, close: &str) -> usize {
        let src = self.src;
        let mut depth = 0usize;
        let mut i = self.pos;
        while i < src.len() {
            if src[i..].starts_with(open.as_bytes()) && (depth == 0 || self.spec.nested_comments) {
                depth += 1;
                i += open.len();
            } else if src[i..].starts_with(close.as_bytes()) {
                depth -= 1;
                i += close.len();
                if depth == 0 {
                    return i;
                }
            } else {
                i += 1;
            }
        }
        src.len()
    }

    /// The end of an R raw string starting at `r`/`R`: a quote, dashes, an
    /// opening bracket, the text, the closing bracket, the same dashes and
    /// quote. An unclosed one runs to the end of the text.
    fn r_raw_end(&self) -> Option<usize> {
        let src = self.src;
        let quote = *src.get(self.pos + 1)?;
        if quote != b'"' && quote != b'\'' {
            return None;
        }
        let mut i = self.pos + 2;
        while src.get(i) == Some(&b'-') {
            i += 1;
        }
        let dashes = i - (self.pos + 2);
        let close = match src.get(i)? {
            b'(' => b')',
            b'[' => b']',
            b'{' => b'}',
            _ => return None,
        };
        i += 1;
        while i < src.len() {
            if src[i] == close {
                let rest = &src[i + 1..];
                if rest.len() > dashes
                    && rest[..dashes].iter().all(|&c| c == b'-')
                    && rest[dashes] == quote
                {
                    return Some(i + dashes + 2);
                }
            }
            i += 1;
        }
        Some(src.len())
    }

    fn string_end(&self, st: &Str) -> usize {
        let src = self.src;
        let mut i = self.pos + st.open.len();
        while i < src.len() {
            let c = src[i];
            if c == b'\n' && !st.multiline {
                return i;
            }
            let esc = match st.escape {
                Escape::Backslash => Some(b'\\'),
                Escape::Backtick => Some(b'`'),
                _ => None,
            };
            if esc == Some(c) {
                // Keep a line break after a backslash inside the string only
                // where strings may span lines.
                if src.get(i + 1) == Some(&b'\n') && !st.multiline {
                    return i + 1;
                }
                i += 2;
                continue;
            }
            if src[i..].starts_with(st.close.as_bytes()) {
                if st.escape == Escape::Doubled
                    && src[i + st.close.len()..].starts_with(st.close.as_bytes())
                {
                    i += 2 * st.close.len();
                    continue;
                }
                return i + st.close.len();
            }
            i += 1;
        }
        src.len().min(i)
    }

    fn number_end(&self) -> usize {
        let src = self.src;
        let mut i = self.pos;
        while i < src.len() {
            let c = src[i];
            if c.is_ascii_alphanumeric() || c == b'_' {
                // An exponent's sign: 1e-5, 0x1p+3.
                if matches!(c, b'e' | b'E' | b'p' | b'P')
                    && matches!(src.get(i + 1), Some(b'+' | b'-'))
                    && src.get(i + 2).is_some_and(u8::is_ascii_digit)
                {
                    i += 2;
                }
                i += 1;
            } else if c == b'.'
                && src.get(i + 1).is_some_and(u8::is_ascii_digit)
                && !src[self.pos..i].contains(&b'.')
            {
                // One decimal point; `1..10` is a range.
                i += 1;
            } else {
                break;
            }
        }
        i
    }
}

// Word lists: sorted, as `in_list` searches them (a test checks).

pub(crate) static SQL: Spec<'static> = Spec {
    line_comments: &["--"],
    block_comments: &[("/*", "*/")],
    strings: &[
        s("'", "'", Escape::Doubled, true),
        Str {
            style: Style::Property,
            ..s("\"", "\"", Escape::Doubled, false)
        },
        Str {
            style: Style::Property,
            ..s("`", "`", Escape::Doubled, false)
        },
    ],
    keywords: &[
        "add",
        "all",
        "alter",
        "and",
        "any",
        "as",
        "asc",
        "begin",
        "between",
        "by",
        "case",
        "cast",
        "check",
        "column",
        "commit",
        "constraint",
        "create",
        "cross",
        "database",
        "declare",
        "default",
        "delete",
        "desc",
        "distinct",
        "drop",
        "else",
        "end",
        "except",
        "exec",
        "execute",
        "exists",
        "foreign",
        "from",
        "full",
        "function",
        "grant",
        "group",
        "having",
        "if",
        "in",
        "index",
        "inner",
        "insert",
        "intersect",
        "into",
        "is",
        "join",
        "key",
        "left",
        "like",
        "limit",
        "merge",
        "natural",
        "not",
        "offset",
        "on",
        "or",
        "order",
        "outer",
        "over",
        "partition",
        "primary",
        "procedure",
        "references",
        "replace",
        "return",
        "returning",
        "returns",
        "revoke",
        "right",
        "rollback",
        "schema",
        "select",
        "set",
        "table",
        "then",
        "to",
        "top",
        "transaction",
        "trigger",
        "truncate",
        "union",
        "unique",
        "update",
        "using",
        "values",
        "view",
        "when",
        "where",
        "while",
        "window",
        "with",
    ],
    constants: &["false", "null", "true"],
    types: &[
        "bigint",
        "binary",
        "bit",
        "blob",
        "boolean",
        "char",
        "date",
        "datetime",
        "decimal",
        "double",
        "float",
        "int",
        "integer",
        "interval",
        "json",
        "jsonb",
        "money",
        "nchar",
        "numeric",
        "nvarchar",
        "real",
        "serial",
        "smallint",
        "text",
        "time",
        "timestamp",
        "tinyint",
        "uuid",
        "varbinary",
        "varchar",
    ],
    case_insensitive: true,
    calls: true,
    folds: Folds::Parens,
    ..Spec::BASE
};

const C_STYLE_COMMENTS: &[(&str, &str)] = &[("/*", "*/")];

pub(crate) static KOTLIN: Spec<'static> = Spec {
    line_comments: &["//"],
    block_comments: C_STYLE_COMMENTS,
    nested_comments: true,
    strings: &[
        s("\"\"\"", "\"\"\"", Escape::None, true),
        s("\"", "\"", Escape::Backslash, false),
        s("'", "'", Escape::Backslash, false),
    ],
    keywords: &[
        "abstract",
        "actual",
        "annotation",
        "as",
        "break",
        "by",
        "catch",
        "class",
        "companion",
        "const",
        "constructor",
        "continue",
        "crossinline",
        "data",
        "do",
        "else",
        "enum",
        "expect",
        "external",
        "final",
        "finally",
        "for",
        "fun",
        "get",
        "if",
        "import",
        "in",
        "infix",
        "init",
        "inline",
        "inner",
        "interface",
        "internal",
        "is",
        "lateinit",
        "noinline",
        "object",
        "open",
        "operator",
        "out",
        "override",
        "package",
        "private",
        "protected",
        "public",
        "reified",
        "return",
        "sealed",
        "set",
        "super",
        "suspend",
        "tailrec",
        "this",
        "throw",
        "try",
        "typealias",
        "val",
        "value",
        "var",
        "vararg",
        "when",
        "where",
        "while",
    ],
    constants: &["false", "null", "true"],
    capitalized_types: true,
    calls: true,
    at_words: Some(Style::Attribute),
    folds: Folds::Braces,
    ..Spec::BASE
};

pub(crate) static SWIFT: Spec<'static> = Spec {
    line_comments: &["//"],
    block_comments: C_STYLE_COMMENTS,
    nested_comments: true,
    strings: &[
        s("\"\"\"", "\"\"\"", Escape::Backslash, true),
        s("\"", "\"", Escape::Backslash, false),
    ],
    keywords: &[
        "Self",
        "actor",
        "any",
        "as",
        "associatedtype",
        "async",
        "await",
        "break",
        "case",
        "catch",
        "class",
        "continue",
        "convenience",
        "default",
        "defer",
        "deinit",
        "didSet",
        "do",
        "dynamic",
        "else",
        "enum",
        "extension",
        "fallthrough",
        "fileprivate",
        "final",
        "for",
        "func",
        "get",
        "guard",
        "if",
        "import",
        "in",
        "indirect",
        "infix",
        "init",
        "inout",
        "internal",
        "is",
        "lazy",
        "let",
        "mutating",
        "nonisolated",
        "nonmutating",
        "open",
        "operator",
        "optional",
        "override",
        "postfix",
        "precedencegroup",
        "prefix",
        "private",
        "protocol",
        "public",
        "repeat",
        "required",
        "rethrows",
        "return",
        "self",
        "set",
        "some",
        "static",
        "struct",
        "subscript",
        "super",
        "switch",
        "throw",
        "throws",
        "try",
        "typealias",
        "unowned",
        "var",
        "weak",
        "where",
        "while",
        "willSet",
    ],
    constants: &["false", "nil", "true"],
    capitalized_types: true,
    calls: true,
    at_words: Some(Style::Attribute),
    hash_words: true,
    folds: Folds::Braces,
    ..Spec::BASE
};

pub(crate) static DART: Spec<'static> = Spec {
    line_comments: &["//"],
    block_comments: C_STYLE_COMMENTS,
    nested_comments: true,
    strings: &[
        s("'''", "'''", Escape::Backslash, true),
        s("\"\"\"", "\"\"\"", Escape::Backslash, true),
        s("'", "'", Escape::Backslash, false),
        s("\"", "\"", Escape::Backslash, false),
    ],
    keywords: &[
        "Function",
        "abstract",
        "as",
        "assert",
        "async",
        "await",
        "base",
        "break",
        "case",
        "catch",
        "class",
        "const",
        "continue",
        "covariant",
        "default",
        "deferred",
        "do",
        "dynamic",
        "else",
        "enum",
        "export",
        "extends",
        "extension",
        "external",
        "factory",
        "final",
        "finally",
        "for",
        "get",
        "hide",
        "if",
        "implements",
        "import",
        "in",
        "interface",
        "is",
        "late",
        "library",
        "mixin",
        "new",
        "on",
        "operator",
        "part",
        "required",
        "rethrow",
        "return",
        "sealed",
        "set",
        "show",
        "static",
        "super",
        "switch",
        "sync",
        "this",
        "throw",
        "try",
        "typedef",
        "var",
        "void",
        "when",
        "while",
        "with",
        "yield",
    ],
    constants: &["false", "null", "true"],
    capitalized_types: true,
    calls: true,
    at_words: Some(Style::Attribute),
    folds: Folds::Braces,
    ..Spec::BASE
};

/// Groovy (Gradle build files, Jenkins pipelines). Slashy strings
/// (`/…/`) and dollar-slashy strings (`$/…/$`) are left out: they
/// look like division.
pub(crate) static GROOVY: Spec<'static> = Spec {
    line_comments: &["//"],
    block_comments: C_STYLE_COMMENTS,
    strings: &[
        s("'''", "'''", Escape::Backslash, true),
        s("\"\"\"", "\"\"\"", Escape::Backslash, true),
        s("'", "'", Escape::Backslash, false),
        s("\"", "\"", Escape::Backslash, false),
    ],
    keywords: &[
        "abstract",
        "as",
        "assert",
        "break",
        "case",
        "catch",
        "class",
        "const",
        "continue",
        "def",
        "default",
        "do",
        "else",
        "enum",
        "extends",
        "final",
        "finally",
        "for",
        "goto",
        "if",
        "implements",
        "import",
        "in",
        "instanceof",
        "interface",
        "native",
        "new",
        "package",
        "permits",
        "private",
        "protected",
        "public",
        "record",
        "return",
        "sealed",
        "static",
        "strictfp",
        "super",
        "switch",
        "synchronized",
        "this",
        "threadsafe",
        "throw",
        "throws",
        "trait",
        "transient",
        "try",
        "var",
        "void",
        "volatile",
        "while",
        "yield",
    ],
    constants: &["false", "null", "true"],
    types: &[
        "boolean", "byte", "char", "double", "float", "int", "long", "short",
    ],
    capitalized_types: true,
    calls: true,
    at_words: Some(Style::Attribute),
    folds: Folds::Braces,
    ..Spec::BASE
};

pub(crate) static SCALA: Spec<'static> = Spec {
    line_comments: &["//"],
    block_comments: C_STYLE_COMMENTS,
    nested_comments: true,
    strings: &[
        s("\"\"\"", "\"\"\"", Escape::None, true),
        s("\"", "\"", Escape::Backslash, false),
        s("'", "'", Escape::Backslash, false),
    ],
    keywords: &[
        "abstract",
        "case",
        "catch",
        "class",
        "def",
        "do",
        "else",
        "enum",
        "export",
        "extends",
        "final",
        "finally",
        "for",
        "forSome",
        "given",
        "if",
        "implicit",
        "import",
        "lazy",
        "match",
        "new",
        "object",
        "override",
        "package",
        "private",
        "protected",
        "return",
        "sealed",
        "super",
        "then",
        "this",
        "throw",
        "trait",
        "try",
        "type",
        "using",
        "val",
        "var",
        "while",
        "with",
        "yield",
    ],
    constants: &["false", "null", "true"],
    capitalized_types: true,
    calls: true,
    at_words: Some(Style::Attribute),
    folds: Folds::Braces,
    ..Spec::BASE
};

pub(crate) static HASKELL: Spec<'static> = Spec {
    line_comments: &["--"],
    block_comments: &[("{-", "-}")],
    nested_comments: true,
    strings: &[
        s("\"", "\"", Escape::Backslash, false),
        s("'", "'", Escape::Backslash, false),
    ],
    keywords: &[
        "as",
        "case",
        "class",
        "data",
        "default",
        "deriving",
        "do",
        "else",
        "family",
        "forall",
        "foreign",
        "hiding",
        "if",
        "import",
        "in",
        "infix",
        "infixl",
        "infixr",
        "instance",
        "let",
        "mdo",
        "module",
        "newtype",
        "of",
        "proc",
        "qualified",
        "rec",
        "then",
        "type",
        "where",
    ],
    capitalized_types: true,
    ident_extra: b"'",
    ..Spec::BASE
};

pub(crate) static ELIXIR: Spec<'static> = Spec {
    line_comments: &["#"],
    strings: &[
        s("\"\"\"", "\"\"\"", Escape::Backslash, true),
        s("'''", "'''", Escape::Backslash, true),
        s("\"", "\"", Escape::Backslash, true),
        s("'", "'", Escape::Backslash, true),
    ],
    keywords: &[
        "after",
        "alias",
        "and",
        "case",
        "catch",
        "cond",
        "def",
        "defdelegate",
        "defexception",
        "defguard",
        "defimpl",
        "defmacro",
        "defmacrop",
        "defmodule",
        "defp",
        "defprotocol",
        "defstruct",
        "do",
        "else",
        "end",
        "fn",
        "for",
        "if",
        "import",
        "in",
        "not",
        "or",
        "quote",
        "raise",
        "receive",
        "require",
        "rescue",
        "try",
        "unless",
        "unquote",
        "use",
        "when",
        "with",
    ],
    constants: &["false", "nil", "true"],
    capitalized_types: true,
    calls: true,
    at_words: Some(Style::Attribute),
    atoms: true,
    ident_extra: b"?!",
    folds: Folds::Words(&["do", "fn"], "end"),
    ..Spec::BASE
};

pub(crate) static PERL: Spec<'static> = Spec {
    line_comments: &["#"],
    strings: &[
        s("\"", "\"", Escape::Backslash, true),
        s("'", "'", Escape::Backslash, true),
        s("`", "`", Escape::Backslash, true),
    ],
    keywords: &[
        "and", "cmp", "continue", "default", "do", "else", "elsif", "eq", "for", "foreach", "ge",
        "given", "goto", "gt", "if", "last", "le", "local", "lt", "my", "ne", "next", "no", "not",
        "or", "our", "package", "redo", "require", "return", "state", "sub", "unless", "until",
        "use", "when", "while", "xor",
    ],
    calls: true,
    sigils: b"$@%",
    pod: true,
    folds: Folds::Braces,
    ..Spec::BASE
};

pub(crate) static OBJECTIVE_C: Spec<'static> = Spec {
    line_comments: &["//"],
    block_comments: C_STYLE_COMMENTS,
    strings: &[
        s("\"", "\"", Escape::Backslash, false),
        s("'", "'", Escape::Backslash, false),
    ],
    keywords: &[
        "auto",
        "break",
        "case",
        "const",
        "continue",
        "default",
        "do",
        "else",
        "enum",
        "extern",
        "for",
        "goto",
        "id",
        "if",
        "inline",
        "instancetype",
        "nonatomic",
        "register",
        "restrict",
        "return",
        "self",
        "sizeof",
        "static",
        "struct",
        "super",
        "switch",
        "typedef",
        "union",
        "volatile",
        "while",
    ],
    constants: &["NO", "NULL", "Nil", "YES", "false", "nil", "true"],
    types: &[
        "BOOL", "Class", "SEL", "bool", "char", "double", "float", "int", "long", "short",
        "signed", "unsigned", "void",
    ],
    capitalized_types: true,
    calls: true,
    at_words: Some(Style::Keyword),
    hash_words: true,
    folds: Folds::Braces,
    ..Spec::BASE
};

pub(crate) static DOCKERFILE: Spec<'static> = Spec {
    line_comments: &["#"],
    comment_at: CommentAt::Start,
    strings: &[
        s("\"", "\"", Escape::Backslash, false),
        s("'", "'", Escape::None, false),
    ],
    keywords: &[
        "ADD",
        "ARG",
        "AS",
        "CMD",
        "COPY",
        "ENTRYPOINT",
        "ENV",
        "EXPOSE",
        "FROM",
        "HEALTHCHECK",
        "LABEL",
        "MAINTAINER",
        "ONBUILD",
        "RUN",
        "SHELL",
        "STOPSIGNAL",
        "USER",
        "VOLUME",
        "WORKDIR",
    ],
    sigils: b"$",
    ..Spec::BASE
};

pub(crate) static ZIG: Spec<'static> = Spec {
    line_comments: &["//"],
    strings: &[
        // Multiline string: each line starts with `\\` and runs to its end.
        s("\\\\", "\n", Escape::None, true),
        s("\"", "\"", Escape::Backslash, false),
        s("'", "'", Escape::Backslash, false),
    ],
    keywords: &[
        "addrspace",
        "align",
        "allowzero",
        "and",
        "anyframe",
        "anytype",
        "asm",
        "async",
        "await",
        "break",
        "callconv",
        "catch",
        "comptime",
        "const",
        "continue",
        "defer",
        "else",
        "enum",
        "errdefer",
        "error",
        "export",
        "extern",
        "fn",
        "for",
        "if",
        "inline",
        "linksection",
        "noalias",
        "noinline",
        "nosuspend",
        "opaque",
        "or",
        "orelse",
        "packed",
        "pub",
        "resume",
        "return",
        "struct",
        "suspend",
        "switch",
        "test",
        "threadlocal",
        "try",
        "union",
        "unreachable",
        "usingnamespace",
        "var",
        "volatile",
        "while",
    ],
    constants: &["false", "null", "true", "undefined"],
    types: &[
        "anyerror",
        "anyopaque",
        "bool",
        "c_char",
        "c_int",
        "c_long",
        "c_longdouble",
        "c_longlong",
        "c_short",
        "c_uint",
        "c_ulong",
        "c_ulonglong",
        "c_ushort",
        "comptime_float",
        "comptime_int",
        "f128",
        "f16",
        "f32",
        "f64",
        "f80",
        "i128",
        "i16",
        "i32",
        "i64",
        "i8",
        "isize",
        "noreturn",
        "type",
        "u128",
        "u16",
        "u32",
        "u64",
        "u8",
        "usize",
        "void",
    ],
    capitalized_types: true,
    calls: true,
    // Builtins: `@import`, `@intCast`.
    at_words: Some(Style::Function),
    folds: Folds::Braces,
    ..Spec::BASE
};

pub(crate) static R: Spec<'static> = Spec {
    line_comments: &["#"],
    strings: &[
        s("\"", "\"", Escape::Backslash, true),
        s("'", "'", Escape::Backslash, true),
    ],
    keywords: &[
        "break", "else", "for", "function", "if", "in", "next", "repeat", "while",
    ],
    constants: &[
        "FALSE",
        "Inf",
        "NA",
        "NA_character_",
        "NA_complex_",
        "NA_integer_",
        "NA_real_",
        "NULL",
        "NaN",
        "TRUE",
    ],
    calls: true,
    // `is.na`, `data.frame`, `my_var`.
    ident_extra: b".",
    r_raw_strings: true,
    folds: Folds::Braces,
    ..Spec::BASE
};

pub(crate) static POWERSHELL: Spec<'static> = Spec {
    line_comments: &["#"],
    block_comments: &[("<#", "#>")],
    strings: &[
        // Here-strings.
        s("@\"", "\"@", Escape::None, true),
        s("@'", "'@", Escape::None, true),
        s("\"", "\"", Escape::Backtick, true),
        s("'", "'", Escape::Doubled, true),
    ],
    keywords: &[
        "begin",
        "break",
        "catch",
        "class",
        "clean",
        "continue",
        "data",
        "define",
        "do",
        "dynamicparam",
        "else",
        "elseif",
        "end",
        "enum",
        "exit",
        "filter",
        "finally",
        "for",
        "foreach",
        "from",
        "function",
        "hidden",
        "if",
        "in",
        "inlinescript",
        "parallel",
        "param",
        "process",
        "return",
        "sequence",
        "static",
        "switch",
        "throw",
        "trap",
        "try",
        "until",
        "using",
        "var",
        "while",
        "workflow",
    ],
    case_insensitive: true,
    sigils: b"$@",
    folds: Folds::Braces,
    ..Spec::BASE
};

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [(&str, &Spec<'static>); 14] = [
        ("zig", &ZIG),
        ("r", &R),
        ("powershell", &POWERSHELL),
        ("sql", &SQL),
        ("kotlin", &KOTLIN),
        ("swift", &SWIFT),
        ("dart", &DART),
        ("scala", &SCALA),
        ("haskell", &HASKELL),
        ("elixir", &ELIXIR),
        ("perl", &PERL),
        ("objc", &OBJECTIVE_C),
        ("dockerfile", &DOCKERFILE),
        ("groovy", &GROOVY),
    ];

    fn styled(spec: &Spec, src: &str) -> Vec<(String, Style)> {
        lex(spec, src.as_bytes(), None)
            .unwrap()
            .0
            .into_iter()
            .map(|s| (src[s.range].to_owned(), s.style))
            .collect()
    }

    fn has(spec: &Spec, src: &str, text: &str, style: Style) -> bool {
        styled(spec, src).contains(&(text.to_owned(), style))
    }

    #[test]
    fn word_lists_are_sorted_and_cased_for_lookup() {
        for (name, spec) in ALL {
            for list in [spec.keywords, spec.constants, spec.types, spec.functions] {
                assert!(list.is_sorted(), "{name}: {list:?}");
                if spec.case_insensitive {
                    assert!(list.iter().all(|w| *w == w.to_ascii_lowercase()), "{name}");
                }
            }
        }
    }

    #[test]
    fn sql_is_case_insensitive_with_doubled_quotes() {
        let src = "SELECT name, COUNT(*) FROM t WHERE s = 'it''s' -- c\n/* b */ AND n IS NULL";
        assert!(has(&SQL, src, "SELECT", Style::Keyword));
        assert!(has(&SQL, src, "COUNT", Style::Function));
        assert!(has(&SQL, src, "'it''s'", Style::String));
        assert!(has(&SQL, src, "-- c", Style::Comment));
        assert!(has(&SQL, src, "/* b */", Style::Comment));
        assert!(has(&SQL, src, "NULL", Style::Constant));
    }

    #[test]
    fn kotlin_annotations_raw_strings_nested_comments() {
        let src = "@Test fun f(): String { /* a /* b */ c */ return \"\"\"x\n\"y\"\"\"\" }";
        assert!(has(&KOTLIN, src, "@Test", Style::Attribute));
        assert!(has(&KOTLIN, src, "fun", Style::Keyword));
        assert!(has(&KOTLIN, src, "String", Style::Type));
        assert!(has(&KOTLIN, src, "/* a /* b */ c */", Style::Comment));
        assert!(has(&KOTLIN, src, "\"\"\"x\n\"y\"\"\"", Style::String));
    }

    #[test]
    fn zig_multiline_strings_builtins_and_comments() {
        let src = "const s = \\\\one\n    \\\\two \"q\"\n;\n// c\npub fn f(x: u32) !void { @import(\"std\"); const c = 'a'; }";
        assert!(
            has(&ZIG, src, "\\\\one\n", Style::String),
            "{:?}",
            styled(&ZIG, src)
        );
        assert!(has(&ZIG, src, "\\\\two \"q\"\n", Style::String));
        assert!(has(&ZIG, src, "// c", Style::Comment));
        assert!(has(&ZIG, src, "pub", Style::Keyword));
        assert!(has(&ZIG, src, "u32", Style::Type));
        assert!(has(&ZIG, src, "@import", Style::Function));
        assert!(has(&ZIG, src, "\"std\"", Style::String));
        assert!(has(&ZIG, src, "'a'", Style::String));
        // The string ends at its line: the `;` after it is not inside.
        assert!(!has(&ZIG, src, "\\\\two \"q\"\n;", Style::String));
        assert!(has(&ZIG, "x = 0x1F + 1.5e-3;", "0x1F", Style::Number));
    }

    #[test]
    fn r_raw_strings_comments_and_names() {
        let src =
            "x <- r\"(a \"quoted\" ) b)\" # c\nf <- function(d) { if (is.na(d)) NULL else 1L }";
        assert!(
            has(&R, src, "r\"(a \"quoted\" ) b)\"", Style::String),
            "{:?}",
            styled(&R, src)
        );
        assert!(has(&R, src, "# c", Style::Comment));
        assert!(has(&R, src, "function", Style::Keyword));
        assert!(has(&R, src, "NULL", Style::Constant));
        assert!(has(&R, src, "is.na", Style::Function));
        assert!(has(&R, src, "1L", Style::Number));
        assert!(has(&R, "s <- 'a\\'b'", "'a\\'b'", Style::String));
        for raw in [
            "r'[x]'",
            "R\"{a}\"",
            "r\"-(a)\")-\"",
            "r\"--[a ]-\"]--\"",
            "R'---{ x }--}---'",
        ] {
            let src = format!("v <- {raw} + 1");
            assert!(
                has(&R, &src, raw, Style::String),
                "{raw}: {:?}",
                styled(&R, &src)
            );
        }
        // Not raw strings: a name ending in r, and `r` without brackets.
        assert!(!has(&R, "bar\"(x)\"", "r\"(x)\"", Style::String));
        assert!(has(&R, "r\"abc\"", "\"abc\"", Style::String));
    }

    #[test]
    fn powershell_here_strings_comments_and_variables() {
        let src = "<# block\ncomment #>\nfunction Get-X { param($a) }\n$h = @'\nraw 'x' $a\n'@\n$s = \"a `\" b $a\" # c\nIF ($true) {}";
        assert!(has(
            &POWERSHELL,
            src,
            "<# block\ncomment #>",
            Style::Comment
        ));
        assert!(has(&POWERSHELL, src, "function", Style::Keyword));
        assert!(has(&POWERSHELL, src, "@'\nraw 'x' $a\n'@", Style::String));
        assert!(has(&POWERSHELL, src, "\"a `\" b $a\"", Style::String));
        assert!(has(&POWERSHELL, src, "# c", Style::Comment));
        assert!(has(&POWERSHELL, src, "IF", Style::Keyword));
        assert!(has(&POWERSHELL, src, "$h", Style::Variable));
        assert!(has(
            &POWERSHELL,
            "@\"\nx \"y\"\n\"@",
            "@\"\nx \"y\"\n\"@",
            Style::String
        ));
        assert!(has(&POWERSHELL, "'it''s'", "'it''s'", Style::String));
    }

    #[test]
    fn zig_r_and_powershell_fold_on_braces() {
        for (spec, src) in [
            (&ZIG, "fn f() void {\n    a();\n    b();\n}\n"),
            (&R, "f <- function() {\n  a()\n  b()\n}\n"),
            (&POWERSHELL, "function F {\n  a\n  b\n}\n"),
        ] {
            assert_eq!(lex(spec, src.as_bytes(), None).unwrap().1, vec![0..3]);
        }
    }

    #[test]
    fn swift_dart_scala_basics() {
        let src = "#if DEBUG\nlet x: Int = 0x1F // c\n#endif";
        assert!(has(&SWIFT, src, "#if", Style::Keyword));
        assert!(has(&SWIFT, src, "let", Style::Keyword));
        assert!(has(&SWIFT, src, "Int", Style::Type));
        assert!(has(&SWIFT, src, "0x1F", Style::Number));
        let src = "final s = '''a\nb'''; void main() => print(1.5e-3);";
        assert!(has(&DART, src, "'''a\nb'''", Style::String));
        assert!(has(&DART, src, "print", Style::Function));
        assert!(has(&DART, src, "1.5e-3", Style::Number));
        let src = "case class P(x: Int) extends T // c";
        assert!(has(&SCALA, src, "case", Style::Keyword));
        assert!(has(&SCALA, src, "P", Style::Function));
    }

    #[test]
    fn groovy_strings_annotations_and_folds() {
        let src = "@Grab('g:a:1')\nclass A {\n  def f() {\n    return \"x\" // c\n  }\n}\n";
        assert!(has(&GROOVY, src, "@Grab", Style::Attribute));
        assert!(has(&GROOVY, src, "class", Style::Keyword));
        assert!(has(&GROOVY, src, "def", Style::Keyword));
        assert!(has(&GROOVY, src, "// c", Style::Comment));
        assert_eq!(
            lex(&GROOVY, src.as_bytes(), None).unwrap().1,
            vec![1..5, 2..4]
        );
        let src = "def a = 'x'\ndef b = \"y\"\ndef c = '''m\nn'''\ndef d = \"\"\"p\nq\"\"\"\n/* b */ def n = 0x1F";
        assert!(has(&GROOVY, src, "'x'", Style::String));
        assert!(has(&GROOVY, src, "\"y\"", Style::String));
        assert!(has(&GROOVY, src, "'''m\nn'''", Style::String));
        assert!(has(&GROOVY, src, "\"\"\"p\nq\"\"\"", Style::String));
        assert!(has(&GROOVY, src, "/* b */", Style::Comment));
        assert!(has(&GROOVY, src, "0x1F", Style::Number));
        let src = "public class B { private int n; protected long m; native void f(); }";
        assert!(has(&GROOVY, src, "public", Style::Keyword));
        assert!(has(&GROOVY, src, "private", Style::Keyword));
        assert!(has(&GROOVY, src, "protected", Style::Keyword));
        assert!(has(&GROOVY, src, "native", Style::Keyword));
        assert!(has(&GROOVY, src, "int", Style::Type));
        assert!(has(&GROOVY, src, "long", Style::Type));
    }

    #[test]
    fn haskell_primes_and_nested_comments() {
        let src = "f' :: Maybe Int -> Int {- a {- b -} -}\nf' x = case x of -- c\n  _ -> 'a'";
        let s = styled(&HASKELL, src);
        assert!(s.contains(&("Maybe".into(), Style::Type)), "{s:?}");
        assert!(
            s.contains(&("{- a {- b -} -}".into(), Style::Comment)),
            "{s:?}"
        );
        assert!(s.contains(&("case".into(), Style::Keyword)), "{s:?}");
        assert!(s.contains(&("'a'".into(), Style::String)), "{s:?}");
        // The prime belongs to the name, not a character literal.
        assert!(!s.iter().any(|(t, _)| t.starts_with("' ::")), "{s:?}");
    }

    #[test]
    fn elixir_atoms_attributes_and_do_end_folds() {
        let src =
            "defmodule A do\n  @doc \"x\"\n  def f(:ok), do: :yes\n  def g do\n    1\n  end\nend\n";
        let s = styled(&ELIXIR, src);
        assert!(s.contains(&("defmodule".into(), Style::Keyword)), "{s:?}");
        assert!(s.contains(&("@doc".into(), Style::Attribute)), "{s:?}");
        assert!(s.contains(&(":ok".into(), Style::Constant)), "{s:?}");
        assert!(
            s.contains(&("do".into(), Style::Constant)),
            "`do:` is a key: {s:?}"
        );
        let folds = lex(&ELIXIR, src.as_bytes(), None).unwrap().1;
        assert_eq!(folds, vec![0..6, 3..5]);
    }

    #[test]
    fn perl_sigils_pod_and_comments() {
        let src = "my $x = @a + $#a; # c\n=pod\n\nDocs.\n\n=cut\nprint \"%h\";\n";
        let s = styled(&PERL, src);
        assert!(s.contains(&("$x".into(), Style::Variable)), "{s:?}");
        assert!(s.contains(&("@a".into(), Style::Variable)), "{s:?}");
        assert!(s.contains(&("$#a".into(), Style::Variable)), "{s:?}");
        assert!(s.contains(&("# c".into(), Style::Comment)), "{s:?}");
        assert!(
            s.contains(&("=pod\n\nDocs.\n\n=cut".into(), Style::Comment)),
            "{s:?}"
        );
    }

    #[test]
    fn objective_c_and_dockerfile() {
        let src =
            "#import <Foundation/Foundation.h>\n@interface A : NSObject\n@property BOOL b;\n@end";
        assert!(has(&OBJECTIVE_C, src, "#import", Style::Keyword));
        assert!(has(&OBJECTIVE_C, src, "@interface", Style::Keyword));
        assert!(has(&OBJECTIVE_C, src, "NSObject", Style::Type));
        assert!(has(&OBJECTIVE_C, src, "BOOL", Style::Type));
        let src = "# base\nFROM alpine AS build\nRUN echo \"$HOME\" ${X} # not a comment\n";
        let s = styled(&DOCKERFILE, src);
        assert!(s.contains(&("# base".into(), Style::Comment)), "{s:?}");
        assert!(s.contains(&("FROM".into(), Style::Keyword)), "{s:?}");
        assert!(s.contains(&("AS".into(), Style::Keyword)), "{s:?}");
        assert!(s.contains(&("${X}".into(), Style::Variable)), "{s:?}");
        assert!(
            !s.iter()
                .any(|(t, st)| t.contains("not a") && *st == Style::Comment),
            "{s:?}"
        );
    }

    #[test]
    fn brace_folds_skip_strings_and_comments() {
        let src = "fun f() {\n  val s = \"{\"\n  // {\n  g()\n}\n";
        let folds = lex(&KOTLIN, src.as_bytes(), None).unwrap().1;
        assert_eq!(folds, vec![0..4]);
        let src = "SELECT *\nFROM (\n  SELECT 1\n  UNION SELECT 2\n) t";
        assert_eq!(lex(&SQL, src.as_bytes(), None).unwrap().1, vec![1..4]);
    }

    #[test]
    fn spans_are_ordered_on_char_boundaries_for_odd_input() {
        for (name, spec) in ALL {
            for src in [
                "",
                "\"unterminated",
                "/* open",
                "{- open",
                "ä🙂\u{0}\u{FEFF}é'x",
                "\r\n\r\n",
                "@ # $ % : ' ` = =cut",
                "1.2.3..4e+ 0x",
            ] {
                let (spans, _) = lex(spec, src.as_bytes(), None).unwrap();
                let mut last = 0;
                for s in &spans {
                    assert!(
                        s.range.start >= last && s.range.end > s.range.start,
                        "{name}"
                    );
                    assert!(src.is_char_boundary(s.range.start), "{name} {src:?}");
                    assert!(src.is_char_boundary(s.range.end), "{name} {src:?}");
                    last = s.range.end;
                }
            }
        }
    }

    /// `cargo test --release -p text3-language lexer_throughput -- --ignored --nocapture`
    #[test]
    #[ignore = "benchmark"]
    fn lexer_throughput() {
        let unit = "SELECT u.name, COUNT(*) AS n -- per user\nFROM users u JOIN orders o ON o.user_id = u.id\nWHERE o.note <> 'it''s' AND o.total > 10.5 /* x */\nGROUP BY u.name;\n";
        let src = unit.repeat(50 * 1024 * 1024 / unit.len());
        let t = std::time::Instant::now();
        let (spans, _) = lex(&SQL, src.as_bytes(), None).unwrap();
        let s = t.elapsed().as_secs_f64();
        eprintln!(
            "SQL lexer: {} MB in {:.0} ms ({:.0} MB/s), {} spans",
            src.len() / (1024 * 1024),
            s * 1000.0,
            src.len() as f64 / s / 1048576.0,
            spans.len()
        );
    }

    #[test]
    fn cancellation_stops_lexing() {
        let flag = AtomicUsize::new(1);
        let src = "SELECT 1;\n".repeat(20_000);
        assert_eq!(
            lex(&SQL, src.as_bytes(), Some(&flag)),
            Err(HighlightError::Cancelled)
        );
    }
}
