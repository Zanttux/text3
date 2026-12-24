//! Windows: keep the native title bar dark or light as Text³ draws itself
//! (#341).
//!
//! egui tells the window its theme (`ViewportCommand::SetTheme`), and winit
//! 0.30 makes the title bar dark or light for it. But winit does not keep
//! that choice: on every `WM_SETTINGCHANGE` (sent to all windows for many
//! unrelated system changes) it sets the title bar back to the system's
//! app mode. For "Match system" egui hands the choice to winit, whose
//! idea of the system mode (`ShouldAppsUseDarkMode`) need not be the theme
//! egui resolved. And winit never sets the documented DWM attribute
//! itself, only the undocumented `WCA_USEDARKMODECOLORS`.
//!
//! [`keep_title_bar_theme`] is handed the theme Text³ actually draws
//! (dark or light, whatever the preference), sets
//! `DWMWA_USE_IMMERSIVE_DARK_MODE` to it when the title bar shows the
//! other one, and wraps the window procedure once so that, after winit has
//! handled `WM_SETTINGCHANGE`, the theme is put back when winit changed
//! it. Nothing runs per frame.
//!
//! The state is global: one wrapped window per process (Text³'s main
//! window). Only 64-bit Windows: `SetWindowLongPtrW` does not exist on
//! 32-bit Windows, which Text³ does not ship for.
//!
//! [`repaint_caption`] repaints the caption once the window is shown and
//! its first frame presented, and once more two frames later: on some PCs
//! (seen with OpenGL at 125 % scaling) the caption buttons are missing at
//! start until the window is deactivated and activated again.
//!
//! Hook order: AccessKit's adapter wraps the same procedure before us and,
//! when dropped before the window is destroyed (at exit), puts back the
//! procedure it saw, which drops our hook too; harmless at that point.
//!
//! The same window procedure keeps the window's icons at the sizes for
//! its DPI when it moves to a monitor of another scale (#529,
//! `window_icon.rs`).
//!
//! The same window procedure handles the end of the Windows session,
//! which winit 0.30 leaves to the default procedure (#603): it agrees to
//! end it at once (`WM_QUERYENDSESSION`) and, when the session does end
//! (`WM_ENDSESSION`), runs the work [`on_end_session`] registered before
//! returning, since Windows may end the process any time after that. While
//! it runs, the shutdown screen shows the reason it was given
//! (`ShutdownBlockReasonCreate`). The Restart Manager (an installer
//! replacing Text³) sends the same message with `ENDSESSION_CLOSEAPP`; the
//! process then goes on running and the work is told so.
//!
//! [`debug_title_bar`] (`TEXT3_DEBUG_TITLEBAR=1`) writes what the window
//! and DWM report at each of those moments, and when the window is
//! activated, to a text file: the facts to compare where the title bar
//! looks wrong on one PC and right in the test VM.

use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::{GetLastError, HWND, LPARAM, LRESULT, SetLastError, WPARAM};
use windows_sys::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DwmSetWindowAttribute};
use windows_sys::Win32::Graphics::Gdi::{
    ClientToScreen, CombineRgn, CreateRectRgn, DeleteObject, RDW_FRAME, RDW_INVALIDATE,
    RDW_NOCHILDREN, RDW_UPDATENOW, RGN_DIFF, RedrawWindow,
};
use windows_sys::Win32::System::Shutdown::{ShutdownBlockReasonCreate, ShutdownBlockReasonDestroy};
use windows_sys::Win32::UI::Controls::SetWindowTheme;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallWindowProcW, DefWindowProcW, ENDSESSION_CLOSEAPP, GWL_STYLE, GWLP_WNDPROC, GetClientRect,
    GetForegroundWindow, GetWindowLongPtrW, GetWindowRect, IsIconic, KillTimer, SetTimer,
    SetWindowLongPtrW, WM_ACTIVATE, WM_DPICHANGED, WM_ENDSESSION, WM_NCACTIVATE, WM_NCDESTROY,
    WM_QUERYENDSESSION, WM_SETTINGCHANGE, WM_TIMER, WNDPROC, WS_VISIBLE,
};

/// `DWMWA_USE_IMMERSIVE_DARK_MODE` from Windows 10 20H1 (build 19041) on.
const DARK_MODE_ATTR: u32 = 20;
/// The same attribute's number in Windows 10 1809–1909.
const DARK_MODE_ATTR_1809: u32 = 19;

/// The wrapped window, its previous window procedure and the wanted theme.
static WINDOW: AtomicIsize = AtomicIsize::new(0);
static PREVIOUS: AtomicIsize = AtomicIsize::new(0);
static WANTED_DARK: AtomicBool = AtomicBool::new(false);
/// Text³ follows the system's mode ("Match system").
static FOLLOWS_SYSTEM: AtomicBool = AtomicBool::new(false);

/// What the end of the session runs (UI thread only, like the window
/// procedure): given a function that shows a reason on the shutdown
/// screen.
type EndSession = Box<dyn FnMut(bool, &dyn Fn(&str))>;
thread_local! {
    static END_SESSION: RefCell<Option<EndSession>> = const { RefCell::new(None) };
}

/// The window whose caption [`repaint_caption`] repaints, when it did so
/// first, and whether it is done.
struct Caption {
    hwnd: isize,
    first: Option<Instant>,
    done: bool,
}
static CAPTION: Mutex<Caption> = Mutex::new(Caption {
    hwnd: 0,
    first: None,
    done: false,
});
/// How long after the first repaint the second one comes: past the first
/// few presents (frames come a vsync or two apart).
const CAPTION_AGAIN: Duration = Duration::from_millis(200);

/// Our timer on the window (an id winit does not use): checks the title
/// bar once a system setting change has settled under "Match system".
const SETTLE_TIMER: usize = 0x7E73_0341;
/// How long after a setting change: the drawn theme follows within a
/// frame or two of winit's theme event.
///
/// Known (#354): when winit's system mode (`ShouldAppsUseDarkMode`) and
/// the theme egui resolved disagree for good, every unrelated setting
/// change shows winit's title bar for up to this long before the check
/// puts the drawn one back. Putting it back at once instead would flash
/// the old theme on every real switch; left until the report from an
/// affected PC (#341) shows when the two disagree.
const SETTLE_MS: u32 = 300;

/// Keep the title bar of `hwnd` (Text³'s main window) dark or light, as
/// Text³ draws itself, from now on. Cheap; call it when the drawn theme
/// changes (also when the system's mode flips under "Match system") or
/// `follows_system` does.
///
/// When Text³ follows the system, a setting change is left to winit at
/// first (it switches the title bar with the system, as Text³ will on the
/// next frame; putting the old theme back would flash it), and checked
/// once the change has settled. Under Windows high contrast the system
/// draws the title bar and it is left alone.
///
/// Must be called on the thread that created `hwnd` (the UI thread), with
/// a live top-level window. Only the first window passed is wrapped, until
/// it is destroyed.
pub fn keep_title_bar_theme(hwnd: isize, dark: bool, follows_system: bool) {
    WANTED_DARK.store(dark, Ordering::Relaxed);
    FOLLOWS_SYSTEM.store(follows_system, Ordering::Relaxed);
    if hwnd == 0 {
        return;
    }
    let mut installed = false;
    if WINDOW
        .compare_exchange(0, hwnd, Ordering::AcqRel, Ordering::Acquire)
        .is_ok()
    {
        // PREVIOUS is stored before the new procedure can run: both happen
        // on the window's thread (the caller's), and no message is
        // dispatched in between.
        let proc: extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT = window_proc;
        // SAFETY: `hwnd` is a live top-level window owned by this thread
        // (documented above; the caller got it from the window library).
        // GWLP_WNDPROC replaces its procedure with `window_proc`, which
        // hands every message on to the previous one returned here. A zero
        // result with an error set means nothing was replaced.
        #[allow(unsafe_code)]
        let (previous, failed) = unsafe {
            SetLastError(0);
            let previous = SetWindowLongPtrW(hwnd as HWND, GWLP_WNDPROC, proc as usize as isize);
            (previous, previous == 0 && GetLastError() != 0)
        };
        if failed {
            WINDOW.store(0, Ordering::Release);
            // Not kept from now on, but at least set now. The window's
            // icons keep the sizes of its first DPI too: without this
            // procedure nothing sees WM_DPICHANGED for them (#529).
            debug::note(hwnd as HWND, "hook failed, icons not kept for the DPI");
            let changed = ensure(hwnd as HWND);
            debug::note(
                hwnd as HWND,
                if changed {
                    "hook failed, title bar set"
                } else {
                    "hook failed, title bar already matched"
                },
            );
            return;
        }
        PREVIOUS.store(previous, Ordering::Release);
        installed = true;
    }
    if WINDOW.load(Ordering::Acquire) == hwnd {
        let changed = ensure(hwnd as HWND);
        let event = match (installed, changed) {
            (true, _) => "installed",
            (false, true) => "theme changed, title bar set",
            (false, false) => "theme changed, title bar already matched",
        };
        debug::note(hwnd as HWND, event);
    }
}

/// Run `work` when the Windows session ends (log-off, shutdown, restart)
/// while the main window's procedure is wrapped ([`keep_title_bar_theme`];
/// #603). It runs on the UI thread inside `WM_ENDSESSION`, before Windows
/// may end the process; it should finish within about 5 s, after which
/// Windows offers to end Text³. Its first argument is true when only Text³
/// is asked to close (`ENDSESSION_CLOSEAPP`, the Restart Manager): the
/// process is not ended then, and closing is up to `work`. It may call the
/// function it is given with a reason, which the shutdown screen shows
/// until `work` returns. Call on the UI thread; a later call replaces the
/// work.
pub fn on_end_session(work: impl FnMut(bool, &dyn Fn(&str)) + 'static) {
    END_SESSION.with(|e| *e.borrow_mut() = Some(Box::new(work)));
}

/// `WM_ENDSESSION`: `wp` is FALSE when the end was cancelled; `lp` has
/// `ENDSESSION_CLOSEAPP` when only Text³ is asked to close.
fn session_ends(hwnd: HWND, wp: WPARAM, lp: LPARAM) {
    if wp != 0 {
        end_session(hwnd, lp as u32 & ENDSESSION_CLOSEAPP != 0);
    }
}

/// The session is ending: run the registered work, with the shutdown
/// screen showing its reason meanwhile.
fn end_session(hwnd: HWND, close_app: bool) {
    // Taken out while it runs: a message it causes cannot run it again.
    let Some(mut work) = END_SESSION.with(|e| e.borrow_mut().take()) else {
        debug::note(hwnd, "session ending, nothing to run");
        return;
    };
    let blocked = Cell::new(false);
    let block = |reason: &str| {
        let wide: Vec<u16> = reason.encode_utf16().chain([0]).collect();
        // SAFETY: `wide` is a NUL-terminated UTF-16 string that outlives
        // the call; `hwnd` is the live window whose procedure runs on this
        // thread, as the function requires.
        #[allow(unsafe_code)]
        let ok = unsafe { ShutdownBlockReasonCreate(hwnd, wide.as_ptr()) } != 0;
        blocked.set(blocked.get() || ok);
    };
    work(close_app, &block);
    if blocked.get() {
        // SAFETY: the same window, on its own thread.
        #[allow(unsafe_code)]
        unsafe {
            ShutdownBlockReasonDestroy(hwnd)
        };
    }
    // Back for a later session end, should this one be cancelled.
    END_SESSION.with(|e| {
        let mut e = e.borrow_mut();
        if e.is_none() {
            *e = Some(work);
        }
    });
    debug::note(hwnd, "session ending, work done");
}

/// Repaint the caption of `hwnd` (Text³'s main window) on the first frame
/// it is shown, and again at least [`CAPTION_AGAIN`] later; never more
/// often for the same window. Call it on frames after the first one was
/// presented, with the frame's time, until it returns
/// [`Done`](crate::CaptionRepaint::Done); on
/// [`More`](crate::CaptionRepaint::More) ask for a frame that much later.
/// Showing or restoring the window brings a frame of its own, so nothing
/// is needed while [`Hidden`](crate::CaptionRepaint::Hidden) (not shown,
/// or minimized).
///
/// The repaint is what a deactivate and activate does to the frame (which
/// is known to bring the missing caption buttons back, #341): the frame
/// drawn inactive and then in its current state by the default window
/// procedure (`WM_NCACTIVATE`), then the non-client area redrawn. The
/// window's own procedure (winit) never sees the activation message, so
/// it reports no focus change to the app.
///
/// Must be called on the thread that created `hwnd`.
pub fn repaint_caption(hwnd: isize, now: Instant) -> crate::CaptionRepaint {
    use crate::CaptionRepaint;
    if hwnd == 0 {
        return CaptionRepaint::Done;
    }
    let Ok(mut c) = CAPTION.lock() else {
        return CaptionRepaint::Done;
    };
    if c.hwnd != hwnd {
        *c = Caption {
            hwnd,
            first: None,
            done: false,
        };
    }
    if c.done {
        return CaptionRepaint::Done;
    }
    let hwnd = hwnd as HWND;
    // Shown: the window's own style (`IsWindowVisible` also asks the
    // desktop, which is not visible in a session without one).
    // SAFETY: plain queries of a window owned by this thread.
    #[allow(unsafe_code)]
    let (style, minimized, foreground) = unsafe {
        (
            GetWindowLongPtrW(hwnd, GWL_STYLE),
            IsIconic(hwnd) != 0,
            GetForegroundWindow() == hwnd,
        )
    };
    if style & WS_VISIBLE as isize == 0 || minimized {
        return CaptionRepaint::Hidden;
    }
    let event = match c.first {
        None => {
            c.first = Some(now);
            "shown, caption repainted"
        }
        Some(first) => {
            let since = now.saturating_duration_since(first);
            if since < CAPTION_AGAIN {
                return CaptionRepaint::More(CAPTION_AGAIN - since);
            }
            c.done = true;
            "caption repainted again"
        }
    };
    drop(c);
    repaint_frame(hwnd, foreground);
    debug::note(hwnd, event);
    if event == "caption repainted again" {
        CaptionRepaint::Done
    } else {
        CaptionRepaint::More(CAPTION_AGAIN)
    }
}

/// Draw the frame of `hwnd` inactive and then as it is (active when it is
/// the `foreground` window), through the default window procedure only,
/// and redraw its non-client area (not the client area).
fn repaint_frame(hwnd: HWND, foreground: bool) {
    // SAFETY: `hwnd` is a live window owned by this thread. DefWindowProcW
    // draws its frame for WM_NCACTIVATE without calling its procedure. The
    // rectangles are written by the queries; the regions are created and
    // deleted here, and RedrawWindow only reads the one passed.
    #[allow(unsafe_code)]
    unsafe {
        DefWindowProcW(hwnd, WM_NCACTIVATE, 0, 0);
        if foreground {
            DefWindowProcW(hwnd, WM_NCACTIVATE, 1, 0);
        }
        // The non-client area in client coordinates: the window less the
        // client rectangle.
        let mut w = std::mem::zeroed();
        let mut c = std::mem::zeroed();
        let mut origin = std::mem::zeroed();
        if GetWindowRect(hwnd, &mut w) == 0
            || GetClientRect(hwnd, &mut c) == 0
            || ClientToScreen(hwnd, &mut origin) == 0
        {
            return;
        }
        let (x, y) = (origin.x, origin.y);
        let frame = CreateRectRgn(w.left - x, w.top - y, w.right - x, w.bottom - y);
        let client = CreateRectRgn(c.left, c.top, c.right, c.bottom);
        if !frame.is_null() && !client.is_null() {
            CombineRgn(frame, frame, client, RGN_DIFF);
            RedrawWindow(
                hwnd,
                std::ptr::null(),
                frame,
                RDW_FRAME | RDW_INVALIDATE | RDW_UPDATENOW | RDW_NOCHILDREN,
            );
        }
        if !frame.is_null() {
            DeleteObject(frame);
        }
        if !client.is_null() {
            DeleteObject(client);
        }
    }
}

/// Write a report of the title bar's state to `path` from now on (see the
/// module documentation; Text³ passes a file of its own in the temporary
/// folder); `note` (e.g. the renderer) heads it. The file is created
/// afresh: a link at `path` is replaced, never followed (#354). With two
/// instances running, the second one's report replaces the first's.
pub fn debug_title_bar(path: PathBuf, note: &str) {
    debug::start(path, note);
}

/// The title bar's dark mode attribute, if DWM reports it.
fn dark_attr(hwnd: HWND) -> Option<bool> {
    for attr in [DARK_MODE_ATTR, DARK_MODE_ATTR_1809] {
        let mut v: i32 = 0;
        // SAFETY: writes one BOOL (`i32`) into `v`, whose size is passed.
        #[allow(unsafe_code)]
        let hr = unsafe {
            DwmGetWindowAttribute(hwnd, attr, (&raw mut v).cast(), size_of::<i32>() as u32)
        };
        if hr >= 0 {
            return Some(v != 0);
        }
    }
    None
}

/// Put the wanted theme on the title bar if it shows the other one; true
/// when it did. Does nothing (in particular, no caption repaint) when it
/// already matches, or under high contrast.
fn ensure(hwnd: HWND) -> bool {
    if crate::high_contrast() {
        return false;
    }
    let dark = WANTED_DARK.load(Ordering::Relaxed);
    if dark_attr(hwnd) == Some(dark) {
        return false;
    }
    set_dark(hwnd, dark);
    true
}

/// Set the title bar dark or light and redraw it, as winit and egui-winit
/// do (theme of the window's controls, DWM attribute, caption refresh),
/// except that the caption is refreshed through the default window
/// procedure only ([`repaint_frame`]): the window's own (winit) would
/// report a focus loss and gain to the app for it (#365).
fn set_dark(hwnd: HWND, dark: bool) {
    let value: i32 = i32::from(dark);
    let size = size_of::<i32>() as u32;
    let theme: Vec<u16> = if dark { "DarkMode_Explorer" } else { "" }
        .encode_utf16()
        .chain([0])
        .collect();
    // SAFETY: `theme` is a NUL-terminated UTF-16 string and the second
    // list may be null; the attribute takes a BOOL (`i32`) read from
    // `value`, whose size is passed; the window is alive while its
    // procedure runs or its owner thread calls in. GetForegroundWindow
    // only reads.
    #[allow(unsafe_code)]
    let foreground = unsafe {
        SetWindowTheme(hwnd, theme.as_ptr(), std::ptr::null());
        if DwmSetWindowAttribute(hwnd, DARK_MODE_ATTR, (&raw const value).cast(), size) < 0 {
            DwmSetWindowAttribute(hwnd, DARK_MODE_ATTR_1809, (&raw const value).cast(), size);
        }
        GetForegroundWindow() == hwnd
    };
    // Windows repaints the caption buttons only when the activation state
    // changes; repeat the current one.
    repaint_frame(hwnd, foreground);
}

extern "system" fn window_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let previous = PREVIOUS.load(Ordering::Acquire);
    if msg == WM_NCDESTROY {
        // The last message: hand the window back to its own procedure, if
        // nobody wrapped it after us, and forget it.
        let ours = window_proc as extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT;
        // SAFETY: the window is alive until this message returns; the
        // previous procedure is restored only while ours is installed.
        #[allow(unsafe_code)]
        unsafe {
            if GetWindowLongPtrW(hwnd, GWLP_WNDPROC) == ours as usize as isize {
                SetWindowLongPtrW(hwnd, GWLP_WNDPROC, previous);
            }
        }
        // SAFETY: stops our settle timer on this window, if it runs;
        // Windows would drop it with the window anyway.
        #[allow(unsafe_code)]
        unsafe {
            KillTimer(hwnd, SETTLE_TIMER)
        };
        WINDOW.store(0, Ordering::Release);
        PREVIOUS.store(0, Ordering::Release);
    }
    if msg == WM_QUERYENDSESSION {
        // Nothing to ask: unsaved changes are kept for the next start.
        return 1;
    }
    if msg == WM_ENDSESSION {
        session_ends(hwnd, wp, lp);
        return 0;
    }
    if msg == WM_TIMER && wp == SETTLE_TIMER {
        // Ours alone: not handed on to winit.
        // SAFETY: stops the timer this procedure started on this window.
        #[allow(unsafe_code)]
        unsafe {
            KillTimer(hwnd, SETTLE_TIMER)
        };
        let changed = ensure(hwnd);
        debug::note(
            hwnd,
            if changed {
                "settled, title bar set"
            } else {
                "settled, title bar matched"
            },
        );
        return 0;
    }
    // SAFETY: `previous` is the procedure this window had before (or 0,
    // which CallWindowProcW treats as none); a WNDPROC is a nullable
    // function pointer of the same size as `isize`.
    #[allow(unsafe_code)]
    let result = unsafe {
        let previous: WNDPROC = std::mem::transmute::<isize, WNDPROC>(previous);
        CallWindowProcW(previous, hwnd, msg, wp, lp)
    };
    if msg == WM_SETTINGCHANGE {
        if FOLLOWS_SYSTEM.load(Ordering::Relaxed) {
            // SAFETY: a one-shot timer on this live window, by an id
            // winit does not use; restarting it only delays the check.
            #[allow(unsafe_code)]
            unsafe {
                SetTimer(hwnd, SETTLE_TIMER, SETTLE_MS, None)
            };
            debug::note(hwnd, "setting change, following the system");
        } else {
            let changed = ensure(hwnd);
            debug::note(
                hwnd,
                if changed {
                    "setting change, title bar put back"
                } else {
                    "setting change, title bar kept"
                },
            );
        }
    } else if msg == WM_DPICHANGED {
        // After winit has resized the window for the new scale; the new
        // DPI is in the low word (x and y are the same).
        crate::window_icon::dpi_changed(hwnd, (wp & 0xFFFF) as u32);
    } else if msg == WM_NCDESTROY {
        // The window is gone: its icons may be destroyed. (When AccessKit
        // has put its procedure back first, at exit, this never runs and
        // Windows frees them with the process.)
        crate::window_icon::forget(hwnd);
    } else if msg == WM_ACTIVATE {
        debug::note(
            hwnd,
            if wp & 0xFFFF == 0 {
                "deactivated"
            } else {
                "activated"
            },
        );
    } else if msg == WM_NCACTIVATE {
        // What winit turns into a focus change for the app (#365): only
        // real activation changes should reach it.
        debug::note(
            hwnd,
            if wp == 0 {
                "nc deactivated"
            } else {
                "nc activated"
            },
        );
    }
    result
}

/// The title bar report (`TEXT3_DEBUG_TITLEBAR`). Off unless started;
/// then a few dozen system calls per noted event, never per frame.
mod debug {
    use super::*;
    use std::fmt::Write as _;
    use std::io::Write as _;
    use windows_sys::Win32::Foundation::{BOOL, RECT};
    use windows_sys::Win32::Graphics::Dwm::DwmIsCompositionEnabled;
    use windows_sys::Win32::Graphics::Gdi::{CLR_INVALID, GetDC, GetPixel, ReleaseDC};
    use windows_sys::Win32::Graphics::OpenGL::{
        DescribePixelFormat, GetPixelFormat, PIXELFORMATDESCRIPTOR,
    };
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::System::Registry::{
        HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, RRF_RT_REG_DWORD, RRF_RT_REG_SZ, RegGetValueW,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{GWL_EXSTYLE, GetClientRect, GetWindowRect};

    /// The open report and when it started. Written through this handle
    /// only: opening the path again would follow a link put there since.
    static LOG: Mutex<Option<(std::fs::File, std::time::Instant)>> = Mutex::new(None);

    /// DLLs whose presence tells which drivers and presentation paths the
    /// process uses (vendor OpenGL drivers; DXGI under OpenGL means the
    /// driver presents through a DXGI swap chain).
    const MODULES: &[&str] = &[
        "opengl32.dll",
        "nvoglv64.dll",
        "atio6axx.dll",
        "amdxc64.dll",
        "ig9icd64.dll",
        "ig11icd64.dll",
        "ig12icd64.dll",
        "igxelpicd64.dll",
        "OpenGLOn12.dll",
        "dxgi.dll",
        "d3d11.dll",
        "d3d12.dll",
        "dcomp.dll",
    ];

    /// Starts the report in a new file at `path`, never through a link
    /// there (#354); later notes go through the same handle.
    pub(super) fn start(path: PathBuf, note: &str) {
        let mut head = format!("Text³ title bar report (#341)\n{note}\n");
        system(&mut head);
        let Ok(mut file) = crate::report_file::create_report(&path) else {
            return;
        };
        if file.write_all(head.as_bytes()).is_ok()
            && let Ok(mut log) = LOG.lock()
        {
            *log = Some((file, std::time::Instant::now()));
        }
    }

    pub(super) fn note(hwnd: HWND, event: &str) {
        let Ok(mut log) = LOG.lock() else { return };
        let Some((file, start)) = log.as_mut() else {
            return;
        };
        let mut s = format!("\n[{} ms] {event}\n", start.elapsed().as_millis());
        window(hwnd, &mut s);
        let _ = file.write_all(s.as_bytes());
    }

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain([0]).collect()
    }

    fn reg_dword(root: HKEY, key: &str, name: &str) -> Option<u32> {
        let (key, name) = (wide(key), wide(name));
        let mut v: u32 = 0;
        let mut size = size_of::<u32>() as u32;
        // SAFETY: NUL-terminated strings; writes at most `size` bytes into `v`.
        #[allow(unsafe_code)]
        let rc = unsafe {
            RegGetValueW(
                root,
                key.as_ptr(),
                name.as_ptr(),
                RRF_RT_REG_DWORD,
                std::ptr::null_mut(),
                (&raw mut v).cast(),
                &mut size,
            )
        };
        (rc == 0).then_some(v)
    }

    fn reg_sz(root: HKEY, key: &str, name: &str) -> Option<String> {
        let (key, name) = (wide(key), wide(name));
        let mut buf = [0u16; 128];
        let mut size = (buf.len() * 2) as u32;
        // SAFETY: NUL-terminated strings; writes at most `size` bytes into
        // `buf`, NUL-terminated.
        #[allow(unsafe_code)]
        let rc = unsafe {
            RegGetValueW(
                root,
                key.as_ptr(),
                name.as_ptr(),
                RRF_RT_REG_SZ,
                std::ptr::null_mut(),
                buf.as_mut_ptr().cast(),
                &mut size,
            )
        };
        let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        (rc == 0).then(|| String::from_utf16_lossy(&buf[..end]))
    }

    /// Windows build, the user's colour settings and loaded DLLs.
    fn system(s: &mut String) {
        const NT: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion";
        const PERSONALIZE: &str = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";
        const DWM: &str = r"Software\Microsoft\Windows\DWM";
        let _ = writeln!(
            s,
            "windows build {}.{} ({})",
            reg_sz(HKEY_LOCAL_MACHINE, NT, "CurrentBuild").unwrap_or_default(),
            reg_dword(HKEY_LOCAL_MACHINE, NT, "UBR").unwrap_or_default(),
            reg_sz(HKEY_LOCAL_MACHINE, NT, "DisplayVersion").unwrap_or_default(),
        );
        for (root, key, name) in [
            (HKEY_CURRENT_USER, PERSONALIZE, "AppsUseLightTheme"),
            (HKEY_CURRENT_USER, PERSONALIZE, "SystemUsesLightTheme"),
            (HKEY_CURRENT_USER, PERSONALIZE, "EnableTransparency"),
            (HKEY_CURRENT_USER, PERSONALIZE, "ColorPrevalence"),
            (HKEY_CURRENT_USER, DWM, "ColorPrevalence"),
            (HKEY_CURRENT_USER, DWM, "AccentColor"),
        ] {
            let _ = writeln!(s, "{name} ({key}) = {:?}", reg_dword(root, key, name));
        }
        let _ = writeln!(s, "high contrast = {}", crate::high_contrast());
        let mut composition: BOOL = 0;
        // SAFETY: writes one BOOL.
        #[allow(unsafe_code)]
        let hr = unsafe { DwmIsCompositionEnabled(&mut composition) };
        let _ = writeln!(s, "composition = {composition} (hr {hr:#x})");
        let loaded: Vec<&str> = MODULES
            .iter()
            .copied()
            .filter(|m| {
                let w = wide(m);
                // SAFETY: NUL-terminated name; only looks up a module
                // already loaded, without loading or referencing it.
                #[allow(unsafe_code)]
                let h = unsafe { GetModuleHandleW(w.as_ptr()) };
                !h.is_null()
            })
            .collect();
        let _ = writeln!(s, "loaded: {}", loaded.join(" "));
    }

    fn attr_i32(hwnd: HWND, attr: u32) -> String {
        let mut v: i32 = 0;
        // SAFETY: writes one 32-bit value into `v`, whose size is passed.
        #[allow(unsafe_code)]
        let hr = unsafe {
            DwmGetWindowAttribute(hwnd, attr, (&raw mut v).cast(), size_of::<i32>() as u32)
        };
        if hr >= 0 {
            v.to_string()
        } else {
            format!("err {hr:#x}")
        }
    }

    fn attr_rect(hwnd: HWND, attr: u32) -> Option<RECT> {
        let mut r = RECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        // SAFETY: writes one RECT into `r`, whose size is passed.
        #[allow(unsafe_code)]
        let hr = unsafe {
            DwmGetWindowAttribute(hwnd, attr, (&raw mut r).cast(), size_of::<RECT>() as u32)
        };
        (hr >= 0).then_some(r)
    }

    fn rect(r: &RECT) -> String {
        format!(
            "{},{} {}x{}",
            r.left,
            r.top,
            r.right - r.left,
            r.bottom - r.top
        )
    }

    /// The window's styles, DWM attributes, pixel format and the colours
    /// on screen where its caption and close button are.
    fn window(hwnd: HWND, s: &mut String) {
        let mut wr = RECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        let mut cr = wr;
        // SAFETY: plain queries of a live window owned by this thread;
        // each writes only the out value passed.
        #[allow(unsafe_code)]
        let (style, ex, fg) = unsafe {
            GetWindowRect(hwnd, &mut wr);
            GetClientRect(hwnd, &mut cr);
            (
                GetWindowLongPtrW(hwnd, GWL_STYLE),
                GetWindowLongPtrW(hwnd, GWL_EXSTYLE),
                GetForegroundWindow() == hwnd,
            )
        };
        let _ = writeln!(
            s,
            "wanted dark = {}; style {style:#x} exstyle {ex:#x}; window {} client {}; foreground {fg}",
            WANTED_DARK.load(Ordering::Relaxed),
            rect(&wr),
            rect(&cr),
        );
        // NCRENDERING_ENABLED, dark mode (20 and 19), cloaked, corner
        // preference, system backdrop.
        let _ = writeln!(
            s,
            "dwm: nc rendering {} dark {} dark-1809 {} cloaked {} corners {} backdrop {}",
            attr_i32(hwnd, 1),
            attr_i32(hwnd, DARK_MODE_ATTR),
            attr_i32(hwnd, DARK_MODE_ATTR_1809),
            attr_i32(hwnd, 14),
            attr_i32(hwnd, 33),
            attr_i32(hwnd, 38),
        );
        // SAFETY: the window's DC is released below; DescribePixelFormat
        // writes at most the size passed.
        #[allow(unsafe_code)]
        unsafe {
            let dc = GetDC(hwnd);
            let i = GetPixelFormat(dc);
            let mut pfd: PIXELFORMATDESCRIPTOR = std::mem::zeroed();
            let described = i > 0
                && DescribePixelFormat(dc, i, size_of::<PIXELFORMATDESCRIPTOR>() as u32, &mut pfd)
                    != 0;
            ReleaseDC(hwnd, dc);
            let _ = if described {
                writeln!(
                    s,
                    "pixel format {i}: flags {:#x} color {} alpha {}",
                    pfd.dwFlags, pfd.cColorBits, pfd.cAlphaBits
                )
            } else {
                writeln!(s, "pixel format {i}: not described")
            };
        }
        // Caption button bounds (5) are relative to the window; extended
        // frame bounds (9) are the visible window on screen.
        let frame = attr_rect(hwnd, 9).unwrap_or(wr);
        let buttons = attr_rect(hwnd, 5);
        let _ = writeln!(
            s,
            "frame {} buttons {}",
            rect(&frame),
            buttons.as_ref().map(rect).unwrap_or_default()
        );
        let Some(b) = buttons else { return };
        // SAFETY: the screen DC is released below; GetPixel only reads.
        #[allow(unsafe_code)]
        unsafe {
            let dc = GetDC(std::ptr::null_mut());
            let px = |x: i32, y: i32| {
                let c = GetPixel(dc, x, y);
                if c == CLR_INVALID {
                    return "n/a".to_owned();
                }
                format!(
                    "#{:02x}{:02x}{:02x}",
                    c & 0xFF,
                    (c >> 8) & 0xFF,
                    (c >> 16) & 0xFF
                )
            };
            let (left, top) = (wr.left, wr.top);
            let mid = top + (b.top + b.bottom) / 2;
            let _ = writeln!(
                s,
                "on-screen colours (whatever is visible there now): caption {} | close button row: {}",
                // Just left of the caption buttons.
                px(left + b.left - 8, mid),
                // A row across the close button (the rightmost third).
                (0..=12)
                    .map(|k| {
                        let x = left + b.right - (b.right - b.left) / 3
                            + k * (b.right - b.left) / 3 / 12;
                        px(x.min(left + b.right - 1), mid)
                    })
                    .collect::<Vec<_>>()
                    .join(" ")
            );
            ReleaseDC(std::ptr::null_mut(), dc);
        }
    }

    #[cfg(test)]
    pub(super) fn report(hwnd: HWND) -> String {
        let mut s = String::new();
        system(&mut s);
        window(hwnd, &mut s);
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DestroyWindow, RegisterClassW, SW_MINIMIZE, SW_RESTORE, SW_SHOWNOACTIVATE,
        SendMessageW, ShowWindow, WM_ACTIVATE, WM_KILLFOCUS, WM_NCPAINT, WM_SETFOCUS, WNDCLASSW,
        WS_OVERLAPPEDWINDOW,
    };

    /// A hidden top-level test window of a new class with procedure `proc`.
    fn test_window(
        class: &str,
        proc: extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT,
    ) -> HWND {
        let class: Vec<u16> = class.encode_utf16().chain([0]).collect();
        let wc = WNDCLASSW {
            style: 0,
            lpfnWndProc: Some(proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: std::ptr::null_mut(),
            hIcon: std::ptr::null_mut(),
            hCursor: std::ptr::null_mut(),
            hbrBackground: std::ptr::null_mut(),
            lpszMenuName: std::ptr::null(),
            lpszClassName: class.as_ptr(),
        };
        // SAFETY: registers a class whose procedure outlives the window
        // (the system copies the name), then creates a hidden top-level
        // window of it on this thread; the caller destroys it.
        #[allow(unsafe_code)]
        let hwnd = unsafe {
            RegisterClassW(&wc);
            CreateWindowExW(
                0,
                class.as_ptr(),
                std::ptr::null(),
                WS_OVERLAPPEDWINDOW,
                0,
                0,
                200,
                100,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null(),
            )
        };
        assert!(!hwnd.is_null());
        hwnd
    }

    /// Mirrors winit 0.30.13 `dark_mode::try_theme`: `SetWindowTheme`
    /// and the undocumented `SetWindowCompositionAttribute`
    /// (`WCA_USEDARKMODECOLORS`), never the DWM attribute itself.
    fn winit_try_theme(hwnd: HWND, dark: bool) {
        use std::ffi::c_void;
        use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryA};
        #[repr(C)]
        struct Data {
            attrib: u32,
            data: *mut c_void,
            size: usize,
        }
        type SetWca = unsafe extern "system" fn(HWND, *mut Data) -> i32;
        const WCA_USEDARKMODECOLORS: u32 = 26;
        let name: Vec<u16> = if dark { "DarkMode_Explorer" } else { "" }
            .encode_utf16()
            .chain([0])
            .collect();
        let mut on: i32 = i32::from(dark);
        // SAFETY: as in winit: user32 is loaded in every GUI process, the
        // export has the signature above, and `Data` points at `on`, whose
        // size is passed; the window is our own test window.
        #[allow(unsafe_code)]
        unsafe {
            SetWindowTheme(hwnd, name.as_ptr(), std::ptr::null());
            let user32 = LoadLibraryA(c"user32.dll".as_ptr().cast());
            let f = GetProcAddress(user32, c"SetWindowCompositionAttribute".as_ptr().cast())
                .expect("SetWindowCompositionAttribute");
            let f: SetWca = std::mem::transmute(f);
            let mut data = Data {
                attrib: WCA_USEDARKMODECOLORS,
                data: (&raw mut on).cast(),
                size: size_of::<i32>(),
            };
            assert_ne!(f(hwnd, &mut data), 0, "SetWindowCompositionAttribute");
        }
    }

    /// The "system" app mode the stand-in for winit applies.
    static SYSTEM_DARK: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    /// Activation messages the window got (caption refreshes).
    static NCACTIVATE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

    /// Focus or activation changes the window got.
    static FOCUS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

    /// Stands in for winit: sets the title bar to the system's mode on
    /// `WM_SETTINGCHANGE`, the way winit does. (winit turns `WM_NCACTIVATE`
    /// into focus events for the app.)
    extern "system" fn like_winit(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
        match msg {
            WM_NCACTIVATE => {
                NCACTIVATE.fetch_add(1, Ordering::Relaxed);
            }
            WM_ACTIVATE | WM_SETFOCUS | WM_KILLFOCUS => {
                FOCUS.fetch_add(1, Ordering::Relaxed);
            }
            _ => {}
        }
        if msg == WM_SETTINGCHANGE {
            winit_try_theme(hwnd, SYSTEM_DARK.load(Ordering::Relaxed));
            return 0;
        }
        // SAFETY: default handling for our own test window.
        #[allow(unsafe_code)]
        unsafe {
            DefWindowProcW(hwnd, msg, wp, lp)
        }
    }

    /// Dispatch this thread's messages (timers) for `ms` milliseconds.
    fn pump(ms: u64) {
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            DispatchMessageW, MSG, PM_REMOVE, PeekMessageW,
        };
        let end = std::time::Instant::now() + std::time::Duration::from_millis(ms);
        while std::time::Instant::now() < end {
            // SAFETY: a zeroed MSG is valid; PeekMessageW fills it and
            // DispatchMessageW hands it to this thread's own window.
            #[allow(unsafe_code)]
            unsafe {
                let mut msg: MSG = std::mem::zeroed();
                while PeekMessageW(&mut msg, std::ptr::null_mut(), 0, 0, PM_REMOVE) != 0 {
                    DispatchMessageW(&msg);
                }
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
    }

    fn setting_change(hwnd: HWND) {
        // SAFETY: a plain message to our own window on this thread.
        #[allow(unsafe_code)]
        unsafe {
            SendMessageW(hwnd, WM_SETTINGCHANGE, 0, 0)
        };
    }

    /// The regression for #341: the title bar is set to the theme Text³
    /// draws when the hook is installed (whatever the window library
    /// chose), and the window's own procedure (winit) resetting it to the
    /// system's mode on `WM_SETTINGCHANGE` does not stick. The caption is
    /// refreshed only when something changed, and (#365) never through
    /// the window's own procedure: winit would report a focus loss and
    /// gain to the app, which drops its held keys and modifiers. The only
    /// test touching the module's global state.
    #[test]
    fn drawn_theme_survives_a_setting_change() {
        // Destroyed below before any assertion.
        let hwnd = test_window("Text3TitleBarTest", like_winit);

        // The report, as `TEXT3_DEBUG_TITLEBAR=1` starts it. The log is
        // global: the caption test, running alongside, may add its own
        // entries; only the lines this test causes are checked.
        let dir = crate::report_file::tests::folder("titlebar");
        let log = dir.0.join("text3-titlebar.txt");
        debug_title_bar(log.clone(), "test");

        // Messages winit got from creating the window.
        let created = (
            NCACTIVATE.load(Ordering::Relaxed),
            FOCUS.load(Ordering::Relaxed),
        );

        // As winit leaves a new window on a light system: light.
        winit_try_theme(hwnd, false);
        let before = dark_attr(hwnd);
        keep_title_bar_theme(hwnd as isize, true, false);
        let installed = dark_attr(hwnd);
        // The system is light; winit puts the light title bar back.
        setting_change(hwnd);
        let dark_after_change = dark_attr(hwnd);
        // Nothing changes: no caption refresh.
        keep_title_bar_theme(hwnd as isize, true, false);
        // Text³ turns light while the system turns dark: refreshed.
        keep_title_bar_theme(hwnd as isize, false, false);
        let light = dark_attr(hwnd);
        SYSTEM_DARK.store(true, Ordering::Relaxed);
        setting_change(hwnd);
        let light_after_change = dark_attr(hwnd);

        // "Match system": winit switches the title bar with the system at
        // once (no flash back to the old theme) ...
        keep_title_bar_theme(hwnd as isize, false, true);
        setting_change(hwnd);
        let followed = dark_attr(hwnd);
        // ... and if Text³ did not follow (it still draws light), the
        // title bar is corrected once the change has settled.
        pump(u64::from(SETTLE_MS) * 3);
        let settled = dark_attr(hwnd);

        // Every caption refresh above (installing, putting back, turning
        // light, settling) went past winit.
        let to_winit = (
            NCACTIVATE.load(Ordering::Relaxed) - created.0,
            FOCUS.load(Ordering::Relaxed) - created.1,
        );

        let report = debug::report(hwnd);

        // #354: notes go through the open report, never by its name: with
        // the name now a hard link to a user's file, the next note adds to
        // the report (moved aside) and leaves the user's file alone.
        let moved = dir.0.join("moved.txt");
        let user = dir.0.join("notes.txt");
        std::fs::rename(&log, &moved).unwrap();
        std::fs::write(&user, b"user's notes\r\n").unwrap();
        std::fs::hard_link(&user, &log).unwrap();
        let changes = |s: &str| s.matches("] setting change").count();
        let before_swap = changes(&std::fs::read_to_string(&moved).unwrap());
        setting_change(hwnd);
        let user_kept = std::fs::read(&user).unwrap();

        // SAFETY: the window was created above on this thread.
        #[allow(unsafe_code)]
        unsafe {
            DestroyWindow(hwnd)
        };
        let unwrapped = WINDOW.load(Ordering::Acquire) == 0;
        let logged = std::fs::read_to_string(&moved).unwrap_or_default();

        assert_eq!(user_kept, b"user's notes\r\n", "a note went by the name");
        assert_eq!(changes(&logged), before_swap + 1, "{logged}");

        assert!(unwrapped, "the window is forgotten when destroyed");
        if crate::high_contrast() {
            // The system draws the title bar; nothing to compare.
            return;
        }
        // No DWM attribute at all would be a session without composition;
        // every supported Windows has it, so this fails rather than skips.
        assert_eq!(before, Some(false));
        assert_eq!(installed, Some(true));
        assert_eq!(dark_after_change, Some(true));
        assert_eq!(light, Some(false));
        assert_eq!(light_after_change, Some(false));
        assert_eq!(followed, Some(true), "left to the system at first");
        assert_eq!(settled, Some(false), "corrected once settled");
        assert!(report.contains("dwm: nc rendering"), "{report}");
        assert!(report.contains("windows build"), "{report}");
        assert!(logged.starts_with("Text³ title bar report"), "{logged}");
        assert_eq!(to_winit, (0, 0), "no activation or focus message to winit");
        assert!(!logged.contains("] nc "), "{logged}");
        for line in [
            "] installed",
            "] theme changed, title bar already matched",
            "] theme changed, title bar set",
            "] setting change, title bar put back",
            "] setting change, following the system",
            "] settled, title bar set",
        ] {
            assert!(logged.contains(line), "{line} in {logged}");
        }
    }

    /// Caption messages and focus or activation changes the caption test
    /// window's own procedure (winit's, in Text³) got.
    static CAPTION_NCACTIVATE: std::sync::atomic::AtomicUsize =
        std::sync::atomic::AtomicUsize::new(0);
    static CAPTION_NCPAINT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    static CAPTION_FOCUS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

    extern "system" fn counting(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
        match msg {
            WM_NCACTIVATE => CAPTION_NCACTIVATE.fetch_add(1, Ordering::Relaxed),
            WM_NCPAINT => CAPTION_NCPAINT.fetch_add(1, Ordering::Relaxed),
            WM_ACTIVATE | WM_SETFOCUS | WM_KILLFOCUS => {
                CAPTION_FOCUS.fetch_add(1, Ordering::Relaxed)
            }
            _ => 0,
        };
        // SAFETY: default handling for our own test window.
        #[allow(unsafe_code)]
        unsafe {
            DefWindowProcW(hwnd, msg, wp, lp)
        }
    }

    fn caption_counts() -> (usize, usize, usize) {
        (
            CAPTION_NCACTIVATE.load(Ordering::Relaxed),
            CAPTION_NCPAINT.load(Ordering::Relaxed),
            CAPTION_FOCUS.load(Ordering::Relaxed),
        )
    }

    fn show(hwnd: HWND, how: i32) {
        // SAFETY: shows, minimizes or restores our own test window.
        #[allow(unsafe_code)]
        unsafe {
            ShowWindow(hwnd, how)
        };
    }

    /// #341: the caption is repainted on the first frame the window is
    /// shown and once more at least [`CAPTION_AGAIN`] later, never again
    /// for the same window, and nothing while hidden or minimized. The
    /// window's own procedure (winit's) gets no activation or focus
    /// message, so the app sees no focus change. The only test touching
    /// the caption state.
    #[test]
    fn caption_repainted_twice_once_shown() {
        use crate::CaptionRepaint::{Done, Hidden, More};
        let hwnd = test_window("Text3CaptionTest", counting);
        let t0 = Instant::now();
        let ms = |n: u64| t0 + Duration::from_millis(n);

        // Creating the window sent messages of its own.
        let created = caption_counts();
        // Not shown yet: nothing repainted, and no repaint used up.
        let hidden: Vec<_> = (0..3)
            .map(|i| repaint_caption(hwnd as isize, ms(i)))
            .collect();
        let hidden_counts = caption_counts();

        // Minimized: as hidden.
        show(hwnd, SW_MINIMIZE);
        let minimized = repaint_caption(hwnd as isize, ms(5));
        show(hwnd, SW_RESTORE);
        show(hwnd, SW_SHOWNOACTIVATE);
        // SAFETY: plain queries.
        #[allow(unsafe_code)]
        let (foreground, on_screen) = unsafe {
            (
                GetForegroundWindow(),
                windows_sys::Win32::UI::WindowsAndMessaging::IsWindowVisible(hwnd) != 0,
            )
        };

        // Frames at these times (ms): the first repaints, the next ones
        // wait out CAPTION_AGAIN, then the second repaint, then nothing.
        let mut frames = Vec::new();
        for t in [10, 26, 42, 150, 209, 210, 226, 500, 5000] {
            let before = caption_counts();
            let r = repaint_caption(hwnd as isize, ms(t));
            let after = caption_counts();
            frames.push((
                t,
                r,
                after.0 - before.0,
                after.1 - before.1,
                after.2 - before.2,
            ));
        }
        // SAFETY: a plain query.
        #[allow(unsafe_code)]
        let foreground_after = unsafe { GetForegroundWindow() };

        // The foreground branch (inactive, then active again) by the
        // default procedure: still nothing reaches the window's own.
        let before = caption_counts();
        repaint_frame(hwnd, true);
        repaint_frame(hwnd, false);
        let after = caption_counts();
        let direct = (after.0 - before.0, after.2 - before.2);

        // SAFETY: the window was created above on this thread.
        #[allow(unsafe_code)]
        unsafe {
            DestroyWindow(hwnd)
        };

        assert_eq!(hidden, [Hidden; 3]);
        assert_eq!(
            (hidden_counts.0, hidden_counts.1),
            (created.0, created.1),
            "nothing sent while hidden"
        );
        assert_eq!(minimized, Hidden, "minimized counts as hidden");
        let results: Vec<_> = frames.iter().map(|f| (f.0, f.1)).collect();
        assert_eq!(
            results,
            [
                (10, More(CAPTION_AGAIN)),
                (26, More(Duration::from_millis(184))),
                (42, More(Duration::from_millis(168))),
                (150, More(Duration::from_millis(60))),
                (209, More(Duration::from_millis(1))),
                (210, Done),
                (226, Done),
                (500, Done),
                (5000, Done),
            ]
        );
        for &(t, _, activations, paints, focus) in &frames {
            assert_eq!(activations, 0, "no WM_NCACTIVATE to winit at {t} ms");
            assert_eq!(focus, 0, "no focus or activation message at {t} ms");
            let repainted = t == 10 || t == 210;
            if repainted {
                // The non-client area is redrawn, where it is painted at
                // all: in a session without a visible desktop (a service
                // or SSH session) nothing is, and only the rest is checked.
                assert!(
                    paints >= 1 || !on_screen,
                    "WM_NCPAINT at {t} ms: {frames:?}"
                );
            } else {
                assert_eq!(paints, 0, "no repaint at {t} ms: {frames:?}");
            }
        }
        assert_eq!(direct, (0, 0), "foreground branch: nothing to winit");
        assert_eq!(foreground, foreground_after, "foreground window kept");
    }

    /// The end of the session (#603): the work runs once per
    /// `WM_ENDSESSION` that ends it, is told about the Restart Manager's
    /// close, cannot run inside itself, and is there again for a later
    /// end. A cancelled end (wParam FALSE) runs nothing. A null window
    /// takes no shutdown reason; the work still runs.
    #[test]
    fn session_end_runs_the_work_once_per_end() {
        use std::rc::Rc;
        let hwnd: HWND = std::ptr::null_mut();
        let calls = Rc::new(RefCell::new(Vec::new()));
        let seen = calls.clone();
        on_end_session(move |close_app, block| {
            block("reason");
            seen.borrow_mut().push(close_app);
            // A message the work causes cannot run it again.
            end_session(std::ptr::null_mut(), false);
        });
        session_ends(hwnd, 0, 0);
        assert!(calls.borrow().is_empty(), "cancelled: nothing runs");
        session_ends(hwnd, 1, 0);
        session_ends(hwnd, 1, ENDSESSION_CLOSEAPP as LPARAM);
        session_ends(hwnd, 1, 0x8000_0000_u32 as LPARAM); // ENDSESSION_LOGOFF
        assert_eq!(*calls.borrow(), [false, true, false]);
        assert!(END_SESSION.with(|e| e.borrow().is_some()), "kept for later");
    }

    /// A work registered while one runs replaces it.
    #[test]
    fn session_end_work_registered_meanwhile_wins() {
        use std::rc::Rc;
        let second = Rc::new(Cell::new(0));
        let count = second.clone();
        on_end_session(move |_, _| {
            let count = count.clone();
            on_end_session(move |_, _| count.set(count.get() + 1));
        });
        end_session(std::ptr::null_mut(), false);
        assert_eq!(second.get(), 0);
        end_session(std::ptr::null_mut(), false);
        assert_eq!(second.get(), 1);
    }
}
