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

#[test]
fn the_window_is_cleared_with_each_themes_canvas() {
    let (_, user) =
        crate::themes::parse("name = Ocean\ndark = true\ncanvas = #001122\ntext = #ddeeff\n")
            .unwrap();
    let user: &'static theme::Palette = Box::leak(Box::new(user));
    let shell = shell();
    for (name, p) in [
        ("light", &theme::LIGHT),
        ("dark", &theme::DARK),
        ("high contrast", &theme::HIGH_CONTRAST),
        ("light high contrast", &theme::LIGHT_HIGH_CONTRAST),
        ("user", user),
    ] {
        let ctx = egui::Context::default();
        theme::install(&ctx);
        theme::set_override(&ctx, Some(p));
        let visuals = ctx.global_style().visuals.clone();
        assert_eq!(
            eframe::App::clear_color(&shell, &visuals),
            p.canvas.to_normalized_gamma_f32(),
            "{name}"
        );
        theme::set_override(&ctx, None);
    }
}

/// The Windows wrapper passes it on (it implements `App` itself).
#[test]
fn the_session_wrapper_clears_with_the_shells_colour() {
    let ctx = egui::Context::default();
    theme::install(&ctx);
    theme::set_override(&ctx, Some(&theme::DARK));
    let visuals = ctx.global_style().visuals.clone();
    let wrapped = end_session::Shared::new_for_test(shell());
    assert_eq!(
        eframe::App::clear_color(&wrapped, &visuals),
        theme::DARK.canvas.to_normalized_gamma_f32()
    );
    theme::set_override(&ctx, None);
}

/// The editor's bottom edge fades into the canvas colour although the
/// area is not filled (egui takes the colour from the frame stack).
#[test]
fn the_editors_scroll_fade_is_drawn_in_the_canvas_colour() {
    let ctx = egui::Context::default();
    theme::install(&ctx);
    let mut shell = shell();
    let text: String = (0..500).map(|n| format!("line {n}\n")).collect();
    shell.editor_mut().execute(Command::Insert(text));
    shell.editor_mut().execute(Command::PlaceCaret {
        at: 0,
        extend: false,
    });
    let canvas = theme::palette(&ctx).canvas;
    let mut frame = eframe::Frame::_new_kittest();
    let mut out = None;
    for i in 0..5 {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(900.0, 600.0),
            )),
            time: Some(f64::from(i) * 0.05),
            ..Default::default()
        };
        let mut o = ctx.run_ui(input, |ui| eframe::App::ui(&mut shell, ui, &mut frame));
        o.textures_delta.clear();
        out = Some(o);
    }
    let faded = canvas.gamma_multiply(ctx.global_style().spacing.scroll.fade.strength);
    let mut found = false;
    for c in &out.unwrap().shapes {
        if let egui::Shape::Mesh(m) = &c.shape
            && m.vertices.iter().any(|v| v.color == faded)
            && m.vertices
                .iter()
                .any(|v| v.color == egui::Color32::TRANSPARENT)
        {
            found = true;
        }
    }
    assert!(found, "no fade in {faded:?}");
}
