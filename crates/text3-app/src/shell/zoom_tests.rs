//! Zoom with Ctrl/Cmd and the wheel, and with a pinch (#1193), through
//! egui's input events in the whole window.

use super::*;
use egui::{Event, Modifiers, MouseWheelSource, MouseWheelUnit, TouchPhase, pos2, vec2};
use text3_app::settings::{FONT_SIZE_MAX, FONT_SIZE_MIN};

const CMD: Modifiers = Modifiers::COMMAND;
const NONE: Modifiers = Modifiers::NONE;

fn wheel_as(
    unit: MouseWheelUnit,
    y: f32,
    phase: TouchPhase,
    source: MouseWheelSource,
    modifiers: Modifiers,
) -> Event {
    Event::MouseWheel {
        unit,
        delta: vec2(0.0, y),
        phase,
        source,
        modifiers,
    }
}

/// A mouse wheel turned by `notches` (positive: away from the user).
fn notch(notches: f32, modifiers: Modifiers) -> Event {
    wheel_as(
        MouseWheelUnit::Line,
        notches,
        TouchPhase::Move,
        MouseWheelSource::Wheel,
        modifiers,
    )
}

fn finger(y: f32, phase: TouchPhase, modifiers: Modifiers) -> Event {
    wheel_as(
        MouseWheelUnit::Point,
        y,
        phase,
        MouseWheelSource::Trackpad,
        modifiers,
    )
}

fn momentum(y: f32, phase: TouchPhase, modifiers: Modifiers) -> Event {
    wheel_as(
        MouseWheelUnit::Point,
        y,
        phase,
        MouseWheelSource::Momentum,
        modifiers,
    )
}

struct Window {
    shell: Shell,
    ctx: egui::Context,
    frame: eframe::Frame,
    time: f64,
    shapes: Vec<egui::epaint::ClippedShape>,
    dir: tempfile::TempDir,
}

impl Window {
    fn empty() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let shell = Shell::new(
            Workspace::new(None),
            Localizer::new(&["en-US"]).unwrap(),
            Vec::new(),
            0,
            None,
            Settings::default(),
            Some(dir.path().join("settings-dir")),
        );
        let ctx = egui::Context::default();
        theme::install(&ctx);
        Self {
            shell,
            ctx,
            frame: eframe::Frame::_new_kittest(),
            time: 0.0,
            shapes: Vec::new(),
            dir,
        }
    }

    /// A document of `lines` lines, scrolled to the top.
    fn text(text: String) -> Self {
        let mut w = Self::empty();
        w.shell.editor_mut().execute(Command::Insert(text));
        w.shell.editor_mut().execute(Command::PlaceCaret {
            at: 0,
            extend: false,
        });
        let id = w.shell.ws.active().id;
        w.shell.active_view(id).reveal();
        w.settle();
        w
    }

    fn lines() -> Self {
        Self::text((0..600).map(|n| format!("line {n:04}\n")).collect())
    }

    fn file(name: &str, text: &str) -> (Self, std::path::PathBuf) {
        let mut w = Self::empty();
        let path = w.dir.path().join(name);
        std::fs::write(&path, text).unwrap();
        w.shell.open(&path);
        w.settle();
        (w, path)
    }

    fn frame(&mut self, events: Vec<Event>) {
        self.time += 0.05;
        let mut input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                vec2(1000.0, 600.0),
            )),
            time: Some(self.time),
            events,
            ..Default::default()
        };
        // As eframe does, before the pass.
        eframe::App::raw_input_hook(&mut self.shell, &self.ctx, &mut input);
        let (shell, frame) = (&mut self.shell, &mut self.frame);
        let mut out = self
            .ctx
            .run_ui(input, |ui| eframe::App::ui(shell, ui, frame));
        out.textures_delta.clear();
        self.shapes = out.shapes;
    }

    fn settle(&mut self) {
        for _ in 0..15 {
            self.frame(Vec::new());
        }
    }

    fn point(&mut self, at: egui::Pos2) {
        self.frame(vec![Event::PointerMoved(at)]);
        self.frame(Vec::new());
    }

    fn size(&self) -> f32 {
        self.shell.settings.font_size
    }

    fn top(&mut self) -> f32 {
        let id = self.shell.ws.active().id;
        self.shell.active_view(id).scroll_top()
    }

    /// Every drawn text and where, clipped to what is on screen.
    fn texts(&self) -> Vec<(String, egui::Rect)> {
        fn walk(shape: &egui::Shape, clip: egui::Rect, out: &mut Vec<(String, egui::Rect)>) {
            match shape {
                egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, clip, out)),
                egui::Shape::Text(t) => {
                    let r = t.galley.rect.translate(t.pos.to_vec2());
                    if r.intersects(clip) {
                        out.push((t.galley.text().to_owned(), r));
                    }
                }
                _ => {}
            }
        }
        let mut out = Vec::new();
        for s in &self.shapes {
            walk(&s.shape, s.clip_rect, &mut out);
        }
        out
    }

    /// The text starting with `prefix` drawn across height `y`, between
    /// `x` edges.
    fn text_at(&self, at: egui::Pos2, prefix: &str) -> String {
        self.texts()
            .into_iter()
            .find(|(t, r)| {
                t.starts_with(prefix)
                    && r.y_range().contains(at.y)
                    && (r.left() - at.x).abs() < 600.0
            })
            .unwrap_or_else(|| panic!("no {prefix:?} at {at}: {:?}", self.texts()))
            .0
    }

    /// The wheel turned by `notches` with the key down, then left to rest.
    fn zoom(&mut self, notches: f32) {
        // One event a notch, as macOS counts events, not lines.
        let whole = vec![notch(notches.signum(), CMD); notches.abs() as usize];
        let part = Some(notches.fract()).filter(|p| *p != 0.0);
        let events = whole.into_iter().chain(part.map(|p| notch(p, CMD)));
        self.frame(events.collect());
        self.settle();
    }

    fn saved_size(&self) -> Option<f32> {
        let dir = self.dir.path().join("settings-dir");
        let text = std::fs::read_to_string(dir.join("settings")).ok()?;
        Settings::decode(&text).map(|s| s.font_size)
    }
}

const AT: egui::Pos2 = pos2(300.0, 300.0);

/// One notch is one step, in both directions, and Actual Size resets it.
#[test]
fn a_wheel_notch_is_one_step() {
    let mut w = Window::lines();
    w.point(AT);
    let start = w.size();
    w.zoom(1.0);
    assert_eq!(w.size(), start + 1.0);
    w.zoom(1.0);
    w.zoom(-1.0);
    assert_eq!(w.size(), start + 1.0);
    w.frame(vec![notch(1.0, CMD), notch(1.0, CMD)]);
    assert_eq!(w.size(), start + 3.0);
    w.shell.dispatch(MenuAction::ZoomReset, &w.ctx.clone());
    assert_eq!(w.size(), FONT_SIZE_DEFAULT);
}

/// macOS gives a slow notch as a fraction of a line and a fast one as
/// many lines: each is one step. Elsewhere lines are notches.
#[test]
fn an_accelerated_wheel_takes_one_step_an_event() {
    let mut w = Window::lines();
    w.point(AT);
    let mac = cfg!(target_os = "macos");
    for (lines, steps) in [(0.1, 1.0), (8.0, 1.0), (-8.0, -1.0), (0.0, 0.0)] {
        w.settle();
        let start = w.size();
        w.frame(vec![notch(lines, CMD)]);
        let wanted = if mac { steps } else { lines.trunc() };
        assert_eq!(w.size() - start, wanted, "{lines} lines");
        w.shell.settings.font_size = start;
    }
}

/// A sideways swipe or tilt with the key does not zoom.
#[test]
fn sideways_does_not_zoom() {
    let mut w = Window::lines();
    w.point(AT);
    let start = w.size();
    for (unit, source, x) in [
        (MouseWheelUnit::Line, MouseWheelSource::Wheel, 3.0),
        (MouseWheelUnit::Point, MouseWheelSource::Trackpad, 200.0),
    ] {
        w.frame(vec![Event::MouseWheel {
            unit,
            delta: vec2(x, 0.0),
            phase: TouchPhase::Move,
            source,
            modifiers: CMD,
        }]);
        w.settle();
        assert_eq!(w.size(), start);
    }
}

/// The commands' limits hold, and the way back starts at once.
#[test]
fn zoom_stops_at_the_limits() {
    let mut w = Window::lines();
    w.point(AT);
    w.zoom(100.0);
    assert_eq!(w.size(), FONT_SIZE_MAX);
    w.zoom(0.7);
    w.zoom(-1.0);
    assert_eq!(w.size(), FONT_SIZE_MAX - 1.0);
    w.zoom(-100.0);
    assert_eq!(w.size(), FONT_SIZE_MIN);
    w.zoom(1.0);
    assert_eq!(w.size(), FONT_SIZE_MIN + 1.0);
}

/// Parts of a notch add up; a turn the other way or a pause drops them.
#[test]
fn parts_of_a_step_are_carried() {
    let part = |y| {
        wheel_as(
            MouseWheelUnit::Point,
            y,
            TouchPhase::Move,
            MouseWheelSource::Unknown,
            CMD,
        )
    };
    let mut w = Window::lines();
    w.point(AT);
    let start = w.size();
    // 40 points are a notch.
    w.frame(vec![part(25.0)]);
    assert_eq!(w.size(), start);
    w.frame(vec![part(25.0)]);
    assert_eq!(w.size(), start + 1.0);
    // 10 are left over; the other way they are gone.
    w.frame(vec![part(-30.0)]);
    assert_eq!(w.size(), start + 1.0);
    w.frame(vec![part(-15.0)]);
    assert_eq!(w.size(), start);
    w.settle();
    w.frame(vec![part(25.0)]);
    w.settle();
    w.frame(vec![part(25.0)]);
    assert_eq!(w.size(), start, "a pause ends the gesture");
}

/// Spreading to twice the distance roughly doubles the size.
#[test]
fn a_pinch_is_proportional() {
    let mut w = Window::lines();
    w.point(AT);
    let start = w.size();
    for _ in 0..50 {
        w.frame(vec![Event::Zoom(2f32.powf(1.0 / 50.0))]);
    }
    assert!(
        (w.size() - 2.0 * start).abs() <= 1.0,
        "{start} {}",
        w.size()
    );
    w.settle();
    for _ in 0..50 {
        w.frame(vec![Event::Zoom(0.5f32.powf(1.0 / 50.0))]);
    }
    assert!((w.size() - start).abs() <= 1.0, "{start} {}", w.size());
}

/// The line under the pointer stays under it, zooming in and out.
#[test]
fn the_line_under_the_pointer_stays() {
    for wrap in [false, true] {
        let mut w = Window::lines();
        w.shell.settings.word_wrap = wrap;
        w.point(AT);
        for _ in 0..40 {
            w.frame(vec![notch(-3.0, NONE)]);
        }
        w.settle();
        let line = w.text_at(AT, "line ");
        let top = w.top();
        assert!(top > 0.0);
        let size = w.size();
        w.zoom(6.0);
        assert_eq!(w.size(), size + 6.0);
        assert_eq!(w.text_at(AT, "line "), line, "wrap {wrap}");
        w.zoom(-9.0);
        assert_eq!(w.text_at(AT, "line "), line, "wrap {wrap}");
    }
}

/// With wrapped rows, the wrapped line under the pointer stays.
#[test]
fn the_wrapped_line_under_the_pointer_stays() {
    let text: String = (0..300)
        .map(|n| format!("line {n:04} {}\n", "word ".repeat(60)))
        .collect();
    let mut w = Window::text(text);
    w.shell.settings.word_wrap = true;
    w.settle();
    w.point(AT);
    for _ in 0..60 {
        w.frame(vec![notch(-3.0, NONE)]);
    }
    w.settle();
    // The first row of a wrapped line.
    let (line, rect) = w
        .texts()
        .into_iter()
        .find(|(t, r)| t.starts_with("line ") && r.top() > 250.0)
        .unwrap();
    let at = pos2(300.0, rect.center().y);
    w.point(at);
    w.zoom(5.0);
    assert_eq!(w.size(), FONT_SIZE_DEFAULT + 5.0);
    assert_eq!(&w.text_at(at, "line ")[..9], &line[..9]);
    w.zoom(-8.0);
    assert_eq!(&w.text_at(at, "line ")[..9], &line[..9]);
}

/// A folded region above the pointer changes nothing.
#[test]
fn the_line_under_the_pointer_stays_with_folds() {
    let text: String = (0..100)
        .map(|n| format!("head {n:04}\n    a\n    b\n    c\n"))
        .collect();
    let mut w = Window::text(text);
    w.shell.editor_mut().toggle_fold(0, 4);
    w.shell.editor_mut().toggle_fold(8, 4);
    w.point(AT);
    w.point(AT);
    for _ in 0..20 {
        w.frame(vec![notch(-3.0, NONE)]);
    }
    w.settle();
    let (line, rect) = w
        .texts()
        .into_iter()
        .find(|(t, r)| t.starts_with("head ") && r.top() > 250.0)
        .unwrap();
    let at = pos2(300.0, rect.center().y);
    w.point(at);
    w.zoom(5.0);
    assert_eq!(w.size(), FONT_SIZE_DEFAULT + 5.0);
    assert_eq!(w.text_at(at, "head "), line);
}

/// A large document wraps on a thread: the line stays then too.
#[test]
fn the_line_under_the_pointer_stays_in_a_large_file() {
    let text: String = (0..30_000)
        .map(|n| format!("line {n:05} {}\n", "word ".repeat(30)))
        .collect();
    let mut w = Window::text(text);
    w.shell.settings.word_wrap = true;
    w.shell.editor_mut().go_to(20_000, 0);
    let id = w.shell.ws.active().id;
    w.shell.active_view(id).reveal();
    let wait = |w: &mut Window| {
        for _ in 0..40 {
            std::thread::sleep(std::time::Duration::from_millis(10));
            w.frame(Vec::new());
        }
    };
    wait(&mut w);
    let (line, rect) = w
        .texts()
        .into_iter()
        .find(|(t, r)| t.starts_with("line ") && r.top() > 150.0)
        .unwrap();
    let at = pos2(300.0, rect.center().y);
    w.point(at);
    for step in [4.0_f32, -7.0] {
        let size = w.size();
        w.frame(vec![notch(step.signum(), CMD); step.abs() as usize]);
        assert_eq!(w.size(), size + step);
        assert_eq!(&w.text_at(at, "line ")[..10], &line[..10], "{step}");
        wait(&mut w);
        assert_eq!(&w.text_at(at, "line ")[..10], &line[..10], "{step}");
    }
}

/// In a split, the pane the pointer is over keeps its line.
#[test]
fn the_pane_under_the_pointer_keeps_its_line() {
    let mut w = Window::lines();
    w.shell.split_pane(Direction::Right);
    w.settle();
    let at = pos2(750.0, 300.0);
    w.point(at);
    for _ in 0..30 {
        w.frame(vec![notch(-3.0, NONE)]);
    }
    w.settle();
    let line = w.text_at(at, "line ");
    w.zoom(6.0);
    assert_eq!(w.size(), FONT_SIZE_DEFAULT + 6.0);
    assert_eq!(w.text_at(at, "line "), line);
}

#[test]
fn the_log_line_under_the_pointer_stays() {
    let mut w = Window::empty();
    let path = w.dir.path().join("app.log");
    let text: String = (1..=2000).map(|n| format!("line {n:04}\n")).collect();
    std::fs::write(&path, text).unwrap();
    let ctx = w.ctx.clone();
    w.shell.open_log(&path, &ctx);
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
    while w
        .shell
        .active_log()
        .is_none_or(|l| l.line_count() < 2000 || l.progress().is_some())
    {
        assert!(std::time::Instant::now() < deadline, "log not indexed");
        w.frame(Vec::new());
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    w.shell.active_log_mut().unwrap().follow = false;
    w.settle();
    w.point(AT);
    for _ in 0..30 {
        w.frame(vec![notch(-3.0, NONE)]);
    }
    w.settle();
    let line = w.text_at(AT, "line ");
    let size = w.size();
    w.zoom(5.0);
    assert_eq!(w.size(), size + 5.0);
    assert_eq!(w.text_at(AT, "line "), line);
    w.zoom(-7.0);
    assert_eq!(w.text_at(AT, "line "), line);
}

#[test]
fn the_preview_block_under_the_pointer_stays() {
    let text: String = (0..200)
        .map(|n| format!("Paragraph {n:03} {}\n\n", "word ".repeat(20)))
        .collect();
    let (mut w, _) = Window::file("notes.md", &text);
    let id = w.shell.ws.active().id;
    w.shell.md_modes.insert(id, MdMode::Preview);
    w.settle();
    let at = pos2(500.0, 300.0);
    w.point(at);
    for _ in 0..30 {
        w.frame(vec![notch(-3.0, NONE)]);
    }
    for _ in 0..3 {
        w.settle();
    }
    let (para, rect) = w
        .texts()
        .into_iter()
        .find(|(t, r)| t.starts_with("Paragraph ") && r.top() > 250.0)
        .unwrap();
    let at = pos2(500.0, rect.center().y);
    w.point(at);
    let size = w.size();
    for step in [5.0, -7.0] {
        w.zoom(step);
        w.settle();
        assert_eq!(&w.text_at(at, "Paragraph ")[..13], &para[..13], "{step}");
    }
    assert_eq!(w.size(), size - 2.0);
}

/// Nothing zooms outside the editor, the log and the preview, under a
/// dialog or a floating window.
#[test]
fn nothing_zooms_elsewhere() {
    let mut w = Window::lines();
    let start = w.size();
    // The tab bar and the status bar.
    for at in [pos2(300.0, 12.0), pos2(300.0, 592.0)] {
        w.point(at);
        w.zoom(1.0);
        assert_eq!(w.size(), start, "{at}");
    }
    w.shell.dialog = Some(Dialog::OpenLink("https://example.org".to_owned()));
    w.settle();
    for at in [pos2(500.0, 300.0), pos2(40.0, 300.0)] {
        w.point(at);
        w.zoom(1.0);
        w.frame(vec![Event::Zoom(1.5)]);
        assert_eq!(w.size(), start, "dialog {at}");
    }
    w.shell.dialog = None;
    w.shell.settings_open = true;
    w.settle();
    w.point(pos2(500.0, 300.0));
    w.zoom(1.0);
    assert_eq!(w.size(), start, "settings window");
    w.shell.settings_open = false;
    w.settle();
    w.point(AT);
    w.zoom(1.0);
    assert_eq!(w.size(), start + 1.0);
}

/// Letting the key go during a scroll or its momentum neither zooms nor
/// jumps; the next plain scroll scrolls as before.
#[test]
fn the_key_let_go_during_a_scroll() {
    let mut w = Window::lines();
    w.point(AT);
    for _ in 0..30 {
        w.frame(vec![notch(-3.0, NONE)]);
    }
    w.settle();
    w.frame(vec![finger(0.0, TouchPhase::Start, CMD)]);
    for _ in 0..4 {
        w.frame(vec![finger(10.0, TouchPhase::Move, CMD)]);
    }
    let (size, top) = (w.size(), w.top());
    assert_eq!(size, FONT_SIZE_DEFAULT + 1.0);
    // The key is let go with the fingers still moving.
    for _ in 0..4 {
        w.frame(vec![finger(30.0, TouchPhase::Move, NONE)]);
    }
    w.frame(vec![finger(0.0, TouchPhase::End, NONE)]);
    // The system goes on with momentum.
    w.frame(vec![momentum(0.0, TouchPhase::Start, NONE)]);
    for _ in 0..6 {
        w.frame(vec![momentum(30.0, TouchPhase::Move, NONE)]);
    }
    w.frame(vec![momentum(0.0, TouchPhase::End, NONE)]);
    w.settle();
    assert_eq!((w.size(), w.top()), (size, top));
    w.frame(vec![finger(0.0, TouchPhase::Start, NONE)]);
    w.frame(vec![finger(-30.0, TouchPhase::Move, NONE)]);
    w.frame(vec![finger(0.0, TouchPhase::End, NONE)]);
    w.frame(vec![momentum(0.0, TouchPhase::Start, NONE)]);
    w.frame(vec![momentum(-30.0, TouchPhase::Move, NONE)]);
    w.frame(vec![momentum(0.0, TouchPhase::End, NONE)]);
    w.settle();
    assert_eq!(w.size(), size);
    assert!((w.top() - top - 60.0).abs() < 1.0, "{top} {}", w.top());
}

/// Momentum never zooms, also with the key held.
#[test]
fn momentum_does_not_zoom() {
    let mut w = Window::lines();
    w.point(AT);
    let size = w.size();
    w.frame(vec![finger(0.0, TouchPhase::Start, NONE)]);
    w.frame(vec![finger(-10.0, TouchPhase::Move, NONE)]);
    w.frame(vec![finger(0.0, TouchPhase::End, NONE)]);
    w.frame(vec![momentum(0.0, TouchPhase::Start, CMD)]);
    for _ in 0..6 {
        w.frame(vec![momentum(30.0, TouchPhase::Move, CMD)]);
    }
    w.settle();
    assert_eq!(w.size(), size);
}

/// The settings file is written once the gesture settles, or on quit.
#[test]
fn the_size_is_saved_after_the_gesture() {
    let mut w = Window::lines();
    w.point(AT);
    let start = w.size();
    for _ in 0..4 {
        w.frame(vec![notch(1.0, CMD)]);
        assert_eq!(w.saved_size(), None);
    }
    w.settle();
    assert_eq!(w.saved_size(), Some(start + 4.0));
    w.frame(vec![notch(1.0, CMD)]);
    assert_eq!(w.saved_size(), Some(start + 4.0));
    w.shell.exiting();
    assert_eq!(w.saved_size(), Some(start + 5.0));
}
