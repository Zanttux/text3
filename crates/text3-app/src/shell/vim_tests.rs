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
