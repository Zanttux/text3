//! The whole window, headless (#1196).

use egui::{Event, Key, Modifiers};

use super::*;

struct Win {
    shell: Shell,
    ctx: egui::Context,
    frame: eframe::Frame,
    time: f64,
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

    fn frame(&mut self, events: Vec<Event>) {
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
    }

    fn run(&mut self, action: MenuAction) {
        let ctx = self.ctx.clone();
        self.shell.dispatch(action, &ctx);
    }

    /// Frames until no search is on its way, however long its thread takes.
    fn wait(&mut self) {
        let started = std::time::Instant::now();
        while self.shell.bracket_jump.is_some() {
            std::thread::yield_now();
            self.frame(Vec::new());
            assert!(started.elapsed().as_secs() < 120, "the search never ended");
        }
    }

    /// Take the thread's answer with no frame in between, so that nothing
    /// puts back what the test switched.
    fn answer(&mut self) {
        let started = std::time::Instant::now();
        while self.shell.bracket_jump.is_some() {
            std::thread::yield_now();
            self.shell.poll_bracket_jump(&self.ctx);
            assert!(started.elapsed().as_secs() < 120, "the search never ended");
        }
    }

    fn selection(&self) -> (usize, usize) {
        let s = self.shell.editor().selections().primary();
        (s.anchor, s.head)
    }

    fn status(&self) -> Option<&str> {
        self.shell.status.as_ref().map(|s| s.0.as_str())
    }
}

/// A pair too far apart to be found in the command's own frame.
fn far() -> (String, usize) {
    let text = format!("({})", "x\n".repeat(80_000));
    let close = text.chars().count() - 1;
    (text, close)
}

fn key(key: Key, modifiers: Modifiers) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers,
    }
}

const GO: MenuAction = MenuAction::GoToMatchingBracket;
const INSIDE: MenuAction = MenuAction::SelectInsideBrackets;

#[test]
fn a_near_pair_moves_at_once_and_back() {
    let mut w = Win::new("(abc)", 0, Settings::default());
    w.run(GO);
    assert_eq!(w.selection(), (4, 4));
    w.run(GO);
    assert_eq!(w.selection(), (0, 0));
    w.run(INSIDE);
    assert_eq!(w.selection(), (1, 4));
    assert!(w.shell.bracket_jump.is_none());
    assert_eq!(w.shell.editor().document().text(), "(abc)");
}

/// Without a native menu the keys are the shell's own: the move is done
/// before the same frame's text is typed. (A native menu's event runs the
/// same dispatch.)
#[test]
fn typing_in_the_frame_of_the_keys_lands_at_the_new_place() {
    let mut w = Win::new("(abc)", 0, Settings::default());
    w.frame(vec![
        key(Key::J, Modifiers::COMMAND),
        Event::Text("x".into()),
    ]);
    assert_eq!(w.shell.editor().document().text(), "(abcx)");
}

#[test]
fn a_far_pair_is_found_on_a_thread() {
    let (text, close) = far();
    let mut w = Win::new(&text, 0, Settings::default());
    w.run(GO);
    assert!(w.shell.bracket_jump.is_some(), "not in the command's frame");
    assert_eq!(w.selection(), (0, 0));
    w.wait();
    assert_eq!(w.selection(), (close, close));
    w.run(INSIDE);
    w.wait();
    assert_eq!(w.selection(), (1, close));
}

#[test]
fn a_far_search_is_dropped_once_the_person_goes_on() {
    let (text, _) = far();
    let click = Event::PointerButton {
        pos: egui::pos2(990.0, 590.0),
        button: egui::PointerButton::Primary,
        pressed: true,
        modifiers: Modifiers::NONE,
    };
    for event in [
        key(Key::ArrowRight, Modifiers::NONE),
        Event::Text("y".into()),
        click,
    ] {
        let mut w = Win::new(&text, 0, Settings::default());
        w.run(GO);
        w.frame(vec![event]);
        assert!(w.shell.bracket_jump.is_none());
    }
    // Moved, edited or another command, without any input: the answer is
    // for somewhere else.
    for change in [
        |w: &mut Win| w.shell.editor_mut().set_selection(3, 3),
        |w: &mut Win| {
            w.shell.editor_mut().execute(Command::Insert("y".into()));
            w.shell.editor_mut().set_selection(0, 0);
        },
        |w: &mut Win| w.run(MenuAction::New),
    ] {
        let mut w = Win::new(&text, 0, Settings::default());
        w.run(GO);
        change(&mut w);
        let before = w.selection();
        w.wait();
        assert_eq!(w.selection(), before);
    }
}

/// The other tab has the same text, history and cursor, so only the tab's
/// identity tells them apart.
#[test]
fn a_far_answer_is_not_for_another_tab() {
    let (text, _) = far();
    let mut w = Win::new(&text, 0, Settings::default());
    w.run(MenuAction::New);
    w.shell.editor_mut().execute(Command::Insert(text));
    w.shell.editor_mut().set_selection(0, 0);
    for _ in 0..5 {
        w.frame(Vec::new());
    }
    w.shell.ws.activate(0);
    w.shell.editor_mut().set_selection(0, 0);
    w.run(GO);
    assert!(w.shell.bracket_jump.is_some());
    w.shell.ws.activate(1);
    w.answer();
    assert_eq!(w.selection(), (0, 0));
}

#[test]
fn a_far_answer_is_not_for_another_pane() {
    let (text, _) = far();
    let mut w = Win::new(&text, 0, Settings::default());
    w.run(MenuAction::SplitEditor);
    for _ in 0..5 {
        w.frame(Vec::new());
    }
    w.run(GO);
    assert!(w.shell.bracket_jump.is_some());
    let split = w.shell.split.as_mut().unwrap();
    let other = 1 - split.focus();
    assert!(split.set_focus(other));
    w.answer();
    assert_eq!(w.selection(), (0, 0));
}

#[test]
fn no_pair_says_so_and_moves_nothing() {
    for (text, at) in [("abc", 1), ("(]", 1)] {
        let mut w = Win::new(text, at, Settings::default());
        w.run(GO);
        assert_eq!(w.selection(), (at, at));
        assert_eq!(w.status(), Some("No matching bracket found."));
    }
    // Far: searched for on the thread, then the same.
    let mut w = Win::new(
        &format!("({}", "x\n".repeat(80_000)),
        0,
        Settings::default(),
    );
    w.run(GO);
    w.wait();
    assert_eq!(w.selection(), (0, 0));
    assert_eq!(w.status(), Some("No matching bracket found."));
}

#[test]
fn a_recorded_macro_holds_the_far_jump_once_it_happens() {
    let (text, close) = far();
    let mut w = Win::new(&text, 0, Settings::default());
    w.run(MenuAction::RecordMacro);
    w.run(GO);
    w.wait();
    assert_eq!(w.selection(), (close, close));
    w.run(MenuAction::RecordMacro);
    assert_eq!(
        w.shell.macro_cmds,
        [Command::Brackets {
            select_inside: false
        }]
    );
    w.run(MenuAction::PlayMacro);
    assert_eq!(w.selection(), (0, 0));
}

#[test]
fn column_mode_ends() {
    let mut w = Win::new("(abc)\n(def)", 0, Settings::default());
    let column = Modifiers::CTRL | Modifiers::ALT | Modifiers::SHIFT;
    w.frame(vec![key(Key::ArrowDown, column)]);
    w.frame(vec![key(Key::ArrowRight, column)]);
    let id = w.shell.ws.active().id;
    assert!(w.shell.active_view(id).in_column_mode());
    w.run(GO);
    assert!(!w.shell.active_view(id).in_column_mode());
}

#[test]
fn vim_visual_mode_follows_the_selection() {
    use text3_core::vim::Mode;
    let mode = |w: &mut Win| {
        let id = w.shell.ws.active().id;
        w.shell.active_view(id).vim_state().map(|v| v.0)
    };
    let settings = Settings {
        vim_keys: true,
        ..Settings::default()
    };
    let mut w = Win::new("(abc)", 0, settings);
    w.run(INSIDE);
    w.frame(Vec::new());
    assert_eq!(mode(&mut w), Some(Mode::Visual));
    w.run(GO);
    w.frame(Vec::new());
    assert_eq!(mode(&mut w), Some(Mode::Normal));
}
