use super::*;

/// The delimiter is a drop-down named "Delimiter" whose value is the
/// current choice (#195).
#[test]
fn delimiter_is_a_named_drop_down() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("t.csv");
    std::fs::write(&path, "a;b\n1;2\n").unwrap();
    let mut shell = Shell::new(
        Workspace::new(None),
        Localizer::new(&["en-US"]).unwrap(),
        Vec::new(),
        0,
        None,
        Settings::default(),
        None,
    );
    shell.open(&path);
    let id = shell.ws.active().id;
    shell.structured.insert(id);
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let mut found = None;
    for n in 0..3 {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(800.0, 400.0),
            )),
            time: Some(n as f64 * 0.05),
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| {
            egui::CentralPanel::default().show(ui, |ui| shell.structured_area(ui, id));
        });
        out.textures_delta.clear();
        let update = out.platform_output.accesskit_update.unwrap();
        if let Some((_, node)) = update
            .nodes
            .into_iter()
            .find(|(_, node)| node.label() == Some("Delimiter"))
        {
            found = Some(node);
        }
    }
    let node = found.expect("a node named Delimiter");
    assert_eq!(node.value(), Some("Semicolon"));
}
