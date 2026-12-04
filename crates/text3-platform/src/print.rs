//! Printing through the operating system's own print API (ADR 0005,
//! spike). The caller lays pages out (text3-core `print`); this module
//! measures the font and the paper, asks for that layout and draws each
//! page with the platform's drawing API: AppKit (NSPrintOperation with a
//! paginating NSView) on macOS, GDI on Windows. Nothing here runs or
//! loads before the user prints.

use std::path::PathBuf;

/// One piece of a printed row, drawn from column `col` in colour `rgb`.
/// The caller splits runs so that each one is either only one-column
/// characters or a single wide character: fallback fonts do not keep the
/// editor font's advance, so wide characters are placed one by one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Run {
    pub col: usize,
    pub text: String,
    pub rgb: [u8; 3],
}

/// What gets printed. Called on the main thread while printing; `layout`
/// may be called again when the user picks another paper size.
pub trait PrintSource {
    /// Lays the document out on pages of `cols` × `rows` and returns the
    /// number of pages (at least 1).
    fn layout(&mut self, cols: usize, rows: usize) -> usize;
    /// Header of page `page` of `pages` (0-based): left and right text.
    fn header(&self, page: usize, pages: usize) -> (String, String);
    /// Rows of page `page` (0-based).
    fn rows(&self, page: usize) -> Vec<Vec<Run>>;
}

/// Font for the printed text; `family` None is the system monospace font.
#[derive(Debug, Clone)]
pub struct PrintFont {
    pub family: Option<String>,
    pub size: f64,
}

/// Where the pages go.
#[derive(Debug, Clone)]
pub enum Destination {
    /// The system print dialog.
    Dialog,
    /// Straight into a PDF file through the same print path, no panels
    /// (tests and the spike). `letter` picks US Letter instead of the
    /// default paper.
    File { path: PathBuf, letter: bool },
}

/// Prints `source`. Returns the number of pages printed, or an error.
pub fn print(
    title: &str,
    source: Box<dyn PrintSource>,
    font: &PrintFont,
    to: Destination,
) -> Result<usize, String> {
    #[cfg(target_os = "macos")]
    return macos::print(title, source, font, to);
    #[cfg(windows)]
    return windows::print(title, source, font, to);
    #[cfg(not(any(target_os = "macos", windows)))]
    {
        let _ = (title, source, font, to);
        Err("printing is not available on this platform yet".into())
    }
}

/// Header rows above the text: the header line and one blank row.
const HEADER_ROWS: usize = 2;

#[cfg(target_os = "macos")]
mod macos {
    use std::cell::RefCell;

    use objc2::rc::Retained;
    use objc2::runtime::AnyObject;
    use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
    use objc2_app_kit::{
        NSApplication, NSAttributedStringNSStringDrawing, NSColor, NSFont, NSFontAttributeName,
        NSForegroundColorAttributeName, NSPrintInfo, NSPrintJobSavingURL, NSPrintOperation,
        NSPrintSaveJob, NSRectFill, NSView,
    };
    use objc2_foundation::{
        NSAttributedString, NSAttributedStringKey, NSCopying, NSDictionary, NSInteger, NSPoint,
        NSRange, NSRect, NSSize, NSString, NSURL,
    };

    use super::{Destination, HEADER_ROWS, PrintFont, PrintSource, Run};

    pub(crate) struct State {
        source: Box<dyn PrintSource>,
        font: Retained<NSFont>,
        advance: f64,
        line: f64,
        ascent_pad: f64,
        page: NSSize,
        pages: usize,
    }

    pub(crate) struct Ivars {
        state: RefCell<State>,
    }

    define_class!(
        // SAFETY: NSView may be subclassed; the overridden methods keep
        // AppKit's signatures and the class does not implement Drop.
        #[unsafe(super(NSView))]
        #[thread_kind = MainThreadOnly]
        #[name = "Text3PrintView"]
        #[ivars = Ivars]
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
                let s = self.ivars().state.borrow();
                let n = (page.max(1) - 1) as f64;
                NSRect::new(NSPoint::new(0.0, n * s.page.height), s.page)
            }

            #[unsafe(method(drawRect:))]
            fn draw_rect(&self, _dirty: NSRect) {
                self.draw_page();
            }
        }
    );

    impl PrintView {
        fn new(mtm: MainThreadMarker, state: State) -> Retained<Self> {
            let this = Self::alloc(mtm).set_ivars(Ivars {
                state: RefCell::new(state),
            });
            let frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1.0, 1.0));
            // SAFETY: NSView's designated initialiser on a fresh instance.
            #[allow(unsafe_code)]
            unsafe {
                msg_send![super(this), initWithFrame: frame]
            }
        }

        /// Lays the document out for the paper of the running print
        /// operation (it changes when the user picks another paper).
        fn paginate(&self) -> usize {
            let mtm = self.mtm();
            let Some(op) = NSPrintOperation::currentOperation(mtm) else {
                return 1;
            };
            let info = op.printInfo();
            let paper = info.paperSize();
            let w = (paper.width - info.leftMargin() - info.rightMargin()).max(72.0);
            let h = (paper.height - info.topMargin() - info.bottomMargin()).max(72.0);
            let pages = {
                let mut s = self.ivars().state.borrow_mut();
                let cols = (w / s.advance).floor().max(1.0) as usize;
                let rows = ((h / s.line).floor() as usize)
                    .saturating_sub(HEADER_ROWS)
                    .max(1);
                s.page = NSSize::new(w, h);
                s.pages = s.source.layout(cols, rows).max(1);
                s.pages
            };
            self.setFrameSize(NSSize::new(w, h * pages as f64));
            pages
        }

        fn draw_page(&self) {
            let mtm = self.mtm();
            let page = NSPrintOperation::currentOperation(mtm)
                .map(|op| op.currentPage().max(1) as usize - 1)
                .unwrap_or(0);
            let s = self.ivars().state.borrow();
            let top = page as f64 * s.page.height;
            // White paper whatever the editor's theme is.
            NSColor::whiteColor().setFill();
            NSRectFill(NSRect::new(NSPoint::new(0.0, top), s.page));

            let grey = [0x6e, 0x6e, 0x6e];
            let (left, right) = s.source.header(page, s.pages);
            draw(&s, &left, grey, NSPoint::new(0.0, top + s.ascent_pad));
            let rw = attributed(&right, &s.font, grey).size().width;
            draw(
                &s,
                &right,
                grey,
                NSPoint::new(s.page.width - rw, top + s.ascent_pad),
            );
            for (i, row) in s.source.rows(page).iter().enumerate() {
                let y = top + (i + HEADER_ROWS) as f64 * s.line + s.ascent_pad;
                for Run { col, text, rgb } in row {
                    draw(&s, text, *rgb, NSPoint::new(*col as f64 * s.advance, y));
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

    /// Draws `text` with its top-left corner at `at` (flipped view).
    /// AppKit substitutes a fallback font for characters the font lacks.
    fn draw(s: &State, text: &str, rgb: [u8; 3], at: NSPoint) {
        if !text.is_empty() {
            attributed(text, &s.font, rgb).drawAtPoint(at);
        }
    }

    fn font(f: &PrintFont) -> Retained<NSFont> {
        f.family
            .as_deref()
            .and_then(|name| NSFont::fontWithName_size(&NSString::from_str(name), f.size))
            .or_else(|| NSFont::userFixedPitchFontOfSize(f.size))
            .unwrap_or_else(|| NSFont::monospacedSystemFontOfSize_weight(f.size, 0.0))
    }

    pub(super) fn print(
        title: &str,
        source: Box<dyn PrintSource>,
        f: &PrintFont,
        to: Destination,
    ) -> Result<usize, String> {
        let mtm = MainThreadMarker::new().ok_or("printing runs on the main thread")?;
        // Makes sure AppKit is set up (the editor window already did this).
        let _app = NSApplication::sharedApplication(mtm);
        let font = font(f);
        // Column advance from ten digits: monospace fonts give one cell.
        let advance = attributed("0000000000", &font, [0, 0, 0]).size().width / 10.0;
        let natural = font.ascender() - font.descender() + font.leading();
        let line = natural.ceil();
        let state = State {
            source,
            font,
            advance,
            line,
            ascent_pad: (line - natural) / 2.0,
            page: NSSize::new(1.0, 1.0),
            pages: 1,
        };
        let view = PrintView::new(mtm, state);

        let info: Retained<NSPrintInfo> = NSPrintInfo::sharedPrintInfo().copy();
        info.setHorizontallyCentered(false);
        info.setVerticallyCentered(false);
        let dialog = matches!(to, Destination::Dialog);
        if let Destination::File { path, letter } = &to {
            // SAFETY: NSPrintSaveJob is a valid disposition constant.
            #[allow(unsafe_code)]
            unsafe {
                info.setJobDisposition(NSPrintSaveJob);
            }
            if *letter {
                info.setPaperSize(NSSize::new(612.0, 792.0));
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
        let op = NSPrintOperation::printOperationWithView_printInfo(&view, &info);
        op.setJobTitle(Some(&NSString::from_str(title)));
        op.setShowsPrintPanel(dialog);
        op.setShowsProgressPanel(dialog);
        if op.runOperation() {
            Ok(view.ivars().state.borrow().pages)
        } else {
            Err("cancelled or failed".into())
        }
    }
}

#[cfg(windows)]
mod windows;
