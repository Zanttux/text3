//! Linux and other X11/Wayland systems: hide the main window at once in
//! `on_exit` (#616), before an exit that may wait for writes, as
//! `ShowWindow(SW_HIDE)` and `orderOut:` do on Windows and macOS (#604).
//! No frame is drawn any more there, so the window library cannot do it:
//!
//! - X11: an UnmapWindow request (what winit's `set_visible(false)`
//!   sends), through the XCB connection under winit's Xlib display. XCB,
//!   not Xlib: if the X server is already gone (the session is ending),
//!   Xlib's default I/O error handler would end the process with exit(1)
//!   before the unsaved text is written; XCB only marks the connection
//!   as failed, and nothing is sent then.
//! - Wayland: a null buffer attached to the window's surface and
//!   committed, which unmaps an `xdg_toplevel`; winit has no way to hide
//!   a Wayland window at all.
//!
//! The libraries are only looked up if the window library already loaded
//! them (`RTLD_NOLOAD`): nothing is loaded, and without them nothing is
//! done.

use std::ffi::{CStr, c_int, c_ulong, c_void};

use crate::WindowKind;

/// `wl_surface.attach` and `wl_surface.commit` (wayland.xml).
const WL_SURFACE_ATTACH: u32 = 1;
const WL_SURFACE_COMMIT: u32 = 6;

pub(crate) fn hide(window: WindowKind) {
    match window {
        WindowKind::Xlib { display, window } if display != 0 && window != 0 => {
            unmap_x11(display, window);
        }
        WindowKind::Wayland { display, surface } if display != 0 && surface != 0 => {
            unmap_wayland(display, surface);
        }
        _ => {}
    }
}

/// A shared library the process has already loaded, closed when dropped.
struct Loaded(*mut c_void);

impl Loaded {
    fn get(name: &CStr) -> Option<Self> {
        // SAFETY: `dlopen` takes a NUL-terminated name; with RTLD_NOLOAD it
        // only returns (and counts one more reference to) a library that
        // is already loaded, so no library code runs.
        #[allow(unsafe_code)]
        let handle = unsafe { libc::dlopen(name.as_ptr(), libc::RTLD_NOW | libc::RTLD_NOLOAD) };
        (!handle.is_null()).then(|| Self(handle))
    }

    /// The address of `symbol`, or `None`.
    fn symbol(&self, symbol: &CStr) -> Option<*mut c_void> {
        // SAFETY: a handle from `dlopen` and a NUL-terminated name.
        #[allow(unsafe_code)]
        let address = unsafe { libc::dlsym(self.0, symbol.as_ptr()) };
        (!address.is_null()).then_some(address)
    }
}

impl Drop for Loaded {
    fn drop(&mut self) {
        // SAFETY: gives back the reference `dlopen` took (never null, see
        // `get`); the library stays loaded for the window library.
        #[allow(unsafe_code)]
        unsafe {
            libc::dlclose(self.0);
        }
    }
}

fn unmap_x11(display: usize, window: c_ulong) {
    type GetXcbConnection = unsafe extern "C" fn(*mut c_void) -> *mut c_void;
    type HasError = unsafe extern "C" fn(*mut c_void) -> c_int;
    // Returns an `xcb_void_cookie_t`, a struct of one `unsigned int`.
    type UnmapWindow = unsafe extern "C" fn(*mut c_void, u32) -> u32;
    type Flush = unsafe extern "C" fn(*mut c_void) -> c_int;
    let Ok(window) = u32::try_from(window) else {
        return;
    };
    let (Some(x11_xcb), Some(xcb)) = (Loaded::get(c"libX11-xcb.so.1"), Loaded::get(c"libxcb.so.1"))
    else {
        return;
    };
    let (Some(connection), Some(has_error), Some(unmap), Some(flush)) = (
        x11_xcb.symbol(c"XGetXCBConnection"),
        xcb.symbol(c"xcb_connection_has_error"),
        xcb.symbol(c"xcb_unmap_window"),
        xcb.symbol(c"xcb_flush"),
    ) else {
        return;
    };
    // SAFETY: the symbols are libX11-xcb's and libxcb's functions with
    // these signatures. `display` is the window library's open Xlib
    // Display, alive while its window is (the caller's contract, see
    // `hide_window`); `XGetXCBConnection` only reads the connection it
    // wraps. XCB requests are thread-safe and never call Xlib's error
    // handlers; a failed connection is left alone, and a wrong window id
    // only makes the server send an error event.
    #[allow(unsafe_code)]
    unsafe {
        let connection: GetXcbConnection = std::mem::transmute(connection);
        let has_error: HasError = std::mem::transmute(has_error);
        let unmap: UnmapWindow = std::mem::transmute(unmap);
        let flush: Flush = std::mem::transmute(flush);
        let connection = connection(display as *mut c_void);
        if connection.is_null() || has_error(connection) != 0 {
            return;
        }
        unmap(connection, window);
        flush(connection);
    }
}

fn unmap_wayland(display: usize, surface: usize) {
    type WlProxyMarshal = unsafe extern "C" fn(*mut c_void, u32, ...);
    type WlDisplayFlush = unsafe extern "C" fn(*mut c_void) -> c_int;
    let Some(wayland) = Loaded::get(c"libwayland-client.so.0") else {
        return;
    };
    let (Some(marshal), Some(flush)) = (
        wayland.symbol(c"wl_proxy_marshal"),
        wayland.symbol(c"wl_display_flush"),
    ) else {
        return;
    };
    // SAFETY: the symbols are libwayland-client's functions with these
    // signatures (`wl_proxy_marshal` is variadic: `wl_surface.attach`
    // takes a nullable buffer object and two ints, `commit` nothing).
    // `surface` is the window's live wl_surface proxy and `display` its
    // connection, both alive while the window is (the caller's contract,
    // see `hide_window`); libwayland locks the connection for each
    // request and only reports a lost connection, never exits.
    #[allow(unsafe_code)]
    unsafe {
        let marshal: WlProxyMarshal = std::mem::transmute(marshal);
        let flush: WlDisplayFlush = std::mem::transmute(flush);
        let surface = surface as *mut c_void;
        let (x, y): (c_int, c_int) = (0, 0);
        marshal(
            surface,
            WL_SURFACE_ATTACH,
            std::ptr::null_mut::<c_void>(),
            x,
            y,
        );
        marshal(surface, WL_SURFACE_COMMIT);
        flush(display as *mut c_void);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::{c_char, c_long};
    use std::time::{Duration, Instant};

    /// No window, or a library this process never loaded: nothing is
    /// called.
    #[test]
    fn unknown_or_unloaded_does_nothing() {
        hide(WindowKind::Unknown);
        hide(WindowKind::Xlib {
            display: 0,
            window: 1,
        });
        hide(WindowKind::Wayland {
            display: 0,
            surface: 0,
        });
        assert!(Loaded::get(c"libtext3-not-a-library.so.0").is_none());
    }

    /// Xlib's `XSetWindowAttributes`.
    #[repr(C)]
    #[derive(Default)]
    struct SetWindowAttributes {
        background_pixmap: c_ulong,
        background_pixel: c_ulong,
        border_pixmap: c_ulong,
        border_pixel: c_ulong,
        bit_gravity: c_int,
        win_gravity: c_int,
        backing_store: c_int,
        backing_planes: c_ulong,
        backing_pixel: c_ulong,
        save_under: c_int,
        event_mask: c_long,
        do_not_propagate_mask: c_long,
        override_redirect: c_int,
        colormap: c_ulong,
        cursor: c_ulong,
    }

    /// Under an X server (`DISPLAY`, e.g. `xvfb-run`): a mapped window is
    /// unmapped by `hide`, which loads nothing itself. Skipped without a
    /// server or the libraries, unless `TEXT3_REQUIRE_X11` is set (CI).
    #[test]
    fn x11_window_is_unmapped() {
        type OpenDisplay = unsafe extern "C" fn(*const c_char) -> *mut c_void;
        type DefaultRoot = unsafe extern "C" fn(*mut c_void) -> c_ulong;
        type CreateSimple = unsafe extern "C" fn(
            *mut c_void,
            c_ulong,
            c_int,
            c_int,
            u32,
            u32,
            u32,
            c_ulong,
            c_ulong,
        ) -> c_ulong;
        type ChangeAttributes =
            unsafe extern "C" fn(*mut c_void, c_ulong, c_ulong, *mut SetWindowAttributes) -> c_int;
        type OnWindow = unsafe extern "C" fn(*mut c_void, c_ulong) -> c_int;
        type Sync = unsafe extern "C" fn(*mut c_void, c_int) -> c_int;
        type CheckEvent = unsafe extern "C" fn(*mut c_void, c_ulong, c_int, *mut c_void) -> c_int;
        type Close = unsafe extern "C" fn(*mut c_void) -> c_int;
        const CW_OVERRIDE_REDIRECT: c_ulong = 1 << 9;
        const CW_EVENT_MASK: c_ulong = 1 << 11;
        const STRUCTURE_NOTIFY_MASK: c_long = 1 << 17;
        const UNMAP_NOTIFY: c_int = 18;
        const MAP_NOTIFY: c_int = 19;

        let required = std::env::var_os("TEXT3_REQUIRE_X11").is_some();
        let skip = |why: &str| {
            assert!(!required, "TEXT3_REQUIRE_X11 is set, but {why}");
            eprintln!("skipped: {why}");
        };
        if std::env::var_os("DISPLAY").is_none() {
            return skip("no DISPLAY");
        }
        // SAFETY: loads libX11 and libX11-xcb for the test (the app has
        // them from the window library); the names are NUL-terminated.
        #[allow(unsafe_code)]
        let (lib, lib_xcb) = unsafe {
            (
                libc::dlopen(c"libX11.so.6".as_ptr(), libc::RTLD_NOW),
                libc::dlopen(c"libX11-xcb.so.1".as_ptr(), libc::RTLD_NOW),
            )
        };
        let (x11, _x11_xcb) = match (lib.is_null(), lib_xcb.is_null()) {
            (false, false) => (Loaded(lib), Loaded(lib_xcb)),
            _ => {
                for l in [lib, lib_xcb].into_iter().filter(|l| !l.is_null()) {
                    drop(Loaded(l));
                }
                return skip("no libX11 or libX11-xcb");
            }
        };
        let sym = |name: &CStr| x11.symbol(name).expect("Xlib function");
        // Waits up to 5 s for an event of `kind` on `window`.
        let wait_for =
            |check: CheckEvent, sync: Sync, display: *mut c_void, window: c_ulong, kind: c_int| {
                let until = Instant::now() + Duration::from_secs(5);
                let mut event = [0 as c_ulong; 24];
                loop {
                    // SAFETY: Xlib's functions on the test's open display; the
                    // buffer is an XEvent's size (24 longs).
                    #[allow(unsafe_code)]
                    let seen = unsafe {
                        sync(display, 0);
                        check(display, window, kind, event.as_mut_ptr().cast()) != 0
                    };
                    if seen || Instant::now() > until {
                        return seen;
                    }
                    std::thread::sleep(Duration::from_millis(10));
                }
            };
        // SAFETY: Xlib's functions with these signatures, on one display
        // this test opens and closes. The window is override-redirect, so
        // a window manager neither delays its mapping nor reparents it.
        #[allow(unsafe_code)]
        unsafe {
            let open: OpenDisplay = std::mem::transmute(sym(c"XOpenDisplay"));
            let root: DefaultRoot = std::mem::transmute(sym(c"XDefaultRootWindow"));
            let create: CreateSimple = std::mem::transmute(sym(c"XCreateSimpleWindow"));
            let change: ChangeAttributes = std::mem::transmute(sym(c"XChangeWindowAttributes"));
            let map: OnWindow = std::mem::transmute(sym(c"XMapWindow"));
            let destroy: OnWindow = std::mem::transmute(sym(c"XDestroyWindow"));
            let sync: Sync = std::mem::transmute(sym(c"XSync"));
            let check: CheckEvent = std::mem::transmute(sym(c"XCheckTypedWindowEvent"));
            let close: Close = std::mem::transmute(sym(c"XCloseDisplay"));

            let display = open(std::ptr::null());
            if display.is_null() {
                return skip("cannot open the display");
            }
            let window = create(display, root(display), 0, 0, 16, 16, 0, 0, 0);
            let mut attributes = SetWindowAttributes {
                override_redirect: 1,
                event_mask: STRUCTURE_NOTIFY_MASK,
                ..SetWindowAttributes::default()
            };
            change(
                display,
                window,
                CW_OVERRIDE_REDIRECT | CW_EVENT_MASK,
                &mut attributes,
            );
            map(display, window);
            assert!(wait_for(check, sync, display, window, MAP_NOTIFY), "mapped");

            hide(WindowKind::Xlib {
                display: display as usize,
                window,
            });
            let unmapped = wait_for(check, sync, display, window, UNMAP_NOTIFY);
            destroy(display, window);
            close(display);
            assert!(unmapped, "hide_window unmapped the window");
        }
    }
}
