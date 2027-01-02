//! Input in the order it was given (#1267): one slow frame's events,
//! through the raw input hook and the whole window, headless.

use egui::{Event, Key, Modifiers, PointerButton};

use super::*;

#[derive(Debug)]
struct Dropped(std::path::PathBuf);

impl egui::DroppedFile for Dropped {
    fn path(&self) -> &std::path::Path {
        &self.0
    }

    fn bytes(&self) -> Result<Vec<u8>, String> {
        std::fs::read(&self.0).map_err(|e| e.to_string())
    }
}

struct Win {
    shell: Shell,
    ctx: egui::Context,
    frame: eframe::Frame,
    time: f64,
    /// How long one frame takes.
    step: f64,
}

impl Win {
    fn new(text: &str, at: usize, settings: Settings) -> Self {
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
        let mut w = Self {
            shell,
            ctx,
            frame: eframe::Frame::_new_kittest(),
            time: 0.0,
            step: 0.05,
        };
        w.shell
            .editor_mut()
            .execute(Command::Insert(text.to_owned()));
        w.shell.editor_mut().set_selection(at, at);
        for _ in 0..5 {
            w.frame(Vec::new());
        }
        w
    }

    fn input(&mut self, events: Vec<Event>) -> egui::RawInput {
        self.time += self.step;
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1000.0, 600.0),
            )),
            time: Some(self.time),
            events,
            ..Default::default()
        }
    }

    /// One frame as eframe runs it: the hook, then the window.
    fn run_frame(&mut self, mut input: egui::RawInput) {
        eframe::App::raw_input_hook(&mut self.shell, &self.ctx, &mut input);
        let (shell, frame) = (&mut self.shell, &mut self.frame);
        let mut out = self.ctx.run_ui(input, |ui| {
            eframe::App::logic(shell, ui.ctx(), frame);
            eframe::App::ui(shell, ui, frame);
        });
        out.textures_delta.clear();
    }

    fn frame(&mut self, events: Vec<Event>) {
        let input = self.input(events);
        self.run_frame(input);
    }

    /// `events` all in one slow frame, then the frames the app asks for
    /// until nothing is held.
    fn slow(&mut self, events: Vec<Event>) -> usize {
        self.frame(events);
        self.settle()
    }

    fn settle(&mut self) -> usize {
        let mut frames = 0;
        while self.shell.input_order.holding() {
            assert!(self.ctx.has_requested_repaint(), "a frame is asked for");
            self.frame(Vec::new());
            frames += 1;
            assert!(frames < 100, "the held input never ends");
        }
        frames
    }

    fn text(&self) -> String {
        self.shell.editor().document().text()
    }

    fn tab_text(&self, n: usize) -> String {
        self.shell.ws.tabs()[n].editor.document().text()
    }
}

fn key_event(key: Key, modifiers: Modifiers, pressed: bool) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers,
    }
}

/// Typing as the window system reports it: press, text, release.
fn typed(text: &str) -> Vec<Event> {
    let mut v = Vec::new();
    for c in text.chars() {
        let key = Key::from_name(&c.to_ascii_uppercase().to_string());
        if let Some(k) = key {
            v.push(key_event(k, Modifiers::NONE, true));
        }
        v.push(Event::Text(c.to_string()));
        if let Some(k) = key {
            v.push(key_event(k, Modifiers::NONE, false));
        }
    }
    v
}

fn press(key: Key) -> Vec<Event> {
    vec![
        key_event(key, Modifiers::NONE, true),
        key_event(key, Modifiers::NONE, false),
    ]
}

/// A shortcut with the modifier going down and up around it.
fn chord(key: Key, modifiers: Modifiers) -> Vec<Event> {
    vec![
        Event::ModifiersChanged(modifiers),
        key_event(key, modifiers, true),
        key_event(key, modifiers, false),
        Event::ModifiersChanged(Modifiers::NONE),
    ]
}

fn ctrl(key: Key) -> Vec<Event> {
    chord(key, Modifiers::COMMAND)
}

fn join(parts: Vec<Vec<Event>>) -> Vec<Event> {
    parts.concat()
}

/// The issue's report: text, Ctrl+N, text.
#[test]
fn text_around_new_tab_goes_to_its_own_tab() {
    let mut w = Win::new("on disk\n", 0, Settings::default());
    w.slow(join(vec![
        typed("added "),
        ctrl(Key::N),
        typed("unsaved words"),
    ]));
    assert_eq!(w.tab_text(0), "added on disk\n");
    assert_eq!(w.tab_text(1), "unsaved words");
    assert!(
        w.ctx
            .input(|i| i.keys_down.is_empty() && i.modifiers.is_none())
    );
}

/// Text, Backspace, Enter, arrows, paste, cut and an IME commit before a
/// shortcut are all in the tab they were typed in.
#[test]
fn every_kind_of_input_before_a_shortcut_stays_in_its_tab() {
    let mut w = Win::new("", 0, Settings::default());
    w.slow(join(vec![
        typed("ab"),
        press(Key::Backspace),
        press(Key::Enter),
        vec![Event::Paste("cd".into())],
        press(Key::ArrowLeft),
        vec![Event::Ime(egui::ImeEvent::Commit("é".into()))],
        ctrl(Key::N),
        typed("z"),
    ]));
    // A new file has the platform's line endings.
    let newline = if cfg!(windows) { "\r\n" } else { "\n" };
    assert_eq!(w.tab_text(0), format!("a{newline}céd"));
    assert_eq!(w.tab_text(1), "z");

    let mut w = Win::new("", 0, Settings::default());
    w.slow(join(vec![
        typed("q"),
        vec![Event::Cut],
        ctrl(Key::N),
        vec![Event::Paste("p".into())],
    ]));
    assert_eq!(w.tab_text(0), "", "the line was cut where it was typed");
    assert_eq!(w.tab_text(1), "p");
}

#[test]
fn a_save_has_the_text_typed_before_it() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("a.txt");
    std::fs::write(&path, "one\r\n").unwrap();
    let mut w = Win::new("", 0, Settings::default());
    w.shell.open(&path);
    w.settle();
    for _ in 0..3 {
        w.frame(Vec::new());
    }
    w.slow(join(vec![typed("new "), ctrl(Key::S), typed("later")]));
    assert_eq!(std::fs::read(&path).unwrap(), b"new one\r\n");
    assert_eq!(w.text(), "new laterone\n".replace('\n', "\r\n"));
}

#[test]
fn text_after_find_go_to_line_and_the_palette_goes_into_their_fields() {
    let mut w = Win::new("one\ntwo\nthree", 0, Settings::default());
    w.slow(join(vec![ctrl(Key::F), typed("two")]));
    assert_eq!(w.shell.find.query.pattern, "two");
    assert_eq!(w.text(), "one\ntwo\nthree");

    let mut w = Win::new("one\ntwo\nthree", 0, Settings::default());
    w.slow(join(vec![
        ctrl(Key::L),
        typed("3"),
        press(Key::Enter),
        typed("x"),
    ]));
    assert_eq!(w.text(), "one\ntwo\nxthree");

    let mut w = Win::new("abc", 3, Settings::default());
    w.slow(join(vec![
        typed("d"),
        chord(Key::P, Modifiers::COMMAND.plus(Modifiers::SHIFT)),
        typed("new"),
        press(Key::Enter),
        typed("n"),
    ]));
    assert_eq!(w.tab_text(0), "abcd");
    assert_eq!(w.tab_text(1), "n");
}

/// Each press is its own command, in one frame each.
#[test]
fn several_shortcuts_run_in_their_order() {
    let mut w = Win::new("", 0, Settings::default());
    let frames = w.slow(join(vec![
        typed("a"),
        ctrl(Key::N),
        typed("b"),
        ctrl(Key::N),
        typed("c"),
        ctrl(Key::W),
    ]));
    assert!(frames <= 6, "{frames}");
    assert_eq!(w.tab_text(0), "a");
    assert_eq!(w.tab_text(1), "b");

    let mut w = Win::new("", 0, Settings::default());
    for s in ["a", "b", "c"] {
        w.shell.editor_mut().execute(Command::Insert(s.into()));
        w.shell.editor_mut().set_selection(0, 0);
        let end = w.text().len();
        w.shell.editor_mut().set_selection(end, end);
    }
    let frames = w.slow(join(vec![ctrl(Key::Z), ctrl(Key::Z), ctrl(Key::Z)]));
    assert!(frames <= 2, "{frames}");
    assert_eq!(w.text(), "");
    // A key held down repeats without releases: no queue grows.
    let held = key_event(Key::Z, Modifiers::COMMAND, true);
    assert_eq!(w.slow(vec![held.clone(), held.clone(), held]), 0);
}

#[test]
fn a_click_and_typing_keep_their_order() {
    let mut w = Win::new("first\nsecond", 0, Settings::default());
    let pos = egui::pos2(900.0, 500.0);
    let button = |pressed| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    w.slow(join(vec![
        typed("a"),
        vec![Event::PointerMoved(pos), button(true), button(false)],
        typed("b"),
    ]));
    assert_eq!(w.text(), "afirst\nsecondb");
}

#[test]
fn a_user_binding_without_modifiers_of_command_is_a_boundary() {
    let mut settings = Settings::default();
    settings.keymap.read_line("key.file.new", "Shift+F9");
    let mut w = Win::new("", 0, settings);
    w.slow(join(vec![
        typed("a"),
        chord(Key::F9, Modifiers::SHIFT),
        typed("b"),
    ]));
    assert_eq!((w.tab_text(0), w.tab_text(1)), ("a".into(), "b".into()));
}

/// AltGr and Option give a key press with a modifier and then its text.
#[test]
fn a_modified_key_that_types_is_not_split_from_its_text() {
    let mut w = Win::new("", 0, Settings::default());
    let altgr = Modifiers {
        alt: true,
        ctrl: true,
        command: true,
        ..Modifiers::NONE
    };
    let frames = w.slow(vec![
        Event::Text("a".into()),
        key_event(Key::Quote, altgr, true),
        Event::Text("€".into()),
    ]);
    assert_eq!(frames, 0);
}

#[test]
fn a_close_waits_for_the_held_text() {
    let mut w = Win::new("", 0, Settings::default());
    let mut input = w.input(join(vec![typed("a"), ctrl(Key::N), typed("b")]));
    input
        .viewports
        .entry(egui::ViewportId::ROOT)
        .or_default()
        .events
        .push(egui::ViewportEvent::Close);
    w.run_frame(input);
    assert!(w.shell.dialog.is_none(), "not asked before the text is in");
    w.settle();
    assert_eq!((w.tab_text(0), w.tab_text(1)), ("a".into(), "b".into()));
    assert!(w.shell.dialog.is_some(), "the close then asks about them");
}

/// A dropped file opens after the text typed before it.
#[test]
fn a_dropped_file_does_not_take_earlier_text() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("d.txt");
    std::fs::write(&path, "dropped").unwrap();
    let mut w = Win::new("", 0, Settings::default());
    let mut input = w.input(typed("a"));
    input.dropped_files.push(std::sync::Arc::new(Dropped(path)));
    w.run_frame(input);
    w.settle();
    assert_eq!(w.tab_text(0), "a");
    assert_eq!(w.text(), "dropped");
}

/// A hidden window runs the hook but no frame, and eframe gives the same
/// input to the hook again with the newer behind it.
#[test]
fn a_hidden_window_keeps_the_order() {
    let mut w = Win::new("", 0, Settings::default());
    let mut input = w.input(join(vec![typed("a"), ctrl(Key::N), typed("b")]));
    eframe::App::raw_input_hook(&mut w.shell, &w.ctx, &mut input);
    let newer = w.input(typed("c"));
    input.append(newer);
    w.run_frame(input);
    w.settle();
    assert_eq!((w.tab_text(0), w.tab_text(1)), ("a".into(), "bc".into()));
}

/// Vim keys: one slow frame does what the same keys do one by one.
#[test]
fn vim_keys_in_one_frame_do_the_same() {
    let settings = || Settings {
        vim_keys: true,
        ..Settings::default()
    };
    let keys = join(vec![
        typed("i"),
        typed("ab"),
        press(Key::Escape),
        typed("x"),
        ctrl(Key::N),
        typed("i"),
        typed("c"),
    ]);
    let mut slow = Win::new("z", 0, settings());
    slow.slow(keys);
    assert_eq!(
        (slow.tab_text(0), slow.tab_text(1)),
        ("az".into(), "c".into())
    );
}

/// A key pressed as the window was minimized stays unread; it must not
/// keep the window from closing.
#[test]
fn a_hidden_window_can_still_be_closed() {
    let mut w = Win::new("", 0, Settings::default());
    let mut input = w.input(typed("a"));
    input
        .viewports
        .entry(egui::ViewportId::ROOT)
        .or_default()
        .events
        .push(egui::ViewportEvent::Close);
    // Work begun at the start may still ask for a frame when it is ready:
    // wait until it has, so that the one below is the hook's own.
    for _ in 0..500 {
        if !w.ctx.has_requested_repaint() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
        w.frame(Vec::new());
    }
    assert!(!w.ctx.has_requested_repaint(), "the window never rests");
    eframe::App::raw_input_hook(&mut w.shell, &w.ctx, &mut input);
    assert!(!input.viewport().close_requested(), "deferred");
    assert!(w.ctx.has_requested_repaint(), "a frame is asked for");
    eframe::App::raw_input_hook(&mut w.shell, &w.ctx, &mut input);
    assert!(input.viewport().close_requested());
}

/// A click is read with the modifiers the frame ends with: one pressed
/// after it belongs to the next frame, or the click would select (#1294).
#[test]
fn a_modifier_pressed_after_a_click_does_not_change_it() {
    let pos = egui::pos2(900.0, 500.0);
    let button = |pressed| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    for (key, m) in [
        (Key::ShiftLeft, Modifiers::SHIFT),
        (Key::AltLeft, Modifiers::ALT),
        (Key::ControlLeft, Modifiers::COMMAND),
    ] {
        let down = key_event(key, Modifiers::NONE, true);
        for state_first in [false, true] {
            let mut press = vec![down.clone(), Event::ModifiersChanged(m)];
            if state_first {
                press.reverse();
            }
            let mut w = Win::new("first\nsecond", 0, Settings::default());
            w.slow(join(vec![
                vec![Event::PointerMoved(pos), button(true), button(false)],
                press,
            ]));
            let s = w.shell.editor().selections();
            let what = format!("{key:?}, state first {state_first}");
            assert_eq!(s.len(), 1, "{what}");
            assert_eq!(s.primary().range(), 12..12, "{what}");
        }
    }
}

/// Two and three clicks in one slow frame are still a double and a triple
/// click, and a drag stays a drag.
#[test]
fn clicks_in_a_slow_frame_still_count() {
    let text = "wwwwwwwwwwww wwwwwwwwwwww wwwwwwwwwwww\n".repeat(30);
    let pos = egui::pos2(120.0, 300.0);
    let button = |pressed| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    for (clicks, selected) in [(1, 0), (2, 12), (3, 39)] {
        let mut w = Win::new(&text, 0, Settings::default());
        w.step = 0.4;
        let mut events = vec![Event::PointerMoved(pos)];
        for _ in 0..clicks {
            events.extend([button(true), button(false)]);
        }
        w.slow(events);
        let s = w.shell.editor().selections().primary().range();
        assert_eq!(s.len(), selected, "{clicks} clicks");
    }
}

/// Vim's `/` and `?` open a prompt: what follows is for it, not commands.
#[test]
fn a_vim_search_typed_in_one_frame_leaves_the_text_alone() {
    for open in ["/", "?"] {
        let settings = Settings {
            vim_keys: true,
            ..Settings::default()
        };
        let mut w = Win::new("one two", 0, settings);
        w.slow(join(vec![
            vec![Event::Text(open.into())],
            typed("two"),
            press(Key::Enter),
        ]));
        assert_eq!(w.text(), "one two");
        assert_eq!(w.shell.editor().selections().primary().head, 4);
    }
}

/// #1269: an operator, its search and what follows, all in one slow frame.
#[test]
fn a_vim_operator_and_search_in_one_frame_act_as_typed_apart() {
    let settings = || Settings {
        vim_keys: true,
        ..Settings::default()
    };
    let mut w = Win::new("one two", 0, settings());
    w.slow(join(vec![typed("d/two"), press(Key::Enter)]));
    assert_eq!(w.text(), "two");

    let mut w = Win::new("one two", 0, settings());
    w.slow(join(vec![
        typed("c/two"),
        press(Key::Enter),
        typed("Z"),
        press(Key::Escape),
    ]));
    assert_eq!(w.text(), "Ztwo");

    let mut w = Win::new("a x b x c", 0, settings());
    w.slow(join(vec![typed("/x"), press(Key::Enter), typed("dnx")]));
    assert_eq!(w.text(), "a  c");
}

/// A modifier going down or up as the Mac reports it: a key of its own,
/// then the new state.
#[cfg(target_os = "macos")]
fn modifier(key: Key, before: Modifiers, after: Modifiers, pressed: bool) -> Vec<Event> {
    vec![
        key_event(key, before, pressed),
        Event::ModifiersChanged(after),
    ]
}

/// A shortcut the Mac's menu took: Cmd, and the key's release, are all that
/// arrives.
#[cfg(target_os = "macos")]
fn menu_chord(key: Key) -> Vec<Event> {
    let (none, cmd) = (Modifiers::NONE, Modifiers::COMMAND);
    join(vec![
        modifier(Key::SuperLeft, none, cmd, true),
        vec![key_event(key, cmd, false)],
        modifier(Key::SuperLeft, cmd, none, false),
    ])
}

/// #1268: each command of the Mac's menu has its own place in the text.
#[cfg(target_os = "macos")]
#[test]
fn several_menu_commands_keep_their_places_in_the_text() {
    use crate::menu::MenuAction;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("a.txt");
    std::fs::write(&path, "one\n").unwrap();
    let mut w = Win::new("", 0, Settings::default());
    w.shell.open(&path);
    w.settle();
    for _ in 0..3 {
        w.frame(Vec::new());
    }
    w.shell
        .input_order
        .choose(vec![(MenuAction::Save, true), (MenuAction::New, true)]);
    w.slow(join(vec![
        typed("a"),
        menu_chord(Key::S),
        typed("b"),
        menu_chord(Key::N),
        typed("c"),
    ]));
    while w.shell.input_order.pending() {
        w.frame(Vec::new());
    }
    w.settle();
    assert_eq!(std::fs::read(&path).unwrap(), b"aone\n");
    let n = w.shell.ws.tabs().len();
    assert_eq!(w.tab_text(n - 2), "abone\n");
    assert_eq!(w.tab_text(n - 1), "c");
}

/// A tap of Cmd on its own is not the command's.
#[cfg(target_os = "macos")]
#[test]
fn a_tap_of_cmd_is_not_the_menu_command() {
    use crate::menu::MenuAction;
    let mut w = Win::new("", 0, Settings::default());
    w.shell.input_order.choose(vec![(MenuAction::New, true)]);
    w.slow(join(vec![
        modifier(Key::SuperLeft, Modifiers::NONE, Modifiers::COMMAND, true),
        modifier(Key::SuperLeft, Modifiers::COMMAND, Modifiers::NONE, false),
        typed("a"),
        menu_chord(Key::N),
        typed("b"),
    ]));
    while w.shell.input_order.pending() {
        w.frame(Vec::new());
    }
    w.settle();
    assert_eq!((w.tab_text(0), w.tab_text(1)), ("a".into(), "b".into()));
}

/// Cmd+Shift+K: Shift goes down while Cmd is held.
#[cfg(target_os = "macos")]
#[test]
fn a_shifted_menu_command_keeps_its_place_too() {
    use crate::menu::MenuAction;
    let (none, cmd) = (Modifiers::NONE, Modifiers::COMMAND);
    let both = cmd.plus(Modifiers::SHIFT);
    let shifted = join(vec![
        modifier(Key::SuperLeft, none, cmd, true),
        modifier(Key::ShiftLeft, cmd, both, true),
        vec![key_event(Key::K, both, false)],
        modifier(Key::ShiftLeft, both, cmd, false),
        modifier(Key::SuperLeft, cmd, none, false),
    ]);
    let mut w = Win::new("", 0, Settings::default());
    w.shell.input_order.choose(vec![
        (MenuAction::New, true),
        (MenuAction::DeleteLine, true),
    ]);
    w.slow(join(vec![
        typed("a"),
        menu_chord(Key::N),
        typed("b"),
        shifted,
        typed("c"),
    ]));
    while w.shell.input_order.pending() {
        w.frame(Vec::new());
    }
    w.settle();
    assert_eq!((w.tab_text(0), w.tab_text(1)), ("a".into(), "c".into()));
}

/// A click and then a menu command in one slow frame: the command acts
/// where the click put the caret.
#[cfg(target_os = "macos")]
#[test]
fn a_menu_command_acts_where_the_click_before_it_was() {
    use crate::menu::MenuAction;
    let pos = egui::pos2(900.0, 500.0);
    let button = |pressed| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    let (none, cmd) = (Modifiers::NONE, Modifiers::COMMAND);
    let both = cmd.plus(Modifiers::SHIFT);
    let mut w = Win::new("first\nsecond", 0, Settings::default());
    w.shell
        .input_order
        .choose(vec![(MenuAction::DeleteLine, true)]);
    w.slow(join(vec![
        vec![Event::PointerMoved(pos), button(true), button(false)],
        modifier(Key::SuperLeft, none, cmd, true),
        modifier(Key::ShiftLeft, cmd, both, true),
        vec![key_event(Key::K, both, false)],
        modifier(Key::ShiftLeft, both, cmd, false),
        modifier(Key::SuperLeft, cmd, none, false),
    ]));
    while w.shell.input_order.pending() {
        w.frame(Vec::new());
    }
    w.settle();
    assert!(w.text().starts_with("first"), "{:?}", w.text());
    assert!(!w.text().contains("second"), "{:?}", w.text());
}
