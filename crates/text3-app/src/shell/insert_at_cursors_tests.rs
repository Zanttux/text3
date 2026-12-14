use super::*;

/// Insert Text or Numbers puts a sequence at three cursors in one step,
/// and its note says how the input is read (Column Editor, roadmap).
#[test]
fn numbers_at_three_cursors() {
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let mut s = Shell::new(
        Workspace::new(None),
        Localizer::new(&["en-US"]).unwrap(),
        Vec::new(),
        0,
        None,
        Settings::default(),
        None,
    );
    s.editor_mut().replace_range(0..0, "a\nb\nc");
    s.editor_mut().select(0..0);
    s.dispatch(MenuAction::AddCursorBelow, &ctx);
    s.dispatch(MenuAction::AddCursorBelow, &ctx);
    assert_eq!(s.editor().selections().len(), 3);
    assert_eq!(
        s.insert_at_cursors_note("001", 3),
        "Inserts 001, 002, 003 at 3 cursors"
    );
    assert_eq!(s.insert_at_cursors_note("'7", 1), "Inserts “7” at 1 cursor");
    assert!(
        s.insert_at_cursors_note("2-1", 4)
            .starts_with("The sequence goes below 0 at cursor 4.")
    );
    s.dispatch(MenuAction::InsertAtCursors, &ctx);
    let frame = |s: &mut Shell, events: Vec<egui::Event>| {
        let input = egui::RawInput {
            events,
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| {
            let ctx = ui.ctx().clone();
            s.goto_palette(&ctx);
        });
        out.textures_delta.clear();
        out.platform_output.accesskit_update
    };
    frame(&mut s, Vec::new());
    frame(&mut s, vec![egui::Event::Text("001".into())]);
    let update = frame(&mut s, Vec::new()).expect("accesskit");
    let hint = s.t("insert-at-cursors-hint", &[]);
    let field = update
        .nodes
        .iter()
        .find(|(_, n)| n.label() == Some(hint.as_str()))
        .map(|(_, n)| n)
        .expect("the field is named by its hint");
    assert_eq!(
        field.description(),
        Some("Inserts 001, 002, 003 at 3 cursors")
    );
    let enter = egui::Event::Key {
        key: egui::Key::Enter,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    };
    frame(&mut s, vec![enter]);
    assert_eq!(s.editor().document().rope().to_string(), "001a\n002b\n003c");
    assert!(s.editor_mut().document().can_undo());
}
