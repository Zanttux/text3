//! File operations that need the system (#928): a rename that never
//! replaces an existing file, and "move to the system trash".
//!
//! Neither has a safe fallback that loses data: [`rename_noreplace`] fails
//! rather than replace, and [`move_to_trash`] fails rather than delete for
//! good. Written from the systems' own documentation (renameat2(2) and
//! renamex_np(2), `MoveFileExW`, `IFileOperation`, NSFileManager's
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
        match shared_trash(&top, uid) {
            Some(dir) => trash_into(&path, &dir, rel),
            None => trash_into(&path, &own_trash(&top, uid)?, rel),
        }
    }

    /// `$topdir/.Trash/$uid`, when the administrator set `.Trash` up as the
    /// specification requires: a real folder (not a link) with the sticky
    /// bit. Anything else and it is not used.
    pub(crate) fn shared_trash(top: &Path, uid: u32) -> Option<PathBuf> {
        use std::os::unix::fs::PermissionsExt;
        let shared = top.join(".Trash");
        let meta = std::fs::symlink_metadata(&shared).ok()?;
        if !meta.is_dir()
            || meta.file_type().is_symlink()
            || meta.permissions().mode() & 0o1000 == 0
        {
            return None;
        }
        let mine = shared.join(uid.to_string());
        // Ours, if it exists: a folder owned by someone else is not.
        match std::fs::symlink_metadata(&mine) {
            Ok(m) if private_dir(&m, uid, top) => Some(mine),
            Ok(_) => None,
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                use std::os::unix::fs::DirBuilderExt;
                std::fs::DirBuilder::new().mode(0o700).create(&mine).ok()?;
                Some(mine)
            }
            Err(_) => None,
        }
    }

    /// A real folder of ours that nobody else can write to: on a shared
    /// volume another user could have prepared it, or its `files` and
    /// `info`, to redirect what is trashed. Some mounts (NTFS, FAT, SMB)
    /// store no modes and show every folder as writable by all, the
    /// volume's top directory included; there the write bits say nothing.
    /// A sticky top directory is a real shared one, so it stays strict.
    fn private_dir(m: &std::fs::Metadata, uid: u32, top: &Path) -> bool {
        use std::os::unix::fs::{MetadataExt, PermissionsExt};
        let unstored = std::fs::symlink_metadata(top)
            .map(|t| t.permissions().mode())
            .map_or(0, |t| if t & 0o1000 == 0 { t & 0o022 } else { 0 });
        m.is_dir() && m.uid() == uid && m.permissions().mode() & 0o022 & !unstored == 0
    }

    /// `$topdir/.Trash-$uid`, made if needed; ours alone, not a link.
    pub(crate) fn own_trash(top: &Path, uid: u32) -> io::Result<PathBuf> {
        use std::os::unix::fs::DirBuilderExt;
        let dir = top.join(format!(".Trash-{uid}"));
        match std::fs::symlink_metadata(&dir) {
            Ok(m) if private_dir(&m, uid, top) => Ok(dir),
            Ok(_) => Err(io::Error::other(
                "the volume's trash folder is not a private folder",
            )),
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                std::fs::DirBuilder::new().mode(0o700).create(&dir)?;
                Ok(dir)
            }
            Err(e) => Err(e),
        }
    }

    /// `$XDG_DATA_HOME/Trash`, or `~/.local/share/Trash`.
    #[cfg(not(target_os = "macos"))]
    fn home_trash() -> Option<PathBuf> {
        let flatpak = Path::new("/.flatpak-info").exists();
        home_trash_in(flatpak, |k| std::env::var_os(k))
    }

    /// Inside Flatpak `XDG_DATA_HOME` is the app's own folder, where no file
    /// manager would show the item; the user's is `HOST_XDG_DATA_HOME` when
    /// they set one (#782).
    pub(crate) fn home_trash_in(
        flatpak: bool,
        var: impl Fn(&str) -> Option<std::ffi::OsString>,
    ) -> Option<PathBuf> {
        let data = if flatpak {
            "HOST_XDG_DATA_HOME"
        } else {
            "XDG_DATA_HOME"
        };
        let share = var(data)
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .or_else(|| {
                var("HOME")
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
        fn in_flatpak_the_trash_is_the_users_not_the_apps() {
            let trash = |flatpak, vars: &[(&str, &str)]| {
                let var = |k: &str| {
                    let found = vars.iter().find(|(name, _)| *name == k);
                    found.map(|(_, v)| std::ffi::OsString::from(v))
                };
                home_trash_in(flatpak, var).unwrap()
            };
            let app = (
                "XDG_DATA_HOME",
                "/home/a/.var/app/io.github.zanttux.text3/data",
            );
            let home = ("HOME", "/home/a");
            let users = Path::new("/home/a/.local/share/Trash");
            assert_eq!(trash(true, &[app, home]), users);
            assert_eq!(trash(false, &[home]), users);
            let host = ("HOST_XDG_DATA_HOME", "/data/a");
            assert_eq!(trash(true, &[app, home, host]), Path::new("/data/a/Trash"));
            assert_eq!(
                trash(false, &[("XDG_DATA_HOME", "/d")]),
                Path::new("/d/Trash")
            );
        }

        #[test]
        fn a_volume_trash_is_the_shared_one_only_when_set_up_as_specified() {
            use std::os::unix::fs::PermissionsExt;
            let d = tempfile::tempdir().unwrap();
            let top = d.path();
            let uid = 4242;
            assert!(shared_trash(top, uid).is_none(), "no .Trash");
            std::fs::create_dir(top.join(".Trash")).unwrap();
            assert!(shared_trash(top, uid).is_none(), "no sticky bit");
            std::fs::set_permissions(top.join(".Trash"), std::fs::Permissions::from_mode(0o1777))
                .unwrap();
            // Someone else's folder under the right name is not used.
            let ours = shared_trash(top, uid).expect("sticky .Trash");
            assert_eq!(ours, top.join(".Trash/4242"));
            assert!(ours.is_dir());
            std::fs::remove_dir(&ours).unwrap();
            std::os::unix::fs::symlink(d.path(), top.join(".Trash/4242")).unwrap();
            assert!(shared_trash(top, uid).is_none(), "a link is refused");
            // A link as .Trash is refused too.
            let t2 = tempfile::tempdir().unwrap();
            std::os::unix::fs::symlink(d.path(), t2.path().join(".Trash")).unwrap();
            assert!(shared_trash(t2.path(), uid).is_none());
            // The own folder is made once and never a link.
            // The real user: an existing folder must be ours.
            let uid = std::os::unix::fs::MetadataExt::uid(&std::fs::metadata(t2.path()).unwrap());
            let own = own_trash(t2.path(), uid).unwrap();
            assert_eq!(own, t2.path().join(format!(".Trash-{uid}")));
            assert_eq!(own_trash(t2.path(), uid).unwrap(), own);
            std::fs::remove_dir(&own).unwrap();
            std::os::unix::fs::symlink(d.path(), &own).unwrap();
            assert!(own_trash(t2.path(), uid).is_err());
            // Ours, but others could write into it.
            std::fs::remove_file(&own).unwrap();
            std::fs::create_dir(&own).unwrap();
            std::fs::set_permissions(&own, std::fs::Permissions::from_mode(0o777)).unwrap();
            assert!(own_trash(t2.path(), uid).is_err());
            // A mount without modes shows the top directory the same way.
            let mode = |p: &Path, m| {
                std::fs::set_permissions(p, std::fs::Permissions::from_mode(m)).unwrap();
            };
            mode(t2.path(), 0o777);
            assert_eq!(own_trash(t2.path(), uid).unwrap(), own);
            mode(t2.path(), 0o1777);
            assert!(own_trash(t2.path(), uid).is_err(), "a shared volume");
            mode(t2.path(), 0o700);
            // Private, but another user's.
            std::fs::set_permissions(&own, std::fs::Permissions::from_mode(0o700)).unwrap();
            std::fs::rename(&own, t2.path().join(".Trash-4242")).unwrap();
            assert!(own_trash(t2.path(), 4242).is_err());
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

    /// Whether the Recycle Bin will take `path`: its drive is a fixed disk
    /// with a bin (not removable, network or optical), "Don't move files to
    /// the Recycle Bin" is off for it, and the item is smaller than the
    /// bin's size limit (the volume's own setting; without one, a twentieth
    /// of the disk, to stay on the safe side). Fails closed.
    fn recycle_possible(path: &Path) -> io::Result<()> {
        use windows_sys::Win32::Storage::FileSystem::{
            GetDiskFreeSpaceExW, GetDriveTypeW, GetVolumeNameForVolumeMountPointW,
            GetVolumePathNameW,
        };
        use windows_sys::Win32::System::Registry::{
            HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW,
        };
        const DRIVE_FIXED: u32 = 3;
        let refuse = |why: &str| Err(io::Error::other(why.to_owned()));
        let name = wide(path, 1);
        let mut root = [0u16; 261];
        // SAFETY: `name` is NUL-terminated; `root` is the buffer whose
        // length is passed.
        #[allow(unsafe_code)]
        if unsafe { GetVolumePathNameW(name.as_ptr(), root.as_mut_ptr(), root.len() as u32) } == 0 {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: `root` is NUL-terminated by the call above.
        #[allow(unsafe_code)]
        if unsafe { GetDriveTypeW(root.as_ptr()) } != DRIVE_FIXED {
            return refuse("this drive has no Recycle Bin");
        }
        let mut vol = [0u16; 64];
        // SAFETY: as above; `vol` is the output buffer with its length.
        #[allow(unsafe_code)]
        if unsafe { GetVolumeNameForVolumeMountPointW(root.as_ptr(), vol.as_mut_ptr(), 64) } == 0 {
            return refuse("the drive's Recycle Bin settings cannot be read");
        }
        let vol = String::from_utf16_lossy(&vol[..vol.iter().position(|&c| c == 0).unwrap_or(0)]);
        let guid = match (vol.find('{'), vol.find('}')) {
            (Some(a), Some(b)) if a < b => vol[a..=b].to_owned(),
            _ => return refuse("the drive's Recycle Bin settings cannot be read"),
        };
        let dword = |key: &str, value: &str| -> Option<u32> {
            let k: Vec<u16> = key.encode_utf16().chain([0]).collect();
            let v: Vec<u16> = value.encode_utf16().chain([0]).collect();
            let (mut data, mut size) = (0u32, 4u32);
            // SAFETY: both names are NUL-terminated; `data` and `size`
            // describe a 4-byte DWORD buffer.
            #[allow(unsafe_code)]
            let r = unsafe {
                RegGetValueW(
                    HKEY_CURRENT_USER,
                    k.as_ptr(),
                    v.as_ptr(),
                    RRF_RT_REG_DWORD,
                    std::ptr::null_mut(),
                    (&mut data as *mut u32).cast(),
                    &mut size,
                )
            };
            (r == 0).then_some(data)
        };
        let bin = r"Software\Microsoft\Windows\CurrentVersion\Explorer\BitBucket";
        let own = format!(r"{bin}\Volume\{guid}");
        if dword(&own, "NukeOnDelete").unwrap_or(0) != 0
            || dword(bin, "NukeOnDelete").unwrap_or(0) != 0
        {
            return refuse("the Recycle Bin is turned off for this drive");
        }
        let mut total = 0u64;
        // SAFETY: `root` is NUL-terminated; only the total is asked for.
        #[allow(unsafe_code)]
        let ok = unsafe {
            GetDiskFreeSpaceExW(
                root.as_ptr(),
                std::ptr::null_mut(),
                &mut total,
                std::ptr::null_mut(),
            )
        };
        if ok == 0 {
            return Err(io::Error::last_os_error());
        }
        let limit = dword(&own, "MaxCapacity")
            .filter(|&mb| mb > 0)
            .map_or(total / 20, |mb| u64::from(mb) << 20);
        if size_reaches(path, limit) {
            return refuse("it is larger than the Recycle Bin allows");
        }
        Ok(())
    }

    /// Whether `path` (a file, or the files under a folder) adds up to
    /// `limit` bytes or more; stops counting there.
    fn size_reaches(path: &Path, limit: u64) -> bool {
        let mut sum = 0u64;
        let mut todo = vec![path.to_path_buf()];
        while let Some(p) = todo.pop() {
            let Ok(m) = std::fs::symlink_metadata(&p) else {
                continue;
            };
            if m.is_dir() {
                if let Ok(rd) = std::fs::read_dir(&p) {
                    todo.extend(rd.flatten().map(|e| e.path()));
                }
            } else {
                sum = sum.saturating_add(m.len());
                if sum >= limit {
                    return true;
                }
            }
        }
        false
    }

    pub(super) fn move_to_trash(path: &Path) -> io::Result<()> {
        use windows::Win32::System::Com::{
            CLSCTX_ALL, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize,
        };
        use windows::Win32::UI::Shell::{
            FOF_ALLOWUNDO, FOF_NOCONFIRMATION, FOF_NOERRORUI, FOF_SILENT, FOFX_EARLYFAILURE,
            FOFX_RECYCLEONDELETE, FileOperation, IFileOperation, IShellItem,
            SHCreateItemFromParsingName,
        };
        use windows::core::PCWSTR;

        if !path.is_absolute() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "the path is not absolute",
            ));
        }
        // The shell deletes for good, without a word, what it cannot
        // recycle (a drive without a Recycle Bin, a bin turned off, an item
        // larger than the bin; seen on a Windows 11 VM with the flags
        // below), and asking it to ask instead opens a dialog. So the
        // cases are checked first and refused.
        recycle_possible(path)?;
        let name = wide(path, 1);
        let to_io = |e: windows::core::Error| io::Error::other(e.message());
        // SAFETY: COM calls on this thread. CoInitializeEx is balanced by
        // CoUninitialize only when it succeeded (S_OK or S_FALSE; a
        // different apartment already set up returns an error and is left
        // alone). `name` is NUL-terminated and outlives the calls; every
        // interface is released when dropped, before CoUninitialize.
        #[allow(unsafe_code)]
        let result = unsafe {
            let inited = CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok();
            let r = (|| -> io::Result<()> {
                let item: IShellItem =
                    SHCreateItemFromParsingName(PCWSTR(name.as_ptr()), None).map_err(to_io)?;
                let op: IFileOperation =
                    CoCreateInstance(&FileOperation, None, CLSCTX_ALL).map_err(to_io)?;
                // To the Recycle Bin and nowhere else (RECYCLEONDELETE: an
                // item that cannot be recycled is not deleted for good, the
                // operation fails), no windows or questions.
                op.SetOperationFlags(
                    FOF_ALLOWUNDO
                        | FOFX_RECYCLEONDELETE
                        | FOFX_EARLYFAILURE
                        | FOF_SILENT
                        | FOF_NOERRORUI
                        | FOF_NOCONFIRMATION,
                )
                .map_err(to_io)?;
                op.DeleteItem(&item, None).map_err(to_io)?;
                op.PerformOperations().map_err(to_io)?;
                if op.GetAnyOperationsAborted().map_err(to_io)?.as_bool() {
                    return Err(io::Error::new(io::ErrorKind::Interrupted, "not moved"));
                }
                Ok(())
            })();
            if inited {
                CoUninitialize();
            }
            r
        };
        result?;
        // Whatever the shell reported: if the item is still there, it was
        // not moved.
        if std::fs::symlink_metadata(path).is_ok() {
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

    /// Real Recycle Bin (Windows, run by hand: `cargo test -p
    /// text3-platform fileops -- --ignored`). Moves a temp file to the bin.
    #[cfg(windows)]
    #[test]
    #[ignore = "uses the real Recycle Bin"]
    fn a_temp_file_goes_to_the_recycle_bin() {
        let d = tempfile::tempdir().unwrap();
        let f = d.path().join("ä b.txt");
        std::fs::write(&f, "bin me").unwrap();
        move_to_trash(&f).unwrap();
        assert!(!f.exists());
    }

    /// A drive whose Recycle Bin is turned off ("Don't move files to the
    /// Recycle Bin"): `TEXT3_NOBIN_DIR` names a folder on it. The file must
    /// stay and the call must fail, never delete for good.
    #[cfg(windows)]
    #[test]
    #[ignore = "needs a drive without a Recycle Bin (TEXT3_NOBIN_DIR)"]
    fn without_a_recycle_bin_the_file_stays() {
        let dir = std::path::PathBuf::from(std::env::var_os("TEXT3_NOBIN_DIR").unwrap());
        let f = dir.join("must stay.txt");
        std::fs::write(&f, "still here").unwrap();
        let r = move_to_trash(&f);
        let kept = f.exists();
        let _ = std::fs::remove_file(&f);
        assert!(kept, "the file was deleted for good (result {r:?})");
        assert!(r.is_err(), "reported success but the file is still there");
    }

    /// Real freedesktop trash (Linux, run by hand: `cargo test -p
    /// text3-platform fileops -- --ignored`). `TEXT3_TRASH_DIR` picks the
    /// folder of the file, e.g. one on another file system than the home
    /// folder (then the volume's own `.Trash-$uid` is used).
    #[cfg(all(unix, not(target_os = "macos")))]
    #[test]
    #[ignore = "uses the real trash"]
    fn a_real_file_goes_to_the_trash() {
        let base = std::env::var_os("TEXT3_TRASH_DIR")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(std::env::temp_dir);
        let d = tempfile::tempdir_in(base).unwrap();
        let f = d.path().join("ä b.txt");
        std::fs::write(&f, "trash me").unwrap();
        move_to_trash(&f).unwrap();
        assert!(!f.exists());
        eprintln!("trashed from {}", d.path().display());
    }
}
