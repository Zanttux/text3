use super::*;

/// The whole window, headless, in Vim key mode (#959).
struct Win {
    shell: Shell,
    ctx: egui::Context,
    frame: eframe::Frame,
    time: f64,
}

impl Win {
    fn new(vim: bool) -> Self {
        let shell = Shell::new(
            Workspace::new(None),
            Localizer::new(&["en-US"]).unwrap(),
            Vec::new(),
            0,
            None,
            Settings {
                vim_keys: vim,
                ..Settings::default()
            },
            None,
        );
        let ctx = egui::Context::default();
        theme::install(&ctx);
        ctx.enable_accesskit();
        let mut w = Self {
            shell,
            ctx,
            frame: eframe::Frame::_new_kittest(),
            time: 0.0,
        };
        for _ in 0..5 {
            w.frame(Vec::new());
        }
        w
    }

    /// One frame; the accessibility labels it drew.
    fn frame(&mut self, events: Vec<egui::Event>) -> Vec<String> {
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
        let (shell, frame) = (&mut self.shell, &mut self.frame);
        let mut out = self
            .ctx
            .run_ui(input, |ui| eframe::App::ui(shell, ui, frame));
        out.textures_delta.clear();
        out.platform_output
            .accesskit_update
            .map(|u| {
                u.nodes
                    .into_iter()
                    .filter_map(|(_, n)| n.label().map(str::to_owned))
                    .collect()
            })
            .unwrap_or_default()
    }

    fn type_char(&mut self, c: char) -> Vec<String> {
        self.frame(vec![egui::Event::Text(c.to_string())])
    }
}

#[test]
fn standard_mode_has_no_mode_segment_and_types_text() {
    let mut w = Win::new(false);
    let labels = w.type_char('x');
    assert_eq!(w.shell.editor().document().text(), "x");
    assert!(!labels.iter().any(|l| l.ends_with(" mode")));
    assert!(w.shell.vim_status(w.shell.ws.active().id).is_none());
}

#[test]
fn vim_mode_segment_follows_the_mode_and_pending_keys() {
    let mut w = Win::new(true);
    let id = w.shell.ws.active().id;
    // Starts in Normal: typing is a command, not text.
    let labels = w.type_char('x');
    assert_eq!(w.shell.editor().document().text(), "");
    assert!(labels.iter().any(|l| l == "Normal mode"), "{labels:?}");
    assert_eq!(
        w.shell.vim_status(id),
        Some(("NORMAL".into(), "Normal mode".into()))
    );
    w.type_char('2');
    w.type_char('d');
    assert_eq!(
        w.shell.vim_status(id),
        Some(("NORMAL 2d".into(), "Normal mode, 2d".into()))
    );
    w.frame(vec![egui::Event::Key {
        key: egui::Key::Escape,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }]);
    assert!(
        w.ctx.memory(|m| m.focused()).is_some(),
        "Esc is the layer's key, not a way out of the editor"
    );
    w.type_char('i');
    w.frame(Vec::new());
    assert_eq!(
        w.shell.vim_status(id),
        Some(("INSERT".into(), "Insert mode".into()))
    );
    w.type_char('m');
    assert_eq!(w.shell.editor().document().text(), "m");
    let labels = w.frame(Vec::new());
    assert!(labels.iter().any(|l| l == "Insert mode"), "{labels:?}");
}

#[test]
fn the_palette_command_toggles_the_key_mode_and_it_is_saved() {
    let dir = tempfile::tempdir().unwrap();
    let mut w = Win::new(false);
    w.shell.settings_dir = Some(dir.path().to_owned());
    let ctx = w.ctx.clone();
    w.shell.dispatch(MenuAction::VimMode, &ctx);
    assert!(w.shell.settings.vim_keys);
    assert!(Settings::load(dir.path()).vim_keys, "persisted");
    w.frame(Vec::new());
    w.type_char('x');
    assert_eq!(w.shell.editor().document().text(), "", "Normal mode");
    w.shell.dispatch(MenuAction::VimMode, &ctx);
    assert!(!Settings::load(dir.path()).vim_keys);
    w.frame(Vec::new());
    w.type_char('x');
    assert_eq!(w.shell.editor().document().text(), "x");
}

#[test]
fn a_too_large_count_shows_a_status_notice() {
    let mut w = Win::new(true);
    w.type_char('i');
    w.type_char('a');
    w.frame(vec![egui::Event::Key {
        key: egui::Key::Escape,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }]);
    for c in "yy99999999999p".chars() {
        w.type_char(c);
    }
    let msg = w.shell.t("vim-too-large", &[]);
    assert_eq!(w.shell.status, Some((msg, true)));
}

// ---- search and the command line (#960) ----

fn key(k: egui::Key) -> egui::Event {
    egui::Event::Key {
        key: k,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }
}

impl Win {
    fn with_text(text: &str) -> Self {
        let mut w = Win::new(true);
        w.shell
            .editor_mut()
            .execute(Command::Insert(text.to_owned()));
        w.shell.editor_mut().set_selection(0, 0);
        w.frame(Vec::new());
        w
    }

    fn caret(&self) -> usize {
        self.shell.editor().selections().primary().head
    }

    /// Type `text` into the open prompt, a frame per key, then Enter.
    fn line(&mut self, opener: char, text: &str) {
        self.type_char(opener);
        self.frame(Vec::new());
        for c in text.chars() {
            self.type_char(c);
        }
        self.frame(Vec::new());
        self.frame(vec![key(egui::Key::Enter)]);
        self.frame(Vec::new());
    }
}

#[test]
fn slash_search_jumps_forward_and_wraps_with_n() {
    let mut w = Win::with_text("foo a foo b foo");
    w.line('/', "foo");
    assert_eq!(w.caret(), 6, "the next match after the caret");
    assert!(w.shell.vim_prompt.is_none());
    w.type_char('n');
    assert_eq!(w.caret(), 12);
    w.type_char('n');
    assert_eq!(w.caret(), 0, "wraps to the top");
    w.type_char('N');
    assert_eq!(w.caret(), 12, "N goes the other way and wraps");
    assert_eq!(
        w.shell.status,
        Some((
            w.shell.t(
                "find-count-current",
                &[("current", 3.into()), ("total", 3.into())]
            ),
            false
        ))
    );
}

#[test]
fn question_mark_searches_backward_and_n_follows_it() {
    let mut w = Win::with_text("foo a foo b foo");
    w.shell.editor_mut().set_selection(13, 13);
    w.frame(Vec::new());
    w.line('?', "foo");
    assert_eq!(w.caret(), 12);
    w.type_char('n');
    assert_eq!(w.caret(), 6, "n keeps the backward direction");
    w.type_char('N');
    assert_eq!(w.caret(), 12);
}

#[test]
fn the_search_moves_as_you_type_and_esc_goes_back() {
    let mut w = Win::with_text("one\ntwo\nthree");
    w.shell.editor_mut().set_selection(1, 1);
    w.frame(Vec::new());
    w.type_char('/');
    w.frame(Vec::new());
    w.type_char('t');
    w.type_char('h');
    w.frame(Vec::new());
    assert_eq!(w.caret(), 8, "incremental: already on `three`");
    assert!(w.shell.find.open, "Find holds the matches and highlights");
    w.frame(vec![key(egui::Key::Escape)]);
    w.frame(Vec::new());
    assert!(w.shell.vim_prompt.is_none());
    assert_eq!(w.caret(), 1, "Esc cancels");
    assert!(!w.shell.find.open, "Find is as it was");
    assert_eq!(w.shell.editor().document().text(), "one\ntwo\nthree");
}

#[test]
fn a_missing_pattern_says_so_and_stays_put() {
    let mut w = Win::with_text("abc");
    w.line('/', "zzz");
    assert_eq!(w.caret(), 0);
    assert_eq!(
        w.shell.status,
        Some((
            w.shell.t("vim-not-found", &[("pattern", "zzz".into())]),
            true
        ))
    );
    // n with nothing found again says it as well.
    w.type_char('n');
    assert!(w.shell.status.as_ref().is_some_and(|(_, e)| *e));
}

#[test]
fn n_without_a_search_says_there_is_none() {
    let mut w = Win::with_text("abc");
    w.type_char('n');
    assert_eq!(
        w.shell.status,
        Some((w.shell.t("vim-no-search", &[]), true))
    );
}

#[test]
fn the_prompt_is_a_named_text_field_and_results_are_announced() {
    let mut w = Win::with_text("foo foo");
    w.type_char('/');
    let labels = w.frame(Vec::new());
    assert!(labels.iter().any(|l| l == "Search"), "{labels:?}");
    w.type_char('f');
    w.type_char('o');
    w.frame(Vec::new());
    let mut spoken = Vec::new();
    for _ in 0..40 {
        spoken = w.frame(Vec::new());
        if spoken.iter().any(|l| l.contains('2')) {
            break;
        }
    }
    assert!(
        spoken.iter().any(|l| l.contains('2')),
        "count read out: {spoken:?}"
    );
    w.type_char('?');
    // Esc, then the colon line has its own name.
    w.frame(vec![key(egui::Key::Escape)]);
    w.frame(Vec::new());
    w.type_char(':');
    let labels = w.frame(Vec::new());
    assert!(labels.iter().any(|l| l == "Command line"), "{labels:?}");
}

#[test]
fn colon_number_goes_to_the_line() {
    let mut w = Win::with_text("a\nb\nc\nd\ne");
    w.line(':', "4");
    assert_eq!(w.caret(), 6);
    w.line(':', "999");
    assert_eq!(w.caret(), 8, "past the end is the last line");
    w.line(':', "1");
    assert_eq!(w.caret(), 0);
}

#[test]
fn colon_w_saves_a_dirty_file() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("a.txt");
    std::fs::write(&path, "old").unwrap();
    let mut w = Win::new(true);
    w.shell.open(&path);
    w.frame(Vec::new());
    w.type_char('A');
    w.type_char('!');
    w.frame(vec![key(egui::Key::Escape)]);
    assert!(w.shell.editor().document().is_dirty());
    w.line(':', "w");
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "old!");
    assert!(!w.shell.editor().document().is_dirty());
}

#[test]
fn colon_q_on_a_dirty_file_shows_the_dialog_and_discards_nothing() {
    let mut w = Win::new(true);
    w.type_char('i');
    w.type_char('x');
    w.frame(vec![key(egui::Key::Escape)]);
    w.line(':', "q");
    assert!(matches!(w.shell.dialog, Some(Dialog::Unsaved(_))));
    assert_eq!(w.shell.editor().document().text(), "x");
    // `:q!` is not a command: it must not discard.
    w.shell.dialog = None;
    w.line(':', "q!");
    assert!(w.shell.dialog.is_none());
    assert_eq!(w.shell.editor().document().text(), "x");
}

#[test]
fn colon_q_on_a_clean_tab_closes_it_and_wq_saves_first() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("a.txt");
    std::fs::write(&path, "old").unwrap();
    let mut w = Win::new(true);
    w.shell.open(&path);
    w.frame(Vec::new());
    let before = w.shell.ws.tabs().len();
    w.type_char('x');
    w.line(':', "wq");
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "ld");
    assert!(w.shell.dialog.is_none());
    assert_eq!(
        w.shell.ws.tabs().len(),
        before,
        "closed; the last tab leaves a new empty one"
    );
    assert!(
        w.shell.editor().file().is_none(),
        "the saved file's tab is gone"
    );
}

#[test]
fn colon_e_opens_a_path() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("b.txt");
    std::fs::write(&path, "bee").unwrap();
    let mut w = Win::new(true);
    w.line(':', &format!("e {}", path.display()));
    assert_eq!(w.shell.editor().document().text(), "bee");
}

#[test]
fn an_unknown_command_gets_a_localized_notice() {
    let mut w = Win::with_text("abc");
    w.line(':', "wat");
    assert_eq!(
        w.shell.status,
        Some((
            w.shell.t("vim-not-a-command", &[("text", "wat".into())]),
            true
        ))
    );
    assert_eq!(w.shell.editor().document().text(), "abc");
}

#[test]
fn with_vim_off_the_keys_are_text_and_no_prompt_exists() {
    let mut w = Win::new(false);
    w.type_char('/');
    w.type_char(':');
    assert_eq!(w.shell.editor().document().text(), "/:");
    assert!(w.shell.vim_prompt.is_none());
}

impl Win {
    fn content(&self) -> String {
        self.shell.editor().document().text()
    }

    fn at(text: &str, at: usize) -> Self {
        let mut w = Win::with_text(text);
        w.shell.editor_mut().set_selection(at, at);
        w.frame(Vec::new());
        w
    }

    fn keys(&mut self, keys: &str) {
        for c in keys.chars() {
            self.type_char(c);
        }
        self.frame(Vec::new());
    }

    fn esc(&mut self) {
        self.frame(vec![key(egui::Key::Escape)]);
        self.frame(Vec::new());
    }

    fn pending(&self) -> String {
        let (label, _) = self.shell.vim_status(self.shell.ws.active().id).unwrap();
        label.trim_start_matches("NORMAL").trim().to_owned()
    }
}

/// #1269: the search after an operator is its motion, not more commands.
#[test]
fn an_operator_acts_up_to_the_searched_match() {
    let mut w = Win::with_text("one two three two");
    w.keys("d");
    w.line('/', "two");
    assert_eq!(w.content(), "two three two");
    assert_eq!(w.caret(), 0);
    assert_eq!(w.pending(), "");

    let mut w = Win::at("one two three o", 14);
    w.keys("d");
    w.line('?', "two");
    assert_eq!(w.content(), "one o");
    assert_eq!(w.caret(), 4);
    // The operator's search is the one `n` repeats, backward still.
    w.keys("u");
    w.shell.editor_mut().set_selection(14, 14);
    w.frame(Vec::new());
    w.keys("n");
    assert_eq!(w.caret(), 4);
}

#[test]
fn a_deletion_up_to_a_match_is_one_undo_step() {
    let mut w = Win::with_text("one two three");
    w.keys("d");
    w.line('/', "three");
    assert_eq!(w.content(), "three");
    w.keys("u");
    assert_eq!(w.content(), "one two three");
}

#[test]
fn change_and_yank_take_the_text_up_to_the_match() {
    let mut w = Win::with_text("one two three");
    w.keys("c");
    w.line('/', "two");
    w.keys("X");
    w.esc();
    assert_eq!(w.content(), "Xtwo three");
    w.keys("u");
    assert_eq!(w.content(), "one two three", "change and typing: one step");

    let mut w = Win::with_text("one two three");
    w.keys("y");
    w.line('/', "two");
    assert_eq!(w.content(), "one two three");
    assert_eq!(w.caret(), 0);
    w.keys("P");
    assert_eq!(w.content(), "one one two three");
}

#[test]
fn a_count_picks_the_match() {
    for keys in ["d2", "2d"] {
        let mut w = Win::with_text("a x b x c");
        w.keys(keys);
        assert_eq!(w.pending(), keys);
        w.line('/', "x");
        assert_eq!(w.content(), "x c", "{keys}");
    }
}

#[test]
fn an_operator_steps_with_n_and_capital_n() {
    let mut w = Win::at("x a x b x", 0);
    w.line('/', "x");
    assert_eq!(w.caret(), 4);
    w.keys("dn");
    assert_eq!(w.content(), "x a x");
    w.keys("u");
    w.shell.editor_mut().set_selection(4, 4);
    w.frame(Vec::new());
    w.keys("dN");
    assert_eq!(w.content(), "x b x");
    w.keys("u");
    assert_eq!(w.content(), "x a x b x");
    w.shell.editor_mut().set_selection(0, 0);
    w.frame(Vec::new());
    w.keys("c2n");
    w.keys("Z");
    w.esc();
    assert_eq!(w.content(), "Zx");
    w.keys("u");
    w.shell.editor_mut().set_selection(0, 0);
    w.frame(Vec::new());
    w.keys("ynP");
    assert_eq!(w.content(), "x a x a x b x");
}

/// Vim's exclusive motion that ends at a line's start: whole lines when the
/// operator began in the indent, otherwise up to the line before it.
#[test]
fn a_match_at_a_line_start_keeps_the_line_break_or_takes_whole_lines() {
    for nl in ["\n", "\r\n"] {
        let text = format!("one two{nl}three{nl}four{nl}");
        let mut w = Win::at(&text, 4);
        w.keys("d");
        w.line('/', "three");
        assert_eq!(w.content(), format!("one {nl}three{nl}four{nl}"));
        let mut w = Win::at(&text, 0);
        w.keys("d");
        w.line('/', "four");
        assert_eq!(w.content(), format!("four{nl}"));
        w.keys("u");
        assert_eq!(w.content(), text);
    }
}

#[test]
fn escape_and_a_miss_leave_nothing_changed_or_pending() {
    for text in ["tw", "zzz", ""] {
        let mut w = Win::with_text("one two");
        w.keys("d");
        w.type_char('/');
        w.frame(Vec::new());
        w.keys(text);
        if text == "tw" {
            w.esc();
        } else {
            w.frame(vec![key(egui::Key::Enter)]);
            w.frame(Vec::new());
        }
        assert_eq!(w.content(), "one two", "{text}");
        assert_eq!(w.caret(), 0);
        assert_eq!(w.pending(), "");
        // The next command is on its own, and `.` repeats only that.
        w.keys("x");
        assert_eq!(w.content(), "ne two");
        w.keys(".");
        assert_eq!(w.content(), "e two");
    }
    for keys in ["dn", "cN", "yn"] {
        let mut w = Win::with_text("one two");
        w.keys(keys);
        assert_eq!(w.content(), "one two", "no earlier search: {keys}");
        // A `c` takes what would have been typed for it (#1276).
        if keys == "cN" {
            assert_eq!(w.pending(), "c\u{2026}");
            w.esc();
        }
        assert_eq!(w.pending(), "");
        w.keys("x");
        assert_eq!(w.content(), "ne two");
    }
}

/// `.` does not repeat a search motion, nor an older change in its place.
#[test]
fn the_dot_after_a_search_operator_does_nothing() {
    let mut w = Win::with_text("ab cd ef");
    w.keys("x");
    w.keys("d");
    w.line('/', "cd");
    assert_eq!(w.content(), "cd ef");
    w.keys(".");
    assert_eq!(w.content(), "cd ef");
}

/// A search left behind (another tab, the prompt gone) takes its operator.
#[test]
fn a_search_left_for_another_tab_drops_the_operator() {
    let mut w = Win::with_text("one two");
    w.keys("d");
    w.type_char('/');
    w.frame(Vec::new());
    w.keys("tw");
    let ctx = w.ctx.clone();
    w.shell.dispatch(MenuAction::New, &ctx);
    w.frame(Vec::new());
    w.frame(Vec::new());
    assert!(w.shell.vim_prompt.is_none());
    w.shell.dispatch(MenuAction::PrevTab, &ctx);
    w.frame(Vec::new());
    w.frame(Vec::new());
    assert_eq!(w.content(), "one two");
    assert_eq!(w.pending(), "");
    w.shell.editor_mut().set_selection(0, 0);
    w.frame(Vec::new());
    w.keys("x");
    assert_eq!(w.content(), "ne two");
}

impl Win {
    fn click(&mut self, pos: egui::Pos2) {
        let button = |pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        // Apart from the click before, or the two are a double click.
        self.time += 1.0;
        self.frame(vec![egui::Event::PointerMoved(pos)]);
        self.frame(vec![button(true)]);
        self.frame(vec![button(false)]);
        self.frame(Vec::new());
        self.frame(Vec::new());
    }

    /// Click below the text of the pane in `slot`: its caret goes to the end.
    fn click_text(&mut self, slot: usize) {
        let id = self.shell.ws.active().id;
        let widget = self.shell.slot_view(slot, id).widget_id.unwrap();
        let rect = self.ctx.read_response(widget).unwrap().rect;
        self.click(egui::pos2(rect.center().x, rect.bottom() - 20.0));
    }

    /// Click the search prompt's field, wherever it is drawn.
    fn click_prompt(&mut self) {
        self.time += 0.05;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1000.0, 600.0),
            )),
            time: Some(self.time),
            ..Default::default()
        };
        let (shell, frame) = (&mut self.shell, &mut self.frame);
        let mut out = self
            .ctx
            .run_ui(input, |ui| eframe::App::ui(shell, ui, frame));
        out.textures_delta.clear();
        let bounds = out.platform_output.accesskit_update.and_then(|u| {
            u.nodes
                .into_iter()
                .find(|(_, n)| n.label() == Some("Search"))
                .and_then(|(_, n)| n.bounds())
        });
        // The prompt may be gone, as it should when its operator is.
        if let Some(b) = bounds {
            self.click(egui::pos2(b.x0 as f32 + 5.0, (b.y0 + b.y1) as f32 / 2.0));
        }
    }

    fn enter(&mut self) {
        self.frame(vec![key(egui::Key::Enter)]);
        self.frame(Vec::new());
    }

    fn slot(&self) -> usize {
        self.shell.split.as_ref().map_or(0, |s| s.focused().slot)
    }

    /// `d/TAR`, not yet accepted.
    fn open_delete(&mut self, pattern: &str) {
        self.keys("d");
        self.type_char('/');
        self.frame(Vec::new());
        self.keys(pattern);
    }
}

const PANES: &str = "aaa\nbbb\nccc\nTARGET x";

/// An operator waiting in one pane is not for a search opened in another.
#[test]
fn an_operator_of_one_pane_is_not_used_by_another_panes_search() {
    let mut w = Win::with_text(PANES);
    w.shell.split_pane(Direction::Right);
    for _ in 0..3 {
        w.frame(Vec::new());
    }
    assert_eq!(w.slot(), 0);
    w.keys("d");
    w.type_char('/');
    w.frame(Vec::new());
    w.click_text(1);
    assert_eq!(w.slot(), 1);
    w.keys("gg");
    w.open_plain("TAR");
    w.click_text(0);
    assert_eq!(w.slot(), 0);
    w.click_prompt();
    w.enter();
    assert_eq!(w.content(), PANES);
    assert_eq!(w.pending(), "");
}

/// The other pane and back again, with nothing else done there.
#[test]
fn leaving_the_pane_drops_the_operator() {
    let mut w = Win::with_text(PANES);
    w.shell.split_pane(Direction::Right);
    for _ in 0..3 {
        w.frame(Vec::new());
    }
    w.open_delete("TAR");
    w.click_text(1);
    assert_eq!(w.pending(), "");
    w.click_text(0);
    w.click_prompt();
    w.enter();
    assert_eq!(w.content(), PANES);
}

#[test]
fn clicking_elsewhere_in_the_text_drops_the_operator() {
    let mut w = Win::with_text(PANES);
    w.open_delete("TAR");
    w.click_text(0);
    let moved = w.caret();
    assert_eq!(w.pending(), "", "the status bar's `d` goes too");
    w.click_prompt();
    w.enter();
    assert_eq!(w.content(), PANES);
    assert_eq!(w.caret(), moved);
}

/// Find's field is shared: the operator goes by what its prompt says.
#[test]
fn an_operator_searches_for_what_its_own_prompt_says() {
    let mut w = Win::with_text("one two three");
    w.open_delete("two");
    w.shell.find.query.pattern = "three".into();
    w.frame(Vec::new());
    w.enter();
    assert_eq!(w.content(), "two three");
}

#[test]
fn a_text_changed_under_the_prompt_drops_the_operator_and_keeps_the_prompt() {
    let mut w = Win::with_text("one two three");
    w.open_delete("t");
    let at = w.caret();
    // As a reload that keeps the caret would.
    w.shell.editor_mut().replace_range(13..13, "!");
    w.shell.editor_mut().set_selection(at, at);
    w.frame(Vec::new());
    assert_eq!(w.pending(), "");
    // The rest of the pattern is still a pattern: `o` opens no line.
    w.keys("wo");
    w.enter();
    assert_eq!(w.content(), "one two three!");
    assert_eq!(w.caret(), 4, "a plain search now");
    assert!(w.shell.vim_prompt.is_none());
}

impl Win {
    /// `/pattern`, not yet accepted.
    fn open_plain(&mut self, pattern: &str) {
        self.type_char('/');
        self.frame(Vec::new());
        self.keys(pattern);
    }
}

// ---- unsupported keys, text objects, f and t, Visual search (#1276) ----

#[test]
fn visual_search_extends_the_selection_instead_of_running_the_pattern() {
    let mut w = Win::with_text("one bad two");
    w.keys("v");
    w.line('/', "bad");
    assert_eq!(
        w.content(),
        "one bad two",
        "`d` of the pattern is no command"
    );
    let sel = w.shell.editor().selections().primary();
    assert_eq!((sel.anchor, sel.head), (0, 5), "up to and with the `b`");
    w.keys("d");
    assert_eq!(w.content(), "ad two");
}

#[test]
fn a_quoted_text_object_is_changed() {
    let mut w = Win::at("say \"old words\" now", 6);
    w.keys("ci\"foo");
    assert_eq!(w.content(), "say \"foo\" now");
}

/// Every key the issue names: it works as in Vim or changes nothing, and
/// what belongs to it never runs as a command.
#[test]
fn a_key_after_an_operator_never_lets_its_arguments_run_as_commands() {
    const TEXT: &str = "one two (three)";
    for (keys, want) in [
        ("dfo", " (three)"),
        ("dto", "o (three)"),
        ("dFo", "one two (three)"),
        ("dTo", "one two (three)"),
        ("diw", " two (three)"),
        ("daw", "two (three)"),
        ("dix", "one two (three)"),
        ("dax", "one two (three)"),
        ("d^", "one two (three)"),
        ("d%", "one two (three)"),
        ("d{", "one two (three)"),
        ("d}", "one two (three)"),
        ("d*", "one two (three)"),
        ("d'x", "one two (three)"),
        ("drx", "one two (three)"),
        (">iw", "one two (three)"),
        ("gUiw", "one two (three)"),
        ("rx", "one two (three)"),
        ("ma", "one two (three)"),
    ] {
        let mut w = Win::with_text(TEXT);
        w.keys(keys);
        assert_eq!(w.content(), want, "{keys}");
        assert_eq!(w.pending(), "", "{keys}");
    }
    // `d:` opens the command line, whose command does not run.
    for opener in ["d", "v"] {
        let mut w = Win::with_text(TEXT);
        w.keys(opener);
        w.line(':', "wq");
        assert_eq!(w.content(), TEXT, "{opener}:");
        assert!(w.shell.vim_prompt.is_none());
    }
}

impl Win {
    fn selected(&self) -> (usize, usize) {
        let sel = self.shell.editor().selections().primary();
        (sel.anchor, sel.head)
    }
}

#[test]
fn visual_search_goes_backward_steps_with_n_and_keeps_the_selection_on_esc() {
    let mut w = Win::at("one two one two", 12);
    w.keys("v");
    w.line('?', "one");
    assert_eq!(w.selected(), (13, 8), "from the `t` back to the `o`");
    w.keys("n");
    assert_eq!(w.selected(), (13, 0));
    w.keys("N");
    assert_eq!(w.selected(), (13, 8));
    w.esc();

    // Typed and given up, missed, or empty: the selection is as it was.
    let mut w = Win::at("one two one two", 4);
    w.keys("vl");
    assert_eq!(w.selected(), (4, 6));
    w.type_char('/');
    w.frame(Vec::new());
    w.keys("one");
    assert_eq!(w.selected(), (4, 6), "nothing moves before Enter");
    w.esc();
    assert_eq!(w.selected(), (4, 6));
    w.line('/', "absent");
    assert_eq!(w.selected(), (4, 6));
    w.line('/', "");
    assert_eq!(w.selected(), (4, 6));
    // Still Visual mode; a match that starts right after the caret's
    // character is the next one.
    w.line('/', "o");
    assert_eq!(w.selected(), (4, 7));
    w.keys("d");
    assert_eq!(w.content(), "one  one two");
}

#[test]
fn visual_line_search_takes_the_lines_up_to_the_match() {
    let mut w = Win::with_text("one\ntwo\nsix\nten");
    w.keys("V");
    w.line('/', "six");
    w.keys("d");
    assert_eq!(w.content(), "ten");
}

#[test]
fn a_change_up_to_a_missing_match_takes_the_text_typed_for_it() {
    let mut w = Win::with_text("one two");
    w.keys("c");
    w.line('/', "absent");
    w.keys("dd ox");
    assert_eq!(w.content(), "one two");
    w.esc();
    w.keys("x");
    assert_eq!(w.content(), "ne two");
    // Giving the search up by hand needs no second Esc.
    w.keys("c");
    w.type_char('/');
    w.frame(Vec::new());
    w.esc();
    w.keys("x");
    assert_eq!(w.content(), "e two");
}

impl Win {
    /// Whether `message` is drawn and announced to screen readers.
    fn says(&mut self, message: &str) -> bool {
        self.frame(Vec::new());
        self.time += 0.05;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1000.0, 600.0),
            )),
            time: Some(self.time),
            ..Default::default()
        };
        let (shell, frame) = (&mut self.shell, &mut self.frame);
        let mut out = self
            .ctx
            .run_ui(input, |ui| eframe::App::ui(shell, ui, frame));
        out.textures_delta.clear();
        out.platform_output.accesskit_update.is_some_and(|u| {
            u.nodes.iter().any(|(_, n)| {
                // A label's text is its value.
                n.label().or(n.value()) == Some(message)
                    && n.live() == Some(egui::accesskit::Live::Polite)
            })
        })
    }

    fn commit(&mut self, text: &str) {
        self.frame(vec![egui::Event::Ime(egui::ImeEvent::Preedit {
            text: text.into(),
            active_range_chars: None,
        })]);
        self.frame(vec![egui::Event::Ime(egui::ImeEvent::Commit(text.into()))]);
        self.frame(Vec::new());
    }
}

#[test]
fn deaf_keys_say_so_by_name_until_esc() {
    for hidden in [false, true] {
        let mut w = Win::with_text("one two");
        if hidden {
            let ctx = w.ctx.clone();
            w.shell.dispatch(MenuAction::DistractionFree, &ctx);
            w.frame(Vec::new());
            w.shell.status = None;
        }
        let msg = w.shell.t("vim-press-esc", &[]);
        assert!(msg.starts_with("Nothing was changed."));
        w.keys("R");
        assert!(w.says(&msg), "hidden: {hidden}");
        // It stays while keys are being ignored.
        w.keys("dd ox");
        assert!(w.says(&msg), "hidden: {hidden}");
        w.esc();
        assert!(!w.says(&msg), "hidden: {hidden}");
        assert_eq!(w.pending(), "", "hidden: {hidden}");
        assert_eq!(w.content(), "one two");
        // The next Esc is distraction-free mode's own.
        assert_eq!(w.shell.focus_mode.is_some(), hidden);
        w.esc();
        assert!(w.shell.focus_mode.is_none());
    }
}

#[test]
fn a_change_that_finds_nothing_says_both_things() {
    let mut w = Win::with_text("one two");
    let press = w.shell.t("vim-press-esc", &[]);
    let not_found = w.shell.t("vim-not-found", &[("pattern", "absent".into())]);
    w.keys("c");
    w.line('/', "absent");
    let both = format!("{not_found} · {press}");
    assert!(w.says(&both));
    w.keys("dd ox");
    assert!(w.says(&both), "kept while the keys are ignored");
    w.esc();
    assert!(!w.says(&both));
    // `n` with nothing searched yet, and an empty pattern with none.
    for keys in ["cn", "c/"] {
        let mut w = Win::with_text("one two");
        let none = w.shell.t("vim-no-search", &[]);
        if keys == "cn" {
            w.keys(keys);
        } else {
            w.keys("c");
            w.line('/', "");
        }
        assert!(w.says(&format!("{none} · {press}")), "{keys}");
        w.keys("dd ox");
        assert_eq!(w.content(), "one two", "{keys}");
        w.esc();
        w.keys("x");
        assert_eq!(w.content(), "ne two", "{keys}");
    }
}

#[test]
fn an_empty_pattern_repeats_the_last_search() {
    let mut w = Win::with_text("one two one two");
    w.line('/', "two");
    w.shell.editor_mut().set_selection(0, 0);
    w.frame(Vec::new());
    w.keys("c");
    w.line('/', "");
    w.keys("X");
    assert_eq!(w.content(), "Xtwo one two");
    w.esc();
    w.keys("d");
    w.line('/', "");
    assert_eq!(w.content(), "two one two", "from the `X` to the match");
}

/// An ignored command is not run, and the user is told so.
#[test]
fn an_ignored_command_line_says_it_ran_nothing() {
    for before in ["d", "v", "!w"] {
        let mut w = Win::with_text("one two\nthree");
        w.keys(before);
        let msg = w.shell.t("vim-not-a-command", &[("text", ":w".into())]);
        if before == "!w" {
            w.line_into_open_prompt("w");
        } else {
            w.line(if before == "v" { '!' } else { ':' }, "w");
        }
        assert!(w.says(&msg), "{before}");
        assert_eq!(w.content(), "one two\nthree", "{before}");
    }
    // Nothing typed, or Esc: nothing to say.
    for text in ["", "w"] {
        let mut w = Win::with_text("one two");
        w.keys("d");
        w.type_char(':');
        w.frame(Vec::new());
        w.keys(text);
        if text.is_empty() {
            w.enter();
        } else {
            w.esc();
        }
        assert_eq!(w.shell.status, None, "{text:?}");
    }
}

impl Win {
    fn line_into_open_prompt(&mut self, text: &str) {
        self.frame(Vec::new());
        self.keys(text);
        self.enter();
    }
}

#[test]
fn a_filter_up_to_a_search_takes_its_command_line() {
    let mut w = Win::with_text("one two\nthree");
    w.keys("!");
    w.line('/', "two");
    w.line_into_open_prompt("sort");
    assert_eq!(w.content(), "one two\nthree");
    assert!(w.shell.vim_prompt.is_none());
    // And with `n`.
    w.keys("!n");
    w.line_into_open_prompt("sort");
    assert_eq!(w.content(), "one two\nthree");
    assert!(w.shell.vim_prompt.is_none());
}

/// A dead key or an input method hands over its character as a commit.
#[test]
fn a_composed_character_is_a_target_and_never_text() {
    let mut w = Win::with_text("xä-y");
    w.keys("f");
    w.commit("ä");
    assert_eq!(w.content(), "xä-y");
    assert_eq!(w.caret(), 1);
    w.keys("dt");
    w.commit("y");
    assert_eq!(w.content(), "xy");
    // More than one character is no target.
    w.keys("f");
    w.commit("ab");
    assert_eq!(w.content(), "xy");
    assert_eq!(w.pending(), "");
    // Ignored while the keys are.
    w.keys("R");
    w.commit("ä");
    assert_eq!(w.content(), "xy");
    assert_eq!(w.pending(), "R\u{2026}");
}

#[test]
fn visual_s_takes_every_selection() {
    let mut w = Win::with_text("ab ab");
    let ctx = w.ctx.clone();
    w.shell.dispatch(MenuAction::SelectAllOccurrences, &ctx);
    w.frame(Vec::new());
    w.keys("s");
    assert_eq!(w.content(), " ");
}

/// After `"a` the `d` is not a delete, at one selection or at several.
#[test]
fn a_named_register_does_not_delete_the_other_selections() {
    let mut w = Win::with_text("ab ab");
    let ctx = w.ctx.clone();
    w.shell.dispatch(MenuAction::SelectAllOccurrences, &ctx);
    w.frame(Vec::new());
    w.keys("\"ad");
    assert_eq!(w.content(), "ab ab");
}

#[test]
fn esc_ends_a_pending_command_before_it_leaves_distraction_free_mode() {
    let mut w = Win::with_text("one two");
    let ctx = w.ctx.clone();
    w.shell.dispatch(MenuAction::DistractionFree, &ctx);
    w.frame(Vec::new());
    w.keys("d");
    w.esc();
    assert!(w.shell.focus_mode.is_some());
    assert_eq!(w.pending(), "");
    w.esc();
    assert!(w.shell.focus_mode.is_none());
}

#[test]
fn visual_line_changes_take_every_selections_lines() {
    for keys in ["S", "C", "R"] {
        let mut w = Win::with_text("ab ab\ncd ab\nef");
        let ctx = w.ctx.clone();
        w.shell.dispatch(MenuAction::SelectAllOccurrences, &ctx);
        w.frame(Vec::new());
        w.keys(keys);
        w.keys("X");
        assert_eq!(w.content(), "X\nX\nef", "{keys}");
        // One undo step, as `c` on every selection.
        w.esc();
        w.esc();
        w.keys("u");
        assert_eq!(w.content(), "ab ab\ncd ab\nef", "{keys}");
    }
}

#[test]
fn a_commit_that_is_no_target_takes_the_text_of_a_change() {
    for keys in ["ci", "ca", "cf"] {
        let mut w = Win::with_text("one two");
        w.keys(keys);
        w.commit("\"f");
        assert_eq!(w.pending(), "c\u{2026}", "{keys}");
        w.keys("oo");
        assert_eq!(w.content(), "one two", "{keys}");
    }
    let mut w = Win::with_text("one two");
    w.keys("di");
    w.commit("\"f");
    assert_eq!(w.pending(), "");
}

#[test]
fn the_insert_key_is_i_in_normal_mode() {
    let mut w = Win::with_text("one two");
    w.frame(vec![key(egui::Key::Insert)]);
    w.keys("dd");
    assert_eq!(w.content(), "ddone two");
    w.esc();
    // It is no target for a command that waits for one.
    let mut w = Win::with_text("one i");
    w.keys("df");
    w.frame(vec![key(egui::Key::Insert)]);
    w.frame(Vec::new());
    assert_eq!(w.content(), "one i");
    assert_eq!(w.pending(), "");
    // Visual mode is left as it was.
    w.keys("v");
    w.frame(vec![key(egui::Key::Insert)]);
    w.keys("d");
    assert_eq!(w.content(), "ne i");
}

#[test]
fn a_macro_shows_in_the_status_bar_and_says_when_there_is_none() {
    let mut w = Win::new(true);
    for c in "qa".chars() {
        w.type_char(c);
    }
    let id = w.shell.ws.active().id;
    let (shown, said) = w.shell.vim_status(id).unwrap();
    assert_eq!(shown, "NORMAL qa\u{2026}");
    assert_eq!(said, "Normal mode, Recording macro a");
    w.type_char('q');
    assert_eq!(w.shell.vim_status(id).unwrap().0, "NORMAL");
    for (keys, said) in [
        ("@a", "There is no macro a."),
        ("@@", "There is no macro to repeat."),
    ] {
        for c in keys.chars() {
            w.type_char(c);
        }
        assert_eq!(w.shell.status.as_ref().unwrap().0, said);
    }
    // A search cannot be played back.
    for c in "qb/".chars() {
        w.type_char(c);
    }
    w.frame(vec![key(egui::Key::Escape)]);
    w.frame(Vec::new());
    w.type_char('q');
    assert_eq!(
        w.shell.status.as_ref().unwrap().0,
        "Macro b was not recorded: the mouse, menus and searches cannot be played back."
    );
}
