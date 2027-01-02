//! Operating-system integration that the window library does not offer
//! (ADR 0003). Every `unsafe` block is allowed individually and carries a
//! `SAFETY:` comment.
//!
//! - macOS: files opened from Finder (Open With, double click, drag onto
//!   the Dock icon, `open -a Text³ file`) arrive as an `odoc` Apple
//!   event, not as program arguments. [`prepare_open_documents`] handles
//!   that event and [`take_opened_files`] hands the paths to the app.
//! - Windows: [`attach_parent_console`] makes CLI output visible in the
//!   invoking console without allocating a console window, and
//!   [`system_program`] names programs that ship with the system by their
//!   full path; [`registry`] writes the per-user keys of `--register`.
//! - macOS: [`default_editor`] and [`set_default_editor`] read and set
//!   the user's default application for a content type (Launch
//!   Services), for the Default apps dialog (#164).
//! - macOS: [`bookmark`] and [`open_bookmark`] keep access to files the
//!   user chose, across restarts, inside the App Store sandbox
//!   (security-scoped bookmarks, #79).
//! - Windows: [`keep_title_bar_theme`] keeps the native title bar dark or
//!   light as Text³ draws itself, also after system setting changes
//!   (#341); [`repaint_caption`] repaints its caption buttons once the
//!   window is shown; [`debug_title_bar`] reports its state to a file;
//!   [`on_end_session`] runs work when the Windows session ends (#603).
//! - Windows and macOS: [`work_areas`] lists the monitors' work areas, to
//!   keep the window on a connected screen (#342, #421).
//! - macOS: [`trim_drawables_when_idle`] frees the window's spare Metal
//!   drawable while another app is active or the window is hidden (#326),
//!   and in front once after start-up and after a long idle (#526).
//! - Windows: [`place_window`] puts the window back at its saved place
//!   before it is shown (#421); [`window_monitor_scale`] gives the scale
//!   of the monitor there, for the second-instance shift (#448).
//! - Windows: [`use_program_icons`] gives the window the program's own
//!   icons at the sizes for its DPI (#529), the big one at the taskbar
//!   button's size (#585); [`program_icon_embedded`]
//!   tells whether the executable has them.
//! - All systems: [`ThreadCpuClock`] reads the calling thread's CPU time,
//!   for the workload bench only (#524).
//! - All systems: [`rename_noreplace`] renames without ever replacing, and
//!   [`move_to_trash`] moves to the system trash, never deleting for good
//!   (folder sidebar, #928).
//! - All systems: [`hide_window`] hides the main window before an exit
//!   that waits for writes (#604; X11 and Wayland: #616).
//! - Windows: [`warm_opengl`] loads the OpenGL driver on a helper thread
//!   while the main thread starts (#554); [`warm_keyboard_layout`] has
//!   the window library build its keyboard-layout table while the main
//!   thread waits for that driver, not on the first frame.
//! - Linux: [`appearance`] follows the desktop's light or dark and
//!   contrast preference over the settings portal (#1239).
//! - All systems: [`note_recent_documents`] adds files the user opened or saved
//!   to the system's recent documents: the Dock menu (macOS), the Jump
//!   List (Windows), `recently-used.xbel` (Linux) (#722);
//!   [`finish_recent_documents`] waits for them at exit.

use std::path::PathBuf;
use std::sync::Mutex;

pub mod appearance;
// The zbus side of `appearance`; built for tests everywhere.
#[cfg(any(target_os = "linux", test))]
mod appearance_bus;
#[cfg(target_os = "macos")]
mod drawables;
mod free_memory;
pub use free_memory::release_free_memory;
#[cfg(windows)]
mod gl_warm;
// The decision is plain Rust and tested everywhere; the monitor is macOS.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
mod keyfast;
#[cfg(windows)]
pub use gl_warm::warm_opengl;
#[cfg(windows)]
mod keys_warm;
mod local_time;
#[cfg(windows)]
pub use keys_warm::{KeyboardWarm, warm_keyboard_layout};
pub use local_time::local_utc_offset;
mod fileops;
pub use fileops::{move_to_trash, rename_noreplace};
pub mod print;
mod recent_documents;
#[cfg(all(unix, not(target_vendor = "apple")))]
pub mod shared_pixels;
pub mod store;
#[cfg(unix)]
#[cfg_attr(target_os = "macos", allow(dead_code))]
mod xbel;
pub use recent_documents::{finish as finish_recent_documents, note as note_recent_documents};
#[cfg(any(test, all(windows, target_pointer_width = "64")))]
mod report_file;
#[cfg(unix)]
mod signals;
mod thread_cpu;
#[cfg(all(windows, target_pointer_width = "64"))]
mod title_bar;
pub use thread_cpu::ThreadCpuClock;
#[cfg(all(windows, target_pointer_width = "64"))]
pub use title_bar::{debug_title_bar, keep_title_bar_theme, on_end_session, repaint_caption};
#[cfg(all(unix, not(target_os = "macos")))]
mod unmap;
#[cfg(any(test, all(windows, target_pointer_width = "64")))]
mod window_icon;
#[cfg(all(windows, target_pointer_width = "64"))]
pub use window_icon::{program_icon_embedded, use_program_icons};

/// The program icon is loaded only on 64-bit Windows (#529): the code
/// needs the title bar's window procedure, which is 64-bit only. 32-bit
/// Windows builds (not shipped; their executables embed the icon too) and
/// other platforms keep the window library's icon.
#[cfg(not(all(windows, target_pointer_width = "64")))]
pub fn program_icon_embedded() -> bool {
    false
}

/// See [`program_icon_embedded`]: nothing to do here.
#[cfg(not(all(windows, target_pointer_width = "64")))]
pub fn use_program_icons(_hwnd: isize) -> bool {
    false
}

/// Only Windows loads its OpenGL driver ahead (#554): nothing to do.
#[cfg(not(windows))]
pub fn warm_opengl(_note: fn(&'static str)) {}

/// Only Windows builds the keyboard-layout table ahead (#554).
#[cfg(not(windows))]
#[derive(Debug)]
#[must_use = "the same as on Windows, where dropping it removes a hook"]
pub struct KeyboardWarm(());

#[cfg(not(windows))]
impl KeyboardWarm {
    /// Nothing to remove here.
    pub fn done(self) {}
}

/// Only Windows builds the keyboard-layout table ahead (#554): nothing to
/// do.
#[cfg(not(windows))]
pub fn warm_keyboard_layout(_note: fn(&'static str)) -> KeyboardWarm {
    KeyboardWarm(())
}

/// What [`repaint_caption`] did (Windows).
#[cfg(windows)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaptionRepaint {
    /// The window is not visible yet: call again on a later frame.
    Hidden,
    /// Another call is due this much later (ask for a frame then).
    More(std::time::Duration),
    /// Done for this window: no need to call again.
    Done,
}

/// 32-bit Windows (not shipped): the title bar follows the system only.
#[cfg(all(windows, not(target_pointer_width = "64")))]
pub fn keep_title_bar_theme(_hwnd: isize, _dark: bool, _follows_system: bool) {}

/// 32-bit Windows (not shipped): the caption is left to the system.
#[cfg(all(windows, not(target_pointer_width = "64")))]
pub fn repaint_caption(_hwnd: isize, _now: std::time::Instant) -> CaptionRepaint {
    CaptionRepaint::Done
}

/// 32-bit Windows (not shipped): no title bar report.
#[cfg(all(windows, not(target_pointer_width = "64")))]
pub fn debug_title_bar(_path: PathBuf, _note: &str) {}

/// 32-bit Windows (not shipped): the window procedure is not wrapped, so
/// the end of the session is left to the periodic checkpoints.
#[cfg(all(windows, not(target_pointer_width = "64")))]
pub fn on_end_session(_work: impl FnMut(bool, &dyn Fn(&str)) + 'static) {}

static OPENED: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());
static WAKE: Mutex<Option<Box<dyn Fn() + Send>>> = Mutex::new(None);

/// Attach to the parent's console for CLI commands that print and exit.
/// Returns true only when attachment succeeds; returns false on other
/// platforms, when there is no parent console, or when already attached.
/// Never allocates a console window. Do not call on the normal GUI path.
/// Call before anything writes to stdout or stderr: Rust's std (1.100+)
/// caches the handle at the first write.
///
/// On Windows, attachment points the standard handles at the console, so
/// Rust's `println!`/`eprintln!` reach it; std writes a console with
/// `WriteConsoleW` (or plain UTF-8 when the console's code page is
/// UTF-8), so every character shows whatever the code page. `AttachConsole`
/// also replaces handles the shell had redirected (`text3 --help >
/// out.txt`, a pipe, `NUL`), which lost the output (#369); those are put
/// back and get UTF-8 bytes (cmd stores them as they are; PowerShell
/// decodes a pipe with `[Console]::OutputEncoding`). Output may appear
/// after the shell prompt because the shell does not wait for
/// GUI-subsystem programs; this is not an error.
pub fn attach_parent_console() -> bool {
    #[cfg(windows)]
    {
        use windows_sys::Win32::System::Console::{
            ATTACH_PARENT_PROCESS, AttachConsole, STD_ERROR_HANDLE, STD_OUTPUT_HANDLE,
        };

        // Validity is judged before attaching: AttachConsole's own new
        // handles may reuse the value of a stale one.
        let before = [STD_OUTPUT_HANDLE, STD_ERROR_HANDLE].map(|id| {
            let handle = std_handle(id);
            (id, handle, handle_valid(handle))
        });
        // SAFETY: ATTACH_PARENT_PROCESS is a valid process selector. This
        // call takes no pointers and requires no owned resources; failure
        // (including an existing attachment) is reported by a zero result.
        #[allow(unsafe_code)]
        let attached = unsafe { AttachConsole(ATTACH_PARENT_PROCESS) != 0 };
        if attached {
            for (id, handle, valid) in before {
                if keep_redirect(valid, is_console(handle)) {
                    // SAFETY: `handle` was a valid handle the process
                    // inherited as this standard handle before attaching;
                    // putting it back transfers no ownership.
                    #[allow(unsafe_code)]
                    unsafe {
                        windows_sys::Win32::System::Console::SetStdHandle(id, handle);
                    }
                }
            }
        }
        attached
    }
    #[cfg(not(windows))]
    {
        false
    }
}

/// Whether a standard handle replaced by `AttachConsole` is put back:
/// `valid_before`, it was a real handle before attaching (not missing,
/// as when started from Explorer, nor closed); `console_after`, the
/// console accepts it (`GetConsoleMode`) once attached. A valid handle
/// that is not the console is a file, pipe or device the shell
/// redirected to.
#[cfg_attr(not(windows), allow(dead_code))]
fn keep_redirect(valid_before: bool, console_after: bool) -> bool {
    valid_before && !console_after
}

#[cfg(windows)]
fn std_handle(
    id: windows_sys::Win32::System::Console::STD_HANDLE,
) -> windows_sys::Win32::Foundation::HANDLE {
    // SAFETY: GetStdHandle takes a valid standard-device id and returns a
    // handle value (possibly null or INVALID_HANDLE_VALUE) without
    // transferring ownership; the value is only checked and possibly put
    // back with SetStdHandle, never closed.
    #[allow(unsafe_code)]
    unsafe {
        windows_sys::Win32::System::Console::GetStdHandle(id)
    }
}

/// The handle is set and the system knows it.
#[cfg(windows)]
fn handle_valid(handle: windows_sys::Win32::Foundation::HANDLE) -> bool {
    use windows_sys::Win32::Foundation::{GetHandleInformation, INVALID_HANDLE_VALUE};
    if handle.is_null() || handle == INVALID_HANDLE_VALUE {
        return false;
    }
    let mut flags = 0u32;
    // SAFETY: GetHandleInformation only reads `handle` (an invalid value
    // makes it return zero) and writes one u32 to a live local.
    #[allow(unsafe_code)]
    unsafe {
        GetHandleInformation(handle, &mut flags) != 0
    }
}

/// The handle is a console this process is attached to.
#[cfg(windows)]
fn is_console(handle: windows_sys::Win32::Foundation::HANDLE) -> bool {
    let mut mode = 0u32;
    // SAFETY: GetConsoleMode only reads `handle` (any value is allowed;
    // a non-console or invalid one makes it return zero) and writes one
    // u32 to a live local.
    #[allow(unsafe_code)]
    unsafe {
        windows_sys::Win32::System::Console::GetConsoleMode(handle, &mut mode) != 0
    }
}

/// Where a program that ships with the operating system lives.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SystemDir {
    /// Windows `System32` (`reg.exe`); `/usr/bin` on macOS (`open`).
    System,
    /// The Windows folder itself (`explorer.exe`); `/usr/bin` on macOS.
    Windows,
}

/// Full path of `name`, a program that ships with Windows or macOS, so it
/// is started without searching for it. On Windows `Command::new("reg")`
/// looks in the folder of the running `text3.exe` before `System32`, so a
/// `reg.exe` planted next to a downloaded copy (e.g. in Downloads) would
/// run instead (Notepad++ CVE-2025-49144 class). `None` on other systems
/// (PATH is the user's own choice there and the program folder is not
/// searched), for a `name` that is not a bare file name, or when the
/// folder cannot be found; callers must then not fall back to the bare
/// name on Windows.
pub fn system_program(name: &str, dir: SystemDir) -> Option<PathBuf> {
    if name.is_empty() || name.contains(['/', '\\', ':']) || name == "." || name == ".." {
        return None;
    }
    system_dir(dir).map(|d| d.join(name))
}

#[cfg(windows)]
fn system_dir(dir: SystemDir) -> Option<PathBuf> {
    use std::os::windows::ffi::OsStringExt;
    use windows_sys::Win32::System::SystemInformation::{
        GetSystemDirectoryW, GetSystemWindowsDirectoryW,
    };
    let mut buf = vec![0u16; 1024];
    let cap = u32::try_from(buf.len()).ok()?;
    // SAFETY: `buf` is valid for `cap` u16 writes. Both functions write at
    // most `cap` characters including the terminating NUL and return the
    // length without it, the size needed when `buf` is too small (always
    // >= `cap`), or 0 on failure; both cases are rejected below before
    // the buffer is read.
    #[allow(unsafe_code)]
    let n = unsafe {
        match dir {
            SystemDir::System => GetSystemDirectoryW(buf.as_mut_ptr(), cap),
            SystemDir::Windows => GetSystemWindowsDirectoryW(buf.as_mut_ptr(), cap),
        }
    } as usize;
    if n == 0 || n >= buf.len() {
        return None;
    }
    buf.truncate(n);
    let path = PathBuf::from(std::ffi::OsString::from_wide(&buf));
    path.is_absolute().then_some(path)
}

#[cfg(target_os = "macos")]
fn system_dir(_: SystemDir) -> Option<PathBuf> {
    Some(PathBuf::from("/usr/bin"))
}

#[cfg(not(any(windows, target_os = "macos")))]
fn system_dir(_: SystemDir) -> Option<PathBuf> {
    None
}

/// Files the system asked Text³ to open since the last call.
pub fn take_opened_files() -> Vec<PathBuf> {
    OPENED
        .lock()
        .map(|mut v| std::mem::take(&mut *v))
        .unwrap_or_default()
}

// Only the macOS handler (and tests) push files.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn push_opened(paths: Vec<PathBuf>) {
    if paths.is_empty() {
        return;
    }
    if let Ok(mut v) = OPENED.lock() {
        v.extend(paths);
    }
    if let Ok(w) = WAKE.lock()
        && let Some(wake) = w.as_ref()
    {
        wake();
    }
}

/// Prepare to receive "open documents" requests. Call once on the main
/// thread before the event loop starts, so a file opened together with
/// the launch is not missed. Does nothing on platforms that pass files
/// as program arguments.
pub fn prepare_open_documents() {
    #[cfg(target_os = "macos")]
    macos::prepare();
}

/// Called when files arrive (e.g. to request a repaint).
pub fn on_opened_files(wake: impl Fn() + Send + 'static) {
    if let Ok(mut w) = WAKE.lock() {
        *w = Some(Box::new(wake));
    }
}

/// Turn a `file://` URL string into a path (percent-decoded). URLs that
/// name another host (`file://server/share/x`) give `None`: they are not
/// local files, and turning them into a relative path would be wrong.
pub fn file_url_to_path(url: &str) -> Option<PathBuf> {
    let rest = url.strip_prefix("file://")?;
    let rest = rest.strip_prefix("localhost").unwrap_or(rest);
    if !rest.starts_with('/') {
        return None;
    }
    let mut bytes = Vec::with_capacity(rest.len());
    let mut it = rest.bytes();
    while let Some(b) = it.next() {
        if b == b'%' {
            let h = it.next()?;
            let l = it.next()?;
            let hex = |c: u8| (c as char).to_digit(16);
            bytes.push((hex(h)? * 16 + hex(l)?) as u8);
        } else {
            bytes.push(b);
        }
    }
    let s = String::from_utf8(bytes).ok()?;
    let s = s.trim_end_matches('/');
    (!s.is_empty()).then(|| PathBuf::from(s))
}

/// Bundle identifier of the user's default application for the content
/// type `uti` (e.g. `public.plain-text`), any role. `None` when there is
/// none or on other platforms.
pub fn default_editor(uti: &str) -> Option<String> {
    #[cfg(target_os = "macos")]
    return launch_services::default_handler(uti);
    #[cfg(not(target_os = "macos"))]
    {
        let _ = uti;
        None
    }
}

/// Make the application `bundle_id` the user's default for the content
/// type `uti`, all roles. The system may ask the user to confirm. Errors
/// carry the Launch Services status; other platforms return an error.
pub fn set_default_editor(uti: &str, bundle_id: &str) -> std::io::Result<()> {
    #[cfg(target_os = "macos")]
    return launch_services::set_default_handler(uti, bundle_id);
    #[cfg(not(target_os = "macos"))]
    {
        let _ = (uti, bundle_id);
        Err(std::io::Error::other("only available on macOS"))
    }
}

/// Show `path` selected in Finder (`NSWorkspace`). Works inside the App
/// Store sandbox, where starting `/usr/bin/open` is not allowed (#79).
/// Returns false on other platforms or when Finder could not be asked.
pub fn reveal_in_finder(path: &std::path::Path) -> bool {
    #[cfg(target_os = "macos")]
    return finder::reveal(path);
    #[cfg(not(target_os = "macos"))]
    {
        let _ = path;
        false
    }
}

/// Open a folder in Finder (macOS, through `NSWorkspace`, which also works
/// inside the App Store sandbox). `false` elsewhere or when it fails.
pub fn open_in_finder(path: &std::path::Path) -> bool {
    #[cfg(target_os = "macos")]
    return finder::open(path);
    #[cfg(not(target_os = "macos"))]
    {
        let _ = path;
        false
    }
}

/// Whether the system asks apps for more contrast: Windows high contrast,
/// macOS "Increase contrast", or a GTK high-contrast theme (best effort).
pub fn high_contrast() -> bool {
    #[cfg(target_os = "macos")]
    return finder::increase_contrast();
    #[cfg(windows)]
    return windows_high_contrast();
    #[cfg(not(any(target_os = "macos", windows)))]
    std::env::var("GTK_THEME").is_ok_and(|t| t.to_ascii_lowercase().contains("highcontrast"))
}

/// The package family name when this process runs from an MSIX package
/// (the Microsoft Store build), e.g. `Text3_1a2b3c4d5e6f7`; `None` for a
/// plain executable and on other systems.
pub fn package_family_name() -> Option<String> {
    #[cfg(windows)]
    {
        use windows_sys::Win32::Foundation::ERROR_SUCCESS;
        use windows_sys::Win32::Storage::Packaging::Appx::GetCurrentPackageFamilyName;
        // PACKAGE_FAMILY_NAME_MAX_LENGTH is 64 plus the terminating NUL.
        let mut buf = [0u16; 128];
        let mut len = buf.len() as u32;
        // SAFETY: `len` holds the buffer's length in UTF-16 units and the
        // call writes at most that many, NUL included; without a package it
        // returns APPMODEL_ERROR_NO_PACKAGE and writes nothing.
        #[allow(unsafe_code)]
        let rc = unsafe { GetCurrentPackageFamilyName(&mut len, buf.as_mut_ptr()) };
        if rc != ERROR_SUCCESS || len == 0 {
            return None;
        }
        let end = (len as usize - 1).min(buf.len());
        String::from_utf16(&buf[..end])
            .ok()
            .filter(|n| !n.is_empty())
    }
    #[cfg(not(windows))]
    None
}

/// Whether the system's high-contrast scheme is light (Windows: the
/// window colour's luminance is above one half). `None` elsewhere.
pub fn high_contrast_is_light() -> Option<bool> {
    #[cfg(windows)]
    {
        use windows_sys::Win32::Graphics::Gdi::{COLOR_WINDOW, GetSysColor};
        // SAFETY: GetSysColor only reads a system colour.
        #[allow(unsafe_code)]
        let c = unsafe { GetSysColor(COLOR_WINDOW) };
        let ch = |shift: u32| f64::from((c >> shift) & 0xFF) / 255.0;
        let lum = 0.2126 * ch(0) + 0.7152 * ch(8) + 0.0722 * ch(16);
        Some(lum > 0.5)
    }
    #[cfg(not(windows))]
    None
}

/// macOS: call on every frame the window draws. Once no further call has
/// come for `idle` and another app is active (or the window is minimized or
/// covered), the drawable that waits in the window's Metal layer for the
/// next frame is freed; the one on screen stays, so nothing visible changes
/// (#326). While the window is in front this happens after 4 s with no
/// frame during start-up (until the first such pause or the first frame
/// with `input`: keys, clicks, scrolling; not pointer moves or focus
/// changes), and after 30 s with no frame later on (#526). The window's
/// next frame (when it is shown or focused again, or the next key) makes
/// a new one. Saves width × height × 4 bytes of the window's content
/// in pixels: 10 MiB for a window of 960 × 712 pt (content 960 × 680) on a
/// 2× display. `setup` is called once, on the first frame, and gives the
/// window's content `NSView` as an address (only compared with the windows'
/// views, never used; 0 when unknown, then every window of the app counts)
/// and the function that asks the app for one more frame. That frame is
/// asked for once, a second after the window is back in use, so the window
/// server lets go of the drawable that was on screen before. Does nothing
/// off the main thread or on other systems.
pub fn trim_drawables_when_idle(
    idle: std::time::Duration,
    input: bool,
    setup: impl FnOnce() -> (usize, Box<dyn Fn()>),
) {
    #[cfg(target_os = "macos")]
    drawables::frame_drawn(idle, input, setup);
    #[cfg(not(target_os = "macos"))]
    let _ = (idle, input, setup);
}

/// macOS: key downs that no menu item can take (no ⌘ or ⌃, fn only on a
/// navigation key, not one of the menu's own key equivalents, not while
/// text is being composed) go straight to the editor window, skipping
/// AppKit's menu key-equivalent search, which re-populates the Window
/// menu on every key, about 3 ms on an Apple M5 (#649). `window` is the
/// editor window (its content `NSView`'s address is only compared, never
/// used); an unknown window only re-reads the menu. Call on the main
/// thread after the menu is built and after every rebuild (the menu's
/// key equivalents are read then). Does nothing elsewhere.
pub fn skip_menu_search_for_plain_keys(window: NativeWindow) {
    #[cfg(target_os = "macos")]
    keyfast::install(match window.0 {
        WindowKind::Handle(content_view) => content_view,
        _ => 0,
    });
    #[cfg(not(target_os = "macos"))]
    let _ = window;
}

/// The key equivalent to give a menu item (through the menu library, with
/// Shift+Option+Control+Command) to have [`clear_marked_menu_keys`] empty
/// it. The menu library cannot clear a key equivalent itself (#652).
#[cfg(target_os = "macos")]
pub const MENU_CLEAR_MARK: char = '\u{F8FF}';

/// Empties every main-menu item marked with [`MENU_CLEAR_MARK`]. Main
/// thread only; call after marking, then re-read the menu with
/// [`skip_menu_search_for_plain_keys`].
#[cfg(target_os = "macos")]
pub fn clear_marked_menu_keys() {
    keyfast::clear_marked();
}

/// Text³'s main window as the system knows it, made once from the window
/// library's borrowed handles ([`Self::new`]) and used for
/// [`hide_window`], [`skip_menu_search_for_plain_keys`] and as the owner
/// of the print and save dialogs (`print::Job::window`, #667). The
/// addresses inside are never read here, only handed back to the system
/// library they came from (or, on macOS, compared), and only while that
/// window lives.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct NativeWindow(WindowKind);

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum WindowKind {
    /// Not known: nothing is done, and dialogs have no owner.
    #[default]
    Unknown,
    /// The HWND on Windows, the content `NSView`'s address on macOS (only
    /// compared with the app's windows, never dereferenced).
    #[cfg_attr(all(unix, not(target_os = "macos")), allow(dead_code))]
    Handle(usize),
    /// An X11 window: its id, and Xlib's `Display *` (0 when the window
    /// library lent an XCB connection or no display: the window can then
    /// own a dialog but is not hidden).
    #[cfg_attr(not(all(unix, not(target_os = "macos"))), allow(dead_code))]
    X11 {
        display: usize,
        window: std::ffi::c_ulong,
    },
    /// A Wayland window: the `wl_display *` and its `wl_surface *` (an
    /// `xdg_toplevel`).
    #[cfg_attr(not(all(unix, not(target_os = "macos"))), allow(dead_code))]
    Wayland { display: usize, surface: usize },
}

impl NativeWindow {
    /// The window and display the window library lends (e.g. eframe's
    /// `Frame::window_handle` and `display_handle`).
    pub fn new(
        window: raw_window_handle::WindowHandle<'_>,
        display: raw_window_handle::DisplayHandle<'_>,
    ) -> Self {
        use raw_window_handle::{RawDisplayHandle, RawWindowHandle};
        Self(match (window.as_raw(), display.as_raw()) {
            (RawWindowHandle::Win32(h), _) => WindowKind::Handle(h.hwnd.get() as usize),
            (RawWindowHandle::AppKit(h), _) => WindowKind::Handle(h.ns_view.as_ptr() as usize),
            (RawWindowHandle::Xlib(w), d) if w.window != 0 => WindowKind::X11 {
                display: match d {
                    RawDisplayHandle::Xlib(d) => d.display.map_or(0, |p| p.as_ptr() as usize),
                    _ => 0,
                },
                window: w.window,
            },
            (RawWindowHandle::Xcb(w), _) => WindowKind::X11 {
                display: 0,
                window: std::ffi::c_ulong::from(w.window.get()),
            },
            (RawWindowHandle::Wayland(w), RawDisplayHandle::Wayland(d)) => WindowKind::Wayland {
                display: d.display.as_ptr() as usize,
                surface: w.surface.as_ptr() as usize,
            },
            _ => WindowKind::Unknown,
        })
    }

    /// The Win32 `HWND`, if this is one.
    #[cfg(windows)]
    pub(crate) fn hwnd(self) -> Option<isize> {
        match self.0 {
            WindowKind::Handle(h) if h != 0 => Some(h as isize),
            _ => None,
        }
    }
}

/// Hide Text³'s main window at once, before an exit that may wait for
/// writes (#604): no frozen, "Not Responding" or beachballing window stays
/// on screen while the process finishes. Windows: `ShowWindow(SW_HIDE)`;
/// macOS: `orderOut:`; X11: an `UnmapWindow` request through XCB; Wayland:
/// a null buffer committed to the surface (#616). Does nothing for an
/// unknown window, a window of another kind than the system's, or off the
/// main thread (macOS).
///
/// `window` may only be given while the window it was made from still
/// exists: its display connection and surface are used as they are (on
/// X11 and Wayland nothing can check them). Text³ calls this in
/// `on_exit`, which eframe runs before it drops its windows.
pub fn hide_window(window: NativeWindow) {
    #[cfg(all(unix, not(target_os = "macos")))]
    unmap::hide(window.0);
    #[cfg(not(any(unix, windows)))]
    let _ = window;
    #[cfg(any(windows, target_os = "macos"))]
    let WindowKind::Handle(window) = window.0 else {
        return;
    };
    #[cfg(any(windows, target_os = "macos"))]
    if window == 0 {
        return;
    }
    #[cfg(windows)]
    {
        use windows_sys::Win32::System::Threading::GetCurrentProcessId;
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            GetWindowThreadProcessId, SW_HIDE, ShowWindow,
        };
        let hwnd = window as windows_sys::Win32::Foundation::HWND;
        // SAFETY: both only take a window handle (a stale one makes them
        // fail, never touch memory) and write the owner's process id into
        // `pid`. A handle reused by another process's window is left
        // alone.
        #[allow(unsafe_code)]
        unsafe {
            let mut pid = 0u32;
            if GetWindowThreadProcessId(hwnd, &mut pid) != 0 && pid == GetCurrentProcessId() {
                ShowWindow(hwnd, SW_HIDE);
            }
        }
    }
    #[cfg(target_os = "macos")]
    hide_macos_window(window);
}

#[cfg(target_os = "macos")]
fn hide_macos_window(content_view: usize) {
    use objc2::msg_send;
    use objc2::rc::Retained;
    use objc2::runtime::{AnyClass, AnyObject};
    use objc2_foundation::NSArray;
    if objc2::MainThreadMarker::new().is_none() {
        return;
    }
    let Some(app_cls) = AnyClass::get(c"NSApplication") else {
        return;
    };
    // SAFETY: `+[NSApplication sharedApplication]` returns the app object
    // and `windows` its NSArray of NSWindow, on the main thread (checked).
    #[allow(unsafe_code)]
    let windows: Option<Retained<NSArray<AnyObject>>> = unsafe {
        let app: Option<Retained<AnyObject>> = msg_send![app_cls, sharedApplication];
        match app {
            Some(app) => msg_send![&*app, windows],
            None => return,
        }
    };
    for window in windows.iter().flat_map(|w| w.iter()) {
        // SAFETY: `contentView` is an NSView (or nil) on the main thread.
        #[allow(unsafe_code)]
        let view: Option<Retained<AnyObject>> = unsafe { msg_send![&*window, contentView] };
        if view.is_some_and(|v| std::ptr::from_ref::<AnyObject>(&v) as usize == content_view) {
            // SAFETY: `orderOut:` takes a sender (nil) and hides the
            // window, on the main thread.
            #[allow(unsafe_code)]
            unsafe {
                let nil: Option<&AnyObject> = None;
                let _: () = msg_send![&*window, orderOut: nil];
            }
        }
    }
}

/// End the process at once with `code`: no exit handlers, which in a
/// graphics driver would talk to a display server that is gone (#1305).
/// Nothing is flushed or dropped.
#[cfg(unix)]
pub fn exit_now(code: i32) -> ! {
    // SAFETY: `_exit` takes any code, touches no memory of ours and does
    // not return.
    #[allow(unsafe_code)]
    unsafe {
        libc::_exit(code)
    }
}

/// Unix: from now on, SIGTERM and SIGHUP do not end the process at once
/// but are noted ([`terminate_requested`]) and `wake` is called on a
/// thread of its own, so the app can quit as for any outside quit: hide
/// the window, then do its exit work (#616). A second one of the same
/// signal ends the process as before. Returns whether the handlers are
/// in place; only the first call installs them. Elsewhere: false.
pub fn on_terminate(wake: impl Fn() + Send + 'static) -> bool {
    #[cfg(unix)]
    {
        signals::install(Box::new(wake))
    }
    #[cfg(not(unix))]
    {
        let _ = wake;
        false
    }
}

/// Whether SIGTERM or SIGHUP asked Text³ to quit (see [`on_terminate`]).
pub fn terminate_requested() -> bool {
    #[cfg(unix)]
    {
        signals::requested()
    }
    #[cfg(not(unix))]
    {
        false
    }
}

/// The work area of every monitor (the screen without the taskbar, Dock
/// or menu bar), as `[left, top, right, bottom]` in the coordinates the
/// window library places windows in (#342, #421):
/// - Windows: physical pixels of the virtual desktop;
/// - macOS: points, from the top-left corner of the main display (AppKit's
///   `NSScreen visibleFrame`, which counts from the bottom-left).
///
/// Empty elsewhere and when nothing can be asked. Call on the main thread.
pub fn work_areas() -> Vec<[f64; 4]> {
    #[cfg(windows)]
    {
        windows_work_areas()
    }
    #[cfg(target_os = "macos")]
    {
        screens::work_areas()
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        Vec::new()
    }
}

/// Whether the user has given input (a key, a click, the pointer, the
/// wheel) since `since`, for work on the UI thread that should stop when
/// input waits (#766). macOS: the last input event of the login session
/// (`CGEventSourceSecondsSinceLastEventType`; input to another app counts
/// too, which only stops the work early). Windows: input messages waiting
/// in the calling thread's queue (`GetQueueStatus`), whatever `since`.
/// `None` where it cannot be told cheaply (Linux: winit owns the X11 or
/// Wayland connection), so callers keep to short steps. A call takes
/// about 40 µs on macOS (an Apple M5).
pub fn input_since(since: std::time::Instant) -> Option<bool> {
    #[cfg(target_os = "macos")]
    {
        use objc2_core_graphics::{CGEventSource, CGEventSourceStateID, CGEventType};
        // kCGAnyInputEventType.
        let secs = CGEventSource::seconds_since_last_event_type(
            CGEventSourceStateID::CombinedSessionState,
            CGEventType(u32::MAX),
        );
        Some(secs < since.elapsed().as_secs_f64())
    }
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::WindowsAndMessaging::{GetQueueStatus, QS_INPUT};
        let _ = since;
        // SAFETY: GetQueueStatus only reads the calling thread's message
        // queue state; it takes and returns plain integers.
        #[allow(unsafe_code)]
        let status = unsafe { GetQueueStatus(QS_INPUT) };
        // The high word: the kinds of message in the queue now.
        Some(status >> 16 != 0)
    }
    #[cfg(not(any(target_os = "macos", windows)))]
    {
        let _ = since;
        None
    }
}

/// Wait up to `max` on the main thread, ending as soon as the user presses
/// a key or a mouse button, scrolls or makes a trackpad gesture; the input is
/// left for the event loop to deliver. The kinds match what the shell's
/// `user_input` counts (IME composition arrives as key events). macOS: a
/// sleep that looks into AppKit's event queue every millisecond
/// (`nextEventMatchingMask:untilDate:inMode:dequeue:NO`), in a run-loop mode
/// of its own, so no other run-loop work runs meanwhile; elsewhere, and off
/// the main thread, a plain sleep (#751, #1183).
///
/// `awake` (macOS): keep the processor awake for the first part of the wait
/// instead of sleeping, for a frame that must reach the screen soon. When
/// every core goes idle right after a frame was presented, macOS shows it
/// later: a typed key took 24 ms to the screen instead of 15 (#1183).
pub fn wait_for_input(max: std::time::Duration, awake: std::time::Duration) {
    #[cfg(target_os = "macos")]
    if let Some(mtm) = objc2::MainThreadMarker::new() {
        input_wait::wait(mtm, max, awake);
        return;
    }
    let _ = awake;
    std::thread::sleep(max);
}

#[cfg(target_os = "macos")]
mod input_wait {
    use objc2::MainThreadMarker;
    use objc2_app_kit::{NSApplication, NSEventMask};
    use objc2_foundation::{NSDate, NSString};

    /// The event kinds that end the wait: typing (also IME composition,
    /// which AppKit delivers as key events), mouse buttons, scrolling and
    /// trackpad gestures (pinch, swipe, rotate, smart zoom).
    pub(super) fn input_mask() -> NSEventMask {
        NSEventMask::KeyDown
            | NSEventMask::LeftMouseDown
            | NSEventMask::RightMouseDown
            | NSEventMask::OtherMouseDown
            | NSEventMask::ScrollWheel
            | NSEventMask::Magnify
            | NSEventMask::Swipe
            | NSEventMask::Rotate
            | NSEventMask::SmartMagnify
            | NSEventMask::Gesture
    }

    pub(super) fn wait(
        mtm: MainThreadMarker,
        max: std::time::Duration,
        awake: std::time::Duration,
    ) {
        let app = NSApplication::sharedApplication(mtm);
        let now = NSDate::distantPast();
        // A mode only this wait runs in: winit's observers and timers stay
        // on the common modes. It holds no source, so the run loop cannot
        // sleep in it: asked to wait, AppKit called it again and again
        // until the time was up (#1183). So it is asked not to wait.
        let mode = NSString::from_str("Text3InputWait");
        sleep_unless(max, awake, || {
            app.nextEventMatchingMask_untilDate_inMode_dequeue(
                input_mask(),
                Some(&now),
                &mode,
                false,
            )
            .is_some()
        });
    }

    /// How often the queue is looked into: input waits this long at most.
    pub(super) const STEP: std::time::Duration = std::time::Duration::from_millis(1);

    /// Sleep for `max`, the first `awake` of it with the processor awake, or
    /// until `input` says so, asked every [`STEP`].
    pub(super) fn sleep_unless(
        max: std::time::Duration,
        awake: std::time::Duration,
        mut input: impl FnMut() -> bool,
    ) {
        let start = std::time::Instant::now();
        while !input() {
            let now = start.elapsed();
            let left = max.saturating_sub(now);
            if left.is_zero() {
                break;
            }
            let step = left.min(STEP);
            if now >= awake {
                std::thread::sleep(step);
                continue;
            }
            while start.elapsed() < now + step {
                // Far less power than asking AppKit meanwhile.
                for _ in 0..32 {
                    std::hint::spin_loop();
                }
            }
        }
    }
}

/// The highest refresh rate (Hz) of the display under the point `at`,
/// given in the coordinates of [`work_areas`] (macOS: points from the
/// top-left corner of the main display). `None` when it cannot be known:
/// other systems, no display there, or AppKit does not say (#492).
/// Call on the main thread.
pub fn refresh_rate_at(at: [f64; 2]) -> Option<f64> {
    #[cfg(target_os = "macos")]
    {
        screens::refresh_rate_at(at)
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = at;
        None
    }
}

#[cfg(windows)]
fn windows_work_areas() -> Vec<[f64; 4]> {
    use windows_sys::Win32::Foundation::{BOOL, LPARAM, RECT};
    use windows_sys::Win32::Graphics::Gdi::{
        EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITORINFO,
    };

    /// # Safety
    /// `data` must point at a live, unaliased `Vec<[f64; 4]>`: only
    /// `EnumDisplayMonitors` below calls it, with the address of its `out`.
    #[allow(unsafe_code)]
    unsafe extern "system" fn each(monitor: HMONITOR, _: HDC, _: *mut RECT, data: LPARAM) -> BOOL {
        // SAFETY: zeroed is a valid MONITORINFO (integers and RECTs only).
        #[allow(unsafe_code)]
        let mut info: MONITORINFO = unsafe { std::mem::zeroed() };
        info.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
        // SAFETY: `monitor` is the handle EnumDisplayMonitors passes for
        // this call; GetMonitorInfoW fills the MONITORINFO whose size is in
        // `cbSize` and keeps nothing.
        #[allow(unsafe_code)]
        let ok = unsafe { GetMonitorInfoW(monitor, &mut info) };
        let w = info.rcWork;
        if ok != 0 && w.right > w.left && w.bottom > w.top {
            // SAFETY: by this function's contract `data` is the address of
            // the Vec in `windows_work_areas`, which outlives the synchronous
            // EnumDisplayMonitors call and is not touched by anything else
            // during it.
            #[allow(unsafe_code)]
            let out = unsafe { &mut *(data as *mut Vec<[f64; 4]>) };
            out.push([w.left, w.top, w.right, w.bottom].map(f64::from));
        }
        1
    }

    let mut out: Vec<[f64; 4]> = Vec::new();
    // SAFETY: a null HDC and clip rectangle enumerate every monitor of the
    // virtual desktop. `each` is called synchronously, before
    // EnumDisplayMonitors returns, with `data` = the address of `out`,
    // which lives until then and is only used through that pointer.
    #[allow(unsafe_code)]
    unsafe {
        EnumDisplayMonitors(
            std::ptr::null_mut(),
            std::ptr::null(),
            Some(each),
            (&raw mut out) as LPARAM,
        );
    }
    out
}

/// Windows: move the window, still hidden, so its frame's top-left corner
/// is at `pos` (physical pixels of the virtual desktop) and, with
/// `maximized`, maximize it there without showing it (#421). Places are
/// kept in pixels because egui's points depend on the scale of the monitor
/// the window is on: a window created on a 100 % monitor would put a place
/// saved on a 150 % one too far left and up. Moving onto a monitor with
/// another scale lets Windows rescale the window (`WM_DPICHANGED`), so its
/// size in points stays. The size is left as it is; a maximized window
/// returns to this frame when un-maximized. Returns false when the window
/// could not be moved. Call before the window is first shown.
#[cfg(windows)]
pub fn place_window(hwnd: isize, pos: [i32; 2], maximized: bool) -> bool {
    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::Graphics::Dwm::{DWMWA_CLOAK, DwmSetWindowAttribute};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SW_HIDE, SW_MAXIMIZE, SWP_NOACTIVATE, SWP_NOSIZE, SWP_NOZORDER, SetWindowPos, ShowWindow,
    };
    let hwnd = hwnd as HWND;
    // SAFETY: SetWindowPos only moves the window `hwnd` (a handle from the
    // window library; an invalid one makes the call fail). Without
    // SWP_SHOWWINDOW a hidden window stays hidden.
    #[allow(unsafe_code)]
    let moved = unsafe {
        SetWindowPos(
            hwnd,
            std::ptr::null_mut(),
            pos[0],
            pos[1],
            0,
            0,
            SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
        )
    } != 0;
    if !moved || !maximized {
        return moved;
    }
    let cloak = |on: bool| {
        let value = i32::from(on);
        // SAFETY: DWMWA_CLOAK takes a BOOL; `value` lives for the call,
        // whose size argument matches it.
        #[allow(unsafe_code)]
        unsafe {
            DwmSetWindowAttribute(
                hwnd,
                DWMWA_CLOAK as u32,
                (&raw const value).cast(),
                std::mem::size_of::<i32>() as u32,
            )
        }
    };
    // Maximizing shows the window: cloaked, the brief show is never drawn
    // (as egui does for a window made maximized). It is hidden again until
    // eframe shows it with its first frame; the window library records the
    // maximized state from the resize.
    let cloaked = cloak(true) >= 0;
    // SAFETY: ShowWindow only changes the show state of `hwnd`.
    #[allow(unsafe_code)]
    unsafe {
        ShowWindow(hwnd, SW_MAXIMIZE);
        ShowWindow(hwnd, SW_HIDE);
    }
    if cloaked {
        cloak(false);
    }
    true
}

/// Windows: the scale of the monitor the window `hwnd` is on (most of it,
/// or the nearest monitor): its pixels per point, the effective DPI over
/// 96. Asked after [`place_window`] has moved the still hidden window to
/// its saved place, where it may differ from the window's own scale (from
/// the primary monitor, where the window library creates it, #448). The
/// saved corner is not used to find the monitor: it includes the invisible
/// resize border, so a window flush with a monitor's left or top edge has
/// its corner on the neighbouring monitor. `None` when it cannot be asked.
/// A process that is not DPI aware always gets 1 (96 DPI); the window
/// library makes Text³ per-monitor aware before the window exists.
#[cfg(windows)]
pub fn window_monitor_scale(hwnd: isize) -> Option<f32> {
    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::Graphics::Gdi::{MONITOR_DEFAULTTONEAREST, MonitorFromWindow};
    use windows_sys::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
    // SAFETY: MonitorFromWindow only reads the window's rectangle; a
    // handle that is not a window makes it return null (checked below).
    #[allow(unsafe_code)]
    let monitor = unsafe { MonitorFromWindow(hwnd as HWND, MONITOR_DEFAULTTONEAREST) };
    if monitor.is_null() {
        return None;
    }
    let (mut x, mut y) = (0u32, 0u32);
    // SAFETY: `monitor` is a non-null handle just returned by
    // MonitorFromWindow (monitor handles are not owned or released);
    // the DPI is written into `x` and `y`, which live for the call.
    // A failure is reported in the HRESULT, checked below.
    #[allow(unsafe_code)]
    let hr = unsafe { GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut x, &mut y) };
    if hr < 0 { None } else { scale_from_dpi(x) }
}

/// A monitor's DPI as pixels per point (96 is 100 %); `None` beyond the
/// 50 % to 500 % Windows offers.
#[cfg(any(windows, test))]
fn scale_from_dpi(dpi: u32) -> Option<f32> {
    (48..=480).contains(&dpi).then(|| dpi as f32 / 96.0)
}

#[cfg(target_os = "macos")]
mod screens {
    use objc2::msg_send;
    use objc2::rc::Retained;
    use objc2::runtime::{AnyClass, AnyObject};
    use objc2_foundation::{NSArray, NSRect};

    pub(super) fn work_areas() -> Vec<[f64; 4]> {
        // AppKit is loaded by the window library; NSScreen needs the main
        // thread.
        if objc2::MainThreadMarker::new().is_none() {
            return Vec::new();
        }
        let Some(cls) = AnyClass::get(c"NSScreen") else {
            return Vec::new();
        };
        // SAFETY: `+[NSScreen screens]` returns an NSArray of NSScreen (empty
        // without displays), called on the main thread (checked above).
        #[allow(unsafe_code)]
        let screens: Option<Retained<NSArray<AnyObject>>> = unsafe { msg_send![cls, screens] };
        let Some(screens) = screens else {
            return Vec::new();
        };
        let mut frames = Vec::with_capacity(screens.count());
        for screen in screens.iter() {
            // SAFETY: `frame` and `visibleFrame` are NSRect properties of
            // NSScreen.
            #[allow(unsafe_code)]
            let (frame, visible): (NSRect, NSRect) = unsafe {
                (
                    msg_send![&*screen, frame],
                    msg_send![&*screen, visibleFrame],
                )
            };
            frames.push((frame, visible));
        }
        // Screen coordinates count up from the bottom of the first screen
        // (the one with the menu bar); the window library counts down from
        // its top.
        let Some(top) = frames.first().map(|(f, _)| f.origin.y + f.size.height) else {
            return Vec::new();
        };
        frames
            .into_iter()
            .map(|(_, v)| {
                let (x, y, w, h) = (v.origin.x, v.origin.y, v.size.width, v.size.height);
                [x, top - (y + h), x + w, top - y]
            })
            .filter(|[l, t, r, b]| r > l && b > t)
            .collect()
    }

    pub(super) fn refresh_rate_at(at: [f64; 2]) -> Option<f64> {
        // NSScreen needs the main thread.
        objc2::MainThreadMarker::new()?;
        let cls = AnyClass::get(c"NSScreen")?;
        // SAFETY: as in `work_areas`.
        #[allow(unsafe_code)]
        let screens: Option<Retained<NSArray<AnyObject>>> = unsafe { msg_send![cls, screens] };
        let screens = screens?;
        let mut top = None;
        for screen in screens.iter() {
            // SAFETY: `frame` is an NSRect property of NSScreen.
            #[allow(unsafe_code)]
            let f: NSRect = unsafe { msg_send![&*screen, frame] };
            let top = *top.get_or_insert(f.origin.y + f.size.height);
            let (l, t) = (f.origin.x, top - (f.origin.y + f.size.height));
            let inside =
                (l..l + f.size.width).contains(&at[0]) && (t..t + f.size.height).contains(&at[1]);
            if !inside {
                continue;
            }
            // `maximumFramesPerSecond` (macOS 12): 120 for ProMotion,
            // 60 for most external displays.
            // SAFETY: an NSInteger property of NSScreen; checked first.
            #[allow(unsafe_code)]
            let fps: isize = unsafe {
                let ok: bool =
                    msg_send![&*screen, respondsToSelector: objc2::sel!(maximumFramesPerSecond)];
                if !ok {
                    return None;
                }
                msg_send![&*screen, maximumFramesPerSecond]
            };
            return (fps > 0).then_some(fps as f64);
        }
        None
    }
}

#[cfg(windows)]
fn windows_high_contrast() -> bool {
    use windows_sys::Win32::UI::Accessibility::{HCF_HIGHCONTRASTON, HIGHCONTRASTW};
    use windows_sys::Win32::UI::WindowsAndMessaging::{SPI_GETHIGHCONTRAST, SystemParametersInfoW};
    let mut hc = HIGHCONTRASTW {
        cbSize: std::mem::size_of::<HIGHCONTRASTW>() as u32,
        dwFlags: 0,
        lpszDefaultScheme: std::ptr::null_mut(),
    };
    // SAFETY: SPI_GETHIGHCONTRAST fills the HIGHCONTRASTW whose size is
    // given in both `cbSize` and the second argument; nothing is kept.
    #[allow(unsafe_code)]
    let ok =
        unsafe { SystemParametersInfoW(SPI_GETHIGHCONTRAST, hc.cbSize, (&raw mut hc).cast(), 0) };
    ok != 0 && hc.dwFlags & HCF_HIGHCONTRASTON != 0
}

#[cfg(target_os = "macos")]
mod finder {
    use objc2::msg_send;
    use objc2::rc::Retained;
    use objc2::runtime::{AnyClass, AnyObject};
    use objc2_foundation::{NSArray, NSString, NSURL};

    pub(super) fn open(path: &std::path::Path) -> bool {
        let Some(s) = path.to_str() else { return false };
        let url = NSURL::fileURLWithPath(&NSString::from_str(s));
        let Some(cls) = AnyClass::get(c"NSWorkspace") else {
            return false;
        };
        // SAFETY: `sharedWorkspace` returns the shared NSWorkspace and
        // `openURL:` takes an NSURL and returns a BOOL.
        #[allow(unsafe_code)]
        unsafe {
            let ws: Option<Retained<AnyObject>> = msg_send![cls, sharedWorkspace];
            let Some(ws) = ws else { return false };
            let ok: bool = msg_send![&*ws, openURL: &*url];
            ok
        }
    }

    pub(super) fn increase_contrast() -> bool {
        let Some(cls) = AnyClass::get(c"NSWorkspace") else {
            return false;
        };
        // SAFETY: `accessibilityDisplayShouldIncreaseContrast` is a BOOL
        // property of the shared NSWorkspace (macOS 10.10+).
        #[allow(unsafe_code)]
        unsafe {
            let ws: Option<Retained<AnyObject>> = msg_send![cls, sharedWorkspace];
            let Some(ws) = ws else { return false };
            let on: bool = msg_send![&*ws, accessibilityDisplayShouldIncreaseContrast];
            on
        }
    }

    pub(super) fn reveal(path: &std::path::Path) -> bool {
        let Some(s) = path.to_str() else { return false };
        let url = NSURL::fileURLWithPath(&NSString::from_str(s));
        let urls = NSArray::from_retained_slice(&[url]);
        // AppKit is loaded by the window library; without it there is no
        // NSWorkspace and nothing to do.
        let Some(cls) = AnyClass::get(c"NSWorkspace") else {
            return false;
        };
        // SAFETY: `sharedWorkspace` returns the shared NSWorkspace and
        // `activateFileViewerSelectingURLs:` takes an NSArray<NSURL> and
        // returns nothing; both may be called from any thread.
        #[allow(unsafe_code)]
        unsafe {
            let ws: Option<Retained<AnyObject>> = msg_send![cls, sharedWorkspace];
            let Some(ws) = ws else { return false };
            let _: () = msg_send![&*ws, activateFileViewerSelectingURLs: &*urls];
        }
        true
    }
}

/// A security-scoped bookmark for `path`, a file or folder this process
/// may use now (the user chose it). It is read-write (no
/// `SecurityScopeAllowOnlyReadAccess`), so files inside a chosen folder
/// can be edited and saved too. Stored and handed to
/// [`open_bookmark`] after a restart, it gives the sandboxed App Store
/// build access to the file again. `None` on other platforms or when the
/// system refuses (outside the sandbox it usually works too).
pub fn bookmark(path: &std::path::Path) -> Option<Vec<u8>> {
    #[cfg(target_os = "macos")]
    return bookmarks::create(path);
    #[cfg(not(target_os = "macos"))]
    {
        let _ = path;
        None
    }
}

/// Resolve a bookmark from [`bookmark`] and start using the file it
/// names; access lasts until the process exits. Returns the file's
/// current path and, when the bookmark is out of date (the file moved),
/// fresh bookmark data to store instead.
pub fn open_bookmark(data: &[u8]) -> Option<(PathBuf, Option<Vec<u8>>)> {
    #[cfg(target_os = "macos")]
    return bookmarks::open(data);
    #[cfg(not(target_os = "macos"))]
    {
        let _ = data;
        None
    }
}

#[cfg(target_os = "macos")]
mod bookmarks {
    use std::path::{Path, PathBuf};

    use objc2::runtime::Bool;
    use objc2_foundation::{
        NSData, NSString, NSURL, NSURLBookmarkCreationOptions, NSURLBookmarkResolutionOptions,
    };

    pub(super) fn create(path: &Path) -> Option<Vec<u8>> {
        let s = path.to_str()?;
        let url = NSURL::fileURLWithPath(&NSString::from_str(s));
        url.bookmarkDataWithOptions_includingResourceValuesForKeys_relativeToURL_error(
            NSURLBookmarkCreationOptions::WithSecurityScope,
            None,
            None,
        )
        .ok()
        .map(|d| d.to_vec())
    }

    pub(super) fn open(data: &[u8]) -> Option<(PathBuf, Option<Vec<u8>>)> {
        let data = NSData::with_bytes(data);
        let mut stale = Bool::NO;
        // SAFETY: `stale` is a valid, writable Bool for the whole call;
        // the other arguments are owned Objective-C objects or None.
        #[allow(unsafe_code)]
        let url = unsafe {
            NSURL::URLByResolvingBookmarkData_options_relativeToURL_bookmarkDataIsStale_error(
                &data,
                NSURLBookmarkResolutionOptions::WithSecurityScope
                    | NSURLBookmarkResolutionOptions::WithoutUI,
                None,
                &mut stale,
            )
        }
        .ok()?;
        // SAFETY: `url` came from a security-scoped bookmark. The access
        // is never stopped on purpose: the file stays usable until exit.
        #[allow(unsafe_code)]
        let started = unsafe { url.startAccessingSecurityScopedResource() };
        if !started {
            return None;
        }
        let path = PathBuf::from(url.path()?.to_string());
        let fresh = if stale.as_bool() { create(&path) } else { None };
        Some((path, fresh))
    }
}

#[cfg(target_os = "macos")]
mod launch_services {
    use std::ffi::c_void;

    use objc2::rc::Retained;
    use objc2_foundation::NSString;

    /// `kLSRolesAll` from LSConstants.h.
    const ROLES_ALL: u32 = 0xFFFF_FFFF;

    // SAFETY: the declarations match LSInfo.h (CFStringRef arguments and
    // result, LSRolesMask is UInt32, OSStatus is SInt32).
    #[allow(unsafe_code)]
    #[link(name = "CoreServices", kind = "framework")]
    unsafe extern "C" {
        // Deprecated in favour of NSWorkspace's asynchronous calls (macOS
        // 12+), but still supported; Text³ runs on macOS 11 as well.
        fn LSCopyDefaultRoleHandlerForContentType(
            content_type: *const c_void,
            role: u32,
        ) -> *mut c_void;
        fn LSSetDefaultRoleHandlerForContentType(
            content_type: *const c_void,
            role: u32,
            bundle_id: *const c_void,
        ) -> i32;
    }

    /// `NSString` is toll-free bridged to `CFString`: the same pointer is a
    /// valid `CFStringRef` for as long as the `NSString` lives.
    fn cf(s: &NSString) -> *const c_void {
        (s as *const NSString).cast()
    }

    pub(super) fn default_handler(uti: &str) -> Option<String> {
        let uti = NSString::from_str(uti);
        // SAFETY: `uti` is a valid CFStringRef (toll-free bridged) that
        // outlives the call; the function only reads it.
        #[allow(unsafe_code)]
        let raw = unsafe { LSCopyDefaultRoleHandlerForContentType(cf(&uti), ROLES_ALL) };
        // SAFETY: a non-null result is a CFStringRef we own (the Copy
        // rule, +1); CFString is bridged to NSString, so `Retained` takes
        // that reference over and releases it once.
        #[allow(unsafe_code)]
        let id: Option<Retained<NSString>> = unsafe { Retained::from_raw(raw.cast()) };
        id.map(|s| s.to_string())
    }

    pub(super) fn set_default_handler(uti: &str, bundle_id: &str) -> std::io::Result<()> {
        let uti = NSString::from_str(uti);
        let id = NSString::from_str(bundle_id);
        // SAFETY: both arguments are valid CFStringRefs (toll-free bridged)
        // that outlive the call; the function only reads them.
        #[allow(unsafe_code)]
        let status = unsafe { LSSetDefaultRoleHandlerForContentType(cf(&uti), ROLES_ALL, cf(&id)) };
        if status == 0 {
            Ok(())
        } else {
            Err(std::io::Error::other(format!(
                "Launch Services error {status}"
            )))
        }
    }
}

/// Whether the menu command being handled now was chosen with its
/// keyboard shortcut rather than clicked (macOS: the event AppKit is
/// handling is a key press). False elsewhere and outside AppKit.
pub fn menu_chosen_by_key() -> bool {
    #[cfg(target_os = "macos")]
    {
        let Some(mtm) = objc2::MainThreadMarker::new() else {
            return false;
        };
        objc2_app_kit::NSApplication::sharedApplication(mtm)
            .currentEvent()
            .is_some_and(|e| e.r#type() == objc2_app_kit::NSEventType::KeyDown)
    }
    #[cfg(not(target_os = "macos"))]
    false
}

#[cfg(target_os = "macos")]
mod macos {
    use objc2::rc::Retained;
    use objc2::runtime::NSObject;
    use objc2::{AllocAnyThread, MainThreadMarker, define_class, msg_send, sel};
    use objc2_foundation::{
        NSAppleEventDescriptor, NSAppleEventManager, NSNotification, NSNotificationCenter, NSString,
    };

    /// Four-character codes from the Apple Event Manager headers.
    const fn four_cc(s: &[u8; 4]) -> u32 {
        u32::from_be_bytes(*s)
    }
    const K_CORE_EVENT_CLASS: u32 = four_cc(b"aevt");
    const K_AE_OPEN_DOCUMENTS: u32 = four_cc(b"odoc");
    const KEY_DIRECT_OBJECT: u32 = four_cc(b"----");
    const TYPE_FILE_URL: u32 = four_cc(b"furl");

    define_class!(
        // SAFETY: NSObject has no subclassing requirements; the class keeps
        // no instance variables and does not implement Drop.
        #[unsafe(super(NSObject))]
        #[name = "Text3OpenDocumentsHandler"]
        struct Handler;

        impl Handler {
            // SAFETY: matches `handleOpen:withReply:` as registered with the
            // Apple event manager (two Apple event descriptors).
            #[unsafe(method(handleOpen:withReply:))]
            fn handle_open(
                &self,
                event: &NSAppleEventDescriptor,
                _reply: &NSAppleEventDescriptor,
            ) {
                super::push_opened(paths(event));
            }

            // SAFETY: matches `willFinishLaunching:` as registered with the
            // notification center (one NSNotification).
            #[unsafe(method(willFinishLaunching:))]
            fn will_finish_launching(&self, _note: &NSNotification) {
                // AppKit has installed its default handlers by now; ours
                // replaces the one for odoc before the launch files arrive.
                register(self);
            }
        }
    );

    fn paths(event: &NSAppleEventDescriptor) -> Vec<std::path::PathBuf> {
        let Some(list) = event.paramDescriptorForKeyword(KEY_DIRECT_OBJECT) else {
            return Vec::new();
        };
        let n = list.numberOfItems();
        // A single file may come as the descriptor itself, not a list.
        let items: Vec<Retained<NSAppleEventDescriptor>> = if n == 0 {
            vec![list]
        } else {
            (1..=n).filter_map(|i| list.descriptorAtIndex(i)).collect()
        };
        items
            .iter()
            .filter_map(|d| {
                // fileURLValue also accepts aliases and bookmarks.
                let url = d
                    .fileURLValue()
                    .or_else(|| d.coerceToDescriptorType(TYPE_FILE_URL)?.fileURLValue())?;
                super::file_url_to_path(&url.absoluteString()?.to_string())
            })
            .collect()
    }

    fn register(handler: &Handler) {
        let manager = NSAppleEventManager::sharedAppleEventManager();
        // SAFETY: `handler` implements `handleOpen:withReply:` with the
        // expected signature and lives for the rest of the process (it is
        // leaked in `prepare`).
        #[allow(unsafe_code)]
        unsafe {
            manager.setEventHandler_andSelector_forEventClass_andEventID(
                handler,
                sel!(handleOpen:withReply:),
                K_CORE_EVENT_CLASS,
                K_AE_OPEN_DOCUMENTS,
            );
        }
    }

    pub(super) fn prepare() {
        if MainThreadMarker::new().is_none() {
            return;
        }
        // SAFETY: `init` on a freshly allocated NSObject subclass with no
        // instance variables returns an initialised object.
        #[allow(unsafe_code)]
        let handler: Retained<Handler> = unsafe { msg_send![Handler::alloc(), init] };
        let name = NSString::from_str("NSApplicationWillFinishLaunchingNotification");
        // SAFETY: `handler` implements `willFinishLaunching:` taking one
        // NSNotification and is never deallocated (leaked below), so the
        // notification center never messages a dead object.
        #[allow(unsafe_code)]
        unsafe {
            NSNotificationCenter::defaultCenter().addObserver_selector_name_object(
                &handler,
                sel!(willFinishLaunching:),
                Some(&name),
                None,
            );
        }
        // If the application is already running (it should not be), the
        // notification has passed: register now as well.
        register(&handler);
        std::mem::forget(handler);
    }
}

/// The language of the user's regional format ("fi-FI"), which on Windows
/// may differ from the display language and on Linux from the messages'
/// (`LC_TIME`). `None` where it says no more than the language list
/// (macOS) or is not set.
pub fn format_locale() -> Option<String> {
    #[cfg(windows)]
    {
        // LOCALE_NAME_MAX_LENGTH, with the closing zero.
        let mut name = [0u16; 85];
        // SAFETY: the call writes at most the slice's length and returns
        // how much, with the closing zero; 0 when it fails.
        #[allow(unsafe_code)]
        let n = unsafe { ::windows::Win32::Globalization::GetUserDefaultLocaleName(&mut name) };
        let n = usize::try_from(n).ok()?.checked_sub(1)?;
        Some(String::from_utf16_lossy(&name[..n])).filter(|s| !s.is_empty())
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let set = |k| std::env::var(k).ok().filter(|v| !v.is_empty());
        let tag = set("LC_ALL").or_else(|| set("LC_TIME"))?;
        // "fi_FI.UTF-8@euro"
        let tag = tag.split(['.', '@']).next()?.replace('_', "-");
        (tag != "C" && tag != "POSIX").then_some(tag)
    }
    #[cfg(not(any(windows, all(unix, not(target_os = "macos")))))]
    None
}

/// The languages the system's spell checker offers: macOS (`en`, `en_GB`,
/// `fi` …) or Windows (`en-US`, `fi-FI` …); empty elsewhere or before
/// AppKit is loaded. Main thread only.
pub fn spell_languages() -> Vec<String> {
    #[cfg(target_os = "macos")]
    return spelling::languages();
    #[cfg(windows)]
    return win_spelling::languages();
    #[cfg(not(any(target_os = "macos", windows)))]
    Vec::new()
}

#[cfg(windows)]
pub use win_spelling::WinSpellChecker;

/// The Windows Spell Checking API (`ISpellCheckerFactory`, Windows 8 and
/// later): the languages installed with Windows' language features, and
/// the user's Windows dictionary for Add to Dictionary.
#[cfg(windows)]
#[allow(unsafe_code)]
mod win_spelling {
    use windows::Win32::Globalization::{ISpellChecker, ISpellCheckerFactory, SpellCheckerFactory};
    use windows::Win32::System::Com::{
        CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
        CoTaskMemFree, IEnumString,
    };
    use windows::core::{HSTRING, PWSTR};

    /// COM on this thread. The UI thread normally has it already (winit
    /// initialises OLE for drag and drop); a second call only counts up,
    /// and "changed mode" means it is initialised as multithreaded, which
    /// works too. Never uninitialised: the thread lives as long as the app.
    fn com() {
        // SAFETY: CoInitializeEx takes no pointers here (reserved = None)
        // and may be called any number of times on a thread.
        let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
    }

    fn factory() -> Option<ISpellCheckerFactory> {
        com();
        // SAFETY: SpellCheckerFactory is the class id of the system's
        // spell checker factory and ISpellCheckerFactory its interface;
        // COM is initialised above. Fails cleanly before Windows 8.
        unsafe { CoCreateInstance(&SpellCheckerFactory, None, CLSCTX_INPROC_SERVER) }.ok()
    }

    /// Takes a string COM allocated and frees it.
    ///
    /// # Safety
    /// `p` is null or a NUL-terminated UTF-16 string allocated with
    /// `CoTaskMemAlloc` that the caller owns and does not use again.
    unsafe fn take(p: PWSTR) -> Option<String> {
        if p.is_null() {
            return None;
        }
        // SAFETY: per the function contract.
        let s = unsafe { p.to_string() }.ok();
        // SAFETY: per the function contract; freed once.
        unsafe { CoTaskMemFree(Some(p.0 as *const _)) };
        s
    }

    /// The strings of an `IEnumString` (at most `limit`), freeing each.
    fn strings(e: &IEnumString, limit: usize) -> Vec<String> {
        let mut out = Vec::new();
        while out.len() < limit {
            let mut one = [PWSTR::null()];
            let mut got = 0u32;
            // SAFETY: `one` holds one slot and `got` receives how many were
            // filled; each returned string is then ours to free (`take`).
            let hr = unsafe { e.Next(&mut one, Some(&mut got)) };
            if hr.is_err() || got == 0 {
                break;
            }
            // SAFETY: Next filled the slot with a CoTaskMemAlloc string.
            if let Some(s) = unsafe { take(one[0]) } {
                out.push(s);
            }
        }
        out
    }

    pub fn languages() -> Vec<String> {
        let Some(f) = factory() else {
            return Vec::new();
        };
        // SAFETY: a valid factory; the enumeration is read and released.
        match unsafe { f.SupportedLanguages() } {
            Ok(e) => strings(&e, 256),
            Err(_) => Vec::new(),
        }
    }

    /// Windows' spell checker for one language (a tag from
    /// [`super::spell_languages`], such as "fi-FI").
    #[derive(Debug)]
    pub struct WinSpellChecker(ISpellChecker);

    // SAFETY: Text³ makes and uses its checker on the UI thread only (as
    // with macOS's NSSpellChecker); `Send` is needed only because the
    // engine slot also holds Hunspell engines, which Linux loads on another
    // thread. The system's spell checker objects are free-threaded in any
    // case (ThreadingModel "Both").
    unsafe impl Send for WinSpellChecker {}

    impl WinSpellChecker {
        pub fn new(language: &str) -> Result<Self, String> {
            let f = factory().ok_or("no Windows spell checker")?;
            let tag = HSTRING::from(language);
            // SAFETY: a valid factory and a NUL-terminated tag that
            // outlives the call.
            let supported = unsafe { f.IsSupported(&tag) }.is_ok_and(|b| b.as_bool());
            if !supported {
                return Err(format!("Windows has no spell checker for {language}"));
            }
            // SAFETY: as above, for a language reported as supported.
            unsafe { f.CreateSpellChecker(&tag) }
                .map(Self)
                .map_err(|e| e.to_string())
        }

        /// Whether `word` is spelled right (no error reported for it).
        pub fn check(&self, word: &str) -> bool {
            let w = HSTRING::from(word);
            // SAFETY: a valid checker and a NUL-terminated word that
            // outlives the call.
            let Ok(errors) = (unsafe { self.0.Check(&w) }) else {
                return true;
            };
            let mut first = None;
            // SAFETY: `first` receives at most one error object, which the
            // Option then owns and releases.
            let hr = unsafe { errors.Next(&mut first) };
            !(hr.is_ok() && first.is_some())
        }

        /// Suggestions for `word`, best first (at most 8).
        pub fn suggest(&self, word: &str) -> Vec<String> {
            let w = HSTRING::from(word);
            // SAFETY: as in `check`.
            match unsafe { self.0.Suggest(&w) } {
                Ok(e) => strings(&e, 8),
                Err(_) => Vec::new(),
            }
        }

        /// Add `word` to the user's Windows dictionary.
        pub fn add(&self, word: &str) {
            let w = HSTRING::from(word);
            // SAFETY: as in `check`.
            let _ = unsafe { self.0.Add(&w) };
        }
    }
}

/// Whether macOS's spell checker accepts `word` in `language`; true
/// elsewhere. Main thread only.
pub fn spell_check(word: &str, language: &str) -> bool {
    #[cfg(target_os = "macos")]
    return spelling::check(word, language);
    #[cfg(not(target_os = "macos"))]
    {
        let _ = (word, language);
        true
    }
}

/// macOS's spelling suggestions for `word`. Main thread only.
pub fn spell_guesses(word: &str, language: &str) -> Vec<String> {
    #[cfg(target_os = "macos")]
    return spelling::guesses(word, language);
    #[cfg(not(target_os = "macos"))]
    {
        let _ = (word, language);
        Vec::new()
    }
}

/// Add `word` to the user's macOS dictionary. Main thread only.
pub fn spell_learn(word: &str) {
    #[cfg(target_os = "macos")]
    spelling::learn(word);
    #[cfg(not(target_os = "macos"))]
    let _ = word;
}

#[cfg(target_os = "macos")]
mod spelling {
    use objc2::msg_send;
    use objc2::rc::Retained;
    use objc2::runtime::{AnyClass, AnyObject, Bool};
    use objc2_foundation::{NSArray, NSRange, NSString};

    fn checker() -> Option<Retained<AnyObject>> {
        // AppKit is loaded by the window library; without it (unit tests)
        // there is no spell checker.
        let cls = AnyClass::get(c"NSSpellChecker")?;
        // SAFETY: `sharedSpellChecker` returns the shared NSSpellChecker
        // (or nil); the callers run on the main thread.
        #[allow(unsafe_code)]
        unsafe {
            msg_send![cls, sharedSpellChecker]
        }
    }

    pub(super) fn languages() -> Vec<String> {
        let Some(c) = checker() else {
            return Vec::new();
        };
        // SAFETY: `availableLanguages` returns an NSArray<NSString>.
        #[allow(unsafe_code)]
        let list: Option<Retained<NSArray<NSString>>> =
            unsafe { msg_send![&*c, availableLanguages] };
        list.map(|l| l.iter().map(|s| s.to_string()).collect())
            .unwrap_or_default()
    }

    pub(super) fn check(word: &str, language: &str) -> bool {
        let Some(c) = checker() else {
            return true;
        };
        let w = NSString::from_str(word);
        let lang = NSString::from_str(language);
        // SAFETY: checkSpellingOfString:startingAt:language:wrap:
        // inSpellDocumentWithTag:wordCount: takes an NSString, an NSInteger,
        // an NSString, a BOOL, an NSInteger and a nullable NSInteger
        // pointer, and returns the NSRange of the first misspelling (empty
        // when there is none).
        #[allow(unsafe_code)]
        let r: NSRange = unsafe {
            msg_send![
                &*c,
                checkSpellingOfString: &*w,
                startingAt: 0isize,
                language: &*lang,
                wrap: Bool::NO,
                inSpellDocumentWithTag: 0isize,
                wordCount: std::ptr::null_mut::<isize>()
            ]
        };
        r.length == 0
    }

    pub(super) fn guesses(word: &str, language: &str) -> Vec<String> {
        let Some(c) = checker() else {
            return Vec::new();
        };
        let w = NSString::from_str(word);
        let lang = NSString::from_str(language);
        let range = NSRange::new(0, w.length());
        // SAFETY: guessesForWordRange:inString:language:
        // inSpellDocumentWithTag: takes an NSRange within the string, the
        // string, a language and a tag, and returns NSArray<NSString> or nil.
        #[allow(unsafe_code)]
        let list: Option<Retained<NSArray<NSString>>> = unsafe {
            msg_send![
                &*c,
                guessesForWordRange: range,
                inString: &*w,
                language: &*lang,
                inSpellDocumentWithTag: 0isize
            ]
        };
        list.map(|l| l.iter().map(|s| s.to_string()).collect())
            .unwrap_or_default()
    }

    pub(super) fn learn(word: &str) {
        let Some(c) = checker() else {
            return;
        };
        let w = NSString::from_str(word);
        // SAFETY: learnWord: takes an NSString and returns nothing.
        #[allow(unsafe_code)]
        unsafe {
            let _: () = msg_send![&*c, learnWord: &*w];
        }
    }
}

/// The current user's registry (Windows `HKEY_CURRENT_USER`), written
/// directly for `text3 --register` (#314): no `reg.exe` per key (one
/// process each, about fifty in all), so registering is about 20 times
/// faster. Key paths are relative to `HKEY_CURRENT_USER`. Every
/// function fails with [`std::io::ErrorKind::Unsupported`] on other
/// systems.
pub mod registry {
    /// Data of a registry value.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Value<'a> {
        /// `REG_SZ`.
        String(&'a str),
        /// `REG_NONE` without data (`OpenWithProgids` entries).
        None,
    }

    /// Set the value `name` (`None`: the key's default value) of `key`,
    /// creating the key and its parents as needed.
    pub fn set(key: &str, name: Option<&str>, value: Value<'_>) -> std::io::Result<()> {
        imp::set(key, name, value)
    }

    /// Delete `key` with its values and subkeys. `Ok(false)` when there
    /// was no such key.
    pub fn delete_key(key: &str) -> std::io::Result<bool> {
        imp::delete_key(key)
    }

    /// Delete the value `name` of `key`. `Ok(false)` when there was none.
    pub fn delete_value(key: &str, name: &str) -> std::io::Result<bool> {
        imp::delete_value(key, name)
    }

    /// The string value `name` (`None`: default value) of `key`;
    /// `Ok(None)` when the key or value does not exist.
    pub fn get_string(key: &str, name: Option<&str>) -> std::io::Result<Option<String>> {
        imp::get_string(key, name)
    }

    /// Whether `key` exists.
    pub fn key_exists(key: &str) -> std::io::Result<bool> {
        imp::key_exists(key)
    }

    /// Tell the shell that file associations changed
    /// (`SHChangeNotify(SHCNE_ASSOCCHANGED)`), so Explorer shows the new
    /// file icons and Open with entries at once instead of after a
    /// restart (#725). Does nothing on other systems.
    pub fn associations_changed() {
        #[cfg(windows)]
        #[allow(unsafe_code)]
        // SAFETY: SHCNE_ASSOCCHANGED with SHCNF_IDLIST takes no items; both
        // item pointers must be null, as they are.
        unsafe {
            use windows_sys::Win32::UI::Shell::{SHCNE_ASSOCCHANGED, SHCNF_IDLIST, SHChangeNotify};
            SHChangeNotify(
                SHCNE_ASSOCCHANGED as i32,
                SHCNF_IDLIST,
                std::ptr::null(),
                std::ptr::null(),
            );
        }
    }

    #[cfg(windows)]
    mod imp {
        use super::Value;
        use windows_sys::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS, WIN32_ERROR};
        use windows_sys::Win32::System::Registry::{
            HKEY, HKEY_CURRENT_USER, KEY_READ, KEY_SET_VALUE, REG_NONE, REG_OPTION_NON_VOLATILE,
            REG_SZ, RRF_RT_REG_SZ, RegCloseKey, RegCreateKeyExW, RegDeleteKeyValueW,
            RegDeleteTreeW, RegGetValueW, RegOpenKeyExW, RegSetValueExW,
        };

        /// NUL-terminated UTF-16; interior NULs are rejected (they would
        /// silently cut the name short).
        fn wide(s: &str) -> std::io::Result<Vec<u16>> {
            if s.contains('\0') {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::InvalidInput,
                    "NUL in a registry name",
                ));
            }
            Ok(s.encode_utf16().chain(std::iter::once(0)).collect())
        }

        fn check(code: WIN32_ERROR) -> std::io::Result<()> {
            if code == ERROR_SUCCESS {
                Ok(())
            } else {
                // WIN32_ERROR codes are small positive numbers.
                Err(std::io::Error::from_raw_os_error(code as i32))
            }
        }

        /// Closes the key when dropped.
        struct Key(HKEY);

        impl Drop for Key {
            fn drop(&mut self) {
                // SAFETY: self.0 is a key handle opened by
                // RegCreateKeyExW/RegOpenKeyExW below and closed only here.
                #[allow(unsafe_code)]
                unsafe {
                    RegCloseKey(self.0);
                }
            }
        }

        pub fn set(key: &str, name: Option<&str>, value: Value<'_>) -> std::io::Result<()> {
            let key_w = wide(key)?;
            let name_w = name.map(wide).transpose()?;
            let mut handle: HKEY = std::ptr::null_mut();
            // SAFETY: key_w is NUL-terminated and outlives the call; the
            // class and security attributes are null (allowed); `handle`
            // and the disposition (null: not wanted) are valid out
            // pointers. On success the handle is owned by `Key`.
            #[allow(unsafe_code)]
            check(unsafe {
                RegCreateKeyExW(
                    HKEY_CURRENT_USER,
                    key_w.as_ptr(),
                    0,
                    std::ptr::null(),
                    REG_OPTION_NON_VOLATILE,
                    KEY_SET_VALUE,
                    std::ptr::null(),
                    &mut handle,
                    std::ptr::null_mut(),
                )
            })?;
            let handle = Key(handle);
            let data: Vec<u16> = match value {
                Value::String(s) => wide(s)?,
                Value::None => Vec::new(),
            };
            let kind = match value {
                Value::String(_) => REG_SZ,
                Value::None => REG_NONE,
            };
            // REG_SZ data includes the terminating NUL, in bytes.
            let bytes = u32::try_from(data.len() * 2)
                .map_err(|_| std::io::Error::other("registry value too long"))?;
            let name_ptr = name_w.as_ref().map_or(std::ptr::null(), |n| n.as_ptr());
            // SAFETY: handle.0 is open with KEY_SET_VALUE; name_ptr is null
            // (default value) or NUL-terminated UTF-16 that outlives the
            // call; data is valid for `bytes` bytes (null with 0 bytes for
            // REG_NONE, which the API accepts).
            #[allow(unsafe_code)]
            check(unsafe {
                RegSetValueExW(
                    handle.0,
                    name_ptr,
                    0,
                    kind,
                    if data.is_empty() {
                        std::ptr::null()
                    } else {
                        data.as_ptr().cast()
                    },
                    bytes,
                )
            })
        }

        /// `Ok(false)` for "not found", the error for anything else.
        fn found(code: WIN32_ERROR) -> std::io::Result<bool> {
            if code == ERROR_FILE_NOT_FOUND {
                Ok(false)
            } else {
                check(code).map(|()| true)
            }
        }

        pub fn delete_key(key: &str) -> std::io::Result<bool> {
            // An empty path would empty HKEY_CURRENT_USER itself.
            if key.trim_matches('\\').is_empty() {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::InvalidInput,
                    "empty registry key",
                ));
            }
            let key_w = wide(key)?;
            // SAFETY: key_w is a non-empty NUL-terminated path that
            // outlives the call; with a subkey named, RegDeleteTreeW
            // removes that subkey with everything under it.
            #[allow(unsafe_code)]
            found(unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, key_w.as_ptr()) })
        }

        pub fn delete_value(key: &str, name: &str) -> std::io::Result<bool> {
            let key_w = wide(key)?;
            let name_w = wide(name)?;
            // SAFETY: both strings are NUL-terminated and outlive the call.
            #[allow(unsafe_code)]
            found(unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, key_w.as_ptr(), name_w.as_ptr()) })
        }

        pub fn get_string(key: &str, name: Option<&str>) -> std::io::Result<Option<String>> {
            let key_w = wide(key)?;
            let name_w = name.map(wide).transpose()?;
            let name_ptr = name_w.as_ref().map_or(std::ptr::null(), |n| n.as_ptr());
            // 1024 UTF-16 units fit every value Text³ writes (a path plus
            // quotes); a longer value fails with ERROR_MORE_DATA.
            let mut buf = vec![0u16; 1024];
            let mut bytes = u32::try_from(buf.len() * 2).unwrap_or(u32::MAX);
            // SAFETY: the strings are NUL-terminated or null (default
            // value) and outlive the call; buf is valid for `bytes` bytes
            // and RegGetValueW writes at most that many, NUL-terminated
            // for RRF_RT_REG_SZ, and stores the length written in `bytes`.
            #[allow(unsafe_code)]
            let code = unsafe {
                RegGetValueW(
                    HKEY_CURRENT_USER,
                    key_w.as_ptr(),
                    name_ptr,
                    RRF_RT_REG_SZ,
                    std::ptr::null_mut(),
                    buf.as_mut_ptr().cast(),
                    &mut bytes,
                )
            };
            if !found(code)? {
                return Ok(None);
            }
            buf.truncate((bytes as usize / 2).min(buf.len()));
            while buf.last() == Some(&0) {
                buf.pop();
            }
            Ok(Some(String::from_utf16_lossy(&buf)))
        }

        pub fn key_exists(key: &str) -> std::io::Result<bool> {
            let key_w = wide(key)?;
            let mut handle: HKEY = std::ptr::null_mut();
            // SAFETY: key_w is NUL-terminated and outlives the call;
            // `handle` is a valid out pointer, owned by `Key` on success.
            #[allow(unsafe_code)]
            let code = unsafe {
                RegOpenKeyExW(HKEY_CURRENT_USER, key_w.as_ptr(), 0, KEY_READ, &mut handle)
            };
            let exists = found(code)?;
            if exists {
                drop(Key(handle));
            }
            Ok(exists)
        }
    }

    #[cfg(not(windows))]
    mod imp {
        use super::Value;

        fn unsupported<T>() -> std::io::Result<T> {
            Err(std::io::Error::new(
                std::io::ErrorKind::Unsupported,
                "the registry exists only on Windows",
            ))
        }

        pub fn set(_: &str, _: Option<&str>, _: Value<'_>) -> std::io::Result<()> {
            unsupported()
        }

        pub fn delete_key(_: &str) -> std::io::Result<bool> {
            unsupported()
        }

        pub fn delete_value(_: &str, _: &str) -> std::io::Result<bool> {
            unsupported()
        }

        pub fn get_string(_: &str, _: Option<&str>) -> std::io::Result<Option<String>> {
            unsupported()
        }

        pub fn key_exists(_: &str) -> std::io::Result<bool> {
            unsupported()
        }
    }
}

/// Memory-map a file read-only (system font files for the interface font,
/// #185): only the pages used count toward memory, unlike reading the
/// whole file (a CJK collection is 20–60 MB).
pub fn map_file(
    path: &std::path::Path,
) -> std::io::Result<std::sync::Arc<dyn AsRef<[u8]> + Send + Sync>> {
    let file = std::fs::File::open(path)?;
    // SAFETY: the mapping is read-only and kept alive by the returned Arc.
    // Changing or truncating the file while mapped is undefined behaviour;
    // the callers map only operating-system font files, which do not change
    // while the system runs (egui's own font fallback maps them the same
    // way).
    #[allow(unsafe_code)]
    let map = unsafe { memmap2::Mmap::map(&file)? };
    Ok(std::sync::Arc::new(map))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    /// The Windows keyboard warm-up (`keys_warm.rs`, #554) relies on
    /// glutin 0.32's helper window class `WglDummy Window` and winit
    /// 0.30's window class `Window Class`, and on winit building its
    /// keyboard table on `WM_KILLFOCUS`. Runs everywhere, so any CI job
    /// stops an upgrade that has not re-checked those.
    #[test]
    fn keyboard_warm_up_matches_the_locked_winit_and_glutin() {
        // Without carriage returns, for a checkout with CRLF line ends.
        let lock = include_str!("../../../Cargo.lock").replace('\r', "");
        let versions = |name: &str| -> Vec<&str> {
            let entry = format!("name = \"{name}\"\nversion = \"");
            lock.match_indices(&entry)
                .filter_map(|(at, _)| lock[at + entry.len()..].split('"').next())
                .collect()
        };
        for (name, series) in [("winit", "0.30."), ("glutin", "0.32.")] {
            let found = versions(name);
            assert!(
                !found.is_empty() && found.iter().all(|v| v.starts_with(series)),
                "{name} is {found:?}, not {series}x: re-check \
                 crates/text3-platform/src/keys_warm.rs (class names and \
                 WM_KILLFOCUS handling), then update this test"
            );
        }
    }

    #[cfg(not(windows))]
    #[test]
    fn parent_console_is_noop() {
        assert!(!attach_parent_console());
    }

    /// #448: a monitor's DPI as pixels per point; 96 is 100 %. Values
    /// beyond what Windows offers (50 % to 500 %) are not trusted.
    #[test]
    fn scale_from_monitor_dpi() {
        assert_eq!(scale_from_dpi(96), Some(1.0));
        assert_eq!(scale_from_dpi(120), Some(1.25));
        assert_eq!(scale_from_dpi(144), Some(1.5));
        assert_eq!(scale_from_dpi(192), Some(2.0));
        assert_eq!(scale_from_dpi(480), Some(5.0));
        assert_eq!(scale_from_dpi(0), None);
        assert_eq!(scale_from_dpi(47), None);
        assert_eq!(scale_from_dpi(481), None);
    }

    #[test]
    fn refresh_rate_is_a_display_rate_or_unknown() {
        // Off the main thread, as tests run, AppKit is not asked.
        assert_eq!(refresh_rate_at([10.0, 10.0]), None);
        assert_eq!(refresh_rate_at([f64::NAN, 0.0]), None);
    }

    /// Off the main thread (tests run there), and on other systems, the
    /// wait for input is a plain sleep of the full time (#751).
    #[test]
    fn waiting_for_input_off_the_main_thread_sleeps() {
        let t = std::time::Instant::now();
        wait_for_input(
            std::time::Duration::from_millis(20),
            std::time::Duration::ZERO,
        );
        assert!(t.elapsed() >= std::time::Duration::from_millis(20));
    }

    /// #1183: the wait sleeps instead of asking again and again, lasts as
    /// long as asked and ends when input comes.
    #[cfg(target_os = "macos")]
    #[test]
    fn the_wait_for_input_sleeps() {
        use std::time::{Duration, Instant};
        let max = Duration::from_millis(20);
        let clock = ThreadCpuClock::for_this_thread().unwrap();
        // Asleep, awake at first, awake longer than the wait.
        for awake in [0, 7, 60_000].map(Duration::from_millis) {
            let (t, mut asked) = (Instant::now(), 0);
            let cpu = clock.now().unwrap();
            input_wait::sleep_unless(max, awake, || {
                asked += 1;
                false
            });
            let busy = clock.ms_between(cpu, clock.now().unwrap());
            assert!(t.elapsed() >= max);
            // The time awake and a little for looking.
            let most = awake.min(max).as_secs_f64() * 1e3 + 5.0;
            assert!(busy < most, "{busy} ms of processor time, {awake:?}");
            assert!((2..=21).contains(&asked), "asked {asked} times, {awake:?}");
        }

        let long = Duration::from_secs(60);
        let (t, mut asked) = (Instant::now(), 0);
        input_wait::sleep_unless(long, Duration::ZERO, || {
            asked += 1;
            asked == 3
        });
        assert!(t.elapsed() < long / 2);
        assert_eq!(asked, 3);
    }

    /// #804: the macOS wait ends for every kind of event the shell counts
    /// as input beyond keys, clicks and scrolling: trackpad gestures.
    #[cfg(target_os = "macos")]
    #[test]
    fn input_wait_mask_covers_gestures_and_typing() {
        use objc2_app_kit::NSEventMask as M;
        let mask = input_wait::input_mask();
        for kind in [
            M::KeyDown,
            M::LeftMouseDown,
            M::RightMouseDown,
            M::OtherMouseDown,
            M::ScrollWheel,
            M::Magnify,
            M::Swipe,
            M::Rotate,
            M::SmartMagnify,
            M::Gesture,
        ] {
            assert!(mask.contains(kind), "{kind:?}");
        }
        // Not input: movement, key release, button release.
        for kind in [M::MouseMoved, M::KeyUp, M::LeftMouseUp, M::FlagsChanged] {
            assert!(!mask.contains(kind), "{kind:?}");
        }
    }

    /// #448: the call path works for a window on a monitor. The test
    /// process is not DPI aware, so it always gets 1 (96 DPI): this checks
    /// that a scale comes back, not which. Sessions without a monitor (a
    /// service, some CI) are skipped.
    #[cfg(windows)]
    #[test]
    fn window_monitor_scale_is_read() {
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            GetDesktopWindow, GetSystemMetrics, SM_CMONITORS,
        };
        // SAFETY: plain queries without arguments to keep.
        #[allow(unsafe_code)]
        let (monitors, desktop) = unsafe { (GetSystemMetrics(SM_CMONITORS), GetDesktopWindow()) };
        if monitors == 0 {
            return;
        }
        let scale = window_monitor_scale(desktop as isize).expect("the desktop's monitor scale");
        assert!((0.5..=5.0).contains(&scale), "{scale}");
    }

    /// #369: a handle the shell redirected survives `AttachConsole`; the
    /// console and a missing or stale handle use the console.
    #[test]
    fn redirect_choice() {
        assert!(keep_redirect(true, false));
        assert!(!keep_redirect(true, true));
        assert!(!keep_redirect(false, false));
        assert!(!keep_redirect(false, true));
    }

    /// #369: a file handle (as `> out.txt` hands over) counts as a valid
    /// redirect; null and `INVALID_HANDLE_VALUE` do not.
    #[cfg(windows)]
    #[test]
    fn file_handle_is_a_redirect() {
        use std::os::windows::io::AsRawHandle;
        let exe = std::env::current_exe().expect("test binary path");
        let file = std::fs::File::open(exe).expect("open test binary");
        let handle = file.as_raw_handle() as windows_sys::Win32::Foundation::HANDLE;
        assert!(handle_valid(handle));
        assert!(!is_console(handle));
        assert!(keep_redirect(handle_valid(handle), is_console(handle)));
        assert!(!handle_valid(std::ptr::null_mut()));
        assert!(!handle_valid(
            windows_sys::Win32::Foundation::INVALID_HANDLE_VALUE
        ));
    }

    #[test]
    fn file_urls() {
        assert_eq!(
            file_url_to_path("file:///Users/a/My%20Notes/caf%C3%A9.md"),
            Some(PathBuf::from("/Users/a/My Notes/café.md"))
        );
        assert_eq!(
            file_url_to_path("file://localhost/tmp/x"),
            Some(PathBuf::from("/tmp/x"))
        );
        assert_eq!(file_url_to_path("https://example.org/x"), None);
        assert_eq!(file_url_to_path("file:///bad%2"), None);
        assert_eq!(file_url_to_path("file://server/share/x"), None);
    }

    #[test]
    fn system_programs_are_full_paths() {
        for bad in ["", ".", "..", "a/reg.exe", r"..\reg.exe", "C:reg.exe"] {
            assert_eq!(system_program(bad, SystemDir::System), None, "{bad}");
        }
        let reg = system_program("reg.exe", SystemDir::System);
        let explorer = system_program("explorer.exe", SystemDir::Windows);
        if cfg!(windows) {
            let reg = reg.expect("System32");
            assert!(reg.is_absolute() && reg.is_file(), "{}", reg.display());
            assert!(
                reg.parent()
                    .and_then(|p| p.file_name())
                    .is_some_and(|n| n.eq_ignore_ascii_case("system32")),
                "{}",
                reg.display()
            );
            let explorer = explorer.expect("Windows folder");
            assert!(explorer.is_file(), "{}", explorer.display());
        } else if cfg!(target_os = "macos") {
            assert_eq!(
                system_program("open", SystemDir::System),
                Some(PathBuf::from("/usr/bin/open"))
            );
            assert!(Path::new("/usr/bin/open").is_file());
        } else {
            assert_eq!((reg, explorer), (None, None));
        }
    }

    /// Reading is harmless; setting is not tested (it would change the
    /// user's defaults).
    #[test]
    fn default_editor_lookup() {
        let plain = default_editor("public.plain-text");
        if cfg!(target_os = "macos") {
            // Every Mac has a handler for plain text (TextEdit at least).
            assert!(plain.is_some_and(|id| id.contains('.')));
            assert_eq!(default_editor("invalid.text3.no-such-type"), None);
        } else {
            assert_eq!(plain, None);
            assert!(set_default_editor("public.plain-text", "x.y").is_err());
        }
    }

    /// Never panics: without AppKit (this test binary) it reports false.
    #[test]
    fn reveal_without_appkit_is_harmless() {
        let d = std::env::temp_dir();
        let shown = reveal_in_finder(&d);
        if !cfg!(target_os = "macos") {
            assert!(!shown);
        }
    }

    #[test]
    fn opened_files_queue() {
        push_opened(vec![PathBuf::from("/a"), PathBuf::from("/b")]);
        assert_eq!(take_opened_files().len(), 2);
        assert!(take_opened_files().is_empty());
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn bookmarks_round_trip_outside_the_sandbox() {
        let dir = std::env::temp_dir().join(format!("text3-bm-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("a b.txt");
        std::fs::write(&file, "x").unwrap();
        let data = bookmark(&file).expect("bookmark");
        let (path, _) = open_bookmark(&data).expect("resolve");
        assert_eq!(path.canonicalize().unwrap(), file.canonicalize().unwrap());
        assert!(open_bookmark(b"not a bookmark").is_none());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// Find in Folder and Goto Anything keep a folder the user chose
    /// (#229): the same read-write bookmark works for a folder.
    #[cfg(target_os = "macos")]
    #[test]
    fn folder_bookmarks_round_trip_outside_the_sandbox() {
        let dir = std::env::temp_dir().join(format!("text3-bmd-{}", std::process::id()));
        let folder = dir.join("pro ject ä");
        std::fs::create_dir_all(folder.join("src")).unwrap();
        std::fs::write(folder.join("src/a.rs"), "x").unwrap();
        let data = bookmark(&folder).expect("bookmark");
        let (path, _) = open_bookmark(&data).expect("resolve");
        assert_eq!(path.canonicalize().unwrap(), folder.canonicalize().unwrap());
        assert!(path.is_dir());
        std::fs::write(path.join("src/a.rs"), "y").unwrap();
        assert_eq!(
            std::fs::read_to_string(folder.join("src/a.rs")).unwrap(),
            "y"
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[cfg(not(target_os = "macos"))]
    #[test]
    fn bookmarks_are_macos_only() {
        assert!(bookmark(std::path::Path::new("/")).is_none());
        assert!(open_bookmark(b"x").is_none());
    }
}
