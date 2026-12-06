//! Linux printing: GtkPrintOperation (GTK 3), loaded when the user first
//! prints (docs/adr/0005-printing.md, #538).
//!
//! GTK is not linked. The first print opens `libgtk-3.so.0` with
//! `dlopen` (libc, already a dependency) and looks up the functions it
//! needs; GLib, GObject, GDK, Pango and Cairo come with it (`dlsym` on the
//! GTK handle also searches the libraries it depends on). Nothing is
//! loaded before that, so start-up, memory and the package's
//! dependencies stay as they are; without GTK 3, Print is not offered
//! ([`installed`]). Once loaded, GTK stays (GLib cannot be unloaded once
//! its threads run): +34 MB resident on Ubuntu 24.04, of which about 27 MB
//! are the libraries' shared, clean pages and 6.5 MB private heap and
//! stacks, less the heap returned after each dialog (#638).
//!
//! Threads. GTK is only ever called on `text3-gtk`, started at the first
//! print, which runs GTK's main loop for the rest of the process's life
//! (so accessibility, display events and settings are serviced between
//! prints too). Work reaches it with `g_idle_add`, which is safe from any
//! thread: a print dialog (`gtk_print_operation_run`, which runs a nested
//! loop while the dialog is open), an export, or the Export as PDF save
//! dialog. The page source is drawn only there, from its own snapshot.
//!
//! Before `gtk_init_check` the thread takes the user's locale for itself
//! (`uselocale`: translations, paper size and units) without changing the
//! process's, GTK is told not to call `setlocale`, and the program name is
//! set; on X11 the window library's Xlib error handler is put back after
//! GTK has installed its own (GDK's would end the process on an X error
//! that is not its own). The dialogs are made transient for the Text³
//! window: on X11 through a foreign GdkWindow of its XID, on Wayland
//! through an xdg-foreign handle exported on the window library's
//! connection ([`xdg_foreign`], #637). Where the compositor has no
//! xdg-foreign v1 (weston, KWin), the dialogs stay unparented.
//!
//! Fonts. A job's font that fontconfig does not know (Hack and the fonts
//! that ship with Text³) is given to it, for this process only, before the
//! job's first layout, and glyphs keep exact positions rather than whole
//! points ([`fonts`], #636).

use std::ffi::{CStr, CString, c_char, c_int, c_uint, c_ulong, c_void};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::channel;
use std::sync::{Mutex, OnceLock};

use crate::{NativeWindow, WindowKind};

mod fonts;
mod xdg_foreign;

use super::{
    BUSY, DECOR_RGB, DECOR_ROWS, Destination, End, Job, LayoutKey, Outcome, PrintError,
    PrintOptions, Run,
};

/// The side margin, as on macOS: 0.5 in.
const SIDE: f64 = 36.0;
/// Pango's units per point.
const PANGO_SCALE: f64 = 1024.0;

// GTK 3 enum values (gtkenums.h, gtkprintoperation.h, cairo.h).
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
/// function pointers; the `optional` ones may be missing.
macro_rules! api {
    (
        required { $($name:ident: fn($($arg:ty),*) $(-> $ret:ty)?;)* }
        optional { $($oname:ident: fn($($oarg:ty),*) $(-> $oret:ty)?;)* }
    ) => {
        struct Api {
            $($name: unsafe extern "C" fn($($arg),*) $(-> $ret)?,)*
            $($oname: Option<unsafe extern "C" fn($($oarg),*) $(-> $oret)?>,)*
            gtk_file_chooser_dialog_new: unsafe extern "C" fn(
                *const c_char, Ptr, c_int, *const c_char, ...
            ) -> Ptr,
        }

        impl Api {
            /// Looks the functions up in `lib`; `None` if a required one
            /// is missing (the name is logged).
            ///
            /// # Safety
            /// `lib` is a handle from `dlopen` of GTK 3, whose functions
            /// have the C signatures declared here (GTK 3.22 API).
            #[allow(unsafe_code)]
            unsafe fn load(lib: Ptr) -> Option<Self> {
                fn sym(lib: Ptr, name: &CStr) -> Option<Ptr> {
                    // SAFETY: a valid handle and a NUL-terminated name.
                    #[allow(unsafe_code)]
                    let p = unsafe { libc::dlsym(lib, name.as_ptr()) };
                    (!p.is_null()).then_some(p)
                }
                fn need(lib: Ptr, name: &str) -> Option<Ptr> {
                    let p = sym(lib, &CString::new(name).ok()?);
                    if p.is_none() {
                        eprintln!("text3: printing unavailable: {name} not found in GTK 3");
                    }
                    p
                }
                // SAFETY: each pointer is the named GTK, GDK, GLib,
                // GObject, Pango or Cairo function, whose C signature is
                // the one declared (the transmute only gives it its type).
                unsafe {
                    Some(Self {
                        $($name: std::mem::transmute::<Ptr, unsafe extern "C" fn($($arg),*) $(-> $ret)?>(
                            need(lib, stringify!($name))?
                        ),)*
                        $($oname: CString::new(stringify!($oname)).ok().and_then(|n| sym(lib, &n)).map(|p| {
                            std::mem::transmute::<Ptr, unsafe extern "C" fn($($oarg),*) $(-> $oret)?>(p)
                        }),)*
                        gtk_file_chooser_dialog_new: std::mem::transmute::<Ptr, unsafe extern "C" fn(
                            *const c_char, Ptr, c_int, *const c_char, ...
                        ) -> Ptr>(need(lib, "gtk_file_chooser_dialog_new")?),
                    })
                }
            }
        }
    };
}

api! {
    required {
        gtk_disable_setlocale: fn();
        gtk_init_check: fn(*mut c_int, *mut *mut *mut c_char) -> c_int;
        gtk_main: fn();
        g_idle_add: fn(Ptr, Ptr) -> c_uint;
        g_set_prgname: fn(*const c_char);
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
        gtk_print_operation_cancel: fn(Ptr);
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
        gtk_widget_realize: fn(Ptr);
        gtk_widget_get_realized: fn(Ptr) -> c_int;
        gtk_widget_get_window: fn(Ptr) -> Ptr;
        gtk_widget_get_toplevel: fn(Ptr) -> Ptr;
        gtk_widget_is_toplevel: fn(Ptr) -> c_int;
        gtk_dialog_run: fn(Ptr) -> c_int;
        gtk_dialog_set_default_response: fn(Ptr, c_int);
        gtk_file_chooser_set_do_overwrite_confirmation: fn(Ptr, c_int);
        gtk_file_chooser_set_current_name: fn(Ptr, *const c_char);
        gtk_file_chooser_set_current_folder: fn(Ptr, *const c_char) -> c_int;
        gtk_file_chooser_get_filename: fn(Ptr) -> *mut c_char;
        gtk_file_chooser_add_choice: fn(Ptr, *const c_char, *const c_char, *const *const c_char, *const *const c_char);
        gtk_file_chooser_set_choice: fn(Ptr, *const c_char, *const c_char);
        gtk_file_chooser_get_choice: fn(Ptr, *const c_char) -> *const c_char;
        gtk_file_chooser_add_filter: fn(Ptr, Ptr);
        gtk_file_filter_new: fn() -> Ptr;
        gtk_file_filter_set_name: fn(Ptr, *const c_char);
        gtk_file_filter_add_pattern: fn(Ptr, *const c_char);
        gdk_display_get_default: fn() -> Ptr;
        gdk_window_set_transient_for: fn(Ptr, Ptr);
        g_signal_connect_data: fn(Ptr, *const c_char, Ptr, Ptr, Ptr, c_int) -> c_ulong;
        g_type_check_instance_is_a: fn(Ptr, usize) -> c_int;
        g_object_ref: fn(Ptr) -> Ptr;
        g_object_unref: fn(Ptr);
        g_free: fn(Ptr);
        g_error_free: fn(Ptr);
        pango_font_description_new: fn() -> Ptr;
        pango_font_description_set_family: fn(Ptr, *const c_char);
        pango_font_description_set_size: fn(Ptr, c_int);
        pango_font_description_free: fn(Ptr);
        pango_layout_set_font_description: fn(Ptr, Ptr);
        pango_layout_set_text: fn(Ptr, *const c_char, c_int);
        pango_layout_get_size: fn(Ptr, *mut c_int, *mut c_int);
        pango_cairo_show_layout: fn(Ptr, Ptr);
        cairo_move_to: fn(Ptr, f64, f64);
        cairo_set_source_rgb: fn(Ptr, f64, f64, f64);
        cairo_get_target: fn(Ptr) -> Ptr;
        cairo_surface_get_type: fn(Ptr) -> c_int;
    }
    optional {
        // GDK built with X11 (dialogs transient for the Text³ window).
        gdk_x11_display_get_type: fn() -> usize;
        gdk_x11_window_foreign_new_for_display: fn(Ptr, c_ulong) -> Ptr;
        // GDK built with Wayland, 3.22: the same through xdg-foreign.
        gdk_wayland_display_get_type: fn() -> usize;
        gdk_wayland_window_set_transient_for_exported: fn(Ptr, *mut c_char) -> c_int;
        // Cairo 1.16 and later: the exported PDF's Title.
        cairo_pdf_surface_set_metadata: fn(Ptr, c_int, *const c_char);
    }
}

/// The GTK library's file name.
const LIBRARY: &str = "libgtk-3.so.0";

/// Folders where this build's architecture keeps its libraries.
fn library_dirs() -> Vec<std::path::PathBuf> {
    let triplet = match std::env::consts::ARCH {
        "x86_64" => "x86_64-linux-gnu",
        "aarch64" => "aarch64-linux-gnu",
        "arm" => "arm-linux-gnueabihf",
        "x86" => "i386-linux-gnu",
        "riscv64" => "riscv64-linux-gnu",
        other => other,
    };
    let extra = std::env::var_os("LD_LIBRARY_PATH").unwrap_or_default();
    let mut dirs: Vec<std::path::PathBuf> = std::env::split_paths(&extra).collect();
    for d in [
        format!("/usr/lib/{triplet}"),
        format!("/lib/{triplet}"),
        "/usr/lib64".into(),
        "/lib64".into(),
        "/usr/lib".into(),
        "/lib".into(),
        "/usr/local/lib".into(),
        "/app/lib".into(),
    ] {
        dirs.push(d.into());
    }
    dirs
}

/// Whether the ELF file at `path` is for this build's architecture and
/// word size (a 32-bit GTK in /usr/lib does not count for a 64-bit
/// Text³).
fn same_arch(path: &std::path::Path) -> bool {
    use std::io::Read;
    let mut head = [0u8; 20];
    // Only a regular file (a FIFO or device there would block or mislead).
    if !std::fs::metadata(path).is_ok_and(|m| m.is_file()) {
        return false;
    }
    let Ok(mut f) = std::fs::File::open(path) else {
        return false;
    };
    if f.read_exact(&mut head).is_err() || &head[..4] != b"\x7fELF" {
        return false;
    }
    let class = if cfg!(target_pointer_width = "64") {
        2
    } else {
        1
    };
    let machine = u16::from_le_bytes([head[18], head[19]]);
    let want: u16 = match std::env::consts::ARCH {
        "x86_64" => 62,
        "aarch64" => 183,
        "arm" => 40,
        "x86" => 3,
        "riscv64" => 243,
        _ => return head[4] == class,
    };
    head[4] == class && machine == want
}

/// Whether GTK 3 for this architecture is installed, by looking for its
/// library where the loader looks (a few `stat` calls and one 20-byte
/// read, once; nothing is loaded).
pub(super) fn installed() -> bool {
    static FOUND: OnceLock<bool> = OnceLock::new();
    *FOUND.get_or_init(|| {
        library_dirs()
            .iter()
            .map(|d| d.join(LIBRARY))
            .any(|p| p.exists() && same_arch(&p))
    })
}

/// A piece of work for the GTK thread.
type Task = Box<dyn FnOnce(&'static Api) + Send>;

/// GTK, loaded and running on its thread; `None` when it could not be
/// loaded or started (no display, no GTK 3).
fn gtk() -> Option<&'static Api> {
    static API: OnceLock<Option<&'static Api>> = OnceLock::new();
    *API.get_or_init(|| {
        let (ready, started) = channel();
        std::thread::Builder::new()
            .name("text3-gtk".into())
            .spawn(move || {
                let api = start();
                let _ = ready.send(api);
                if let Some(api) = api {
                    // SAFETY: GTK was initialised on this thread.
                    #[allow(unsafe_code)]
                    unsafe {
                        (api.gtk_main)();
                    }
                }
            })
            .ok()?;
        started.recv().ok().flatten()
    })
}

/// Runs `task` on the GTK thread, from its main loop. False if GTK is
/// not running.
fn post(task: Task) -> bool {
    let Some(api) = gtk() else {
        return false;
    };
    let data = Box::into_raw(Box::new(task)).cast::<c_void>();
    // SAFETY: g_idle_add is thread-safe; `run_task` takes the box back
    // exactly once and returns FALSE (no repeat).
    #[allow(unsafe_code)]
    unsafe {
        (api.g_idle_add)(run_task as extern "C" fn(Ptr) -> c_int as Ptr, data);
    }
    true
}

extern "C" fn run_task(data: Ptr) -> c_int {
    // SAFETY: `data` is the box `post` leaked, taken back once here.
    #[allow(unsafe_code)]
    let task = unsafe { Box::from_raw(data.cast::<Task>()) };
    if let Some(api) = gtk() {
        // A panic must not unwind into GLib.
        let _ = catch_unwind(AssertUnwindSafe(move || task(api)));
    }
    // Normally cleared by `parent_of` already; a task that panicked
    // before it must not hold Quit up.
    PARENTING.store(false, Ordering::Release);
    give_back_free_memory();
    0
}

/// After a dialog or an export: returns the heap GTK freed (the dialog's
/// widgets, the printer list) to the system, which glibc otherwise keeps
/// in the GTK thread's arena (1.2 MB on Ubuntu 24.04, #638).
fn give_back_free_memory() {
    #[cfg(target_env = "gnu")]
    // SAFETY: malloc_trim only releases free memory at the top of glibc's
    // heaps and unused whole pages inside them; nothing in use moves.
    #[allow(unsafe_code)]
    unsafe {
        libc::malloc_trim(0);
    }
}

/// The user's locale for this thread only: GTK's translations, default
/// paper and units, without changing the process's locale.
fn use_user_locale() {
    #[cfg(target_env = "gnu")]
    let mask = libc::LC_CTYPE_MASK
        | libc::LC_MESSAGES_MASK
        | libc::LC_PAPER_MASK
        | libc::LC_MEASUREMENT_MASK;
    #[cfg(not(target_env = "gnu"))]
    let mask = libc::LC_CTYPE_MASK | libc::LC_MESSAGES_MASK;
    // SAFETY: newlocale with "" reads the environment's locale; the result
    // (or null on failure) is installed for this thread only and kept for
    // its life.
    #[allow(unsafe_code)]
    unsafe {
        let loc = libc::newlocale(mask, c"".as_ptr(), std::ptr::null_mut());
        if !loc.is_null() {
            libc::uselocale(loc);
        }
    }
}

/// Loads GTK and initialises it on the calling thread (the GTK thread).
fn start() -> Option<&'static Api> {
    let name = CString::new(LIBRARY).ok()?;
    // SAFETY: dlopen with a NUL-terminated name; the handle is never
    // closed (GLib cannot be unloaded once started). dlerror's message is
    // copied at once.
    #[allow(unsafe_code)]
    let lib = unsafe {
        let lib = libc::dlopen(name.as_ptr(), libc::RTLD_NOW | libc::RTLD_LOCAL);
        if lib.is_null() {
            let e = libc::dlerror();
            let why = if e.is_null() {
                String::new()
            } else {
                CStr::from_ptr(e).to_string_lossy().into_owned()
            };
            eprintln!("text3: printing unavailable: {why}");
            return None;
        }
        lib
    };
    // SAFETY: `lib` is GTK 3 (its soname); see Api::load.
    #[allow(unsafe_code)]
    let api: &'static Api = Box::leak(Box::new(unsafe { Api::load(lib) }?));
    use_user_locale();
    let x_handler = XErrorHandler::current();
    // SAFETY: GTK's documented start: no locale change, the program name,
    // then init with no arguments. It returns false without a display.
    #[allow(unsafe_code)]
    let ok = unsafe {
        (api.gtk_disable_setlocale)();
        (api.g_set_prgname)(c"text3".as_ptr());
        (api.gtk_init_check)(std::ptr::null_mut(), std::ptr::null_mut()) != 0
    };
    if let Some(h) = x_handler {
        h.restore();
    }
    if !ok {
        eprintln!("text3: printing unavailable: GTK could not open the display");
    }
    ok.then_some(api)
}

/// The Xlib error handler the window library installed, to put back
/// after GTK installs its own. `None` when Xlib is not loaded (Wayland).
struct XErrorHandler {
    set: unsafe extern "C" fn(Ptr) -> Ptr,
    previous: Ptr,
}

/// Stands in for a moment while the current handler is read: ignores the
/// error (Xlib's default handler would end the process).
extern "C" fn ignore_x_error(_display: Ptr, _event: Ptr) -> c_int {
    0
}

impl XErrorHandler {
    fn current() -> Option<Self> {
        // SAFETY: RTLD_NOLOAD only returns a handle to a library that is
        // already loaded; XSetErrorHandler takes and returns a handler
        // function pointer. Reading the current one means installing
        // another for a moment: a no-op handler, never the default one,
        // so an X error on another thread meanwhile is ignored rather
        // than ending the process.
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
            let quiet = ignore_x_error as extern "C" fn(Ptr, Ptr) -> c_int as Ptr;
            let previous = set(quiet);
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

/// The print settings the user left in the dialog last time (paper,
/// printer), reused for the next print and for exports. GTK thread only.
struct Settings(Ptr);
// SAFETY: only read and written on the GTK thread (in tasks); the mutex
// only satisfies `static`.
#[allow(unsafe_code)]
unsafe impl Send for Settings {}
static LAST_SETTINGS: Mutex<Settings> = Mutex::new(Settings(std::ptr::null_mut()));

/// A job's pages are being made (Quit waits for that; an open print
/// dialog does not hold Quit up): from `begin-print` until the run ends.
pub(super) static MAKING: AtomicBool = AtomicBool::new(false);
/// [`super::cancel`] asked to stop the running job.
pub(super) static CANCEL: AtomicBool = AtomicBool::new(false);

/// Clears the job's flags however the run ends.
struct JobGuard;

impl Drop for JobGuard {
    fn drop(&mut self) {
        MAKING.store(false, Ordering::Release);
        CANCEL.store(false, Ordering::Release);
        BUSY.store(false, Ordering::Release);
    }
}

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
    /// `font` is the job's font data given to fontconfig, so its metrics
    /// are the drawn font's (#677).
    font_from_data: bool,
    boxes: [Ptr; 3],
    m: Metrics,
    pages: usize,
    laid_out: Option<LayoutKey>,
    /// The Text³ window, for the dialog's transient parent.
    parent: Option<Parent>,
    /// The dialog's realize handler is connected.
    parented: bool,
    /// A handler panicked: the job failed, whatever GTK reports.
    failed: bool,
}

/// Draws and measures with a Pango layout of `ctx` in Text³'s font.
fn layout(op: &Op, ctx: Ptr) -> Ptr {
    // SAFETY: a print context passed by GTK, and a font description made
    // for this operation.
    #[allow(unsafe_code)]
    unsafe {
        let l = (op.api.gtk_print_context_create_pango_layout)(ctx);
        fonts::unrounded(l);
        (op.api.pango_layout_set_font_description)(l, op.font);
        l
    }
}

/// Puts `text` into the layout `l` (a NUL becomes a space: Pango takes
/// UTF-8 without one).
fn set_text(api: &Api, l: Ptr, text: &str) {
    let owned;
    let text = if text.contains('\0') {
        owned = text.replace('\0', " ");
        owned.as_str()
    } else {
        text
    };
    // SAFETY: a valid layout; the text with its length (not NUL-ended).
    #[allow(unsafe_code)]
    unsafe {
        (api.pango_layout_set_text)(l, text.as_ptr().cast(), text.len() as c_int);
    }
}

/// The layout's size for `text`, in points.
fn size(api: &Api, l: Ptr, text: &str) -> (f64, f64) {
    set_text(api, l, text);
    let (mut w, mut h) = (0, 0);
    // SAFETY: a valid layout.
    #[allow(unsafe_code)]
    unsafe {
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
    set_text(api, l, text);
    // SAFETY: the page's Cairo context and a layout of it.
    #[allow(unsafe_code)]
    unsafe {
        (api.cairo_set_source_rgb)(cr, c(rgb[0]), c(rgb[1]), c(rgb[2]));
        (api.cairo_move_to)(cr, x, y);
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

/// Cancels `operation` (a panic in a handler, or [`super::cancel`]).
fn cancel_operation(api: &Api, operation: Ptr) {
    // SAFETY: the running operation, on its thread.
    #[allow(unsafe_code)]
    unsafe {
        (api.gtk_print_operation_cancel)(operation);
    }
}

/// The Text³ window as GDK can take it as a dialog's transient parent.
#[derive(Debug)]
enum Parent {
    /// An X11 window id (GDK on X11).
    X11(c_ulong),
    /// An xdg-foreign handle (GDK on Wayland).
    Wayland(CString),
}

/// Whether GDK's default display is of the GDK type `ty` (a
/// `gdk_*_display_get_type`). GTK thread only.
fn display_is(api: &Api, ty: Option<unsafe extern "C" fn() -> usize>) -> bool {
    let Some(ty) = ty else {
        return false;
    };
    // SAFETY: GDK calls on the GTK thread, after gtk_init.
    #[allow(unsafe_code)]
    unsafe {
        let display = (api.gdk_display_get_default)();
        !display.is_null() && (api.g_type_check_instance_is_a)(display, ty()) != 0
    }
}

/// The parent for a dialog of `window`, when GDK runs on the same
/// display system and can parent to it. GTK thread only.
fn parent_of(api: &Api, window: NativeWindow) -> Option<Parent> {
    let parent = parent_of_kind(api, window.0);
    // The window has been exported (or will not be): Quit need not wait.
    PARENTING.store(false, Ordering::Release);
    parent
}

fn parent_of_kind(api: &Api, window: WindowKind) -> Option<Parent> {
    match window {
        WindowKind::X11 { window: xid, .. } => (xid != 0
            && api.gdk_x11_window_foreign_new_for_display.is_some()
            && display_is(api, api.gdk_x11_display_get_type))
        .then_some(Parent::X11(xid)),
        WindowKind::Unknown | WindowKind::Handle(_) => None,
        WindowKind::Wayland { display, surface } => {
            if api.gdk_wayland_window_set_transient_for_exported.is_none()
                || !display_is(api, api.gdk_wayland_display_get_type)
            {
                return None;
            }
            // SAFETY: the window library's display and the Text³
            // window's toplevel surface. The window is open: this runs
            // in a task posted while it was, and Quit waits while
            // PARENTING is set (`mark_parenting`), so the window library
            // has not closed the window or its connection yet.
            #[allow(unsafe_code)]
            unsafe { xdg_foreign::handle(display, surface) }.map(Parent::Wayland)
        }
    }
}

/// A dialog for `window` was posted to the GTK thread and its first task
/// will export the Wayland window for the dialog's parent: until it has
/// ([`parent_of`]), Quit waits ([`super::parenting`]), as the export uses
/// the window library's connection and the window's surface.
pub(super) static PARENTING: AtomicBool = AtomicBool::new(false);

/// The window a job's dialog belongs to: none for an export to a file,
/// which shows no dialog, so it never exports the Wayland window nor holds
/// Quit up for it (#667).
fn dialog_owner(to: &Destination, window: NativeWindow) -> NativeWindow {
    match to {
        Destination::Dialog => window,
        Destination::File { .. } | Destination::Export { .. } => NativeWindow::default(),
    }
}

/// Sets [`PARENTING`] when `window` is a Wayland window not exported yet.
fn mark_parenting(window: NativeWindow) {
    if let NativeWindow(WindowKind::Wayland { surface, .. }) = window
        && !xdg_foreign::exported(surface)
    {
        PARENTING.store(true, Ordering::Release);
    }
}

/// Makes the realized toplevel `window` (a GtkWindow) transient for the
/// Text³ window.
fn transient_for(api: &Api, window: Ptr, parent: &Parent) {
    // SAFETY: GDK calls on the GTK thread on a realized window, with a
    // parent made by `parent_of` for this display system. GDK 3 does not
    // reference an X11 transient parent, so the foreign window is
    // deliberately never released: one small object per dialog shown,
    // kept for the process's life. The xdg-foreign handle is copied.
    #[allow(unsafe_code)]
    unsafe {
        let gdk = (api.gtk_widget_get_window)(window);
        if gdk.is_null() {
            return;
        }
        match parent {
            Parent::X11(xid) => {
                if let Some(foreign) = api.gdk_x11_window_foreign_new_for_display {
                    let p = foreign((api.gdk_display_get_default)(), *xid);
                    if !p.is_null() {
                        (api.gdk_window_set_transient_for)(gdk, p);
                    }
                }
            }
            Parent::Wayland(handle) => {
                if let Some(set) = api.gdk_wayland_window_set_transient_for_exported {
                    set(gdk, handle.as_ptr().cast_mut());
                }
            }
        }
    }
}

extern "C" fn dialog_realized(widget: Ptr, data: Ptr) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: see `op`.
        #[allow(unsafe_code)]
        let op = unsafe { op(data) };
        if let Some(parent) = &op.parent {
            transient_for(op.api, widget, parent);
        }
    }));
}

/// The custom tab joined the dialog: once the dialog exists, make it
/// transient for the Text³ window when it is realized.
extern "C" fn custom_widget_placed(widget: Ptr, _previous: Ptr, data: Ptr) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: see `op`.
        #[allow(unsafe_code)]
        let op = unsafe { op(data) };
        let api = op.api;
        if op.parented || op.parent.is_none() {
            return;
        }
        // SAFETY: widget calls on the GTK thread; the handler's data is
        // the Op, alive for the run.
        #[allow(unsafe_code)]
        unsafe {
            let top = (api.gtk_widget_get_toplevel)(widget);
            if top.is_null() || (api.gtk_widget_is_toplevel)(top) == 0 {
                return;
            }
            op.parented = true;
            if (api.gtk_widget_get_realized)(top) != 0 {
                if let Some(parent) = &op.parent {
                    transient_for(api, top, parent);
                }
            } else {
                (api.g_signal_connect_data)(
                    top,
                    c"realize".as_ptr(),
                    dialog_realized as extern "C" fn(Ptr, Ptr) as Ptr,
                    data,
                    std::ptr::null_mut(),
                    0,
                );
            }
        }
    }));
}

extern "C" fn create_custom_widget(_operation: Ptr, data: Ptr) -> Ptr {
    catch_unwind(AssertUnwindSafe(|| {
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
            (api.g_signal_connect_data)(
                b,
                c"hierarchy-changed".as_ptr(),
                custom_widget_placed as extern "C" fn(Ptr, Ptr, Ptr) as Ptr,
                data,
                std::ptr::null_mut(),
                0,
            );
            (api.gtk_widget_show_all)(b);
            b
        }
    }))
    .unwrap_or_else(|_| {
        // SAFETY: see `op`; the panicked closure holds no borrow of it.
        #[allow(unsafe_code)]
        let op = unsafe { op(data) };
        op.failed = true;
        std::ptr::null_mut()
    })
}

extern "C" fn custom_widget_apply(_operation: Ptr, _widget: Ptr, data: Ptr) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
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
            preview: false,
        };
    }));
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

extern "C" fn begin_print(operation: Ptr, ctx: Ptr, data: Ptr) {
    let ok = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: see `op`.
        #[allow(unsafe_code)]
        let op = unsafe { op(data) };
        begin(op, operation, ctx);
    }));
    if ok.is_err() {
        // SAFETY: see `op`; the handler that panicked holds no borrow of
        // it any more.
        #[allow(unsafe_code)]
        let op = unsafe { op(data) };
        op.failed = true;
        cancel_operation(op.api, operation);
    }
}

fn begin(op: &mut Op, operation: Ptr, ctx: Ptr) {
    MAKING.store(true, Ordering::Release);
    let api = op.api;
    title_pdf(op, ctx);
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
    // The row every system prints with (#677).
    let line = op
        .font_from_data
        .then(|| super::row_points(&op.job.font))
        .flatten()
        .unwrap_or_else(|| text3_core::print::whole_points(natural));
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

extern "C" fn draw_page(operation: Ptr, ctx: Ptr, page: c_int, data: Ptr) {
    let ok = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: see `op`.
        #[allow(unsafe_code)]
        let op = unsafe { op(data) };
        if CANCEL.load(Ordering::Acquire) {
            cancel_operation(op.api, operation);
            return;
        }
        draw(op, ctx, page);
    }));
    if ok.is_err() {
        // SAFETY: see `op`; the handler that panicked holds no borrow of
        // it any more.
        #[allow(unsafe_code)]
        let op = unsafe { op(data) };
        op.failed = true;
        cancel_operation(op.api, operation);
    }
}

fn draw(op: &Op, ctx: Ptr, page: c_int) {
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
        let y = h - m.line + m.pad;
        show(api, cr, l, &d.footer, DECOR_RGB, (w - fw) / 2.0, y);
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

/// A Pango font description for the job's font: its family (given to
/// fontconfig first when only Text³ has it) at its size, else the
/// system's monospaced font.
fn font_description(api: &Api, job: &Job) -> (Ptr, bool) {
    let (family, from_data) = fonts::family_and_source(&job.font);
    let family = family.unwrap_or_else(|| c"Monospace".to_owned());
    let size = if job.font.size > 0.0 {
        job.font.size
    } else {
        10.0
    };
    // SAFETY: a new description, given a NUL-terminated family (copied)
    // and a size in Pango units.
    #[allow(unsafe_code)]
    unsafe {
        let desc = (api.pango_font_description_new)();
        (api.pango_font_description_set_family)(desc, family.as_ptr());
        (api.pango_font_description_set_size)(desc, (size * PANGO_SCALE) as c_int);
        (desc, from_data)
    }
}

/// A page setup with Text³'s margins, on `paper` (a PWG name) or the
/// locale's default paper.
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

/// The message of a GError (and frees it).
fn take_error(api: &Api, error: Ptr) -> Option<String> {
    if error.is_null() {
        return None;
    }
    /// GLib's GError: domain, code, message.
    #[repr(C)]
    struct GError {
        domain: u32,
        code: c_int,
        message: *const c_char,
    }
    // SAFETY: a GError set by GTK, read once and freed here.
    #[allow(unsafe_code)]
    unsafe {
        let e = &*error.cast::<GError>();
        let msg = (!e.message.is_null())
            .then(|| CStr::from_ptr(e.message).to_string_lossy().into_owned());
        (api.g_error_free)(error);
        msg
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
    let parent = parent_of(api, job.window);
    let mut op = Box::new(Op {
        api,
        font: std::ptr::null_mut(),
        font_from_data: false,
        options,
        selection_only,
        boxes: [std::ptr::null_mut(); 3],
        m: Metrics::default(),
        pages: 1,
        laid_out: None,
        parent,
        parented: false,
        failed: false,
        job,
    });
    (op.font, op.font_from_data) = font_description(api, &op.job);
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
                // Paper and printer stay for the next print; not
                // "Selection", which belongs to this job.
                (api.gtk_print_settings_set_print_pages)(settings, PRINT_PAGES_ALL);
                (api.g_object_ref)(settings)
            } else {
                std::ptr::null_mut()
            };
        if let Some(msg) = take_error(api, error) {
            eprintln!("text3: printing failed: {msg}");
        }
        (api.g_object_unref)(setup);
        (api.g_object_unref)(o);
        (api.pango_font_description_free)(op.font);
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
    let cancelled = CANCEL.load(Ordering::Acquire);
    let end = match result {
        _ if op.failed => End::Failed,
        _ if cancelled => End::Cancelled,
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
    gtk().ok_or(PrintError::Unavailable)?;
    if let Destination::File { path, .. } | Destination::Export { path, .. } = &to
        && let Err(e) = std::fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(path)
    {
        return Err(PrintError::Io(e.kind()));
    }
    if BUSY.swap(true, Ordering::AcqRel) {
        return Err(PrintError::Busy);
    }
    CANCEL.store(false, Ordering::Release);
    let mut job = job;
    job.window = dialog_owner(&to, job.window);
    mark_parenting(job.window);
    let posted = post(Box::new(move |api| {
        let guard = JobGuard;
        let outcome = run(api, job, to);
        drop(guard);
        done(outcome);
    }));
    if !posted {
        PARENTING.store(false, Ordering::Release);
        BUSY.store(false, Ordering::Release);
        return Err(PrintError::Failed);
    }
    Ok(())
}

/// The Export as PDF save dialog: GTK's file chooser with the options as
/// its choices (GTK 3.22), on the GTK thread; `done` gets the choice
/// there. False when GTK is not running (`done` is not called).
pub(super) fn save_dialog_then(
    d: &super::SaveDialog,
    done: Box<dyn FnOnce(Option<super::SaveChoice>) + Send>,
) -> bool {
    mark_parenting(d.window);
    let d = d.clone();
    let posted = post(Box::new(move |api| done(file_chooser(api, &d))));
    if !posted {
        PARENTING.store(false, Ordering::Release);
    }
    posted
}

fn file_chooser(api: &Api, d: &super::SaveDialog) -> Option<super::SaveChoice> {
    let c = |s: &str| CString::new(s.replace('\0', "")).unwrap_or_default();
    let title = c(&d.title);
    let button = c(&d.button);
    let cancel = c(if d.cancel.is_empty() {
        "_Cancel"
    } else {
        &d.cancel
    });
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
    // the filter is owned by the chooser once added; the chosen file name
    // is freed with g_free; the dialog is destroyed here.
    #[allow(unsafe_code)]
    unsafe {
        let dialog = (api.gtk_file_chooser_dialog_new)(
            title.as_ptr(),
            std::ptr::null_mut(),
            FILE_CHOOSER_ACTION_SAVE,
            cancel.as_ptr(),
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
        let filter = (api.gtk_file_filter_new)();
        (api.gtk_file_filter_set_name)(filter, c"PDF".as_ptr());
        (api.gtk_file_filter_add_pattern)(filter, c"*.pdf".as_ptr());
        (api.gtk_file_filter_add_pattern)(filter, c"*.PDF".as_ptr());
        (api.gtk_file_chooser_add_filter)(dialog, filter);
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
        if let Some(parent) = parent_of(api, d.window) {
            (api.gtk_widget_realize)(dialog);
            transient_for(api, dialog, &parent);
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
                    preview: false,
                },
                selection_only: selection.is_some() && choice(c"selection"),
            })
        } else {
            None
        };
        (api.gtk_widget_destroy)(dialog);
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
    use super::Destination;
    use crate::{NativeWindow, WindowKind};
    use std::sync::atomic::Ordering;

    /// Quit waits only while a Wayland window still has to be exported
    /// (#637): an X11 window or no window never holds it up.
    #[test]
    fn quit_waits_only_for_a_wayland_export() {
        super::PARENTING.store(false, Ordering::Release);
        super::mark_parenting(NativeWindow::default());
        super::mark_parenting(NativeWindow(WindowKind::X11 {
            display: 0,
            window: 0x40_0003,
        }));
        assert!(!crate::print::parenting());
        super::mark_parenting(NativeWindow(WindowKind::Wayland {
            display: 1,
            surface: 2,
        }));
        assert!(crate::print::parenting());
        super::PARENTING.store(false, Ordering::Release);
    }

    /// #667: only the print dialog uses the window; an export to a file
    /// shows no dialog, so it never exports the Wayland window and Quit
    /// never waits for that.
    #[test]
    fn only_a_dialog_uses_the_window() {
        let wayland = NativeWindow(WindowKind::Wayland {
            display: 1,
            surface: 2,
        });
        assert_eq!(super::dialog_owner(&Destination::Dialog, wayland), wayland);
        let export = Destination::Export {
            path: "x.pdf".into(),
            selection_only: false,
        };
        let file = Destination::File {
            path: "x.pdf".into(),
            letter: false,
            scale: 1.0,
            sheet: false,
        };
        for to in [export, file] {
            assert_eq!(super::dialog_owner(&to, wayland), NativeWindow::default());
        }
    }

    #[test]
    fn date_is_iso() {
        let d = super::local_date().expect("a date");
        assert_eq!(d.len(), 10);
        assert_eq!(&d[4..5], "-");
    }

    /// Only a library of this build's architecture counts.
    #[test]
    fn a_library_of_another_architecture_does_not_count() {
        let p = std::env::temp_dir().join(format!("text3-arch-test-{}.so", std::process::id()));
        let mut head = vec![0x7f, b'E', b'L', b'F', 0, 1, 1, 0];
        head.resize(20, 0);
        // Another word size and machine.
        head[4] = if cfg!(target_pointer_width = "64") {
            1
        } else {
            2
        };
        head[18] = 0x99;
        std::fs::write(&p, &head).unwrap();
        assert!(!super::same_arch(&p));
        std::fs::write(&p, b"not an ELF file at all").unwrap();
        assert!(!super::same_arch(&p));
        // This test binary is an ELF of this architecture.
        let me = std::env::current_exe().unwrap();
        assert!(super::same_arch(&me));
        let _ = std::fs::remove_file(&p);
    }
}
