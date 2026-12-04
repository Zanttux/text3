//! Windows: the window's title bar, taskbar and Alt+Tab icons come from
//! the program's own icon (resource 1, packaging/windows/text3.rc) at the
//! sizes the window's DPI asks for (#529).
//!
//! Without this the window library sets only the small icon and eframe
//! makes both from a 256 px PNG shrunk at the primary monitor's scale at
//! start, so the title bar showed the large bust scaled down instead of
//! the .ico's images drawn for small sizes (#321, #528). Loading the .ico
//! from the executable also spares the PNG decoding, resizing and
//! re-encoding at start.
//!
//! [`use_program_icons`] loads the small and big icon for the window's DPI
//! (`LoadImageW` takes the .ico image nearest the size asked for) and sends
//! them with `WM_SETICON`, big first: Windows makes a missing small icon
//! from the big one. The title bar's window procedure (title_bar.rs) calls
//! [`dpi_changed`] when the window moves to a monitor of another scale and
//! [`forget`] when it is destroyed; nothing runs per frame. `WM_SETICON`
//! does not take the icons over, so ours are destroyed when replaced.
//!
//! The sizes ([`icon_sizes`]) are plain arithmetic, tested on every
//! platform; the rest is 64-bit Windows only, like the title bar module.

/// 100 % scale.
const BASE_DPI: u32 = 96;
/// Small (title bar) and big (Alt+Tab, taskbar) icon sizes at 100 %.
const SMALL_AT_100: u32 = 16;
const BIG_AT_100: u32 = 32;

/// The small and big icon sizes in pixels at `dpi` (96 is 100 %): the
/// sizes the system reports for that DPI (`small` and `big`, from
/// `GetSystemMetricsForDpi`, 0 when it reported none), else the 100 %
/// sizes scaled and rounded. An unknown DPI (0) counts as 100 %; DPIs
/// beyond the 50 % to 500 % Windows offers count as the nearest of those.
pub(crate) fn icon_sizes(dpi: u32, small: i32, big: i32) -> (i32, i32) {
    let dpi = if dpi == 0 {
        BASE_DPI
    } else {
        dpi.clamp(BASE_DPI / 2, BASE_DPI * 5)
    };
    let scaled = |base: u32| ((base * dpi + BASE_DPI / 2) / BASE_DPI) as i32;
    (
        if small > 0 {
            small
        } else {
            scaled(SMALL_AT_100)
        },
        if big > 0 { big } else { scaled(BIG_AT_100) },
    )
}

#[cfg(all(windows, target_pointer_width = "64"))]
pub(crate) use imp::{dpi_changed, forget};
#[cfg(all(windows, target_pointer_width = "64"))]
pub use imp::{program_icon_embedded, use_program_icons};

#[cfg(all(windows, target_pointer_width = "64"))]
mod imp {
    use std::sync::Mutex;

    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::System::LibraryLoader::{FindResourceW, GetModuleHandleW};
    use windows_sys::Win32::UI::HiDpi::{GetDpiForWindow, GetSystemMetricsForDpi};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        DestroyIcon, HICON, ICON_BIG, ICON_SMALL, IMAGE_ICON, LR_DEFAULTCOLOR, LoadImageW,
        RT_GROUP_ICON, SM_CXICON, SM_CXSMICON, SendMessageW, WM_SETICON,
    };

    /// `MAKEINTRESOURCEW(1)`: the icon's id in packaging/windows/text3.rc.
    const ICON_ID: windows_sys::core::PCWSTR = std::ptr::without_provenance(1);

    /// The icons we set on a window (handles as integers, to keep them in
    /// a static): destroyed when replaced or when the window is gone.
    struct Icons {
        hwnd: isize,
        small: isize,
        big: isize,
    }
    static ICONS: Mutex<Option<Icons>> = Mutex::new(None);

    /// The executable carries the program icon (resource 1). False for a
    /// build without it (cross-built from another OS), which keeps the
    /// window library's PNG icon instead.
    pub fn program_icon_embedded() -> bool {
        // SAFETY: GetModuleHandleW(null) returns this process's own
        // executable module, which is never released; FindResourceW only
        // reads its resource table. ICON_ID and RT_GROUP_ICON are integer
        // resource ids passed as pointers, as the API defines them.
        #[allow(unsafe_code)]
        unsafe {
            let module = GetModuleHandleW(std::ptr::null());
            !module.is_null() && !FindResourceW(module, ICON_ID, RT_GROUP_ICON).is_null()
        }
    }

    /// Give `hwnd` (Text³'s main window) the program's icons at the sizes
    /// for its DPI; kept at the right sizes from then on while the title
    /// bar's window procedure is installed ([`crate::keep_title_bar_theme`]).
    /// False when the executable has no icon or loading it failed: the
    /// window keeps the icon it had. Must be called on the thread that
    /// created `hwnd`.
    pub fn use_program_icons(hwnd: isize) -> bool {
        if hwnd == 0 {
            return false;
        }
        // SAFETY: a plain query; 0 for a handle that is not a window.
        #[allow(unsafe_code)]
        let dpi = unsafe { GetDpiForWindow(hwnd as HWND) };
        set(hwnd as HWND, dpi)
    }

    /// The window moved to a monitor of `dpi` (`WM_DPICHANGED`): load the
    /// icons again for it, if they are ours.
    pub(crate) fn dpi_changed(hwnd: HWND, dpi: u32) {
        let ours = ICONS
            .lock()
            .is_ok_and(|i| i.as_ref().is_some_and(|i| i.hwnd == hwnd as isize));
        if ours {
            set(hwnd, dpi);
        }
    }

    /// `hwnd` is destroyed (`WM_NCDESTROY`, after its own procedure saw
    /// it): destroy our icons it used.
    pub(crate) fn forget(hwnd: HWND) {
        let Ok(mut icons) = ICONS.lock() else {
            return;
        };
        if icons.as_ref().is_some_and(|i| i.hwnd == hwnd as isize) {
            let old = icons.take();
            drop(icons);
            if let Some(old) = old {
                destroy(old.small);
                destroy(old.big);
            }
        }
    }

    fn set(hwnd: HWND, dpi: u32) -> bool {
        // SAFETY: plain queries; 0 when the index or DPI is not supported.
        #[allow(unsafe_code)]
        let (small, big) = unsafe {
            (
                GetSystemMetricsForDpi(SM_CXSMICON, dpi),
                GetSystemMetricsForDpi(SM_CXICON, dpi),
            )
        };
        let (small, big) = super::icon_sizes(dpi, small, big);
        let (small, big) = (load(small), load(big));
        if small == 0 || big == 0 {
            destroy(small);
            destroy(big);
            return false;
        }
        // SAFETY: `hwnd` is a live window of this thread (the caller's
        // contract, or its own procedure is running); WM_SETICON takes an
        // icon handle, which stays valid until we destroy it below or in
        // `forget`, after it has been replaced or the window is gone.
        #[allow(unsafe_code)]
        unsafe {
            SendMessageW(hwnd, WM_SETICON, ICON_BIG as usize, big);
            SendMessageW(hwnd, WM_SETICON, ICON_SMALL as usize, small);
        }
        let old = ICONS.lock().ok().and_then(|mut i| {
            i.replace(Icons {
                hwnd: hwnd as isize,
                small,
                big,
            })
        });
        // Another window's icons (not expected: one window per process)
        // may still be shown by it; they are left alone.
        if let Some(old) = old.filter(|o| o.hwnd == hwnd as isize) {
            destroy(old.small);
            destroy(old.big);
        }
        true
    }

    /// The program icon at `size` pixels square, or 0.
    fn load(size: i32) -> isize {
        // SAFETY: as in `program_icon_embedded`; LoadImageW creates a new
        // icon (no LR_SHARED), which we own and destroy, or returns null.
        #[allow(unsafe_code)]
        let icon = unsafe {
            LoadImageW(
                GetModuleHandleW(std::ptr::null()),
                ICON_ID,
                IMAGE_ICON,
                size,
                size,
                LR_DEFAULTCOLOR,
            )
        };
        icon as isize
    }

    fn destroy(icon: isize) {
        if icon != 0 {
            // SAFETY: `icon` came from LoadImageW without LR_SHARED and is
            // no longer set on any window.
            #[allow(unsafe_code)]
            unsafe {
                DestroyIcon(icon as HICON)
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::icon_sizes;

    /// #529: the system's sizes win; without them the 100 % sizes are
    /// scaled for the DPI (125 % gives a 20 px title bar icon).
    #[test]
    fn sizes_per_dpi() {
        assert_eq!(icon_sizes(96, 16, 32), (16, 32));
        assert_eq!(icon_sizes(144, 24, 48), (24, 48));
        assert_eq!(icon_sizes(96, 0, 0), (16, 32));
        assert_eq!(icon_sizes(120, 0, 0), (20, 40));
        assert_eq!(icon_sizes(144, 0, 0), (24, 48));
        assert_eq!(icon_sizes(168, 0, 0), (28, 56));
        assert_eq!(icon_sizes(192, 0, 0), (32, 64));
        assert_eq!(icon_sizes(144, 0, 50), (24, 50));
        // Unknown and out-of-range DPIs.
        assert_eq!(icon_sizes(0, 0, 0), (16, 32));
        assert_eq!(icon_sizes(10, 0, 0), (8, 16));
        assert_eq!(icon_sizes(u32::MAX, 0, 0), (80, 160));
    }

    /// #529: what Windows reports at 100 %, 125 %, 150 % and 200 %, as the
    /// window will ask for them.
    #[cfg(windows)]
    #[test]
    fn system_sizes_per_dpi() {
        use windows_sys::Win32::UI::HiDpi::GetSystemMetricsForDpi;
        use windows_sys::Win32::UI::WindowsAndMessaging::{SM_CXICON, SM_CXSMICON};
        for (dpi, want) in [
            (96, (16, 32)),
            (120, (20, 40)),
            (144, (24, 48)),
            (192, (32, 64)),
        ] {
            // SAFETY: plain queries.
            #[allow(unsafe_code)]
            let (small, big) = unsafe {
                (
                    GetSystemMetricsForDpi(SM_CXSMICON, dpi),
                    GetSystemMetricsForDpi(SM_CXICON, dpi),
                )
            };
            assert_eq!(icon_sizes(dpi, small, big), want, "{dpi} DPI");
        }
    }

    /// The test program has no icon resource: Text³ built without it
    /// keeps the PNG icon.
    #[cfg(all(windows, target_pointer_width = "64"))]
    #[test]
    fn test_program_has_no_icon() {
        assert!(!super::program_icon_embedded());
        assert!(!super::use_program_icons(0));
    }
}
