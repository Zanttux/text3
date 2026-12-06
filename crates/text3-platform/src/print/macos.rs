//! macOS printing: NSPrintOperation with a paginating NSView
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
    BUSY, DECOR_RGB, DECOR_ROWS, Destination, End, Job, LayoutKey, Outcome, Prelaid, PrintError,
    PrintFont, PrintOptions, PrintSource, Run,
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

/// Font metrics in points: the column advance, the row height (rounded
/// up) and the space above the glyphs inside a row.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Metrics {
    advance: f64,
    line: f64,
    pad: f64,
}

fn descriptor(f: &PrintFont) -> Desc {
    if let Some((data, index)) = f.data.as_ref().filter(|(d, _)| !d.is_empty())
        && let Some(d) = descriptor_from_data(data, *index)
    {
        return Desc(d);
    }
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
/// data holds no font.
fn descriptor_from_data(data: &[u8], index: u32) -> Option<CFRetained<CTFontDescriptor>> {
    let data = CFData::from_bytes(data);
    // SAFETY: `data` is a valid CFData; the result is a (maybe empty)
    // CFArray of CTFontDescriptors.
    #[allow(unsafe_code)]
    let list: CFRetained<CFArray> =
        unsafe { objc2_core_text::CTFontManagerCreateFontDescriptorsFromData(&data) };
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

/// The NSFont for a Core Text font (toll-free bridged).
fn ns_font(f: &CTFont) -> &NSFont {
    // SAFETY: CTFont and NSFont are toll-free bridged; the reference lives
    // as long as `f`.
    #[allow(unsafe_code)]
    unsafe {
        &*(f as *const CTFont).cast::<NSFont>()
    }
}

fn metrics(d: &Desc, size: f64) -> Metrics {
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
    let line = natural.ceil().max(1.0);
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

pub(super) fn lay_out_for_default_paper(
    source: &mut dyn PrintSource,
    font: &PrintFont,
    options: PrintOptions,
) -> Prelaid {
    let d = descriptor(font);
    let m = metrics(&d, font.size);
    let info: Retained<NSPrintInfo> = NSPrintInfo::sharedPrintInfo().copy();
    apply_margins(&info);
    info.setScalingFactor(1.0);
    let g = grid(&info, m, options.header_footer);
    let (cols, rows) = (g.cols, g.rows);
    let key = (cols, rows, options.line_numbers, false);
    let pages = source.layout(cols, rows, options, false).max(1);
    Prelaid { key, pages }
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
    pages: usize,
    laid_out: Option<LayoutKey>,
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
            return lock(&self.ivars().state).pages;
        };
        let options = *lock(&self.ivars().options);
        let (size, pages) = {
            let mut s = lock(&self.ivars().state);
            let g = grid(&info, s.m, options.header_footer);
            let key = (g.cols, g.rows, options.line_numbers, info.isSelectionOnly());
            if s.laid_out != Some(key) {
                s.pages = s.source.layout(g.cols, g.rows, options, key.3).max(1);
                s.laid_out = Some(key);
            }
            s.page = g.page;
            s.scale = g.scale;
            (g.page, s.pages)
        };
        self.setFrameSize(NSSize::new(size.width, size.height * pages as f64));
        pages
    }

    /// Draws the page that `dirty` (a page's rect) lies on. The page comes
    /// from the rect, not from the current operation's page number.
    fn draw_page(&self, dirty: NSRect) {
        let options = *lock(&self.ivars().options);
        let s = lock(&self.ivars().state);
        let mid = dirty.origin.y + dirty.size.height / 2.0;
        let page = ((mid / s.page.height).floor().max(0.0) as usize).min(s.pages - 1);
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
        let (w, h) = (s.page.width / s.scale, s.page.height / s.scale);
        let ct = ct_font(&s.font, s.size);
        let font = ns_font(&ct);
        let m = s.m;
        let mut first_row = 0;
        if options.header_footer {
            let d = s.source.decor(page, s.pages);
            draw(font, &d.left, DECOR_RGB, NSPoint::new(0.0, m.pad));
            let rw = attributed(&d.right, font, DECOR_RGB).size().width;
            draw(font, &d.right, DECOR_RGB, NSPoint::new(w - rw, m.pad));
            let fw = attributed(&d.footer, font, DECOR_RGB).size().width;
            let y = h - m.line + m.pad;
            draw(font, &d.footer, DECOR_RGB, NSPoint::new((w - fw) / 2.0, y));
            first_row = DECOR_ROWS / 2;
        }
        for (i, row) in s.source.rows(page, options).iter().enumerate() {
            let y = (i + first_row) as f64 * m.line + m.pad;
            for Run { col, text, rgb } in row {
                draw(font, text, *rgb, NSPoint::new(*col as f64 * m.advance, y));
            }
        }
        NSGraphicsContext::restoreGraphicsState_class();
    }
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
            let on: Vec<bool> = self
                .ivars()
                .boxes
                .borrow()
                .iter()
                .map(|b| b.state() == NSControlStateValueOn)
                .collect();
            if let [line_numbers, syntax_colors, header_footer] = on[..] {
                *lock(&self.ivars().options) = PrintOptions {
                    line_numbers,
                    syntax_colors,
                    header_footer,
                };
            }
            // The panel observes this key path with KVO (below) and redraws
            // its preview when it changes; `representedObject` is
            // KVO-compliant.
            let n = NSNumber::new_isize(on.iter().filter(|b| **b).count() as isize);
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
            let on: Vec<&str> = [o.line_numbers, o.syntax_colors, o.header_footer]
                .iter()
                .zip(&i.labels.options)
                .filter(|(on, _)| **on)
                .map(|(_, l)| l.as_str())
                .collect();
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
    ) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(AccessoryIvars {
            options,
            labels,
            boxes: std::cell::RefCell::new(Vec::new()),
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
        let views: Vec<&NSView> = boxes.iter().map(|b| b.as_ref()).collect();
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
        this.setView(&stack);
        this.ivars().boxes.replace(boxes);
        this
    }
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
    let desc = descriptor(&job.font);
    let m = metrics(&desc, job.font.size);
    let options: Shared<PrintOptions> = Arc::new(Mutex::new(job.options));
    let state = Arc::new(Mutex::new(State {
        source: job.source,
        font: desc,
        size: job.font.size,
        m,
        page: NSSize::new(1.0, 1.0),
        scale: 1.0,
        pages: job.prelaid.as_ref().map_or(1, |p| p.pages),
        laid_out: job.prelaid.as_ref().map(|p| p.key),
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
        let pages = lock(&state).pages;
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
        let accessory = Accessory::new(mtm, view.ivars().options.clone(), job.labels);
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

/// The Export as PDF save panel (NSSavePanel) with Text³'s options as its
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
    let o = d.options;
    let mut labels: Vec<(&str, bool)> = d
        .labels
        .iter()
        .map(String::as_str)
        .zip([o.line_numbers, o.syntax_colors, o.header_footer])
        .collect();
    if let Some(sel) = &d.selection {
        labels.push((sel.as_str(), false));
    }
    let boxes: Vec<Retained<NSButton>> = labels
        .iter()
        .map(|(label, on)| {
            // SAFETY: a check box with no target or action; its state is
            // read after the panel closes.
            #[allow(unsafe_code)]
            let b = unsafe {
                NSButton::checkboxWithTitle_target_action(
                    &NSString::from_str(label),
                    None,
                    None,
                    mtm,
                )
            };
            b.setState(if *on { NSControlStateValueOn } else { 0 });
            b
        })
        .collect();
    let views: Vec<&NSView> = boxes.iter().map(|b| b.as_ref()).collect();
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
    panel.setAccessoryView(Some(&stack));
    if panel.runModal() != NSModalResponseOK {
        return None;
    }
    let path = std::path::PathBuf::from(panel.URL()?.path()?.to_string());
    let on: Vec<bool> = boxes
        .iter()
        .map(|b| b.state() == NSControlStateValueOn)
        .collect();
    Some(super::SaveChoice {
        path,
        options: PrintOptions {
            line_numbers: on[0],
            syntax_colors: on[1],
            header_footer: on[2],
        },
        selection_only: on.get(3).copied().unwrap_or(false),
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
/// in exclusively ([`move_new`]). Either way the partial is flushed to
/// the disk first and the target's folder after (#660,
/// [`super::synced`]). The replacement folder goes afterwards.
pub(super) fn replace_file(
    partial: &std::path::Path,
    target: &std::path::Path,
    existed: bool,
) -> std::io::Result<()> {
    replace_file_with(partial, target, existed, &super::sync_file)
}

/// [`replace_file`] with the flush given (tests inject a failing one).
fn replace_file_with(
    partial: &std::path::Path,
    target: &std::path::Path,
    existed: bool,
    sync: &dyn Fn(&std::path::Path) -> std::io::Result<()>,
) -> std::io::Result<()> {
    use objc2_foundation::{NSFileManager, NSFileManagerItemReplacementOptions};
    let url =
        |p: &std::path::Path| NSURL::fileURLWithPath(&NSString::from_str(&p.to_string_lossy()));
    let done = super::synced(partial, target, sync, || {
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

    /// #660: the partial is flushed before it replaces an existing PDF
    /// or moves in as a new one; a flush that fails leaves the old PDF
    /// (or no file) under the name and the partial for the shell to
    /// remove. A working flush swaps it in.
    #[test]
    fn a_failed_flush_replaces_nothing() {
        let dir = std::env::temp_dir().join(format!("text3-flush-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (partial, target) = (dir.join("partial.pdf"), dir.join("notes.pdf"));
        let eio = |_: &std::path::Path| Err(std::io::Error::from_raw_os_error(libc::EIO));
        std::fs::write(&target, b"old").unwrap();
        std::fs::write(&partial, b"new").unwrap();
        let e = super::replace_file_with(&partial, &target, true, &eio).unwrap_err();
        assert_eq!(e.raw_os_error(), Some(libc::EIO));
        assert_eq!(std::fs::read(&target).unwrap(), b"old");
        assert_eq!(std::fs::read(&partial).unwrap(), b"new");

        let fresh = dir.join("fresh.pdf");
        super::replace_file_with(&partial, &fresh, false, &eio).unwrap_err();
        assert!(!fresh.exists());
        assert!(partial.exists());

        let flushed = std::cell::RefCell::new(Vec::new());
        let sync = |p: &std::path::Path| {
            flushed.borrow_mut().push(std::fs::read(p).unwrap());
            super::super::sync_file(p)
        };
        super::replace_file_with(&partial, &target, true, &sync).unwrap();
        assert_eq!(std::fs::read(&target).unwrap(), b"new");
        assert_eq!(*flushed.borrow(), [b"new".to_vec()]);
        std::fs::write(&partial, b"newer").unwrap();
        super::replace_file_with(&partial, &fresh, false, &sync).unwrap();
        assert_eq!(std::fs::read(&fresh).unwrap(), b"newer");
        assert_eq!(flushed.borrow().len(), 2);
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
