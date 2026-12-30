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
