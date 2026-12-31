use super::*;

/// Every letter and digit of every interface language has a glyph in the
/// fonts that language gets before any system fallback (#185): the
/// built-in fonts and the system interface font for all, plus the CJK
/// font for ja, ko and zh (skipped, and said so, where it is missing).
#[test]
fn every_language_renders_without_missing_glyphs() {
    for tag in text3_i18n::tags() {
        let source = text3_i18n::source(tag).unwrap();
        let chars: std::collections::BTreeSet<char> = source
            .lines()
            .filter(|l| !l.trim_start().starts_with('#'))
            .map(|l| l.split_once(" = ").map_or(l, |(_, v)| v))
            .flat_map(str::chars)
            // Letters and digits: the scripts. Symbols such as "●"
            // may come from the system font fallback at run time.
            .filter(|c| c.is_alphanumeric())
            .collect();
        let cjk = ["ja", "ko", "zh"].iter().any(|p| tag.starts_with(p));
        let ui = UiFonts {
            ui: text3_app::fonts::ui_face(),
            cjk: text3_app::fonts::cjk_face(tag),
            cjk_more: cjk_more(tag, text3_app::fonts::cjk_face(tag).as_ref()),
        };
        if cjk && ui.cjk.is_none() {
            eprintln!("{tag}: skipped, no CJK system font on this machine");
            continue;
        }
        let ctx = egui::Context::default();
        apply_editor_font(&ctx, None, &ui);
        let mut out = ctx.run_ui(egui::RawInput::default(), |_| {});
        out.textures_delta.clear();
        let font = egui::FontId::proportional(14.0);
        let missing: String =
            ctx.fonts_mut(|f| chars.iter().filter(|c| !f.has_glyph(&font, **c)).collect());
        if !missing.is_empty() && ui.ui.is_none() {
            // No system interface font here (a bare CI image): these
            // come from the system font fallback at run time.
            eprintln!("{tag}: skipped, no system interface font for {missing:?}");
            continue;
        }
        assert!(missing.is_empty(), "{tag}: no glyph for {missing:?}");
    }
}

/// A kana preedit used to prime macOS fontique with Hiragino Sans, so
/// committed Han glyphs sat higher and looked thinner than the same file
/// opened with Han already present (#1041). Compare raster and baseline
/// after both orders, with the actual English-interface font setup.
#[cfg(target_os = "macos")]
#[test]
fn cjk_face_is_independent_of_ime_or_open_order() {
    use skrifa::MetadataProvider;

    #[derive(Debug, PartialEq)]
    struct GlyphSnapshot {
        chr: char,
        baseline: f32,
        ascent: f32,
        height: f32,
        offset: [f32; 2],
        size: [f32; 2],
        pixels: Vec<egui::Color32>,
    }
    fn glyphs(opened: bool, final_text: &str, preedit: &str) -> Vec<GlyphSnapshot> {
        let ctx = egui::Context::default();
        ctx.set_font_providers(vec![std::sync::Arc::new(
            egui_system_font_provider::SystemFontProvider::new().with_locale(Some("en-US")),
        )]);
        let locale = cjk_locale("en-US");
        let cjk = text3_app::fonts::cjk_face(locale).expect("macOS CJK face");
        let ui = UiFonts {
            ui: text3_app::fonts::ui_face(),
            cjk_more: cjk_more(locale, Some(&cjk)),
            cjk: Some(cjk),
        };
        apply_editor_font(&ctx, None, &ui);
        let mut out = ctx.run_ui(Default::default(), |_| {});
        out.textures_delta.clear();
        // Check the face that actually wins fallback for a shared Han
        // character, not only that two rendering orders agree (#1041).
        let expected = text3_app::fonts::cjk_face("ja").expect("Japanese face");
        ctx.fonts_mut(|f| {
            let definitions = f.definitions();
            for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
                let selected = definitions.families[&family]
                    .iter()
                    .find(|name| {
                        let data = &definitions.font_data[*name];
                        skrifa::FontRef::from_index(data.font.as_ref().as_ref(), data.index)
                            .ok()
                            .and_then(|face| face.charmap().map('日'))
                            .is_some()
                    })
                    .expect("a face for shared Han");
                let data = &definitions.font_data[selected];
                assert_eq!(
                    selected,
                    if family == egui::FontFamily::Proportional {
                        "text3-cjk"
                    } else {
                        "text3-cjk-mono"
                    }
                );
                assert_eq!(data.index, expected.1);
                assert_eq!(data.font.as_ref().as_ref(), (*expected.0).as_ref());
            }
        });
        if !opened {
            let mut out = ctx.run_ui(Default::default(), |ui| {
                ui.fonts_mut(|f| {
                    f.layout_no_wrap(
                        "ok".into(),
                        egui::FontId::monospace(16.0),
                        egui::Color32::WHITE,
                    )
                });
                ui.fonts_mut(|f| {
                    f.layout_no_wrap(
                        preedit.into(),
                        egui::FontId::monospace(16.0),
                        egui::Color32::WHITE,
                    )
                });
            });
            out.textures_delta.clear();
        }
        let mut glyphs = Vec::new();
        let mut out = ctx.run_ui(Default::default(), |ui| {
            let g = ui.fonts_mut(|f| {
                f.layout_no_wrap(
                    final_text.into(),
                    egui::FontId::monospace(16.0),
                    egui::Color32::WHITE,
                )
            });
            let image = ui.fonts_mut(|f| f.image());
            glyphs = g.rows[0]
                .glyphs
                .iter()
                .map(|glyph| {
                    let rect = glyph.uv_rect;
                    let mut pixels = Vec::new();
                    for y in rect.min[1]..rect.max[1] {
                        for x in rect.min[0]..rect.max[0] {
                            pixels.push(image.pixels[y as usize * image.size[0] + x as usize]);
                        }
                    }
                    GlyphSnapshot {
                        chr: glyph.chr,
                        baseline: glyph.pos.y,
                        ascent: glyph.font_face_ascent,
                        height: glyph.font_face_height,
                        offset: rect.offset.into(),
                        size: rect.size.into(),
                        pixels,
                    }
                })
                .collect();
        });
        out.textures_delta.clear();
        glyphs
    }
    for (final_text, preedit) in [
        ("ok日本語", "にほんご"),
        ("okかな", "かな"),
        ("ok中文", "zhongwen"),
    ] {
        let opened = glyphs(true, final_text, preedit);
        let typed = glyphs(false, final_text, preedit);
        assert_eq!(opened.len(), typed.len());
        for (a, b) in opened.iter().zip(&typed) {
            assert!(a == b, "glyph {:?} changed after IME preedit", a.chr);
        }
    }
}

/// What the CJK faces cost at startup in an interface without CJK text
/// (#1056): fonts set up and the first pass, with and without them.
#[cfg(target_os = "macos")]
#[test]
#[ignore = "measurement; run with --release --ignored --nocapture"]
fn startup_cost_of_cjk_faces() {
    let rss = || {
        let pid = std::process::id().to_string();
        let args = ["-o", "rss=", "-p", &pid];
        let out = std::process::Command::new("ps")
            .args(args)
            .output()
            .unwrap();
        let kib = String::from_utf8(out.stdout).unwrap();
        kib.trim().parse::<i64>().unwrap()
    };
    let setup = |cjk: bool| {
        let t = std::time::Instant::now();
        let locale = cjk_locale("en");
        let face = cjk.then(|| text3_app::fonts::cjk_face(locale)).flatten();
        let ui = UiFonts {
            ui: text3_app::fonts::ui_face(),
            cjk_more: cjk_more(locale, face.as_ref()),
            cjk: face,
        };
        let ctx = egui::Context::default();
        apply_editor_font(&ctx, None, &ui);
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            ui.label("File");
        });
        out.textures_delta.clear();
        (t.elapsed(), ctx, ui)
    };
    // Cold time and memory: one set-up in a process of its own, as what is
    // shared would count for the first one only. `TEXT3_CJK=0` or `1`.
    if let Ok(cjk) = std::env::var("TEXT3_CJK") {
        let before = rss();
        let (cold, _ctx, _ui) = setup(cjk == "1");
        println!(
            "cjk {cjk}: first {cold:?}, resident +{} KiB",
            rss() - before
        );
        return;
    }
    let mut times = [Vec::new(), Vec::new()];
    for i in 0..200 {
        times[i % 2].push(setup(i % 2 == 1).0);
    }
    for (cjk, t) in times.iter_mut().enumerate() {
        t.sort();
        println!("cjk {}: median {:?}, p95 {:?}", cjk == 1, t[50], t[95]);
    }
}
