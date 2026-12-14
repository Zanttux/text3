use super::*;

/// Headless pictures of the toolbar for the G1 review and for
/// refactors that must not change it (#572, #567): a hovered button
/// and the overflow menu open, in each built-in theme at 100 % and
/// 200 %. Not a check; run alone, as the theme is global:
/// `TEXT3_SHOTS=<dir> cargo test -p text3-app --bin text3
/// toolbar_pictures -- --ignored --test-threads=1`.
#[test]
#[ignore = "writes pictures for review"]
fn toolbar_pictures() {
    let Some(dir) = std::env::var_os("TEXT3_SHOTS") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    std::fs::create_dir_all(&dir).unwrap();
    let themes: [(&str, &'static theme::Palette); 4] = [
        ("light", &theme::LIGHT),
        ("dark", &theme::DARK),
        ("hc-dark", &theme::HIGH_CONTRAST),
        ("hc-light", &theme::LIGHT_HIGH_CONTRAST),
    ];
    for (name, palette) in themes {
        for ppp in [1.0f32, 2.0] {
            for (state, at, click) in [
                ("hover", egui::pos2(22.0, 12.0), false),
                ("more-open", egui::pos2(256.0, 12.0), true),
            ] {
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
                    Settings {
                        toolbar_visible: true,
                        ..Settings::default()
                    },
                    None,
                );
                let size = egui::vec2(300.0, 260.0);
                let mut last = None;
                for i in 0..8 {
                    let mut events = vec![egui::Event::PointerMoved(at)];
                    if click && i == 3 {
                        for pressed in [true, false] {
                            events.push(egui::Event::PointerButton {
                                pos: at,
                                button: egui::PointerButton::Primary,
                                pressed,
                                modifiers: egui::Modifiers::NONE,
                            });
                        }
                    }
                    let input = egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
                        time: Some(i as f64 * 0.05),
                        events,
                        ..Default::default()
                    };
                    let mut out = ctx.run_ui(input, |ui| {
                        let ctx = ui.ctx().clone();
                        let fill = theme::palette(&ctx).surface;
                        egui::Panel::top("toolbar")
                            .frame(egui::Frame::NONE.fill(fill))
                            .show(ui, |ui| shell.toolbar_row(ui));
                        shell.focus.end_frame(&ctx);
                    });
                    textures.apply(&mut out.textures_delta);
                    last = Some(out);
                }
                let path = dir.join(format!("{name}-{}x-{state}.png", ppp as u32));
                let bg = palette.canvas;
                test_render::save(&ctx, last.unwrap(), size, bg, &textures, &path);
                theme::set_override(&ctx, None);
            }
        }
    }
}
