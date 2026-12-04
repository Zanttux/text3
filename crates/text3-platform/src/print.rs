//! Printing through the operating system's own print API
//! (docs/adr/0005-printing.md). The caller lays pages out
//! (`text3_core::print`); this module measures the font and the paper,
//! asks for that layout, and draws each page with the platform's drawing
//! API. macOS: NSPrintOperation with a paginating NSView, the print panel
//! as a sheet on the editor window and Text³'s three options in its
//! accessory view. Other platforms follow in later slices
//! ([`available`] is false there). Nothing here runs or loads before the
//! user prints.

use std::path::PathBuf;

/// Whether this platform can print yet.
pub const fn available() -> bool {
    cfg!(target_os = "macos")
}

/// Text³'s print options: the check boxes in the print dialog.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PrintOptions {
    pub line_numbers: bool,
    pub syntax_colors: bool,
    pub header_footer: bool,
}

impl Default for PrintOptions {
    fn default() -> Self {
        Self {
            line_numbers: true,
            syntax_colors: true,
            header_footer: true,
        }
    }
}

/// One piece of a printed row, drawn from column `col` in colour `rgb`.
/// Each run is either only one-column characters or a single wide
/// character (a fallback font does not keep the editor font's advance).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Run {
    pub col: usize,
    pub text: String,
    pub rgb: [u8; 3],
}

/// Header (left and right) and footer (centred) text of one page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Decor {
    pub left: String,
    pub right: String,
    pub footer: String,
}

/// What gets printed. Called on the main thread for the dialog's preview
/// and on the print operation's own thread while printing (never both at
/// once), so it draws only from its own snapshot; `layout` is called
/// again when the user picks another paper size or option.
pub trait PrintSource: Send {
    /// Lays the document (or with `selection_only` the selection) out on
    /// pages of `cols` × `rows` and returns the number of pages (≥ 1).
    fn layout(
        &mut self,
        cols: usize,
        rows: usize,
        options: PrintOptions,
        selection_only: bool,
    ) -> usize;
    /// Header and footer of page `page` of `pages` (0-based).
    fn decor(&self, page: usize, pages: usize) -> Decor;
    /// Rows of page `page` (0-based) as last laid out.
    fn rows(&self, page: usize) -> Vec<Vec<Run>>;
}

/// The font for the printed text: font file data (and the face's index
/// in a collection), else an installed family, else the system's
/// monospaced font.
#[derive(Debug, Clone, Default)]
pub struct PrintFont {
    pub data: Option<(Vec<u8>, u32)>,
    pub family: Option<String>,
    pub size: f64,
}

/// Localized text the print dialog shows.
#[derive(Debug, Clone, Default)]
pub struct Labels {
    /// The print job's name (the file name).
    pub job: String,
    /// Line numbers, Syntax colors, Header and footer.
    pub options: [String; 3],
    /// Title of Text³'s part of the panel's summary (the app's name).
    pub summary: String,
}

/// A print job.
pub struct Job {
    pub source: Box<dyn PrintSource>,
    pub font: PrintFont,
    pub options: PrintOptions,
    /// Offer "Selection only" in the dialog.
    pub has_selection: bool,
    pub labels: Labels,
}

impl std::fmt::Debug for Job {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Job")
            .field("options", &self.options)
            .field("has_selection", &self.has_selection)
            .finish_non_exhaustive()
    }
}

/// Where the pages go.
#[derive(Debug, Clone)]
pub enum Destination {
    /// The system print dialog, as a sheet on the main window.
    Dialog,
    /// Straight into a PDF file through the same print path, no panels
    /// (tests). On A4, or US Letter with `letter`.
    File { path: PathBuf, letter: bool },
}

/// How a print job ended: printed (or saved) or cancelled, and the
/// options as the user left them in the dialog.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Outcome {
    pub printed: bool,
    pub pages: usize,
    pub options: PrintOptions,
}

/// Starts printing `job`. `done` runs on the main thread when the dialog
/// closes (at once for a file). Errors if the platform cannot print or
/// there is no window to attach the dialog to.
pub fn print(
    job: Job,
    to: Destination,
    done: Box<dyn FnOnce(Outcome)>,
) -> Result<(), &'static str> {
    #[cfg(target_os = "macos")]
    return macos::print(job, to, done);
    #[cfg(not(target_os = "macos"))]
    {
        let _ = (job, to, done);
        Err("printing is not available on this platform yet")
    }
}

/// Today's date in the local time zone as ISO 8601 (2026-12-04), for the
/// page header. `None` where the platform's calendar is not reached.
pub fn local_date() -> Option<String> {
    #[cfg(target_os = "macos")]
    return macos::local_date();
    #[cfg(not(target_os = "macos"))]
    None
}

/// Rows above and below the text when the header and footer are on: the
/// header and a blank row, a blank row and the footer.
#[cfg(target_os = "macos")]
const DECOR_ROWS: usize = 4;

/// Grey for the header and footer: the Light theme's muted text colour.
pub const DECOR_RGB: [u8; 3] = [0x5a, 0x5a, 0x55];

#[cfg(target_os = "macos")]
mod macos {
    use std::cell::RefCell;
    use std::sync::{Arc, Mutex, MutexGuard};

    use objc2::rc::Retained;
    use objc2::runtime::{AnyObject, Bool, NSObject, NSObjectProtocol, Sel};
    use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send, sel};
    use objc2_app_kit::{
        NSApplication, NSAttributedStringNSStringDrawing, NSButton, NSColor, NSControlStateValueOn,
        NSFont, NSFontAttributeName, NSFontDescriptor, NSForegroundColorAttributeName,
        NSLayoutAttribute, NSPrintInfo, NSPrintJobSavingURL, NSPrintOperation,
        NSPrintPanelAccessorizing, NSPrintPanelAccessorySummaryItemDescriptionKey,
        NSPrintPanelAccessorySummaryItemNameKey, NSPrintPanelAccessorySummaryKey,
        NSPrintPanelOptions, NSPrintSaveJob, NSRectFill, NSStackView,
        NSUserInterfaceLayoutOrientation, NSView, NSViewController,
    };
    use objc2_core_foundation::CFData;
    use objc2_foundation::{
        NSArray, NSAttributedString, NSAttributedStringKey, NSCalendar, NSCalendarUnit, NSCopying,
        NSDate, NSDictionary, NSEdgeInsets, NSInteger, NSNumber, NSPoint, NSRange, NSRect, NSSet,
        NSSize, NSString, NSURL,
    };

    use super::{
        DECOR_RGB, DECOR_ROWS, Destination, Job, Labels, Outcome, PrintFont, PrintOptions,
        PrintSource, Run,
    };

    /// The last layout's inputs, so repeated calls for the same paper and
    /// options (preview, then printing) do not lay the document out again.
    type LayoutKey = (usize, usize, PrintOptions, bool);

    pub(crate) struct State {
        source: Box<dyn PrintSource>,
        font: Retained<NSFont>,
        advance: f64,
        line: f64,
        /// Space above the glyphs inside a row (rows are rounded up).
        pad: f64,
        page: NSSize,
        pages: usize,
        laid_out: Option<LayoutKey>,
    }

    /// The options as the accessory view last set them; read by the view
    /// on the print thread.
    type Shared = Arc<Mutex<PrintOptions>>;

    fn get(o: &Shared) -> PrintOptions {
        *o.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub(crate) struct ViewIvars {
        /// Used by AppKit on the main thread (preview) and then on the
        /// operation's thread (printing), never at the same time.
        state: Mutex<State>,
        options: Shared,
        /// The operation's print info (paper, margins, selection only),
        /// which the panel changes in place.
        info: RefCell<Option<Retained<NSPrintInfo>>>,
    }

    define_class!(
        // SAFETY: NSView may be subclassed; the overridden methods keep
        // AppKit's signatures and the class does not implement Drop.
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
                let s = self.state();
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

        fn state(&self) -> MutexGuard<'_, State> {
            self.ivars().state.lock().unwrap_or_else(|e| e.into_inner())
        }

        /// Lays the document out for the paper, options and selection of
        /// the print operation (its print info, which the panel edits).
        fn paginate(&self) -> usize {
            let Some(info) = self.ivars().info.borrow().clone() else {
                return 1;
            };
            let paper = info.paperSize();
            let (left, right) = side_margins(&info);
            let w = (paper.width - left - right).max(72.0);
            let h = (paper.height - info.topMargin() - info.bottomMargin()).max(72.0);
            let options = get(&self.ivars().options);
            let pages = {
                let mut s = self.state();
                let cols = (w / s.advance).floor().max(1.0) as usize;
                let decor = if options.header_footer { DECOR_ROWS } else { 0 };
                let rows = ((h / s.line).floor() as usize).saturating_sub(decor).max(1);
                let key = (cols, rows, options, info.isSelectionOnly());
                if s.laid_out != Some(key) {
                    s.pages = s.source.layout(cols, rows, options, key.3).max(1);
                    s.laid_out = Some(key);
                }
                s.page = NSSize::new(w, h);
                s.pages
            };
            self.setFrameSize(NSSize::new(w, h * pages as f64));
            pages
        }

        /// Draws the page that `dirty` (a page's rect) lies on. The page
        /// comes from the rect, not from `NSPrintOperation
        /// currentOperation`, which belongs to the operation's thread.
        fn draw_page(&self, dirty: NSRect) {
            let options = get(&self.ivars().options);
            let s = self.state();
            let mid = dirty.origin.y + dirty.size.height / 2.0;
            let page = ((mid / s.page.height).floor().max(0.0) as usize).min(s.pages - 1);
            let top = page as f64 * s.page.height;
            // White paper whatever the editor's theme is.
            NSColor::whiteColor().setFill();
            NSRectFill(NSRect::new(NSPoint::new(0.0, top), s.page));

            let mut first_row = 0;
            if options.header_footer {
                let d = s.source.decor(page, s.pages);
                draw(&s, &d.left, DECOR_RGB, NSPoint::new(0.0, top + s.pad));
                let rw = attributed(&d.right, &s.font, DECOR_RGB).size().width;
                let right = NSPoint::new(s.page.width - rw, top + s.pad);
                draw(&s, &d.right, DECOR_RGB, right);
                let fw = attributed(&d.footer, &s.font, DECOR_RGB).size().width;
                let y = top + s.page.height - s.line + s.pad;
                let footer = NSPoint::new((s.page.width - fw) / 2.0, y);
                draw(&s, &d.footer, DECOR_RGB, footer);
                first_row = DECOR_ROWS / 2;
            }
            for (i, row) in s.source.rows(page).iter().enumerate() {
                let y = top + (i + first_row) as f64 * s.line + s.pad;
                for Run { col, text, rgb } in row {
                    draw(&s, text, *rgb, NSPoint::new(*col as f64 * s.advance, y));
                }
            }
        }
    }

    /// Left and right margins: 0.5 in (36 pt), or more where the printer
    /// cannot print that close to the edge (PM decision on #540: about 82
    /// columns on A4 at 10 pt next to the line numbers).
    fn side_margins(info: &NSPrintInfo) -> (f64, f64) {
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
        (SIDE.max(min_left), SIDE.max(min_right))
    }

    /// The side margin Text³ asks for: 0.5 in.
    const SIDE: f64 = 36.0;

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

    /// Draws `text` with its top-left corner at `at` (flipped view).
    /// AppKit substitutes a fallback font for characters the font lacks.
    fn draw(s: &State, text: &str, rgb: [u8; 3], at: NSPoint) {
        if !text.is_empty() {
            attributed(text, &s.font, rgb).drawAtPoint(at);
        }
    }

    fn font_from_data(data: &[u8], index: u32, size: f64) -> Option<Retained<NSFont>> {
        let data = CFData::from_bytes(data);
        // SAFETY: `data` is a valid CFData; the function returns a (maybe
        // empty) CFArray of CTFontDescriptors.
        #[allow(unsafe_code)]
        let list = unsafe { objc2_core_text::CTFontManagerCreateFontDescriptorsFromData(&data) };
        // SAFETY: CFArray is toll-free bridged to NSArray, and
        // CTFontDescriptor to NSFontDescriptor.
        #[allow(unsafe_code)]
        let list: &NSArray<NSFontDescriptor> = unsafe { &*(&*list as *const _ as *const _) };
        let desc = list.objectAtIndex(index.min(list.count().saturating_sub(1) as u32) as usize);
        NSFont::fontWithDescriptor_size(&desc, size)
    }

    fn font(f: &PrintFont) -> Retained<NSFont> {
        f.data
            .as_ref()
            .filter(|(d, _)| !d.is_empty())
            .and_then(|(d, i)| font_from_data(d, *i, f.size))
            .or_else(|| {
                let name = f.family.as_deref()?;
                NSFont::fontWithName_size(&NSString::from_str(name), f.size)
            })
            .or_else(|| NSFont::userFixedPitchFontOfSize(f.size))
            .unwrap_or_else(|| NSFont::monospacedSystemFontOfSize_weight(f.size, 0.0))
    }

    // The accessory view: Text³'s three options in the print panel.

    pub(crate) struct AccessoryIvars {
        options: Shared,
        labels: Labels,
        boxes: RefCell<Vec<Retained<NSButton>>>,
    }

    define_class!(
        // SAFETY: NSViewController may be subclassed; the methods keep
        // AppKit's signatures and the class does not implement Drop.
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
                    *self.ivars().options.lock().unwrap_or_else(|e| e.into_inner()) =
                        PrintOptions {
                            line_numbers,
                            syntax_colors,
                            header_footer,
                        };
                }
                // The panel observes this key path (below) and redraws its
                // preview when it changes.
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
                let o = get(&i.options);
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
        fn new(mtm: MainThreadMarker, options: Shared, labels: Labels) -> Retained<Self> {
            let this = Self::alloc(mtm).set_ivars(AccessoryIvars {
                options,
                labels,
                boxes: RefCell::new(Vec::new()),
            });
            // SAFETY: NSViewController's designated initialiser; no nib.
            #[allow(unsafe_code)]
            let this: Retained<Self> = unsafe {
                msg_send![super(this), initWithNibName: None::<&NSString>, bundle: None::<&AnyObject>]
            };
            let o = get(&this.ivars().options);
            let mut boxes = Vec::new();
            for (label, on) in this.ivars().labels.options.iter().zip([
                o.line_numbers,
                o.syntax_colors,
                o.header_footer,
            ]) {
                // SAFETY: `this` implements `toggleOption:` and outlives
                // the button (the controller owns the view).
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

    // The sheet's end: AppKit calls the delegate with the result.

    type Done = Box<dyn FnOnce(bool)>;

    pub(crate) struct DelegateIvars {
        done: RefCell<Option<Done>>,
    }

    define_class!(
        // SAFETY: NSObject has no subclassing requirements; the class does
        // not implement Drop.
        #[unsafe(super(NSObject))]
        #[thread_kind = MainThreadOnly]
        #[name = "Text3PrintDelegate"]
        #[ivars = DelegateIvars]
        struct Delegate;

        impl Delegate {
            // SAFETY: matches `printOperationDidRun:success:contextInfo:`
            // as passed to runOperationModalForWindow (the operation, a
            // BOOL, the unused context pointer).
            #[unsafe(method(printOperationDidRun:success:contextInfo:))]
            fn did_run(
                &self,
                _op: &NSPrintOperation,
                success: Bool,
                _context: *mut std::ffi::c_void,
            ) {
                if let Some(done) = self.ivars().done.take() {
                    done(success.as_bool());
                }
                PENDING.with(|p| p.replace(None));
            }
        }
    );

    thread_local! {
        /// The delegate of the sheet that is open (AppKit does not retain
        /// it).
        static PENDING: RefCell<Option<Retained<Delegate>>> = const { RefCell::new(None) };
    }

    pub(super) fn print(
        job: Job,
        to: Destination,
        done: Box<dyn FnOnce(Outcome)>,
    ) -> Result<(), &'static str> {
        let mtm = MainThreadMarker::new().ok_or("printing runs on the main thread")?;
        if PENDING.with(|p| p.borrow().is_some()) {
            return Err("a print dialog is already open");
        }
        let app = NSApplication::sharedApplication(mtm);
        let font = font(&job.font);
        // Column advance from ten digits: monospace fonts give one cell.
        let advance = attributed("0000000000", &font, [0, 0, 0]).size().width / 10.0;
        let natural = font.ascender() - font.descender() + font.leading();
        let line = natural.ceil();
        let options: Shared = Arc::new(Mutex::new(job.options));
        let view = PrintView::new(
            mtm,
            ViewIvars {
                state: Mutex::new(State {
                    source: job.source,
                    font,
                    advance: advance.max(1.0),
                    line: line.max(1.0),
                    pad: (line - natural) / 2.0,
                    page: NSSize::new(1.0, 1.0),
                    pages: 1,
                    laid_out: None,
                }),
                options: options.clone(),
                info: RefCell::new(None),
            },
        );

        let info: Retained<NSPrintInfo> = NSPrintInfo::sharedPrintInfo().copy();
        info.setHorizontallyCentered(false);
        info.setVerticallyCentered(false);
        info.setSelectionOnly(false);
        if let Destination::File { letter, .. } = &to {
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
        }
        // Sides 0.5 in within the printable area; top and bottom from the
        // system's page setup, at least 0.5 in (G1).
        let (left, right) = side_margins(&info);
        info.setLeftMargin(left);
        info.setRightMargin(right);
        info.setTopMargin(info.topMargin().max(SIDE));
        info.setBottomMargin(info.bottomMargin().max(SIDE));
        if let Destination::File { path, .. } = &to {
            let url = NSURL::fileURLWithPath(&NSString::from_str(&path.to_string_lossy()));
            // SAFETY: the print info dictionary takes an NSURL for
            // NSPrintJobSavingURL.
            #[allow(unsafe_code)]
            unsafe {
                info.dictionary()
                    .insert(NSPrintJobSavingURL, url.as_ref() as &AnyObject);
            }
        }
        let op = NSPrintOperation::printOperationWithView_printInfo(&view, &info);
        // The operation works on its own copy of the print info.
        view.ivars().info.replace(Some(op.printInfo()));
        op.setJobTitle(Some(&NSString::from_str(&job.labels.job)));

        let finish = {
            let view = view.clone();
            move |printed: bool| {
                let pages = view.state().pages;
                view.ivars().info.replace(None);
                done(Outcome {
                    printed,
                    pages,
                    options: get(&options),
                });
            }
        };
        let Destination::Dialog = to else {
            op.setShowsPrintPanel(false);
            op.setShowsProgressPanel(false);
            let printed = op.runOperation();
            finish(printed);
            return Ok(());
        };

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
        op.setShowsPrintPanel(true);
        op.setShowsProgressPanel(true);
        // Spooling a long document runs on the operation's own thread, so
        // the editor stays responsive (the source draws only from its own
        // snapshot).
        op.setCanSpawnSeparateThread(true);

        let Some(window) = app.mainWindow().or_else(|| app.keyWindow()) else {
            // No window to attach a sheet to: an app-modal panel.
            let printed = op.runOperation();
            finish(printed);
            return Ok(());
        };
        let delegate = Delegate::alloc(mtm).set_ivars(DelegateIvars {
            done: RefCell::new(Some(Box::new(finish))),
        });
        // SAFETY: NSObject's initialiser on a fresh instance.
        #[allow(unsafe_code)]
        let delegate: Retained<Delegate> = unsafe { msg_send![super(delegate), init] };
        PENDING.with(|p| p.replace(Some(delegate.clone())));
        let selector: Sel = sel!(printOperationDidRun:success:contextInfo:);
        // SAFETY: `delegate` implements the selector with the signature
        // AppKit documents and is kept alive in PENDING until it runs; the
        // context pointer is unused.
        #[allow(unsafe_code)]
        unsafe {
            op.runOperationModalForWindow_delegate_didRunSelector_contextInfo(
                &window,
                Some(&delegate),
                Some(selector),
                std::ptr::null_mut(),
            );
        }
        Ok(())
    }

    pub(super) fn local_date() -> Option<String> {
        let cal = NSCalendar::currentCalendar();
        let units = NSCalendarUnit::Year | NSCalendarUnit::Month | NSCalendarUnit::Day;
        let c = cal.components_fromDate(units, &NSDate::now());
        Some(format!("{:04}-{:02}-{:02}", c.year(), c.month(), c.day()))
    }
}
