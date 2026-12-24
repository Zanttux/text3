//! Windows: let the window library build its keyboard-layout tables while
//! the OpenGL driver loads, not when the first frame is shown (#554).
//!
//! winit 0.30 builds a table of the keyboard layout (every key in every
//! modifier state, a few thousand `ToUnicodeEx` and `MapVirtualKeyExW`
//! calls) the first time it needs it: on the window's first
//! `WM_SETFOCUS`, which comes while eframe shows the window with its
//! first frame. In the Windows VM that is 10 ms of the 20 ms the first
//! show takes, on the main thread, after the window is painted.
//!
//! Earlier, the main thread has nothing to do: glutin has created the
//! window and waits for the OpenGL driver, which loads on its own thread
//! (`gl_warm`). [`warm_keyboard_layout`] puts a thread-local CBT hook on
//! the main thread; when glutin creates its helper window
//! (`WglDummy Window`, just after the main window and just before it asks
//! for a pixel format), the hook removes itself and, if winit's window ("Window
//! Class") is still hidden and without focus, sends it a `WM_KILLFOCUS`.
//! winit answers that with the table and with key releases for any keys
//! held down at that moment (winit's `keyboard.rs`, `WM_KILLFOCUS`), which
//! egui ignores for keys it never saw pressed. The window has not had
//! focus, so focus does not change and no focus event is sent.
//!
//! The two class names belong to glutin 0.32 and winit 0.30 (a test reads
//! Cargo.lock and fails on other versions, to have this re-checked). If
//! either changes, the hook finds nothing and the table is built on the
//! first focus as before; the `keys_table` start-up mark then is missing.
//!
//! The hook handle and the mark function are process-wide statics: one
//! warm-up at a time per process (Text³ starts one window).

use std::ffi::c_void;
use std::sync::Mutex;
use std::sync::atomic::{AtomicPtr, Ordering};

use windows_sys::Win32::Foundation::{BOOL, HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::Threading::GetCurrentThreadId;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetFocus;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CBT_CREATEWNDW, CallNextHookEx, EnumThreadWindows, GetClassNameW, HCBT_CREATEWND,
    IsWindowVisible, SendMessageW, SetWindowsHookExW, UnhookWindowsHookEx, WH_CBT, WM_KILLFOCUS,
};

/// The class of glutin's helper window (glutin 0.32, `api/wgl`).
const HELPER_CLASS: &str = "WglDummy Window";
/// The class of winit's windows (winit 0.30's default).
const WINDOW_CLASS: &str = "Window Class";

static HOOK: AtomicPtr<c_void> = AtomicPtr::new(std::ptr::null_mut());
/// Called with `"main_window"` when glutin turns from the window it made to
/// its helper window, and `"keys_table"` once winit has built its table.
static NOTE: Mutex<Option<fn(&'static str)>> = Mutex::new(None);

/// While this lives, the calling thread's next glutin helper window makes
/// winit build its keyboard-layout table (see the module notes). Call on
/// the main thread just before eframe starts; [`KeyboardWarm::done`] once
/// the app is being built (dropping it does the same).
#[derive(Debug)]
#[must_use = "the hook is removed when this is dropped"]
pub struct KeyboardWarm(());

impl KeyboardWarm {
    /// Remove the hook if it has not fired.
    pub fn done(self) {}
}

impl Drop for KeyboardWarm {
    fn drop(&mut self) {
        unhook();
    }
}

/// Install the hook on the calling thread (see [`KeyboardWarm`]).
/// For the start-up timings `note` is called on this thread with
/// `"main_window"` when the hook fires (the window exists, OpenGL is next)
/// and with `"keys_table"` once the table is built.
pub fn warm_keyboard_layout(note: fn(&'static str)) -> KeyboardWarm {
    unhook();
    *NOTE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(note);
    // SAFETY: a thread-local hook (thread id of this thread, no module)
    // whose procedure is the `extern "system"` function below; removed by
    // `unhook`. A null handle (failure) is stored as such and ignored.
    #[allow(unsafe_code)]
    let hook = unsafe {
        SetWindowsHookExW(
            WH_CBT,
            Some(on_cbt),
            std::ptr::null_mut(),
            GetCurrentThreadId(),
        )
    };
    HOOK.store(hook, Ordering::SeqCst);
    KeyboardWarm(())
}

fn unhook() {
    let hook = HOOK.swap(std::ptr::null_mut(), Ordering::SeqCst);
    if !hook.is_null() {
        // SAFETY: `hook` came from SetWindowsHookExW and is removed once
        // (the swap above leaves null behind).
        #[allow(unsafe_code)]
        unsafe {
            UnhookWindowsHookEx(hook)
        };
    }
}

/// The CBT hook: on glutin's helper window, warm winit's table once.
#[allow(unsafe_code)]
unsafe extern "system" fn on_cbt(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HCBT_CREATEWND as i32 && lparam != 0 {
        // SAFETY: for HCBT_CREATEWND, `lparam` points to a CBT_CREATEWNDW
        // whose `lpcs` is the CREATESTRUCTW of the window being created,
        // both valid for this call.
        let class = unsafe {
            let create = &*(lparam as *const CBT_CREATEWNDW);
            create.lpcs.as_ref().map(|cs| cs.lpszClass)
        };
        // SAFETY: a class name pointer from the CREATESTRUCTW (or an atom,
        // which `wide_equals` does not read).
        if class.is_some_and(|c| unsafe { wide_equals(c, HELPER_CLASS) }) {
            unhook();
            let note = *NOTE
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            if let Some(note) = note {
                note("main_window");
            }
            if let Some(window) = thread_window(WINDOW_CLASS)
                // SAFETY: plain queries about a window of this thread.
                && unsafe { IsWindowVisible(window) == 0 && GetFocus() != window }
            {
                // SAFETY: a window of this thread, so the call runs its
                // window procedure here and now; WM_KILLFOCUS with no
                // window getting focus.
                unsafe { SendMessageW(window, WM_KILLFOCUS, 0, 0) };
                if let Some(note) = note {
                    note("keys_table");
                }
            }
        }
    }
    // SAFETY: passes the event on unchanged (the handle is ignored).
    unsafe { CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam) }
}

/// Whether the NUL-terminated UTF-16 string at `p` is `s`. A class atom
/// (a "pointer" below 0x10000) is never equal.
///
/// # Safety
/// `p` is an atom or points to a NUL-terminated UTF-16 string.
#[allow(unsafe_code)]
unsafe fn wide_equals(p: *const u16, s: &str) -> bool {
    if (p as usize) < 0x1_0000 {
        return false;
    }
    let mut i = 0;
    for unit in s.encode_utf16() {
        // SAFETY: every index read is at most the string's terminator:
        // a NUL before the end of `s` returns first.
        let c = unsafe { *p.add(i) };
        if c != unit {
            return false;
        }
        i += 1;
    }
    // SAFETY: as above, the terminator's index.
    unsafe { *p.add(i) == 0 }
}

/// The first top-level window of the calling thread with class `class`.
fn thread_window(class: &str) -> Option<HWND> {
    struct Find<'a> {
        class: &'a str,
        found: HWND,
    }
    #[allow(unsafe_code)]
    unsafe extern "system" fn each(hwnd: HWND, data: LPARAM) -> BOOL {
        // SAFETY: `data` is the address of the `Find` below, alive and
        // used only through this pointer until EnumThreadWindows returns.
        let find = unsafe { &mut *(data as *mut Find<'_>) };
        let mut name = [0u16; 64];
        // SAFETY: writes at most 64 units into `name`.
        let len = unsafe { GetClassNameW(hwnd, name.as_mut_ptr(), name.len() as i32) };
        let name = &name[..len.max(0) as usize];
        if name.iter().copied().eq(find.class.encode_utf16()) {
            find.found = hwnd;
            return 0;
        }
        1
    }
    let mut find = Find {
        class,
        found: std::ptr::null_mut(),
    };
    // SAFETY: `each` only uses `data` as the `Find` above, which outlives
    // the call.
    #[allow(unsafe_code)]
    unsafe {
        EnumThreadWindows(GetCurrentThreadId(), Some(each), (&raw mut find) as LPARAM)
    };
    (!find.found.is_null()).then_some(find.found)
}

#[cfg(test)]
#[allow(unsafe_code)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicU32;
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DestroyWindow, RegisterClassExW, UnregisterClassW,
        WNDCLASSEXW, WS_OVERLAPPEDWINDOW, WS_POPUP,
    };

    /// The hook and its mark are process-wide: one test at a time.
    static SERIAL: Mutex<()> = Mutex::new(());

    #[test]
    fn class_names_compare_whole() {
        let name: Vec<u16> = "WglDummy Window\0".encode_utf16().collect();
        let longer: Vec<u16> = "WglDummy Window 2\0".encode_utf16().collect();
        let shorter: Vec<u16> = "WglDummy\0".encode_utf16().collect();
        // SAFETY: NUL-terminated strings above, or an atom.
        unsafe {
            assert!(wide_equals(name.as_ptr(), HELPER_CLASS));
            assert!(!wide_equals(longer.as_ptr(), HELPER_CLASS));
            assert!(!wide_equals(shorter.as_ptr(), HELPER_CLASS));
            assert!(!wide_equals(0xC001 as *const u16, HELPER_CLASS));
        }
    }

    /// Installs and removes the hook on this thread; a thread without
    /// windows has nothing to find.
    #[test]
    fn hook_comes_and_goes() {
        let _serial = SERIAL
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let warm = warm_keyboard_layout(|_| {});
        assert!(!HOOK.load(Ordering::SeqCst).is_null());
        assert!(thread_window(WINDOW_CLASS).is_none());
        warm.done();
        assert!(HOOK.load(Ordering::SeqCst).is_null());
    }

    static KILLFOCUS: AtomicU32 = AtomicU32::new(0);
    static MARKS: AtomicU32 = AtomicU32::new(0);

    unsafe extern "system" fn counting(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
        if msg == WM_KILLFOCUS {
            KILLFOCUS.fetch_add(1, Ordering::SeqCst);
        }
        // SAFETY: the default procedure for this thread's own window.
        unsafe { DefWindowProcW(h, msg, w, l) }
    }

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(Some(0)).collect()
    }

    /// Registers `class` with `proc` and creates a hidden window of it.
    fn window(class: &[u16], style: u32) -> HWND {
        // SAFETY: registers a class of this module (repeats fail and are
        // ignored) and creates a hidden top-level window of it, destroyed
        // by the caller; the strings outlive the calls.
        unsafe {
            let module = GetModuleHandleW(std::ptr::null());
            let mut wc: WNDCLASSEXW = std::mem::zeroed();
            wc.cbSize = size_of::<WNDCLASSEXW>() as u32;
            wc.lpfnWndProc = Some(counting);
            wc.hInstance = module;
            wc.lpszClassName = class.as_ptr();
            RegisterClassExW(&wc);
            CreateWindowExW(
                0,
                class.as_ptr(),
                class.as_ptr(),
                style,
                0,
                0,
                100,
                100,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                module,
                std::ptr::null(),
            )
        }
    }

    /// glutin's helper window makes the hook send one `WM_KILLFOCUS` to the
    /// hidden winit window, note the mark once and remove itself; a second
    /// helper window does nothing.
    #[test]
    fn helper_window_warms_the_hidden_winit_window_once() {
        let _serial = SERIAL
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let main_class = wide(WINDOW_CLASS);
        let helper_class = wide(HELPER_CLASS);
        let main = window(&main_class, WS_OVERLAPPEDWINDOW);
        assert!(!main.is_null());
        KILLFOCUS.store(0, Ordering::SeqCst);
        MARKS.store(0, Ordering::SeqCst);
        let warm = warm_keyboard_layout(|name| {
            let before = MARKS.fetch_add(1, Ordering::SeqCst);
            assert_eq!(
                Some(&name),
                ["main_window", "keys_table"].get(before as usize)
            );
        });
        let helper = window(&helper_class, WS_POPUP);
        assert!(!helper.is_null());
        assert_eq!(KILLFOCUS.load(Ordering::SeqCst), 1);
        assert_eq!(MARKS.load(Ordering::SeqCst), 2);
        assert!(HOOK.load(Ordering::SeqCst).is_null());
        let again = window(&helper_class, WS_POPUP);
        assert_eq!(KILLFOCUS.load(Ordering::SeqCst), 1);
        warm.done();
        // SAFETY: windows and classes made above, by this thread.
        unsafe {
            DestroyWindow(again);
            DestroyWindow(helper);
            DestroyWindow(main);
            let module = GetModuleHandleW(std::ptr::null());
            UnregisterClassW(helper_class.as_ptr(), module);
            UnregisterClassW(main_class.as_ptr(), module);
        }
    }
}
