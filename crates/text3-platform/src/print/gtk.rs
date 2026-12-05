//! Linux printing: GtkPrintOperation (GTK 3), loaded when the user first
//! prints (docs/adr/0005-printing.md, #538).
//!
//! GTK is not linked. The first print opens `libgtk-3.so.0` with
//! `dlopen` (libc, already a dependency) and looks up the few functions
//! it needs; GLib, GObject, Pango and Cairo come with it (`dlsym` on the
//! GTK handle also searches the libraries it depends on). Nothing is
//! loaded before that, so start-up, memory and the package's
//! dependencies stay as they are; without GTK 3, Print is not offered
//! ([`installed`]).
//!
//! Threads. GTK is only ever called on one thread of its own,
//! `text3-gtk`, started at the first print and kept for the process's
//! life (GTK cannot be unloaded once GLib has started its threads). It
//! runs one task at a time from a channel: a print dialog
//! (`gtk_print_operation_run`, which runs GTK's own loop while the
//! dialog is open), an export, or the Export as PDF save dialog. The
//! page source is drawn only there, from its own snapshot.
//!
//! Before `gtk_init`: `gtk_disable_setlocale`, so GTK does not change
//! the process's locale; on X11 the window library's Xlib error handler
//! is put back after GTK has installed its own (GDK's would end the
//! process on an X error that is not its own).
//!
//! The dialog is not transient for the Text³ window: the window library
//! hands out no surface GTK could parent to.

use std::ffi::{CStr, CString, c_char, c_int, c_uint, c_ulong, c_void};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Mutex, OnceLock};

use super::{
    BUSY, DECOR_RGB, DECOR_ROWS, Destination, End, Job, LayoutKey, Outcome, PrintError,
    PrintOptions, Run,
};

/// The side margin, as on macOS: 0.5 in.
const SIDE: f64 = 36.0;
/// Pango's units per point.
const PANGO_SCALE: f64 = 1024.0;

// GTK 3 enum values (gtkenums.h, gtkprintoperation.h).
const GTK_UNIT_POINTS: c_int = 1;
const ACTION_PRINT_DIALOG: c_int = 0;
const ACTION_EXPORT: c_int = 3;
const RESULT_APPLY: c_int = 1;
const RESULT_CANCEL: c_int = 2;
const PRINT_PAGES_ALL: c_int = 0;
const PRINT_PAGES_SELECTION: c_int = 3;
const ORIENTATION_VERTICAL: c_int = 1;
const FILE_CHOOSER_ACTION_SAVE: c_int = 1;
const RESPONSE_ACCEPT: c_int = -3;
const RESPONSE_CANCEL: c_int = -6;
const CAIRO_SURFACE_TYPE_PDF: c_int = 1;
const CAIRO_PDF_METADATA_TITLE: c_int = 0;

type Ptr = *mut c_void;

/// Declares the functions looked up in the GTK library, as a struct of
/// function pointers.
macro_rules! api {
    ($($name:ident: fn($($arg:ty),*) $(-> $ret:ty)?;)*) => {
        struct Api {
            $($name: unsafe extern "C" fn($($arg),*) $(-> $ret)?,)*
            gtk_file_chooser_dialog_new: unsafe extern "C" fn(
                *const c_char, Ptr, c_int, *const c_char, ...
            ) -> Ptr,
            /// Cairo 1.16 and later: the PDF's Title (optional).
            cairo_pdf_surface_set_metadata: Option<unsafe extern "C" fn(Ptr, c_int, *const c_char)>,
        }

        impl Api {
            /// Looks every function up in `lib`; `None` if one is missing.
            ///
            /// # Safety
            /// `lib` is a handle from `dlopen` of GTK 3, whose functions
            /// have the C signatures declared here (GTK 3.22 API).
            #[allow(unsafe_code)]
            unsafe fn load(lib: Ptr) -> Option<Self> {
                unsafe fn sym(lib: Ptr, name: &CStr) -> Option<Ptr> {
                    // SAFETY: a valid handle and a NUL-terminated name.
                    #[allow(unsafe_code)]
                    let p = unsafe { libc::dlsym(lib, name.as_ptr()) };
                    (!p.is_null()).then_some(p)
                }
                // SAFETY: each pointer is the named GTK, GLib, GObject,
                // Pango or Cairo function, whose C signature is the one
                // declared (the transmute only gives it its type).
                unsafe {
                    Some(Self {
                        $($name: std::mem::transmute::<Ptr, unsafe extern "C" fn($($arg),*) $(-> $ret)?>(
                            sym(lib, &CString::new(stringify!($name)).ok()?)?
                        ),)*
                        gtk_file_chooser_dialog_new: std::mem::transmute::<Ptr, unsafe extern "C" fn(
                            *const c_char, Ptr, c_int, *const c_char, ...
                        ) -> Ptr>(sym(lib, c"gtk_file_chooser_dialog_new")?),
                        cairo_pdf_surface_set_metadata: sym(lib, c"cairo_pdf_surface_set_metadata")
                            .map(|p| std::mem::transmute::<Ptr, unsafe extern "C" fn(Ptr, c_int, *const c_char)>(p)),
                    })
                }
            }
        }
    };
}

api! {
    gtk_disable_setlocale: fn();
    gtk_init_check: fn(*mut c_int, *mut *mut *mut c_char) -> c_int;
    gtk_print_operation_new: fn() -> Ptr;
    gtk_print_operation_set_job_name: fn(Ptr, *const c_char);
    gtk_print_operation_set_n_pages: fn(Ptr, c_int);
    gtk_print_operation_set_unit: fn(Ptr, c_int);
    gtk_print_operation_set_default_page_setup: fn(Ptr, Ptr);
    gtk_print_operation_set_print_settings: fn(Ptr, Ptr);
    gtk_print_operation_get_print_settings: fn(Ptr) -> Ptr;
    gtk_print_operation_set_export_filename: fn(Ptr, *const c_char);
    gtk_print_operation_set_custom_tab_label: fn(Ptr, *const c_char);
    gtk_print_operation_set_support_selection: fn(Ptr, c_int);
    gtk_print_operation_set_has_selection: fn(Ptr, c_int);
    gtk_print_operation_set_embed_page_setup: fn(Ptr, c_int);
    gtk_print_operation_run: fn(Ptr, c_int, Ptr, *mut Ptr) -> c_int;
    gtk_print_context_get_cairo_context: fn(Ptr) -> Ptr;
    gtk_print_context_get_width: fn(Ptr) -> f64;
    gtk_print_context_get_height: fn(Ptr) -> f64;
    gtk_print_context_create_pango_layout: fn(Ptr) -> Ptr;
    gtk_print_settings_get_print_pages: fn(Ptr) -> c_int;
    gtk_print_settings_set_print_pages: fn(Ptr, c_int);
    gtk_page_setup_new: fn() -> Ptr;
    gtk_page_setup_set_paper_size: fn(Ptr, Ptr);
    gtk_page_setup_set_top_margin: fn(Ptr, f64, c_int);
    gtk_page_setup_set_bottom_margin: fn(Ptr, f64, c_int);
    gtk_page_setup_set_left_margin: fn(Ptr, f64, c_int);
    gtk_page_setup_set_right_margin: fn(Ptr, f64, c_int);
    gtk_paper_size_new: fn(*const c_char) -> Ptr;
    gtk_paper_size_free: fn(Ptr);
    gtk_box_new: fn(c_int, c_int) -> Ptr;
    gtk_box_pack_start: fn(Ptr, Ptr, c_int, c_int, c_uint);
    gtk_container_set_border_width: fn(Ptr, c_uint);
    gtk_check_button_new_with_label: fn(*const c_char) -> Ptr;
    gtk_toggle_button_set_active: fn(Ptr, c_int);
    gtk_toggle_button_get_active: fn(Ptr) -> c_int;
    gtk_widget_show_all: fn(Ptr);
    gtk_widget_destroy: fn(Ptr);
    gtk_dialog_run: fn(Ptr) -> c_int;
    gtk_dialog_set_default_response: fn(Ptr, c_int);
    gtk_events_pending: fn() -> c_int;
    gtk_main_iteration: fn() -> c_int;
    gtk_file_chooser_set_do_overwrite_confirmation: fn(Ptr, c_int);
    gtk_file_chooser_set_current_name: fn(Ptr, *const c_char);
    gtk_file_chooser_set_current_folder: fn(Ptr, *const c_char) -> c_int;
    gtk_file_chooser_get_filename: fn(Ptr) -> *mut c_char;
    gtk_file_chooser_add_choice: fn(Ptr, *const c_char, *const c_char, *const *const c_char, *const *const c_char);
    gtk_file_chooser_set_choice: fn(Ptr, *const c_char, *const c_char);
    gtk_file_chooser_get_choice: fn(Ptr, *const c_char) -> *const c_char;
    g_signal_connect_data: fn(Ptr, *const c_char, Ptr, Ptr, Ptr, c_int) -> c_ulong;
    g_object_ref: fn(Ptr) -> Ptr;
    g_object_unref: fn(Ptr);
    g_free: fn(Ptr);
    g_error_free: fn(Ptr);
    pango_font_description_from_string: fn(*const c_char) -> Ptr;
    pango_font_description_free: fn(Ptr);
    pango_layout_set_font_description: fn(Ptr, Ptr);
    pango_layout_set_text: fn(Ptr, *const c_char, c_int);
    pango_layout_get_size: fn(Ptr, *mut c_int, *mut c_int);
    pango_cairo_show_layout: fn(Ptr, Ptr);
    cairo_move_to: fn(Ptr, f64, f64);
    cairo_get_target: fn(Ptr) -> Ptr;
    cairo_surface_get_type: fn(Ptr) -> c_int;
    cairo_set_source_rgb: fn(Ptr, f64, f64, f64);
}

/// The GTK library's file name.
const LIBRARY: &str = "libgtk-3.so.0";

/// Whether GTK 3 is installed, by looking for its library where the
/// dynamic loader looks (a few `stat` calls, once; nothing is loaded).
pub(super) fn installed() -> bool {
    static FOUND: OnceLock<bool> = OnceLock::new();
    *FOUND.get_or_init(|| {
        let extra = std::env::var_os("LD_LIBRARY_PATH").unwrap_or_default();
        std::env::split_paths(&extra)
            .chain(
                [
                    "/usr/lib/x86_64-linux-gnu",
                    "/usr/lib/aarch64-linux-gnu",
                    "/usr/lib/arm-linux-gnueabihf",
                    "/usr/lib/i386-linux-gnu",
                    "/lib/x86_64-linux-gnu",
                    "/lib/aarch64-linux-gnu",
                    "/usr/lib64",
                    "/usr/lib",
                    "/lib64",
                    "/lib",
                    "/usr/local/lib",
                    "/app/lib",
                ]
                .into_iter()
                .map(std::path::PathBuf::from),
            )
            .any(|dir| dir.join(LIBRARY).exists())
    })
}

/// A piece of work for the GTK thread.
type Task = Box<dyn FnOnce(&'static Api) + Send>;

/// The GTK thread's queue; `None` when GTK could not be loaded or
/// started (no display, no GTK 3).
fn gtk() -> Option<&'static Sender<Task>> {
    static QUEUE: OnceLock<Option<Sender<Task>>> = OnceLock::new();
    QUEUE
        .get_or_init(|| {
            let (tx, rx) = channel::<Task>();
            let (ready, started) = channel();
            std::thread::Builder::new()
                .name("text3-gtk".into())
                .spawn(move || {
                    let api = start();
                    let _ = ready.send(api.is_some());
                    if let Some(api) = api {
                        for task in rx {
                            task(api);
                        }
                    }
                })
                .ok()?;
            started.recv().unwrap_or(false).then_some(tx)
        })
        .as_ref()
}

/// Loads GTK and initialises it on the calling thread (the GTK thread).
fn start() -> Option<&'static Api> {
    let name = CString::new(LIBRARY).ok()?;
    // SAFETY: dlopen with a NUL-terminated name; the handle is never
    // closed (GLib cannot be unloaded once started).
    #[allow(unsafe_code)]
    let lib = unsafe { libc::dlopen(name.as_ptr(), libc::RTLD_NOW | libc::RTLD_LOCAL) };
    if lib.is_null() {
        return None;
    }
    // SAFETY: `lib` is GTK 3 (its soname); see Api::load.
    #[allow(unsafe_code)]
    let api: &'static Api = Box::leak(Box::new(unsafe { Api::load(lib) }?));
    let x_handler = XErrorHandler::current();
    // SAFETY: GTK's documented start: no locale change, then init with
    // no arguments. It returns false without a display.
    #[allow(unsafe_code)]
    let ok = unsafe {
        (api.gtk_disable_setlocale)();
        (api.gtk_init_check)(std::ptr::null_mut(), std::ptr::null_mut()) != 0
    };
    if let Some(h) = x_handler {
        h.restore();
    }
    ok.then_some(api)
}

/// The Xlib error handler the window library installed, to put back
/// after GTK installs its own. `None` when Xlib is not loaded (Wayland).
struct XErrorHandler {
    set: unsafe extern "C" fn(Ptr) -> Ptr,
    previous: Ptr,
}

impl XErrorHandler {
    fn current() -> Option<Self> {
        // SAFETY: RTLD_NOLOAD only returns a handle to a library that is
        // already loaded; XSetErrorHandler takes and returns a handler
        // function pointer (or null for the default). Setting the
        // previous one straight back leaves it in place.
        #[allow(unsafe_code)]
        unsafe {
            let lib = libc::dlopen(c"libX11.so.6".as_ptr(), libc::RTLD_NOW | libc::RTLD_NOLOAD);
            if lib.is_null() {
                return None;
            }
            let p = libc::dlsym(lib, c"XSetErrorHandler".as_ptr());
            if p.is_null() {
                return None;
            }
            let set = std::mem::transmute::<Ptr, unsafe extern "C" fn(Ptr) -> Ptr>(p);
            let previous = set(std::ptr::null_mut());
            set(previous);
            Some(Self { set, previous })
        }
    }

    fn restore(&self) {
        // SAFETY: puts back the handler read in `current`.
        #[allow(unsafe_code)]
        unsafe {
            (self.set)(self.previous);
        }
    }
}

/// An export is being written (Quit waits for it; an open print dialog
/// does not hold Quit up).
pub(super) static MAKING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The print settings the user left in the dialog last time (paper,
/// printer), reused for the next print and for exports. GTK thread only.
struct Settings(Ptr);
// SAFETY: only read and written on the GTK thread (in tasks); the mutex
// only satisfies `static`.
#[allow(unsafe_code)]
unsafe impl Send for Settings {}
static LAST_SETTINGS: Mutex<Settings> = Mutex::new(Settings(std::ptr::null_mut()));

/// Font metrics in points: the column advance, the row height (rounded
/// up) and the space above the glyphs inside a row.
#[derive(Clone, Copy, Debug, Default)]
struct Metrics {
    advance: f64,
    line: f64,
    pad: f64,
}

/// One print operation, alive on the GTK thread while it runs; GTK's
/// signal handlers get a pointer to it.
struct Op {
    api: &'static Api,
    job: Job,
    options: PrintOptions,
    /// An export's fixed choice; the dialog's comes from its settings.
    selection_only: Option<bool>,
    font: Ptr,
    boxes: [Ptr; 3],
    m: Metrics,
    pages: usize,
    laid_out: Option<LayoutKey>,
}

/// Draws and measures with a Pango layout of `ctx` in Text³'s font.
fn layout(op: &Op, ctx: Ptr) -> Ptr {
    // SAFETY: a print context passed by GTK, and a font description made
    // for this operation.
    #[allow(unsafe_code)]
    unsafe {
        let l = (op.api.gtk_print_context_create_pango_layout)(ctx);
        (op.api.pango_layout_set_font_description)(l, op.font);
        l
    }
}

/// The layout's size for `text`, in points.
fn size(api: &Api, l: Ptr, text: &str) -> (f64, f64) {
    let (mut w, mut h) = (0, 0);
    // SAFETY: a valid layout; the text with its length (not NUL-ended).
    #[allow(unsafe_code)]
    unsafe {
        (api.pango_layout_set_text)(l, text.as_ptr().cast(), text.len() as c_int);
        (api.pango_layout_get_size)(l, &mut w, &mut h);
    }
    (f64::from(w) / PANGO_SCALE, f64::from(h) / PANGO_SCALE)
}

/// Draws `text` in `rgb` with its top-left corner at (`x`, `y`).
fn show(api: &Api, cr: Ptr, l: Ptr, text: &str, rgb: [u8; 3], x: f64, y: f64) {
    if text.is_empty() {
        return;
    }
    let c = |v: u8| f64::from(v) / 255.0;
    // SAFETY: the page's Cairo context and a layout of it.
    #[allow(unsafe_code)]
    unsafe {
        (api.cairo_set_source_rgb)(cr, c(rgb[0]), c(rgb[1]), c(rgb[2]));
        (api.cairo_move_to)(cr, x, y);
        (api.pango_layout_set_text)(l, text.as_ptr().cast(), text.len() as c_int);
        (api.pango_cairo_show_layout)(cr, l);
    }
}

/// The operation behind a signal's user data.
///
/// # Safety
/// `data` is the `&mut Op` passed to `g_signal_connect_data`, alive for
/// the whole `gtk_print_operation_run`, which calls the handlers on this
/// thread one at a time while nothing else holds the `Op`.
#[allow(unsafe_code)]
unsafe fn op<'a>(data: Ptr) -> &'a mut Op {
    // SAFETY: as documented above.
    unsafe { &mut *data.cast::<Op>() }
}

extern "C" fn create_custom_widget(_operation: Ptr, data: Ptr) -> Ptr {
    // SAFETY: see `op`.
    #[allow(unsafe_code)]
    let op = unsafe { op(data) };
    let api = op.api;
    let on = [
        op.options.line_numbers,
        op.options.syntax_colors,
        op.options.header_footer,
    ];
    // SAFETY: GTK widget calls on the GTK thread; the labels are
    // NUL-terminated for the call; GTK owns the widgets once packed.
    #[allow(unsafe_code)]
    unsafe {
        let b = (api.gtk_box_new)(ORIENTATION_VERTICAL, 6);
        (api.gtk_container_set_border_width)(b, 12);
        for (i, label) in op.job.labels.options.iter().enumerate() {
            let label = CString::new(label.replace('\0', "")).unwrap_or_default();
            let check = (api.gtk_check_button_new_with_label)(label.as_ptr());
            (api.gtk_toggle_button_set_active)(check, c_int::from(on[i]));
            (api.gtk_box_pack_start)(b, check, 0, 0, 0);
            op.boxes[i] = check;
        }
        (api.gtk_widget_show_all)(b);
        b
    }
}

extern "C" fn custom_widget_apply(_operation: Ptr, _widget: Ptr, data: Ptr) {
    // SAFETY: see `op`.
    #[allow(unsafe_code)]
    let op = unsafe { op(data) };
    // SAFETY: the check buttons made in `create_custom_widget`, alive
    // until the dialog is destroyed after this signal.
    #[allow(unsafe_code)]
    let on = |b: Ptr| !b.is_null() && unsafe { (op.api.gtk_toggle_button_get_active)(b) } != 0;
    op.options = PrintOptions {
        line_numbers: on(op.boxes[0]),
        syntax_colors: on(op.boxes[1]),
        header_footer: on(op.boxes[2]),
    };
}

extern "C" fn begin_print(operation: Ptr, ctx: Ptr, data: Ptr) {
    // SAFETY: see `op`.
    #[allow(unsafe_code)]
    let op = unsafe { op(data) };
    let api = op.api;
    let l = layout(op, ctx);
    let (advance, natural) = size(api, l, "0");
    // SAFETY: the layout made above; the context passed by GTK.
    #[allow(unsafe_code)]
    let (w, h) = unsafe {
        (api.g_object_unref)(l);
        (
            (api.gtk_print_context_get_width)(ctx),
            (api.gtk_print_context_get_height)(ctx),
        )
    };
    title_pdf(op, ctx);
    let line = natural.ceil().max(1.0);
    op.m = Metrics {
        advance: if advance > 0.0 { advance } else { 6.0 },
        line,
        pad: (line - natural) / 2.0,
    };
    let selection_only = op.selection_only.unwrap_or_else(|| {
        // SAFETY: the operation's own settings object (not owned here).
        #[allow(unsafe_code)]
        unsafe {
            let s = (api.gtk_print_operation_get_print_settings)(operation);
            !s.is_null() && (api.gtk_print_settings_get_print_pages)(s) == PRINT_PAGES_SELECTION
        }
    }) && op.job.has_selection;
    let cols = (w.max(72.0) / op.m.advance).floor().max(1.0) as usize;
    let decor = if op.options.header_footer {
        DECOR_ROWS
    } else {
        0
    };
    let rows = ((h.max(72.0) / line).floor() as usize)
        .saturating_sub(decor)
        .max(1);
    let key = (cols, rows, op.options.line_numbers, selection_only);
    if op.laid_out != Some(key) {
        op.pages = op
            .job
            .source
            .layout(cols, rows, op.options, selection_only)
            .max(1);
        op.laid_out = Some(key);
    }
    // SAFETY: the running operation.
    #[allow(unsafe_code)]
    unsafe {
        (api.gtk_print_operation_set_n_pages)(operation, op.pages as c_int);
    }
}

/// An exported PDF's Title is the document's name, as in its header.
fn title_pdf(op: &Op, ctx: Ptr) {
    let Some(set) = op.api.cairo_pdf_surface_set_metadata else {
        return;
    };
    let Ok(title) = CString::new(op.job.labels.job.replace('\0', "")) else {
        return;
    };
    // SAFETY: the context's Cairo target surface; the metadata call is
    // made only on a PDF surface, with a NUL-terminated title it copies.
    #[allow(unsafe_code)]
    unsafe {
        let cr = (op.api.gtk_print_context_get_cairo_context)(ctx);
        let surface = (op.api.cairo_get_target)(cr);
        if !surface.is_null() && (op.api.cairo_surface_get_type)(surface) == CAIRO_SURFACE_TYPE_PDF
        {
            set(surface, CAIRO_PDF_METADATA_TITLE, title.as_ptr());
        }
    }
}

extern "C" fn draw_page(_operation: Ptr, ctx: Ptr, page: c_int, data: Ptr) {
    // SAFETY: see `op`.
    #[allow(unsafe_code)]
    let op = unsafe { op(data) };
    let api = op.api;
    let page = (page.max(0) as usize).min(op.pages.saturating_sub(1));
    let m = op.m;
    // SAFETY: the context passed by GTK for this page.
    #[allow(unsafe_code)]
    let (cr, w, h) = unsafe {
        (
            (api.gtk_print_context_get_cairo_context)(ctx),
            (api.gtk_print_context_get_width)(ctx),
            (api.gtk_print_context_get_height)(ctx),
        )
    };
    let l = layout(op, ctx);
    let mut first_row = 0;
    if op.options.header_footer {
        let d = op.job.source.decor(page, op.pages);
        show(api, cr, l, &d.left, DECOR_RGB, 0.0, m.pad);
        let (rw, _) = size(api, l, &d.right);
        show(api, cr, l, &d.right, DECOR_RGB, w - rw, m.pad);
        let (fw, _) = size(api, l, &d.footer);
        show(
            api,
            cr,
            l,
            &d.footer,
            DECOR_RGB,
            (w - fw) / 2.0,
            h - m.line + m.pad,
        );
        first_row = DECOR_ROWS / 2;
    }
    for (i, row) in op.job.source.rows(page, op.options).iter().enumerate() {
        let y = (i + first_row) as f64 * m.line + m.pad;
        for Run { col, text, rgb } in row {
            show(api, cr, l, text, *rgb, *col as f64 * m.advance, y);
        }
    }
    // SAFETY: the layout made above.
    #[allow(unsafe_code)]
    unsafe {
        (api.g_object_unref)(l);
    }
}

/// A Pango font description for the job's font: its family at its size,
/// else the system's monospaced font.
fn font_description(api: &Api, job: &Job) -> Ptr {
    let family = job
        .font
        .family
        .as_deref()
        .filter(|f| !f.is_empty() && !f.contains(['\0', ',']))
        .unwrap_or("Monospace");
    let size = if job.font.size > 0.0 {
        job.font.size
    } else {
        10.0
    };
    let desc = CString::new(format!("{family} {size}")).unwrap_or_default();
    // SAFETY: a NUL-terminated description string.
    #[allow(unsafe_code)]
    unsafe {
        (api.pango_font_description_from_string)(desc.as_ptr())
    }
}

/// A page setup with Text³'s margins, on `paper` (a PWG name) or the
/// default paper.
fn page_setup(api: &Api, paper: Option<&CStr>) -> Ptr {
    // SAFETY: GTK object calls on the GTK thread; the paper size is
    // copied by the setup and freed here.
    #[allow(unsafe_code)]
    unsafe {
        let setup = (api.gtk_page_setup_new)();
        if let Some(name) = paper {
            let size = (api.gtk_paper_size_new)(name.as_ptr());
            if !size.is_null() {
                (api.gtk_page_setup_set_paper_size)(setup, size);
                (api.gtk_paper_size_free)(size);
            }
        }
        (api.gtk_page_setup_set_top_margin)(setup, SIDE, GTK_UNIT_POINTS);
        (api.gtk_page_setup_set_bottom_margin)(setup, SIDE, GTK_UNIT_POINTS);
        (api.gtk_page_setup_set_left_margin)(setup, SIDE, GTK_UNIT_POINTS);
        (api.gtk_page_setup_set_right_margin)(setup, SIDE, GTK_UNIT_POINTS);
        setup
    }
}

/// Runs `job` on the GTK thread: the print dialog, or an export to a PDF.
fn run(api: &'static Api, job: Job, to: Destination) -> Outcome {
    let options = job.options;
    let (action, export, paper, selection_only) = match &to {
        Destination::Dialog => (ACTION_PRINT_DIALOG, None, None, None),
        Destination::File { path, letter, .. } => (
            ACTION_EXPORT,
            Some(path.clone()),
            Some(if *letter { c"na_letter" } else { c"iso_a4" }),
            Some(false),
        ),
        Destination::Export {
            path,
            selection_only,
        } => (
            ACTION_EXPORT,
            Some(path.clone()),
            None,
            Some(*selection_only),
        ),
    };
    let mut op = Box::new(Op {
        api,
        font: std::ptr::null_mut(),
        options,
        selection_only,
        boxes: [std::ptr::null_mut(); 3],
        m: Metrics::default(),
        pages: 1,
        laid_out: None,
        job,
    });
    op.font = font_description(api, &op.job);
    let name = CString::new(op.job.labels.job.replace('\0', "")).unwrap_or_default();
    let tab = CString::new(op.job.labels.summary.replace('\0', "")).unwrap_or_default();
    let file = export.as_ref().and_then(|p| {
        use std::os::unix::ffi::OsStrExt;
        CString::new(p.as_os_str().as_bytes()).ok()
    });
    let has_selection = c_int::from(op.job.has_selection);
    let data: Ptr = (&raw mut *op).cast();
    let mut error: Ptr = std::ptr::null_mut();
    // SAFETY: GTK calls on the GTK thread. The handlers are C functions
    // of the signals' signatures (cast to GCallback as g_signal_connect
    // does), their user data is `op`, which outlives the run; the strings
    // are NUL-terminated and copied by GTK; the setup and the operation
    // are released here, the settings kept (with their own reference).
    #[allow(unsafe_code)]
    let (result, settings) = unsafe {
        let o = (api.gtk_print_operation_new)();
        let connect = |signal: &CStr, handler: Ptr| {
            (api.g_signal_connect_data)(o, signal.as_ptr(), handler, data, std::ptr::null_mut(), 0);
        };
        connect(
            c"begin-print",
            begin_print as extern "C" fn(Ptr, Ptr, Ptr) as Ptr,
        );
        connect(
            c"draw-page",
            draw_page as extern "C" fn(Ptr, Ptr, c_int, Ptr) as Ptr,
        );
        (api.gtk_print_operation_set_job_name)(o, name.as_ptr());
        (api.gtk_print_operation_set_unit)(o, GTK_UNIT_POINTS);
        let setup = page_setup(api, paper);
        (api.gtk_print_operation_set_default_page_setup)(o, setup);
        let last = LAST_SETTINGS
            .lock()
            .map(|s| s.0)
            .unwrap_or(std::ptr::null_mut());
        if !last.is_null() && paper.is_none() {
            (api.gtk_print_operation_set_print_settings)(o, last);
        }
        if action == ACTION_PRINT_DIALOG {
            connect(
                c"create-custom-widget",
                create_custom_widget as extern "C" fn(Ptr, Ptr) -> Ptr as Ptr,
            );
            connect(
                c"custom-widget-apply",
                custom_widget_apply as extern "C" fn(Ptr, Ptr, Ptr) as Ptr,
            );
            (api.gtk_print_operation_set_custom_tab_label)(o, tab.as_ptr());
            (api.gtk_print_operation_set_embed_page_setup)(o, 1);
            (api.gtk_print_operation_set_support_selection)(o, has_selection);
            (api.gtk_print_operation_set_has_selection)(o, has_selection);
        }
        if let Some(f) = &file {
            (api.gtk_print_operation_set_export_filename)(o, f.as_ptr());
        }
        let result = (api.gtk_print_operation_run)(o, action, std::ptr::null_mut(), &mut error);
        let settings = (api.gtk_print_operation_get_print_settings)(o);
        let settings =
            if !settings.is_null() && result == RESULT_APPLY && action == ACTION_PRINT_DIALOG {
                // Paper and printer stay for the next print; not "Selection",
                // which belongs to this job.
                (api.gtk_print_settings_set_print_pages)(settings, PRINT_PAGES_ALL);
                (api.g_object_ref)(settings)
            } else {
                std::ptr::null_mut()
            };
        if !error.is_null() {
            (api.g_error_free)(error);
        }
        (api.g_object_unref)(setup);
        (api.g_object_unref)(o);
        (api.pango_font_description_free)(op.font);
        // Let GTK finish hiding the dialog.
        while (api.gtk_events_pending)() != 0 {
            (api.gtk_main_iteration)();
        }
        (result, settings)
    };
    if !settings.is_null()
        && let Ok(mut last) = LAST_SETTINGS.lock()
    {
        // SAFETY: the reference taken above replaces the earlier one.
        #[allow(unsafe_code)]
        unsafe {
            if !last.0.is_null() {
                (api.g_object_unref)(last.0);
            }
        }
        last.0 = settings;
    }
    let end = match result {
        RESULT_APPLY => End::Printed,
        RESULT_CANCEL => End::Cancelled,
        _ => End::Failed,
    };
    Outcome {
        end,
        pages: op.pages,
        options: op.options,
    }
}

pub(super) fn print(
    job: Job,
    to: Destination,
    done: Box<dyn FnOnce(Outcome) + Send>,
) -> Result<(), PrintError> {
    use std::sync::atomic::Ordering;
    if let Destination::File { path, .. } | Destination::Export { path, .. } = &to
        && let Err(e) = std::fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(path)
    {
        return Err(PrintError::Io(e.kind()));
    }
    let queue = gtk().ok_or(PrintError::Unavailable)?;
    if BUSY.swap(true, Ordering::AcqRel) {
        return Err(PrintError::Busy);
    }
    let exporting = !matches!(to, Destination::Dialog);
    MAKING.store(exporting, Ordering::Release);
    let sent = queue.send(Box::new(move |api| {
        let outcome = run(api, job, to);
        MAKING.store(false, Ordering::Release);
        BUSY.store(false, Ordering::Release);
        done(outcome);
    }));
    if sent.is_err() {
        MAKING.store(false, Ordering::Release);
        BUSY.store(false, Ordering::Release);
        return Err(PrintError::Failed);
    }
    Ok(())
}

/// The Export as PDF save dialog: GTK's file chooser with the options as
/// its choices (GTK 3.22), on the GTK thread; the caller waits for it.
pub(super) fn save_dialog(d: &super::SaveDialog) -> Option<super::SaveChoice> {
    let queue = gtk()?;
    let d = d.clone();
    let (tx, rx) = channel();
    queue
        .send(Box::new(move |api| {
            let _ = tx.send(file_chooser(api, &d));
        }))
        .ok()?;
    rx.recv().ok().flatten()
}

fn file_chooser(api: &Api, d: &super::SaveDialog) -> Option<super::SaveChoice> {
    let c = |s: &str| CString::new(s.replace('\0', "")).unwrap_or_default();
    let title = c(&d.title);
    let button = c(&d.button);
    let name = c(&d.file_name);
    let ids = [c"line-numbers", c"syntax-colors", c"header-footer"];
    let values = [
        d.options.line_numbers,
        d.options.syntax_colors,
        d.options.header_footer,
    ];
    let labels: Vec<CString> = d.labels.iter().map(|l| c(l)).collect();
    let selection = d.selection.as_deref().map(c);
    let on = |v: bool| if v { c"true" } else { c"false" };
    // SAFETY: GTK calls on the GTK thread with NUL-terminated strings
    // (copied by GTK); the variadic button list ends with a null pointer;
    // the chosen file name is freed with g_free; the dialog is destroyed
    // here.
    #[allow(unsafe_code)]
    unsafe {
        let dialog = (api.gtk_file_chooser_dialog_new)(
            title.as_ptr(),
            std::ptr::null_mut(),
            FILE_CHOOSER_ACTION_SAVE,
            c"_Cancel".as_ptr(),
            RESPONSE_CANCEL,
            button.as_ptr(),
            RESPONSE_ACCEPT,
            std::ptr::null::<c_char>(),
        );
        if dialog.is_null() {
            return None;
        }
        // Return in the name field exports, as the default button.
        (api.gtk_dialog_set_default_response)(dialog, RESPONSE_ACCEPT);
        (api.gtk_file_chooser_set_do_overwrite_confirmation)(dialog, 1);
        (api.gtk_file_chooser_set_current_name)(dialog, name.as_ptr());
        if let Some(folder) = &d.folder {
            use std::os::unix::ffi::OsStrExt;
            if let Ok(f) = CString::new(folder.as_os_str().as_bytes()) {
                (api.gtk_file_chooser_set_current_folder)(dialog, f.as_ptr());
            }
        }
        for (i, id) in ids.iter().enumerate() {
            (api.gtk_file_chooser_add_choice)(
                dialog,
                id.as_ptr(),
                labels[i].as_ptr(),
                std::ptr::null(),
                std::ptr::null(),
            );
            (api.gtk_file_chooser_set_choice)(dialog, id.as_ptr(), on(values[i]).as_ptr());
        }
        if let Some(label) = &selection {
            (api.gtk_file_chooser_add_choice)(
                dialog,
                c"selection".as_ptr(),
                label.as_ptr(),
                std::ptr::null(),
                std::ptr::null(),
            );
            (api.gtk_file_chooser_set_choice)(dialog, c"selection".as_ptr(), c"false".as_ptr());
        }
        let accepted = (api.gtk_dialog_run)(dialog) == RESPONSE_ACCEPT;
        let choice = |id: &CStr| {
            let v = (api.gtk_file_chooser_get_choice)(dialog, id.as_ptr());
            !v.is_null() && CStr::from_ptr(v).to_bytes() == b"true"
        };
        let result = if accepted {
            let file = (api.gtk_file_chooser_get_filename)(dialog);
            let path = (!file.is_null()).then(|| {
                use std::os::unix::ffi::OsStrExt;
                let p = std::path::PathBuf::from(std::ffi::OsStr::from_bytes(
                    CStr::from_ptr(file).to_bytes(),
                ));
                (api.g_free)(file.cast());
                p
            });
            path.map(|path| super::SaveChoice {
                path,
                options: PrintOptions {
                    line_numbers: choice(ids[0]),
                    syntax_colors: choice(ids[1]),
                    header_footer: choice(ids[2]),
                },
                selection_only: selection.is_some() && choice(c"selection"),
            })
        } else {
            None
        };
        (api.gtk_widget_destroy)(dialog);
        while (api.gtk_events_pending)() != 0 {
            (api.gtk_main_iteration)();
        }
        result
    }
}

/// Today's date in the local time zone, ISO 8601.
pub(super) fn local_date() -> Option<String> {
    // SAFETY: time(NULL) and localtime_r into a zeroed struct.
    #[allow(unsafe_code)]
    let t = unsafe {
        let now = libc::time(std::ptr::null_mut());
        let mut tm: libc::tm = std::mem::zeroed();
        if libc::localtime_r(&now, &mut tm).is_null() {
            return None;
        }
        tm
    };
    Some(format!(
        "{:04}-{:02}-{:02}",
        t.tm_year + 1900,
        t.tm_mon + 1,
        t.tm_mday
    ))
}

#[cfg(test)]
mod tests {
    #[test]
    fn date_is_iso() {
        let d = super::local_date().expect("a date");
        assert_eq!(d.len(), 10);
        assert_eq!(&d[4..5], "-");
    }
}
