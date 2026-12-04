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
    NSAttributedStringNSStringDrawing, NSBackingStoreType, NSButton, NSColor,
    NSControlStateValueOn, NSFont, NSFontAttributeName, NSForegroundColorAttributeName,
    NSLayoutAttribute, NSPrintInfo, NSPrintJobSavingURL, NSPrintOperation,
    NSPrintPanelAccessorizing, NSPrintPanelAccessorySummaryItemDescriptionKey,
    NSPrintPanelAccessorySummaryItemNameKey, NSPrintPanelAccessorySummaryKey, NSPrintPanelOptions,
    NSPrintSaveJob, NSPrintSpoolJob, NSRectFill, NSStackView, NSUserInterfaceLayoutOrientation,
    NSView, NSViewController, NSWindow, NSWindowStyleMask,
};
use objc2_core_foundation::{CFArray, CFData, CFRetained, CFString};
use objc2_core_text::{CTFont, CTFontDescriptor, CTFontOrientation, CTFontUIFontType};
use objc2_foundation::{
    NSArray, NSAttributedString, NSAttributedStringKey, NSCalendar, NSCalendarUnit, NSCopying,
    NSDate, NSDictionary, NSEdgeInsets, NSInteger, NSNumber, NSPoint, NSRange, NSRect, NSRunLoop,
    NSSet, NSSize, NSString, NSURL,
};

use super::{
    BUSY, DECOR_RGB, DECOR_ROWS, Destination, Job, LayoutKey, Outcome, Prelaid, PrintError,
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

/// The page's text area in the view's units (scaled by the print info's
/// scaling factor), and the grid of columns and rows on it.
fn grid(info: &NSPrintInfo, m: Metrics, header_footer: bool) -> (NSSize, usize, usize) {
    let paper = info.paperSize();
    let scale = info.scalingFactor();
    let scale = if scale.is_finite() && scale > 0.01 {
        scale
    } else {
        1.0
    };
    let w = ((paper.width - info.leftMargin() - info.rightMargin()) / scale).max(72.0);
    let h = ((paper.height - info.topMargin() - info.bottomMargin()) / scale).max(72.0);
    let cols = (w / m.advance).floor().max(1.0) as usize;
    let decor = if header_footer { DECOR_ROWS } else { 0 };
    let rows = ((h / m.line).floor() as usize).saturating_sub(decor).max(1);
    (NSSize::new(w, h), cols, rows)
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
    let (_, cols, rows) = grid(&info, m, options.header_footer);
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
    page: NSSize,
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
            let (size, cols, rows) = grid(&info, s.m, options.header_footer);
            let key = (cols, rows, options.line_numbers, info.isSelectionOnly());
            if s.laid_out != Some(key) {
                s.pages = s.source.layout(cols, rows, options, key.3).max(1);
                s.laid_out = Some(key);
            }
            s.page = size;
            (size, s.pages)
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
        let ct = ct_font(&s.font, s.size);
        let font = ns_font(&ct);
        let m = s.m;
        let mut first_row = 0;
        if options.header_footer {
            let d = s.source.decor(page, s.pages);
            draw(font, &d.left, DECOR_RGB, NSPoint::new(0.0, top + m.pad));
            let rw = attributed(&d.right, font, DECOR_RGB).size().width;
            draw(
                font,
                &d.right,
                DECOR_RGB,
                NSPoint::new(s.page.width - rw, top + m.pad),
            );
            let fw = attributed(&d.footer, font, DECOR_RGB).size().width;
            let y = top + s.page.height - m.line + m.pad;
            draw(
                font,
                &d.footer,
                DECOR_RGB,
                NSPoint::new((s.page.width - fw) / 2.0, y),
            );
            first_row = DECOR_ROWS / 2;
        }
        for (i, row) in s.source.rows(page, options).iter().enumerate() {
            let y = top + (i + first_row) as f64 * m.line + m.pad;
            for Run { col, text, rgb } in row {
                draw(font, text, *rgb, NSPoint::new(*col as f64 * m.advance, y));
            }
        }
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

type Finish = Box<dyn FnOnce(bool) + Send>;

pub(crate) struct DelegateIvars {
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
            if printed {
                // Paper, orientation and scale stay for the next print in
                // this session; not a "Save as PDF" destination or
                // "Selection only", which belong to this job.
                // SAFETY: NSPrintSpoolJob is a valid disposition constant
                // and NSPrintJobSavingURL a key of the info's dictionary.
                #[allow(unsafe_code)]
                unsafe {
                    info.setJobDisposition(NSPrintSpoolJob);
                    info.dictionary().removeObjectForKey(NSPrintJobSavingURL);
                }
                info.setSelectionOnly(false);
                NSPrintInfo::setSharedPrintInfo(info);
            }
            let finish = lock(&self.ivars().finish).take();
            BUSY.store(false, Ordering::Release);
            if let Some(f) = finish {
                f(printed);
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
        pages: job.prelaid.map_or(1, |p| p.pages),
        laid_out: job.prelaid.map(|p| p.key),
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
        let url = NSURL::fileURLWithPath(&NSString::from_str(&path.to_string_lossy()));
        // SAFETY: the print info dictionary takes an NSURL for
        // NSPrintJobSavingURL.
        #[allow(unsafe_code)]
        unsafe {
            info.dictionary()
                .insert(NSPrintJobSavingURL, url.as_ref() as &AnyObject);
        }
    }
    apply_margins(&info);
    let op = NSPrintOperation::printOperationWithView_printInfo(&view, &info);
    op.setJobTitle(Some(&NSString::from_str(&job.labels.job)));

    let finish: Finish = Box::new(move |printed: bool| {
        let pages = lock(&state).pages;
        done(Outcome {
            printed,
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
    op.setShowsProgressPanel(dialog);
    if !sheet {
        let printed = op.runOperation();
        BUSY.store(false, Ordering::Release);
        finish(printed);
        return Ok(());
    }
    // The job spools on the operation's own thread, so the editor stays
    // responsive (the view draws only from its `Send + Sync` state).
    op.setCanSpawnSeparateThread(true);
    let app = objc2_app_kit::NSApplication::sharedApplication(mtm);
    let window = match (&to, app.mainWindow().or_else(|| app.keyWindow())) {
        (Destination::Dialog, Some(w)) => w,
        _ => hidden_window(mtm),
    };
    run_sheet(&op, &window, finish);
    Ok(())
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

fn run_sheet(op: &NSPrintOperation, window: &NSWindow, finish: Finish) {
    let delegate = Delegate::alloc().set_ivars(DelegateIvars {
        finish: Mutex::new(Some(finish)),
        printed: AtomicBool::new(false),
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
