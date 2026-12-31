//! Writes the pieces again with other white space between them.
//!
//! Two pieces that were apart stay apart. Two that touched stay so, except
//! after a comma and where a line may start beside punctuation that joins
//! nothing. Only queries are laid out; every other statement keeps its
//! white space. Nesting is a list, not recursion.

use crate::lex::{Kind, Token};
use crate::{LineEnding, Options};

/// Lines are not indented further than this many levels.
const DEEPEST: usize = 16;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Clause {
    None,
    Select,
    From,
    Join,
    On,
    Where,
    Group,
    Order,
    Having,
    Insert,
    Values,
    Update,
    Set,
    Conflict,
    Returning,
    With,
    Other,
}

#[derive(Debug)]
enum Frame {
    /// A query: a statement or a subquery. `level` is where its clauses
    /// start, `close` where its `)` goes.
    Query {
        level: usize,
        close: usize,
        clause: Clause,
        between: bool,
    },
    /// Parentheses that hold no query: nothing inside breaks.
    Paren,
    /// `CASE`, on a line at `level`.
    Case { level: usize },
}

impl Frame {
    fn query(level: usize, close: usize) -> Self {
        Self::Query {
            level,
            close,
            clause: Clause::None,
            between: false,
        }
    }
}

struct Writer<'a> {
    source: &'a str,
    tokens: &'a [Token],
    newline: &'static str,
    width: usize,
    limit: usize,
    out: String,
    /// The level of the line being written.
    level: usize,
    stack: Vec<Frame>,
    /// The level of a line that the next code token starts.
    pending: Option<usize>,
    /// The last code tokens, newest first.
    before: [&'a str; 2],
}

pub(crate) fn lay_out(source: &str, tokens: &[Token], options: Options) -> Result<String, String> {
    let (Some(first), Some(last)) = (tokens.first(), tokens.last()) else {
        return Ok(source.to_string());
    };
    let mut writer = Writer {
        source,
        tokens,
        newline: match options.line_ending {
            LineEnding::Lf => "\n",
            LineEnding::CrLf => "\r\n",
            LineEnding::Cr => "\r",
        },
        width: options.tab_width.clamp(1, 16) as usize,
        limit: source.len().saturating_mul(8).saturating_add(64 << 10),
        out: String::with_capacity(source.len() + source.len() / 4),
        level: 0,
        stack: Vec::new(),
        pending: None,
        before: [""; 2],
    };
    writer.out.push_str(&source[..first.start as usize]);
    let mut start = 0;
    while start < tokens.len() {
        let end = (start..tokens.len())
            .find_map(|i| {
                let t = tokens[i];
                if matches!(t.kind, Kind::Separator | Kind::Data) || t.text(source) == ";" {
                    Some(i + 1)
                } else {
                    (i > start && writer.begins_unannounced(i)).then_some(i)
                }
            })
            .unwrap_or(tokens.len());
        writer.statement(start, end)?;
        start = end;
    }
    writer.out.push_str(&source[last.end as usize..]);
    Ok(writer.out)
}

fn is(text: &str, words: &[&str]) -> bool {
    words.iter().any(|word| text.eq_ignore_ascii_case(word))
}

/// Line breaks in white space, a CR LF being one.
fn breaks(gap: &str) -> usize {
    let lf = gap.bytes().filter(|&b| b == b'\n').count();
    let cr = gap.bytes().filter(|&b| b == b'\r').count();
    lf + cr - gap.matches("\r\n").count()
}

impl<'a> Writer<'a> {
    fn text(&self, i: usize) -> &'a str {
        self.tokens[i].text(self.source)
    }

    fn gap(&self, i: usize) -> &'a str {
        let from = if i == 0 {
            self.tokens[0].start
        } else {
            self.tokens[i - 1].end
        };
        &self.source[from as usize..self.tokens[i].start as usize]
    }

    fn is_code(&self, i: usize) -> bool {
        matches!(self.tokens[i].kind, Kind::Code | Kind::Quoted)
    }

    /// The next token after `i` that is not a comment.
    fn after(&self, i: usize) -> Option<usize> {
        (i + 1..self.tokens.len())
            .find(|&n| self.tokens[n].kind != Kind::Comment && self.is_code(n))
    }

    /// A statement that follows one without a `;`: its first word is in
    /// the first column, where the layout itself writes none of these.
    fn begins_unannounced(&self, i: usize) -> bool {
        const WORDS: [&str; 17] = [
            "alter", "begin", "commit", "create", "declare", "delete", "drop", "exec", "execute",
            "grant", "if", "insert", "revoke", "rollback", "truncate", "update", "use",
        ];
        self.gap(i).ends_with(['\n', '\r']) && is(self.text(i), &WORDS)
    }

    fn word_after(&self, i: usize) -> &'a str {
        self.after(i).map_or("", |n| self.text(n))
    }

    /// The token from which the statement `start..end` is a query, if it is
    /// one. Everything before it, or all of it, is kept as it is.
    fn query_start(&self, start: usize, end: usize) -> Option<usize> {
        let mut code = (start..end).filter(|&i| self.is_code(i));
        let first = code.next()?;
        let word = self.text(first);
        if is(word, &["select", "with", "insert", "update", "delete"]) {
            return Some(first);
        }
        if word == "(" {
            let inner = (first..end).find(|&i| self.is_code(i) && self.text(i) != "(")?;
            return is(self.text(inner), &["select", "with"]).then_some(first);
        }
        // EXPLAIN a query; CREATE VIEW or TABLE ... AS a query.
        let explain = is(word, &["explain"]);
        if !explain && !is(word, &["create"]) {
            return None;
        }
        let mut depth = 0_usize;
        let mut before = word;
        for i in code {
            let text = self.text(i);
            match text {
                "(" => depth += 1,
                ")" => depth = depth.saturating_sub(1),
                _ if depth == 0 => {
                    let query = if explain {
                        is(text, &["select", "with", "insert", "update", "delete"])
                    } else {
                        is(text, &["select", "with"]) && is(before, &["as"])
                    };
                    if query {
                        return Some(i);
                    }
                }
                _ => {}
            }
            before = text;
        }
        None
    }

    fn statement(&mut self, start: usize, end: usize) -> Result<(), String> {
        let from = self.query_start(start, end);
        self.stack.clear();
        self.stack.push(Frame::query(0, 0));
        self.level = 0;
        self.pending = None;
        self.before = [""; 2];
        let mut at = start;
        // What comes before the query, or a statement that is none.
        while at < from.unwrap_or(end) {
            // After a line comment the break is part of the gap.
            if at > 0 {
                self.out.push_str(self.gap(at));
            }
            self.out.push_str(self.text(at));
            at += 1;
        }
        if from.is_some() && at > 0 {
            self.pending = Some(0);
        }
        while at < end {
            // Comments and the code token after them.
            let code = (at..end).find(|&i| self.is_code(i));
            let want = code.and_then(|i| self.wanted(i));
            for i in at..code.map_or(end, |i| i + 1) {
                let own_want = if code == Some(i) { want } else { None };
                self.write(i, own_want, want);
                if self.out.len() > self.limit {
                    return Err("The result would be too large.".to_string());
                }
            }
            if let Some(i) = code {
                self.enter(i);
                at = i + 1;
            } else {
                at = end;
            }
        }
        Ok(())
    }

    /// Writes token `i`. `want` starts a line before it; `next` is where a
    /// comment on its own line goes.
    fn write(&mut self, i: usize, want: Option<usize>, next: Option<usize>) {
        let token = self.tokens[i];
        let text = self.text(i);
        if token.kind == Kind::Data {
            self.out.push_str(text);
            return;
        }
        if i > 0 {
            let gap = self.gap(i);
            let previous = self.tokens[i - 1];
            let previous_text = self.text(i - 1);
            let comment = |kind| matches!(kind, Kind::Comment | Kind::Line | Kind::Separator);
            let line = matches!(previous.kind, Kind::Line | Kind::Separator | Kind::Data);
            // Strings on two lines are one string; on one line, two.
            let quoted = |n: usize| {
                self.tokens[n].kind == Kind::Quoted
                    // Or a prefix that touches one: N'...', _utf8'...'.
                    || (self.text(n).ends_with(|c: char| c.is_ascii_alphanumeric() || c == '&')
                        && self.tokens.get(n + 1).is_some_and(|q| {
                            q.kind == Kind::Quoted && q.start == self.tokens[n].end
                        }))
            };
            let kept = breaks(gap) > 0
                && (comment(token.kind)
                    || previous.kind == Kind::Comment
                    || (previous.kind == Kind::Quoted && quoted(i)));
            let joins_nothing = matches!(previous_text, "," | ";" | "(" | ")" | "*")
                || matches!(previous.kind, Kind::Quoted | Kind::Comment)
                || text == ")";
            let allowed = want.filter(|_| !gap.is_empty() || joins_nothing);
            if line || kept || allowed.is_some() {
                let level = allowed
                    .or(if comment(token.kind) { next } else { want })
                    .unwrap_or(self.level);
                let blank = breaks(gap) > 1 && previous_text != "(" && text != ")";
                self.line(level, blank, token.kind == Kind::Separator);
            } else if !gap.is_empty()
                || (previous_text == "," && !matches!(text, ")" | ",") && !comment(token.kind))
            {
                self.out.push(' ');
            }
        }
        self.out.push_str(text);
    }

    fn line(&mut self, level: usize, blank: bool, first_column: bool) {
        if blank {
            self.out.push_str(self.newline);
        }
        self.out.push_str(self.newline);
        if !first_column {
            let spaces = level.min(DEEPEST) * self.width;
            self.out.extend(std::iter::repeat_n(' ', spaces));
        }
        self.level = level;
    }

    /// Where a new line starts before code token `i`, and what the token
    /// does to the query.
    fn wanted(&mut self, i: usize) -> Option<usize> {
        let pending = self.pending.take();
        let text = self.text(i);
        if text == ")" {
            while matches!(self.stack.last(), Some(Frame::Case { .. })) {
                self.stack.pop();
            }
            // The statement's own frame stays.
            if self.stack.len() == 1 {
                return pending;
            }
            return match self.stack.pop() {
                Some(Frame::Query { close, .. }) => Some(close),
                _ => pending,
            };
        }
        // A name touching the dot before it is no keyword.
        if self.before[0] == "." && self.gap(i).is_empty() {
            return pending;
        }
        if is(text, &["case"]) {
            let level = pending.unwrap_or(self.level);
            self.stack.push(Frame::Case { level });
            return pending;
        }
        match self.stack.last_mut() {
            Some(Frame::Case { level }) => {
                let level = *level;
                if is(text, &["when", "else"]) {
                    Some(level + 2)
                } else if is(text, &["end"]) {
                    self.stack.pop();
                    Some(level + 1)
                } else {
                    pending
                }
            }
            Some(Frame::Query { .. }) => self.keyword(i).or(pending),
            _ => pending,
        }
    }

    /// The part of [`Self::wanted`] for the words of a query.
    fn keyword(&mut self, i: usize) -> Option<usize> {
        const JOINS: [&str; 7] = [
            "natural", "inner", "left", "right", "full", "cross", "outer",
        ];
        let text = self.text(i);
        let next = self.word_after(i);
        let [before, _] = self.before;
        let starts_join = || {
            if is(before, &JOINS) {
                return false;
            }
            let mut at = i;
            // At most NATURAL LEFT OUTER JOIN.
            for _ in 0..4 {
                if is(self.text(at), &["join", "apply", "straight_join"]) {
                    return true;
                }
                match self.after(at) {
                    Some(n) if is(self.text(at), &JOINS) => at = n,
                    _ => break,
                }
            }
            false
        };
        let join = starts_join();
        let Some(Frame::Query {
            level,
            clause,
            between,
            ..
        }) = self.stack.last_mut()
        else {
            return None;
        };
        let level = *level;
        let start = |clause: &mut Clause, to| {
            *clause = to;
            Some(level)
        };
        if join {
            return start(clause, Clause::Join);
        }
        match text.to_ascii_lowercase().as_str() {
            "select" => start(clause, Clause::Select),
            "from" if !is(before, &["distinct", "delete"]) => start(clause, Clause::From),
            "where" => start(clause, Clause::Where),
            "having" | "qualify" => start(clause, Clause::Having),
            "group" if is(next, &["by"]) => start(clause, Clause::Group),
            "order" if is(next, &["by"]) => start(clause, Clause::Order),
            "limit" | "offset" | "fetch" | "window" | "union" | "intersect" | "except" => {
                start(clause, Clause::Other)
            }
            "returning" => start(clause, Clause::Returning),
            "values" if *clause == Clause::Insert => start(clause, Clause::Values),
            "on" if is(next, &["conflict", "duplicate"]) => start(clause, Clause::Conflict),
            "on" => {
                if *clause == Clause::Join {
                    *clause = Clause::On;
                }
                None
            }
            "set" if matches!(*clause, Clause::Update | Clause::Conflict) => {
                start(clause, Clause::Set)
            }
            word @ ("insert" | "update" | "delete") => {
                let to = match word {
                    "insert" => Clause::Insert,
                    "update" => Clause::Update,
                    _ => Clause::Other,
                };
                // Elsewhere it is FOR UPDATE, DO UPDATE and the like.
                if before.is_empty() || *clause == Clause::With {
                    start(clause, to)
                } else {
                    None
                }
            }
            "with" if before.is_empty() || before == "(" => start(clause, Clause::With),
            "between" => {
                *between = true;
                None
            }
            "and" if *between => {
                *between = false;
                None
            }
            "and" | "or" => {
                matches!(*clause, Clause::Where | Clause::Having | Clause::On).then_some(level + 1)
            }
            _ => None,
        }
    }

    /// What code token `i`, now written, opens or ends.
    fn enter(&mut self, i: usize) {
        let text = self.text(i);
        if text == "(" {
            if is(self.word_after(i), &["select", "with"]) {
                let level = self.level + 1;
                self.stack.push(Frame::query(level, self.level));
                self.pending = Some(level);
            } else {
                self.stack.push(Frame::Paren);
            }
        } else if text == ","
            && let Some(Frame::Query { level, clause, .. }) = self.stack.last()
        {
            self.pending = match clause {
                Clause::With => Some(*level),
                Clause::Select
                | Clause::From
                | Clause::Group
                | Clause::Order
                | Clause::Values
                | Clause::Set
                | Clause::Returning => Some(level + 1),
                _ => None,
            };
        }
        self.before = [text, self.before[0]];
    }
}
