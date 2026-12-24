//! Windows printing (docs/adr/0005-printing.md, #536): the modern print
//! dialog that Windows Notepad uses (`Windows.Graphics.Printing.PrintManager`
//! for the editor's window, through `IPrintManagerInterop`), with Text³'s
//! three options as custom toggle options, and pages drawn with Direct2D
//! and DirectWrite (system font fallback for CJK). If the dialog cannot be
//! activated, the classic print dialog (`PrintDlgEx`) and GDI print the
//! document with the options as they were last left.
//!
//! Threads. The dialog calls `Paginate`, `MakePage` and `MakeDocument` on
//! the print system's own worker threads (the page source is agile: it
//! implements `IAgileObject` and the free-threaded marshaler), and raises
//! the task's events on others. Everything they read is `Send + Sync`
//! ([`Doc`]): the page source (a snapshot) behind a mutex, the options
//! behind a mutex, the DirectWrite text format (free-threaded), and a
//! Direct2D device from a multithreaded factory, created the first time the
//! dialog asks for a page, never before. Each call draws with its own
//! device context. `done` is called on whichever thread ends the job.
//!
//! Units are DIPs (1/96 in), as the print system gives the paper.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

use windows::Foundation::{IReference, PropertyValue, TypedEventHandler};
use windows::Graphics::Printing::OptionDetails::{
    PrintTaskOptionChangedEventArgs, PrintTaskOptionDetails,
};
use windows::Graphics::Printing::{
    IPrintDocumentSource, PrintManager, PrintPageDescription, PrintTask,
    PrintTaskCompletedEventArgs, PrintTaskCompletion, PrintTaskOptions,
    PrintTaskRequestedEventArgs, PrintTaskSourceRequestedHandler, StandardPrintTaskOptions,
};
use windows::Win32::Foundation::{D2DERR_RECREATE_TARGET, HMODULE, HWND};
use windows::Win32::Graphics::Direct2D::Common::{
    D2D_RECT_F, D2D_SIZE_F, D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_COLOR_F, D2D1_PIXEL_FORMAT,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1_BITMAP_OPTIONS_CANNOT_DRAW, D2D1_BITMAP_OPTIONS_TARGET, D2D1_BITMAP_PROPERTIES1,
    D2D1_COLOR_SPACE_SRGB, D2D1_DEBUG_LEVEL_NONE, D2D1_DEVICE_CONTEXT_OPTIONS_NONE,
    D2D1_DRAW_TEXT_OPTIONS_NONE, D2D1_FACTORY_OPTIONS, D2D1_FACTORY_TYPE_MULTI_THREADED,
    D2D1_PRINT_CONTROL_PROPERTIES, D2D1_PRINT_FONT_SUBSET_MODE_DEFAULT, D2D1CreateFactory,
    ID2D1Device, ID2D1DeviceContext, ID2D1Factory1, ID2D1Multithread, ID2D1SolidColorBrush,
};
use windows::Win32::Graphics::Direct3D::{
    D3D_DRIVER_TYPE, D3D_DRIVER_TYPE_HARDWARE, D3D_DRIVER_TYPE_WARP,
};
use windows::Win32::Graphics::Direct3D11::{
    D3D11_BIND_RENDER_TARGET, D3D11_BIND_SHADER_RESOURCE, D3D11_CREATE_DEVICE_BGRA_SUPPORT,
    D3D11_SDK_VERSION, D3D11_TEXTURE2D_DESC, D3D11_USAGE_DEFAULT, D3D11CreateDevice, ID3D11Device,
};
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FACTORY_TYPE_SHARED, DWRITE_FONT_SIMULATIONS_NONE, DWRITE_FONT_STRETCH_NORMAL,
    DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_WEIGHT_NORMAL, DWRITE_LINE_METRICS,
    DWRITE_LINE_SPACING_METHOD_UNIFORM, DWRITE_TEXT_METRICS, DWRITE_WORD_WRAPPING_NO_WRAP,
    DWriteCreateFactory, IDWriteFactory, IDWriteFactory5, IDWriteFontCollection,
    IDWriteFontSetBuilder1, IDWriteInMemoryFontFileLoader, IDWriteLocalizedStrings,
    IDWriteTextFormat,
};
use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_SAMPLE_DESC};
use windows::Win32::Graphics::Dxgi::{IDXGIDevice, IDXGISurface};
use windows::Win32::Graphics::Imaging::{CLSID_WICImagingFactory, IWICImagingFactory};
use windows::Win32::Graphics::Printing::IPrintPreviewDxgiPackageTarget;
use windows::Win32::Storage::Xps::Printing::{
    IPrintDocumentPackageTarget, IPrintDocumentPackageTargetFactory,
    PrintDocumentPackageTargetFactory,
};
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize,
    IStream,
};
use windows::Win32::System::WinRT::Printing::IPrintManagerInterop;
use windows::core::{GUID, HSTRING, IInspectable, Interface, PCWSTR};
use windows_future::{AsyncOperationCompletedHandler, AsyncStatus, IAsyncOperation};
use windows_numerics::{Matrix3x2, Vector2};

use super::{
    BUSY, DECOR_RGB, DECOR_ROWS, Destination, DrawnKey, End, Job, LayoutKey, Outcome, Prelaid,
    PrintError, PrintFont, PrintOptions, PrintSource,
};

mod drawn;

/// Text³'s margin on every side: 0.5 in, or more where the printer cannot
/// print that close to the edge (as on macOS, #540).
const SIDE: f32 = 48.0;

/// The page number the print system passes when the app may choose.
const JOB_PAGE_APPLICATION_DEFINED: u32 = u32::MAX;

/// `ID_PREVIEWPACKAGETARGET_DXGI` (DocumentTarget.h): the preview's
/// package target type.
const ID_PREVIEWPACKAGETARGET_DXGI: GUID = GUID::from_u128(0x1a6dd0ad_1e2a_4e99_a5ba_91f17818290e);

/// Ids of Text³'s options in the dialog, in [`PrintOptions`] order.
pub(super) const OPTION_IDS: [&str; 3] = [
    "text3-line-numbers",
    "text3-syntax-colors",
    "text3-header-footer",
];

/// The value of option `i` (an index into [`OPTION_IDS`]).
pub(super) fn option_value(o: PrintOptions, i: usize) -> bool {
    match i {
        0 => o.line_numbers,
        1 => o.syntax_colors,
        _ => o.header_footer,
    }
}

/// Sets the option with dialog id `id` to `on`. Returns whether `id` is
/// one of Text³'s options, and whether the layout depends on it.
pub(super) fn set_option(o: &mut PrintOptions, id: &str, on: bool) -> Option<bool> {
    match OPTION_IDS.iter().position(|i| *i == id)? {
        0 => {
            o.line_numbers = on;
            Some(true)
        }
        1 => {
            o.syntax_colors = on;
            Some(false)
        }
        _ => {
            o.header_footer = on;
            Some(true)
        }
    }
}

/// Id of the Markdown choice in the dialog (#532), and its items.
pub(super) const MARKDOWN_ID: &str = "text3-markdown";
pub(super) const MARKDOWN_SOURCE: &str = "source";
pub(super) const MARKDOWN_PREVIEW: &str = "preview";

/// Id of the "Text to print" choice in the dialog, and its items.
pub(super) const RANGE_ID: &str = "text3-print-range";
pub(super) const RANGE_ALL: &str = "all";
pub(super) const RANGE_SELECTION: &str = "selection";

/// Whether the "Text to print" item `item` prints only the selection;
/// `None` for an unknown item.
pub(super) fn selection_only(item: &str) -> Option<bool> {
    match item {
        RANGE_ALL => Some(false),
        RANGE_SELECTION => Some(true),
        _ => None,
    }
}

/// The printed text's area on a page, in DIPs.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Geom {
    pub paper: (f32, f32),
    pub left: f32,
    pub top: f32,
    pub width: f32,
    pub height: f32,
}

impl Geom {
    /// [`SIDE`] margins inside `paper`, or the printer's unprintable edge
    /// where that is wider; `imageable` is (x, y, width, height).
    pub(super) fn new(paper: (f32, f32), imageable: Option<(f32, f32, f32, f32)>) -> Self {
        let (pw, ph) = paper;
        let edge = imageable
            .filter(|&(x, y, w, h)| {
                x >= 0.0 && y >= 0.0 && w > 0.0 && h > 0.0 && x + w <= pw + 0.5 && y + h <= ph + 0.5
            })
            .map_or((0.0, 0.0, 0.0, 0.0), |(x, y, w, h)| {
                (x, y, (pw - x - w).max(0.0), (ph - y - h).max(0.0))
            });
        let (left, top) = (SIDE.max(edge.0), SIDE.max(edge.1));
        let (right, bottom) = (SIDE.max(edge.2), SIDE.max(edge.3));
        Self {
            paper,
            left,
            top,
            width: (pw - left - right).max(72.0),
            height: (ph - top - bottom).max(72.0),
        }
    }

    fn of(d: &PrintPageDescription) -> Self {
        let r = d.ImageableRect;
        Self::new(
            (d.PageSize.Width, d.PageSize.Height),
            Some((r.X, r.Y, r.Width, r.Height)),
        )
    }

    /// The default paper before the dialog has said: US Letter where the
    /// user's measurement system is US, else A4.
    fn default_paper() -> Self {
        Self::new(if us_measure() { LETTER } else { A4 }, None)
    }
}

/// A4 and US Letter in DIPs.
pub(super) const A4: (f32, f32) = (793.7, 1122.5);
pub(super) const LETTER: (f32, f32) = (816.0, 1056.0);

#[cfg(feature = "test-support")]
pub(super) fn default_paper_is_letter() -> bool {
    us_measure()
}

fn us_measure() -> bool {
    use windows::Win32::Globalization::{GetLocaleInfoEx, LOCALE_IMEASURE};
    let mut buf = [0u16; 4];
    // SAFETY: a valid buffer and its length; a null locale name is the
    // user's default locale.
    #[allow(unsafe_code)]
    let n = unsafe { GetLocaleInfoEx(PCWSTR::null(), LOCALE_IMEASURE, Some(&mut buf)) };
    n > 0 && buf[0] == u16::from(b'1')
}

/// Font metrics in DIPs: the column advance, the row height and the
/// baseline inside a row; and the row height in whole points, which the
/// rows on a page are counted with (#677).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Metrics {
    pub advance: f32,
    pub line: f32,
    pub baseline: f32,
    pub row_points: f64,
}

/// Columns and rows of text that fit `g` (rows without the header and
/// footer when they are on).
pub(super) fn grid(g: &Geom, m: &Metrics, header_footer: bool) -> (usize, usize) {
    let cols = (g.width / m.advance).floor().max(1.0) as usize;
    let decor = if header_footer { DECOR_ROWS } else { 0 };
    let rows = rows_that_fit(g.height, m.row_points)
        .saturating_sub(decor)
        .max(1);
    (cols, rows)
}

/// Rows of `row_points` that fit `height` DIPs, counted in points as on
/// the other systems (#677): in DIPs the row is a fraction (13 pt is
/// 17.333… DIPs), and a page of exactly 54 rows of it came out as
/// 53.999996 in `f32`.
pub(super) fn rows_that_fit(height: f32, row_points: f64) -> usize {
    let points = f64::from(height) * 72.0 / 96.0;
    // `height` in `f32` is a hair off a whole point: 1e-4 row of slack.
    (points / row_points.max(1.0) + 1e-4).floor() as usize
}

/// The editor font for DirectWrite at the print size, with its metrics.
pub(crate) struct Text {
    factory: IDWriteFactory,
    format: IDWriteTextFormat,
    m: Metrics,
    /// The family's name, for the classic dialog's GDI font.
    family: String,
    /// A font loaded from the editor's font data, unregistered on drop.
    loader: Option<(IDWriteFactory5, IDWriteInMemoryFontFileLoader)>,
}

// SAFETY: DirectWrite's shared factory, font collections and text formats
// are free-threaded; the format is not changed after `Text::new`, and each
// text layout is made and used on one thread.
#[allow(unsafe_code)]
unsafe impl Send for Text {}
// SAFETY: as above.
#[allow(unsafe_code)]
unsafe impl Sync for Text {}

impl std::fmt::Debug for Text {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Text")
            .field("family", &self.family)
            .field("m", &self.m)
            .finish_non_exhaustive()
    }
}

impl Drop for Text {
    fn drop(&mut self) {
        if let Some((f, l)) = &self.loader {
            // SAFETY: the loader was registered with this factory.
            #[allow(unsafe_code)]
            unsafe {
                let _ = f.UnregisterFontFileLoader(l);
            }
        }
    }
}

/// Whether `text`, a cell from [`text3_core::print::cells`], is a wide
/// one: a wide character or an emoji sequence, in two columns.
fn wide_cell(text: &str) -> bool {
    !text.is_ascii() && wide_advances(&text3_core::print::char_advances(text))
}

/// [`wide_cell`] from the cell's [`text3_core::print::char_advances`].
fn wide_advances(advances: &[usize]) -> bool {
    advances.first() == Some(&2) && advances.iter().sum::<usize>() == 2
}

/// Whether wide cell `text` is drawn as DirectWrite shapes it in the GDI
/// export (#668): an emoji sequence (several characters), or one emoji
/// character (😀, ✅: from the symbol blocks U+2300–U+2BFF or plane 1's
/// U+1F000–U+1FFFF). Other wide characters (CJK) keep GDI's own text,
/// so they stay text a PDF reader copies and finds.
fn shaped_cell(text: &str) -> bool {
    let mut chars = text.chars();
    let first = chars.next().map_or(0, u32::from);
    chars.next().is_some()
        || (0x2300..0x2c00).contains(&first)
        || (0x1_f000..0x2_0000).contains(&first)
}

/// How much a wide cell (a wide character or an emoji sequence, laid out
/// in two columns) is shrunk to fit them, when the glyph drawn for it is
/// wider (#668): Segoe UI Emoji's joined family is about 2¾ columns of a
/// monospaced font. `width` measures `text` in DIPs as it is drawn;
/// `advance` is a column. `None` for any other cell, or one that fits.
fn wide_fit(text: &str, advance: f32, width: impl FnOnce(&str) -> f32) -> Option<f32> {
    if !wide_cell(text) {
        return None;
    }
    shrink(advance, width(text))
}

/// The scale that fits a glyph `width` DIPs wide in two columns of
/// `advance`; `None` when it fits (half a percent over is rounding, not
/// overlap).
fn shrink(advance: f32, width: f32) -> Option<f32> {
    let room = 2.0 * advance;
    (width > room * 1.005).then(|| room / width)
}

/// The en-us string of `s`, else its first one.
fn first_string(s: &IDWriteLocalizedStrings) -> Option<String> {
    // SAFETY: the index is one `s` has (found, or 0 when the count is
    // positive); the buffer has room for the string and its NUL.
    #[allow(unsafe_code)]
    unsafe {
        if s.GetCount() == 0 {
            return None;
        }
        let (mut i, mut exists) = (0u32, windows::core::BOOL(0));
        if s.FindLocaleName(windows::core::w!("en-us"), &mut i, &mut exists)
            .is_err()
            || !exists.as_bool()
        {
            i = 0;
        }
        let n = s.GetStringLength(i).ok()? as usize;
        let mut buf = vec![0u16; n + 1];
        s.GetString(i, &mut buf).ok()?;
        Some(String::from_utf16_lossy(&buf[..n]))
    }
}

impl Text {
    fn new(font: &PrintFont) -> windows::core::Result<Self> {
        let size = (font.size * 96.0 / 72.0) as f32;
        // SAFETY: plain factory creation.
        #[allow(unsafe_code)]
        let factory: IDWriteFactory = unsafe { DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)? };
        let from_data = font
            .bytes()
            .and_then(|(d, i)| Self::from_data(&factory, d, i, size).ok());
        let (format, family, loader) = match from_data {
            Some((f, name, l)) => (f, name, Some(l)),
            None => {
                let (f, name) = Self::installed(&factory, font.family.as_deref(), size)?;
                (f, name, None)
            }
        };
        // The row every system prints with, from the font's own metrics
        // when it is the font drawn (#677).
        let row = loader.as_ref().and(super::row_points(font));
        let m = measure(&factory, &format, row)?;
        // SAFETY: a valid format, before it is shared.
        #[allow(unsafe_code)]
        unsafe {
            format.SetLineSpacing(DWRITE_LINE_SPACING_METHOD_UNIFORM, m.line, m.baseline)?;
            format.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)?;
        }
        Ok(Self {
            factory,
            format,
            m,
            family,
            loader,
        })
    }

    /// The face `index` of font file `data` (DirectWrite copies the data).
    fn from_data(
        factory: &IDWriteFactory,
        data: &[u8],
        index: u32,
        size: f32,
    ) -> windows::core::Result<(
        IDWriteTextFormat,
        String,
        (IDWriteFactory5, IDWriteInMemoryFontFileLoader),
    )> {
        let f5: IDWriteFactory5 = factory.cast()?;
        // SAFETY: COM calls on valid objects; `data` outlives the call that
        // copies it (no owner object is passed, so DirectWrite copies).
        #[allow(unsafe_code)]
        unsafe {
            let loader = f5.CreateInMemoryFontFileLoader()?;
            f5.RegisterFontFileLoader(&loader)?;
            let built = (|| {
                let file = loader.CreateInMemoryFontFileReference(
                    &f5,
                    data.as_ptr().cast(),
                    u32::try_from(data.len()).unwrap_or(u32::MAX),
                    None,
                )?;
                // Face `index` of the file itself: for a variable font its
                // default instance (Inconsolata Regular). Adding the whole
                // file would list its named instances too, the first of
                // them UltraCondensed ExtraLight (#636, #668).
                let reference =
                    f5.CreateFontFaceReference(&file, index, DWRITE_FONT_SIMULATIONS_NONE)?;
                let builder: IDWriteFontSetBuilder1 = f5.CreateFontSetBuilder()?;
                builder.AddFontFaceReference2(&reference)?;
                let set = builder.CreateFontSet()?;
                let face = reference.CreateFontFace()?;
                let name = first_string(&face.GetFamilyNames()?).ok_or_else(|| {
                    windows::core::Error::from(windows::Win32::Foundation::E_FAIL)
                })?;
                let collection = f5.CreateFontCollectionFromFontSet(&set)?;
                let collection: IDWriteFontCollection = collection.cast()?;
                let format = factory.CreateTextFormat(
                    &HSTRING::from(name.as_str()),
                    &collection,
                    face.GetWeight(),
                    face.GetStyle(),
                    face.GetStretch(),
                    size,
                    &HSTRING::from("en-us"),
                )?;
                Ok((format, name))
            })();
            match built {
                Ok((format, name)) => Ok((format, name, (f5, loader))),
                Err(e) => {
                    let _ = f5.UnregisterFontFileLoader(&loader);
                    Err(e)
                }
            }
        }
    }

    /// An installed family by name, else Consolas.
    fn installed(
        factory: &IDWriteFactory,
        family: Option<&str>,
        size: f32,
    ) -> windows::core::Result<(IDWriteTextFormat, String)> {
        let mut name = "Consolas".to_owned();
        // SAFETY: COM calls on a valid factory with live out-pointers.
        #[allow(unsafe_code)]
        unsafe {
            if let Some(f) = family {
                let mut collection: Option<IDWriteFontCollection> = None;
                factory.GetSystemFontCollection(&mut collection, false)?;
                if let Some(c) = collection {
                    let (mut index, mut exists) = (0u32, windows::core::BOOL(0));
                    c.FindFamilyName(&HSTRING::from(f), &mut index, &mut exists)?;
                    if exists.as_bool() {
                        name = f.to_owned();
                    }
                }
            }
            let format = factory.CreateTextFormat(
                &HSTRING::from(name.as_str()),
                None,
                DWRITE_FONT_WEIGHT_NORMAL,
                DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_STRETCH_NORMAL,
                size,
                &HSTRING::from("en-us"),
            )?;
            Ok((format, name))
        }
    }

    /// Width of `text` in DIPs.
    fn width(&self, text: &str) -> f32 {
        let wide: Vec<u16> = text.encode_utf16().collect();
        let mut tm = DWRITE_TEXT_METRICS::default();
        // SAFETY: a live UTF-16 buffer and a valid format; `tm` is written.
        #[allow(unsafe_code)]
        unsafe {
            match self
                .factory
                .CreateTextLayout(&wide, &self.format, 100_000.0, self.m.line)
            {
                Ok(l) if l.GetMetrics(&mut tm).is_ok() => tm.widthIncludingTrailingWhitespace,
                _ => 0.0,
            }
        }
    }

    /// `text` shaped as DirectWrite draws it (fallback fonts, joined
    /// emoji sequences), for GDI to draw by glyph index (#668).
    fn shape(&self, text: &str) -> Vec<shaped::Run> {
        let wide: Vec<u16> = text.encode_utf16().collect();
        // SAFETY: a live UTF-16 buffer and a valid format.
        #[allow(unsafe_code)]
        let layout = unsafe {
            self.factory
                .CreateTextLayout(&wide, &self.format, 100_000.0, self.m.line)
        };
        // SAFETY: a valid factory.
        #[allow(unsafe_code)]
        let interop = unsafe { self.factory.GetGdiInterop() };
        layout
            .and_then(|l| shaped::runs(&l, interop?))
            .unwrap_or_default()
    }
}

/// The advance of "0", the row height and the baseline of `format`'s
/// font, centred in the row. The row is `row` points (from the font's own
/// metrics, #677) in DIPs, or DirectWrite's line height rounded up to a
/// whole point, the rule every system follows; DIPs are 1/96 in.
fn measure(
    factory: &IDWriteFactory,
    format: &IDWriteTextFormat,
    row: Option<f64>,
) -> windows::core::Result<Metrics> {
    let zero: Vec<u16> = "0".encode_utf16().collect();
    let mut tm = DWRITE_TEXT_METRICS::default();
    let mut lines = [DWRITE_LINE_METRICS::default()];
    let mut count = 0u32;
    // SAFETY: valid buffers for the calls; one line of one character.
    #[allow(unsafe_code)]
    unsafe {
        let layout = factory.CreateTextLayout(&zero, format, 1000.0, 1000.0)?;
        layout.GetMetrics(&mut tm)?;
        layout.GetLineMetrics(Some(&mut lines), &mut count)?;
    }
    let natural = lines[0].height.max(1.0);
    let points =
        row.unwrap_or_else(|| text3_core::print::whole_points(f64::from(natural) * 72.0 / 96.0));
    let line = (points * 96.0 / 72.0) as f32;
    let row_points = points;
    let advance = if tm.widthIncludingTrailingWhitespace > 0.0 {
        tm.widthIncludingTrailingWhitespace
    } else {
        line * 0.5
    };
    Ok(Metrics {
        advance,
        line,
        row_points,
        baseline: (line - natural) / 2.0 + lines[0].baseline,
    })
}

/// A Direct3D device and the Direct2D device on it.
#[derive(Clone)]
struct Gpu {
    d3d: ID3D11Device,
    d2d: ID2D1Device,
    /// The factory's lock, held around the preview target's use of a
    /// Direct2D surface (`ID2D1Multithread`).
    lock: ID2D1Multithread,
}

// SAFETY: the Direct3D 11 device is free-threaded, and the Direct2D device
// comes from a multithreaded factory, which serialises its use; device
// contexts are made per call and never shared.
#[allow(unsafe_code)]
unsafe impl Send for Gpu {}

impl Gpu {
    fn new() -> windows::core::Result<Self> {
        let d3d =
            create_d3d(D3D_DRIVER_TYPE_HARDWARE).or_else(|_| create_d3d(D3D_DRIVER_TYPE_WARP))?;
        let dxgi: IDXGIDevice = d3d.cast()?;
        let options = D2D1_FACTORY_OPTIONS {
            debugLevel: D2D1_DEBUG_LEVEL_NONE,
        };
        // SAFETY: valid options; the device comes from a live DXGI device.
        #[allow(unsafe_code)]
        let (d2d, lock) = unsafe {
            let factory: ID2D1Factory1 =
                D2D1CreateFactory(D2D1_FACTORY_TYPE_MULTI_THREADED, Some(&options))?;
            (
                factory.CreateDevice(&dxgi)?,
                factory.cast::<ID2D1Multithread>()?,
            )
        };
        Ok(Self { d3d, d2d, lock })
    }
}

fn create_d3d(kind: D3D_DRIVER_TYPE) -> windows::core::Result<ID3D11Device> {
    let mut device = None;
    // SAFETY: documented arguments; the device is written on success.
    #[allow(unsafe_code)]
    unsafe {
        D3D11CreateDevice(
            None,
            kind,
            HMODULE::default(),
            D3D11_CREATE_DEVICE_BGRA_SUPPORT,
            None,
            D3D11_SDK_VERSION,
            Some(&mut device),
            None,
            None,
        )?;
    }
    device.ok_or_else(|| windows::core::Error::from(windows::Win32::Foundation::E_FAIL))
}

/// The dialog's preview target.
struct Preview(IPrintPreviewDxgiPackageTarget);

// SAFETY: the print system hands this target to the source on one of its
// threads and accepts calls from its others (the option handler
// invalidates the preview); every call goes through the `Doc` mutex.
#[allow(unsafe_code)]
unsafe impl Send for Preview {}

type Finish = Box<dyn FnOnce(Outcome) + Send>;

/// A printed job's pages are being made (`MakeDocument`): Quit waits
/// only for this, not for an open dialog.
pub(super) static MAKING: AtomicBool = AtomicBool::new(false);

/// [`super::cancel`]: stop the export that is being made.
pub(super) static CANCEL: AtomicBool = AtomicBool::new(false);

/// The spooler job of the export being written (0: none), so a forced
/// Quit can delete it ([`abort_export`]).
pub(super) static EXPORT_JOB: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);

/// Stops the export at once and deletes its spooler job (a forced Quit).
pub(super) fn abort_export() {
    CANCEL.store(true, Ordering::Release);
    let job = EXPORT_JOB.swap(0, Ordering::AcqRel);
    if job > 0 {
        classic::delete_job(job);
    }
}

/// The paper and margins the print dialog last laid out for, which Export
/// as PDF uses too (G1: the paper last chosen in this session).
static LAST_GEOM: Mutex<Option<Geom>> = Mutex::new(None);

/// The job of a modern dialog that could not be shown, kept for
/// [`retry_classic`] on the UI thread.
static RETRY: Mutex<Option<Arc<Doc>>> = Mutex::new(None);

/// Clears [`MAKING`] when dropped.
struct Making;

impl Making {
    fn start() -> Self {
        MAKING.store(true, Ordering::Release);
        Self
    }
}

impl Drop for Making {
    fn drop(&mut self) {
        MAKING.store(false, Ordering::Release);
    }
}

/// What the page source draws from, shared by the dialog's threads.
struct Doc {
    state: Mutex<State>,
    options: Mutex<PrintOptions>,
    text: Text,
    gpu: Mutex<Option<Gpu>>,
    preview: Mutex<Option<Preview>>,
    /// The editor window's DPI, for the preview's pixels.
    dpi: f32,
    title: String,
    labels: [String; 3],
    /// The "Text to print" label and items, when there is a selection.
    range: Option<[String; 3]>,
    /// Print only the selection (its lines keep their numbers).
    selection: Mutex<bool>,
    /// The Markdown choice's labels (#532), for a Markdown document.
    markdown: Option<[String; 4]>,
    /// The drawn pages' fonts, made at the first drawn page.
    faces: Mutex<Option<Arc<drawn::Faces>>>,
    font: PrintFont,
    done: Mutex<Option<Finish>>,
    registration: Mutex<Option<Registration>>,
    /// The modern dialog's state (for its late events).
    phase: Arc<Phase>,
}

struct State {
    source: Box<dyn PrintSource>,
    geom: Geom,
    pages: usize,
    laid_out: Option<LayoutKey>,
    /// A drawn layout's key instead (#532).
    drawn: Option<DrawnKey>,
}

impl State {
    /// Lays the source out for `geom`, the font's metrics `m` and
    /// `options` (the same inputs reuse the last layout): drawn pages when
    /// the options ask for the preview and the source has them (a
    /// selection does not apply to them), else rows. Returns the pages.
    fn lay_out(
        &mut self,
        geom: Geom,
        m: &Metrics,
        options: PrintOptions,
        selection: bool,
    ) -> usize {
        self.geom = geom;
        if options.preview {
            let (w, h) = text_area(&geom, m, options.header_footer).1;
            let key = (w.to_bits(), h.to_bits(), options.syntax_colors);
            if self.drawn == Some(key) {
                return self.pages;
            }
            if let Some(pages) = self.source.lay_out_drawn(w, h, options) {
                self.pages = pages.max(1);
                self.drawn = Some(key);
                self.laid_out = None;
                return self.pages;
            }
        }
        let (cols, rows) = grid(&geom, m, options.header_footer);
        let key = (cols, rows, options.line_numbers, selection);
        if self.laid_out != Some(key) || self.drawn.is_some() {
            self.pages = self.source.layout(cols, rows, options, selection).max(1);
            self.laid_out = Some(key);
            self.drawn = None;
        }
        self.pages
    }
}

/// A drawn page's text area (#532): its top-left corner on the paper in
/// DIPs (below the header), and its size in points as the source lays
/// pages out.
fn text_area(g: &Geom, m: &Metrics, header_footer: bool) -> ((f32, f32), (f64, f64)) {
    let (top, decor) = if header_footer {
        ((DECOR_ROWS / 2) as f32 * m.line, DECOR_ROWS as f32 * m.line)
    } else {
        (0.0, 0.0)
    };
    let pt = |dips: f32| f64::from(dips / drawn::DIP_PER_PT);
    (
        (g.left, g.top + top),
        (pt(g.width), pt((g.height - decor).max(m.line))),
    )
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

impl Doc {
    fn new(job: Job, text: Text, dpi: f32, done: Finish) -> Self {
        let geom = Geom::default_paper();
        Self {
            state: Mutex::new(State {
                source: job.source,
                geom,
                pages: job.prelaid.as_ref().map_or(1, |p| p.pages),
                laid_out: job
                    .prelaid
                    .as_ref()
                    .filter(|p| p.drawn.is_none())
                    .map(|p| p.key),
                drawn: job.prelaid.as_ref().and_then(|p| p.drawn),
            }),
            options: Mutex::new(job.options),
            text,
            gpu: Mutex::new(None),
            preview: Mutex::new(None),
            dpi,
            title: job.labels.job,
            labels: job.labels.options,
            range: job.has_selection.then_some(job.labels.range),
            selection: Mutex::new(false),
            markdown: job.markdown.then_some(job.labels.markdown),
            faces: Mutex::new(None),
            font: job.font,
            done: Mutex::new(Some(done)),
            registration: Mutex::new(None),
            phase: Arc::default(),
        }
    }

    /// Lays the document out for `geom` and the current options (the same
    /// inputs reuse the last layout); returns the number of pages.
    fn paginate(&self, geom: Geom) -> usize {
        let options = *lock(&self.options);
        let selection = *lock(&self.selection);
        lock(&self.state).lay_out(geom, &self.text.m, options, selection)
    }

    /// The drawn pages' fonts (#532), made the first time.
    fn faces(&self, s: &State) -> Arc<drawn::Faces> {
        lock(&self.faces)
            .get_or_insert_with(|| {
                Arc::new(drawn::Faces::new(
                    self.text.factory.clone(),
                    s.source.fonts(),
                ))
            })
            .clone()
    }

    /// Forgets the devices when Direct2D says they must be made again (a
    /// lost device), so the next page makes new ones.
    fn check<T>(&self, r: windows::core::Result<T>) -> windows::core::Result<T> {
        if matches!(&r, Err(e) if e.code() == D2DERR_RECREATE_TARGET) {
            lock(&self.gpu).take();
        }
        r
    }

    fn gpu(&self) -> windows::core::Result<Gpu> {
        let mut g = lock(&self.gpu);
        if let Some(g) = g.as_ref() {
            return Ok(g.clone());
        }
        let made = Gpu::new()?;
        *g = Some(made.clone());
        Ok(made)
    }

    /// Draws page `page` (0-based) in paper DIPs on `ctx` (between
    /// `BeginDraw` and `EndDraw`).
    fn draw(
        &self,
        ctx: &ID2D1DeviceContext,
        page: usize,
        images: &mut drawn::Images,
    ) -> windows::core::Result<()> {
        let options = *lock(&self.options);
        let s = lock(&self.state);
        let page = page.min(s.pages.saturating_sub(1));
        let g = s.geom;
        let m = self.text.m;
        let mut brushes: HashMap<[u8; 3], ID2D1SolidColorBrush> = HashMap::new();
        let mut brush = |rgb: [u8; 3]| -> windows::core::Result<ID2D1SolidColorBrush> {
            if let Some(b) = brushes.get(&rgb) {
                return Ok(b.clone());
            }
            let c = |v: u8| f32::from(v) / 255.0;
            let colour = D2D1_COLOR_F {
                r: c(rgb[0]),
                g: c(rgb[1]),
                b: c(rgb[2]),
                a: 1.0,
            };
            // SAFETY: a valid colour; no brush properties.
            #[allow(unsafe_code)]
            let b = unsafe { ctx.CreateSolidColorBrush(&colour, None)? };
            brushes.insert(rgb, b.clone());
            Ok(b)
        };
        // White paper whatever the editor's theme is.
        let paper = D2D_RECT_F {
            left: 0.0,
            top: 0.0,
            right: g.paper.0,
            bottom: g.paper.1,
        };
        let white = brush([0xff, 0xff, 0xff])?;
        // SAFETY: a valid rectangle and brush.
        #[allow(unsafe_code)]
        unsafe {
            ctx.FillRectangle(&paper, &white);
        }
        let mut text_at = |text: &str, rgb: [u8; 3], x: f32, y: f32| -> windows::core::Result<()> {
            if text.is_empty() {
                return Ok(());
            }
            let wide: Vec<u16> = text.encode_utf16().collect();
            let b = brush(rgb)?;
            // SAFETY: a live UTF-16 buffer, a valid format and brush; the
            // layout is used on this thread only.
            #[allow(unsafe_code)]
            unsafe {
                let layout = self.text.factory.CreateTextLayout(
                    &wide,
                    &self.text.format,
                    100_000.0,
                    m.line,
                )?;
                // A wide cell whose glyph is wider than its two columns
                // is drawn smaller, on the same baseline (#668).
                let fit = wide_fit(text, m.advance, |_| {
                    let mut tm = DWRITE_TEXT_METRICS::default();
                    match layout.GetMetrics(&mut tm) {
                        Ok(()) => tm.widthIncludingTrailingWhitespace,
                        Err(_) => 0.0,
                    }
                });
                let mut old = Matrix3x2::default();
                if let Some(k) = fit {
                    ctx.GetTransform(&mut old);
                    let at = Vector2 {
                        X: x,
                        Y: y + m.baseline,
                    };
                    ctx.SetTransform(&(Matrix3x2::scale_around(k, k, at) * old));
                }
                ctx.DrawTextLayout(
                    Vector2 { X: x, Y: y },
                    &layout,
                    &b,
                    D2D1_DRAW_TEXT_OPTIONS_NONE,
                );
                if fit.is_some() {
                    ctx.SetTransform(&old);
                }
            }
            Ok(())
        };
        let mut first_row = 0;
        if options.header_footer {
            let d = s.source.decor(page, s.pages);
            text_at(&d.left, DECOR_RGB, g.left, g.top)?;
            let rw = self.text.width(&d.right);
            text_at(&d.right, DECOR_RGB, g.left + g.width - rw, g.top)?;
            let fw = self.text.width(&d.footer);
            let y = g.top + g.height - m.line;
            text_at(&d.footer, DECOR_RGB, g.left + (g.width - fw) / 2.0, y)?;
            first_row = DECOR_ROWS / 2;
        }
        if s.drawn.is_some() {
            let (origin, (w, h)) = text_area(&g, &m, options.header_footer);
            let items = s.source.items(page);
            let faces = self.faces(&s);
            return drawn::draw_d2d(ctx, &items, &faces, images, origin, (w as f32, h as f32));
        }
        for (i, row) in s.source.rows(page, options).iter().enumerate() {
            let y = g.top + (i + first_row) as f32 * m.line;
            for run in row {
                let x = g.left + run.col as f32 * m.advance;
                text_at(&run.text, run.rgb, x, y)?;
            }
        }
        Ok(())
    }

    /// Sends `pages` (0-based) to `target` as vector pages.
    fn make_document(
        &self,
        target: &IPrintDocumentPackageTarget,
        pages: &[usize],
    ) -> windows::core::Result<()> {
        let _making = Making::start();
        let r = self.make_document_pages(target, pages);
        self.check(r)
    }

    fn make_document_pages(
        &self,
        target: &IPrintDocumentPackageTarget,
        pages: &[usize],
    ) -> windows::core::Result<()> {
        let gpu = self.gpu()?;
        let paper = lock(&self.state).geom.paper;
        let props = D2D1_PRINT_CONTROL_PROPERTIES {
            fontSubset: D2D1_PRINT_FONT_SUBSET_MODE_DEFAULT,
            rasterDPI: 150.0,
            colorSpace: D2D1_COLOR_SPACE_SRGB,
        };
        // SAFETY: COM calls on valid objects; every command list is closed
        // before it is added, and the print control is closed at the end.
        #[allow(unsafe_code)]
        unsafe {
            let wic: IWICImagingFactory =
                CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
            let control = gpu.d2d.CreatePrintControl(&wic, target, Some(&props))?;
            let ctx = gpu
                .d2d
                .CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE)?;
            // One bitmap per image for the whole document (#714 review).
            let mut images = drawn::Images::new();
            for &page in pages {
                if CANCEL.load(Ordering::Acquire) {
                    return Err(windows::Win32::Foundation::E_ABORT.into());
                }
                let list = ctx.CreateCommandList()?;
                ctx.SetTarget(&list);
                ctx.BeginDraw();
                let drawn = self.draw(&ctx, page, &mut images);
                ctx.EndDraw(None, None)?;
                drawn?;
                list.Close()?;
                let size = D2D_SIZE_F {
                    width: paper.0,
                    height: paper.1,
                };
                control.AddPage(&list, size, None, None, None)?;
            }
            control.Close()
        }
    }

    /// Draws preview page `page` (1-based) at `width` × `height` DIPs.
    fn make_preview_page(&self, page: u32, width: f32, height: f32) -> windows::core::Result<()> {
        let r = self.preview_page(page, width, height);
        self.check(r)
    }

    fn preview_page(&self, page: u32, width: f32, height: f32) -> windows::core::Result<()> {
        let gpu = self.gpu()?;
        let paper = lock(&self.state).geom.paper;
        let px = |v: f32| (v * self.dpi / 96.0).ceil().max(1.0) as u32;
        let (w, h) = (px(width), px(height));
        // Paper DIPs onto the bitmap's pixels.
        let dpi = 96.0 * w as f32 / paper.0.max(1.0);
        let desc = D3D11_TEXTURE2D_DESC {
            Width: w,
            Height: h,
            MipLevels: 1,
            ArraySize: 1,
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            Usage: D3D11_USAGE_DEFAULT,
            BindFlags: (D3D11_BIND_RENDER_TARGET.0 | D3D11_BIND_SHADER_RESOURCE.0) as u32,
            CPUAccessFlags: 0,
            MiscFlags: 0,
        };
        let props = D2D1_BITMAP_PROPERTIES1 {
            pixelFormat: D2D1_PIXEL_FORMAT {
                format: DXGI_FORMAT_B8G8R8A8_UNORM,
                alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
            },
            dpiX: dpi,
            dpiY: dpi,
            bitmapOptions: D2D1_BITMAP_OPTIONS_TARGET | D2D1_BITMAP_OPTIONS_CANNOT_DRAW,
            colorContext: std::mem::ManuallyDrop::new(None),
        };
        // SAFETY: COM calls on valid objects with live descriptions; the
        // texture is written on success.
        #[allow(unsafe_code)]
        unsafe {
            let mut texture = None;
            gpu.d3d.CreateTexture2D(&desc, None, Some(&mut texture))?;
            let texture = texture
                .ok_or_else(|| windows::core::Error::from(windows::Win32::Foundation::E_FAIL))?;
            let surface: IDXGISurface = texture.cast()?;
            let ctx = gpu
                .d2d
                .CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE)?;
            let bitmap = ctx.CreateBitmapFromDxgiSurface(&surface, Some(&props))?;
            ctx.SetTarget(&bitmap);
            ctx.SetDpi(dpi, dpi);
            ctx.BeginDraw();
            let drawn = self.draw(&ctx, page.max(1) as usize - 1, &mut drawn::Images::new());
            ctx.EndDraw(None, None)?;
            drawn?;
            if let Some(p) = lock(&self.preview).as_ref() {
                // The preview reads the surface through Direct3D, outside
                // Direct2D's own lock.
                gpu.lock.Enter();
                let drawn = p.0.DrawPage(page, &surface, self.dpi, self.dpi);
                gpu.lock.Leave();
                drawn?;
            }
        }
        Ok(())
    }

    /// Ends the job from an event of the modern dialog, unless the job has
    /// gone to the classic dialog since.
    fn finish_modern(self: &Arc<Self>, end: End) {
        if self.phase.modern_counts() {
            self.finish(end);
        }
    }

    /// Ends the job once: frees the print guard and tells the caller.
    /// [`End::RetryClassic`] keeps the job for [`retry_classic`].
    fn finish(self: &Arc<Self>, end: End) {
        let Some(done) = lock(&self.done).take() else {
            return;
        };
        lock(&self.preview).take();
        lock(&self.registration).take();
        if end == End::RetryClassic {
            *lock(&RETRY) = Some(self.clone());
        }
        let pages = lock(&self.state).pages;
        let options = *lock(&self.options);
        BUSY.store(false, Ordering::Release);
        done(Outcome {
            end,
            pages,
            options,
        });
    }
}

/// Glyphs as DirectWrite shapes a cell, for GDI to draw by index (#668):
/// GDI's own text output draws a ZWJ sequence such as 👨‍👩‍👧 as its
/// separate people. A module of its own: the `#[implement]` macro's
/// generated COM glue is unsafe code, allowed only here.
#[allow(unsafe_code)]
mod shaped {
    use std::sync::{Arc, Mutex};

    use windows::Win32::Graphics::DirectWrite::{
        DWRITE_GLYPH_RUN, DWRITE_GLYPH_RUN_DESCRIPTION, DWRITE_MATRIX, DWRITE_MEASURING_MODE,
        DWRITE_STRIKETHROUGH, DWRITE_UNDERLINE, IDWriteFontFace3, IDWriteGdiInterop,
        IDWriteInlineObject, IDWritePixelSnapping_Impl, IDWriteTextLayout, IDWriteTextRenderer,
        IDWriteTextRenderer_Impl,
    };
    use windows::Win32::Graphics::Gdi::LOGFONTW;
    use windows::core::{BOOL, IUnknown, Interface, Ref, Result, implement};

    use super::{first_string, lock};

    /// One run of glyphs in one font: the font (as GDI describes
    /// DirectWrite's face, and its family name), its size and the glyphs'
    /// indices and advances (DIPs), from `x` DIPs into the cell.
    pub(super) struct Run {
        pub(super) logfont: Option<LOGFONTW>,
        pub(super) family: String,
        pub(super) em: f32,
        pub(super) x: f32,
        pub(super) indices: Vec<u16>,
        pub(super) advances: Vec<f32>,
        /// Each glyph's offset from its pen position: along the run and
        /// up from the baseline (DIPs).
        pub(super) offsets: Vec<(f32, f32)>,
        /// DirectWrite's face, for the glyphs' outlines (#532: bold).
        pub(super) face: windows::Win32::Graphics::DirectWrite::IDWriteFontFace,
    }

    #[implement(IDWriteTextRenderer)]
    struct Collect(Arc<Mutex<Vec<Run>>>, IDWriteGdiInterop);

    /// The runs `layout` draws, in order, but any whose font has no
    /// family name (GDI could not pick it).
    pub(super) fn runs(layout: &IDWriteTextLayout, interop: IDWriteGdiInterop) -> Result<Vec<Run>> {
        let runs: Arc<Mutex<Vec<Run>>> = Arc::default();
        let renderer: IDWriteTextRenderer = Collect(runs.clone(), interop).into();
        // SAFETY: a valid layout and renderer, on this thread.
        unsafe { layout.Draw(None, &renderer, 0.0, 0.0)? };
        drop(renderer);
        Ok(std::mem::take(&mut *lock(&runs)))
    }

    impl IDWritePixelSnapping_Impl for Collect_Impl {
        fn IsPixelSnappingDisabled(&self, _: *const core::ffi::c_void) -> Result<BOOL> {
            Ok(true.into())
        }

        fn GetCurrentTransform(
            &self,
            _: *const core::ffi::c_void,
            transform: *mut DWRITE_MATRIX,
        ) -> Result<()> {
            // SAFETY: DirectWrite passes a valid out-pointer.
            unsafe {
                *transform = DWRITE_MATRIX {
                    m11: 1.0,
                    m22: 1.0,
                    ..Default::default()
                };
            }
            Ok(())
        }

        fn GetPixelsPerDip(&self, _: *const core::ffi::c_void) -> Result<f32> {
            Ok(1.0)
        }
    }

    impl IDWriteTextRenderer_Impl for Collect_Impl {
        fn DrawGlyphRun(
            &self,
            _: *const core::ffi::c_void,
            x: f32,
            _: f32,
            _: DWRITE_MEASURING_MODE,
            run: *const DWRITE_GLYPH_RUN,
            _: *const DWRITE_GLYPH_RUN_DESCRIPTION,
            _: Ref<IUnknown>,
        ) -> Result<()> {
            // SAFETY: DirectWrite passes a valid run whose arrays hold
            // `glyphCount` entries for the length of this call.
            unsafe {
                let run = &*run;
                let n = run.glyphCount as usize;
                let Some(face) = run.fontFace.as_ref() else {
                    return Ok(());
                };
                let family = face
                    .cast::<IDWriteFontFace3>()
                    .ok()
                    .and_then(|f| f.GetFamilyNames().ok())
                    .and_then(|names| first_string(&names));
                let Some(family) = family else {
                    return Ok(());
                };
                if n == 0 || run.glyphIndices.is_null() || run.glyphAdvances.is_null() {
                    return Ok(());
                }
                let offsets = if run.glyphOffsets.is_null() {
                    vec![(0.0, 0.0); n]
                } else {
                    std::slice::from_raw_parts(run.glyphOffsets, n)
                        .iter()
                        .map(|o| (o.advanceOffset, o.ascenderOffset))
                        .collect()
                };
                // GDI's description of this very face; the family name is
                // the fallback.
                let mut logfont = LOGFONTW::default();
                let logfont = self
                    .1
                    .ConvertFontFaceToLOGFONT(face, &mut logfont)
                    .is_ok()
                    .then_some(logfont);
                lock(&self.0).push(Run {
                    logfont,
                    family,
                    em: run.fontEmSize,
                    x,
                    indices: std::slice::from_raw_parts(run.glyphIndices, n).to_vec(),
                    advances: std::slice::from_raw_parts(run.glyphAdvances, n).to_vec(),
                    offsets,
                    face: face.clone(),
                });
            }
            Ok(())
        }

        fn DrawUnderline(
            &self,
            _: *const core::ffi::c_void,
            _: f32,
            _: f32,
            _: *const DWRITE_UNDERLINE,
            _: Ref<IUnknown>,
        ) -> Result<()> {
            Ok(())
        }

        fn DrawStrikethrough(
            &self,
            _: *const core::ffi::c_void,
            _: f32,
            _: f32,
            _: *const DWRITE_STRIKETHROUGH,
            _: Ref<IUnknown>,
        ) -> Result<()> {
            Ok(())
        }

        fn DrawInlineObject(
            &self,
            _: *const core::ffi::c_void,
            _: f32,
            _: f32,
            _: Ref<IDWriteInlineObject>,
            _: BOOL,
            _: BOOL,
            _: Ref<IUnknown>,
        ) -> Result<()> {
            Ok(())
        }
    }
}

/// The COM object the print dialog draws from. A module of its own: the
/// `#[implement]` macro's generated COM glue (vtables, `QueryInterface`)
/// is unsafe code, allowed only here.
#[allow(unsafe_code)]
mod source {
    use std::sync::Arc;

    use windows::Graphics::Printing::{
        IPrintDocumentSource, IPrintDocumentSource_Impl, PrintTaskOptions,
    };
    use windows::Win32::Graphics::Printing::{FinalPageCount, IPrintPreviewDxgiPackageTarget};
    use windows::Win32::Storage::Xps::Printing::IPrintDocumentPackageTarget;
    use windows::Win32::System::WinRT::Printing::{
        IPrintDocumentPageSource, IPrintDocumentPageSource_Impl, IPrintPreviewPageCollection,
        IPrintPreviewPageCollection_Impl,
    };
    use windows::core::{IInspectable, Interface, Ref, implement};
    use windows_core::IUnknownImpl;

    use super::{
        Doc, Geom, ID_PREVIEWPACKAGETARGET_DXGI, JOB_PAGE_APPLICATION_DEFINED, LAST_GEOM, Preview,
        chosen_pages, lock,
    };

    /// The page source the print dialog draws from.
    #[implement(
        IPrintDocumentSource,
        IPrintDocumentPageSource,
        IPrintPreviewPageCollection
    )]
    pub(super) struct PageSource {
        pub(super) doc: Arc<Doc>,
    }

    impl IPrintDocumentSource_Impl for PageSource_Impl {}

    impl IPrintDocumentPageSource_Impl for PageSource_Impl {
        fn GetPreviewPageCollection(
            &self,
            target: Ref<IPrintDocumentPackageTarget>,
        ) -> windows::core::Result<IPrintPreviewPageCollection> {
            let target = target.ok()?;
            // SAFETY: a valid target; the GUID is the DXGI preview's type.
            #[allow(unsafe_code)]
            let preview: IPrintPreviewDxgiPackageTarget =
                unsafe { target.GetPackageTarget(&ID_PREVIEWPACKAGETARGET_DXGI)? };
            *lock(&self.doc.preview) = Some(Preview(preview));
            Ok(self.to_interface())
        }

        fn MakeDocument(
            &self,
            options: Ref<IInspectable>,
            target: Ref<IPrintDocumentPackageTarget>,
        ) -> windows::core::Result<()> {
            let options: PrintTaskOptions = options.ok()?.cast()?;
            let geom = Geom::of(&options.GetPageDescription(1)?);
            let pages = self.doc.paginate(geom);
            let chosen = chosen_pages(&options, pages);
            self.doc.make_document(target.ok()?, &chosen)?;
            // Export as PDF uses the paper of the last job that printed.
            *lock(&LAST_GEOM) = Some(geom);
            Ok(())
        }
    }

    impl IPrintPreviewPageCollection_Impl for PageSource_Impl {
        fn Paginate(&self, current: u32, options: Ref<IInspectable>) -> windows::core::Result<()> {
            let options: PrintTaskOptions = options.ok()?.cast()?;
            let page = if current == JOB_PAGE_APPLICATION_DEFINED {
                1
            } else {
                current.max(1)
            };
            let pages = self
                .doc
                .paginate(Geom::of(&options.GetPageDescription(page)?));
            if let Some(p) = lock(&self.doc.preview).as_ref() {
                // SAFETY: a valid preview target.
                #[allow(unsafe_code)]
                unsafe {
                    p.0.SetJobPageCount(FinalPageCount, u32::try_from(pages).unwrap_or(u32::MAX))?;
                }
            }
            Ok(())
        }

        fn MakePage(&self, desired: u32, width: f32, height: f32) -> windows::core::Result<()> {
            let page = if desired == JOB_PAGE_APPLICATION_DEFINED {
                1
            } else {
                desired
            };
            self.doc.make_preview_page(page, width, height)
        }
    }
}

/// The pages (0-based) the dialog's "Pages" option chose: all of them, or
/// the custom ranges, in order and within the document.
fn chosen_pages(options: &PrintTaskOptions, pages: usize) -> Vec<usize> {
    let ranges: Vec<(i32, i32)> = options
        .CustomPageRanges()
        .ok()
        .map(|v| {
            (0..v.Size().unwrap_or(0))
                .filter_map(|i| v.GetAt(i).ok())
                .filter_map(|r| Some((r.FirstPageNumber().ok()?, r.LastPageNumber().ok()?)))
                .collect()
        })
        .unwrap_or_default();
    pages_in(&ranges, pages)
}

/// Pages (0-based) for 1-based inclusive `ranges`, only those within the
/// document; all pages when there are no ranges.
pub(super) fn pages_in(ranges: &[(i32, i32)], pages: usize) -> Vec<usize> {
    if ranges.is_empty() {
        return (0..pages).collect();
    }
    let mut out = Vec::new();
    for &(first, last) in ranges {
        let first = usize::try_from(first.max(1)).unwrap_or(1);
        let last = usize::try_from(last.max(0)).unwrap_or(0).min(pages);
        out.extend((first..=last).map(|p| p - 1));
    }
    out
}

/// Whether this process runs elevated (as administrator).
fn elevated() -> bool {
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
    use windows_sys::Win32::Security::{
        GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation,
    };
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
    let mut token: HANDLE = std::ptr::null_mut();
    let mut e = TOKEN_ELEVATION { TokenIsElevated: 0 };
    let mut len = 0u32;
    // SAFETY: the process's own token, queried into a plain struct of the
    // size passed, and closed afterwards.
    #[allow(unsafe_code)]
    unsafe {
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
            return false;
        }
        let ok = GetTokenInformation(
            token,
            TokenElevation,
            (&raw mut e).cast(),
            std::mem::size_of::<TOKEN_ELEVATION>() as u32,
            &mut len,
        );
        CloseHandle(token);
        ok != 0 && e.TokenIsElevated != 0
    }
}

fn window_dpi(hwnd: HWND) -> f32 {
    use windows_sys::Win32::UI::HiDpi::GetDpiForWindow;
    // SAFETY: a window handle (0 for one that is gone).
    #[allow(unsafe_code)]
    let dpi = unsafe { GetDpiForWindow(hwnd.0) };
    if dpi == 0 { 96.0 } else { dpi as f32 }
}

pub(super) fn print(job: Job, to: Destination, done: Finish) -> Result<(), PrintError> {
    if BUSY.swap(true, Ordering::AcqRel) {
        return Err(PrintError::Busy);
    }
    // A job kept for a classic retry that never came is dropped.
    lock(&RETRY).take();
    CANCEL.store(false, Ordering::Release);
    let result = match to {
        Destination::Dialog => dialog(job, done),
        Destination::File { path, letter, .. } => {
            let geom = Geom::new(if letter { LETTER } else { A4 }, None);
            to_pdf(job, path, geom, false, done, false)
        }
        Destination::Export {
            path,
            selection_only,
        } => {
            let geom = lock(&LAST_GEOM).unwrap_or_else(Geom::default_paper);
            to_pdf(job, path, geom, selection_only, done, true)
        }
    };
    if result.is_err() {
        BUSY.store(false, Ordering::Release);
    }
    result
}

/// The font the preparing thread made, else a new one.
fn text_of(job: &mut Job) -> Result<Text, PrintError> {
    match job.prelaid.as_mut().and_then(|p| p.text.take()) {
        Some(t) => Ok(t),
        None => Text::new(&job.font).map_err(|_| PrintError::Unavailable),
    }
}

/// The modern print dialog, else the classic one.
fn dialog(mut job: Job, done: Finish) -> Result<(), PrintError> {
    let hwnd = job
        .window
        .hwnd()
        .map(|h| HWND(h as *mut std::ffi::c_void))
        .ok_or(PrintError::Unavailable)?;
    let text = text_of(&mut job)?;
    let doc = Arc::new(Doc::new(job, text, window_dpi(hwnd), done));
    // The modern dialog runs in its own, less privileged process, which
    // cannot call back into an elevated Text³ ("Run as administrator"):
    // there it fails only after a long time-out, so the classic dialog
    // is used at once.
    if std::env::var_os("TEXT3_PRINT_CLASSIC").is_none()
        && !elevated()
        && modern(&doc, hwnd).is_ok()
    {
        return Ok(());
    }
    classic::print(doc, hwnd);
    Ok(())
}

pub(super) fn retry_classic(window: crate::NativeWindow, done: Finish) -> Result<(), PrintError> {
    let hwnd = window
        .hwnd()
        .map(|h| HWND(h as *mut std::ffi::c_void))
        .ok_or(PrintError::Unavailable)?;
    let doc = lock(&RETRY).take().ok_or(PrintError::Unavailable)?;
    if BUSY.swap(true, Ordering::AcqRel) {
        *lock(&RETRY) = Some(doc);
        return Err(PrintError::Busy);
    }
    doc.phase.retry();
    *lock(&doc.done) = Some(done);
    classic::print(doc, hwnd);
    Ok(())
}

/// Shows the modern print dialog for `hwnd`; the task's events end the
/// job. An error means the dialog did not open.
fn modern(doc: &Arc<Doc>, hwnd: HWND) -> windows::core::Result<()> {
    let interop = windows::core::factory::<PrintManager, IPrintManagerInterop>()?;
    // SAFETY: the editor's window, on its own thread.
    #[allow(unsafe_code)]
    let manager: PrintManager = unsafe { interop.GetForWindow(hwnd)? };
    let handler = {
        let doc = doc.clone();
        TypedEventHandler::<PrintManager, PrintTaskRequestedEventArgs>::new(move |_, args| {
            // One task per dialog (the registration goes when the job
            // ends); none after the watchdog gave the job to the classic
            // dialog.
            if !doc.phase.request() {
                return Ok(());
            }
            let made = create_task(&doc, args.ok()?);
            if made.is_err() {
                doc.finish_modern(End::Failed);
            }
            made
        })
    };
    let token = manager.PrintTaskRequested(&handler)?;
    *lock(&doc.registration) = Some(Registration(manager, token));
    // SAFETY: the editor's window, on its own thread.
    #[allow(unsafe_code)]
    let shown: windows::core::Result<IAsyncOperation<bool>> =
        unsafe { interop.ShowPrintUIForWindowAsync(hwnd) };
    let op = match shown {
        Ok(op) => op,
        Err(e) => {
            lock(&doc.registration).take();
            return Err(e);
        }
    };
    // When the dialog could not be shown and asked for no task, nothing
    // else ends the job: the caller retries with the classic dialog on its
    // UI thread. Shown, or asked for a task, the task's events end it.
    let ended = doc.clone();
    op.SetCompleted(&AsyncOperationCompletedHandler::new(move |op, status| {
        let shown = status == AsyncStatus::Completed
            && op.ok().and_then(|o| o.GetResults()).unwrap_or(false);
        if let Some(end) = ended.phase.after_show(shown) {
            ended.finish_modern(end);
        }
        Ok(())
    }))?;
    // A broker that never asks for the task: the classic dialog after
    // WATCHDOG instead of a minute of nothing.
    let late = doc.clone();
    // Without the watchdog thread the show call's result still ends it.
    let _ = watchdog(doc.phase.clone(), WATCHDOG, move || {
        let _ = op.Cancel();
        late.finish(End::RetryClassic);
    });
    Ok(())
}

/// How long the modern dialog may take to ask for its print task.
const WATCHDOG: std::time::Duration = std::time::Duration::from_secs(10);

/// Where a modern dialog is: asked for its task, given up on by the
/// watchdog, or handed to the classic dialog. Events of the modern dialog
/// that come after it was given up on are ignored, so they cannot end the
/// classic retry's job.
#[derive(Debug, Default)]
pub(super) struct Phase {
    requested: AtomicBool,
    timed_out: AtomicBool,
    retried: AtomicBool,
}

impl Phase {
    /// The dialog asks for its task: true the first time, unless the
    /// watchdog has already given the job to the classic dialog.
    pub(super) fn request(&self) -> bool {
        !self.requested.swap(true, Ordering::AcqRel)
    }

    /// The watchdog's turn: true when no task was asked for (the job then
    /// goes to the classic dialog, and a late request is ignored).
    pub(super) fn time_out(&self) -> bool {
        if self.requested.swap(true, Ordering::AcqRel) {
            return false;
        }
        self.timed_out.store(true, Ordering::Release);
        true
    }

    /// How the show call's result ends the job: never shown and no task
    /// asked for → the classic dialog; a task asked for but not shown →
    /// failed; shown → the task's own events end it. Nothing after the
    /// watchdog has given up on the dialog.
    pub(super) fn after_show(&self, shown: bool) -> Option<End> {
        if self.timed_out.load(Ordering::Acquire) {
            return None;
        }
        // Nothing can ask for a task once the job has gone.
        if !self.requested.swap(true, Ordering::AcqRel) {
            return Some(End::RetryClassic);
        }
        (!shown).then_some(End::Failed)
    }

    /// The job goes to the classic dialog: the modern dialog's events stop
    /// counting.
    pub(super) fn retry(&self) {
        self.retried.store(true, Ordering::Release);
    }

    /// Whether an event of the modern dialog may still end the job.
    pub(super) fn modern_counts(&self) -> bool {
        !self.retried.load(Ordering::Acquire) && !self.timed_out.load(Ordering::Acquire)
    }
}

/// After `wait`, calls `take_over` unless the dialog asked for its task.
pub(super) fn watchdog(
    phase: Arc<Phase>,
    wait: std::time::Duration,
    take_over: impl FnOnce() + Send + 'static,
) -> std::io::Result<std::thread::JoinHandle<()>> {
    std::thread::Builder::new()
        .name("text3-print-watchdog".into())
        .spawn(move || {
            std::thread::sleep(wait);
            if phase.time_out() {
                take_over();
            }
        })
}

/// The dialog's `PrintTaskRequested` registration on the window's print
/// manager, removed when dropped (when the job ends).
struct Registration(PrintManager, i64);

impl Drop for Registration {
    fn drop(&mut self) {
        let _ = self.0.RemovePrintTaskRequested(self.1);
    }
}

/// Creates the print task with Text³'s options and its source.
fn create_task(doc: &Arc<Doc>, args: &PrintTaskRequestedEventArgs) -> windows::core::Result<()> {
    let request = args.Request()?;
    let source_doc = doc.clone();
    let task = request.CreatePrintTask(
        &HSTRING::from(doc.title.as_str()),
        &PrintTaskSourceRequestedHandler::new(move |a| {
            let source: IPrintDocumentSource = source::PageSource {
                doc: source_doc.clone(),
            }
            .into();
            a.ok()?.SetSource(&source)
        }),
    )?;
    // Without the custom options the dialog still prints, with the options
    // as they were last left.
    let _ = add_options(doc, &task);
    let end = doc.clone();
    task.Completed(
        &TypedEventHandler::<PrintTask, PrintTaskCompletedEventArgs>::new(move |_, args| {
            let how = args.ok().and_then(|a| a.Completion());
            end.finish_modern(match how {
                Ok(PrintTaskCompletion::Submitted) => End::Printed,
                Ok(PrintTaskCompletion::Canceled | PrintTaskCompletion::Abandoned) => {
                    End::Cancelled
                }
                _ => End::Failed,
            });
            Ok(())
        }),
    )?;
    Ok(())
}

/// Shows the Pages choice, Text³'s three toggle options and, with a
/// selection, "Text to print" in the dialog. Each is added on its own, so
/// one that fails does not take the others with it.
fn add_options(doc: &Arc<Doc>, task: &PrintTask) -> windows::core::Result<()> {
    let options = task.Options()?;
    let details = PrintTaskOptionDetails::GetFromPrintTaskOptions(&options)?;
    let shown = details.DisplayedOptions()?;
    let _ = (|| -> windows::core::Result<()> {
        let pages = StandardPrintTaskOptions::CustomPageRanges()?;
        options.PageRangeOptions()?.SetAllowCustomSetOfPages(true)?;
        let mut index = 0;
        if !shown.IndexOf(&pages, &mut index)? {
            shown.Append(&pages)?;
        }
        Ok(())
    })();
    let current = *lock(&doc.options);
    // The Markdown choice first (#532): Source or Preview.
    if let Some([_, name, source, preview]) = &doc.markdown {
        let _ = (|| -> windows::core::Result<()> {
            let id = HSTRING::from(MARKDOWN_ID);
            let list = details.CreateItemListOption(&id, &HSTRING::from(name.as_str()))?;
            list.AddItem(
                &HSTRING::from(MARKDOWN_SOURCE),
                &HSTRING::from(source.as_str()),
            )?;
            list.AddItem(
                &HSTRING::from(MARKDOWN_PREVIEW),
                &HSTRING::from(preview.as_str()),
            )?;
            let chosen = if current.preview {
                MARKDOWN_PREVIEW
            } else {
                MARKDOWN_SOURCE
            };
            list.TrySetValue(&PropertyValue::CreateString(&HSTRING::from(chosen))?)?;
            shown.Append(&id)
        })();
    }
    for (i, id) in OPTION_IDS.iter().enumerate() {
        let _ = (|| -> windows::core::Result<()> {
            let id = HSTRING::from(*id);
            let toggle = details.CreateToggleOption(&id, &HSTRING::from(doc.labels[i].as_str()))?;
            toggle.TrySetValue(&PropertyValue::CreateBoolean(option_value(current, i))?)?;
            shown.Append(&id)
        })();
    }
    if let Some([label, all, selection]) = &doc.range {
        let _ = (|| -> windows::core::Result<()> {
            let id = HSTRING::from(RANGE_ID);
            let list = details.CreateItemListOption(&id, &HSTRING::from(label.as_str()))?;
            list.AddItem(&HSTRING::from(RANGE_ALL), &HSTRING::from(all.as_str()))?;
            list.AddItem(
                &HSTRING::from(RANGE_SELECTION),
                &HSTRING::from(selection.as_str()),
            )?;
            list.TrySetValue(&PropertyValue::CreateString(&HSTRING::from(RANGE_ALL))?)?;
            shown.Append(&id)
        })();
    }
    let changed = doc.clone();
    details.OptionChanged(&TypedEventHandler::<
        PrintTaskOptionDetails,
        PrintTaskOptionChangedEventArgs,
    >::new(move |sender, args| {
        let _ = option_changed(&changed, sender.ok(), args.ok());
        Ok(())
    }))?;
    Ok(())
}

/// Keeps a toggled Text³ option and redraws the preview (the print system
/// paginates again first).
fn option_changed(
    doc: &Doc,
    details: windows::core::Result<&PrintTaskOptionDetails>,
    args: windows::core::Result<&PrintTaskOptionChangedEventArgs>,
) -> windows::core::Result<()> {
    let id = args?.OptionId()?.cast::<IReference<HSTRING>>()?.Value()?;
    let id = id.to_string();
    let details = details?;
    let value = || -> windows::core::Result<IInspectable> {
        details
            .Options()?
            .Lookup(&HSTRING::from(id.as_str()))?
            .Value()
    };
    if id == RANGE_ID {
        let item = value()?.cast::<IReference<HSTRING>>()?.Value()?.to_string();
        if let Some(only) = selection_only(&item) {
            *lock(&doc.selection) = only;
        }
    } else if id == MARKDOWN_ID {
        let item = value()?.cast::<IReference<HSTRING>>()?.Value()?.to_string();
        lock(&doc.options).preview = item == MARKDOWN_PREVIEW;
    } else if OPTION_IDS.contains(&id.as_str()) {
        let on = value()?.cast::<IReference<bool>>()?.Value()?;
        set_option(&mut lock(&doc.options), &id, on);
    } else {
        return Ok(());
    }
    if let Some(p) = lock(&doc.preview).as_ref() {
        // SAFETY: a valid preview target.
        #[allow(unsafe_code)]
        unsafe {
            p.0.InvalidatePreview()?;
        }
    }
    Ok(())
}

/// Straight into a PDF through the "Microsoft Print to PDF" printer with
/// the same Direct2D pages, no dialog (tests): the job is handed to the
/// spooler, which writes the file a moment later.
/// Writes the job as a PDF at `path` through the "Microsoft Print to PDF"
/// printer, on a thread of its own with `background` (Export as PDF), else
/// here (tests). The pages go through GDI with the file as the job's
/// output, so the spooler writes the PDF itself (#612): the Direct2D/XPS
/// route hands the output over through `XpsPrint`, which stopped copying a
/// big job (24,576 pages) at a MiB boundary, twice, and took 2.7 times as
/// long. `done` runs once the job has left the queue and the file ends in
/// `%%EOF`.
fn to_pdf(
    mut job: Job,
    path: std::path::PathBuf,
    geom: Geom,
    selection_only: bool,
    done: Finish,
    background: bool,
) -> Result<(), PrintError> {
    if !has_pdf_printer() {
        return Err(PrintError::NoPdfPrinter);
    }
    // A folder that cannot be written fails here, with its reason. An
    // existing (hidden, #613) partial file is emptied in place: Windows
    // refuses to re-create a hidden file.
    let opened = if path.exists() {
        std::fs::OpenOptions::new()
            .write(true)
            .truncate(true)
            .open(&path)
    } else {
        std::fs::File::create(&path)
    };
    opened.map_err(|e| PrintError::Io(e.kind()))?;
    let text = text_of(&mut job)?;
    let doc = Arc::new(Doc::new(job, text, 96.0, done));
    *lock(&doc.selection) = selection_only;
    let run = move || {
        let end = if background {
            // Export as PDF: GDI into the file (#612).
            classic::export_into(&doc, &path, geom.paper)
        } else {
            // Tests (`Destination::File`): the print dialog's Direct2D
            // pages, end to end through XpsPrint.
            // SAFETY: joins this thread's COM apartment (or finds it
            // joined), and leaves it again below when it joined here.
            #[allow(unsafe_code)]
            let joined = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok();
            let end = write_pdf(&doc, &path, geom);
            if joined {
                // SAFETY: balances the CoInitializeEx that succeeded above.
                #[allow(unsafe_code)]
                unsafe {
                    CoUninitialize();
                }
            }
            end
        };
        doc.finish(end);
    };
    if background {
        std::thread::Builder::new()
            .name("text3-pdf".into())
            .spawn(run)
            .map_err(|_| PrintError::Failed)?;
    } else {
        run();
    }
    Ok(())
}

/// How long the spooler may write nothing to the PDF while its job is
/// still queued before the export counts as failed.
const SPOOL_SILENCE: std::time::Duration = std::time::Duration::from_secs(60);

/// How long a cancelled job may take to let go of the file.
const CANCEL_GRACE: std::time::Duration = std::time::Duration::from_secs(5);

fn write_pdf(doc: &Arc<Doc>, path: &std::path::Path, geom: Geom) -> End {
    let pages = doc.paginate(geom);
    let (tx, rx) = std::sync::mpsc::channel();
    let activity = watched::Activity::default();
    let mut target: Option<IPrintDocumentPackageTarget> = None;
    let sent = (|| -> windows::core::Result<()> {
        let stream: IStream =
            watched::Watched::new(file_stream(path)?, tx, activity.clone()).into();
        // SAFETY: COM calls with valid arguments and live strings.
        #[allow(unsafe_code)]
        let made = unsafe {
            let factory: IPrintDocumentPackageTargetFactory = CoCreateInstance(
                &PrintDocumentPackageTargetFactory,
                None,
                CLSCTX_INPROC_SERVER,
            )?;
            factory.CreateDocumentPackageTargetForPrintJob(
                &HSTRING::from(PDF_PRINTER),
                &HSTRING::from(doc.title.as_str()),
                &stream,
                None,
            )?
        };
        let made = target.insert(made);
        doc.make_document(made, &(0..pages).collect::<Vec<_>>())
    })();
    // Stops the job and gives the spooler a moment to let go of the file.
    let cancel = |target: &Option<IPrintDocumentPackageTarget>| {
        if let Some(t) = target {
            // SAFETY: a valid package target.
            #[allow(unsafe_code)]
            let _ = unsafe { t.Cancel() };
        }
        let _ = rx.recv_timeout(CANCEL_GRACE);
    };
    match sent {
        Err(e) if e.code() == windows::Win32::Foundation::E_ABORT => {
            cancel(&target);
            return End::Cancelled;
        }
        Err(_) => {
            cancel(&target);
            return End::Failed;
        }
        Ok(()) => {}
    }
    // The spooler lets go of the stream when it has written the file, and
    // only once the package target is released. Esc now marks the export
    // cancelled (the spooler finishes or fails quickly, then the partial
    // file can go); a spooler that stops writing fails it.
    drop(target);
    activity.touch();
    let mut cancelled = false;
    loop {
        match rx.recv_timeout(std::time::Duration::from_millis(100)) {
            Ok(()) | Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
        }
        cancelled |= CANCEL.load(Ordering::Acquire);
        if activity.silent_for() > SPOOL_SILENCE {
            return if cancelled {
                End::Cancelled
            } else {
                End::Failed
            };
        }
    }
    if cancelled {
        End::Cancelled
    } else if pdf_complete(path) {
        End::Printed
    } else {
        End::Failed
    }
}

/// Whether the file at `path` ends like a complete PDF.
pub(super) fn pdf_complete(path: &std::path::Path) -> bool {
    use std::io::{Read, Seek, SeekFrom};
    let Ok(mut f) = std::fs::File::open(path) else {
        return false;
    };
    let len = f.metadata().map_or(0, |m| m.len());
    let mut tail = Vec::new();
    f.seek(SeekFrom::Start(len.saturating_sub(1024)))
        .and_then(|_| f.read_to_end(&mut tail))
        .is_ok()
        && len > 8
        && tail.windows(5).any(|w| w == b"%%EOF")
}

/// A file stream that says when the print system lets go of it, which it
/// does once the job's output is written. A module of its own: the
/// `#[implement]` macro's COM glue is unsafe code, allowed only here.
#[allow(unsafe_code)]
mod watched {
    use std::sync::Mutex;
    use std::sync::mpsc::Sender;

    use windows::Win32::System::Com::{
        ISequentialStream_Impl, IStream, IStream_Impl, LOCKTYPE, STATFLAG, STATSTG, STGC,
        STREAM_SEEK,
    };
    use windows::core::{HRESULT, Ref, implement};

    /// When the stream was last written to.
    #[derive(Clone, Default)]
    pub(super) struct Activity(std::sync::Arc<Mutex<Option<std::time::Instant>>>);

    impl Activity {
        pub(super) fn touch(&self) {
            if let Ok(mut t) = self.0.lock() {
                *t = Some(std::time::Instant::now());
            }
        }

        /// How long nothing has been written (since the last `touch`).
        pub(super) fn silent_for(&self) -> std::time::Duration {
            self.0
                .lock()
                .ok()
                .and_then(|t| *t)
                .map_or(std::time::Duration::ZERO, |t| t.elapsed())
        }
    }

    #[implement(IStream)]
    pub(super) struct Watched {
        inner: IStream,
        released: Mutex<Option<Sender<()>>>,
        activity: Activity,
    }

    impl Watched {
        pub(super) fn new(inner: IStream, released: Sender<()>, activity: Activity) -> Self {
            Self {
                inner,
                released: Mutex::new(Some(released)),
                activity,
            }
        }
    }

    impl Drop for Watched {
        fn drop(&mut self) {
            if let Some(tx) = self.released.lock().ok().and_then(|mut t| t.take()) {
                let _ = tx.send(());
            }
        }
    }

    // Every method passes its caller's arguments on to the file stream
    // unchanged; the stream checks them as it would for the caller.
    impl ISequentialStream_Impl for Watched_Impl {
        fn Read(&self, pv: *mut core::ffi::c_void, cb: u32, read: *mut u32) -> HRESULT {
            // SAFETY: the caller's buffer and out-pointer, passed on.
            unsafe { self.inner.Read(pv, cb, Some(read)) }
        }

        fn Write(&self, pv: *const core::ffi::c_void, cb: u32, written: *mut u32) -> HRESULT {
            self.activity.touch();
            // SAFETY: the caller's buffer and out-pointer, passed on.
            unsafe { self.inner.Write(pv, cb, Some(written)) }
        }
    }

    impl IStream_Impl for Watched_Impl {
        fn Seek(&self, by: i64, origin: STREAM_SEEK, at: *mut u64) -> windows::core::Result<()> {
            // SAFETY: the caller's out-pointer, passed on.
            unsafe { self.inner.Seek(by, origin, Some(at)) }
        }

        fn SetSize(&self, size: u64) -> windows::core::Result<()> {
            // SAFETY: a plain value, passed on.
            unsafe { self.inner.SetSize(size) }
        }

        fn CopyTo(
            &self,
            to: Ref<IStream>,
            cb: u64,
            read: *mut u64,
            written: *mut u64,
        ) -> windows::core::Result<()> {
            // SAFETY: the caller's stream and out-pointers, passed on.
            unsafe { self.inner.CopyTo(to.ok()?, cb, Some(read), Some(written)) }
        }

        fn Commit(&self, flags: &STGC) -> windows::core::Result<()> {
            // SAFETY: a plain value, passed on.
            unsafe { self.inner.Commit(*flags) }
        }

        fn Revert(&self) -> windows::core::Result<()> {
            // SAFETY: no arguments.
            unsafe { self.inner.Revert() }
        }

        fn LockRegion(&self, at: u64, cb: u64, kind: &LOCKTYPE) -> windows::core::Result<()> {
            // SAFETY: plain values, passed on.
            unsafe { self.inner.LockRegion(at, cb, *kind) }
        }

        fn UnlockRegion(&self, at: u64, cb: u64, kind: u32) -> windows::core::Result<()> {
            // SAFETY: plain values, passed on.
            unsafe { self.inner.UnlockRegion(at, cb, kind) }
        }

        fn Stat(&self, stat: *mut STATSTG, flags: &STATFLAG) -> windows::core::Result<()> {
            // SAFETY: the caller's out-pointer, passed on.
            unsafe { self.inner.Stat(stat, *flags) }
        }

        fn Clone(&self) -> windows::core::Result<IStream> {
            // SAFETY: no arguments.
            unsafe { self.inner.Clone() }
        }
    }
}

/// `ReplaceFileW` for an existing target (keeps its ACL and attributes),
/// else `MoveFileExW`, never over a file that appeared meanwhile (a
/// target that did not exist when planned is always moved in this way).
/// If Windows removed the target but could not move the new file in
/// (1176/1177), it is moved in. The steps and
/// their checks are in [`super::swap`] (#618).
pub(super) fn replace_file(
    partial: &std::path::Path,
    target: &std::path::Path,
    existed: bool,
) -> std::io::Result<()> {
    super::swap::swap(&WinOps, partial, target, existed)
}

/// [`super::swap::Ops`] with the Windows calls.
pub(super) struct WinOps;

/// A NUL-terminated wide path for the Windows calls.
fn wide_path(p: &std::path::Path) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    p.as_os_str().encode_wide().chain([0]).collect()
}

impl super::swap::Ops for WinOps {
    fn hidden(&self, path: &std::path::Path) -> Option<bool> {
        use std::os::windows::fs::MetadataExt;
        use windows_sys::Win32::Storage::FileSystem::FILE_ATTRIBUTE_HIDDEN;
        std::fs::metadata(path)
            .ok()
            .map(|m| m.file_attributes() & FILE_ATTRIBUTE_HIDDEN != 0)
    }

    fn set_hidden(&self, path: &std::path::Path, hidden: bool) -> std::io::Result<()> {
        use std::os::windows::fs::MetadataExt;
        use windows_sys::Win32::Storage::FileSystem::{
            FILE_ATTRIBUTE_ARCHIVE, FILE_ATTRIBUTE_HIDDEN, FILE_ATTRIBUTE_NORMAL,
            FILE_ATTRIBUTE_NOT_CONTENT_INDEXED, FILE_ATTRIBUTE_OFFLINE, FILE_ATTRIBUTE_READONLY,
            FILE_ATTRIBUTE_SYSTEM, FILE_ATTRIBUTE_TEMPORARY, SetFileAttributesW,
        };
        let now = std::fs::metadata(path)?.file_attributes();
        let mut attrs = if hidden {
            now | FILE_ATTRIBUTE_HIDDEN
        } else {
            now & !FILE_ATTRIBUTE_HIDDEN
        };
        // Only the attributes SetFileAttributesW may set; none at all is
        // written as FILE_ATTRIBUTE_NORMAL.
        attrs &= FILE_ATTRIBUTE_READONLY
            | FILE_ATTRIBUTE_HIDDEN
            | FILE_ATTRIBUTE_SYSTEM
            | FILE_ATTRIBUTE_ARCHIVE
            | FILE_ATTRIBUTE_TEMPORARY
            | FILE_ATTRIBUTE_OFFLINE
            | FILE_ATTRIBUTE_NOT_CONTENT_INDEXED;
        if attrs == 0 {
            attrs = FILE_ATTRIBUTE_NORMAL;
        }
        let path = wide_path(path);
        // SAFETY: a NUL-terminated path.
        #[allow(unsafe_code)]
        let ok = unsafe { SetFileAttributesW(path.as_ptr(), attrs) };
        if ok == 0 {
            Err(std::io::Error::last_os_error())
        } else {
            Ok(())
        }
    }

    fn replace(&self, partial: &std::path::Path, target: &std::path::Path) -> std::io::Result<()> {
        use windows_sys::Win32::Storage::FileSystem::{
            REPLACEFILE_IGNORE_MERGE_ERRORS, ReplaceFileW,
        };
        let (from, to) = (wide_path(partial), wide_path(target));
        // SAFETY: two NUL-terminated paths; no backup file, no reserved
        // arguments.
        #[allow(unsafe_code)]
        let ok = unsafe {
            ReplaceFileW(
                to.as_ptr(),
                from.as_ptr(),
                std::ptr::null(),
                REPLACEFILE_IGNORE_MERGE_ERRORS,
                std::ptr::null(),
                std::ptr::null(),
            )
        };
        if ok == 0 {
            Err(std::io::Error::last_os_error())
        } else {
            Ok(())
        }
    }

    fn move_new(&self, partial: &std::path::Path, target: &std::path::Path) -> std::io::Result<()> {
        use windows_sys::Win32::Storage::FileSystem::{MOVEFILE_WRITE_THROUGH, MoveFileExW};
        let (from, to) = (wide_path(partial), wide_path(target));
        // SAFETY: two NUL-terminated paths. No MOVEFILE_REPLACE_EXISTING:
        // a file that appeared at the target's name is never replaced.
        #[allow(unsafe_code)]
        let ok = unsafe { MoveFileExW(from.as_ptr(), to.as_ptr(), MOVEFILE_WRITE_THROUGH) };
        if ok == 0 {
            Err(std::io::Error::last_os_error())
        } else {
            Ok(())
        }
    }
}

/// The Export as PDF save dialog: the common file dialog with Text³'s
/// options as check boxes (`IFileDialogCustomize`). It asks before
/// replacing a file (`FOS_OVERWRITEPROMPT`).
/// Control ids of the save dialog's Markdown choice (the check boxes
/// are 1 to 4).
const SAVE_MARKDOWN_GROUP: u32 = 10;
const SAVE_MARKDOWN: u32 = 11;

pub(super) fn save_dialog(d: &super::SaveDialog) -> Option<super::SaveChoice> {
    use windows::Win32::System::Com::CoTaskMemFree;
    use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
    use windows::Win32::UI::Shell::{
        FOS_FORCEFILESYSTEM, FOS_OVERWRITEPROMPT, FOS_STRICTFILETYPES, FileSaveDialog,
        IFileDialogCustomize, IFileSaveDialog, IShellItem, SHCreateItemFromParsingName,
        SIGDN_FILESYSPATH,
    };
    use windows::core::w;
    let o = d.options;
    let mut boxes: Vec<(&str, bool)> = d
        .labels
        .iter()
        .map(String::as_str)
        .zip([o.line_numbers, o.syntax_colors, o.header_footer])
        .collect();
    if let Some(sel) = &d.selection {
        boxes.push((sel.as_str(), false));
    }
    // SAFETY: COM calls on the UI thread (an STA) with live strings; the
    // path the dialog returns is freed with CoTaskMemFree.
    #[allow(unsafe_code)]
    unsafe {
        let dlg: IFileSaveDialog =
            CoCreateInstance(&FileSaveDialog, None, CLSCTX_INPROC_SERVER).ok()?;
        dlg.SetTitle(&HSTRING::from(d.title.as_str())).ok()?;
        dlg.SetOkButtonLabel(&HSTRING::from(d.button.as_str()))
            .ok()?;
        dlg.SetFileName(&HSTRING::from(d.file_name.as_str())).ok()?;
        dlg.SetDefaultExtension(w!("pdf")).ok()?;
        let types = [COMDLG_FILTERSPEC {
            pszName: w!("PDF"),
            pszSpec: w!("*.pdf"),
        }];
        dlg.SetFileTypes(&types).ok()?;
        let options = dlg.GetOptions().ok()?;
        dlg.SetOptions(options | FOS_OVERWRITEPROMPT | FOS_FORCEFILESYSTEM | FOS_STRICTFILETYPES)
            .ok()?;
        if let Some(dir) = &d.folder
            && let Ok(item) = SHCreateItemFromParsingName::<_, _, IShellItem>(
                &HSTRING::from(dir.as_os_str()),
                None,
            )
        {
            let _ = dlg.SetFolder(&item);
        }
        let custom: IFileDialogCustomize = dlg.cast().ok()?;
        // The Markdown choice first (#532): "Markdown:" and a combo box.
        if let Some([label, _, source, preview]) = &d.markdown {
            let _ = (|| -> windows::core::Result<()> {
                custom.StartVisualGroup(SAVE_MARKDOWN_GROUP, &HSTRING::from(label.as_str()))?;
                custom.AddComboBox(SAVE_MARKDOWN)?;
                custom.AddControlItem(SAVE_MARKDOWN, 1, &HSTRING::from(source.as_str()))?;
                custom.AddControlItem(SAVE_MARKDOWN, 2, &HSTRING::from(preview.as_str()))?;
                custom.SetSelectedControlItem(SAVE_MARKDOWN, if o.preview { 2 } else { 1 })?;
                custom.EndVisualGroup()
            })();
        }
        for (i, (label, on)) in boxes.iter().enumerate() {
            custom
                .AddCheckButton(i as u32 + 1, &HSTRING::from(*label), *on)
                .ok()?;
        }
        let owner = d.window.hwnd().map(|h| HWND(h as *mut _));
        // Cancelling returns an error too.
        dlg.Show(owner).ok()?;
        let name = dlg
            .GetResult()
            .ok()?
            .GetDisplayName(SIGDN_FILESYSPATH)
            .ok()?;
        // The path as Windows gives it (UTF-16, which need not be valid
        // Unicode).
        let path = {
            use std::os::windows::ffi::OsStringExt;
            std::ffi::OsString::from_wide(name.as_wide())
        };
        CoTaskMemFree(Some(name.0 as *const _));
        let on = |i: usize| {
            custom
                .GetCheckButtonState(i as u32 + 1)
                .is_ok_and(|b| b.as_bool())
        };
        Some(super::SaveChoice {
            path: std::path::PathBuf::from(path),
            options: PrintOptions {
                line_numbers: on(0),
                syntax_colors: on(1),
                header_footer: on(2),
                preview: d.markdown.is_some()
                    && custom.GetSelectedControlItem(SAVE_MARKDOWN).ok() == Some(2),
            },
            selection_only: d.selection.is_some() && on(3),
        })
    }
}

/// The built-in PDF printer that [`to_pdf`] prints through.
const PDF_PRINTER: &str = "Microsoft Print to PDF";

/// Whether the "Microsoft Print to PDF" printer is installed (it is an
/// optional Windows feature).
fn has_pdf_printer() -> bool {
    use windows_sys::Win32::Graphics::Printing::{ClosePrinter, OpenPrinterW};
    let name: Vec<u16> = PDF_PRINTER.encode_utf16().chain([0]).collect();
    let mut handle = std::ptr::null_mut();
    // SAFETY: a NUL-terminated name and a live out-pointer; the handle is
    // closed when it was opened.
    #[allow(unsafe_code)]
    unsafe {
        if OpenPrinterW(name.as_ptr(), &mut handle, std::ptr::null()) == 0 {
            return false;
        }
        ClosePrinter(handle);
    }
    true
}

fn file_stream(path: &std::path::Path) -> windows::core::Result<IStream> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::FILE_ATTRIBUTE_NORMAL;
    use windows_sys::Win32::System::Com::{STGM_SHARE_DENY_WRITE, STGM_WRITE};
    use windows_sys::Win32::UI::Shell::SHCreateStreamOnFileEx;
    let wide: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
    let mut raw = std::ptr::null_mut();
    // SAFETY: a NUL-terminated path and a live out-pointer; on success the
    // stream's one reference is handed to `IStream`.
    #[allow(unsafe_code)]
    unsafe {
        windows::core::HRESULT(SHCreateStreamOnFileEx(
            wide.as_ptr(),
            // Opened, not re-created (a hidden partial file cannot be,
            // #613): `to_pdf` has made or emptied it.
            STGM_WRITE | STGM_SHARE_DENY_WRITE,
            FILE_ATTRIBUTE_NORMAL,
            0,
            std::ptr::null_mut(),
            &mut raw,
        ))
        .ok()?;
        Ok(IStream::from_raw(raw))
    }
}

pub(super) fn lay_out_for_default_paper(
    source: &mut dyn PrintSource,
    font: &PrintFont,
    options: PrintOptions,
) -> Option<Prelaid> {
    let text = Text::new(font).ok()?;
    let geom = Geom::default_paper();
    if options.preview {
        let (w, h) = text_area(&geom, &text.m, options.header_footer).1;
        if let Some(pages) = source.lay_out_drawn(w, h, options) {
            return Some(Prelaid {
                key: (0, 0, false, false),
                pages: pages.max(1),
                drawn: Some((w.to_bits(), h.to_bits(), options.syntax_colors)),
                text: Some(text),
            });
        }
    }
    let (cols, rows) = grid(&geom, &text.m, options.header_footer);
    let pages = source.layout(cols, rows, options, false).max(1);
    Some(Prelaid {
        key: (cols, rows, options.line_numbers, false),
        pages,
        drawn: None,
        text: Some(text),
    })
}

/// Writes `source`'s pages on A4 into the PDF at `path` through Export
/// as PDF's GDI route, and with the same source laid out again, through
/// the print dialog's Direct2D route into `<path>-d2d.pdf` (tests of drawn
/// pages, #532). Returns the GDI export's pages.
#[cfg(feature = "test-support")]
pub(super) fn write_pdf_for_tests(
    source: Box<dyn PrintSource>,
    font: &PrintFont,
    options: PrintOptions,
    path: &std::path::Path,
) -> Option<usize> {
    let shared = Arc::new(Mutex::new(source));
    /// The one source, for one job at a time.
    struct Shared(Arc<Mutex<Box<dyn PrintSource>>>);
    impl PrintSource for Shared {
        fn layout(&mut self, c: usize, r: usize, o: PrintOptions, s: bool) -> usize {
            lock(&self.0).layout(c, r, o, s)
        }
        fn decor(&self, page: usize, pages: usize) -> super::Decor {
            lock(&self.0).decor(page, pages)
        }
        fn rows(&self, page: usize, o: PrintOptions) -> Vec<Vec<super::Run>> {
            lock(&self.0).rows(page, o)
        }
        fn lay_out_drawn(&mut self, w: f64, h: f64, o: PrintOptions) -> Option<usize> {
            lock(&self.0).lay_out_drawn(w, h, o)
        }
        fn items(&self, page: usize) -> Vec<super::Item> {
            lock(&self.0).items(page)
        }
        fn fonts(&self) -> Vec<PrintFont> {
            lock(&self.0).fonts()
        }
    }
    let run = |to: Destination| -> Option<Outcome> {
        let job = Job {
            source: Box::new(Shared(shared.clone())),
            font: font.clone(),
            options,
            has_selection: false,
            markdown: true,
            labels: super::Labels {
                job: path
                    .file_stem()
                    .map(|s| s.to_string_lossy().into_owned())
                    .unwrap_or_default(),
                ..super::Labels::default()
            },
            prelaid: None,
            window: Default::default(),
        };
        let (tx, rx) = std::sync::mpsc::channel();
        print(
            job,
            to,
            Box::new(move |o| {
                let _ = tx.send(o);
            }),
        )
        .ok()?;
        rx.recv_timeout(std::time::Duration::from_secs(600)).ok()
    };
    let mut d2d = path.to_owned();
    d2d.set_file_name(format!(
        "{}-d2d.pdf",
        path.file_stem().unwrap_or_default().to_string_lossy()
    ));
    let _ = run(Destination::File {
        path: d2d,
        letter: false,
        scale: 1.0,
        sheet: false,
    });
    *lock(&LAST_GEOM) = Some(Geom::new(A4, None));
    let outcome = run(Destination::Export {
        path: path.to_owned(),
        selection_only: false,
    })?;
    // The export's file is hidden while the spooler writes it (#613);
    // the app replaces the target with it, a test keeps it: shown again.
    let _ = <WinOps as super::swap::Ops>::set_hidden(&WinOps, path, false);
    outcome.printed().then_some(outcome.pages)
}

pub(super) fn local_date() -> Option<String> {
    use windows_sys::Win32::System::SystemInformation::GetLocalTime;
    // SAFETY: a plain struct, zeroed and then filled by the call.
    #[allow(unsafe_code)]
    let t = unsafe {
        let mut t = std::mem::zeroed();
        GetLocalTime(&mut t);
        t
    };
    Some(format!("{:04}-{:02}-{:02}", t.wYear, t.wMonth, t.wDay))
}

/// The classic print dialog's Markdown page (#532): "Markdown:" and two
/// radio buttons, Source and Preview, from a dialog template made in
/// memory (Text³ has no resource file).
mod page {
    use std::cell::Cell;

    use windows_sys::Win32::Foundation::{HWND, LPARAM, WPARAM};
    use windows_sys::Win32::UI::Controls::{
        BST_CHECKED, CheckRadioButton, CreatePropertySheetPageW, HPROPSHEETPAGE,
        IsDlgButtonChecked, PROPSHEETPAGEW, PSP_DLGINDIRECT, PSP_USETITLE,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        BN_CLICKED, BS_AUTORADIOBUTTON, DLGTEMPLATE, DS_CONTROL, DS_SETFONT, GetWindowLongPtrW,
        SetWindowLongPtrW, WM_COMMAND, WM_INITDIALOG, WS_CHILD, WS_GROUP, WS_TABSTOP, WS_VISIBLE,
    };

    const SOURCE: u16 = 101;
    const PREVIEW: u16 = 102;
    /// `DWLP_USER`: after the message result and the dialog procedure.
    const DWLP_USER: i32 = 2 * std::mem::size_of::<isize>() as i32;

    /// The page's dialog template: a label and two radio buttons, in
    /// dialog units, in the dialog font. In 32-bit words, as the template
    /// must be.
    pub(super) fn template(label: &str, source: &str, preview: &str) -> Vec<u32> {
        let mut t: Vec<u16> = Vec::new();
        let dword = |t: &mut Vec<u16>, v: u32| t.extend([(v & 0xffff) as u16, (v >> 16) as u16]);
        let text = |t: &mut Vec<u16>, s: &str| {
            t.extend(
                s.chars()
                    .filter(|c| *c != '\0')
                    .collect::<String>()
                    .encode_utf16(),
            );
            t.push(0);
        };
        dword(&mut t, WS_CHILD | (DS_SETFONT | DS_CONTROL) as u32);
        dword(&mut t, 0);
        t.extend([3, 0, 0, 252, 60]);
        // No menu, the default class, no title; 8 pt MS Shell Dlg.
        t.extend([0, 0, 0, 8]);
        text(&mut t, "MS Shell Dlg");
        let items: [(u32, u16, [u16; 4], u16, &str); 3] = [
            (0, 0x0082, [7, 7, 238, 10], 100, label),
            (
                BS_AUTORADIOBUTTON as u32 | WS_GROUP | WS_TABSTOP,
                0x0080,
                [14, 20, 224, 10],
                SOURCE,
                source,
            ),
            (
                BS_AUTORADIOBUTTON as u32,
                0x0080,
                [14, 33, 224, 10],
                PREVIEW,
                preview,
            ),
        ];
        for (style, class, [x, y, cx, cy], id, title) in items {
            if t.len() % 2 == 1 {
                t.push(0);
            }
            dword(&mut t, style | WS_CHILD | WS_VISIBLE);
            dword(&mut t, 0);
            t.extend([x, y, cx, cy, id, 0xffff, class]);
            text(&mut t, title);
            t.push(0);
        }
        if t.len() % 2 == 1 {
            t.push(0);
        }
        t.as_chunks::<2>()
            .0
            .iter()
            .map(|w| u32::from(w[0]) | u32::from(w[1]) << 16)
            .collect()
    }

    /// The page for `template` titled `title` (NUL-terminated), whose
    /// choice goes into `preview`; `None` if it cannot be made. All three
    /// must outlive the dialog.
    pub(super) fn create(
        template: &[u32],
        title: &[u16],
        preview: &Cell<bool>,
    ) -> Option<HPROPSHEETPAGE> {
        // SAFETY: PROPSHEETPAGEW is plain data, zeroed then filled; the
        // template, title and state are alive for as long as the caller's
        // modal dialog shows the page.
        #[allow(unsafe_code)]
        unsafe {
            let mut psp: PROPSHEETPAGEW = std::mem::zeroed();
            psp.dwSize = std::mem::size_of::<PROPSHEETPAGEW>() as u32;
            psp.dwFlags = PSP_DLGINDIRECT | PSP_USETITLE;
            psp.Anonymous1.pResource = template.as_ptr().cast::<DLGTEMPLATE>().cast_mut();
            psp.pszTitle = title.as_ptr();
            psp.pfnDlgProc = Some(procedure);
            psp.lParam = std::ptr::from_ref(preview) as LPARAM;
            let page = CreatePropertySheetPageW(&mut psp);
            (!page.is_null()).then_some(page)
        }
    }

    /// The page's dialog procedure: the state's address is kept in the
    /// dialog's user data; a click on either button stores the choice.
    #[allow(unsafe_code)]
    unsafe extern "system" fn procedure(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> isize {
        // SAFETY: on WM_INITDIALOG `lparam` is the page's PROPSHEETPAGEW,
        // whose lParam is the caller's `Cell<bool>`, alive while the
        // dialog is; it is read back from the user data on this thread.
        #[allow(unsafe_code)]
        unsafe {
            match msg {
                WM_INITDIALOG => {
                    let psp = lparam as *const PROPSHEETPAGEW;
                    let state = (*psp).lParam;
                    SetWindowLongPtrW(hwnd, DWLP_USER, state);
                    let on = (*(state as *const Cell<bool>)).get();
                    CheckRadioButton(
                        hwnd,
                        i32::from(SOURCE),
                        i32::from(PREVIEW),
                        i32::from(if on { PREVIEW } else { SOURCE }),
                    );
                    1
                }
                WM_COMMAND if ((wparam >> 16) & 0xffff) as u32 == BN_CLICKED => {
                    let state = GetWindowLongPtrW(hwnd, DWLP_USER) as *const Cell<bool>;
                    if let Some(state) = state.as_ref() {
                        state.set(IsDlgButtonChecked(hwnd, i32::from(PREVIEW)) == BST_CHECKED);
                    }
                    0
                }
                _ => 0,
            }
        }
    }

    #[cfg(test)]
    mod tests {
        /// The template's header and items are where Windows reads them.
        #[test]
        fn template_layout() {
            let t = super::template("Markdown:", "Source", "Preview");
            let words: Vec<u16> = t
                .iter()
                .flat_map(|d| [*d as u16, (*d >> 16) as u16])
                .collect();
            // Three items, 252 × 60 dialog units.
            assert_eq!(&words[4..9], &[3, 0, 0, 252, 60]);
            // No menu, class or title; 8 pt; then the face name.
            assert_eq!(&words[9..13], &[0, 0, 0, 8]);
            let face: Vec<u16> = "MS Shell Dlg".encode_utf16().collect();
            assert_eq!(&words[13..13 + face.len()], &face[..]);
            // The label's item starts on a 32-bit boundary after the face.
            let first = (13 + face.len() + 1).div_ceil(2) * 2;
            assert_eq!(
                &words[first + 4..first + 11],
                &[7, 7, 238, 10, 100, 0xffff, 0x0082]
            );
            let label: Vec<u16> = "Markdown:".encode_utf16().collect();
            assert_eq!(&words[first + 11..first + 11 + label.len()], &label[..]);
        }
    }
}

/// The classic print dialog and GDI, when the modern dialog cannot open:
/// the document prints with the options as they were last left.
mod classic {
    use std::sync::Arc;

    use windows::Win32::Foundation::HWND;
    use windows_sys::Win32::Foundation::{GlobalFree, SIZE};
    use windows_sys::Win32::Graphics::Gdi::{
        AddFontMemResourceEx, CLIP_DEFAULT_PRECIS, CreateFontW, DEFAULT_CHARSET, DEFAULT_QUALITY,
        DeleteDC, DeleteObject, ETO_GLYPH_INDEX, ExtTextOutW, FF_MODERN, FIXED_PITCH, FW_NORMAL,
        GetDeviceCaps, GetTextExtentPoint32W, GetTextFaceW, HDC, HFONT, LOGPIXELSX, LOGPIXELSY,
        OUT_DEFAULT_PRECIS, PHYSICALHEIGHT, PHYSICALOFFSETX, PHYSICALOFFSETY, PHYSICALWIDTH,
        RemoveFontMemResourceEx, SelectObject, SetBkMode, SetTextAlign, SetTextColor, TA_BASELINE,
        TA_LEFT, TRANSPARENT,
    };
    use windows_sys::Win32::Storage::Xps::{
        AbortDoc, DOCINFOW, EndDoc, EndPage, StartDocW, StartPage,
    };
    use windows_sys::Win32::UI::Controls::Dialogs::{
        PD_NOCURRENTPAGE, PD_NOPAGENUMS, PD_NOSELECTION, PD_RESULT_PRINT, PD_RETURNDC,
        PD_SELECTION, PD_USEDEVMODECOPIESANDCOLLATE, PRINTDLGEXW, PrintDlgExW, START_PAGE_GENERAL,
    };

    use std::cell::RefCell;
    use std::rc::Rc;

    use windows_numerics::Matrix3x2;

    use super::shaped::Run;
    use super::{
        DECOR_RGB, DECOR_ROWS, Doc, End, Geom, HashMap, Making, Metrics, lock, shaped_cell, shrink,
        wide_advances,
    };

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().collect()
    }

    /// Shaped emoji cells kept for one export, and the longest one kept
    /// (bytes): enough for every everyday emoji, bounded for any file.
    const SHAPES_KEPT: usize = 4096;
    const SHAPE_KEPT_BYTES: usize = 32;

    /// A GDI font by what tells faces apart: family, the face's GDI name,
    /// weight and slant, and height.
    pub(super) type FontKey = (String, [u16; 32], i32, u8, i32);

    pub(super) fn font_key(r: &Run, height: i32) -> FontKey {
        let (face, weight, italic) = r
            .logfont
            .map_or(([0; 32], 0, 0), |l| (l.lfFaceName, l.lfWeight, l.lfItalic));
        (r.family.clone(), face, weight, italic, height)
    }

    /// A GDI font for the glyphs of `run`, `height` device pixels to the
    /// em (negative, as `lfHeight`): DirectWrite's face as GDI describes
    /// it, else its family by name. `None` (nothing kept) unless GDI
    /// selects that very face on `dc`: glyph indices belong to one font.
    pub(super) fn run_font(dc: HDC, run: &Run, height: i32) -> Option<HFONT> {
        let mut lf = run.logfont.unwrap_or_else(|| {
            let mut lf = windows::Win32::Graphics::Gdi::LOGFONTW {
                lfWeight: FW_NORMAL as i32,
                lfCharSet: windows::Win32::Graphics::Gdi::FONT_CHARSET(DEFAULT_CHARSET),
                ..Default::default()
            };
            for (d, c) in lf
                .lfFaceName
                .iter_mut()
                .zip(wide(&run.family).into_iter().take(31))
            {
                *d = c;
            }
            lf
        });
        lf.lfHeight = height;
        let name_end = lf.lfFaceName.iter().position(|&c| c == 0).unwrap_or(32);
        let want = String::from_utf16_lossy(&lf.lfFaceName[..name_end]);
        // SAFETY: a filled LOGFONTW; the font is selected only to read
        // its face name into a buffer of the length passed, then
        // deselected, and deleted unless it is returned.
        #[allow(unsafe_code)]
        unsafe {
            let font = windows::Win32::Graphics::Gdi::CreateFontIndirectW(&lf).0;
            if font.is_null() {
                return None;
            }
            let previous = SelectObject(dc, font);
            let mut got = [0u16; 64];
            let n = GetTextFaceW(dc, got.len() as i32, got.as_mut_ptr());
            SelectObject(dc, previous);
            let n = usize::try_from(n).unwrap_or(0).min(got.len());
            let end = got[..n].iter().position(|&c| c == 0).unwrap_or(n);
            let got = String::from_utf16_lossy(&got[..end]);
            if !want.is_empty() && got.eq_ignore_ascii_case(&want) {
                Some(font)
            } else {
                DeleteObject(font);
                None
            }
        }
    }

    /// Asks for a printer (modal on the editor's window) and prints on a
    /// thread; a cancelled dialog ends the job unprinted.
    pub(super) fn print(doc: Arc<Doc>, owner: HWND) {
        let dc = match device(owner, &doc) {
            Ok(dc) => dc,
            Err(end) => {
                doc.finish(end);
                return;
            }
        };
        let dc = dc as usize;
        let job = doc.clone();
        let spawned = std::thread::Builder::new()
            .name("text3-print-gdi".into())
            .spawn(move || {
                let dc = dc as HDC;
                let end = print_on(dc, &job);
                // SAFETY: the dialog's DC, no longer used.
                #[allow(unsafe_code)]
                unsafe {
                    DeleteDC(dc);
                }
                job.finish(end);
            });
        if spawned.is_err() {
            // SAFETY: the dialog's DC, never used.
            #[allow(unsafe_code)]
            unsafe {
                DeleteDC(dc as HDC);
            }
            doc.finish(End::Failed);
        }
    }

    /// The printer's device context from the classic print dialog.
    /// With a selection, its "Selection" choice prints only that.
    fn device(owner: HWND, doc: &Doc) -> Result<HDC, End> {
        // SAFETY: PRINTDLGEXW is plain data; zeroed is its documented start.
        #[allow(unsafe_code)]
        let mut pd: PRINTDLGEXW = unsafe { std::mem::zeroed() };
        pd.lStructSize = std::mem::size_of::<PRINTDLGEXW>() as u32;
        pd.hwndOwner = owner.0;
        pd.Flags = PD_RETURNDC | PD_NOPAGENUMS | PD_NOCURRENTPAGE | PD_USEDEVMODECOPIESANDCOLLATE;
        if doc.range.is_none() {
            pd.Flags |= PD_NOSELECTION;
        }
        pd.nCopies = 1;
        pd.nStartPage = START_PAGE_GENERAL;
        // The Markdown choice on a page of its own (#532), for a Markdown
        // document; the dialog is modal, so its state lives here.
        let preview = std::cell::Cell::new(lock(&doc.options).preview);
        let template = doc
            .markdown
            .as_ref()
            .map(|[label, _, source, preview]| super::page::template(label, source, preview));
        let title: Vec<u16> = "Text³".encode_utf16().chain([0]).collect();
        let mut page = template
            .as_ref()
            .and_then(|t| super::page::create(t, &title, &preview));
        if let Some(p) = page.as_mut() {
            pd.nPropertyPages = 1;
            pd.lphPropertyPages = p;
        }
        // SAFETY: `pd` is initialised as PrintDlgEx documents; the handles
        // it returns are freed here (the DC by the caller); the page's
        // template, title and state outlive the modal dialog, which
        // destroys the page.
        #[allow(unsafe_code)]
        unsafe {
            let hr = PrintDlgExW(&mut pd);
            if !pd.hDevMode.is_null() {
                GlobalFree(pd.hDevMode);
            }
            if !pd.hDevNames.is_null() {
                GlobalFree(pd.hDevNames);
            }
            if hr < 0 || pd.dwResultAction != PD_RESULT_PRINT || pd.hDC.is_null() {
                if !pd.hDC.is_null() {
                    DeleteDC(pd.hDC);
                }
                return Err(if hr < 0 { End::Failed } else { End::Cancelled });
            }
        }
        *lock(&doc.selection) = pd.Flags & PD_SELECTION != 0;
        if page.is_some() {
            lock(&doc.options).preview = preview.get();
        }
        Ok(pd.hDC)
    }

    /// Prints every page on `dc` with GDI; returns how the job ended (a
    /// file-saving printer's own dialog can still cancel it).
    fn print_on(dc: HDC, doc: &Doc) -> End {
        print_into(dc, doc, None).0
    }

    /// Prints every page on `dc` with GDI, into the file `output` when
    /// given (the printer's port otherwise); [`super::cancel`] stops it
    /// between pages. Returns how the job ended and the spooler's job id.
    fn print_into(dc: HDC, doc: &Doc, output: Option<&std::path::Path>) -> (End, i32) {
        let _making = Making::start();
        let options = *lock(&doc.options);
        let selection = *lock(&doc.selection);
        // SAFETY: GDI calls on a valid printer DC; every string is a live
        // UTF-16 buffer with its length passed next to it, and its `dx`
        // (ExtTextOutW reads one advance per UTF-16 unit) is exactly that
        // long; a glyph index is drawn from a live u16, with no `dx`; an
        // emoji's font is selected only around the calls that draw with
        // it; the fonts are deselected and deleted, and the memory
        // font removed, at the end.
        #[allow(unsafe_code)]
        unsafe {
            let caps = |i| GetDeviceCaps(dc, i as _) as f32;
            let (dpi_x, dpi_y) = (caps(LOGPIXELSX).max(1.0), caps(LOGPIXELSY).max(1.0));
            // Device pixels → DIPs, and the printable area's place on the
            // paper.
            let (sx, sy) = (96.0 / dpi_x, 96.0 / dpi_y);
            let paper = (caps(PHYSICALWIDTH) * sx, caps(PHYSICALHEIGHT) * sy);
            let (ox, oy) = (caps(PHYSICALOFFSETX), caps(PHYSICALOFFSETY));
            let imageable = (
                ox * sx,
                oy * sy,
                caps(windows_sys::Win32::Graphics::Gdi::HORZRES) * sx,
                caps(windows_sys::Win32::Graphics::Gdi::VERTRES) * sy,
            );
            let geom = Geom::new(paper, Some(imageable));

            let mut memory_font = std::ptr::null_mut();
            if let Some((data, _)) = doc.font.bytes() {
                let mut count = 0u32;
                memory_font = AddFontMemResourceEx(
                    data.as_ptr().cast(),
                    u32::try_from(data.len()).unwrap_or(0),
                    std::ptr::null(),
                    (&raw mut count).cast_const(),
                );
            }
            let mut face = wide(&doc.text.family);
            face.truncate(31);
            face.push(0);
            let height = -((doc.font.size * f64::from(dpi_y) / 72.0).round() as i32);
            let font_of = |face: &[u16], height: i32, pitch: u32| {
                CreateFontW(
                    height,
                    0,
                    0,
                    0,
                    FW_NORMAL as i32,
                    0,
                    0,
                    0,
                    DEFAULT_CHARSET as u32,
                    OUT_DEFAULT_PRECIS as u32,
                    CLIP_DEFAULT_PRECIS as u32,
                    DEFAULT_QUALITY as u32,
                    pitch,
                    face.as_ptr(),
                )
            };
            let hfont = font_of(&face, height, (FIXED_PITCH | FF_MODERN) as u32);
            // Emoji cells as DirectWrite shapes them, and their GDI fonts
            // (`None`: GDI picks another face), for this export (#668).
            let shapes: RefCell<HashMap<String, Rc<Vec<Run>>>> = Default::default();
            let fonts: RefCell<HashMap<FontKey, Option<HFONT>>> = Default::default();
            let old = SelectObject(dc, hfont);
            // The same columns, rows and baseline as the Direct2D pages
            // (DirectWrite's measurement in DIPs, scaled to the device), so
            // both routes lay a document out alike (#612 review); GDI only
            // draws, each character at its column (`lpDx`).
            let m: Metrics = doc.text.m;
            let pages = lock(&doc.state).lay_out(geom, &m, options, selection);
            SetBkMode(dc, TRANSPARENT as i32);
            // DIPs on the paper → device pixels from the printable origin.
            let x_of = |x: f32| ((x / sx) - ox).round() as i32;
            let y_of = |y: f32| ((y / sy) - oy).round() as i32;
            SetTextAlign(dc, TA_BASELINE | TA_LEFT);
            // An emoji cell as DirectWrite shapes it (GDI's own text
            // output draws 👨‍👩‍👧 as three people, #668), by glyph index
            // in the face DirectWrite chose, shrunk to its two columns
            // where wider: printers such as "Microsoft Print to PDF"
            // ignore clipping (#623). False when there are no glyphs or GDI
            // cannot select that face; the caller draws it as text.
            let emoji = |x: f32, y: f32, s: &str| -> bool {
                let cached = shapes.borrow().get(s).cloned();
                let runs = cached.unwrap_or_else(|| {
                    let runs = Rc::new(doc.text.shape(s));
                    // Bounded: a crafted file (emoji with tag or combining
                    // characters) can make every cell different.
                    let mut shapes = shapes.borrow_mut();
                    if shapes.len() < SHAPES_KEPT && s.len() <= SHAPE_KEPT_BYTES {
                        shapes.insert(s.to_owned(), runs.clone());
                    }
                    runs
                });
                let end = runs
                    .iter()
                    .map(|r| r.x + r.advances.iter().sum::<f32>())
                    .fold(0.0f32, f32::max);
                if runs.is_empty() || end <= 0.0 {
                    return false;
                }
                let k = shrink(m.advance, end).unwrap_or(1.0);
                let mut chosen = Vec::with_capacity(runs.len());
                for r in runs.iter() {
                    let h = -((r.em * k / sy).round() as i32).max(1);
                    let key = font_key(r, h);
                    let font = *fonts
                        .borrow_mut()
                        .entry(key)
                        .or_insert_with(|| run_font(dc, r, h));
                    let Some(font) = font else {
                        return false;
                    };
                    chosen.push(font);
                }
                for (r, font) in runs.iter().zip(chosen) {
                    // Each glyph at its own place: a family's child sits
                    // under its parents (a glyph offset), which a row of
                    // advances cannot say.
                    let previous = SelectObject(dc, font);
                    let mut pen = x + r.x * k;
                    for ((g, a), (along, up)) in r.indices.iter().zip(&r.advances).zip(&r.offsets) {
                        ExtTextOutW(
                            dc,
                            x_of(pen + along * k),
                            y_of(y + m.baseline - up * k),
                            ETO_GLYPH_INDEX,
                            std::ptr::null(),
                            g,
                            1,
                            std::ptr::null(),
                        );
                        pen += a * k;
                    }
                    SelectObject(dc, previous);
                }
                true
            };
            // A row's top at `y`: its baseline, as DirectWrite puts it.
            let text = |x: f32, y: f32, s: &str, rgb: [u8; 3]| {
                let c = u32::from(rgb[0]) | u32::from(rgb[1]) << 8 | u32::from(rgb[2]) << 16;
                SetTextColor(dc, c);
                let advances = text3_core::print::char_advances(s);
                if !s.is_ascii() && wide_advances(&advances) && shaped_cell(s) && emoji(x, y, s) {
                    return;
                }
                let u = wide(s);
                // Each character as many columns on as the layout counts
                // it (`char_advances`: a cluster's width on its first
                // character, so an emoji sequence takes two and an accent,
                // ZWJ or variation selector none, staying on its base),
                // from rounded positions so rounding never adds up; the
                // second half of a surrogate pair takes none.
                let mut dx = Vec::with_capacity(u.len());
                let mut col = 0usize;
                let mut last = x_of(x);
                for (c, a) in s.chars().zip(advances) {
                    col += a;
                    let next = x_of(x + col as f32 * m.advance);
                    dx.push(next - last);
                    if c.len_utf16() == 2 {
                        dx.push(0);
                    }
                    last = next;
                }
                // One advance per UTF-16 unit, as ExtTextOutW reads them.
                debug_assert_eq!(dx.len(), u.len());
                dx.resize(u.len(), 0);
                ExtTextOutW(
                    dc,
                    x_of(x),
                    y_of(y + m.baseline),
                    0,
                    std::ptr::null(),
                    u.as_ptr(),
                    u.len() as u32,
                    dx.as_ptr(),
                );
            };
            // Header and footer: natural advances (any script, any font
            // the system falls back to), measured as drawn.
            let decor = |x: f32, y: f32, s: &str| {
                let u = wide(s);
                let c = u32::from(DECOR_RGB[0])
                    | u32::from(DECOR_RGB[1]) << 8
                    | u32::from(DECOR_RGB[2]) << 16;
                SetTextColor(dc, c);
                ExtTextOutW(
                    dc,
                    x_of(x),
                    y_of(y + m.baseline),
                    0,
                    std::ptr::null(),
                    u.as_ptr(),
                    u.len() as u32,
                    std::ptr::null(),
                );
            };
            let width = |s: &str| {
                let u = wide(s);
                let mut e = SIZE { cx: 0, cy: 0 };
                GetTextExtentPoint32W(dc, u.as_ptr(), u.len() as i32, &mut e);
                e.cx as f32 * sx
            };
            let name = {
                let mut n = wide(&doc.title);
                n.push(0);
                n
            };
            let output_w: Option<Vec<u16>> = output.map(|p| {
                use std::os::windows::ffi::OsStrExt;
                p.as_os_str().encode_wide().chain([0]).collect()
            });
            let info = DOCINFOW {
                cbSize: std::mem::size_of::<DOCINFOW>() as i32,
                lpszDocName: name.as_ptr(),
                lpszOutput: output_w.as_ref().map_or(std::ptr::null(), |o| o.as_ptr()),
                lpszDatatype: std::ptr::null(),
                fwType: 0,
            };
            let job = StartDocW(dc, &info);
            let started = job > 0;
            if started && output.is_some() {
                super::EXPORT_JOB.store(job, std::sync::atomic::Ordering::Release);
            }
            let mut hidden = false;
            // Microsoft Print to PDF asks for a file here; cancelling it
            // cancels the job.
            let cancelled = !started
                && windows_sys::Win32::Foundation::GetLastError()
                    == windows_sys::Win32::Foundation::ERROR_CANCELLED;
            let mut ok = started;
            let s = lock(&doc.state);
            let mut stopped = false;
            let mut drawn_fonts = super::drawn::GdiFonts::default();
            let mut drawn_faces: Option<Arc<super::drawn::Faces>> = None;
            for page in 0..pages {
                if super::CANCEL.load(std::sync::atomic::Ordering::Acquire) {
                    stopped = true;
                    ok = false;
                    break;
                }
                // The spooler's file, hidden as soon as it exists (#613).
                if let Some(path) = output
                    && !hidden
                    && page % 100 == 0
                    && path.exists()
                {
                    hidden = hide(path);
                }
                if !ok || StartPage(dc) <= 0 {
                    ok = false;
                    break;
                }
                let g = geom;
                let mut first_row = 0;
                if options.header_footer {
                    let d = s.source.decor(page, pages);
                    decor(g.left, g.top, &d.left);
                    decor(g.left + g.width - width(&d.right), g.top, &d.right);
                    let fx = g.left + (g.width - width(&d.footer)) / 2.0;
                    decor(fx, g.top + g.height - m.line, &d.footer);
                    first_row = DECOR_ROWS / 2;
                }
                if s.drawn.is_some() {
                    // Drawn pages (#532): points from the text area's
                    // corner to device pixels from the printable origin.
                    let ((x, y), (_, h)) = super::text_area(&g, &m, options.header_footer);
                    let page_matrix = Matrix3x2::scale(
                        super::drawn::DIP_PER_PT / sx,
                        super::drawn::DIP_PER_PT / sy,
                    ) * Matrix3x2::translation(x / sx - ox, y / sy - oy);
                    let items = s.source.items(page);
                    let faces = drawn_faces.get_or_insert_with(|| doc.faces(&s)).clone();
                    super::drawn::draw_gdi(
                        dc,
                        &items,
                        &faces,
                        &mut drawn_fonts,
                        page_matrix,
                        h as f32,
                    );
                } else {
                    for (i, row) in s.source.rows(page, options).iter().enumerate() {
                        let y = g.top + (i + first_row) as f32 * m.line;
                        for run in row {
                            text(g.left + run.col as f32 * m.advance, y, &run.text, run.rgb);
                        }
                    }
                }
                ok = EndPage(dc) > 0;
            }
            drop(s);
            if ok {
                EndDoc(dc);
            } else {
                AbortDoc(dc);
            }
            SelectObject(dc, old);
            DeleteObject(hfont);
            drop(drawn_fonts);
            for f in fonts.into_inner().into_values().flatten() {
                DeleteObject(f);
            }
            if !memory_font.is_null() {
                RemoveFontMemResourceEx(memory_font);
            }
            let end = if ok {
                End::Printed
            } else if cancelled || stopped {
                End::Cancelled
            } else {
                End::Failed
            };
            (end, job)
        }
    }

    /// Paper sizes "Microsoft Print to PDF" knows by number (portrait,
    /// DIPs): A4, Letter, Legal, A3, A5, B5 (JIS), Tabloid, Executive.
    const PAPERS: [((f32, f32), u32); 8] = [
        (super::A4, 9),
        (super::LETTER, 1),
        ((816.0, 1344.0), 5),
        ((1122.5, 1587.4), 8),
        ((559.4, 793.7), 11),
        ((687.9, 971.3), 13),
        ((1056.0, 1632.0), 3),
        ((696.0, 960.0), 7),
    ];

    /// The `DMPAPER_*` number for `paper` (DIPs, either way round).
    pub(super) fn paper_number(paper: (f32, f32)) -> Option<u32> {
        let (w, h) = (paper.0.min(paper.1), paper.0.max(paper.1));
        PAPERS
            .iter()
            .find(|((pw, ph), _)| (w - pw).abs() < 3.0 && (h - ph).abs() < 3.0)
            .map(|(_, n)| *n)
    }

    /// Export as PDF (#612): the pages through GDI into `path` with the
    /// "Microsoft Print to PDF" printer on `paper` (DIPs), then waits until
    /// the job has left the queue. A job that fails or is cancelled is
    /// deleted from the queue, never left behind.
    pub(super) fn export_into(doc: &Doc, path: &std::path::Path, paper: (f32, f32)) -> End {
        use windows_sys::Win32::Graphics::Gdi::{
            CreateDCW, DEVMODEW, DM_ORIENTATION, DM_PAPERLENGTH, DM_PAPERSIZE, DM_PAPERWIDTH,
            DMORIENT_LANDSCAPE, DMORIENT_PORTRAIT,
        };
        let printer = printer_name();
        // The paper in tenths of a millimetre, portrait.
        let tenth_mm = |dips: f32| (dips / 96.0 * 254.0).round() as i16;
        let (w, h) = (paper.0.min(paper.1), paper.0.max(paper.1));
        let landscape = paper.0 > paper.1;
        // SAFETY: DEVMODEW is plain data, zeroed then filled; the DC is
        // made for a NUL-terminated printer name and deleted below.
        #[allow(unsafe_code)]
        let dc = unsafe {
            let mut dm: DEVMODEW = std::mem::zeroed();
            dm.dmSize = std::mem::size_of::<DEVMODEW>() as u16;
            let fields = &mut dm.Anonymous1.Anonymous1;
            fields.dmOrientation = if landscape {
                DMORIENT_LANDSCAPE
            } else {
                DMORIENT_PORTRAIT
            } as i16;
            dm.dmFields = DM_ORIENTATION;
            if let Some(n) = paper_number(paper) {
                fields.dmPaperSize = n as i16;
                dm.dmFields |= DM_PAPERSIZE;
            } else {
                fields.dmPaperWidth = tenth_mm(w);
                fields.dmPaperLength = tenth_mm(h);
                dm.dmFields |= DM_PAPERWIDTH | DM_PAPERLENGTH;
            }
            CreateDCW(std::ptr::null(), printer.as_ptr(), std::ptr::null(), &dm)
        };
        if dc.is_null() {
            return End::Failed;
        }
        // The spooler makes the file itself; it cannot re-create a hidden
        // one (the empty partial file only reserved the name).
        let _ = std::fs::remove_file(path);
        let (end, job) = print_into(dc, doc, Some(path));
        // SAFETY: the DC made above, no longer used.
        #[allow(unsafe_code)]
        unsafe {
            DeleteDC(dc);
        }
        if job > 0 {
            super::EXPORT_JOB.store(job, std::sync::atomic::Ordering::Release);
        }
        let end = match end {
            End::Printed => wait_for(job, path),
            other => other,
        };
        let end = if end == End::Printed && !super::pdf_complete(path) {
            End::Failed
        } else {
            end
        };
        if end != End::Printed && job > 0 {
            delete_job(job);
        }
        super::EXPORT_JOB.store(0, std::sync::atomic::Ordering::Release);
        end
    }

    fn printer_name() -> Vec<u16> {
        let mut n = wide(super::PDF_PRINTER);
        n.push(0);
        n
    }

    /// Where a spooler job is.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum Job {
        /// Gone from the queue (`GetJobW` says `ERROR_INVALID_PARAMETER`).
        Gone,
        /// Queued, with its `JOB_STATUS_*` bits.
        Queued(u32),
        /// `GetJobW` failed otherwise: not known to be finished.
        Unknown,
    }

    fn job_state(printer: windows_sys::Win32::Foundation::HANDLE, job: i32) -> Job {
        use windows_sys::Win32::Foundation::{
            ERROR_INSUFFICIENT_BUFFER, ERROR_INVALID_PARAMETER, GetLastError,
        };
        use windows_sys::Win32::Graphics::Printing::{GetJobW, JOB_INFO_1W};
        let mut needed = 0u32;
        // SAFETY: a printer handle; first a size query with no buffer, then
        // a buffer of the size asked for (u64s keep JOB_INFO_1W aligned),
        // read as the JOB_INFO_1W the call wrote at its start.
        #[allow(unsafe_code)]
        unsafe {
            if GetJobW(printer, job as u32, 1, std::ptr::null_mut(), 0, &mut needed) == 0 {
                match GetLastError() {
                    ERROR_INVALID_PARAMETER => return Job::Gone,
                    ERROR_INSUFFICIENT_BUFFER => {}
                    _ => return Job::Unknown,
                }
            }
            let mut buf = vec![0u64; (needed as usize).div_ceil(8).max(1)];
            if GetJobW(
                printer,
                job as u32,
                1,
                buf.as_mut_ptr().cast(),
                needed,
                &mut needed,
            ) == 0
            {
                return match GetLastError() {
                    ERROR_INVALID_PARAMETER => Job::Gone,
                    _ => Job::Unknown,
                };
            }
            let info = &*buf.as_ptr().cast::<JOB_INFO_1W>();
            Job::Queued(info.Status)
        }
    }

    /// Waits until `job` has left the queue: the PDF is then written. Esc
    /// cancels; while the job prints, 60 s with nothing written fails it;
    /// 60 s of unknown state fails it too. The new file is hidden while
    /// it is written (`replace_file` shows it).
    fn wait_for(job: i32, path: &std::path::Path) -> End {
        use windows_sys::Win32::Graphics::Printing::{
            ClosePrinter, JOB_STATUS_PRINTING, OpenPrinterW,
        };
        let name = printer_name();
        let mut printer = std::ptr::null_mut();
        // SAFETY: a NUL-terminated name and a live out-pointer.
        #[allow(unsafe_code)]
        if unsafe { OpenPrinterW(name.as_ptr(), &mut printer, std::ptr::null()) } == 0 {
            return End::Failed;
        }
        let (mut size, mut since, mut unknown) = (0u64, std::time::Instant::now(), None);
        let mut hidden = false;
        let end = loop {
            if super::CANCEL.load(std::sync::atomic::Ordering::Acquire) {
                break End::Cancelled;
            }
            if !hidden && path.exists() {
                hidden = hide(path);
            }
            match job_state(printer, job) {
                Job::Gone => break End::Printed,
                Job::Unknown => {
                    let first = *unknown.get_or_insert_with(std::time::Instant::now);
                    if first.elapsed() > super::SPOOL_SILENCE {
                        break End::Failed;
                    }
                }
                Job::Queued(status) if status & JOB_PROBLEM != 0 => {
                    break End::PrinterProblem;
                }
                Job::Queued(status) => {
                    unknown = None;
                    let now = std::fs::metadata(path).map_or(0, |m| m.len());
                    if status & JOB_STATUS_PRINTING == 0 || now != size {
                        // Silence counts only while the job prints.
                        (size, since) = (now, std::time::Instant::now());
                    } else if since.elapsed() > super::SPOOL_SILENCE {
                        break End::Failed;
                    }
                }
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        };
        // SAFETY: the handle opened above.
        #[allow(unsafe_code)]
        unsafe {
            ClosePrinter(printer);
        }
        end
    }

    /// Job states that end an export: an error, the printer offline or out
    /// of paper, the user asked to step in, or the queue blocked (paused
    /// is not one).
    const JOB_PROBLEM: u32 = windows_sys::Win32::Graphics::Printing::JOB_STATUS_ERROR
        | windows_sys::Win32::Graphics::Printing::JOB_STATUS_OFFLINE
        | windows_sys::Win32::Graphics::Printing::JOB_STATUS_PAPEROUT
        | windows_sys::Win32::Graphics::Printing::JOB_STATUS_USER_INTERVENTION
        | windows_sys::Win32::Graphics::Printing::JOB_STATUS_BLOCKED_DEVQ;

    /// Hides the partial file the spooler made (#613).
    fn hide(path: &std::path::Path) -> bool {
        use std::os::windows::ffi::OsStrExt;
        use windows_sys::Win32::Storage::FileSystem::{FILE_ATTRIBUTE_HIDDEN, SetFileAttributesW};
        let w: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
        // SAFETY: a NUL-terminated path.
        #[allow(unsafe_code)]
        let ok = unsafe { SetFileAttributesW(w.as_ptr(), FILE_ATTRIBUTE_HIDDEN) };
        ok != 0
    }

    /// Deletes `job` from the queue and waits (at most 5 s) until the
    /// spooler says it is gone.
    pub(super) fn delete_job(job: i32) {
        use windows_sys::Win32::Graphics::Printing::{
            ClosePrinter, JOB_CONTROL_DELETE, OpenPrinterW, SetJobW,
        };
        let name = printer_name();
        let mut printer = std::ptr::null_mut();
        // SAFETY: a NUL-terminated name, a live out-pointer; the job is
        // deleted and the handle closed.
        #[allow(unsafe_code)]
        unsafe {
            if OpenPrinterW(name.as_ptr(), &mut printer, std::ptr::null()) == 0 {
                return;
            }
            SetJobW(printer, job as u32, 0, std::ptr::null(), JOB_CONTROL_DELETE);
            let start = std::time::Instant::now();
            while job_state(printer, job) != Job::Gone
                && start.elapsed() < std::time::Duration::from_secs(5)
            {
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
            ClosePrinter(printer);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// #536: each dialog option id maps to its own field, and only line
    /// numbers and the header change the layout.
    #[test]
    fn option_ids_map_to_options() {
        let mut o = PrintOptions::default();
        for (i, id) in OPTION_IDS.iter().enumerate() {
            assert!(option_value(o, i), "{id} is on by default");
            let relayout = set_option(&mut o, id, false).expect("a Text³ option");
            assert!(!option_value(o, i), "{id}");
            assert_eq!(relayout, i != 1, "{id}");
        }
        assert_eq!(
            o,
            PrintOptions {
                line_numbers: false,
                syntax_colors: false,
                header_footer: false,
                preview: false,
            }
        );
        assert_eq!(set_option(&mut o, "Copies", true), None);
        assert_eq!(set_option(&mut o, "", true), None);
        // The ids are distinct.
        let mut ids = OPTION_IDS.to_vec();
        ids.dedup();
        assert_eq!(ids.len(), 3);
    }

    /// #668: only a wide cell (one wide character or emoji sequence,
    /// two columns) wider than its two columns is shrunk, to fit them.
    #[test]
    fn wide_cells_fit_two_columns() {
        let family = "👨\u{200d}👩\u{200d}👧";
        // The scale in thousandths, for a glyph `columns` wide.
        let fit = |text: &str, columns: f32| {
            wide_fit(text, 6.0, |_| columns * 6.0).map(|k| (k * 1000.0).round() as u32)
        };
        assert_eq!(fit(family, 2.75), Some(727));
        assert_eq!(fit("👍🏽", 2.5), Some(800));
        assert_eq!(fit("日", 2.2), Some(909));
        // Fits, or nearly (rounding): drawn as it is.
        assert_eq!(fit(family, 2.0), None);
        assert_eq!(fit("\u{2764}\u{fe0f}", 1.6), None);
        assert_eq!(fit("日", 2.005), None);
        // Not a wide cell: never measured.
        let never = |text: &str| wide_fit(text, 6.0, |_| unreachable!("{text:?} measured"));
        assert_eq!(never("abc"), None);
        assert_eq!(never("e\u{301}"), None);
        assert_eq!(never("日本"), None);
        assert_eq!(never("\u{2764}\u{fe0e}"), None);
    }

    /// #714 review: a bold heading with an emoji strokes its letters but
    /// not the colour emoji (Direct2D and GDI skip colour fonts).
    #[test]
    fn bold_skips_colour_emoji() {
        let text = Text::new(&PrintFont {
            size: 10.0,
            ..PrintFont::default()
        })
        .expect("DirectWrite");
        let runs = text.shape("Launch 🚀");
        assert!(
            runs.len() >= 2,
            "letters and the emoji in runs of their own"
        );
        let colour: Vec<bool> = runs
            .iter()
            .map(|r| drawn::is_colour_font(&r.face))
            .collect();
        assert!(!colour[0], "the letters are stroked");
        assert!(
            *colour.last().unwrap(),
            "the rocket is a colour glyph: {colour:?}"
        );
    }

    /// #668: DirectWrite joins an emoji ZWJ sequence (Segoe UI Emoji
    /// builds the family from a few placed glyphs, narrower than three
    /// people) and shapes a keycap; GDI selects the very face of its run.
    #[test]
    fn emoji_shapes_and_their_gdi_fonts() {
        let text = Text::new(&PrintFont {
            size: 10.0,
            ..PrintFont::default()
        })
        .expect("DirectWrite");
        let width =
            |runs: &[shaped::Run]| -> f32 { runs.iter().flat_map(|r| r.advances.iter()).sum() };
        let family = text.shape("👨\u{200d}👩\u{200d}👧");
        assert_eq!(family.len(), 1, "one run");
        assert_eq!(family[0].family, "Segoe UI Emoji");
        assert!(family[0].indices.len() <= 3, "{:?}", family[0].indices);
        let man = text.shape("👨");
        assert!(width(&family) < 1.5 * width(&man), "joined");
        assert!(!text.shape("1\u{fe0f}\u{20e3}").is_empty(), "a keycap");
        assert!(shaped_cell("😀") && shaped_cell("✅") && shaped_cell("1\u{fe0f}\u{20e3}"));
        assert!(!shaped_cell("日") && !shaped_cell("한") && !shaped_cell("\u{20000}"));
        // SAFETY: a memory DC for the screen, deleted at the end; the
        // fonts made are deleted.
        #[allow(unsafe_code)]
        unsafe {
            use windows_sys::Win32::Graphics::Gdi::{CreateCompatibleDC, DeleteDC, DeleteObject};
            let dc = CreateCompatibleDC(std::ptr::null_mut());
            assert!(!dc.is_null());
            let font = classic::run_font(dc, &family[0], -40).expect("GDI selects Segoe UI Emoji");
            DeleteObject(font);
            // By family name when DirectWrite gives no GDI description;
            // a face GDI does not have is refused.
            let mut by_name = text.shape("👨\u{200d}👩\u{200d}👧").remove(0);
            by_name.logfont = None;
            let font = classic::run_font(dc, &by_name, -40).expect("by family name");
            DeleteObject(font);
            by_name.family = "No Such Face 668".into();
            assert!(classic::run_font(dc, &by_name, -40).is_none());
            DeleteDC(dc);
        }
    }

    /// #536 (PM decision): the "Text to print" items map to all text or
    /// the selection; anything else changes nothing.
    #[test]
    fn text_to_print_items() {
        assert_eq!(selection_only(RANGE_ALL), Some(false));
        assert_eq!(selection_only(RANGE_SELECTION), Some(true));
        assert_eq!(selection_only(""), None);
        assert_eq!(selection_only("Selection"), None);
        assert!(!OPTION_IDS.contains(&RANGE_ID));
    }

    /// #557 review: the modern dialog's phases. Not asked for a task →
    /// the classic dialog; asked but not shown → failed; shown → the task
    /// ends it; after a retry or the watchdog, its events no longer count.
    #[test]
    fn modern_dialog_phases() {
        let p = Phase::default();
        assert_eq!(p.after_show(false), Some(End::RetryClassic));
        assert!(!p.request(), "no task once the job has gone");

        let p = Phase::default();
        assert!(p.request());
        assert!(!p.request(), "one task per dialog");
        assert_eq!(p.after_show(false), Some(End::Failed));
        assert_eq!(p.after_show(true), None);
        assert!(p.modern_counts());
        p.retry();
        assert!(!p.modern_counts(), "late events after a retry");

        let p = Phase::default();
        assert!(p.time_out());
        assert!(!p.request(), "a late request after the watchdog");
        assert_eq!(p.after_show(false), None, "the cancelled show call");
        assert!(!p.modern_counts());

        let p = Phase::default();
        assert!(p.request());
        assert!(!p.time_out(), "the dialog asked in time");
        assert!(p.modern_counts());
    }

    /// #557 review: the watchdog takes over only when the dialog did not
    /// ask for its task in time (a short wait stands in for 10 s).
    #[test]
    fn watchdog_takes_over_only_without_a_request() {
        use std::sync::atomic::AtomicUsize;
        let wait = std::time::Duration::from_millis(30);
        let fired = Arc::new(AtomicUsize::new(0));
        let silent = Arc::new(Phase::default());
        let f = fired.clone();
        watchdog(silent.clone(), wait, move || {
            f.fetch_add(1, Ordering::SeqCst);
        })
        .unwrap()
        .join()
        .unwrap();
        assert_eq!(fired.load(Ordering::SeqCst), 1);
        assert!(!silent.request());

        let asked = Arc::new(Phase::default());
        assert!(asked.request());
        let f = fired.clone();
        watchdog(asked, wait, move || {
            f.fetch_add(1, Ordering::SeqCst);
        })
        .unwrap()
        .join()
        .unwrap();
        assert_eq!(fired.load(Ordering::SeqCst), 1, "asked in time");
    }

    /// #612 review: paper sizes the PDF printer knows by number, either
    /// way round; others are custom.
    #[test]
    fn paper_numbers() {
        use super::classic::paper_number;
        assert_eq!(paper_number(A4), Some(9));
        assert_eq!(paper_number(LETTER), Some(1));
        assert_eq!(paper_number((1344.0, 816.0)), Some(5), "Legal, landscape");
        assert_eq!(paper_number((1122.0, 1587.0)), Some(8), "A3");
        assert_eq!(paper_number((500.0, 700.0)), None);
    }

    /// #536: margins are 0.5 in, or the printer's unprintable edge where it
    /// is wider; a missing or impossible printable area is ignored.
    #[test]
    fn margins_follow_the_printable_area() {
        let g = Geom::new(A4, None);
        assert_eq!((g.left, g.top), (SIDE, SIDE));
        assert!((g.width - (A4.0 - 2.0 * SIDE)).abs() < 0.01);
        let edge = Geom::new(A4, Some((60.0, 10.0, A4.0 - 120.0, A4.1 - 20.0)));
        assert_eq!((edge.left, edge.top), (60.0, SIDE));
        assert!((edge.width - (A4.0 - 120.0)).abs() < 0.01);
        let bad = Geom::new(A4, Some((0.0, 0.0, A4.0 * 2.0, A4.1)));
        assert_eq!(bad, g);
        // 10 pt Consolas-like metrics (5.5 pt advance): 95 columns on A4.
        let m = Metrics {
            advance: 7.33,
            line: 16.0,
            baseline: 12.0,
            row_points: 12.0,
        };
        let (cols, rows) = grid(&g, &m, true);
        assert_eq!(cols, 95);
        let (_, without) = grid(&g, &m, false);
        assert_eq!(rows + DECOR_ROWS, without);
    }

    /// #677: rows are counted in points, so a fractional DIP row loses no
    /// row to `f32` rounding.
    #[test]
    fn rows_are_counted_in_points() {
        // 936 DIPs are 702 pt: 54 rows of 13 pt exactly.
        assert_eq!(rows_that_fit(936.0, 13.0), 54);
        assert!(((936.0f32 / (13.0f32 * 96.0 / 72.0)).floor() as usize) < 54);
        assert_eq!(rows_that_fit(935.9, 13.0), 53);
        // Every height from 500 to 1200 pt, with 11 and 13 pt rows.
        for pt in 500..=1200 {
            for row in [11.0, 13.0] {
                let dip = (f64::from(pt) * 96.0 / 72.0) as f32;
                assert_eq!(
                    rows_that_fit(dip, row),
                    (f64::from(pt) / row).floor() as usize,
                    "{pt} pt, {row}"
                );
            }
        }
    }

    /// #536: the Pages option's custom ranges choose pages, in order and
    /// within the document; none prints all.
    #[test]
    fn page_ranges() {
        assert_eq!(pages_in(&[], 3), vec![0, 1, 2]);
        assert_eq!(pages_in(&[(2, 3)], 5), vec![1, 2]);
        assert_eq!(pages_in(&[(1, 1), (4, 9)], 5), vec![0, 3, 4]);
        // Out of the document: nothing, never everything.
        assert_eq!(pages_in(&[(7, 9)], 5), Vec::<usize>::new());
    }
}
