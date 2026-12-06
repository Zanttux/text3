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

    /// Wayland (#656): a mapped `xdg_toplevel` is unmapped by
    /// `hide_window`, as the compositor reports it.
    mod wayland {
        use std::os::fd::{FromRawFd, OwnedFd};
        use std::ptr::NonNull;
        use std::time::{Duration, Instant};

        use raw_window_handle::{
            DisplayHandle, RawDisplayHandle, RawWindowHandle, WaylandDisplayHandle,
            WaylandWindowHandle, WindowHandle,
        };
        use wayland_client::protocol::wl_buffer::WlBuffer;
        use wayland_client::protocol::wl_compositor::WlCompositor;
        use wayland_client::protocol::wl_output::WlOutput;
        use wayland_client::protocol::wl_registry::{self, WlRegistry};
        use wayland_client::protocol::wl_shm::{self, WlShm};
        use wayland_client::protocol::wl_shm_pool::WlShmPool;
        use wayland_client::protocol::wl_surface::{self, WlSurface};
        use wayland_client::{Connection, Dispatch, EventQueue, Proxy, QueueHandle};
        use wayland_protocols::xdg::shell::client::xdg_surface::{self, XdgSurface};
        use wayland_protocols::xdg::shell::client::xdg_toplevel::{self, XdgToplevel};
        use wayland_protocols::xdg::shell::client::xdg_wm_base::{self, XdgWmBase};

        use crate::{NativeWindow, hide_window};

        #[derive(Default)]
        struct State {
            compositor: Option<WlCompositor>,
            shm: Option<WlShm>,
            shell: Option<XdgWmBase>,
            outputs: Vec<WlOutput>,
            /// `xdg_surface.configure` events so far.
            configures: usize,
            /// Whether the last `xdg_toplevel.configure` listed the
            /// `activated` state.
            activated: bool,
            /// Outputs the surface is on, as `wl_surface.enter` and
            /// `leave` report them.
            on_outputs: usize,
            left: bool,
        }

        impl Dispatch<WlRegistry, ()> for State {
            fn event(
                state: &mut Self,
                registry: &WlRegistry,
                event: wl_registry::Event,
                _: &(),
                _: &Connection,
                qh: &QueueHandle<Self>,
            ) {
                if let wl_registry::Event::Global {
                    name,
                    interface,
                    version,
                } = event
                {
                    match interface.as_str() {
                        "wl_compositor" => {
                            state.compositor = Some(registry.bind(name, 4, qh, ()));
                        }
                        "wl_shm" => state.shm = Some(registry.bind(name, 1, qh, ())),
                        "xdg_wm_base" => state.shell = Some(registry.bind(name, 1, qh, ())),
                        // wl_surface.enter and leave name only outputs
                        // the client has bound.
                        "wl_output" => {
                            let output = registry.bind(name, version.min(2), qh, ());
                            state.outputs.push(output);
                        }
                        _ => {}
                    }
                }
            }
        }

        impl Dispatch<XdgWmBase, ()> for State {
            fn event(
                _: &mut Self,
                shell: &XdgWmBase,
                event: xdg_wm_base::Event,
                _: &(),
                _: &Connection,
                _: &QueueHandle<Self>,
            ) {
                if let xdg_wm_base::Event::Ping { serial } = event {
                    shell.pong(serial);
                }
            }
        }

        impl Dispatch<XdgSurface, ()> for State {
            fn event(
                state: &mut Self,
                surface: &XdgSurface,
                event: xdg_surface::Event,
                _: &(),
                _: &Connection,
                _: &QueueHandle<Self>,
            ) {
                if let xdg_surface::Event::Configure { serial } = event {
                    surface.ack_configure(serial);
                    state.configures += 1;
                }
            }
        }

        impl Dispatch<WlSurface, ()> for State {
            fn event(
                state: &mut Self,
                _: &WlSurface,
                event: wl_surface::Event,
                _: &(),
                _: &Connection,
                _: &QueueHandle<Self>,
            ) {
                match event {
                    wl_surface::Event::Enter { .. } => state.on_outputs += 1,
                    wl_surface::Event::Leave { .. } => {
                        state.on_outputs = state.on_outputs.saturating_sub(1);
                        state.left = true;
                    }
                    _ => {}
                }
            }
        }

        wayland_client::delegate_noop!(State: ignore WlCompositor);
        wayland_client::delegate_noop!(State: ignore WlShm);
        wayland_client::delegate_noop!(State: ignore WlShmPool);
        wayland_client::delegate_noop!(State: ignore WlBuffer);
        wayland_client::delegate_noop!(State: ignore WlOutput);
        impl Dispatch<XdgToplevel, ()> for State {
            fn event(
                state: &mut Self,
                _: &XdgToplevel,
                event: xdg_toplevel::Event,
                _: &(),
                _: &Connection,
                _: &QueueHandle<Self>,
            ) {
                if let xdg_toplevel::Event::Configure { states, .. } = event {
                    // An array of native-endian u32 state values.
                    state.activated =
                        states.as_chunks::<4>().0.iter().any(|b| {
                            u32::from_ne_bytes(*b) == xdg_toplevel::State::Activated as u32
                        });
                }
            }
        }

        /// Round trips until no `xdg_surface.configure` has come for
        /// `quiet`, for up to 5 s; then later configures (activation,
        /// size) cannot be mistaken for the one an unmap brings.
        fn settle(queue: &mut EventQueue<State>, state: &mut State, quiet: Duration) {
            let until = Instant::now() + Duration::from_secs(5);
            loop {
                let seen = state.configures;
                wait(queue, state, quiet, |s| s.configures != seen);
                if state.configures == seen {
                    return;
                }
                assert!(Instant::now() < until, "configures kept coming for 5 s");
            }
        }

        /// Round trips until `done` holds, for up to `limit` (the
        /// compositor sends `enter` after its next repaint). A protocol
        /// error fails the test.
        fn wait(
            queue: &mut EventQueue<State>,
            state: &mut State,
            limit: Duration,
            done: impl Fn(&State) -> bool,
        ) {
            let until = Instant::now() + limit;
            while !done(state) && Instant::now() < until {
                queue.roundtrip(state).expect("no protocol error");
                std::thread::sleep(Duration::from_millis(10));
            }
        }

        /// A toplevel with a buffer is shown on an output; after
        /// `hide_window` (made as the app makes it, from the borrowed
        /// handles) the compositor reports it unmapped, each in its own
        /// way: weston (13) takes it off its output (`wl_surface.leave`);
        /// mutter (46) sends no `leave`, but answers the next empty
        /// commit, which is the initial commit again for an unmapped
        /// toplevel (xdg-shell: "a newly-unmapped surface ... must
        /// perform the initial commit again"), with a new
        /// `xdg_surface.configure`, whose `xdg_toplevel.configure` no
        /// longer lists `activated`. Before `hide_window` the test waits
        /// until configures stop for 500 ms, and an empty commit on the
        /// mapped toplevel must bring none (the control); without
        /// `hide_window` the test fails on both. The connection
        /// has no protocol error. Needs a Wayland compositor
        /// (`WAYLAND_DISPLAY`); skipped without, unless
        /// `TEXT3_REQUIRE_WAYLAND=1` (CI).
        #[test]
        fn wayland_window_is_unmapped() {
            let required = std::env::var_os("TEXT3_REQUIRE_WAYLAND").is_some_and(|v| v == "1");
            let Ok(conn) = Connection::connect_to_env() else {
                assert!(!required, "no Wayland compositor (TEXT3_REQUIRE_WAYLAND=1)");
                println!("no Wayland compositor; skipped");
                return;
            };
            let mut queue = conn.new_event_queue();
            let qh = queue.handle();
            let mut state = State::default();
            conn.display().get_registry(&qh, ());
            queue.roundtrip(&mut state).unwrap();
            let (Some(compositor), Some(shm), Some(shell)) = (
                state.compositor.clone(),
                state.shm.clone(),
                state.shell.clone(),
            ) else {
                panic!("the compositor has no wl_compositor, wl_shm or xdg_wm_base");
            };
            assert!(!state.outputs.is_empty(), "the compositor has no output");

            let surface = compositor.create_surface(&qh, ());
            let xdg = shell.get_xdg_surface(&surface, &qh, ());
            let toplevel = xdg.get_toplevel(&qh, ());
            toplevel.set_title("text3 #656".into());
            surface.commit();
            let limit = Duration::from_secs(5);
            wait(&mut queue, &mut state, limit, |s| s.configures > 0);
            assert!(state.configures > 0, "the toplevel was configured");

            // A 64 x 64 XRGB buffer (all black) maps the toplevel.
            let (width, height) = (64, 64);
            let size = width * height * 4;
            // SAFETY: memfd_create takes a NUL-terminated name; a valid
            // descriptor is owned from here on, and resized below.
            #[allow(unsafe_code)]
            let fd = unsafe {
                let fd = libc::memfd_create(c"text3-656".as_ptr(), libc::MFD_CLOEXEC);
                assert!(fd >= 0, "memfd_create");
                OwnedFd::from_raw_fd(fd)
            };
            let file = std::fs::File::from(fd);
            file.set_len(size as u64).unwrap();
            let pool = shm.create_pool(std::os::fd::AsFd::as_fd(&file), size, &qh, ());
            let buffer = pool.create_buffer(
                0,
                width,
                height,
                width * 4,
                wl_shm::Format::Xrgb8888,
                &qh,
                (),
            );
            surface.attach(Some(&buffer), 0, 0);
            surface.damage(0, 0, width, height);
            surface.commit();
            wait(&mut queue, &mut state, limit, |s| s.on_outputs > 0);
            assert!(state.on_outputs > 0, "the mapped toplevel is on an output");
            // Later configures for the mapped window (activation, size)
            // arrive now, not after hide_window.
            let quiet = Duration::from_millis(500);
            settle(&mut queue, &mut state, quiet);
            // The control: an empty commit on the mapped toplevel brings
            // no configure (else the check below would prove nothing).
            let before = state.configures;
            surface.commit();
            wait(&mut queue, &mut state, quiet, |s| s.configures > before);
            assert_eq!(
                state.configures, before,
                "an empty commit on a mapped toplevel brought a configure"
            );
            let activated_before = state.activated;

            let display = NonNull::new(conn.backend().display_ptr().cast()).unwrap();
            let surface_ptr = NonNull::new(surface.id().as_ptr().cast()).unwrap();
            // SAFETY: this connection's live display and surface, which
            // outlive the borrowed handles (dropped at the end of the
            // statement).
            #[allow(unsafe_code)]
            let window = unsafe {
                NativeWindow::new(
                    WindowHandle::borrow_raw(RawWindowHandle::Wayland(WaylandWindowHandle::new(
                        surface_ptr,
                    ))),
                    DisplayHandle::borrow_raw(RawDisplayHandle::Wayland(
                        WaylandDisplayHandle::new(display),
                    )),
                )
            };
            hide_window(window);
            surface.commit();
            let unmapped = |s: &State| s.left || s.configures > before;
            wait(&mut queue, &mut state, limit, unmapped);
            assert!(
                unmapped(&state),
                "hide_window unmapped the toplevel (wl_surface.leave or a new initial configure)"
            );
            let (left, configured) = (state.left, state.configures > before);
            if configured {
                assert!(
                    !state.activated,
                    "the configure after hide_window still lists activated"
                );
            }

            toplevel.destroy();
            xdg.destroy();
            surface.destroy();
            buffer.destroy();
            pool.destroy();
            queue.roundtrip(&mut state).expect("no protocol error");
            println!(
                "wayland: unmapped (wl_surface.leave: {left}, new configure: {configured}, \
                 activated before: {activated_before})"
            );
        }
    }
}
