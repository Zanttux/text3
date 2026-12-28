//! Local history: a copy of each saved version of a file, kept on this
//! computer for a limited time so earlier versions can be compared or
//! restored.
//!
//! Layout: `<root>/<16 hex digits>/` per file (a hash of its path), holding
//! `path` (the file's path as UTF-8) and one `<unix millis>.v` file per
//! version with the exact saved bytes. Directories are owner-only on Unix
//! and versions are written atomically. Nothing is encrypted.
//!
//! Clearing history is two steps so the UI thread never waits on disk:
//! [`HistoryStore::begin_purge`] only bumps a generation counter and
//! notes the time, and the files are deleted by whichever call next takes
//! the store lock (usually [`HistoryStore::finish_purge`] on a background
//! thread). A record made for an earlier generation, e.g. one still queued
//! behind a slow save, is skipped, so cleared history does not come back;
//! a record made after the request first finishes the deletion, so it is
//! never deleted.
//!
//! A clear deletes every file in the history folders whose modification
//! time is before the request time, whatever its name, and every file
//! modified more than 5 s after the deletion began (no save made after
//! the request can be dated in the future, so a version written while the
//! clock was fast goes too), then the folders left empty.
//! Other instances share the folders but not the lock, so a version one
//! of them saves while the deletion runs is kept. Edges: file times are
//! coarser than the clock (one timer tick, a few milliseconds up to about
//! 16 ms on Linux and Windows; 1 s on HFS+, 2 s on FAT), so a version
//! another instance saves within that long after the request may be
//! deleted with it. A version this process was writing when the request
//! came is deleted right after it is written.
//!
//! `finish_purge` first writes a marker file `clearing/<pid>-<nanos>`
//! under the root, named by the request time and removed once the
//! deletion is done; each clear has its own, so concurrent clears in two
//! instances never remove each other's. Opening the store lists only that
//! small folder, never the whole history. A clear cut off by the end of the process
//! is then still pending (hidden, then finished by
//! [`HistoryStore::resume_purge`] or the next record) at the next
//! [`HistoryStore::open`], in this or another instance, deleting what is
//! older than the latest marker found. A failed clear is reported once,
//! by `finish_purge` (or `resume_purge` for an inherited one); it never
//! stops later versions from being recorded.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use crate::file::{write_atomic, write_new};

/// Files larger than this are not copied into history.
pub const MAX_FILE_BYTES: u64 = 10 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Retention {
    pub max_versions: usize,
    pub max_age: Duration,
}

impl Default for Retention {
    fn default() -> Self {
        Self {
            max_versions: 50,
            max_age: Duration::from_secs(30 * 24 * 3600),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Version {
    pub saved: SystemTime,
    pub size: u64,
    file: PathBuf,
}

impl Version {
    /// # Errors
    ///
    /// Fails when the version file cannot be read, e.g. it was pruned or cleared
    /// after it was listed.
    pub fn read(&self) -> io::Result<Vec<u8>> {
        fs::read(&self.file)
    }
}

#[derive(Debug, Clone)]
pub struct HistoryStore {
    root: PathBuf,
    /// Serializes writes from this process (clones share it), so two
    /// saves recorded at once cannot interleave their versions. Holds the
    /// errors of clears not reported yet.
    lock: Arc<Mutex<ClearErrors>>,
    /// Bumped by each request to clear history (see the module docs).
    generation: Arc<AtomicU64>,
    /// The generation the files were last cleared for; changed only
    /// under `lock`. Below `generation` while a clear is pending.
    purged: Arc<AtomicU64>,
    /// When the latest clear was asked for, in unix nanoseconds.
    requested: Arc<AtomicU64>,
    /// The time of the latest finished clear, in unix nanoseconds.
    cleared: Arc<AtomicU64>,
    /// Clears left pending by processes that ended while deleting (their
    /// markers, found at open) and the latest of their times.
    inherited: Option<(u64, Arc<[PathBuf]>)>,
}

/// The first error of each kind of clear, until it is reported.
#[derive(Debug, Default)]
struct ClearErrors {
    /// Of a clear asked for in this process ([`HistoryStore::finish_purge`]).
    asked: Option<io::Error>,
    /// Of a clear inherited at open ([`HistoryStore::resume_purge`]).
    inherited: Option<io::Error>,
}

/// The folder in the root holding a marker per clear that is deleting
/// files: `<pid>-<request time in unix nanoseconds>`.
const CLEARING: &str = "clearing";

/// How far in the future a file's time may be and still count as saved
/// after a clear (clocks of other instances or file systems that differ a
/// little); anything later was dated by a fast clock and is deleted.
const FUTURE_SLACK: Duration = Duration::from_secs(5);

fn unix_millis(t: SystemTime) -> u128 {
    t.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis())
}

fn unix_nanos(t: SystemTime) -> u64 {
    t.duration_since(UNIX_EPOCH)
        .map_or(0, |d| u64::try_from(d.as_nanos()).unwrap_or(u64::MAX))
}

/// A missing file or folder counts as deleted.
fn gone(r: io::Result<()>) -> io::Result<()> {
    match r {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        r => r,
    }
}

/// The clear markers under `root` and the latest request time among
/// them. A marker whose name has no readable time uses its modification
/// time. Lists only the marker folder, usually absent.
fn find_markers(root: &Path) -> Option<(u64, Arc<[PathBuf]>)> {
    let mut latest = None;
    let mut markers = Vec::new();
    for entry in fs::read_dir(root.join(CLEARING)).ok()?.flatten() {
        let name = entry.file_name();
        let at = name
            .to_str()
            .and_then(|n| n.rsplit('-').next())
            .and_then(|t| t.parse().ok())
            .or_else(|| entry.metadata().ok()?.modified().ok().map(unix_nanos))
            .unwrap_or(0);
        latest = latest.max(Some(at));
        markers.push(entry.path());
    }
    latest.map(|at| (at, markers.into()))
}

/// Delete from a file's history folder every file last modified before
/// `before` (unix nanoseconds) or after `future`; folders inside are left
/// alone. The folder goes too once nothing is left in it.
fn delete_older(dir: &Path, before: u64, future: SystemTime) -> io::Result<()> {
    let cutoff = UNIX_EPOCH + Duration::from_nanos(before);
    let (mut first, mut kept) = (None, false);
    for entry in fs::read_dir(dir)? {
        let result = entry.and_then(|entry| {
            if entry.file_type()?.is_dir() {
                kept = true;
                return Ok(());
            }
            let modified = entry.metadata()?.modified()?;
            if modified < cutoff || modified > future {
                fs::remove_file(entry.path())
            } else {
                kept = true;
                Ok(())
            }
        });
        if let Err(e) = gone(result) {
            first.get_or_insert(e);
        }
    }
    if !kept && first.is_none() {
        // Fails only if another instance just wrote into it: kept then.
        let _ = fs::remove_dir(dir);
    }
    first.map_or(Ok(()), Err)
}

/// The path that can still be resolved after the file itself disappears.
fn missing_path(path: &Path) -> PathBuf {
    path.parent()
        .zip(path.file_name())
        .and_then(|(parent, name)| parent.canonicalize().ok().map(|p| p.join(name)))
        .unwrap_or_else(|| path.to_owned())
}

/// Keep the same identity after the file disappears while its parent still
/// exists. Canonicalizing the full path first preserves existing history keys.
fn history_path(path: &Path) -> PathBuf {
    path.canonicalize().unwrap_or_else(|_| missing_path(path))
}

fn key(path: &Path) -> String {
    let canonical = history_path(path);
    raw_key(&canonical)
}

fn raw_key(path: &Path) -> String {
    let bytes = path.to_string_lossy();
    let hash = bytes.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    });
    format!("{hash:016x}")
}

#[cfg(unix)]
fn private_dir(dir: &Path) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(dir, fs::Permissions::from_mode(0o700))
}

#[cfg(not(unix))]
fn private_dir(_: &Path) -> io::Result<()> {
    Ok(())
}

#[cfg(unix)]
fn private_file() -> Option<fs::Permissions> {
    use std::os::unix::fs::PermissionsExt;
    Some(fs::Permissions::from_mode(0o600))
}

#[cfg(not(unix))]
fn private_file() -> Option<fs::Permissions> {
    None
}

impl HistoryStore {
    /// # Errors
    ///
    /// Fails when `root` cannot be created or (on Unix) made owner-only.
    pub fn open(root: impl Into<PathBuf>) -> io::Result<Self> {
        let root = root.into();
        fs::create_dir_all(&root)?;
        private_dir(&root)?;
        // Clears cut off last time stay pending: hidden now, finished by
        // the first call that takes the lock.
        let inherited = find_markers(&root);
        Ok(Self {
            root,
            lock: Arc::default(),
            generation: Arc::new(AtomicU64::new(u64::from(inherited.is_some()))),
            purged: Arc::default(),
            requested: Arc::default(),
            cleared: Arc::default(),
            inherited,
        })
    }

    /// The current generation, to pass to [`Self::record_save`] for a
    /// save made now. Changes when history is cleared.
    pub fn generation(&self) -> u64 {
        self.generation.load(Ordering::SeqCst)
    }

    /// Ask for all history to be cleared, without touching the disk:
    /// from now on the store lists nothing older, records made for an
    /// earlier generation are skipped, and the next call that takes the
    /// lock deletes the files.
    pub fn begin_purge(&self) {
        // The time is stored first, so a deletion that sees the new
        // generation always uses this request's time. In the tiny window
        // between the two, a record of this process that has already
        // passed its generation check may finish writing: its version is
        // dated after the request and kept, like any version saved at the
        // very moment of the request (see the module docs).
        self.requested
            .store(unix_nanos(SystemTime::now()), Ordering::SeqCst);
        self.generation.fetch_add(1, Ordering::SeqCst);
    }

    /// Whether a clear is waiting for its files to be deleted (also one
    /// inherited at open, see [`Self::resume_purge`]).
    pub fn purge_pending(&self) -> bool {
        self.purged.load(Ordering::SeqCst) < self.generation()
    }

    /// The time of the clears up to generation `want`: files modified
    /// before it are deleted. Generation 1 with markers found at open is
    /// only the inherited clears; a later one is asked for here.
    fn cutoff(&self, want: u64) -> u64 {
        let inherited = self.inherited.as_ref().map_or(0, |(at, _)| *at);
        if want == 1 && self.inherited.is_some() {
            inherited
        } else {
            self.requested.load(Ordering::SeqCst).max(inherited)
        }
    }

    fn marker(&self, at: u64) -> PathBuf {
        self.root
            .join(CLEARING)
            .join(format!("{}-{at}", std::process::id()))
    }

    /// Write a clear's marker. The marker folder is left in place after,
    /// so another instance's marker can never lose it.
    fn write_marker(marker: &Path) -> io::Result<()> {
        if let Some(dir) = marker.parent() {
            fs::create_dir_all(dir)?;
        }
        fs::write(marker, b"")
    }

    /// Take the store lock, first finishing a pending clear. Its error,
    /// if any, is kept in the guard until reported; the clear counts as
    /// done either way, so recording goes on.
    fn lock(&self) -> MutexGuard<'_, ClearErrors> {
        let mut guard = self.lock.lock().unwrap_or_else(PoisonError::into_inner);
        let want = self.generation();
        if self.purged.load(Ordering::SeqCst) < want {
            let only_inherited = want == 1 && self.inherited.is_some();
            let at = self.cutoff(want);
            let result = self.delete_all(at, !only_inherited);
            self.cleared.fetch_max(at, Ordering::SeqCst);
            self.purged.store(want, Ordering::SeqCst);
            if let Err(e) = result {
                if only_inherited {
                    guard.inherited.get_or_insert(e);
                } else {
                    guard.asked.get_or_insert(e);
                }
            }
        }
        guard
    }

    /// Delete from every file's history what was last modified before
    /// `at` (unix nanoseconds) or dated in the future. With `mark`, a
    /// marker of its own is kept meanwhile; markers found at open are removed too, as
    /// this covers them. A missing root or folder counts as deleted; after
    /// a failure the other folders are still deleted and the first error
    /// is returned.
    fn delete_all(&self, at: u64, mark: bool) -> io::Result<()> {
        let entries = match fs::read_dir(&self.root) {
            Ok(e) => e,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(e) => return Err(e),
        };
        let marker = self.marker(at);
        let mut first = if mark {
            gone(Self::write_marker(&marker)).err()
        } else {
            None
        };
        let future = SystemTime::now() + FUTURE_SLACK;
        for entry in entries {
            let result = entry.and_then(|entry| {
                if entry.file_type()?.is_dir() && entry.file_name() != CLEARING {
                    delete_older(&entry.path(), at, future)
                } else {
                    Ok(())
                }
            });
            if let Err(e) = gone(result) {
                first.get_or_insert(e);
            }
        }
        let inherited = self.inherited.iter().flat_map(|(_, m)| m.iter());
        let markers = inherited.chain(mark.then_some(&marker));
        for m in markers {
            if let Err(e) = gone(fs::remove_file(m)) {
                first.get_or_insert(e);
            }
        }
        first.map_or(Ok(()), Err)
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    fn dir_for(&self, path: &Path) -> PathBuf {
        self.root.join(key(path))
    }

    /// An alias is needed when the opened spelling cannot be reconstructed
    /// from the canonical file path after deletion (a file symlink or, on
    /// Windows, a filename with different case). Keep it beside the versions
    /// so clearing history also clears the lookup.
    fn remember_alias(&self, path: &Path, dir: &Path) -> io::Result<()> {
        let alias = missing_path(path);
        if alias != history_path(path) {
            write_atomic(
                &dir.join(format!("alias-{}", raw_key(&alias))),
                alias.to_string_lossy().as_bytes(),
                private_file(),
            )?;
        }
        Ok(())
    }

    /// Only used for a missing file whose direct key has no history. The
    /// alias content guards against a hash collision and stale metadata.
    fn aliased_dir(&self, path: &Path) -> io::Result<Option<PathBuf>> {
        let alias = missing_path(path);
        let marker = format!("alias-{}", raw_key(&alias));
        // Older history folders have no alias marker. A dangling symlink
        // still tells us its target, even though canonicalize now fails.
        let symlink_target = fs::read_link(path).ok().map(|target| {
            let target = if target.is_absolute() {
                target
            } else {
                path.parent().unwrap_or_else(|| Path::new("")).join(target)
            };
            missing_path(&target)
        });
        let entries = match fs::read_dir(&self.root) {
            Ok(entries) => entries,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e),
        };
        for entry in entries {
            let entry = entry?;
            if !entry.file_type()?.is_dir() {
                continue;
            }
            let dir = entry.path();
            let candidate = dir.join(&marker);
            if fs::metadata(&candidate).is_ok_and(|m| m.len() <= 1024 * 1024)
                && fs::read(&candidate)? == alias.to_string_lossy().as_bytes()
            {
                return Ok(Some(dir));
            }
            if let Some(target) = &symlink_target
                && dir == self.root.join(raw_key(target))
            {
                return Ok(Some(dir));
            }
            #[cfg(windows)]
            if let Ok(stored) = fs::read_to_string(dir.join("path")) {
                if stored.to_lowercase() == alias.to_string_lossy().to_lowercase() {
                    return Ok(Some(dir));
                }
            }
        }
        Ok(None)
    }

    /// Record `bytes` as the newest version of `path`: [`Self::record_save`]
    /// with nothing replaced. Returns whether a version was added.
    ///
    /// # Errors
    ///
    /// As [`Self::record_save`].
    pub fn record(&self, path: &Path, bytes: &[u8], retention: Retention) -> io::Result<bool> {
        let generation = self.generation();
        Ok(self.record_save(generation, path, None, Some(bytes), retention)? > 0)
    }

    /// Record a save: first `before`, the bytes the save replaced on disk,
    /// then `after`, the saved bytes (either may be absent). Each is
    /// skipped when it equals the version recorded just before it (or the
    /// newest stored one) or exceeds [`MAX_FILE_BYTES`]. So the first save
    /// of a file keeps the version it had when opened as well as the saved
    /// one, and later saves, whose `before` is already stored, add one
    /// version each. Version files are never overwritten, and calls from
    /// this process run one at a time. Applies `retention` once.
    /// `generation` is [`Self::generation`] when the save was made: if
    /// history was cleared since, nothing is recorded. Returns how many
    /// versions were added.
    ///
    /// # Errors
    ///
    /// Fails when a history folder cannot be created, made owner-only (Unix) or
    /// listed, the newest version cannot be read, the `path` file or a version
    /// cannot be written (including when 10 000 successive millisecond names are
    /// taken), or pruning fails. If history was cleared during the call, also
    /// when removing what it just wrote fails. Versions written before the error
    /// stay. Errors of a pending clear are not returned here (see
    /// [`Self::finish_purge`] and [`Self::resume_purge`]).
    pub fn record_save(
        &self,
        generation: u64,
        path: &Path,
        before: Option<&[u8]>,
        after: Option<&[u8]>,
        retention: Retention,
    ) -> io::Result<usize> {
        let fits = |b: &&[u8]| b.len() as u64 <= MAX_FILE_BYTES;
        let (before, after) = (before.filter(fits), after.filter(fits));
        if before.is_none() && after.is_none() {
            return Ok(0);
        }
        if generation != self.generation() {
            return Ok(0);
        }
        let _guard = self.lock();
        // Cleared while waiting for the lock: the save predates it.
        if generation != self.generation() {
            return Ok(0);
        }
        if !self.root.is_dir() {
            fs::create_dir_all(&self.root)?;
            private_dir(&self.root)?;
        }
        let dir = self.dir_for(path);
        fs::create_dir_all(&dir)?;
        private_dir(&dir)?;
        // The newest stored version, read only when a candidate could
        // equal it (same length).
        let newest = self.list(path)?.into_iter().next();
        let mut newest_bytes: Option<Vec<u8>> = None;
        let mut equals_newest = |b: &[u8]| -> io::Result<bool> {
            match &newest {
                Some(v) if v.size == b.len() as u64 => {
                    if newest_bytes.is_none() {
                        newest_bytes = Some(v.read()?);
                    }
                    Ok(newest_bytes.as_deref() == Some(b))
                }
                _ => Ok(false),
            }
        };
        let mut added = 0;
        let mut written = Vec::new();
        let mut last: Option<&[u8]> = None;
        for bytes in before.into_iter().chain(after) {
            let same = match last {
                Some(prev) => prev == bytes,
                None => equals_newest(bytes)?,
            };
            if !same {
                if added == 0 {
                    let name = history_path(path);
                    write_atomic(
                        &dir.join("path"),
                        name.to_string_lossy().as_bytes(),
                        private_file(),
                    )?;
                }
                let floor = newest.as_ref().map(|v| v.saved);
                written.push(Self::write_version(&dir, bytes, floor)?);
                added += 1;
            }
            last = Some(bytes);
        }
        // Cleared while writing: this save predates the clear, whose
        // cutoff may come after these files' times, so they go now.
        if generation != self.generation() {
            for file in &written {
                gone(fs::remove_file(file))?;
            }
            // Nothing else in the folder: it goes, with the file's name.
            let versions = fs::read_dir(&dir)?
                .flatten()
                .any(|e| e.file_name().to_string_lossy().ends_with(".v"));
            if !versions {
                gone(fs::remove_file(dir.join("path")))?;
                // Fails only if another instance just wrote into it.
                let _ = fs::remove_dir(&dir);
            }
            return Ok(0);
        }
        if added > 0 {
            self.prune_unlocked(path, retention)?;
        }
        self.remember_alias(path, &dir)?;
        Ok(added)
    }

    /// Write a version named by the current time in milliseconds, but
    /// after `floor` (the newest stored version) so it sorts last even if
    /// the clock went back. A taken name moves to the next millisecond;
    /// an existing version is never replaced. Returns its path.
    fn write_version(dir: &Path, bytes: &[u8], floor: Option<SystemTime>) -> io::Result<PathBuf> {
        let start = unix_millis(SystemTime::now()).max(floor.map_or(0, |f| unix_millis(f) + 1));
        let names = (0..10_000u128).map(|i| dir.join(format!("{}.v", start + i)));
        write_new(dir, bytes, private_file(), names)
    }

    /// Versions of `path`, newest first (none while a clear is pending).
    ///
    /// # Errors
    ///
    /// Fails when the file's history folder exists but cannot be listed, or an
    /// entry or a version's metadata cannot be read.
    pub fn list(&self, path: &Path) -> io::Result<Vec<Version>> {
        if self.purge_pending() {
            return Ok(Vec::new());
        }
        let mut dir = self.dir_for(path);
        let entries = match fs::read_dir(&dir) {
            Ok(e) => e,
            Err(e) if e.kind() == io::ErrorKind::NotFound && !path.exists() => {
                let Some(alias) = self.aliased_dir(path)? else {
                    return Ok(Vec::new());
                };
                dir = alias;
                fs::read_dir(&dir)?
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(e),
        };
        let mut out = Vec::new();
        for entry in entries {
            let entry = entry?;
            let name = entry.file_name();
            let Some(millis) = name
                .to_str()
                .and_then(|n| n.strip_suffix(".v"))
                .and_then(|n| n.parse::<u64>().ok())
            else {
                continue;
            };
            out.push(Version {
                saved: UNIX_EPOCH + Duration::from_millis(millis),
                size: entry.metadata()?.len(),
                file: entry.path(),
            });
        }
        out.sort_by_key(|v| std::cmp::Reverse(v.saved));
        Ok(out)
    }

    /// Keep local history across a rename or move (#928): the versions of
    /// every file at or under `old` (its canonical path before the
    /// change; a file or a folder) are copied to the history of the same
    /// file under `new` (canonical, after the change). Copies only: the
    /// old folders stay as they were, and a version `new` already holds
    /// under the same name is not replaced. Returns how many versions
    /// were copied.
    ///
    /// # Errors
    ///
    /// Fails when a folder cannot be listed, read or written; versions
    /// copied before the error stay.
    pub fn carry(&self, old: &Path, new: &Path) -> io::Result<usize> {
        let _guard = self.lock();
        let entries = match fs::read_dir(&self.root) {
            Ok(e) => e,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(0),
            Err(e) => return Err(e),
        };
        let mut copied = 0;
        for entry in entries {
            let entry = entry?;
            if !entry.file_type()?.is_dir() || entry.file_name() == CLEARING {
                continue;
            }
            let from = entry.path();
            let Ok(named) = fs::read(from.join("path")) else {
                continue;
            };
            let named = PathBuf::from(String::from_utf8_lossy(&named).into_owned());
            let Ok(rel) = named.strip_prefix(old) else {
                continue;
            };
            let target = if rel.as_os_str().is_empty() {
                new.to_owned()
            } else {
                new.join(rel)
            };
            let to = self.dir_for(&target);
            if to == from {
                continue;
            }
            fs::create_dir_all(&to)?;
            private_dir(&to)?;
            for v in fs::read_dir(&from)? {
                let v = v?;
                let name = v.file_name();
                if !name.to_string_lossy().ends_with(".v") || to.join(&name).exists() {
                    continue;
                }
                write_new(&to, &fs::read(v.path())?, private_file(), [to.join(&name)])?;
                copied += 1;
            }
            let path_file = to.join("path");
            if !path_file.exists() {
                write_atomic(
                    &path_file,
                    target.to_string_lossy().as_bytes(),
                    private_file(),
                )?;
            }
        }
        Ok(copied)
    }

    /// Remove versions beyond the retention limits.
    ///
    /// # Errors
    ///
    /// Fails when the versions cannot be listed (see [`Self::list`]) or one
    /// cannot be removed; later ones are then left in place.
    pub fn prune(&self, path: &Path, retention: Retention) -> io::Result<()> {
        let _guard = self.lock();
        self.prune_unlocked(path, retention)
    }

    fn prune_unlocked(&self, path: &Path, retention: Retention) -> io::Result<()> {
        let now = SystemTime::now();
        for (i, v) in self.list(path)?.into_iter().enumerate() {
            let too_old = now
                .duration_since(v.saved)
                .is_ok_and(|age| age > retention.max_age);
            if i >= retention.max_versions || too_old {
                fs::remove_file(&v.file)?;
            }
        }
        Ok(())
    }

    /// Delete all local history for every file: [`Self::begin_purge`]
    /// then [`Self::finish_purge`].
    ///
    /// # Errors
    ///
    /// As [`Self::finish_purge`].
    pub fn purge_all(&self) -> io::Result<()> {
        self.begin_purge();
        self.finish_purge()
    }

    /// Delete the files of a pending clear, if no other call has yet.
    /// Waits for a record in progress, so the UI runs it on a background
    /// thread. It never bumps the generation itself: a save made after
    /// [`Self::begin_purge`] is kept. The clear's marker is written before
    /// waiting for the lock, so a clear cut off by the end of the process,
    /// even before it started deleting, resumes at the next open. Returns
    /// the first error of a clear asked for here and not reported yet,
    /// also one another call finished.
    ///
    /// # Errors
    ///
    /// The first unreported error of deleting for a clear asked for here: the
    /// history folder cannot be listed, a file cannot be inspected or removed, or
    /// a clear marker cannot be written or removed. Without one, fails if the
    /// marker this call wrote for an already finished clear cannot be removed.
    pub fn finish_purge(&self) -> io::Result<()> {
        let at = self.cutoff(self.generation());
        let marker = self.marker(at);
        let wrote = self.purge_pending() && Self::write_marker(&marker).is_ok();
        let mut guard = self.lock();
        // Another call may have finished this clear and removed the
        // marker before this one wrote it: never leave it behind.
        let removed = if wrote && at <= self.cleared.load(Ordering::SeqCst) {
            gone(fs::remove_file(&marker))
        } else {
            Ok(())
        };
        guard.asked.take().map_or(removed, Err)
    }

    /// Finish the clears inherited at open (see [`Self::open`]), if no
    /// other call has yet, and return their first error not reported yet.
    /// Their errors are never reported as those of a clear asked for here.
    ///
    /// # Errors
    ///
    /// The first unreported error of deleting for an inherited clear: the
    /// history folder cannot be listed, or a file or old marker cannot be
    /// inspected or removed.
    pub fn resume_purge(&self) -> io::Result<()> {
        self.lock().inherited.take().map_or(Ok(()), Err)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    impl HistoryStore {
        /// What a clear leaves when the process ends before deleting.
        fn mark_for_test(&self) {
            Self::write_marker(&self.marker(self.cutoff(self.generation()))).unwrap();
        }
    }

    /// Renaming or moving a file or folder keeps its versions under the new
    /// path and leaves the old ones in place (#928).
    #[test]
    fn carry_copies_history_to_the_new_path_and_keeps_the_old() {
        let d = tempfile::tempdir().unwrap();
        let store = HistoryStore::open(d.path().join("h")).unwrap();
        let dir = d.path().join("proj ä");
        fs::create_dir_all(dir.join("sub")).unwrap();
        let (a, b) = (dir.join("a.txt"), dir.join("sub/b.txt"));
        fs::write(&a, "1").unwrap();
        fs::write(&b, "1").unwrap();
        let r = Retention::default();
        store.record(&a, b"a one", r).unwrap();
        store.record(&b, b"b one", r).unwrap();
        let old = dir.canonicalize().unwrap();
        let moved = d.path().join("renamed");
        fs::rename(&dir, &moved).unwrap();
        let new = moved.canonicalize().unwrap();
        assert_eq!(store.carry(&old, &new).unwrap(), 2);
        let list = |p: &Path| store.list(p).unwrap();
        assert_eq!(list(&moved.join("a.txt")).len(), 1);
        assert_eq!(list(&moved.join("a.txt"))[0].read().unwrap(), b"a one");
        assert_eq!(list(&moved.join("sub/b.txt"))[0].read().unwrap(), b"b one");
        // The old folders are still there; a second carry adds nothing.
        assert_eq!(fs::read_dir(store.root()).unwrap().count(), 4);
        assert_eq!(store.carry(&old, &new).unwrap(), 0);
        // Files outside the renamed path are not touched.
        assert_eq!(store.carry(&d.path().join("nowhere"), &new).unwrap(), 0);
    }

    #[test]
    fn carry_single_file_uses_the_new_files_history_key() {
        let d = tempfile::tempdir().unwrap();
        let store = HistoryStore::open(d.path().join("h")).unwrap();
        let old = d.path().join("before.txt");
        fs::write(&old, b"original\r\n").unwrap();
        store
            .record(&old, b"original\r\n", Retention::default())
            .unwrap();
        let old_canonical = old.canonicalize().unwrap();
        let new = d.path().join("after.txt");
        fs::rename(&old, &new).unwrap();
        let new_canonical = new.canonicalize().unwrap();

        assert_eq!(store.carry(&old_canonical, &new_canonical).unwrap(), 1);
        let versions = store.list(&new).unwrap();
        assert_eq!(versions.len(), 1);
        assert_eq!(versions[0].read().unwrap(), b"original\r\n");
        assert_eq!(store.list(&old_canonical).unwrap().len(), 1);
        assert_eq!(store.carry(&old_canonical, &new_canonical).unwrap(), 0);
    }

    #[test]
    fn deleted_file_keeps_its_history_with_a_noncanonical_path() {
        let d = tempfile::tempdir().unwrap();
        let store = HistoryStore::open(d.path().join("h")).unwrap();
        fs::create_dir(d.path().join("sub")).unwrap();
        let file = d.path().join("sub/../notes.txt");
        fs::write(&file, b"older\r\n").unwrap();
        let canonical = file.canonicalize().unwrap();
        store
            .record(&file, b"older\r\n", Retention::default())
            .unwrap();
        assert_eq!(store.dir_for(&file), store.dir_for(&canonical));

        fs::remove_file(&file).unwrap();
        let versions = store.list(&file).unwrap();
        assert_eq!(versions.len(), 1);
        assert_eq!(versions[0].read().unwrap(), b"older\r\n");
    }

    #[cfg(unix)]
    #[test]
    fn deleted_file_keeps_history_opened_through_a_file_symlink() {
        use std::os::unix::fs::symlink;

        let d = tempfile::tempdir().unwrap();
        let root = d.path().join("h");
        let store = HistoryStore::open(&root).unwrap();
        let target = d.path().join("real.txt");
        let link = d.path().join("opened.txt");
        fs::write(&target, b"older\r\n").unwrap();
        symlink(&target, &link).unwrap();
        let r = Retention::default();
        store.record(&target, b"older\r\n", r).unwrap();
        // The alias is remembered even when recording an identical version.
        assert!(!store.record(&link, b"older\r\n", r).unwrap());

        fs::remove_file(&target).unwrap();
        fs::remove_file(&link).unwrap();
        let reopened = HistoryStore::open(&root).unwrap();
        let versions = reopened.list(&link).unwrap();
        assert_eq!(versions.len(), 1);
        assert_eq!(versions[0].read().unwrap(), b"older\r\n");
    }

    #[cfg(unix)]
    #[test]
    fn dangling_symlink_finds_history_recorded_before_aliases() {
        use std::os::unix::fs::symlink;

        let d = tempfile::tempdir().unwrap();
        let store = HistoryStore::open(d.path().join("h")).unwrap();
        let target = d.path().join("real.txt");
        let link = d.path().join("opened.txt");
        fs::write(&target, b"older\r\n").unwrap();
        store
            .record(&target, b"older\r\n", Retention::default())
            .unwrap();
        symlink(&target, &link).unwrap();
        fs::remove_file(&target).unwrap();

        let versions = store.list(&link).unwrap();
        assert_eq!(versions.len(), 1);
        assert_eq!(versions[0].read().unwrap(), b"older\r\n");
    }

    #[cfg(windows)]
    #[test]
    fn deleted_file_keeps_history_with_different_filename_case() {
        let d = tempfile::tempdir().unwrap();
        let root = d.path().join("h");
        let store = HistoryStore::open(&root).unwrap();
        let disk_name = d.path().join("notes.txt");
        let opened_name = d.path().join("NOTES.TXT");
        fs::write(&disk_name, b"older\r\n").unwrap();
        assert_eq!(
            disk_name.canonicalize().unwrap(),
            opened_name.canonicalize().unwrap()
        );
        store
            .record(&opened_name, b"older\r\n", Retention::default())
            .unwrap();

        fs::remove_file(&disk_name).unwrap();
        let reopened = HistoryStore::open(&root).unwrap();
        let versions = reopened.list(&opened_name).unwrap();
        assert_eq!(versions.len(), 1);
        assert_eq!(versions[0].read().unwrap(), b"older\r\n");
    }

    #[cfg(windows)]
    #[test]
    fn deleted_file_finds_history_recorded_with_its_disk_case() {
        let d = tempfile::tempdir().unwrap();
        let store = HistoryStore::open(d.path().join("h")).unwrap();
        let disk_name = d.path().join("notes.txt");
        let opened_name = d.path().join("NOTES.TXT");
        fs::write(&disk_name, b"older\r\n").unwrap();
        store
            .record(&disk_name, b"older\r\n", Retention::default())
            .unwrap();
        fs::remove_file(&disk_name).unwrap();

        let versions = store.list(&opened_name).unwrap();
        assert_eq!(versions.len(), 1);
        assert_eq!(versions[0].read().unwrap(), b"older\r\n");
    }

    /// A version named ahead of the clock (saved while it was fast) is
    /// deleted by a clear like any other (#384 review).
    #[test]
    fn purge_deletes_future_named_versions() {
        let d = tempfile::tempdir().unwrap();
        let root = d.path().join("h");
        let file = d.path().join("doc.txt");
        let r = Retention::default();
        let earlier = HistoryStore::open(&root).unwrap();
        earlier.record(&file, b"now", r).unwrap();
        let future = SystemTime::now() + Duration::from_secs(3600);
        let name = format!("{}.v", unix_millis(future));
        fs::write(earlier.dir_for(&file).join(name), b"future").unwrap();
        drop(earlier);
        std::thread::sleep(Duration::from_millis(50));
        let store = HistoryStore::open(&root).unwrap();
        assert_eq!(store.list(&file).unwrap().len(), 2);
        store.purge_all().unwrap();
        assert!(store.list(&file).unwrap().is_empty());
        assert!(!store.dir_for(&file).exists(), "folder removed");
        assert!(find_markers(&root).is_none());
    }

    /// A version dated in the future by a fast clock, by name and by file
    /// time, is deleted by a clear: no save after it can be (#384 review).
    #[test]
    fn purge_deletes_future_dated_versions() {
        let d = tempfile::tempdir().unwrap();
        let store = HistoryStore::open(d.path().join("h")).unwrap();
        let file = d.path().join("doc.txt");
        store.record(&file, b"now", Retention::default()).unwrap();
        let future = SystemTime::now() + Duration::from_secs(3600);
        let v = store
            .dir_for(&file)
            .join(format!("{}.v", unix_millis(future)));
        fs::write(&v, b"future").unwrap();
        fs::File::options()
            .write(true)
            .open(&v)
            .unwrap()
            .set_modified(future)
            .unwrap();
        store.purge_all().unwrap();
        assert!(!v.exists());
        assert!(store.list(&file).unwrap().is_empty());
        assert!(!store.dir_for(&file).exists());
    }

    /// Two clears pending from two instances each keep their own marker;
    /// the next open deletes what is older than the later one and removes
    /// both, keeping what was saved after it.
    #[test]
    fn two_markers_are_both_finished() {
        let d = tempfile::tempdir().unwrap();
        let root = d.path().join("h");
        let (one, two, three) = (
            d.path().join("1.txt"),
            d.path().join("2.txt"),
            d.path().join("3.txt"),
        );
        let r = Retention::default();
        let pause = || std::thread::sleep(Duration::from_millis(50));
        let a = HistoryStore::open(&root).unwrap();
        let b = HistoryStore::open(&root).unwrap();
        // A third instance, saving after both clears were asked for.
        let x = HistoryStore::open(&root).unwrap();
        a.record(&one, b"old", r).unwrap();
        pause();
        a.begin_purge();
        a.mark_for_test();
        pause();
        b.record(&two, b"between", r).unwrap();
        pause();
        b.begin_purge();
        b.mark_for_test();
        pause();
        x.record(&three, b"after", r).unwrap();
        // A's clear finishes; B's marker is not A's to remove.
        a.finish_purge().unwrap();
        let (_, left) = find_markers(&root).unwrap();
        assert_eq!(left.len(), 1, "B's marker stays");
        drop((a, b, x));
        let c = HistoryStore::open(&root).unwrap();
        c.resume_purge().unwrap();
        assert!(c.list(&one).unwrap().is_empty());
        assert!(c.list(&two).unwrap().is_empty());
        assert_eq!(c.list(&three).unwrap()[0].read().unwrap(), b"after");
        assert!(find_markers(&root).is_none(), "both markers removed");
    }

    /// A folder inside a file's history folder does not make every clear
    /// fail; it is left alone (#384 review).
    #[test]
    fn purge_skips_folders_inside_history_folders() {
        let d = tempfile::tempdir().unwrap();
        let store = HistoryStore::open(d.path().join("h")).unwrap();
        let file = d.path().join("doc.txt");
        store.record(&file, b"v", Retention::default()).unwrap();
        let inner = store.dir_for(&file).join("stray");
        fs::create_dir(&inner).unwrap();
        std::thread::sleep(Duration::from_millis(50));
        store.purge_all().unwrap();
        assert!(store.list(&file).unwrap().is_empty());
        assert!(inner.exists());
    }

    #[test]
    fn records_lists_dedupes_and_prunes() {
        let d = tempfile::tempdir().unwrap();
        let store = HistoryStore::open(d.path().join("h")).unwrap();
        let file = d.path().join("doc.txt");
        fs::write(&file, "x").unwrap();
        let keep3 = Retention {
            max_versions: 3,
            ..Retention::default()
        };
        assert!(store.record(&file, b"v1", keep3).unwrap());
        assert!(
            !store.record(&file, b"v1", keep3).unwrap(),
            "same as newest"
        );
        for v in [b"v2", b"v3", b"v4"] {
            assert!(store.record(&file, v, keep3).unwrap());
        }
        let list = store.list(&file).unwrap();
        assert_eq!(list.len(), 3);
        assert_eq!(list[0].read().unwrap(), b"v4");
        assert_eq!(list[2].read().unwrap(), b"v2");
        let other = d.path().join("other.txt");
        assert!(store.list(&other).unwrap().is_empty());
        store.purge_all().unwrap();
        assert!(store.list(&file).unwrap().is_empty());
    }

    /// The first save keeps the opened version and the saved one (#367).
    #[test]
    fn first_save_keeps_original_and_saved() {
        let d = tempfile::tempdir().unwrap();
        let store = HistoryStore::open(d.path().join("h")).unwrap();
        let file = d.path().join("doc.txt");
        let original = b"\xEF\xBB\xBFold\r\nlatin \xE4\r\n";
        let added = store
            .record_save(
                0,
                &file,
                Some(&original[..]),
                Some(&b"new\n"[..]),
                Retention::default(),
            )
            .unwrap();
        assert_eq!(added, 2);
        let list = store.list(&file).unwrap();
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].read().unwrap(), b"new\n");
        assert_eq!(list[1].read().unwrap(), original, "byte-exact original");
    }

    /// Bytes equal to the newest stored version are not stored again.
    #[test]
    fn equal_bytes_are_not_duplicated() {
        let d = tempfile::tempdir().unwrap();
        let store = HistoryStore::open(d.path().join("h")).unwrap();
        let file = d.path().join("doc.txt");
        let r = Retention::default();
        // Saving unchanged text: before and after are the same.
        assert_eq!(
            store
                .record_save(0, &file, Some(&b"a"[..]), Some(&b"a"[..]), r)
                .unwrap(),
            1
        );
        // Reopened later, unchanged on disk: nothing new.
        assert_eq!(
            store
                .record_save(0, &file, Some(&b"a"[..]), Some(&b"a"[..]), r)
                .unwrap(),
            0
        );
        assert_eq!(store.list(&file).unwrap().len(), 1);
    }

    /// A second save adds one version: what it replaced is stored already.
    #[test]
    fn second_save_records_one_entry() {
        let d = tempfile::tempdir().unwrap();
        let store = HistoryStore::open(d.path().join("h")).unwrap();
        let file = d.path().join("doc.txt");
        let r = Retention::default();
        assert_eq!(
            store
                .record_save(0, &file, Some(&b"v0"[..]), Some(&b"v1"[..]), r)
                .unwrap(),
            2
        );
        assert_eq!(
            store
                .record_save(0, &file, Some(&b"v1"[..]), Some(&b"v2"[..]), r)
                .unwrap(),
            1
        );
        let list = store.list(&file).unwrap();
        let got: Vec<_> = list.iter().map(|v| v.read().unwrap()).collect();
        assert_eq!(got, [b"v2".to_vec(), b"v1".to_vec(), b"v0".to_vec()]);
        // A new file (nothing replaced) adds just the saved version.
        let other = d.path().join("new.txt");
        assert_eq!(
            store
                .record_save(0, &other, None, Some(&b"x"[..]), r)
                .unwrap(),
            1
        );
        // Retention still applies to the pair.
        let keep1 = Retention {
            max_versions: 1,
            ..r
        };
        let third = d.path().join("third.txt");
        assert_eq!(
            store
                .record_save(0, &third, Some(&b"a"[..]), Some(&b"b"[..]), keep1)
                .unwrap(),
            2
        );
        let list = store.list(&third).unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].read().unwrap(), b"b");
    }

    /// A side over the size limit is skipped; the other is still kept.
    #[test]
    fn size_limit_applies_to_each_side() {
        let d = tempfile::tempdir().unwrap();
        let store = HistoryStore::open(d.path().join("h")).unwrap();
        let r = Retention::default();
        let big = vec![b'x'; (MAX_FILE_BYTES + 1) as usize];
        let a = d.path().join("a.txt");
        assert_eq!(
            store
                .record_save(0, &a, Some(&big), Some(&b"small"[..]), r)
                .unwrap(),
            1
        );
        assert_eq!(store.list(&a).unwrap()[0].read().unwrap(), b"small");
        let b = d.path().join("b.txt");
        assert_eq!(
            store
                .record_save(0, &b, Some(&b"small"[..]), Some(&big), r)
                .unwrap(),
            1
        );
        assert_eq!(store.list(&b).unwrap()[0].read().unwrap(), b"small");
        let c = d.path().join("c.txt");
        assert_eq!(
            store.record_save(0, &c, Some(&big), Some(&big), r).unwrap(),
            0
        );
        assert!(store.list(&c).unwrap().is_empty());
    }

    /// Saves recorded at the same moment from several threads (clones of
    /// one store) all land, none overwriting another.
    #[test]
    fn concurrent_records_lose_nothing() {
        let d = tempfile::tempdir().unwrap();
        let store = HistoryStore::open(d.path().join("h")).unwrap();
        let file = d.path().join("doc.txt");
        let n = 16;
        let barrier = Arc::new(std::sync::Barrier::new(n));
        let threads: Vec<_> = (0..n)
            .map(|i| {
                let (store, file, barrier) = (store.clone(), file.clone(), barrier.clone());
                std::thread::spawn(move || {
                    let before = format!("before {i}");
                    let after = format!("after {i}");
                    barrier.wait();
                    store
                        .record_save(
                            0,
                            &file,
                            Some(before.as_bytes()),
                            Some(after.as_bytes()),
                            Retention::default(),
                        )
                        .unwrap()
                })
            })
            .collect();
        let added: usize = threads.into_iter().map(|t| t.join().unwrap()).sum();
        assert_eq!(added, 2 * n);
        let list = store.list(&file).unwrap();
        assert_eq!(list.len(), 2 * n, "no version replaced another");
        let mut got: Vec<_> = list.iter().map(|v| v.read().unwrap()).collect();
        got.sort();
        let mut want: Vec<_> = (0..n)
            .flat_map(|i| [format!("after {i}"), format!("before {i}")])
            .map(String::into_bytes)
            .collect();
        want.sort();
        assert_eq!(got, want);
        // Each call's pair is adjacent and in order: before, then after.
        let texts: Vec<_> = list
            .iter()
            .rev()
            .map(|v| String::from_utf8(v.read().unwrap()).unwrap())
            .collect();
        for pair in texts.chunks(2) {
            let i = pair[0].strip_prefix("before ").unwrap();
            assert_eq!(pair[1], format!("after {i}"));
        }
    }

    /// A record made before history was cleared is skipped, even when it
    /// runs after the clear finished (#384).
    #[test]
    fn record_from_before_a_purge_is_skipped() {
        let d = tempfile::tempdir().unwrap();
        let store = HistoryStore::open(d.path().join("h")).unwrap();
        let file = d.path().join("doc.txt");
        let r = Retention::default();
        store.record(&file, b"v0", r).unwrap();
        let queued = store.generation();
        store.purge_all().unwrap();
        assert!(store.list(&file).unwrap().is_empty());
        let added = store
            .record_save(queued, &file, Some(&b"v0"[..]), Some(&b"v1"[..]), r)
            .unwrap();
        assert_eq!(added, 0);
        assert!(
            store.list(&file).unwrap().is_empty(),
            "cleared stays cleared"
        );
        let left: Vec<_> = fs::read_dir(store.root())
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect();
        assert_eq!(left, [CLEARING], "only the (empty) marker folder");
        assert!(find_markers(store.root()).is_none());
    }

    /// Clearing is only requested on the calling thread; the next call
    /// that takes the lock deletes the files. A save made after the
    /// request runs first, deletes the old versions and is kept (#384).
    #[test]
    fn save_after_purge_request_is_kept() {
        let d = tempfile::tempdir().unwrap();
        let store = HistoryStore::open(d.path().join("h")).unwrap();
        let file = d.path().join("doc.txt");
        let r = Retention::default();
        store.record(&file, b"old", r).unwrap();
        let stale = store.generation();
        store.begin_purge();
        assert!(store.list(&file).unwrap().is_empty(), "hidden at once");
        // Nothing was deleted yet: the request does no disk work.
        assert!(fs::read_dir(store.root()).unwrap().next().is_some());
        let now = store.generation();
        assert_ne!(stale, now);
        assert_eq!(
            store
                .record_save(now, &file, Some(&b"old"[..]), Some(&b"new"[..]), r)
                .unwrap(),
            2,
            "the replaced bytes are kept again after a clear"
        );
        // The background deletion finds nothing more to do.
        store.finish_purge().unwrap();
        let list = store.list(&file).unwrap();
        let got: Vec<_> = list.iter().map(|v| v.read().unwrap()).collect();
        assert_eq!(got, [b"new".to_vec(), b"old".to_vec()]);
        assert_eq!(
            store
                .record_save(stale, &file, None, Some(&b"late"[..]), r)
                .unwrap(),
            0
        );
    }

    /// A clear of a history folder that is gone succeeds, and recording
    /// goes on afterwards (#384 review).
    #[test]
    fn purge_of_a_missing_root_succeeds_and_recording_goes_on() {
        let d = tempfile::tempdir().unwrap();
        let store = HistoryStore::open(d.path().join("h")).unwrap();
        let file = d.path().join("doc.txt");
        let r = Retention::default();
        store.record(&file, b"v0", r).unwrap();
        fs::remove_dir_all(store.root()).unwrap();
        store.purge_all().unwrap();
        assert!(store.record(&file, b"v1", r).unwrap());
        let list = store.list(&file).unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].read().unwrap(), b"v1");
        store.prune(&file, r).unwrap();
    }

    /// A clear that fails is reported by `finish_purge`, once, and does
    /// not stop later saves from being recorded.
    #[cfg(unix)]
    #[test]
    fn failed_purge_is_reported_once_and_recording_goes_on() {
        use std::os::unix::fs::PermissionsExt;
        let d = tempfile::tempdir().unwrap();
        let store = HistoryStore::open(d.path().join("h")).unwrap();
        let file = d.path().join("doc.txt");
        let r = Retention::default();
        store.record(&file, b"v0", r).unwrap();
        // A read-only root: the file's folder cannot be removed from it.
        let mode = |m| fs::set_permissions(store.root(), fs::Permissions::from_mode(m));
        mode(0o500).unwrap();
        if fs::write(store.root().join("probe"), b"").is_ok() {
            mode(0o700).unwrap();
            return; // Running as root: nothing can fail.
        }
        store.begin_purge();
        let recorded = store.record_save(store.generation(), &file, None, Some(&b"v1"[..]), r);
        let finished = store.finish_purge();
        let again = store.finish_purge();
        mode(0o700).unwrap();
        assert_eq!(recorded.unwrap(), 1, "recording goes on");
        assert!(finished.is_err(), "the failure is reported");
        assert!(again.is_ok(), "only once");
        assert!(store.record(&file, b"v2", r).unwrap());
        let list = store.list(&file).unwrap();
        assert_eq!(list[0].read().unwrap(), b"v2");
    }

    /// A clear cut off by the end of the process is finished at the next
    /// start, and its leftovers are hidden until then.
    #[test]
    fn cut_off_purge_finishes_after_reopen() {
        let d = tempfile::tempdir().unwrap();
        let root = d.path().join("h");
        let store = HistoryStore::open(&root).unwrap();
        let file = d.path().join("doc.txt");
        let r = Retention::default();
        store.record(&file, b"old", r).unwrap();
        std::thread::sleep(Duration::from_millis(50));
        // What a clear leaves when the process ends before deleting.
        store.begin_purge();
        store.mark_for_test();
        drop(store);
        let store = HistoryStore::open(&root).unwrap();
        assert!(store.purge_pending());
        assert!(store.list(&file).unwrap().is_empty(), "leftovers hidden");
        assert!(store.record(&file, b"new", r).unwrap());
        let list = store.list(&file).unwrap();
        let got: Vec<_> = list.iter().map(|v| v.read().unwrap()).collect();
        assert_eq!(got, [b"new".to_vec()]);
        assert!(find_markers(&root).is_none(), "marker removed");
        store.resume_purge().unwrap();
        // A finished clear leaves no marker, so nothing is hidden later.
        drop(store);
        let store = HistoryStore::open(&root).unwrap();
        assert!(!store.purge_pending());
        assert_eq!(store.list(&file).unwrap().len(), 1);
    }

    /// A second instance that opens while another one is clearing finds
    /// the marker, but deletes only what was saved before that clear: a
    /// version the first instance saved after it is kept (#384 review).
    #[test]
    fn inherited_purge_keeps_versions_saved_after_it() {
        let d = tempfile::tempdir().unwrap();
        let root = d.path().join("h");
        let (a_file, b_file) = (d.path().join("a.txt"), d.path().join("b.txt"));
        let r = Retention::default();
        let a = HistoryStore::open(&root).unwrap();
        a.record(&a_file, b"a0", r).unwrap();
        a.record(&b_file, b"b0", r).unwrap();
        std::thread::sleep(Duration::from_millis(50));
        a.begin_purge();
        a.mark_for_test(); // A is about to delete.
        let b = HistoryStore::open(&root).unwrap();
        assert!(b.purge_pending(), "B inherits the clear");
        a.finish_purge().unwrap();
        // Past the clear's time even on coarse file times.
        std::thread::sleep(Duration::from_millis(50));
        assert!(
            a.record(&a_file, b"a1", r).unwrap(),
            "saved after the clear"
        );
        assert!(b.record(&b_file, b"b1", r).unwrap());
        b.resume_purge().unwrap();
        let read = |s: &HistoryStore, f: &Path| -> Vec<Vec<u8>> {
            let list = s.list(f).unwrap();
            list.iter().map(|v| v.read().unwrap()).collect()
        };
        assert_eq!(read(&a, &a_file), [b"a1".to_vec()], "A's version kept");
        assert_eq!(read(&b, &b_file), [b"b1".to_vec()]);
        assert_eq!(read(&b, &a_file), [b"a1".to_vec()]);
        assert!(find_markers(&root).is_none());
    }

    /// A version saved before an inherited clear that was never deleted is
    /// deleted, with its folder, by the next instance.
    #[test]
    fn inherited_purge_deletes_older_versions_and_empty_folders() {
        let d = tempfile::tempdir().unwrap();
        let root = d.path().join("h");
        let file = d.path().join("doc.txt");
        let a = HistoryStore::open(&root).unwrap();
        a.record(&file, b"old", Retention::default()).unwrap();
        let dir = a.dir_for(&file);
        std::thread::sleep(Duration::from_millis(50));
        a.begin_purge();
        a.mark_for_test();
        drop(a);
        let b = HistoryStore::open(&root).unwrap();
        b.resume_purge().unwrap();
        assert!(!dir.exists(), "the emptied folder is gone");
        assert!(b.list(&file).unwrap().is_empty());
    }

    /// An inherited clear that fails is reported by `resume_purge`, never
    /// as the failure of a clear asked for later.
    #[cfg(unix)]
    #[test]
    fn inherited_purge_error_is_not_a_later_clears_error() {
        use std::os::unix::fs::PermissionsExt;
        let d = tempfile::tempdir().unwrap();
        let root = d.path().join("h");
        let file = d.path().join("doc.txt");
        let r = Retention::default();
        let a = HistoryStore::open(&root).unwrap();
        a.record(&file, b"old", r).unwrap();
        a.begin_purge();
        a.mark_for_test();
        drop(a);
        let b = HistoryStore::open(&root).unwrap();
        // A read-only marker folder: the inherited marker cannot be removed.
        let markers = root.join(CLEARING);
        let mode = |m| fs::set_permissions(&markers, fs::Permissions::from_mode(m));
        mode(0o500).unwrap();
        if fs::write(markers.join("probe"), b"").is_ok() {
            mode(0o700).unwrap();
            return; // Running as root: nothing can fail.
        }
        // A save finishes the inherited clear; removing the marker fails.
        let saved = b.record(&file, b"new", r);
        mode(0o700).unwrap();
        assert!(saved.unwrap(), "recording goes on");
        b.begin_purge();
        b.finish_purge().unwrap();
        assert!(b.resume_purge().is_err(), "reported as the inherited one's");
        assert!(b.resume_purge().is_ok(), "once");
    }

    /// A clear asked for here deletes only what was saved before it: a
    /// version another instance (sharing the folder, not the lock) saves
    /// before the deletion runs is kept (#384 review).
    #[test]
    fn purge_keeps_another_instances_later_version() {
        let d = tempfile::tempdir().unwrap();
        let root = d.path().join("h");
        let (file, other) = (d.path().join("doc.txt"), d.path().join("other.txt"));
        let r = Retention::default();
        let a = HistoryStore::open(&root).unwrap();
        a.record(&file, b"a0", r).unwrap();
        a.record(&other, b"o0", r).unwrap();
        a.begin_purge();
        std::thread::sleep(Duration::from_millis(50));
        let b = HistoryStore::open(&root).unwrap();
        assert!(b.record(&file, b"b1", r).unwrap(), "saved by B meanwhile");
        a.finish_purge().unwrap();
        let read = |f: &Path| -> Vec<Vec<u8>> {
            let list = a.list(f).unwrap();
            list.iter().map(|v| v.read().unwrap()).collect()
        };
        assert_eq!(read(&file), [b"b1".to_vec()], "B's version survives");
        assert!(read(&other).is_empty());
        assert!(!a.dir_for(&other).exists(), "emptied folder removed");
        assert!(a.dir_for(&file).join("path").exists(), "kept folder intact");
        assert!(find_markers(&root).is_none());
        // A's own later versions are recorded as usual.
        assert!(a.record(&file, b"a2", r).unwrap());
        assert_eq!(read(&file)[0], b"a2");
    }

    /// A version file is never replaced, even when the clock gives the
    /// same millisecond or goes back.
    #[test]
    fn versions_are_never_replaced() {
        let d = tempfile::tempdir().unwrap();
        let store = HistoryStore::open(d.path().join("h")).unwrap();
        let file = d.path().join("doc.txt");
        store.record(&file, b"one", Retention::default()).unwrap();
        let dir = store.dir_for(&file);
        let future = SystemTime::now() + Duration::from_secs(60);
        let taken = |t: SystemTime| t.duration_since(UNIX_EPOCH).unwrap().as_millis();
        fs::write(dir.join(format!("{}.v", taken(future))), b"future").unwrap();
        store.record(&file, b"two", Retention::default()).unwrap();
        let list = store.list(&file).unwrap();
        let got: Vec<_> = list.iter().map(|v| v.read().unwrap()).collect();
        assert_eq!(got, [b"two".to_vec(), b"future".to_vec(), b"one".to_vec()]);
    }

    #[test]
    fn age_limit_and_size_limit() {
        let d = tempfile::tempdir().unwrap();
        let store = HistoryStore::open(d.path()).unwrap();
        let file = d.path().join("a.txt");
        let none = Retention {
            max_versions: 10,
            max_age: Duration::ZERO,
        };
        store.record(&file, b"old", Retention::default()).unwrap();
        std::thread::sleep(Duration::from_millis(50));
        store.prune(&file, none).unwrap();
        assert!(store.list(&file).unwrap().is_empty());
        let big = vec![b'x'; (MAX_FILE_BYTES + 1) as usize];
        assert!(!store.record(&file, &big, Retention::default()).unwrap());
    }

    #[cfg(unix)]
    #[test]
    fn history_is_private() {
        use std::os::unix::fs::PermissionsExt;
        let d = tempfile::tempdir().unwrap();
        let store = HistoryStore::open(d.path().join("h")).unwrap();
        let file = d.path().join("s.txt");
        store
            .record(&file, b"secret", Retention::default())
            .unwrap();
        let v = &store.list(&file).unwrap()[0];
        assert_eq!(
            fs::metadata(&v.file).unwrap().permissions().mode() & 0o777,
            0o600
        );
        assert_eq!(
            fs::metadata(store.root()).unwrap().permissions().mode() & 0o777,
            0o700
        );
    }
}
