//! Cuts a text into the pieces whose insides must not change, and finds
//! where white space must not change either.
//!
//! The dialect is unknown, so nothing is guessed: the text is read under
//! every combination of the rules that dialects disagree on. White space may
//! change only where all readings agree, byte for byte, on what is inside a
//! string, a name, a comment or brackets; from where they differ a line is
//! kept as it is. A reading that leaves something open at the end of the
//! text is dropped, as no query of its dialect.
//!
//! A combination is read only when it could read differently: a pass notes
//! the rules that mattered to it, and the passes that follow change one of
//! those. A text without such marks is read once. Punctuation is taken one
//! character at a time: the layout never changes whether two pieces touch
//! where that could matter.

use crate::client;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    /// A word, a number or one character of punctuation.
    Code,
    /// A string or a quoted name.
    Quoted,
    /// `/* */`.
    Comment,
    /// Runs to the end of its line: `--`, `#`, a client's `\` command.
    Line,
    /// The data after `COPY ... FROM stdin;`, its `\.` included.
    Data,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Token {
    pub start: u32,
    pub end: u32,
    pub kind: Kind,
}

impl Token {
    pub(crate) fn text<'a>(&self, source: &'a str) -> &'a str {
        &source[self.start as usize..self.end as usize]
    }
}

/// A set of byte positions, one bit each.
#[derive(Debug, Clone)]
pub(crate) struct Bits(Vec<u64>);

impl Bits {
    fn new(len: usize, full: bool) -> Self {
        Self(vec![if full { u64::MAX } else { 0 }; len.div_ceil(64)])
    }

    fn set(&mut self, from: usize, to: usize) {
        if from >= to {
            return;
        }
        let (first, last) = (from / 64, (to - 1) / 64);
        let (head, tail) = (u64::MAX << (from % 64), u64::MAX >> (63 - (to - 1) % 64));
        if first == last {
            self.0[first] |= head & tail;
        } else {
            self.0[first] |= head;
            self.0[first + 1..last].fill(u64::MAX);
            self.0[last] |= tail;
        }
    }

    pub(crate) fn get(&self, at: usize) -> bool {
        self.0[at / 64] & (1 << (at % 64)) != 0
    }

    pub(crate) fn any(&self, from: usize, to: usize) -> bool {
        if from >= to {
            return false;
        }
        let (first, last) = (from / 64, (to - 1) / 64);
        let (head, tail) = (u64::MAX << (from % 64), u64::MAX >> (63 - (to - 1) % 64));
        if first == last {
            return self.0[first] & head & tail != 0;
        }
        self.0[first] & head != 0
            || self.0[first + 1..last].iter().any(|&word| word != 0)
            || self.0[last] & tail != 0
    }
}

#[derive(Debug)]
pub(crate) struct Lexed {
    pub tokens: Vec<Token>,
    /// Where white space stays as it is.
    pub kept: Bits,
    /// Positions inside a piece in some reading: nothing is put there.
    pub inner: Bits,
    /// From what may begin a comment to the end of its line: no line break
    /// is added or removed there.
    pub open: Bits,
    /// From a `#`, `//` or `--` with white space after it to the end of its
    /// line: it reads as a remark, and no line is missed inside it.
    pub remark: Bits,
    /// The lines that a client program could take for a command of its own.
    pub client: Bits,
}

/// The rules that dialects disagree on, one bit each. A bit that is set is
/// the less usual side.
mod rule {
    /// `#` and `//` begin a comment.
    pub const HASH: u8 = 1;
    /// `--` begins a comment only before white space (MySQL).
    pub const SPACED_DASH: u8 = 2;
    /// Block comments do not nest.
    pub const FLAT: u8 = 4;
    /// A backslash escapes in a string.
    pub const ESCAPES: u8 = 8;
    /// `[` opens a subscript, not a quoted name.
    pub const SUBSCRIPT: u8 = 16;
    /// `\`, `rem` and `prompt` are not a client program's commands.
    pub const NO_COMMANDS: u8 = 32;
}

/// The most bytes read in all readings together, so that the time stays
/// bounded: see the README for what was measured.
const MOST_READ: usize = 3 << 20;

pub(crate) fn lex(source: &str) -> Result<Lexed, String> {
    let len = source.len();
    let mut some = Bits::new(len, false);
    let mut every = Bits::new(len, true);
    let mut here = Bits::new(len, false);
    let mut marks = Marks {
        within: Bits::new(len, false),
        inner: Bits::new(len, false),
        starts: Bits::new(len, false),
    };
    let mut tokens = Vec::new();
    let mut closed = false;
    let mut failure = None;
    let mut read = 0;
    // The readings still to make: the rules that are settled, and their sides.
    let mut waiting = vec![(0_u8, 0_u8)];
    while let Some((settled, sides)) = waiting.pop() {
        read += len;
        if read > MOST_READ.max(len) {
            return Err("The text has too many marks that SQL dialects read \
                        differently: format a smaller part."
                .to_string());
        }
        here.0.fill(0);
        marks.within.0.fill(0);
        let mut walker = Walker::new(source, sides);
        // The tokens are those of the first reading that closes everything.
        let take = !closed;
        let result = walker.run(
            &mut |token| {
                if take {
                    tokens.push(token);
                }
            },
            &mut here,
            &mut marks,
        );
        let mut fixed = settled;
        for &rule in &walker.asked[..walker.count] {
            if fixed & rule == 0 {
                fixed |= rule;
                waiting.push((fixed, sides | rule));
            }
        }
        match result {
            Ok(()) => {
                closed = true;
                for ((some, every), here) in some.0.iter_mut().zip(&mut every.0).zip(&here.0) {
                    *some |= here;
                    *every &= here;
                }
                for (inner, within) in marks.inner.0.iter_mut().zip(&marks.within.0) {
                    *inner |= within;
                }
            }
            Err(error) => {
                if take {
                    tokens.clear();
                }
                failure.get_or_insert(error);
            }
        }
    }
    if !closed {
        return Err(failure.unwrap_or_default());
    }

    let mut kept = Bits::new(len, false);
    let mut open = Bits::new(len, false);
    let mut remark = Bits::new(len, false);
    let mut commands = Bits::new(len, false);
    let several = some.0 != every.0;
    let bytes = source.as_bytes();
    let mut start = 0;
    while start < len {
        let end = line_end(bytes, start);
        let command = client::is_command(&source[start..end]);
        // A line that starts inside a string ends no statement.
        let first = (start..end).find(|&i| !is_space(bytes[i]));
        if command && first.is_some_and(|i| !marks.inner.get(i)) {
            commands.set(start, end);
        }
        let after = (end + 1).min(len);
        let differs = |i| some.get(i) && !every.get(i);
        let from = if command {
            Some(start)
        } else {
            several
                .then(|| (start..after).find(|&i| differs(i)))
                .flatten()
        };
        if let Some(at) = from {
            kept.set(at, after);
        }
        let first = marks.starts.any(start, end).then_some(start);
        if let Some(at) = first.and_then(|from| (from..end).find(|&i| marks.starts.get(i))) {
            open.set(at, end);
            let sign = 1 + usize::from(matches!(bytes[at], b'-' | b'/'));
            if bytes.get(at + sign).is_some_and(|&b| is_space(b)) {
                remark.set(at, end);
            }
        }
        start = end + 1;
    }
    Ok(Lexed {
        tokens,
        kept,
        inner: marks.inner,
        open,
        remark,
        client: commands,
    })
}

fn line_end(bytes: &[u8], i: usize) -> usize {
    bytes[i..]
        .iter()
        .position(|&b| b == b'\n' || b == b'\r')
        .map_or(bytes.len(), |n| i + n)
}

fn is_space(byte: u8) -> bool {
    matches!(byte, b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c)
}

fn is_word(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'$' || byte >= 0x80
}

/// What a pass notes beside what is inside its strings and comments.
struct Marks {
    /// The positions inside one piece, in this reading.
    within: Bits,
    /// The same, in every reading that closed.
    inner: Bits,
    /// Where any reading could begin a comment to the end of the line.
    starts: Bits,
}

/// One pass over the text under one reading. It never goes back.
struct Walker<'a> {
    source: &'a str,
    bytes: &'a [u8],
    /// The sides of the rules this reading takes.
    sides: u8,
    /// The rules that mattered to this pass, in the order they first did.
    asked: [u8; 6],
    count: usize,
    seen: u8,
    /// Subscript brackets that are open, and where the outermost opened.
    depth: usize,
    opened: usize,
    /// Whether the statement began with `copy`, and has `from stdin`.
    first: bool,
    copy: bool,
    from: bool,
    stdin: bool,
}

impl<'a> Walker<'a> {
    fn new(source: &'a str, sides: u8) -> Self {
        Self {
            source,
            bytes: source.as_bytes(),
            sides,
            asked: [0; 6],
            count: 0,
            seen: 0,
            depth: 0,
            opened: 0,
            first: true,
            copy: false,
            from: false,
            stdin: false,
        }
    }

    fn at(&self, i: usize) -> u8 {
        self.bytes.get(i).copied().unwrap_or(0)
    }

    /// The side of a rule that matters here.
    fn other(&mut self, rule: u8) -> bool {
        if self.seen & rule == 0 {
            self.seen |= rule;
            self.asked[self.count] = rule;
            self.count += 1;
        }
        self.sides & rule != 0
    }

    /// Gives each token to `out`. Marks in `inside` what this reading holds
    /// to be in a string, a name, a comment, brackets or data.
    fn run(
        &mut self,
        out: &mut impl FnMut(Token),
        inside: &mut Bits,
        marks: &mut Marks,
    ) -> Result<(), String> {
        // A byte order mark stays before the first token.
        let mut i = if self.source.starts_with('\u{feff}') {
            3
        } else {
            0
        };
        // Where the token before ended, and whether it was `e`.
        let mut escaped_from = None;
        while i < self.bytes.len() {
            if is_space(self.bytes[i]) {
                i += 1;
                continue;
            }
            let depth = self.depth;
            let (end, kind) = self.token(i, escaped_from == Some(i), &mut marks.starts)?;
            // The length fits: the input limit is far below 4 GiB.
            let token = |start: usize, kind| Token {
                start: start as u32,
                end: end as u32,
                kind,
            };
            if depth == 0 && self.depth > 0 {
                self.opened = i;
            } else if depth > 0 && self.depth == 0 {
                // A subscript is one piece, like a name in brackets.
                inside.set(self.opened, end);
                marks.within.set(self.opened + 1, end);
                out(token(self.opened, Kind::Quoted));
            }
            if depth == 0 && self.depth == 0 {
                out(token(i, kind));
                if kind != Kind::Code {
                    inside.set(i, end);
                }
            }
            marks.within.set(i + 1, end);
            let single = end == i + 1;
            escaped_from = (single && matches!(self.bytes[i], b'e' | b'E')).then_some(end);
            let word = i;
            i = end;
            if kind != Kind::Code {
                continue;
            }
            if self.bytes[word] == b';' {
                if self.copy && self.stdin {
                    let data = self.data_end(i);
                    out(Token {
                        start: i as u32,
                        end: data as u32,
                        kind: Kind::Data,
                    });
                    inside.set(i, data);
                    marks.within.set(i + 1, data);
                    i = data;
                }
                (self.first, self.copy, self.from, self.stdin) = (true, false, false, false);
            } else {
                let text = &self.bytes[word..end];
                self.copy |= self.first && text.eq_ignore_ascii_case(b"copy");
                self.stdin |= self.from && text.eq_ignore_ascii_case(b"stdin");
                self.from = text.eq_ignore_ascii_case(b"from");
                self.first = false;
            }
        }
        if self.depth > 0 {
            return Err(self.unclosed("bracket", self.opened));
        }
        Ok(())
    }

    /// The token at `i`; `prefixed` when an `e` touches it from the left.
    fn token(
        &mut self,
        i: usize,
        prefixed: bool,
        starts: &mut Bits,
    ) -> Result<(usize, Kind), String> {
        let byte = self.bytes[i];
        let next = self.at(i + 1);
        Ok(match byte {
            b'-' if next == b'-' => {
                starts.set(i, i + 1);
                let after = self.at(i + 2);
                if is_space(after) || after.is_ascii_control() || !self.other(rule::SPACED_DASH) {
                    (line_end(self.bytes, i), Kind::Line)
                } else {
                    (i + 1, Kind::Code)
                }
            }
            b'#' | b'/' if byte == b'#' || next == b'/' => {
                starts.set(i, i + 1);
                if self.other(rule::HASH) {
                    (line_end(self.bytes, i), Kind::Line)
                } else {
                    (i + 1, Kind::Code)
                }
            }
            // `\'` is no command: it is what a reading without escapes
            // leaves behind.
            b'\\' if !matches!(next, b'\'' | b'"' | b'`') => {
                starts.set(i, i + 1);
                if self.other(rule::NO_COMMANDS) {
                    (i + 1, Kind::Code)
                } else {
                    (line_end(self.bytes, i), Kind::Line)
                }
            }
            b'/' if next == b'*' => (self.comment(i)?, Kind::Comment),
            b'*' if next == b'/' && self.at(i + 2) != b'*' => {
                return Err(format!("Line {}: */ closes no comment.", self.line(i)));
            }
            b'\'' => (self.quote(i, b'\'', prefixed, "string")?, Kind::Quoted),
            b'"' => (self.quote(i, b'"', false, "quoted name")?, Kind::Quoted),
            b'`' => (self.plain_quote(i, b'`', "quoted name")?, Kind::Quoted),
            b'[' => {
                if let Some(end) = self.simple_bracket(i) {
                    (end, Kind::Quoted)
                } else if self.other(rule::SUBSCRIPT) {
                    self.depth += 1;
                    (i + 1, Kind::Code)
                } else {
                    (self.plain_quote(i, b']', "bracket")?, Kind::Quoted)
                }
            }
            b']' => {
                self.depth = self
                    .depth
                    .checked_sub(1)
                    .ok_or_else(|| format!("Line {}: ] closes no bracket.", self.line(i)))?;
                (i + 1, Kind::Code)
            }
            b'$' => match self.dollar(i)? {
                Some(end) => (end, Kind::Quoted),
                None => self.word(i)?,
            },
            _ if is_word(byte) => self.word(i)?,
            _ => (i + 1, Kind::Code),
        })
    }

    /// `[name]` with nothing in it that a subscript would read otherwise.
    fn simple_bracket(&self, i: usize) -> Option<usize> {
        let mut j = i + 1;
        loop {
            match self.at(j) {
                b']' => return (self.at(j + 1) != b']').then_some(j + 1),
                0 | b'[' | b'\'' | b'"' | b'`' | b'-' | b'/' | b'#' | b'\\' | b'$' | b'*' => {
                    return None;
                }
                _ => j += 1,
            }
        }
    }

    fn line(&self, i: usize) -> usize {
        let mut lines = 1;
        for (n, &b) in self.bytes[..i].iter().enumerate() {
            if b == b'\n' || (b == b'\r' && self.at(n + 1) != b'\n') {
                lines += 1;
            }
        }
        lines
    }

    fn unclosed(&self, what: &str, i: usize) -> String {
        format!("Unclosed {what} starting on line {}.", self.line(i))
    }

    /// Block comments nest in PostgreSQL and not elsewhere.
    fn comment(&mut self, i: usize) -> Result<usize, String> {
        let mut depth = 1;
        let mut j = i + 2;
        while j < self.bytes.len() {
            match self.bytes[j] {
                b'*' if self.at(j + 1) == b'/' => {
                    depth -= 1;
                    j += 2;
                    if depth == 0 {
                        return Ok(j);
                    }
                }
                b'/' if self.at(j + 1) == b'*' => {
                    if self.other(rule::FLAT) {
                        j += 1;
                    } else {
                        depth += 1;
                        j += 2;
                    }
                }
                _ => j += 1,
            }
        }
        Err(self.unclosed("comment", i))
    }

    /// From the quote at `i` to the `close` of it; two in a row are one
    /// inside, and nothing escapes.
    fn plain_quote(&self, i: usize, close: u8, what: &str) -> Result<usize, String> {
        let mut j = i + 1;
        while j < self.bytes.len() {
            if self.bytes[j] != close {
                j += 1;
            } else if self.at(j + 1) == close {
                j += 2;
            } else {
                return Ok(j + 1);
            }
        }
        Err(self.unclosed(what, i))
    }

    /// The same for a string, where a backslash may escape.
    fn quote(&mut self, i: usize, close: u8, prefixed: bool, what: &str) -> Result<usize, String> {
        let mut j = i + 1;
        while j < self.bytes.len() {
            let byte = self.bytes[j];
            if byte == b'\\' {
                // Two backslashes read alike either way; only one before the
                // closing quote does not.
                let next = self.at(j + 1);
                if next == b'\\' {
                    j += 2;
                    continue;
                }
                if next == close {
                    // PostgreSQL's E'...' has escapes of its own.
                    let escapes = prefixed || self.other(rule::ESCAPES);
                    j += if escapes { 2 } else { 1 };
                    continue;
                }
            }
            if byte != close {
                j += 1;
            } else if self.at(j + 1) == close {
                j += 2;
            } else {
                return Ok(j + 1);
            }
        }
        Err(self.unclosed(what, i))
    }

    /// PostgreSQL's `$tag$ ... $tag$`, the tag empty or a name.
    fn dollar(&self, i: usize) -> Result<Option<usize>, String> {
        let mut j = i + 1;
        if !self.at(j).is_ascii_digit() {
            while is_word(self.at(j)) && self.at(j) != b'$' {
                j += 1;
            }
        }
        if self.at(j) != b'$' {
            return Ok(None);
        }
        let tag = &self.source[i..=j];
        match self.source[j + 1..].find(tag) {
            Some(n) => Ok(Some(j + 1 + n + tag.len())),
            None => Err(self.unclosed("dollar quote", i)),
        }
    }

    /// A word; or a client program's `rem` or `prompt` line, or Oracle's
    /// `q'[ ... ]'`, which begin like one.
    fn word(&mut self, i: usize) -> Result<(usize, Kind), String> {
        let mut j = i + 1;
        while j < self.bytes.len() && is_word(self.bytes[j]) {
            j += 1;
        }
        let word = &self.bytes[i..j];
        if matches!(word.first(), Some(b'r' | b'R' | b'p' | b'P'))
            && [&b"rem"[..], b"remark", b"prompt"]
                .iter()
                .any(|w| word.eq_ignore_ascii_case(w))
            && self.begins_line(i)
            && !self.other(rule::NO_COMMANDS)
        {
            return Ok((line_end(self.bytes, i), Kind::Line));
        }
        let mark = self.at(j + 1);
        if (word.eq_ignore_ascii_case(b"q") || word.eq_ignore_ascii_case(b"nq"))
            && self.at(j) == b'\''
            && mark.is_ascii_graphic()
        {
            let close = match mark {
                b'[' => b']',
                b'(' => b')',
                b'{' => b'}',
                b'<' => b'>',
                other => other,
            };
            let end = self.bytes[j + 2..]
                .windows(2)
                .position(|pair| pair == [close, b'\''])
                .ok_or_else(|| self.unclosed("string", i))?;
            return Ok((j + 2 + end + 2, Kind::Quoted));
        }
        Ok((j, Kind::Code))
    }

    /// Whether only white space stands before `i` on its line.
    fn begins_line(&self, i: usize) -> bool {
        let before = self.bytes[..i]
            .iter()
            .rev()
            .find(|&&b| !matches!(b, b' ' | b'\t' | 0x0b | 0x0c));
        matches!(before, None | Some(b'\n' | b'\r' | 0xbf))
    }

    /// Past the line `\.`, or the end of the text.
    fn data_end(&self, i: usize) -> usize {
        let mut at = i;
        loop {
            let end = line_end(self.bytes, at);
            if &self.bytes[at..end] == b"\\." || end == self.bytes.len() {
                return end;
            }
            at = end + 1;
        }
    }
}
