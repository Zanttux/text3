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
//! winit has handled `WM_SETTINGCHANGE`, puts the chosen theme back when
//! winit changed it and the user chose Light or Dark. "Match system" is
//! left to winit, which then follows the system as before. Nothing runs
//! per frame.
//!
//! The state is global: one wrapped window per process (Text³'s main
//! window). Only 64-bit Windows: `SetWindowLongPtrW` does not exist on
//! 32-bit Windows, which Text³ does not ship for.
//!
//! Hook order: AccessKit's adapter wraps the same procedure before us and,
//! when dropped before the window is destroyed (at exit), puts back the
//! procedure it saw, which drops our hook too; harmless at that point.

use std::sync::atomic::{AtomicIsize, AtomicU8, Ordering};

use windows_sys::Win32::Foundation::{GetLastError, HWND, LPARAM, LRESULT, SetLastError, WPARAM};
use windows_sys::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DwmSetWindowAttribute};
use windows_sys::Win32::UI::Controls::SetWindowTheme;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallWindowProcW, GWLP_WNDPROC, GetForegroundWindow, GetWindowLongPtrW, SendMessageW,
    SetWindowLongPtrW, WM_NCACTIVATE, WM_NCDESTROY, WM_SETTINGCHANGE, WNDPROC,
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
/// from now on. Cheap; call it when the theme changes.
///
/// Must be called on the thread that created `hwnd` (the UI thread), with
/// a live top-level window. Only the first window passed is wrapped, until
/// it is destroyed.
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
            return;
        }
        PREVIOUS.store(previous, Ordering::Release);
    }
    if WINDOW.load(Ordering::Acquire) == hwnd {
        ensure(hwnd as HWND);
    }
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

/// Put the wanted theme back if it is Light or Dark and the title bar
/// shows the other one. Does nothing (in particular, no activation
/// messages to the window) when it already matches.
fn ensure(hwnd: HWND) {
    let dark = match WANTED.load(Ordering::Relaxed) {
        LIGHT => false,
        DARK => true,
        _ => return,
    };
    if dark_attr(hwnd) == Some(dark) {
        return;
    }
    set_dark(hwnd, dark);
}

/// Set the title bar dark or light and redraw it, as winit and egui-winit
/// do (theme of the window's controls, DWM attribute, caption refresh).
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
    // procedure runs or its owner thread calls in.
    #[allow(unsafe_code)]
    unsafe {
        SetWindowTheme(hwnd, theme.as_ptr(), std::ptr::null());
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
        WINDOW.store(0, Ordering::Release);
        PREVIOUS.store(0, Ordering::Release);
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
        ensure(hwnd);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DestroyWindow, RegisterClassW, WNDCLASSW,
        WS_OVERLAPPEDWINDOW,
    };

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

    /// Stands in for winit: sets the title bar to the system's mode on
    /// WM_SETTINGCHANGE, the way winit does.
    extern "system" fn like_winit(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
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

    fn setting_change(hwnd: HWND) {
        // SAFETY: a plain message to our own window on this thread.
        #[allow(unsafe_code)]
        unsafe {
            SendMessageW(hwnd, WM_SETTINGCHANGE, 0, 0)
        };
    }

    /// The regression for #341: the window's own procedure (winit) resets
    /// the title bar on WM_SETTINGCHANGE, and the chosen theme comes back
    /// after it. The only test touching the module's global state.
    #[test]
    fn chosen_theme_survives_a_setting_change() {
        let class: Vec<u16> = "Text3TitleBarTest\0".encode_utf16().collect();
        let wc = WNDCLASSW {
            style: 0,
            lpfnWndProc: Some(like_winit),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: std::ptr::null_mut(),
            hIcon: std::ptr::null_mut(),
            hCursor: std::ptr::null_mut(),
            hbrBackground: std::ptr::null_mut(),
            lpszMenuName: std::ptr::null(),
            lpszClassName: class.as_ptr(),
        };
        // SAFETY: registers a class whose name and procedure outlive the
        // window, then creates a hidden top-level window of it on this
        // thread; it is destroyed below before any assertion.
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

        keep_title_bar_theme(hwnd as isize, Some(true));
        let start = dark_attr(hwnd);
        setting_change(hwnd);
        let dark_after_change = dark_attr(hwnd);
        // "Match system" leaves the title bar to the window's procedure.
        keep_title_bar_theme(hwnd as isize, None);
        setting_change(hwnd);
        let system_after_change = dark_attr(hwnd);
        keep_title_bar_theme(hwnd as isize, Some(false));
        SYSTEM_DARK.store(true, Ordering::Relaxed);
        setting_change(hwnd);
        let light_after_change = dark_attr(hwnd);
        // SAFETY: the window was created above on this thread.
        #[allow(unsafe_code)]
        unsafe {
            DestroyWindow(hwnd)
        };
        let unwrapped = WINDOW.load(Ordering::Acquire) == 0;

        assert!(unwrapped, "the window is forgotten when destroyed");
        // No DWM attribute at all would be a session without composition;
        // every supported Windows has it, so this fails rather than skips.
        assert_eq!(start, Some(true));
        assert_eq!(dark_after_change, Some(true));
        assert_eq!(system_after_change, Some(false));
        assert_eq!(light_after_change, Some(false));
    }
}
