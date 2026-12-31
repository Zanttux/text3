//! Cuts a text into the pieces whose insides must not change, and finds the
//! lines where white space must not change either.
//!
//! The dialect is unknown, so nothing is guessed: the text is read under
//! every combination of the rules that dialects disagree on. White space may
//! change only on lines where all readings agree, byte for byte, on what is
//! inside a string, a name, a comment or brackets. A reading that leaves
//! something open at the end of the text is dropped, as no query of its
//! dialect. Punctuation is taken one character at a time: the layout never
//! changes whether two pieces touch where that could matter.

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
        for i in from..to {
            self.0[i / 64] |= 1 << (i % 64);
        }
    }

    pub(crate) fn any(&self, from: usize, to: usize) -> bool {
        (from..to).any(|i| self.0[i / 64] & (1 << (i % 64)) != 0)
    }
}

#[derive(Debug)]
pub(crate) struct Lexed {
    pub tokens: Vec<Token>,
    /// The lines that are kept as they are.
    pub kept: Bits,
    /// Positions inside a piece in some reading: nothing is put there.
    pub inner: Bits,
    /// From a `#`, `--` or `//` to the end of its line: whether or not it
    /// begins a comment, no line break is added or removed there.
    pub open: Bits,
    /// The lines that a client program could take for a command of its own.
    pub client: Bits,
}

/// One way of reading the rules that dialects disagree on.
#[derive(Debug, Clone, Copy)]
struct Reading {
    /// `#` and `//` begin a comment, or are operators and parts of names.
    hash: bool,
    /// `--` begins a comment only before white space (MySQL), or always.
    spaced_dash: bool,
    /// Block comments nest (PostgreSQL), or not.
    nested: bool,
    /// A backslash escapes in a string, or not.
    escapes: bool,
    /// `[` opens a quoted name (SQL Server), or a subscript.
    brackets: bool,
}

impl Reading {
    /// The rules as bits; 0 is the reading that gives the tokens, if it
    /// closes everything.
    fn from(bits: u8) -> Self {
        Self {
            hash: bits & 1 != 0,
            spaced_dash: bits & 2 != 0,
            nested: bits & 4 == 0,
            escapes: bits & 8 != 0,
            brackets: bits & 16 == 0,
        }
    }
}

pub(crate) fn lex(source: &str) -> Result<Lexed, String> {
    let len = source.len();
    // The rules that the text gives a chance to differ.
    let has = |part: &str| source.contains(part);
    let relevant = u8::from(has("#") || has("//"))
        | u8::from(has("--")) << 1
        | u8::from(has("/*")) << 2
        | u8::from(has("\\")) << 3
        | u8::from(has("[")) << 4;
    let mut some = Bits::new(len, false);
    let mut every = Bits::new(len, true);
    let mut here = Bits::new(len, false);
    let mut within = Bits::new(len, false);
    let mut inner = Bits::new(len, false);
    let mut primary = None;
    let mut failure = None;
    for bits in 0..32 {
        if bits & !relevant != 0 {
            continue;
        }
        here.0.fill(0);
        within.0.fill(0);
        let reading = Reading::from(bits);
        let mut count = 0;
        match Walker::new(source, reading).run(&mut |_| count += 1, &mut here, &mut within) {
            Ok(()) => {
                primary.get_or_insert((reading, count));
                for ((some, every), here) in some.0.iter_mut().zip(&mut every.0).zip(&here.0) {
                    *some |= here;
                    *every &= here;
                }
                for (inner, within) in inner.0.iter_mut().zip(&within.0) {
                    *inner |= within;
                }
            }
            Err(error) => {
                failure.get_or_insert(error);
            }
        }
    }
    let Some((reading, count)) = primary else {
        return Err(failure.unwrap_or_default());
    };
    let mut tokens = Vec::with_capacity(count);
    Walker::new(source, reading).run(&mut |token| tokens.push(token), &mut here, &mut within)?;

    let mut kept = Bits::new(len, false);
    let mut commands = Bits::new(len, false);
    let mut open = Bits::new(len, false);
    let bytes = source.as_bytes();
    let mut start = 0;
    while start < len {
        let end = line_end(bytes, start);
        let command = client::is_command(&source[start..end]);
        if command {
            commands.set(start, end);
        }
        let line = &bytes[start..end];
        if let Some(at) = (0..line.len())
            .find(|&i| line[i] == b'#' || matches!(line.get(i..i + 2), Some(b"--" | b"//")))
        {
            open.set(start + at, end);
        }
        let differs = (start..(end + 1).min(len))
            .any(|i| (some.0[i / 64] & !every.0[i / 64]) & (1 << (i % 64)) != 0);
        if command || differs {
            kept.set(start, (end + 1).min(len));
        }
        start = end + 1;
    }
    Ok(Lexed {
        tokens,
        kept,
        inner,
        open,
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

/// One pass over the text under one reading. It never goes back.
struct Walker<'a> {
    source: &'a str,
    bytes: &'a [u8],
    reading: Reading,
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
    fn new(source: &'a str, reading: Reading) -> Self {
        Self {
            source,
            bytes: source.as_bytes(),
            reading,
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

    /// Gives each token to `out`. Marks in `inside` what this reading holds
    /// to be in a string, a name, a comment, brackets or data, and in
    /// `within` the positions that are inside one piece.
    fn run(
        mut self,
        out: &mut impl FnMut(Token),
        inside: &mut Bits,
        within: &mut Bits,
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
            let (end, kind) = self.token(i, escaped_from == Some(i))?;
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
                within.set(self.opened + 1, end);
                out(token(self.opened, Kind::Quoted));
            }
            if depth == 0 && self.depth == 0 {
                out(token(i, kind));
                if kind != Kind::Code {
                    inside.set(i, end);
                }
                within.set(i + 1, end);
            }
            let text = &self.source[i..end];
            escaped_from = text.eq_ignore_ascii_case("e").then_some(end);
            i = end;
            if kind != Kind::Code {
                continue;
            }
            if text == ";" {
                if self.copy && self.stdin {
                    let data = self.data_end(i);
                    out(Token {
                        start: i as u32,
                        end: data as u32,
                        kind: Kind::Data,
                    });
                    inside.set(i, data);
                    within.set(i + 1, data);
                    i = data;
                }
                (self.first, self.copy, self.from, self.stdin) = (true, false, false, false);
            } else {
                self.copy |= self.first && text.eq_ignore_ascii_case("copy");
                self.stdin |= self.from && text.eq_ignore_ascii_case("stdin");
                self.from = text.eq_ignore_ascii_case("from");
                self.first = false;
            }
        }
        if self.depth > 0 {
            return Err(self.unclosed("bracket", self.opened));
        }
        Ok(())
    }

    /// The token at `i`; `prefixed` when an `e` touches it from the left.
    fn token(&mut self, i: usize, prefixed: bool) -> Result<(usize, Kind), String> {
        let byte = self.bytes[i];
        let next = self.at(i + 1);
        let line = || Ok((line_end(self.bytes, i), Kind::Line));
        match byte {
            b'-' if next == b'-' => {
                let after = self.at(i + 2);
                if !self.reading.spaced_dash || is_space(after) || after.is_ascii_control() {
                    line()
                } else {
                    Ok((i + 1, Kind::Code))
                }
            }
            b'#' if self.reading.hash => line(),
            b'/' if next == b'/' && self.reading.hash => line(),
            // `\'` is no command: it is what a reading without escapes
            // leaves behind.
            b'\\' if !matches!(next, b'\'' | b'"' | b'`') => line(),
            b'/' if next == b'*' => Ok((self.comment(i)?, Kind::Comment)),
            b'*' if next == b'/' && self.at(i + 2) != b'*' => {
                Err(format!("Line {}: */ closes no comment.", self.line(i)))
            }
            b'\'' => {
                // PostgreSQL's E'...' always has backslash escapes.
                let escapes = self.reading.escapes || prefixed;
                Ok((self.quote(i, b'\'', escapes, "string")?, Kind::Quoted))
            }
            b'"' => {
                let escapes = self.reading.escapes;
                Ok((self.quote(i, b'"', escapes, "quoted name")?, Kind::Quoted))
            }
            b'`' => Ok((self.quote(i, b'`', false, "quoted name")?, Kind::Quoted)),
            b'[' if self.reading.brackets => {
                Ok((self.quote(i, b']', false, "bracket")?, Kind::Quoted))
            }
            b'[' => {
                self.depth += 1;
                Ok((i + 1, Kind::Code))
            }
            b']' => {
                self.depth = self
                    .depth
                    .checked_sub(1)
                    .ok_or_else(|| format!("Line {}: ] closes no bracket.", self.line(i)))?;
                Ok((i + 1, Kind::Code))
            }
            b'$' => match self.dollar(i)? {
                Some(end) => Ok((end, Kind::Quoted)),
                None => self.word(i),
            },
            _ if is_word(byte) => self.word(i),
            _ => Ok((i + 1, Kind::Code)),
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
    fn comment(&self, i: usize) -> Result<usize, String> {
        let mut depth = 1;
        let mut j = i + 2;
        while j < self.bytes.len() {
            match (self.bytes[j], self.at(j + 1)) {
                (b'*', b'/') => {
                    depth -= 1;
                    j += 2;
                    if depth == 0 {
                        return Ok(j);
                    }
                }
                (b'/', b'*') if self.reading.nested => {
                    depth += 1;
                    j += 2;
                }
                _ => j += 1,
            }
        }
        Err(self.unclosed("comment", i))
    }

    /// From the quote at `i` to the `close` of it; two in a row are one
    /// inside.
    fn quote(&self, i: usize, close: u8, escapes: bool, what: &str) -> Result<usize, String> {
        let mut j = i + 1;
        while j < self.bytes.len() {
            if escapes && self.bytes[j] == b'\\' {
                j += 2;
            } else if self.bytes[j] != close {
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

    /// A word, or Oracle's `q'[ ... ]'`, which begins like one.
    fn word(&self, i: usize) -> Result<(usize, Kind), String> {
        let mut j = i + 1;
        while j < self.bytes.len() && is_word(self.bytes[j]) {
            j += 1;
        }
        let word = &self.source[i..j];
        let delimiter = self.at(j + 1);
        if (word.eq_ignore_ascii_case("q") || word.eq_ignore_ascii_case("nq"))
            && self.at(j) == b'\''
            && delimiter.is_ascii_graphic()
        {
            let close = match delimiter {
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
