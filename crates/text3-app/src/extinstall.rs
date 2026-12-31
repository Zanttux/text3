//! Installing an extension package from a folder or a `.zip` file (#943,
//! ADR 0007). Everything in the source is untrusted.
//!
//! A package with text commands (#1209) also has its module at
//! `code/commands.wasm`, with a limit of its own; nothing else may be in
//! `code`.
//!
//! The source is checked whole and read into memory, only the files the
//! loader uses are written to a work folder of their own under
//! `extensions-staging/` beside `extensions/`, and that copy is what gets
//! validated, hashed and, by a rename, moved into `extensions/<id>/`. A
//! package being replaced is kept as `extensions/<id>.text3-kept` ([`KEPT`],
//! never a package id) until the new one is in place; the loader reads it
//! when `<id>` is missing ([`folder_of`]), so a crash at any point leaves
//! the old or the new package working. Nothing runs, nothing is fetched
//! and nothing outside these folders is written.
//!
//! The names of the files installed must be ASCII, and two names that
//! differ only in ASCII case are one. A file system that folds more than
//! that is caught by creating each file exclusively. A package copied into
//! `extensions/` by hand is not held to this.

use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use crate::recipes;
use crate::zipread::{self, MAX_ENTRIES, MAX_TOTAL, Refused};

/// The installed packages, in the settings folder.
pub const FOLDER: &str = "extensions";
/// Where a package is prepared: beside [`FOLDER`], on the same file
/// system.
pub const STAGING: &str = "extensions-staging";
/// The suffix of the package that is being replaced. The dot makes it no
/// package id, and it is not a name anyone gives a copy of their own.
pub const KEPT: &str = ".text3-kept";
/// A work folder this old was left by an install that no longer runs.
const STALE: Duration = Duration::from_secs(24 * 60 * 60);
/// The file beside [`FOLDER`] that an install locks while it moves folders
/// (the moves take milliseconds), and how long another one waits for it.
/// The system releases the lock when its process ends; the file stays.
const LOCK: &str = "extensions.lock";
const LOCK_WAIT: Duration = Duration::from_secs(5);
pub const MANIFEST: &str = "package.toml";
pub const MAX_PACKAGES: usize = 32;
/// The folder of a package's code, and the one file it may hold (#1209).
pub const CODE: &str = "code";
pub const MODULE: &str = "code/commands.wasm";
/// The module's own limit, the sandbox's (ADR 0007): not part of
/// [`MAX_TOTAL`], which the other files share.
pub const MAX_MODULE: usize = 4 * 1024 * 1024;
const MAX_ID: usize = 32;
/// A path inside a package, in bytes: each of its parents is compared, so
/// the work grows with the square of the length.
const MAX_PATH: usize = 255;
/// A `.zip` file itself: the unpacked limits and room for its records.
const MAX_ARCHIVE: usize = MAX_TOTAL + MAX_MODULE + 1024 * 1024;
/// The folders of a package and the files read in each.
const PARTS: [(&str, &str); 3] = [
    ("languages", ".language"),
    ("themes", ".theme"),
    ("recipes", recipes::SUFFIX),
];

/// SHA-256 of a package's installed files.
pub type Hash = [u8; 32];
/// A package's files by their `/`-separated path.
type Files = BTreeMap<String, Vec<u8>>;

/// A folder name usable as a package id: `[a-z0-9-]`, 1 to 32 characters.
pub fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= MAX_ID
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// A name Windows gives to a device, with any extension.
pub fn is_device_name(stem: &str) -> bool {
    let base = stem.split('.').next().unwrap_or_default();
    let base = base.trim_end_matches([' ', '.']).to_ascii_uppercase();
    if matches!(
        base.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
    ) {
        return true;
    }
    let digit = |rest: &str| {
        let mut chars = rest.chars();
        matches!(
            (chars.next(), chars.next()),
            (Some('0'..='9' | '¹' | '²' | '³'), None)
        )
    };
    ["COM", "LPT"]
        .iter()
        .any(|p| base.strip_prefix(p).is_some_and(digit))
}

/// Open `path` for reading if it is a regular file and not a link: no
/// following (`O_NOFOLLOW`) and no waiting on a pipe (`O_NONBLOCK`) on
/// Unix; the type is checked on the open handle. Its `depth` folders are
/// looked at again after the open, so one that became a link since the
/// listing is refused before anything is read. Not covered: a program that
/// swaps a folder and swaps it back around the open. It needs write access
/// to the folder, and what is read is only handled as data.
pub fn open_plain(path: &Path, depth: usize) -> io::Result<fs::File> {
    let mut options = fs::OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NONBLOCK | libc::O_NOFOLLOW);
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        // FILE_FLAG_OPEN_REPARSE_POINT: a link is opened itself, not its
        // target, and its attributes on the handle give it away.
        options.custom_flags(0x0020_0000);
    }
    let f = options.open(path)?;
    let meta = f.metadata()?;
    if !meta.is_file() {
        return Err(io::Error::other("not a regular file"));
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        // FILE_ATTRIBUTE_REPARSE_POINT
        if meta.file_attributes() & 0x400 != 0 {
            return Err(io::Error::other("a link"));
        }
    }
    for dir in path.ancestors().skip(1).take(depth) {
        if !fs::symlink_metadata(dir)?.is_dir() {
            return Err(io::Error::other("a link"));
        }
    }
    Ok(f)
}

/// Whether the loader reads the file at `path` of a package.
fn is_package_file(path: &str) -> bool {
    path == MANIFEST
        || path == MODULE
        || PARTS.iter().any(|(folder, suffix)| {
            path.strip_prefix(folder)
                .and_then(|p| p.strip_prefix('/'))
                .is_some_and(|name| {
                    // `._name` is macOS's metadata beside a file.
                    !name.contains('/')
                        && !name.starts_with("._")
                        && name.len() > suffix.len()
                        && name.ends_with(suffix)
                })
        })
}

/// Refuse whatever else is in `code`, or is that folder in other letters:
/// a disk that ignores case would take `Code/Commands.WASM` for the
/// module. What macOS leaves in a folder passes and is not installed.
fn check_code(path: &str, dir: bool) -> Result<(), Refused> {
    let (top, rest) = path
        .split_once('/')
        .map_or((path, None), |(t, r)| (t, Some(r)));
    let ok = !top.eq_ignore_ascii_case(CODE)
        || match rest {
            None => top == CODE && dir,
            Some(name) => {
                top == CODE
                    && !dir
                    && (path == MODULE
                        || name == ".DS_Store"
                        || (name.starts_with("._") && !name.contains('/')))
            }
        };
    if ok {
        Ok(())
    } else {
        Err(Refused::Entry(path.to_owned()))
    }
}

/// Where in an archive the package is, given its files: `""` for a
/// `package.toml` at the root, else the one top folder with one.
fn package_prefix(files: &[&str]) -> Option<String> {
    if files.contains(&MANIFEST) {
        return Some(String::new());
    }
    let tops: Vec<&str> = files
        .iter()
        .filter_map(|f| f.strip_suffix(MANIFEST)?.strip_suffix('/'))
        // What macOS's Archive Utility adds beside the folder.
        .filter(|top| !top.contains('/') && *top != "__MACOSX")
        .collect();
    match tops[..] {
        [top] => Some(format!("{top}/")),
        _ => None,
    }
}

/// The package's own module in an archive.
fn own_module(files: &[&str]) -> Option<String> {
    Some(package_prefix(files)? + MODULE)
}

/// A relative path that means the same, and only itself, everywhere: no
/// `..`, no absolute path or drive, no backslash, control character or
/// other character Windows refuses in a name, no trailing dot or space,
/// no device name; at most [`MAX_PATH`] bytes.
pub(crate) fn check_path(path: &str) -> Result<(), Refused> {
    let long = path.len() > MAX_PATH;
    let bad = long
        || path.split('/').any(|part| {
            part.is_empty()
                || part.ends_with(['.', ' '])
                || part.contains(|c: char| c.is_control() || "\\:<>\"|?*".contains(c))
                || is_device_name(part)
        });
    if bad {
        Err(Refused::Entry(path.to_owned()))
    } else {
        Ok(())
    }
}

/// The names seen, to refuse two that are one file on a system that
/// ignores case (ASCII only: see the module's notes).
#[derive(Default)]
pub(crate) struct Names {
    /// Folded path to the path as written, whether it is a directory and
    /// whether it had an entry of its own.
    seen: HashMap<String, (String, bool, bool)>,
}

impl Names {
    pub(crate) fn add(&mut self, path: &str, dir: bool) -> Result<(), Refused> {
        let parents = path.match_indices('/').map(|(at, _)| &path[..at]);
        for (name, is_dir, own) in parents.map(|p| (p, true, false)).chain([(path, dir, true)]) {
            let folded = name.to_ascii_lowercase();
            let seen = self
                .seen
                .entry(folded)
                .or_insert_with(|| (name.to_owned(), is_dir, false));
            if seen.0 != name || seen.1 != is_dir || (own && seen.2) {
                return Err(Refused::Duplicate(path.to_owned()));
            }
            seen.2 |= own;
        }
        Ok(())
    }
}

fn name_of(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// The package files of the folder `root`. Its own entries and those of
/// the package's three folders are all checked; links are not followed
/// and nothing but plain files and folders is accepted. Other folders are
/// not looked into.
fn from_folder(root: &Path) -> Result<Files, Refused> {
    let meta = fs::symlink_metadata(root).map_err(|_| Refused::Damaged)?;
    if meta.file_type().is_symlink() {
        return Err(Refused::Link(name_of(root)));
    }
    if !meta.is_dir() {
        return Err(Refused::Entry(name_of(root)));
    }
    let mut folder = Folder::default();
    folder.list(root, "")?;
    Ok(folder.files)
}

#[derive(Default)]
struct Folder {
    files: Files,
    names: Names,
    entries: usize,
    /// Bytes the listing says, and bytes read.
    listed: u64,
    read: usize,
}

impl Folder {
    fn list(&mut self, dir: &Path, prefix: &str) -> Result<(), Refused> {
        let read_dir = fs::read_dir(dir).map_err(|_| Refused::Damaged)?;
        let mut found = Vec::new();
        for entry in read_dir {
            found.push(entry.map_err(|_| Refused::Damaged)?.path());
            self.entries += 1;
            if self.entries > MAX_ENTRIES {
                return Err(Refused::TooMany);
            }
        }
        found.sort_unstable();
        for path in found {
            let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
                return Err(Refused::Entry(name_of(&path)));
            };
            let relative = format!("{prefix}{name}");
            let meta = fs::symlink_metadata(&path).map_err(|_| Refused::Damaged)?;
            if meta.file_type().is_symlink() {
                return Err(Refused::Link(relative));
            }
            if !meta.is_file() && !meta.is_dir() {
                return Err(Refused::Entry(relative));
            }
            check_path(&relative)?;
            self.names.add(&relative, meta.is_dir())?;
            check_code(&relative, meta.is_dir())?;
            if meta.is_dir() {
                let looked = name == CODE || PARTS.iter().any(|(f, _)| *f == name);
                if prefix.is_empty() && looked {
                    self.list(&path, &format!("{name}/"))?;
                }
                continue;
            }
            // The module has its own limit and takes no room from the rest.
            let module = relative == MODULE;
            let over = || match module {
                true => Refused::Apart(MODULE.to_owned()),
                false => Refused::TooBig,
            };
            if module {
                if meta.len() > MAX_MODULE as u64 {
                    return Err(over());
                }
            } else {
                self.listed = self.listed.saturating_add(meta.len());
                if self.listed > MAX_TOTAL as u64 {
                    return Err(over());
                }
            }
            if !is_package_file(&relative) {
                continue;
            }
            let depth = if prefix.is_empty() { 1 } else { 2 };
            let left = if module {
                MAX_MODULE
            } else {
                MAX_TOTAL - self.read
            };
            let mut data = Vec::new();
            open_plain(&path, depth)
                .and_then(|f| f.take(left as u64 + 1).read_to_end(&mut data))
                .map_err(|_| Refused::Entry(relative.clone()))?;
            if data.len() > left {
                return Err(over());
            }
            if !module {
                self.read += data.len();
            }
            self.files.insert(relative, data);
        }
        Ok(())
    }
}

/// The bytes of the `.zip` file the user chose.
fn read_archive(path: &Path) -> Result<Vec<u8>, Refused> {
    let mut options = fs::OpenOptions::new();
    options.read(true);
    // A pipe must not be waited on; the type is checked on the handle.
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NONBLOCK);
    }
    let file = options.open(path).map_err(|_| Refused::Damaged)?;
    if !file.metadata().map_err(|_| Refused::Damaged)?.is_file() {
        return Err(Refused::Damaged);
    }
    let mut data = Vec::new();
    file.take(MAX_ARCHIVE as u64 + 1)
        .read_to_end(&mut data)
        .map_err(|_| Refused::Damaged)?;
    if data.len() > MAX_ARCHIVE {
        return Err(Refused::TooBig);
    }
    Ok(data)
}

/// `demo (1)`, as a browser names a second download, is `demo`.
fn without_copy_number(stem: &str) -> &str {
    stem.strip_suffix(')')
        .and_then(|s| s.rsplit_once('('))
        .filter(|(_, n)| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
        .map_or(stem, |(name, _)| name.strip_suffix(' ').unwrap_or(name))
}

/// The package in a `.zip` file and its id: `package.toml` at the root
/// (the id is the file's name) or in one top folder (the folder's name).
/// `None` when there is no such place. The flag says the id is the file's.
fn from_archive(path: &Path) -> Result<Option<(String, bool, Files)>, Refused> {
    let data = read_archive(path)?;
    let mut names = Names::default();
    let apart = zipread::Apart {
        pick: own_module,
        max: MAX_MODULE,
    };
    let entries = zipread::read_apart(&data, Some(apart), |name, dir| {
        check_path(name)?;
        names.add(name, dir)
    })?;
    let paths = entries.iter().filter(|e| !e.dir);
    let paths: Vec<&str> = paths.map(|e| e.path.as_str()).collect();
    let Some(prefix) = package_prefix(&paths) else {
        return Ok(None);
    };
    let (id, from_file) = match prefix.strip_suffix('/') {
        Some(top) => (top.to_owned(), false),
        None => {
            let name = name_of(path);
            let stem = match name
                .len()
                .checked_sub(4)
                .and_then(|at| name.split_at_checked(at))
            {
                Some((stem, ext)) if ext.eq_ignore_ascii_case(".zip") => stem.to_owned(),
                _ => name,
            };
            (without_copy_number(&stem).to_owned(), true)
        }
    };
    let mut files = Files::new();
    for e in entries {
        let Some(relative) = e.path.strip_prefix(&prefix) else {
            continue;
        };
        check_code(relative, e.dir)?;
        if !e.dir && is_package_file(relative) {
            files.insert(relative.to_owned(), e.data);
        }
    }
    Ok(Some((id, from_file, files)))
}

/// SHA-256 over the files in path order: each path, a zero byte, the
/// length as 8 bytes little-endian, the bytes.
fn hash(files: &Files) -> Hash {
    let mut context = aws_lc_rs::digest::Context::new(&aws_lc_rs::digest::SHA256);
    for (path, data) in files {
        context.update(path.as_bytes());
        context.update(&[0]);
        context.update(&(data.len() as u64).to_le_bytes());
        context.update(data);
    }
    let mut out = [0; 32];
    out.copy_from_slice(context.finish().as_ref());
    out
}

/// The hash of the package in the folder `dir`, unless it cannot be read.
pub fn hash_folder(dir: &Path) -> Option<Hash> {
    from_folder(dir).ok().map(|files| hash(&files))
}

/// Where the package `id` of the extensions folder is: `<id>`, or the
/// [`KEPT`] one when a replacement stopped half way.
pub fn folder_of(extensions: &Path, id: &str) -> Option<PathBuf> {
    let live = extensions.join(id);
    if fs::symlink_metadata(&live).is_ok() {
        return Some(live);
    }
    let kept = extensions.join(format!("{id}{KEPT}"));
    // A plain file of that name is no package.
    fs::symlink_metadata(&kept)
        .is_ok_and(|m| !m.is_file())
        .then_some(kept)
}

/// The ids of the package folders in `extensions`.
fn installed_ids(extensions: &Path) -> std::collections::BTreeSet<String> {
    let Ok(entries) = fs::read_dir(extensions) else {
        return Default::default();
    };
    entries
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .filter_map(|e| {
            let name = e.file_name().into_string().ok()?;
            let id = name.strip_suffix(KEPT).unwrap_or(&name);
            valid_id(id).then(|| id.to_owned())
        })
        .collect()
}

/// What the user chose.
#[derive(Debug, Clone)]
pub enum Source {
    Folder(PathBuf),
    Archive(PathBuf),
}

/// Why nothing was installed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error<E> {
    Refused(Refused),
    /// No `package.toml` at the root or in one top folder of the archive.
    NoManifest,
    /// The folder's name is no package id.
    BadId,
    /// The `.zip` file's name is no package id.
    BadFileName,
    /// [`MAX_PACKAGES`] are installed.
    TooManyPackages,
    /// The files could not be written.
    Write,
    /// The loader's own check of the copy failed.
    Invalid(E),
}

/// What is installed under the same id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Installed {
    Nothing,
    /// The very same files.
    Same,
    /// Another version in `folder`; no hash when it cannot be read.
    Other {
        folder: PathBuf,
        hash: Option<Hash>,
    },
}

/// A checked copy waiting to be installed. Dropping it removes the copy.
#[derive(Debug)]
pub struct Prepared<M> {
    pub id: String,
    /// What the check of the copy returned.
    pub meta: M,
    pub hash: Hash,
    pub installed: Installed,
    config: PathBuf,
    work: PathBuf,
}

impl<M> Drop for Prepared<M> {
    fn drop(&mut self) {
        discard(&self.config, &self.work);
    }
}

fn discard(config: &Path, work: &Path) {
    let _ = remove_any(work);
    // Only if nothing else is in it.
    let _ = fs::remove_dir(config.join(STAGING));
}

/// Remove a file, a link (not what it points to) or a folder with what is
/// in it; nothing there is fine.
fn remove_any(path: &Path) -> io::Result<()> {
    match fs::symlink_metadata(path) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e),
        // Does not follow links inside.
        Ok(m) if m.is_dir() => fs::remove_dir_all(path),
        Ok(_) => fs::remove_file(path).or_else(|_| fs::remove_dir(path)),
    }
}

/// Whether `path` was last changed more than `age` ago. A time that cannot
/// be read, or one in the future, is not old.
fn older_than(path: &Path, age: Duration) -> bool {
    fs::symlink_metadata(path)
        .and_then(|m| m.modified())
        .is_ok_and(|t| t.elapsed().is_ok_and(|e| e > age))
}

/// Remove what installs that no longer run left in `staging`. Another
/// install may be using the newer folders. What cannot be removed stays.
fn remove_stale(staging: &Path) {
    let Ok(meta) = fs::symlink_metadata(staging) else {
        return;
    };
    if !meta.is_dir() {
        // A file or a link where the folder belongs; not what it points to.
        let _ = remove_any(staging);
        return;
    }
    for entry in fs::read_dir(staging).into_iter().flatten().flatten() {
        if older_than(&entry.path(), STALE) {
            let _ = remove_any(&entry.path());
        }
    }
}

/// A new folder of this install's own in `staging`: a name nobody can
/// guess, created only if it is not there.
fn work_folder(staging: &Path) -> io::Result<PathBuf> {
    let mut random = [0; 16];
    aws_lc_rs::rand::fill(&mut random).map_err(|_| io::Error::other("no random numbers"))?;
    let name: String = random.iter().map(|b| format!("{b:02x}")).collect();
    let work = staging.join(name);
    let mut tries = 0;
    loop {
        match fs::create_dir_all(staging).and_then(|()| fs::create_dir(&work)) {
            // Another install may remove the empty staging folder at any
            // moment, and each system says so in its own way (not found,
            // already exists, invalid argument, access denied). An error
            // that stays is reported, after some 200 ms.
            Err(_) if tries < 200 => {
                tries += 1;
                std::thread::sleep(Duration::from_millis(1));
            }
            result => return result.map(|()| work),
        }
    }
}

/// Held while folders are moved, so that two installs do not move at once.
/// Closing the file releases it.
struct Lock {
    _file: fs::File,
}

impl Lock {
    fn take(config: &Path) -> io::Result<Self> {
        Self::take_within(config, LOCK_WAIT)
    }

    /// A link, a folder or anything but a plain file at the path is
    /// refused.
    fn take_within(config: &Path, wait: Duration) -> io::Result<Self> {
        let path = config.join(LOCK);
        let mut options = fs::OpenOptions::new();
        options.read(true).write(true).create(true).truncate(false);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.custom_flags(libc::O_NONBLOCK | libc::O_NOFOLLOW);
        }
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            // FILE_FLAG_OPEN_REPARSE_POINT, as in [`open_plain`].
            options.custom_flags(0x0020_0000);
        }
        let file = options.open(&path)?;
        if !file.metadata()?.is_file() || is_link(&path) {
            return Err(io::Error::other("the lock is not a plain file"));
        }
        let end = Instant::now() + wait;
        loop {
            match file.try_lock() {
                Ok(()) => return Ok(Lock { _file: file }),
                Err(fs::TryLockError::Error(e)) => return Err(e),
                Err(fs::TryLockError::WouldBlock) if Instant::now() < end => {
                    std::thread::sleep(Duration::from_millis(20));
                }
                Err(fs::TryLockError::WouldBlock) => {
                    return Err(io::Error::other("another install does not finish"));
                }
            }
        }
    }
}

/// How long Remove waits for an install that is running: it runs on the UI
/// thread, like the sidebar's Move to Trash.
const REMOVE_WAIT: Duration = Duration::from_millis(200);

/// Why [`remove`] did not remove, or not all of it.
#[derive(Debug)]
pub enum RemoveError {
    /// Not a package folder, or a link.
    NotPackage,
    /// Another Text³ is installing, or the folder cannot be written.
    Locked,
    /// The system's trash (or the disk) says no.
    Trash(io::Error),
}

/// Move the package `id` to the trash (#945), with what a replacement that
/// stopped half way kept: that goes first, or it would be the package
/// again. Links are refused, never followed.
pub fn remove(
    config: &Path,
    id: &str,
    trash: impl Fn(&Path) -> io::Result<()>,
) -> Result<(), RemoveError> {
    let extensions = config.join(FOLDER);
    let live = extensions.join(id);
    if !valid_id(id) || is_link(&extensions) || is_link(&live) {
        return Err(RemoveError::NotPackage);
    }
    let _lock = Lock::take_within(config, REMOVE_WAIT).map_err(|_| RemoveError::Locked)?;
    for path in [extensions.join(format!("{id}{KEPT}")), live] {
        match fs::symlink_metadata(&path) {
            Ok(m) if m.is_dir() => trash(&path).map_err(RemoveError::Trash)?,
            Ok(_) => {}
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => return Err(RemoveError::Trash(e)),
        }
    }
    Ok(())
}

/// Flush a folder's entries, where the system can.
fn sync_dir(dir: &Path) -> io::Result<()> {
    if cfg!(unix) {
        fs::File::open(dir)?.sync_all()?;
    }
    Ok(())
}

fn write_files(root: &Path, files: &Files) -> io::Result<()> {
    fs::create_dir(root)?;
    for (path, data) in files {
        let path = root.join(path);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)?;
        file.write_all(data)?;
        file.sync_all()?;
    }
    for folder in PARTS.map(|(folder, _)| folder).into_iter().chain([CODE]) {
        if root.join(folder).is_dir() {
            sync_dir(&root.join(folder))?;
        }
    }
    sync_dir(root)
}

/// Check `source` and copy its package to a work folder of its own under
/// the staging folder of `config` (the settings folder), removing what
/// installs long gone left there.
/// `check` gets the folder that holds only `<id>/` and the id, and judges
/// the copy. Nothing under `extensions/` changes.
pub fn prepare<M, E>(
    config: &Path,
    source: &Source,
    check: impl FnOnce(&Path, &str) -> Result<M, E>,
) -> Result<Prepared<M>, Error<E>> {
    let (id, from_file, files) = match source {
        Source::Folder(dir) => (
            name_of(dir),
            false,
            from_folder(dir).map_err(Error::Refused)?,
        ),
        Source::Archive(file) => from_archive(file)
            .map_err(Error::Refused)?
            .ok_or(Error::NoManifest)?,
    };
    if !valid_id(&id) || is_device_name(&id) {
        return Err(if from_file {
            Error::BadFileName
        } else {
            Error::BadId
        });
    }
    if let Some(path) = files.keys().find(|path| !path.is_ascii()) {
        return Err(Error::Refused(Refused::Entry(path.clone())));
    }
    let extensions = config.join(FOLDER);
    // The loader does not follow it, and nothing is written through it.
    if is_link(&extensions) {
        return Err(Error::Refused(Refused::Link(FOLDER.to_owned())));
    }
    let staging = config.join(STAGING);
    remove_stale(&staging);
    let work = work_folder(&staging).map_err(|_| Error::Write)?;
    let checked = check_copy(&extensions, &work, &id, &files, check);
    match checked {
        Ok((meta, hash, installed)) => Ok(Prepared {
            id,
            meta,
            hash,
            installed,
            config: config.to_owned(),
            work,
        }),
        Err(e) => {
            discard(config, &work);
            Err(e)
        }
    }
}

fn is_link(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|m| m.file_type().is_symlink())
}

fn check_copy<M, E>(
    extensions: &Path,
    work: &Path,
    id: &str,
    files: &Files,
    check: impl FnOnce(&Path, &str) -> Result<M, E>,
) -> Result<(M, Hash, Installed), Error<E>> {
    let copy = work.join(id);
    write_files(&copy, files).map_err(|_| Error::Write)?;
    let meta = check(work, id).map_err(Error::Invalid)?;
    // The whole of what was read, or nothing.
    let hash = hash(files);
    if hash_folder(&copy) != Some(hash) {
        return Err(Error::Write);
    }
    let installed = match folder_of(extensions, id) {
        None if installed_ids(extensions).len() >= MAX_PACKAGES => {
            return Err(Error::TooManyPackages);
        }
        None => Installed::Nothing,
        Some(folder) => {
            // A file of that name is the user's, not a package.
            if fs::metadata(&folder).is_ok_and(|m| !m.is_dir()) {
                return Err(Error::Write);
            }
            match hash_folder(&folder) {
                Some(old) if old == hash => Installed::Same,
                old => Installed::Other { folder, hash: old },
            }
        }
    };
    Ok((meta, hash, installed))
}

/// Why [`commit`] installed nothing.
#[derive(Debug)]
pub enum CommitError {
    /// What is installed is no longer what was shown.
    Changed,
    Write(io::Error),
}

impl From<io::Error> for CommitError {
    fn from(e: io::Error) -> Self {
        Self::Write(e)
    }
}

/// Move the checked copy into `extensions/<id>/`, replacing what is there.
/// The copy must still be the one that was hashed, and what it replaces
/// the one that was there then. On an error the old package stays.
pub fn commit<M>(prepared: Prepared<M>) -> Result<(), CommitError> {
    commit_with(prepared, |from, to| fs::rename(from, to))
}

fn commit_with<M>(
    prepared: Prepared<M>,
    mut rename: impl FnMut(&Path, &Path) -> io::Result<()>,
) -> Result<(), CommitError> {
    let extensions = prepared.config.join(FOLDER);
    if is_link(&extensions) {
        return Err(io::Error::other("the extensions folder is a link").into());
    }
    fs::create_dir_all(&extensions)?;
    let _lock = Lock::take(&prepared.config)?;
    let live = extensions.join(&prepared.id);
    let kept = extensions.join(format!("{}{KEPT}", prepared.id));
    let there = |p: &Path| fs::symlink_metadata(p).is_ok();
    // Left by an earlier replacement: the package itself when it stopped
    // half way, else a leftover.
    if let Ok(found) = fs::symlink_metadata(&kept) {
        if !there(&live) && !found.is_file() {
            rename(&kept, &live)?;
        } else {
            rename(&kept, &prepared.work.join("stale"))?;
        }
    }
    // What the dialog said about the installed package still holds.
    let installed = there(&live).then(|| hash_folder(&live));
    let shown = match &prepared.installed {
        Installed::Nothing => None,
        Installed::Same => Some(Some(prepared.hash)),
        Installed::Other { hash, .. } => Some(*hash),
    };
    if installed != shown {
        return Err(CommitError::Changed);
    }
    let copy = prepared.work.join(&prepared.id);
    if hash_folder(&copy) != Some(prepared.hash) {
        return Err(io::Error::other("the copy changed").into());
    }
    if there(&live) {
        rename(&live, &kept)?;
    }
    if let Err(e) = rename(&copy, &live) {
        // If this fails too, the loader still reads the kept one.
        if there(&kept) && !there(&live) {
            let _ = rename(&kept, &live);
        }
        return Err(e.into());
    }
    // The new package is in place whatever happens from here.
    let _ = sync_dir(&extensions);
    if there(&kept) {
        let _ = rename(&kept, &prepared.work.join("removed"));
    }
    Ok(())
}

#[cfg(test)]
#[path = "extinstall_tests.rs"]
mod tests;
