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
