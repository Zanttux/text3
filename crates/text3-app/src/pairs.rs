//! Closing brackets and quotes while typing, and putting them around
//! selected text (#1132); closing tags (#1156). Only what is typed: never paste or composed text.

use std::ops::Range;

use text3_core::{Document, Revision};
use text3_language::{Language, Style};

use crate::editor::{Command, Editor, VimLayer};
use crate::syntax::CharSpan;
use crate::tags::closing_tag;

/// With more carets than this, brackets are typed as they are.
const MAX_CARETS: usize = 1000;
/// The same while the highlighting is behind the text: each place in it is
/// then looked up through the edits since.
const MAX_CARETS_BEHIND: usize = 50;
/// How far into its line a line comment's prefix is looked for.
const MAX_INDENT: usize = 200;

/// What the view needs to pair in this file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PairRules {
    pub language: Language,
    /// The revision the highlighting given with them was made for; `None`
    /// without highlighting: then nothing is closed, only surrounded.
    pub spans_at: Option<Revision>,
}

/// What typing a character does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Typing {
    /// It is typed.
    Plain,
    /// It is typed and its closing character put after the caret.
    Close(char),
    /// It is there already, put in by Text³: the caret goes past it.
    Over,
    /// It and its closing character go around the selections.
    Around(char),
}

/// The closing characters put in while typing that the caret is still
/// before.
#[derive(Debug, Default)]
pub(crate) struct Closers {
    /// (opening, closing) positions at revision `at`.
    pairs: Vec<(usize, usize)>,
    at: Option<Revision>,
}

fn closing(c: char) -> Option<char> {
    Some(match c {
        '(' => ')',
        '[' => ']',
        '{' => '}',
        '"' | '\'' | '`' => c,
        _ => return None,
    })
}

fn is_quote(c: char) -> bool {
    matches!(c, '"' | '\'' | '`')
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// The span the character at `at` is in, in spans made for revision
/// `since` (each found by where its ends are now).
fn span_at<'a>(
    doc: &Document,
    since: Revision,
    spans: &'a [CharSpan],
    at: usize,
) -> Option<(&'a CharSpan, Range<usize>)> {
    let now = |p: u32| {
        let mut p = [p as usize];
        doc.map_since(since, &mut p);
        p[0]
    };
    let i = spans.partition_point(|s| now(s.range.end) <= at);
    let span = spans.get(i)?;
    let range = now(span.range.start)..now(span.range.end);
    range.contains(&at).then_some((span, range))
}

/// How the character at `at` is highlighted, by spans made for revision
/// `since`; `None` also when that is too long ago.
pub fn style_at(doc: &Document, since: Revision, spans: &[CharSpan], at: usize) -> Option<Style> {
    if since == doc.revision() {
        let at = at as u32;
        let i = spans.partition_point(|s| s.range.end <= at);
        return spans
            .get(i)
            .filter(|s| s.range.contains(&at))
            .map(|s| s.style);
    }
    doc.map_since(since, &mut [])
        .then(|| span_at(doc, since, spans, at))
        .flatten()
        .map(|(s, _)| s.style)
}

/// Whether the caret at `at` is inside a comment or a string.
fn in_text(doc: &Document, since: Revision, spans: &[CharSpan], at: usize) -> bool {
    let rope = doc.rope();
    let look = |p: usize| {
        let (span, range) = span_at(doc, since, spans, p)?;
        let quoted = rope.get_char(range.start).is_some_and(is_quote);
        let text = matches!(span.style, Style::Comment | Style::String | Style::Escape);
        (text || quoted).then_some((span.style, range))
    };
    let Some((style, range)) = at.checked_sub(1).and_then(look) else {
        return false;
    };
    match rope.get_char(at) {
        Some(c) if c != '\n' && c != '\r' => look(at).is_some(),
        // At the end of a line a line comment goes on, a block comment that
        // is closed does not.
        _ if style == Style::Comment => {
            let text: String = rope.slice(range.start..at).into();
            ![
                ("/*", "*/"),
                ("<!--", "-->"),
                ("{-", "-}"),
                ("<#", "#>"),
                ("(*", "*)"),
                ("#|", "|#"),
                ("--[", "]"),
            ]
            .iter()
            .any(|(open, end)| text.starts_with(open) && text.ends_with(end))
        }
        _ => look(at).is_some(),
    }
}

impl Editor {
    /// Forget the closing characters no caret is before any more. Called
    /// after everything that may have moved a caret or changed the text.
    pub fn settle_closers(&mut self) {
        if self.closers.pairs.is_empty() {
            return;
        }
        let mut closers = std::mem::take(&mut self.closers);
        let doc = self.document();
        let rope = doc.rope();
        // Each position and the one after it: the same place for both means
        // that the character was deleted.
        let mut ends: Vec<usize> = closers
            .pairs
            .iter()
            .flat_map(|&(o, c)| [o, o + 1, c, c + 1])
            .collect();
        if !closers.at.is_some_and(|at| doc.map_since(at, &mut ends)) {
            return;
        }
        closers.pairs = ends
            .chunks(4)
            .filter(|e| e[0] < e[1] && e[2] < e[3])
            .map(|e| (e[0], e[2]))
            .filter(|&(open, close)| {
                let pair = rope.get_char(open).and_then(closing);
                pair.is_some()
                    && pair == rope.get_char(close)
                    && self
                        .selections()
                        .iter()
                        .any(|s| open < s.range().start && s.range().end <= close)
            })
            .collect();
        closers.at = Some(doc.revision());
        self.closers = closers;
    }

    /// Whether every caret is right before a closing character Text³ put in.
    fn at_closers(&self) -> bool {
        let mut carets = self.selections().iter();
        !self.closers.pairs.is_empty()
            && self.selections().len() <= MAX_CARETS
            && carets.all(|s| s.is_empty() && self.closers.pairs.iter().any(|p| p.1 == s.head))
    }

    /// What typing `c` does here. The same for every caret, so that they
    /// stay in step and a macro repeats it.
    pub fn typing(&mut self, c: char, rules: &PairRules, spans: &[CharSpan]) -> Typing {
        self.settle_closers();
        let rope = self.document().rope();
        let mut carets = self.selections().iter();
        if self.at_closers() && carets.all(|s| rope.get_char(s.head) == Some(c)) {
            return Typing::Over;
        }
        let Some(close) = closing(c) else {
            return Typing::Plain;
        };
        if self.selections().iter().any(|s| !s.is_empty()) {
            // A backtick is a quote only in some languages.
            return if c == '`' && !rules.language.quotes_with(c) {
                Typing::Plain
            } else {
                Typing::Around(close)
            };
        }
        let most = if rules.spans_at == Some(self.document().revision()) {
            MAX_CARETS
        } else {
            MAX_CARETS_BEHIND
        };
        let closes = self.selections().len() <= most
            && (!is_quote(c) || rules.language.quotes_with(c))
            && self
                .selections()
                .iter()
                .all(|s| self.closes_at(s.head, c, rules, spans));
        if closes {
            Typing::Close(close)
        } else {
            Typing::Plain
        }
    }

    fn closes_at(&self, at: usize, c: char, rules: &PairRules, spans: &[CharSpan]) -> bool {
        let doc = self.document();
        let rope = doc.rope();
        // Highlighting so old that its places are not known counts as none.
        let Some(since) = rules.spans_at.filter(|&r| doc.map_since(r, &mut [])) else {
            return false;
        };
        let before = at.checked_sub(1).and_then(|p| rope.get_char(p));
        if rope.get_char(at).is_some_and(is_word)
            || before == Some('\\')
            // An apostrophe, or the second or third of `"""`.
            || is_quote(c) && before.is_some_and(|b| is_word(b) || b == c)
        {
            return false;
        }
        !self.in_comment_or_string(at, since, rules, spans)
    }

    fn in_comment_or_string(
        &self,
        at: usize,
        since: Revision,
        rules: &PairRules,
        spans: &[CharSpan],
    ) -> bool {
        let doc = self.document();
        let rope = doc.rope();
        // Just typed, so perhaps not highlighted yet: a string Text³ closed,
        // and a line that is a comment.
        let in_new_string = self.closers.pairs.iter().any(|&(open, close)| {
            open < at && at <= close && rope.get_char(open).is_some_and(is_quote)
        });
        let line = rope.line_to_char(rope.char_to_line(at));
        let head = rope.slice(line..at.min(line + MAX_INDENT)).to_string();
        let comment = rules
            .language
            .line_comment()
            .is_some_and(|p| head.trim_start().starts_with(p));
        in_new_string || comment || in_text(doc, since, spans, at)
    }

    /// The closing tag each caret gets when `>` is typed (#1156), as with
    /// brackets for every caret or for none. A macro types tags as they are:
    /// it could not repeat what is around them.
    fn closing_tags(&self, rules: &PairRules, spans: &[CharSpan]) -> Option<Vec<String>> {
        let doc = self.document();
        let rope = doc.rope();
        let lang = rules.language.builtin()?;
        let since = rules.spans_at.filter(|&r| doc.map_since(r, &mut []))?;
        if self.is_recording() || self.selections().len() > MAX_CARETS_BEHIND {
            return None;
        }
        self.selections()
            .iter()
            .map(|s| {
                let at = s.head;
                if !s.is_empty() || rope.get_char(at).is_some_and(is_word) {
                    return None;
                }
                let (open, tag) = closing_tag(rope, at, lang)?;
                (!self.in_comment_or_string(open + 1, since, rules, spans)).then_some(tag)
            })
            .collect()
    }

    /// Put `tags` after the carets, as an undo step of its own.
    fn insert_after_carets(&mut self, tags: &[String]) {
        let before = self.document().revision();
        let primary = self.selections().primary().head;
        let heads: Vec<usize> = self.selections().iter().map(|s| s.head).collect();
        self.insert_at_cursors(tags);
        if self.document().revision() == before {
            return;
        }
        // Each caret moves by the tags put in before it.
        let place = |&h: &usize| {
            let earlier = heads.iter().zip(tags).filter(|(o, _)| **o < h);
            let at = h + earlier.map(|(_, t)| t.chars().count()).sum::<usize>();
            (at, at)
        };
        let mut carets: Vec<_> = heads.iter().filter(|h| **h != primary).map(place).collect();
        carets.push(place(&primary));
        self.execute(Command::SetSelections(carets));
    }

    /// Remember the closing character after each caret.
    fn track_closers(&mut self) {
        self.settle_closers();
        let carets = self.selections().iter().map(|s| (s.head - 1, s.head));
        let new: Vec<_> = carets.collect();
        self.closers.pairs.extend(new);
        self.closers.at = Some(self.document().revision());
    }

    /// Type `c` as [`Self::typing`] says; false when it is to be typed as
    /// usual.
    pub fn type_paired(&mut self, c: char, rules: &PairRules, spans: &[CharSpan]) -> bool {
        if c == '>'
            && let Some(tags) = self.closing_tags(rules, spans)
        {
            self.execute(Command::Insert(c.into()));
            self.insert_after_carets(&tags);
            return true;
        }
        let typing = self.typing(c, rules, spans);
        match typing {
            Typing::Plain => return false,
            Typing::Over => {
                self.execute(Command::Right { extend: false });
            }
            Typing::Around(close) => {
                self.execute(Command::Pair(c, close));
            }
            Typing::Close(close) => {
                let before = self.document().revision();
                self.execute(Command::Pair(c, close));
                if self.document().revision() != before {
                    self.track_closers();
                }
            }
        }
        true
    }

    /// Backspace between a character and the closing one Text³ put after it
    /// removes both; false when it is to do what it always does.
    pub fn backspace_pair(&mut self) -> bool {
        self.settle_closers();
        if !self.between_pairs() {
            return false;
        }
        let mark = self.document().undo_mark();
        // In this order, undo puts the caret between the two again.
        self.execute(Command::Backspace);
        self.execute(Command::Delete);
        self.merge_undo_since(mark);
        true
    }

    fn between_pairs(&self) -> bool {
        let pairs = &self.closers.pairs;
        self.at_closers()
            && self
                .selections()
                .iter()
                .all(|s| s.head > 0 && pairs.contains(&(s.head - 1, s.head)))
    }

    /// Before the Vim layer's Insert mode types `c` at its one caret: a
    /// closing character that Text³ put there makes way, so that the layer
    /// types it itself and a count or `.` repeats what was typed. The
    /// closing character or tag to put in afterwards with
    /// [`Self::vim_close`].
    pub fn vim_typing(
        &mut self,
        layer: &mut VimLayer,
        c: char,
        rules: &PairRules,
        spans: &[CharSpan],
    ) -> Option<String> {
        if c == '>' && !layer.vim.insert_repeats() {
            return self.closing_tags(rules, spans)?.pop();
        }
        match self.typing(c, rules, spans) {
            Typing::Over => {
                self.vim_edit(layer, Command::Delete);
                None
            }
            // A count repeats the text at the caret, inside the pair.
            Typing::Close(close) if !layer.vim.insert_repeats() => Some(close.into()),
            _ => None,
        }
    }

    /// Before the Vim layer's Backspace: see [`Self::backspace_pair`].
    pub fn vim_backspace(&mut self, layer: &mut VimLayer) {
        self.settle_closers();
        if self.between_pairs() {
            self.vim_edit(layer, Command::Delete);
        }
    }

    /// Put `close` after the caret, as part of what the Vim layer typed.
    pub fn vim_close(&mut self, layer: &mut VimLayer, close: &str) {
        let before = self.document().revision();
        self.vim_edit(layer, Command::Insert(close.into()));
        if self.document().revision() != before {
            let len = close.chars().count();
            let at = self.selections().primary().head - len;
            self.execute(Command::PlaceCaret { at, extend: false });
            if len == 1 {
                self.track_closers();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use text3_language::Lang;

    /// An editor with fresh highlighting for every key; `|` is a caret.
    struct Typist {
        ed: Editor,
        lang: Lang,
        highlighter: text3_language::Highlighter,
        /// Highlighting of an older revision, instead.
        stale: Option<(Revision, Vec<CharSpan>)>,
    }

    impl Typist {
        fn new(lang: Lang, marked: &str) -> Self {
            let mut ed = Editor::new();
            let mut carets = Vec::new();
            let mut text = String::new();
            for c in marked.chars() {
                if c == '|' {
                    carets.push((text.chars().count(), text.chars().count()));
                } else {
                    text.push(c);
                }
            }
            ed.execute(Command::Insert(text));
            ed.execute(Command::SetSelections(carets));
            Self {
                ed,
                lang,
                highlighter: text3_language::Highlighter::new(),
                stale: None,
            }
        }

        fn spans(&mut self) -> (Revision, Vec<CharSpan>) {
            if let Some(s) = &self.stale {
                return s.clone();
            }
            let text = self.ed.document().text();
            let spans = self
                .highlighter
                .highlight(self.lang, text.as_bytes(), None)
                .unwrap();
            let spans = crate::syntax::to_char_spans(&text, &spans);
            (self.ed.document().revision(), spans)
        }

        fn key(&mut self, c: char) {
            let (at, spans) = self.spans();
            let rules = PairRules {
                language: self.lang.into(),
                spans_at: Some(at),
            };
            if !self.ed.type_paired(c, &rules, &spans) {
                self.ed.execute(Command::Insert(c.into()));
            }
        }

        fn keys(&mut self, text: &str) -> &mut Self {
            text.chars().for_each(|c| self.key(c));
            self
        }

        fn back(&mut self) -> &mut Self {
            if !self.ed.backspace_pair() {
                self.ed.execute(Command::Backspace);
            }
            self
        }

        fn run(&mut self, c: Command) -> &mut Self {
            self.ed.execute(c);
            self.ed.settle_closers();
            self
        }

        /// The text with `|` at carets and `<…>` around selections.
        fn shown(&self) -> String {
            let mut out: Vec<char> = self.ed.document().text().chars().collect();
            let mut sels: Vec<_> = self.ed.selections().iter().map(|s| s.range()).collect();
            sels.sort_by_key(|r| r.start);
            for r in sels.into_iter().rev() {
                if r.is_empty() {
                    out.insert(r.start, '|');
                } else {
                    out.insert(r.end, '>');
                    out.insert(r.start, '<');
                }
            }
            out.into_iter().collect()
        }
    }

    fn typed(lang: Lang, marked: &str, keys: &str) -> String {
        Typist::new(lang, marked).keys(keys).shown()
    }

    #[test]
    fn brackets_and_quotes_close_and_are_typed_over() {
        for (keys, shown) in [
            ("(", "(|)"),
            ("[", "[|]"),
            ("{", "{|}"),
            ("\"", "\"|\""),
            ("'", "'|'"),
            ("`", "`|`"),
            ("<", "<|"),
            ("f(a[1])", "f(a[1])|"),
            ("f(\"a\")", "f(\"a\")|"),
            ("\"\"\"", "\"\"\"|"),
        ] {
            assert_eq!(typed(Lang::JavaScript, "|", keys), shown, "{keys}");
        }
    }

    #[test]
    fn nothing_closes_before_a_word_or_in_comments_and_strings() {
        for (marked, key, shown) in [
            ("|abc", '(', "(|abc"),
            ("| abc", '(', "(|) abc"),
            ("don|", '\'', "don'|"),
            ("x = \"ab |\"", '(', "x = \"ab (|\""),
            ("x = \"a|\\n\"", '(', "x = \"a(|\\n\""),
            ("x = \"ab\"|", '(', "x = \"ab\"(|)"),
            ("// a |", '(', "// a (|"),
            ("a() // b |\nc", '(', "a() // b (|\nc"),
            ("/* a */|", '(', "/* a */(|)"),
            ("/* a | */", '(', "/* a (| */"),
            ("/* a |\n */", '(', "/* a (|\n */"),
            ("\\|", '(', "\\(|"),
        ] {
            assert_eq!(typed(Lang::JavaScript, marked, &key.to_string()), shown);
        }
        // A line comment ends with its line, whatever is last in it.
        for (lang, line) in [
            (Lang::Python, "x = 1  # a[b[0]]|"),
            (Lang::JavaScript, "a(); // x[y[0]]|"),
            (Lang::JavaScript, "a(); // b */|"),
            (Lang::Sql, "select 1 -- [[a]]|"),
            (Lang::Bash, "ls # ${x:-}|"),
            (Lang::Yaml, "a: b # [[c]]|"),
        ] {
            assert_eq!(typed(lang, line, "("), line.replace('|', "(|"));
        }
        // A key of a JSON object is a string, whatever its colour.
        assert_eq!(typed(Lang::Json, "{\"a |\": 1}", "("), "{\"a (|\": 1}");
    }

    #[test]
    fn quotes_follow_the_language() {
        assert_eq!(typed(Lang::Rust, "fn f<|>", "'"), "fn f<'|>");
        assert_eq!(typed(Lang::Json, "|", "'"), "'|");
        assert_eq!(typed(Lang::Python, "|", "`"), "`|");
        assert_eq!(typed(Lang::Go, "|", "`"), "`|`");
    }

    #[test]
    fn highlighting_that_is_late_or_missing() {
        // Typed faster than the highlighter: spans of the empty text.
        let mut t = Typist::new(Lang::JavaScript, "|");
        t.stale = Some((t.ed.document().revision(), Vec::new()));
        assert_eq!(t.keys("\"a (").shown(), "\"a (|\"");
        let mut t = Typist::new(Lang::JavaScript, "|");
        t.stale = Some((t.ed.document().revision(), Vec::new()));
        assert_eq!(t.keys("  // a (").shown(), "  // a (|");
        // Older spans are read where they are now.
        let mut t = Typist::new(Lang::JavaScript, "|\nx = \"ab \"");
        t.stale = Some(t.spans());
        t.keys("abc").run(Command::PlaceCaret {
            at: 12,
            extend: false,
        });
        assert_eq!(t.keys("(").shown(), "abc\nx = \"ab (|\"");
        // Without highlighting nothing closes; surround still works.
        let mut t = Typist::new(Lang::JavaScript, "|");
        let rules = PairRules {
            language: Lang::JavaScript.into(),
            spans_at: None,
        };
        assert_eq!(t.ed.typing('(', &rules, &[]), Typing::Plain);
        t.run(Command::Insert("ab".into())).run(Command::SelectAll);
        assert_eq!(t.ed.typing('(', &rules, &[]), Typing::Around(')'));
    }

    #[test]
    fn only_closers_put_in_are_typed_over_or_removed() {
        // Typed by hand.
        assert_eq!(typed(Lang::C, "f(a|)", ")"), "f(a)|)");
        assert_eq!(Typist::new(Lang::C, "(|)").back().shown(), "|)");
        // Put in, but the caret has left since.
        let mut t = Typist::new(Lang::C, "|");
        t.keys("(");
        t.run(Command::Right { extend: false });
        t.run(Command::Left { extend: false });
        assert_eq!(t.keys(")").shown(), "()|)");
        // Moving inside the pair keeps it.
        let mut t = Typist::new(Lang::C, "|");
        t.keys("(ab").run(Command::Left { extend: false });
        t.run(Command::Right { extend: false });
        assert_eq!(t.keys(")").shown(), "(ab)|");
        // Deleted: the one that takes its place is another.
        let mut t = Typist::new(Lang::C, "|)");
        t.keys("(").run(Command::Delete);
        assert_eq!(t.keys(")").shown(), "()|)");
        // Undone and redone: no longer known.
        let mut t = Typist::new(Lang::C, "|");
        t.keys("(").run(Command::Undo);
        assert_eq!(t.shown(), "|");
    }

    #[test]
    fn backspace_removes_an_empty_pair_in_one_step() {
        let mut t = Typist::new(Lang::C, "a |");
        t.keys("([").back();
        assert_eq!(t.shown(), "a (|)");
        t.run(Command::Undo);
        assert_eq!(t.shown(), "a ([|])", "undone in one step");
        let mut t = Typist::new(Lang::C, "|");
        t.keys("(x").back();
        assert_eq!(t.shown(), "(|)");
        assert_eq!(t.back().shown(), "|");
    }

    #[test]
    fn typing_goes_around_every_selection() {
        let mut t = Typist::new(Lang::C, "|// ab cd");
        t.run(Command::SetSelections(vec![(3, 5), (8, 6)]));
        t.keys("(");
        assert_eq!(t.shown(), "// (<ab>) (<cd>)");
        let heads: Vec<_> =
            t.ed.selections()
                .iter()
                .map(|s| (s.anchor, s.head))
                .collect();
        assert_eq!(heads, [(4, 6), (11, 9)], "directions kept");
        t.keys("\"");
        assert_eq!(t.shown(), "// (\"<ab>\") (\"<cd>\")");
        t.run(Command::Undo).run(Command::Undo);
        assert_eq!(t.ed.document().text(), "// ab cd");
        // Its closing character is not one to type over.
        let mut t = Typist::new(Lang::C, "|ab");
        t.run(Command::SelectAll).keys("(");
        t.run(Command::Right { extend: false });
        assert_eq!(t.keys(")").shown(), "(ab)|)");
        // A closing bracket or a backtick replaces, as before.
        for key in [")", "`"] {
            let mut t = Typist::new(Lang::C, "|ab");
            assert_eq!(
                t.run(Command::SelectAll).keys(key).shown(),
                format!("{key}|")
            );
        }
    }

    #[test]
    fn several_carets_pair_only_together() {
        let mut t = Typist::new(Lang::C, "a|\nb|");
        assert_eq!(t.keys("(").shown(), "a(|)\nb(|)");
        assert_eq!(t.keys("x)").shown(), "a(x)|\nb(x)|");
        assert_eq!(typed(Lang::C, "a |\nb |c", "("), "a (|\nb (|c");
        let mut t = Typist::new(Lang::C, "a|\nb|");
        assert_eq!(t.keys("(").back().shown(), "a|\nb|");
    }

    #[test]
    fn many_carets_wait_for_the_highlighting() {
        let mut t = Typist::new(Lang::C, &"|\n".repeat(60));
        t.stale = Some(t.spans());
        t.key('(');
        assert_eq!(t.ed.document().text(), "()\n".repeat(60));
        t.key('(');
        assert_eq!(t.ed.document().text(), "(()\n".repeat(60));
        t.stale = None;
        t.key('(');
        assert_eq!(t.ed.document().text(), "((())\n".repeat(60));
    }

    #[test]
    fn a_macro_repeats_what_typing_did() {
        let mut t = Typist::new(Lang::C, "|\nx");
        t.ed.start_recording();
        t.keys("f(a)[").back();
        let steps = t.ed.stop_recording();
        assert_eq!(t.shown(), "f(a)|\nx");
        t.run(Command::DocumentEnd { extend: false });
        for s in steps {
            assert!(s.is_recordable());
            t.run(s);
        }
        assert_eq!(t.shown(), "f(a)\nxf(a)|");
    }

    #[test]
    fn a_typed_tag_is_closed_after_the_caret() {
        let shown = |lang, marked: &str| typed(lang, marked, ">");
        assert_eq!(shown(Lang::Html, "<p class=\"a\"|"), "<p class=\"a\">|</p>");
        assert_eq!(
            shown(Lang::Xml, "<a>\n  <b|\n</a>"),
            "<a>\n  <b>|</b>\n</a>"
        );
        assert_eq!(shown(Lang::Tsx, "const a = <Bc|;"), "const a = <Bc>|</Bc>;");
        assert_eq!(
            shown(Lang::Php, "<h1|\n<?php a();"),
            "<h1>|</h1>\n<?php a();"
        );
        // Before a word, in a string and in a comment it is typed plainly.
        assert_eq!(shown(Lang::Html, "<b|word"), "<b>|word");
        // A component is no void element, whatever its name.
        assert_eq!(
            shown(Lang::Html, "<Link a=\"b\"|"),
            "<Link a=\"b\">|</Link>"
        );
        assert_eq!(shown(Lang::Html, "<BR|"), "<BR>|");
        assert_eq!(shown(Lang::Html, "<input|"), "<input>|");
        // A Vue file: its template, but not the types of its script.
        let vue = "<script setup lang=\"ts\">\nconst a = ref<A|";
        assert_eq!(shown(Lang::Html, vue), vue.replace('|', ">|"));
        let vue = "<template>\n<MyThing :a=\"b > 1\" @click=\"c\"|\n</template>";
        let closed = vue.replace('|', ">|</MyThing>");
        assert_eq!(shown(Lang::Html, vue), closed);
        assert_eq!(shown(Lang::JavaScript, "x = \"<b|\";"), "x = \"<b>|\";");
        assert_eq!(shown(Lang::JavaScript, "// <b|"), "// <b>|");
        assert_eq!(shown(Lang::Html, "<!-- <b| -->"), "<!-- <b>| -->");
        assert_eq!(shown(Lang::Rust, "x = <b|"), "x = <b>|");
        // Typed in one go, then its closing tag by hand past nothing.
        assert_eq!(typed(Lang::Html, "|", "<ul><li>a"), "<ul><li>a|</li></ul>");
        assert_eq!(
            typed(Lang::JavaScript, "|", "x = <a b=\"c\">d"),
            "x = <a b=\"c\">d|</a>"
        );
        assert_eq!(typed(Lang::JavaScript, "|", "x = \"<a>"), "x = \"<a>|\"");
    }

    #[test]
    fn undo_takes_back_the_closing_tag_alone() {
        let mut t = Typist::new(Lang::Html, "|");
        t.keys("<b>");
        assert_eq!(t.shown(), "<b>|</b>");
        t.run(Command::Undo);
        assert_eq!(t.shown(), "<b>|");
        t.run(Command::Redo);
        t.run(Command::PlaceCaret {
            at: 3,
            extend: false,
        });
        t.keys("x").run(Command::Undo);
        assert_eq!(t.shown(), "<b>|</b>");
    }

    #[test]
    fn several_carets_close_their_own_tags_or_none() {
        assert_eq!(
            typed(Lang::Html, "<b|\n<my-i|\n", ">x"),
            "<b>x|</b>\n<my-i>x|</my-i>\n"
        );
        assert_eq!(typed(Lang::Html, "<b|\n<br|\n", ">"), "<b>|\n<br>|\n");
        let many = "<b|\n".repeat(MAX_CARETS_BEHIND + 1);
        assert_eq!(typed(Lang::Html, &many, ">"), many.replace('|', ">|"));
        // The newest caret stays the one that Esc keeps.
        let mut t = Typist::new(Lang::Html, "<b|\n<i|\n");
        t.run(Command::SetSelections(vec![(5, 5), (2, 2)]));
        t.keys(">").run(Command::SingleSelection);
        assert_eq!(t.shown(), "<b>|</b>\n<i></i>\n");
    }

    #[test]
    fn a_macro_types_tags_as_they_are() {
        let mut t = Typist::new(Lang::Html, "|");
        t.ed.start_recording();
        t.keys("<b>");
        assert_eq!(t.shown(), "<b>|");
    }

    #[test]
    fn a_read_only_text_is_left_alone() {
        let mut t = Typist::new(Lang::C, "|");
        t.ed.set_read_only(true);
        assert_eq!(t.keys("()").shown(), "|");
        assert!(t.ed.closers.pairs.is_empty());
        let mut t = Typist::new(Lang::Html, "<b|");
        t.ed.set_read_only(true);
        assert_eq!(t.keys(">").shown(), "<b|");
    }
}
