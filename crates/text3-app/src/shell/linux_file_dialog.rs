//! Linux file choosers: the window they belong to, and on-demand
//! availability, after a chooser returned no path.

use super::*;
use raw_window_handle::{HasDisplayHandle, HasWindowHandle};
use std::sync::{Arc, Weak};

/// A window a file dialog can belong to.
pub(super) trait Window: HasWindowHandle + HasDisplayHandle {}
impl<T: HasWindowHandle + HasDisplayHandle> Window for T {}

/// The dialogs' window, not kept alive by this: eframe closes it.
pub(super) type Parent = Weak<dyn Window>;

pub(super) fn parent<W: Window + 'static>(window: &Arc<W>) -> Parent {
    let weak: Weak<W> = Arc::downgrade(window);
    weak
}

/// Cancel is silent when either chooser works. A portal frontend can own its
/// bus name without offering FileChooser; rfd returns `None` in both cases.
fn missing_chooser(frontend: bool, file_chooser: bool, zenity: bool) -> bool {
    !zenity && !(frontend && file_chooser)
}

pub(super) struct DialogProbe {
    receive: std::sync::mpsc::Receiver<bool>,
    /// A later action's status has priority over this delayed result.
    status_before: Option<(String, bool)>,
}

fn zenity_available() -> bool {
    std::env::var_os("PATH").is_some_and(|paths| zenity_on_path(&paths))
}

fn zenity_on_path(paths: &std::ffi::OsStr) -> bool {
    use std::os::unix::fs::PermissionsExt;

    std::env::split_paths(paths).any(|dir| {
        std::fs::metadata(dir.join("zenity"))
            .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
    })
}

fn portal_available() -> (bool, bool) {
    let Ok(bus) = zbus::blocking::Connection::session() else {
        return (false, false);
    };
    let Ok(proxy) = zbus::blocking::fdo::DBusProxy::new(&bus) else {
        return (false, false);
    };
    let Ok(name) = zbus::names::BusName::try_from("org.freedesktop.portal.Desktop") else {
        return (false, false);
    };
    if !proxy.name_has_owner(name).unwrap_or(false) {
        return (false, false);
    }
    // The frontend only exposes this property when a FileChooser backend is
    // available. Read it instead of treating ownership as chooser support.
    let Ok(chooser) = zbus::blocking::Proxy::new(
        &bus,
        "org.freedesktop.portal.Desktop",
        "/org/freedesktop/portal/desktop",
        "org.freedesktop.portal.FileChooser",
    ) else {
        return (true, false);
    };
    (true, chooser.get_property::<u32>("version").is_ok())
}

impl Shell {
    /// Do this work only after a chooser failed, on a worker: a slow or
    /// unavailable session bus must never hold up the editor window.
    pub(super) fn probe_file_dialog_backend(&mut self) {
        let (send, receive) = std::sync::mpsc::channel();
        let ctx = self.ctx.clone();
        if std::thread::Builder::new()
            .name("text3-file-dialog-check".into())
            .spawn(move || {
                let zenity = zenity_available();
                let (frontend, file_chooser) = if zenity {
                    (false, false)
                } else {
                    portal_available()
                };
                if send
                    .send(missing_chooser(frontend, file_chooser, zenity))
                    .is_ok()
                {
                    ctx.request_repaint();
                }
            })
            .is_ok()
        {
            self.file_dialog_probe = Some(DialogProbe {
                receive,
                status_before: self.status.clone(),
            });
        }
    }

    pub(super) fn poll_file_dialog_probe(&mut self) {
        let Some(probe) = &self.file_dialog_probe else {
            return;
        };
        let missing = match probe.receive.try_recv() {
            Ok(missing) => missing,
            Err(std::sync::mpsc::TryRecvError::Empty) => return,
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.file_dialog_probe = None;
                return;
            }
        };
        let status_before = probe.status_before.clone();
        self.file_dialog_probe = None;
        if missing && self.status == status_before {
            self.status = Some((self.t("error-file-dialog-unavailable", &[]), true));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chooser_failure_and_cancel_are_distinct_without_a_desktop() {
        assert!(missing_chooser(false, false, false));
        assert!(
            missing_chooser(true, false, false),
            "frontend without FileChooser"
        );
        assert!(!missing_chooser(true, true, false), "portal Cancel");
        assert!(!missing_chooser(false, false, true), "zenity Cancel");
    }

    /// A window that only counts how often its handle was asked for.
    struct Asked(std::sync::atomic::AtomicUsize);

    impl HasWindowHandle for Asked {
        fn window_handle(
            &self,
        ) -> Result<raw_window_handle::WindowHandle<'_>, raw_window_handle::HandleError> {
            self.0.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            Err(raw_window_handle::HandleError::NotSupported)
        }
    }

    impl HasDisplayHandle for Asked {
        fn display_handle(
            &self,
        ) -> Result<raw_window_handle::DisplayHandle<'_>, raw_window_handle::HandleError> {
            Err(raw_window_handle::HandleError::NotSupported)
        }
    }

    /// #1238: a file dialog is given the editor's window, and a window
    /// that is gone is not touched.
    #[test]
    fn file_dialogs_belong_to_the_window() {
        let mut shell = Shell::new(
            Workspace::new(None),
            Localizer::new(&["en-US"]).unwrap(),
            Vec::new(),
            0,
            None,
            Settings::default(),
            None,
        );
        let window = Arc::new(Asked(0.into()));
        shell.file_dialog_parent = Some(parent(&window));
        assert_eq!(shell.native_dialog(|_| Some(1)), Some(1));
        assert_eq!(window.0.load(std::sync::atomic::Ordering::Relaxed), 1);
        drop(window);
        assert_eq!(shell.native_dialog(|_| Some(2)), Some(2));
    }

    #[test]
    fn zenity_needs_an_executable_on_path() {
        use std::os::unix::fs::PermissionsExt;

        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("zenity");
        std::fs::write(&path, b"").unwrap();
        let paths = dir.path().as_os_str();
        assert!(!zenity_on_path(paths));
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        assert!(zenity_on_path(paths));
    }

    #[test]
    fn delayed_probe_reports_failure_without_overwriting_newer_status() {
        let mut shell = Shell::new(
            Workspace::new(None),
            Localizer::new(&["en-US"]).unwrap(),
            Vec::new(),
            0,
            None,
            Settings::default(),
            None,
        );
        let send_result = |shell: &mut Shell, missing| {
            let (send, receive) = std::sync::mpsc::channel();
            shell.file_dialog_probe = Some(DialogProbe {
                receive,
                status_before: shell.status.clone(),
            });
            send.send(missing).unwrap();
        };

        send_result(&mut shell, false);
        shell.poll_file_dialog_probe();
        assert!(shell.status.is_none(), "Cancel is silent");

        send_result(&mut shell, true);
        shell.poll_file_dialog_probe();
        assert_eq!(
            shell.status,
            Some((shell.t("error-file-dialog-unavailable", &[]), true))
        );

        shell.status = None;
        send_result(&mut shell, true);
        shell.status = Some(("Saved elsewhere".into(), false));
        shell.poll_file_dialog_probe();
        assert_eq!(shell.status, Some(("Saved elsewhere".into(), false)));
    }
}
