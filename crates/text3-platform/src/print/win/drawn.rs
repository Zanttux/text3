//! Drawn pages on Windows (#532): the Markdown preview's items, drawn
//! with Direct2D and DirectWrite for the print dialog (and its preview),
//! and with GDI for Export as PDF ("Microsoft Print to PDF", #612). Items
//! are in points from the text area's top-left corner; both routes draw
//! them in point units under a transform.
//!
//! Text runs are drawn in the faces the layout measured them with: each
//! font's data becomes a DirectWrite collection of its own (the bytes are
//! shared, not copied: an owner object keeps them alive), and GDI gets the
//! same face through `ConvertFontFaceToLOGFONT` (installed fonts) or as a
//! private memory font. DirectWrite falls back to system fonts for
//! characters a face lacks and draws colour emoji; GDI draws an emoji run
//! as DirectWrite shapes it, by glyph index (#668). Bold is the face's
//! glyph outlines stroked over them on both routes, as on macOS and
//! Linux, more for a light face ([`bold_stroke`]); colour emoji are not
//! stroked. Italic is a slant, and a run
//! drawn wider than measured is narrowed to fit. GDI has no alpha: a
//! translucent colour is blended onto the white paper. "Microsoft Print
//! to PDF" ignores GDI clipping (#623), so the GDI route leaves out what
//! lies outside the text area itself; Direct2D clips.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use windows::Win32::Graphics::Direct2D::Common::{
    D2D_RECT_F, D2D_SIZE_U, D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_COLOR_F, D2D1_FIGURE_BEGIN_FILLED,
    D2D1_FIGURE_BEGIN_HOLLOW, D2D1_FIGURE_END_CLOSED, D2D1_FIGURE_END_OPEN, D2D1_PIXEL_FORMAT,
    ID2D1SimplifiedGeometrySink,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1_ANTIALIAS_MODE_ALIASED, D2D1_BITMAP_OPTIONS_NONE, D2D1_BITMAP_PROPERTIES1,
    D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT, D2D1_DRAW_TEXT_OPTIONS_NO_SNAP,
    D2D1_INTERPOLATION_MODE_LINEAR, D2D1_ROUNDED_RECT, ID2D1Bitmap1, ID2D1DeviceContext,
    ID2D1SolidColorBrush,
};
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FONT_SIMULATIONS_NONE, DWRITE_FONT_STRETCH, DWRITE_FONT_STRETCH_NORMAL,
    DWRITE_FONT_STYLE, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_WEIGHT, DWRITE_FONT_WEIGHT_NORMAL,
    DWRITE_GLYPH_OFFSET, DWRITE_LINE_METRICS, DWRITE_TEXT_METRICS, IDWriteFactory, IDWriteFactory5,
    IDWriteFontCollection, IDWriteFontFace, IDWriteFontFace2, IDWriteFontSetBuilder1,
    IDWriteInMemoryFontFileLoader, IDWriteTextFormat, IDWriteTextLayout,
};
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::Graphics::Gdi::LOGFONTW;
use windows::core::{HSTRING, Interface};
use windows_numerics::{Matrix3x2, Vector2};

use windows_sys::Win32::Foundation::{POINT, SIZE};
use windows_sys::Win32::Graphics::Gdi::{
    AddFontMemResourceEx, BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BS_SOLID, BeginPath, CreatePen,
    CreateSolidBrush, DIB_RGB_COLORS, DeleteObject, ETO_GLYPH_INDEX, EndPath, ExtCreatePen,
    ExtTextOutW, GM_ADVANCED, GM_COMPATIBLE, GetCurrentObject, GetStockObject,
    GetTextExtentPoint32W, GetTextFaceW, HDC, HFONT, HGDIOBJ, LOGBRUSH, MWT_IDENTITY,
    ModifyWorldTransform, NULL_BRUSH, NULL_PEN, OBJ_FONT, PS_ENDCAP_ROUND, PS_GEOMETRIC,
    PS_JOIN_ROUND, PS_SOLID, Polygon, Polyline, RemoveFontMemResourceEx, RoundRect, SRCCOPY,
    SelectObject, SetGraphicsMode, SetTextColor, SetWorldTransform, StretchDIBits, StrokePath,
    XFORM,
};

use super::{first_string, lock};
use crate::print::{Area, Bitmap, Item, PrintFont, Rgba, TextRun};

/// Points to DIPs.
pub(super) const DIP_PER_PT: f32 = 96.0 / 72.0;

/// As egui slants italic: the top leans right, about the baseline.
const SLANT: f32 = 0.2;

/// One of the source's fonts as DirectWrite and GDI have it.
struct Family {
    /// The family name to ask for, in `collection` (none: the system's).
    name: String,
    collection: Option<IDWriteFontCollection>,
    weight: DWRITE_FONT_WEIGHT,
    style: DWRITE_FONT_STYLE,
    stretch: DWRITE_FONT_STRETCH,
    /// GDI's description of the face.
    logfont: Option<LOGFONTW>,
}

/// The source's fonts, made into DirectWrite families and text formats
/// when a run first uses them.
pub(super) struct Faces {
    factory: IDWriteFactory,
    fonts: Vec<PrintFont>,
    families: Mutex<HashMap<usize, Option<Arc<Family>>>>,
    formats: Mutex<HashMap<(usize, u32), IDWriteTextFormat>>,
    loaders: Mutex<Vec<(IDWriteFactory5, IDWriteInMemoryFontFileLoader)>>,
}

// SAFETY: DirectWrite's shared factory, collections and text formats are
// free-threaded; the maps are behind mutexes, and each layout is made and
// used on one thread.
#[allow(unsafe_code)]
unsafe impl Send for Faces {}
// SAFETY: as above.
#[allow(unsafe_code)]
unsafe impl Sync for Faces {}

impl Drop for Faces {
    fn drop(&mut self) {
        // Formats and collections first: they hold the loader's files.
        lock(&self.formats).clear();
        lock(&self.families).clear();
        for (f, l) in lock(&self.loaders).drain(..) {
            // SAFETY: the loader was registered with this factory.
            #[allow(unsafe_code)]
            unsafe {
                let _ = f.UnregisterFontFileLoader(&l);
            }
        }
    }
}

/// Keeps a font's shared bytes alive for DirectWrite, which then reads
/// them in place instead of copying them. A module of its own: the
/// `#[implement]` macro's COM glue is unsafe code, allowed only here.
#[allow(unsafe_code)]
mod owner {
    use windows::Win32::System::Com::{IPersist, IPersist_Impl};
    use windows::core::{GUID, implement};

    use crate::print::FontBytes;

    /// Holds the bytes; DirectWrite reads them through the pointer it was
    /// given while it holds this object.
    #[implement(IPersist)]
    pub(super) struct Owner(#[allow(dead_code)] pub(super) FontBytes);

    impl IPersist_Impl for Owner_Impl {
        fn GetClassID(&self) -> windows::core::Result<GUID> {
            Err(windows::Win32::Foundation::E_NOTIMPL.into())
        }
    }
}

impl Faces {
    pub(super) fn new(factory: IDWriteFactory, fonts: Vec<PrintFont>) -> Self {
        Self {
            factory,
            fonts,
            families: Mutex::default(),
            formats: Mutex::default(),
            loaders: Mutex::default(),
        }
    }

    /// Font `i`'s family (the first font's for an unknown index).
    fn family(&self, i: usize) -> Option<Arc<Family>> {
        let i = if i < self.fonts.len() { i } else { 0 };
        let mut families = lock(&self.families);
        families
            .entry(i)
            .or_insert_with(|| {
                let font = self.fonts.get(i)?;
                self.of_data(font)
                    .or_else(|| self.installed(font.family.as_deref()))
                    .map(Arc::new)
            })
            .clone()
    }

    /// The family of `font`'s data, in a collection of its own.
    fn of_data(&self, font: &PrintFont) -> Option<Family> {
        let (bytes, index) = font.data.clone()?;
        let data = (*bytes).as_ref();
        if data.is_empty() {
            return None;
        }
        let f5: IDWriteFactory5 = self.factory.cast().ok()?;
        let owner: windows::Win32::System::Com::IPersist = owner::Owner(bytes.clone()).into();
        // SAFETY: COM calls on valid objects; the data stays alive as long
        // as DirectWrite holds `owner`, which owns its bytes.
        #[allow(unsafe_code)]
        unsafe {
            let loader = f5.CreateInMemoryFontFileLoader().ok()?;
            f5.RegisterFontFileLoader(&loader).ok()?;
            lock(&self.loaders).push((f5.clone(), loader.clone()));
            let file = loader
                .CreateInMemoryFontFileReference(
                    &f5,
                    data.as_ptr().cast(),
                    u32::try_from(data.len()).ok()?,
                    &owner,
                )
                .ok()?;
            let reference = f5
                .CreateFontFaceReference(&file, index, DWRITE_FONT_SIMULATIONS_NONE)
                .ok()?;
            let builder: IDWriteFontSetBuilder1 = f5.CreateFontSetBuilder().ok()?;
            builder.AddFontFaceReference2(&reference).ok()?;
            let set = builder.CreateFontSet().ok()?;
            let face = reference.CreateFontFace().ok()?;
            let name = first_string(&face.GetFamilyNames().ok()?)?;
            let collection: IDWriteFontCollection =
                f5.CreateFontCollectionFromFontSet(&set).ok()?.cast().ok()?;
            let mut logfont = LOGFONTW::default();
            let logfont = self
                .factory
                .GetGdiInterop()
                .ok()
                .and_then(|g| g.ConvertFontFaceToLOGFONT(&face, &mut logfont).ok())
                .map(|()| logfont);
            Some(Family {
                name,
                collection: Some(collection),
                weight: face.GetWeight(),
                style: face.GetStyle(),
                stretch: face.GetStretch(),
                logfont,
            })
        }
    }

    /// An installed family by name, else Segoe UI.
    fn installed(&self, family: Option<&str>) -> Option<Family> {
        let name = family.filter(|f| !f.is_empty()).unwrap_or("Segoe UI");
        let mut logfont = LOGFONTW {
            lfWeight: 400,
            ..Default::default()
        };
        for (d, c) in logfont
            .lfFaceName
            .iter_mut()
            .zip(name.encode_utf16().take(31))
        {
            *d = c;
        }
        Some(Family {
            name: name.to_owned(),
            collection: None,
            weight: DWRITE_FONT_WEIGHT_NORMAL,
            style: DWRITE_FONT_STYLE_NORMAL,
            stretch: DWRITE_FONT_STRETCH_NORMAL,
            logfont: Some(logfont),
        })
    }

    /// A text format for font `i` at `size` (in the units it is drawn
    /// in). Bold is the face's outline stroked over its glyphs, as on
    /// macOS and Linux ([`embolden`]): DirectWrite does not embolden a
    /// collection of one face, and GDI strokes the same way, so both
    /// routes print bold alike.
    fn format(&self, i: usize, size: f32) -> Option<IDWriteTextFormat> {
        let key = (i, size.to_bits());
        if let Some(f) = lock(&self.formats).get(&key) {
            return Some(f.clone());
        }
        let family = self.family(i)?;
        // SAFETY: a valid factory and collection; live strings.
        #[allow(unsafe_code)]
        let format = unsafe {
            self.factory
                .CreateTextFormat(
                    &HSTRING::from(family.name.as_str()),
                    family.collection.as_ref(),
                    family.weight,
                    family.style,
                    family.stretch,
                    size.max(0.5),
                    &HSTRING::from("en-us"),
                )
                .ok()?
        };
        lock(&self.formats).insert(key, format.clone());
        Some(format)
    }

    /// GDI's face for font `i`, and its data for a private memory font
    /// when GDI does not have it installed.
    pub(super) fn gdi_face(&self, i: usize) -> Option<(LOGFONTW, Option<crate::print::FontBytes>)> {
        let family = self.family(i)?;
        let i = if i < self.fonts.len() { i } else { 0 };
        let data = self.fonts.get(i).and_then(|f| f.data.clone()).map(|d| d.0);
        family.logfont.map(|l| (l, data))
    }

    /// The width of font `i`'s bold stroke, in ems ([`bold_stroke`]).
    fn bold_stroke(&self, i: usize) -> f32 {
        bold_stroke(self.family(i).map_or(400, |f| f.weight.0))
    }

    /// `text` laid out in font `i` at `size`, bold or not.
    fn layout(&self, text: &str, i: usize, size: f32) -> Option<IDWriteTextLayout> {
        let format = self.format(i, size)?;
        let wide: Vec<u16> = text.encode_utf16().collect();
        // SAFETY: a live UTF-16 buffer and a valid format.
        #[allow(unsafe_code)]
        unsafe {
            self.factory
                .CreateTextLayout(&wide, &format, 100_000.0, 0.0)
                .ok()
        }
    }

    /// A run shaped as DirectWrite draws it (fallback fonts, joined emoji
    /// sequences), in points from the start of its baseline, for GDI.
    pub(super) fn shape(&self, run: &TextRun) -> Vec<super::shaped::Run> {
        match self.layout(&run.text, run.font, run.size) {
            Some(layout) => self.glyphs(&layout),
            None => Vec::new(),
        }
    }

    /// The glyph runs `layout` draws.
    fn glyphs(&self, layout: &IDWriteTextLayout) -> Vec<super::shaped::Run> {
        // SAFETY: a valid factory.
        #[allow(unsafe_code)]
        let interop = unsafe { self.factory.GetGdiInterop() };
        interop
            .and_then(|i| super::shaped::runs(layout, i))
            .unwrap_or_default()
    }
}

/// The width and baseline (from its top) of a layout's one line.
fn measure(layout: &IDWriteTextLayout) -> (f32, f32) {
    let mut tm = DWRITE_TEXT_METRICS::default();
    let mut lines = [DWRITE_LINE_METRICS::default()];
    let mut count = 0u32;
    // SAFETY: valid buffers; one line asked for (more is an error, and the
    // first is still written).
    #[allow(unsafe_code)]
    unsafe {
        let _ = layout.GetMetrics(&mut tm);
        let _ = layout.GetLineMetrics(Some(&mut lines), &mut count);
    }
    (tm.widthIncludingTrailingWhitespace, lines[0].baseline)
}

/// The scale that narrows a run drawn `drawn` wide to the `fit` the layout
/// measured (never below half); 1 when it fits.
pub(super) fn squeeze(fit: f32, drawn: f32) -> f32 {
    if fit > 0.0 && drawn > fit * 1.005 {
        (fit / drawn).max(0.5)
    } else {
        1.0
    }
}

/// Where a run's glyphs go, from its own baseline start: narrowed, slanted
/// for italic, turned by its angle, at its place (points).
pub(super) fn run_matrix(run: &TextRun, squeeze: f32) -> Matrix3x2 {
    let slant = Matrix3x2 {
        M11: 1.0,
        M12: 0.0,
        M21: if run.italic { -SLANT } else { 0.0 },
        M22: 1.0,
        M31: 0.0,
        M32: 0.0,
    };
    let turn = if run.angle == 0.0 {
        Matrix3x2::identity()
    } else {
        Matrix3x2::rotation(run.angle.to_degrees())
    };
    Matrix3x2::scale(squeeze, 1.0) * slant * turn * Matrix3x2::translation(run.x, run.y)
}

/// A colour for Direct2D.
fn colour(c: Rgba) -> D2D1_COLOR_F {
    let f = |v: u8| f32::from(v) / 255.0;
    D2D1_COLOR_F {
        r: f(c[0]),
        g: f(c[1]),
        b: f(c[2]),
        a: f(c[3]),
    }
}

/// `c` on white paper, as GDI's COLORREF (GDI has no alpha).
pub(super) fn on_white(c: Rgba) -> u32 {
    let a = u32::from(c[3]);
    let mix = |v: u8| (u32::from(v) * a + 255 * (255 - a) + 127) / 255;
    mix(c[0]) | mix(c[1]) << 8 | mix(c[2]) << 16
}

/// Pixels for a 32-bit top-down DIB or a premultiplied Direct2D bitmap:
/// BGRA, blended onto white (`white`) or premultiplied.
pub(super) fn bgra(image: &Bitmap, white: bool) -> Vec<u8> {
    let mut out = Vec::with_capacity(image.rgba.len());
    for px in image.rgba.as_chunks::<4>().0 {
        let a = u32::from(px[3]);
        let c = |v: u8| {
            if white {
                ((u32::from(v) * a + 255 * (255 - a) + 127) / 255) as u8
            } else {
                ((u32::from(v) * a + 127) / 255) as u8
            }
        };
        out.extend_from_slice(&[
            c(px[2]),
            c(px[1]),
            c(px[0]),
            if white { 255 } else { px[3] },
        ]);
    }
    out
}

/// Draws `items` on `ctx` (between `BeginDraw` and `EndDraw`): `origin`
/// is the text area's top-left corner in the context's units (DIPs),
/// `area` its size in points; nothing is drawn outside it.
pub(super) fn draw_d2d(
    ctx: &ID2D1DeviceContext,
    items: &[Item],
    faces: &Faces,
    images: &mut Images,
    origin: (f32, f32),
    area: (f32, f32),
) -> windows::core::Result<()> {
    let mut brushes: HashMap<Rgba, ID2D1SolidColorBrush> = HashMap::new();
    let mut brush = |c: Rgba| -> windows::core::Result<ID2D1SolidColorBrush> {
        if let Some(b) = brushes.get(&c) {
            return Ok(b.clone());
        }
        // SAFETY: a valid colour; no brush properties.
        #[allow(unsafe_code)]
        let b = unsafe { ctx.CreateSolidColorBrush(&colour(c), None)? };
        brushes.insert(c, b.clone());
        Ok(b)
    };
    let mut old = Matrix3x2::default();
    // SAFETY: the context is drawing; transforms and clips pair up below.
    #[allow(unsafe_code)]
    unsafe {
        ctx.GetTransform(&mut old);
    }
    let page =
        Matrix3x2::scale(DIP_PER_PT, DIP_PER_PT) * Matrix3x2::translation(origin.0, origin.1) * old;
    let clip = D2D_RECT_F {
        left: 0.0,
        top: 0.0,
        right: area.0,
        bottom: area.1,
    };
    // SAFETY: as above.
    #[allow(unsafe_code)]
    unsafe {
        ctx.SetTransform(&page);
        ctx.PushAxisAlignedClip(&clip, D2D1_ANTIALIAS_MODE_ALIASED);
    }
    let rect = |r: &Area| D2D_RECT_F {
        left: r[0],
        top: r[1],
        right: r[2],
        bottom: r[3],
    };
    let drawn = (|| -> windows::core::Result<()> {
        for item in items {
            match item {
                Item::Text(run) => {
                    if run.text.is_empty() {
                        continue;
                    }
                    let Some(layout) = faces.layout(&run.text, run.font, run.size) else {
                        continue;
                    };
                    let (width, baseline) = measure(&layout);
                    let k = squeeze(run.width, width);
                    let b = brush(run.rgba)?;
                    // SAFETY: the context is drawing, with a layout and brush
                    // made for it; the page transform is put back after.
                    #[allow(unsafe_code)]
                    unsafe {
                        ctx.SetTransform(&(run_matrix(run, k) * page));
                        ctx.DrawTextLayout(
                            Vector2 {
                                X: 0.0,
                                Y: -baseline,
                            },
                            &layout,
                            &b,
                            D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT
                                | D2D1_DRAW_TEXT_OPTIONS_NO_SNAP,
                        );
                        if run.bold {
                            embolden(ctx, faces, &layout, run, &b)?;
                        }
                        ctx.SetTransform(&page);
                    }
                }
                Item::Rect {
                    rect: r,
                    radius,
                    fill,
                    stroke,
                } => {
                    let rounded = D2D1_ROUNDED_RECT {
                        rect: rect(r),
                        radiusX: *radius,
                        radiusY: *radius,
                    };
                    if let Some(c) = fill {
                        let b = brush(*c)?;
                        // SAFETY: the context is drawing; a valid brush.
                        #[allow(unsafe_code)]
                        unsafe {
                            ctx.FillRoundedRectangle(&rounded, &b);
                        }
                    }
                    if let Some((w, c)) = stroke.filter(|(w, _)| *w > 0.0) {
                        let b = brush(c)?;
                        // SAFETY: as above.
                        #[allow(unsafe_code)]
                        unsafe {
                            ctx.DrawRoundedRectangle(&rounded, &b, w, None);
                        }
                    }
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
                    let v = |p: &[f32; 2]| Vector2 { X: p[0], Y: p[1] };
                    let rest: Vec<Vector2> = rest.iter().map(v).collect();
                    let fill = fill.filter(|_| *closed);
                    // SAFETY: a geometry from the context's own factory,
                    // its sink closed before it is drawn.
                    #[allow(unsafe_code)]
                    unsafe {
                        let geometry = ctx.GetFactory()?.CreatePathGeometry()?;
                        let sink = geometry.Open()?;
                        sink.BeginFigure(
                            v(first),
                            if fill.is_some() {
                                D2D1_FIGURE_BEGIN_FILLED
                            } else {
                                D2D1_FIGURE_BEGIN_HOLLOW
                            },
                        );
                        sink.AddLines(&rest);
                        sink.EndFigure(if *closed {
                            D2D1_FIGURE_END_CLOSED
                        } else {
                            D2D1_FIGURE_END_OPEN
                        });
                        sink.Close()?;
                        if let Some(c) = fill {
                            ctx.FillGeometry(&geometry, &brush(c)?, None);
                        }
                        if let Some((w, c)) = stroke.filter(|(w, _)| *w > 0.0) {
                            ctx.DrawGeometry(&geometry, &brush(c)?, w, None);
                        }
                    }
                }
                Item::Image { rect: r, image } => image_d2d(ctx, images, image, &rect(r))?,
                // "Microsoft Print to PDF" keeps no links.
                Item::Link { .. } => {}
            }
        }
        Ok(())
    })();
    // SAFETY: pairs with the push above; the caller's transform back.
    #[allow(unsafe_code)]
    unsafe {
        ctx.PopAxisAlignedClip();
        ctx.SetTransform(&old);
    }
    drawn
}

/// The width of a bold stroke in ems for a face of OS/2 `weight`: 4 % of
/// the size, more for a light face (#713), so a heading in a light face
/// still looks bold. The same on both Windows routes.
pub(super) fn bold_stroke(weight: i32) -> f32 {
    0.04 + 0.0002 * (400 - weight).max(0) as f32
}

/// Whether DirectWrite's `face` is a colour font (emoji), whose glyphs a
/// bold stroke would outline in the text's colour.
pub(super) fn is_colour_font(face: &IDWriteFontFace) -> bool {
    let Ok(face) = face.cast::<IDWriteFontFace2>() else {
        return false;
    };
    // SAFETY: a plain query on a valid face.
    #[allow(unsafe_code)]
    let colour = unsafe { face.IsColorFont() };
    colour.as_bool()
}

/// Strokes the outlines of `layout`'s glyphs over them ([`bold_stroke`]
/// of the size wide), in the run's own coordinates (the baseline at y 0):
/// the text stays text, only heavier, and keeps the advances it was
/// measured with. Glyphs of colour fonts (emoji) are left as they are.
fn embolden(
    ctx: &ID2D1DeviceContext,
    faces: &Faces,
    layout: &IDWriteTextLayout,
    run: &TextRun,
    brush: &ID2D1SolidColorBrush,
) -> windows::core::Result<()> {
    let width = run.size * faces.bold_stroke(run.font);
    for g in faces.glyphs(layout) {
        if is_colour_font(&g.face) {
            continue;
        }
        let offsets: Vec<DWRITE_GLYPH_OFFSET> = g
            .offsets
            .iter()
            .map(|&(along, up)| DWRITE_GLYPH_OFFSET {
                advanceOffset: along,
                ascenderOffset: up,
            })
            .collect();
        // SAFETY: a geometry from the context's own factory; the glyph
        // arrays hold `indices.len()` entries each and live for the call;
        // the sink is closed before the geometry is drawn; the transform
        // is the caller's, moved along the run and put back.
        #[allow(unsafe_code)]
        unsafe {
            let geometry = ctx.GetFactory()?.CreatePathGeometry()?;
            let sink = geometry.Open()?;
            g.face.GetGlyphRunOutline(
                g.em,
                g.indices.as_ptr(),
                Some(g.advances.as_ptr()),
                Some(offsets.as_ptr()),
                g.indices.len() as u32,
                false,
                false,
                &sink.cast::<ID2D1SimplifiedGeometrySink>()?,
            )?;
            sink.Close()?;
            let mut at = Matrix3x2::default();
            ctx.GetTransform(&mut at);
            ctx.SetTransform(&(Matrix3x2::translation(g.x, 0.0) * at));
            ctx.DrawGeometry(&geometry, brush, width, None);
            ctx.SetTransform(&at);
        }
    }
    Ok(())
}

/// The Direct2D bitmaps made for one device context's pages, one per
/// image (by its address; the `Arc` keeps that address from being reused):
/// an image drawn on many pages goes into the document once.
pub(super) type Images = HashMap<usize, (Arc<Bitmap>, ID2D1Bitmap1)>;

/// Draws `image` into `r` (points), within the device's largest bitmap,
/// with the bitmap made for it before on this context if there is one.
fn image_d2d(
    ctx: &ID2D1DeviceContext,
    images: &mut Images,
    image: &Arc<Bitmap>,
    r: &D2D_RECT_F,
) -> windows::core::Result<()> {
    let (w, h) = (image.width, image.height);
    if w == 0 || h == 0 || image.rgba.len() < (w as usize) * (h as usize) * 4 {
        return Ok(());
    }
    let key = Arc::as_ptr(image) as usize;
    if let Some((_, bitmap)) = images.get(&key) {
        // SAFETY: the context is drawing; a bitmap made on it.
        #[allow(unsafe_code)]
        unsafe {
            ctx.DrawBitmap(
                bitmap,
                Some(r),
                1.0,
                D2D1_INTERPOLATION_MODE_LINEAR,
                None,
                None,
            );
        }
        return Ok(());
    }
    let source = image;
    let image: &Bitmap = image;
    // SAFETY: a plain query.
    #[allow(unsafe_code)]
    let max = unsafe { ctx.GetMaximumBitmapSize() };
    let fitted;
    let image = if w > max || h > max {
        fitted = fit(image, max);
        &fitted
    } else {
        image
    };
    let pixels = bgra(image, false);
    let props = D2D1_BITMAP_PROPERTIES1 {
        pixelFormat: D2D1_PIXEL_FORMAT {
            format: DXGI_FORMAT_B8G8R8A8_UNORM,
            alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
        },
        dpiX: 96.0,
        dpiY: 96.0,
        bitmapOptions: D2D1_BITMAP_OPTIONS_NONE,
        colorContext: std::mem::ManuallyDrop::new(None),
    };
    // SAFETY: `pixels` holds width × height BGRA pixels, rows 4 × width
    // bytes apart, alive for the call (Direct2D copies them).
    #[allow(unsafe_code)]
    unsafe {
        let bitmap = ctx.CreateBitmap(
            D2D_SIZE_U {
                width: image.width,
                height: image.height,
            },
            Some(pixels.as_ptr().cast()),
            image.width * 4,
            &props,
        )?;
        ctx.DrawBitmap(
            &bitmap,
            Some(r),
            1.0,
            D2D1_INTERPOLATION_MODE_LINEAR,
            None,
            None,
        );
        images.insert(key, (source.clone(), bitmap));
    }
    Ok(())
}

/// `image` scaled down (nearest pixel) to at most `max` pixels a side.
fn fit(image: &Bitmap, max: u32) -> Bitmap {
    let k = f64::from(max) / f64::from(image.width.max(image.height));
    let w = ((f64::from(image.width) * k) as u32).clamp(1, max);
    let h = ((f64::from(image.height) * k) as u32).clamp(1, max);
    let mut rgba = Vec::with_capacity(w as usize * h as usize * 4);
    for y in 0..h {
        let sy = (u64::from(y) * u64::from(image.height) / u64::from(h)) as usize;
        for x in 0..w {
            let sx = (u64::from(x) * u64::from(image.width) / u64::from(w)) as usize;
            let at = (sy * image.width as usize + sx) * 4;
            rgba.extend_from_slice(&image.rgba[at..at + 4]);
        }
    }
    Bitmap {
        width: w,
        height: h,
        rgba,
    }
}

/// What of `item` GDI draws in a text area `height` points tall: text
/// whose baseline is outside it, and paths and images wholly or partly
/// outside, are left out; a rectangle is cut to it (the PDF printer does
/// not clip, #623).
pub(super) fn inside(item: &Item, height: f32) -> Option<Item> {
    let within = |y: f32| (-0.5..=height + 0.5).contains(&y);
    match item {
        Item::Text(run) => within(run.y).then(|| item.clone()),
        Item::Rect {
            rect,
            radius,
            fill,
            stroke,
        } => {
            let (top, bottom) = (rect[1].max(0.0), rect[3].min(height));
            (bottom > top).then(|| Item::Rect {
                rect: [rect[0], top, rect[2], bottom],
                // A cut edge keeps no rounded corners.
                radius: if top > rect[1] || bottom < rect[3] {
                    0.0
                } else {
                    *radius
                },
                fill: *fill,
                stroke: *stroke,
            })
        }
        Item::Path { points, .. } => points.iter().all(|p| within(p[1])).then(|| item.clone()),
        Item::Image { rect, .. } => (within(rect[1]) && within(rect[3])).then(|| item.clone()),
        Item::Link { .. } => None,
    }
}

/// GDI's logical units on a drawn page: twentieths of a point, so font
/// heights and positions keep fractions of a point.
const TW: f32 = 20.0;

/// The GDI fonts of one export's drawn pages: by font, height (logical
/// units); GDI's fonts for shaped emoji runs; and the private
/// memory fonts added for faces GDI does not have installed.
#[derive(Default)]
pub(super) struct GdiFonts {
    fonts: HashMap<(usize, i32), HFONT>,
    shaped: HashMap<super::classic::FontKey, Option<HFONT>>,
    memory: HashMap<usize, windows_sys::Win32::Foundation::HANDLE>,
}

impl Drop for GdiFonts {
    /// Deletes the fonts (none may be selected any more: [`draw_gdi`]
    /// selects the DC's own font back after each page) and removes the
    /// memory fonts, also when a page panicked.
    fn drop(&mut self) {
        // SAFETY: fonts made here and no longer selected; memory fonts
        // added here.
        #[allow(unsafe_code)]
        unsafe {
            for (_, f) in self.fonts.drain() {
                DeleteObject(f);
            }
            for f in self.shaped.drain().filter_map(|(_, f)| f) {
                DeleteObject(f);
            }
            for (_, m) in self.memory.drain() {
                RemoveFontMemResourceEx(m);
            }
        }
    }
}

impl GdiFonts {
    /// The GDI font for font `i` at `height` (negative: the em): the face
    /// as GDI describes it, added from its data first when GDI picks
    /// another one. Bold is stroked over it ([`stroke_gdi`]), as Direct2D
    /// does, not GDI's bold face or simulation.
    fn font(&mut self, dc: HDC, faces: &Faces, i: usize, height: i32) -> HFONT {
        if let Some(f) = self.fonts.get(&(i, height)) {
            return *f;
        }
        let (mut lf, data) = faces.gdi_face(i).unwrap_or_default();
        lf.lfHeight = height;
        lf.lfWidth = 0;
        lf.lfEscapement = 0;
        lf.lfOrientation = 0;
        lf.lfItalic = 0;
        let want: Vec<u16> = lf
            .lfFaceName
            .iter()
            .copied()
            .take_while(|&c| c != 0)
            .collect();
        // SAFETY: a filled LOGFONTW; the font is selected only to read its
        // face name into a buffer of the length passed, then deselected;
        // memory fonts are added from live bytes (GDI copies them).
        #[allow(unsafe_code)]
        let font = unsafe {
            let make = || windows::Win32::Graphics::Gdi::CreateFontIndirectW(&lf).0;
            let got = |font: HFONT| {
                let previous = SelectObject(dc, font);
                let mut name = [0u16; 64];
                let n = GetTextFaceW(dc, name.len() as i32, name.as_mut_ptr());
                SelectObject(dc, previous);
                let n = usize::try_from(n).unwrap_or(0).min(name.len());
                let end = name[..n].iter().position(|&c| c == 0).unwrap_or(n);
                name[..end].to_vec()
            };
            let mut font = make();
            if !font.is_null()
                && !want.is_empty()
                && !String::from_utf16_lossy(&got(font))
                    .eq_ignore_ascii_case(&String::from_utf16_lossy(&want))
                && let Some(bytes) = data
                && !self.memory.contains_key(&i)
            {
                let bytes = (*bytes).as_ref();
                let mut count = 0u32;
                let added = AddFontMemResourceEx(
                    bytes.as_ptr().cast(),
                    u32::try_from(bytes.len()).unwrap_or(0),
                    std::ptr::null(),
                    &raw mut count,
                );
                if !added.is_null() {
                    self.memory.insert(i, added);
                    DeleteObject(font);
                    font = make();
                }
            }
            font
        };
        self.fonts.insert((i, height), font);
        font
    }
}

/// A transform for GDI.
fn xform(m: &Matrix3x2) -> XFORM {
    XFORM {
        eM11: m.M11,
        eM12: m.M12,
        eM21: m.M21,
        eM22: m.M22,
        eDx: m.M31,
        eDy: m.M32,
    }
}

/// Whether a run holds emoji, which GDI draws as DirectWrite shapes them.
fn has_emoji(text: &str) -> bool {
    text.chars().any(|c| {
        let c = u32::from(c);
        (0x2300..0x2c00).contains(&c)
            || (0x1_f000..0x2_0000).contains(&c)
            || c == 0x200d
            || c == 0xfe0f
    })
}

/// Draws `items` on the printer `dc` with GDI. `page` maps points from the
/// text area's top-left corner to device pixels; `height` is the text
/// area's height in points. Leaves the DC in its compatible mode with no
/// world transform, its font and colours as they were.
pub(super) fn draw_gdi(
    dc: HDC,
    items: &[Item],
    faces: &Faces,
    fonts: &mut GdiFonts,
    page: Matrix3x2,
    height: f32,
) {
    let base = Matrix3x2::scale(1.0 / TW, 1.0 / TW) * page;
    let tw = |v: f32| (v * TW).round() as i32;
    // SAFETY: GDI calls on a valid printer DC: world transforms in the
    // advanced mode, put back at the end; every object selected is
    // deselected, and the pens and brushes made are deleted; strings and
    // point arrays are live with their lengths passed; the DIB's header
    // describes the pixel buffer passed with it.
    #[allow(unsafe_code)]
    unsafe {
        SetGraphicsMode(dc, GM_ADVANCED);
        let old_font = GetCurrentObject(dc, OBJ_FONT as u32);
        let set = |m: &Matrix3x2| {
            SetWorldTransform(dc, &xform(&(*m * base)));
        };
        for item in items.iter().filter_map(|i| inside(i, height)) {
            match &item {
                Item::Text(run) => {
                    if run.text.is_empty() {
                        continue;
                    }
                    SetTextColor(dc, on_white(run.rgba));
                    if has_emoji(&run.text) && shaped_gdi(dc, run, faces, fonts, &set) {
                        continue;
                    }
                    let font = fonts.font(dc, faces, run.font, -tw(run.size));
                    SelectObject(dc, font);
                    let u: Vec<u16> = run.text.encode_utf16().collect();
                    let mut size = SIZE { cx: 0, cy: 0 };
                    GetTextExtentPoint32W(dc, u.as_ptr(), u.len() as i32, &mut size);
                    let k = squeeze(run.width * TW, size.cx as f32);
                    set(&run_matrix_in(run, k, TW));
                    let text = || {
                        ExtTextOutW(
                            dc,
                            0,
                            0,
                            0,
                            std::ptr::null(),
                            u.as_ptr(),
                            u.len() as u32,
                            std::ptr::null(),
                        );
                    };
                    text();
                    if run.bold {
                        stroke_gdi(dc, run, faces.bold_stroke(run.font), text);
                    }
                }
                Item::Rect {
                    rect,
                    radius,
                    fill,
                    stroke,
                } => {
                    set(&Matrix3x2::identity());
                    let (pen, brush) = pen_and_brush(*fill, *stroke);
                    let (p, b) = (SelectObject(dc, pen), SelectObject(dc, brush));
                    let d = tw(2.0 * radius);
                    RoundRect(dc, tw(rect[0]), tw(rect[1]), tw(rect[2]), tw(rect[3]), d, d);
                    SelectObject(dc, p);
                    SelectObject(dc, b);
                    drop_objects(pen, brush);
                }
                Item::Path {
                    points,
                    closed,
                    fill,
                    stroke,
                } => {
                    set(&Matrix3x2::identity());
                    let pts: Vec<POINT> = points
                        .iter()
                        .map(|p| POINT {
                            x: tw(p[0]),
                            y: tw(p[1]),
                        })
                        .collect();
                    let (pen, brush) = pen_and_brush(fill.filter(|_| *closed), *stroke);
                    let (p, b) = (SelectObject(dc, pen), SelectObject(dc, brush));
                    if *closed {
                        Polygon(dc, pts.as_ptr(), pts.len() as i32);
                    } else {
                        Polyline(dc, pts.as_ptr(), pts.len() as i32);
                    }
                    SelectObject(dc, p);
                    SelectObject(dc, b);
                    drop_objects(pen, brush);
                }
                Item::Image { rect, image } => {
                    let (w, h) = (image.width as i32, image.height as i32);
                    if w <= 0 || h <= 0 || image.rgba.len() < (w as usize) * (h as usize) * 4 {
                        continue;
                    }
                    set(&Matrix3x2::identity());
                    let pixels = bgra(image, true);
                    let mut info: BITMAPINFO = std::mem::zeroed();
                    info.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
                    info.bmiHeader.biWidth = w;
                    info.bmiHeader.biHeight = -h;
                    info.bmiHeader.biPlanes = 1;
                    info.bmiHeader.biBitCount = 32;
                    info.bmiHeader.biCompression = BI_RGB;
                    StretchDIBits(
                        dc,
                        tw(rect[0]),
                        tw(rect[1]),
                        tw(rect[2] - rect[0]),
                        tw(rect[3] - rect[1]),
                        0,
                        0,
                        w,
                        h,
                        pixels.as_ptr().cast(),
                        &info,
                        DIB_RGB_COLORS,
                        SRCCOPY,
                    );
                }
                Item::Link { .. } => {}
            }
        }
        SelectObject(dc, old_font);
        ModifyWorldTransform(dc, std::ptr::null(), MWT_IDENTITY);
        SetGraphicsMode(dc, GM_COMPATIBLE);
    }
}

/// [`run_matrix`] with the run's place in `unit`s of a point.
fn run_matrix_in(run: &TextRun, squeeze: f32, unit: f32) -> Matrix3x2 {
    let at = TextRun {
        x: run.x * unit,
        y: run.y * unit,
        ..run.clone()
    };
    run_matrix(&at, squeeze)
}

/// An emoji run drawn by glyph index as DirectWrite shapes it (#668); false
/// when it has no glyphs or GDI cannot select a face it uses.
fn shaped_gdi(
    dc: HDC,
    run: &TextRun,
    faces: &Faces,
    fonts: &mut GdiFonts,
    set: &dyn Fn(&Matrix3x2),
) -> bool {
    let runs = faces.shape(run);
    let end = runs
        .iter()
        .map(|r| r.x + r.advances.iter().sum::<f32>())
        .fold(0.0f32, f32::max);
    if runs.is_empty() || end <= 0.0 {
        return false;
    }
    let mut chosen = Vec::with_capacity(runs.len());
    for r in &runs {
        let h = -((r.em * TW).round() as i32).max(1);
        let key = super::classic::font_key(r, h);
        let font = *fonts
            .shaped
            .entry(key)
            .or_insert_with(|| super::classic::run_font(dc, r, h));
        let Some(font) = font else {
            return false;
        };
        chosen.push(font);
    }
    set(&run_matrix_in(run, squeeze(run.width, end), TW));
    // SAFETY: fonts made for this DC, selected around the glyphs drawn
    // with them; each glyph index is a live u16.
    #[allow(unsafe_code)]
    unsafe {
        for (r, font) in runs.iter().zip(chosen) {
            let previous = SelectObject(dc, font);
            let glyphs = || {
                let mut pen = r.x;
                for ((g, a), (along, up)) in r.indices.iter().zip(&r.advances).zip(&r.offsets) {
                    ExtTextOutW(
                        dc,
                        ((pen + along) * TW).round() as i32,
                        (-up * TW).round() as i32,
                        ETO_GLYPH_INDEX,
                        std::ptr::null(),
                        g,
                        1,
                        std::ptr::null(),
                    );
                    pen += a;
                }
            };
            glyphs();
            // Bold as on the Direct2D route: the text's own glyphs
            // stroked, colour emoji left as they are.
            if run.bold && !is_colour_font(&r.face) {
                stroke_gdi(dc, run, faces.bold_stroke(run.font), glyphs);
            }
            SelectObject(dc, previous);
        }
    }
    true
}

/// Strokes the outlines of the text `draw` puts down (under the run's world
/// transform, in [`TW`] units) with a round pen `stroke` ems of the run's
/// size wide, in the run's colour: Direct2D's bold ([`embolden`]) on GDI.
/// The path takes the glyphs' outlines, so the text drawn before stays
/// text.
fn stroke_gdi(dc: HDC, run: &TextRun, stroke: f32, draw: impl Fn()) {
    let width = (run.size * stroke * TW).round().max(1.0) as u32;
    let brush = LOGBRUSH {
        lbStyle: BS_SOLID,
        lbColor: on_white(run.rgba),
        lbHatch: 0,
    };
    // SAFETY: a geometric pen made from a filled LOGBRUSH, selected around
    // the path and deleted after; the path is begun and ended around the
    // caller's text calls on the same DC.
    #[allow(unsafe_code)]
    unsafe {
        let pen = ExtCreatePen(
            (PS_GEOMETRIC | PS_SOLID | PS_ENDCAP_ROUND | PS_JOIN_ROUND) as u32,
            width,
            &brush,
            0,
            std::ptr::null(),
        );
        if pen.is_null() {
            return;
        }
        let previous = SelectObject(dc, pen);
        BeginPath(dc);
        draw();
        EndPath(dc);
        StrokePath(dc);
        SelectObject(dc, previous);
        DeleteObject(pen);
    }
}

/// A pen for `stroke` (none: the null pen) and a brush for `fill` (none:
/// the null brush), widths in logical units.
fn pen_and_brush(fill: Option<Rgba>, stroke: Option<(f32, Rgba)>) -> (HGDIOBJ, HGDIOBJ) {
    // SAFETY: stock objects, or new ones the caller deletes.
    #[allow(unsafe_code)]
    unsafe {
        let pen = match stroke.filter(|(w, _)| *w > 0.0) {
            Some((w, c)) => CreatePen(PS_SOLID, ((w * TW).round() as i32).max(1), on_white(c)),
            None => GetStockObject(NULL_PEN),
        };
        let brush = match fill {
            Some(c) => CreateSolidBrush(on_white(c)),
            None => GetStockObject(NULL_BRUSH),
        };
        (pen, brush)
    }
}

/// Deletes a pen and brush from [`pen_and_brush`] (stock objects are left
/// alone by GDI).
fn drop_objects(pen: HGDIOBJ, brush: HGDIOBJ) {
    // SAFETY: objects no longer selected.
    #[allow(unsafe_code)]
    unsafe {
        DeleteObject(pen);
        DeleteObject(brush);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colours_on_white_paper() {
        assert_eq!(on_white([0x12, 0x34, 0x56, 255]), 0x56_34_12);
        assert_eq!(on_white([0, 0, 0, 0]), 0xff_ff_ff);
        assert_eq!(on_white([0, 0, 0, 128]), 0x7f_7f_7f);
    }

    #[test]
    fn pixels_for_gdi_and_direct2d() {
        let image = Bitmap {
            width: 2,
            height: 1,
            rgba: vec![255, 0, 0, 255, 0, 0, 255, 128],
        };
        assert_eq!(bgra(&image, true), [0, 0, 255, 255, 255, 127, 127, 255]);
        assert_eq!(bgra(&image, false), [0, 0, 255, 255, 128, 0, 0, 128]);
    }

    #[test]
    fn big_images_fit_the_device() {
        let image = Bitmap {
            width: 4,
            height: 2,
            rgba: (0..32).collect(),
        };
        let small = fit(&image, 2);
        assert_eq!((small.width, small.height), (2, 1));
        assert_eq!(small.rgba, [0, 1, 2, 3, 8, 9, 10, 11]);
    }

    #[test]
    fn gdi_leaves_out_what_is_off_the_page() {
        let text = |y: f32| {
            Item::Text(TextRun {
                x: 0.0,
                y,
                text: "a".into(),
                width: 5.0,
                font: 0,
                size: 11.0,
                rgba: [0, 0, 0, 255],
                bold: false,
                italic: false,
                angle: 0.0,
            })
        };
        assert!(inside(&text(10.0), 100.0).is_some());
        assert!(inside(&text(-12.0), 100.0).is_none());
        assert!(inside(&text(140.0), 100.0).is_none());
        let rect = Item::Rect {
            rect: [0.0, -20.0, 50.0, 40.0],
            radius: 4.0,
            fill: None,
            stroke: None,
        };
        assert_eq!(
            inside(&rect, 100.0),
            Some(Item::Rect {
                rect: [0.0, 0.0, 50.0, 40.0],
                radius: 0.0,
                fill: None,
                stroke: None,
            })
        );
    }

    /// #714 review: both routes stroke bold alike, more for a light face.
    #[test]
    fn bold_is_heavier_for_light_faces() {
        assert!((bold_stroke(400) - 0.04).abs() < 1e-6);
        assert!((bold_stroke(700) - 0.04).abs() < 1e-6);
        assert!((bold_stroke(300) - 0.06).abs() < 1e-6);
        assert!(bold_stroke(100) > bold_stroke(300));
    }

    #[test]
    fn runs_are_narrowed_only_when_wider() {
        assert_eq!(squeeze(100.0, 100.4), 1.0);
        assert!((squeeze(100.0, 125.0) - 0.8).abs() < 1e-6);
        assert_eq!(squeeze(10.0, 100.0), 0.5);
        assert_eq!(squeeze(0.0, 100.0), 1.0);
    }
}
