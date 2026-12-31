//! Cuts a text into the pieces whose insides must not change. Punctuation
//! is taken one character at a time: the layout never changes whether two
//! pieces touch where that could matter, so operators need no list.
//!
//! Where dialects disagree, a region is chosen that is safe under both
//! readings, or the text is refused.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    /// A word, a number or one character of punctuation.
    Code,
    /// A string or a quoted name, brackets included.
    Quoted,
    /// `/* */`.
    Comment,
    /// Runs to the end of its line: `--`, `#`, a client's `\` command.
    Line,
    /// A line of a client program between statements: `GO` or `/`.
    Separator,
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

/// The pieces of `source`. A backslash before a quote escapes it in some
/// dialects and not in others, so both readings are made: they must agree
/// unless only one of them closes everything.
pub(crate) fn tokens(source: &str) -> Result<Vec<Token>, String> {
    if u32::try_from(source.len()).is_err() {
        return Err("The text is too large.".to_string());
    }
    let standard = Lexer::new(source, false).run();
    if !source.contains("\\'") && !source.contains("\\\"") {
        return standard;
    }
    match (standard, Lexer::new(source, true).run()) {
        (Ok(a), Ok(b)) if a == b => Ok(a),
        (Ok(_), Ok(_)) => Err("A backslash before a quote can be read two ways here: \
                               write the quote twice instead."
            .to_string()),
        (Ok(tokens), Err(_)) | (Err(_), Ok(tokens)) => Ok(tokens),
        (Err(error), Err(_)) => Err(error),
    }
}

fn is_space(byte: u8) -> bool {
    matches!(byte, b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c)
}

fn is_word(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'$' || byte >= 0x80
}

struct Lexer<'a> {
    source: &'a str,
    bytes: &'a [u8],
    backslash: bool,
    /// Bytes that the searches which may fail can still look at, so that a
    /// text full of openers takes no square time.
    budget: usize,
    out: Vec<Token>,
    /// Where the current statement's tokens begin in `out`.
    statement: usize,
}

impl<'a> Lexer<'a> {
    fn new(source: &'a str, backslash: bool) -> Self {
        Self {
            source,
            bytes: source.as_bytes(),
            backslash,
            budget: source.len().saturating_mul(4) + 4096,
            out: Vec::new(),
            statement: 0,
        }
    }

    fn at(&self, i: usize) -> u8 {
        self.bytes.get(i).copied().unwrap_or(0)
    }

    fn run(mut self) -> Result<Vec<Token>, String> {
        // A byte order mark stays before the first token.
        let mut i = if self.source.starts_with('\u{feff}') {
            3
        } else {
            0
        };
        while i < self.bytes.len() {
            if is_space(self.bytes[i]) {
                i += 1;
                continue;
            }
            let (end, kind) = self.token(i)?;
            self.push(i, end, kind);
            i = end;
            if kind == Kind::Code && self.bytes[end - 1] == b';' {
                if self.copies_from_stdin() {
                    let data = self.data_end(end);
                    self.push(end, data, Kind::Data);
                    i = data;
                }
                self.statement = self.out.len();
            } else if kind == Kind::Separator {
                self.statement = self.out.len();
            }
        }
        Ok(self.out)
    }

    fn push(&mut self, start: usize, end: usize, kind: Kind) {
        // `tokens` has checked that the length fits.
        self.out.push(Token {
            start: start as u32,
            end: end as u32,
            kind,
        });
    }

    fn token(&mut self, i: usize) -> Result<(usize, Kind), String> {
        let byte = self.bytes[i];
        let next = self.at(i + 1);
        if matches!(byte, b'/' | b'g' | b'G') && self.is_separator(i) {
            return Ok((self.line_end(i), Kind::Separator));
        }
        Ok(match byte {
            b'-' if next == b'-' => (self.line_end(i), Kind::Line),
            b'\\' => (self.line_end(i), Kind::Line),
            b'#' => (self.hash(i)?, Kind::Line),
            b'/' if next == b'*' => (self.comment(i)?, Kind::Comment),
            b'\'' => {
                // PostgreSQL's E'...' always has backslash escapes.
                let escapes = self.backslash || self.word_before(i).eq_ignore_ascii_case("e");
                (self.quote(i, escapes, "string")?, Kind::Quoted)
            }
            b'"' => (self.quote(i, self.backslash, "quoted name")?, Kind::Quoted),
            b'`' => (self.quote(i, false, "quoted name")?, Kind::Quoted),
            b'[' => (self.bracket(i)?, Kind::Quoted),
            b'$' => match self.dollar(i)? {
                Some(end) => (end, Kind::Quoted),
                None => self.word(i)?,
            },
            _ if is_word(byte) => self.word(i)?,
            _ => (i + 1, Kind::Code),
        })
    }

    /// `GO` (with a count or a comment) alone on its line, or `/` alone in
    /// the first column.
    fn is_separator(&self, i: usize) -> bool {
        let indent = self.bytes[..i]
            .iter()
            .rev()
            .take_while(|&&b| b == b' ' || b == b'\t')
            .count();
        let before = &self.bytes[..i - indent];
        if !matches!(before.last(), None | Some(b'\n' | b'\r')) {
            return false;
        }
        // After a comma it is a column of that name, on a line of its own.
        let listed = self
            .out
            .last()
            .is_some_and(|t| matches!(t.text(self.source), "," | "("));
        let line = &self.source[i..self.line_end(i)];
        if line.trim_end() == "/" {
            return indent == 0;
        }
        let Some(word) = line.get(..2) else {
            return false;
        };
        let rest = &line[2..];
        let count = rest.trim();
        word.eq_ignore_ascii_case("go")
            && !listed
            && (rest.is_empty() || rest.starts_with([' ', '\t']))
            && (count.starts_with("--") || count.bytes().all(|b| b.is_ascii_digit()))
    }

    fn line_end(&self, i: usize) -> usize {
        self.bytes[i..]
            .iter()
            .position(|&b| b == b'\n' || b == b'\r')
            .map_or(self.bytes.len(), |n| i + n)
    }

    /// `#` begins a comment in MySQL and is an operator or part of a name
    /// elsewhere. Keeping the rest of the line as it is suits both, unless
    /// something opens there and closes on a later line.
    fn hash(&self, i: usize) -> Result<usize, String> {
        let end = self.line_end(i);
        let next = self.at(i + 1);
        if !is_space(next) && next != 0 && leaves_open(&self.bytes[i + 1..end]) {
            return Err(format!(
                "Line {}: # can be a comment or part of the query, and what follows it \
                 does not close on the line.",
                self.line(i)
            ));
        }
        Ok(end)
    }

    fn line(&self, i: usize) -> usize {
        let before = &self.bytes[..i];
        let mut lines = 1;
        for (n, &b) in before.iter().enumerate() {
            if b == b'\n' || (b == b'\r' && self.at(n + 1) != b'\n') {
                lines += 1;
            }
        }
        lines
    }

    fn unclosed(&self, what: &str, i: usize) -> String {
        format!("Unclosed {what} starting on line {}.", self.line(i))
    }

    fn spend(&mut self, bytes: usize) -> Result<(), String> {
        self.budget = self
            .budget
            .checked_sub(bytes)
            .ok_or("Too many brackets or comments are left open.")?;
        Ok(())
    }

    /// Block comments nest in PostgreSQL and not elsewhere. The nested end
    /// is used where there is one.
    fn comment(&mut self, i: usize) -> Result<usize, String> {
        let mut depth = 1;
        let mut flat = None;
        let mut j = i + 2;
        while j < self.bytes.len() && depth > 0 {
            match (self.bytes[j], self.at(j + 1)) {
                (b'*', b'/') => {
                    depth -= 1;
                    j += 2;
                    flat.get_or_insert(j);
                }
                (b'/', b'*') => {
                    depth += 1;
                    j += 2;
                }
                _ => j += 1,
            }
        }
        if depth == 0 {
            return Ok(j);
        }
        self.spend(j - i)?;
        flat.ok_or_else(|| self.unclosed("comment", i))
    }

    /// From the quote at `i` to the one that closes it; two in a row are a
    /// quote inside.
    fn quote(&self, i: usize, escapes: bool, what: &str) -> Result<usize, String> {
        after_quote(self.bytes, i, escapes).ok_or_else(|| self.unclosed(what, i))
    }

    /// `[name]` of SQL Server, where `]]` is a `]` of the name, or an array
    /// subscript, where brackets nest and hold strings. All of it is kept;
    /// where the two readings end apart, the longer one is.
    fn bracket(&mut self, i: usize) -> Result<usize, String> {
        let mut depth = 0_usize;
        let mut nested = false;
        let mut subscript = None;
        let mut j = i;
        while j < self.bytes.len() {
            match (self.bytes[j], self.at(j + 1)) {
                (b'[', _) => {
                    nested |= depth > 0;
                    depth += 1;
                }
                (b']', _) => {
                    depth -= 1;
                    if depth == 0 {
                        subscript = Some(j + 1);
                        break;
                    }
                }
                (b'\'' | b'"' | b'`', _) => match after_quote(self.bytes, j, false) {
                    Some(end) => j = end - 1,
                    None => j = self.bytes.len(),
                },
                (b'-', b'-') => j = self.line_end(j),
                (b'/', b'*') => match self.source[j + 2..].find("*/") {
                    Some(n) => j += n + 3,
                    None => j = self.bytes.len(),
                },
                _ => {}
            }
            j += 1;
        }
        if let Some(end) = subscript
            && nested
        {
            return Ok(end);
        }
        if subscript.is_none() {
            self.spend(self.bytes.len() - i)?;
        }
        let name = self.name_end(i);
        let end = name
            .max(subscript)
            .ok_or_else(|| self.unclosed("bracket", i))?;
        // What the search for the name looked at and does not keep.
        self.spend(name.unwrap_or(self.bytes.len()).saturating_sub(end))?;
        Ok(end)
    }

    /// Past the `]` that ends the SQL Server name opened at `i`.
    fn name_end(&self, i: usize) -> Option<usize> {
        let mut j = i + 1;
        while j < self.bytes.len() {
            if self.bytes[j] == b']' {
                if self.at(j + 1) != b']' {
                    return Some(j + 1);
                }
                j += 1;
            }
            j += 1;
        }
        None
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

    /// The word that touches `i` from the left.
    fn word_before(&self, i: usize) -> &str {
        match self.out.last() {
            Some(token) if token.end as usize == i => token.text(self.source),
            _ => "",
        }
    }

    fn copies_from_stdin(&self) -> bool {
        let words = || {
            self.out[self.statement..]
                .iter()
                .filter(|t| t.kind == Kind::Code)
        };
        let is = |t: &Token, word: &str| t.text(self.source).eq_ignore_ascii_case(word);
        words().next().is_some_and(|t| is(t, "copy"))
            && words()
                .zip(words().skip(1))
                .any(|(a, b)| is(a, "from") && is(b, "stdin"))
    }

    /// Past the line `\.`, or the end of the text.
    fn data_end(&self, i: usize) -> usize {
        let mut at = i;
        loop {
            let end = self.line_end(at);
            if &self.bytes[at..end] == b"\\." || end == self.bytes.len() {
                return end;
            }
            at = end + 1;
        }
    }
}

/// Past the quote that closes the one at `i`.
fn after_quote(bytes: &[u8], i: usize, escapes: bool) -> Option<usize> {
    let quote = bytes[i];
    let mut j = i + 1;
    while j < bytes.len() {
        if escapes && bytes[j] == b'\\' {
            j += 2;
        } else if bytes[j] != quote {
            j += 1;
        } else if bytes.get(j + 1) == Some(&quote) {
            j += 2;
        } else {
            return Some(j + 1);
        }
    }
    None
}

/// Whether a quote or a block comment opens in `line` and does not close.
fn leaves_open(line: &[u8]) -> bool {
    let mut i = 0;
    while i < line.len() {
        match (line[i], line.get(i + 1)) {
            (b'\'' | b'"' | b'`', _) => match after_quote(line, i, false) {
                Some(end) => i = end,
                None => return true,
            },
            (b'/', Some(b'*')) => match line[i + 2..].windows(2).position(|p| p == b"*/") {
                Some(n) => i += n + 4,
                None => return true,
            },
            _ => i += 1,
        }
    }
    false
}
