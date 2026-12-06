//! The system's list of recently used documents (#722), so the app
//! icon's menu can reopen them.
//!
//! - macOS: the shared `NSDocumentController`'s recent documents. Text³
//!   is not built on `NSDocument`, but `noteNewRecentDocumentURL:` is
//!   meant for exactly such apps: Launch Services keeps the list, and the
//!   Dock's menu for the app shows it for the types the app declares in
//!   `CFBundleDocumentTypes`. Choosing one sends the usual "open
//!   documents" Apple event, which [`crate::prepare_open_documents`]
//!   already handles. The system honours its own settings: the number of
//!   recent items (System Settings › Desktop & Dock; "None" keeps
//!   nothing) and Clear Menu, since only files opened or saved after it
//!   are added again. In the App Store sandbox the controller keeps its
//!   own security-scoped bookmarks.
//! - Windows: `SHAddToRecentDocs`, which feeds the Recent category of the
//!   app's Jump List (taskbar and Start menu) as well as Explorer's
//!   recent files. Windows lists a file there only for an app registered
//!   to open its type: the installer's "Open with" task and Default apps
//!   (`--register`) declare the ProgID and its extensions, the MSIX its
//!   file type associations; the portable zip sends nothing (portable
//!   mode). The Jump List opens a file with the type's command line
//!   (`text3.exe "%1"`). Windows honours "Show recently opened items in
//!   Start, Jump Lists and File Explorer" and its policies itself. The
//!   shell writes a shortcut per file, so this runs on a helper thread.
//! - Linux and other freedesktop systems: `recently-used.xbel`, written
//!   directly (`xbel.rs`, no GTK) on the same helper thread. GTK's file
//!   chooser, Files (Recent) and other programs that read the list show
//!   the files; GNOME's File History switch, GTK's `settings.ini` and a
//!   list made read-only or linked to `/dev/null` turn it off. GNOME's
//!   dash and Ubuntu's dock have no per-app recent files; KDE Plasma's
//!   task manager lists recent files from its own activity database,
//!   which can import this list (not checked).

use std::path::Path;

/// Add `paths`, in order (the last one ends up most recent), to the
/// system's recently used documents. Call it only for files the user
/// opened or saved, from the main thread (macOS needs it; elsewhere the
/// work goes to a helper thread). Elsewhere it does nothing.
pub fn note(paths: &[impl AsRef<Path>]) {
    #[cfg(target_os = "macos")]
    macos::note(paths);
    #[cfg(any(windows, all(unix, not(target_os = "macos"))))]
    in_background(
        paths
            .iter()
            .map(|p| p.as_ref().to_owned())
            .filter(|p| p.is_absolute())
            .collect(),
        #[cfg(windows)]
        windows::note,
        #[cfg(all(unix, not(target_os = "macos")))]
        crate::xbel::note,
    );
    #[cfg(not(any(unix, windows)))]
    let _ = paths;
}

/// Run `work` with `paths` on the one helper thread, started at the
/// first call, so the batches keep their order.
#[cfg(any(windows, all(unix, not(target_os = "macos"))))]
fn in_background(paths: Vec<std::path::PathBuf>, work: fn(Vec<std::path::PathBuf>)) {
    use std::sync::Mutex;
    use std::sync::mpsc::{Sender, channel};

    type Batch = Vec<std::path::PathBuf>;
    static WORKER: Mutex<Option<Sender<Batch>>> = Mutex::new(None);
    if paths.is_empty() {
        return;
    }
    let Ok(mut worker) = WORKER.lock() else {
        return;
    };
    // A worker that stopped gives the batch back; start a new one.
    let paths = match worker.as_ref() {
        Some(tx) => match tx.send(paths) {
            Ok(()) => return,
            Err(e) => e.0,
        },
        None => paths,
    };
    let (tx, rx) = channel::<Batch>();
    let started = std::thread::Builder::new()
        .name("text3-recent-documents".into())
        .spawn(move || {
            for batch in rx {
                work(batch);
            }
        });
    if started.is_ok() && tx.send(paths).is_ok() {
        *worker = Some(tx);
    }
}

/// `path` as the shell writes it: without the `\\?\` prefix that
/// `canonicalize` adds on Windows (`\\?\C:\a` is `C:\a`, `\\?\UNC\s\x`
/// is `\\s\x`), which would otherwise end up in the Jump List.
#[cfg_attr(not(windows), allow(dead_code))]
fn shell_path(path: &str) -> std::borrow::Cow<'_, str> {
    if let Some(rest) = path.strip_prefix(r"\\?\UNC\") {
        format!(r"\\{rest}").into()
    } else if let Some(rest) = path
        .strip_prefix(r"\\?\")
        .filter(|r| r.as_bytes().get(1) == Some(&b':'))
    {
        rest.into()
    } else {
        path.into()
    }
}

#[cfg(windows)]
mod windows {
    use std::os::windows::ffi::OsStrExt;
    use std::path::PathBuf;

    use windows_sys::Win32::System::Com::{
        COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE, CoInitializeEx, CoUninitialize,
    };
    use windows_sys::Win32::UI::Shell::{SHARD_PATHW, SHAddToRecentDocs};

    pub(super) fn note(paths: Vec<PathBuf>) {
        // SAFETY: called on this helper thread only, which owns its COM
        // apartment; uninitialized below when initialized here.
        #[allow(unsafe_code)]
        let com = unsafe {
            CoInitializeEx(
                std::ptr::null(),
                (COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) as u32,
            )
        } >= 0;
        for path in &paths {
            let shown = match path.to_str() {
                Some(s) => PathBuf::from(&*super::shell_path(s)),
                None => path.clone(),
            };
            let wide: Vec<u16> = shown.as_os_str().encode_wide().chain([0]).collect();
            // SAFETY: SHARD_PATHW takes a NUL-terminated UTF-16 path,
            // which `wide` is and outlives the call.
            #[allow(unsafe_code)]
            unsafe {
                SHAddToRecentDocs(SHARD_PATHW as u32, wide.as_ptr().cast());
            }
        }
        if com {
            // SAFETY: balances the successful CoInitializeEx above, on
            // the same thread.
            #[allow(unsafe_code)]
            unsafe {
                CoUninitialize()
            };
        }
    }
}

#[cfg(target_os = "macos")]
mod macos {
    use std::ffi::CString;
    use std::os::unix::ffi::OsStrExt;
    use std::path::Path;
    use std::ptr::NonNull;

    use objc2::MainThreadMarker;
    use objc2_app_kit::NSDocumentController;
    use objc2_foundation::NSURL;

    pub(super) fn note(paths: &[impl AsRef<Path>]) {
        if paths.is_empty() {
            return;
        }
        let Some(mtm) = MainThreadMarker::new() else {
            return;
        };
        let controller = NSDocumentController::sharedDocumentController(mtm);
        for path in paths {
            // Only absolute paths name a file the system can find again.
            // The path's own bytes, so a name that is not UTF-8 is kept.
            let path = path.as_ref();
            let Some(bytes) = CString::new(path.as_os_str().as_bytes())
                .ok()
                .filter(|_| path.is_absolute())
            else {
                continue;
            };
            // SAFETY: `bytes` is a NUL-terminated C string that outlives
            // the call, which copies it into the new URL.
            #[allow(unsafe_code)]
            let url = unsafe {
                NSURL::fileURLWithFileSystemRepresentation_isDirectory_relativeToURL(
                    NonNull::from(bytes.as_c_str()).cast(),
                    false,
                    None,
                )
            };
            controller.noteNewRecentDocumentURL(&url);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::shell_path;

    #[test]
    fn shell_paths_drop_the_verbatim_prefix() {
        assert_eq!(shell_path(r"\\?\C:\Users\a.txt"), r"C:\Users\a.txt");
        assert_eq!(
            shell_path(r"\\?\UNC\server\share\a.txt"),
            r"\\server\share\a.txt"
        );
        assert_eq!(shell_path(r"C:\a.txt"), r"C:\a.txt");
        assert_eq!(shell_path(r"\\server\share\a.txt"), r"\\server\share\a.txt");
        // Not a drive path: kept as it is (the shell needs the prefix).
        assert_eq!(shell_path(r"\\?\Volume{x}\a.txt"), r"\\?\Volume{x}\a.txt");
        assert_eq!(shell_path("/home/a.txt"), "/home/a.txt");
    }
}
