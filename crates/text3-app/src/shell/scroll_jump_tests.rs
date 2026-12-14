use super::*;

/// The whole window, headless, with Text³'s styles.
struct Window {
    shell: Shell,
    ctx: egui::Context,
    frame: eframe::Frame,
    time: f64,
}

impl Window {
    /// A 3,000-line document with "needle" only on line 2,500, the
    /// caret at the start.
    fn new() -> Self {
        let shell = Shell::new(
            Workspace::new(None),
            Localizer::new(&["en-US"]).unwrap(),
            Vec::new(),
            0,
            None,
            Settings::default(),
            None,
        );
        let ctx = egui::Context::default();
        theme::install(&ctx);
        assert_eq!(
            ctx.global_style().scroll_animation,
            egui::style::ScrollAnimation::none()
        );
        let mut w = Self {
            shell,
            ctx,
            frame: eframe::Frame::_new_kittest(),
            time: 0.0,
        };
        let text: String = (0..3000)
            .map(|n| {
                if n == 2500 {
                    "needle\n".to_owned()
                } else {
                    format!("line {n:04}\n")
                }
            })
            .collect();
        w.shell.editor_mut().execute(Command::Insert(text));
        w.shell.editor_mut().execute(Command::PlaceCaret {
            at: 0,
            extend: false,
        });
        let id = w.shell.ws.active().id;
        w.shell.active_view(id).reveal();
        for _ in 0..20 {
            w.frame(Vec::new());
        }
        assert_eq!(w.top(), 0.0);
        w
    }

    fn frame(&mut self, events: Vec<egui::Event>) {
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

    /// The editor's scroll offset in the last frame.
    fn top(&mut self) -> f32 {
        let id = self.shell.ws.active().id;
        self.shell.active_view(id).scroll_top()
    }

    /// The scroll offset of each frame after the one that asked for
    /// the jump, until it has stood still for five frames.
    fn after(&mut self) -> Vec<f32> {
        let mut tops = Vec::new();
        let mut still = 0;
        while still < 5 {
            assert!(tops.len() < 100, "never settled: {tops:?}");
            self.frame(Vec::new());
            let top = self.top();
            still = if tops.last() == Some(&top) {
                still + 1
            } else {
                0
            };
            tops.push(top);
        }
        tops.truncate(tops.len() - 5);
        tops
    }

    /// The jump reached its target: the view scrolled down and the
    /// caret's row is wholly in view.
    fn landed(&mut self, tops: &[f32]) {
        assert!(self.top() > 0.0, "nothing scrolled: {tops:?}");
        let id = self.shell.ws.active().id;
        assert!(
            self.shell.active_view(id).caret_shown(),
            "caret out of view at {}: {tops:?}",
            self.top()
        );
    }

    /// Find Next to the far match; the offsets it scrolls through.
    fn find_far(&mut self) -> Vec<f32> {
        self.shell.find.open(false, Some("needle".into()));
        self.frame(Vec::new());
        self.shell.find_step(true);
        let sel = self.shell.editor().selections().primary().range();
        let at = self.shell.editor().document().rope().line_to_char(2500);
        assert_eq!(sel, at..at + "needle".len());
        // This frame asks the scroll area to show the match.
        self.frame(Vec::new());
        self.after()
    }
}

/// #520: a far Find jump lands in the next frame, as Page Down and
/// the preview do. With egui's default scroll animation it took 7
/// frames (6 of them repaints between the two places, about 0.3 s).
#[test]
fn a_far_find_jump_lands_in_one_frame() {
    let mut w = Window::new();
    let tops = w.find_far();
    assert_eq!(tops.len(), 1, "one frame to land, not {tops:?}");
    w.landed(&tops);
}

/// Go to line lands at once too.
#[test]
fn go_to_line_lands_in_one_frame() {
    let mut w = Window::new();
    w.shell.editor_mut().go_to(2900, 0);
    let id = w.shell.ws.active().id;
    w.shell.active_view(id).reveal();
    w.frame(Vec::new());
    let tops = w.after();
    assert_eq!(tops.len(), 1, "{tops:?}");
    w.landed(&tops);
}

/// So does Ctrl/Cmd+End, from the keyboard.
#[test]
fn ctrl_end_lands_in_one_frame() {
    let mut w = Window::new();
    w.frame(vec![egui::Event::Key {
        key: egui::Key::End,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::COMMAND,
    }]);
    let end = w.shell.editor().document().len_chars();
    assert_eq!(w.shell.editor().selections().primary().head, end);
    let tops = w.after();
    assert_eq!(tops.len(), 1, "{tops:?}");
    w.landed(&tops);
}

/// Mouse wheel scrolling stays smooth: egui spreads a wheel notch
/// over a few frames, apart from the jump animation turned off here.
#[test]
fn wheel_scrolling_stays_smooth() {
    let mut w = Window::new();
    w.frame(vec![
        egui::Event::PointerMoved(egui::pos2(500.0, 300.0)),
        egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Line,
            delta: egui::vec2(0.0, -3.0),
            phase: egui::TouchPhase::Move,
            modifiers: egui::Modifiers::NONE,
            source: egui::MouseWheelSource::Wheel,
        },
    ]);
    let first = w.top();
    let tops = w.after();
    let last = *tops.last().unwrap();
    assert!(last > 0.0, "scrolled down: {first} {tops:?}");
    assert!(first < last, "spread over frames: {first} {tops:?}");
    assert!(tops.len() >= 2, "{first} {tops:?}");
}
