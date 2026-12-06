//! Drawn pages on Linux (#532): the Markdown preview's items, drawn with
//! Cairo and Pango on the print context, as macOS draws them with
//! AppKit. Text runs are placed where the layout put them, in the faces
//! it measured them with (given to fontconfig as for source prints,
//! [`super::fonts`]); Pango substitutes fonts for characters a face
//! lacks. Bold is the text with its outline stroked over it, and italic a
//! slant, so the advances stay those the layout measured; a run Pango
//! draws wider than measured is narrowed to fit. Links become link
//! annotations in an exported PDF (Cairo 1.16 and later).

use std::collections::HashMap;
use std::ffi::{CString, c_int};
use std::sync::Arc;

use super::{Api, PANGO_SCALE, Ptr, fonts, set_text};
use crate::print::{Area, Bitmap, Item, PrintFont, Rgba, TextRun};

/// `CAIRO_FORMAT_ARGB32`.
const FORMAT_ARGB32: c_int = 0;
/// Cairo's link tag (`CAIRO_TAG_LINK`).
const TAG_LINK: &std::ffi::CStr = c"Link";

/// The source's fonts and the family and weight Pango draws each with,
/// looked up when a run first uses it (a font registered with fontconfig
/// is hashed once; a job that never shows CJK never touches its CJK
/// faces). The weight picks the face the layout measured when the system
/// has other faces of its family (egui's Ubuntu Light on Ubuntu, whose
/// Regular Pango would take for "Ubuntu").
pub(super) struct Faces {
    fonts: Vec<PrintFont>,
    families: Vec<Option<(CString, c_int)>>,
    looked_up: Vec<bool>,
    /// Each image's Cairo surface, made once per job and painted wherever
    /// the image is (#712 review: the PDF then holds it once), by the
    /// image's address; the image is kept so the address stays its own.
    images: HashMap<usize, (Arc<Bitmap>, Ptr)>,
}

impl Faces {
    pub(super) fn new(fonts: Vec<PrintFont>) -> Self {
        let n = fonts.len();
        Self {
            fonts,
            families: vec![None; n],
            looked_up: vec![false; n],
            images: HashMap::new(),
        }
    }

    /// Releases the image surfaces (Cairo keeps those a PDF still needs).
    pub(super) fn release(&mut self, api: &Api) {
        for (_, (_, s)) in self.images.drain() {
            // SAFETY: surfaces made by `surface`, released once.
            #[allow(unsafe_code)]
            unsafe {
                (api.cairo_surface_destroy)(s);
            }
        }
    }

    /// The Cairo surface for `image`, made the first time; `None` for an
    /// image Cairo cannot hold.
    fn surface(&mut self, api: &Api, image: &Arc<Bitmap>) -> Option<Ptr> {
        let key = Arc::as_ptr(image) as usize;
        if let Some((_, s)) = self.images.get(&key) {
            return Some(*s);
        }
        let s = image_surface(api, image)?;
        self.images.insert(key, (image.clone(), s));
        Some(s)
    }

    /// The family and weight for font `i` (the first font for an unknown
    /// index), "Sans" at the normal weight when none can be had.
    fn family(&mut self, i: usize) -> (CString, c_int) {
        let i = if i < self.fonts.len() { i } else { 0 };
        if let Some(seen) = self.looked_up.get_mut(i)
            && !*seen
        {
            *seen = true;
            let font = &self.fonts[i];
            let weight = font
                .bytes()
                .and_then(|(data, index)| weight_class(data, index))
                .unwrap_or(NORMAL);
            self.families[i] = fonts::family_and_source(font).0.map(|f| (f, weight));
        }
        self.families
            .get(i)
            .cloned()
            .flatten()
            .unwrap_or_else(|| (c"Sans".to_owned(), NORMAL))
    }
}

/// Pango's (and CSS's) normal weight.
const NORMAL: c_int = 400;

/// The weight class of face `index` in font file `data` (its OS/2 table's
/// `usWeightClass`, on the scale Pango's weights use), if it has one.
fn weight_class(data: &[u8], index: u32) -> Option<c_int> {
    let u16_at = |at: usize| Some(u16::from_be_bytes(data.get(at..at + 2)?.try_into().ok()?));
    let u32_at =
        |at: usize| Some(u32::from_be_bytes(data.get(at..at + 4)?.try_into().ok()?) as usize);
    let face = if data.get(..4)? == b"ttcf" {
        u32_at(12 + 4 * index as usize)?
    } else {
        0
    };
    let tables = usize::from(u16_at(face + 4)?);
    (0..tables).find_map(|t| {
        let record = face + 12 + 16 * t;
        (data.get(record..record + 4)? == b"OS/2")
            .then(|| u16_at(u32_at(record + 8)? + 4))
            .flatten()
            .map(c_int::from)
            .filter(|w| (1..=1000).contains(w))
            .map(usable_weight)
    })
}

/// Draws `items` (points from the text area's top-left corner) with the
/// text area's top at `top`. `l` is a layout of the page's context, used
/// for every run; `pdf` says the target is a PDF file (links).
pub(super) fn draw_items(
    api: &Api,
    cr: Ptr,
    l: Ptr,
    items: &[Item],
    faces: &mut Faces,
    top: f64,
    pdf: bool,
) {
    // Each font and size's description and bold stroke, made once a page.
    let mut descs: HashMap<(usize, u32), (Ptr, f64)> = HashMap::new();
    for item in items {
        match item {
            Item::Text(run) => {
                let (desc, stroke) =
                    *descs
                        .entry((run.font, run.size.to_bits()))
                        .or_insert_with(|| {
                            let (family, weight) = faces.family(run.font);
                            // SAFETY: a new description, given a NUL-terminated
                            // family (copied) and a size in Pango units; freed
                            // below.
                            #[allow(unsafe_code)]
                            unsafe {
                                let d = (api.pango_font_description_new)();
                                (api.pango_font_description_set_family)(d, family.as_ptr());
                                (api.pango_font_description_set_weight)(d, weight);
                                (api.pango_font_description_set_size)(
                                    d,
                                    (f64::from(run.size.max(0.5)) * PANGO_SCALE) as c_int,
                                );
                                (d, bold_stroke(weight))
                            }
                        });
                text(api, cr, l, desc, run, top, stroke);
            }
            Item::Rect {
                rect,
                radius,
                fill,
                stroke,
            } => {
                rounded(api, cr, rect, *radius, top);
                paint(api, cr, *fill, *stroke);
            }
            Item::Path {
                points,
                closed,
                fill,
                stroke,
            } => {
                let Some((first, rest)) = points.split_first() else {
                    continue;
                };
                // SAFETY: path calls on the page's Cairo context.
                #[allow(unsafe_code)]
                unsafe {
                    (api.cairo_new_path)(cr);
                    (api.cairo_move_to)(cr, f64::from(first[0]), top + f64::from(first[1]));
                    for p in rest {
                        (api.cairo_line_to)(cr, f64::from(p[0]), top + f64::from(p[1]));
                    }
                    if *closed {
                        (api.cairo_close_path)(cr);
                    }
                }
                paint(api, cr, if *closed { *fill } else { None }, *stroke);
            }
            Item::Image { rect, image } => {
                if let Some(s) = faces.surface(api, image) {
                    draw_image(api, cr, s, image, rect, top);
                }
            }
            Item::Link { rect, url } if pdf => link(api, cr, url, rect, top),
            Item::Link { .. } => {}
        }
    }
    for (d, _) in descs.into_values() {
        // SAFETY: the descriptions made above; the layout keeps its own
        // copy.
        #[allow(unsafe_code)]
        unsafe {
            (api.pango_font_description_free)(d);
        }
    }
}

fn source(api: &Api, cr: Ptr, c: Rgba) {
    let f = |v: u8| f64::from(v) / 255.0;
    // SAFETY: the page's Cairo context.
    #[allow(unsafe_code)]
    unsafe {
        (api.cairo_set_source_rgba)(cr, f(c[0]), f(c[1]), f(c[2]), f(c[3]));
    }
}

/// The outline stroke that makes a face of OS/2 weight `weight` bold, in
/// ems: 4 % for a regular face, as on macOS, and more for a lighter one
/// (#713: Ubuntu Light's headings looked regular), 0.02 em per 100 below
/// 400.
fn bold_stroke(weight: c_int) -> f64 {
    0.04 + 0.0002 * f64::from((400 - usable_weight(weight)).max(0))
}

/// An OS/2 weight class as Pango and [`bold_stroke`] take it: 100 to 900;
/// below 100 is not a weight (old fonts put 1 to 9 there), so normal.
fn usable_weight(weight: c_int) -> c_int {
    if weight < 100 {
        NORMAL
    } else {
        weight.min(900)
    }
}

/// Draws a run with its baseline starting at its (x, y).
fn text(api: &Api, cr: Ptr, l: Ptr, desc: Ptr, run: &TextRun, top: f64, stroke: f64) {
    if run.text.is_empty() {
        return;
    }
    // SAFETY: a layout of the page's context and a description alive for
    // the call (the layout copies it).
    #[allow(unsafe_code)]
    unsafe {
        (api.pango_layout_set_font_description)(l, desc);
    }
    set_text(api, l, &run.text);
    let (mut w, mut h) = (0, 0);
    // SAFETY: a valid layout.
    #[allow(unsafe_code)]
    let baseline = unsafe {
        (api.pango_layout_get_size)(l, &mut w, &mut h);
        f64::from((api.pango_layout_get_baseline)(l)) / PANGO_SCALE
    };
    // Narrowed to the width the layout measured when Pango draws it wider
    // (another face's spacing, or a fallback font).
    let drawn = f64::from(w) / PANGO_SCALE;
    let fit = f64::from(run.width);
    let squeeze = if fit > 0.0 && drawn > fit * 1.005 {
        (fit / drawn).max(0.5)
    } else {
        1.0
    };
    // As egui slants italic: the top leans right, about the baseline.
    let slant: [f64; 6] = [1.0, 0.0, -0.2, 1.0, 0.0, 0.0];
    source(api, cr, run.rgba);
    // SAFETY: drawing calls on the page's Cairo context with a layout of
    // it; the matrix lives for the call; save and restore pair.
    #[allow(unsafe_code)]
    unsafe {
        (api.cairo_save)(cr);
        (api.cairo_translate)(cr, f64::from(run.x), top + f64::from(run.y));
        if run.angle != 0.0 {
            (api.cairo_rotate)(cr, f64::from(run.angle));
        }
        if squeeze < 1.0 {
            (api.cairo_scale)(cr, squeeze, 1.0);
        }
        if run.italic {
            (api.cairo_transform)(cr, &slant);
        }
        (api.cairo_new_path)(cr);
        (api.cairo_move_to)(cr, 0.0, -baseline);
        (api.pango_cairo_show_layout)(cr, l);
        if run.bold {
            // Heavier by a stroke of the outline ([`bold_stroke`]); the
            // glyphs above stay text (found, copied).
            (api.cairo_new_path)(cr);
            (api.cairo_move_to)(cr, 0.0, -baseline);
            (api.pango_cairo_layout_path)(cr, l);
            (api.cairo_set_line_width)(cr, f64::from(run.size) * stroke);
            (api.cairo_stroke)(cr);
        }
        (api.cairo_restore)(cr);
    }
}

/// Makes the path of `r` with corners of `radius`.
fn rounded(api: &Api, cr: Ptr, r: &Area, radius: f32, top: f64) {
    let (x, y) = (f64::from(r[0]), top + f64::from(r[1]));
    let (w, h) = (f64::from(r[2] - r[0]), f64::from(r[3] - r[1]));
    let k = f64::from(radius).min(w / 2.0).min(h / 2.0);
    use std::f64::consts::{FRAC_PI_2, PI};
    // SAFETY: path calls on the page's Cairo context.
    #[allow(unsafe_code)]
    unsafe {
        (api.cairo_new_path)(cr);
        if k > 0.0 {
            (api.cairo_arc)(cr, x + w - k, y + k, k, -FRAC_PI_2, 0.0);
            (api.cairo_arc)(cr, x + w - k, y + h - k, k, 0.0, FRAC_PI_2);
            (api.cairo_arc)(cr, x + k, y + h - k, k, FRAC_PI_2, PI);
            (api.cairo_arc)(cr, x + k, y + k, k, PI, PI + FRAC_PI_2);
            (api.cairo_close_path)(cr);
        } else {
            (api.cairo_rectangle)(cr, x, y, w, h);
        }
    }
}

/// Fills and strokes the current path, then clears it.
fn paint(api: &Api, cr: Ptr, fill: Option<Rgba>, stroke: Option<(f32, Rgba)>) {
    if let Some(c) = fill {
        source(api, cr, c);
        // SAFETY: the page's Cairo context, with a path.
        #[allow(unsafe_code)]
        unsafe {
            (api.cairo_fill_preserve)(cr);
        }
    }
    if let Some((w, c)) = stroke.filter(|(w, _)| *w > 0.0) {
        source(api, cr, c);
        // SAFETY: as above.
        #[allow(unsafe_code)]
        unsafe {
            (api.cairo_set_line_width)(cr, f64::from(w));
            (api.cairo_stroke_preserve)(cr);
        }
    }
    // SAFETY: as above.
    #[allow(unsafe_code)]
    unsafe {
        (api.cairo_new_path)(cr);
    }
}

/// Cairo's ARGB32 pixels for `image`: premultiplied, one native-endian
/// 32-bit word per pixel, rows `stride` bytes apart.
fn argb32(image: &Bitmap, stride: usize) -> Vec<u8> {
    let w = image.width as usize;
    let mut out = vec![0; stride * image.height as usize];
    let rows = image.rgba.chunks_exact(w * 4).take(image.height as usize);
    for (y, row) in rows.enumerate() {
        let line = &mut out[y * stride..y * stride + w * 4];
        for (px, dst) in row
            .as_chunks::<4>()
            .0
            .iter()
            .zip(line.as_chunks_mut::<4>().0)
        {
            let a = u32::from(px[3]);
            let pre = |c: u8| (u32::from(c) * a + 127) / 255;
            let word = (a << 24) | (pre(px[0]) << 16) | (pre(px[1]) << 8) | pre(px[2]);
            dst.copy_from_slice(&word.to_ne_bytes());
        }
    }
    out
}

/// A Cairo image surface holding `image`'s pixels; `None` for an image
/// whose pixels do not match its size or that Cairo cannot hold.
fn image_surface(api: &Api, image: &Bitmap) -> Option<Ptr> {
    let (w, h) = (image.width as usize, image.height as usize);
    if w == 0 || h == 0 || image.rgba.len() != w * h * 4 || w > 32_767 || h > 32_767 {
        return None;
    }
    // SAFETY: a new image surface of w × h (checked against Cairo's
    // limit), whose data is `stride` × h bytes, written whole between
    // flush and mark_dirty.
    #[allow(unsafe_code)]
    unsafe {
        let s = (api.cairo_image_surface_create)(FORMAT_ARGB32, w as c_int, h as c_int);
        if s.is_null() {
            return None;
        }
        let data = (api.cairo_image_surface_get_data)(s);
        let stride = usize::try_from((api.cairo_image_surface_get_stride)(s)).unwrap_or(0);
        if (api.cairo_surface_status)(s) != 0 || data.is_null() || stride < w * 4 {
            (api.cairo_surface_destroy)(s);
            return None;
        }
        (api.cairo_surface_flush)(s);
        let pixels = argb32(image, stride);
        std::ptr::copy_nonoverlapping(pixels.as_ptr(), data, pixels.len());
        (api.cairo_surface_mark_dirty)(s);
        Some(s)
    }
}

/// Paints the surface `s` of `image` into `r`.
fn draw_image(api: &Api, cr: Ptr, s: Ptr, image: &Bitmap, r: &Area, top: f64) {
    let (rw, rh) = (f64::from(r[2] - r[0]), f64::from(r[3] - r[1]));
    if rw <= 0.0 || rh <= 0.0 {
        return;
    }
    let (w, h) = (f64::from(image.width), f64::from(image.height));
    // SAFETY: the page's context and a live image surface; save and
    // restore pair.
    #[allow(unsafe_code)]
    unsafe {
        (api.cairo_save)(cr);
        (api.cairo_translate)(cr, f64::from(r[0]), top + f64::from(r[1]));
        (api.cairo_scale)(cr, rw / w, rh / h);
        (api.cairo_set_source_surface)(cr, s, 0.0, 0.0);
        (api.cairo_paint)(cr);
        (api.cairo_restore)(cr);
    }
}

/// The attributes of a Cairo link tag to `url` over the rectangle `r`
/// (x, y, width, height in the PDF page's own space, which Cairo's link
/// rectangles are in: device space, not the print context's).
fn link_attributes(url: &str, r: [f64; 4]) -> Option<CString> {
    let url: String = url
        .chars()
        .filter(|c| *c != '\0')
        .flat_map(|c| match c {
            '\'' | '\\' => vec!['\\', c],
            c => vec![c],
        })
        .collect();
    let [x, y, w, h] = r;
    CString::new(format!("uri='{url}' rect=[{x:.2} {y:.2} {w:.2} {h:.2}]")).ok()
}

/// A link annotation over `r`, where Cairo makes them (1.16 and later).
fn link(api: &Api, cr: Ptr, url: &str, r: &Area, top: f64) {
    let (Some(begin), Some(end)) = (api.cairo_tag_begin, api.cairo_tag_end) else {
        return;
    };
    // The corners in the page's space: the print context's user space is
    // moved to the margins (#712 review: links were 36 pt off).
    let corner = |x: f32, y: f32| {
        let (mut x, mut y) = (f64::from(x), top + f64::from(y));
        // SAFETY: the page's context; two live f64s.
        #[allow(unsafe_code)]
        unsafe {
            (api.cairo_user_to_device)(cr, &mut x, &mut y);
        }
        (x, y)
    };
    let (a, b) = (corner(r[0], r[1]), corner(r[2], r[3]));
    let rect = [
        a.0.min(b.0),
        a.1.min(b.1),
        (a.0 - b.0).abs(),
        (a.1 - b.1).abs(),
    ];
    let Some(attributes) = link_attributes(url, rect) else {
        return;
    };
    // SAFETY: a PDF target's context; NUL-terminated tag name and
    // attributes, copied by Cairo; begin and end pair.
    #[allow(unsafe_code)]
    unsafe {
        begin(cr, TAG_LINK.as_ptr(), attributes.as_ptr());
        end(cr, TAG_LINK.as_ptr());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pixels_are_premultiplied_argb() {
        let image = Bitmap {
            width: 2,
            height: 1,
            rgba: vec![255, 0, 0, 255, 0, 0, 255, 128],
        };
        let out = argb32(&image, 12);
        assert_eq!(out.len(), 12);
        let word = |i: usize| u32::from_ne_bytes(out[i * 4..i * 4 + 4].try_into().unwrap());
        assert_eq!(word(0), 0xffff_0000);
        assert_eq!(word(1), 0x8000_0080);
        assert_eq!(word(2), 0, "the stride's padding stays clear");
    }

    /// The OS/2 weight class of a font file's face, and of a collection's
    /// face by its index.
    #[test]
    fn weight_classes() {
        // A font with one table, OS/2 at 28, weight 300 (Light).
        let mut font = vec![0, 1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0];
        font.extend_from_slice(b"OS/2");
        font.extend_from_slice(&[0, 0, 0, 0, 0, 0, 0, 28, 0, 0, 0, 6]);
        font.extend_from_slice(&[0, 4, 0, 0, 1, 44]);
        assert_eq!(weight_class(&font, 0), Some(300));
        // The same face second in a collection (offsets 20 and 20 + 4).
        let mut ttc = b"ttcf".to_vec();
        ttc.extend_from_slice(&[0, 1, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 20]);
        let mut face = font.clone();
        // Its OS/2 offset counts from the start of the collection file.
        face[23] = 28 + 20;
        ttc.extend_from_slice(&face);
        assert_eq!(weight_class(&ttc, 1), Some(300));
        assert_eq!(weight_class(&ttc, 2), None, "no such face");
        assert_eq!(weight_class(b"not a font", 0), None);
        assert_eq!(weight_class(&[], 0), None);
    }

    /// A light face gets a heavier bold stroke (#713).
    #[test]
    fn bold_strokes_by_weight() {
        assert!((bold_stroke(400) - 0.04).abs() < 1e-9);
        assert!((bold_stroke(700) - 0.04).abs() < 1e-9);
        assert!((bold_stroke(300) - 0.06).abs() < 1e-9);
        // Below 100 is no weight: normal; the stroke is never above
        // 100's.
        assert!((bold_stroke(1) - 0.04).abs() < 1e-9);
        assert!((bold_stroke(100) - 0.1).abs() < 1e-9);
        assert!((bold_stroke(50) - 0.04).abs() < 1e-9);
        assert_eq!(usable_weight(1000), 900);
    }

    /// Pixels beyond the image's rows are left alone (#712 review).
    #[test]
    fn extra_pixels_are_not_read() {
        let image = Bitmap {
            width: 1,
            height: 1,
            rgba: vec![0, 0, 0, 255, 1, 2, 3, 4],
        };
        assert_eq!(argb32(&image, 4).len(), 4);
    }

    #[test]
    fn link_attributes_escape_quotes() {
        let a =
            link_attributes("https://e.org/it's\\x", [1.0, 12.0, 10.0, 5.0]).expect("attributes");
        assert_eq!(
            a.to_str().unwrap(),
            "uri='https://e.org/it\\'s\\\\x' rect=[1.00 12.00 10.00 5.00]"
        );
    }
}
