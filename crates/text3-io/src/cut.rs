//! Saves in place that were cut short (#1245).
//!
//! Writing a file in place (see [`crate::save_replacing`]) empties it first,
//! so a crash or a power loss meanwhile leaves it incomplete, with the old
//! text in a backup nobody knows about. Each document save in place
//! therefore keeps a record in the backups folder, and holds a lock on it
//! until the save is over. [`cut_saves`] finds the records left behind.
//!
//! A record is a small text file, one `key=value` per line in a fixed order,
//! ending in `end`:
//!
//! ```text
//! text3-save 1
//! time=<nanoseconds since the Unix epoch>
//! encoding=<as in a recovery snapshot>
//! old=<length> <FNV-1a, hex>
//! new=<length> <FNV-1a, hex>
//! backup=<folder|beside> <token of the backup's name, 32 hex digits>
//! path=<the file's absolute path, hex: bytes, on Windows UTF-16 units>
//! end
//! ```
//!
//! It is `<token>.text3-save` while the save goes on or was cut short, and
//! `<token>.text3-failed` once the old text could not be written back. A
//! flush can then succeed though data was lost, so such a record is never
//! removed by itself, whatever the file seems to hold. A later Overwrite of
//! the file by the same process removes it, and not the backup. No save ends
//! a record that [`cut_saves`] reported: its caller does, with
//! [`CutReport::end`], when it knows that the newer text the user had is
//! saved over the file. Should the
//! renaming fail, the process still remembers the save; a restart within the
//! same boot, which may read the file from memory, is not covered, nor is an
//! app killed while the old text is being written back after a sync error.
//!
//! Records are not trusted. One names no file to remove: only whether the
//! backup is in the backups folder or next to `path`, and the token in our
//! own name for it. Every recorded save has a token of its own, so a record
//! left behind never meets the backup of another save. That file is removed
//! only while it holds the old bytes the record tells of, and only after the
//! record is gone.
//!
//! Before anything is removed, the file is flushed to the disk, as what was
//! read of it may only be in memory. Lengths and 64-bit FNV-1a tell whether
//! it holds the old or the new bytes. What can be there after a crash is
//! accident (a file cut off, blocks of zeros or of older data), and FNV-1a
//! gives another value for any change of one byte, and for other accidents
//! but about once in 2^57 or less. It is not cryptographic, and need not
//! be: whoever could forge a match can change the file anyway. It is the
//! hash that already decides whether a file changed since it was opened.
//!
//! The lock keeps apart the processes that see each other's locks. Two
//! machines sharing a recovery folder on a mount without working locks are
//! not protected from each other. Windows writes no records in use, as it
//! does not save in place.

use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::encoding::TextEncoding;
use crate::file::{backup_name, folder_of, open_nonblocking, private_folder, same_file, sync_dir};
use crate::fnv;
use crate::recovery::{encoding_name, encoding_named};

const EXTENSION: &str = "text3-save";
/// The extension of a record whose save could not be undone.
const FAILED: &str = "text3-failed";
const FIRST_LINE: &str = "text3-save 1";
/// Room for the longest path any system takes, twice over in hex.
const MAX_RECORD: u64 = 256 * 1024;
const CHUNK: usize = 64 * 1024;

/// Makes sure what was read of the file at a path is on the disk.
type Flush = fn(&Path, &fs::File) -> io::Result<()>;

#[cfg(not(windows))]
fn flush(_: &Path, file: &fs::File) -> io::Result<()> {
    file.sync_all()
}

/// Windows flushes only a handle open for writing.
#[cfg(windows)]
fn flush(path: &Path, _: &fs::File) -> io::Result<()> {
    fs::OpenOptions::new().write(true).open(path)?.sync_all()
}

/// The saves of this process that could not be undone: the file and the
/// record of each.
static UNRESTORED: Mutex<Vec<(PathBuf, PathBuf)>> = Mutex::new(Vec::new());

/// `target` was saved whole, over whatever it held: the records of its earlier failed saves go.
/// Their backups stay.
pub(crate) fn saved(target: &Path) {
    let mut failed = UNRESTORED.lock().unwrap_or_else(PoisonError::into_inner);
    if failed.is_empty() {
        return;
    }
    let Ok(target) = std::path::absolute(target) else {
        return;
    };
    failed.retain(|(file, record)| *file != target || remove_record(record).is_err());
}

/// Remove a record. One that is not there is removed.
fn remove_record(record: &Path) -> io::Result<()> {
    match fs::remove_file(record) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

/// Whether the save of `record` is one this process could not undo. The
/// names are compared, as each has a token of its own.
fn unrestored(record: &Path) -> bool {
    let failed = UNRESTORED.lock().unwrap_or_else(PoisonError::into_inner);
    failed
        .iter()
        .any(|(_, r)| r.file_stem() == record.file_stem())
}

/// What is wrong with the file of a save that did not finish.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CutState {
    /// It does not surely hold the text it had before the save, or the new
    /// one.
    Incomplete,
    /// It is not there.
    Missing,
    /// It cannot be read, or something else than a plain file is in its
    /// place, so it may be incomplete.
    Unreadable,
}

/// A save that was cut short, from [`cut_saves`]. Its record is locked while
/// this is held, so no other window or instance asks about it meanwhile.
/// Dropping it keeps everything, to be told of again.
#[derive(Debug)]
pub struct CutSave {
    /// The file that was saved.
    pub path: PathBuf,
    /// When the save began.
    pub saved: SystemTime,
    /// The encoding of the save, to read the old text in.
    pub encoding: TextEncoding,
    pub state: CutState,
    record: PathBuf,
    backup: PathBuf,
    old: Sum,
    _lock: Locked,
}

impl CutSave {
    /// The bytes the file held before the save.
    ///
    /// # Errors
    ///
    /// Fails when the backup cannot be read, and with
    /// [`io::ErrorKind::InvalidData`] when it does not hold those bytes.
    pub fn read_old(&self) -> io::Result<Vec<u8>> {
        let (file, meta) = open_plain(&self.backup, false)?;
        let mut bytes = Vec::new();
        if meta.len() == self.old.len {
            file.take(self.old.len).read_to_end(&mut bytes)?;
        }
        if Sum::of(&bytes) == self.old && meta.len() == self.old.len {
            Ok(bytes)
        } else {
            Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "the copy does not hold the earlier text",
            ))
        }
    }

    pub fn report(&self) -> CutReport {
        CutReport {
            record: self.record.clone(),
        }
    }

    /// Where the copy of the old text is.
    pub fn backup(&self) -> &Path {
        &self.backup
    }

    /// Remove the record and then the backup. A file under the backup's
    /// name that does not hold the old bytes stays.
    ///
    /// # Errors
    ///
    /// Fails when either cannot be read or removed. The backup is kept then;
    /// the save is told of again unless its record was already removed.
    pub fn delete(self) -> io::Result<()> {
        discard(&self.record, &self.backup, self.old)
    }
}

/// A reported save, to end also after its [`CutSave`] is dropped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CutReport {
    record: PathBuf,
}

impl CutReport {
    /// The newer text the user had is saved over the file: remove the record,
    /// so that the save is not told of again. The backup stays. A record that
    /// is not there is removed.
    ///
    /// # Errors
    ///
    /// When it cannot be removed, and with [`io::ErrorKind::WouldBlock`] while
    /// it is held: by a [`CutSave`], here or in another instance.
    pub fn end(&self) -> io::Result<()> {
        let open = open_plain(&self.record, true).and_then(|(file, _)| {
            let lock = Locked::new(file)?;
            same_file(&self.record, &lock)?;
            Ok(lock)
        });
        // Held until the record is gone.
        let _lock = match open {
            Ok(lock) => lock,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(e) => return Err(e),
        };
        remove_record(&self.record)?;
        sync_dir(folder_of(&self.record));
        Ok(())
    }
}

/// An open file that is locked until this is dropped. Closing it alone is not
/// enough: a program that is being started has the open file too for a moment,
/// and the lock would last as long.
#[derive(Debug)]
struct Locked(fs::File);

impl Locked {
    fn new(file: fs::File) -> io::Result<Self> {
        file.try_lock()?;
        Ok(Self(file))
    }
}

impl std::ops::Deref for Locked {
    type Target = fs::File;

    fn deref(&self) -> &fs::File {
        &self.0
    }
}

impl Drop for Locked {
    fn drop(&mut self) {
        let _ = self.0.unlock();
    }
}

/// The length and hash of some bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Sum {
    len: u64,
    hash: u64,
}

impl Sum {
    pub(crate) fn of(bytes: &[u8]) -> Self {
        Self {
            len: bytes.len() as u64,
            hash: fnv::hash(bytes),
        }
    }
}

/// What a record says.
struct Told {
    saved: SystemTime,
    encoding: TextEncoding,
    old: Sum,
    new: Sum,
    beside: bool,
    token: String,
    path: PathBuf,
}

impl Told {
    fn text(&self) -> String {
        let nanos = self.saved.duration_since(UNIX_EPOCH).unwrap_or_default();
        format!(
            "{FIRST_LINE}\ntime={}\nencoding={}\nold={} {:x}\nnew={} {:x}\nbackup={} {}\npath={}\nend\n",
            nanos.as_nanos(),
            encoding_name(self.encoding),
            self.old.len,
            self.old.hash,
            self.new.len,
            self.new.hash,
            if self.beside { "beside" } else { "folder" },
            self.token,
            encode_path(&self.path),
        )
    }

    /// `None` unless `text` is a whole record of exactly this form.
    fn parse(text: &str) -> Option<Self> {
        let mut lines = text.strip_suffix("\nend\n")?.split('\n');
        if lines.next()? != FIRST_LINE {
            return None;
        }
        let mut value = |key: &str| lines.next()?.strip_prefix(key)?.strip_prefix('=');
        let nanos: u128 = number(value("time")?)?;
        let secs = u64::try_from(nanos / 1_000_000_000).ok()?;
        let since = Duration::new(secs, (nanos % 1_000_000_000) as u32);
        let saved = UNIX_EPOCH.checked_add(since)?;
        let encoding = encoding_named(value("encoding")?)?;
        let sum = |v: &str| {
            let (len, hash) = v.split_once(' ')?;
            Some(Sum {
                len: number(len)?,
                hash: u64::from_str_radix(hash, 16).ok()?,
            })
        };
        let old = sum(value("old")?)?;
        let new = sum(value("new")?)?;
        let (place, token) = value("backup")?.split_once(' ')?;
        let beside = match place {
            "folder" => false,
            "beside" => true,
            _ => return None,
        };
        let path = decode_path(value("path")?)?;
        if lines.next().is_some() || !path.is_absolute() || !is_token(token) {
            return None;
        }
        Some(Self {
            saved,
            encoding,
            old,
            new,
            beside,
            token: token.to_owned(),
            path,
        })
    }

    /// The backup the record is about, which is always our own name for a
    /// backup of `path`.
    fn backup(&self, backups: &Path) -> Option<PathBuf> {
        let dir = if self.beside {
            folder_of(&self.path)
        } else {
            backups
        };
        let at = dir.join(self.path.file_name()?);
        Some(recorded_name(&at, &self.token))
    }
}

/// A token no other save has: the time, the process and a count.
pub(crate) fn new_token() -> String {
    use std::sync::atomic::{AtomicU32, Ordering};
    static COUNTER: AtomicU32 = AtomicU32::new(0);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos() as u64;
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    format!("{nanos:016x}{:08x}{n:08x}", std::process::id())
}

fn is_token(token: &str) -> bool {
    token.len() == 32
        && token
            .bytes()
            .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// The name of the backup of `target` that the record with `token` is about.
fn recorded_name(target: &Path, token: &str) -> PathBuf {
    backup_name(target, &format!("-{token}"))
}

/// Digits only: no sign, no space.
fn number<T: std::str::FromStr>(s: &str) -> Option<T> {
    s.bytes()
        .all(|b| b.is_ascii_digit())
        .then(|| s.parse().ok())?
}

fn encode_path(path: &Path) -> String {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        let bytes = path.as_os_str().as_bytes();
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        let units = path.as_os_str().encode_wide();
        units.map(|u| format!("{u:04x}")).collect()
    }
}

/// The values of `hex`, `N` lowercase digits each.
fn units<const N: usize>(hex: &str) -> Option<Vec<u16>> {
    let digit = |b: &u8| match b {
        b'0'..=b'9' => Some(u16::from(b - b'0')),
        b'a'..=b'f' => Some(u16::from(b - b'a' + 10)),
        _ => None,
    };
    let (units, rest) = hex.as_bytes().as_chunks::<N>();
    let value = |unit: &[u8; N]| unit.iter().try_fold(0, |v, b| Some(v << 4 | digit(b)?));
    rest.is_empty().then(|| units.iter().map(value).collect())?
}

fn decode_path(hex: &str) -> Option<PathBuf> {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStringExt;
        let bytes = units::<2>(hex)?.into_iter().map(|b| b as u8).collect();
        Some(std::ffi::OsString::from_vec(bytes).into())
    }
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStringExt;
        Some(std::ffi::OsString::from_wide(&units::<4>(hex)?).into())
    }
}

#[cfg(test)]
thread_local! {
    /// Records made on this thread.
    static RECORDS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// The records made on this thread since the last call.
#[cfg(test)]
pub(crate) fn records_made() -> usize {
    RECORDS.with(std::cell::Cell::take)
}

#[cfg(test)]
thread_local! {
    /// As on a file system without locks, on this thread.
    static NO_RECORD: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// The record of a save going on.
#[derive(Debug)]
pub(crate) struct Record {
    path: PathBuf,
    /// The file being saved.
    target: PathBuf,
    /// Locked until the save is over.
    _lock: Locked,
}

impl Record {
    /// Record in `backups` that `target`, holding the bytes of `old` with a
    /// copy that is about to be named `backup`, with `token`, is to get those
    /// of `new`. Locked when this returns, and on the disk, but for its name
    /// when the backup will be in `backups` too: the caller then syncs the
    /// folder once for both. It is written under another name first, so that
    /// no half of a record is ever read.
    ///
    /// # Errors
    ///
    /// When it cannot be written, or the file system has no locks. Nothing
    /// is left then.
    pub(crate) fn make(
        backups: &Path,
        target: &Path,
        token: &str,
        backup: &Path,
        old: Sum,
        new: Sum,
        encoding: TextEncoding,
    ) -> io::Result<Self> {
        #[cfg(test)]
        if NO_RECORD.get() {
            return Err(io::ErrorKind::Unsupported.into());
        }
        let invalid = || io::Error::from(io::ErrorKind::InvalidInput);
        let target = std::path::absolute(target)?;
        if recorded_name(&target, token).file_name() != backup.file_name() {
            return Err(invalid());
        }
        let beside = folder_of(backup) != backups;
        let text = Told {
            saved: SystemTime::now(),
            encoding,
            old,
            new,
            beside,
            token: token.to_owned(),
            path: target.clone(),
        }
        .text();
        if text.len() as u64 > MAX_RECORD {
            return Err(invalid());
        }
        private_folder(backups)?;
        let path = backups.join(format!("{token}.{EXTENSION}"));
        let new_path = backups.join(format!("{token}.{EXTENSION}-new"));
        let mut options = fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        let file = options.open(&new_path)?;
        let written = Locked::new(file).and_then(|lock| {
            (&*lock).write_all(text.as_bytes())?;
            lock.sync_all()?;
            fs::rename(&new_path, &path)?;
            Ok(lock)
        });
        let lock = match written {
            Ok(lock) => lock,
            Err(e) => {
                let _ = fs::remove_file(&new_path);
                return Err(e);
            }
        };
        if beside {
            sync_dir(backups);
        }
        #[cfg(test)]
        RECORDS.with(|n| n.set(n.get() + 1));
        Ok(Self {
            path,
            target,
            _lock: lock,
        })
    }

    /// The save is over. Removed before the lock goes.
    ///
    /// # Errors
    ///
    /// When it cannot be removed, so its backup must stay.
    pub(crate) fn remove(self) -> io::Result<()> {
        remove_record(&self.path)
    }

    /// The old text could not be written back: this is to be told of
    /// whatever the file seems to hold.
    pub(crate) fn mark(self) {
        let failed = self.path.with_extension(FAILED);
        let path = match fs::rename(&self.path, &failed) {
            Ok(()) => failed,
            Err(_) => self.path,
        };
        sync_dir(folder_of(&path));
        UNRESTORED
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push((self.target, path));
    }
}

/// A plain file at `path` itself, opened, never through a link; for writing
/// too when `write` is set, though nothing is written to it.
fn open_plain(path: &Path, write: bool) -> io::Result<(fs::File, fs::Metadata)> {
    let plain = |meta: &fs::Metadata| {
        if meta.is_file() {
            Ok(())
        } else {
            Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "not a regular file",
            ))
        }
    };
    plain(&fs::symlink_metadata(path)?)?;
    let file = open_nonblocking(fs::OpenOptions::new().read(true).write(write), path)?;
    let meta = same_file(path, &file)?;
    plain(&meta)?;
    Ok((file, meta))
}

/// Whether `backup` holds the bytes `old` tells of. An error when that
/// cannot be told, [`io::ErrorKind::NotFound`] when it is not there.
fn holds(backup: &Path, old: Sum) -> io::Result<bool> {
    let (file, meta) = open_plain(backup, false)?;
    Ok(meta.len() == old.len && sum_of(&file, old.len)? == old)
}

/// The [`Sum`] of the first `len` bytes of `file` (fewer if it has fewer).
fn sum_of(file: &fs::File, len: u64) -> io::Result<Sum> {
    let mut file = file.take(len);
    let mut chunk = vec![0; CHUNK];
    let mut sum = Sum {
        len: 0,
        hash: fnv::OFFSET,
    };
    loop {
        match file.read(&mut chunk) {
            Ok(0) => return Ok(sum),
            Ok(n) => {
                sum.len += n as u64;
                sum.hash = fnv::update(sum.hash, &chunk[..n]);
            }
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            Err(e) => return Err(e),
        }
    }
}

/// Remove the record, then `backup` if it holds `old`.
fn discard(record: &Path, backup: &Path, old: Sum) -> io::Result<()> {
    let ours = match holds(backup, old) {
        Ok(ours) => ours,
        // Not there, or something else than a file is under its name.
        Err(e)
            if matches!(
                e.kind(),
                io::ErrorKind::NotFound | io::ErrorKind::InvalidInput
            ) =>
        {
            false
        }
        Err(e) => return Err(e),
    };
    remove_record(record)?;
    // On the disk before the backup goes: a marked record that came back
    // without it would still be told of, after the user deleted it.
    sync_dir(folder_of(record));
    match ours.then(|| fs::remove_file(backup)) {
        Some(Err(e)) if e.kind() != io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

/// The saves that were cut short, newest first, from the records in
/// `backups` (the folder given to [`crate::save_replacing`]).
///
/// A record another save or window holds is left alone. Where the file has
/// the new bytes, or the old ones, and can be flushed to the disk, nothing
/// was lost: the record and the backup are removed, as after a save that
/// succeeded. A record whose backup is gone is removed too. A save that
/// could not be undone is always returned. A damaged record is left as it
/// is, and so are backups without one.
///
/// Reads the files concerned, so not for the UI thread.
pub fn cut_saves(backups: &Path) -> Vec<CutSave> {
    cut_saves_with(backups, flush)
}

fn cut_saves_with(backups: &Path, flush: Flush) -> Vec<CutSave> {
    let Ok(backups) = std::path::absolute(backups) else {
        return Vec::new();
    };
    let Ok(entries) = fs::read_dir(&backups) else {
        return Vec::new();
    };
    let mut found: Vec<CutSave> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| {
            path.extension()
                .is_some_and(|e| e == EXTENSION || e == FAILED)
        })
        .filter_map(|record| examine(&backups, record, flush))
        .collect();
    found.sort_by(|a, b| b.saved.cmp(&a.saved).then_with(|| a.path.cmp(&b.path)));
    found
}

/// What the record at `record` leaves to tell.
fn examine(backups: &Path, record: PathBuf, flush: Flush) -> Option<CutSave> {
    // Open for writing: NFS locks no other handle for one alone.
    let (file, _) = open_plain(&record, true).ok()?;
    let file = Locked::new(file).ok()?;
    // The save it was of may have ended between the opening and the lock.
    same_file(&record, &file).ok()?;
    if !fs::symlink_metadata(&record).ok()?.is_file() {
        return None;
    }
    let mut text = String::new();
    (&*file)
        .take(MAX_RECORD + 1)
        .read_to_string(&mut text)
        .ok()?;
    if text.len() as u64 > MAX_RECORD {
        return None;
    }
    let told = Told::parse(&text)?;
    let failed = record.extension().is_some_and(|e| e == FAILED) || unrestored(&record);
    let backup = told.backup(backups)?;
    let holds_old = match holds(&backup, told.old) {
        Ok(holds_old) => holds_old,
        Err(_) if failed => false,
        // A name the file system refuses never was a backup's either.
        Err(e)
            if matches!(
                e.kind(),
                io::ErrorKind::NotFound | io::ErrorKind::InvalidFilename
            ) =>
        {
            // Not there for good only if its folder is there: a drive or a
            // share may be away.
            if folder_of(&backup).is_dir() {
                let _ = remove_record(&record);
            }
            return None;
        }
        // A link or another odd thing under its name: leave it all.
        Err(e) if e.kind() == io::ErrorKind::InvalidInput => return None,
        Err(_) => false,
    };
    let Some(state) = state_of(&told, holds_old, failed, flush) else {
        let _ = discard(&record, &backup, told.old);
        return None;
    };
    Some(CutSave {
        path: told.path,
        saved: told.saved,
        encoding: told.encoding,
        state,
        record,
        backup,
        old: told.old,
        _lock: file,
    })
}

/// The state of the file of a record, `None` when nothing was lost.
fn state_of(told: &Told, holds_old: bool, failed: bool, flush: Flush) -> Option<CutState> {
    let (file, meta) = match open_plain(&told.path, false) {
        Ok(opened) => opened,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Some(CutState::Missing),
        Err(_) => return Some(CutState::Unreadable),
    };
    // The old bytes count only while there is a copy that holds them.
    let old = holds_old.then_some(told.old);
    let len = meta.len();
    // A file of neither length is not read through.
    if failed || (len != told.new.len && old.is_none_or(|old| len != old.len)) {
        return Some(CutState::Incomplete);
    }
    match sum_of(&file, len) {
        Ok(sum) if sum != told.new && Some(sum) != old => Some(CutState::Incomplete),
        Ok(_) => flush(&told.path, &file).err().map(|_| CutState::Incomplete),
        Err(_) => Some(CutState::Unreadable),
    }
}

#[cfg(test)]
mod tests {
    use std::panic::{AssertUnwindSafe, catch_unwind};

    use super::*;
    use crate::file::{overwrite, set_time, write_in_place_with};

    const OLD: &[u8] = b"the old text, as it was\r\n";
    const NEW: &[u8] = b"the new text\r\nwhich is longer than the old one\r\n";

    /// A folder with `docs/a.txt` and an empty place for the backups.
    struct Place {
        _dir: tempfile::TempDir,
        backups: PathBuf,
        file: PathBuf,
    }

    impl Place {
        fn new() -> Self {
            Self::named("a.txt".as_ref())
        }

        fn named(name: &std::ffi::OsStr) -> Self {
            let dir = tempfile::tempdir().unwrap();
            let root = dir.path().canonicalize().unwrap();
            fs::create_dir(root.join("docs")).unwrap();
            let file = root.join("docs").join(name);
            let backups = root.join("data").join("save-backups");
            Self {
                _dir: dir,
                backups,
                file,
            }
        }

        /// A document save from [`OLD`] to [`NEW`] in place that stops dead
        /// where `write` panics: no cleaning up runs, and the locks go, as
        /// when the process dies.
        fn crash(&self, write: impl Fn(&fs::File)) {
            self.crash_from(OLD, NEW, write);
        }

        fn crash_from(&self, old: &[u8], new: &[u8], write: impl Fn(&fs::File)) {
            fs::write(&self.file, old).unwrap();
            let meta = fs::metadata(&self.file).unwrap();
            let died = catch_unwind(AssertUnwindSafe(|| {
                let die = |file: &fs::File, _: &[u8]| -> io::Result<()> {
                    write(file);
                    // Not `panic!`: the panic hook would print each time.
                    std::panic::resume_unwind(Box::new(()))
                };
                let to = Some(self.backups.as_path());
                let encoding = Some(TextEncoding::Utf8Bom);
                let _ =
                    write_in_place_with(&self.file, old, new, &meta, to, encoding, die, set_time);
            }));
            assert!(died.is_err());
        }

        /// The names in the backups folder.
        fn kept(&self) -> Vec<String> {
            let Ok(entries) = fs::read_dir(&self.backups) else {
                return Vec::new();
            };
            let mut names: Vec<String> = entries
                .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
                .collect();
            names.sort();
            names
        }

        fn record(&self) -> PathBuf {
            self.one(".text3-sa")
        }

        /// The backup in the backups folder.
        fn backup(&self) -> PathBuf {
            self.one(".text3-backup")
        }

        fn one(&self, part: &str) -> PathBuf {
            let name = self.kept().into_iter().find(|n| n.contains(part));
            self.backups.join(name.expect(part))
        }

        /// The value of `key` in the record.
        fn said(&self, key: &str) -> String {
            let text = fs::read_to_string(self.record()).unwrap();
            let line = text.lines().find_map(|l| l.strip_prefix(key)).unwrap();
            line.strip_prefix('=').unwrap().to_owned()
        }

        /// Change the value of `key` in the record.
        fn say(&self, key: &str, value: &str) {
            let text = fs::read_to_string(self.record()).unwrap();
            let line = format!("{key}={}\n", self.said(key));
            fs::write(
                self.record(),
                text.replace(&line, &format!("{key}={value}\n")),
            )
            .unwrap();
        }

        fn token(&self) -> String {
            self.said("backup").split_once(' ').unwrap().1.to_owned()
        }

        /// A document save from [`OLD`] to [`NEW`] in place, with `write`
        /// for both the writing and the writing back.
        fn save_with(
            &self,
            write: impl FnMut(&fs::File, &[u8]) -> io::Result<()>,
        ) -> io::Result<()> {
            fs::write(&self.file, OLD).unwrap();
            let meta = fs::metadata(&self.file).unwrap();
            let (to, encoding) = (Some(self.backups.as_path()), Some(TextEncoding::Utf8));
            write_in_place_with(&self.file, OLD, NEW, &meta, to, encoding, write, set_time)
                .map(drop)
        }

        fn only(&self) -> CutSave {
            let mut found = cut_saves(&self.backups);
            assert_eq!(found.len(), 1, "{found:?}");
            found.pop().unwrap()
        }

        fn nothing_to_report_or_keep(&self) {
            let found = cut_saves(&self.backups);
            assert!(found.is_empty(), "{found:?}");
            assert_eq!(self.kept(), Vec::<String>::new());
        }
    }

    fn nothing(_: &fs::File) {}

    fn truncated(file: &fs::File) {
        file.set_len(0).unwrap();
    }

    fn half(file: &fs::File) {
        overwrite(file, &NEW[..NEW.len() / 2]).unwrap();
    }

    fn whole(file: &fs::File) {
        overwrite(file, NEW).unwrap();
    }

    #[test]
    fn a_crash_before_the_file_is_touched_loses_nothing() {
        let place = Place::new();
        place.crash(nothing);
        assert_eq!(place.kept().len(), 2, "the backup and the record");
        place.nothing_to_report_or_keep();
        assert_eq!(fs::read(&place.file).unwrap(), OLD);
    }

    /// #1314: whenever the process dies around the moment the backup gets its
    /// name, no copy is left that nothing tells of.
    #[test]
    fn a_crash_while_the_backup_gets_its_name_leaves_nothing() {
        use crate::file::{DIE, Naming};
        for (when, left) in [(Naming::Before, 1), (Naming::After, 2)] {
            let place = Place::new();
            DIE.set(Some(when));
            place.crash(|_| unreachable!("the file is touched"));
            assert_eq!(DIE.get(), None, "{when:?}");
            assert_eq!(place.kept().len(), left, "{when:?}: {:?}", place.kept());
            assert!(place.record().exists(), "{when:?}");
            place.nothing_to_report_or_keep();
            assert_eq!(fs::read(&place.file).unwrap(), OLD);
        }
    }

    /// A record made for a name the file system then refuses goes: a numbered
    /// backup has none.
    #[test]
    fn a_record_of_a_name_the_backup_did_not_get_goes() {
        use crate::file::{DIE, Naming};
        let place = Place::new();
        DIE.set(Some(Naming::Refused));
        place.crash(truncated);
        assert_eq!(DIE.get(), None);
        assert_eq!(place.kept(), [".a.txt.text3-backup"]);
        assert_eq!(fs::read(place.backup()).unwrap(), OLD);
    }

    #[test]
    fn a_crash_after_the_write_loses_nothing() {
        let place = Place::new();
        place.crash(whole);
        assert_eq!(place.kept().len(), 2);
        place.nothing_to_report_or_keep();
        assert_eq!(fs::read(&place.file).unwrap(), NEW);
    }

    #[test]
    fn a_save_cut_short_is_reported_with_the_old_text() {
        for (cut, left) in [
            (truncated as fn(&fs::File), &b""[..]),
            (half, &NEW[..NEW.len() / 2]),
        ] {
            let place = Place::new();
            place.crash(cut);
            let nanos = place.said("time").parse().unwrap();
            let found = place.only();
            assert_eq!(found.path, place.file);
            assert_eq!(found.state, CutState::Incomplete);
            assert_eq!(found.encoding, TextEncoding::Utf8Bom);
            assert_eq!(
                found.saved,
                SystemTime::UNIX_EPOCH + std::time::Duration::from_nanos(nanos)
            );
            assert_eq!(found.read_old().unwrap(), OLD);
            // Looking changes nothing, and it is told of again.
            drop(found);
            assert_eq!(fs::read(&place.file).unwrap(), left);
            assert_eq!(place.only().state, CutState::Incomplete);
            assert_eq!(place.kept().len(), 2);
        }
    }

    /// Right length, wrong bytes: only the contents tell.
    #[test]
    fn the_contents_are_compared_not_only_the_length() {
        for len in [OLD.len(), NEW.len()] {
            let place = Place::new();
            place.crash(|file| overwrite(file, &vec![0; len]).unwrap());
            assert_eq!(place.only().state, CutState::Incomplete);
        }
    }

    #[test]
    fn a_file_that_is_gone_is_told_of() {
        let place = Place::new();
        place.crash(truncated);
        fs::remove_file(&place.file).unwrap();
        let found = place.only();
        assert_eq!(found.state, CutState::Missing);
        assert_eq!(found.read_old().unwrap(), OLD);
    }

    /// What cannot be read as a plain file: here a folder in its place.
    #[test]
    fn a_file_that_cannot_be_read_is_told_of() {
        let place = Place::new();
        place.crash(truncated);
        fs::remove_file(&place.file).unwrap();
        fs::create_dir(&place.file).unwrap();
        assert_eq!(place.only().state, CutState::Unreadable);
    }

    /// A link in the file's place is not followed, even to the same bytes.
    #[cfg(unix)]
    #[test]
    fn a_link_in_the_files_place_is_not_followed() {
        let place = Place::new();
        place.crash(truncated);
        let other = place.file.with_file_name("other");
        fs::write(&other, NEW).unwrap();
        fs::remove_file(&place.file).unwrap();
        std::os::unix::fs::symlink(&other, &place.file).unwrap();
        assert_eq!(place.only().state, CutState::Unreadable);
        assert_eq!(place.kept().len(), 2);
    }

    #[test]
    fn a_locked_record_is_left_alone() {
        let place = Place::new();
        // The file holds the new bytes, so only the lock keeps them.
        place.crash(whole);
        let held = Locked::new(fs::File::open(place.record()).unwrap()).unwrap();
        assert!(cut_saves(&place.backups).is_empty());
        assert_eq!(place.kept().len(), 2);
        drop(held);
        place.nothing_to_report_or_keep();
    }

    /// A program started at that moment has the open record too, until it
    /// runs: the lock must not last until then.
    #[test]
    fn a_lock_goes_although_another_handle_is_open() {
        let place = Place::new();
        place.crash(truncated);
        let first = place.only();
        let child = first._lock.try_clone().unwrap();
        drop(first);
        place.only();
        drop(child);
    }

    #[test]
    fn a_reported_save_is_locked_while_held() {
        let place = Place::new();
        place.crash(truncated);
        let first = place.only();
        assert!(cut_saves(&place.backups).is_empty(), "somebody is asking");
        drop(first);
        place.only();
    }

    /// The save itself holds the lock, from before the file is touched.
    #[test]
    fn a_save_going_on_is_not_reported() {
        let place = Place::new();
        fs::write(&place.file, OLD).unwrap();
        let meta = fs::metadata(&place.file).unwrap();
        let mut seen = false;
        let write = |file: &fs::File, data: &[u8]| {
            file.set_len(0)?;
            seen = cut_saves(&place.backups).is_empty() && place.kept().len() == 2;
            overwrite(file, data)
        };
        let (to, encoding) = (Some(place.backups.as_path()), Some(TextEncoding::Utf8));
        write_in_place_with(&place.file, OLD, NEW, &meta, to, encoding, write, set_time).unwrap();
        assert!(seen);
        assert_eq!(place.kept(), Vec::<String>::new(), "success leaves nothing");
    }

    #[test]
    fn a_failed_save_that_was_undone_leaves_nothing() {
        let place = Place::new();
        fs::write(&place.file, OLD).unwrap();
        let meta = fs::metadata(&place.file).unwrap();
        let mut writes = 0;
        let full = |file: &fs::File, data: &[u8]| {
            writes += 1;
            if writes == 1 {
                return Err(io::ErrorKind::StorageFull.into());
            }
            overwrite(file, data)
        };
        let (to, encoding) = (Some(place.backups.as_path()), Some(TextEncoding::Utf8));
        write_in_place_with(&place.file, OLD, NEW, &meta, to, encoding, full, set_time)
            .unwrap_err();
        assert_eq!(place.kept(), Vec::<String>::new());
    }

    #[test]
    fn a_failed_save_that_could_not_be_undone_is_reported() {
        let place = Place::new();
        fs::write(&place.file, OLD).unwrap();
        let meta = fs::metadata(&place.file).unwrap();
        let broken = |file: &fs::File, _: &[u8]| {
            file.set_len(0)?;
            Err(io::Error::other("broken disk"))
        };
        let (to, encoding) = (Some(place.backups.as_path()), Some(TextEncoding::Utf8));
        write_in_place_with(&place.file, OLD, NEW, &meta, to, encoding, broken, set_time)
            .unwrap_err();
        assert_eq!(place.only().read_old().unwrap(), OLD);
    }

    /// A reported save is ended by the caller alone, also once the report
    /// itself is dropped; no save does it. The old text stays.
    #[test]
    fn a_report_ends_only_when_the_caller_says_so() {
        let place = Place::new();
        place.crash(truncated);
        let found = place.only();
        let (report, backup) = (found.report(), found.backup().to_owned());
        assert_eq!(report.end().unwrap_err().kind(), io::ErrorKind::WouldBlock);
        drop(found);
        let save = |mode| {
            crate::save_replacing(&place.file, "whole again", TextEncoding::Utf8, mode, None)
                .unwrap()
        };
        save(crate::SaveMode::Overwrite);
        fs::remove_file(&place.file).unwrap();
        save(crate::SaveMode::CreateNew);
        // Someone else asks about it meanwhile.
        let held = place.only();
        assert!(report.end().is_err());
        drop(held);
        report.end().unwrap();
        report.end().unwrap();
        assert!(cut_saves(&place.backups).is_empty());
        assert_eq!(fs::read(backup).unwrap(), OLD);
    }

    #[test]
    fn delete_removes_the_backup_and_the_record() {
        let place = Place::new();
        place.crash(truncated);
        place.only().delete().unwrap();
        place.nothing_to_report_or_keep();
        assert_eq!(fs::read(&place.file).unwrap(), b"");
    }

    #[test]
    fn a_record_whose_backup_is_gone_is_removed() {
        let place = Place::new();
        place.crash(truncated);
        for name in place.kept() {
            if name.contains("text3-backup") {
                fs::remove_file(place.backups.join(name)).unwrap();
            }
        }
        place.nothing_to_report_or_keep();
    }

    /// A file under the backup's name that does not hold what the record
    /// says is never removed.
    #[test]
    fn another_backup_under_the_name_is_not_removed() {
        for (cut, reported) in [(truncated as fn(&fs::File), true), (whole, false)] {
            let place = Place::new();
            place.crash(cut);
            let backup = place.backup();
            fs::write(&backup, "somebody else's only copy").unwrap();
            let found = cut_saves(&place.backups);
            assert_eq!(found.len(), usize::from(reported));
            for found in found {
                let e = found.read_old().unwrap_err();
                assert_eq!(e.kind(), io::ErrorKind::InvalidData);
                found.delete().unwrap();
            }
            assert_eq!(fs::read(&backup).unwrap(), b"somebody else's only copy");
            assert_eq!(place.kept().len(), 1);
        }
    }

    /// The same for the folder of the file, where the backup goes when it
    /// cannot be in `save-backups`.
    #[test]
    fn a_backup_next_to_the_file_is_found() {
        let place = Place::new();
        place.crash(truncated);
        // As the record would say it had the backup gone next to the file.
        let backup = place.backup();
        let beside = place.file.with_file_name(backup.file_name().unwrap());
        place.say("backup", &format!("beside {}", place.token()));
        fs::rename(backup, &beside).unwrap();
        let found = place.only();
        assert_eq!(found.read_old().unwrap(), OLD);
        found.delete().unwrap();
        assert!(!beside.exists());
        assert_eq!(place.kept(), Vec::<String>::new());
    }

    /// A portable drive or a share that is not there now: nothing says the
    /// backup is gone for good.
    #[test]
    fn a_record_stays_while_the_folder_of_its_backup_is_away() {
        let place = Place::new();
        place.crash(truncated);
        let record = place.record();
        place.say("backup", &format!("beside {}", place.token()));
        let docs = place.file.parent().unwrap();
        fs::rename(docs, docs.with_file_name("away")).unwrap();
        assert!(cut_saves(&place.backups).is_empty());
        assert!(record.exists());
    }

    #[test]
    fn newest_first() {
        let place = Place::new();
        place.crash(truncated);
        let older = place.record();
        let second = place.file.with_file_name("b.txt");
        let other = Place {
            file: second.clone(),
            backups: place.backups.clone(),
            _dir: tempfile::tempdir().unwrap(),
        };
        other.crash(truncated);
        // The times are set here, as the clock may be set back meanwhile. In
        // whole seconds: Windows counts in steps of 100 ns.
        for name in place.kept().iter().filter(|n| n.ends_with(".text3-save")) {
            let record = place.backups.join(name);
            let time = if record == older { 1 } else { 2 } * 1_000_000_000_u64;
            let text = fs::read_to_string(&record).unwrap();
            let line = text.lines().find(|l| l.starts_with("time=")).unwrap();
            fs::write(&record, text.replace(line, &format!("time={time}"))).unwrap();
        }
        let found = cut_saves(&place.backups);
        let paths: Vec<_> = found.iter().map(|c| c.path.clone()).collect();
        assert_eq!(paths, [second, place.file.clone()]);
    }

    #[test]
    fn a_malformed_record_is_left_and_deletes_nothing() {
        let place = Place::new();
        place.crash(whole);
        let record = place.record();
        let good = fs::read_to_string(&record).unwrap();
        let line = |key: &str| {
            let found = good.lines().find(|l| l.starts_with(key)).unwrap();
            found.to_owned()
        };
        let swap = |key: &str, with: &str| good.replace(&line(key), with);
        let mut bad = vec![
            String::new(),
            "junk".to_owned(),
            good[..good.len() - 1].to_owned(),
            good[..good.len() / 2].to_owned(),
            format!("{good}more\n"),
            good.replace("text3-save 1", "text3-save 2"),
            swap("time=", "time=-1"),
            swap("time=", "time=999999999999999999999999999999999999"),
            swap("encoding=", "encoding=no-such"),
            swap("old=", "old=1"),
            swap("new=", "new=-1 00"),
            swap("backup=", "backup=folder 0"),
            swap("backup=", "backup=folder ../x"),
            swap("backup=", "backup=/etc/passwd"),
            swap("path=", "path="),
            swap("path=", "path=2"),
            swap("path=", "path=zz"),
            // Relative, and one without a file name.
            swap("path=", &format!("path={}", encoded(Path::new("a.txt")))),
            swap("path=", &format!("path={}", encoded(Path::new("/")))),
        ];
        // Right in every way but its size.
        bad.push(good.replace("time=", &format!("time={}", "0".repeat(1 << 20))));
        for text in bad {
            fs::write(&record, &text).unwrap();
            assert!(cut_saves(&place.backups).is_empty(), "{text:.200}");
            assert_eq!(place.kept().len(), 2, "{text:.200}");
        }
        fs::write(&record, &good).unwrap();
        place.nothing_to_report_or_keep();
    }

    fn encoded(path: &Path) -> String {
        encode_path(path)
    }

    /// A record can name any file, but only our own backup of it in the two
    /// places we put one is ever removed, never the file it names.
    #[test]
    fn a_hostile_record_removes_nothing_else() {
        let place = Place::new();
        place.crash(whole);
        let record = place.record();
        let good = fs::read_to_string(&record).unwrap();
        let victim = place.file.with_file_name("victim");
        fs::write(&victim, NEW).unwrap();
        let path = good.lines().find(|l| l.starts_with("path=")).unwrap();
        let text = good.replace(path, &format!("path={}", encoded(&victim)));
        fs::write(&record, text).unwrap();
        // The backup is named after another file: as far as the record goes
        // it is gone, so only the record goes.
        let backup = place.backup();
        assert!(cut_saves(&place.backups).is_empty());
        assert_eq!(fs::read(&victim).unwrap(), NEW);
        assert_eq!(fs::read(&backup).unwrap(), OLD);
        assert_eq!(place.kept().len(), 1);
    }

    #[cfg(unix)]
    #[test]
    fn links_among_the_backups_are_not_followed() {
        use std::os::unix::fs::symlink;
        // The record is a link.
        let place = Place::new();
        place.crash(whole);
        let record = place.record();
        let moved = place.file.with_file_name("moved");
        fs::rename(&record, &moved).unwrap();
        symlink(&moved, &record).unwrap();
        assert!(cut_saves(&place.backups).is_empty());
        assert_eq!(place.kept().len(), 2);

        // The backup is a link to a file with the very same bytes.
        let place = Place::new();
        place.crash(whole);
        let backup = place.backup();
        let theirs = place.file.with_file_name("theirs");
        fs::write(&theirs, OLD).unwrap();
        fs::remove_file(&backup).unwrap();
        symlink(&theirs, &backup).unwrap();
        assert!(cut_saves(&place.backups).is_empty());
        assert_eq!(fs::read(&theirs).unwrap(), OLD);
        assert!(fs::symlink_metadata(&backup).is_ok(), "the link stays");
    }

    #[test]
    fn other_files_among_the_backups_are_not_touched() {
        let place = Place::new();
        fs::create_dir_all(&place.backups).unwrap();
        fs::write(place.backups.join(".x.text3-backup"), "kept").unwrap();
        fs::write(place.backups.join("half.text3-save-new"), "text3-sa").unwrap();
        fs::create_dir(place.backups.join("d.text3-save")).unwrap();
        assert!(cut_saves(&place.backups).is_empty());
        assert_eq!(place.kept().len(), 3);
        assert!(cut_saves(&place.backups.join("no such")).is_empty());
    }

    #[cfg(unix)]
    #[test]
    fn the_record_is_private() {
        use std::os::unix::fs::PermissionsExt;
        let place = Place::new();
        place.crash(truncated);
        let mode = fs::metadata(place.record()).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
    }

    #[test]
    fn a_path_round_trips_through_a_record() {
        #[cfg(unix)]
        let odd: std::ffi::OsString = {
            use std::os::unix::ffi::OsStringExt;
            std::ffi::OsString::from_vec(b"/tmp/\xff\nodd= \xc3".to_vec())
        };
        #[cfg(windows)]
        let odd: std::ffi::OsString = {
            use std::os::windows::ffi::OsStringExt;
            // An unpaired surrogate.
            std::ffi::OsString::from_wide(&[0x43, 0x3a, 0x5c, 0xd800, 0x0a, 0x3d])
        };
        let odd = PathBuf::from(odd);
        assert_eq!(decode_path(&encode_path(&odd)), Some(odd));
    }

    /// A name that is not UTF-8. macOS file systems refuse such a name, so
    /// there only the record and the backup can be made.
    #[cfg(unix)]
    #[test]
    fn a_name_that_is_not_utf8_is_reported_under_it() {
        use std::os::unix::ffi::OsStrExt;
        let name = std::ffi::OsStr::from_bytes(b"n\xff.txt");
        let place = Place::named(name);
        if fs::write(&place.file, OLD).is_ok() {
            place.crash(truncated);
            let found = place.only();
            assert_eq!(found.path, place.file);
            assert_eq!(found.state, CutState::Incomplete);
            assert_eq!(found.read_old().unwrap(), OLD);
        } else {
            assert_eq!(std::env::consts::OS, "macos", "the name was refused");
            fs::create_dir_all(&place.backups).unwrap();
            let token = new_token();
            let backup = recorded_name(&place.backups.join(name), &token);
            fs::write(&backup, OLD).unwrap();
            let utf8 = TextEncoding::Utf8;
            let (old, new) = (Sum::of(OLD), Sum::of(NEW));
            let made = Record::make(&place.backups, &place.file, &token, &backup, old, new, utf8);
            drop(made.unwrap());
            let found = place.only();
            assert_eq!(found.path, place.file);
            // A lookup of it says there is no such file.
            assert_eq!(found.state, CutState::Missing);
            assert_eq!(found.read_old().unwrap(), OLD);
        }
    }

    /// A record cannot be written: the save goes on as it did before.
    #[cfg(unix)]
    #[test]
    fn a_save_goes_on_without_a_record() {
        use std::os::unix::fs::PermissionsExt;
        let place = Place::new();
        fs::create_dir_all(&place.backups).unwrap();
        let mode = |m| fs::set_permissions(&place.backups, fs::Permissions::from_mode(m)).unwrap();
        mode(0o500);
        if fs::write(place.backups.join("probe"), "").is_ok() {
            eprintln!("skipped: root may write everywhere");
            return;
        }
        fs::write(&place.file, OLD).unwrap();
        let meta = fs::metadata(&place.file).unwrap();
        let (to, encoding) = (Some(place.backups.as_path()), Some(TextEncoding::Utf8));
        let done = write_in_place_with(
            &place.file,
            OLD,
            NEW,
            &meta,
            to,
            encoding,
            overwrite,
            set_time,
        );
        mode(0o700);
        done.unwrap();
        assert_eq!(fs::read(&place.file).unwrap(), NEW);
        assert_eq!(place.kept(), Vec::<String>::new());
        let beside = fs::read_dir(place.file.parent().unwrap()).unwrap().count();
        assert_eq!(beside, 1, "nothing left");
    }

    /// A read may be answered from memory while the disk holds something
    /// else, so nothing goes before the file is known to be on the disk.
    #[test]
    fn nothing_is_removed_when_the_file_cannot_be_flushed() {
        for cut in [nothing as fn(&fs::File), whole] {
            let place = Place::new();
            place.crash(cut);
            let mut found = cut_saves_with(&place.backups, |_, _| Err(io::Error::other("EIO")));
            assert_eq!(found.len(), 1);
            assert_eq!(found.pop().unwrap().state, CutState::Incomplete);
            assert_eq!(place.kept().len(), 2);
            place.nothing_to_report_or_keep();
        }
    }

    /// A flush can succeed after one that failed, with the data lost: when
    /// the old text could not be put back, the file is not believed.
    #[test]
    fn a_save_that_could_not_be_undone_is_told_of_whatever_the_file_holds() {
        for left in [OLD, NEW] {
            let place = Place::new();
            place
                .save_with(|file, _| {
                    overwrite(file, left)?;
                    Err(io::Error::other("EIO"))
                })
                .unwrap_err();
            assert_eq!(fs::read(&place.file).unwrap(), left);
            let found = place.only();
            assert_eq!(found.state, CutState::Incomplete);
            assert_eq!(found.read_old().unwrap(), OLD);
            drop(found);
            assert_eq!(place.only().state, CutState::Incomplete);
            assert_eq!(place.kept().len(), 2);
            place.only().delete().unwrap();
            assert_eq!(place.kept(), Vec::<String>::new());
        }
    }

    /// Nor is it removed when its backup is not there.
    #[test]
    fn a_marked_record_stays_without_its_backup() {
        let place = Place::new();
        place.save_with(broken).unwrap_err();
        fs::remove_file(place.backup()).unwrap();
        let found = place.only();
        assert_eq!(
            found.read_old().unwrap_err().kind(),
            io::ErrorKind::NotFound
        );
        drop(found);
        assert_eq!(place.kept().len(), 1);
    }

    fn broken(file: &fs::File, _: &[u8]) -> io::Result<()> {
        file.set_len(0)?;
        Err(io::Error::other("broken disk"))
    }

    /// Saved again all right, the file is whole: the record goes, the old
    /// text stays.
    #[test]
    fn a_later_save_ends_the_report_and_keeps_the_old_text() {
        use crate::{SaveMode, save_replacing};
        let place = Place::new();
        place.save_with(broken).unwrap_err();
        let backup = place.backup();
        let to = Some(place.backups.as_path());
        let save = |path: &Path| {
            let mode = SaveMode::Overwrite;
            save_replacing(path, "newer", TextEncoding::Utf8, mode, to).unwrap();
        };
        save(&place.file.with_file_name("other.txt"));
        assert_eq!(place.kept().len(), 2, "another file");
        save(&place.file);
        assert!(cut_saves(&place.backups).is_empty());
        assert_eq!(fs::read(&backup).unwrap(), OLD);
        assert_eq!(place.kept().len(), 1);
    }

    /// Only an Overwrite is surely the whole text the user has: a save that
    /// expects what is on the disk may be built on the damaged file.
    #[test]
    fn a_later_save_over_what_was_read_keeps_the_report() {
        use crate::{SaveMode, load, save_replacing};
        let place = Place::new();
        place.save_with(broken).unwrap_err();
        let known = load(&place.file).unwrap().fingerprint;
        let to = Some(place.backups.as_path());
        let mode = SaveMode::Expect(&known);
        save_replacing(&place.file, "built on it", TextEncoding::Utf8, mode, to).unwrap();
        assert_eq!(place.only().read_old().unwrap(), OLD);
    }

    /// The record cannot be marked: this process remembers.
    #[test]
    fn a_save_whose_record_cannot_be_marked_is_still_told_of() {
        let place = Place::new();
        let mut calls = 0;
        place
            .save_with(|file, _| {
                calls += 1;
                if calls == 1 {
                    // A folder where the marked record would go.
                    fs::create_dir(place.record().with_extension(FAILED)).unwrap();
                }
                overwrite(file, OLD)?;
                Err(io::Error::other("EIO"))
            })
            .unwrap_err();
        assert!(place.record().is_file());
        let found = place.only();
        assert_eq!(found.state, CutState::Incomplete);
        assert_eq!(found.read_old().unwrap(), OLD);
    }

    /// Two files of one name with the same old text, as in two windows: a
    /// record left behind for one never gets the backup of the other.
    #[test]
    fn a_stale_record_does_not_take_another_saves_backup() {
        for beside in [false, true] {
            let place = Place::new();
            place.crash(truncated);
            if beside {
                place.say("backup", &format!("beside {}", place.token()));
            }
            // Stale: its backup is gone.
            fs::remove_file(place.backup()).unwrap();
            let blocked = place.file.parent().unwrap().with_file_name("a file");
            fs::write(&blocked, "").unwrap();
            let other = Place {
                file: if beside {
                    place.file.clone()
                } else {
                    place.file.parent().unwrap().with_file_name("a.txt")
                },
                // A backup next to the file, as `save-backups` cannot take it.
                backups: if beside {
                    blocked
                } else {
                    place.backups.clone()
                },
                _dir: tempfile::tempdir().unwrap(),
            };
            let mut kept = false;
            other
                .save_with(|file, data| {
                    for found in cut_saves(&place.backups) {
                        found.delete()?;
                    }
                    let mut all = fs::read_dir(&place.backups)?
                        .chain(fs::read_dir(other.file.parent().unwrap())?);
                    kept = all.any(|e| {
                        let name = e.unwrap().file_name();
                        name.to_string_lossy().contains("text3-backup")
                    });
                    overwrite(file, data)
                })
                .unwrap();
            assert!(kept, "beside: {beside}");
            place.nothing_to_report_or_keep();
        }
    }

    /// The backup goes only after the record is gone for good.
    #[test]
    fn the_backup_stays_while_its_record_cannot_be_removed() {
        let in_the_way = |record: &Path| {
            fs::rename(record, record.with_extension("moved")).unwrap();
            fs::create_dir(record).unwrap();
        };
        let place = Place::new();
        place
            .save_with(|file, data| {
                in_the_way(&place.record());
                overwrite(file, data)
            })
            .unwrap();
        assert_eq!(fs::read(place.backup()).unwrap(), OLD, "after a save");

        let place = Place::new();
        place.crash(truncated);
        let found = place.only();
        in_the_way(&place.record());
        assert!(found.delete().is_err());
        assert_eq!(fs::read(place.backup()).unwrap(), OLD, "on delete");
    }

    /// Only the record cannot be made: the save goes on, with the backup.
    #[test]
    fn a_save_goes_on_when_only_the_record_cannot_be_made() {
        let place = Place::new();
        NO_RECORD.set(true);
        let mut seen = Vec::new();
        let done = place.save_with(|file, data| {
            seen = place.kept();
            overwrite(file, data)
        });
        place.crash(truncated);
        NO_RECORD.set(false);
        done.unwrap();
        assert!(
            seen.len() == 1 && seen[0].contains("text3-backup"),
            "{seen:?}"
        );
        assert_eq!(fs::read(place.backup()).unwrap(), OLD, "kept by a crash");
        assert_eq!(place.kept().len(), 1);
        assert!(cut_saves(&place.backups).is_empty());
    }

    /// The backup is there; what the record says about it is not right.
    #[test]
    fn a_wrong_record_leaves_the_backup() {
        let other = "0".repeat(32);
        let long = "0".repeat(33);
        // Of the right length: only the characters are wrong.
        let slash = format!("/{}", "0".repeat(31));
        let letters = "g".repeat(32);
        let cases: [(&str, String, usize); 9] = [
            // Rejected, so left as it is.
            ("backup", "folder ..".to_owned(), 2),
            (
                "backup",
                "folder ../../etc/passwd/aaaaaaaaaaaa".to_owned(),
                2,
            ),
            ("backup", format!("folder {long}"), 2),
            ("backup", format!("folder {slash}"), 2),
            ("backup", format!("folder {letters}"), 2),
            ("backup", format!("folder {}", &other[1..]), 2),
            ("path", encode_path(Path::new("/tmp/..")), 2),
            // About a backup that is not there.
            ("backup", format!("folder {other}"), 1),
            // About other old bytes.
            ("old", "1 0".to_owned(), 1),
        ];
        for (key, value, left) in cases {
            let place = Place::new();
            place.crash(whole);
            let backup = place.backup();
            place.say(key, &value);
            // Files where an unchecked token would lead, with the old bytes,
            // so that they would be taken for the backup and removed.
            let planted = value.strip_prefix("folder ").filter(|t| t.len() == 32);
            let planted = planted.filter(|t| *t != other).map(|token| {
                let at = recorded_name(&place.backups.join("a.txt"), token);
                fs::create_dir_all(at.parent().unwrap()).unwrap();
                fs::write(&at, OLD).unwrap();
                at
            });
            assert!(cut_saves(&place.backups).is_empty(), "{value}");
            assert_eq!(fs::read(&backup).unwrap(), OLD, "{value}");
            let mut left = left;
            if let Some(planted) = planted {
                assert_eq!(fs::read(planted).unwrap(), OLD, "{value}");
                left += 1;
            }
            assert_eq!(place.kept().len(), left, "{value}");
        }
    }

    /// The lock needs a handle open for writing on NFS.
    #[cfg(unix)]
    #[test]
    fn a_record_that_cannot_be_opened_for_writing_is_left() {
        use std::os::unix::fs::PermissionsExt;
        let place = Place::new();
        place.crash(whole);
        let record = place.record();
        fs::set_permissions(&record, fs::Permissions::from_mode(0o400)).unwrap();
        if fs::OpenOptions::new().write(true).open(&record).is_ok() {
            eprintln!("skipped: root may write everything");
            return;
        }
        assert!(cut_saves(&place.backups).is_empty());
        assert_eq!(place.kept().len(), 2);
    }

    /// Only a document written in place is recorded: not an export, not a
    /// save through a temporary file.
    #[test]
    fn what_is_recorded() {
        use crate::{SaveMode, export, save_replacing};
        let place = Place::new();
        fs::write(&place.file, OLD).unwrap();
        let to = Some(place.backups.as_path());
        let save = || {
            let mode = SaveMode::Overwrite;
            save_replacing(&place.file, "new", TextEncoding::Utf8, mode, to).unwrap();
        };
        records_made();
        save();
        assert_eq!(records_made(), 0, "an ordinary save");
        assert!(!place.backups.exists(), "and it does nothing else");
        // Another name makes it a save in place, where names are counted.
        fs::hard_link(&place.file, place.file.with_file_name("twin")).unwrap();
        save();
        assert_eq!(records_made(), usize::from(cfg!(unix)));
        export(&place.file, b"zip", to).unwrap();
        assert_eq!(records_made(), 0, "an export");
        assert_eq!(place.kept(), Vec::<String>::new());
    }
}
