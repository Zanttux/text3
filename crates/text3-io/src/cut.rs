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
//! backup=<folder|beside> <number of the backup's name>
//! path=<the file's absolute path, hex: bytes, on Windows UTF-16 units>
//! end
//! ```
//!
//! Records are not trusted. One names no file to remove: only where among
//! our own names for a backup of `path` it is, in the backups folder or
//! next to the file. That file is removed only while it holds the old bytes
//! the record tells of.
//!
//! The new bytes have no copy to compare with, so "the file holds them" is
//! their length and 64-bit FNV-1a. What can be there after a crash is
//! accident (a file cut off, blocks of zeros or of older data), and FNV-1a
//! gives another value for any change of one byte, and for other accidents
//! but about once in 2^57 or less. It is not cryptographic, and need not
//! be: whoever could forge a match can change the file anyway. It is the
//! hash that already decides whether a file changed since it was opened.

use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::encoding::TextEncoding;
use crate::file::{backup_names, folder_of, open_loadable, private_folder, same_file, sync_dir};
use crate::fnv;
use crate::recovery::{encoding_name, encoding_named};

const EXTENSION: &str = "text3-save";
const FIRST_LINE: &str = "text3-save 1";
/// Room for the longest path any system takes, twice over in hex.
const MAX_RECORD: u64 = 256 * 1024;
const CHUNK: usize = 64 * 1024;

/// What is wrong with the file of a save that did not finish.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CutState {
    /// It holds neither the text it had before the save nor the new one.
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
    _lock: fs::File,
}

impl CutSave {
    /// The bytes the file held before the save.
    ///
    /// # Errors
    ///
    /// Fails when the backup cannot be read, and with
    /// [`io::ErrorKind::InvalidData`] when it does not hold those bytes.
    pub fn read_old(&self) -> io::Result<Vec<u8>> {
        let (file, meta) = open_plain(&self.backup)?;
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

    /// Remove the backup and the record. A file under the backup's name
    /// that does not hold the old bytes stays: it may be another save's.
    ///
    /// # Errors
    ///
    /// Fails when either cannot be read or removed; it is then told of
    /// again.
    pub fn delete(self) -> io::Result<()> {
        discard(&self.record, &self.backup, self.old)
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
    number: usize,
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
            self.number,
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
        let (place, n) = value("backup")?.split_once(' ')?;
        let beside = match place {
            "folder" => false,
            "beside" => true,
            _ => return None,
        };
        let path = decode_path(value("path")?)?;
        if lines.next().is_some() || !path.is_absolute() {
            return None;
        }
        Some(Self {
            saved,
            encoding,
            old,
            new,
            beside,
            number: number(n)?,
            path,
        })
    }

    /// The backup the record is about, which is always one of our own names
    /// for a backup of `path`.
    fn backup(&self, backups: &Path) -> Option<PathBuf> {
        let dir = if self.beside {
            folder_of(&self.path)
        } else {
            backups
        };
        backup_names(&dir.join(self.path.file_name()?)).nth(self.number)
    }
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

/// The record of a save going on.
#[derive(Debug)]
pub(crate) struct Record {
    path: PathBuf,
    /// Locked until the save is over.
    _lock: fs::File,
}

impl Record {
    /// Record in `backups` that `target`, holding the bytes of `old` with a
    /// copy at `backup`, is about to get those of `new`. On the disk and locked when this
    /// returns. It is written under another name first, so that no half of
    /// a record is ever read.
    ///
    /// # Errors
    ///
    /// When it cannot be written, or the file system has no locks. Nothing
    /// is left then.
    pub(crate) fn make(
        backups: &Path,
        target: &Path,
        backup: &Path,
        old: Sum,
        new: Sum,
        encoding: TextEncoding,
    ) -> io::Result<Self> {
        use std::sync::atomic::{AtomicU32, Ordering};
        static COUNTER: AtomicU32 = AtomicU32::new(0);
        let invalid = || io::Error::from(io::ErrorKind::InvalidInput);
        let target = std::path::absolute(target)?;
        let name = backup.file_name();
        let number = backup_names(&target)
            .position(|p| p.file_name() == name)
            .ok_or_else(invalid)?;
        let saved = SystemTime::now();
        let text = Told {
            saved,
            encoding,
            old,
            new,
            beside: folder_of(backup) != backups,
            number,
            path: target,
        }
        .text();
        if text.len() as u64 > MAX_RECORD {
            return Err(invalid());
        }
        private_folder(backups)?;
        let nanos = saved.duration_since(UNIX_EPOCH).unwrap_or_default();
        let unique = format!(
            "{:x}-{}-{}.{EXTENSION}",
            nanos.as_nanos(),
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        );
        let path = backups.join(&unique);
        let new_path = backups.join(format!("{unique}-new"));
        let mut options = fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        let mut file = options.open(&new_path)?;
        let written = file
            .try_lock()
            .map_err(io::Error::from)
            .and_then(|()| file.write_all(text.as_bytes()))
            .and_then(|()| file.sync_all())
            .and_then(|()| fs::rename(&new_path, &path));
        if let Err(e) = written {
            let _ = fs::remove_file(&new_path);
            return Err(e);
        }
        sync_dir(backups);
        #[cfg(test)]
        RECORDS.with(|n| n.set(n.get() + 1));
        Ok(Self { path, _lock: file })
    }

    /// The save is over.
    pub(crate) fn remove(self) {
        // Removed before the lock goes.
        let _ = fs::remove_file(&self.path);
    }
}

/// A plain file at `path` itself, opened, never through a link.
fn open_plain(path: &Path) -> io::Result<(fs::File, fs::Metadata)> {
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
    let file = open_loadable(path)?;
    let meta = same_file(path, &file)?;
    plain(&meta)?;
    Ok((file, meta))
}

/// Whether `backup` holds the bytes `old` tells of. An error when that
/// cannot be told, [`io::ErrorKind::NotFound`] when it is not there.
fn holds(backup: &Path, old: Sum) -> io::Result<bool> {
    let (file, meta) = open_plain(backup)?;
    Ok(meta.len() == old.len && sum_of(file, old.len)? == old)
}

/// The [`Sum`] of the first `len` bytes of `file` (fewer if it has fewer).
fn sum_of(file: fs::File, len: u64) -> io::Result<Sum> {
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

/// Whether the two files hold the very same bytes.
fn same_bytes(a: &Path, b: &Path) -> io::Result<bool> {
    let ((mut a, a_meta), (b, b_meta)) = (open_plain(a)?, open_plain(b)?);
    if a_meta.len() != b_meta.len() {
        return Ok(false);
    }
    let mut b = io::BufReader::with_capacity(CHUNK, b);
    let mut chunk = vec![0; CHUNK];
    let mut other = vec![0; CHUNK];
    loop {
        let n = match a.read(&mut chunk) {
            Ok(0) => return Ok(b.read(&mut other)? == 0),
            Ok(n) => n,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        };
        match b.read_exact(&mut other[..n]) {
            Ok(()) if chunk[..n] == other[..n] => {}
            Err(e) if e.kind() != io::ErrorKind::UnexpectedEof => return Err(e),
            _ => return Ok(false),
        }
    }
}

/// Remove `backup`, if it holds `old`, and then the record.
fn discard(record: &Path, backup: &Path, old: Sum) -> io::Result<()> {
    let gone = |result: io::Result<()>| match result {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        result => result,
    };
    gone(match holds(backup, old) {
        Ok(true) => fs::remove_file(backup),
        result => result.map(drop),
    })?;
    gone(fs::remove_file(record))
}

/// The saves that were cut short, newest first, from the records in
/// `backups` (the folder given to [`crate::save_replacing`]).
///
/// A record another save or window holds is left alone. Where the file has
/// exactly the new bytes, or exactly the old ones, nothing was lost: the
/// backup and the record are removed, as after a save that succeeded. A
/// record whose backup is gone is removed too. A damaged record is left as
/// it is, and so are backups without one.
///
/// Reads the files concerned, so not for the UI thread.
pub fn cut_saves(backups: &Path) -> Vec<CutSave> {
    let Ok(backups) = std::path::absolute(backups) else {
        return Vec::new();
    };
    let Ok(entries) = fs::read_dir(&backups) else {
        return Vec::new();
    };
    let mut found: Vec<CutSave> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|e| e == EXTENSION))
        .filter_map(|record| examine(&backups, record))
        .collect();
    found.sort_by(|a, b| b.saved.cmp(&a.saved).then_with(|| a.path.cmp(&b.path)));
    found
}

/// What the record at `record` leaves to tell.
fn examine(backups: &Path, record: PathBuf) -> Option<CutSave> {
    let (file, _) = open_plain(&record).ok()?;
    file.try_lock().ok()?;
    // The save it was of may have ended between the opening and the lock.
    same_file(&record, &file).ok()?;
    if !fs::symlink_metadata(&record).ok()?.is_file() {
        return None;
    }
    let mut text = String::new();
    (&file)
        .take(MAX_RECORD + 1)
        .read_to_string(&mut text)
        .ok()?;
    if text.len() as u64 > MAX_RECORD {
        return None;
    }
    let told = Told::parse(&text)?;
    let backup = told.backup(backups)?;
    let holds_old = match holds(&backup, told.old) {
        Ok(holds_old) => holds_old,
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            // Not there for good only if its folder is there: a drive or a
            // share may be away.
            if folder_of(&backup).is_dir() {
                let _ = fs::remove_file(&record);
            }
            return None;
        }
        // A link or another odd thing under its name: leave it all.
        Err(e) if e.kind() == io::ErrorKind::InvalidInput => return None,
        Err(_) => false,
    };
    let state = match open_plain(&told.path) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Some(CutState::Missing),
        Err(_) => Some(CutState::Unreadable),
        Ok((file, meta)) => state_of(file, meta.len(), &told, &backup, holds_old)
            .unwrap_or(Some(CutState::Unreadable)),
    };
    let Some(state) = state else {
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

/// The state of the file that is there, `None` when nothing was lost.
fn state_of(
    file: fs::File,
    len: u64,
    told: &Told,
    backup: &Path,
    holds_old: bool,
) -> io::Result<Option<CutState>> {
    // A file of neither length is not read through.
    let new = len == told.new.len && sum_of(file, len)? == told.new;
    let old = !new && holds_old && len == told.old.len && same_bytes(&told.path, backup)?;
    Ok((!new && !old).then_some(CutState::Incomplete))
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
            let name = self.kept().into_iter().find(|n| n.ends_with(".text3-save"));
            self.backups.join(name.expect("a record"))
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
            let before = SystemTime::now();
            place.crash(cut);
            let found = place.only();
            assert_eq!(found.path, place.file);
            assert_eq!(found.state, CutState::Incomplete);
            assert_eq!(found.encoding, TextEncoding::Utf8Bom);
            assert!(found.saved >= before && found.saved <= SystemTime::now());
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
        let held = fs::File::open(place.record()).unwrap();
        held.try_lock().unwrap();
        assert!(cut_saves(&place.backups).is_empty());
        assert_eq!(place.kept().len(), 2);
        drop(held);
        place.nothing_to_report_or_keep();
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
    /// says may be another save's: it is never removed.
    #[test]
    fn another_backup_under_the_name_is_not_removed() {
        for (cut, reported) in [(truncated as fn(&fs::File), true), (whole, false)] {
            let place = Place::new();
            place.crash(cut);
            let backup = place.backups.join(".a.txt.text3-backup");
            fs::write(&backup, "somebody else's only copy").unwrap();
            let found = cut_saves(&place.backups);
            assert_eq!(found.len(), usize::from(reported));
            for found in found {
                assert_eq!(
                    found.read_old().unwrap_err().kind(),
                    io::ErrorKind::InvalidData
                );
                found.delete().unwrap();
            }
            assert_eq!(fs::read(&backup).unwrap(), b"somebody else's only copy");
            assert_eq!(place.kept(), [".a.txt.text3-backup"]);
        }
    }

    /// The same for the folder of the file, where the backup goes when it
    /// cannot be in `save-backups`.
    #[test]
    fn a_backup_next_to_the_file_is_found() {
        let place = Place::new();
        place.crash(truncated);
        // As the record would say it had the backup gone next to the file.
        let record = place.record();
        let text = fs::read_to_string(&record).unwrap();
        fs::write(&record, text.replace("backup=folder 0", "backup=beside 3")).unwrap();
        let beside = place.file.with_file_name(".a.txt.text3-backup-3");
        fs::rename(place.backups.join(".a.txt.text3-backup"), &beside).unwrap();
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
        let text = fs::read_to_string(&record).unwrap();
        fs::write(&record, text.replace("backup=folder", "backup=beside")).unwrap();
        let docs = place.file.parent().unwrap();
        fs::rename(docs, docs.with_file_name("away")).unwrap();
        assert!(cut_saves(&place.backups).is_empty());
        assert!(record.exists());
    }

    #[test]
    fn newest_first() {
        let place = Place::new();
        place.crash(truncated);
        std::thread::sleep(std::time::Duration::from_millis(20));
        let second = place.file.with_file_name("b.txt");
        let first = Place {
            file: second.clone(),
            backups: place.backups.clone(),
            _dir: tempfile::tempdir().unwrap(),
        };
        first.crash(truncated);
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
            swap("backup=", "backup=folder 100"),
            swap("backup=", "backup=folder ../x"),
            swap("backup=", "backup=/etc/passwd"),
            swap("path=", "path="),
            swap("path=", "path=2"),
            swap("path=", "path=zz"),
            // Relative, and one without a file name.
            swap("path=", &format!("path={}", encoded(Path::new("a.txt")))),
            swap("path=", &format!("path={}", encoded(Path::new("/")))),
        ];
        bad.push(format!("{good}{}", " ".repeat(1 << 20)));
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
        assert!(cut_saves(&place.backups).is_empty());
        assert_eq!(fs::read(&victim).unwrap(), NEW);
        assert_eq!(place.kept(), [".a.txt.text3-backup"]);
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
        let backup = place.backups.join(".a.txt.text3-backup");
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
            fs::create_dir_all(&place.backups).unwrap();
            let backup = crate::file::backup_names(&place.backups.join(name))
                .next()
                .unwrap();
            fs::write(&backup, OLD).unwrap();
            let utf8 = TextEncoding::Utf8;
            let (old, new) = (Sum::of(OLD), Sum::of(NEW));
            let made = Record::make(&place.backups, &place.file, &backup, old, new, utf8);
            drop(made.unwrap());
            let found = place.only();
            assert_eq!(found.path, place.file);
            assert_ne!(found.state, CutState::Incomplete);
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
