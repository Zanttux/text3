//! The Help menu's three commands (#1100).

use super::*;
use egui::accesskit::Role;
use egui::{Event, Key, Modifiers};

struct Harness {
    shell: Shell,
    ctx: egui::Context,
    frame: eframe::Frame,
    time: f64,
}

impl Harness {
    fn new() -> Self {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let shell = Shell::new(
            Workspace::new(None),
            Localizer::new(&["en-US"]).unwrap(),
            Vec::new(),
            0,
            None,
            Settings::default(),
            None,
        );
        let mut h = Self {
            shell,
            ctx,
            frame: eframe::Frame::_new_kittest(),
            time: 0.0,
        };
        h.frame(Vec::new());
        h.frame(Vec::new());
        h
    }

    fn frame(&mut self, events: Vec<Event>) -> egui::accesskit::TreeUpdate {
        self.time += 0.05;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1000.0, 700.0),
            )),
            time: Some(self.time),
            focused: true,
            events,
            ..Default::default()
        };
        let (shell, frame) = (&mut self.shell, &mut self.frame);
        let mut out = self
            .ctx
            .run_ui(input, |ui| eframe::App::ui(shell, ui, frame));
        out.textures_delta.clear();
        out.platform_output.accesskit_update.unwrap()
    }

    fn key(&mut self, key: Key) -> egui::accesskit::TreeUpdate {
        self.frame(vec![Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }]);
        self.frame(Vec::new())
    }

    fn dispatch(&mut self, action: MenuAction) {
        let ctx = self.ctx.clone();
        self.shell.dispatch(action, &ctx);
        self.frame(Vec::new());
        self.frame(Vec::new());
    }

    fn editor_focused(&self) -> bool {
        let id = self.shell.ws.active().id;
        let editor = self.shell.views.get(&id).and_then(|v| v.widget_id);
        editor.is_some() && self.ctx.memory(|m| m.focused()) == editor
    }

    fn link(&self) -> Option<&str> {
        match &self.shell.dialog {
            Some(Dialog::OpenLink(u)) => Some(u),
            _ => None,
        }
    }
}

/// Both web commands ask first, with the whole address, and Escape
/// returns to the text.
#[test]
fn web_commands_ask_before_leaving_and_escape_returns() {
    for (action, url) in [
        (MenuAction::Help, GUIDE_URL),
        (MenuAction::ReportProblem, REPORT_URL),
    ] {
        let mut h = Harness::new();
        assert!(h.editor_focused());
        h.dispatch(action);
        assert_eq!(h.link(), Some(url));
        let update = h.frame(Vec::new());
        assert!(
            update
                .nodes
                .iter()
                .any(|(_, n)| n.role() == Role::Dialog && n.description() == Some(url)),
            "the address is shown"
        );
        h.key(Key::Escape);
        h.frame(Vec::new());
        assert!(h.shell.dialog.is_none());
        assert!(h.editor_focused(), "{action:?}: focus returns to the text");
    }
}

/// A question asked over Settings gives the keyboard back to Settings, so
/// typing does not go into the document behind it (#1105).
#[test]
fn a_dialog_over_settings_returns_the_keyboard_to_settings() {
    use text3_app::keymap::Chord;
    let mut h = Harness::new();
    // macOS gives Help no key of its own.
    h.shell
        .settings
        .keymap
        .custom
        .insert(MenuAction::Help.command_id().to_owned(), Chord::parse("F1"));
    h.shell.settings_open = true;
    h.shell.settings_focus = true;
    h.frame(Vec::new());
    h.frame(Vec::new());
    let before = h.ctx.memory(|m| m.focused());
    assert!(before.is_some() && !h.editor_focused(), "in Settings");
    h.key(Key::F1);
    assert_eq!(h.link(), Some(GUIDE_URL));
    h.key(Key::Escape);
    // Typed at once, before the focus is back.
    h.frame(vec![Event::Text("x".into())]);
    h.frame(Vec::new());
    assert!(h.shell.dialog.is_none());
    assert!(h.shell.settings_open);
    assert_eq!(h.ctx.memory(|m| m.focused()), before);
    h.frame(vec![Event::Text("x".into())]);
    h.frame(Vec::new());
    assert_eq!(h.shell.editor().document().text(), "");
}

/// Settings open with the keyboard in it, and the widget that has it.
fn in_settings() -> (Harness, Option<egui::Id>) {
    let mut h = Harness::new();
    h.shell.settings_open = true;
    h.shell.settings_focus = true;
    h.frame(Vec::new());
    h.frame(Vec::new());
    let home = h.ctx.memory(|m| m.focused());
    assert!(home.is_some() && !h.editor_focused(), "in Settings");
    (h, home)
}

impl Harness {
    /// The keyboard is back in Settings, and typing is not for the text.
    fn assert_home(&mut self, home: Option<egui::Id>, what: &str) {
        for _ in 0..3 {
            self.frame(Vec::new());
        }
        assert!(self.shell.settings_open, "{what}");
        assert_eq!(self.ctx.memory(|m| m.focused()), home, "{what}");
        self.frame(vec![Event::Text("x".into())]);
        self.frame(Vec::new());
        assert_eq!(self.shell.editor().document().text(), "", "{what}");
    }

    /// Find is open and has the keyboard.
    fn assert_find_types(&mut self, what: &str) {
        for _ in 0..3 {
            self.frame(Vec::new());
        }
        assert!(self.shell.find.open && self.shell.settings_open, "{what}");
        self.type_text("q");
        assert_eq!(self.shell.find.query.pattern, "q", "{what}");
    }

    fn type_text(&mut self, text: &str) {
        self.frame(vec![Event::Text(text.into())]);
        self.frame(Vec::new());
    }

    fn click(&mut self, pos: egui::Pos2) {
        self.frame(vec![Event::PointerMoved(pos)]);
        for pressed in [true, false] {
            self.frame(vec![Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            }]);
        }
    }

    /// The middle of the widget named `name`.
    fn at(&mut self, name: &str) -> egui::Pos2 {
        let update = self.frame(Vec::new());
        let b = update
            .nodes
            .iter()
            .find(|(_, n)| n.label() == Some(name) && n.bounds().is_some())
            .unwrap_or_else(|| panic!("no {name}"))
            .1
            .bounds()
            .unwrap();
        egui::pos2(
            f64::midpoint(b.x0, b.x1) as f32,
            f64::midpoint(b.y0, b.y1) as f32,
        )
    }
}

/// The palette over Settings, left or with a command run, gives the
/// keyboard back to Settings; so does a question the command asks (#1116).
#[test]
fn the_palette_over_settings_returns_the_keyboard_to_settings() {
    for mode in [MenuAction::CommandPalette, MenuAction::GoToLine] {
        let (mut h, home) = in_settings();
        h.dispatch(mode);
        assert!(h.shell.palette.open);
        assert_ne!(h.ctx.memory(|m| m.focused()), home);
        h.key(Key::Escape);
        assert!(!h.shell.palette.open);
        h.assert_home(home, &format!("{mode:?} left"));
    }

    let (mut h, home) = in_settings();
    let wrap = h.shell.settings.word_wrap;
    h.dispatch(MenuAction::CommandPalette);
    h.type_text("word wrap");
    h.key(Key::Enter);
    assert_ne!(h.shell.settings.word_wrap, wrap, "the command ran");
    h.assert_home(home, "a command");

    let (mut h, home) = in_settings();
    h.dispatch(MenuAction::CommandPalette);
    h.type_text("Text³ Help");
    h.key(Key::Enter);
    assert_eq!(h.link(), Some(GUIDE_URL));
    h.key(Key::Escape);
    assert!(h.shell.dialog.is_none());
    h.assert_home(home, "a question");
}

/// A command that is about the text, or opens a field, keeps the keyboard.
#[test]
fn a_palette_command_over_settings_may_take_the_keyboard() {
    let (mut h, _) = in_settings();
    h.dispatch(MenuAction::CommandPalette);
    h.type_text("Find");
    h.key(Key::Enter);
    h.assert_find_types("the palette");

    let (mut h, _) = in_settings();
    h.dispatch(MenuAction::GoToLine);
    h.type_text("1");
    h.key(Key::Enter);
    h.frame(Vec::new());
    assert!(h.editor_focused(), "going to a line goes to the text");
}

/// Ctrl/Cmd+Enter runs a command as Enter does, and the palette's field
/// keeps the focus for a frame.
#[test]
fn the_palette_run_with_command_enter_returns_the_keyboard_too() {
    let (mut h, home) = in_settings();
    let wrap = h.shell.settings.word_wrap;
    h.dispatch(MenuAction::CommandPalette);
    h.type_text("word wrap");
    h.frame(vec![Event::Key {
        key: Key::Enter,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::COMMAND,
    }]);
    assert_ne!(h.shell.settings.word_wrap, wrap, "the command ran");
    h.assert_home(home, "Ctrl/Cmd+Enter");
}

/// What a menu command or a click beside the menu gives the keyboard to
/// keeps it.
#[test]
fn the_window_menu_over_settings_may_move_the_keyboard() {
    let (mut h, _) = in_settings();
    if h.shell.has_native_menu() {
        return;
    }
    let menu = h.at("Edit");
    h.click(menu);
    h.frame(Vec::new());
    let item = h.at("Find…");
    h.click(item);
    h.assert_find_types("the menu");

    // New Tab, and a click in the text while the menu is open.
    let (mut h, _) = in_settings();
    let tabs = h.shell.ws.len();
    let menu = h.at("File");
    h.click(menu);
    h.frame(Vec::new());
    let item = h.at("New Tab");
    h.click(item);
    for _ in 0..3 {
        h.frame(Vec::new());
    }
    assert_eq!(h.shell.ws.len(), tabs + 1);
    assert!(h.editor_focused(), "New Tab");

    let (mut h, _) = in_settings();
    let menu = h.at("Help");
    h.click(menu);
    h.frame(Vec::new());
    // Below Settings, beside the menu.
    h.click(egui::pos2(60.0, 640.0));
    for _ in 0..3 {
        h.frame(Vec::new());
    }
    assert!(h.shell.settings_open);
    assert!(h.editor_focused(), "a click in the text");
}

/// The in-window menu (Windows, Linux) over Settings, left or with a
/// command that asks (#1116).
#[test]
fn the_window_menu_over_settings_returns_the_keyboard_to_settings() {
    for run in [false, true] {
        let (mut h, home) = in_settings();
        if h.shell.has_native_menu() {
            return;
        }
        let menu = h.at("Help");
        h.click(menu);
        h.frame(Vec::new());
        if run {
            let item = h.at("Text³ Help");
            h.click(item);
            h.frame(Vec::new());
            assert_eq!(h.link(), Some(GUIDE_URL));
        }
        h.key(Key::Escape);
        assert!(h.shell.dialog.is_none());
        h.assert_home(home, if run { "a question" } else { "left" });
    }
}

/// With the keyboard in the text beside an open Settings, it returns to
/// the text.
#[test]
fn a_dialog_over_the_text_beside_settings_returns_to_the_text() {
    let mut h = Harness::new();
    h.shell.settings_open = true;
    h.frame(Vec::new());
    h.shell.focus_active();
    h.frame(Vec::new());
    h.frame(Vec::new());
    assert!(h.editor_focused());
    h.dispatch(MenuAction::Help);
    assert_eq!(h.link(), Some(GUIDE_URL));
    h.key(Key::Escape);
    h.frame(Vec::new());
    assert!(h.shell.settings_open);
    assert!(h.editor_focused());
}

/// Keyboard Shortcuts is the Settings section, not a web page.
#[test]
fn keyboard_shortcuts_opens_the_settings_section() {
    let mut h = Harness::new();
    h.dispatch(MenuAction::KeyboardShortcuts);
    assert!(h.shell.settings_open);
    assert_eq!(h.shell.settings_tab, SettingsTab::Shortcuts);
    assert!(h.shell.dialog.is_none());
}

/// F1 opens the guide's confirmation on Windows and Linux, in both
/// presets; macOS gives it no key.
#[test]
fn f1_opens_the_guide_confirmation() {
    use text3_app::keymap::Preset;
    for preset in [Preset::Default, Preset::NotepadPlusPlus] {
        let mut h = Harness::new();
        h.shell.settings.keymap.preset = preset;
        h.key(Key::F1);
        let want = (!cfg!(target_os = "macos")).then_some(GUIDE_URL);
        assert_eq!(h.link(), want, "{preset:?}");
    }
}

/// A user's own F1, bound before Help had it, stays theirs, and the menu
/// no longer shows it on Help.
#[test]
fn a_users_own_f1_keeps_working() {
    use text3_app::keymap::Chord;
    let mut h = Harness::new();
    h.shell.settings.keymap.custom.insert(
        MenuAction::WordWrap.command_id().to_owned(),
        Chord::parse("F1"),
    );
    assert_eq!(MenuAction::Help.shortcut(&h.shell.settings.keymap), None);
    let before = h.shell.item_state(MenuAction::WordWrap).checked;
    h.key(Key::F1);
    assert!(h.shell.dialog.is_none());
    assert_ne!(h.shell.item_state(MenuAction::WordWrap).checked, before);
}

/// A log tab offers all three.
#[test]
fn a_log_tab_offers_them() {
    let h = Harness::new();
    for a in [
        MenuAction::Help,
        MenuAction::KeyboardShortcuts,
        MenuAction::ReportProblem,
    ] {
        assert!(h.shell.viewer_allows(a), "{a:?}");
    }
}

/// The guide's address is the wiki's front page, a page in docs/wiki, and
/// the report address has issue forms to choose from.
#[test]
fn help_addresses_lead_to_existing_pages() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let rest = GUIDE_URL
        .strip_prefix("https://github.com/Zanttux/text3/wiki")
        .expect("a wiki address");
    let page = match rest.trim_start_matches('/') {
        "" => "Home",
        p => p,
    };
    assert!(root.join(format!("docs/wiki/{page}.md")).is_file());
    assert_eq!(
        REPORT_URL,
        "https://github.com/Zanttux/text3/issues/new/choose"
    );
    assert!(root.join(".github/ISSUE_TEMPLATE/bug.yml").is_file());
}
