//! Wayland: a handle for the Text³ window that GTK's dialogs, on GTK's
//! own Wayland connection, are made children of (xdg-foreign, #637).
//!
//! The window library's toplevel is exported once, on its connection
//! (a backend and queue of our own, so its event loop is not disturbed).
//! The export is never destroyed: dropping our backend only frees its
//! proxies on the client side (`wl_proxy_destroy`, no request is sent),
//! so the compositor keeps the export and the handle stays valid for
//! every later dialog, and nothing is sent on that connection after the
//! first export (a dialog can still be open when Text³ quits). GTK 3 imports with xdg-foreign v1 only (3.24.41),
//! so v1 is what is exported: where the compositor offers only v2
//! (KWin), GTK 3 could not import the handle, and nothing is exported.

use std::ffi::CString;
use std::sync::Mutex;

use wayland_backend::sys::client::{Backend, ObjectId};
use wayland_client::protocol::wl_registry::{self, WlRegistry};
use wayland_client::protocol::wl_surface::WlSurface;
use wayland_client::{Connection, Dispatch, Proxy, QueueHandle};
use wayland_protocols::xdg::foreign::zv1::client::zxdg_exported_v1::{self, ZxdgExportedV1};
use wayland_protocols::xdg::foreign::zv1::client::zxdg_exporter_v1::ZxdgExporterV1;

/// What the registry and the export said.
#[derive(Debug, Default)]
struct State {
    /// The v1 exporter's global name.
    exporter: Option<u32>,
    handle: Option<String>,
}

impl Dispatch<WlRegistry, ()> for State {
    fn event(
        state: &mut Self,
        _: &WlRegistry,
        event: wl_registry::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let wl_registry::Event::Global {
            name, interface, ..
        } = event
            && interface == "zxdg_exporter_v1"
        {
            state.exporter = Some(name);
        }
    }
}

impl Dispatch<ZxdgExporterV1, ()> for State {
    fn event(
        _: &mut Self,
        _: &ZxdgExporterV1,
        _: <ZxdgExporterV1 as Proxy>::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<ZxdgExportedV1, ()> for State {
    fn event(
        state: &mut Self,
        _: &ZxdgExportedV1,
        event: zxdg_exported_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let zxdg_exported_v1::Event::Handle { handle } = event {
            state.handle = Some(handle);
        }
    }
}

/// The surface exported and its handle (or `None`: no xdg-foreign).
static EXPORTED: Mutex<Option<(usize, Option<CString>)>> = Mutex::new(None);

/// Whether `surface` has been exported already (or found not to be
/// exportable). False while an export is running.
pub(super) fn exported(surface: usize) -> bool {
    EXPORTED
        .try_lock()
        .is_ok_and(|e| e.as_ref().is_some_and(|(s, _)| *s == surface))
}

/// The exported handle of the toplevel `surface` (a `wl_surface *`) on
/// the connection `display` (a `wl_display *`), exported at the first
/// call for that surface; `None` when the compositor has no xdg-foreign
/// v1.
///
/// # Safety
/// `display` and `surface` are the window library's live `wl_display`
/// and its window's `wl_surface`, which has the `xdg_toplevel` role; both
/// outlive this call.
#[allow(unsafe_code)]
pub(super) unsafe fn handle(display: usize, surface: usize) -> Option<CString> {
    let mut exported = EXPORTED.lock().ok()?;
    if let Some((s, h)) = &*exported
        && *s == surface
    {
        return h.clone();
    }
    if display == 0 || surface == 0 {
        return None;
    }
    // SAFETY: as documented on this function.
    let h = unsafe { export(display, surface) };
    *exported = Some((surface, h.clone()));
    h
}

/// Exports `surface` (see [`handle`]).
///
/// # Safety
/// As for [`handle`]; neither pointer is null.
#[allow(unsafe_code)]
unsafe fn export(display: usize, surface: usize) -> Option<CString> {
    // SAFETY: the window library's live display: a foreign display is
    // never closed by the backend made from it. The surface pointer is
    // that connection's live wl_surface proxy.
    let (conn, surface) = unsafe {
        let conn = Connection::from_backend(Backend::from_foreign_display(display as *mut _));
        let id = ObjectId::from_ptr(WlSurface::interface(), surface as *mut _).ok()?;
        let surface = WlSurface::from_id(&conn, id).ok()?;
        (conn, surface)
    };
    let mut queue = conn.new_event_queue();
    let qh = queue.handle();
    let mut state = State::default();
    let registry = conn.display().get_registry(&qh, ());
    queue.roundtrip(&mut state).ok()?;
    if let Some(name) = state.exporter {
        let exporter = registry.bind::<ZxdgExporterV1, (), State>(name, 1, &qh, ());
        let _exported = exporter.export(&surface, &qh, ());
        queue.roundtrip(&mut state).ok()?;
        exporter.destroy();
    }
    let _ = conn.flush();
    // Dropping the connection, queue and proxies here frees them on the
    // client side only: no destroy request is sent for the export, which
    // stays (see the module's documentation).
    state.handle.and_then(|h| CString::new(h).ok())
}

#[cfg(test)]
mod tests {
    use wayland_client::protocol::wl_compositor::WlCompositor;
    use wayland_client::protocol::wl_registry::{self, WlRegistry};
    use wayland_client::protocol::wl_surface::WlSurface;
    use wayland_client::{Connection, Dispatch, Proxy, QueueHandle};
    use wayland_protocols::xdg::shell::client::xdg_surface::{self, XdgSurface};
    use wayland_protocols::xdg::shell::client::xdg_toplevel::XdgToplevel;
    use wayland_protocols::xdg::shell::client::xdg_wm_base::{self, XdgWmBase};

    #[derive(Default)]
    struct Window {
        compositor: Option<WlCompositor>,
        shell: Option<XdgWmBase>,
        foreign: bool,
    }

    impl Dispatch<WlRegistry, ()> for Window {
        fn event(
            state: &mut Self,
            registry: &WlRegistry,
            event: wl_registry::Event,
            _: &(),
            _: &Connection,
            qh: &QueueHandle<Self>,
        ) {
            if let wl_registry::Event::Global {
                name, interface, ..
            } = event
            {
                match interface.as_str() {
                    "wl_compositor" => state.compositor = Some(registry.bind(name, 4, qh, ())),
                    "xdg_wm_base" => state.shell = Some(registry.bind(name, 1, qh, ())),
                    "zxdg_exporter_v1" => state.foreign = true,
                    _ => {}
                }
            }
        }
    }

    impl Dispatch<XdgWmBase, ()> for Window {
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

    impl Dispatch<XdgSurface, ()> for Window {
        fn event(
            _: &mut Self,
            surface: &XdgSurface,
            event: xdg_surface::Event,
            _: &(),
            _: &Connection,
            _: &QueueHandle<Self>,
        ) {
            if let xdg_surface::Event::Configure { serial } = event {
                surface.ack_configure(serial);
            }
        }
    }

    wayland_client::delegate_noop!(Window: ignore WlCompositor);
    wayland_client::delegate_noop!(Window: ignore WlSurface);
    wayland_client::delegate_noop!(Window: ignore XdgToplevel);

    /// A toplevel of another connection (as the window library's) gets
    /// a handle where the compositor has xdg-foreign, the same one for
    /// later dialogs, and none (nothing sent, no error) where it has not.
    /// Needs a Wayland compositor (`WAYLAND_DISPLAY`); skipped without,
    /// unless `TEXT3_REQUIRE_WAYLAND=1` (CI). `TEXT3_REQUIRE_XDG_FOREIGN=1`
    /// also fails it on a compositor without xdg-foreign v1.
    #[test]
    fn the_window_is_exported_once() {
        let require = |name: &str| std::env::var_os(name).is_some_and(|v| v == "1");
        let Ok(conn) = Connection::connect_to_env() else {
            assert!(
                !require("TEXT3_REQUIRE_WAYLAND"),
                "no Wayland compositor (TEXT3_REQUIRE_WAYLAND=1)"
            );
            println!("no Wayland compositor; skipped");
            return;
        };
        let mut queue = conn.new_event_queue();
        let qh = queue.handle();
        let mut w = Window::default();
        conn.display().get_registry(&qh, ());
        queue.roundtrip(&mut w).unwrap();
        let (Some(compositor), Some(shell)) = (w.compositor.clone(), w.shell.clone()) else {
            panic!("the compositor has no wl_compositor or xdg_wm_base");
        };
        let surface = compositor.create_surface(&qh, ());
        let xdg = shell.get_xdg_surface(&surface, &qh, ());
        let _toplevel = xdg.get_toplevel(&qh, ());
        surface.commit();
        queue.roundtrip(&mut w).unwrap();
        let display = conn.backend().display_ptr() as usize;
        let ptr = surface.id().as_ptr() as usize;
        assert!(!super::exported(ptr));
        // SAFETY: this connection's live display and toplevel surface.
        #[allow(unsafe_code)]
        let first = unsafe { super::handle(display, ptr) };
        assert!(super::exported(ptr), "not exported again for later dialogs");
        assert!(
            w.foreign || !require("TEXT3_REQUIRE_XDG_FOREIGN"),
            "no xdg-foreign v1 (TEXT3_REQUIRE_XDG_FOREIGN=1)"
        );
        if w.foreign {
            let h = first.expect("a handle from a compositor with xdg-foreign");
            assert!(!h.as_bytes().is_empty());
            // SAFETY: as above.
            #[allow(unsafe_code)]
            let again = unsafe { super::handle(display, ptr) };
            assert_eq!(again.as_ref(), Some(&h), "exported once, then reused");
        } else {
            assert!(first.is_none(), "no xdg-foreign, no handle");
        }
        // The connection is still usable: no protocol error.
        queue.roundtrip(&mut w).expect("no protocol error");
        println!(
            "xdg-foreign: {}",
            if w.foreign { "exported" } else { "none" }
        );
    }
}
