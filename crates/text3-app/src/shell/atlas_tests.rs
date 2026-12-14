use super::{ATLAS_SIDE_MAX, atlas_side};
use eframe::egui;

#[test]
fn atlas_width_is_capped() {
    assert_eq!(atlas_side(16384), 4096);
    assert_eq!(atlas_side(8192), 4096);
    assert_eq!(atlas_side(4096), 4096);
    // A smaller GPU limit is kept.
    assert_eq!(atlas_side(2048), 2048);
}

/// How full the atlas is after a few frames of `glyphs` distinct glyphs
/// near `size` points at 2×, with the GPU offering `gpu` px.
fn fill_ratio(gpu: usize, size: f32, glyphs: usize) -> (f32, [usize; 2]) {
    let ctx = egui::Context::default();
    let mut input = egui::RawInput {
        max_texture_side: Some(atlas_side(gpu)),
        ..Default::default()
    };
    input
        .viewports
        .entry(egui::ViewportId::ROOT)
        .or_default()
        .native_pixels_per_point = Some(2.0);
    // The default fonts have no CJK, so distinct glyphs come from the
    // printable ASCII set at slightly different sizes. With sub-pixel
    // binning each takes up to four slots, about the area of one CJK
    // glyph (which is wider but never binned).
    let ascii: String = ('!'..='~').collect();
    let per_size = ascii.len();
    let mut ratio = 0.0;
    for _ in 0..3 {
        let mut out = ctx.run_ui(input.clone(), |ui| {
            for k in 0..glyphs.div_ceil(per_size) {
                let font = egui::FontId::proportional(size - k as f32 * 0.05);
                ui.label(egui::RichText::new(ascii.clone()).font(font));
            }
        });
        out.textures_delta.clear();
        ratio = ctx.fonts(|f| f.font_atlas_fill_ratio());
    }
    (ratio, ctx.fonts(|f| f.font_image_size()))
}

/// A 1512 x 982 pt window (a 14-inch laptop at 2×) filled with
/// distinct glyphs at the largest font size (40 pt, 37 x 24 cells)
/// fits the capped atlas without coming near the 80 % at which egui
/// clears and rebuilds it (or overflowing, which garbles text).
#[test]
fn capped_atlas_holds_a_screen_of_large_glyphs() {
    let (ratio, size) = fill_ratio(16384, 40.0, 37 * 24);
    assert_eq!(size[0], ATLAS_SIDE_MAX);
    assert!(ratio < 0.4, "atlas {ratio:.2} full ({size:?})");
    // The same screen at the default size (14 pt, 108 x 70 cells).
    let (ratio, _) = fill_ratio(16384, 14.0, 108 * 70);
    assert!(ratio < 0.4, "atlas {ratio:.2} full at 14 pt");
}
