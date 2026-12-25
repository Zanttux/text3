//! File operations that need the system (#928): a rename that never
//! replaces an existing file, and "move to the system trash".
//!
//! Neither has a safe fallback that loses data: [`rename_noreplace`] fails
//! rather than replace, and [`move_to_trash`] fails rather than delete for
//! good. Written from the systems' own documentation (renameat2(2) and
//! renamex_np(2), `MoveFileExW`, `SHFileOperationW`, NSFileManager's
//! `trashItemAtURL`, and the freedesktop.org Trash specification 1.0).

use std::io;
use std::path::Path;

/// Rename `from` to `to` (a file or folder) and fail with
/// [`io::ErrorKind::AlreadyExists`] when `to` exists, also when it appears
/// while the call runs: the check and the rename are one system call
/// (Linux and macOS) or `MoveFileExW` without replacing (Windows). A
/// Linux file system without that call (or another Unix) is checked first
/// and renamed after: a window of microseconds, the best it can do.
///
/// # Errors
///
/// Fails when `to` exists, `from` is missing, or the rename itself fails.
pub fn rename_noreplace(from: &Path, to: &Path) -> io::Result<()> {
    imp::rename_noreplace(from, to)
}

/// Move `path` (a file or folder) to the system trash: the Trash on macOS,
/// the Recycle Bin on Windows, the freedesktop trash on Linux. Never
/// deletes for good: when the system cannot move it, this fails and the
/// item stays where it is.
///
/// # Errors
///
/// Fails when the system trash is not available for `path` (no permission,
/// a volume without one, a store sandbox) or refuses it.
pub fn move_to_trash(path: &Path) -> io::Result<()> {
    imp::move_to_trash(path)
}

#[cfg(all(unix, not(target_os = "macos")))]
use linux as imp;
#[cfg(target_os = "macos")]
use macos as imp;
#[cfg(windows)]
use windows as imp;

#[cfg(unix)]
fn cstring(path: &Path) -> io::Result<std::ffi::CString> {
    use std::os::unix::ffi::OsStrExt;
    std::ffi::CString::new(path.as_os_str().as_bytes())
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "path holds a NUL byte"))
}

/// The portable (check, then rename) form, for systems without an atomic
/// no-replace rename.
#[cfg(unix)]
fn checked_rename(from: &Path, to: &Path) -> io::Result<()> {
    if std::fs::symlink_metadata(to).is_ok() {
        return Err(io::ErrorKind::AlreadyExists.into());
    }
    std::fs::rename(from, to)
}

#[cfg(target_os = "macos")]
mod macos {
    use std::io;
    use std::path::Path;
    use std::ptr::NonNull;

    use objc2_foundation::{NSFileManager, NSURL};

    pub(super) fn rename_noreplace(from: &Path, to: &Path) -> io::Result<()> {
        let (a, b) = (super::cstring(from)?, super::cstring(to)?);
        // SAFETY: both are NUL-terminated C strings that outlive the call,
        // which only reads them.
        #[allow(unsafe_code)]
        let r = unsafe { libc::renamex_np(a.as_ptr(), b.as_ptr(), libc::RENAME_EXCL) };
        if r == 0 {
            return Ok(());
        }
        let e = io::Error::last_os_error();
        match e.raw_os_error() {
            // The volume has no exclusive rename (some network shares).
            Some(libc::ENOTSUP | libc::EINVAL) => super::checked_rename(from, to),
            _ => Err(e),
        }
    }

    pub(super) fn move_to_trash(path: &Path) -> io::Result<()> {
        let bytes = super::cstring(path)?;
        if !path.is_absolute() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "the path is not absolute",
            ));
        }
        let dir = std::fs::symlink_metadata(path)?.is_dir();
        // SAFETY: `bytes` is a NUL-terminated C string that outlives the
        // call, which copies it into the new URL.
        #[allow(unsafe_code)]
        let url = unsafe {
            NSURL::fileURLWithFileSystemRepresentation_isDirectory_relativeToURL(
                NonNull::from(bytes.as_c_str()).cast(),
                dir,
                None,
            )
        };
        NSFileManager::defaultManager()
            .trashItemAtURL_resultingItemURL_error(&url, None)
            .map_err(|e| io::Error::other(e.localizedDescription().to_string()))
    }
}

/// The freedesktop.org trash, written directly (no helper program, no new
/// crate): the item moves to `files/` and a `.trashinfo` records where it
/// came from, so file managers can restore it.
#[cfg(unix)]
#[cfg_attr(target_os = "macos", allow(dead_code))]
mod linux {
    use std::io;
    use std::path::{Path, PathBuf};

    #[cfg(not(target_os = "macos"))]
    pub(super) fn rename_noreplace(from: &Path, to: &Path) -> io::Result<()> {
        let (a, b) = (super::cstring(from)?, super::cstring(to)?);
        // SAFETY: both are NUL-terminated C strings that outlive the call;
        // renameat2 only reads them (AT_FDCWD: relative to the working
        // folder, as rename does).
        #[allow(unsafe_code)]
        let r = unsafe {
            libc::syscall(
                libc::SYS_renameat2,
                libc::AT_FDCWD,
                a.as_ptr(),
                libc::AT_FDCWD,
                b.as_ptr(),
                1 as libc::c_uint, // RENAME_NOREPLACE
            )
        };
        if r == 0 {
            return Ok(());
        }
        let e = io::Error::last_os_error();
        match e.raw_os_error() {
            // Not supported by this kernel or file system.
            Some(libc::ENOSYS | libc::EINVAL | libc::ENOTSUP) => super::checked_rename(from, to),
            _ => Err(e),
        }
    }

    #[cfg(not(target_os = "macos"))]
    pub(super) fn move_to_trash(path: &Path) -> io::Result<()> {
        let path = std::path::absolute(path)?;
        let home = home_trash();
        match home.as_ref().map(|h| trash_into(&path, h, &path)) {
            Some(Ok(())) => return Ok(()),
            // Another file system: that volume's own trash, under its
            // top directory, `$topdir/.Trash-$uid` (the specification's
            // way that needs no setup).
            Some(Err(e)) if e.raw_os_error() != Some(libc::EXDEV) => return Err(e),
            _ => {}
        }
        let top = mount_top(&path)?;
        // SAFETY: getuid has no arguments and cannot fail.
        #[allow(unsafe_code)]
        let uid = unsafe { libc::getuid() };
        let rel = path
            .strip_prefix(&top)
            .map_err(|_| io::Error::other("no trash folder on that volume"))?;
        trash_into(&path, &top.join(format!(".Trash-{uid}")), rel)
    }

    /// `$XDG_DATA_HOME/Trash`, or `~/.local/share/Trash`.
    fn home_trash() -> Option<PathBuf> {
        let share = std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .or_else(|| {
                std::env::var_os("HOME")
                    .map(|h| PathBuf::from(h).join(".local/share"))
                    .filter(|p| p.is_absolute())
            })?;
        Some(share.join("Trash"))
    }

    /// The highest ancestor on the same device as `path`: its mount point.
    fn mount_top(path: &Path) -> io::Result<PathBuf> {
        use std::os::unix::fs::MetadataExt;
        let dev = std::fs::symlink_metadata(path)?.dev();
        let mut top = path.parent().unwrap_or(path).to_path_buf();
        while let Some(up) = top.parent() {
            match std::fs::metadata(up) {
                Ok(m) if m.dev() == dev => top = up.to_path_buf(),
                _ => break,
            }
        }
        Ok(top)
    }

    /// Move `path` into the trash folder `trash`; `shown` is the `Path=`
    /// the info file records (absolute for the home trash, relative to the
    /// volume's top directory for the others).
    pub(crate) fn trash_into(path: &Path, trash: &Path, shown: &Path) -> io::Result<()> {
        use std::os::unix::fs::DirBuilderExt;
        let name = path
            .file_name()
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "no file name"))?;
        let (files, info) = (trash.join("files"), trash.join("info"));
        for d in [&files, &info] {
            std::fs::DirBuilder::new()
                .recursive(true)
                .mode(0o700)
                .create(d)?;
        }
        let stamp = stamp();
        // The info file is created first and exclusively: it claims the
        // name, so two programs never pick the same one.
        for n in 1..=1000u32 {
            let unique = unique_name(name, n);
            let info_file = info.join(format!("{}.trashinfo", unique.to_string_lossy()));
            let target = files.join(&unique);
            let body = format!(
                "[Trash Info]\nPath={}\nDeletionDate={stamp}\n",
                encode(shown)
            );
            let mut f = match std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&info_file)
            {
                Ok(f) => f,
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e),
            };
            let written = io::Write::write_all(&mut f, body.as_bytes()).and_then(|()| f.sync_all());
            drop(f);
            let moved = written.and_then(|()| crate::fileops::rename_noreplace(path, &target));
            match moved {
                Ok(()) => return Ok(()),
                Err(e) => {
                    let _ = std::fs::remove_file(&info_file);
                    if e.kind() == io::ErrorKind::AlreadyExists {
                        continue;
                    }
                    return Err(e);
                }
            }
        }
        Err(io::Error::other("no free name in the trash"))
    }

    /// `name`, or `name 2`, `name 3`, … before the extension.
    fn unique_name(name: &std::ffi::OsStr, n: u32) -> std::ffi::OsString {
        if n == 1 {
            return name.to_owned();
        }
        let p = Path::new(name);
        let mut out = std::ffi::OsString::new();
        match (p.file_stem(), p.extension()) {
            (Some(stem), Some(ext)) if !stem.is_empty() => {
                out.push(stem);
                out.push(format!(" {n}."));
                out.push(ext);
            }
            _ => {
                out.push(name);
                out.push(format!(" {n}"));
            }
        }
        out
    }

    /// The local time as the specification writes it: `2026-12-25T13:05:09`.
    fn stamp() -> String {
        let secs = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs() as i64);
        let local = secs + i64::from(crate::local_utc_offset(secs));
        let (days, rest) = (local.div_euclid(86_400), local.rem_euclid(86_400));
        let (y, m, d) = civil(days);
        format!(
            "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}",
            rest / 3600,
            rest % 3600 / 60,
            rest % 60
        )
    }

    /// Year, month, day of a day count since 1970-01-01 (proleptic
    /// Gregorian calendar).
    fn civil(days: i64) -> (i64, i64, i64) {
        let z = days + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z.rem_euclid(146_097);
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let d = doy - (153 * mp + 2) / 5 + 1;
        let m = if mp < 10 { mp + 3 } else { mp - 9 };
        (yoe + era * 400 + i64::from(m <= 2), m, d)
    }

    /// The path percent-encoded as the specification asks (URI form):
    /// everything but unreserved characters and `/`.
    fn encode(path: &Path) -> String {
        use std::os::unix::ffi::OsStrExt;
        let mut out = String::new();
        for &b in path.as_os_str().as_bytes() {
            if b.is_ascii_alphanumeric() || b"-_.~/".contains(&b) {
                out.push(char::from(b));
            } else {
                out.push_str(&format!("%{b:02X}"));
            }
        }
        out
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn dates_are_civil() {
            assert_eq!(civil(0), (1970, 1, 1));
            assert_eq!(civil(20_454), (2026, 1, 1));
            assert_eq!(civil(19_782), (2024, 2, 29));
        }

        #[test]
        fn names_stay_unique_before_the_extension() {
            let n = |s: &str, k| unique_name(std::ffi::OsStr::new(s), k);
            assert_eq!(n("a.txt", 1), "a.txt");
            assert_eq!(n("a.txt", 3), "a 3.txt");
            assert_eq!(n("Makefile", 2), "Makefile 2");
            assert_eq!(n(".env", 2), ".env 2");
        }

        #[test]
        fn trash_records_where_it_came_from_and_keeps_both_same_named_items() {
            let d = tempfile::tempdir().unwrap();
            let trash = d.path().join("Trash");
            let a = d.path().join("ä b").join("note.txt");
            std::fs::create_dir_all(a.parent().unwrap()).unwrap();
            std::fs::write(&a, "one").unwrap();
            trash_into(&a, &trash, &a).unwrap();
            assert!(!a.exists());
            std::fs::write(&a, "two").unwrap();
            trash_into(&a, &trash, &a).unwrap();
            assert_eq!(std::fs::read(trash.join("files/note.txt")).unwrap(), b"one");
            assert_eq!(
                std::fs::read(trash.join("files/note 2.txt")).unwrap(),
                b"two"
            );
            let info = std::fs::read_to_string(trash.join("info/note.txt.trashinfo")).unwrap();
            assert!(info.starts_with("[Trash Info]\nPath="));
            assert!(info.contains("%C3%A4%20b/note.txt\n"), "{info}");
            assert!(info.contains("DeletionDate="));
        }

        #[test]
        fn a_failed_move_leaves_the_item_and_no_info_file() {
            let d = tempfile::tempdir().unwrap();
            let trash = d.path().join("Trash");
            let gone = d.path().join("missing.txt");
            assert!(trash_into(&gone, &trash, &gone).is_err());
            assert_eq!(std::fs::read_dir(trash.join("info")).unwrap().count(), 0);
        }
    }
}

#[cfg(windows)]
mod windows {
    use std::io;
    use std::os::windows::ffi::OsStrExt;
    use std::path::Path;

    use windows_sys::Win32::Storage::FileSystem::MoveFileExW;
    use windows_sys::Win32::UI::Shell::{
        FO_DELETE, FOF_ALLOWUNDO, FOF_NOCONFIRMATION, FOF_NOERRORUI, FOF_SILENT,
        FOF_WANTNUKEWARNING, SHFILEOPSTRUCTW, SHFileOperationW,
    };

    fn wide(path: &Path, nuls: usize) -> Vec<u16> {
        let shown = match path.to_str() {
            Some(s) => std::path::PathBuf::from(&*super::super::recent_documents::shell_path(s)),
            None => path.to_path_buf(),
        };
        let mut v: Vec<u16> = shown.as_os_str().encode_wide().collect();
        v.extend(std::iter::repeat_n(0, nuls));
        v
    }

    pub(super) fn rename_noreplace(from: &Path, to: &Path) -> io::Result<()> {
        let (a, b) = (wide(from, 1), wide(to, 1));
        // SAFETY: both are NUL-terminated UTF-16 paths that outlive the
        // call. Flags 0: an existing target makes it fail (ERROR_ALREADY_EXISTS),
        // never replace.
        #[allow(unsafe_code)]
        let ok = unsafe { MoveFileExW(a.as_ptr(), b.as_ptr(), 0) };
        if ok != 0 {
            return Ok(());
        }
        let e = io::Error::last_os_error();
        // ERROR_FILE_EXISTS (80) and ERROR_ALREADY_EXISTS (183) already map
        // to AlreadyExists in std.
        Err(e)
    }

    pub(super) fn move_to_trash(path: &Path) -> io::Result<()> {
        if !path.is_absolute() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "the path is not absolute",
            ));
        }
        // The list of names ends with two NULs.
        let from = wide(path, 2);
        // SAFETY: an all-zero SHFILEOPSTRUCTW is a valid empty request
        // (null pointers, zero flags).
        #[allow(unsafe_code)]
        let mut op: SHFILEOPSTRUCTW = unsafe { std::mem::zeroed() };
        op.wFunc = FO_DELETE;
        op.pFrom = from.as_ptr();
        // ALLOWUNDO: to the Recycle Bin. NOCONFIRMATION: no question when
        // it can be recycled; WANTNUKEWARNING: but the system still asks
        // when it could only be deleted for good (a network drive, an item
        // too big for the bin), and "no" cancels.
        op.fFlags =
            (FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_WANTNUKEWARNING | FOF_SILENT | FOF_NOERRORUI)
                as _;
        // SAFETY: `op` is initialised as above; `from` is double-NUL
        // terminated and outlives the call.
        #[allow(unsafe_code)]
        let code = unsafe { SHFileOperationW(&mut op) };
        let aborted = { op.fAnyOperationsAborted } != 0;
        if code != 0 {
            return Err(io::Error::other(format!("the shell returned {code:#x}")));
        }
        if aborted || std::fs::symlink_metadata(path).is_ok() {
            return Err(io::Error::new(io::ErrorKind::Interrupted, "not moved"));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rename_never_replaces() {
        let d = tempfile::tempdir().unwrap();
        let (a, b) = (d.path().join("a.txt"), d.path().join("b.txt"));
        std::fs::write(&a, "a").unwrap();
        std::fs::write(&b, "b").unwrap();
        let e = rename_noreplace(&a, &b).unwrap_err();
        assert_eq!(e.kind(), io::ErrorKind::AlreadyExists);
        assert_eq!(std::fs::read(&a).unwrap(), b"a");
        assert_eq!(std::fs::read(&b).unwrap(), b"b");
        let c = d.path().join("c ä.txt");
        rename_noreplace(&a, &c).unwrap();
        assert!(!a.exists());
        assert_eq!(std::fs::read(&c).unwrap(), b"a");
    }

    #[test]
    fn rename_moves_a_folder_but_not_onto_a_folder() {
        let d = tempfile::tempdir().unwrap();
        let (x, y) = (d.path().join("x"), d.path().join("y"));
        std::fs::create_dir(&x).unwrap();
        std::fs::write(x.join("f"), "f").unwrap();
        std::fs::create_dir(&y).unwrap();
        assert_eq!(
            rename_noreplace(&x, &y).unwrap_err().kind(),
            io::ErrorKind::AlreadyExists
        );
        let z = d.path().join("z");
        rename_noreplace(&x, &z).unwrap();
        assert_eq!(std::fs::read(z.join("f")).unwrap(), b"f");
    }

    #[test]
    fn trashing_something_that_is_not_there_fails_and_changes_nothing() {
        let d = tempfile::tempdir().unwrap();
        assert!(move_to_trash(&d.path().join("nothing")).is_err());
        assert!(move_to_trash(Path::new("relative.txt")).is_err());
    }
}
