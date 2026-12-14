use super::*;

/// The whole window, headless, with the accessibility tree on.
struct Win {
    shell: Shell,
    ctx: egui::Context,
    frame: eframe::Frame,
    time: f64,
}

/// What one frame put out: its repaint delay and its accessibility
/// nodes (label, centre).
struct Out {
    repaint: std::time::Duration,
    nodes: Vec<(String, egui::Pos2)>,
}

impl Win {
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

    fn frame(&mut self, events: Vec<egui::Event>) -> Out {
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
        let repaint = out
            .viewport_output
            .get(&egui::ViewportId::ROOT)
            .map_or(std::time::Duration::MAX, |v| v.repaint_delay);
        let nodes = out
            .platform_output
            .accesskit_update
            .map(|u| {
                u.nodes
                    .into_iter()
                    .filter_map(|(_, n)| {
                        let b = n.bounds()?;
                        let c =
                            egui::pos2(((b.x0 + b.x1) / 2.0) as f32, ((b.y0 + b.y1) / 2.0) as f32);
                        n.label().map(|l| (l.to_owned(), c))
                    })
                    .collect()
            })
            .unwrap_or_default();
        Out { repaint, nodes }
    }

    /// Labels starting with `prefix` in a frame without input.
    fn labels(&mut self, prefix: &str) -> Vec<String> {
        let out = self.frame(Vec::new());
        Self::starting(&out, prefix)
    }

    fn starting(out: &Out, prefix: &str) -> Vec<String> {
        out.nodes
            .iter()
            .filter(|(l, _)| l.starts_with(prefix))
            .map(|(l, _)| l.clone())
            .collect()
    }

    /// Clicks the node labelled `label`; the release frame's output.
    fn click(&mut self, label: &str) -> Out {
        let at = self
            .frame(Vec::new())
            .nodes
            .into_iter()
            .find(|(l, _)| l == label)
            .unwrap_or_else(|| panic!("no {label:?}"))
            .1;
        let button = |pressed| egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        self.frame(vec![egui::Event::PointerMoved(at)]);
        self.frame(vec![button(true)]);
        self.frame(vec![button(false)])
    }
}

/// #737: the status bar is drawn after the editor, so the frame that
/// shows a typed character also shows the caret's new column. Drawn
/// before it, the bar showed the column of the frame before and caught
/// up a frame (a held refresh, 16.7 ms at 60 Hz) later.
#[test]
fn a_typed_key_moves_the_column_in_its_own_frame() {
    let mut w = Win::new();
    assert_eq!(w.shell.caret_line_column(), (0, 0));
    let out = w.frame(vec![egui::Event::Text("m".into())]);
    assert_eq!(
        w.shell.editor().document().text(),
        "m",
        "the key reached the editor"
    );
    assert_eq!(Win::starting(&out, "Ln "), vec!["Ln 1, Col 2".to_owned()]);
}

/// #749: the word and character counts change in the frame of the
/// key too, counted from the last counts and the edited line; before,
/// they came from the background a frame (a held refresh) later.
#[test]
fn a_typed_word_is_counted_in_its_own_frame() {
    let mut w = Win::new();
    w.shell.editor_mut().replace_range(0..0, "one two\nthree\n");
    w.shell
        .editor_mut()
        .execute(text3_app::Command::PlaceCaret {
            at: 7,
            extend: false,
        });
    // The first count of the document comes from the background.
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
    while w.labels("Characters: 12 · Words: 3").is_empty() {
        assert!(
            std::time::Instant::now() < deadline,
            "never counted: {:?}",
            w.frame(Vec::new()).nodes
        );
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let out = w.frame(vec![egui::Event::Text(" four".into())]);
    assert_eq!(w.shell.editor().document().text(), "one two four\nthree\n");
    assert_eq!(
        Win::starting(&out, "Characters:"),
        vec!["Characters: 17 · Words: 4".to_owned()]
    );
}

/// #748 review: a choice in a status bar menu changes the document
/// after the editor was drawn in that frame, so that frame asks for
/// another at once, which shows the change in the bar and the editor.
/// (egui asks for one here already, as the menu closes; the bar's own
/// request keeps it so for choices that close nothing.)
#[test]
fn a_status_menu_choice_draws_one_more_frame() {
    let mut w = Win::new();
    w.shell.editor_mut().replace_range(0..0, "one\ntwo\n");
    assert_eq!(w.labels("LF"), vec!["LF".to_owned()]);
    w.click("LF");
    w.frame(Vec::new());
    let out = w.click("CRLF");
    assert_eq!(out.repaint, std::time::Duration::ZERO, "one more frame");
    assert_eq!(w.shell.editor().line_ending(), LineEnding::CrLf);
    assert_eq!(w.shell.editor().document().text(), "one\r\ntwo\r\n");
    assert_eq!(w.labels("CRLF"), vec!["CRLF".to_owned()]);
}
