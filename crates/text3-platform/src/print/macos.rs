//! macOS printing: `NSPrintOperation` with a paginating `NSView`
//! (docs/adr/0005-printing.md).
//!
//! Threads. The operation runs with `setCanSpawnSeparateThread:YES`, so
//! AppKit calls the view's `knowsPageRange:`, `rectForPage:` and
//! `drawRect:` on the main thread for the panel's preview and on the
//! operation's own thread while it spools the job, and calls the
//! delegate there too. Everything those methods read is therefore
//! `Send + Sync` and behind a mutex: the page source (a snapshot), the
//! options, the font as a Core Text descriptor (Core Text's font objects
//! are thread-safe) and plain numbers. The print info comes from the
//! running operation, never from main-thread state. The delegate hands
//! the end of the job to the main thread with
//! `performSelectorOnMainThread:`, which updates the shared print info and
//! calls the caller's `done` there.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

use objc2::rc::Retained;
use objc2::runtime::{AnyClass, AnyObject, Bool, NSObject, NSObjectProtocol};
use objc2::{
    AnyThread, DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send, sel,
};
use objc2_app_kit::{
    NSAffineTransformNSAppKitAdditions, NSAttributedStringNSStringDrawing, NSBackingStoreType,
    NSButton, NSColor, NSControlStateValueOn, NSFont, NSFontAttributeName,
    NSForegroundColorAttributeName, NSGraphicsContext, NSLayoutAttribute, NSPrintAllPages,
    NSPrintCancelJob, NSPrintCopies, NSPrintFirstPage, NSPrintInfo, NSPrintJobSavingURL,
    NSPrintLastPage, NSPrintOperation, NSPrintPanelAccessorizing,
    NSPrintPanelAccessorySummaryItemDescriptionKey, NSPrintPanelAccessorySummaryItemNameKey,
    NSPrintPanelAccessorySummaryKey, NSPrintPanelOptions, NSPrintSaveJob, NSPrintSpoolJob,
    NSRectFill, NSStackView, NSUserInterfaceLayoutOrientation, NSView, NSViewController, NSWindow,
    NSWindowStyleMask,
};
use objc2_core_foundation::{CFArray, CFData, CFRetained, CFString};
use objc2_core_text::{CTFont, CTFontDescriptor, CTFontOrientation, CTFontUIFontType};
use objc2_foundation::{
    NSAffineTransform, NSArray, NSAttributedString, NSAttributedStringKey, NSCalendar,
    NSCalendarUnit, NSCopying, NSDate, NSDictionary, NSEdgeInsets, NSInteger, NSNumber, NSPoint,
    NSRange, NSRect, NSRunLoop, NSSet, NSSize, NSString, NSURL,
};

use super::{
    BUSY, DECOR_RGB, DECOR_ROWS, Destination, DrawnKey, End, Item, Job, LayoutKey, Outcome,
    Prelaid, PrintError, PrintFont, PrintOptions, PrintSource, Run, TextRun,
};

/// The side margin Text³ asks for: 0.5 in (PM decision on #540: about 82
/// columns of text on A4 at 10 pt next to the line numbers).
const SIDE: f64 = 36.0;

/// A Core Text font descriptor that can cross threads.
#[derive(Clone)]
struct Desc(CFRetained<CTFontDescriptor>);

// SAFETY: Core Text's font objects (CTFont, CTFontDescriptor) are
// immutable and documented thread-safe: "Font objects (CTFont,
// CTFontDescriptor, and associated objects) can be used simultaneously by
// multiple operations, work queues, or threads" (Core Text Programming
// Guide, Thread Safety).
#[allow(unsafe_code)]
unsafe impl Send for Desc {}
// SAFETY: as above.
#[allow(unsafe_code)]
unsafe impl Sync for Desc {}

/// A drawn page's font (#532): font file data as Core Graphics reads it
/// (the default instance of a variable font, as egui measured it), else a
/// descriptor.
#[derive(Clone)]
enum Face {
    Graphics(Graphics),
    Desc(Desc),
}

/// A Core Graphics font that can cross threads.
#[derive(Clone)]
struct Graphics(CFRetained<objc2_core_graphics::CGFont>);

// SAFETY: CGFont objects are immutable once made; Quartz documents its
// object types other than contexts as safe to use from any thread.
#[allow(unsafe_code)]
unsafe impl Send for Graphics {}
// SAFETY: as above.
#[allow(unsafe_code)]
unsafe impl Sync for Graphics {}

fn face(f: &PrintFont) -> Face {
    if f.bytes().is_some_and(|(_, i)| i == 0)
        && let Some(data) = shared_data(f)
        && let Some(cg) = objc2_core_graphics::CGDataProvider::with_cf_data(Some(&data))
            .and_then(|p| objc2_core_graphics::CGFont::with_data_provider(&p))
    {
        return Face::Graphics(Graphics(cg));
    }
    Face::Desc(descriptor(f))
}

/// The font's bytes as a `CFData` without copying them (#702 review: a CJK
/// collection is tens of MB): the `CFData` keeps a reference to the shared
/// bytes, released by its deallocator when Core Text lets the data go.
fn shared_data(f: &PrintFont) -> Option<CFRetained<CFData>> {
    use objc2_core_foundation::{CFAllocator, CFAllocatorContext};
    let (bytes, _) = f.data.as_ref()?;
    let slice = (**bytes).as_ref();
    if slice.is_empty() {
        return None;
    }
    use std::ffi::c_void;
    /// Drops the reference `info` holds.
    // SAFETY: called by Core Foundation only, with the `info` given below.
    #[allow(unsafe_code)]
    unsafe extern "C-unwind" fn release(_ptr: *mut c_void, info: *mut c_void) {
        // SAFETY: `info` is the `Box<FontBytes>` leaked below; Core
        // Foundation calls the deallocator once, when the CFData is freed.
        #[allow(unsafe_code)]
        drop(unsafe { Box::from_raw(info.cast::<super::FontBytes>()) });
    }
    let info = Box::into_raw(Box::new(bytes.clone())).cast::<c_void>();
    let mut context = CFAllocatorContext {
        version: 0,
        info,
        retain: None,
        release: None,
        copyDescription: None,
        allocate: None,
        reallocate: None,
        deallocate: Some(release),
        preferredSize: None,
    };
    // SAFETY: a valid context; the allocator only frees (its deallocate
    // callback drops the reference in `info`).
    #[allow(unsafe_code)]
    let Some(allocator) = (unsafe { CFAllocator::new(None, &raw mut context) }) else {
        // SAFETY: not handed to Core Foundation: still ours.
        #[allow(unsafe_code)]
        drop(unsafe { Box::from_raw(info.cast::<super::FontBytes>()) });
        return None;
    };
    // SAFETY: the bytes stay valid while `info`'s reference lives, which
    // the deallocator drops only when the CFData no longer needs them.
    #[allow(unsafe_code)]
    let data = unsafe {
        CFData::with_bytes_no_copy(None, slice.as_ptr(), slice.len() as isize, Some(&allocator))
    };
    if data.is_none() {
        // SAFETY: Core Foundation did not take the bytes.
        #[allow(unsafe_code)]
        drop(unsafe { Box::from_raw(info.cast::<super::FontBytes>()) });
    }
    data
}

/// Font metrics in points: the column advance, the row height (rounded
/// up) and the space above the glyphs inside a row.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Metrics {
    advance: f64,
    line: f64,
    pad: f64,
}

fn descriptor(f: &PrintFont) -> Desc {
    described(f).0
}

/// [`descriptor`], and whether it is the font's data (not a font Core Text
/// found by name or substituted): only then are the data's metrics the
/// drawn font's (#677).
fn described(f: &PrintFont) -> (Desc, bool) {
    if let (Some(data), Some((_, index))) = (shared_data(f), f.bytes())
        && let Some(d) = descriptor_from_data(&data, index)
    {
        return (Desc(d), true);
    }
    (by_name_or_default(f), false)
}

fn by_name_or_default(f: &PrintFont) -> Desc {
    if let Some(name) = f.family.as_deref() {
        let cf = CFString::from_str(name);
        // SAFETY: a valid CFString; the size is ignored for matching.
        #[allow(unsafe_code)]
        let d = unsafe { CTFontDescriptor::with_name_and_size(&cf, f.size) };
        // SAFETY: a valid descriptor; no matrix.
        #[allow(unsafe_code)]
        let font = unsafe { CTFont::with_font_descriptor(&d, f.size, std::ptr::null()) };
        // SAFETY: a valid font.
        #[allow(unsafe_code)]
        let family = unsafe { font.family_name() }.to_string();
        // Core Text substitutes a default font for an unknown name.
        if family.eq_ignore_ascii_case(name) {
            return Desc(d);
        }
    }
    // SAFETY: a valid UI font type; no language.
    #[allow(unsafe_code)]
    let font =
        unsafe { CTFont::new_ui_font_for_language(CTFontUIFontType::UserFixedPitch, f.size, None) };
    let font = font.unwrap_or_else(|| {
        let cf = CFString::from_str("Menlo");
        // SAFETY: a valid CFString.
        #[allow(unsafe_code)]
        let d = unsafe { CTFontDescriptor::with_name_and_size(&cf, f.size) };
        // SAFETY: a valid descriptor; no matrix.
        #[allow(unsafe_code)]
        unsafe {
            CTFont::with_font_descriptor(&d, f.size, std::ptr::null())
        }
    });
    // SAFETY: a valid font.
    #[allow(unsafe_code)]
    Desc(unsafe { font.font_descriptor() })
}

/// The descriptor of face `index` in font file `data`; `None` when the
/// data holds no font. Face 0 is the file's default face: for a variable
/// font (Inconsolata) the list of descriptors starts with its first named
/// instance (`UltraCondensed ExtraLight`), not the default one (#636).
fn descriptor_from_data(data: &CFData, index: u32) -> Option<CFRetained<CTFontDescriptor>> {
    if index == 0 {
        // SAFETY: `data` is a valid CFData; the result is a descriptor or
        // None.
        #[allow(unsafe_code)]
        return unsafe { objc2_core_text::CTFontManagerCreateFontDescriptorFromData(data) };
    }
    // SAFETY: `data` is a valid CFData; the result is a (maybe empty)
    // CFArray of CTFontDescriptors.
    #[allow(unsafe_code)]
    let list: CFRetained<CFArray> =
        unsafe { objc2_core_text::CTFontManagerCreateFontDescriptorsFromData(data) };
    let count = list.count();
    if count <= 0 {
        return None;
    }
    let i = (index as isize).min(count - 1);
    // SAFETY: `i` is within the array; its values are CTFontDescriptors,
    // retained here for as long as the result lives.
    #[allow(unsafe_code)]
    unsafe {
        let ptr = list.value_at_index(i) as *const CTFontDescriptor;
        ptr.as_ref()
            .map(|d| CFRetained::retain(std::ptr::NonNull::from(d)))
    }
}

fn ct_font(d: &Desc, size: f64) -> CFRetained<CTFont> {
    // SAFETY: a valid descriptor; no matrix.
    #[allow(unsafe_code)]
    unsafe {
        CTFont::with_font_descriptor(&d.0, size, std::ptr::null())
    }
}

/// The `NSFont` for a Core Text font (toll-free bridged).
fn ns_font(f: &CTFont) -> &NSFont {
    // SAFETY: CTFont and NSFont are toll-free bridged; the reference lives
    // as long as `f`.
    #[allow(unsafe_code)]
    unsafe {
        &*(f as *const CTFont).cast::<NSFont>()
    }
}

fn metrics(d: &Desc, print_font: &PrintFont, from_data: bool) -> Metrics {
    let size = print_font.size;
    let font = ct_font(d, size);
    let zero: u16 = u16::from(b'0');
    let mut glyph: u16 = 0;
    let mut adv = objc2_core_foundation::CGSize::new(0.0, 0.0);
    // SAFETY: one character and one glyph slot, both valid for the call.
    #[allow(unsafe_code)]
    let (ascent, descent, leading) = unsafe {
        font.glyphs_for_characters(
            std::ptr::NonNull::from(&zero),
            std::ptr::NonNull::from(&mut glyph),
            1,
        );
        font.advances_for_glyphs(
            CTFontOrientation::Horizontal,
            std::ptr::NonNull::from(&glyph),
            &mut adv,
            1,
        );
        (font.ascent(), font.descent(), font.leading())
    };
    let natural = ascent + descent + leading;
    // The row every system prints with (#677).
    let line = from_data
        .then(|| super::row_points(print_font))
        .flatten()
        .unwrap_or_else(|| text3_core::print::whole_points(natural));
    Metrics {
        advance: if adv.width > 0.0 {
            adv.width
        } else {
            size * 0.6
        },
        line,
        pad: (line - natural) / 2.0,
    }
}

/// Left and right margins: [`SIDE`], or more where the printer cannot
/// print that close to the edge; top and bottom from the page setup, at
/// least [`SIDE`] (G1).
fn margins(info: &NSPrintInfo) -> (f64, f64, f64, f64) {
    let paper = info.paperSize();
    let area = info.imageablePageBounds();
    let usable = area.size.width > 0.0 && area.size.width <= paper.width;
    let (min_left, min_right) = if usable {
        (
            area.origin.x.max(0.0),
            (paper.width - area.origin.x - area.size.width).max(0.0),
        )
    } else {
        (0.0, 0.0)
    };
    (
        SIDE.max(min_left),
        SIDE.max(min_right),
        info.topMargin().max(SIDE),
        info.bottomMargin().max(SIDE),
    )
}

/// A page: its text area in paper units (points inside the margins), the
/// print info's scale, and the grid of columns and rows that fits the
/// area at that scale. AppKit does not scale a view that paginates
/// itself, so the view lays out on `page / scale` and draws each page
/// under a scale transform.
#[derive(Clone, Copy, Debug)]
struct Grid {
    page: NSSize,
    scale: f64,
    cols: usize,
    rows: usize,
}

fn grid(info: &NSPrintInfo, m: Metrics, header_footer: bool) -> Grid {
    let paper = info.paperSize();
    let scale = info.scalingFactor();
    let scale = if scale.is_finite() && scale > 0.01 {
        scale
    } else {
        1.0
    };
    let w = (paper.width - info.leftMargin() - info.rightMargin()).max(72.0);
    let h = (paper.height - info.topMargin() - info.bottomMargin()).max(72.0);
    let cols = (w / scale / m.advance).floor().max(1.0) as usize;
    let decor = if header_footer { DECOR_ROWS } else { 0 };
    let rows = ((h / scale / m.line).floor() as usize)
        .saturating_sub(decor)
        .max(1);
    Grid {
        page: NSSize::new(w, h),
        scale,
        cols,
        rows,
    }
}

/// The text area of a drawn page (#532) in the units it is laid out in
/// (paper points divided by the scale): the grid's page less the header
/// and footer rows.
fn text_area(g: &Grid, m: Metrics, header_footer: bool) -> (f64, f64) {
    let decor = if header_footer {
        DECOR_ROWS as f64 * m.line
    } else {
        0.0
    };
    (
        g.page.width / g.scale,
        (g.page.height / g.scale - decor).max(m.line),
    )
}

/// The layout a source has: rows on a grid, or drawn pages (#532).
#[derive(Clone, Copy, Debug, Default)]
struct Laid {
    rows: Option<LayoutKey>,
    drawn: Option<DrawnKey>,
    pages: usize,
}

impl Laid {
    /// Lays `source` out for grid `g` unless it already is: drawn pages
    /// when the options ask for the preview and the source has them, else
    /// rows.
    fn update(
        &mut self,
        source: &mut dyn PrintSource,
        g: &Grid,
        m: Metrics,
        options: PrintOptions,
        selection_only: bool,
    ) {
        if options.preview {
            let (w, h) = text_area(g, m, options.header_footer);
            let key = (w.to_bits(), h.to_bits(), options.syntax_colors);
            if self.drawn == Some(key) {
                return;
            }
            if let Some(pages) = source.lay_out_drawn(w, h, options) {
                *self = Self {
                    rows: None,
                    drawn: Some(key),
                    pages: pages.max(1),
                };
                return;
            }
        }
        let key = (g.cols, g.rows, options.line_numbers, selection_only);
        if self.rows != Some(key) {
            let pages = source.layout(g.cols, g.rows, options, selection_only);
            *self = Self {
                rows: Some(key),
                drawn: None,
                pages: pages.max(1),
            };
        }
    }
}

pub(super) fn lay_out_for_default_paper(
    source: &mut dyn PrintSource,
    font: &PrintFont,
    options: PrintOptions,
) -> Prelaid {
    let (d, from_data) = described(font);
    let m = metrics(&d, font, from_data);
    let info: Retained<NSPrintInfo> = NSPrintInfo::sharedPrintInfo().copy();
    apply_margins(&info);
    info.setScalingFactor(1.0);
    let g = grid(&info, m, options.header_footer);
    let mut laid = Laid::default();
    laid.update(source, &g, m, options, false);
    Prelaid {
        key: laid.rows.unwrap_or_default(),
        pages: laid.pages,
        drawn: laid.drawn,
    }
}

fn apply_margins(info: &NSPrintInfo) {
    let (l, r, t, b) = margins(info);
    info.setLeftMargin(l);
    info.setRightMargin(r);
    info.setTopMargin(t);
    info.setBottomMargin(b);
}

/// Everything the view draws from: used by AppKit on the main thread
/// (preview) and on the operation's thread (printing), one at a time.
struct State {
    source: Box<dyn PrintSource>,
    font: Desc,
    size: f64,
    m: Metrics,
    /// The page's text area in paper units, and the scale it is drawn at.
    page: NSSize,
    scale: f64,
    laid: Laid,
    /// The source's fonts for drawn pages, made when first drawn.
    faces: Option<Vec<Face>>,
}

type Shared<T> = Arc<Mutex<T>>;

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

pub(crate) struct ViewIvars {
    state: Shared<State>,
    options: Shared<PrintOptions>,
}

/// The running operation's print info, on whichever thread AppKit calls.
fn current_info() -> Option<Retained<NSPrintInfo>> {
    let cls = AnyClass::get(c"NSPrintOperation")?;
    // SAFETY: `currentOperation` returns the print operation running on
    // the calling thread (AppKit keeps it per thread), or nil; it is only
    // asked for its print info, which is not tied to the main thread.
    #[allow(unsafe_code)]
    unsafe {
        let op: Option<Retained<AnyObject>> = msg_send![cls, currentOperation];
        let op = op?;
        msg_send![&*op, printInfo]
    }
}

define_class!(
    // SAFETY: NSView may be subclassed; the overridden methods keep
    // AppKit's signatures and the class does not implement Drop. AppKit
    // calls them on the operation's thread too (see the module notes);
    // they touch only the `Send + Sync` ivars and objects made on the
    // calling thread.
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "Text3PrintView"]
    #[ivars = ViewIvars]
    struct PrintView;

    impl PrintView {
        #[unsafe(method(isFlipped))]
        fn is_flipped(&self) -> bool {
            true
        }

        // SAFETY: AppKit passes a valid NSRange pointer to fill.
        #[unsafe(method(knowsPageRange:))]
        fn knows_page_range(&self, range: *mut NSRange) -> bool {
            let pages = self.paginate();
            if !range.is_null() {
                // SAFETY: checked non-null; AppKit owns the storage.
                #[allow(unsafe_code)]
                unsafe {
                    *range = NSRange::new(1, pages);
                }
            }
            true
        }

        #[unsafe(method(rectForPage:))]
        fn rect_for_page(&self, page: NSInteger) -> NSRect {
            let s = lock(&self.ivars().state);
            let n = (page.max(1) - 1) as f64;
            NSRect::new(NSPoint::new(0.0, n * s.page.height), s.page)
        }

        #[unsafe(method(drawRect:))]
        fn draw_rect(&self, dirty: NSRect) {
            self.draw_page(dirty);
        }
    }
);

impl PrintView {
    fn new(mtm: MainThreadMarker, ivars: ViewIvars) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(ivars);
        let frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1.0, 1.0));
        // SAFETY: NSView's designated initialiser on a fresh instance.
        #[allow(unsafe_code)]
        unsafe {
            msg_send![super(this), initWithFrame: frame]
        }
    }

    /// Lays the document out for the paper, scale, options and selection
    /// of the running operation (its print info, which the panel edits);
    /// the same inputs reuse the last layout.
    fn paginate(&self) -> usize {
        let Some(info) = current_info() else {
            return lock(&self.ivars().state).laid.pages;
        };
        let options = *lock(&self.ivars().options);
        let (size, pages) = {
            let mut s = lock(&self.ivars().state);
            let g = grid(&info, s.m, options.header_footer);
            let s = &mut *s;
            let m = s.m;
            s.laid
                .update(&mut *s.source, &g, m, options, info.isSelectionOnly());
            s.page = g.page;
            s.scale = g.scale;
            (g.page, s.laid.pages)
        };
        self.setFrameSize(NSSize::new(size.width, size.height * pages as f64));
        pages
    }

    /// Draws the page that `dirty` (a page's rect) lies on. The page comes
    /// from the rect, not from the current operation's page number.
    fn draw_page(&self, dirty: NSRect) {
        let options = *lock(&self.ivars().options);
        let mut s = lock(&self.ivars().state);
        let pages = s.laid.pages.max(1);
        let mid = dirty.origin.y + dirty.size.height / 2.0;
        let page = ((mid / s.page.height).floor().max(0.0) as usize).min(pages - 1);
        let top = page as f64 * s.page.height;
        // White paper whatever the editor's theme is.
        NSColor::whiteColor().setFill();
        NSRectFill(NSRect::new(NSPoint::new(0.0, top), s.page));
        // The page's own coordinates: origin at its top-left corner, in
        // the units the layout used (paper points divided by the scale).
        NSGraphicsContext::saveGraphicsState_class();
        let t = NSAffineTransform::transform();
        t.translateXBy_yBy(0.0, top);
        t.scaleBy(s.scale);
        t.concat();
        s.draw(page, options);
        NSGraphicsContext::restoreGraphicsState_class();
    }
}

impl State {
    /// Draws page `page` in the current context, whose origin is the top
    /// left corner of the page's text area (flipped), in layout units.
    fn draw(&mut self, page: usize, options: PrintOptions) {
        let pages = self.laid.pages.max(1);
        let (w, h) = (self.page.width / self.scale, self.page.height / self.scale);
        let ct = ct_font(&self.font, self.size);
        let font = ns_font(&ct);
        let m = self.m;
        let mut first_row = 0;
        if options.header_footer {
            let d = self.source.decor(page, pages);
            draw(font, &d.left, DECOR_RGB, NSPoint::new(0.0, m.pad));
            let rw = attributed(&d.right, font, DECOR_RGB).size().width;
            draw(font, &d.right, DECOR_RGB, NSPoint::new(w - rw, m.pad));
            let fw = attributed(&d.footer, font, DECOR_RGB).size().width;
            let y = h - m.line + m.pad;
            draw(font, &d.footer, DECOR_RGB, NSPoint::new((w - fw) / 2.0, y));
            first_row = DECOR_ROWS / 2;
        }
        if self.laid.drawn.is_some() {
            let faces = self
                .faces
                .get_or_insert_with(|| self.source.fonts().iter().map(face).collect());
            let items = self.source.items(page);
            let top = first_row as f64 * m.line;
            let bottom = if options.header_footer {
                h - (DECOR_ROWS - first_row) as f64 * m.line
            } else {
                h
            };
            // Nothing drawn past the text area (#666 review).
            NSGraphicsContext::saveGraphicsState_class();
            objc2_app_kit::NSRectClip(NSRect::new(
                NSPoint::new(0.0, top),
                NSSize::new(w, (bottom - top).max(0.0)),
            ));
            draw_items(&items, faces, top);
            NSGraphicsContext::restoreGraphicsState_class();
        } else {
            for (i, row) in self.source.rows(page, options).iter().enumerate() {
                let y = (i + first_row) as f64 * m.line + m.pad;
                for Run { col, text, rgb } in row {
                    draw(font, text, *rgb, NSPoint::new(*col as f64 * m.advance, y));
                }
            }
        }
    }
}

/// Writes `source`'s pages straight into a PDF at `path` through a Core
/// Graphics PDF context, on A4 with the print path's default margins, from
/// any thread: no print operation, so tests of drawn pages (#532) need no
/// main thread. Returns the number of pages.
#[cfg(feature = "test-support")]
pub(super) fn write_pdf(
    source: Box<dyn PrintSource>,
    font: &PrintFont,
    options: PrintOptions,
    path: &std::path::Path,
) -> Option<usize> {
    use objc2_core_graphics::{
        CGContext, CGPDFContextBeginPage, CGPDFContextClose, CGPDFContextCreateWithURL,
        CGPDFContextEndPage,
    };
    let (paper_w, paper_h) = (595.28, 841.89);
    // NSPrintInfo's default top and bottom margins, Text³'s sides.
    let (side, top_margin) = (SIDE, 72.0);
    let (desc, from_data) = described(font);
    let m = metrics(&desc, font, from_data);
    let page = NSSize::new(paper_w - 2.0 * side, paper_h - 2.0 * top_margin);
    let decor = if options.header_footer { DECOR_ROWS } else { 0 };
    let g = Grid {
        page,
        scale: 1.0,
        cols: (page.width / m.advance).floor().max(1.0) as usize,
        rows: ((page.height / m.line).floor() as usize)
            .saturating_sub(decor)
            .max(1),
    };
    let mut state = State {
        source,
        font: desc,
        size: font.size,
        m,
        page,
        scale: 1.0,
        laid: Laid::default(),
        faces: None,
    };
    state.laid.update(&mut *state.source, &g, m, options, false);
    let url = NSURL::fileURLWithPath(&NSString::from_str(&path.to_string_lossy()));
    // SAFETY: NSURL and CFURL are toll-free bridged; the reference lives as
    // long as `url`.
    #[allow(unsafe_code)]
    let cf = unsafe { &*(&*url as *const NSURL).cast::<objc2_core_foundation::CFURL>() };
    let media = objc2_core_foundation::CGRect::new(
        objc2_core_foundation::CGPoint::new(0.0, 0.0),
        objc2_core_foundation::CGSize::new(paper_w, paper_h),
    );
    // SAFETY: a valid file URL and media box; no auxiliary dictionary.
    #[allow(unsafe_code)]
    let ctx = unsafe { CGPDFContextCreateWithURL(Some(cf), &media, None) }?;
    let ns = NSGraphicsContext::graphicsContextWithCGContext_flipped(&ctx, true);
    let pages = state.laid.pages;
    for page in 0..pages {
        // SAFETY: a PDF context; no page dictionary.
        #[allow(unsafe_code)]
        unsafe {
            CGPDFContextBeginPage(Some(&ctx), None);
        }
        NSGraphicsContext::saveGraphicsState_class();
        NSGraphicsContext::setCurrentContext(Some(&ns));
        // Flipped, with the origin at the text area's top left corner.
        CGContext::translate_ctm(Some(&ctx), side, paper_h - top_margin);
        CGContext::scale_ctm(Some(&ctx), 1.0, -1.0);
        state.draw(page, options);
        NSGraphicsContext::restoreGraphicsState_class();
        CGPDFContextEndPage(Some(&ctx));
    }
    CGPDFContextClose(Some(&ctx));
    Some(pages)
}

/// Draws a drawn page's items (#532) with their text area's top at `top`,
/// in the page's flipped coordinates.
fn draw_items(items: &[Item], faces: &[Face], top: f64) {
    let mut fonts: std::collections::HashMap<(usize, u32, bool), CFRetained<CTFont>> =
        std::collections::HashMap::new();
    let pt = |x: f32, y: f32| NSPoint::new(f64::from(x), top + f64::from(y));
    let rect = |r: &super::Area| {
        NSRect::new(
            pt(r[0], r[1]),
            NSSize::new(f64::from(r[2] - r[0]), f64::from(r[3] - r[1])),
        )
    };
    for item in items {
        match item {
            Item::Text(run) => {
                let Some(face) = faces.get(run.font).or_else(|| faces.first()) else {
                    continue;
                };
                let font = fonts
                    .entry((run.font, run.size.to_bits(), run.italic))
                    .or_insert_with(|| styled_font(face, f64::from(run.size), run.italic));
                draw_run(ns_font(font), run, pt(run.x, run.y));
            }
            Item::Rect {
                rect: r,
                radius,
                fill,
                stroke,
            } => {
                let r = rect(r);
                let radius = f64::from(*radius);
                let path = objc2_app_kit::NSBezierPath::bezierPathWithRoundedRect_xRadius_yRadius(
                    r, radius, radius,
                );
                paint(&path, *fill, *stroke);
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
                let path = objc2_app_kit::NSBezierPath::bezierPath();
                path.moveToPoint(pt(first[0], first[1]));
                for p in rest {
                    path.lineToPoint(pt(p[0], p[1]));
                }
                if *closed {
                    path.closePath();
                }
                paint(&path, if *closed { *fill } else { None }, *stroke);
            }
            Item::Image { rect: r, image } => draw_image(image, rect(r)),
            Item::Link { rect: r, url } => link(url, rect(r)),
        }
    }
}

fn rgba_colour(c: super::Rgba) -> Retained<NSColor> {
    let f = |v: u8| f64::from(v) / 255.0;
    NSColor::colorWithSRGBRed_green_blue_alpha(f(c[0]), f(c[1]), f(c[2]), f(c[3]))
}

fn paint(
    path: &objc2_app_kit::NSBezierPath,
    fill: Option<super::Rgba>,
    stroke: Option<(f32, super::Rgba)>,
) {
    if let Some(c) = fill {
        rgba_colour(c).setFill();
        path.fill();
    }
    if let Some((w, c)) = stroke.filter(|(w, _)| *w > 0.0) {
        rgba_colour(c).setStroke();
        path.setLineWidth(f64::from(w));
        path.stroke();
    }
}

/// The face at `size`, slanted for italic (as egui draws it: the
/// advances stay those of the upright face).
fn styled_font(f: &Face, size: f64, italic: bool) -> CFRetained<CTFont> {
    let skew = objc2_core_foundation::CGAffineTransform {
        a: 1.0,
        b: 0.0,
        c: 0.2,
        d: 1.0,
        tx: 0.0,
        ty: 0.0,
    };
    let matrix: *const objc2_core_foundation::CGAffineTransform =
        if italic { &skew } else { std::ptr::null() };
    // SAFETY: a valid font or descriptor, and a matrix that lives for the
    // call (or none).
    #[allow(unsafe_code)]
    unsafe {
        match f {
            Face::Graphics(g) => CTFont::with_graphics_font(&g.0, size, matrix, None),
            Face::Desc(d) => CTFont::with_font_descriptor(&d.0, size, matrix),
        }
    }
}

/// Draws a run with its baseline starting at `at` (flipped view), bold as
/// a stroked outline, which keeps the advances the layout measured.
fn draw_run(font: &NSFont, run: &TextRun, at: NSPoint) {
    use objc2_app_kit::{
        NSAttributedStringNSExtendedStringDrawing, NSStringDrawingOptions,
        NSStrokeColorAttributeName, NSStrokeWidthAttributeName,
    };
    if run.text.is_empty() {
        return;
    }
    let colour = rgba_colour(run.rgba);
    let width = NSNumber::new_f64(-4.0);
    // SAFETY: AppKit's attribute name statics are valid NSStrings.
    #[allow(unsafe_code)]
    let (font_key, colour_key, stroke_key, stroke_colour_key) = unsafe {
        (
            NSFontAttributeName,
            NSForegroundColorAttributeName,
            NSStrokeWidthAttributeName,
            NSStrokeColorAttributeName,
        )
    };
    let mut keys: Vec<&NSAttributedStringKey> = vec![font_key, colour_key];
    let mut values: Vec<&AnyObject> = vec![font.as_ref(), colour.as_ref()];
    if run.bold {
        keys.extend([stroke_key, stroke_colour_key]);
        values.extend([width.as_ref() as &AnyObject, colour.as_ref()]);
    }
    let attrs = NSDictionary::from_slices(&keys, &values);
    // SAFETY: the values are an NSFont, NSColors and an NSNumber, the types
    // these attribute names take.
    #[allow(unsafe_code)]
    let text =
        unsafe { NSAttributedString::new_with_attributes(&NSString::from_str(&run.text), &attrs) };
    // Narrowed to the width the layout measured when the font draws it
    // wider (its tracking or optical size differ from egui's).
    let drawn = text.size().width;
    let fit = f64::from(run.width);
    let squeeze = if fit > 0.0 && drawn > fit * 1.005 {
        (fit / drawn).max(0.5)
    } else {
        1.0
    };
    let moved = run.angle != 0.0 || squeeze < 1.0;
    if moved {
        NSGraphicsContext::saveGraphicsState_class();
        let t = NSAffineTransform::transform();
        t.translateXBy_yBy(at.x, at.y);
        t.rotateByRadians(f64::from(run.angle));
        t.scaleXBy_yBy(squeeze, 1.0);
        t.concat();
    }
    let origin = if moved { NSPoint::new(0.0, 0.0) } else { at };
    // Without "uses line fragment origin" the rectangle's origin is the
    // start of the baseline.
    text.drawWithRect_options_context(
        NSRect::new(origin, NSSize::new(0.0, 0.0)),
        NSStringDrawingOptions(0),
        None,
    );
    if moved {
        NSGraphicsContext::restoreGraphicsState_class();
    }
}

/// The current graphics context's Core Graphics context.
fn cg_context() -> Option<Retained<objc2_core_graphics::CGContext>> {
    NSGraphicsContext::currentContext().map(|c| c.CGContext())
}

/// Draws `image` into `r` (flipped view: upright).
fn draw_image(image: &super::Bitmap, r: NSRect) {
    use objc2_core_graphics::{
        CGBitmapInfo, CGColorRenderingIntent, CGColorSpace, CGContext, CGDataProvider, CGImage,
        CGImageAlphaInfo,
    };
    let (w, h) = (image.width as usize, image.height as usize);
    if w == 0 || h == 0 || image.rgba.len() < w * h * 4 {
        return;
    }
    let Some(cg) = cg_context() else {
        return;
    };
    let data = CFData::from_bytes(&image.rgba[..w * h * 4]);
    let Some(provider) = CGDataProvider::with_cf_data(Some(&data)) else {
        return;
    };
    let Some(space) = CGColorSpace::new_device_rgb() else {
        return;
    };
    // SAFETY: `provider` holds w × h × 4 bytes of RGBA8 rows, as the
    // sizes and the (unpremultiplied, alpha last) format say.
    #[allow(unsafe_code)]
    let Some(img) = (unsafe {
        CGImage::new(
            w,
            h,
            8,
            32,
            w * 4,
            Some(&space),
            CGBitmapInfo(CGImageAlphaInfo::Last.0),
            Some(&provider),
            std::ptr::null(),
            true,
            CGColorRenderingIntent::RenderingIntentDefault,
        )
    }) else {
        return;
    };
    CGContext::save_g_state(Some(&cg));
    CGContext::translate_ctm(Some(&cg), r.origin.x, r.origin.y + r.size.height);
    CGContext::scale_ctm(Some(&cg), 1.0, -1.0);
    let at = objc2_core_foundation::CGRect::new(
        objc2_core_foundation::CGPoint::new(0.0, 0.0),
        objc2_core_foundation::CGSize::new(r.size.width, r.size.height),
    );
    CGContext::draw_image(Some(&cg), at, Some(&img));
    CGContext::restore_g_state(Some(&cg));
}

/// Makes `r` a link to `url` in a PDF (the print system's and exports'
/// contexts are PDF contexts; elsewhere this does nothing).
fn link(url: &str, r: NSRect) {
    use objc2_core_graphics::{CGContext, CGPDFContextSetURLForRect};
    // The panel's preview draws to the screen: no links there.
    if NSGraphicsContext::currentContextDrawingToScreen() {
        return;
    }
    let Some(cg) = cg_context() else {
        return;
    };
    let Some(url) = NSURL::URLWithString(&NSString::from_str(url)) else {
        return;
    };
    // SAFETY: NSURL and CFURL are toll-free bridged; the reference lives
    // as long as `url`.
    #[allow(unsafe_code)]
    let cf = unsafe { &*(&*url as *const NSURL).cast::<objc2_core_foundation::CFURL>() };
    // The rectangle in the PDF page's own (default user) space.
    let device = CGContext::convert_rect_to_device_space(Some(&cg), r);
    CGPDFContextSetURLForRect(Some(&cg), cf, device);
}

fn colour(rgb: [u8; 3]) -> Retained<NSColor> {
    let c = |v: u8| f64::from(v) / 255.0;
    NSColor::colorWithSRGBRed_green_blue_alpha(c(rgb[0]), c(rgb[1]), c(rgb[2]), 1.0)
}

fn attributed(text: &str, font: &NSFont, rgb: [u8; 3]) -> Retained<NSAttributedString> {
    let colour = colour(rgb);
    // SAFETY: AppKit's attribute name statics are valid NSStrings.
    #[allow(unsafe_code)]
    let keys: [&NSAttributedStringKey; 2] =
        unsafe { [NSFontAttributeName, NSForegroundColorAttributeName] };
    let values: [&AnyObject; 2] = [font.as_ref(), colour.as_ref()];
    let attrs = NSDictionary::from_slices(&keys, &values);
    // SAFETY: the values are an NSFont and an NSColor, the types these
    // attribute names take.
    #[allow(unsafe_code)]
    unsafe {
        NSAttributedString::new_with_attributes(&NSString::from_str(text), &attrs)
    }
}

/// Draws `text` with its top-left corner at `at` (flipped view). AppKit
/// substitutes a fallback font for characters the font lacks.
fn draw(font: &NSFont, text: &str, rgb: [u8; 3], at: NSPoint) {
    if !text.is_empty() {
        attributed(text, font, rgb).drawAtPoint(at);
    }
}

// The accessory view: Text³'s three options in the print panel.

pub(crate) struct AccessoryIvars {
    options: Shared<PrintOptions>,
    labels: super::Labels,
    boxes: std::cell::RefCell<Vec<Retained<NSButton>>>,
    /// The Markdown choice (Source, Preview), for a Markdown job (#532).
    markdown: std::cell::RefCell<Option<Retained<objc2_app_kit::NSPopUpButton>>>,
    /// The Export as PDF panel's "Selection only", after the options.
    extra: Option<Retained<NSButton>>,
    /// The print panel and its options, to take "Selection" away while
    /// the preview is chosen (a selection is source text).
    panel: std::cell::RefCell<
        Option<(
            objc2::rc::Weak<objc2_app_kit::NSPrintPanel>,
            NSPrintPanelOptions,
        )>,
    >,
}

define_class!(
    // SAFETY: NSViewController may be subclassed; the methods keep
    // AppKit's signatures and the class does not implement Drop. The
    // panel uses it on the main thread only.
    #[unsafe(super(NSViewController))]
    #[thread_kind = MainThreadOnly]
    #[name = "Text3PrintAccessory"]
    #[ivars = AccessoryIvars]
    struct Accessory;

    impl Accessory {
        #[unsafe(method(toggleOption:))]
        fn toggle_option(&self, _sender: Option<&AnyObject>) {
            let i = self.ivars();
            let on: Vec<bool> = i
                .boxes
                .borrow()
                .iter()
                .map(|b| b.state() == NSControlStateValueOn)
                .collect();
            let preview = i
                .markdown
                .borrow()
                .as_ref()
                .is_some_and(|p| p.indexOfSelectedItem() == 1);
            // Line numbers and a selection do not apply to the preview
            // (G1 on #532).
            if let Some(b) = i.boxes.borrow().first() {
                b.setEnabled(!preview);
            }
            if let Some(b) = &i.extra {
                b.setEnabled(!preview);
            }
            if let Some((panel, shows)) = &*i.panel.borrow()
                && let Some(panel) = panel.load()
                && shows.contains(NSPrintPanelOptions::ShowsPrintSelection)
            {
                let mut now = *shows;
                if preview {
                    now.remove(NSPrintPanelOptions::ShowsPrintSelection);
                }
                panel.setOptions(now);
            }
            if let [line_numbers, syntax_colors, header_footer] = on[..] {
                *lock(&i.options) = PrintOptions {
                    line_numbers,
                    syntax_colors,
                    header_footer,
                    preview,
                };
            }
            // The panel observes this key path with KVO (below) and redraws
            // its preview when it changes; `representedObject` is
            // KVO-compliant.
            let bits = on
                .iter()
                .chain([&preview])
                .enumerate()
                .fold(0, |n, (k, b)| n | (isize::from(*b) << k));
            let n = NSNumber::new_isize(bits);
            // SAFETY: representedObject takes any object.
            #[allow(unsafe_code)]
            unsafe {
                self.setRepresentedObject(Some(&n));
            }
        }
    }

    unsafe impl NSObjectProtocol for Accessory {}

    unsafe impl NSPrintPanelAccessorizing for Accessory {
        #[unsafe(method_id(localizedSummaryItems))]
        fn localized_summary_items(
            &self,
        ) -> Retained<NSArray<NSDictionary<NSPrintPanelAccessorySummaryKey, NSString>>> {
            let i = self.ivars();
            let o = *lock(&i.options);
            let markdown = i.markdown.borrow().is_some();
            let mut on: Vec<&str> = [
                o.line_numbers && !(markdown && o.preview),
                o.syntax_colors,
                o.header_footer,
            ]
            .iter()
            .zip(&i.labels.options)
            .filter(|(on, _)| **on)
            .map(|(_, l)| l.as_str())
            .collect();
            if markdown {
                // "Preview" or "Source" first: it decides what prints.
                on.insert(0, &i.labels.markdown[if o.preview { 3 } else { 2 }]);
            }
            let text = if on.is_empty() {
                "–".to_owned()
            } else {
                on.join(", ")
            };
            // SAFETY: AppKit's summary key statics are valid NSStrings.
            #[allow(unsafe_code)]
            let keys: [&NSPrintPanelAccessorySummaryKey; 2] = unsafe {
                [
                    NSPrintPanelAccessorySummaryItemNameKey,
                    NSPrintPanelAccessorySummaryItemDescriptionKey,
                ]
            };
            let name = NSString::from_str(&i.labels.summary);
            let value = NSString::from_str(&text);
            let item = NSDictionary::from_slices(&keys, &[&*name, &*value]);
            NSArray::from_retained_slice(&[item])
        }

        #[unsafe(method_id(keyPathsForValuesAffectingPreview))]
        fn key_paths_for_values_affecting_preview(&self) -> Retained<NSSet<NSString>> {
            NSSet::from_retained_slice(&[NSString::from_str("representedObject")])
        }
    }
);

impl Accessory {
    fn new(
        mtm: MainThreadMarker,
        options: Shared<PrintOptions>,
        labels: super::Labels,
        markdown: bool,
        extra: Option<Retained<NSButton>>,
    ) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(AccessoryIvars {
            options,
            labels,
            boxes: std::cell::RefCell::new(Vec::new()),
            markdown: std::cell::RefCell::new(None),
            extra: extra.clone(),
            panel: std::cell::RefCell::new(None),
        });
        // SAFETY: NSViewController's designated initialiser; no nib.
        #[allow(unsafe_code)]
        let this: Retained<Self> = unsafe {
            msg_send![super(this), initWithNibName: None::<&NSString>, bundle: None::<&AnyObject>]
        };
        let o = *lock(&this.ivars().options);
        let mut boxes = Vec::new();
        for (label, on) in this.ivars().labels.options.iter().zip([
            o.line_numbers,
            o.syntax_colors,
            o.header_footer,
        ]) {
            // SAFETY: `this` implements `toggleOption:` and outlives the
            // button (the controller owns the view).
            #[allow(unsafe_code)]
            let b = unsafe {
                NSButton::checkboxWithTitle_target_action(
                    &NSString::from_str(label),
                    Some(&this),
                    Some(sel!(toggleOption:)),
                    mtm,
                )
            };
            b.setState(if on { NSControlStateValueOn } else { 0 });
            boxes.push(b);
        }
        let mut views: Vec<Retained<NSView>> = Vec::new();
        if markdown {
            let (row, popup) = markdown_choice(mtm, &this.ivars().labels.markdown, o.preview);
            // SAFETY: `this` implements `toggleOption:` and outlives the
            // pop-up (the controller owns the view).
            #[allow(unsafe_code)]
            unsafe {
                popup.setTarget(Some(&this));
                popup.setAction(Some(sel!(toggleOption:)));
            }
            if let Some(b) = boxes.first() {
                b.setEnabled(!o.preview);
            }
            if let Some(b) = &extra {
                b.setEnabled(!o.preview);
            }
            views.push(row);
            this.ivars().markdown.replace(Some(popup));
        }
        views.extend(
            boxes
                .iter()
                .chain(&extra)
                .map(|b| Retained::into_super(Retained::into_super(b.clone()))),
        );
        this.setView(&option_stack(mtm, &views));
        this.ivars().boxes.replace(boxes);
        this
    }
}

/// The Markdown choice (#532): "Markdown:" and a pop-up of Source and
/// Preview, with `preview` chosen.
fn markdown_choice(
    mtm: MainThreadMarker,
    labels: &[String; 4],
    preview: bool,
) -> (Retained<NSView>, Retained<objc2_app_kit::NSPopUpButton>) {
    use objc2_app_kit::{NSPopUpButton, NSTextField};
    let label = NSTextField::labelWithString(&NSString::from_str(&labels[0]), mtm);
    let popup = NSPopUpButton::initWithFrame_pullsDown(
        NSPopUpButton::alloc(mtm),
        NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(120.0, 26.0)),
        false,
    );
    popup.addItemsWithTitles(&NSArray::from_retained_slice(&[
        NSString::from_str(&labels[2]),
        NSString::from_str(&labels[3]),
    ]));
    popup.selectItemAtIndex(isize::from(preview));
    // VoiceOver names the pop-up by its label.
    let name = NSString::from_str(&labels[1]);
    // SAFETY: NSView adopts NSAccessibility, whose `setAccessibilityLabel:`
    // takes an NSString.
    #[allow(unsafe_code)]
    unsafe {
        let _: () = msg_send![&*popup, setAccessibilityLabel: &*name];
    }
    let views: [&NSView; 2] = [label.as_ref(), popup.as_ref()];
    let row = NSStackView::stackViewWithViews(&NSArray::from_slice(&views), mtm);
    row.setOrientation(NSUserInterfaceLayoutOrientation::Horizontal);
    row.setSpacing(8.0);
    (Retained::into_super(row), popup)
}

/// Text³'s options stacked one per row, so longer labels widen the view.
fn option_stack(mtm: MainThreadMarker, views: &[Retained<NSView>]) -> Retained<NSStackView> {
    let views: Vec<&NSView> = views.iter().map(|v| &**v).collect();
    let stack = NSStackView::stackViewWithViews(&NSArray::from_slice(&views), mtm);
    stack.setOrientation(NSUserInterfaceLayoutOrientation::Vertical);
    stack.setAlignment(NSLayoutAttribute::Leading);
    stack.setSpacing(8.0);
    stack.setEdgeInsets(NSEdgeInsets {
        top: 12.0,
        left: 20.0,
        bottom: 12.0,
        right: 20.0,
    });
    stack
}

// The end of a sheet: AppKit calls the delegate, maybe on the operation's
// thread; it passes the end on to the main thread.

type Finish = Box<dyn FnOnce(End) + Send>;

pub(crate) struct DelegateIvars {
    /// An export: a run that did not succeed and was not cancelled by
    /// the user failed (AppKit reports both as `success = NO`).
    export: bool,
    finish: Mutex<Option<Finish>>,
    printed: AtomicBool,
}

define_class!(
    // SAFETY: NSObject has no subclassing requirements; the class does not
    // implement Drop, and its ivars are `Send + Sync`.
    #[unsafe(super(NSObject))]
    #[name = "Text3PrintDelegate"]
    #[ivars = DelegateIvars]
    struct Delegate;

    impl Delegate {
        // SAFETY: matches `printOperationDidRun:success:contextInfo:` as
        // passed to runOperationModalForWindow; `context` is the delegate
        // itself, retained once in `run_sheet` and released here.
        #[unsafe(method(printOperationDidRun:success:contextInfo:))]
        fn did_run(&self, op: &AnyObject, success: Bool, context: *mut std::ffi::c_void) {
            self.ivars().printed.store(success.as_bool(), Ordering::Release);
            // SAFETY: the operation's print info, copied (it is not tied to
            // a thread); `performSelectorOnMainThread:` retains this
            // delegate and the copy until `finishOnMain:` has run.
            #[allow(unsafe_code)]
            unsafe {
                let info: Retained<AnyObject> = msg_send![op, printInfo];
                let copy: Retained<AnyObject> = msg_send![&*info, copy];
                let _: () = msg_send![
                    self,
                    performSelectorOnMainThread: sel!(finishOnMain:),
                    withObject: &*copy,
                    waitUntilDone: false
                ];
                if !context.is_null() {
                    drop(Retained::<Delegate>::from_raw(context.cast()));
                }
            }
        }

        // SAFETY: called on the main thread by performSelectorOnMainThread
        // with the print info copy as its one argument.
        #[unsafe(method(finishOnMain:))]
        fn finish_on_main(&self, info: &NSPrintInfo) {
            let printed = self.ivars().printed.load(Ordering::Acquire);
            // SAFETY: NSPrintCancelJob is a valid disposition constant.
            #[allow(unsafe_code)]
            let cancelled = unsafe { *info.jobDisposition() == *NSPrintCancelJob };
            let end = if printed {
                End::Printed
            } else if self.ivars().export && !cancelled {
                End::Failed
            } else {
                End::Cancelled
            };
            if printed {
                // Paper, orientation and scale stay for the next print in
                // this session; not a "Save as PDF" destination or
                // "Selection only", which belong to this job.
                // SAFETY: NSPrintSpoolJob is a valid disposition constant
                // and NSPrintJobSavingURL a key of the info's dictionary.
                #[allow(unsafe_code)]
                unsafe {
                    info.setJobDisposition(NSPrintSpoolJob);
                    let d = info.dictionary();
                    d.removeObjectForKey(NSPrintJobSavingURL);
                    // All pages, one copy: the range and copies belong to
                    // this job too.
                    d.removeObjectForKey(NSPrintFirstPage);
                    d.removeObjectForKey(NSPrintLastPage);
                    d.insert(NSPrintAllPages, NSNumber::new_bool(true).as_ref() as &AnyObject);
                    d.insert(NSPrintCopies, NSNumber::new_isize(1).as_ref() as &AnyObject);
                }
                info.setSelectionOnly(false);
                NSPrintInfo::setSharedPrintInfo(info);
            }
            let finish = lock(&self.ivars().finish).take();
            BUSY.store(false, Ordering::Release);
            if let Some(f) = finish {
                f(end);
            }
        }
    }
);

pub(super) fn print(
    job: Job,
    to: Destination,
    done: Box<dyn FnOnce(Outcome) + Send>,
) -> Result<(), PrintError> {
    let mtm = MainThreadMarker::new().ok_or(PrintError::NotMainThread)?;
    if BUSY.swap(true, Ordering::AcqRel) {
        return Err(PrintError::Busy);
    }
    let (desc, from_data) = described(&job.font);
    let m = metrics(&desc, &job.font, from_data);
    let options: Shared<PrintOptions> = Arc::new(Mutex::new(job.options));
    let state = Arc::new(Mutex::new(State {
        source: job.source,
        font: desc,
        size: job.font.size,
        m,
        page: NSSize::new(1.0, 1.0),
        scale: 1.0,
        laid: job.prelaid.as_ref().map_or(
            Laid {
                pages: 1,
                ..Laid::default()
            },
            |p| Laid {
                rows: p.drawn.is_none().then_some(p.key),
                drawn: p.drawn,
                pages: p.pages,
            },
        ),
        faces: None,
    }));
    let view = PrintView::new(
        mtm,
        ViewIvars {
            state: state.clone(),
            options: options.clone(),
        },
    );

    let info: Retained<NSPrintInfo> = NSPrintInfo::sharedPrintInfo().copy();
    info.setHorizontallyCentered(false);
    info.setVerticallyCentered(false);
    info.setSelectionOnly(false);
    let mut sheet = matches!(to, Destination::Dialog);
    if let Destination::File {
        path,
        letter,
        scale,
        sheet: s,
    } = &to
    {
        sheet = *s;
        // SAFETY: NSPrintSaveJob is a valid disposition constant.
        #[allow(unsafe_code)]
        unsafe {
            info.setJobDisposition(NSPrintSaveJob);
        }
        // A fixed paper, whatever this machine's default is.
        info.setPaperSize(if *letter {
            NSSize::new(612.0, 792.0)
        } else {
            NSSize::new(595.28, 841.89)
        });
        info.setScalingFactor(*scale);
        save_to(&info, path);
    }
    if let Destination::Export {
        path,
        selection_only,
    } = &to
    {
        // The session's paper, orientation and scale, as the print panel
        // last left them.
        sheet = true;
        save_to(&info, path);
        info.setSelectionOnly(*selection_only);
    }
    apply_margins(&info);
    let op = NSPrintOperation::printOperationWithView_printInfo(&view, &info);
    op.setJobTitle(Some(&NSString::from_str(&job.labels.job)));

    let finish: Finish = Box::new(move |end: End| {
        let pages = lock(&state).laid.pages;
        done(Outcome {
            end,
            pages,
            options: *lock(&options),
        });
    });
    let dialog = matches!(to, Destination::Dialog);
    if dialog {
        let panel = op.printPanel();
        let mut shows = NSPrintPanelOptions::ShowsCopies
            | NSPrintPanelOptions::ShowsPageRange
            | NSPrintPanelOptions::ShowsPaperSize
            | NSPrintPanelOptions::ShowsOrientation
            | NSPrintPanelOptions::ShowsScaling
            | NSPrintPanelOptions::ShowsPreview;
        if job.has_selection {
            shows |= NSPrintPanelOptions::ShowsPrintSelection;
        }
        panel.setOptions(shows);
        let accessory = Accessory::new(
            mtm,
            view.ivars().options.clone(),
            job.labels,
            job.markdown,
            None,
        );
        accessory
            .ivars()
            .panel
            .replace(Some((objc2::rc::Weak::from_retained(&panel), shows)));
        if job.markdown && job.options.preview && job.has_selection {
            let mut now = shows;
            now.remove(NSPrintPanelOptions::ShowsPrintSelection);
            panel.setOptions(now);
        }
        // SAFETY: the controller adopts NSPrintPanelAccessorizing, as the
        // panel requires.
        #[allow(unsafe_code)]
        unsafe {
            panel.addAccessoryController(&accessory);
        }
    }
    op.setShowsPrintPanel(dialog);
    // An export shows its progress (with Stop) too.
    op.setShowsProgressPanel(dialog || matches!(to, Destination::Export { .. }));
    if !sheet {
        let printed = if op.runOperation() {
            End::Printed
        } else {
            End::Cancelled
        };
        BUSY.store(false, Ordering::Release);
        finish(printed);
        return Ok(());
    }
    // The job spools on the operation's own thread, so the editor stays
    // responsive (the view draws only from its `Send + Sync` state).
    op.setCanSpawnSeparateThread(true);
    let app = objc2_app_kit::NSApplication::sharedApplication(mtm);
    let window = match (&to, app.mainWindow().or_else(|| app.keyWindow())) {
        (Destination::Dialog | Destination::Export { .. }, Some(w)) => w,
        _ => hidden_window(mtm),
    };
    run_sheet(
        &op,
        &window,
        finish,
        matches!(to, Destination::Export { .. }),
    );
    Ok(())
}

/// Makes `info` save the job as a PDF at `path` instead of printing it.
fn save_to(info: &NSPrintInfo, path: &std::path::Path) {
    // SAFETY: NSPrintSaveJob is a valid disposition constant.
    #[allow(unsafe_code)]
    unsafe {
        info.setJobDisposition(NSPrintSaveJob);
    }
    let url = NSURL::fileURLWithPath(&NSString::from_str(&path.to_string_lossy()));
    // SAFETY: the print info dictionary takes an NSURL for
    // NSPrintJobSavingURL.
    #[allow(unsafe_code)]
    unsafe {
        info.dictionary()
            .insert(NSPrintJobSavingURL, url.as_ref() as &AnyObject);
    }
}

/// The Export as PDF save panel (`NSSavePanel`) with Text³'s options as its
/// accessory view: check boxes stacked one per row, so longer labels widen
/// the view (G1 on #468). Modal; AppKit asks before replacing a file.
pub(super) fn save_dialog(d: &super::SaveDialog) -> Option<super::SaveChoice> {
    use objc2_app_kit::{NSModalResponseOK, NSSavePanel};
    let mtm = MainThreadMarker::new()?;
    let panel = NSSavePanel::savePanel(mtm);
    panel.setTitle(Some(&NSString::from_str(&d.title)));
    panel.setPrompt(Some(&NSString::from_str(&d.button)));
    panel.setNameFieldStringValue(&NSString::from_str(&d.file_name));
    panel.setCanCreateDirectories(true);
    panel.setExtensionHidden(false);
    #[allow(deprecated)]
    panel.setAllowedFileTypes(Some(&NSArray::from_retained_slice(&[NSString::from_str(
        "pdf",
    )])));
    if let Some(dir) = &d.folder {
        let url = NSURL::fileURLWithPath(&NSString::from_str(&dir.to_string_lossy()));
        panel.setDirectoryURL(Some(&url));
    }
    // The print panel's accessory, reused: the same options, the Markdown
    // choice that turns Line numbers off for the preview, and "Selection
    // only" after them.
    let options: Shared<PrintOptions> = Arc::new(Mutex::new(d.options));
    let labels = super::Labels {
        options: d.labels.clone(),
        markdown: d.markdown.clone().unwrap_or_default(),
        ..super::Labels::default()
    };
    let selection = d.selection.as_ref().map(|label| {
        // SAFETY: a check box with no target or action; its state is read
        // after the panel closes.
        #[allow(unsafe_code)]
        unsafe {
            NSButton::checkboxWithTitle_target_action(&NSString::from_str(label), None, None, mtm)
        }
    });
    let accessory = Accessory::new(
        mtm,
        options.clone(),
        labels,
        d.markdown.is_some(),
        selection.clone(),
    );
    panel.setAccessoryView(Some(&accessory.view()));
    if panel.runModal() != NSModalResponseOK {
        return None;
    }
    let path = std::path::PathBuf::from(panel.URL()?.path()?.to_string());
    let options = *lock(&options);
    let selected = selection.is_some_and(|b| b.state() == NSControlStateValueOn);
    Some(super::SaveChoice {
        path,
        options,
        // A selection is source text: the preview prints all (G1 on #532).
        selection_only: !options.preview && selected,
    })
}

/// A new, empty partial file in the item-replacement folder that macOS
/// gives for `target` (`URLForDirectory:NSItemReplacementDirectory`).
pub(super) fn partial_for(target: &std::path::Path) -> std::io::Result<std::path::PathBuf> {
    use objc2_foundation::{NSFileManager, NSSearchPathDirectory, NSSearchPathDomainMask};
    // The folder must be appropriate for a file that exists; for a new
    // file its folder is.
    let near = if target.exists() {
        target
    } else {
        target.parent().unwrap_or(target)
    };
    let url = NSURL::fileURLWithPath(&NSString::from_str(&near.to_string_lossy()));
    let dir = NSFileManager::defaultManager()
        .URLForDirectory_inDomain_appropriateForURL_create_error(
            NSSearchPathDirectory::ItemReplacementDirectory,
            NSSearchPathDomainMask::UserDomainMask,
            Some(&url),
            true,
        )
        .map_err(|e| io_error(&e))?;
    let dir = dir
        .path()
        .map(|p| std::path::PathBuf::from(p.to_string()))
        .ok_or_else(|| std::io::Error::other("no replacement folder"))?;
    let name = target
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "export.pdf".into());
    let path = dir.join(name);
    std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)?;
    Ok(path)
}

/// An `NSError` from the file manager as an `io::Error` whose kind the
/// shell maps to a reason (#613): the POSIX error itself or underneath,
/// else Cocoa's file error codes (no permission, disk full, read-only
/// volume, missing, exists).
fn io_error(e: &objc2_foundation::NSError) -> std::io::Error {
    use std::io::ErrorKind as K;
    let posix = |e: &objc2_foundation::NSError| {
        (e.domain().to_string() == "NSPOSIXErrorDomain").then(|| e.code() as i32)
    };
    let underlying = {
        let key = NSString::from_str("NSUnderlyingError");
        e.userInfo()
            .objectForKey(&key)
            .and_then(|u| u.downcast::<objc2_foundation::NSError>().ok())
    };
    if let Some(code) = posix(e).or_else(|| underlying.as_deref().and_then(posix)) {
        return std::io::Error::from_raw_os_error(code);
    }
    let text = e.localizedDescription().to_string();
    let kind = if e.domain().to_string() == "NSCocoaErrorDomain" {
        match e.code() {
            // NSFileNoSuchFileError, NSFileReadNoSuchFileError
            4 | 260 => K::NotFound,
            // NSFileReadNoPermissionError, NSFileWriteNoPermissionError
            257 | 513 => K::PermissionDenied,
            // NSFileWriteFileExistsError
            516 => K::AlreadyExists,
            // NSFileWriteOutOfSpaceError
            640 => K::StorageFull,
            // NSFileWriteVolumeReadOnlyError
            642 => K::ReadOnlyFilesystem,
            _ => K::Other,
        }
    } else {
        K::Other
    };
    std::io::Error::new(kind, text)
}

/// `replaceItemAtURL:withItemAtURL:` (keeps the target's attributes) for
/// a target that existed and still does; otherwise the new file is moved
/// in exclusively ([`move_new`]). The caller has flushed the partial
/// ([`super::flush_file`]); the target's folder is flushed after the swap
/// ([`super::then_flush_folder`], #660). The replacement folder goes
/// afterwards.
pub(super) fn replace_file(
    partial: &std::path::Path,
    target: &std::path::Path,
    existed: bool,
) -> std::io::Result<()> {
    use objc2_foundation::{NSFileManager, NSFileManagerItemReplacementOptions};
    let url =
        |p: &std::path::Path| NSURL::fileURLWithPath(&NSString::from_str(&p.to_string_lossy()));
    let done = super::then_flush_folder(target, || {
        if existed && target.exists() {
            NSFileManager::defaultManager()
                .replaceItemAtURL_withItemAtURL_backupItemName_options_resultingItemURL_error(
                    &url(target),
                    &url(partial),
                    None,
                    NSFileManagerItemReplacementOptions(0),
                    None,
                )
                .map_err(|e| io_error(&e))
        } else {
            move_new(partial, target)
        }
    });
    // The replacement folder, now empty (never the target's own folder,
    // and never anything that is not empty).
    if done.is_ok()
        && let Some(dir) = partial.parent()
        && Some(dir) != target.parent()
    {
        let _ = std::fs::remove_dir(dir);
    }
    done
}

/// Moves `partial` to the new `target`, never over a file that appeared
/// there meanwhile (#618): `renamex_np` with `RENAME_EXCL` fails with
/// `AlreadyExists`. A volume that cannot do that (FAT, some network
/// shares) gets a hard link and unlink, which is exclusive too, and
/// without hard links one more look and a plain rename.
fn move_new(partial: &std::path::Path, target: &std::path::Path) -> std::io::Result<()> {
    use std::os::unix::ffi::OsStrExt;
    let c = |p: &std::path::Path| {
        std::ffi::CString::new(p.as_os_str().as_bytes())
            .map_err(|_| std::io::Error::from(std::io::ErrorKind::InvalidInput))
    };
    let (from, to) = (c(partial)?, c(target)?);
    // SAFETY: two NUL-terminated paths that live through the call.
    #[allow(unsafe_code)]
    let r = unsafe { libc::renamex_np(from.as_ptr(), to.as_ptr(), libc::RENAME_EXCL) };
    if r == 0 {
        return Ok(());
    }
    let e = std::io::Error::last_os_error();
    if !matches!(e.raw_os_error(), Some(libc::ENOTSUP | libc::EINVAL)) {
        return Err(e);
    }
    super::link_new(partial, target)
}

/// The PDF's Title attribute, from PDFKit (tests of Export as PDF).
#[cfg(feature = "test-support")]
pub(super) fn pdf_title(path: &std::path::Path) -> Option<String> {
    let kit = objc2_foundation::NSBundle::bundleWithPath(&NSString::from_str(
        "/System/Library/Frameworks/PDFKit.framework",
    ))?;
    // SAFETY: loads a system framework's code into the process.
    #[allow(unsafe_code)]
    if !unsafe { kit.load() } {
        return None;
    }
    let cls = AnyClass::get(c"PDFDocument")?;
    let url = NSURL::fileURLWithPath(&NSString::from_str(&path.to_string_lossy()));
    // SAFETY: PDFDocument's documented initialiser and documentAttributes
    // (an NSDictionary keyed by PDFDocumentTitleAttribute, "Title").
    #[allow(unsafe_code)]
    unsafe {
        let doc: Option<Retained<AnyObject>> = msg_send![msg_send![cls, alloc], initWithURL: &*url];
        let attrs: Option<Retained<AnyObject>> = msg_send![&*doc?, documentAttributes];
        let key = NSString::from_str("Title");
        let title: Option<Retained<NSString>> = msg_send![&*attrs?, objectForKey: &*key];
        Some(title?.to_string())
    }
}

/// PDFKit's text of a PDF, page by page (tests of Export as PDF).
#[cfg(feature = "test-support")]
pub(super) fn pdf_text(path: &std::path::Path) -> Option<String> {
    let kit = objc2_foundation::NSBundle::bundleWithPath(&NSString::from_str(
        "/System/Library/Frameworks/PDFKit.framework",
    ))?;
    // SAFETY: loads a system framework's code into the process.
    #[allow(unsafe_code)]
    if !unsafe { kit.load() } {
        return None;
    }
    let cls = AnyClass::get(c"PDFDocument")?;
    let url = NSURL::fileURLWithPath(&NSString::from_str(&path.to_string_lossy()));
    // SAFETY: PDFDocument's documented initialiser and `string`, with the
    // types they declare.
    #[allow(unsafe_code)]
    unsafe {
        let doc: Option<Retained<AnyObject>> = msg_send![msg_send![cls, alloc], initWithURL: &*url];
        let text: Option<Retained<NSString>> = msg_send![&*doc?, string];
        Some(text?.to_string())
    }
}

/// A window that is never shown, to attach a test's sheet to.
fn hidden_window(mtm: MainThreadMarker) -> Retained<NSWindow> {
    let rect = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(400.0, 300.0));
    // SAFETY: NSWindow's designated initialiser with valid arguments; the
    // window is released when the last reference goes.
    #[allow(unsafe_code)]
    unsafe {
        let w = NSWindow::initWithContentRect_styleMask_backing_defer(
            NSWindow::alloc(mtm),
            rect,
            NSWindowStyleMask::Titled,
            NSBackingStoreType::Buffered,
            true,
        );
        w.setReleasedWhenClosed(false);
        w
    }
}

fn run_sheet(op: &NSPrintOperation, window: &NSWindow, finish: Finish, export: bool) {
    let delegate = Delegate::alloc().set_ivars(DelegateIvars {
        finish: Mutex::new(Some(finish)),
        printed: AtomicBool::new(false),
        export,
    });
    // SAFETY: NSObject's initialiser on a fresh instance.
    #[allow(unsafe_code)]
    let delegate: Retained<Delegate> = unsafe { msg_send![super(delegate), init] };
    let context = Retained::into_raw(delegate.clone());
    // SAFETY: `delegate` implements the selector with the signature AppKit
    // documents; one reference is handed over as the context pointer and
    // released in `did_run`, which keeps the delegate alive until then.
    #[allow(unsafe_code)]
    unsafe {
        op.runOperationModalForWindow_delegate_didRunSelector_contextInfo(
            window,
            Some(&delegate),
            Some(sel!(printOperationDidRun:success:contextInfo:)),
            context.cast(),
        );
    }
}

pub(super) fn wait(timeout: std::time::Duration) -> bool {
    let start = std::time::Instant::now();
    let run_loop = NSRunLoop::currentRunLoop();
    while BUSY.load(Ordering::Acquire) && start.elapsed() < timeout {
        run_loop.runUntilDate(&NSDate::dateWithTimeIntervalSinceNow(0.05));
    }
    !BUSY.load(Ordering::Acquire)
}

pub(super) fn local_date() -> Option<String> {
    let cal = NSCalendar::currentCalendar();
    let units = NSCalendarUnit::Year | NSCalendarUnit::Month | NSCalendarUnit::Day;
    let c = cal.components_fromDate(units, &NSDate::now());
    Some(format!("{:04}-{:02}-{:02}", c.year(), c.month(), c.day()))
}

/// PDFKit's view of a PDF's text (tests of the print path).
#[cfg(feature = "test-support")]
pub(super) fn pdf_text_box(path: &std::path::Path) -> Option<super::PdfTextBox> {
    let kit = objc2_foundation::NSBundle::bundleWithPath(&NSString::from_str(
        "/System/Library/Frameworks/PDFKit.framework",
    ))?;
    // SAFETY: loads a system framework's code into the process.
    #[allow(unsafe_code)]
    if !unsafe { kit.load() } {
        return None;
    }
    let cls = AnyClass::get(c"PDFDocument")?;
    let url = NSURL::fileURLWithPath(&NSString::from_str(&path.to_string_lossy()));
    // SAFETY: PDFDocument's documented initialiser and PDFPage's accessors,
    // called with the argument and return types they declare; the objects
    // stay retained while used.
    #[allow(unsafe_code)]
    unsafe {
        let doc: Option<Retained<AnyObject>> = msg_send![msg_send![cls, alloc], initWithURL: &*url];
        let doc = doc?;
        let pages: usize = msg_send![&*doc, pageCount];
        let (mut width, mut right, mut inside) = (0.0f64, 0.0f64, true);
        let mut heights = Vec::new();
        for i in 0..pages {
            let page: Option<Retained<AnyObject>> = msg_send![&*doc, pageAtIndex: i];
            let page = page?;
            // kPDFDisplayBoxMediaBox = 0.
            let media: NSRect = msg_send![&*page, boundsForBox: 0isize];
            width = media.size.width;
            let n: usize = msg_send![&*page, numberOfCharacters];
            for k in 0..n {
                let r: NSRect = msg_send![&*page, characterBoundsAtIndex: k as isize];
                if r.size.width <= 0.0 || r.size.height <= 0.0 {
                    continue;
                }
                let (x0, y0) = (r.origin.x - media.origin.x, r.origin.y - media.origin.y);
                let (x1, y1) = (x0 + r.size.width, y0 + r.size.height);
                inside &= x0 >= -0.5
                    && y0 >= -0.5
                    && x1 <= media.size.width + 0.5
                    && y1 <= media.size.height + 0.5;
                right = right.max(x1);
                heights.push(r.size.height);
            }
        }
        heights.sort_by(f64::total_cmp);
        Some(super::PdfTextBox {
            width,
            right,
            glyph_height: heights.get(heights.len() / 2).copied().unwrap_or(0.0),
            inside,
        })
    }
}

#[cfg(test)]
mod tests {
    /// #618: a new PDF is moved in, but never over a file that appeared
    /// at its name; then both files stay as they were.
    #[test]
    fn move_new_never_replaces() {
        let dir = std::env::temp_dir().join(format!("text3-move-new-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (partial, target) = (dir.join("partial.pdf"), dir.join("notes.pdf"));
        std::fs::write(&partial, b"new").unwrap();
        super::move_new(&partial, &target).unwrap();
        assert_eq!(std::fs::read(&target).unwrap(), b"new");
        assert!(!partial.exists());

        std::fs::write(&partial, b"newer").unwrap();
        let e = super::move_new(&partial, &target).unwrap_err();
        assert_eq!(e.kind(), std::io::ErrorKind::AlreadyExists);
        assert_eq!(std::fs::read(&target).unwrap(), b"new");
        assert_eq!(std::fs::read(&partial).unwrap(), b"newer");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// #660: `replaceItemAtURL:` swaps a finished PDF in over an existing
    /// one, and a new one is moved in; a failed swap leaves the old PDF.
    #[test]
    fn replace_file_swaps_over_an_existing_pdf() {
        let dir = std::env::temp_dir().join(format!("text3-replace-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (partial, target) = (dir.join("partial.pdf"), dir.join("notes.pdf"));
        std::fs::write(&target, b"old").unwrap();
        std::fs::write(&partial, b"new").unwrap();
        super::replace_file(&partial, &target, true).unwrap();
        assert_eq!(std::fs::read(&target).unwrap(), b"new");
        assert!(!partial.exists());
        let e = super::replace_file(&partial, &target, true).unwrap_err();
        assert_ne!(e.kind(), std::io::ErrorKind::AlreadyExists);
        assert_eq!(std::fs::read(&target).unwrap(), b"new");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// #618 review: the fallback for volumes without `RENAME_EXCL` (a hard
    /// link, then the partial name goes) is exclusive too.
    #[test]
    fn link_new_never_replaces() {
        let dir = std::env::temp_dir().join(format!("text3-link-new-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (partial, target) = (dir.join("partial.pdf"), dir.join("notes.pdf"));
        std::fs::write(&partial, b"new").unwrap();
        super::super::link_new(&partial, &target).unwrap();
        assert_eq!(std::fs::read(&target).unwrap(), b"new");
        assert!(!partial.exists());

        std::fs::write(&partial, b"newer").unwrap();
        let e = super::super::link_new(&partial, &target).unwrap_err();
        assert_eq!(e.kind(), std::io::ErrorKind::AlreadyExists);
        assert_eq!(std::fs::read(&target).unwrap(), b"new");
        assert_eq!(std::fs::read(&partial).unwrap(), b"newer");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
