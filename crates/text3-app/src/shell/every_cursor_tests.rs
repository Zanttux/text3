use super::*;
use egui::accesskit::Live;
use text3_app::keymap::Keymap;

/// The whole window, headless (#1192).
struct Win {
    shell: Shell,
    ctx: egui::Context,
    frame: eframe::Frame,
    time: f64,
}

impl Win {
    fn new(text: &str, settings: Settings) -> Self {
        let shell = Shell::new(
            Workspace::new(None),
            Localizer::new(&["en-US"]).unwrap(),
            Vec::new(),
            0,
            None,
            settings,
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
        w.shell
            .editor_mut()
            .execute(Command::Insert(text.to_owned()));
        w.shell.editor_mut().set_selection(0, 0);
        for _ in 0..5 {
            w.frame(Vec::new());
        }
        w
    }

    /// One frame; the labels it drew and whether each is announced.
    fn frame(&mut self, events: Vec<egui::Event>) -> Vec<(String, Option<Live>)> {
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
                    // A label's text is its value.
                    .filter_map(|(_, n)| Some((n.label().or(n.value())?.to_owned(), n.live())))
                    .collect()
            })
            .unwrap_or_default()
    }

    fn run(&mut self, action: MenuAction) -> Vec<(String, Option<Live>)> {
        let ctx = self.ctx.clone();
        self.shell.dispatch(action, &ctx);
        self.frame(Vec::new())
    }

    fn cursors(&self) -> usize {
        self.shell.editor().selections().len()
    }

    fn says(&self, id: &str) -> Option<(String, bool)> {
        Some((self.shell.t(id, &[]), false))
    }
}

fn key(k: egui::Key, modifiers: egui::Modifiers) -> egui::Event {
    egui::Event::Key {
        key: k,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers,
    }
}

fn chord(action: MenuAction, keymap: &Keymap) -> Option<String> {
    let ctx = egui::Context::default();
    ctx.set_os(egui::os::OperatingSystem::Nix);
    action.shortcut(keymap).map(|k| ctx.format_shortcut(&k))
}

#[test]
fn shortcuts_and_a_binding_already_on_the_chord() {
    let mut keymap = Keymap::default();
    assert_eq!(
        chord(MenuAction::SelectAllOccurrences, &keymap).as_deref(),
        Some("Ctrl+Shift+L")
    );
    assert_eq!(chord(MenuAction::AddCursorsToLineEnds, &keymap), None);
    // A person's own binding keeps the chord.
    keymap.read_line("key.edit.join-lines", "Mod+Shift+L");
    assert_eq!(chord(MenuAction::SelectAllOccurrences, &keymap), None);
    assert!(chord(MenuAction::JoinLines, &keymap).is_some());
    // So does the Notepad++ preset's Delete Line, unless moved.
    let mut npp = Keymap {
        preset: text3_app::keymap::Preset::NotepadPlusPlus,
        ..Keymap::default()
    };
    assert_eq!(chord(MenuAction::SelectAllOccurrences, &npp), None);
    npp.read_line("key.edit.delete-line", "");
    assert!(chord(MenuAction::SelectAllOccurrences, &npp).is_some());
}

#[test]
fn the_keys_select_every_occurrence_and_typing_replaces_them() {
    let mut w = Win::new("ab x\nab y\nab\n", Settings::default());
    if w.shell.has_native_menu() {
        return;
    }
    let m = egui::Modifiers::COMMAND | egui::Modifiers::SHIFT;
    w.frame(vec![key(egui::Key::L, m)]);
    w.frame(Vec::new());
    assert_eq!(w.cursors(), 3);
    assert_eq!(w.shell.status, None);
    w.frame(vec![egui::Event::Text("Q".into())]);
    assert_eq!(w.shell.editor().document().text(), "Q x\nQ y\nQ\n");
}

#[test]
fn line_ends_from_the_menu_ends_column_mode() {
    let mut w = Win::new("abc\ndef\nghi", Settings::default());
    let m = egui::Modifiers::CTRL | egui::Modifiers::ALT | egui::Modifiers::SHIFT;
    w.frame(vec![key(egui::Key::ArrowDown, m)]);
    assert_eq!(w.cursors(), 2);
    w.run(MenuAction::AddCursorsToLineEnds);
    assert_eq!(w.cursors(), 2);
    // A new column starts at the primary's cursor, not where the old one
    // did.
    let primary = w.shell.editor().selections().primary().head;
    assert_eq!(primary, 7);
    w.frame(vec![key(egui::Key::ArrowDown, m)]);
    let heads: Vec<usize> = w
        .shell
        .editor()
        .selections()
        .iter()
        .map(|s| s.head)
        .collect();
    assert_eq!(heads, [7, 11]);
}

#[test]
fn the_view_stays_where_it_is() {
    let text = format!("ab\n{}ab\n", "x\n".repeat(400));
    let mut w = Win::new(&text, Settings::default());
    let id = w.shell.ws.active().id;
    let before = w.shell.views[&id].scroll_top();
    w.run(MenuAction::SelectAllOccurrences);
    w.frame(Vec::new());
    assert_eq!(w.cursors(), 2);
    assert_eq!(w.shell.editor().selections().primary().range(), 0..2);
    assert_eq!(w.shell.views[&id].scroll_top(), before);
}

#[test]
fn refusals_are_said_and_change_nothing() {
    let mut w = Win::new("a  b", Settings::default());
    w.shell.editor_mut().set_selection(2, 2);
    w.run(MenuAction::SelectAllOccurrences);
    assert_eq!(w.shell.status, w.says("no-word-at-cursor"));

    let mut w = Win::new(&"ab\n".repeat(10_001), Settings::default());
    let shown = w.run(MenuAction::SelectAllOccurrences);
    assert_eq!(w.cursors(), 1);
    assert_eq!(w.shell.status, w.says("too-many-cursors"));
    let said = w.shell.t("too-many-cursors", &[]);
    assert!(
        said.starts_with("More than 10,000 cursors"),
        "the English text: {said}"
    );
    assert!(shown.contains(&(said, Some(Live::Polite))), "announced");
    // Played as a macro, too.
    w.shell.status = None;
    w.shell.macro_cmds = vec![Command::SelectAllOccurrences];
    w.run(MenuAction::PlayMacro);
    assert_eq!(w.shell.status, w.says("too-many-cursors"));
}

#[test]
fn the_number_of_selections_is_announced() {
    let mut w = Win::new("ab ab ab", Settings::default());
    w.run(MenuAction::SelectAllOccurrences);
    let shown = w.frame(Vec::new());
    let count = w.shell.t("status-selections", &[("count", 3.into())]);
    assert!(
        shown.contains(&(count.clone(), Some(Live::Polite))),
        "{shown:?}"
    );

    // With the status bar hidden it is said as a message.
    let mut w = Win::new("ab ab ab", Settings::default());
    w.run(MenuAction::DistractionFree);
    w.shell.status = None;
    w.run(MenuAction::SelectAllOccurrences);
    let shown = w.frame(Vec::new());
    assert!(shown.contains(&(count, Some(Live::Polite))), "{shown:?}");
}

#[test]
fn vim_visual_d_after_the_keys_deletes_every_occurrence() {
    for (keys, mode) in [("d", "NORMAL"), ("c", "INSERT")] {
        let mut w = Win::new(
            "ab 1\nab 2\n",
            Settings {
                vim_keys: true,
                ..Settings::default()
            },
        );
        w.run(MenuAction::SelectAllOccurrences);
        w.frame(vec![egui::Event::Text(keys.into())]);
        w.frame(Vec::new());
        assert_eq!(w.shell.editor().document().text(), " 1\n 2\n", "{keys}");
        assert_eq!(w.cursors(), 2, "{keys}");
        let id = w.shell.ws.active().id;
        assert_eq!(w.shell.vim_status(id).map(|s| s.0).as_deref(), Some(mode));
        if keys == "c" {
            w.frame(vec![egui::Event::Text("Z".into())]);
            w.frame(vec![egui::Event::Text("Q".into())]);
            assert_eq!(w.shell.editor().document().text(), "ZQ 1\nZQ 2\n");
            // Esc back to one caret, Esc out of Insert: `u` takes the
            // whole change back, as with one selection.
            for _ in 0..2 {
                w.frame(vec![key(egui::Key::Escape, egui::Modifiers::NONE)]);
                w.frame(Vec::new());
            }
            assert_eq!(
                w.shell.vim_status(id).map(|s| s.0).as_deref(),
                Some("NORMAL")
            );
            w.frame(vec![egui::Event::Text("u".into())]);
            w.frame(Vec::new());
            assert_eq!(w.shell.editor().document().text(), "ab 1\nab 2\n");
        }
    }
}

/// #1276: `fd` names a target, it is not the `d` that deletes them all.
#[test]
fn a_vim_target_does_not_delete_the_other_selections() {
    let mut w = Win::new(
        "ab 1 d\nab 2 d\n",
        Settings {
            vim_keys: true,
            ..Settings::default()
        },
    );
    w.run(MenuAction::SelectAllOccurrences);
    for c in ["f", "d"] {
        w.frame(vec![egui::Event::Text(c.into())]);
        w.frame(Vec::new());
    }
    assert_eq!(w.shell.editor().document().text(), "ab 1 d\nab 2 d\n");
}

/// Ctrl+Shift+D was taken by Ctrl+D, listed before it, as Ctrl+Shift+L
/// would be by Go to Line's Ctrl+L.
#[test]
fn a_chord_with_shift_goes_to_its_own_command() {
    let mut w = Win::new("ab x ab y ab\n", Settings::default());
    if w.shell.has_native_menu() {
        return;
    }
    w.run(MenuAction::SelectNextOccurrence);
    w.run(MenuAction::SelectNextOccurrence);
    let m = egui::Modifiers::COMMAND | egui::Modifiers::SHIFT;
    w.frame(vec![key(egui::Key::D, m)]);
    w.frame(Vec::new());
    let starts: Vec<usize> = w
        .shell
        .editor()
        .selections()
        .iter()
        .map(|s| s.range().start)
        .collect();
    assert_eq!(starts, [0, 10], "Skip, not Select Next");
}
