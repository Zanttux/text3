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
//! - Windows and Linux: nothing yet (later slices of #722).

use std::path::Path;

/// Add `paths`, in order (the last one ends up most recent), to the
/// system's recently used documents. Call it only for files the user
/// opened or saved. macOS: main thread only; elsewhere, or off the main
/// thread, it does nothing.
pub fn note(paths: &[impl AsRef<Path>]) {
    #[cfg(target_os = "macos")]
    macos::note(paths);
    #[cfg(not(target_os = "macos"))]
    let _ = paths;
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
