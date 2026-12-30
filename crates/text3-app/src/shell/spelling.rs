//! Spell check in the shell (roadmap "Should"): which tabs are checked,
//! the engine (loaded only once a checked tab shows a word, #325), the
//! visible lines' misspellings with a time limit per frame, the right-click
//! suggestions, Next/Previous Spelling Error and the Check Spelling toggle.

use std::collections::{HashMap, HashSet};
use std::ops::Range;
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};

use eframe::egui;
use text3_app::Editor;
use text3_app::spell::{self, Cache, Engine, Personal};
use text3_app::workspace::TabId;
use text3_core::Revision;

use super::Shell;
use crate::menu::MenuAction;
use crate::view::{LONG_LINE, SpellAction, SpellMenu};

/// Engine time per frame for the visible lines.
const BUDGET: Duration = Duration::from_millis(4);
/// Lines checked above and below the visible ones.
pub(super) const MARGIN: usize = 20;
/// Lines whose misspellings are kept per tab.
const LINES_KEPT: usize = 4096;

type Loaded = (String, Result<Box<dyn Engine + Send>, String>);

/// The engine of one more of the user's languages (#1087), asked for only
/// once a word is wrong in the first one.
enum More {
    Loading(Receiver<Loaded>),
    Ready(Box<dyn Engine + Send>),
    Failed,
}

/// What the languages checked depend on: the setting, else the interface
/// language and how many languages the engine offers.
type OrderKey = (Option<String>, String, usize);

/// Underlines a view showed: tab, lines read, revision, ranges.
type Shown = (TabId, Range<usize>, Revision, Vec<Range<usize>>);

/// Lines between the kept Markdown states (#519): finding the state at a
/// line reads the start of at most this many lines.
const MD_STEP: usize = 512;
/// Time per frame for reading the starts of the lines above the view.
const MD_BUDGET: Duration = Duration::from_millis(2);
/// Time Next Spelling Error searches at most.
const NEXT_LIMIT: Duration = Duration::from_millis(300);

/// `at[k]`: the Markdown state at the start of line `k * MD_STEP`, at
/// revision `rev`.
struct MdStates {
    rev: Revision,
    at: Vec<spell::MdState>,
    /// The last lines the views asked for at `rev` (one range per pane,
    /// most recent last) and their non-prose parts, for the frames that
    /// move nothing.
    last: Vec<(Range<usize>, Vec<Range<usize>>)>,
}

/// Where Next or Previous Spelling Error stopped at its time limit
/// (#502): the search's tab, revision, direction and selection, and the
/// line (its place `k` in the search order) and block it had not read
/// yet. Pressing again with nothing changed goes on from there.
#[derive(Debug, Clone, PartialEq, Eq)]
struct NextResume {
    id: TabId,
    rev: Revision,
    forward: bool,
    caret: Range<usize>,
    k: usize,
    block: Option<usize>,
}

#[derive(Default)]
pub(super) struct SpellState {
    /// Check Spelling turned on or off for a tab (else the default by
    /// file type).
    pub on: HashMap<TabId, bool>,
    engine: Option<(String, Box<dyn Engine + Send>)>,
    loading: Option<(String, Receiver<Loaded>)>,
    /// The language whose engine could not be made, and why.
    failed: Option<(String, String)>,
    /// The languages checked, best first, and what they were chosen from.
    order: Option<(OrderKey, Vec<String>)>,
    /// The engines of the languages after the first.
    more: HashMap<String, More>,
    /// Languages of `order` whose engine could not be made.
    given_up: Vec<String>,
    /// A word of this pass waits for a dictionary being read.
    waits: bool,
    /// Time spent waiting for a dictionary in an explicit search.
    waited: Duration,
    cache: Cache,
    personal: Option<Personal>,
    /// Ignore in This Document (this session only).
    pub ignored: HashMap<TabId, HashSet<String>>,
    /// Per Markdown tab, what is open (front matter, a fence) at every
    /// [`MD_STEP`]th line start, as far down as read (#519).
    md_states: HashMap<TabId, MdStates>,
    /// The underlines each view showed last: tab, the lines read (with
    /// the margin), revision, ranges (one entry per pane, most recent
    /// last); shown while the lines above are read (#519).
    shown: Vec<Shown>,
    /// Per tab: (revision, caret) last frame and the revision when the
    /// caret last moved without an edit; while they differ the user is
    /// typing, and the word at the caret is not underlined yet.
    nav: HashMap<TabId, (Revision, usize, Revision)>,
    /// The right-click menu's suggestions for its word; cleared when the
    /// engine or language changes (#560).
    suggest: Option<(String, Vec<String>)>,
    /// Where the last Next/Previous Spelling Error stopped, out of time.
    next_resume: Option<NextResume>,
    /// The languages the engine offers, listed in Settings.
    pub langs: Option<Vec<String>>,
    /// `langs` with their names (#451), named again when `langs` change.
    named: Vec<(String, String)>,
    /// The misspellings found per line of the tabs shown (one per pane,
    /// most recent last), so a frame checks only the lines that came into
    /// view (#311).
    lines: Vec<SpellLines>,
    /// Lines read and checked by `spell_view` (tests).
    #[cfg(test)]
    lines_read: usize,
    /// Lines `spell_has_words` has read (tests).
    #[cfg(test)]
    words_scanned: usize,
    /// Lines `md_skips` has read, in whole or only their start (tests).
    #[cfg(test)]
    md_lines_read: usize,
    /// The languages the system offers, instead of asking it (tests).
    #[cfg(test)]
    system_langs: Option<Vec<String>>,
    /// The user's languages in the system (tests: none unless set).
    #[cfg(test)]
    user_locales: Vec<String>,
    /// Engines to make instead of the system's: language and its words
    /// (`None`: cannot be made), and the languages asked for.
    #[cfg(test)]
    fakes: HashMap<String, Option<Vec<&'static str>>>,
    #[cfg(test)]
    made: Vec<String>,
    /// Engine time per frame instead of `BUDGET` (tests: wall-clock time
    /// runs out under load, #503).
    #[cfg(test)]
    budget: Option<Duration>,
    /// Time per frame for the Markdown lines above the view instead of
    /// `budget` or `MD_BUDGET` (tests).
    #[cfg(test)]
    md_budget: Option<Duration>,
    /// Time for Next Spelling Error instead of `budget` or `NEXT_LIMIT`
    /// (tests).
    #[cfg(test)]
    next_budget: Option<Duration>,
    /// Lines and blocks Next Spelling Error has read (tests).
    #[cfg(test)]
    next_units_read: usize,
}

/// Misspelled ranges (in chars) per line of tab `id` at revision `rev`,
/// read as Markdown or not.
struct SpellLines {
    id: TabId,
    rev: Revision,
    markdown: bool,
    by_line: HashMap<usize, Vec<Range<usize>>>,
    /// The same for the blocks of lines longer than `LONG_LINE`, by the
    /// line's first char and the block's number (`BLOCK`).
    by_part: HashMap<(usize, usize), Vec<Range<usize>>>,
}

/// What `spell_view` reads of one line: all of it, or on a line longer
/// than [`LONG_LINE`] the blocks of it that were drawn (#493).
enum Unit {
    /// The line, starting at char `.0`: its text without the line break.
    Line(usize, String),
    /// Block `k` of a long line whose content runs
    /// `line_start..content_end`; read (`block_text`) only when its result
    /// is not kept.
    Block {
        k: usize,
        line_start: usize,
        content_end: usize,
    },
}

/// Long lines are checked in blocks of this many chars from the line's
/// start, each moved to whole whitespace-separated tokens (`block_text`).
const BLOCK: usize = 1024;
/// Blocks whose misspellings are kept per tab: about as much text as
/// [`LINES_KEPT`] lines of ordinary length.
const BLOCKS_KEPT: usize = LINES_KEPT / 8;

/// The units of line `l`: the line, or for a line longer than
/// [`LONG_LINE`] each block that a part of it in `long` (drawn) touches,
/// in order. A long line nothing of which was drawn is not read.
fn line_units(rope: &ropey::Rope, l: usize, long: &[Range<usize>]) -> Vec<Unit> {
    let line_start = rope.line_to_char(l);
    let line = rope.line(l);
    // Up to two chars of line break: no further lookup for short lines.
    let content_end = (line.len_chars() > LONG_LINE)
        .then(|| text3_core::selection::line_content_end(rope, l))
        .filter(|&end| end - line_start > LONG_LINE);
    let Some(content_end) = content_end else {
        let text: String = line.chars().filter(|c| *c != '\n' && *c != '\r').collect();
        return vec![Unit::Line(line_start, text)];
    };
    let blocks: std::collections::BTreeSet<usize> = long
        .iter()
        .map(|p| (p.start.max(line_start), p.end.min(content_end)))
        .filter(|(from, to)| from < to)
        .flat_map(|(from, to)| (from - line_start) / BLOCK..=(to - 1 - line_start) / BLOCK)
        .collect();
    blocks
        .into_iter()
        .map(|k| Unit::Block {
            k,
            line_start,
            content_end,
        })
        .collect()
}

/// The first whitespace char in `a..b`.
fn first_space(rope: &ropey::Rope, a: usize, b: usize) -> Option<usize> {
    rope.chars_at(a)
        .take(b - a)
        .position(char::is_whitespace)
        .map(|i| a + i)
}

/// The last whitespace char in `a..b`.
fn last_space(rope: &ropey::Rope, a: usize, b: usize) -> Option<usize> {
    let mut chars = rope.chars_at(b);
    (a..b)
        .rev()
        .find(|_| chars.prev().is_some_and(char::is_whitespace))
}

/// The text of block `k` of a long line (start char, text): the chars
/// `k * BLOCK` to `(k + 1) * BLOCK` from the line's start, beginning
/// after the first whitespace in it (the token cut there belongs to the
/// block before) and ending at the first whitespace in the next block, so
/// that every token is read whole and by one block. A token longer than a
/// block (minified or encoded data, not words) is not read; `None` when
/// nothing is left.
fn block_text(
    rope: &ropey::Rope,
    k: usize,
    line_start: usize,
    content_end: usize,
) -> Option<(usize, String)> {
    let s0 = line_start + k * BLOCK;
    if s0 >= content_end {
        return None;
    }
    let e0 = (s0 + BLOCK).min(content_end);
    let start = if k == 0 {
        s0
    } else {
        first_space(rope, s0, e0)? + 1
    };
    let end = if e0 == content_end {
        e0
    } else {
        match first_space(rope, e0, (e0 + BLOCK).min(content_end)) {
            Some(i) => i,
            // The line's last token, ending in the next block.
            None if e0 + BLOCK >= content_end => content_end,
            // The last token runs through the whole next block.
            None => last_space(rope, start, e0).unwrap_or(start),
        }
    };
    (start < end).then(|| (start, rope.slice(start..end).to_string()))
}

/// Chars of a long line read before a block for its inline Markdown parts.
const INLINE_CONTEXT: usize = 256;

/// The inline Markdown parts (code, tags, link addresses) of the text of
/// a long line's block, `text` from char `start`, as char ranges in it
/// (#502). Read from up to [`INLINE_CONTEXT`] chars before the block on
/// the same line, so a code span or tag open at the block's start is
/// known; only the parts that reach into the block are kept.
fn block_inline_skips(
    rope: &ropey::Rope,
    line_start: usize,
    start: usize,
    text: &str,
) -> Vec<Range<usize>> {
    let from = start.saturating_sub(INLINE_CONTEXT).max(line_start);
    let mut all: String = rope.slice(from..start).into();
    let before = start - from;
    all.push_str(text);
    spell::inline_skips(&all)
        .into_iter()
        .filter(|r| r.end > before)
        .map(|r| r.start.saturating_sub(before)..r.end - before)
        .collect()
}

/// Whether this frame has a key press or typed text.
fn has_key_press(ctx: &egui::Context) -> bool {
    use egui::Event;
    ctx.input(|i| {
        i.events
            .iter()
            .any(|e| matches!(e, Event::Key { .. } | Event::Text(_) | Event::Ime(_)))
    })
}

impl std::fmt::Debug for SpellState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("SpellState")
    }
}

impl Shell {
    /// Markdown and plain text are checked by default; code and data not.
    fn spell_default(ed: &Editor) -> bool {
        let Some(file) = ed.file() else {
            return true; // untitled
        };
        let ext = file
            .path
            .extension()
            .and_then(|e| e.to_str())
            .map(str::to_ascii_lowercase);
        matches!(
            ext.as_deref(),
            Some("md" | "markdown" | "mdown" | "mkd" | "txt" | "text")
        )
    }

    pub(super) fn spell_enabled(&self, id: TabId) -> bool {
        if let Some(on) = self.spell.on.get(&id) {
            return *on;
        }
        self.ws
            .position(id)
            .map(|i| &self.ws.tabs()[i])
            .is_some_and(|t| !t.viewer && Self::spell_default(&t.editor))
    }

    /// The languages the engine offers.
    pub(super) fn spell_languages(&mut self) -> &[String] {
        #[cfg(test)]
        if let Some(fake) = &self.spell.system_langs {
            let fake = fake.clone();
            return self.spell.langs.get_or_insert(fake);
        }
        self.spell
            .langs
            .get_or_insert_with(spell::available_languages)
    }

    /// The engine's languages as (code, name) for Settings (#451), named
    /// once per list rather than per frame.
    pub(super) fn spell_language_names(&mut self) -> &[(String, String)] {
        self.spell_languages();
        let langs = self.spell.langs.as_deref().unwrap_or_default();
        let same = self.spell.named.len() == langs.len()
            && self.spell.named.iter().zip(langs).all(|((c, _), l)| c == l);
        if !same {
            let names = text3_i18n::dictionary_names(langs);
            self.spell.named = langs.iter().cloned().zip(names).collect();
        }
        &self.spell.named
    }

    fn spell_language(&mut self) -> Option<String> {
        let order = self.spell_order();
        order
            .iter()
            .find(|l| !self.spell.given_up.contains(l))
            .or(order.last())
            .cloned()
    }

    /// The languages to check in, best first (#1087): the one set, else the
    /// interface language and the user's languages in the system, as far as
    /// there are dictionaries.
    fn spell_order(&mut self) -> Vec<String> {
        let key: OrderKey = match self.settings.spelling_language.clone() {
            Some(l) => (Some(l), String::new(), 0),
            None => {
                let offered = self.spell_languages().len();
                (None, self.l10n.locale().to_string(), offered)
            }
        };
        if let Some((k, order)) = &self.spell.order
            && *k == key
        {
            return order.clone();
        }
        let order = match &key {
            (Some(l), ..) => vec![l.clone()],
            (None, locale, _) => {
                let mut wanted = vec![locale.clone()];
                #[cfg(not(test))]
                {
                    wanted.extend(sys_locale::get_locales());
                    wanted.extend(text3_platform::format_locale());
                }
                #[cfg(test)]
                wanted.extend(self.spell.user_locales.iter().cloned());
                spell::auto_languages(&wanted, self.spell_languages())
            }
        };
        let old = self.spell.order.replace((key, order.clone()));
        if old.is_some_and(|(_, old)| old != order) {
            self.spell_engine_changed();
            self.spell.more.clear();
            self.spell.given_up.clear();
            self.spell.failed = None;
        }
        order
    }

    fn make_engine(&mut self, lang: &str) -> Result<Box<dyn Engine + Send>, String> {
        #[cfg(test)]
        if let Some(fake) = self.spell.fakes.get(lang) {
            self.spell.made.push(lang.to_owned());
            return match fake {
                Some(words) => Ok(Box::new(tests::Words(words.clone()))),
                None => Err("no dictionary".into()),
            };
        }
        spell::engine_for(lang)
    }

    /// Whether an engine for `lang` is made at once, on this thread: the
    /// system's checker (NSSpellChecker, Windows' Spell Checking API).
    fn made_here(&self, _lang: &str) -> bool {
        #[cfg(test)]
        if self.spell.fakes.contains_key(_lang) {
            return true;
        }
        cfg!(any(target_os = "macos", windows))
    }

    /// Read the dictionary of `lang` in the background.
    fn load_engine(ctx: &egui::Context, lang: &str) -> Option<Receiver<Loaded>> {
        let (tx, rx) = std::sync::mpsc::channel();
        let wake = ctx.clone();
        let l = lang.to_owned();
        std::thread::Builder::new()
            .name("text3-spell".into())
            .spawn(move || {
                let r = spell::engine_for(&l);
                let _ = tx.send((l, r));
                wake.request_repaint();
            })
            .ok()
            .map(|_| rx)
    }

    /// The engine of `lang` could not be made: another language of the
    /// user's takes its place. Returns whether there is one.
    fn spell_give_up(&mut self, lang: String, why: String) -> bool {
        self.spell.given_up.push(lang.clone());
        self.spell.failed = Some((lang.clone(), why));
        self.spell_language().is_some_and(|next| next != lang)
    }

    /// Whether `word` is right in `lang`, one of the languages after the
    /// first. `None` while its engine is not there yet; `wait` waits for it.
    fn more_ok(&mut self, lang: &str, word: &str, wait: bool) -> Option<bool> {
        if !self.spell.more.contains_key(lang) {
            // As for the first engine: not in a frame with a key press.
            if !wait && has_key_press(&self.ctx) {
                return None;
            }
            let state = if self.made_here(lang) {
                self.make_engine(lang).map_or(More::Failed, More::Ready)
            } else {
                Self::load_engine(&self.ctx, lang).map_or(More::Failed, More::Loading)
            };
            self.spell.more.insert(lang.to_owned(), state);
        }
        let state = self.spell.more.get_mut(lang)?;
        if let More::Loading(rx) = state {
            use std::sync::mpsc::TryRecvError;
            let got = if wait {
                let from = Instant::now();
                let got = rx.recv().map_err(|_| TryRecvError::Disconnected);
                self.spell.waited += from.elapsed();
                got
            } else {
                rx.try_recv()
            };
            *state = match got {
                Ok((_, Ok(engine))) => More::Ready(engine),
                Err(TryRecvError::Empty) => {
                    self.spell.waits = true;
                    return None;
                }
                Ok((_, Err(_))) | Err(TryRecvError::Disconnected) => More::Failed,
            };
        }
        match state {
            More::Ready(engine) => Some(engine.check(word)),
            _ => Some(false),
        }
    }

    /// Suggestions for `word` at `at` in tab `id`, from the language that
    /// knows the most of the words around it, else the first.
    fn spell_suggest(&mut self, id: TabId, at: &Range<usize>, word: &str) -> Vec<String> {
        const AROUND: usize = 300;
        let order = self.spell_order();
        let mut near = Vec::new();
        let several = self
            .spell
            .more
            .values()
            .any(|m| matches!(m, More::Ready(_)));
        if several && let Some(i) = self.ws.position(id) {
            let rope = self.ws.tabs()[i].editor.document().rope();
            let (a, b) = (
                at.start.saturating_sub(AROUND),
                (at.end + AROUND).min(rope.len_chars()),
            );
            let chars: Vec<char> = rope.slice(a..b).chars().collect();
            let text: String = chars.iter().collect();
            near = spell::words(&text)
                .into_iter()
                .map(|r| chars[r].iter().collect::<String>())
                .filter(|w| w != word)
                .collect();
        }
        let Some((_, first)) = self.spell.engine.as_mut() else {
            return Vec::new();
        };
        let mut known = near.iter().filter(|w| first.check(w)).count();
        let mut best = None;
        for lang in &order {
            if let Some(More::Ready(engine)) = self.spell.more.get_mut(lang) {
                let n = near.iter().filter(|w| engine.check(w)).count();
                if n > known {
                    (known, best) = (n, Some(lang));
                }
            }
        }
        match best.and_then(|l| self.spell.more.get_mut(l)) {
            Some(More::Ready(engine)) => engine.suggest(word),
            _ => self
                .spell
                .engine
                .as_mut()
                .map(|(_, e)| e.suggest(word))
                .unwrap_or_default(),
        }
    }

    /// Whether spell check is known to have nothing to check with: no
    /// dictionary matches the language, or its engine could not be made.
    /// Answered only once the language is known without asking the system
    /// (set, or the languages already listed), so an empty window still
    /// asks nothing (#325); then no frame reads the visible lines (#332).
    fn spell_unavailable(&mut self) -> bool {
        if self.settings.spelling_language.is_none() && self.spell.langs.is_none() {
            return false;
        }
        match self.spell_language() {
            None => true,
            Some(lang) => self.spell.failed.as_ref().is_some_and(|(l, _)| *l == lang),
        }
    }

    /// Whether the engine for the current language is ready; starts
    /// loading it otherwise. `wait` blocks for a dictionary being loaded
    /// (an explicit command).
    fn spell_ready(&mut self, ctx: &egui::Context, wait: bool) -> bool {
        // The system's checker is made on the main thread (below): not in a
        // frame with a key press, so the first word typed into an empty tab
        // does not wait for it; the next frame without one (asked for here)
        // makes it.
        if cfg!(any(target_os = "macos", windows))
            && !wait
            && self.spell.engine.is_none()
            && self.spell.loading.is_none()
            && has_key_press(ctx)
        {
            ctx.request_repaint_after(Duration::from_millis(300));
            return false;
        }
        let Some(lang) = self.spell_language() else {
            return false;
        };
        if self.spell.engine.as_ref().is_some_and(|(l, _)| *l == lang) {
            return true;
        }
        if self.spell.failed.as_ref().is_some_and(|(l, _)| *l == lang) {
            return false;
        }
        if let Some((l, rx)) = &self.spell.loading {
            if *l == lang {
                let got = if wait {
                    rx.recv().ok()
                } else {
                    rx.try_recv().ok()
                };
                if let Some((l, result)) = got {
                    self.spell.loading = None;
                    self.spell_engine_changed();
                    match result {
                        Ok(e) => {
                            self.spell.engine = Some((l, e));
                            return true;
                        }
                        Err(why) => {
                            if self.spell_give_up(l, why) {
                                return self.spell_ready(ctx, wait);
                            }
                        }
                    }
                }
                return false;
            }
            self.spell.loading = None;
        }
        if self.made_here(&lang) {
            // Made on the main thread: not in the first frame, so the window
            // shows first, but right after it rather than after a fixed
            // delay. A late load was one more frame half a second after
            // start, when the editor otherwise has nothing left to do (#290).
            if !wait && ctx.cumulative_pass_nr() == 0 {
                ctx.request_repaint();
                return false;
            }
            // The system's checker (NSSpellChecker, Windows' Spell Checking
            // API): made here, used on this (the main) thread.
            match self.make_engine(&lang) {
                Ok(e) => {
                    self.spell_engine_changed();
                    self.spell.engine = Some((lang, e));
                    return true;
                }
                Err(why) => {
                    return self.spell_give_up(lang, why) && self.spell_ready(ctx, wait);
                }
            }
        }
        // A Hunspell dictionary takes a moment to read: in the background,
        // started at once so it is ready soon after the first frame.
        if let Some(rx) = Self::load_engine(ctx, &lang) {
            self.spell.loading = Some((lang, rx));
        }
        if wait {
            self.spell_ready(ctx, true)
        } else {
            false
        }
    }

    /// Forget what the engine of before answered: words checked, the
    /// lines' misspellings and the menu's suggestions (#560). Called
    /// wherever the engine or its language changes.
    fn spell_engine_changed(&mut self) {
        // Answers of an engine set before are not this one's.
        self.spell.cache.clear();
        self.spell.lines.clear();
        self.spell.suggest = None;
        self.spell.next_resume = None;
    }

    fn personal(&mut self) -> &mut Personal {
        let dir = self.settings_dir.clone();
        self.spell
            .personal
            .get_or_insert_with(|| Personal::load(dir.as_deref()))
    }

    /// Whether `word` is spelled right, from the cache, the user's words
    /// or the engine (when `budget` allows; `None` when it does not).
    fn spell_ok(&mut self, id: TabId, word: &str, budget: Option<Instant>) -> Option<bool> {
        if self
            .spell
            .ignored
            .get(&id)
            .is_some_and(|s| s.contains(word))
            || self.personal().contains(word)
        {
            return Some(true);
        }
        if let Some(ok) = self.spell.cache.get(word) {
            return Some(ok);
        }
        if budget.is_some_and(|deadline| Instant::now() > deadline) {
            return None;
        }
        let (first, engine) = self.spell.engine.as_mut()?;
        let mut ok = engine.check(word);
        if !ok && self.settings.spelling_language.is_none() {
            // Right in any of the user's languages is right.
            let first = first.clone();
            for lang in self.spell_order() {
                if lang == first || self.spell.given_up.contains(&lang) {
                    continue;
                }
                if self.more_ok(&lang, word, budget.is_none())? {
                    ok = true;
                    break;
                }
            }
        }
        self.spell.cache.put(word, ok);
        Some(ok)
    }

    /// Non-prose ranges of `lines` of a Markdown tab. Reads those lines
    /// and the starts of at most [`MD_STEP`] lines above them, after the
    /// starts of the lines above, read once (and again from an edit above
    /// them) and only until `deadline`: `None` when the lines above were
    /// not all read by then (#519: every frame of a view far down, and
    /// every keystroke there, read every line above the view; reading
    /// the starts of 10 MiB of lines takes about 30 ms). A view's lines
    /// are `remember`ed for its next frames.
    fn md_skips(
        &mut self,
        id: TabId,
        lines: Range<usize>,
        deadline: Option<Instant>,
        remember: bool,
    ) -> Option<Vec<Range<usize>>> {
        let Some(i) = self.ws.position(id) else {
            return Some(Vec::new());
        };
        let ed = &self.ws.tabs()[i].editor;
        if !Self::is_markdown(ed) {
            return Some(Vec::new());
        }
        let doc = ed.document();
        let rope = doc.rope();
        let rev = doc.revision();
        let states = self.spell.md_states.entry(id).or_insert_with(|| MdStates {
            rev,
            at: vec![spell::MdState::default()],
            last: Vec::new(),
        });
        if states.rev != rev {
            // The lines above the first edit are as they were, and so is
            // the state at their starts. (Its line is taken from the char
            // before, in case the edit joined or split a CR LF.)
            let keep = doc.edits_since(states.rev).map_or(1, |edits| {
                edits
                    .iter()
                    .map(|(r, _)| r.start)
                    .min()
                    .map_or(usize::MAX, |c| {
                        let c = c.saturating_sub(1).min(rope.len_chars());
                        rope.char_to_line(c) / MD_STEP + 1
                    })
            });
            states.at.truncate(keep.max(1));
            states.rev = rev;
            states.last.clear();
        }
        if let Some((_, skips)) = states.last.iter().find(|(l, _)| *l == lines) {
            return Some(skips.clone());
        }
        let k = lines.start.min(rope.len_lines()) / MD_STEP;
        while states.at.len() <= k {
            let n = states.at.len();
            let last = states.at[n - 1];
            states.at.push(spell::markdown_state(
                rope,
                (n - 1) * MD_STEP,
                n * MD_STEP,
                last,
            ));
            #[cfg(test)]
            {
                self.spell.md_lines_read += MD_STEP;
            }
            // At least one step a call, so later frames get there.
            if states.at.len() <= k && deadline.is_some_and(|d| Instant::now() > d) {
                return None;
            }
        }
        let state = spell::markdown_state(rope, k * MD_STEP, lines.start, states.at[k]);
        #[cfg(test)]
        {
            self.spell.md_lines_read += lines.end.saturating_sub(k * MD_STEP);
        }
        let skips = spell::markdown_skips_in(rope, lines.clone(), state, LONG_LINE);
        if remember {
            states.last.retain(|(l, _)| *l != lines);
            states.last.push((lines, skips.clone()));
            if states.last.len() > text3_app::panes::MAX_PANES {
                states.last.remove(0);
            }
        }
        Some(skips)
    }

    /// Until when this pass may read the starts of Markdown lines above
    /// the view: [`MD_BUDGET`] in a frame's first pass, one step in a
    /// second pass (as after a jump).
    fn md_deadline(&self, ctx: &egui::Context) -> Instant {
        #[cfg(not(test))]
        let budget = MD_BUDGET;
        // Tests: wall-clock time runs out under load (#503).
        #[cfg(test)]
        let budget = self
            .spell
            .md_budget
            .or(self.spell.budget)
            .unwrap_or(MD_BUDGET);
        if ctx.current_pass_index() == 0 {
            Instant::now() + budget
        } else {
            Instant::now()
        }
    }

    /// Whether `lines` (± the margin) of tab `id` have a word to check,
    /// outside Markdown's code and markup.
    fn spell_has_words(
        &mut self,
        ctx: &egui::Context,
        id: TabId,
        lines: Range<usize>,
        long: &[Range<usize>],
    ) -> bool {
        let Some(i) = self.ws.position(id) else {
            return false;
        };
        let n_lines = self.ws.tabs()[i].editor.document().rope().len_lines();
        let from = lines.start.saturating_sub(MARGIN);
        let to = (lines.end + MARGIN).min(n_lines);
        let markdown = Self::is_markdown(&self.ws.tabs()[i].editor);
        let mut skips = None;
        for l in from..to {
            #[cfg(test)]
            {
                self.spell.words_scanned += 1;
            }
            let rope = self.ws.tabs()[i].editor.document().rope();
            let texts: Vec<(usize, String, Option<usize>)> = line_units(rope, l, long)
                .into_iter()
                .filter_map(|u| match u {
                    Unit::Line(start, text) => Some((start, text, None)),
                    Unit::Block {
                        k,
                        line_start,
                        content_end,
                    } => block_text(rope, k, line_start, content_end)
                        .map(|(start, text)| (start, text, Some(line_start))),
                })
                .collect();
            for (start, text, block_of) in texts {
                // A long line's inline Markdown parts, a block at a time
                // (#502).
                let inline = match block_of {
                    Some(line_start) if markdown => {
                        let rope = self.ws.tabs()[i].editor.document().rope();
                        block_inline_skips(rope, line_start, start, &text)
                    }
                    _ => Vec::new(),
                };
                for r in spell::words(&text) {
                    if spell::skipped(&inline, &r) {
                        continue;
                    }
                    let abs = start + r.start..start + r.end;
                    if skips.is_none() {
                        // Not known yet (a view far down a long Markdown
                        // document): no words until it is, so all-code
                        // Markdown loads no engine (#325).
                        let deadline = self.md_deadline(ctx);
                        let Some(s) = self.md_skips(id, from..to, Some(deadline), true) else {
                            ctx.request_repaint();
                            return false;
                        };
                        skips = Some(s);
                    }
                    if skips
                        .as_ref()
                        .is_some_and(|skips| !spell::skipped(skips, &abs))
                    {
                        return true;
                    }
                }
            }
        }
        false
    }

    /// The misspelled words of `lines` (± a margin) of tab `id`, and the
    /// right-click menu for one at the caret.
    #[cfg(test)]
    pub(super) fn spell_view(
        &mut self,
        ctx: &egui::Context,
        id: TabId,
        lines: Range<usize>,
    ) -> (Vec<Range<usize>>, Option<SpellMenu>) {
        self.spell_view_drawn(ctx, id, lines, &[])
    }

    /// The same, where `long` holds the parts drawn of lines longer than
    /// [`LONG_LINE`] (only those parts of them are read).
    pub(super) fn spell_view_drawn(
        &mut self,
        ctx: &egui::Context,
        id: TabId,
        lines: Range<usize>,
        long: &[Range<usize>],
    ) -> (Vec<Range<usize>>, Option<SpellMenu>) {
        if !self.spell_enabled(id) {
            return (Vec::new(), None);
        }
        // No engine (nor the list of languages) until there is a word to
        // check: an empty window never loads one (#325). Nor are the lines
        // read when there is nothing to check them with (#332).
        if self.spell.engine.is_none()
            && self.spell.loading.is_none()
            && (self.spell_unavailable() || !self.spell_has_words(ctx, id, lines.clone(), long))
        {
            return (Vec::new(), None);
        }
        if !self.spell_ready(ctx, false) {
            return (Vec::new(), None);
        }
        let Some(i) = self.ws.position(id) else {
            return (Vec::new(), None);
        };
        let (rev, caret, n_lines) = {
            let ed = &self.ws.tabs()[i].editor;
            (
                ed.document().revision(),
                ed.selections().primary().head,
                ed.document().rope().len_lines(),
            )
        };
        // Typing: the caret moved together with an edit.
        let typing = {
            let e = self.spell.nav.entry(id).or_insert((rev, caret, rev));
            if e.0 == rev && e.1 != caret {
                e.2 = rev; // moved without editing
            }
            e.0 = rev;
            e.1 = caret;
            e.2 != rev
        };
        let from = lines.start.saturating_sub(MARGIN);
        let to = (lines.end + MARGIN).min(n_lines);
        // Far down a long Markdown document, the lines above are read for
        // a few frames first; meanwhile the underlines last shown stay,
        // moved through the edits since (an edit far above, typing in
        // another pane at the top).
        let deadline = self.md_deadline(ctx);
        let Some(skips) = self.md_skips(id, from..to, Some(deadline), true) else {
            ctx.request_repaint();
            return (self.spell_shown_before(id, from..to), None);
        };
        #[cfg(not(test))]
        let budget = BUDGET;
        #[cfg(test)]
        let budget = self.spell.budget.unwrap_or(BUDGET);
        let deadline = Instant::now() + budget;
        let mut out = Vec::new();
        let mut pending = false;
        self.spell.waits = false;
        // Lines checked at this revision are reused: after a Page Down only
        // the lines that came into view are read and checked (#311).
        let markdown = Self::is_markdown(&self.ws.tabs()[i].editor);
        let mut marks = match self.spell.lines.iter().position(|m| m.id == id) {
            Some(k) => self.spell.lines.remove(k),
            None => SpellLines {
                id,
                rev,
                markdown,
                by_line: HashMap::new(),
                by_part: HashMap::new(),
            },
        };
        if marks.rev != rev
            || marks.markdown != markdown
            || marks.by_line.len() + marks.by_part.len() >= LINES_KEPT
        {
            marks.rev = rev;
            marks.markdown = markdown;
            marks.by_line.clear();
            marks.by_part.clear();
        }
        if marks.by_part.len() >= BLOCKS_KEPT {
            marks.by_part.clear();
        }
        for l in from..to {
            if let Some(found) = marks.by_line.get(&l) {
                out.extend(found.iter().cloned());
                continue;
            }
            let units = line_units(self.ws.tabs()[i].editor.document().rope(), l, long);
            for unit in units {
                let (key, start, text) = match unit {
                    Unit::Line(start, text) => (None, start, text),
                    Unit::Block {
                        k,
                        line_start,
                        content_end,
                    } => {
                        if let Some(found) = marks.by_part.get(&(line_start, k)) {
                            out.extend(found.iter().cloned());
                            continue;
                        }
                        let rope = self.ws.tabs()[i].editor.document().rope();
                        match block_text(rope, k, line_start, content_end) {
                            Some((start, text)) => (Some((line_start, k)), start, text),
                            None => {
                                marks.by_part.insert((line_start, k), Vec::new());
                                continue;
                            }
                        }
                    }
                };
                #[cfg(test)]
                {
                    self.spell.lines_read += 1;
                }
                let chars: Vec<char> = text.chars().collect();
                // A long line's inline Markdown parts, a block at a time
                // (#502).
                let inline = match key {
                    Some((line_start, _)) if markdown => {
                        let rope = self.ws.tabs()[i].editor.document().rope();
                        block_inline_skips(rope, line_start, start, &text)
                    }
                    _ => Vec::new(),
                };
                let mut found = Vec::new();
                let mut complete = true;
                for r in spell::words(&text) {
                    let abs = start + r.start..start + r.end;
                    if spell::skipped(&skips, &abs) || spell::skipped(&inline, &r) {
                        continue;
                    }
                    // The word being typed is not underlined (below), so it
                    // is not checked either: a new word would make every
                    // keystroke wait for the system's checker before the
                    // frame is drawn.
                    if typing && abs.start <= caret && caret <= abs.end {
                        complete = false;
                        continue;
                    }
                    let word: String = chars[r].iter().collect();
                    match self.spell_ok(id, &word, Some(deadline)) {
                        Some(true) => {}
                        Some(false) => found.push(abs),
                        None => {
                            pending = true;
                            complete = false;
                        }
                    }
                }
                out.extend(found.iter().cloned());
                // Kept only when every word was checked (not the word being
                // typed, nor words past this frame's engine time).
                if complete {
                    match key {
                        None => marks.by_line.insert(l, found),
                        Some(part) => marks.by_part.insert(part, found),
                    };
                }
            }
        }
        self.spell.lines.push(marks);
        if self.spell.lines.len() > text3_app::panes::MAX_PANES {
            self.spell.lines.remove(0);
        }
        // Words past the engine time go on in the next frame; for those that
        // only wait for a dictionary its reader asks for one.
        let late = Instant::now() > deadline;
        if pending && (late || !self.spell.waits) {
            ctx.request_repaint();
        }
        let at_caret = out
            .iter()
            .find(|r| r.start <= caret && caret <= r.end)
            .cloned();
        // The menu's suggestions, only while a menu is open or opens this
        // frame (the click moves the caret; the view then runs the frame
        // again, so the menu is measured with them, #413).
        let menu = at_caret.clone().and_then(|r| {
            if !egui::Popup::is_any_open(ctx)
                && !ctx.input(|i| i.pointer.button_clicked(egui::PointerButton::Secondary))
            {
                return None;
            }
            let word: String = self.ws.tabs()[i]
                .editor
                .document()
                .rope()
                .slice(r.clone())
                .into();
            let suggestions = match &self.spell.suggest {
                Some((w, s)) if *w == word => s.clone(),
                _ => {
                    let mut s = self.spell_suggest(id, &r, &word);
                    s.truncate(5);
                    self.spell.suggest = Some((word.clone(), s.clone()));
                    s
                }
            };
            Some(SpellMenu {
                range: r,
                word,
                suggestions,
                no_suggestions: self.t("spell-no-suggestions", &[]),
                add: self.t("spell-add", &[]),
                ignore: self.t("spell-ignore", &[]),
            })
        });
        if typing && let Some(r) = &at_caret {
            out.retain(|x| x != r);
        }
        self.spell
            .shown
            .retain(|(t, l, ..)| !(*t == id && *l == (from..to)));
        self.spell.shown.push((id, from..to, rev, out.clone()));
        if self.spell.shown.len() > text3_app::panes::MAX_PANES {
            self.spell.shown.remove(0);
        }
        (out, menu)
    }

    /// The underlines last shown for tab `id` that lie in `lines`, moved
    /// through the edits made since (none when those are not known).
    fn spell_shown_before(&mut self, id: TabId, lines: Range<usize>) -> Vec<Range<usize>> {
        let Some(i) = self.ws.position(id) else {
            return Vec::new();
        };
        let doc = self.ws.tabs()[i].editor.document();
        let rev = doc.revision();
        let rope = doc.rope();
        let (a, b) = (
            rope.line_to_char(lines.start.min(rope.len_lines())),
            rope.line_to_char(lines.end.min(rope.len_lines())),
        );
        let mut out = Vec::new();
        for (_, _, r, found) in self.spell.shown.iter_mut().filter(|(t, ..)| *t == id) {
            if *r != rev {
                *found = crate::view::moved_through_edits(doc, *r, found).into_owned();
                *r = rev;
            }
            out.extend(found.iter().filter(|x| x.start >= a && x.end <= b).cloned());
        }
        out.sort_by_key(|x| (x.start, x.end));
        out.dedup();
        out
    }

    /// Forget what spell check keeps for a closed tab.
    pub(super) fn spell_forget(&mut self, id: TabId) {
        self.spell.md_states.remove(&id);
        self.spell.shown.retain(|(t, ..)| *t != id);
        self.spell.nav.remove(&id);
        self.spell.lines.retain(|m| m.id != id);
    }

    /// Act on Add to Dictionary / Ignore in This Document.
    pub(super) fn spell_action(&mut self, id: TabId, action: SpellAction) {
        self.spell.lines.clear();
        match action {
            SpellAction::Add(word) => {
                if let Err(e) = self.personal().add(&word) {
                    self.status = Some((
                        self.t(
                            "spell-dictionary-add-failed",
                            &[("error", e.to_string().into())],
                        ),
                        true,
                    ));
                } else if let Some((_, e)) = self.spell.engine.as_mut() {
                    e.learn(&word);
                }
            }
            SpellAction::Ignore(word) => {
                self.spell.ignored.entry(id).or_default().insert(word);
            }
        }
    }

    /// Check Spelling for the active tab, on or off; say so when there is
    /// no engine.
    pub(super) fn toggle_spelling(&mut self, ctx: &egui::Context) {
        let id = self.ws.active().id;
        let on = !self.spell_enabled(id);
        self.spell.on.insert(id, on);
        // A search out of time starts over (#552 review).
        self.spell.next_resume = None;
        if on && !self.spell_ready(ctx, true) {
            self.toggle_spelling_message();
        }
    }

    /// Move to the next (or previous) misspelled word, wrapping around, and
    /// read it out with its suggestions. Searches for at most
    /// [`NEXT_LIMIT`]; a line longer than [`LONG_LINE`] is read in blocks,
    /// from the caret's on its first visit, with the time checked before
    /// each (#502: a 100 MB line was copied and split whole first).
    pub(super) fn next_spelling_error(&mut self, ctx: &egui::Context, forward: bool) {
        let id = self.ws.active().id;
        if !self.spell_ready(ctx, true) {
            self.toggle_spelling_message();
            return;
        }
        let (caret, n_lines, markdown, rev) = {
            let ed = self.editor();
            (
                ed.selections().primary().range(),
                ed.document().rope().len_lines(),
                Self::is_markdown(ed),
                ed.document().revision(),
            )
        };
        // Pressed again after running out of time, with nothing changed:
        // on from where it stopped.
        let resume = self
            .spell
            .next_resume
            .take()
            .filter(|r| r.id == id && r.rev == rev && r.forward == forward && r.caret == caret);
        let (from_k, from_block) = resume.map_or((0, None), |r| (r.k, r.block));
        let mut read_any = false;
        // The non-prose parts of the lines searched, a block at a time.
        let mut md_block: Option<(usize, Vec<Range<usize>>)> = None;
        let caret_line = self.editor().document().rope().char_to_line(caret.start);
        #[cfg(not(test))]
        let limit = NEXT_LIMIT;
        // Tests: wall-clock time runs out under load (#503).
        #[cfg(test)]
        let limit = self
            .spell
            .next_budget
            .or(self.spell.budget)
            .unwrap_or(NEXT_LIMIT);
        let deadline = Instant::now() + limit;
        self.spell.waited = Duration::ZERO;
        // Lines in search order, starting with the caret's line.
        let order: Box<dyn Iterator<Item = usize>> = if forward {
            Box::new((caret_line..n_lines).chain(0..=caret_line))
        } else {
            Box::new((0..=caret_line).rev().chain((caret_line..n_lines).rev()))
        };
        for (k, l) in order.enumerate().skip(from_k) {
            // On the caret's own line (first visit) only words after
            // (before) the selection; the wrapped second visit takes all.
            let first_visit = k == 0;
            let (line_start, content_end) = {
                let rope = self.editor().document().rope();
                let line_start = rope.line_to_char(l);
                let content_end = (rope.line(l).len_chars() > LONG_LINE)
                    .then(|| text3_core::selection::line_content_end(rope, l))
                    .filter(|&end| end - line_start > LONG_LINE);
                (line_start, content_end)
            };
            // The whole line (`None`), or the blocks of a long one; on the
            // caret's line first, those from the caret's on (a word after
            // the caret is in its block or, cut there, the one before).
            let units: Box<dyn Iterator<Item = Option<usize>>> = match content_end {
                None => Box::new(std::iter::once(None)),
                Some(end) => {
                    let n = (end - line_start).div_ceil(BLOCK);
                    let block_of = |c: usize| (c.saturating_sub(line_start) / BLOCK).min(n);
                    let (mut a, mut b) = match (first_visit, forward) {
                        (true, true) => (block_of(caret.end).saturating_sub(1), n),
                        (true, false) => (0, (block_of(caret.start) + 1).min(n)),
                        _ => (0, n),
                    };
                    // Resumed: from the block not read yet.
                    if let (true, Some(fb)) = (k == from_k, from_block) {
                        if forward {
                            a = a.max(fb);
                        } else {
                            b = b.min(fb + 1);
                        }
                    }
                    if forward {
                        Box::new((a..b).map(Some))
                    } else {
                        Box::new((a..b).rev().map(Some))
                    }
                }
            };
            for unit in units {
                // Out of time: say so and remember where (at least one line
                // or block a press, so pressing again goes on).
                if read_any && Instant::now() > deadline + self.spell.waited {
                    self.spell.next_resume = Some(NextResume {
                        id,
                        rev,
                        forward,
                        caret,
                        k,
                        block: unit,
                    });
                    self.spell_search_paused(ctx, forward);
                    return;
                }
                read_any = true;
                let (start, text) = {
                    let rope = self.editor().document().rope();
                    match (unit, content_end) {
                        (Some(b), Some(end)) => match block_text(rope, b, line_start, end) {
                            Some(t) => t,
                            None => continue,
                        },
                        _ => (
                            line_start,
                            rope.line(l)
                                .chars()
                                .filter(|c| *c != '\n' && *c != '\r')
                                .collect(),
                        ),
                    }
                };
                #[cfg(test)]
                {
                    self.spell.next_units_read += 1;
                }
                // A long line's inline Markdown parts, a block at a time.
                let inline = if markdown && unit.is_some() {
                    let rope = self.editor().document().rope();
                    block_inline_skips(rope, line_start, start, &text)
                } else {
                    Vec::new()
                };
                let chars: Vec<char> = text.chars().collect();
                let mut words: Vec<Range<usize>> = spell::words(&text);
                if !forward {
                    words.reverse();
                }
                for r in words {
                    let abs = start + r.start..start + r.end;
                    if first_visit
                        && ((forward && abs.start < caret.end)
                            || (!forward && abs.end > caret.start))
                    {
                        continue;
                    }
                    if spell::skipped(&inline, &r) {
                        continue;
                    }
                    let b = l / MD_STEP;
                    if md_block.as_ref().is_none_or(|(at, _)| *at != b) {
                        let skips = self.md_skips(id, b * MD_STEP..(b + 1) * MD_STEP, None, false);
                        md_block = Some((b, skips.unwrap_or_default()));
                    }
                    if md_block
                        .as_ref()
                        .is_some_and(|(_, skips)| spell::skipped(skips, &abs))
                    {
                        continue;
                    }
                    let word: String = chars[r].iter().collect();
                    if self.spell_ok(id, &word, None) == Some(false) {
                        self.show_misspelling(id, abs, word);
                        return;
                    }
                }
            }
        }
        self.status = Some((self.t("spell-no-errors", &[]), false));
    }

    /// Say that the search stopped at its time limit and how to go on.
    fn spell_search_paused(&mut self, ctx: &egui::Context, forward: bool) {
        let action = if forward {
            MenuAction::NextSpellingError
        } else {
            MenuAction::PrevSpellingError
        };
        let msg = match action.shortcut(&self.settings.keymap) {
            Some(k) => self.t(
                "spell-search-paused",
                &[("shortcut", ctx.format_shortcut(&k).into())],
            ),
            None => {
                let command = self.t(action.label_id(), &[]);
                self.t(
                    "spell-search-paused-no-shortcut",
                    &[("command", command.trim_end_matches('…').to_owned().into())],
                )
            }
        };
        self.status = Some((msg, false));
    }

    /// Select the misspelled `word` at `range`, show it and read it out
    /// with its suggestions.
    fn show_misspelling(&mut self, id: TabId, range: Range<usize>, word: String) {
        let mut sugg = self.spell_suggest(id, &range, &word);
        self.editor_mut().select(range);
        self.active_view(id).reveal();
        sugg.truncate(3);
        let msg = if sugg.is_empty() {
            self.t("spell-misspelled-no-suggestions", &[("word", word.into())])
        } else {
            self.t(
                "spell-misspelled",
                &[
                    ("word", word.into()),
                    ("suggestions", sugg.join(", ").into()),
                ],
            )
        };
        self.status = Some((msg, false));
    }

    fn toggle_spelling_message(&mut self) {
        let msg = if cfg!(windows) {
            self.t("spell-needs-windows-language", &[])
        } else if cfg!(target_os = "macos") {
            self.t("spell-unavailable", &[])
        } else {
            self.t("spell-needs-dictionary", &[])
        };
        self.status = Some((msg, true));
    }
}

#[cfg(test)]
impl Shell {
    /// Use `engine` for `lang` (tests).
    pub(super) fn set_spell_engine(&mut self, lang: &str, engine: Box<dyn Engine + Send>) {
        self.settings.spelling_language = Some(lang.to_owned());
        self.spell_engine_changed();
        self.spell.engine = Some((lang.to_owned(), engine));
    }

    /// Engine time per frame instead of `BUDGET` (tests, #503).
    #[cfg(test)]
    pub(super) fn set_spell_budget(&mut self, budget: Duration) {
        self.spell.budget = Some(budget);
    }

    /// Lines `spell_view` has read and checked so far (tests).
    pub(super) fn spell_lines_read(&self) -> usize {
        self.spell.lines_read
    }

    /// Every misspelling kept, for every tab (tests).
    pub(super) fn spell_found(&self) -> Vec<Range<usize>> {
        self.spell
            .lines
            .iter()
            .flat_map(|m| m.by_line.values().chain(m.by_part.values()))
            .flatten()
            .cloned()
            .collect()
    }

    /// Results kept (entries, misspelled ranges, approximate bytes), for
    /// every tab (tests and benches).
    pub(super) fn spell_kept(&self) -> (usize, usize, usize) {
        let (mut entries, mut ranges) = (0, 0);
        for m in &self.spell.lines {
            entries += m.by_line.len() + m.by_part.len();
            ranges += m
                .by_line
                .values()
                .chain(m.by_part.values())
                .map(Vec::len)
                .sum::<usize>();
        }
        // A key and a Vec header per entry (hash map overhead aside), and
        // a char range per misspelling.
        let bytes = entries * (16 + 24) + ranges * 16;
        (entries, ranges, bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use text3_app::settings::Settings;
    use text3_app::workspace::Workspace;
    use text3_i18n::Localizer;

    /// Knows a fixed word list.
    pub(super) struct Words(pub Vec<&'static str>);
    impl Engine for Words {
        fn check(&mut self, w: &str) -> bool {
            self.0.iter().any(|x| x.eq_ignore_ascii_case(w))
        }
        fn suggest(&mut self, _w: &str) -> Vec<String> {
            vec!["wrong".into()]
        }
    }

    fn shell(text: &str) -> Shell {
        let mut s = Shell::new(
            Workspace::new(None),
            Localizer::new(&["en-US"]).unwrap(),
            Vec::new(),
            0,
            None,
            Settings::default(),
            None,
        );
        s.editor_mut().replace_range(0..0, text);
        s.editor_mut().select(0..0);
        s.set_spell_engine("en_US", Box::new(Words(vec!["this", "is", "text", "more"])));
        // No frame runs out of engine time here, however busy the machine
        // (#503); `the_engine_time_runs_out_and_the_next_frames_go_on` keeps it.
        s.spell.budget = Some(Duration::from_secs(24 * 3600));
        s
    }

    /// A shell with no engine yet, set to a language no system has (so a
    /// started load fails harmlessly instead of reading a dictionary), and
    /// a context past its first pass.
    fn unloaded() -> (Shell, egui::Context) {
        let settings = Settings {
            spelling_language: Some("zz_ZZ".into()),
            ..Settings::default()
        };
        let s = Shell::new(
            Workspace::new(None),
            Localizer::new(&["en-US"]).unwrap(),
            Vec::new(),
            0,
            None,
            settings,
            None,
        );
        let ctx = egui::Context::default();
        ctx.run_ui(egui::RawInput::default(), |_| {})
            .textures_delta
            .clear();
        (s, ctx)
    }

    fn engine_requested(s: &Shell) -> bool {
        s.spell.engine.is_some() || s.spell.loading.is_some() || s.spell.failed.is_some()
    }

    /// `spell_view_drawn` of lines 0..3 again until a call is complete (the
    /// engine time per frame runs out sooner in debug builds).
    fn settled(
        s: &mut Shell,
        ctx: &egui::Context,
        id: TabId,
        parts: &[Range<usize>],
    ) -> (Vec<Range<usize>>, Option<SpellMenu>) {
        for _ in 0..50 {
            let read = s.spell_lines_read();
            let out = s.spell_view_drawn(ctx, id, 0..3, parts);
            if s.spell_lines_read() == read {
                return out;
            }
        }
        panic!("spelling not done in 50 calls");
    }

    #[test]
    fn long_lines_are_checked_only_where_drawn() {
        // #493: a line longer than LONG_LINE is read only around its drawn
        // parts; shorter lines as before.
        let mut long = "this is text ".repeat(400);
        long.insert_str(4004, "badd ");
        long.insert_str(1001, "wrongg ");
        let text = format!("this iz text\n{long}\nmore");
        let mut s = shell(&text);
        let ctx = egui::Context::default();
        let id = s.ws.active().id;
        let l1 = "this iz text\n".len();
        let at = |w: &str| {
            let i = l1 + long.find(w).unwrap();
            i..i + w.len()
        };
        let iz = 5..7;
        // Nothing of the long line drawn: only the short lines.
        let (bad, _) = s.spell_view_drawn(&ctx, id, 0..3, &[]);
        assert_eq!(bad, vec![iz.clone()]);
        // A part whose edge cuts "wrongg": the whole word counts.
        let w = at("wrongg");
        let part = w.start + 3..w.start + 200;
        let (bad, _) = settled(&mut s, &ctx, id, &[part]);
        assert_eq!(bad, vec![iz.clone(), w.clone()]);
        // The whole line drawn (wrapped rows): both.
        let all = l1..l1 + long.len();
        let (bad, _) = settled(&mut s, &ctx, id, &[all]);
        assert_eq!(bad, vec![iz, w, at("badd")]);
        // The parts' results are kept: drawing them again reads nothing.
        let read = s.spell_lines_read();
        let again = l1..l1 + long.len();
        s.spell_view_drawn(&ctx, id, 0..3, &[again]);
        assert_eq!(s.spell_lines_read(), read);
    }

    #[test]
    fn long_lines_with_other_scripts_and_crlf_are_checked_in_blocks() {
        // Char offsets, not bytes: the words before are not ASCII; the
        // line ends in CRLF; blocks meet inside words and the results stay
        // whole words.
        let mut long = String::new();
        let mut n = 0;
        while long.chars().count() < 6000 {
            long.push_str(if n % 3 == 0 {
                "this é is text "
            } else {
                "ändå is text "
            });
            n += 1;
        }
        let bad_at = long.chars().count();
        long.push_str("wrongé ");
        while long.chars().count() < 9000 {
            long.push_str("this is text ");
        }
        let text = format!("this\r\n{long}\r\nmore");
        let mut s = shell(&text);
        s.set_spell_engine(
            "en_US",
            Box::new(Words(vec!["this", "is", "text", "more", "é"])),
        );
        let ctx = egui::Context::default();
        let id = s.ws.active().id;
        let l1 = "this\r\n".chars().count();
        let whole = l1..l1 + long.chars().count();
        let (bad, _) = settled(&mut s, &ctx, id, &[whole]);
        let wrong = l1 + bad_at..l1 + bad_at + "wrongé".chars().count();
        let andas: Vec<_> = bad.iter().filter(|r| r.end - r.start == 4).collect();
        assert!(bad.contains(&wrong), "{bad:?}");
        // Every "ändå" once, nothing else but "wrongé".
        assert_eq!(andas.len() + 1, bad.len());
        assert_eq!(andas.len(), (0..n).filter(|i| i % 3 != 0).count());
        let rope = s.editor().document().rope().clone();
        for r in &bad {
            let w: String = rope.slice(r.clone()).into();
            assert!(w == "ändå" || w == "wrongé", "{w:?} at {r:?}");
        }
        // A part starting inside "wrongé" finds the whole word.
        let inside = wrong.start + 2..wrong.start + 3;
        let (bad, _) = s.spell_view_drawn(&ctx, id, 0..3, &[inside]);
        assert!(bad.contains(&wrong), "{bad:?}");
    }

    #[test]
    fn every_token_of_a_long_line_is_read_by_exactly_one_block() {
        // #498 review: lines ending just past a block edge, non-ASCII
        // tokens and CRLF; tokens ending at, crossing and starting on
        // block edges.
        let tokens = ["ab", "ändå", "zzzzzzzzzzzz", "é", "word"];
        for (base, shift) in (0..13).flat_map(|s| [(3 * BLOCK, s), (4 * BLOCK + 512, s)]) {
            for extra in 0..40 {
                // A first token of `shift` chars moves the others across
                // the block edges.
                let mut line = "q".repeat(shift);
                let mut i = 0;
                while line.chars().count() < base + extra {
                    if !line.is_empty() {
                        line.push(' ');
                    }
                    line.push_str(tokens[i % tokens.len()]);
                    i += 1;
                }
                let line: String = line.chars().take(base + extra).collect();
                let line = line.trim_end().to_owned();
                let text = format!("x\r\n{line}\r\nend");
                let rope = ropey::Rope::from_str(&text);
                let line_start = rope.line_to_char(1);
                let content_end = text3_core::selection::line_content_end(&rope, 1);
                assert_eq!(content_end - line_start, line.chars().count());
                let mut want = Vec::new();
                let mut at = line_start;
                for t in line.split(' ') {
                    if !t.is_empty() {
                        want.push((at, t.to_owned()));
                    }
                    at += t.chars().count() + 1;
                }
                let mut got = Vec::new();
                for k in 0..=(content_end - line_start) / BLOCK {
                    let Some((start, text)) = block_text(&rope, k, line_start, content_end) else {
                        continue;
                    };
                    let mut at = start;
                    for t in text.split(' ') {
                        if !t.is_empty() {
                            got.push((at, t.to_owned()));
                        }
                        at += t.chars().count() + 1;
                    }
                }
                assert_eq!(got, want, "length {}", line.chars().count());
            }
        }
    }

    #[test]
    fn a_long_line_keeps_a_bounded_number_of_results() {
        // Scrolling a long line a char at a time draws a new part each
        // frame; results are kept per block, not per part.
        let long = "this is text ".repeat(800);
        let text = format!("x\n{long}\nmore");
        let mut s = shell(&text);
        let ctx = egui::Context::default();
        let id = s.ws.active().id;
        for i in 0..3000 {
            let a = 2 + i * 3;
            let part = a..a + 400;
            s.spell_view_drawn(&ctx, id, 0..3, &[part]);
        }
        let blocks = long.len().div_ceil(BLOCK);
        let (entries, _, _) = s.spell_kept();
        assert!(
            entries <= 2 + blocks,
            "{entries} results kept for {blocks} blocks"
        );
        // Once checked, every block's result is reused: drawing the whole
        // line again reads nothing.
        let whole = 2..2 + long.len();
        settled(&mut s, &ctx, id, std::slice::from_ref(&whole));
        let read = s.spell_lines_read();
        s.spell_view_drawn(&ctx, id, 0..3, &[whole]);
        assert_eq!(s.spell_lines_read(), read);
    }

    #[test]
    fn an_empty_window_loads_no_engine_until_a_word_is_typed() {
        let (mut s, ctx) = unloaded();
        let id = s.ws.active().id;
        assert!(s.spell_enabled(id), "untitled tabs are checked");
        s.spell_view(&ctx, id, 0..60);
        assert!(!engine_requested(&s));
        assert!(s.spell.langs.is_none(), "languages asked of the system");
        // Spaces and digits are no words either.
        s.editor_mut().replace_range(0..0, "  42\n");
        s.spell_view(&ctx, id, 0..60);
        assert!(!engine_requested(&s));
        // The first word starts the load.
        s.editor_mut().replace_range(0..0, "Hello");
        s.spell_view(&ctx, id, 0..60);
        assert!(engine_requested(&s));
    }

    #[test]
    fn a_code_file_loads_no_engine_and_a_text_file_does() {
        let dir = tempfile::tempdir().unwrap();
        let code = dir.path().join("main.rs");
        std::fs::write(&code, "fn main() { println!(\"hello wrold\"); }\n").unwrap();
        let (mut s, ctx) = unloaded();
        s.open(&code);
        let id = s.ws.active().id;
        s.spell_view(&ctx, id, 0..60);
        assert!(!engine_requested(&s));
        let prose = dir.path().join("notes.txt");
        std::fs::write(&prose, "Some words to check.\n").unwrap();
        s.open(&prose);
        let id = s.ws.active().id;
        s.spell_view(&ctx, id, 0..60);
        assert!(engine_requested(&s));
    }

    /// Where the system's checker is made on the main thread, a frame with
    /// a key press does not make it; the next quiet frame does.
    #[cfg(any(target_os = "macos", windows))]
    #[test]
    fn the_system_checker_waits_for_a_frame_without_typing() {
        let (mut s, ctx) = unloaded();
        let id = s.ws.active().id;
        s.editor_mut().replace_range(0..0, "Hello ");
        let typed = egui::RawInput {
            events: vec![egui::Event::Text(" ".into())],
            ..Default::default()
        };
        ctx.run_ui(typed, |ui| {
            s.spell_view(ui.ctx(), id, 0..60);
        })
        .textures_delta
        .clear();
        assert!(!engine_requested(&s));
        ctx.run_ui(egui::RawInput::default(), |ui| {
            s.spell_view(ui.ctx(), id, 0..60);
        })
        .textures_delta
        .clear();
        assert!(engine_requested(&s));
    }

    /// The same after a failure for another language: switched to a
    /// language that loads, the first word typed does not make its
    /// checker in the key-press frame.
    #[cfg(any(target_os = "macos", windows))]
    #[test]
    fn the_system_checker_waits_for_typing_after_another_language_failed() {
        let (mut s, ctx) = unloaded();
        s.spell.failed = Some(("zz_YY".into(), "no dictionary".into()));
        let id = s.ws.active().id;
        s.editor_mut().replace_range(0..0, "Hello ");
        let typed = egui::RawInput {
            events: vec![egui::Event::Text(" ".into())],
            ..Default::default()
        };
        ctx.run_ui(typed, |ui| {
            s.spell_view(ui.ctx(), id, 0..60);
        })
        .textures_delta
        .clear();
        assert!(s.spell.engine.is_none() && s.spell.loading.is_none());
        assert_eq!(
            s.spell.failed.as_ref().map(|(l, _)| l.as_str()),
            Some("zz_YY"),
            "the checker was made in a key-press frame"
        );
        ctx.run_ui(egui::RawInput::default(), |ui| {
            s.spell_view(ui.ctx(), id, 0..60);
        })
        .textures_delta
        .clear();
        assert!(
            s.spell.engine.is_some() || s.spell.failed.as_ref().is_some_and(|(l, _)| l == "zz_ZZ")
        );
    }

    #[test]
    fn markdown_code_alone_loads_no_engine() {
        let dir = tempfile::tempdir().unwrap();
        let md = dir.path().join("a.md");
        std::fs::write(&md, "```\nfn main() {}\n```\n").unwrap();
        let (mut s, ctx) = unloaded();
        s.open(&md);
        let id = s.ws.active().id;
        s.spell_view(&ctx, id, 0..60);
        assert!(!engine_requested(&s));
    }

    #[test]
    fn misspellings_next_error_and_ignore() {
        let ctx = egui::Context::default();
        let mut s = shell("This is wrnog text\nmore `cdoe`\n");
        let id = s.ws.active().id;
        assert!(s.spell_enabled(id), "untitled tabs are checked");
        let (bad, _) = s.spell_view(&ctx, id, 0..2);
        // An untitled tab is not Markdown, so "cdoe" in backticks counts.
        assert_eq!(bad, [8..13, 25..29]);
        s.next_spelling_error(&ctx, true);
        assert_eq!(s.editor().selections().primary().range(), 8..13);
        assert_eq!(
            s.status.as_ref().unwrap().0,
            "Misspelled: wrnog. Suggestions: wrong."
        );
        s.spell_action(id, SpellAction::Ignore("wrnog".into()));
        let (bad, _) = s.spell_view(&ctx, id, 0..2);
        assert_eq!(bad, vec![25..29]);
        s.toggle_spelling(&ctx);
        assert!(!s.spell_enabled(id));
        assert!(s.spell_view(&ctx, id, 0..2).0.is_empty());
    }

    #[test]
    fn add_to_damaged_dictionary_reports_preserved_words() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("dictionary.txt");
        let original = b"saved\n\xffanother\n";
        std::fs::write(&path, original).unwrap();
        let mut s = shell("");
        s.settings_dir = Some(dir.path().to_owned());
        let id = s.ws.active().id;
        s.spell_action(id, SpellAction::Add("new".into()));
        let (message, is_error) = s.status.as_ref().unwrap();
        assert!(*is_error);
        assert!(message.contains("Saved words are unchanged"), "{message}");
        assert!(message.contains("Check the personal dictionary file"));
        assert_eq!(std::fs::read(path).unwrap(), original);
    }

    /// A frame without an edit reads only the lines that came into view;
    /// an edit or Ignore makes it read them again (#311).
    #[test]
    fn only_lines_new_in_view_are_read_again() {
        let ctx = egui::Context::default();
        let text: String = (0..200).map(|n| format!("this is wrnog {n}\n")).collect();
        let mut s = shell(&text);
        let id = s.ws.active().id;
        let line = |n: usize| {
            (0..n)
                .map(|k| format!("this is wrnog {k}\n").len())
                .sum::<usize>()
        };
        let (bad, _) = s.spell_view(&ctx, id, 0..40);
        assert_eq!(s.spell.lines_read, 40 + MARGIN);
        assert_eq!(bad.len(), 40 + MARGIN);
        assert_eq!(bad[1], line(1) + 8..line(1) + 13);
        // The same lines again (a second pass, a pointer move): none read.
        let (again, _) = s.spell_view(&ctx, id, 0..40);
        assert_eq!(again, bad);
        assert_eq!(s.spell.lines_read, 40 + MARGIN);
        // Page Down: only the lines below the old margin.
        let (paged, _) = s.spell_view(&ctx, id, 39..79);
        assert_eq!(s.spell.lines_read, 79 + MARGIN);
        assert_eq!(paged.len(), 40 + 2 * MARGIN);
        assert_eq!(paged[0], line(19) + 8..line(19) + 13);
        // An edit moves every range: all lines in view are read again.
        s.editor_mut().replace_range(0..0, "x");
        let (edited, _) = s.spell_view(&ctx, id, 39..79);
        assert_eq!(s.spell.lines_read, 79 + MARGIN + 40 + 2 * MARGIN);
        assert_eq!(edited[0], line(19) + 9..line(19) + 14);
        s.spell_action(id, SpellAction::Ignore("wrnog".into()));
        assert!(s.spell_view(&ctx, id, 39..79).0.is_empty());
    }

    /// A Markdown document of `n` lines with a fenced block (its words
    /// not prose) every 50 lines, front matter and `ending` line breaks.
    fn long_markdown(n: usize, ending: &str) -> String {
        let mut text = format!("---{ending}title: Tset{ending}---{ending}");
        for l in 3..n {
            let line = match l % 50 {
                10 => "```rust".to_owned(),
                11 => format!("fn cdoe_{l}() {{}} wrnog"),
                12 => "```".to_owned(),
                _ => format!("Line {l} has `cdoe` and wrnog [lnik](http://x/{l})"),
            };
            text.push_str(&line);
            text.push_str(ending);
        }
        text
    }

    /// `md_skips` of `lines`, and the same read from the document's start.
    fn skips_both_ways(
        s: &mut Shell,
        lines: Range<usize>,
    ) -> (Vec<Range<usize>>, Vec<Range<usize>>) {
        let id = s.ws.active().id;
        let kept = s.md_skips(id, lines.clone(), None, true).unwrap();
        let rope = s.editor().document().rope();
        let start = rope.line_to_char(lines.start);
        let end = rope.line_to_char(lines.end.min(rope.len_lines()));
        let full = spell::markdown_skips(rope, lines.end)
            .into_iter()
            .filter(|r| r.start >= start && r.start < end.max(start + 1))
            .collect();
        (kept, full)
    }

    /// The kept Markdown states give the same non-prose parts as reading
    /// from the start, after edits above, inside and below them that
    /// open and close fences and join or split CR LF line breaks (#519).
    #[test]
    fn kept_markdown_states_follow_edits() {
        for ending in ["\n", "\r\n"] {
            let dir = tempfile::tempdir().unwrap();
            let md = dir.path().join("long.md");
            std::fs::write(&md, long_markdown(3000, ending)).unwrap();
            let (mut s, _ctx) = unloaded();
            s.open(&md);
            let check = |s: &mut Shell, what: &str| {
                for lines in [0..60, 500..530, 1020..1030, 2940..3001] {
                    let (kept, full) = skips_both_ways(s, lines.clone());
                    assert!(!full.is_empty(), "{what} {lines:?}");
                    assert_eq!(kept, full, "{what} {lines:?} {ending:?}");
                }
            };
            check(&mut s, "opened");
            let at = |s: &Shell, l: usize| s.editor().document().rope().line_to_char(l);
            // A fence opened at line 1000 (never closed after it: every
            // later fence turns around), then removed again.
            let p = at(&s, 1000);
            s.editor_mut().replace_range(p..p, &format!("~~~{ending}"));
            check(&mut s, "fence opened");
            let p = at(&s, 1000);
            s.editor_mut().replace_range(p..p + 3 + ending.len(), "");
            check(&mut s, "fence removed");
            // A fence line's break removed at a kept state's line, and put
            // back (a CR LF split into CR and LF and joined again).
            let p = at(&s, 1024) - 1;
            s.editor_mut().replace_range(p..p + 1, "");
            check(&mut s, "break removed");
            s.editor_mut().replace_range(p..p, "\n");
            check(&mut s, "break put back");
            // Front matter closed late: a line above everything.
            s.editor_mut().replace_range(0..0, &format!("---{ending}"));
            check(&mut s, "front matter");
            s.editor_mut().execute(text3_app::Command::Undo);
            check(&mut s, "undo");
        }
    }

    /// `long_markdown(n)` opened in a shell with an engine that knows the
    /// prose words but "wrnog", with no time limits.
    fn markdown_shell(n: usize) -> (Shell, egui::Context, tempfile::TempDir) {
        let dir = tempfile::tempdir().unwrap();
        let md = dir.path().join("long.md");
        std::fs::write(&md, long_markdown(n, "\n")).unwrap();
        let (mut s, ctx) = unloaded();
        s.open(&md);
        s.set_spell_engine("en_US", Box::new(Words(vec!["line", "has", "and", "lnik"])));
        s.spell.budget = Some(Duration::from_secs(24 * 3600));
        (s, ctx, dir)
    }

    /// While the lines above are read again after an edit far above (or
    /// typing in another pane at the top), the view keeps its underlines,
    /// moved through the edit, instead of showing none for a few frames
    /// (#519 review).
    #[test]
    fn underlines_stay_while_the_lines_above_are_read_again() {
        let (mut s, ctx, _dir) = markdown_shell(20_000);
        let id = s.ws.active().id;
        let view = 19_900..19_940;
        let (before, _) = s.spell_view(&ctx, id, view.clone());
        assert!(before.len() > 30, "{} underlines", before.len());
        // Out of time at once: the lines above take many frames now.
        s.spell.md_budget = Some(Duration::ZERO);
        s.editor_mut().replace_range(0..0, "xy");
        let (during, _) = s.spell_view(&ctx, id, view.clone());
        let moved: Vec<_> = before.iter().map(|r| r.start + 2..r.end + 2).collect();
        assert_eq!(during, moved, "underlines while reading");
        assert!(s.md_skips(id, 0..1, None, false).is_some());
        assert!(
            s.spell.md_states[&id].at.len() < 19_900 / MD_STEP,
            "still reading"
        );
        // Read through: the same underlines, now checked again.
        s.spell.md_budget = None;
        let (after, _) = s.spell_view(&ctx, id, view);
        assert_eq!(after, moved);
    }

    /// The parts kept for each pane's view stay when another pane or Next
    /// Spelling Error reads other lines (#519 review).
    #[test]
    fn kept_parts_of_each_pane_outlive_other_reads() {
        let (mut s, ctx, _dir) = markdown_shell(3000);
        let id = s.ws.active().id;
        let (top, bottom) = (0..60, 2900..2960);
        s.md_skips(id, top.clone(), None, true).unwrap();
        s.md_skips(id, bottom.clone(), None, true).unwrap();
        // No misspelling: the search reads every block of lines.
        let all = vec!["line", "has", "and", "lnik", "wrnog"];
        s.set_spell_engine("en_US", Box::new(Words(all)));
        s.next_spelling_error(&ctx, true);
        assert_eq!(s.status.as_ref().unwrap().0, s.t("spell-no-errors", &[]));
        let read = s.spell.md_lines_read;
        s.md_skips(id, top, None, true).unwrap();
        s.md_skips(id, bottom, None, true).unwrap();
        assert_eq!(s.spell.md_lines_read, read, "both views read again");
    }

    /// Far down a Markdown document of code only, no engine is loaded
    /// while the lines above are read, nor after (#325); with prose there,
    /// it is once they are read (#519 review).
    #[test]
    fn far_down_markdown_code_loads_no_engine_while_reading() {
        let dir = tempfile::tempdir().unwrap();
        for (name, code) in [("code.md", true), ("prose.md", false)] {
            let mut text = String::new();
            for l in 0..20_000 {
                let line = if code && l % 3 != 1 {
                    "```".to_owned()
                } else if code {
                    format!("let words_{l} = here;")
                } else {
                    format!("Some words on line {l}.")
                };
                text.push_str(&line);
                text.push('\n');
            }
            // Code: fences open and close around each code line.
            let md = dir.path().join(name);
            std::fs::write(&md, text).unwrap();
            let (mut s, ctx) = unloaded();
            s.open(&md);
            let id = s.ws.active().id;
            s.spell.md_budget = Some(Duration::ZERO);
            for _ in 0..19_900 / MD_STEP + 2 {
                s.spell_view(&ctx, id, 19_900..19_940);
                if !code && s.spell.md_states[&id].at.len() <= 19_900 / MD_STEP {
                    assert!(!engine_requested(&s), "{name}: loaded while reading");
                }
            }
            assert_eq!(engine_requested(&s), !code, "{name}");
        }
    }

    /// Closing a tab drops what spell check kept for it.
    #[test]
    fn closing_a_tab_forgets_its_markdown_states() {
        let (mut s, ctx, _dir) = markdown_shell(2000);
        let id = s.ws.active().id;
        s.spell_view(&ctx, id, 1900..1940);
        assert!(s.spell.md_states.contains_key(&id));
        assert!(s.spell.shown.iter().any(|(t, ..)| *t == id));
        s.proceed(super::super::Then::CloseTab(id), &ctx);
        assert!(!s.spell.md_states.contains_key(&id));
        assert!(!s.spell.shown.iter().any(|(t, ..)| *t == id));
    }

    /// Typing far down a long Markdown document reads the lines near the
    /// edit, not every line above it (#519: 24 ms a keystroke at 1 MiB,
    /// 230 ms at 10 MiB). A first look far down reads the starts of the
    /// lines above once, a step at a time when out of time.
    #[test]
    fn far_down_a_markdown_document_reads_only_near_lines() {
        let dir = tempfile::tempdir().unwrap();
        let md = dir.path().join("long.md");
        std::fs::write(&md, long_markdown(20_000, "\n")).unwrap();
        let (mut s, _ctx) = unloaded();
        s.open(&md);
        let id = s.ws.active().id;
        let view = 19_900..19_960;
        // Out of time at once: one step of the lines above per call.
        let past = Some(Instant::now());
        let mut calls = 0;
        while s.md_skips(id, view.clone(), past, true).is_none() {
            calls += 1;
            assert_eq!(s.spell.md_lines_read, calls * MD_STEP);
        }
        assert_eq!(calls, 19_900 / MD_STEP - 1);
        // In view: no more than a step above the view.
        let read = s.spell.md_lines_read;
        s.md_skips(id, view.clone(), past, true).unwrap();
        assert!(s.spell.md_lines_read - read <= MD_STEP + view.len());
        // Typing at the end of the view.
        let p = s.editor().document().rope().line_to_char(19_950);
        for c in ["a", "b", "c"] {
            s.editor_mut().replace_range(p..p, c);
            let read = s.spell.md_lines_read;
            s.md_skips(id, view.clone(), past, true).unwrap();
            assert!(
                s.spell.md_lines_read - read <= 2 * MD_STEP + view.len(),
                "{} lines read for a keystroke",
                s.spell.md_lines_read - read
            );
        }
        let (kept, full) = skips_both_ways(&mut s, view);
        assert_eq!(kept, full);
    }

    /// Counts the words it is asked about.
    struct Counting(std::sync::Arc<std::sync::Mutex<Vec<String>>>);
    impl Engine for Counting {
        fn check(&mut self, w: &str) -> bool {
            self.0.lock().unwrap().push(w.to_string());
            true
        }
        fn suggest(&mut self, _w: &str) -> Vec<String> {
            Vec::new()
        }
    }

    #[test]
    fn the_word_being_typed_is_not_checked() {
        let ctx = egui::Context::default();
        let mut s = shell("line one\n");
        let asked = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        s.set_spell_engine("en_US", Box::new(Counting(asked.clone())));
        let id = s.ws.active().id;
        s.spell_view(&ctx, id, 0..1);
        asked.lock().unwrap().clear();
        // Typing "m" at the start makes a new word, "mline".
        s.editor_mut().replace_range(0..0, "m");
        s.editor_mut().select(1..1);
        s.spell_view(&ctx, id, 0..1);
        assert!(
            asked.lock().unwrap().iter().all(|w| w != "mline"),
            "checked while typing: {:?}",
            asked.lock().unwrap()
        );
        // Once the caret leaves without editing, the word is checked.
        s.editor_mut().select(9..9);
        s.spell_view(&ctx, id, 0..1);
        assert!(asked.lock().unwrap().iter().any(|w| w == "mline"));
    }

    /// Takes 2 ms per word and knows none.
    struct Slow;
    impl Engine for Slow {
        fn check(&mut self, _w: &str) -> bool {
            std::thread::sleep(Duration::from_millis(2));
            false
        }
        fn suggest(&mut self, _w: &str) -> Vec<String> {
            Vec::new()
        }
    }

    /// A frame checks words only for its engine time; it asks for another
    /// frame, which goes on with the rest.
    #[test]
    fn the_engine_time_runs_out_and_the_next_frames_go_on() {
        let ctx = egui::Context::default();
        ctx.run_ui(egui::RawInput::default(), |_| {})
            .textures_delta
            .clear();
        let mut s = shell("one two three four\n");
        s.set_spell_engine("en_US", Box::new(Slow));
        s.spell.budget = Some(Duration::from_millis(1));
        let id = s.ws.active().id;
        let mut bad = Vec::new();
        let out = ctx.run_ui(egui::RawInput::default(), |ui| {
            bad = s.spell_view(ui.ctx(), id, 0..1).0;
        });
        // At most the first word fits in 1 ms of 2 ms words.
        assert!(bad.len() <= 1, "{bad:?}");
        assert!(
            out.viewport_output
                .values()
                .any(|v| v.repaint_delay.is_zero()),
            "no frame asked for the rest"
        );
        s.spell.budget = Some(Duration::from_secs(24 * 3600));
        let (bad, _) = s.spell_view(&ctx, id, 0..1);
        assert_eq!(bad, [0..3, 4..7, 8..13, 14..18]);
    }

    /// An English interface and the system languages `user`, with fake
    /// dictionaries for English and Finnish (#1087).
    fn automatic(text: &str, user: &[&str]) -> (Shell, egui::Context) {
        let (mut s, ctx) = unloaded();
        s.settings.spelling_language = None;
        s.spell.budget = Some(Duration::from_secs(24 * 3600));
        s.spell.system_langs = Some(vec!["en_US".into(), "fi_FI".into()]);
        s.spell.user_locales = user.iter().map(|l| l.to_string()).collect();
        let en = vec!["this", "is", "text", "near", "house"];
        let fi = vec!["tämä", "on", "teksti", "talo", "vieressä"];
        s.spell.fakes = [("en_US", en), ("fi_FI", fi)]
            .map(|(l, w)| (l.to_owned(), Some(w)))
            .into();
        s.editor_mut().replace_range(0..0, text);
        s.editor_mut().select(0..0);
        (s, ctx)
    }

    fn wrong(s: &mut Shell, ctx: &egui::Context) -> Vec<String> {
        let id = s.ws.active().id;
        let (marks, _) = settled(s, ctx, id, &[]);
        let rope = s.editor().document().rope().clone();
        marks
            .into_iter()
            .map(|r| rope.slice(r).to_string())
            .collect()
    }

    #[test]
    fn words_of_every_language_of_the_user_are_right() {
        let text = "this is text\ntämä on teksti\nwrold talp";
        let (mut s, ctx) = automatic(text, &["fi-FI", "en-US"]);
        assert_eq!(wrong(&mut s, &ctx), ["wrold", "talp"]);
        assert_eq!(s.spell.made, ["en_US", "fi_FI"]);
        // Next Spelling Error goes by the same.
        s.next_spelling_error(&ctx, true);
        assert_eq!(s.editor().selections().primary().range(), 28..33);
    }

    #[test]
    fn another_language_is_loaded_only_for_a_word_wrong_in_the_first() {
        let (mut s, ctx) = automatic("this is text", &["fi-FI"]);
        assert!(wrong(&mut s, &ctx).is_empty());
        assert_eq!(s.spell.made, ["en_US"]);
    }

    #[test]
    fn a_language_chosen_in_settings_is_the_only_one() {
        let (mut s, ctx) = automatic("this teksti", &["fi-FI"]);
        assert!(wrong(&mut s, &ctx).is_empty());
        // What Finnish accepted is not remembered as right.
        s.settings.spelling_language = Some("en_US".into());
        assert_eq!(wrong(&mut s, &ctx), ["teksti"]);
        s.settings.spelling_language = None;
        assert!(wrong(&mut s, &ctx).is_empty());
    }

    #[test]
    fn a_language_without_an_engine_is_passed_over() {
        for broken in ["en_US", "fi_FI"] {
            let (mut s, ctx) = automatic("this teksti", &["fi-FI"]);
            s.spell.fakes.insert(broken.into(), None);
            let id = s.ws.active().id;
            // The first frame finds out.
            s.spell_view(&ctx, id, 0..3);
            let left = if broken == "en_US" { "this" } else { "teksti" };
            assert_eq!(wrong(&mut s, &ctx), [left], "{broken}");
            assert!(s.spell.made.len() <= 2, "asked again: {:?}", s.spell.made);
        }
        // None at all: said to be unavailable, no line read again.
        let (mut s, ctx) = automatic("this teksti", &["fi-FI"]);
        s.spell.fakes.values_mut().for_each(|f| *f = None);
        let id = s.ws.active().id;
        for _ in 0..3 {
            s.spell_view(&ctx, id, 0..3);
        }
        assert!(s.spell_unavailable());
        assert_eq!(s.spell.made.len(), 2);
    }

    /// Review of #1118: the failure of before did not go with the choice it
    /// belonged to, and nothing was checked any more.
    #[test]
    fn a_broken_first_language_is_passed_over_again_after_a_choice() {
        let (mut s, ctx) = automatic("this teksti", &["fi-FI"]);
        s.spell.fakes.insert("en_US".into(), None);
        let id = s.ws.active().id;
        s.spell_view(&ctx, id, 0..3);
        assert_eq!(wrong(&mut s, &ctx), ["this"]);
        s.settings.spelling_language = Some("fi_FI".into());
        assert_eq!(wrong(&mut s, &ctx), ["this"]);
        s.settings.spelling_language = None;
        s.spell_view(&ctx, id, 0..3);
        assert_eq!(wrong(&mut s, &ctx), ["this"]);
    }

    /// Whether `spell_view` asks for the next frame at once.
    fn asks_again(s: &mut Shell, ctx: &egui::Context) -> bool {
        let id = s.ws.active().id;
        // The frames egui asks for on its own.
        for _ in 0..3 {
            let mut out = ctx.run_ui(egui::RawInput::default(), |_| {});
            out.textures_delta.clear();
        }
        let mut out = ctx.run_ui(egui::RawInput::default(), |_| {
            s.spell_view(ctx, id, 0..3);
        });
        out.textures_delta.clear();
        out.viewport_output
            .values()
            .any(|v| v.repaint_delay.is_zero())
    }

    /// A dictionary read in the background (Linux): the word waits unmarked
    /// without a frame after frame, and is answered once it is there.
    #[test]
    fn a_word_waits_for_the_other_languages_dictionary() {
        for loads in [true, false] {
            let (mut s, ctx) = automatic("this teksti wrold", &["fi-FI"]);
            let (tx, rx) = std::sync::mpsc::channel();
            s.spell_order();
            s.spell.more.insert("fi_FI".into(), More::Loading(rx));
            let id = s.ws.active().id;
            let (marks, _) = s.spell_view(&ctx, id, 0..3);
            assert!(marks.is_empty(), "not known yet");
            assert!(!asks_again(&mut s, &ctx), "the reader wakes the window");
            if loads {
                let fi: Box<dyn Engine + Send> = Box::new(Words(vec!["teksti"]));
                tx.send(("fi_FI".into(), Ok(fi))).unwrap();
                assert_eq!(wrong(&mut s, &ctx), ["wrold"]);
            } else {
                drop(tx); // the thread died
                assert_eq!(wrong(&mut s, &ctx), ["teksti", "wrold"]);
            }
        }
    }

    /// Words past the frame's engine time ask for the next frame, also
    /// while a dictionary no word waits for is being read.
    #[test]
    fn a_dictionary_being_read_does_not_stop_the_checking() {
        let (mut s, ctx) = automatic("this is text", &["fi-FI"]);
        let (_tx, rx) = std::sync::mpsc::channel();
        s.spell_order();
        s.spell.more.insert("fi_FI".into(), More::Loading(rx));
        assert!(wrong(&mut s, &ctx).is_empty());
        s.spell.budget = Some(Duration::ZERO);
        s.editor_mut().replace_range(0..0, "near house\n");
        s.editor_mut().select(0..0);
        assert!(asks_again(&mut s, &ctx));
    }

    /// Next Spelling Error waits for the dictionary, and that time is not
    /// taken from the search's.
    #[test]
    fn next_error_waits_for_the_other_language() {
        let (mut s, ctx) = automatic("this\nteksti\nis\nwrold", &["fi-FI"]);
        let (tx, rx) = std::sync::mpsc::channel();
        s.spell_order();
        s.spell.more.insert("fi_FI".into(), More::Loading(rx));
        s.spell.next_budget = Some(Duration::from_secs(2));
        let slow = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(2500));
            let fi: Box<dyn Engine + Send> = Box::new(Words(vec!["teksti"]));
            let _ = tx.send(("fi_FI".into(), Ok(fi)));
        });
        s.next_spelling_error(&ctx, true);
        slow.join().unwrap();
        assert_eq!(s.editor().selections().primary().range(), 15..20);
    }

    #[test]
    fn suggestions_come_from_the_language_of_the_text_around() {
        struct Named(Vec<&'static str>, &'static str);
        impl Engine for Named {
            fn check(&mut self, w: &str) -> bool {
                self.0.contains(&w)
            }
            fn suggest(&mut self, _w: &str) -> Vec<String> {
                vec![self.1.into()]
            }
        }
        for (text, want) in [
            ("tämä on tekst vieressä", "suomi"),
            ("this is tekst near", "english"),
            ("tekst", "english"),
        ] {
            let (mut s, ctx) = automatic(text, &["fi-FI"]);
            wrong(&mut s, &ctx);
            let en = Named(vec!["this", "is", "near"], "english");
            let fi = Named(vec!["tämä", "on", "vieressä"], "suomi");
            s.spell.engine = Some(("en_US".into(), Box::new(en)));
            s.spell.more = [("fi_FI".to_owned(), More::Ready(Box::new(fi)))].into();
            let id = s.ws.active().id;
            let at = text.find("tekst").unwrap();
            let at = text[..at].chars().count();
            assert_eq!(
                s.spell_suggest(id, &(at..at + 5), "tekst"),
                [want],
                "{text}"
            );
        }
    }

    #[test]
    fn no_dictionary_reads_no_lines() {
        // The interface language (en-US) has no dictionary on this system.
        let (mut s, ctx) = unloaded();
        s.settings.spelling_language = None;
        s.spell.system_langs = Some(vec!["fi_FI".into()]);
        let id = s.ws.active().id;
        let text = "Hello wrold\n".repeat(200);
        s.editor_mut().replace_range(0..0, &text);
        // The first frame with a word lists the languages.
        let (marks, menu) = s.spell_view(&ctx, id, 0..60);
        assert!(marks.is_empty() && menu.is_none());
        assert!(s.spell.langs.is_some(), "languages not listed");
        let scanned = s.spell.words_scanned;
        assert!(scanned > 0);
        for _ in 0..4 {
            let (marks, menu) = s.spell_view(&ctx, id, 0..60);
            assert!(marks.is_empty() && menu.is_none());
        }
        assert_eq!(
            s.spell.words_scanned, scanned,
            "lines read with no dictionary"
        );
        // Guards future changes: nothing is kept per line either.
        assert!(s.spell.lines.is_empty(), "lines kept with no dictionary");
        assert!(!engine_requested(&s));
        // A language set in Settings is checked again.
        s.settings.spelling_language = Some("zz_ZZ".into());
        s.spell_view(&ctx, id, 0..60);
        assert!(engine_requested(&s));
    }

    #[test]
    fn a_language_that_failed_reads_no_lines() {
        let (mut s, ctx) = unloaded();
        let id = s.ws.active().id;
        s.editor_mut()
            .replace_range(0..0, &"Hello wrold\n".repeat(200));
        s.spell.failed = Some(("zz_ZZ".into(), "no dictionary".into()));
        for _ in 0..5 {
            s.spell_view(&ctx, id, 0..60);
        }
        assert_eq!(s.spell.words_scanned, 0);
        assert!(s.spell.lines.is_empty());
    }

    /// Suggests the given words for every word it does not know.
    struct Suggests(Vec<&'static str>);
    impl Engine for Suggests {
        fn check(&mut self, w: &str) -> bool {
            w != "teh"
        }
        fn suggest(&mut self, _w: &str) -> Vec<String> {
            self.0.iter().map(|s| s.to_string()).collect()
        }
    }

    /// The whole window, headless, with AccessKit on.
    struct Window {
        shell: Shell,
        ctx: egui::Context,
        frame: eframe::Frame,
        time: f64,
        /// Passes egui ran in each frame.
        passes: Vec<usize>,
    }

    impl Window {
        fn new(locale: &str, suggestions: Vec<&'static str>) -> Self {
            let mut shell = Shell::new(
                Workspace::new(None),
                Localizer::new(&[locale]).unwrap(),
                Vec::new(),
                0,
                None,
                Settings::default(),
                None,
            );
            // Every caret position on the line is in or next to a "teh".
            shell.editor_mut().replace_range(0..0, &"teh ".repeat(40));
            shell.editor_mut().select(0..0);
            shell.set_spell_engine("en_US", Box::new(Suggests(suggestions)));
            let ctx = egui::Context::default();
            ctx.enable_accesskit();
            let mut w = Self {
                shell,
                ctx,
                frame: eframe::Frame::_new_kittest(),
                time: 0.0,
                passes: Vec::new(),
            };
            for _ in 0..4 {
                w.frame(Vec::new());
            }
            w
        }

        fn frame(&mut self, events: Vec<egui::Event>) -> egui::accesskit::TreeUpdate {
            self.time += 0.05;
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1000.0, 600.0),
                )),
                time: Some(self.time),
                events,
                ..Default::default()
            };
            let shell = &mut self.shell;
            let frame = &mut self.frame;
            let mut passes = 0;
            let mut out = self.ctx.run_ui(input, |ui| {
                passes += 1;
                eframe::App::ui(shell, ui, frame)
            });
            self.passes.push(passes);
            out.textures_delta.clear();
            out.platform_output.accesskit_update.unwrap()
        }

        /// Right-clicks the first line of the text; the AccessKit updates
        /// of the frame of the release and the next one.
        fn right_click(&mut self) -> [egui::accesskit::TreeUpdate; 2] {
            let id = self.shell.ws.active().id;
            let widget = self.shell.views[&id].widget_id.unwrap();
            let rect = self.ctx.read_response(widget).unwrap().rect;
            let at = egui::pos2(rect.left() + 300.0, rect.top() + 8.0);
            let button = |pressed| egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Secondary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            self.frame(vec![egui::Event::PointerMoved(at)]);
            self.frame(vec![button(true)]);
            let first = self.frame(vec![button(false)]);
            let caret = self.shell.editor().selections().primary().head;
            assert!(caret > 0, "the click did not reach the text");
            [first, self.frame(Vec::new())]
        }
    }

    /// The bounds of the visible buttons labelled `labels`.
    fn bounds(
        update: &egui::accesskit::TreeUpdate,
        labels: &[&str],
    ) -> Vec<Option<egui::accesskit::Rect>> {
        labels
            .iter()
            .map(|l| {
                update
                    .nodes
                    .iter()
                    .find(|(_, n)| {
                        n.role() == egui::accesskit::Role::Button && n.label() == Some(l)
                    })
                    .and_then(|(_, n)| n.bounds())
            })
            .collect()
    }

    /// The menu's suggestions come from the language in use: after a
    /// change of language, the same word gets the new engine's (#560).
    #[test]
    fn suggestions_follow_a_language_change() {
        let mut w = Window::new("en-US", vec!["the", "ten"]);
        let shown = |w: &mut Window, labels: &[&str]| {
            let frames = w.right_click();
            let b = bounds(&frames[1], labels);
            w.frame(vec![egui::Event::Key {
                key: egui::Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }]);
            w.frame(Vec::new());
            b.iter().map(Option::is_some).collect::<Vec<_>>()
        };
        assert_eq!(shown(&mut w, &["the", "ten", "die"]), [true, true, false]);
        w.shell
            .set_spell_engine("de_DE", Box::new(Suggests(vec!["die"])));
        assert_eq!(shown(&mut w, &["the", "ten", "die"]), [false, false, true]);
        // An engine loaded in the background (Hunspell) for another
        // language: its suggestions, not the cached ones.
        w.shell.settings.spelling_language = Some("fi_FI".into());
        let (tx, rx) = std::sync::mpsc::channel();
        w.shell.spell.loading = Some(("fi_FI".into(), rx));
        let engine: Box<dyn Engine + Send> = Box::new(Suggests(vec!["tee"]));
        tx.send(("fi_FI".into(), Ok(engine))).unwrap();
        assert_eq!(shown(&mut w, &["die", "tee"]), [false, true]);
        assert!(w.shell.spell.loading.is_none());
    }

    /// The spelling part of the right-click menu is in the menu when it is
    /// measured: every item is as high as Paste (one line) and ends where
    /// Paste ends (the menu is as wide as its widest item) on each frame
    /// the menu is shown, in the languages with the longest labels; the
    /// frames that open and close it run one pass more at most (#413).
    #[test]
    fn the_spelling_menu_is_one_line_from_its_first_frame() {
        for locale in ["en-US", "hu-HU", "de-DE"] {
            let mut w = Window::new(locale, vec!["the", "ten"]);
            let labels = [
                w.shell.t("edit-paste", &[]),
                w.shell.t("spell-add", &[]),
                w.shell.t("spell-ignore", &[]),
                w.shell.t("edit-cut", &[]),
                w.shell.t("edit-copy", &[]),
                w.shell.t("edit-select-all", &[]),
                "the".into(),
                "ten".into(),
            ];
            let labels: Vec<&str> = labels.iter().map(String::as_str).collect();
            let frames = w.right_click();
            let mut shown = Vec::new();
            for (k, update) in frames.iter().enumerate() {
                let b = bounds(update, &labels);
                // egui measures a popup unseen on the frame it opens.
                let Some(paste) = b[0] else {
                    continue;
                };
                shown.push(k + 1);
                for (l, r) in labels.iter().zip(&b) {
                    let r = r.unwrap_or_else(|| panic!("{locale}, frame {}: no {l}", k + 1));
                    let at = format!("{locale}, frame {}, {l}: {r:?} vs {paste:?}", k + 1);
                    assert_eq!(r.height(), paste.height(), "wraps: {at}");
                    assert_eq!(r.x1, paste.x1, "measured without it: {at}");
                }
            }
            assert!(shown.contains(&2), "{locale}: the menu was not shown");
            // Release (opens, measured unseen) and the next frame.
            let open = w.passes[w.passes.len() - 2..].to_vec();
            // Closing it runs no extra pass.
            w.frame(vec![egui::Event::Key {
                key: egui::Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }]);
            w.frame(Vec::new());
            let close = w.passes[w.passes.len() - 2..].to_vec();
            assert!(open.iter().all(|p| *p <= 2), "{locale}: opening {open:?}");
            assert_eq!(close, [1, 1], "{locale}: closing ran extra passes");
            assert!(!egui::Popup::is_any_open(&w.ctx), "{locale}: still open");
        }
    }

    /// The owner's case (#558): a misspelling with five short suggestions.
    /// In every UI language and at 100 % and 150 % scale, the menu is as
    /// wide as its widest label, no label is split onto a second row
    /// (laid out again at the width it is shown, each is one row), and the
    /// widest label stays within the menu text cap, so the menu never has
    /// to wrap one. In 0.2.4 the menu took the suggestions' width and
    /// split "Add to Dictionary" inside its words.
    #[test]
    fn every_language_fits_the_spelling_menu_on_one_row_per_item() {
        let suggestions = vec!["pup", "wipe", "wagyu", "gnu", "wept"];
        let keys = [
            "spell-add",
            "spell-ignore",
            "edit-cut",
            "edit-copy",
            "edit-paste",
            "edit-select-all",
        ];
        for locale in text3_i18n::tags() {
            for scale in [1.0, 1.5] {
                let mut w = Window::new(locale, suggestions.clone());
                w.ctx.set_pixels_per_point(scale);
                w.frame(Vec::new());
                let mut labels: Vec<String> = keys.iter().map(|k| w.shell.t(k, &[])).collect();
                labels.extend(suggestions.iter().map(|s| s.to_string()));
                let names: Vec<&str> = labels.iter().map(String::as_str).collect();
                let [_, update] = w.right_click();
                let shown = bounds(&update, &names);
                let mut style = (*w.ctx.global_style()).clone();
                egui::containers::menu::menu_style(&mut style);
                let pad = style.spacing.button_padding.x;
                let font = egui::TextStyle::Button.resolve(&style);
                let natural = |label: &str| {
                    w.ctx.fonts_mut(|f| {
                        f.layout_no_wrap(label.to_owned(), font.clone(), egui::Color32::WHITE)
                            .size()
                            .x
                    }) + 2.0 * pad
                };
                // Shown only when there is nothing to suggest.
                let none = w.shell.t("spell-no-suggestions", &[]);
                assert!(
                    natural(&none) <= crate::view::MENU_TEXT_MAX_WIDTH,
                    "{locale}: {none:?} past the menu text cap"
                );
                let paste = shown[4].expect("no Paste");
                for (label, rect) in labels.iter().zip(&shown) {
                    let at = format!("{locale} at {scale}x, {label:?}");
                    let rect = rect.unwrap_or_else(|| panic!("{at}: not in the menu"));
                    let width = rect.width() as f32;
                    let needs = natural(label);
                    assert!(width + 0.5 >= needs, "{at}: {width} wide, needs {needs}");
                    assert!(
                        needs <= crate::view::MENU_TEXT_MAX_WIDTH,
                        "{at}: needs {needs}, past the menu text cap"
                    );
                    let rows = w.ctx.fonts_mut(|f| {
                        f.layout(
                            label.clone(),
                            font.clone(),
                            egui::Color32::WHITE,
                            width - 2.0 * pad,
                        )
                        .rows
                        .len()
                    });
                    assert_eq!(rows, 1, "{at}: split into {rows} rows at {width}");
                    // Bold (the suggestions) or not, one line high.
                    assert_eq!(rect.height(), paste.height(), "{at}: wraps");
                }
            }
        }
    }

    /// A very long suggestion is cut short with "…" in the menu; its
    /// accessible name is the whole word, which is what it inserts.
    #[test]
    fn a_long_suggestion_is_cut_short_but_inserted_whole() {
        let long = "pneumonoultramicroscopicsilicovolcanoconiosispneumonoultramicroscopic";
        let mut w = Window::new("en-US", vec![long]);
        let paste = w.shell.t("edit-paste", &[]);
        let [_, update] = w.right_click();
        let node = |update: &egui::accesskit::TreeUpdate, label: &str| {
            update
                .nodes
                .iter()
                .find(|(_, n)| {
                    n.role() == egui::accesskit::Role::Button && n.label() == Some(label)
                })
                .map(|(_, n)| n.bounds().unwrap())
        };
        let b = node(&update, long).expect("no button named with the whole word");
        assert!(b.width() <= 320.5, "suggestion {} wide", b.width());
        let p = node(&update, &paste).unwrap();
        assert_eq!(b.height(), p.height(), "the suggestion wraps");
        // Choosing it inserts the whole word.
        let at = egui::pos2(((b.x0 + b.x1) / 2.0) as f32, ((b.y0 + b.y1) / 2.0) as f32);
        let button = |pressed| egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        w.frame(vec![egui::Event::PointerMoved(at)]);
        w.frame(vec![button(true)]);
        w.frame(vec![button(false)]);
        let text: String = w.shell.editor().document().rope().to_string();
        assert!(text.contains(long), "not inserted whole: {text:?}");
    }

    #[test]
    fn switching_from_a_failed_language_still_waits_for_a_word() {
        let (mut s, ctx) = unloaded();
        let id = s.ws.active().id;
        s.spell.failed = Some(("zz_ZZ".into(), "no dictionary".into()));
        s.settings.spelling_language = Some("zz_YY".into());
        s.spell_view(&ctx, id, 0..60);
        assert!(
            s.spell.engine.is_none() && s.spell.loading.is_none(),
            "an empty tab made an engine"
        );
        assert_eq!(
            s.spell.failed.as_ref().map(|(l, _)| l.as_str()),
            Some("zz_ZZ")
        );
        s.editor_mut().replace_range(0..0, "Hello");
        s.spell_view(&ctx, id, 0..60);
        assert!(
            s.spell.loading.is_some()
                || s.spell.failed.as_ref().is_some_and(|(l, _)| l == "zz_YY")
                || s.spell.engine.is_some()
        );
    }
    /// `text` in a file called `name`, opened with an engine that knows
    /// "this", "is" and "text", with no time limits.
    fn file_shell(name: &str, text: &str) -> (Shell, egui::Context, tempfile::TempDir) {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(name);
        std::fs::write(&path, text).unwrap();
        let (mut s, ctx) = unloaded();
        s.open(&path);
        s.set_spell_engine("en_US", Box::new(Words(vec!["this", "is", "text"])));
        s.spell.budget = Some(Duration::from_secs(24 * 3600));
        (s, ctx, dir)
    }

    /// The char range of the `n`th `w` in `text`.
    fn nth(text: &str, w: &str, n: usize) -> Range<usize> {
        let b = text.match_indices(w).nth(n).unwrap().0;
        let a = text[..b].chars().count();
        a..a + w.chars().count()
    }

    /// A Markdown line longer than `LONG_LINE` (#502): its inline code,
    /// links and tags are skipped a block at a time, in the view and by
    /// Next Spelling Error, both ways; its words in prose are not.
    #[test]
    fn a_long_markdown_line_skips_code_a_block_at_a_time() {
        let mut long = "this is text ".repeat(300);
        long.push_str("wrnog `cdoe` [lnik](adress hree) <spna> ");
        long.push_str(&"this is text ".repeat(300));
        long.push_str("misspeled `cdoe` ");
        long.push_str(&"this is text ".repeat(300));
        let text = format!("this is text\n{long}\nthis is text\n");
        let (mut s, ctx, _dir) = file_shell("long.md", &text);
        let id = s.ws.active().id;
        // The line's inline parts are not in the line's skips.
        let skips = s.md_skips(id, 0..3, None, false).unwrap();
        assert!(skips.is_empty(), "{skips:?}");
        let l1 = "this is text\n".len();
        let (wrong, lnik, missp) = (
            nth(&text, "wrnog", 0),
            nth(&text, "lnik", 0),
            nth(&text, "misspeled", 0),
        );
        let whole = l1..l1 + long.len();
        let (bad, _) = settled(&mut s, &ctx, id, &[whole]);
        assert_eq!(bad, vec![wrong.clone(), lnik.clone(), missp.clone()]);
        // Next Spelling Error: forward from the start, then backward from
        // the end, wrapping around.
        let mut found = Vec::new();
        for _ in 0..4 {
            s.next_spelling_error(&ctx, true);
            found.push(s.editor().selections().primary().range());
        }
        assert_eq!(
            found,
            [wrong.clone(), lnik.clone(), missp.clone(), wrong.clone()]
        );
        let end = text.chars().count();
        s.editor_mut().select(end..end);
        found.clear();
        for _ in 0..4 {
            s.next_spelling_error(&ctx, false);
            found.push(s.editor().selections().primary().range());
        }
        assert_eq!(found, [missp.clone(), lnik, wrong, missp]);
        // A .txt reads the same line's code as prose.
        let (mut s, ctx, _dir) = file_shell("long.txt", &text);
        let id = s.ws.active().id;
        let whole = l1..l1 + long.len();
        let (bad, _) = settled(&mut s, &ctx, id, std::slice::from_ref(&whole));
        assert!(bad.contains(&nth(&text, "cdoe", 1)), "{bad:?}");
    }

    /// Next Spelling Error on a long line reads the blocks from the
    /// caret's on, not the whole line before it (#502).
    #[test]
    fn next_spelling_error_reads_a_long_line_from_the_caret() {
        let mut long = "this is text ".repeat(20_000);
        long.push_str("wrnog ");
        long.push_str(&"this is text ".repeat(100));
        long.push_str("lsat ");
        let text = format!("this is text\n{long}\nthis is text\n");
        let (mut s, ctx, _dir) = file_shell("long.txt", &text);
        let (wrong, last) = (nth(&text, "wrnog", 0), nth(&text, "lsat", 0));
        // From a few blocks before the first: those blocks only.
        let at = wrong.start - 3 * BLOCK;
        s.editor_mut().select(at..at);
        s.next_spelling_error(&ctx, true);
        assert_eq!(s.editor().selections().primary().range(), wrong);
        assert!(
            s.spell.next_units_read <= 5,
            "{} read",
            s.spell.next_units_read
        );
        // Backward from the end: the last block or two.
        let read = s.spell.next_units_read;
        let end = text.chars().count();
        s.editor_mut().select(end..end);
        s.next_spelling_error(&ctx, false);
        assert_eq!(s.editor().selections().primary().range(), last);
        assert!(s.spell.next_units_read - read <= 4);
        // Past the last: around through the other lines to the first.
        s.next_spelling_error(&ctx, true);
        assert_eq!(s.editor().selections().primary().range(), wrong);
        // Right after the first word: the next one, not the same.
        s.next_spelling_error(&ctx, true);
        assert_eq!(s.editor().selections().primary().range(), last);
        s.next_spelling_error(&ctx, false);
        assert_eq!(s.editor().selections().primary().range(), wrong);
    }

    /// Knows every word, slowly, and counts them.
    struct SlowCounting(std::sync::Arc<std::sync::atomic::AtomicUsize>);
    impl Engine for SlowCounting {
        fn check(&mut self, _w: &str) -> bool {
            self.0.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            std::thread::sleep(Duration::from_micros(200));
            true
        }
        fn suggest(&mut self, _w: &str) -> Vec<String> {
            Vec::new()
        }
    }

    /// Next Spelling Error's time limit holds inside a long line (#502):
    /// it was checked only between lines, after a whole line was split
    /// and every word of it checked.
    #[test]
    fn next_spelling_error_stops_on_time_inside_a_long_line() {
        // 60,000 different words of letters.
        let word = |mut k: usize| {
            let mut w = String::from("w");
            while k > 0 {
                w.push(char::from(b'a' + (k % 26) as u8));
                k /= 26;
            }
            w
        };
        let long: String = (1..=60_000).map(|n| word(n) + " ").collect();
        let (mut s, ctx, _dir) = file_shell("long.txt", &format!("x\n{long}\n"));
        let checked = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        s.set_spell_engine("en_US", Box::new(SlowCounting(checked.clone())));
        s.spell.next_budget = Some(Duration::from_millis(20));
        s.next_spelling_error(&ctx, true);
        let n = checked.load(std::sync::atomic::Ordering::Relaxed);
        assert!((1..5_000).contains(&n), "{n} words checked");
        assert_eq!(s.status.as_ref().unwrap().0, paused(&s, &ctx, true));
    }

    /// The message for a search out of time, as `spell_search_paused`
    /// words it.
    fn paused(s: &Shell, ctx: &egui::Context, forward: bool) -> String {
        let action = if forward {
            MenuAction::NextSpellingError
        } else {
            MenuAction::PrevSpellingError
        };
        let keys = ctx.format_shortcut(&action.shortcut(&s.settings.keymap).unwrap());
        s.t("spell-search-paused", &[("shortcut", keys.into())])
    }

    /// A code span open across a block's edge of a long Markdown line is
    /// still code after the edge, and the prose after it prose (#552
    /// review): each block's inline parts are read with the chars before
    /// it on the line.
    #[test]
    fn inline_code_across_a_block_edge_of_a_long_markdown_line() {
        // The span opens 14 chars before the edge (1024 chars into the
        // line); the next block starts at "ee`".
        let mut long = "this is text ".repeat(80);
        long.truncate(1010);
        long.push_str("`aa bb cc dd zqcode1 ee` zqprose `zqcode2` ");
        while long.len() < 6000 {
            long.push_str("this is text ");
        }
        assert_eq!(long.find('`'), Some(1010));
        let text = format!("this is text\n{long}\nthis is text\n");
        let (mut s, ctx, _dir) = file_shell("long.md", &text);
        let id = s.ws.active().id;
        let l1 = "this is text\n".len();
        // The next block starts inside the span.
        let next = l1 + BLOCK;
        let rope = s.editor().document().rope().clone();
        let (start, block) = block_text(&rope, 1, l1, l1 + long.len()).unwrap();
        assert!(start > next && block.starts_with("ee`"), "{block:?}");
        let prose = nth(&text, "zqprose", 0);
        let whole = l1..l1 + long.len();
        let (bad, _) = settled(&mut s, &ctx, id, std::slice::from_ref(&whole));
        assert_eq!(bad, vec![prose.clone()]);
        s.next_spelling_error(&ctx, true);
        assert_eq!(s.editor().selections().primary().range(), prose);
        s.next_spelling_error(&ctx, true);
        assert_eq!(s.editor().selections().primary().range(), prose, "only one");
    }

    /// A search out of time starts over after the engine, the language or
    /// Check Spelling changed (#552 review).
    #[test]
    fn a_paused_search_starts_over_after_spelling_changes() {
        let long = "this is text ".repeat(20_000);
        let text = format!("this is text\n{long}\nthis is text\n");
        let (mut s, ctx, _dir) = file_shell("long.txt", &text);
        let id = s.ws.active().id;
        s.spell.next_budget = Some(Duration::ZERO);
        let pause = |s: &mut Shell| {
            s.next_spelling_error(&ctx, true);
            s.next_spelling_error(&ctx, true);
            assert!(s.spell.next_resume.is_some());
        };
        pause(&mut s);
        s.set_spell_engine("en_US", Box::new(Words(vec!["this", "is", "text"])));
        assert!(s.spell.next_resume.is_none(), "engine changed");
        pause(&mut s);
        s.toggle_spelling(&ctx);
        assert!(s.spell.next_resume.is_none(), "turned off");
        s.toggle_spelling(&ctx);
        assert!(s.spell_enabled(id));
        pause(&mut s);
        // A language loaded (as after choosing another in Settings).
        let (tx, rx) = std::sync::mpsc::channel();
        tx.send((
            "en_GB".to_owned(),
            Ok(Box::new(Words(vec!["this"])) as Box<dyn Engine + Send>),
        ))
        .unwrap();
        s.settings.spelling_language = Some("en_GB".into());
        s.spell.loading = Some(("en_GB".into(), rx));
        assert!(s.spell_ready(&ctx, true));
        assert!(s.spell.next_resume.is_none(), "language changed");
    }

    /// Out of time, Next and Previous Spelling Error say they are still
    /// looking, never "No spelling errors" (#502 review), and pressing
    /// again goes on from where they stopped until the word is found;
    /// moving the caret starts over.
    #[test]
    fn a_search_out_of_time_says_so_and_goes_on() {
        let mut long = "this is text ".repeat(40_000);
        long.push_str("wrnog ");
        long.push_str(&"this is text ".repeat(40_000));
        let text = format!("this is text\n{long}\nthis is text\n");
        let wrong = nth(&text, "wrnog", 0);
        for forward in [true, false] {
            let (mut s, ctx, _dir) = file_shell("long.md", &text);
            // A block or so a press.
            s.spell.next_budget = Some(Duration::ZERO);
            let start = if forward { 0 } else { text.chars().count() };
            s.editor_mut().select(start..start);
            let mut presses = 0;
            let mut units = Vec::new();
            while s.editor().selections().primary().range() != wrong {
                let before = s.spell.next_units_read;
                s.next_spelling_error(&ctx, forward);
                units.push(s.spell.next_units_read - before);
                presses += 1;
                if s.editor().selections().primary().range() != wrong {
                    let msg = &s.status.as_ref().unwrap().0;
                    assert_eq!(*msg, paused(&s, &ctx, forward), "press {presses}");
                }
                assert!(presses < 2_000, "not found in {presses} presses");
            }
            // Each block read once: about the line's blocks up to the word.
            let blocks = (wrong.start - "this is text\n".len()) / BLOCK;
            let half = (long.len() - blocks * BLOCK) / BLOCK;
            let want = if forward { blocks } else { half };
            assert!(
                presses >= want / 2 && presses <= want + 4,
                "{presses} presses for {want} blocks"
            );
            assert!(units.iter().all(|&n| n <= 2), "{units:?}");
            // Out of time again, then the caret moved: a new search from it.
            s.editor_mut().select(start..start);
            s.next_spelling_error(&ctx, forward);
            assert!(s.spell.next_resume.is_some());
            let read = s.spell.next_units_read;
            s.editor_mut().select(1..1);
            s.next_spelling_error(&ctx, forward);
            assert_eq!(s.spell.next_units_read - read, 1, "started over");
        }
    }
}
