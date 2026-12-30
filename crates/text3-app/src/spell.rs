//! Spell check for prose (roadmap "Should"). Which words are checked, the
//! parts of Markdown that are not prose, the personal dictionary, and the
//! engines: macOS's own spell checker (NSSpellChecker) and Windows' Spell
//! Checking API (both through text3-platform) and, on Linux, Hunspell
//! dictionaries installed by the system, read with the `spellbook` crate.
//! Nothing is bundled.
//!
//! The engines are used from the UI thread only (NSSpellChecker is a
//! main-thread object; Windows' checker is made there too): the shell checks the visible lines in batches with
//! a time limit per frame and caches the answers.

use std::collections::{HashMap, HashSet};
use std::ops::Range;
use std::path::{Path, PathBuf};

/// Char ranges (in `line`) of the words worth checking. Skipped: words of
/// one letter, words with digits, all-caps words of up to four letters
/// (acronyms), camelCase and other inner capitals, and tokens that look
/// like paths, URLs or e-mail addresses.
pub fn words(line: &str) -> Vec<Range<usize>> {
    let chars: Vec<char> = line.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        // A whitespace-separated token first: paths, URLs and addresses
        // are skipped whole.
        if chars[i].is_whitespace() {
            i += 1;
            continue;
        }
        let tok_start = i;
        while i < chars.len() && !chars[i].is_whitespace() {
            i += 1;
        }
        let token: String = chars[tok_start..i].iter().collect();
        if looks_technical(&token) {
            continue;
        }
        // Words inside the token: letters with inner apostrophes.
        let mut j = tok_start;
        while j < i {
            if !chars[j].is_alphanumeric() {
                j += 1;
                continue;
            }
            let start = j;
            while j < i
                && (chars[j].is_alphanumeric()
                    || (is_apostrophe(chars[j])
                        && j + 1 < i
                        && chars[j + 1].is_alphabetic()
                        && j > start))
            {
                j += 1;
            }
            let word: String = chars[start..j].iter().collect();
            if worth_checking(&word) {
                out.push(start..j);
            }
        }
    }
    out
}

fn is_apostrophe(c: char) -> bool {
    c == '\'' || c == '\u{2019}'
}

fn looks_technical(token: &str) -> bool {
    let t = token.trim_matches(|c: char| !c.is_alphanumeric() && c != '/' && c != '\\');
    t.contains("://")
        || t.starts_with("www.")
        || t.contains('@')
        || t.contains('/')
        || t.contains('\\')
        || t.contains('_')
        || (t.contains('.') && !t.ends_with('.') && t.chars().any(|c| c.is_alphabetic()) && {
            // "file.txt", "example.com": a dot inside the token.
            let inner = t.trim_end_matches('.');
            inner.contains('.')
        })
}

fn worth_checking(word: &str) -> bool {
    let n = word.chars().count();
    if n <= 1 || word.chars().any(|c| c.is_ascii_digit() || c.is_numeric()) {
        return false;
    }
    let letters: Vec<char> = word.chars().filter(|c| c.is_alphabetic()).collect();
    let upper = letters.iter().filter(|c| c.is_uppercase()).count();
    if upper == letters.len() && letters.len() <= 4 {
        return false; // an acronym
    }
    // Inner capitals: camelCase, PascalCase with more humps.
    let inner_upper = word.chars().skip(1).any(char::is_uppercase);
    !(inner_upper && upper != letters.len())
}

/// Char ranges of a Markdown document that are not prose: front matter,
/// fenced and indented code blocks, inline code, HTML tags and comments,
/// link and image addresses, autolinks. Line by line from the start, so the
/// result is right for any line; `upto` limits the scan to the first lines.
pub fn markdown_skips(rope: &ropey::Rope, upto_line: usize) -> Vec<Range<usize>> {
    let lines = rope.len_lines().min(upto_line.saturating_add(1));
    markdown_skips_in(rope, 0..lines, MdState::default(), usize::MAX)
}

/// Whitespace read before a fence (`` ``` `` or `~~~`) at most: a line of
/// nothing but spaces is not read to its end (#502). CommonMark allows a
/// fence at most 3 spaces of its own indent; the rest of this margin is
/// for list items' indents, which this per-line pass does not track.
const FENCE_INDENT: usize = 256;

/// What the lines above a Markdown line leave open at its start: front
/// matter or a fenced code block. Lines of either are not prose.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MdState {
    front: bool,
    /// The fence's character (`` ` `` or `~`) while inside a fenced block.
    fence: Option<char>,
}

impl MdState {
    /// Steps over line `l`, whose chars (without its line break) are
    /// `line`; whether the whole line is front matter or fenced code.
    fn step(&mut self, l: usize, line: impl Iterator<Item = char> + Clone) -> bool {
        let exact = |s: &str| {
            let mut it = line.clone();
            s.chars().all(|c| it.next() == Some(c)) && it.next().is_none()
        };
        let mut lead = line
            .clone()
            .take(FENCE_INDENT + 3)
            .skip_while(|c| c.is_whitespace());
        let lead: [Option<char>; 3] = [lead.next(), lead.next(), lead.next()];
        let run = |c: char| lead == [Some(c); 3];
        if l == 0 && exact("---") {
            self.front = true;
            return true;
        }
        if self.front {
            if exact("---") || exact("...") {
                self.front = false;
            }
            return true;
        }
        if let Some(f) = self.fence {
            if run(f) {
                self.fence = None;
            }
            return true;
        }
        for f in ['`', '~'] {
            if run(f) {
                self.fence = Some(f);
                return true;
            }
        }
        false
    }
}

/// The chars of rope line `l` without its line break.
fn line_chars(rope: &ropey::Rope, l: usize) -> impl Iterator<Item = char> + Clone + '_ {
    rope.line(l).chars().filter(|c| *c != '\n' && *c != '\r')
}

/// The state at the start of line `to`, from `state` at the start of line
/// `from` (`from <= to`). Reads only the start of each line.
pub fn markdown_state(rope: &ropey::Rope, from: usize, to: usize, mut state: MdState) -> MdState {
    let to = to.min(rope.len_lines());
    if from < to {
        for (l, line) in (from..to).zip(rope.lines_at(from)) {
            state.step(l, line.chars().filter(|c| *c != '\n' && *c != '\r'));
        }
    }
    state
}

/// [`markdown_skips`] of `lines` only, given the state at the start of
/// their first line ([`markdown_state`]). Of a line longer than
/// `long_line` chars only the start is read (#502): it is skipped whole
/// when it is front matter or code, else its inline parts are left to the
/// caller, which reads such a line in blocks ([`inline_skips`] of each,
/// with some of the line before it).
pub fn markdown_skips_in(
    rope: &ropey::Rope,
    lines: Range<usize>,
    mut state: MdState,
    long_line: usize,
) -> Vec<Range<usize>> {
    let mut out = Vec::new();
    for l in lines.start..lines.end.min(rope.len_lines()) {
        let start = rope.line_to_char(l);
        if rope.line(l).len_chars() > long_line {
            let end = text3_core::selection::line_content_end(rope, l);
            if end - start > long_line {
                let mut head = line_chars(rope, l);
                let indented = head.clone().take(4).eq("    ".chars()) || head.next() == Some('\t');
                if state.step(l, line_chars(rope, l)) || indented {
                    out.push(start..end);
                }
                continue;
            }
        }
        let line: String = line_chars(rope, l).collect();
        let len = line.chars().count();
        if state.step(l, line.chars()) || line.starts_with("    ") || line.starts_with('\t') {
            out.push(start..start + len);
            continue;
        }
        for r in inline_skips(&line) {
            out.push(start + r.start..start + r.end);
        }
    }
    out
}

/// Inline code, HTML tags and link addresses in one line (char ranges).
/// Also used on a block of a line too long to read whole (#502), with a
/// few hundred chars before the block, so a part open at its start is
/// known.
pub fn inline_skips(line: &str) -> Vec<Range<usize>> {
    let c: Vec<char> = line.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < c.len() {
        match c[i] {
            '`' => {
                let ticks = c[i..].iter().take_while(|x| **x == '`').count();
                let open = i;
                let mut j = i + ticks;
                let mut closed = None;
                while j < c.len() {
                    if c[j] == '`' {
                        let n = c[j..].iter().take_while(|x| **x == '`').count();
                        if n == ticks {
                            closed = Some(j + n);
                            break;
                        }
                        j += n;
                    } else {
                        j += 1;
                    }
                }
                let end = closed.unwrap_or(c.len());
                out.push(open..end);
                i = end;
            }
            '<' => {
                let end = c[i..]
                    .iter()
                    .position(|x| *x == '>')
                    .map_or(c.len(), |p| i + p + 1);
                out.push(i..end);
                i = end;
            }
            ']' if c.get(i + 1) == Some(&'(') => {
                let open = i + 1;
                let end = c[open..]
                    .iter()
                    .position(|x| *x == ')')
                    .map_or(c.len(), |p| open + p + 1);
                out.push(open..end);
                i = end;
            }
            _ => i += 1,
        }
    }
    out
}

/// Whether `r` overlaps any of the sorted, non-overlapping `skips`.
pub fn skipped(skips: &[Range<usize>], r: &Range<usize>) -> bool {
    let i = skips.partition_point(|s| s.end <= r.start);
    skips.get(i).is_some_and(|s| s.start < r.end)
}

/// The user's own words, one per line in `<config>/dictionary.txt`.
#[derive(Debug, Default)]
pub struct Personal {
    path: Option<PathBuf>,
    words: HashSet<String>,
}

impl Personal {
    pub fn load(config_dir: Option<&Path>) -> Self {
        let path = config_dir.map(|d| d.join("dictionary.txt"));
        let words = path
            .as_ref()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .map(|text| Self::parse_words(&text))
            .unwrap_or_default();
        Self { path, words }
    }

    fn parse_words(text: &str) -> HashSet<String> {
        text.trim_start_matches('\u{feff}')
            .lines()
            .map(str::trim)
            .filter(|w| !w.is_empty())
            .map(str::to_owned)
            .collect()
    }

    pub fn contains(&self, word: &str) -> bool {
        self.words.contains(word)
    }

    /// Add `word` without changing the existing dictionary bytes.
    pub fn add(&mut self, word: &str) -> std::io::Result<()> {
        use std::io::{ErrorKind, Read, Write};

        let Some(path) = &self.path else {
            self.words.insert(word.to_owned());
            return Ok(());
        };
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        // Keep symlinks, and append through the existing inode so hard links
        // and concurrent additions are not replaced by a stale snapshot.
        let target = text3_io::resolve_target(path)?;
        let mut file = loop {
            match std::fs::OpenOptions::new()
                .read(true)
                .append(true)
                .open(&target)
            {
                Ok(file) => break file,
                Err(e) if e.kind() == ErrorKind::NotFound => {
                    match std::fs::OpenOptions::new()
                        .read(true)
                        .append(true)
                        .create_new(true)
                        .open(&target)
                    {
                        Ok(file) => break file,
                        Err(e) if e.kind() == ErrorKind::AlreadyExists => continue,
                        Err(e) => return Err(e),
                    }
                }
                Err(e) => return Err(e),
            }
        };
        file.lock()?;
        // An open writable handle can still refer to a read-only file for
        // a privileged process. Refuse it explicitly, as document save does.
        if file.metadata()?.permissions().readonly() {
            return Err(std::io::Error::new(
                ErrorKind::PermissionDenied,
                "personal dictionary is read-only",
            ));
        }
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes)?;
        let text = std::str::from_utf8(&bytes).map_err(|e| {
            std::io::Error::new(
                ErrorKind::InvalidData,
                format!("invalid dictionary text: {e}"),
            )
        })?;
        let mut words = Self::parse_words(text);
        if !words.contains(word) {
            // Match the last existing line ending; leave the prefix byte for
            // byte intact, including a BOM, blank lines and word order.
            let ending: &[u8] = match bytes.iter().rposition(|b| *b == b'\n' || *b == b'\r') {
                Some(i) if bytes[i] == b'\r' => b"\r",
                Some(i) if i > 0 && bytes[i - 1] == b'\r' => b"\r\n",
                _ => b"\n",
            };
            let mut addition = Vec::with_capacity(word.len() + 2 * ending.len());
            if !bytes.is_empty() && !bytes.ends_with(b"\n") && !bytes.ends_with(b"\r") {
                addition.extend_from_slice(ending);
            }
            addition.extend_from_slice(word.as_bytes());
            addition.extend_from_slice(ending);
            file.write_all(&addition)?;
            file.sync_all()?;
            words.insert(word.to_owned());
        }
        self.words = words;
        Ok(())
    }
}

/// A language code as the engines name it ("en_US", "fi"), matched to an
/// interface or settings tag ("en-US", "fi-FI"): the exact code first,
/// then the language alone, then any variant of the language.
pub fn match_language(wanted: &str, available: &[String]) -> Option<String> {
    let norm = |s: &str| s.replace('-', "_").to_ascii_lowercase();
    let w = norm(wanted);
    let lang = w.split('_').next().unwrap_or(&w).to_owned();
    available
        .iter()
        .find(|a| norm(a) == w)
        .or_else(|| available.iter().find(|a| norm(a) == lang))
        .or_else(|| {
            available
                .iter()
                .find(|a| norm(a).split('_').next() == Some(lang.as_str()))
        })
        .cloned()
}

/// Languages the automatic choice checks in at most (#1087).
const AUTO_LANGUAGES: usize = 3;

/// The languages to check in for the user's `wanted` tags, best first: one
/// per language, those with a dictionary among `available`.
pub fn auto_languages(wanted: &[String], available: &[String]) -> Vec<String> {
    let base = |s: &str| {
        let end = s.find(['-', '_', '.', '@']).unwrap_or(s.len());
        s[..end].to_ascii_lowercase()
    };
    let mut out: Vec<String> = Vec::new();
    for w in wanted {
        if let Some(l) = match_language(w, available)
            && !out.iter().any(|o| base(o) == base(&l))
        {
            out.push(l);
        }
    }
    out.truncate(AUTO_LANGUAGES);
    out
}

/// A spelling engine for one language.
pub trait Engine {
    fn check(&mut self, word: &str) -> bool;
    fn suggest(&mut self, word: &str) -> Vec<String>;
    /// Tell the system dictionary about a word the user added (macOS).
    fn learn(&mut self, _word: &str) {}
}

/// Where Linux keeps Hunspell dictionaries; under `/run/host` the
/// system's, seen from inside a Flatpak with `host-os` access (#782).
pub const HUNSPELL_DIRS: &[&str] = &[
    "/usr/share/hunspell",
    "/usr/share/myspell",
    "/usr/share/myspell/dicts",
    "/run/host/usr/share/hunspell",
    "/run/host/usr/share/myspell",
    "/run/host/usr/share/myspell/dicts",
];

/// The installed Hunspell dictionaries (language code → .dic path).
pub fn hunspell_languages() -> Vec<(String, PathBuf)> {
    let mut out: Vec<(String, PathBuf)> = Vec::new();
    for dir in HUNSPELL_DIRS {
        let Ok(rd) = std::fs::read_dir(dir) else {
            continue;
        };
        for e in rd.flatten() {
            let p = e.path();
            if p.extension().is_some_and(|x| x == "dic")
                && p.with_extension("aff").is_file()
                && let Some(name) = p.file_stem().and_then(|s| s.to_str())
                && !out.iter().any(|(n, _)| n == name)
            {
                out.push((name.to_owned(), p));
            }
        }
    }
    out.sort();
    out
}

/// Read a Hunspell file in the encoding its .aff names (`SET`).
fn read_dict_text(path: &Path, set: Option<&str>) -> std::io::Result<String> {
    let bytes = std::fs::read(path)?;
    let enc = set
        .and_then(|s| encoding_rs::Encoding::for_label(s.as_bytes()))
        .unwrap_or(encoding_rs::UTF_8);
    Ok(enc.decode(&bytes).0.into_owned())
}

/// A Hunspell dictionary (Linux; also usable elsewhere for tests).
pub struct Hunspell {
    dict: spellbook_shim::Dict,
}

impl std::fmt::Debug for Hunspell {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Hunspell")
    }
}

impl Hunspell {
    /// Load the dictionary at `dic` (its .aff beside it).
    pub fn load(dic: &Path) -> Result<Self, String> {
        let aff_path = dic.with_extension("aff");
        let aff_raw = std::fs::read(&aff_path).map_err(|e| e.to_string())?;
        let head = String::from_utf8_lossy(&aff_raw[..aff_raw.len().min(4096)]).into_owned();
        let set = head
            .lines()
            .find_map(|l| l.strip_prefix("SET "))
            .map(|s| s.trim().to_owned());
        let aff = read_dict_text(&aff_path, set.as_deref()).map_err(|e| e.to_string())?;
        let dic = read_dict_text(dic, set.as_deref()).map_err(|e| e.to_string())?;
        spellbook_shim::Dict::new(&aff, &dic).map(|dict| Self { dict })
    }
}

impl Engine for Hunspell {
    fn check(&mut self, word: &str) -> bool {
        self.dict.check(word)
    }

    fn suggest(&mut self, word: &str) -> Vec<String> {
        self.dict.suggest(word)
    }
}

/// `spellbook` where it is a dependency (not macOS or Windows); a stub
/// elsewhere so the code above still compiles and tests run.
#[cfg(all(unix, not(target_os = "macos")))]
mod spellbook_shim {
    pub struct Dict(spellbook::Dictionary);
    impl Dict {
        pub fn new(aff: &str, dic: &str) -> Result<Self, String> {
            spellbook::Dictionary::new(aff, dic)
                .map(Dict)
                .map_err(|e| e.to_string())
        }
        pub fn check(&self, w: &str) -> bool {
            self.0.check(w)
        }
        pub fn suggest(&self, w: &str) -> Vec<String> {
            let mut out = Vec::new();
            self.0.suggest(w, &mut out);
            out
        }
    }
}

#[cfg(not(all(unix, not(target_os = "macos"))))]
mod spellbook_shim {
    pub struct Dict;
    impl Dict {
        pub fn new(_aff: &str, _dic: &str) -> Result<Self, String> {
            Err("Hunspell dictionaries are used on Linux only".into())
        }
        pub fn check(&self, _w: &str) -> bool {
            true
        }
        pub fn suggest(&self, _w: &str) -> Vec<String> {
            Vec::new()
        }
    }
}

/// macOS's spell checker for one language (main thread only).
#[cfg(target_os = "macos")]
#[derive(Debug)]
pub struct MacSpell {
    language: String,
}

#[cfg(target_os = "macos")]
impl MacSpell {
    pub fn new(language: String) -> Self {
        Self { language }
    }
}

#[cfg(target_os = "macos")]
impl Engine for MacSpell {
    fn check(&mut self, word: &str) -> bool {
        text3_platform::spell_check(word, &self.language)
    }

    fn suggest(&mut self, word: &str) -> Vec<String> {
        text3_platform::spell_guesses(word, &self.language)
    }

    fn learn(&mut self, word: &str) {
        text3_platform::spell_learn(word);
    }
}

/// Windows' spell checker for one language (UI thread only).
#[cfg(windows)]
#[derive(Debug)]
pub struct WinSpell(text3_platform::WinSpellChecker);

#[cfg(windows)]
impl Engine for WinSpell {
    fn check(&mut self, word: &str) -> bool {
        self.0.check(word)
    }

    fn suggest(&mut self, word: &str) -> Vec<String> {
        self.0.suggest(word)
    }

    fn learn(&mut self, word: &str) {
        self.0.add(word);
    }
}

/// The languages this platform can check, as the engine names them.
pub fn available_languages() -> Vec<String> {
    #[cfg(any(target_os = "macos", windows))]
    return text3_platform::spell_languages();
    #[cfg(not(any(target_os = "macos", windows)))]
    hunspell_languages().into_iter().map(|(n, _)| n).collect()
}

/// An engine for `language` (an engine code from [`available_languages`]),
/// or why there is none.
pub fn engine_for(language: &str) -> Result<Box<dyn Engine + Send>, String> {
    #[cfg(target_os = "macos")]
    {
        Ok(Box::new(MacSpell::new(language.to_owned())))
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let (_, dic) = hunspell_languages()
            .into_iter()
            .find(|(n, _)| n == language)
            .ok_or_else(|| format!("no Hunspell dictionary for {language}"))?;
        Hunspell::load(&dic).map(|h| Box::new(h) as Box<dyn Engine + Send>)
    }
    #[cfg(windows)]
    {
        text3_platform::WinSpellChecker::new(language)
            .map(|c| Box::new(WinSpell(c)) as Box<dyn Engine + Send>)
    }
}

/// Answers per word, so a word is asked of the engine once. Kept small:
/// it is cleared when it grows past [`Cache::LIMIT`].
#[derive(Debug, Default)]
pub struct Cache {
    known: HashMap<String, bool>,
}

impl Cache {
    const LIMIT: usize = 20_000;

    pub fn get(&self, word: &str) -> Option<bool> {
        self.known.get(word).copied()
    }

    pub fn put(&mut self, word: &str, ok: bool) {
        if self.known.len() >= Self::LIMIT {
            self.known.clear();
        }
        self.known.insert(word.to_owned(), ok);
    }

    pub fn clear(&mut self) {
        self.known.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn w(line: &str) -> Vec<String> {
        let c: Vec<char> = line.chars().collect();
        words(line)
            .into_iter()
            .map(|r| c[r].iter().collect())
            .collect()
    }

    #[test]
    fn automatic_languages_are_the_users_with_a_dictionary() {
        let all: Vec<String> = ["en_US", "en_GB", "fi_FI", "sv", "de_DE", "fr_FR"]
            .map(String::from)
            .into();
        let auto = |wanted: &[&str]| {
            let wanted: Vec<String> = wanted.iter().map(|s| s.to_string()).collect();
            auto_languages(&wanted, &all)
        };
        assert_eq!(auto(&["en-US", "fi-FI", "en-GB"]), ["en_US", "fi_FI"]);
        // No dictionary: the next one leads.
        assert_eq!(auto(&["ja-JP", "sv-SE"]), ["sv"]);
        assert_eq!(auto(&["en-US", "fi", "sv", "de"]).len(), 3);
        assert!(auto(&["ja-JP"]).is_empty());
    }

    #[test]
    fn which_words_are_checked() {
        assert_eq!(w("The quick brwn fox."), ["The", "quick", "brwn", "fox"]);
        assert_eq!(w("don't it’s"), ["don't", "it’s"], "inner apostrophes");
        assert_eq!(w("a I x"), Vec::<String>::new(), "one letter");
        assert_eq!(w("v2 abc123 2024"), Vec::<String>::new(), "digits");
        assert_eq!(
            w("NASA HTML JSONL"),
            ["JSONL"],
            "acronyms up to four letters"
        );
        assert_eq!(
            w("camelCase PascalCase iPhone"),
            Vec::<String>::new(),
            "inner capitals"
        );
        assert_eq!(w("SHOUTING is fine"), ["SHOUTING", "is", "fine"]);
        assert_eq!(
            w("see https://exmple.com/x and src/main.rs or me@host.org now"),
            ["see", "and", "or", "now"],
            "URLs, paths, addresses"
        );
        assert_eq!(w("snake_case word"), ["word"]);
        assert_eq!(w("ääkköset toimivat"), ["ääkköset", "toimivat"]);
    }

    #[test]
    fn markdown_parts_that_are_not_prose() {
        let text = "---\ntitle: Tset\n---\nProse `cdoe` and <b>tag</b>.\n```\nfn mian() {}\n```\n[lnik](http://x/y) end\n    indented cdoe\n";
        let rope = ropey::Rope::from_str(text);
        let skips = markdown_skips(&rope, usize::MAX);
        let char_of = |s: &str| {
            rope.to_string()
                .find(s)
                .map(|b| rope.byte_to_char(b))
                .unwrap()
        };
        let at = |s: &str| {
            let a = char_of(s);
            a..a + s.chars().count()
        };
        assert!(skipped(&skips, &at("Tset")), "front matter");
        assert!(skipped(&skips, &at("cdoe`")), "inline code");
        assert!(skipped(&skips, &at("mian")), "fenced code");
        assert!(skipped(&skips, &at("http")), "link address");
        assert!(skipped(&skips, &at("indented")), "indented code");
        assert!(!skipped(&skips, &at("Prose")));
        assert!(!skipped(&skips, &at("lnik")), "link text is prose");
        assert!(!skipped(&skips, &at("end")));
    }

    /// Any line's parts from the state at its start are those read from
    /// the document's start (#519): front matter, both fences (each
    /// closed only by its own kind, also indented), CR LF and a lone CR.
    #[test]
    fn markdown_parts_from_any_line() {
        let text = "---\r\ntitle: x\r\n...\r\nProse `a`\n~~~\n```\ncdoe\n  ~~~\nText <b>\r\n   ```js\ncdoe\n```\n    indented\n---\nEnd [l](u)\rlast";
        let rope = ropey::Rope::from_str(text);
        let n = rope.len_lines();
        let full = markdown_skips(&rope, usize::MAX);
        for from in 0..n {
            for to in from..=n {
                let state = markdown_state(&rope, 0, from, MdState::default());
                let part = markdown_skips_in(&rope, from..to, state, usize::MAX);
                let (a, b) = (rope.line_to_char(from), rope.line_to_char(to));
                let want: Vec<_> = full
                    .iter()
                    .filter(|r| r.start >= a && r.start < b.max(a + 1) && from < to)
                    .cloned()
                    .collect();
                assert_eq!(part, want, "lines {from}..{to}");
            }
        }
        // Split states: from the start, or through any line in between.
        for mid in 0..n {
            let via = markdown_state(
                &rope,
                mid,
                n,
                markdown_state(&rope, 0, mid, MdState::default()),
            );
            assert_eq!(via, markdown_state(&rope, 0, n, MdState::default()));
        }
    }

    /// A line of nothing but spaces is read only at its start (#502): it
    /// was walked to its end looking for a fence. Indented fences still
    /// open.
    #[test]
    fn a_line_of_spaces_is_read_only_at_its_start() {
        let read = std::cell::Cell::new(0usize);
        let spaces = std::iter::repeat_n(' ', 10_000_000).inspect(|_| read.set(read.get() + 1));
        let mut state = MdState::default();
        assert!(!state.step(1, spaces));
        assert!(read.get() < 1000, "{} chars read", read.get());
        let fence = |indent: usize| {
            let line = format!("{}```", " ".repeat(indent));
            let mut state = MdState::default();
            state.step(1, line.chars());
            state.fence
        };
        assert_eq!(fence(0), Some('`'));
        assert_eq!(fence(12), Some('`'));
        assert_eq!(fence(FENCE_INDENT), Some('`'));
        assert_eq!(fence(FENCE_INDENT + 1), None);
    }

    /// A line longer than `long_line` is read only at its start (#502):
    /// skipped whole as code (fenced or indented) or front matter, else
    /// its inline parts are left to the blocks it is read in; shorter
    /// lines as before.
    #[test]
    fn long_lines_leave_inline_parts_to_their_blocks() {
        let long = "word `cdoe` [l](http://x) ".repeat(200);
        let text = format!(
            "Short `a`\n{long}\n```\n{long}\n```\n    {long}\n\t{long}\r\n{long}\r\nend <b>\n"
        );
        let rope = ropey::Rope::from_str(&text);
        let line_len = long.chars().count();
        let skips = markdown_skips_in(&rope, 0..rope.len_lines(), MdState::default(), 4096);
        let full = markdown_skips(&rope, usize::MAX);
        let on_line = |s: &[Range<usize>], l: usize| -> Vec<Range<usize>> {
            let (a, b) = (rope.line_to_char(l), rope.line_to_char(l + 1));
            s.iter()
                .filter(|r| r.start >= a && r.start < b)
                .cloned()
                .collect()
        };
        let whole = |l: usize| {
            let a = rope.line_to_char(l);
            let n = text3_core::selection::line_content_end(&rope, l) - a;
            std::iter::once(a..a + n).collect::<Vec<_>>()
        };
        for l in [0, 2, 4, 8] {
            assert_eq!(on_line(&skips, l), on_line(&full, l), "line {l}");
        }
        assert!(on_line(&skips, 1).is_empty());
        assert!(on_line(&full, 1).len() > 100);
        assert!(on_line(&skips, 7).is_empty(), "CR LF");
        assert_eq!(on_line(&skips, 3), whole(3), "fenced");
        assert_eq!(on_line(&skips, 5), whole(5), "indented");
        assert_eq!(on_line(&skips, 6), whole(6), "tab");
        assert_eq!(whole(5)[0].len(), line_len + 4);
        // The same state after the long lines either way.
        assert_eq!(
            markdown_state(&rope, 0, rope.len_lines(), MdState::default()),
            MdState::default()
        );
    }

    #[test]
    fn personal_dictionary_round_trip() {
        let dir = tempfile::tempdir().unwrap();
        let mut p = Personal::load(Some(dir.path()));
        assert!(!p.contains("Texteditori"));
        p.add("Texteditori").unwrap();
        p.add("abc").unwrap();
        let again = Personal::load(Some(dir.path()));
        assert!(again.contains("Texteditori") && again.contains("abc"));
        let text = std::fs::read_to_string(dir.path().join("dictionary.txt")).unwrap();
        assert_eq!(text, "Texteditori\nabc\n");
    }

    #[test]
    fn personal_dictionary_bad_encoding_is_never_replaced() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("dictionary.txt");
        let original = b"saved\n\xffanother\n";
        std::fs::write(&path, original).unwrap();
        let mut p = Personal::load(Some(dir.path()));
        assert!(p.add("new").is_err());
        assert_eq!(std::fs::read(&path).unwrap(), original);
        assert!(!p.contains("new"));

        // The file may become damaged after the dictionary was loaded.
        std::fs::write(&path, b"saved\n").unwrap();
        let mut p = Personal::load(Some(dir.path()));
        std::fs::write(&path, original).unwrap();
        assert!(p.add("new").is_err());
        assert_eq!(std::fs::read(&path).unwrap(), original);
        assert!(!p.contains("new"));
    }

    #[test]
    fn personal_dictionary_ignores_utf8_bom() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("dictionary.txt");
        std::fs::write(&path, b"\xef\xbb\xbfFirst\nSecond\n").unwrap();
        let mut p = Personal::load(Some(dir.path()));
        assert!(p.contains("First"));
        assert!(p.contains("Second"));
        p.add("Third").unwrap();
        let again = Personal::load(Some(dir.path()));
        assert!(again.contains("First"));
        assert!(again.contains("Third"));
    }

    #[test]
    fn personal_dictionary_preserves_existing_bytes() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("dictionary.txt");
        let original = b"\xef\xbb\xbfZebra\r\n\r\n alpha \r\nBeta";
        std::fs::write(&path, original).unwrap();
        let mut p = Personal::load(Some(dir.path()));
        p.add("Gamma").unwrap();
        assert_eq!(
            std::fs::read(&path).unwrap(),
            [original.as_slice(), b"\r\nGamma\r\n"].concat()
        );
        p.add("alpha").unwrap();
        assert_eq!(
            std::fs::read(&path).unwrap(),
            [original.as_slice(), b"\r\nGamma\r\n"].concat()
        );
        assert!(p.contains("Zebra") && p.contains("alpha") && p.contains("Gamma"));
    }

    #[test]
    fn personal_dictionary_keeps_external_edits_after_load() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("dictionary.txt");
        std::fs::write(&path, b"First\n").unwrap();
        let mut p = Personal::load(Some(dir.path()));
        std::fs::write(&path, b"External\nFirst\n").unwrap();
        p.add("Third").unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"External\nFirst\nThird\n");
        assert!(p.contains("External"));
    }

    #[test]
    fn personal_dictionary_concurrent_adds_and_creation_keep_all_words() {
        let dir = tempfile::tempdir().unwrap();
        std::thread::scope(|scope| {
            for i in 0..16 {
                let path = dir.path();
                scope.spawn(move || {
                    let mut p = Personal::load(Some(path));
                    p.add(&format!("word{i}")).unwrap();
                });
            }
        });
        let p = Personal::load(Some(dir.path()));
        for i in 0..16 {
            assert!(p.contains(&format!("word{i}")));
        }
        assert_eq!(
            std::fs::read_to_string(dir.path().join("dictionary.txt"))
                .unwrap()
                .lines()
                .count(),
            16
        );
    }

    #[cfg(unix)]
    #[test]
    fn personal_dictionary_refuses_read_only_file() {
        use std::os::unix::fs::PermissionsExt;

        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("dictionary.txt");
        std::fs::write(&path, b"saved\n").unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o444)).unwrap();
        let mut p = Personal::load(Some(dir.path()));
        assert!(p.add("new").is_err());
        assert_eq!(std::fs::read(&path).unwrap(), b"saved\n");
        assert!(!p.contains("new"));
    }

    #[cfg(unix)]
    #[test]
    fn personal_dictionary_add_keeps_hard_links() {
        use std::os::unix::fs::MetadataExt;

        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("dictionary.txt");
        let other = dir.path().join("words.txt");
        std::fs::write(&path, b"saved\n").unwrap();
        std::fs::hard_link(&path, &other).unwrap();
        let inode = std::fs::metadata(&path).unwrap().ino();
        let mut p = Personal::load(Some(dir.path()));
        p.add("new").unwrap();
        assert_eq!(std::fs::metadata(&path).unwrap().ino(), inode);
        assert_eq!(std::fs::metadata(&other).unwrap().ino(), inode);
        assert_eq!(std::fs::read(&other).unwrap(), b"saved\nnew\n");
    }

    #[cfg(unix)]
    #[test]
    fn personal_dictionary_add_keeps_symlink() {
        use std::os::unix::fs::symlink;

        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("words.txt");
        std::fs::write(&target, b"saved\n").unwrap();
        let link = dir.path().join("dictionary.txt");
        symlink(&target, &link).unwrap();
        let mut p = Personal::load(Some(dir.path()));
        p.add("new").unwrap();
        assert!(
            std::fs::symlink_metadata(&link)
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert_eq!(std::fs::read_to_string(&target).unwrap(), "saved\nnew\n");
        assert!(p.contains("saved") && p.contains("new"));
    }

    #[test]
    fn languages_match_by_code_then_language() {
        let avail: Vec<String> = ["en_GB", "en_US", "fi", "de_DE"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        assert_eq!(match_language("en-US", &avail).as_deref(), Some("en_US"));
        assert_eq!(match_language("fi-FI", &avail).as_deref(), Some("fi"));
        assert_eq!(match_language("de-AT", &avail).as_deref(), Some("de_DE"));
        assert_eq!(match_language("sv-SE", &avail), None);
    }

    /// Windows' Spell Checking API, when an English language with spelling
    /// is installed (Windows 8 and later; not on every CI image).
    #[cfg(windows)]
    #[test]
    fn windows_engine_when_installed() {
        let langs = available_languages();
        let Some(en) = match_language("en-US", &langs) else {
            eprintln!("skipped: no English spell checker in {langs:?}");
            return;
        };
        let mut e = engine_for(&en).expect("engine for a listed language");
        assert!(e.check("receive"));
        assert!(!e.check("recieve"));
        assert!(e.suggest("recieve").iter().any(|s| s == "receive"));
        assert!(engine_for("xx-XX").is_err());
    }

    /// The Linux engine with an installed English dictionary; skipped, and
    /// said so, where none is installed (or not on Linux).
    #[test]
    fn hunspell_engine_when_installed() {
        let langs = hunspell_languages();
        let Some((name, dic)) = langs.iter().find(|(n, _)| n.starts_with("en")) else {
            eprintln!("skipped: no English Hunspell dictionary installed");
            return;
        };
        let mut h = match Hunspell::load(dic) {
            Ok(h) => h,
            Err(e) => {
                eprintln!("skipped: {name}: {e}");
                return;
            }
        };
        assert!(h.check("house"));
        assert!(!h.check("hosue"));
        assert!(h.suggest("hosue").iter().any(|s| s == "house"));
    }
}
