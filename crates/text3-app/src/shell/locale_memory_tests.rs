use super::*;

/// A translated window draws, opens a file and types without ever
/// parsing the en-US strings: every shipped locale is complete, so the
/// fallback bundle (about 0.5 MiB of heap) stays unloaded (#309).
#[test]
fn translated_window_never_parses_en_us() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("teksti.txt");
    std::fs::write(&path, "Hei maailma\nToinen rivi\n").unwrap();
    for tag in ["fi-FI", "de-DE", "ja-JP"] {
        let mut shell = Shell::new(
            Workspace::new(None),
            Localizer::new(&[tag]).unwrap(),
            Vec::new(),
            0,
            None,
            Settings::default(),
            None,
        );
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut frame = eframe::Frame::_new_kittest();
        let mut time = 0.0;
        let mut run = |shell: &mut Shell, events: Vec<egui::Event>| {
            time += 1.0 / 60.0;
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1000.0, 700.0),
                )),
                time: Some(time),
                events,
                ..Default::default()
            };
            let mut out = ctx.run_ui(input, |ui| eframe::App::ui(shell, ui, &mut frame));
            out.textures_delta.clear();
        };
        run(&mut shell, Vec::new());
        shell.open(&path);
        shell.focus_active();
        for _ in 0..3 {
            run(&mut shell, Vec::new());
        }
        run(&mut shell, vec![egui::Event::Text("x".into())]);
        for _ in 0..3 {
            run(&mut shell, Vec::new());
        }
        assert!(!shell.l10n.fallback_loaded(), "{tag} parsed en-US");
    }
}
