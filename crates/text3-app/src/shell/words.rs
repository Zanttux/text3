//! Word completion in the shell (#465): which tabs are indexed and when,
//! the sources each view gets, Edit › Complete Word and the list's
//! announcement. A tab is indexed only once it is typed in where the list
//! opens by itself (a code tab), or Complete Word is used in it; before
//! that there is no thread, no index and no work per frame. The indexes
//! of tabs other than the active one stay under [`MAX_OTHER_WORDS`]
//! together: the least recently used go first.

use std::collections::{HashMap, HashSet};
use std::ops::Range;
use std::sync::Arc;

use eframe::egui;
use text3_app::Editor;
use text3_app::completion::{Indexer, Job, MAX_OTHER_WORDS, WordIndex};
use text3_app::syntax::MAX_BYTES;
use text3_app::workspace::TabId;
use text3_core::Revision;
use text3_language::{Lang, Language};

use super::Shell;
use crate::wordlist::WordSources;

/// A view's word indexes, in order.
type Sources = Arc<Vec<Arc<WordIndex>>>;

#[derive(Default)]
pub(super) struct WordState {
    indexer: Option<Indexer>,
    /// Tabs to index: typed in where the list opens by itself, or
    /// Complete Word used there.
    wanted: HashSet<TabId>,
    /// The latest index of each tab, with the revision it was made from.
    indexes: HashMap<TabId, (Revision, Arc<WordIndex>)>,
    /// The keywords of each tab's language (with its latest index).
    keywords: HashMap<TabId, Arc<WordIndex>>,
    /// The revision and language last sent to the indexer, per tab: a
    /// tab whose language changes when user languages are read again is
    /// sent again (#494).
    requested: HashMap<TabId, (Revision, Option<Language>)>,
    /// When each indexed tab was last the active one (a frame count).
    used: HashMap<TabId, u64>,
    tick: u64,
    /// Complete Word waits for this tab's first index.
    pending: Option<TabId>,
    /// Index this tab without waiting for typing to pause (the bench).
    now: Option<TabId>,
    /// Bumped whenever an index arrives or goes: cached sources are stale.
    generation: u64,
    /// Sources handed to the views, per tab, and their generation.
    sources: HashMap<TabId, (u64, Sources)>,
    /// The list's accessible name, for the interface language it was
    /// made in.
    name: Option<(Option<String>, String)>,
}

impl WordState {
    /// Forget a closed tab, a changed language or an evicted index.
    pub(super) fn forget(&mut self, id: TabId) {
        self.wanted.remove(&id);
        self.indexes.remove(&id);
        self.keywords.remove(&id);
        self.requested.remove(&id);
        self.used.remove(&id);
        self.sources.remove(&id);
        self.generation += 1;
    }

    /// Index tab `id` again although its text is the same: its language
    /// changed, and its keywords with it (#505). Only if it is indexed.
    pub(super) fn resend(&mut self, id: TabId) {
        self.requested.remove(&id);
    }

    /// The keywords indexed for tab `id`.
    #[cfg(test)]
    pub(super) fn keywords_of(&self, id: TabId) -> Option<&WordIndex> {
        self.keywords.get(&id).map(|k| &**k)
    }

    /// Whether tab `id`'s text was sent to be indexed.
    #[cfg(test)]
    pub(super) fn sent(&self, id: TabId) -> bool {
        self.requested.contains_key(&id)
    }

    /// Drop the least recently active indexes of tabs other than
    /// `active` until those keep at most `budget` words.
    fn evict(&mut self, active: TabId, budget: usize) {
        while self.others(active) > budget {
            let oldest = self
                .indexes
                .keys()
                .filter(|id| **id != active)
                .min_by_key(|id| (self.used.get(id).copied().unwrap_or(0), **id))
                .copied();
            match oldest {
                Some(id) => self.forget(id),
                None => break,
            }
        }
    }

    /// Words kept from tabs other than `active`.
    fn others(&self, active: TabId) -> usize {
        self.indexes
            .iter()
            .filter(|(id, _)| **id != active)
            .map(|(_, (_, idx))| idx.len())
            .sum()
    }
}

/// Byte ranges of the words the carets are in: not indexed, so the word
/// being typed is never suggested back (#465 review).
fn caret_words(ed: &Editor) -> Vec<Range<usize>> {
    use text3_core::words;
    let rope = ed.document().rope();
    ed.selections()
        .iter()
        .filter_map(|s| {
            let start = words::start_before(rope, s.head, 100)?;
            let end = words::end_after(rope, s.head, 100)?;
            (start < end).then(|| rope.char_to_byte(start)..rope.char_to_byte(end))
        })
        .collect()
}

impl Shell {
    /// Whether the suggestion list may open by itself in tab `id`: the
    /// setting is on and it is a saved code, configuration or data file
    /// (a highlighted language other than Markdown) up to the highlighting
    /// limit; never in a viewer, plain text, Markdown or an untitled tab.
    pub(super) fn words_auto(&self, id: TabId, ed: &Editor, viewer: bool) -> bool {
        self.settings.suggest_words && self.code_language(id, ed, viewer).is_some()
    }

    /// The language of tab `id` when it is such a file.
    pub(super) fn code_language(&self, id: TabId, ed: &Editor, viewer: bool) -> Option<Language> {
        let fits = !viewer && ed.file().is_some() && ed.document().rope().len_bytes() <= MAX_BYTES;
        fits.then(|| self.language(id, ed))
            .flatten()
            .filter(|l| l.builtin() != Some(Lang::Markdown))
    }

    /// The revision the highlighting of tab `id` was made for.
    fn spans_at(&self, id: TabId) -> Option<text3_core::Revision> {
        self.spans.get(&id)?;
        self.span_ids.get(&id).map(|s| s.1)
    }

    /// How typing closes brackets and quotes in tab `id` (#1132): the
    /// setting is on and it is a file as for the suggestions.
    pub(super) fn pair_rules(&self, id: TabId) -> Option<text3_app::pairs::PairRules> {
        if !self.settings.close_pairs {
            return None;
        }
        let t = &self.ws.tabs()[self.ws.position(id)?];
        Some(text3_app::pairs::PairRules {
            language: self.code_language(id, &t.editor, t.viewer)?,
            spans_at: self.spans_at(id),
        })
    }

    /// The language colours are found by in tab `id` (#1158): the setting is
    /// on and it is a file where they are likely.
    pub(super) fn swatches(&self, id: TabId) -> Option<crate::view::Swatches> {
        if !self.settings.color_swatches {
            return None;
        }
        let t = &self.ws.tabs()[self.ws.position(id)?];
        let lang = self.code_language(id, &t.editor, t.viewer)?.builtin()?;
        crate::swatches::in_language(lang).then(|| crate::view::Swatches {
            lang,
            spans_at: self.spans_at(id),
        })
    }

    /// How many columns a level of the indent guides takes in tab `id`
    /// (#1157): the setting is on and it is a file as for the suggestions.
    pub(super) fn indent_guide_step(&self, id: TabId, indent: &str, tab: usize) -> Option<usize> {
        if !self.settings.indent_guides {
            return None;
        }
        let t = &self.ws.tabs()[self.ws.position(id)?];
        self.code_language(id, &t.editor, t.viewer)?;
        Some(if indent == "\t" { tab } else { indent.len() })
    }

    /// Index tab `id` from now on (starting the indexer).
    fn want_words(&mut self, id: TabId) {
        if self.words.indexer.is_none() {
            let ctx = self.ctx.clone();
            self.words.indexer = Some(Indexer::start(move || ctx.request_repaint()));
        }
        self.words.wanted.insert(id);
    }

    /// The sources for tab `id`'s view: its words, the other indexed
    /// tabs' (in tab order), its language's keywords. Empty until its own
    /// index is ready; nothing is looked at before indexing has started.
    pub(super) fn word_sources(&mut self, id: TabId) -> WordSources {
        if self.words.indexer.is_none() || !self.words.indexes.contains_key(&id) {
            return WordSources::default();
        }
        let auto = self.ws.position(id).is_some_and(|i| {
            let t = &self.ws.tabs()[i];
            self.words_auto(id, &t.editor, t.viewer)
        });
        let locale = self.settings.locale.clone();
        let name = match &self.words.name {
            Some((l, n)) if *l == locale => n.clone(),
            _ => {
                let n = self.t("completion-list", &[]);
                self.words.name = Some((locale, n.clone()));
                n
            }
        };
        let generation = self.words.generation;
        let indexes = match self.words.sources.get(&id) {
            Some((g, s)) if *g == generation => s.clone(),
            _ => {
                let mut list = Vec::new();
                if let Some((_, own)) = self.words.indexes.get(&id) {
                    list.push(own.clone());
                    for tab in self.ws.tabs().iter().filter(|t| t.id != id) {
                        if let Some((_, idx)) = self.words.indexes.get(&tab.id) {
                            list.push(idx.clone());
                        }
                    }
                    if let Some(k) = self.words.keywords.get(&id) {
                        list.push(k.clone());
                    }
                }
                let list = Arc::new(list);
                self.words.sources.insert(id, (generation, list.clone()));
                list
            }
        };
        WordSources {
            indexes,
            auto,
            name,
        }
    }

    /// After a view was shown: index its tab once it was typed in where
    /// the list opens by itself, say "No suggestions" for Complete Word,
    /// and word the list's announcement.
    pub(super) fn after_words(&mut self, id: TabId, pane: usize) {
        let view = self.slot_view(pane, id);
        let typed = std::mem::take(&mut view.words_typed);
        let none = std::mem::take(&mut view.words_none);
        let opened = view.words_opened.take();
        if typed
            && !self.words.wanted.contains(&id)
            && self.ws.position(id).is_some_and(|i| {
                let t = &self.ws.tabs()[i];
                self.words_auto(id, &t.editor, t.viewer)
            })
        {
            self.want_words(id);
        }
        if none {
            self.status = Some((self.t("completion-none", &[]), false));
        }
        if let Some(n) = opened {
            let text = self.t("completion-count", &[("count", (n as i64).into())]);
            self.slot_view(pane, id).announce_words(text);
            self.ctx.request_repaint();
        }
    }

    /// Edit › Complete Word: the list for the word before the caret, also
    /// in prose; at once when the tab's index is ready, else as soon as it
    /// is (built without waiting for typing to pause).
    pub(super) fn complete_word(&mut self) {
        let tab = self.ws.active();
        let id = tab.id;
        if tab.viewer || tab.editor.document().rope().len_bytes() > MAX_BYTES {
            self.status = Some((self.t("completion-none", &[]), false));
            return;
        }
        self.want_words(id);
        self.focus_active();
        if self.words.indexes.contains_key(&id) {
            self.active_view(id).complete_word();
        } else {
            self.words.pending = Some(id);
            // Sent again, now marked as waited for.
            self.words.requested.remove(&id);
        }
    }

    /// Collect finished indexes, send the wanted tabs whose text changed
    /// (each once per revision; the active one first, the others one at a
    /// time) and keep the other tabs' indexes under [`MAX_OTHER_WORDS`].
    pub(super) fn update_words(&mut self) {
        let Some(indexer) = &self.words.indexer else {
            return;
        };
        for r in indexer.poll() {
            if self.ws.position(r.tab).is_none() || !self.words.wanted.contains(&r.tab) {
                continue;
            }
            if self.words.now == Some(r.tab) {
                self.words.now = None;
            }
            self.words.indexes.insert(r.tab, (r.revision, r.words));
            self.words.keywords.insert(r.tab, r.keywords);
            self.words.generation += 1;
        }
        let active = self.ws.active().id;
        self.words.tick += 1;
        if self.words.indexes.contains_key(&active) {
            let tick = self.words.tick;
            self.words.used.insert(active, tick);
        }
        if let Some(p) = self.words.pending {
            if p != active {
                self.words.pending = None;
            } else if self.words.indexes.contains_key(&p) {
                self.words.pending = None;
                self.active_view(p).complete_word();
            }
        }
        // Closed tabs (Close All, a session) and the least recently used
        // indexes over the budget.
        let gone: Vec<TabId> = self
            .words
            .wanted
            .iter()
            .chain(self.words.indexes.keys())
            .copied()
            .filter(|id| self.ws.position(*id).is_none())
            .collect();
        for id in gone {
            self.words.forget(id);
        }
        self.words.evict(active, MAX_OTHER_WORDS);
        let wanted = |s: &Self, i: usize| -> Option<(TabId, Revision)> {
            let t = &s.ws.tabs()[i];
            let doc = t.editor.document();
            (s.words.wanted.contains(&t.id) && !t.viewer && doc.rope().len_bytes() <= MAX_BYTES)
                .then(|| (t.id, doc.revision()))
                .filter(|(id, rev)| s.words.requested.get(id).map(|r| r.0) != Some(*rev))
        };
        let send = |s: &mut Self, id: TabId, revision: Revision| {
            let Some(i) = s.ws.position(id) else {
                return;
            };
            let ed = &s.ws.tabs()[i].editor;
            // Bundled or user-defined (#494): an `Arc`, never a copy.
            let lang = s.language(id, ed);
            let job = Job {
                tab: id,
                revision,
                rope: ed.document().rope().clone(),
                lang: lang.clone(),
                now: s.words.pending == Some(id) || s.words.now == Some(id),
                skip: caret_words(ed),
            };
            if let Some(indexer) = &s.words.indexer {
                indexer.submit(job);
            }
            s.words.requested.insert(id, (revision, lang));
        };
        if let Some(i) = self.ws.position(active)
            && let Some((id, rev)) = wanted(self, i)
        {
            send(self, id, rev);
        }
        // One other tab at a time: none while another is being built.
        let building = self.words.requested.iter().any(|(id, (r, _))| {
            *id != active && self.words.indexes.get(id).map(|x| x.0) != Some(*r)
        });
        if !building {
            let next = (0..self.ws.len())
                .filter(|&i| self.ws.tabs()[i].id != active)
                .find_map(|i| wanted(self, i));
            if let Some((id, rev)) = next {
                send(self, id, rev);
            }
        }
    }

    /// User languages were read again (#494): send again the indexed
    /// tabs whose language is now another one (new rules, or a language
    /// added or removed), so their keywords follow; the others keep
    /// theirs. Nothing to do before indexing has started.
    pub(super) fn words_languages_changed(&mut self) {
        let changed: Vec<TabId> = self
            .words
            .requested
            .iter()
            .filter(|(id, (_, sent))| {
                self.ws
                    .position(**id)
                    .is_some_and(|i| self.language(**id, &self.ws.tabs()[i].editor) != *sent)
            })
            .map(|(id, _)| *id)
            .collect();
        for id in changed {
            self.words.requested.remove(&id);
        }
    }

    /// The workload driver (`type` with a text): index the active tab at
    /// once, as Complete Word does, without opening a list.
    pub(super) fn index_words_now(&mut self) {
        let id = self.ws.active().id;
        self.want_words(id);
        self.words.now = Some(id);
        self.words.requested.remove(&id);
    }

    /// Whether the active tab's index is ready.
    pub(super) fn words_ready(&self) -> bool {
        self.words.indexes.contains_key(&self.ws.active().id)
    }

    /// Whether a suggestion list is open in any view (Esc closes it before
    /// it leaves distraction-free mode).
    pub(super) fn words_list_open(&self, ctx: &egui::Context) -> bool {
        let frame = ctx.cumulative_frame_nr();
        self.views
            .values()
            .chain(self.pane_views.values())
            .any(|v| v.words_open(frame))
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use eframe::egui::{Event, Key, Modifiers};
    use text3_app::settings::Settings;
    use text3_app::workspace::Workspace;
    use text3_i18n::Localizer;

    use super::*;
    use crate::menu::MenuAction;

    struct H {
        shell: Shell,
        ctx: egui::Context,
        frame: eframe::Frame,
        time: f64,
        dir: tempfile::TempDir,
    }

    impl H {
        fn new(settings: Settings) -> Self {
            Self::make(settings, false)
        }

        /// With the temporary folder as the settings folder (its
        /// `languages` folder holds user languages).
        fn with_settings_dir() -> Self {
            Self::make(Settings::default(), true)
        }

        fn make(settings: Settings, settings_dir: bool) -> Self {
            let dir = tempfile::tempdir().unwrap();
            let shell = Shell::new(
                Workspace::new(None),
                Localizer::new(&["en-US"]).unwrap(),
                Vec::new(),
                0,
                None,
                settings,
                settings_dir.then(|| dir.path().to_path_buf()),
            );
            let ctx = egui::Context::default();
            ctx.enable_accesskit();
            let mut h = Self {
                shell,
                ctx,
                frame: eframe::Frame::_new_kittest(),
                time: 0.0,
                dir,
            };
            h.frame(Vec::new());
            h
        }

        fn frame(&mut self, events: Vec<Event>) -> egui::FullOutput {
            self.time += 1.0 / 60.0;
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1000.0, 700.0),
                )),
                time: Some(self.time),
                events,
                focused: true,
                ..Default::default()
            };
            let (shell, frame) = (&mut self.shell, &mut self.frame);
            let mut out = self
                .ctx
                .run_ui(input, |ui| eframe::App::ui(shell, ui, frame));
            out.textures_delta.clear();
            out
        }

        /// Open `name` holding `text`, caret at its end, editor focused.
        fn open(&mut self, name: &str, text: &str) {
            let path = self.dir.path().join(name);
            std::fs::write(&path, text).unwrap();
            self.shell.open(&path);
            let end = self.shell.editor().document().len_chars();
            self.shell
                .editor_mut()
                .execute(text3_app::Command::PlaceCaret {
                    at: end,
                    extend: false,
                });
            self.shell.focus_active();
            for _ in 0..3 {
                self.frame(Vec::new());
            }
        }

        fn auto(&self) -> bool {
            let t = self.shell.ws.active();
            self.shell.words_auto(t.id, &t.editor, t.viewer)
        }

        fn list(&mut self) -> Vec<String> {
            let id = self.shell.ws.active().id;
            let frame = self.ctx.cumulative_frame_nr();
            let view = self.shell.active_view(id);
            if view.words_open(frame) {
                view.words_items()
            } else {
                Vec::new()
            }
        }

        /// Frames until `done` (the indexer runs on its own thread).
        fn until(&mut self, what: &str, done: impl Fn(&mut Self) -> bool) {
            let deadline = Instant::now() + Duration::from_secs(10);
            while !done(self) {
                assert!(Instant::now() < deadline, "waited for {what}");
                std::thread::sleep(Duration::from_millis(20));
                self.frame(Vec::new());
            }
        }
    }

    fn text(t: &str) -> Event {
        Event::Text(t.into())
    }

    fn esc() -> Event {
        Event::Key {
            key: Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }
    }

    /// Brackets close in the same files, but not before they are
    /// highlighted, and not with the setting off (#1132).
    #[test]
    fn brackets_close_in_code_files_once_highlighted() {
        let mut h = H::new(Settings::default());
        for name in ["a.txt", "b.md"] {
            h.open(name, "");
            h.frame(vec![text("(")]);
            assert_eq!(h.shell.editor().document().text(), "(", "{name}");
        }
        h.open("c.c", "/* a */ ");
        h.until("the highlighting", |h| {
            let id = h.shell.ws.active().id;
            h.shell.pair_rules(id).unwrap().spans_at.is_some()
        });
        h.frame(vec![text("(")]);
        h.frame(vec![text("\"")]);
        h.frame(vec![text("[")]);
        assert_eq!(h.shell.editor().document().text(), "/* a */ (\"[\")");
        h.shell.settings.close_pairs = false;
        assert!(h.shell.pair_rules(h.shell.ws.active().id).is_none());
    }

    /// By itself only in saved code, configuration and data files up to
    /// the highlighting limit, with the setting on (#465 G1 finding 3).
    #[test]
    fn list_opens_by_itself_only_in_code_files_up_to_the_limit() {
        let mut h = H::new(Settings::default());
        assert!(!h.auto(), "untitled");
        for (name, auto) in [
            ("a.rs", true),
            ("b.json", true),
            ("c.toml", true),
            ("d.md", false),
            ("e.txt", false),
        ] {
            h.open(name, "fn main() {}\n");
            assert_eq!(h.auto(), auto, "{name}");
        }
        let big = format!("// {}\n", "x".repeat(MAX_BYTES));
        h.open("big.rs", &big);
        assert!(!h.auto(), "over the highlighting limit");
        let mut off = H::new(Settings {
            suggest_words: false,
            ..Settings::default()
        });
        off.open("a.rs", "fn main() {}\n");
        assert!(!off.auto(), "setting off");
    }

    /// Nothing is indexed before typing: no thread at start-up or for
    /// opening and reading files, nor for typing in prose.
    #[test]
    fn nothing_is_indexed_until_code_is_typed_in() {
        let mut h = H::new(Settings::default());
        h.open("notes.txt", "configure config\n");
        h.open("a.rs", "fn configure() {}\n");
        assert!(h.shell.words.indexer.is_none(), "opening");
        h.shell.ws.activate(0);
        h.shell.focus_active();
        h.frame(Vec::new());
        h.frame(vec![text("con")]);
        assert!(h.shell.words.indexer.is_none(), "typing in prose");
        h.shell.ws.activate(1);
        h.shell.focus_active();
        h.frame(Vec::new());
        h.frame(vec![text("x")]);
        assert!(h.shell.words.indexer.is_some(), "typing in code");
    }

    /// Typing in a code file: indexed after the pause, then the list
    /// opens with the words of both tabs and the keywords; Esc closes it
    /// and leaves distraction-free mode alone.
    #[test]
    fn typing_in_code_suggests_words_and_esc_closes_only_the_list() {
        let mut h = H::new(Settings::default());
        h.open("other.rs", "fn consolidate() {}\n");
        h.frame(vec![text("\n")]);
        // A Markdown tab is not indexed (prose, never typed in).
        h.open("notes.md", "contour\n");
        h.open("a.rs", "fn configure() {}\nlet config = 1;\n");
        h.frame(vec![text("\n")]);
        let id = h.shell.ws.active().id;
        h.until("the index", |h| {
            h.shell.words.indexes.contains_key(&id) && h.shell.words.indexes.len() == 2
        });
        h.shell
            .dispatch(MenuAction::DistractionFree, &h.ctx.clone());
        h.frame(Vec::new());
        h.frame(vec![text("con")]);
        assert_eq!(
            h.list(),
            ["config", "configure", "consolidate", "const", "continue"]
        );
        h.frame(vec![esc()]);
        assert!(h.list().is_empty(), "Esc closed the list");
        assert!(h.shell.focus_mode.is_some(), "and nothing else");
        h.frame(vec![esc()]);
        assert!(h.shell.focus_mode.is_none(), "the next Esc leaves the mode");
    }

    /// Complete Word in prose: the index is built at once (no pause), a
    /// single word is inserted; nothing found says so.
    #[test]
    fn complete_word_in_prose_builds_the_index_at_once() {
        let mut h = H::new(Settings::default());
        h.open("notes.txt", "Remember the extraordinary\n");
        h.frame(vec![text("ext")]);
        assert!(h.shell.words.indexer.is_none());
        h.shell.dispatch(MenuAction::CompleteWord, &h.ctx.clone());
        // At once: the tab is sent on the next frame as waited for (a
        // `now` job, which the indexer builds without the typing pause;
        // completion's indexer_builds_after_a_pause_and_at_once_on_demand
        // tests that part). Checked as state, not as a wall-clock limit,
        // which failed under the whole workspace's load (as #701).
        let id = h.shell.ws.active().id;
        assert_eq!(h.shell.words.pending, Some(id));
        h.frame(Vec::new());
        assert!(
            h.shell.words.indexes.contains_key(&id) || h.shell.words.requested.contains_key(&id),
            "sent on the first frame"
        );
        h.until("the word", |h| {
            h.shell
                .editor()
                .document()
                .text()
                .ends_with("extraordinary")
        });
        h.frame(vec![text(" zzq")]);
        h.shell.dispatch(MenuAction::CompleteWord, &h.ctx.clone());
        h.frame(Vec::new());
        h.frame(Vec::new());
        assert_eq!(
            h.shell.status.as_ref().map(|s| s.0.as_str()),
            Some("No suggestions")
        );
    }

    /// A click on a row accepts it in the real window: the press over the
    /// list does not take the focus from the editor (no test refocusing
    /// here), and the editor keeps it.
    #[test]
    fn clicking_a_row_accepts_and_the_editor_keeps_focus() {
        let mut h = H::new(Settings::default());
        h.open("a.rs", "fn configure() {}\nlet config = 1;\n");
        h.frame(vec![text("\n")]);
        let id = h.shell.ws.active().id;
        h.until("the index", |h| h.shell.words.indexes.contains_key(&id));
        h.frame(vec![text("con")]);
        let out = h.frame(Vec::new());
        assert_eq!(h.list(), ["config", "configure", "const", "continue"]);
        let update = out.platform_output.accesskit_update.unwrap();
        let row = update
            .nodes
            .iter()
            .find(|(_, n)| {
                n.role() == egui::accesskit::Role::ListBoxOption && n.label() == Some("configure")
            })
            .and_then(|(_, n)| n.bounds())
            .expect("the configure row");
        let at = egui::pos2(
            ((row.x0 + row.x1) / 2.0) as f32,
            ((row.y0 + row.y1) / 2.0) as f32,
        );
        let button = |pressed| Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        h.frame(vec![Event::PointerMoved(at)]);
        h.frame(vec![button(true)]);
        h.frame(vec![button(false)]);
        h.frame(Vec::new());
        assert!(
            h.shell.editor().document().text().ends_with("\nconfigure"),
            "{:?}",
            h.shell.editor().document().text()
        );
        assert!(h.list().is_empty());
        let editor = h.shell.active_view(id).widget_id.unwrap();
        assert!(h.ctx.memory(|m| m.has_focus(editor)), "focus stays");
    }

    /// The word being typed is not indexed from the caret, so a pause in
    /// the middle of a word never suggests the half-typed word back.
    #[test]
    fn the_half_typed_word_is_not_suggested() {
        let mut h = H::new(Settings::default());
        h.open("a.rs", "fn zebra_crossing() {}\n");
        h.frame(vec![text("zebr")]);
        let id = h.shell.ws.active().id;
        let rev = h.shell.editor().document().revision();
        h.until("the index", |h| {
            h.shell
                .words
                .indexes
                .get(&id)
                .is_some_and(|(r, _)| *r == rev)
        });
        h.frame(vec![text(" ")]);
        h.frame(vec![text("zeb")]);
        assert_eq!(h.list(), ["zebra_crossing"], "not the half-typed zebr");
    }

    /// A tab in a user-defined language gets that language's words as
    /// keywords (#494), and new ones once the language is read again.
    #[test]
    fn user_language_keywords_are_suggested_and_follow_a_reload() {
        let mut h = H::with_settings_dir();
        let folder = h.dir.path().join(text3_app::languages::FOLDER);
        std::fs::create_dir_all(&folder).unwrap();
        let def = folder.join("pascal.language");
        let pascal =
            |kw: &str| format!("name = Pascal\nextensions = pas\nkeywords = begin end {kw}\n");
        std::fs::write(&def, pascal("procedure")).unwrap();
        std::fs::write(
            folder.join("other.language"),
            "name = Other\nextensions = oth\nkeywords = alpha beta\n",
        )
        .unwrap();
        let ctx = h.ctx.clone();
        h.shell.start_user_languages(&ctx);
        h.until("the languages", |h| h.shell.user_langs.list.len() == 2);
        // A bundled-language tab and one in a language that stays the
        // same: their keywords are not built again on a reload.
        let mut kept = Vec::new();
        for name in ["kept.rs", "kept.oth"] {
            h.open(name, "fn x() {}\n");
            h.frame(vec![text("\n")]);
            kept.push(h.shell.ws.active().id);
        }
        h.open("demo.pas", "begin\nend\n");
        assert!(h.auto(), "the list opens by itself in a user language");
        h.frame(vec![text("\n")]);
        let id = h.shell.ws.active().id;
        h.until("the index", |h| h.shell.words.indexes.contains_key(&id));
        h.frame(vec![text("pro")]);
        assert_eq!(h.list(), ["procedure"]);
        h.frame(vec![esc()]);
        h.until("every index", |h| {
            h.shell.words.requested.len() == 3
                && h.shell
                    .words
                    .requested
                    .iter()
                    .all(|(t, (r, _))| h.shell.words.indexes.get(t).map(|x| x.0) == Some(*r))
        });
        // Keyword index, word index and request of the kept tabs: a tab
        // sent again gets a new word index.
        type Kept = Vec<(Arc<WordIndex>, Arc<WordIndex>, Revision)>;
        let snapshot = |h: &H| -> Kept {
            kept.iter()
                .map(|t| {
                    (
                        h.shell.words.keywords[t].clone(),
                        h.shell.words.indexes[t].1.clone(),
                        h.shell.words.requested[t].0,
                    )
                })
                .collect()
        };
        let kept_before = snapshot(&h);
        // Edited elsewhere; the language menu reads the folder again.
        let before = h.shell.words.keywords[&id].clone();
        std::fs::write(&def, pascal("program")).unwrap();
        h.shell.refresh_user_languages();
        // Use the read without a frame (nothing sent yet): only the tab
        // whose language changed is to be sent again.
        let old = h.shell.user_langs.list.clone();
        let deadline = Instant::now() + Duration::from_secs(10);
        while h
            .shell
            .user_langs
            .list
            .iter()
            .zip(&old)
            .all(|(a, b)| Arc::ptr_eq(a, b))
        {
            assert!(Instant::now() < deadline, "waited for the read");
            std::thread::sleep(Duration::from_millis(2));
            h.shell.poll_user_languages();
        }
        assert!(!h.shell.words.requested.contains_key(&id), "Pascal changed");
        for t in &kept {
            assert!(h.shell.words.requested.contains_key(t), "kept tab {t}");
        }
        h.until("the new keywords", |h| {
            h.shell
                .words
                .keywords
                .get(&id)
                .is_some_and(|k| !Arc::ptr_eq(k, &before))
        });
        h.frame(vec![text(" ")]);
        h.frame(vec![text("pro")]);
        assert_eq!(h.list(), ["program"]);
        for ((k0, w0, r0), (k1, w1, r1)) in kept_before.iter().zip(snapshot(&h)) {
            assert!(Arc::ptr_eq(k0, &k1), "the same keyword index");
            assert!(Arc::ptr_eq(w0, &w1), "the same word index");
            assert_eq!(*r0, r1, "not sent again");
        }
    }

    /// Other tabs' indexes stay under the budget: the least recently
    /// active go first, the active tab's never.
    #[test]
    fn other_tabs_indexes_are_evicted_least_recently_used_first() {
        let mut w = WordState::default();
        let idx = |n: usize| {
            let text: String = (0..n).map(|i| format!("word{i} ")).collect();
            Arc::new(WordIndex::build(&text, 50_000))
        };
        for (tab, words, used) in [(1, 30, 5), (2, 30, 1), (3, 30, 9), (4, 100, 0)] {
            w.wanted.insert(tab);
            w.indexes.insert(tab, (Revision(0), idx(words)));
            w.used.insert(tab, used);
        }
        // Tab 4 is active: the others hold 90 words.
        w.evict(4, 60);
        let mut left: Vec<TabId> = w.indexes.keys().copied().collect();
        left.sort();
        assert_eq!(left, [1, 3, 4], "tab 2 was used longest ago");
        assert!(
            !w.wanted.contains(&2),
            "and is indexed again only if typed in"
        );
        w.evict(4, 0);
        assert_eq!(w.indexes.keys().copied().collect::<Vec<_>>(), [4]);
    }
}
