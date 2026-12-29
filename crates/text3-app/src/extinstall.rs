//! Installing an extension package from a folder or a `.zip` file (#943,
//! ADR 0007). Everything in the source is untrusted.
//!
//! The source is checked whole and read into memory, only the files the
//! loader uses are written to `extensions-staging/` beside `extensions/`,
//! and that copy is what gets validated, hashed and, by a rename, moved
//! into `extensions/<id>/`. A package being replaced is kept as
//! `extensions/<id>.old` until the new one is in place; the loader reads
//! it when `<id>` is missing ([`folder_of`]), so a crash at any point
//! leaves the old or the new package working. Nothing runs, nothing is
//! fetched and nothing outside these folders is written.

use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

use caseless::Caseless;
use unicode_normalization::UnicodeNormalization;

use crate::recipes;
use crate::zipread::{self, MAX_ENTRIES, MAX_TOTAL, Refused};

/// The installed packages, in the settings folder.
pub const FOLDER: &str = "extensions";
/// Where a package is prepared: beside [`FOLDER`], on the same file
/// system.
pub const STAGING: &str = "extensions-staging";
/// The suffix of a package that is being replaced.
pub const OLD: &str = ".old";
pub const MANIFEST: &str = "package.toml";
pub const MAX_PACKAGES: usize = 32;
const MAX_ID: usize = 32;
/// A path inside a package, in bytes: each of its parents is compared, so
/// the work grows with the square of the length.
const MAX_PATH: usize = 255;
/// A `.zip` file itself: the unpacked limit and room for its records.
const MAX_ARCHIVE: usize = MAX_TOTAL + 1024 * 1024;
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
    if matches!(base.as_str(), "CON" | "PRN" | "AUX" | "NUL") {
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

/// A relative path that means the same, and only itself, everywhere: no
/// `..`, no absolute path or drive, no backslash, control character,
/// trailing dot or space, or device name; at most [`MAX_PATH`] bytes.
fn check_path(path: &str) -> Result<(), Refused> {
    let long = path.len() > MAX_PATH;
    let bad = long
        || path.split('/').any(|part| {
            part.is_empty()
                || part.ends_with(['.', ' '])
                || part.contains(|c: char| c == '\\' || c == ':' || c.is_control())
                || is_device_name(part)
        });
    if bad {
        Err(Refused::Entry(path.to_owned()))
    } else {
        Ok(())
    }
}

/// The names seen, to refuse two that are one file on a system that
/// ignores case or Unicode normalisation.
#[derive(Default)]
struct Names {
    /// Folded path to the path as written, whether it is a directory and
    /// whether it had an entry of its own.
    seen: HashMap<String, (String, bool, bool)>,
}

impl Names {
    fn add(&mut self, path: &str, dir: bool) -> Result<(), Refused> {
        let parents = path.match_indices('/').map(|(at, _)| &path[..at]);
        for (name, is_dir, own) in parents.map(|p| (p, true, false)).chain([(path, dir, true)]) {
            let folded: String = name.nfd().default_case_fold().nfd().collect();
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
            if meta.is_dir() {
                if prefix.is_empty() && PARTS.iter().any(|(f, _)| *f == name) {
                    self.list(&path, &format!("{name}/"))?;
                }
                continue;
            }
            self.listed = self.listed.saturating_add(meta.len());
            if self.listed > MAX_TOTAL as u64 {
                return Err(Refused::TooBig);
            }
            if !is_package_file(&relative) {
                continue;
            }
            let depth = if prefix.is_empty() { 1 } else { 2 };
            let mut data = Vec::new();
            open_plain(&path, depth)
                .and_then(|f| {
                    f.take((MAX_TOTAL - self.read) as u64 + 1)
                        .read_to_end(&mut data)
                })
                .map_err(|_| Refused::Entry(relative.clone()))?;
            if data.len() > MAX_TOTAL - self.read {
                return Err(Refused::TooBig);
            }
            self.read += data.len();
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

/// The package in a `.zip` file and its id: `package.toml` at the root
/// (the id is the file's name) or in one top folder (the folder's name).
/// `None` when there is no such place.
fn from_archive(path: &Path) -> Result<Option<(String, Files)>, Refused> {
    let data = read_archive(path)?;
    let mut names = Names::default();
    let entries = zipread::read(&data, |name, dir| {
        check_path(name)?;
        names.add(name, dir)
    })?;
    let tops: Vec<&str> = entries
        .iter()
        .filter(|e| !e.dir)
        .filter_map(|e| e.path.strip_suffix(MANIFEST)?.strip_suffix('/'))
        // What macOS's Archive Utility adds beside the folder.
        .filter(|top| !top.contains('/') && *top != "__MACOSX")
        .collect();
    let (id, prefix) = if entries.iter().any(|e| !e.dir && e.path == MANIFEST) {
        let name = name_of(path);
        let stem = match name
            .len()
            .checked_sub(4)
            .and_then(|at| name.split_at_checked(at))
        {
            Some((stem, ext)) if ext.eq_ignore_ascii_case(".zip") => stem.to_owned(),
            _ => name,
        };
        (stem, String::new())
    } else if let [top] = tops[..] {
        (top.to_owned(), format!("{top}/"))
    } else {
        return Ok(None);
    };
    let files = entries
        .into_iter()
        .filter(|e| !e.dir)
        .filter_map(|e| {
            let relative = e.path.strip_prefix(&prefix)?.to_owned();
            is_package_file(&relative).then_some((relative, e.data))
        })
        .collect();
    Ok(Some((id, files)))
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

/// Where the package `id` of the extensions folder is: `<id>`, or
/// `<id>.old` when a replacement stopped half way.
pub fn folder_of(extensions: &Path, id: &str) -> Option<PathBuf> {
    [id.to_owned(), format!("{id}{OLD}")]
        .into_iter()
        .map(|name| extensions.join(name))
        .find(|p| fs::symlink_metadata(p).is_ok())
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
            let id = name.strip_suffix(OLD).unwrap_or(&name);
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
    BadId,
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
    for (folder, _) in PARTS {
        if root.join(folder).is_dir() {
            sync_dir(&root.join(folder))?;
        }
    }
    sync_dir(root)
}

/// Check `source` and copy its package to the staging folder of `config`
/// (the settings folder), removing what an earlier install left there.
/// `check` gets the folder that holds only `<id>/` and the id, and judges
/// the copy. Nothing under `extensions/` changes.
pub fn prepare<M, E>(
    config: &Path,
    source: &Source,
    check: impl FnOnce(&Path, &str) -> Result<M, E>,
) -> Result<Prepared<M>, Error<E>> {
    let (id, files) = match source {
        Source::Folder(dir) => (name_of(dir), from_folder(dir).map_err(Error::Refused)?),
        Source::Archive(file) => from_archive(file)
            .map_err(Error::Refused)?
            .ok_or(Error::NoManifest)?,
    };
    if !valid_id(&id) || is_device_name(&id) {
        return Err(Error::BadId);
    }
    let extensions = config.join(FOLDER);
    // The loader does not follow it, and nothing is written through it.
    if fs::symlink_metadata(&extensions).is_ok_and(|m| m.file_type().is_symlink()) {
        return Err(Error::Refused(Refused::Link(FOLDER.to_owned())));
    }
    let staging = config.join(STAGING);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let work = staging.join(format!("{}-{nanos}", std::process::id()));
    remove_any(&staging)
        .and_then(|()| fs::create_dir_all(&work))
        .map_err(|_| Error::Write)?;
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
    let hash = hash_folder(&copy).ok_or(Error::Write)?;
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

/// Move the checked copy into `extensions/<id>/`, replacing what is there.
/// The copy must still be the one that was hashed. On an error the old
/// package stays.
pub fn commit<M>(prepared: Prepared<M>) -> io::Result<()> {
    commit_with(prepared, |from, to| fs::rename(from, to))
}

fn commit_with<M>(
    prepared: Prepared<M>,
    mut rename: impl FnMut(&Path, &Path) -> io::Result<()>,
) -> io::Result<()> {
    let copy = prepared.work.join(&prepared.id);
    if hash_folder(&copy) != Some(prepared.hash) {
        return Err(io::Error::other("the copy changed"));
    }
    let extensions = prepared.config.join(FOLDER);
    fs::create_dir_all(&extensions)?;
    let live = extensions.join(&prepared.id);
    let old = extensions.join(format!("{}{OLD}", prepared.id));
    let there = |p: &Path| fs::symlink_metadata(p).is_ok();
    if there(&live) {
        // One left by an earlier replacement; `live` is the one in use.
        if there(&old) {
            rename(&old, &prepared.work.join("stale"))?;
        }
        rename(&live, &old)?;
    }
    if let Err(e) = rename(&copy, &live) {
        // If this fails too, the loader still reads `<id>.old`.
        if there(&old) && !there(&live) {
            let _ = rename(&old, &live);
        }
        return Err(e);
    }
    // The new package is in place whatever happens from here.
    let _ = sync_dir(&extensions);
    if there(&old) {
        let _ = rename(&old, &prepared.work.join("removed"));
    }
    Ok(())
}

#[cfg(test)]
#[path = "extinstall_tests.rs"]
mod tests;
