use super::*;

fn esc_frame(ctx: &egui::Context, s: &mut Shell) {
    let input = egui::RawInput {
        events: vec![egui::Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }],
        ..Default::default()
    };
    let mut out = ctx.run_ui(input, |ui| {
        let ctx = ui.ctx().clone();
        s.focus_mode_escape(&ctx);
    });
    out.textures_delta.clear();
}

/// Escape leaves distraction-free mode last: after the find bar and a
/// selection; the menu item shows the state.
#[test]
fn escape_leaves_last() {
    let ctx = egui::Context::default();
    let mut s = Shell::new(
        Workspace::new(None),
        Localizer::new(&["en-US"]).unwrap(),
        Vec::new(),
        0,
        None,
        Settings::default(),
        None,
    );
    s.editor_mut().replace_range(0..0, "some text");
    s.dispatch(MenuAction::DistractionFree, &ctx);
    assert!(s.focus_mode.is_some());
    assert!(s.item_state(MenuAction::DistractionFree).checked);
    assert_eq!(
        s.status.as_ref().unwrap().0,
        "Distraction-free mode. Press Esc to leave."
    );
    s.find.open = true;
    esc_frame(&ctx, &mut s);
    assert!(s.focus_mode.is_some(), "the find bar takes Escape first");
    s.find.open = false;
    s.editor_mut().select(0..4);
    esc_frame(&ctx, &mut s);
    assert!(s.focus_mode.is_some(), "then the selection");
    assert!(s.editor().selections().primary().range().is_empty());
    esc_frame(&ctx, &mut s);
    assert!(s.focus_mode.is_none(), "then the mode");
    assert_eq!(s.status.as_ref().unwrap().0, "Distraction-free mode off");
}
