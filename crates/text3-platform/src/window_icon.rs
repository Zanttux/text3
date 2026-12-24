//! Windows: the window's title bar, taskbar and Alt+Tab icons come from
//! the program's own icon (resource 1, packaging/windows/text3.rc) at the
//! sizes the window's DPI asks for (#529).
//!
//! Before, eframe made both icons once at start from a 256 px PNG shrunk
//! to the primary monitor's sizes and kept them after scale changes, so
//! the title bar showed the large bust scaled down instead of the .ico's
//! images drawn for small sizes (#321, #528). Loading the .ico from the
//! executable also spares the PNG decoding, resizing and re-encoding at
//! start.
//!
//! Windows 11 draws a window's big icon, scaled, on its taskbar button
//! (24 px at 100 %) and in its Alt+Tab header; with no big icon it shows
//! a generic one on the taskbar (checked on the Windows 11 VM, #585). So
//! the big icon is made at the taskbar button's size rather than
//! `SM_CXICON` (32 px at 100 %): the taskbar then shows the .ico's frame
//! drawn for its size (face at 24, head at 36, bust at 48 px) instead of
//! the 32 px head, 48 px bust or 64 px bust scaled down.
//! This is a deliberate trade-off: the classic icon-only Alt+Tab
//! (`AltTabSettings=1`) stretches the 24 or 36 px big icon up to
//! `SM_CXICON`. That view is rare on Windows 11; the taskbar is not.
//! Do not "fix" it back to `SM_CXICON`.
//!
//! [`use_program_icons`] loads the small and big icon for the window's DPI
//! and sends them with `WM_SETICON`, big first: Windows makes a missing
//! small icon from the big one. `LoadIconWithScaleDown` (comctl32 6)
//! takes the .ico image of that size or scales the next larger one down
//! with good filtering. text3.exe gets comctl32 6 from its manifest
//! (packaging/windows/text3.exe.manifest, #533); the comctl32 a process
//! gets without one lacks the function (Windows 11 26H2, 2026-12-04). So
//! it is looked up at run time, and where it is missing (a build without
//! the resources, e.g. cross-built from another OS) `LoadImageW` takes
//! the image nearest the size instead. The
//! title bar's window procedure (`title_bar.rs`) calls [`dpi_changed`] when
//! the window moves to a monitor of another scale and [`forget`] when it
//! is destroyed; nothing runs per frame. Without that procedure (wrapping
//! failed) the icons keep their first sizes.
//!
//! `WM_SETICON` does not take the icons over, so ours are destroyed when
//! replaced ([`swap`]) or when the window is gone ([`take_for`]). At exit
//! AccessKit's adapter may put back the procedure it saw before the window
//! is destroyed, so [`forget`] never runs: Windows frees the icons with
//! the process.
//!
//! The sizes ([`icon_sizes`]) and the bookkeeping ([`swap`], [`take_for`])
//! are plain code, tested on every platform; the rest is 64-bit Windows
//! only, like the title bar module.

/// 100 % scale.
const BASE_DPI: u32 = 96;
/// Small (title bar) icon size at 100 %.
const SMALL_AT_100: u32 = 16;
/// Big (taskbar, Alt+Tab) icon size at 100 %: the taskbar button's image
/// size, which Windows has no metric for (#585).
const BIG_AT_100: u32 = 24;

/// The small and big icon sizes in pixels at `dpi` (96 is 100 %): the
/// small size the system reports for that DPI (`small`, from
/// `GetSystemMetricsForDpi`, 0 when it reported none), else the 100 %
/// size scaled and rounded; the big size is always the taskbar's, scaled.
/// An unknown DPI (0) counts as 100 %; DPIs beyond the 50 % to 500 %
/// Windows offers count as the nearest of those.
pub(crate) fn icon_sizes(dpi: u32, small: i32) -> (i32, i32) {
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
        scaled(BIG_AT_100),
    )
}

/// The icons we set on a window (handles as integers, so they can live in
/// a static).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Icons {
    pub(crate) hwnd: isize,
    pub(crate) small: isize,
    pub(crate) big: isize,
}

/// Put `new` in `slot`; returns the (small, big) icons to destroy: those
/// it replaces on the same window. Another window's icons (not expected:
/// one window per process) may still be shown by it, so they are left
/// alone (not destroyed) rather than risk destroying icons in use.
pub(crate) fn swap(slot: &mut Option<Icons>, new: Icons) -> Option<(isize, isize)> {
    slot.replace(new)
        .filter(|old| old.hwnd == new.hwnd)
        .map(|old| (old.small, old.big))
}

/// `hwnd` is gone: empty `slot` if it holds that window's icons and return
/// them to destroy; another window's stay.
pub(crate) fn take_for(slot: &mut Option<Icons>, hwnd: isize) -> Option<(isize, isize)> {
    if slot.is_some_and(|i| i.hwnd == hwnd) {
        slot.take().map(|old| (old.small, old.big))
    } else {
        None
    }
}

#[cfg(all(windows, target_pointer_width = "64"))]
pub(crate) use imp::{dpi_changed, forget};
#[cfg(all(windows, target_pointer_width = "64"))]
pub use imp::{program_icon_embedded, use_program_icons};

#[cfg(all(windows, target_pointer_width = "64"))]
mod imp {
    use std::sync::{Mutex, OnceLock};

    use windows_sys::Win32::Foundation::{HINSTANCE, HWND};
    use windows_sys::Win32::System::LibraryLoader::{
        FindResourceW, GetModuleHandleW, GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32,
        LoadLibraryExW,
    };
    use windows_sys::Win32::UI::HiDpi::{GetDpiForWindow, GetSystemMetricsForDpi};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        DestroyIcon, HICON, ICON_BIG, ICON_SMALL, IMAGE_ICON, LR_DEFAULTCOLOR, LoadImageW,
        RT_GROUP_ICON, SM_CXSMICON, SendMessageW, WM_SETICON,
    };
    use windows_sys::core::{HRESULT, PCWSTR};

    use super::Icons;

    /// `MAKEINTRESOURCEW(1)`: the icon's id in packaging/windows/text3.rc.
    const ICON_ID: PCWSTR = std::ptr::without_provenance(1);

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
            .is_ok_and(|i| i.is_some_and(|i| i.hwnd == hwnd as isize));
        if ours {
            set(hwnd, dpi);
        }
    }

    /// `hwnd` is destroyed (`WM_NCDESTROY`, after its own procedure saw
    /// it): destroy our icons it used.
    pub(crate) fn forget(hwnd: HWND) {
        let old = ICONS
            .lock()
            .ok()
            .and_then(|mut i| super::take_for(&mut i, hwnd as isize));
        if let Some((small, big)) = old {
            destroy(small);
            destroy(big);
        }
    }

    fn set(hwnd: HWND, dpi: u32) -> bool {
        // SAFETY: a plain query; 0 when the index or DPI is not supported.
        #[allow(unsafe_code)]
        let small = unsafe { GetSystemMetricsForDpi(SM_CXSMICON, dpi) };
        let (small, big) = super::icon_sizes(dpi, small);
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
        let new = Icons {
            hwnd: hwnd as isize,
            small,
            big,
        };
        let old = ICONS.lock().ok().and_then(|mut i| super::swap(&mut i, new));
        if let Some((small, big)) = old {
            destroy(small);
            destroy(big);
        }
        true
    }

    type ScaleDown = unsafe extern "system" fn(HINSTANCE, PCWSTR, i32, i32, *mut HICON) -> HRESULT;

    /// `LoadIconWithScaleDown` from the system's comctl32.dll, if it has
    /// it. Looked up at run time rather than imported: an import missing
    /// from the comctl32 a process gets without a common controls 6
    /// manifest (a build without text3.rc's resources, this crate's test
    /// programs) would stop the program from starting. With the manifest
    /// the loader's side-by-side redirection hands out comctl32 6.
    fn scale_down() -> Option<ScaleDown> {
        static FN: OnceLock<Option<ScaleDown>> = OnceLock::new();
        *FN.get_or_init(|| {
            let name: Vec<u16> = "comctl32.dll".encode_utf16().chain([0]).collect();
            // SAFETY: `name` is a NUL-terminated UTF-16 string; the library
            // is loaded from System32, or from WinSxS through the
            // manifest's redirection, and never freed, so the function
            // pointer stays valid. GetProcAddress takes a NUL-terminated
            // ANSI name and returns null when the export is missing. The
            // transmute turns the returned (nullable) pointer into the
            // documented signature of LoadIconWithScaleDown.
            #[allow(unsafe_code)]
            unsafe {
                let module = LoadLibraryExW(
                    name.as_ptr(),
                    std::ptr::null_mut(),
                    LOAD_LIBRARY_SEARCH_SYSTEM32,
                );
                if module.is_null() {
                    return None;
                }
                GetProcAddress(module, c"LoadIconWithScaleDown".as_ptr().cast()).map(|f| {
                    std::mem::transmute::<unsafe extern "system" fn() -> isize, ScaleDown>(f)
                })
            }
        })
    }

    /// The program icon at `size` pixels square, or 0.
    fn load(size: i32) -> isize {
        // SAFETY: as in `program_icon_embedded`. Both loaders create a new
        // icon (LoadImageW without LR_SHARED), which we own and destroy, or
        // fail: LoadIconWithScaleDown with an error HRESULT, leaving
        // `icon` null, LoadImageW with null.
        #[allow(unsafe_code)]
        unsafe {
            let module = GetModuleHandleW(std::ptr::null());
            if let Some(scale_down) = scale_down() {
                let mut icon: HICON = std::ptr::null_mut();
                if scale_down(module, ICON_ID, size, size, &mut icon) >= 0 && !icon.is_null() {
                    return icon as isize;
                }
            }
            LoadImageW(module, ICON_ID, IMAGE_ICON, size, size, LR_DEFAULTCOLOR) as isize
        }
    }

    fn destroy(icon: isize) {
        if icon != 0 {
            // SAFETY: `icon` is ours (see `load`) and no longer set on any
            // window.
            #[allow(unsafe_code)]
            unsafe {
                DestroyIcon(icon as HICON)
            };
        }
    }

    /// Whether the system's comctl32 has `LoadIconWithScaleDown` (tests).
    #[cfg(test)]
    pub(crate) fn has_scale_down() -> bool {
        scale_down().is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::{Icons, icon_sizes, swap, take_for};

    /// #529: the system's small size wins; without it the 100 % size is
    /// scaled for the DPI (125 % gives a 20 px title bar icon). #585: the
    /// big icon has the taskbar button's size, 24 px at 100 %, so the
    /// taskbar shows the .ico's frame drawn for it (24, 36 and 48 px at
    /// 100, 150 and 200 %) rather than the 32, 48 or 64 px one scaled down.
    #[test]
    fn sizes_per_dpi() {
        assert_eq!(icon_sizes(96, 16), (16, 24));
        assert_eq!(icon_sizes(144, 24), (24, 36));
        assert_eq!(icon_sizes(96, 0), (16, 24));
        assert_eq!(icon_sizes(120, 0), (20, 30));
        assert_eq!(icon_sizes(144, 0), (24, 36));
        assert_eq!(icon_sizes(168, 0), (28, 42));
        assert_eq!(icon_sizes(192, 0), (32, 48));
        assert_eq!(icon_sizes(144, 30), (30, 36));
        // Unknown and out-of-range DPIs.
        assert_eq!(icon_sizes(0, 0), (16, 24));
        assert_eq!(icon_sizes(10, 0), (8, 12));
        assert_eq!(icon_sizes(u32::MAX, 0), (80, 120));
    }

    fn icons(hwnd: isize, small: isize, big: isize) -> Icons {
        Icons { hwnd, small, big }
    }

    /// #529: new icons for the same window hand back the old ones to
    /// destroy; the first set hands back nothing.
    #[test]
    fn swap_on_the_same_window_returns_the_old_icons() {
        let mut slot = None;
        assert_eq!(swap(&mut slot, icons(1, 10, 11)), None);
        assert_eq!(swap(&mut slot, icons(1, 20, 21)), Some((10, 11)));
        assert_eq!(slot, Some(icons(1, 20, 21)));
    }

    /// #529: another window's icons are never handed back to destroy.
    #[test]
    fn swap_leaves_another_windows_icons() {
        let mut slot = Some(icons(1, 10, 11));
        assert_eq!(swap(&mut slot, icons(2, 20, 21)), None);
        assert_eq!(slot, Some(icons(2, 20, 21)));
    }

    /// #529: only the destroyed window's icons are taken.
    #[test]
    fn take_only_for_the_matching_window() {
        let mut slot = Some(icons(1, 10, 11));
        assert_eq!(take_for(&mut slot, 2), None);
        assert_eq!(slot, Some(icons(1, 10, 11)));
        assert_eq!(take_for(&mut slot, 1), Some((10, 11)));
        assert_eq!(slot, None);
        assert_eq!(take_for(&mut slot, 1), None);
    }

    /// #529, #585: what the window asks for at 100 %, 125 %, 150 % and
    /// 200 %, with the small size Windows reports; every big size is one
    /// the .ico has (scripts/make-icons.py `ICO_SIZES`).
    #[cfg(windows)]
    #[test]
    fn system_sizes_per_dpi() {
        use windows_sys::Win32::UI::HiDpi::GetSystemMetricsForDpi;
        use windows_sys::Win32::UI::WindowsAndMessaging::SM_CXSMICON;
        for (dpi, want) in [
            (96, (16, 24)),
            (120, (20, 30)),
            (144, (24, 36)),
            (192, (32, 48)),
        ] {
            // SAFETY: a plain query.
            #[allow(unsafe_code)]
            let small = unsafe { GetSystemMetricsForDpi(SM_CXSMICON, dpi) };
            assert_eq!(icon_sizes(dpi, small), want, "{dpi} DPI");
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

    /// #529: looking up `LoadIconWithScaleDown` is safe whether or not the
    /// comctl32 this process gets has it. A process without a common
    /// controls 6 manifest (this test program; text3.exe has one, #533)
    /// gets one without it on Windows 11 26H2; the icons then load
    /// through `LoadImageW`.
    #[cfg(all(windows, target_pointer_width = "64"))]
    #[test]
    fn scale_down_lookup_is_safe() {
        let found = super::imp::has_scale_down();
        eprintln!("LoadIconWithScaleDown found: {found}");
        assert_eq!(super::imp::has_scale_down(), found);
    }
}
