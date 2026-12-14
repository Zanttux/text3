use super::*;

fn shell() -> Shell {
    Shell::new(
        Workspace::new(None),
        Localizer::new(&["en-US"]).unwrap(),
        Vec::new(),
        0,
        None,
        Settings::default(),
        None,
    )
}

fn esc() -> egui::Event {
    egui::Event::Key {
        key: egui::Key::Escape,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }
}

/// Draw the floating windows for one frame.
fn frame(ctx: &egui::Context, shell: &mut Shell, events: Vec<egui::Event>) {
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(1000.0, 800.0),
        )),
        events,
        ..Default::default()
    };
    let mut out = ctx.run_ui(input, |ui| {
        let ctx = ui.ctx().clone();
        shell.floating_last = shell.floating_now.take();
        shell.one_floating_window();
        shell.settings_window(&ctx);
        shell.about_window(&ctx);
        shell.encoding_window(&ctx);
    });
    out.textures_delta.clear();
}

/// Escape closes Settings, About and the encoding chooser (as Cancel),
/// each with the focus in it or nowhere (#192).
#[test]
fn escape_closes_each_window() {
    let ctx = egui::Context::default();
    let mut s = shell();
    s.settings_open = true;
    frame(&ctx, &mut s, Vec::new());
    frame(&ctx, &mut s, vec![esc()]);
    assert!(!s.settings_open, "Settings");
    s.about_open = true;
    frame(&ctx, &mut s, Vec::new());
    frame(&ctx, &mut s, vec![esc()]);
    assert!(!s.about_open, "About");
    s.encoding_pick = Some(EncodingPick::Save {
        selected: 0,
        error: None,
    });
    frame(&ctx, &mut s, Vec::new());
    frame(&ctx, &mut s, vec![esc()]);
    assert!(s.encoding_pick.is_none(), "encoding chooser");
}

/// Close Tab with the focus in a window closes the window, not the tab;
/// opening a second window closes the first.
#[test]
fn close_tab_closes_the_focused_window_and_one_is_open() {
    let ctx = egui::Context::default();
    let mut s = shell();
    s.settings_open = true;
    s.settings_focus = true;
    frame(&ctx, &mut s, Vec::new());
    frame(&ctx, &mut s, Vec::new());
    assert_eq!(s.floating_now, Some(Floating::Settings));
    let tabs = s.ws.len();
    s.dispatch(MenuAction::CloseTab, &ctx);
    assert!(!s.settings_open);
    assert_eq!(s.ws.len(), tabs);
    s.settings_open = true;
    frame(&ctx, &mut s, Vec::new());
    s.about_open = true;
    frame(&ctx, &mut s, Vec::new());
    assert!(s.about_open && !s.settings_open, "the newest one stays");
}

/// Compare with… is a quick-pick of the other tabs when there are two
/// or more (#192).
#[test]
fn compare_with_is_a_quick_pick() {
    let ctx = egui::Context::default();
    let mut s = shell();
    s.ws.new_tab();
    s.ws.new_tab();
    s.dispatch(MenuAction::CompareTabs, &ctx);
    assert!(s.palette.open);
    assert_eq!(s.palette.mode, crate::palette::Mode::CompareWith);
}
