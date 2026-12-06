//! Printing through the operating system's own print API
//! (docs/adr/0005-printing.md). The caller lays pages out
//! (`text3_core::print`); this module measures the font and the paper,
//! asks for that layout, and draws each page with the platform's drawing
//! API. macOS: NSPrintOperation with a paginating NSView, the print panel
//! as a sheet on the editor window and Text³'s three options in its
//! accessory view. Windows: the modern print dialog (PrintManager) with
//! the three options as custom toggle options and Direct2D pages, else the
//! classic dialog and GDI. Linux: GtkPrintOperation (GTK 3), loaded with
//! `dlopen` at the first print, on a thread of its own (#538); where GTK 3
//! is not installed, [`available`] is false. Nothing here runs or loads
//! before the user prints.

use std::path::PathBuf;

/// Whether this platform can print: always on macOS and Windows; on
/// Linux when GTK 3 is installed (looked up once, without loading it).
pub fn available() -> bool {
    #[cfg(any(target_os = "macos", windows))]
    return true;
    #[cfg(all(unix, not(target_os = "macos")))]
    return gtk::installed();
    #[cfg(not(any(unix, windows)))]
    false
}

/// Text³'s print options: the check boxes in the print dialog.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PrintOptions {
    pub line_numbers: bool,
    pub syntax_colors: bool,
    pub header_footer: bool,
    /// Markdown: print the formatted preview instead of the source (#532).
    /// Offered only for a job with [`Job::markdown`]; never kept in the
    /// settings.
    pub preview: bool,
}

impl Default for PrintOptions {
    fn default() -> Self {
        Self {
            line_numbers: true,
            syntax_colors: true,
            header_footer: true,
            preview: false,
        }
    }
}

/// Whether this platform can print a Markdown preview's drawn pages
/// (#532): macOS, Windows and Linux.
pub fn prints_preview() -> bool {
    true
}

/// A colour with alpha, unpremultiplied sRGB.
pub type Rgba = [u8; 4];

/// A rectangle as left, top, right, bottom in points.
pub type Area = [f32; 4];

/// Something drawn on a drawn page (the Markdown preview, #532), in points
/// from the top-left corner of the page's text area, y downwards.
#[derive(Debug, Clone, PartialEq)]
pub enum Item {
    Text(TextRun),
    /// A rectangle with rounded corners, filled and/or outlined.
    Rect {
        rect: Area,
        radius: f32,
        fill: Option<Rgba>,
        stroke: Option<(f32, Rgba)>,
    },
    /// A polyline, or a polygon when `closed`.
    Path {
        points: Vec<[f32; 2]>,
        closed: bool,
        fill: Option<Rgba>,
        stroke: Option<(f32, Rgba)>,
    },
    Image {
        rect: Area,
        image: std::sync::Arc<Bitmap>,
    },
    /// A clickable link where the platform's PDFs keep links (macOS).
    Link {
        rect: Area,
        url: String,
    },
}

/// A run of text on one baseline. The layout placed it (the source
/// measured it with the same font data); the platform draws it there and
/// substitutes fonts for characters the font lacks.
#[derive(Debug, Clone, PartialEq)]
pub struct TextRun {
    /// Start of the baseline.
    pub x: f32,
    pub y: f32,
    pub text: String,
    /// The width the layout measured: a run the platform draws wider (its
    /// font's spacing differs) is narrowed to it, so runs never overlap.
    pub width: f32,
    /// Index into [`PrintSource::fonts`].
    pub font: usize,
    pub size: f32,
    pub rgba: Rgba,
    /// Drawn heavier, without changing the advances it was measured with.
    pub bold: bool,
    pub italic: bool,
    /// Clockwise rotation in radians about the start of the baseline.
    pub angle: f32,
}

/// An image's pixels: unpremultiplied RGBA8, row by row.
#[derive(Clone, PartialEq, Eq)]
pub struct Bitmap {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

impl std::fmt::Debug for Bitmap {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Bitmap({}×{})", self.width, self.height)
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

/// What gets printed. Called on the thread that lays it out first (the
/// caller's preparing thread), then on the main thread for the dialog's
/// preview and on the print operation's own thread while printing (on
/// Windows, the print system's worker threads), never two at once (it
/// sits behind a mutex); it draws only from its own snapshot. `layout`
/// is called again when the user picks another paper size, scale or
/// option.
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
    /// Rows of page `page` (0-based) as last laid out, with `options`
    /// (syntax colours change the ink only, never the layout).
    fn rows(&self, page: usize, options: PrintOptions) -> Vec<Vec<Run>>;
    /// Drawn pages (#532): lays the document out on pages whose text area
    /// is `width` × `height` points and returns the number of pages (≥ 1);
    /// `None` when this source prints rows with `options` ([`Self::layout`]).
    fn lay_out_drawn(&mut self, width: f64, height: f64, options: PrintOptions) -> Option<usize> {
        let _ = (width, height, options);
        None
    }
    /// What page `page` (0-based) of the last drawn layout shows.
    fn items(&self, page: usize) -> Vec<Item> {
        let _ = page;
        Vec::new()
    }
    /// The fonts [`TextRun::font`] indexes.
    fn fonts(&self) -> Vec<PrintFont> {
        Vec::new()
    }
}

/// Font file bytes, shared with whoever loaded them (egui's fonts, a
/// memory-mapped file): a print job does not copy them (#702 review).
pub type FontBytes = std::sync::Arc<dyn AsRef<[u8]> + Send + Sync>;

/// The font for the printed text: font file data (and the face's index
/// in a collection), else an installed family, else the system's
/// monospaced font.
#[derive(Clone, Default)]
pub struct PrintFont {
    pub data: Option<(FontBytes, u32)>,
    pub family: Option<String>,
    pub size: f64,
}

impl std::fmt::Debug for PrintFont {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PrintFont")
            .field("data", &self.bytes().map(|(d, i)| (d.len(), i)))
            .field("family", &self.family)
            .field("size", &self.size)
            .finish()
    }
}

impl PrintFont {
    /// The font file's bytes and face index, when there are any.
    pub fn bytes(&self) -> Option<(&[u8], u32)> {
        self.data
            .as_ref()
            .map(|(d, i)| ((**d).as_ref(), *i))
            .filter(|(d, _)| !d.is_empty())
    }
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
    /// Windows: the "Text to print" choice and its two items (All text,
    /// Selection), offered when there is a selection (#536).
    pub range: [String; 3],
    /// The Markdown choice (#532), offered with [`Job::markdown`]: its
    /// label as shown ("Markdown:", punctuated for the language), its name
    /// for screen readers ("Markdown"), and its two items (Source,
    /// Preview).
    pub markdown: [String; 4],
}

/// The layout a source already has, made by [`lay_out_for_default_paper`]
/// off the main thread, so the dialog's first preview does not lay the
/// document out again. On Windows it also carries the DirectWrite font
/// made there, so the UI thread does not build it.
#[derive(Debug)]
#[cfg_attr(not(any(target_os = "macos", windows)), allow(dead_code))]
pub struct Prelaid {
    key: LayoutKey,
    pages: usize,
    /// A drawn layout's key instead (#532).
    #[cfg(any(target_os = "macos", windows))]
    drawn: Option<DrawnKey>,
    #[cfg(windows)]
    text: Option<win::Text>,
}

/// What a layout depends on: columns, rows, line numbers and "Selection
/// only" (syntax colours change only the ink).
type LayoutKey = (usize, usize, bool, bool);

/// What a drawn layout depends on: the text area's width and height (as
/// bits) and syntax colours.
#[cfg(any(target_os = "macos", windows))]
type DrawnKey = (u64, u64, bool);

/// A print job.
pub struct Job {
    pub source: Box<dyn PrintSource>,
    pub font: PrintFont,
    pub options: PrintOptions,
    /// Offer "Selection only" in the dialog.
    pub has_selection: bool,
    /// Offer the Markdown choice, Source or Preview (#532); the source
    /// then lays out drawn pages with [`PrintOptions::preview`].
    pub markdown: bool,
    pub labels: Labels,
    pub prelaid: Option<Prelaid>,
    /// The editor window, for the dialog: Windows needs it; the Linux
    /// dialog is made transient for it; macOS finds its window itself.
    pub window: Option<Window>,
}

/// The editor window the print and save dialogs belong to. Made only
/// from the window library's borrowed handles ([`Self::new`]); the
/// addresses inside are only handed back to the system library they came
/// from: as a dialog's owner (HWND, X11 window id), and on Wayland once,
/// to export the window for GTK ([`parenting`] keeps Quit waiting until
/// that is done, so the window is still open).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Window(WindowKind);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WindowKind {
    /// A Win32 `HWND` or an X11 window id.
    Handle(isize),
    /// A Wayland window: the window library's `wl_display *` and the
    /// window's `wl_surface *` (an xdg_toplevel).
    #[cfg_attr(not(all(unix, not(target_os = "macos"))), allow(dead_code))]
    Wayland { display: usize, surface: usize },
}

impl Window {
    /// The window and display the window library lends (e.g. eframe's
    /// `Frame::window_handle` and `display_handle`); `None` for a kind of
    /// window the dialogs do not need (macOS finds its window itself).
    pub fn new(
        window: raw_window_handle::WindowHandle<'_>,
        display: raw_window_handle::DisplayHandle<'_>,
    ) -> Option<Self> {
        use raw_window_handle::{RawDisplayHandle, RawWindowHandle};
        let kind = match (window.as_raw(), display.as_raw()) {
            (RawWindowHandle::Win32(h), _) => WindowKind::Handle(h.hwnd.get()),
            (RawWindowHandle::Xlib(h), _) if h.window != 0 => WindowKind::Handle(h.window as isize),
            (RawWindowHandle::Xcb(h), _) => WindowKind::Handle(h.window.get() as isize),
            (RawWindowHandle::Wayland(w), RawDisplayHandle::Wayland(d)) => WindowKind::Wayland {
                display: d.display.as_ptr() as usize,
                surface: w.surface.as_ptr() as usize,
            },
            _ => return None,
        };
        Some(Self(kind))
    }

    /// The `HWND` or X11 window id, if it is one.
    #[cfg(windows)]
    fn handle(self) -> Option<isize> {
        match self.0 {
            WindowKind::Handle(h) if h != 0 => Some(h),
            _ => None,
        }
    }
}

impl std::fmt::Debug for Job {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Job")
            .field("options", &self.options)
            .field("has_selection", &self.has_selection)
            .field("prelaid", &self.prelaid)
            .finish_non_exhaustive()
    }
}

/// Where the pages go.
#[derive(Debug, Clone)]
pub enum Destination {
    /// The system print dialog, as a sheet on the main window.
    Dialog,
    /// Straight into a PDF file through the same print path, no panels
    /// (tests): on A4, or US Letter with `letter`, at `scale` (1.0 is
    /// 100 %). With `sheet` it runs as the dialog does, as a sheet of a
    /// hidden window with the job on the operation's own thread; `done`
    /// then runs from the main run loop ([`wait`]).
    File {
        path: PathBuf,
        letter: bool,
        scale: f64,
        sheet: bool,
    },
    /// File › Export as PDF… (#537): the pages, as the print dialog would
    /// lay them out on the paper last chosen there (else the system's
    /// default paper), straight into the PDF file `path` with no print
    /// dialog. macOS shows its progress panel (with Stop) as a sheet;
    /// Windows makes the pages on a thread of its own ([`cancel`] stops
    /// it). `done` runs once the file is completely written.
    Export { path: PathBuf, selection_only: bool },
}

/// The Export as PDF save dialog (#537): the system's own save panel with
/// Text³'s options in it.
#[derive(Debug, Clone, Default)]
pub struct SaveDialog {
    /// Title ("Export as PDF"), default button ("Export") and Cancel (the
    /// GTK dialog takes Text³'s word for it; other systems have their own).
    pub title: String,
    pub button: String,
    pub cancel: String,
    /// Suggested file name (with `.pdf`) and folder.
    pub file_name: String,
    pub folder: Option<PathBuf>,
    /// Line numbers, Syntax colors, Header and footer, and their values.
    pub labels: [String; 3],
    pub options: PrintOptions,
    /// "Selection only", offered when there is a selection.
    pub selection: Option<String>,
    /// The Markdown choice (label, name, Source, Preview as in
    /// [`Labels::markdown`]) for a Markdown document, with
    /// `options.preview` its value (#532).
    pub markdown: Option<[String; 4]>,
    /// The editor window (see [`Job::window`]).
    pub window: Option<Window>,
}

/// What the save dialog returned: where to write, and the options as the
/// user left them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveChoice {
    pub path: PathBuf,
    pub options: PrintOptions,
    pub selection_only: bool,
}

/// Shows the Export as PDF save dialog, modal on the editor window (UI
/// thread). The system dialog asks before replacing an existing file.
/// `None` when cancelled or where it cannot be shown.
pub fn save_dialog(d: &SaveDialog) -> Option<SaveChoice> {
    #[cfg(target_os = "macos")]
    return macos::save_dialog(d);
    #[cfg(windows)]
    return win::save_dialog(d);
    #[cfg(not(any(target_os = "macos", windows)))]
    {
        let _ = d;
        None
    }
}

/// Shows the Export as PDF save dialog and hands the choice to `done`:
/// at once on macOS and Windows (their dialogs are modal on the UI
/// thread, see [`save_dialog`]); on Linux from the GTK thread, while the
/// editor window keeps drawing. False when no dialog could be shown
/// (`done` is not called).
pub fn save_dialog_then(d: &SaveDialog, done: Box<dyn FnOnce(Option<SaveChoice>) + Send>) -> bool {
    #[cfg(all(unix, not(target_os = "macos")))]
    return gtk::save_dialog_then(d, done);
    #[cfg(not(all(unix, not(target_os = "macos"))))]
    {
        done(save_dialog(d));
        true
    }
}

/// A new, empty partial file for an export into `target` (the file it
/// resolves to): on macOS in the system's item-replacement folder for
/// `target` (inside the sandbox's reach in the Mac App Store build, and
/// on the same volume); `None` elsewhere, where the caller puts it beside
/// the target.
pub fn partial_for(target: &std::path::Path) -> Option<std::io::Result<PathBuf>> {
    #[cfg(target_os = "macos")]
    return Some(macos::partial_for(target));
    #[cfg(not(target_os = "macos"))]
    {
        let _ = target;
        None
    }
}

/// Swaps the finished `partial` in for `target` (the file it resolves to)
/// with the system's own call, which keeps the target's attributes and
/// permissions: macOS `replaceItemAtURL:`, Windows `ReplaceFileW` (ACL,
/// attributes). A target that did not exist when the export was planned
/// (`existed` false), or is gone now, is moved in exclusively: never over
/// a file that appeared meanwhile (`AlreadyExists`; #618). `None` where
/// there is no system call for an existing target (the caller renames).
/// On failure the target is unchanged and `partial` stays.
pub fn replace_file(
    partial: &std::path::Path,
    target: &std::path::Path,
    existed: bool,
) -> Option<std::io::Result<()>> {
    #[cfg(target_os = "macos")]
    return Some(macos::replace_file(partial, target, existed));
    #[cfg(windows)]
    return Some(win::replace_file(partial, target, existed));
    #[cfg(all(unix, not(target_os = "macos")))]
    return (!existed).then(|| then_flush_folder(target, || link_new(partial, target)));
    #[cfg(not(any(unix, windows)))]
    {
        let _ = (partial, target, existed);
        None
    }
}

/// Swaps the finished partial in (`swap`), then makes the new name
/// durable by flushing `target`'s folder (#660). The partial's own data
/// was flushed before, off the UI thread ([`flush_file`], called by the
/// export's caller once the job has written it). The folder flush comes
/// after the target is replaced and is best effort: it never turns a
/// finished export into a failed one. In the sandboxed Mac App Store
/// build the folder itself is usually out of reach (only the chosen file
/// is granted), so opening it fails and this step does nothing there;
/// on APFS and HFS+ the partial's `F_FULLFSYNC` has already flushed the
/// volume's journal up to the swap.
#[cfg(unix)]
fn then_flush_folder(
    target: &std::path::Path,
    swap: impl FnOnce() -> std::io::Result<()>,
) -> std::io::Result<()> {
    swap()?;
    if let Some(dir) = target.parent().filter(|d| !d.as_os_str().is_empty()) {
        let _ = sync_file(dir);
    }
    Ok(())
}

/// Flushes a finished export's partial file to the disk before it may
/// replace anything (#660), so that a power loss soon after the swap
/// cannot leave an empty or truncated PDF under the chosen name. Slow on
/// a slow volume (USB, SMB), so the caller runs it off the UI thread. On
/// macOS `F_FULLFSYNC` (the drive's cache too), else `fsync`; on Windows
/// `FlushFileBuffers`.
pub fn flush_file(path: &std::path::Path) -> std::io::Result<()> {
    #[cfg(unix)]
    return sync_file(path);
    #[cfg(not(unix))]
    std::fs::OpenOptions::new()
        .write(true)
        .open(path)?
        .sync_all()
}

/// Flushes the file or folder at `path` to the disk: on macOS with
/// `F_FULLFSYNC`, which also empties the drive's own cache (as `std`'s
/// `sync_all` there and so `text3_io`'s save do), falling back to `fsync`
/// on a volume that does not support it (some network and FUSE file
/// systems); elsewhere `fsync`. A read-only handle is enough for both.
#[cfg(unix)]
fn sync_file(path: &std::path::Path) -> std::io::Result<()> {
    let file = std::fs::File::open(path)?;
    #[cfg(target_os = "macos")]
    {
        use std::os::fd::AsRawFd;
        let fd = file.as_raw_fd();
        loop {
            // SAFETY: `fd` is an open descriptor owned by `file`, which
            // lives through the call; F_FULLFSYNC takes no argument.
            #[allow(unsafe_code)]
            let r = unsafe { libc::fcntl(fd, libc::F_FULLFSYNC) };
            if r != -1 {
                return Ok(());
            }
            let e = std::io::Error::last_os_error();
            match e.raw_os_error() {
                Some(libc::EINTR) => continue,
                Some(libc::ENOTSUP | libc::EOPNOTSUPP | libc::EINVAL | libc::ENOTTY) => break,
                _ => return Err(e),
            }
        }
        loop {
            // SAFETY: as above; plain fsync(2) on the same descriptor.
            #[allow(unsafe_code)]
            let r = unsafe { libc::fsync(fd) };
            if r == 0 {
                return Ok(());
            }
            let e = std::io::Error::last_os_error();
            if e.raw_os_error() != Some(libc::EINTR) {
                return Err(e);
            }
        }
    }
    #[cfg(not(target_os = "macos"))]
    file.sync_all()
}

/// Moves `partial` to the new `target` without ever replacing a file
/// there (#618): a hard link (which fails with `AlreadyExists`), then the
/// partial name goes. A volume without hard links (FAT, some shares) gets
/// one more look and a plain rename.
#[cfg(unix)]
fn link_new(partial: &std::path::Path, target: &std::path::Path) -> std::io::Result<()> {
    match std::fs::hard_link(partial, target) {
        Ok(()) => {
            // The PDF is in place; a partial name that cannot go is only a
            // second name for it.
            let _ = std::fs::remove_file(partial);
            Ok(())
        }
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => Err(e),
        Err(_) => {
            if std::fs::symlink_metadata(target).is_ok() {
                return Err(std::io::ErrorKind::AlreadyExists.into());
            }
            std::fs::rename(partial, target)
        }
    }
}

/// Stops a running export now (a forced Quit), before its partial file is
/// removed: on Windows its spooler job is deleted too; elsewhere it is
/// [`cancel`].
pub fn abort_export() {
    #[cfg(windows)]
    win::abort_export();
    #[cfg(not(windows))]
    cancel();
}

/// Whether US Letter is this machine's default paper (Windows; tests).
/// Only with the `test-support` feature (#658).
#[cfg(feature = "test-support")]
#[doc(hidden)]
pub fn default_paper_is_letter() -> bool {
    #[cfg(windows)]
    return win::default_paper_is_letter();
    #[cfg(not(windows))]
    false
}

/// Stops a running export (Windows, Linux; macOS has its progress
/// panel's Stop). Its `done` then reports [`End::Cancelled`].
pub fn cancel() {
    #[cfg(windows)]
    win::CANCEL.store(true, std::sync::atomic::Ordering::Release);
    #[cfg(all(unix, not(target_os = "macos")))]
    gtk::CANCEL.store(true, std::sync::atomic::Ordering::Release);
}

/// How a print job ended, and the options as the user left them in the
/// dialog.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Outcome {
    pub end: End,
    pub pages: usize,
    pub options: PrintOptions,
}

impl Outcome {
    /// Whether the job was printed (or saved).
    pub fn printed(&self) -> bool {
        self.end == End::Printed
    }
}

/// How a print job ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum End {
    /// Printed (or saved).
    Printed,
    /// The user cancelled.
    Cancelled,
    /// The system could not print it.
    Failed,
    /// Windows: the printer reported a problem with the job (error,
    /// offline, out of paper, needs the user, queue blocked); the job was
    /// removed from the queue.
    PrinterProblem,
    /// Windows: the modern dialog could not be shown; the caller retries
    /// on the UI thread with [`retry_classic`], which keeps the job.
    RetryClassic,
}

/// Why printing did not start.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrintError {
    /// This platform cannot print yet.
    Unavailable,
    /// Not called on the main thread.
    NotMainThread,
    /// Another print dialog or job is still running.
    Busy,
    /// Printing to a file needs the "Microsoft Print to PDF" printer,
    /// which is not installed (Windows).
    NoPdfPrinter,
    /// The file could not be written (permissions, disk full, …).
    Io(std::io::ErrorKind),
    /// The system refused the job.
    Failed,
}

/// Starts printing `job`. `done` runs when the dialog closes and the job
/// has finished (at once for a file without `sheet`): on the main thread
/// on macOS, on the print system's thread that ends the job on Windows.
/// On Windows a file goes through the "Microsoft Print to PDF" printer,
/// which writes it a moment after `done`; `letter` applies, `scale` and
/// `sheet` do not.
pub fn print(
    job: Job,
    to: Destination,
    done: Box<dyn FnOnce(Outcome) + Send>,
) -> Result<(), PrintError> {
    #[cfg(target_os = "macos")]
    return macos::print(job, to, done);
    #[cfg(windows)]
    return win::print(job, to, done);
    #[cfg(all(unix, not(target_os = "macos")))]
    return gtk::print(job, to, done);
    #[cfg(not(any(unix, windows)))]
    {
        let _ = (job, to, done);
        Err(PrintError::Unavailable)
    }
}

/// After an [`End::RetryClassic`] outcome: prints the same job with the
/// classic print dialog, on the UI thread, for `window`. `done` runs as
/// for [`print`].
pub fn retry_classic(
    window: Option<Window>,
    done: Box<dyn FnOnce(Outcome) + Send>,
) -> Result<(), PrintError> {
    #[cfg(windows)]
    return win::retry_classic(window, done);
    #[cfg(not(windows))]
    {
        let _ = (window, done);
        Err(PrintError::Unavailable)
    }
}

/// Whether a printed job is still being handed to the system (Quit waits
/// for that). On Windows only while the job's pages are being made, not
/// while the dialog is open; on macOS while the panel or job runs.
pub fn making() -> bool {
    #[cfg(windows)]
    return win::MAKING.load(std::sync::atomic::Ordering::Acquire);
    #[cfg(all(unix, not(target_os = "macos")))]
    return gtk::MAKING.load(std::sync::atomic::Ordering::Acquire);
    #[cfg(not(any(windows, all(unix, not(target_os = "macos")))))]
    busy()
}

/// Whether Quit must wait a moment (Linux on Wayland): the GTK thread is
/// about to export, or is exporting, the editor window for a dialog's
/// parent, which uses the window and its display connection; the window
/// library must not close them meanwhile. Once per process, usually
/// about a millisecond (#637). False elsewhere.
pub fn parenting() -> bool {
    #[cfg(all(unix, not(target_os = "macos")))]
    return gtk::PARENTING.load(std::sync::atomic::Ordering::Acquire);
    #[cfg(not(all(unix, not(target_os = "macos"))))]
    false
}

/// Lays `source` out for the default paper (the system's page setup with
/// Text³'s margins at 100 %), from any thread, so the dialog opens on a
/// finished layout. `None` where printing is not available.
pub fn lay_out_for_default_paper(
    source: &mut dyn PrintSource,
    font: &PrintFont,
    options: PrintOptions,
) -> Option<Prelaid> {
    #[cfg(target_os = "macos")]
    return Some(macos::lay_out_for_default_paper(source, font, options));
    #[cfg(windows)]
    return win::lay_out_for_default_paper(source, font, options);
    #[cfg(not(any(target_os = "macos", windows)))]
    {
        let _ = (source, font, options);
        None
    }
}

/// Whether a print dialog is open or a job is running, in this process.
pub fn busy() -> bool {
    BUSY.load(std::sync::atomic::Ordering::Acquire)
}

static BUSY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Runs the main thread's run loop until no job is running or `timeout`
/// passes (tests of the sheet path). Returns whether the jobs finished.
pub fn wait(timeout: std::time::Duration) -> bool {
    #[cfg(target_os = "macos")]
    return macos::wait(timeout);
    #[cfg(not(target_os = "macos"))]
    {
        let _ = timeout;
        !busy()
    }
}

/// Where text lies in a PDF file, read back with the system's PDF reader
/// (tests of the print path, #540). Only with the `test-support` feature
/// (#544).
#[cfg(feature = "test-support")]
#[doc(hidden)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PdfTextBox {
    /// Page width in points.
    pub width: f64,
    /// The furthest right any character reaches, on any page.
    pub right: f64,
    /// Median height of a character's box.
    pub glyph_height: f64,
    /// Every character lies within its page.
    pub inside: bool,
}

/// Writes `source`'s pages, as laid out for A4 with `options`, into a
/// PDF at `path` without the print system (tests of drawn pages, #532):
/// from any thread. Returns the number of pages; `None` where the platform
/// has no such path or the file cannot be written.
#[doc(hidden)]
#[cfg(feature = "test-support")]
pub fn write_pdf(
    source: Box<dyn PrintSource>,
    font: &PrintFont,
    options: PrintOptions,
    path: &std::path::Path,
) -> Option<usize> {
    #[cfg(target_os = "macos")]
    return macos::write_pdf(source, font, options, path);
    #[cfg(all(unix, not(target_os = "macos")))]
    return gtk::write_pdf(source, font, options, path);
    #[cfg(windows)]
    return win::write_pdf_for_tests(source, font, options, path);
    #[cfg(not(any(unix, windows)))]
    {
        let _ = (source, font, options, path);
        None
    }
}

/// The Title of the PDF at `path`, from the system's PDF reader (tests of
/// Export as PDF); `None` where there is none.
#[cfg(feature = "test-support")]
#[doc(hidden)]
pub fn pdf_title(path: &std::path::Path) -> Option<String> {
    #[cfg(target_os = "macos")]
    return macos::pdf_title(path);
    #[cfg(not(target_os = "macos"))]
    {
        let _ = path;
        None
    }
}

/// The text of the PDF at `path`, from the system's PDF reader (tests of
/// Export as PDF); `None` where there is none (Windows, Linux).
#[cfg(feature = "test-support")]
#[doc(hidden)]
pub fn pdf_text(path: &std::path::Path) -> Option<String> {
    #[cfg(target_os = "macos")]
    return macos::pdf_text(path);
    #[cfg(not(target_os = "macos"))]
    {
        let _ = path;
        None
    }
}

/// [`PdfTextBox`] of the PDF at `path`; `None` where there is no system
/// PDF reader (other platforms) or the file is not a PDF.
#[cfg(feature = "test-support")]
#[doc(hidden)]
pub fn pdf_text_box(path: &std::path::Path) -> Option<PdfTextBox> {
    #[cfg(target_os = "macos")]
    return macos::pdf_text_box(path);
    #[cfg(not(target_os = "macos"))]
    {
        let _ = path;
        None
    }
}

/// Today's date in the local time zone as ISO 8601 (2026-12-04), for the
/// page header. `None` where the platform's calendar is not reached.
pub fn local_date() -> Option<String> {
    #[cfg(target_os = "macos")]
    return macos::local_date();
    #[cfg(windows)]
    return win::local_date();
    #[cfg(all(unix, not(target_os = "macos")))]
    return gtk::local_date();
    #[cfg(not(any(unix, windows)))]
    None
}

/// Rows above and below the text when the header and footer are on: the
/// header and a blank row, a blank row and the footer.
const DECOR_ROWS: usize = 4;

/// Grey for the header and footer: the Light theme's muted text colour.
pub const DECOR_RGB: [u8; 3] = [0x5a, 0x5a, 0x55];

#[cfg(all(unix, not(target_os = "macos")))]
mod gtk;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(any(windows, test))]
mod swap;
#[cfg(windows)]
mod win;

#[cfg(test)]
mod tests {
    /// #660: a finished file, and on Unix a folder, can be flushed; a
    /// missing one is an error, never a silent success.
    #[test]
    fn flush_file_flushes_or_fails() {
        let dir = std::env::temp_dir().join(format!("text3-flush-file-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let pdf = dir.join("partial.pdf");
        std::fs::write(&pdf, b"%PDF-1.7 %%EOF\n").unwrap();
        super::flush_file(&pdf).unwrap();
        #[cfg(unix)]
        super::flush_file(&dir).unwrap();
        assert!(super::flush_file(&dir.join("gone.pdf")).is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// #660: a new PDF (Linux: no system call for an existing target) is
    /// moved in and its folder flushed, never over a file that is there.
    #[cfg(unix)]
    #[test]
    fn a_new_pdf_is_moved_in_exclusively() {
        let dir = std::env::temp_dir().join(format!("text3-new-pdf-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (partial, target) = (dir.join("partial.pdf"), dir.join("notes.pdf"));
        std::fs::write(&partial, b"new").unwrap();
        super::replace_file(&partial, &target, false)
            .expect("a system swap")
            .unwrap();
        assert_eq!(std::fs::read(&target).unwrap(), b"new");
        assert!(!partial.exists());
        std::fs::write(&partial, b"newer").unwrap();
        let e = super::replace_file(&partial, &target, false)
            .expect("a system swap")
            .unwrap_err();
        assert_eq!(e.kind(), std::io::ErrorKind::AlreadyExists);
        assert_eq!(std::fs::read(&target).unwrap(), b"new");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
