//! macOS access control lists (#1250), through open files: read, set and
//! remove the list of a file, and make a file that gets none from its
//! folder, and ask what the system would let be removed. Empty on other
//! systems.
//!
//! The calls are those of acl(3) and of `<sys/acl.h>` and `<sys/fcntl.h>`
//! in the macOS SDK. Neither std, libc nor rustix offers them, and
//! text3-io forbids `unsafe`, so they are kept here alone.

#![cfg(target_os = "macos")]

use std::ffi::{CString, c_char, c_int, c_uint, c_void};
use std::fs::File;
use std::io;
use std::os::fd::{AsRawFd, FromRawFd};
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use std::ptr::NonNull;

/// `ACL_TYPE_EXTENDED`, the only type macOS has.
const EXTENDED: c_uint = 0x100;
/// `ACL_FIRST_ENTRY`.
const FIRST_ENTRY: c_int = 0;
/// `ACL_FLAG_NO_INHERIT`: a new file does not get its folder's entries.
const NO_INHERIT: c_uint = 1 << 17;
/// `FILESEC_MODE` and `FILESEC_ACL`.
const SEC_MODE: c_uint = 4;
const SEC_ACL: c_uint = 5;
/// `_DELETE_OK` and `_RMFILE_OK` of `<sys/unistd.h>`, for access(2).
const DELETE_OK: c_int = 1 << 12;
const RMFILE_OK: c_int = 1 << 14;

// SAFETY: these are the declarations of the SDK's <sys/acl.h> and
// <sys/fcntl.h>: `acl_t`, `acl_entry_t`, `acl_flagset_t` and `filesec_t`
// are opaque pointers, and the enumerations are passed as `int`s.
#[allow(unsafe_code)]
unsafe extern "C" {
    fn acl_init(count: c_int) -> *mut c_void;
    fn acl_free(object: *mut c_void) -> c_int;
    fn acl_get_fd_np(fd: c_int, kind: c_uint) -> *mut c_void;
    fn acl_get_file(path: *const c_char, kind: c_uint) -> *mut c_void;
    fn acl_set_fd_np(fd: c_int, acl: *mut c_void, kind: c_uint) -> c_int;
    fn acl_get_entry(acl: *mut c_void, id: c_int, entry: *mut *mut c_void) -> c_int;
    fn acl_get_flagset_np(object: *mut c_void, flags: *mut *mut c_void) -> c_int;
    fn acl_add_flag_np(flags: *mut c_void, flag: c_uint) -> c_int;
    fn filesec_init() -> *mut c_void;
    fn filesec_free(security: *mut c_void);
    fn filesec_set_property(security: *mut c_void, property: c_uint, value: *const c_void)
    -> c_int;
    fn acl_size(acl: *mut c_void) -> isize;
    fn acl_copy_ext_native(buffer: *mut c_void, acl: *mut c_void, size: isize) -> isize;
    fn openx_np(path: *const c_char, flags: c_int, security: *mut c_void) -> c_int;
}

/// A file's access control list, in memory.
#[derive(Debug)]
pub struct Acl(NonNull<c_void>);

impl Drop for Acl {
    fn drop(&mut self) {
        // SAFETY: the pointer came from `acl_init` or `acl_get_*` and is
        // freed only here.
        #[allow(unsafe_code)]
        unsafe {
            acl_free(self.0.as_ptr());
        }
    }
}

impl Acl {
    /// The list of `file`, `None` when it has no entries or the file system
    /// has no lists.
    ///
    /// # Errors
    ///
    /// When it cannot be told, as when the list denies reading it.
    pub fn of(file: &File) -> io::Result<Option<Self>> {
        // SAFETY: the descriptor is open for as long as `file` is borrowed.
        #[allow(unsafe_code)]
        let acl = unsafe { acl_get_fd_np(file.as_raw_fd(), EXTENDED) };
        Self::read(acl)
    }

    /// [`Acl::of`] the file at `path`, links followed.
    ///
    /// # Errors
    ///
    /// As [`Acl::of`].
    pub fn at(path: &Path) -> io::Result<Option<Self>> {
        let path = c_path(path)?;
        // SAFETY: `path` is a NUL-terminated string that outlives the call.
        #[allow(unsafe_code)]
        let acl = unsafe { acl_get_file(path.as_ptr(), EXTENDED) };
        Self::read(acl)
    }

    /// What `acl_get_*` returned, straight after the call.
    fn read(acl: *mut c_void) -> io::Result<Option<Self>> {
        let Some(acl) = NonNull::new(acl) else {
            let error = io::Error::last_os_error();
            return match error.raw_os_error() {
                Some(libc::ENOENT | libc::ENOTSUP | libc::EOPNOTSUPP) => Ok(None),
                _ => Err(error),
            };
        };
        let acl = Self(acl);
        let mut entry = std::ptr::null_mut();
        // SAFETY: a live list and a place for one entry pointer.
        #[allow(unsafe_code)]
        let found = unsafe { acl_get_entry(acl.0.as_ptr(), FIRST_ENTRY, &mut entry) };
        Ok((found == 0).then_some(acl))
    }

    /// A list without entries.
    fn empty() -> io::Result<Self> {
        // SAFETY: no pointers go in.
        #[allow(unsafe_code)]
        let acl = unsafe { acl_init(1) };
        NonNull::new(acl)
            .map(Self)
            .ok_or_else(io::Error::last_os_error)
    }

    /// Whether both have the same entries in the same order: who, allowed or
    /// denied what, and the flags, `inherited` among them. `false` when
    /// that cannot be told.
    pub fn same_as(&self, other: &Self) -> bool {
        matches!((self.bytes(), other.bytes()), (Ok(a), Ok(b)) if a == b)
    }

    /// The list in the system's binary form.
    fn bytes(&self) -> io::Result<Vec<u8>> {
        // SAFETY: a live list.
        #[allow(unsafe_code)]
        let size = unsafe { acl_size(self.0.as_ptr()) };
        let len = usize::try_from(size).map_err(|_| io::Error::last_os_error())?;
        let mut bytes = vec![0u8; len];
        // SAFETY: the buffer has the `size` bytes the call may write.
        #[allow(unsafe_code)]
        let written =
            unsafe { acl_copy_ext_native(bytes.as_mut_ptr().cast(), self.0.as_ptr(), size) };
        let written = usize::try_from(written).map_err(|_| io::Error::last_os_error())?;
        bytes.truncate(written);
        Ok(bytes)
    }

    /// Make this the list of `file`, replacing what it has.
    ///
    /// # Errors
    ///
    /// When the system refuses.
    pub fn set(&self, file: &File) -> io::Result<()> {
        // SAFETY: a live list, and a descriptor that `file` keeps open.
        #[allow(unsafe_code)]
        let done = unsafe { acl_set_fd_np(file.as_raw_fd(), self.0.as_ptr(), EXTENDED) };
        check(done)
    }
}

/// Take every entry off `file`.
///
/// # Errors
///
/// When the system refuses.
pub fn remove(file: &File) -> io::Result<()> {
    Acl::empty()?.set(file)
}

/// Whether the system would let the file at `path`, links followed, be
/// removed or renamed away: by its own list, its folder's and the modes.
/// `true` when it cannot be told.
pub fn may_delete(path: &Path) -> bool {
    !refused(path, DELETE_OK)
}

/// Whether the folder `path` lets files be taken out of it. A file's own
/// list can still let that file go. `true` when it cannot be told.
pub fn may_delete_from(path: &Path) -> bool {
    !refused(path, RMFILE_OK)
}

/// Only a plain refusal counts: any other failure says nothing here.
fn refused(path: &Path, right: c_int) -> bool {
    let Ok(path) = c_path(path) else {
        return false;
    };
    // SAFETY: a NUL-terminated string that outlives the call.
    #[allow(unsafe_code)]
    let done = unsafe { libc::access(path.as_ptr(), right) };
    done != 0 && io::Error::last_os_error().raw_os_error() == Some(libc::EACCES)
}

/// What [`create_private`] asks for: the mode 0600 and nothing inherited.
struct Private(NonNull<c_void>);

impl Private {
    fn new() -> io::Result<Self> {
        let acl = Acl::empty()?;
        let mut flags = std::ptr::null_mut();
        // SAFETY: a live list and a place for its flag set, which belongs
        // to the list and is used only while the list lives.
        #[allow(unsafe_code)]
        let done = unsafe { acl_get_flagset_np(acl.0.as_ptr(), &mut flags) };
        check(done)?;
        // SAFETY: the flag set of the live list, from the call above.
        #[allow(unsafe_code)]
        let done = unsafe { acl_add_flag_np(flags, NO_INHERIT) };
        check(done)?;
        // SAFETY: no pointers go in.
        #[allow(unsafe_code)]
        let security = unsafe { filesec_init() };
        let security = NonNull::new(security)
            .map(Self)
            .ok_or_else(io::Error::last_os_error)?;
        let mode: libc::mode_t = 0o600;
        security.set(SEC_MODE, (&raw const mode).cast())?;
        // The property is the `acl_t` itself, which is copied.
        let list = acl.0.as_ptr();
        security.set(SEC_ACL, (&raw const list).cast())?;
        Ok(security)
    }

    /// `value` points at a value of the type that `property` takes.
    fn set(&self, property: c_uint, value: *const c_void) -> io::Result<()> {
        // SAFETY: a live `filesec_t`; every caller passes a pointer to a
        // local of the property's type, which the call copies.
        #[allow(unsafe_code)]
        let done = unsafe { filesec_set_property(self.0.as_ptr(), property, value) };
        check(done)
    }
}

impl Drop for Private {
    fn drop(&mut self) {
        // SAFETY: from `filesec_init`, freed only here.
        #[allow(unsafe_code)]
        unsafe {
            filesec_free(self.0.as_ptr());
        }
    }
}

/// Create the file `path`, which must not exist, for writing, with the mode
/// 0600 (less the umask) and no entries from its folder's list, from the
/// moment it exists.
///
/// # Errors
///
/// As [`std::fs::OpenOptions::open`]; also where the file system cannot be
/// asked for this.
pub fn create_private(path: &Path) -> io::Result<File> {
    let path = c_path(path)?;
    let security = Private::new()?;
    let flags = libc::O_WRONLY | libc::O_CREAT | libc::O_EXCL | libc::O_CLOEXEC;
    // Again when a signal interrupts it, as `std` opens.
    let fd = loop {
        // SAFETY: a NUL-terminated path and a live `filesec_t`.
        #[allow(unsafe_code)]
        let fd = unsafe { openx_np(path.as_ptr(), flags, security.0.as_ptr()) };
        if fd >= 0 {
            break fd;
        }
        let error = io::Error::last_os_error();
        if error.kind() != io::ErrorKind::Interrupted {
            return Err(error);
        }
    };
    // SAFETY: a descriptor just opened that nothing else owns.
    #[allow(unsafe_code)]
    let file = unsafe { File::from_raw_fd(fd) };
    Ok(file)
}

fn c_path(path: &Path) -> io::Result<CString> {
    CString::new(path.as_os_str().as_bytes()).map_err(|_| io::ErrorKind::InvalidInput.into())
}

/// The result of a call that returns 0, or -1 and sets `errno`.
fn check(done: c_int) -> io::Result<()> {
    if done == 0 {
        Ok(())
    } else {
        Err(io::Error::last_os_error())
    }
}

#[cfg(test)]
mod tests {
    use std::process::Command;

    use super::*;

    /// A folder that hands an entry on to what is made in it.
    fn folder() -> tempfile::TempDir {
        let dir = tempfile::tempdir().expect("a folder");
        let status = Command::new("/bin/chmod")
            .args(["+a", "everyone allow read,file_inherit"])
            .arg(dir.path())
            .status();
        assert!(status.expect("chmod").success());
        dir
    }

    #[test]
    fn a_private_file_inherits_nothing_and_replaces_nothing() {
        let dir = folder();
        let ordinary = File::create(dir.path().join("ordinary")).expect("create");
        assert!(Acl::of(&ordinary).expect("read").is_some(), "inherited");
        let path = dir.path().join("private");
        let private = create_private(&path).expect("create");
        assert!(Acl::of(&private).expect("read").is_none());
        assert!(Acl::at(&path).expect("read").is_none());
        let mode = std::os::unix::fs::MetadataExt::mode(&private.metadata().expect("stat"));
        assert_eq!(mode & 0o777, 0o600);
        let again = create_private(&path).map(drop).expect_err("taken");
        assert_eq!(again.kind(), io::ErrorKind::AlreadyExists);
    }

    #[test]
    fn a_folder_that_denies_deleting_is_told_from_the_files_own_right() {
        let dir = tempfile::tempdir().expect("a folder");
        let plain = dir.path().join("plain");
        let allowed = dir.path().join("allowed");
        for path in [&plain, &allowed] {
            File::create(path).expect("create");
        }
        let chmod = |entry: &str, path: &Path| {
            let status = Command::new("/bin/chmod")
                .args(["+a", entry])
                .arg(path)
                .status();
            assert!(status.expect("chmod").success());
        };
        assert!(may_delete(&plain) && may_delete_from(dir.path()));
        chmod("everyone allow delete", &allowed);
        chmod("everyone deny delete_child", dir.path());
        assert!(!may_delete(&plain) && !may_delete_from(dir.path()));
        assert!(may_delete(&allowed));
        assert!(may_delete(&dir.path().join("missing")), "cannot be told");
        let cleared = Command::new("/bin/chmod")
            .args(["-R", "-N"])
            .arg(dir.path())
            .status();
        assert!(cleared.expect("chmod").success());
    }

    #[test]
    fn a_list_can_be_carried_over_and_removed() {
        let dir = folder();
        let old = File::create(dir.path().join("old")).expect("create");
        let list = Acl::of(&old).expect("read").expect("inherited");
        let new = create_private(&dir.path().join("new")).expect("create");
        list.set(&new).expect("set");
        assert!(Acl::of(&new).expect("read").is_some());
        remove(&new).expect("remove");
        assert!(Acl::of(&new).expect("read").is_none());
    }
}
