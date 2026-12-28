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

/// Ctrl+Cmd+F asks for full screen on and off (#1067); with Shift it is
/// distraction-free mode's key and is left alone; in that mode it leaves it.
#[test]
fn ctrl_cmd_f_toggles_full_screen() {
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
    let press = |s: &mut Shell, shift: bool, on: bool| {
        let modifiers = egui::Modifiers {
            shift,
            ctrl: true,
            mac_cmd: true,
            command: true,
            ..Default::default()
        };
        let mut input = egui::RawInput {
            // Down and up: a second down without an up is a repeat.
            events: [true, false]
                .map(|pressed| egui::Event::Key {
                    key: egui::Key::F,
                    physical_key: None,
                    pressed,
                    repeat: false,
                    modifiers,
                })
                .to_vec(),
            ..Default::default()
        };
        input
            .viewports
            .entry(egui::ViewportId::ROOT)
            .or_default()
            .fullscreen = Some(on);
        let mut out = ctx.run_ui(input, |ui| {
            let ctx = ui.ctx().clone();
            s.full_screen_key(&ctx);
        });
        out.textures_delta.clear();
        out.viewport_output[&egui::ViewportId::ROOT]
            .commands
            .iter()
            .find_map(|c| match c {
                egui::ViewportCommand::Fullscreen(on) => Some(*on),
                _ => None,
            })
    };
    assert_eq!(press(&mut s, false, false), Some(true));
    assert_eq!(press(&mut s, false, true), Some(false));
    assert_eq!(press(&mut s, true, false), None);
    for was_full_screen in [false, true] {
        s.focus_mode = Some(was_full_screen);
        assert_eq!(press(&mut s, false, true), Some(false));
        assert!(s.focus_mode.is_none());
    }
    // The shortcut recorder in Settings gets the keys.
    s.recording = Some(MenuAction::Find);
    assert_eq!(press(&mut s, false, false), None);
}

/// A window-system exit restores chrome only after full screen was actually
/// reported. Entry may take several frames or never be reported at all.
#[test]
fn external_full_screen_exit_leaves_distraction_free_mode() {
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
    s.toggle_focus_mode(&ctx);
    assert!(!s.focus_fullscreen_seen);
    let id = s.ws.active().id;
    s.active_view(id).take_focus_request();
    let report = |s: &mut Shell, fullscreen| {
        let mut input = egui::RawInput::default();
        input
            .viewports
            .entry(egui::ViewportId::ROOT)
            .or_default()
            .fullscreen = fullscreen;
        let mut out = ctx.run_ui(input, |ui| s.sync_focus_mode_fullscreen(ui.ctx()));
        out.textures_delta.clear();
        out.viewport_output[&egui::ViewportId::ROOT]
            .commands
            .iter()
            .any(|c| matches!(c, egui::ViewportCommand::Fullscreen(false)))
    };
    for state in [Some(false), None, Some(false)] {
        assert!(!report(&mut s, state));
        assert!(s.focus_mode.is_some(), "entry is still pending");
    }
    assert!(!report(&mut s, Some(true)));
    assert!(s.focus_fullscreen_seen);
    assert!(!report(&mut s, None));
    assert!(s.focus_mode.is_some(), "an absent report is not an exit");
    assert!(
        !report(&mut s, Some(false)),
        "the system already left full screen"
    );
    assert!(s.focus_mode.is_none(), "chrome is restored");
    assert_eq!(s.status.as_ref().unwrap().0, "Distraction-free mode off");
    let id = s.ws.active().id;
    assert!(s.active_view(id).take_focus_request(), "editor keeps focus");
}

/// A system full-screen exit must leave an active text field taking keys.
#[test]
fn external_full_screen_exit_keeps_text_field_focus() {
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
    s.toggle_focus_mode(&ctx);
    let tab = s.ws.active().id;
    s.active_view(tab).take_focus_request();
    let mut query = String::new();
    let mut input = egui::RawInput::default();
    input
        .viewports
        .entry(egui::ViewportId::ROOT)
        .or_default()
        .fullscreen = Some(true);
    let mut out = ctx.run_ui(input, |ui| {
        s.sync_focus_mode_fullscreen(ui.ctx());
        ui.add(egui::TextEdit::singleline(&mut query))
            .request_focus();
    });
    out.textures_delta.clear();
    let field = ctx.memory(|m| m.focused()).expect("text field focus");

    let mut input = egui::RawInput::default();
    input
        .viewports
        .entry(egui::ViewportId::ROOT)
        .or_default()
        .fullscreen = Some(false);
    let mut out = ctx.run_ui(input, |ui| {
        s.sync_focus_mode_fullscreen(ui.ctx());
        ui.add(egui::TextEdit::singleline(&mut query));
    });
    out.textures_delta.clear();
    assert!(s.focus_mode.is_none());
    assert_eq!(ctx.memory(|m| m.focused()), Some(field));
    assert!(!s.active_view(tab).take_focus_request());

    let input = egui::RawInput {
        events: vec![egui::Event::Text("search".into())],
        ..Default::default()
    };
    let mut out = ctx.run_ui(input, |ui| {
        ui.add(egui::TextEdit::singleline(&mut query));
    });
    out.textures_delta.clear();
    assert_eq!(query, "search");
    assert_eq!(s.editor().document().rope().to_string(), "");
}
