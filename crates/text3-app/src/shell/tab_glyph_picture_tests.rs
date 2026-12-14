use super::*;

/// Headless pictures of the tab strip's own glyphs for the G1 review
/// (#567): a log tab's padlock, a pinned tab's pin and the + button
/// (plain and hovered), in each built-in theme at 100 % and 200 %.
/// Not a check; run alone, as the theme is global:
/// `TEXT3_SHOTS=<dir> cargo test -p text3-app --bin text3
/// tab_glyph_pictures -- --ignored --test-threads=1`.
#[test]
#[ignore = "writes pictures for review"]
fn tab_glyph_pictures() {
    let Some(dir) = std::env::var_os("TEXT3_SHOTS") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    std::fs::create_dir_all(&dir).unwrap();
    let files = tempfile::tempdir().unwrap();
    let log = files.path().join("app.log");
    std::fs::write(&log, "2026-12-06 INFO started\n").unwrap();
    let notes = files.path().join("notes.txt");
    std::fs::write(&notes, "pinned\n").unwrap();
    let themes: [(&str, &'static theme::Palette); 4] = [
        ("light", &theme::LIGHT),
        ("dark", &theme::DARK),
        ("hc-dark", &theme::HIGH_CONTRAST),
        ("hc-light", &theme::LIGHT_HIGH_CONTRAST),
    ];
    for (name, palette) in themes {
        for ppp in [1.0f32, 2.0] {
            for (state, hover_plus) in [("plain", false), ("plus-hovered", true)] {
                let ctx = egui::Context::default();
                let mut textures = test_render::Textures::default();
                theme::install(&ctx);
                theme::set_override(&ctx, Some(palette));
                ctx.set_pixels_per_point(ppp);
                let mut shell = Shell::new(
                    Workspace::new(None),
                    Localizer::new(&["en-US"]).unwrap(),
                    Vec::new(),
                    0,
                    None,
                    Settings::default(),
                    None,
                );
                shell.open_log(&log, &ctx);
                shell.open(&notes);
                let i = shell.ws.active_index();
                shell.ws.set_pinned(i, true);
                let size = egui::vec2(420.0, 46.0);
                let mut plus = egui::pos2(-10.0, -10.0);
                let mut last = None;
                for i in 0..8 {
                    let pointer = if hover_plus && i > 3 {
                        plus
                    } else {
                        egui::pos2(-10.0, -10.0)
                    };
                    let input = egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
                        time: Some(i as f64 * 0.05),
                        events: vec![egui::Event::PointerMoved(pointer)],
                        ..Default::default()
                    };
                    let mut out = ctx.run_ui(input, |ui| {
                        let ctx = ui.ctx().clone();
                        let fill = theme::palette(&ctx).surface;
                        egui::Panel::top("tabs")
                            .frame(egui::Frame::NONE.fill(fill))
                            .show(ui, |ui| shell.tab_bar(ui, &ctx));
                        shell.focus.end_frame(&ctx);
                    });
                    textures.apply(&mut out.textures_delta);
                    last = Some(out);
                    // The + button: the strip's last stop.
                    if let Some(id) = shell.focus.last.tabs.last()
                        && let Some(r) = ctx.read_response(*id)
                    {
                        plus = r.rect.center();
                    }
                }
                let path = dir.join(format!("{name}-{}x-{state}.png", ppp as u32));
                let bg = palette.surface;
                test_render::save(&ctx, last.unwrap(), size, bg, &textures, &path);
                theme::set_override(&ctx, None);
            }
        }
    }
}
