//! Opening an address from the text (#1194), the whole window, headless.
//! Nothing here opens anything: an opened address is only a command in the
//! frame's output.

use egui::{CursorIcon, Event, Key, Modifiers, PointerButton, Pos2};

use super::*;

/// Ctrl or Cmd as the platform delivers it.
const CMD: Modifiers = Modifiers::COMMAND;
const NONE: Modifiers = Modifiers::NONE;
const URL: &str = "https://a.example/b_(c)";
/// The address from column 5.
const TEXT: &str = "(see https://a.example/b_(c)) and more\nplain line\n";
const OPEN: MenuAction = MenuAction::OpenLink;

struct Win {
    shell: Shell,
    ctx: egui::Context,
    frame: eframe::Frame,
    time: f64,
    held: Modifiers,
    /// The keys egui was last told of.
    sent: Modifiers,
    cursor: CursorIcon,
    /// Every address the window asked the system to open.
    opened: Vec<String>,
    nodes: Vec<(egui::accesskit::NodeId, egui::accesskit::Node)>,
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
            held: NONE,
            sent: NONE,
            cursor: CursorIcon::Default,
            opened: Vec::new(),
            nodes: Vec::new(),
        };
        w.shell
            .editor_mut()
            .execute(Command::Insert(text.to_owned()));
        w.shell.editor_mut().set_selection(0, 0);
        w.idle();
        w
    }

    fn frame(&mut self, events: Vec<Event>) {
        self.time += 0.05;
        let mut events = events;
        if self.sent != self.held {
            events.insert(0, Event::ModifiersChanged(self.held));
            self.sent = self.held;
        }
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                Pos2::ZERO,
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
        self.cursor = out.platform_output.cursor_icon;
        for command in &out.platform_output.commands {
            if let egui::OutputCommand::OpenUrl(url) = command {
                self.opened.push(url.url.clone());
            }
        }
        if let Some(update) = out.platform_output.accesskit_update {
            self.nodes = update.nodes;
        }
    }

    /// A few frames with nothing happening, long enough apart from what
    /// came before that the next click is a single one.
    fn idle(&mut self) {
        self.time += 1.0;
        for _ in 0..4 {
            self.frame(Vec::new());
        }
    }

    fn cell(&mut self, row: usize, col: usize) -> Pos2 {
        let id = self.shell.ws.active().id;
        self.shell.active_view(id).cell(row, col)
    }

    fn button(&mut self, at: Pos2, button: PointerButton, pressed: bool) {
        self.frame(vec![Event::PointerButton {
            pos: at,
            button,
            pressed,
            modifiers: self.held,
        }]);
    }

    fn click_with(&mut self, at: Pos2, button: PointerButton, held: Modifiers) {
        self.held = held;
        self.frame(vec![Event::PointerMoved(at)]);
        self.button(at, button, true);
        self.button(at, button, false);
        self.frame(Vec::new());
        self.held = NONE;
    }

    fn click(&mut self, row: usize, col: usize, held: Modifiers) {
        let at = self.cell(row, col);
        self.click_with(at, PointerButton::Primary, held);
    }

    fn press(&mut self, key: Key) {
        self.frame(vec![Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: NONE,
        }]);
        self.frame(Vec::new());
    }

    fn run(&mut self, action: MenuAction) {
        let ctx = self.ctx.clone();
        self.shell.dispatch(action, &ctx);
    }

    fn asked(&self) -> Option<&str> {
        match &self.shell.dialog {
            Some(Dialog::OpenLink(url)) => Some(url),
            _ => None,
        }
    }

    /// Close the question, if there is one, and give its address.
    fn answer_no(&mut self) -> Option<String> {
        let url = self.asked().map(str::to_owned);
        if url.is_some() {
            self.idle();
            self.press(Key::Escape);
            assert!(self.shell.dialog.is_none());
        }
        self.idle();
        url
    }

    fn status(&self) -> Option<&str> {
        self.shell.status.as_ref().map(|s| s.0.as_str())
    }

    fn caret(&self) -> usize {
        self.shell.editor().selections().primary().head
    }

    fn text(&self) -> String {
        self.shell.editor().document().text()
    }

    fn node(&self, label: &str) -> Option<Pos2> {
        self.nodes
            .iter()
            .find(|(_, n)| n.label() == Some(label))
            .map(|(_, n)| {
                let r = n.bounds().expect("bounds");
                egui::pos2((r.x0 + r.x1) as f32 / 2.0, (r.y0 + r.y1) as f32 / 2.0)
            })
    }

    fn says(&self, text: &str) -> bool {
        self.nodes
            .iter()
            .any(|(_, n)| n.label() == Some(text) || n.value() == Some(text))
    }
}

fn win() -> Win {
    Win::new(TEXT, Settings::default())
}

#[test]
fn a_command_click_on_the_address_asks_about_it() {
    let mut w = win();
    for col in [5, 14, 27] {
        w.click(0, col, CMD);
        assert_eq!(w.answer_no().as_deref(), Some(URL), "column {col}");
    }
    assert_eq!(w.text(), TEXT);
    assert!(w.opened.is_empty(), "asking opens nothing");
}

#[test]
fn a_command_click_elsewhere_places_the_caret_and_says_nothing() {
    let mut w = win();
    // Before, after (the unbalanced bracket), a word, past the line's end,
    // another line.
    for (row, col) in [(0, 4), (0, 28), (0, 34), (0, 60), (1, 7), (8, 7)] {
        w.click(row, col, CMD);
        assert_eq!(w.asked(), None, "{row}:{col}");
        assert_eq!(w.status(), None);
        w.idle();
    }
    w.click(0, 34, CMD);
    assert!((34..=35).contains(&w.caret()), "{}", w.caret());
}

#[test]
fn only_a_plain_command_click_asks() {
    let mut w = win();
    // Ctrl as macOS delivers it (the context menu there), alone and with
    // Cmd; elsewhere Ctrl is the command key and these do not happen.
    let ctrl = Modifiers { ctrl: true, ..NONE };
    for held in [
        NONE,
        Modifiers::SHIFT,
        CMD | Modifiers::SHIFT,
        CMD | Modifiers::ALT,
        ctrl,
        ctrl | Modifiers::MAC_CMD | CMD,
    ] {
        w.click(0, 10, held);
        assert_eq!(w.asked(), None, "{held:?}");
        w.idle();
    }
}

#[test]
fn a_drag_and_the_fold_column_do_not_ask() {
    let mut w = win();
    let (from, to) = (w.cell(0, 6), w.cell(0, 20));
    w.held = CMD;
    w.frame(vec![Event::PointerMoved(from)]);
    w.button(from, PointerButton::Primary, true);
    w.frame(vec![Event::PointerMoved(to)]);
    w.frame(vec![Event::PointerMoved(to + egui::vec2(1.0, 0.0))]);
    w.button(to, PointerButton::Primary, false);
    w.frame(Vec::new());
    w.held = NONE;
    assert_eq!(w.asked(), None);
    assert!(!w.shell.editor().selections().primary().is_empty());

    // An address at the start of a line, clicked left of the text.
    let mut w = Win::new("https://a.example\n", Settings::default());
    let beside = w.cell(0, 0) - egui::vec2(16.0, 0.0);
    w.click_with(beside, PointerButton::Primary, CMD);
    assert_eq!(w.asked(), None);
}

#[test]
fn a_double_click_asks_once_and_alt_click_adds_a_cursor() {
    let mut w = win();
    let at = w.cell(0, 10);
    w.held = CMD;
    w.frame(vec![Event::PointerMoved(at)]);
    w.button(at, PointerButton::Primary, true);
    w.button(at, PointerButton::Primary, false);
    assert_eq!(w.asked(), Some(URL));
    w.button(at, PointerButton::Primary, true);
    w.button(at, PointerButton::Primary, false);
    assert_eq!(w.answer_no().as_deref(), Some(URL));
    assert_eq!(w.asked(), None);

    w.click(1, 2, Modifiers::ALT);
    assert_eq!(w.shell.editor().selections().len(), 2);
}

#[test]
fn the_pointer_is_a_hand_only_with_the_key_held_on_an_address() {
    let mut w = win();
    let (on, off) = (w.cell(0, 10), w.cell(0, 34));
    w.frame(vec![Event::PointerMoved(on)]);
    w.frame(Vec::new());
    assert_eq!(w.cursor, CursorIcon::Text);
    w.held = CMD;
    w.frame(Vec::new());
    assert_eq!(w.cursor, CursorIcon::PointingHand);
    w.held = NONE;
    w.frame(Vec::new());
    assert_eq!(w.cursor, CursorIcon::Text);
    w.held = CMD;
    w.frame(vec![Event::PointerMoved(off)]);
    w.frame(Vec::new());
    assert_eq!(w.cursor, CursorIcon::Text);
    assert!(w.opened.is_empty());
}

#[test]
fn the_context_menu_has_the_entry_only_on_an_address() {
    let mut w = win();
    let at = w.cell(0, 10);
    w.click_with(at, PointerButton::Secondary, NONE);
    w.frame(Vec::new());
    let entry = w.node("Open Link…").expect("the entry on an address");
    let cut = w.node("Cut").expect("the menu");
    assert!(entry.y < cut.y, "it comes first");
    w.click_with(entry, PointerButton::Primary, NONE);
    assert_eq!(w.answer_no().as_deref(), Some(URL));

    for col in [4, 34, 60] {
        let at = w.cell(0, col);
        w.click_with(at, PointerButton::Secondary, NONE);
        w.frame(Vec::new());
        assert!(w.node("Cut").is_some(), "the menu at {col}");
        assert!(w.node("Open Link…").is_none(), "column {col}");
        w.press(Key::Escape);
        w.idle();
    }
}

#[test]
fn a_right_click_inside_a_selection_offers_the_address_clicked() {
    let mut w = win();
    w.shell.editor_mut().set_selection(0, TEXT.len());
    let at = w.cell(0, 10);
    w.click_with(at, PointerButton::Secondary, NONE);
    w.frame(Vec::new());
    assert!(w.node("Open Link…").is_some());
}

#[test]
fn the_command_asks_about_the_address_at_the_caret() {
    let mut w = win();
    for at in [5, 17, 28] {
        w.shell.editor_mut().set_selection(at, at);
        w.run(OPEN);
        assert_eq!(w.answer_no().as_deref(), Some(URL), "{at}");
    }
    for at in [0, 4, 29, 45] {
        w.shell.editor_mut().set_selection(at, at);
        w.shell.status = None;
        w.run(OPEN);
        assert_eq!(w.asked(), None, "{at}");
        assert_eq!(w.status(), Some("No web or mail address at the cursor."));
    }
}

#[test]
fn other_schemes_are_not_offered() {
    for text in [
        "file:///etc/passwd",
        "javascript:alert(1)",
        "data:text/html,x",
        "ftp://a.example",
        "xhttps://a.example",
    ] {
        let mut w = Win::new(text, Settings::default());
        w.shell.editor_mut().set_selection(8, 8);
        w.run(OPEN);
        assert_eq!(w.asked(), None, "{text}");
        assert_eq!(w.status(), Some("No web or mail address at the cursor."));
        w.idle();
        w.click(0, 8, CMD);
        assert_eq!(w.asked(), None, "{text}");
    }
}

#[test]
fn the_primary_cursor_counts_and_column_mode_ends() {
    let mut w = Win::new("plain\nhttps://a.example\nx", Settings::default());
    w.shell
        .editor_mut()
        .execute(Command::SetSelections(vec![(0, 0), (10, 10)]));
    w.run(OPEN);
    assert_eq!(w.answer_no().as_deref(), Some("https://a.example"));

    w.shell.editor_mut().set_selection(6, 6);
    w.idle();
    w.held = Modifiers::CTRL | Modifiers::ALT | Modifiers::SHIFT;
    w.frame(vec![Event::Key {
        key: Key::ArrowDown,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: w.held,
    }]);
    w.held = NONE;
    let id = w.shell.ws.active().id;
    assert!(w.shell.active_view(id).in_column_mode());
    w.run(OPEN);
    assert!(!w.shell.active_view(id).in_column_mode());
}

#[test]
fn vim_and_a_read_only_document_work_the_same() {
    let settings = Settings {
        vim_keys: true,
        ..Settings::default()
    };
    let mut w = Win::new(TEXT, settings);
    w.press(Key::Escape);
    w.click(0, 10, CMD);
    assert_eq!(w.answer_no().as_deref(), Some(URL));
    w.run(OPEN);
    assert_eq!(w.answer_no().as_deref(), Some(URL));
    w.frame(vec![Event::Text("x".into())]);
    let n = w.text().chars().count();
    assert_eq!(
        n,
        TEXT.chars().count() - 1,
        "still in Normal mode: x deletes"
    );

    let mut w = win();
    w.shell.editor_mut().set_read_only(true);
    w.click(0, 10, CMD);
    assert_eq!(w.answer_no().as_deref(), Some(URL));
    assert_eq!(w.text(), TEXT);
}

#[test]
fn a_wrapped_row_and_the_other_pane() {
    let url = format!("https://a.example/{}", "p".repeat(300));
    let settings = Settings {
        word_wrap: true,
        ..Settings::default()
    };
    let mut w = Win::new(&format!("{url}\n"), settings);
    w.click(1, 3, CMD);
    assert_eq!(w.answer_no().as_deref(), Some(&*url));

    let mut w = win();
    w.run(MenuAction::SplitEditor);
    w.idle();
    let id = w.shell.ws.active().id;
    let first = w.shell.active_view(id).cell(0, 10);
    let second = w.shell.pane_views.values().next().expect("a second pane");
    let second = second.cell(0, 10);
    assert_ne!(first, second);
    for at in [first, second, first] {
        w.click_with(at, PointerButton::Primary, CMD);
        assert_eq!(w.answer_no().as_deref(), Some(URL), "{at:?}");
    }
}

#[test]
fn crlf_and_multi_byte_text() {
    let text = "ä€😀 ö\r\n日本 https://a.example/ä€ 日本\r\n";
    let mut w = Win::new(text, Settings::default());
    let at = text.chars().position(|c| c == 'h').unwrap();
    w.shell.editor_mut().set_selection(at, at);
    w.run(OPEN);
    assert_eq!(w.answer_no().as_deref(), Some("https://a.example/ä€"));
    assert_eq!(w.text(), text);
}

#[test]
fn escape_gives_the_keyboard_back_and_open_opens_what_was_shown() {
    let mut w = win();
    w.click(0, 10, CMD);
    w.idle();
    // Cancel is the default: Return opens nothing.
    w.press(Key::Enter);
    assert!(w.shell.dialog.is_none() && w.opened.is_empty());
    w.idle();
    w.click(0, 10, CMD);
    w.answer_no();
    w.frame(vec![Event::Text("Z".into())]);
    assert!(w.text().contains('Z'), "typing goes to the editor");

    let mut w = win();
    w.shell.editor_mut().set_selection(20, 20);
    w.run(OPEN);
    w.idle();
    let url = w.asked().unwrap().to_owned();
    assert!(w.says(&url), "the dialog shows the address whole");
    let open = w.node("Open").expect("Open button");
    assert!(w.opened.is_empty());
    w.click_with(open, PointerButton::Primary, NONE);
    assert_eq!(w.opened, [url]);
}

#[test]
fn the_dialog_says_where_a_misleading_address_leads() {
    let mut w = win();
    for (address, host) in [
        ("https://apple.com@evil.example/", "evil.example"),
        ("https://\u{430}pple.com/", "[U+0430]pple.com"),
    ] {
        w.shell.dialog = Some(Dialog::OpenLink(address.to_owned()));
        w.idle();
        let line = w.shell.t("dialog-open-link-host", &[("host", host.into())]);
        assert!(w.says(&line), "{address}: {line:?}");
        assert!(w.says(address));
        w.press(Key::Escape);
        w.idle();
    }
    w.shell.dialog = Some(Dialog::OpenLink("https://a.example/\u{202e}x".to_owned()));
    w.idle();
    assert!(w.says("https://a.example/[U+202E]x"));
}

#[test]
fn the_dialog_checks_the_address_again_before_opening() {
    let mut w = win();
    for address in ["file:///etc/passwd", "javascript:alert(1)", "notes.md"] {
        w.shell.dialog = Some(Dialog::OpenLink(address.to_owned()));
        w.idle();
        let open = w.node("Open").expect("Open button");
        w.click_with(open, PointerButton::Primary, NONE);
        assert!(w.opened.is_empty(), "{address}");
        w.idle();
    }
}
