//! Windows: keep the native title bar dark or light as Text³ draws itself
//! (#341).
//!
//! egui tells the window its theme (`ViewportCommand::SetTheme`), and winit
//! 0.30 makes the title bar dark or light for it. But winit does not keep
//! that choice: on every `WM_SETTINGCHANGE` (sent to all windows for many
//! unrelated system changes) it sets the title bar back to the system's
//! app mode. A dark Text³ on a light system then got a light title bar,
//! with caption buttons still drawn for a dark one, until it was restarted.
//!
//! [`keep_title_bar_theme`] wraps the window procedure once and, after
//! winit has handled `WM_SETTINGCHANGE`, sets the documented DWM attribute
//! again when the user chose Light or Dark. "Match system" is left to
//! winit, which then follows the system as before. Nothing runs per frame.

use std::sync::atomic::{AtomicIsize, AtomicU8, Ordering};

use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallWindowProcW, GWLP_WNDPROC, GetForegroundWindow, SendMessageW, SetWindowLongPtrW,
    WM_NCACTIVATE, WM_SETTINGCHANGE, WNDPROC,
};

/// `DWMWA_USE_IMMERSIVE_DARK_MODE` from Windows 10 20H1 (build 19041) on.
const DARK_MODE_ATTR: u32 = 20;
/// The same attribute's number in Windows 10 1809–1909.
const DARK_MODE_ATTR_1809: u32 = 19;

const FOLLOW_SYSTEM: u8 = 0;
const LIGHT: u8 = 1;
const DARK: u8 = 2;

/// The wrapped window, its previous window procedure and the wanted theme.
static WINDOW: AtomicIsize = AtomicIsize::new(0);
static PREVIOUS: AtomicIsize = AtomicIsize::new(0);
static WANTED: AtomicU8 = AtomicU8::new(FOLLOW_SYSTEM);

/// Keep the title bar of `hwnd` (Text³'s main window) dark
/// (`Some(true)`), light (`Some(false)`) or following the system (`None`)
/// from now on. Cheap; call it when the theme changes. Only the first
/// window passed is wrapped.
pub fn keep_title_bar_theme(hwnd: isize, dark: Option<bool>) {
    let wanted = match dark {
        None => FOLLOW_SYSTEM,
        Some(false) => LIGHT,
        Some(true) => DARK,
    };
    WANTED.store(wanted, Ordering::Relaxed);
    if hwnd == 0 {
        return;
    }
    if WINDOW
        .compare_exchange(0, hwnd, Ordering::AcqRel, Ordering::Acquire)
        .is_ok()
    {
        // PREVIOUS is set before the new procedure can run: both happen on
        // the window's thread, which is the caller's (the UI thread), and
        // no message is dispatched in between.
        let proc: extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT = window_proc;
        // SAFETY: `hwnd` is the live top-level window owned by this thread
        // (the caller got it from the window library); GWLP_WNDPROC
        // replaces its procedure with `window_proc`, which hands every
        // message on to the previous one returned here.
        #[allow(unsafe_code)]
        let previous =
            unsafe { SetWindowLongPtrW(hwnd as HWND, GWLP_WNDPROC, proc as usize as isize) };
        PREVIOUS.store(previous, Ordering::Release);
    }
    if WINDOW.load(Ordering::Acquire) == hwnd
        && let Some(dark) = dark
    {
        set_dark(hwnd as HWND, dark);
    }
}

/// Set the title bar dark or light and redraw it.
fn set_dark(hwnd: HWND, dark: bool) {
    let value: i32 = i32::from(dark);
    let size = std::mem::size_of::<i32>() as u32;
    // SAFETY: the attribute takes a BOOL (`i32`) read from `value`, whose
    // size is passed; the window is alive while its procedure runs.
    #[allow(unsafe_code)]
    unsafe {
        if DwmSetWindowAttribute(hwnd, DARK_MODE_ATTR, (&raw const value).cast(), size) < 0 {
            DwmSetWindowAttribute(hwnd, DARK_MODE_ATTR_1809, (&raw const value).cast(), size);
        }
        // Windows repaints the caption buttons only when the activation
        // state changes; repeat the current one (as egui-winit does).
        if GetForegroundWindow() == hwnd {
            SendMessageW(hwnd, WM_NCACTIVATE, 0, 0);
            SendMessageW(hwnd, WM_NCACTIVATE, 1, 0);
        } else {
            SendMessageW(hwnd, WM_NCACTIVATE, 0, 0);
        }
    }
}

extern "system" fn window_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let previous = PREVIOUS.load(Ordering::Acquire);
    // SAFETY: `previous` is the procedure this window had before (or 0,
    // which CallWindowProcW treats as none); a WNDPROC is a nullable
    // function pointer of the same size as `isize`.
    #[allow(unsafe_code)]
    let result = unsafe {
        let previous: WNDPROC = std::mem::transmute::<isize, WNDPROC>(previous);
        CallWindowProcW(previous, hwnd, msg, wp, lp)
    };
    if msg == WM_SETTINGCHANGE {
        match WANTED.load(Ordering::Relaxed) {
            LIGHT => set_dark(hwnd, false),
            DARK => set_dark(hwnd, true),
            _ => {}
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows_sys::Win32::Graphics::Dwm::DwmGetWindowAttribute;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DestroyWindow, WS_OVERLAPPEDWINDOW,
    };

    fn dark_attr(hwnd: HWND) -> Option<i32> {
        let mut v: i32 = -1;
        // SAFETY: writes one BOOL into `v`, whose size is passed.
        #[allow(unsafe_code)]
        let hr = unsafe { DwmGetWindowAttribute(hwnd, DARK_MODE_ATTR, (&raw mut v).cast(), 4) };
        (hr >= 0).then_some(v)
    }

    /// The regression for #341: something resets the attribute (winit on
    /// WM_SETTINGCHANGE) and the chosen theme comes back.
    #[test]
    fn chosen_theme_survives_a_setting_change() {
        let class: Vec<u16> = "STATIC\0".encode_utf16().collect();
        // SAFETY: creates a hidden top-level window of a system class on
        // this thread; it is destroyed at the end of the test.
        #[allow(unsafe_code)]
        let hwnd = unsafe {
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
        keep_title_bar_theme(hwnd as isize, Some(true));
        if dark_attr(hwnd).is_none() {
            // No DWM (e.g. a service session without composition).
            eprintln!("title bar test skipped: DWM attribute not readable");
            return;
        }
        assert_eq!(dark_attr(hwnd), Some(1));
        set_dark_raw(hwnd, 0);
        assert_eq!(dark_attr(hwnd), Some(0));
        // SAFETY: a plain message to our own window.
        #[allow(unsafe_code)]
        unsafe {
            SendMessageW(hwnd, WM_SETTINGCHANGE, 0, 0)
        };
        assert_eq!(dark_attr(hwnd), Some(1));
        // "Match system" leaves the attribute to the window library.
        keep_title_bar_theme(hwnd as isize, None);
        set_dark_raw(hwnd, 0);
        // SAFETY: as above.
        #[allow(unsafe_code)]
        unsafe {
            SendMessageW(hwnd, WM_SETTINGCHANGE, 0, 0)
        };
        assert_eq!(dark_attr(hwnd), Some(0));
        // SAFETY: the window was created above on this thread.
        #[allow(unsafe_code)]
        unsafe {
            DestroyWindow(hwnd)
        };
    }

    fn set_dark_raw(hwnd: HWND, v: i32) {
        // SAFETY: reads one BOOL from `v`, whose size is passed.
        #[allow(unsafe_code)]
        unsafe {
            DwmSetWindowAttribute(hwnd, DARK_MODE_ATTR, (&raw const v).cast(), 4)
        };
    }
}
