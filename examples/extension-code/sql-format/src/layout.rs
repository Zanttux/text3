//! Writes the pieces again with other white space between them.
//!
//! Two pieces that were apart stay apart. Two that touched stay so, except
//! after a comma and where a line may start beside punctuation that joins
//! nothing. Only queries are laid out; every other statement keeps its
//! white space. Nesting is a list, not recursion.

use crate::lex::{Bits, Kind, Lexed, Token};
use crate::{LineEnding, Options, client};

#[cfg(test)]
thread_local! {
    /// Bytes looked at when pieces are written, for the test of it.
    static LOOKED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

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
        level: u32,
        close: u32,
        clause: Clause,
        between: bool,
    },
    /// Parentheses that hold no query, this many inside each other: nothing
    /// in them breaks.
    Paren(u32),
    /// `CASE`, on a line at `level`.
    Case { level: u32 },
}

impl Frame {
    fn query(level: u32, close: u32) -> Self {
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
    kept: &'a Bits,
    inner: &'a Bits,
    open: &'a Bits,
    remark: &'a Bits,
    client: &'a Bits,
    /// Whether nothing but white space is on the line being written, and
    /// whether it is so far a `/` that a new line would leave alone.
    fresh: bool,
    bare: bool,
    /// Where a line could not start for how the text reads.
    held: Option<u32>,
    newline: &'static str,
    width: usize,
    limit: usize,
    out: String,
    /// The level of the line being written.
    level: u32,
    stack: Vec<Frame>,
    /// The level of a line that the next code token starts.
    pending: Option<u32>,
    /// The last code tokens, newest first.
    before: [&'a str; 2],
}

pub(crate) fn lay_out(
    mut out: String,
    source: &str,
    lexed: &Lexed,
    options: Options,
) -> Result<String, String> {
    let tokens = lexed.tokens.as_slice();
    let (Some(first), Some(last)) = (tokens.first(), tokens.last()) else {
        out.push_str(source);
        return Ok(out);
    };
    let prefix = out.len();
    out.reserve(source.len() + source.len() / 4);
    out.push_str(&source[..first.start as usize]);
    let mut writer = Writer {
        source,
        tokens,
        kept: &lexed.kept,
        inner: &lexed.inner,
        open: &lexed.open,
        remark: &lexed.remark,
        client: &lexed.client,
        fresh: true,
        bare: false,
        held: None,
        newline: match options.line_ending {
            LineEnding::Lf => "\n",
            LineEnding::CrLf => "\r\n",
            LineEnding::Cr => "\r",
        },
        width: options.tab_width.clamp(1, 16) as usize,
        limit: source.len().saturating_mul(8).saturating_add(64 << 10),
        out,
        level: 0,
        stack: Vec::new(),
        pending: None,
        before: [""; 2],
    };
    let mut start = 0;
    while start < tokens.len() {
        let end = (start..tokens.len())
            .find_map(|i| {
                let t = tokens[i];
                if t.kind == Kind::Data || t.text(source) == ";" {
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
    if let Some(at) = writer.held
        && &writer.out[prefix..] == source
    {
        return Err(format!(
            "Nothing was changed: line {} may be read in more than one way by SQL \
             dialects or client programs, so its line breaks stay.",
            1 + breaks(&source[..at as usize])
        ));
    }
    Ok(writer.out)
}

fn is(text: &str, words: &[&str]) -> bool {
    words.iter().any(|word| text.eq_ignore_ascii_case(word))
}

/// Line breaks in white space, a CR LF being one.
fn breaks(gap: &str) -> usize {
    let mut count = 0;
    let mut after_cr = false;
    for byte in gap.bytes() {
        count += usize::from(byte == b'\r' || (byte == b'\n' && !after_cr));
        after_cr = byte == b'\r';
    }
    count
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

    fn on_client_line(&self, i: usize) -> bool {
        let at = self.tokens[i].start as usize;
        self.client.any(at, at + 1)
    }

    /// A statement that follows one without a `;`: a line of a client
    /// program, or what follows one, or a word in the first column that the
    /// layout itself does not put there.
    fn begins_unannounced(&self, i: usize) -> bool {
        const WORDS: [&str; 13] = [
            "alter", "begin", "commit", "create", "declare", "delete", "drop", "grant", "if",
            "insert", "revoke", "rollback", "truncate",
        ];
        let gap = self.gap(i);
        if breaks(gap) == 0 {
            return false;
        }
        let word = self.text(i);
        self.on_client_line(i)
            || self.on_client_line(i - 1)
            || (gap.ends_with(['\n', '\r']) && (is(word, &WORDS) || is(word, &["update"])))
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
                self.keep(self.gap(at));
            }
            self.push(self.text(at), self.tokens[at].kind);
            at += 1;
        }
        if from.is_some() {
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

    /// A line that should have started at `at` did not.
    fn hold(&mut self, at: u32) {
        if !self.remark.get(at as usize) {
            self.held.get_or_insert(at);
        }
    }

    /// White space as it was.
    fn keep(&mut self, gap: &str) {
        self.out.push_str(gap);
        self.fresh |= gap.bytes().any(|b| b == b'\n' || b == b'\r');
    }

    /// The piece `text`, and what its line is now.
    fn push(&mut self, text: &str, kind: Kind) {
        #[cfg(test)]
        LOOKED.set(LOOKED.get() + text.len());
        if self.fresh {
            self.bare = text == "/";
        } else if self.bare && !matches!(kind, Kind::Comment | Kind::Line) {
            self.bare = text.bytes().all(|b| b.is_ascii_digit() || b == b';');
        }
        self.fresh = false;
        self.out.push_str(text);
    }

    /// Writes token `i`. `want` starts a line before it; `next` is where a
    /// comment on its own line goes.
    fn write(&mut self, i: usize, want: Option<u32>, next: Option<u32>) {
        let token = self.tokens[i];
        let text = self.text(i);
        if i == 0 || token.kind == Kind::Data {
            self.push(text, token.kind);
            return;
        }
        let gap = self.gap(i);
        let previous = self.tokens[i - 1];
        // Where the text reads in more than one way, white space stays.
        if self
            .kept
            .any(previous.end as usize - 1, token.start as usize + 1)
        {
            if want.is_some() && breaks(gap) == 0 {
                self.hold(token.start);
            }
            self.keep(gap);
            self.push(text, token.kind);
            return;
        }
        let previous_text = self.text(i - 1);
        let comment = |kind| matches!(kind, Kind::Comment | Kind::Line);
        let line = matches!(previous.kind, Kind::Line | Kind::Data);
        // Strings on two lines are one string; on one line, two.
        let quoted = |n: usize| {
            self.tokens[n].kind == Kind::Quoted
                    // Or a prefix that touches one: N'...', _utf8'...'.
                    || (self.text(n).ends_with(|c: char| c.is_ascii_alphanumeric() || c == '&')
                        && self.tokens.get(n + 1).is_some_and(|q| {
                            q.kind == Kind::Quoted && q.start == self.tokens[n].end
                        }))
        };
        let had_break = !gap.is_empty() && breaks(gap) > 0;
        // After a `#` or `--` the line ends where it did.
        let open = self
            .open
            .any(previous.end as usize - 1, previous.end as usize);
        let kept = had_break
            && (open
                || comment(token.kind)
                || previous.kind == Kind::Comment
                || (previous.kind == Kind::Quoted && quoted(i))
                // SQL*Plus and others have a SET of their own.
                || is(text, &["set"]));
        let joins_nothing = matches!(previous_text, "," | ";" | "(" | ")" | "*")
            || matches!(previous.kind, Kind::Quoted | Kind::Comment)
            || text == ")";
        // Where one reading sees two pieces, another may see one.
        let apart = !gap.is_empty()
            || !self
                .inner
                .any(token.start as usize, token.start as usize + 1);
        let may_start = want.is_some() && (!gap.is_empty() || joins_nothing);
        // No line may come to look like a command, or leave a `/` alone.
        let harmless = may_start
            && (had_break
                || !(self.bare
                    || client::is_command(text)
                    || (text.starts_with(['/', '!']) && !comment(token.kind))));
        let allowed = want.filter(|_| may_start && apart && harmless && (had_break || !open));
        if may_start && !had_break && (open || !apart) {
            self.hold(token.start);
        }
        if line || kept || allowed.is_some() {
            let level = allowed
                .or(if comment(token.kind) { next } else { want })
                .unwrap_or(self.level);
            let blank = breaks(gap) > 1 && previous_text != "(" && text != ")";
            self.line(level, blank);
        } else if !gap.is_empty()
            || (previous_text == "," && apart && !matches!(text, ")" | ",") && !comment(token.kind))
        {
            self.out.push(' ');
        }
        self.push(text, token.kind);
    }

    fn line(&mut self, level: u32, blank: bool) {
        if blank {
            self.out.push_str(self.newline);
        }
        self.out.push_str(self.newline);
        self.fresh = true;
        // 16 levels of 16.
        const SPACES: &str = match std::str::from_utf8(&[b' '; DEEPEST * 16]) {
            Ok(spaces) => spaces,
            Err(_) => "",
        };
        let spaces = (level as usize).min(DEEPEST) * self.width;
        self.out.push_str(&SPACES[..spaces]);
        self.level = level;
    }

    /// Where a new line starts before code token `i`, and what the token
    /// does to the query.
    fn wanted(&mut self, i: usize) -> Option<u32> {
        let pending = self.pending.take();
        let text = self.text(i);
        if text == ")" {
            while matches!(self.stack.last(), Some(Frame::Case { .. })) {
                self.stack.pop();
            }
            if let Some(Frame::Paren(count)) = self.stack.last_mut()
                && *count > 1
            {
                *count -= 1;
                return pending;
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
                    Some(level + 1)
                } else if is(text, &["end"]) {
                    self.stack.pop();
                    Some(level)
                } else {
                    pending
                }
            }
            Some(Frame::Query { .. }) => self.keyword(i).or(pending),
            _ => pending,
        }
    }

    /// The part of [`Self::wanted`] for the words of a query.
    fn keyword(&mut self, i: usize) -> Option<u32> {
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
        let join =
            (is(text, &JOINS) || is(text, &["join", "apply", "straight_join"])) && starts_join();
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
        // No keyword is longer.
        let mut lower = [0_u8; 16];
        let word = lower.get_mut(..text.len())?;
        word.copy_from_slice(text.as_bytes());
        word.make_ascii_lowercase();
        match std::str::from_utf8(word).unwrap_or_default() {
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
                if let Some(Frame::Paren(count)) = self.stack.last_mut() {
                    *count += 1;
                } else {
                    self.stack.push(Frame::Paren(1));
                }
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

#[cfg(test)]
mod tests {
    use super::LOOKED;
    use crate::{LineEnding, Options};

    /// A statement that is kept on one line: writing each piece must not look
    /// at the line written so far.
    #[test]
    fn writing_takes_no_square_work() {
        let text = format!("x\n{}{}", " ".repeat(20_000), "(".repeat(20_000));
        let options = Options {
            tab_width: 2,
            line_ending: LineEnding::Lf,
        };
        LOOKED.set(0);
        assert_eq!(crate::format(&text, options), Ok(text.clone()));
        assert!(LOOKED.get() <= 2 * text.len(), "{}", LOOKED.get());
    }
}
