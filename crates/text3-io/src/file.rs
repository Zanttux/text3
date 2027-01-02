use std::fs;
use std::io::{self, Read, Seek, Write};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::attrs::Kept;
use crate::cut::{self, Record, Sum, new_token};
use crate::encoding::{DecodeError, EncodeError, TextEncoding, decode, decode_as, encode};
use crate::fnv;

/// What the editor knew about a file's on-disk state.
///
/// The content hash is FNV-1a (64-bit): stable across runs and versions, so
/// crash-recovery snapshots can record the state their edits were based on
/// and tell later whether the file changed. It detects accidental changes;
/// it is not cryptographic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fingerprint {
    len: u64,
    modified: Option<SystemTime>,
    hash: u64,
}

impl Fingerprint {
    fn of(bytes: &[u8], meta: &fs::Metadata) -> Self {
        Self {
            len: bytes.len() as u64,
            modified: meta.modified().ok(),
            hash: fnv::hash(bytes),
        }
    }

    /// Rebuild a fingerprint recorded earlier (see [`Self::len`] etc.).
    pub fn from_parts(len: u64, modified: Option<SystemTime>, hash: u64) -> Self {
        Self {
            len,
            modified,
            hash,
        }
    }

    pub fn len(&self) -> u64 {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn modified(&self) -> Option<SystemTime> {
        self.modified
    }

    pub fn content_hash(&self) -> u64 {
        self.hash
    }

    /// Same length and content hash: the file holds the same bytes, even
    /// if it was touched (modification time changed).
    pub fn same_content(&self, other: &Self) -> bool {
        self.len == other.len && self.hash == other.hash
    }

    /// The file's size and modification time are still these: it is taken
    /// to be unchanged without reading it (#1190). Saving reads it anyway.
    pub fn same_stamp(&self, meta: &fs::Metadata) -> bool {
        self.modified.is_some() && self.len == meta.len() && self.modified == meta.modified().ok()
    }
}

#[derive(Debug)]
pub struct Loaded {
    pub text: String,
    pub encoding: TextEncoding,
    pub fingerprint: Fingerprint,
}

#[derive(Debug, thiserror::Error)]
pub enum LoadError {
    #[error("could not read {path}: {source}")]
    Io { path: PathBuf, source: io::Error },
    #[error("could not decode {path}: {source}")]
    Decode { path: PathBuf, source: DecodeError },
}

#[derive(Debug, thiserror::Error)]
pub enum SaveError {
    /// The file on disk differs from the version the document was based on.
    /// Nothing was written.
    #[error("{path} changed on disk since it was opened")]
    ExternalChange { path: PathBuf },
    /// A character cannot be represented in the file's encoding. Nothing
    /// was written.
    #[error("{source}")]
    Unencodable { path: PathBuf, source: EncodeError },
    /// The target is marked read-only. Nothing was written.
    #[error("{path} is read-only")]
    ReadOnly { path: PathBuf },
    #[error("could not save {path}: {source}")]
    Io { path: PathBuf, source: io::Error },
}

/// How `save` treats an existing file at the target path.
#[derive(Debug, Clone, Copy)]
pub enum SaveMode<'a> {
    /// The file must still match this fingerprint (normal Save).
    Expect(&'a Fingerprint),
    /// The file must not exist (Save As to a new path, recovery export).
    CreateNew,
    /// Replace whatever is there. Only after explicit user confirmation.
    Overwrite,
}

/// Load with an encoding the user chose (e.g. "Reopen with Encoding").
///
/// # Errors
///
/// [`LoadError::Io`] when the file or its metadata cannot be read.
/// [`LoadError::Decode`] when [`decode_as`] rejects the bytes.
pub fn load_as(path: &Path, encoding: TextEncoding) -> Result<Loaded, LoadError> {
    let io_err = |source| LoadError::Io {
        path: path.to_owned(),
        source,
    };
    let (bytes, meta) = read_loadable(path).map_err(io_err)?;
    let text = decode_as(&bytes, encoding).map_err(|source| LoadError::Decode {
        path: path.to_owned(),
        source,
    })?;
    Ok(Loaded {
        text,
        encoding,
        fingerprint: Fingerprint::of(&bytes, &meta),
    })
}

/// # Errors
///
/// As [`load_into`].
pub fn load(path: &Path) -> Result<Loaded, LoadError> {
    let mut text = String::with_capacity(
        fs::metadata(path)
            .map(|m| usize::try_from(m.len()).unwrap_or(0))
            .unwrap_or(0),
    );
    let info = load_into(path, &mut |s| text.push_str(s))?;
    Ok(Loaded {
        text,
        encoding: info.encoding,
        fingerprint: info.fingerprint,
    })
}

/// What [`load_into`] found besides the text.
#[derive(Debug)]
pub struct LoadInfo {
    pub encoding: TextEncoding,
    pub fingerprint: Fingerprint,
}

/// Bytes read per piece by [`load_into`].
const LOAD_CHUNK: usize = 1 << 20;

/// Files at least this large are hashed on a second thread while the text
/// is decoded and passed on (#312), so the two overlap instead of adding
/// up.
const HASH_APART_BYTES: u64 = 4 << 20;

/// Pieces waiting for the hashing thread at most. Memory: this many
/// [`LOAD_CHUNK`]s, plus the one being hashed and the one being read; one
/// waiting piece already keeps the thread busy.
const HASH_QUEUE: usize = 2;

/// [`load`] without holding the file twice in memory (#220): the text is
/// passed to `sink` in pieces while the file is read, so a caller can
/// build its own buffer (a rope) directly. Same encoding, fingerprint and
/// errors as [`load`]. On an error `sink` may already have received the
/// start of the text; discard it. UTF-16 files are decoded whole and
/// passed on in one piece.
///
/// # Errors
///
/// [`LoadError::Io`] when the file cannot be opened, read or rewound, or
/// its metadata cannot be read. [`LoadError::Decode`] when the bytes are not
/// valid for the detected encoding (the cases of [`decode`]), including a
/// UTF-8 character cut off at the end of the file.
pub fn load_into(path: &Path, sink: &mut dyn FnMut(&str)) -> Result<LoadInfo, LoadError> {
    load_into_chunked(path, sink, LOAD_CHUNK, HASH_APART_BYTES)
}

#[cfg(test)]
thread_local! {
    /// Tests: the next hashing thread started from this thread fails.
    static FAIL_HASHER: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Files of at least `hash_apart_from` bytes (by the open handle) are
/// hashed on a second thread: the same hash; inline when the thread cannot
/// be started, and again inline from the same handle if it fails.
fn load_into_chunked(
    path: &Path,
    sink: &mut dyn FnMut(&str),
    chunk: usize,
    hash_apart_from: u64,
) -> Result<LoadInfo, LoadError> {
    use crate::encoding::{STREAM_HEAD, Utf8Stream, streamable};
    use std::io::{Read, Seek};

    let io_err = |source| LoadError::Io {
        path: path.to_owned(),
        source,
    };
    let decode_err = |source| LoadError::Decode {
        path: path.to_owned(),
        source,
    };
    let mut file = open_loadable(path).map_err(io_err)?;
    let hash_apart = file.metadata().is_ok_and(|m| m.len() >= hash_apart_from);
    let mut head = Vec::with_capacity(STREAM_HEAD);
    (&mut file)
        .take(STREAM_HEAD as u64)
        .read_to_end(&mut head)
        .map_err(io_err)?;

    let Some(encoding) = streamable(&head) else {
        let mut bytes = head;
        file.read_to_end(&mut bytes).map_err(io_err)?;
        let meta = file.metadata().map_err(io_err)?;
        let (text, encoding) = decode(&bytes).map_err(decode_err)?;
        let fingerprint = Fingerprint::of(&bytes, &meta);
        drop(bytes);
        sink(&text);
        return Ok(LoadInfo {
            encoding,
            fingerprint,
        });
    };

    let base = if encoding == TextEncoding::Utf8Bom {
        BOM_LEN
    } else {
        0
    };
    let chunk = chunk.max(1);
    // The BOM is part of the hash, not of the text.
    let mut hash = fnv::update(fnv::OFFSET, &head);
    let mut len = head.len() as u64;
    let mut stream = Utf8Stream::new(base);
    for part in head[base.min(head.len())..].chunks(chunk) {
        stream.feed(part, sink).map_err(decode_err)?;
    }
    drop(head);
    // The next piece of the file into `buf`; empty at the end.
    let read = |file: &mut fs::File, buf: &mut Vec<u8>| -> Result<(), LoadError> {
        buf.resize(chunk, 0);
        loop {
            match file.read(buf) {
                Ok(n) => {
                    buf.truncate(n);
                    return Ok(());
                }
                Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
                Err(e) => return Err(io_err(e)),
            }
        }
    };
    let apart = hash_apart.then(|| {
        std::thread::scope(|scope| {
            let (to_hash, pieces) = std::sync::mpsc::sync_channel::<Vec<u8>>(HASH_QUEUE);
            let (give_back, spare) = std::sync::mpsc::channel();
            let start = hash;
            #[cfg(test)]
            let fail = FAIL_HASHER.with(|f| f.replace(false));
            #[cfg(not(test))]
            let fail = false;
            let hasher = std::thread::Builder::new()
                .name("text3-hash".into())
                .spawn_scoped(scope, move || {
                    assert!(!fail, "hashing thread failed (test)");
                    let mut hash = start;
                    for piece in pieces {
                        hash = fnv::update(hash, &piece);
                        let _ = give_back.send(piece);
                    }
                    hash
                })
                .ok()?;
            let mut hashing = true;
            let mut read_all = || -> Result<(), LoadError> {
                loop {
                    let mut buf = spare.try_recv().unwrap_or_default();
                    read(&mut file, &mut buf)?;
                    if buf.is_empty() {
                        return Ok(());
                    }
                    len += buf.len() as u64;
                    stream.feed(&buf, sink).map_err(decode_err)?;
                    // A failed thread drops its end: decode the rest
                    // anyway; the hash is made again below.
                    hashing = hashing && to_hash.send(buf).is_ok();
                }
            };
            let read_result = read_all();
            drop(to_hash);
            // Joined either way, so its failure is ours to handle.
            let hashed = hasher.join().ok();
            Some(read_result.map(|()| hashed))
        })
    });
    match apart.flatten() {
        Some(result) => match result? {
            Some(h) => hash = h,
            None => {
                // The hashing thread failed: hash the same handle again
                // here, from its start (BOM included).
                file.rewind().map_err(io_err)?;
                hash = fnv::OFFSET;
                let mut buf = Vec::new();
                loop {
                    read(&mut file, &mut buf)?;
                    if buf.is_empty() {
                        break;
                    }
                    hash = fnv::update(hash, &buf);
                }
            }
        },
        None => {
            let mut buf = Vec::new();
            loop {
                read(&mut file, &mut buf)?;
                if buf.is_empty() {
                    break;
                }
                hash = fnv::update(hash, &buf);
                len += buf.len() as u64;
                stream.feed(&buf, sink).map_err(decode_err)?;
            }
        }
    }
    stream.finish().map_err(decode_err)?;
    let meta = file.metadata().map_err(io_err)?;
    Ok(LoadInfo {
        encoding,
        fingerprint: Fingerprint {
            len,
            modified: meta.modified().ok(),
            hash,
        },
    })
}

const BOM_LEN: usize = 3;

/// Open `path` (following symlinks) for loading. A FIFO, a device or a
/// socket is refused: reading it would wait for a writer or run until
/// memory is gone (#1080). The open does not wait for a writer (on Unix
/// it uses `O_NONBLOCK`), and the type is checked on the open handle, so
/// there is no check-then-open race. Directories pass, so they still fail
/// in the read with the error they always gave.
///
/// # Errors
///
/// An I/O error when opening or inspecting the handle, or `InvalidInput`
/// when it is a special file.
pub fn open_loadable(path: &Path) -> io::Result<fs::File> {
    let file = open_nonblocking(fs::OpenOptions::new().read(true), path)?;
    let kind = file.metadata()?.file_type();
    if kind.is_file() || kind.is_dir() {
        Ok(file)
    } else {
        Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "not a regular file",
        ))
    }
}

/// Open without waiting for a writer or a reader (a FIFO would block the
/// plain open). Own copy, not `git::open_nonblocking`, so this file
/// stands alone.
#[cfg(unix)]
pub(crate) fn open_nonblocking(options: &mut fs::OpenOptions, path: &Path) -> io::Result<fs::File> {
    use std::os::unix::fs::OpenOptionsExt;
    // O_NONBLOCK: 0o4000 on Linux and Android, 0x4 on the BSDs and macOS.
    #[cfg(any(target_os = "linux", target_os = "android"))]
    const O_NONBLOCK: i32 = 0o4000;
    #[cfg(not(any(target_os = "linux", target_os = "android")))]
    const O_NONBLOCK: i32 = 0x4;
    options.custom_flags(O_NONBLOCK).open(path)
}

#[cfg(not(unix))]
pub(crate) fn open_nonblocking(options: &mut fs::OpenOptions, path: &Path) -> io::Result<fs::File> {
    options.open(path)
}

/// The whole content of a loadable file and its metadata, from one open
/// handle.
fn read_loadable(path: &Path) -> io::Result<(Vec<u8>, fs::Metadata)> {
    use std::io::Read;
    let mut file = open_loadable(path)?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)?;
    let meta = file.metadata()?;
    Ok((bytes, meta))
}

/// The bytes of a regular file and their fingerprint, or `None` when the
/// file was written while it was read (its size or time changed), so the
/// bytes may be half of it (#1190).
///
/// # Errors
///
/// As [`read_file`].
pub fn read_settled(path: &Path) -> io::Result<Option<(Vec<u8>, Fingerprint)>> {
    use std::io::Read;
    let mut file = open_loadable(path)?;
    let before = file.metadata()?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)?;
    let after = file.metadata()?;
    let settled = before.len() == after.len()
        && after.len() == bytes.len() as u64
        && before.modified().ok() == after.modified().ok();
    Ok(settled.then(|| {
        let fingerprint = Fingerprint::of(&bytes, &after);
        (bytes, fingerprint)
    }))
}

/// The bytes of a regular file, read as [`load_into`] does: a FIFO, a
/// device or a socket is refused without reading (#1080).
///
/// # Errors
///
/// [`io::Error`] when the file cannot be opened or read, or is not a
/// regular file.
pub fn read_file(path: &Path) -> io::Result<Vec<u8>> {
    read_loadable(path).map(|(bytes, _)| bytes)
}

/// [`load`], also returning the bytes that were read (one read, so the
/// bytes and the fingerprint describe the same file contents).
///
/// # Errors
///
/// [`LoadError::Io`] when the file or its metadata cannot be read.
/// [`LoadError::Decode`] when [`decode`] rejects the bytes.
pub fn load_with_bytes(path: &Path) -> Result<(Loaded, Vec<u8>), LoadError> {
    let io_err = |source| LoadError::Io {
        path: path.to_owned(),
        source,
    };
    let (bytes, meta) = read_loadable(path).map_err(io_err)?;
    let (text, encoding) = decode(&bytes).map_err(|source| LoadError::Decode {
        path: path.to_owned(),
        source,
    })?;
    let fingerprint = Fingerprint::of(&bytes, &meta);
    Ok((
        Loaded {
            text,
            encoding,
            fingerprint,
        },
        bytes,
    ))
}

/// Atomically write `text` to `path` and return the new fingerprint.
///
/// If `path` is a symlink, the link target is replaced and the link kept.
/// Existing permissions are copied to the new file where the platform allows.
/// Read-only targets are refused. On Unix the owner and group are kept too:
/// a file that cannot be given to them again, and one with several hard
/// links, is overwritten in place behind a backup. Only a group that may do
/// the same as everybody else is let go instead.
///
/// A replaced file also keeps, on Linux, its POSIX access control list (when
/// the list cannot be read or set, or the file's owner or group cannot be
/// kept with it, the file is written in place), its `user.` attributes and
/// its SELinux label. `user.` attributes that describe the old contents, such
/// as checksums of other programs, are kept too, apart from a `user.charset`
/// that is no longer true. On macOS it keeps its attributes, tags and
/// quarantine among them, except those the system owns, code signatures, a
/// false `com.apple.TextEncoding` and names flagged `C` or `N`
/// (xattr_flags(3)); it is written in place when the names cannot be listed,
/// or quarantine cannot be read, or set on a file that has none.
///
/// A macOS access control list is kept too (#1250); when it cannot be set
/// on the new file, the file is written in place.
///
/// Known limits: Linux lists of NFSv4 and CIFS are not seen, so such a file
/// can become open to more users. Other Linux attributes are not copied (`security.capability` on purpose),
/// nor, without a message, are `user.` and other macOS values over 1 MiB or
/// past 4 MiB in all. Other systems lose all of these, and split hard
/// links.
///
/// # Errors
///
/// As [`save_replacing`].
pub fn save(
    path: &Path,
    text: &str,
    encoding: TextEncoding,
    mode: SaveMode<'_>,
) -> Result<Fingerprint, SaveError> {
    save_replacing(path, text, encoding, mode, None).map(|w| w.fingerprint)
}

/// What [`save_replacing`] wrote and replaced.
#[derive(Debug)]
pub struct Written {
    /// The new file's fingerprint, as [`save`] returns.
    pub fingerprint: Fingerprint,
    /// The bytes the file held before the write (`None` if it did not
    /// exist). Already read for the conflict check.
    pub before: Option<Vec<u8>>,
    /// The bytes written.
    pub after: Vec<u8>,
}

/// [`save`] (which says what the file keeps), also returning the bytes it
/// replaced and wrote, which it
/// holds anyway, so keeping them costs no extra I/O. Local history uses
/// them to keep the version that was replaced and the saved one.
///
/// `backups` is a folder of this user's own, made when needed. Every
/// in-place write keeps the old contents there meanwhile, or next to the
/// file when it cannot, and a record there by which [`crate::cut_saves`]
/// tells of a save that was cut short (#1245). With it a file that may be written in a folder that
/// may not (#1236) is written in place; without it such a save fails.
///
/// # Errors
///
/// [`SaveError::ExternalChange`] when `mode` is [`SaveMode::Expect`] and the
/// file is missing or no longer matches, or [`SaveMode::CreateNew`] and it
/// exists. [`SaveError::ReadOnly`] when the existing file is read-only.
/// [`SaveError::Unencodable`] when `text` has a character `encoding` cannot
/// represent. Nothing is written in these cases.
///
/// [`SaveError::Io`] when the symlink chain cannot be followed (unreadable
/// link, or too long), the existing file or its metadata cannot be read, or
/// writing fails. The target is then unchanged, except when an in-place write
/// (see [`save`]) fails and restoring the old contents fails too: the
/// error message then names the backup that holds them.
pub fn save_replacing(
    path: &Path,
    text: &str,
    encoding: TextEncoding,
    mode: SaveMode<'_>,
    backups: Option<&Path>,
) -> Result<Written, SaveError> {
    let io_err = |source: io::Error| {
        let path = path.to_owned();
        if source.get_ref().is_some_and(|e| e.is::<Replaced>()) {
            SaveError::ExternalChange { path }
        } else {
            SaveError::Io { path, source }
        }
    };
    let target = resolve_symlink(path).map_err(io_err)?;
    let existing = match read_same(&target) {
        Ok(read) => Some(read),
        Err(e) if e.kind() == io::ErrorKind::NotFound => None,
        Err(e) => return Err(io_err(e)),
    };
    let conflict = match (mode, &existing) {
        (SaveMode::Overwrite, _) | (SaveMode::CreateNew, None) => false,
        (SaveMode::CreateNew, Some(_)) | (SaveMode::Expect(_), None) => true,
        // The same bytes with another time are no conflict: a failed save
        // in place cannot always put the time back.
        (SaveMode::Expect(expected), Some((bytes, meta))) => {
            !Fingerprint::of(bytes, meta).same_content(expected)
        }
    };
    if conflict {
        return Err(SaveError::ExternalChange {
            path: path.to_owned(),
        });
    }

    if let Some((_, meta)) = &existing
        && meta.permissions().readonly()
    {
        return Err(SaveError::ReadOnly {
            path: path.to_owned(),
        });
    }

    let bytes = encode(text, encoding).map_err(|e| SaveError::Unencodable {
        path: path.to_owned(),
        source: e,
    })?;
    let document = Some(encoding);
    let meta = put(&target, existing.as_ref(), &bytes, backups, document, None).map_err(io_err)?;
    // The user's whole text is on the disk: an earlier save that could not be
    // undone matters no more. Not so for `Expect`, whose text may have been
    // read from the damaged file.
    if matches!(mode, SaveMode::Overwrite) {
        cut::saved(&target);
    }
    Ok(Written {
        fingerprint: Fingerprint::of(&bytes, &meta),
        before: existing.map(|(old, _)| old),
        after: bytes,
    })
}

/// Write `bytes` to a file the user chose, which is not a document (an
/// export), replacing what is there as [`write_atomic`] does and keeping its
/// group, and its permissions on Unix as [`replacement_permissions`] gives
/// them, narrowed where the group cannot be kept; its
/// attributes are not copied, nor its access control list, but for the macOS
/// one that its folder hands on anyway. Where only the
/// file itself may be written, as in the Mac App Store's sandbox (#1246), it
/// is written as [`save_replacing`] would, also for `backups`. Through a
/// link, as [`write_linked`] does (#1296); what is not a regular file is
/// refused, and so is a read-only one, as by a save (#1302).
///
/// # Errors
///
/// As [`write_atomic`]. [`io::ErrorKind::PermissionDenied`] for a read-only
/// file. What was there is then unchanged, as far as
/// [`save_replacing`] promises it.
pub fn export(path: &Path, bytes: &[u8], backups: Option<&Path>) -> io::Result<()> {
    // Followed once: a link put there later is replaced, not followed.
    let path = &linked_target(path)?;
    // A private file stays private. Not on Windows, where this is only the
    // read-only flag.
    // Asked once: on macOS it can take a file made in the folder.
    let old = fs::metadata(path);
    // A rename would replace it, and the new file could be written. A bare
    // kind: the text is shown inside a localized message.
    if old.as_ref().is_ok_and(|meta| meta.permissions().readonly()) {
        return Err(io::ErrorKind::PermissionDenied.into());
    }
    let keeps = match &old {
        Ok(meta) if cfg!(unix) => Some(export_keeps(path, meta)),
        Err(e) if e.kind() != io::ErrorKind::NotFound => unknown_permissions().map(Kept::mode_only),
        _ => None,
    };
    let refused = match replace_export(path, bytes, keeps.as_ref(), old.as_ref().ok()) {
        Err(e) if cfg!(unix) && folder_refused(&e) => e,
        result => return result,
    };
    let existing = match read_same(path) {
        Ok((_, meta)) if meta.permissions().readonly() => return Err(refused),
        Ok(read) => read,
        // Nothing to lose, and the temporary file was refused: not a second
        // one, which may stay behind (#1258).
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            return write_first(path, bytes, overwrite).map(drop);
        }
        Err(_) => return Err(refused),
    };
    put(path, Some(&existing), bytes, backups, None, keeps).map(drop)
}

/// [`write_atomic`] for an export, which gets what `keeps` says from the file
/// it replaces, `old`, and is its owner's alone if that cannot be given.
fn replace_export(
    target: &Path,
    bytes: &[u8],
    keeps: Option<&Kept>,
    old: Option<&fs::Metadata>,
) -> io::Result<()> {
    let Some(keeps) = keeps else {
        return write_atomic(target, bytes, None).map(drop);
    };
    let tmp = TempFile::create_in(
        folder_of(target),
        true,
        old.map(|_| (target, Gets::Nothing)),
    )?;
    // Before the text: a list that is handed on is only right for this group.
    if let Some(old) = old {
        give_owner(&tmp.file, old);
    }
    (&tmp.file)
        .write_all(bytes)
        .and_then(|()| {
            let own = tmp.file.metadata()?.permissions();
            let permissions = match keeps.give(&tmp.file, own) {
                Ok(permissions) => Some(match old {
                    Some(old) => narrowed_for(&tmp.file, old, permissions)?,
                    None => permissions,
                }),
                Err(_) => unknown_permissions(),
            };
            tmp.seal(permissions)
        })
        .inspect_err(|_| tmp.discard())?;
    tmp.persist(target)?;
    sync_dir(folder_of(target));
    Ok(())
}

/// For a file that is there and cannot be asked about, as when its macOS
/// list denies reading it: the owner's alone.
fn unknown_permissions() -> Option<fs::Permissions> {
    #[cfg(unix)]
    return Some(std::os::unix::fs::PermissionsExt::from_mode(0o600));
    #[cfg(not(unix))]
    None
}

/// What an export over `target` gets from it: the mode, and on macOS the
/// list when the folder hands on the same one.
fn export_keeps(target: &Path, meta: &fs::Metadata) -> Kept {
    #[cfg(target_os = "macos")]
    if crate::attrs::has_list_at(target) {
        let list = handed_on_list(target);
        let mode = std::os::unix::fs::PermissionsExt::mode(&meta.permissions());
        let mode = replacement_bits(mode, list.is_none());
        return Kept::mode_only(std::os::unix::fs::PermissionsExt::from_mode(mode)).with_list(list);
    }
    Kept::mode_only(replacement_permissions(target, meta.permissions()))
}

/// The macOS list of the file at `target`, when a file made in its folder
/// gets just that list, owner and group: then a file with them and the old
/// mode opens to nobody new. An empty file is made to see what the folder hands
/// on, as only the system knows its rules, and removed again.
#[cfg(target_os = "macos")]
fn handed_on_list(target: &Path) -> Option<text3_macacl::Acl> {
    use std::os::unix::fs::MetadataExt;
    let old = text3_macacl::Acl::at(target).ok()??;
    let owned = fs::metadata(target).ok()?;
    // A file that cannot be replaced has no use for this, and its probe
    // might stay behind (#1258).
    if !text3_macacl::may_delete(target) {
        return None;
    }
    let probe = TempFile::create_in(folder_of(target), false, None).ok()?;
    let given = text3_macacl::Acl::of(&probe.file);
    let made = probe.file.metadata();
    // Where the folder lets nothing be removed, the old list does: the file
    // could be deleted by it.
    if fs::remove_file(&probe.path).is_err() {
        let _ = old.set(&probe.file);
    }
    probe.discard();
    let made = made.ok()?;
    let theirs = (made.uid(), made.gid()) == (owned.uid(), owned.gid());
    (theirs && old.same_as(&given.ok()??)).then_some(old)
}

/// Make `bytes` the contents of `target`, which holds `existing` now.
/// `document` is the encoding of a document save, which is recorded when it
/// is written in place (see [`write_in_place`]); `None` for an export.
fn put(
    target: &Path,
    existing: Option<&(Vec<u8>, fs::Metadata)>,
    bytes: &[u8],
    backups: Option<&Path>,
    document: Option<TextEncoding>,
    exported: Option<Kept>,
) -> io::Result<fs::Metadata> {
    let Some((old, meta)) = existing else {
        return match write_atomic(target, bytes, None) {
            // The Mac App Store's sandbox lets only the chosen file itself
            // be made, no temporary one next to it (#1246). There is
            // nothing to lose under its name.
            Err(e) if cfg!(unix) && e.kind() == io::ErrorKind::PermissionDenied => {
                write_first(target, bytes, overwrite)
            }
            result => result,
        };
    };
    // A file with several hard links must keep its inode, or the other
    // names would still show the old contents: overwrite it in place,
    // behind a backup copy of the old contents.
    if hard_links(meta) > 1 {
        write_in_place(target, old, bytes, meta, backups, document)
    } else {
        let keep = |new: &fs::File| {
            // An export takes the mode and owner only: nothing about its
            // attributes sends it into the file itself.
            let kept = match document {
                Some(_) => attributes(target, meta, document)?,
                None => exported.unwrap_or_else(|| export_keeps(target, meta)),
            };
            keep_owner(new, meta, kept.has_list())?;
            Ok(kept)
        };
        write_over(target, old, bytes, meta, backups, document, keep)
    }
}

/// Make the file `target` with `bytes` in it, never replacing one that
/// appeared meanwhile. Removed again when `write` fails.
fn write_first(
    target: &Path,
    bytes: &[u8],
    write: impl FnOnce(&fs::File, &[u8]) -> io::Result<()>,
) -> io::Result<fs::Metadata> {
    let mut options = fs::OpenOptions::new();
    let file = options.write(true).create_new(true).open(target);
    let file = file.map_err(|e| match e.kind() {
        io::ErrorKind::AlreadyExists => io::Error::other(Replaced),
        _ => e,
    })?;
    let written = write(&file, bytes).and_then(|()| file.metadata());
    // Another program can have put its own file there meanwhile.
    if written.is_err() && same_file(target, &file).is_ok() {
        drop(file); // Windows removes no open file.
        let _ = fs::remove_file(target);
    }
    sync_dir(folder_of(target));
    written
}

#[cfg(unix)]
fn hard_links(meta: &fs::Metadata) -> u64 {
    std::os::unix::fs::MetadataExt::nlink(meta)
}

/// Hard-link counts are not available on stable Rust elsewhere; those
/// platforms keep the atomic rename.
#[cfg(not(unix))]
fn hard_links(_: &fs::Metadata) -> u64 {
    1
}

/// Give `new` the owner and group of the file it replaces (#1235). A group
/// that cannot be kept is let go when it makes no difference: never when the
/// old file is `listed`, as the group bits of its mode are then the mask of
/// its access control list and say nothing of what the group may do.
#[cfg(unix)]
fn keep_owner(new: &fs::File, old: &fs::Metadata, listed: bool) -> io::Result<()> {
    use std::os::unix::fs::{MetadataExt, fchown};
    let meta = new.metadata()?;
    let uid = (meta.uid() != old.uid()).then(|| old.uid());
    let gid = (meta.gid() != old.gid()).then(|| old.gid());
    if uid.is_none() && gid.is_none() {
        return Ok(());
    }
    match fchown(new, uid, gid) {
        Err(_) if may_let_group_go(uid.is_some(), listed, old.mode()) => Ok(()),
        result => result,
    }
}

/// Whether a group that could not be kept may be let go: only when the owner
/// did not have to be changed too, and never with an access control list.
#[cfg(unix)]
fn may_let_group_go(new_owner: bool, listed: bool, mode: u32) -> bool {
    !new_owner && !listed && !group_matters(mode)
}

/// The mode bits of a file that replaces one with `mode` and takes nothing
/// else from it.
#[cfg(any(
    target_os = "linux",
    target_os = "android",
    target_os = "macos",
    all(test, unix)
))]
fn replacement_bits(mode: u32, listed: bool) -> u32 {
    if listed { mode & !0o077 } else { mode }
}

/// The permissions for a file that takes the place of the one at `path`,
/// links followed, whose permissions are `old`, and gets nothing else of it:
/// what [`export`], [`replace_with_flushed`] and callers of [`write_atomic`]
/// do. With a macOS access control list, which may deny somebody what the
/// mode allows, and with a Linux one, where the group bits of the mode are the
/// list's mask, not the group's rights: without the list only the owner
/// keeps rights. But `old` stays for a macOS list that a new file in the
/// folder gets just the same: [`write_atomic`] then keeps it.
/// Elsewhere `old` unchanged.
pub fn replacement_permissions(path: &Path, old: fs::Permissions) -> fs::Permissions {
    #[cfg(any(target_os = "linux", target_os = "android", target_os = "macos"))]
    {
        use std::os::unix::fs::PermissionsExt;
        let listed = crate::attrs::has_list_at(path);
        #[cfg(target_os = "macos")]
        let listed =
            listed && resolve_symlink(path).map_or(true, |path| handed_on_list(&path).is_none());
        fs::Permissions::from_mode(replacement_bits(old.mode(), listed))
    }
    #[cfg(not(any(target_os = "linux", target_os = "android", target_os = "macos")))]
    {
        let _ = path;
        old
    }
}

/// Give `new`, which only its owner can reach yet, the owner and group of
/// the file it replaces, `old`, as far as the system allows (#1260). What
/// was not given is answered by [`narrowed_for`].
#[cfg(unix)]
fn give_owner(new: &fs::File, old: &fs::Metadata) {
    use std::os::unix::fs::{MetadataExt, fchown};
    // Both as a save does; else the group alone.
    if keep_owner(new, old, true).is_err() {
        let _ = fchown(new, None, Some(old.gid()));
    }
}

#[cfg(not(unix))]
fn give_owner(_: &fs::File, _: &fs::Metadata) {}

/// `wanted`, the permissions meant for `new`, without what would open it to
/// somebody who could not reach `old`, as far as its owner and group are
/// not those of `old`.
#[cfg(unix)]
fn narrowed_for(
    new: &fs::File,
    old: &fs::Metadata,
    wanted: fs::Permissions,
) -> io::Result<fs::Permissions> {
    use std::os::unix::fs::{MetadataExt, PermissionsExt};
    let now = new.metadata()?;
    let (owner, group) = (now.uid() == old.uid(), now.gid() == old.gid());
    Ok(fs::Permissions::from_mode(narrowed(
        wanted.mode(),
        owner,
        group,
    )))
}

#[cfg(not(unix))]
fn narrowed_for(
    _: &fs::File,
    _: &fs::Metadata,
    wanted: fs::Permissions,
) -> io::Result<fs::Permissions> {
    Ok(wanted)
}

/// The mode of a file that replaces one with `mode` and could be given its
/// owner and its group, or not. Without the group, its members are among
/// everybody else and the new group's were there or in the old one: both get
/// only what the two had alike, and nothing runs with the new group. Without
/// the owner nothing runs as the new one.
#[cfg(unix)]
fn narrowed(mode: u32, owner_kept: bool, group_kept: bool) -> u32 {
    let mut mode = mode;
    if !owner_kept {
        mode &= !0o4000;
    }
    if !group_kept {
        let both = (mode >> 3) & mode & 0o7;
        mode = mode & !0o2077 | both << 3 | both;
    }
    mode
}

/// Whether the system's own swap of `partial` for `target` could open it to
/// somebody new: the group cannot be kept, and everybody else may do what
/// the group may not. macOS gives a new group what everybody has, then.
/// Gives `partial` the group on the way.
#[cfg(target_os = "macos")]
pub fn system_swap_would_widen(partial: &Path, target: &Path) -> bool {
    use std::os::unix::fs::{MetadataExt, fchown};
    let Ok(old) = fs::metadata(target) else {
        return false;
    };
    old.mode() & !(old.mode() >> 3) & 0o7 != 0
        && fs::File::open(partial)
            .and_then(|f| fchown(&f, None, Some(old.gid())))
            .is_err()
}

/// Whether the group of a file with `mode` may do something else with it
/// than everybody else, or programs run with that group.
#[cfg(unix)]
fn group_matters(mode: u32) -> bool {
    (mode >> 3) & 0o7 != mode & 0o7 || mode & 0o2000 != 0
}

#[cfg(not(unix))]
fn keep_owner(_: &fs::File, _: &fs::Metadata, _: bool) -> io::Result<()> {
    Ok(())
}

/// The attributes of `target`, read from a handle that is still the file
/// `meta` is about.
#[cfg(any(target_os = "linux", target_os = "android", target_os = "macos"))]
fn attributes(
    target: &Path,
    meta: &fs::Metadata,
    document: Option<TextEncoding>,
) -> io::Result<Kept> {
    let file = open_nonblocking(fs::OpenOptions::new().read(true), target)?;
    if !is_same(meta, &same_file(target, &file)?) {
        return Err(replaced());
    }
    Kept::of(&file, document)
}

#[cfg(not(any(target_os = "linux", target_os = "android", target_os = "macos")))]
fn attributes(_: &Path, _: &fs::Metadata, _: Option<TextEncoding>) -> io::Result<Kept> {
    Ok(Kept::none())
}

/// Whether `e`, from making a file in a folder or replacing one there, says
/// that the folder does not allow it, while the file itself may still be
/// writable (#1236). Not on Windows: there it can also mean that another
/// program has the file open.
fn closed(e: &io::Error, backups: Option<&Path>) -> bool {
    cfg!(unix) && folder_refused(e) && backups.is_some()
}

/// Whether `e` says that the folder gives no file that could take the
/// target's place.
fn folder_refused(e: &io::Error) -> bool {
    e.kind() == io::ErrorKind::PermissionDenied || e.get_ref().is_some_and(|e| e.is::<NotPrivate>())
}

/// No file could be made without the folder's macOS list; the system's error.
#[derive(Debug, thiserror::Error)]
#[error(transparent)]
struct NotPrivate(io::Error);

/// Replace `target`, whose contents are `old` and metadata `meta`, as
/// [`write_atomic`] does. `keep` gives the new file, while it is empty and
/// private, what else it must have from the old one, and says which
/// attributes it gets when it is written. When either cannot be done,
/// `target` is overwritten in place.
///
/// The new file is the writer's alone until it is complete: a macOS folder's
/// list is never passed to it, attributes are set while it is private, and
/// its list and mode only after them.
pub(crate) fn write_over(
    target: &Path,
    old: &[u8],
    bytes: &[u8],
    meta: &fs::Metadata,
    backups: Option<&Path>,
    document: Option<TextEncoding>,
    keep: impl FnOnce(&fs::File) -> io::Result<Kept>,
) -> io::Result<fs::Metadata> {
    let in_place = || write_in_place(target, old, bytes, meta, backups, document);
    // A document save gives the new file the old one's list.
    let gets = document.map_or(Gets::Nothing, |_| Gets::OldList);
    let tmp = match TempFile::create_in(folder_of(target), true, Some((target, gets))) {
        Err(e) if closed(&e, backups) => return in_place(),
        result => result?,
    };
    let Ok(kept) = keep(&tmp.file) else {
        drop(tmp);
        return in_place();
    };
    // An error here is about the disk or the contents, never a reason to
    // write the same to the file itself.
    (&tmp.file)
        .write_all(bytes)
        .inspect_err(|_| tmp.discard())?;
    let Ok(permissions) = kept.give(&tmp.file, meta.permissions()) else {
        // It holds the text: emptied where it cannot be removed.
        tmp.discard();
        drop(tmp);
        return in_place();
    };
    let new = tmp.seal(Some(permissions)).inspect_err(|_| tmp.discard())?;
    match tmp.persist(target) {
        Err(e) if closed(&e, backups) => in_place(),
        result => {
            result?;
            sync_dir(folder_of(target));
            Ok(new)
        }
    }
}

/// Check that `file` was opened at `target` itself, not through a link put
/// there after the links were followed: in a shared folder another user can
/// do that at any time. Returns the file's metadata.
pub(crate) fn same_file(target: &Path, file: &fs::File) -> io::Result<fs::Metadata> {
    let meta = file.metadata()?;
    #[cfg(unix)]
    if !is_same(&meta, &fs::symlink_metadata(target)?) {
        return Err(replaced());
    }
    #[cfg(not(unix))]
    let _ = target;
    Ok(meta)
}

#[cfg(unix)]
fn is_same(a: &fs::Metadata, b: &fs::Metadata) -> bool {
    use std::os::unix::fs::MetadataExt;
    (a.dev(), a.ino()) == (b.dev(), b.ino())
}

/// Something else took the file's place during the save: a conflict like
/// any other change by another program.
#[derive(Debug, thiserror::Error)]
#[error("the file was replaced during the save")]
struct Replaced;

#[cfg(unix)]
fn replaced() -> io::Error {
    io::Error::other(Replaced)
}

/// The contents and metadata of one and the same file, `target`.
fn read_same(target: &Path) -> io::Result<(Vec<u8>, fs::Metadata)> {
    let mut file = open_loadable(target)?;
    let meta = same_file(target, &file)?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)?;
    Ok((bytes, meta))
}

/// Open `target` for writing, if it is still the file `meta` is about. Never
/// a device, nor a pipe, which opens when somebody reads it.
fn open_same(target: &Path, meta: &fs::Metadata) -> io::Result<fs::File> {
    let file = open_nonblocking(fs::OpenOptions::new().write(true), target)?;
    let now = same_file(target, &file)?;
    #[cfg(unix)]
    if !now.is_file() || !is_same(meta, &now) {
        return Err(replaced());
    }
    #[cfg(not(unix))]
    let _ = (meta, now);
    Ok(file)
}

/// The folder `target` is in.
pub(crate) fn folder_of(target: &Path) -> &Path {
    target
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."))
}

/// A name for a backup of `target` in the same folder, ending in `suffix`. A
/// long one is cut so that it stays within the usual 255 bytes.
pub(crate) fn backup_name(target: &Path, suffix: &str) -> PathBuf {
    let name = target.file_name().unwrap_or_default().to_string_lossy();
    let fits = |&(at, c): &(usize, char)| at + c.len_utf8() <= 200;
    let name: String = name
        .char_indices()
        .take_while(fits)
        .map(|(_, c)| c)
        .collect();
    target.with_file_name(format!(".{name}.text3-backup{suffix}"))
}

/// The names for a backup without a record, the first free one taken.
fn backup_names(target: &Path) -> impl Iterator<Item = PathBuf> {
    let target = target.to_owned();
    (0..100).map(move |i| {
        let suffix = if i == 0 {
            String::new()
        } else {
            format!("-{i}")
        };
        backup_name(&target, &suffix)
    })
}

/// Make `data` all that `file` holds, on the disk.
pub(crate) fn overwrite(mut file: &fs::File, data: &[u8]) -> io::Result<()> {
    file.set_len(0)?;
    file.rewind()?;
    file.write_all(data)?;
    file.sync_all()
}

pub(crate) fn set_time(file: &fs::File, time: SystemTime) -> io::Result<()> {
    file.set_modified(time)?;
    file.sync_all()
}

/// Give `write` the names a backup of `at` may get. With `token` that is the
/// save's own, and the flag says it was taken. A file system whose names are
/// shorter than usual refuses it: then the numbered names are tried, as for a
/// save without a record.
fn own_or_numbered(
    at: &Path,
    token: Option<&str>,
    mut write: impl FnMut(&mut dyn Iterator<Item = PathBuf>) -> io::Result<PathBuf>,
) -> io::Result<(PathBuf, bool)> {
    if let Some(token) = token {
        let own = backup_name(at, &format!("-{token}"));
        match write(&mut std::iter::once(own)) {
            Err(e) if e.kind() == io::ErrorKind::InvalidFilename => {}
            result => return result.map(|name| (name, true)),
        }
    }
    write(&mut backup_names(at)).map(|name| (name, false))
}

/// Write `old` to a new file in `backups`, or next to `target` when that is
/// not possible. Only this user can read it. It never replaces a file: the
/// backup of another save, going on or failed, may hold the only good copy.
///
/// With `token`, for a save that is recorded, the name is this save's own,
/// so that no record can later meet another save's backup (see
/// [`own_or_numbered`]; a numbered name gets no record). In `backups` the
/// folder is then not synced yet, as the record is there too and one sync
/// does for both; the flag says so. `naming` is told each name just before
/// the backup gets it.
fn back_up(
    target: &Path,
    old: &[u8],
    meta: &fs::Metadata,
    backups: Option<&Path>,
    token: Option<&str>,
    mut naming: impl FnMut(&Path),
) -> io::Result<(PathBuf, bool)> {
    let mut write = |dir: &Path, sync_later: bool| {
        #[cfg(unix)]
        let private: fs::Permissions = std::os::unix::fs::PermissionsExt::from_mode(0o600);
        #[cfg(not(unix))]
        let private = meta.permissions();
        #[cfg(unix)]
        let _ = meta;
        let at = dir.join(target.file_name().unwrap_or_default());
        let (backup, own) = own_or_numbered(&at, token, |names| {
            write_new_unsynced(dir, old, Some(private.clone()), names, &mut naming)
        })?;
        let unsynced = sync_later && own;
        if !unsynced {
            sync_dir(dir);
        }
        Ok::<_, io::Error>((backup, unsynced))
    };
    let first = match backups.map(|dir| private_folder(dir).and_then(|()| write(dir, true))) {
        Some(Ok(backup)) => return Ok(backup),
        Some(Err(e)) => Some(e),
        None => None,
    };
    write(folder_of(target), false).map_err(|e| match first {
        // The disk with the backups is full, which can be helped.
        Some(f)
            if matches!(
                f.kind(),
                io::ErrorKind::StorageFull | io::ErrorKind::QuotaExceeded
            ) =>
        {
            f
        }
        _ => e,
    })
}

/// Make `dir`, the owner's alone, unless it is there.
pub(crate) fn private_folder(dir: &Path) -> io::Result<()> {
    if dir.is_dir() {
        return Ok(());
    }
    let mut builder = fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder.create(dir)?;
    // What is put in it must not go with the folder in a power loss.
    sync_dir(folder_of(dir));
    Ok(())
}

/// Overwrite `target` in place (same inode), after writing `old` to a
/// backup (see [`back_up`]) that only this user can read. Nothing is written when
/// `target` may not be. The backup is removed on success. If the overwrite
/// fails (e.g. the disk is full), the old contents are written back in
/// place, so the file is unchanged, the backup is removed and the error
/// keeps its kind. Only if that restore fails too does the backup stay; the
/// error then names it and is no longer reported as e.g. disk-full, since
/// the file is not unchanged. After a crash or power loss during the
/// overwrite the backup stays as well.
///
/// A document save (`document` is its encoding) also leaves a record in
/// `backups`, on the disk before the file is touched, so that
/// [`crate::cut_saves`] can tell of a save that was cut short. Without a
/// record (no `backups`, it cannot be written, or no file locks) the save
/// goes on all the same. The record is marked when the old text could not be
/// written back. When the save is over the record is removed first and the
/// backup only after it, so no record is left to speak of a removed backup.
fn write_in_place(
    target: &Path,
    old: &[u8],
    bytes: &[u8],
    meta: &fs::Metadata,
    backups: Option<&Path>,
    document: Option<TextEncoding>,
) -> io::Result<fs::Metadata> {
    write_in_place_with(
        target, old, bytes, meta, backups, document, overwrite, set_time,
    )
}

/// Remove a record whose backup did not get its name. One that stays is of a
/// backup that is not there, which does no harm.
fn forget(record: Option<(PathBuf, Record)>) {
    if let Some((_, record)) = record {
        let _ = record.remove();
    }
}

/// [`write_in_place`], with what writes the file and sets its time, which
/// tests let fail.
#[allow(clippy::too_many_arguments)]
pub(crate) fn write_in_place_with(
    target: &Path,
    old: &[u8],
    bytes: &[u8],
    meta: &fs::Metadata,
    backups: Option<&Path>,
    document: Option<TextEncoding>,
    mut write: impl FnMut(&fs::File, &[u8]) -> io::Result<()>,
    set_time: impl Fn(&fs::File, SystemTime) -> io::Result<()>,
) -> io::Result<fs::Metadata> {
    let file = open_same(target, meta)?;
    let recorded = document.zip(backups);
    let token = recorded.map(|_| new_token());
    let mut record: Option<(PathBuf, Record)> = None;
    let backup = std::thread::scope(|scope| {
        // The record's hashes are made while the backup is written, which
        // takes longer than they do, so a large file saves hardly slower.
        let mut threads = recorded.map(|_| {
            [old, bytes].map(|data| {
                let thread = std::thread::Builder::new();
                thread.spawn_scoped(scope, move || Sum::of(data))
            })
        });
        let mut sums = [None; 2];
        // The record comes once the backup is whole and before it has its
        // name: a crash in between leaves a record of a backup that is not
        // there, which [`crate::cut_saves`] removes, and never a backup that
        // nothing tells of (#1314). The file is not touched until both are
        // there.
        let naming = |name: &Path| {
            if let Some(threads) = threads.take() {
                sums = threads.map(|sum| sum.ok().and_then(|sum| sum.join().ok()));
            }
            forget(record.take());
            if let (Some((encoding, dir)), Some(token), [Some(before), Some(after)]) =
                (recorded, &token, sums)
            {
                // None is made for a numbered name, which is not the token's.
                let made = Record::make(dir, target, token, name, before, after, encoding);
                record = made.ok().map(|made| (name.to_owned(), made));
            }
        };
        back_up(target, old, meta, backups, token.as_deref(), naming)
    });
    let (backup, unsynced) = match backup {
        Ok(backup) => backup,
        Err(e) => {
            forget(record);
            return Err(e);
        }
    };
    // Only the record of the name the backup got.
    let record = match record {
        Some((name, record)) if name == backup => Some(record),
        other => {
            forget(other);
            None
        }
    };
    if unsynced {
        sync_dir(folder_of(&backup));
    }
    // The backup stays if the record cannot be removed. Neither removal is
    // synced: every save has a token of its own, so in whatever order they
    // reach the disk, a record that comes back finds its own backup or none,
    // never another's, and the file it is about was synced before.
    let done = |record: Option<Record>| {
        if record.is_none_or(|record| record.remove().is_ok()) {
            let _ = fs::remove_file(&backup);
        }
    };
    match write(&file, bytes).and_then(|()| file.metadata()) {
        Ok(meta) => {
            done(record);
            Ok(meta)
        }
        // Truncating freed the old contents' space, so they fit again.
        Err(e) => match write(&file, old) {
            Ok(()) => {
                // Only the file's owner can set its time; the same contents
                // with another time are still the file that was opened.
                if let Ok(time) = meta.modified() {
                    let _ = set_time(&file, time);
                }
                done(record);
                Err(e)
            }
            Err(_) => {
                if let Some(record) = record {
                    record.mark();
                }
                Err(io::Error::other(format!(
                    "{e}; the file may be incomplete and its previous contents are in {}",
                    backup.display()
                )))
            }
        },
    }
}

/// Write `bytes` to `target` via a synced temporary file in the same
/// directory and an atomic rename. Returns the new file's metadata, read
/// before the rename so nothing can fail after the file is replaced.
///
/// On Unix a file that is replaced keeps its owner and group as far as the
/// system allows, and gets no more open than it was (#1260): without
/// `permissions` it keeps its own, as [`replacement_permissions`] gives them.
///
/// # Errors
///
/// Fails when the temporary file cannot be created, written, given
/// `permissions`, synced or inspected, or cannot be renamed over `target`.
/// The target is then unchanged.
pub fn write_atomic(
    target: &Path,
    bytes: &[u8],
    permissions: Option<fs::Permissions>,
) -> io::Result<fs::Metadata> {
    let (old, permissions) = match fs::metadata(target) {
        Ok(meta) if cfg!(unix) => {
            let own = || replacement_permissions(target, meta.permissions());
            let permissions = Some(permissions.unwrap_or_else(own));
            (Some(meta), permissions)
        }
        Err(e) if e.kind() != io::ErrorKind::NotFound => {
            (None, permissions.or_else(unknown_permissions))
        }
        _ => (None, permissions),
    };
    let over = old.as_ref().map(|_| (target, Gets::Nothing));
    TempFile::create_in(folder_of(target), permissions.is_some(), over)?.replace(
        target,
        bytes,
        permissions,
        old.as_ref(),
    )
}

/// [`write_atomic`] for a path the user may have made a link: the file it
/// leads to is written, and made where there is none, and the link stays, as
/// with a save (#1296). The target is replaced as [`write_atomic`] replaces a
/// file, so unlike a save its other hard links keep the old contents, and its
/// extended attributes and access control list are not kept.
///
/// # Errors
///
/// As [`write_atomic`]. Also when the link loops, leads to a read-only
/// file ([`io::ErrorKind::PermissionDenied`]), or when what is there is not
/// a regular file. Nothing is changed then.
pub fn write_linked(
    path: &Path,
    bytes: &[u8],
    permissions: Option<fs::Permissions>,
) -> io::Result<fs::Metadata> {
    write_atomic(&linked_target(path)?, bytes, permissions)
}

/// The file to write for `path`: itself, or what the link there leads to.
/// As a save refuses them: nothing but a regular file is replaced (#1080),
/// and a link must not lead to a read-only one.
fn linked_target(path: &Path) -> io::Result<PathBuf> {
    let target = resolve_symlink(path)?;
    let Ok(meta) = fs::metadata(&target) else {
        return Ok(target);
    };
    // Bare kinds: the text is shown inside a localized message.
    if meta.is_dir() {
        Err(io::ErrorKind::IsADirectory.into())
    } else if !meta.is_file() {
        Err(io::ErrorKind::InvalidInput.into())
    } else if target != path && meta.permissions().readonly() {
        Err(io::ErrorKind::PermissionDenied.into())
    } else {
        Ok(target)
    }
}

/// What `new`, which takes the place of `old`, is done with before it gets
/// its mode: a list its folder handed on goes, as it does in a save, and the
/// returned mode is `wanted` narrowed by [`narrowed_for`]. Its owner's alone
/// where the list cannot be removed.
fn replacing(
    new: &fs::File,
    old: &fs::Metadata,
    wanted: fs::Permissions,
) -> io::Result<fs::Permissions> {
    let wanted = narrowed_for(new, old, wanted)?;
    let private = |_| unknown_permissions().unwrap_or_else(|| wanted.clone());
    Ok(Kept::mode_only(wanted.clone())
        .give(new, wanted.clone())
        .unwrap_or_else(private))
}

/// Write `bytes` to the first of `names` (paths in `dir`) that does not
/// exist yet, never replacing a file: a synced temporary file is hard-linked
/// to the name, which fails if another writer took it first. Where hard
/// links are not supported the temporary file is renamed instead, after
/// checking the name is free (not atomic against other processes). Returns
/// the path written.
///
/// # Errors
///
/// Fails when the temporary file cannot be created, written, given
/// `permissions` or synced, or when the rename used without hard link support
/// fails. [`io::ErrorKind::AlreadyExists`] when every name in `names` is taken
/// (also when `names` is empty).
pub fn write_new(
    dir: &Path,
    bytes: &[u8],
    permissions: Option<fs::Permissions>,
    names: impl IntoIterator<Item = PathBuf>,
) -> io::Result<PathBuf> {
    let written = write_new_unsynced(dir, bytes, permissions, names, |_| {})?;
    sync_dir(dir);
    Ok(written)
}

/// [`write_new`] without syncing `dir`, for a caller that syncs it later.
/// `naming` is told each name just before the file, by then whole and on the
/// disk, is given it.
fn write_new_unsynced(
    dir: &Path,
    bytes: &[u8],
    permissions: Option<fs::Permissions>,
    names: impl IntoIterator<Item = PathBuf>,
    mut naming: impl FnMut(&Path),
) -> io::Result<PathBuf> {
    let tmp = TempFile::create_in(dir, permissions.is_some(), None)?;
    let mut file = &tmp.file;
    // Not yet linked to a name that stays, so it may be emptied.
    file.write_all(bytes).inspect_err(|_| tmp.discard())?;
    // After the content: writing would clear a set-user-ID bit again.
    if let Some(perms) = permissions {
        tmp.file.set_permissions(perms)?;
    }
    tmp.file.sync_all()?;
    for target in names {
        naming(&target);
        #[cfg(test)]
        {
            die_when(Naming::Before);
            if DIE.get() == Some(Naming::Refused) {
                DIE.set(None);
                return Err(io::ErrorKind::InvalidFilename.into());
            }
        }
        match fs::hard_link(&tmp.path, &target) {
            Ok(()) => {
                #[cfg(test)]
                die_when(Naming::After);
                drop(tmp);
                return Ok(target);
            }
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(_) if fs::symlink_metadata(&target).is_ok() => continue,
            Err(_) => {
                tmp.persist(&target)?;
                return Ok(target);
            }
        }
    }
    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "every name was taken",
    ))
}

/// A moment of [`write_new_unsynced`].
#[cfg(test)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Naming {
    Before,
    After,
    /// Not death: the file system takes no such name.
    Refused,
}

// Tests: the process dies then, on this thread, once.
#[cfg(test)]
thread_local!(pub(crate) static DIE: std::cell::Cell<Option<Naming>> = const { std::cell::Cell::new(None) });

#[cfg(test)]
fn die_when(now: Naming) {
    if DIE.get() == Some(now) {
        DIE.set(None);
        // Not `panic!`: the panic hook would print.
        std::panic::resume_unwind(Box::new(()));
    }
}

#[cfg(target_os = "macos")]
fn create_private(path: &Path) -> io::Result<fs::File> {
    #[cfg(test)]
    if FAIL_PRIVATE_CREATE.get() {
        return Err(io::ErrorKind::Unsupported.into());
    }
    text3_macacl::create_private(path)
}

// Tests: making a file without its folder's list fails on this thread.
#[cfg(all(test, target_os = "macos"))]
thread_local!(pub(crate) static FAIL_PRIVATE_CREATE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });

/// What a temporary file that is to replace a file gets of that one's macOS
/// list.
#[derive(Debug, Clone, Copy)]
enum Gets {
    /// The list itself.
    OldList,
    /// Only a list its folder hands on as well (`handed_on_list`).
    Nothing,
}

/// Whether a temporary file made for `target` could neither take its place
/// nor be removed again, as where the folder's list denies deleting its
/// children (#1258). The system is asked, so that a file its own list lets
/// be deleted is still replaced.
#[cfg(target_os = "macos")]
fn would_stay(target: &Path, gets: Gets) -> bool {
    !text3_macacl::may_delete(target)
        || matches!(gets, Gets::Nothing)
            && !text3_macacl::may_delete_from(folder_of(target))
            && handed_on_list(target).is_none()
}

/// How the name of a [`TempFile`] begins.
const TEMPORARY: &str = ".text3-save-";

/// A file whose writing was cut short is taken for left behind after this
/// long without a change. The app may be running twice, and a large text on a
/// slow disk takes its time.
const LEFT_BEHIND: std::time::Duration = std::time::Duration::from_secs(24 * 60 * 60);

/// Remove the temporary files that a crash left in `dir`, a folder of the
/// app's own (#1311): each may be as large as a document, and nothing else
/// names them. Only plain files with the name [`TempFile`] gives them go,
/// never what a link of that name points to.
///
/// Reads the folder, so not for the UI thread.
pub fn remove_old_temporaries(dir: &Path) {
    remove_temporaries_before(dir, SystemTime::now() - LEFT_BEHIND);
}

fn remove_temporaries_before(dir: &Path, time: SystemTime) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.filter_map(Result::ok) {
        let name = entry.file_name();
        let ours = name
            .to_str()
            .is_some_and(|n| n.starts_with(TEMPORARY) && n.ends_with(".tmp"));
        // The entry's own, not that of what a link names.
        if ours
            && let Ok(meta) = entry.metadata()
            && meta.is_file()
            && meta.modified().is_ok_and(|changed| changed < time)
        {
            let _ = fs::remove_file(entry.path());
        }
    }
}

/// A temporary file next to the target, removed on drop unless persisted.
/// Created with default permissions (0666 minus umask on Unix) so new files
/// get the same mode any other program would give them; when the caller sets
/// permissions afterwards, only the owner can read it until then (#1020).
struct TempFile {
    path: PathBuf,
    file: fs::File,
    persisted: bool,
}

impl TempFile {
    /// `over` is the file it is made to replace. Where it could not, and
    /// would stay behind, none is made: [`io::ErrorKind::PermissionDenied`].
    fn create_in(dir: &Path, private: bool, over: Option<(&Path, Gets)>) -> io::Result<Self> {
        use std::sync::atomic::{AtomicU64, Ordering};
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let nanos = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .map_or(0, |d| d.subsec_nanos());
        for _ in 0..16 {
            let n = COUNTER.fetch_add(1, Ordering::Relaxed);
            let path = dir.join(format!(
                "{TEMPORARY}{}-{n}-{nanos:x}.tmp",
                std::process::id()
            ));
            match Self::open_new(&path, private, over) {
                Ok(file) => {
                    return Ok(Self {
                        path,
                        file,
                        persisted: false,
                    });
                }
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e),
            }
        }
        Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "could not create a unique temporary file",
        ))
    }

    /// Create the file `path`, which must not exist. A `private` one gets the
    /// mode 0600 on Unix and, on macOS, nothing from its folder's list
    /// (#1250), from the moment it exists.
    fn open_new(path: &Path, private: bool, over: Option<(&Path, Gets)>) -> io::Result<fs::File> {
        let mut options = fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        if private {
            std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        }
        #[cfg(not(unix))]
        let _ = private;
        #[cfg(not(target_os = "macos"))]
        let _ = over;
        // Only a folder with a list passes anything on. Elsewhere the file is
        // made as usual, which stores no list of its own on it.
        #[cfg(target_os = "macos")]
        if private && !matches!(text3_macacl::Acl::at(folder_of(path)), Ok(None)) {
            // Asked here, so that only a folder with a list costs more. A
            // link is replaced itself, and what it names says nothing of that.
            if over.is_some_and(|(target, gets)| would_stay(target, gets) && !target.is_symlink()) {
                return Err(io::ErrorKind::PermissionDenied.into());
            }
            return match create_private(path) {
                // A file system that cannot be asked for it: the file is
                // good only if its folder passed nothing on.
                Err(e) if e.kind() != io::ErrorKind::AlreadyExists => {
                    let file = options.open(path)?;
                    if matches!(text3_macacl::Acl::of(&file), Ok(None)) {
                        Ok(file)
                    } else {
                        let _ = fs::remove_file(path);
                        Err(io::Error::new(e.kind(), NotPrivate(e)))
                    }
                }
                result => result,
            };
        }
        options.open(path)
    }

    /// Remove a temporary file that did not take the target's place. Where
    /// that is refused, no copy of the text stays in it. Not once
    /// `write_new` has linked it: then it has a second name that is kept.
    fn discard(&self) {
        // Emptied only while the path still names this file: a network file
        // system can report a rename as failed that did happen, and then this
        // is the user's file. Windows can only tell that the path is gone.
        match fs::remove_file(&self.path) {
            Ok(()) => return,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return,
            Err(_) => {}
        }
        if same_file(&self.path, &self.file).is_err() {
            return;
        }
        let _ = self.file.set_len(0);
        // Its own list, given to it from the old file, can deny removing it.
        #[cfg(target_os = "macos")]
        if text3_macacl::remove(&self.file).is_ok() {
            let _ = fs::remove_file(&self.path);
        }
    }

    /// Write `bytes`, sync them and replace `target`. Returns the new file's
    /// metadata, read before the rename.
    fn replace(
        self,
        target: &Path,
        bytes: &[u8],
        permissions: Option<fs::Permissions>,
        old: Option<&fs::Metadata>,
    ) -> io::Result<fs::Metadata> {
        if let Some(old) = old {
            give_owner(&self.file, old);
        }
        let meta = (&self.file)
            .write_all(bytes)
            .and_then(|()| {
                #[cfg(target_os = "macos")]
                let permissions = self.carry_list(target, permissions);
                let permissions = match (old, permissions) {
                    (Some(old), Some(wanted)) => Some(replacing(&self.file, old, wanted)?),
                    (_, permissions) => permissions,
                };
                // Some file systems have one mode for all files and refuse
                // any other: the app's own files are still saved there.
                #[cfg(unix)]
                let permissions = match permissions {
                    Some(p) if self.file.set_permissions(p.clone()).is_err() => {
                        use std::os::unix::fs::PermissionsExt;
                        let is = self.file.metadata()?.permissions().mode();
                        // Tried again, and refused, where it is too open.
                        (!no_wider(is, p.mode())).then_some(p)
                    }
                    permissions => permissions,
                };
                self.seal(permissions)
            })
            .inspect_err(|_| self.discard())?;
        self.persist(target)?;
        sync_dir(folder_of(target));
        Ok(meta)
    }

    /// For a file that replaces `target`, over one with a macOS list: give
    /// it that list when the folder hands on the same one, else leave it to
    /// its owner. Returns the mode it is to get.
    #[cfg(target_os = "macos")]
    fn carry_list(
        &self,
        target: &Path,
        permissions: Option<fs::Permissions>,
    ) -> Option<fs::Permissions> {
        use std::os::unix::fs::PermissionsExt;
        let permissions = permissions?;
        if !crate::attrs::has_list_at(target) {
            return Some(permissions);
        }
        let given = handed_on_list(target)
            .is_some_and(|list| crate::attrs::set_list(&list, &self.file).is_ok());
        let mode = replacement_bits(permissions.mode(), !given);
        Some(fs::Permissions::from_mode(mode))
    }

    /// Give the written file its mode and sync it. Returns the metadata after
    /// that.
    fn seal(&self, permissions: Option<fs::Permissions>) -> io::Result<fs::Metadata> {
        // After the content: writing would clear a set-user-ID bit again.
        if let Some(perms) = permissions {
            self.file.set_permissions(perms)?;
        }
        self.file.sync_all()?;
        self.file.metadata()
    }

    /// Atomically replace `target`. `std::fs::rename` replaces existing
    /// files on Unix (rename(2)) and Windows (MoveFileExW with
    /// MOVEFILE_REPLACE_EXISTING).
    fn persist(mut self, target: &Path) -> io::Result<()> {
        if let Err(e) = fs::rename(&self.path, target) {
            // A folder that refuses this can refuse to remove the file too.
            self.discard();
            return Err(e);
        }
        self.persisted = true;
        Ok(())
    }
}

impl Drop for TempFile {
    fn drop(&mut self) {
        if !self.persisted {
            let _ = fs::remove_file(&self.path);
        }
    }
}

/// Follow symlinks without requiring the final target to exist, so saving
/// through a dangling link creates the target. Bounded to avoid loops.
fn resolve_symlink(path: &Path) -> io::Result<PathBuf> {
    let mut current = path.to_owned();
    for _ in 0..40 {
        match fs::symlink_metadata(&current) {
            Ok(m) if m.file_type().is_symlink() => {
                let link = fs::read_link(&current)?;
                current = match current.parent() {
                    Some(parent) if link.is_relative() => parent.join(link),
                    _ => link,
                };
            }
            _ => return Ok(current),
        }
    }
    Err(io::Error::other("too many levels of symbolic links"))
}

/// The file a symlink chain at `path` ends in (`path` itself when it is
/// not a symlink), so that writing replaces the file and keeps the link.
///
/// # Errors
///
/// Fails when a symlink in the chain cannot be read, or the chain has 40 or
/// more links.
pub fn resolve_target(path: &Path) -> io::Result<PathBuf> {
    resolve_symlink(path)
}

/// A new, empty partial file for another writer to fill (Export as PDF,
/// #537), hidden beside the file `target` ends in: its name is unique to
/// this process and is created with `create_new`, so it never replaces
/// anything. Errors (no permission, read-only folder) come out here,
/// before any work is done.
///
/// # Errors
///
/// Fails when the symlink chain at `target` cannot be followed (see
/// [`resolve_target`]) or the file cannot be created for a reason other than
/// its name being taken.
pub fn new_partial(target: &Path, suffix: &str) -> io::Result<PathBuf> {
    static COUNTER: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let target = resolve_symlink(target)?;
    let name = target
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let pid = std::process::id();
    loop {
        let n = COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let path = target.with_file_name(format!(".{name}.text3-partial-{pid}-{n}{suffix}"));
        let mut options = fs::OpenOptions::new();
        options.write(true).create_new(true);
        // Over a file that is there, nobody else sees what is written until
        // `replace_with_flushed` gives it the mode (#1260).
        #[cfg(unix)]
        if !matches!(fs::metadata(&target), Err(e) if e.kind() == io::ErrorKind::NotFound) {
            std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        }
        // Hidden on Windows too (the leading dot hides it elsewhere), so a
        // partial file the print spooler still holds stays out of sight
        // until it can be removed (#613).
        #[cfg(windows)]
        std::os::windows::fs::OpenOptionsExt::attributes(&mut options, 0x2);
        match options.open(&path) {
            Ok(_) => return Ok(path),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    }
}

/// Replace the file `target` ends in (through symlinks, which stay) with
/// the finished partial file `temp` **that the caller has already flushed
/// to the disk**. Only for Export as PDF (#537), whose job writes `temp`
/// and whose shell flushes it off the UI thread before the swap
/// (`text3_platform::print::flush_file`, #660).
///
/// # Contract
/// This function does **not** flush `temp` (#681). A caller that has not
/// flushed it can, after a power loss or crash, leave an empty or cut-off
/// file under the target's name: the rename may reach the disk before
/// the data. Never use it to save a document: [`save`], [`write_atomic`]
/// and [`write_new`] flush their own data. The test
/// `replace_with_flushed_callers_flush_first` lists every caller.
///
/// `temp` gets the target's owner and group as far as the system allows, and
/// its permissions, as [`replacement_permissions`] gives them, narrowed where
/// the group cannot be kept, and is renamed over the target
/// atomically, so the target is either its old contents or the whole new
/// file; the folder is synced after. A read-only target is refused, as
/// [`save`] refuses it. On failure `temp` stays for the caller to remove
/// and the target is unchanged.
///
/// # Errors
///
/// Fails when the symlink chain at `target` cannot be followed,
/// [`io::ErrorKind::PermissionDenied`] when the target is read-only, and when
/// `temp` cannot be given the target's permissions or renamed over it.
pub fn replace_with_flushed(temp: &Path, target: &Path) -> io::Result<()> {
    let target = resolve_symlink(target)?;
    match fs::metadata(&target) {
        Ok(meta) if meta.permissions().readonly() => {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "the file is read-only",
            ));
        }
        Ok(meta) => take_after(temp, &target, &meta)?,
        Err(e) if e.kind() != io::ErrorKind::NotFound => {
            if let Some(private) = unknown_permissions() {
                fs::set_permissions(temp, private)?;
            }
        }
        Err(_) => {}
    }
    fs::rename(temp, &target)?;
    if let Some(dir) = target.parent().filter(|p| !p.as_os_str().is_empty()) {
        sync_dir(dir);
    }
    Ok(())
}

/// Give the finished `temp` what [`replace_with_flushed`] keeps of `target`.
#[cfg(unix)]
fn take_after(temp: &Path, target: &Path, old: &fs::Metadata) -> io::Result<()> {
    let file = open_nonblocking(fs::OpenOptions::new().read(true), temp)?;
    same_file(temp, &file)?;
    give_owner(&file, old);
    let wanted = replacement_permissions(target, old.permissions());
    file.set_permissions(replacing(&file, old, wanted)?)
}

#[cfg(not(unix))]
fn take_after(temp: &Path, target: &Path, old: &fs::Metadata) -> io::Result<()> {
    fs::set_permissions(temp, replacement_permissions(target, old.permissions()))
}

/// Whether the mode `is` allows nobody more than `wanted` does.
#[cfg(unix)]
fn no_wider(is: u32, wanted: u32) -> bool {
    is & !wanted & 0o7777 == 0
}

/// Make the rename durable. Best effort: not all platforms or filesystems
/// support syncing a directory handle.
pub(crate) fn sync_dir(dir: &Path) {
    #[cfg(unix)]
    if let Ok(d) = fs::File::open(dir) {
        let _ = d.sync_all();
    }
    #[cfg(not(unix))]
    let _ = dir;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::encoding::STREAM_HEAD;
    use proptest::prelude::*;

    /// Writes a finished partial file and flushes it, as Export as PDF
    /// does before [`replace_with_flushed`] (#660, #681).
    fn write_flushed(path: &Path, bytes: &[u8]) {
        let mut f = fs::OpenOptions::new().write(true).open(path).unwrap();
        f.write_all(bytes).unwrap();
        f.sync_all().unwrap();
    }

    /// #1311: a crash while a backup was made left a file as large as the
    /// document for good.
    #[test]
    fn only_old_temporary_files_of_our_own_are_removed() {
        let dir = tempfile::tempdir().unwrap();
        let day = std::time::Duration::from_secs(24 * 60 * 60);
        let make = |name: &str, age: std::time::Duration| {
            let file = fs::File::create(dir.path().join(name)).unwrap();
            file.set_modified(SystemTime::now() - age).unwrap();
        };
        make(".text3-save-1-7-25401e18.tmp", day * 2);
        // Another window may be writing this one.
        make(".text3-save-2-7-25401e18.tmp", day / 2);
        // A clock that was set back.
        let ahead = fs::File::create(dir.path().join(".text3-save-3-7-25401e18.tmp")).unwrap();
        ahead.set_modified(SystemTime::now() + day * 2).unwrap();
        for name in [
            ".a.txt.text3-backup-18f6e91d8bcab588000063cf00000000",
            "18f6e91d8bcab588000063cf00000000.text3-save",
            "notes.tmp",
            ".text3-save-notes.txt",
        ] {
            make(name, day * 2);
        }
        fs::create_dir(dir.path().join(".text3-save-4-0-0.tmp")).unwrap();
        let names = || {
            let mut names: Vec<_> = fs::read_dir(dir.path())
                .unwrap()
                .map(|e| e.unwrap().file_name().into_string().unwrap())
                .collect();
            names.sort();
            names
        };
        let mut left = names();
        left.retain(|n| n != ".text3-save-1-7-25401e18.tmp");
        remove_old_temporaries(dir.path());
        assert_eq!(names(), left);
        // No such folder: nothing to do.
        remove_old_temporaries(&dir.path().join("none"));
    }

    /// The name is the one a cut off write leaves.
    #[test]
    fn a_temporary_file_has_the_name_that_is_looked_for() {
        let dir = tempfile::tempdir().unwrap();
        let mut file = TempFile::create_in(dir.path(), true, None).unwrap();
        file.persisted = true;
        let path = file.path.clone();
        drop(file);
        assert!(path.exists());
        remove_temporaries_before(
            dir.path(),
            SystemTime::now() + std::time::Duration::from_secs(60),
        );
        assert!(!path.exists());
    }

    #[cfg(unix)]
    #[test]
    fn an_old_temporary_name_that_is_a_link_stays() {
        let dir = tempfile::tempdir().unwrap();
        let text = dir.path().join("text.txt");
        fs::write(&text, "mine").unwrap();
        std::os::unix::fs::symlink(&text, dir.path().join(".text3-save-1-0-0.tmp")).unwrap();
        remove_temporaries_before(
            dir.path(),
            SystemTime::now() + std::time::Duration::from_secs(60),
        );
        assert_eq!(fs::read(&text).unwrap(), b"mine");
        assert!(dir.path().join(".text3-save-1-0-0.tmp").is_symlink());
    }

    /// #681: [`replace_with_flushed`] does not flush its `temp`, so each
    /// caller must have flushed it first (a save would lose its data after
    /// a power loss). These are the callers, checked to do that: the
    /// Export as PDF swap (flushed by the shell's `flushing` or in
    /// `export_ended_with`), its PDF tests (`flush_file` first) and this
    /// file's tests (`write_flushed`). A new caller fails here until it
    /// flushes first and is added.
    #[test]
    fn replace_with_flushed_callers_flush_first() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let call = ["replace_with_flushed", "("].concat();
        let mut found = Vec::new();
        let mut dirs = vec![root.join("crates")];
        while let Some(dir) = dirs.pop() {
            for entry in fs::read_dir(&dir).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    if path.file_name().is_some_and(|n| n != "target") {
                        dirs.push(path);
                    }
                } else if path.extension().is_some_and(|e| e == "rs") {
                    let text = fs::read_to_string(&path).unwrap();
                    let calls = text
                        .lines()
                        .map(str::trim_start)
                        .filter(|l| !l.starts_with("//") && !l.starts_with("pub fn "))
                        .any(|l| l.contains(&call));
                    if calls {
                        let rel = path.strip_prefix(&root).unwrap();
                        found.push(rel.to_string_lossy().replace('\\', "/"));
                    }
                }
            }
        }
        found.sort();
        assert_eq!(
            found,
            [
                "crates/text3-app/src/shell/print.rs",
                "crates/text3-app/tests/print_pdf.rs",
                "crates/text3-io/src/file.rs",
            ],
            "replace_with_flushed does not flush its file: flush it before the call (#681)"
        );
    }

    /// #1260: where the mode cannot be set, a file is fine as it is only
    /// when nobody can do more with it than they should.
    #[cfg(unix)]
    #[test]
    fn a_mode_that_stays_may_not_be_wider() {
        for (is, wanted, fine) in [
            (0o600, 0o644, true),
            (0o777, 0o777, true),
            (0o644, 0o600, false),
            (0o640, 0o604, false),
        ] {
            assert_eq!(no_wider(is, wanted), fine, "{is:o} {wanted:o}");
        }
    }

    /// As `export`: a list that denies reading it hides the mode too.
    #[cfg(target_os = "macos")]
    #[test]
    fn replace_with_flushed_takes_an_unreadable_file_to_be_private() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("f.pdf");
        fs::write(&path, "old").unwrap();
        fs::set_permissions(&path, std::os::unix::fs::PermissionsExt::from_mode(0o600)).unwrap();
        let status = std::process::Command::new("/bin/chmod")
            .args(["+a", "everyone deny readsecurity"])
            .arg(&path)
            .status();
        assert!(status.unwrap().success());
        let part = new_partial(&path, ".pdf").unwrap();
        fs::write(&part, "new").unwrap();
        replace_with_flushed(&part, &path).unwrap();
        let mode = std::os::unix::fs::MetadataExt::mode(&fs::metadata(&path).unwrap());
        assert_eq!(mode & 0o7777, 0o600);
    }

    /// #537: a finished file replaces the target whole, keeping the
    /// target's permissions; a missing file leaves the target as it was,
    /// partial names never collide, and a read-only target is refused.
    #[test]
    fn replace_with_flushed_swaps_a_finished_file_in() {
        let d = tempfile::tempdir().unwrap();
        let target = d.path().join("notes.pdf");
        fs::write(&target, b"old").unwrap();
        let temp = new_partial(&target, ".pdf").unwrap();
        assert_eq!(temp.parent(), target.parent());
        write_flushed(&temp, b"%PDF new");
        replace_with_flushed(&temp, &target).unwrap();
        assert_eq!(fs::read(&target).unwrap(), b"%PDF new");
        assert!(!temp.exists());
        assert!(replace_with_flushed(&temp, &target).is_err());
        assert_eq!(fs::read(&target).unwrap(), b"%PDF new");
        // A new target is created.
        let fresh = d.path().join("new.pdf");
        let temp = new_partial(&fresh, ".pdf").unwrap();
        write_flushed(&temp, b"%PDF");
        replace_with_flushed(&temp, &fresh).unwrap();
        assert_eq!(fs::read(&fresh).unwrap(), b"%PDF");
        let a = new_partial(&fresh, ".pdf").unwrap();
        let b = new_partial(&fresh, ".pdf").unwrap();
        assert_ne!(a, b);
        let mut perms = fs::metadata(&fresh).unwrap().permissions();
        perms.set_readonly(true);
        fs::set_permissions(&fresh, perms.clone()).unwrap();
        write_flushed(&a, b"%PDF 2");
        let e = replace_with_flushed(&a, &fresh).unwrap_err();
        assert_eq!(e.kind(), io::ErrorKind::PermissionDenied);
        assert_eq!(fs::read(&fresh).unwrap(), b"%PDF");
        #[allow(clippy::permissions_set_readonly_false)]
        perms.set_readonly(false);
        fs::set_permissions(&fresh, perms).unwrap();
    }

    /// #537: through a symlink the real file is replaced, the link stays,
    /// and the file keeps its mode.
    #[cfg(unix)]
    #[test]
    fn replace_with_flushed_keeps_mode_and_symlink() {
        use std::os::unix::fs::{PermissionsExt, symlink};
        let d = tempfile::tempdir().unwrap();
        let real = d.path().join("real.pdf");
        fs::write(&real, b"old").unwrap();
        fs::set_permissions(&real, fs::Permissions::from_mode(0o640)).unwrap();
        let link = d.path().join("link.pdf");
        symlink(&real, &link).unwrap();
        let temp = new_partial(&link, ".pdf").unwrap();
        assert_eq!(temp.parent(), real.parent());
        write_flushed(&temp, b"%PDF new");
        replace_with_flushed(&temp, &link).unwrap();
        assert!(
            fs::symlink_metadata(&link)
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert_eq!(fs::read(&real).unwrap(), b"%PDF new");
        let mode = fs::metadata(&real).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o640);
    }

    /// #1296: a link at `name` in `dir`, leading to `to`.
    #[cfg(unix)]
    fn link(dir: &Path, name: &str, to: &str) -> PathBuf {
        let link = dir.join(name);
        std::os::unix::fs::symlink(to, &link).unwrap();
        link
    }

    #[cfg(unix)]
    fn leads_to(link: &Path) -> String {
        fs::read_link(link).unwrap().to_str().unwrap().to_owned()
    }

    #[cfg(unix)]
    fn names(dir: &Path) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    }

    #[cfg(unix)]
    fn set_mode(path: &Path, mode: u32) {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
    }

    /// Both writes outside a save that take a path the user may have made a
    /// link (#1296).
    #[cfg(unix)]
    type LinkedWrite = fn(&Path, &[u8]) -> io::Result<()>;

    #[cfg(unix)]
    const LINKED: [(&str, LinkedWrite); 2] = [
        ("export", |p, b| export(p, b, None)),
        ("write_linked", |p, b| write_linked(p, b, None).map(drop)),
    ];

    /// #1296: as a save, they write the file a link leads to, also in
    /// another folder, and keep the link and the file's mode.
    #[cfg(unix)]
    #[test]
    fn writes_through_a_link_as_a_save_does() {
        use std::os::unix::fs::PermissionsExt;
        for (what, write) in LINKED {
            let d = tempfile::tempdir().unwrap();
            let other = d.path().join("other");
            fs::create_dir(&other).unwrap();
            let real = other.join("real.zip");
            fs::write(&real, b"old").unwrap();
            set_mode(&real, 0o640);
            let first = link(d.path(), "first.zip", "second.zip");
            link(d.path(), "second.zip", "other/real.zip");
            write(&first, b"new").unwrap();
            assert_eq!(leads_to(&first), "second.zip", "{what}");
            assert_eq!(fs::read(&real).unwrap(), b"new", "{what}");
            let mode = fs::metadata(&real).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o640, "{what}");
            assert_eq!(names(&other), ["real.zip"], "{what}");
        }
    }

    /// #1296: through a dangling link the target is made.
    #[cfg(unix)]
    #[test]
    fn writes_the_target_of_a_dangling_link() {
        for (what, write) in LINKED {
            let d = tempfile::tempdir().unwrap();
            let other = d.path().join("other");
            fs::create_dir(&other).unwrap();
            let chosen = link(d.path(), "link.zip", "other/made.zip");
            write(&chosen, b"new").unwrap();
            assert_eq!(leads_to(&chosen), "other/made.zip", "{what}");
            assert_eq!(fs::read(other.join("made.zip")).unwrap(), b"new", "{what}");
            assert_eq!(names(&other), ["made.zip"], "{what}");
        }
    }

    /// #1296: where what a link leads to cannot be written, nothing changes:
    /// not the link, and not the file.
    #[cfg(unix)]
    #[test]
    fn a_refused_write_through_a_link_changes_nothing() {
        for (what, write) in LINKED {
            let d = tempfile::tempdir().unwrap();
            let other = d.path().join("other");
            fs::create_dir(&other).unwrap();
            let read_only = other.join("read-only.zip");
            fs::write(&read_only, b"old").unwrap();
            set_mode(&read_only, 0o400);
            let closed = d.path().join("closed");
            fs::create_dir(&closed).unwrap();
            fs::write(closed.join("real.zip"), b"old").unwrap();
            set_mode(&closed, 0o500);
            let folder = d.path().join("folder");
            fs::create_dir(&folder).unwrap();
            fs::write(folder.join("kept"), b"old").unwrap();
            for (name, to) in [
                ("to-read-only", "other/read-only.zip"),
                ("into-closed", "closed/real.zip"),
                ("dangling-into-closed", "closed/none.zip"),
                ("dangling-into-nowhere", "nowhere/none.zip"),
                ("to-folder", "folder"),
                ("loop", "loop"),
            ] {
                let chosen = link(d.path(), name, to);
                assert!(write(&chosen, b"new").is_err(), "{what} {name}");
                assert_eq!(leads_to(&chosen), to, "{what} {name}");
            }
            set_mode(&closed, 0o700);
            assert_eq!(fs::read(&read_only).unwrap(), b"old", "{what}");
            assert_eq!(fs::read(closed.join("real.zip")).unwrap(), b"old", "{what}");
            assert_eq!(names(&closed), ["real.zip"], "{what}");
            assert_eq!(names(&folder), ["kept"], "{what}");
            assert_eq!(names(&other), ["read-only.zip"], "{what}");
            assert_eq!(
                names(d.path()),
                [
                    "closed",
                    "dangling-into-closed",
                    "dangling-into-nowhere",
                    "folder",
                    "into-closed",
                    "loop",
                    "other",
                    "to-folder",
                    "to-read-only",
                ],
                "{what}"
            );
        }
    }

    /// #1296: what is not a regular file is refused, as a save refuses it
    /// (#1080), through a link or not.
    #[cfg(unix)]
    #[test]
    fn a_pipe_is_never_replaced() {
        use std::os::unix::fs::FileTypeExt;
        for (what, write) in LINKED {
            let d = tempfile::tempdir().unwrap();
            let pipe = d.path().join("pipe");
            let made = std::process::Command::new("mkfifo").arg(&pipe).status();
            assert!(made.is_ok_and(|s| s.success()), "mkfifo");
            let chosen = link(d.path(), "link.zip", "pipe");
            for path in [&chosen, &pipe] {
                let e = write(path, b"new").expect_err(what);
                assert!(e.get_ref().is_none(), "{what}: the system's words: {e}");
                let kind = fs::symlink_metadata(&pipe).unwrap().file_type();
                assert!(kind.is_fifo(), "{what}");
            }
            assert_eq!(leads_to(&chosen), "pipe", "{what}");
            assert_eq!(names(d.path()), ["link.zip", "pipe"], "{what}");
        }
    }

    /// #1296: the refusal of a read-only file carries no words of ours: it
    /// is shown inside a localized message.
    #[cfg(unix)]
    #[test]
    fn a_read_only_target_is_refused_in_the_systems_words() {
        let d = tempfile::tempdir().unwrap();
        fs::write(d.path().join("real.zip"), b"old").unwrap();
        set_mode(&d.path().join("real.zip"), 0o400);
        let chosen = link(d.path(), "link.zip", "real.zip");
        let e = export(&chosen, b"new", None).unwrap_err();
        assert_eq!(e.kind(), io::ErrorKind::PermissionDenied);
        assert!(e.get_ref().is_none(), "{e}");
    }

    /// #1296: with a backup folder, an export through a link into a folder
    /// that takes no new file writes the target itself, as a save does.
    #[cfg(unix)]
    #[test]
    fn export_through_a_link_into_a_closed_folder_writes_the_file() {
        let d = tempfile::tempdir().unwrap();
        let backups = tempfile::tempdir().unwrap();
        let closed = d.path().join("closed");
        fs::create_dir(&closed).unwrap();
        fs::write(closed.join("real.zip"), b"old").unwrap();
        set_mode(&closed, 0o500);
        let chosen = link(d.path(), "link.zip", "closed/real.zip");
        let done = export(&chosen, b"new", Some(backups.path()));
        set_mode(&closed, 0o700);
        done.unwrap();
        assert_eq!(leads_to(&chosen), "closed/real.zip");
        assert_eq!(fs::read(closed.join("real.zip")).unwrap(), b"new");
    }

    /// The pre-#220 whole-file path: read everything, then decode.
    fn reference(path: &Path) -> Result<(String, TextEncoding, Fingerprint), String> {
        let bytes = fs::read(path).map_err(|e| e.to_string())?;
        let meta = fs::metadata(path).map_err(|e| e.to_string())?;
        let (text, enc) = decode(&bytes).map_err(|e| e.to_string())?;
        Ok((text, enc, Fingerprint::of(&bytes, &meta)))
    }

    fn streamed(
        path: &Path,
        chunk: usize,
        hash_apart: bool,
    ) -> Result<(String, TextEncoding, Fingerprint), String> {
        let mut text = String::new();
        let from = if hash_apart { 0 } else { u64::MAX };
        let info = load_into_chunked(path, &mut |s| text.push_str(s), chunk, from).map_err(
            |e| match e {
                LoadError::Decode { source, .. } => source.to_string(),
                e => e.to_string(),
            },
        )?;
        Ok((text, info.encoding, info.fingerprint))
    }

    fn check(bytes: &[u8]) {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("f");
        fs::write(&path, bytes).unwrap();
        let want = reference(&path);
        for chunk in [1, 2, 3, 5, 4096, LOAD_CHUNK] {
            for apart in [false, true] {
                assert_eq!(
                    streamed(&path, chunk, apart),
                    want,
                    "chunk {chunk}, hashed apart {apart}, bytes {bytes:?}"
                );
            }
        }
        let loaded = load(&path).map(|l| (l.text, l.encoding, l.fingerprint));
        assert_eq!(loaded.ok(), want.ok());
    }

    #[test]
    fn streamed_load_matches_whole_file_decode() {
        let mut big = "é".repeat(STREAM_HEAD / 2 - 1).into_bytes();
        big.insert(0, b'a'); // a two-byte char straddles the 64 KiB head
        big.extend_from_slice("🙂 tail\n".as_bytes());
        let utf16le: Vec<u8> = "hello world, plain text"
            .encode_utf16()
            .flat_map(u16::to_le_bytes)
            .collect();
        let cases: Vec<Vec<u8>> = vec![
            b"".to_vec(),
            b"plain\r\nascii\n".to_vec(),
            "a🙂b\u{301}c".into(),
            [b"\xEF\xBB\xBF".as_slice(), "bom é".as_bytes()].concat(),
            b"\xEF\xBB\xBF".to_vec(),
            b"\xEF\xBB".to_vec(),
            b"ok \xFF bad".to_vec(),
            b"cut \xE2\x82".to_vec(),
            b"bad cont \xE2A".to_vec(),
            b"nul\0inside utf8".to_vec(),
            [b"\xFF\xFE".as_slice(), &utf16le].concat(),
            utf16le.clone(),
            b"\xFF\xFE\0\0utf32".to_vec(),
            big.clone(),
            [big.as_slice(), b"\xC3"].concat(),
            // Past the 64 KiB head: NULs in UTF-8, UTF-16-like heads with an
            // odd length or a bad surrogate later on.
            [big.as_slice(), b"late\0nul"].concat(),
            [
                utf16le.repeat(STREAM_HEAD / utf16le.len() + 2).as_slice(),
                b"x",
            ]
            .concat(),
            [
                utf16le.repeat(STREAM_HEAD / utf16le.len() + 2).as_slice(),
                b"\x00\xD8",
            ]
            .concat(),
            utf16le.repeat(STREAM_HEAD / utf16le.len() + 2),
        ];
        for c in &cases {
            check(c);
        }
    }

    /// Files from [`HASH_APART_BYTES`] up are hashed on a second thread
    /// (#312): same text, bytes, fingerprint and errors as the whole-file
    /// path, with a BOM, CRLF and characters split between pieces.
    #[test]
    fn large_file_hashed_apart_matches_whole_file() {
        let dir = tempfile::tempdir().unwrap();
        let line = "ä€🙂 line\r\n".as_bytes();
        let n = HASH_APART_BYTES as usize / line.len() + 7;
        let body = line.repeat(n);
        let cases = [
            [b"\xEF\xBB\xBF".as_slice(), &body].concat(),
            body.clone(),
            // A bad byte late in the file: the same error offset.
            [body.as_slice(), b"\xFF tail"].concat(),
        ];
        for (i, bytes) in cases.iter().enumerate() {
            let path = dir.path().join(format!("big{i}"));
            fs::write(&path, bytes).unwrap();
            assert!(fs::metadata(&path).unwrap().len() >= HASH_APART_BYTES);
            let want = reference(&path);
            let mut text = String::new();
            let got = load_into(&path, &mut |s| text.push_str(s))
                .map(|info| (text, info.encoding, info.fingerprint))
                .map_err(|e| match e {
                    LoadError::Decode { source, .. } => source.to_string(),
                    e => e.to_string(),
                });
            assert_eq!(got, want, "case {i}");
            assert_eq!(streamed(&path, LOAD_CHUNK, false), want, "case {i} inline");
            // The hashing thread fails at once: the text is still decoded
            // to the end and the hash made again from the same handle.
            FAIL_HASHER.with(|f| f.set(true));
            assert_eq!(streamed(&path, 4096, true), want, "case {i} failed thread");
            assert!(!FAIL_HASHER.with(std::cell::Cell::get));
        }
    }

    proptest! {
        #[test]
        fn streamed_load_matches_on_any_bytes(
            bytes in prop::collection::vec(
                prop_oneof![any::<u8>(), Just(0xC3u8), Just(0xA9u8), Just(b'a')],
                0..64,
            )
        ) {
            check(&bytes);
        }

        #[test]
        fn streamed_load_matches_on_text(s in "\\PC{0,40}") {
            check(s.as_bytes());
        }
    }

    /// A network file system can report a rename that did happen as failed:
    /// the file is then the user's, and keeps its text.
    #[test]
    fn a_temporary_file_that_did_take_the_targets_place_is_not_emptied() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("f");
        fs::write(&target, "old").unwrap();
        let tmp = TempFile::create_in(dir.path(), true, None).unwrap();
        (&tmp.file).write_all(b"new").unwrap();
        fs::rename(&tmp.path, &target).unwrap();
        tmp.discard();
        drop(tmp);
        assert_eq!(fs::read(&target).unwrap(), b"new");
    }

    #[cfg(unix)]
    #[test]
    fn a_temporary_file_that_cannot_be_removed_is_emptied() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let tmp = TempFile::create_in(dir.path(), true, None).unwrap();
        (&tmp.file).write_all(b"text").unwrap();
        let mode = |m| fs::set_permissions(dir.path(), fs::Permissions::from_mode(m));
        mode(0o500).unwrap();
        tmp.discard();
        let left = fs::metadata(&tmp.path).map(|m| m.len());
        mode(0o700).unwrap();
        // Gone where nothing is refused, as for root.
        assert_eq!(left.unwrap_or(0), 0);
    }

    /// The temporary file holding new content is the owner's alone until it
    /// gets the target's mode (#1020), and the final mode is unchanged.
    #[cfg(unix)]
    #[test]
    fn the_temporary_file_is_private_until_it_gets_its_mode() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let mode = |p: &Path| fs::metadata(p).unwrap().permissions().mode() & 0o7777;
        let tmp = TempFile::create_in(dir.path(), true, None).unwrap();
        assert_eq!(mode(&tmp.path) & 0o177, 0);
        drop(tmp);
        // A new file without a mode to copy gets the usual one.
        let plain = dir.path().join("plain");
        fs::write(&plain, "x").unwrap();
        let tmp = TempFile::create_in(dir.path(), false, None).unwrap();
        assert_eq!(mode(&tmp.path), mode(&plain));
        drop(tmp);
        for m in [0o600, 0o644, 0o755, 0o4755] {
            let target = dir.path().join(format!("f{m:o}"));
            let perms = Some(fs::Permissions::from_mode(m));
            write_atomic(&target, b"new", perms.clone()).unwrap();
            assert_eq!(mode(&target), m, "write_atomic {m:o}");
            let copy = dir.path().join(format!("n{m:o}"));
            write_new(dir.path(), b"new", perms, [copy.clone()]).unwrap();
            assert_eq!(mode(&copy), m, "write_new {m:o}");
        }
    }

    /// One of the user's groups that `path` does not belong to.
    #[cfg(unix)]
    fn another_group(path: &Path) -> Option<u32> {
        use std::os::unix::fs::MetadataExt;
        let own = fs::metadata(path).unwrap().gid();
        let out = std::process::Command::new("id").arg("-G").output().unwrap();
        let groups = String::from_utf8(out.stdout).unwrap();
        let mut groups = groups.split_whitespace().map(|g| g.parse().unwrap());
        groups.find(|g| *g != own)
    }

    /// #1235: the saved file belongs to whom it did.
    #[cfg(unix)]
    #[test]
    fn a_save_keeps_the_group() {
        use std::os::unix::fs::{MetadataExt, PermissionsExt, chown};
        let d = tempfile::tempdir().unwrap();
        let path = d.path().join("shared.txt");
        fs::write(&path, "old").unwrap();
        let Some(group) = another_group(&path) else {
            eprintln!("skipped: this user has one group");
            return;
        };
        if let Err(e) = chown(&path, None, Some(group)) {
            eprintln!("skipped: group {group}: {e}");
            return;
        }
        fs::set_permissions(&path, fs::Permissions::from_mode(0o660)).unwrap();
        let before = fs::metadata(&path).unwrap();
        save(&path, "new", TextEncoding::Utf8, SaveMode::Overwrite).unwrap();
        let after = fs::metadata(&path).unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"new");
        assert_eq!((after.uid(), after.gid()), (before.uid(), group));
        assert_eq!(after.permissions().mode() & 0o7777, 0o660);
        assert_ne!(after.ino(), before.ino(), "still replaced, not overwritten");
    }

    #[cfg(unix)]
    type Replace = fn(&Path);

    /// Every way but a document save that replaces a file (#1260): an
    /// export, a recipe save or settings import, one of the app's own files
    /// and the PDF swap.
    #[cfg(unix)]
    const REPLACERS: [(&str, Replace); 4] = [
        ("export", |p| export(p, b"new", None).unwrap()),
        ("recipe", |p| {
            let mode = fs::metadata(p).unwrap().permissions();
            let mode = replacement_permissions(p, mode);
            write_atomic(p, b"new", Some(mode)).unwrap();
        }),
        ("own file", |p| _ = write_atomic(p, b"new", None).unwrap()),
        ("swap", |p| {
            let part = new_partial(p, ".pdf").unwrap();
            write_flushed(&part, b"new");
            replace_with_flushed(&part, p).unwrap();
        }),
    ];

    /// SKIPPED is written past the test harness's capture.
    #[cfg(unix)]
    fn skipped(why: &str) {
        let _ = writeln!(io::stderr(), "SKIPPED: {why}");
    }

    #[cfg(unix)]
    #[test]
    fn replacing_a_file_keeps_its_group_and_mode() {
        use std::os::unix::fs::{MetadataExt, PermissionsExt, chown};
        for (what, replace) in REPLACERS {
            for mode in [0o600, 0o640, 0o664] {
                let d = tempfile::tempdir().unwrap();
                let path = d.path().join("shared");
                fs::write(&path, "old").unwrap();
                let Some(group) = another_group(&path) else {
                    return skipped("this user has one group");
                };
                if let Err(e) = chown(&path, None, Some(group)) {
                    return skipped(&format!("group {group}: {e}"));
                }
                fs::set_permissions(&path, fs::Permissions::from_mode(mode)).unwrap();
                replace(&path);
                let after = fs::metadata(&path).unwrap();
                assert_eq!(fs::read(&path).unwrap(), b"new", "{what}");
                assert_eq!(after.gid(), group, "{what} {mode:o}");
                assert_eq!(after.mode() & 0o7777, mode, "{what} {mode:o}");
            }
        }
    }

    /// A file whose group this user cannot give to another one, in a folder
    /// whose new files get one of his: made under /private/tmp, where files
    /// get the group `wheel`, and the folder's group changed after.
    #[cfg(target_os = "macos")]
    fn of_a_foreign_group(mode: u32) -> Option<(tempfile::TempDir, PathBuf)> {
        use std::os::unix::fs::{MetadataExt, PermissionsExt, chown};
        let id = |arg| {
            let out = std::process::Command::new("/usr/bin/id").arg(arg).output();
            let text = String::from_utf8(out.unwrap().stdout).unwrap();
            let ids = text.split_whitespace().map(|g| g.parse().unwrap());
            ids.collect::<Vec<u32>>()
        };
        let d = tempfile::tempdir_in("/private/tmp").unwrap();
        let path = d.path().join("theirs");
        fs::write(&path, "old").unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(mode)).unwrap();
        if id("-G").contains(&fs::metadata(&path).unwrap().gid()) {
            return None;
        }
        chown(d.path(), None, Some(id("-g")[0])).unwrap();
        Some((d, path))
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn a_group_that_cannot_be_kept_narrows_the_mode() {
        use std::os::unix::fs::MetadataExt;
        for (what, replace) in REPLACERS {
            for (mode, narrowed) in [(0o640, 0o600), (0o664, 0o644), (0o604, 0o600)] {
                let Some((_d, path)) = of_a_foreign_group(mode) else {
                    return skipped("no group the user cannot give");
                };
                let group = fs::metadata(&path).unwrap().gid();
                replace(&path);
                let after = fs::metadata(&path).unwrap();
                assert_eq!(fs::read(&path).unwrap(), b"new", "{what}");
                assert_ne!(after.gid(), group, "{what}");
                assert_eq!(after.mode() & 0o7777, narrowed, "{what} {mode:o}");
            }
        }
    }

    /// The partial file of a swap over a file that is there is private
    /// before anything is written to it.
    #[cfg(unix)]
    #[test]
    fn a_partial_file_over_an_existing_one_is_private() {
        use std::os::unix::fs::PermissionsExt;
        let d = tempfile::tempdir().unwrap();
        let path = d.path().join("f.pdf");
        fs::write(&path, "old").unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
        let part = new_partial(&path, ".pdf").unwrap();
        let mode = fs::metadata(part).unwrap().permissions().mode();
        assert_eq!(mode & 0o077, 0);
    }

    #[cfg(unix)]
    fn refuse(_: &fs::File) -> io::Result<Kept> {
        Err(io::ErrorKind::PermissionDenied.into())
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn replace_with_flushed_gives_the_group_nothing_for_a_list() {
        use crate::attrs::saved::{one_reader, set};
        use std::os::unix::fs::MetadataExt;
        let d = tempfile::tempdir().unwrap();
        let (path, part) = (d.path().join("f"), d.path().join("part"));
        fs::write(&path, "old").unwrap();
        if !set(&path, "system.posix_acl_access", &one_reader()) {
            return;
        }
        fs::write(&part, "").unwrap();
        write_flushed(&part, b"pdf");
        replace_with_flushed(&part, &path).unwrap();
        assert_eq!(fs::metadata(&path).unwrap().mode() & 0o7777, 0o600);
    }

    #[cfg(unix)]
    #[test]
    fn a_group_is_never_let_go_with_a_list_or_a_new_owner() {
        assert!(may_let_group_go(false, false, 0o644));
        assert!(!may_let_group_go(false, false, 0o640), "the group matters");
        assert!(!may_let_group_go(false, true, 0o644), "a list");
        assert!(!may_let_group_go(true, false, 0o644), "the owner too");
    }

    /// #1260: old mode, owner kept, group kept, new mode.
    #[cfg(unix)]
    #[test]
    fn the_mode_of_a_replacing_file_follows_what_was_kept() {
        for (mode, owner, group, new) in [
            (0o640, true, true, 0o640),
            (0o6775, true, true, 0o6775),
            (0o600, true, false, 0o600),
            (0o640, true, false, 0o600),
            (0o644, true, false, 0o644),
            (0o664, true, false, 0o644),
            (0o660, true, false, 0o600),
            (0o604, true, false, 0o600),
            (0o765, true, false, 0o744),
            (0o2755, true, false, 0o755),
            (0o1777, true, false, 0o1777),
            (0o6755, false, true, 0o2755),
            (0o6750, false, false, 0o700),
        ] {
            assert_eq!(
                narrowed(mode, owner, group),
                new,
                "{mode:o} {owner} {group}"
            );
        }
    }

    #[cfg(unix)]
    #[test]
    fn a_list_not_carried_over_leaves_the_file_to_its_owner() {
        assert_eq!(replacement_bits(0o100_664, false), 0o100_664);
        assert_eq!(replacement_bits(0o106_674, true), 0o106_600);
    }

    /// Attributes are read only from the file the contents came from.
    #[cfg(any(target_os = "linux", target_os = "android", target_os = "macos"))]
    #[test]
    fn attributes_of_another_file_are_not_read() {
        let d = tempfile::tempdir().unwrap();
        let (path, other) = (d.path().join("f"), d.path().join("other"));
        fs::write(&path, "x").unwrap();
        fs::write(&other, "x").unwrap();
        let meta = fs::metadata(&path).unwrap();
        assert!(attributes(&path, &meta, None).is_ok());
        let e = attributes(&other, &meta, None).unwrap_err();
        assert!(e.get_ref().is_some_and(|e| e.is::<Replaced>()), "{e}");
    }

    /// Another user's file cannot be given to them again, so it is written
    /// where it is.
    #[cfg(unix)]
    #[test]
    fn a_file_whose_owner_cannot_be_kept_is_written_in_place() {
        use std::os::unix::fs::MetadataExt;
        let d = tempfile::tempdir().unwrap();
        let path = d.path().join("theirs.txt");
        fs::write(&path, "a longer old text").unwrap();
        let meta = fs::metadata(&path).unwrap();
        let written = write_over(
            &path,
            b"a longer old text",
            b"new",
            &meta,
            None,
            None,
            refuse,
        )
        .unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"new");
        assert_eq!(fs::metadata(&path).unwrap().ino(), meta.ino());
        assert_eq!((written.ino(), written.len()), (meta.ino(), 3));
        assert_eq!(fs::read_dir(d.path()).unwrap().count(), 1, "nothing left");
    }

    /// Without the right to write the file nothing is touched: the error is
    /// about permission, and there is no backup to clean up.
    #[cfg(unix)]
    #[test]
    fn in_place_needs_the_right_to_write_the_file() {
        use std::os::unix::fs::PermissionsExt;
        let d = tempfile::tempdir().unwrap();
        let path = d.path().join("theirs.txt");
        fs::write(&path, "old").unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o444)).unwrap();
        if fs::OpenOptions::new().write(true).open(&path).is_ok() {
            eprintln!("skipped: root may write everything");
            return;
        }
        let meta = fs::metadata(&path).unwrap();
        let e = write_over(&path, b"old", b"new", &meta, None, None, refuse).unwrap_err();
        assert_eq!(e.kind(), io::ErrorKind::PermissionDenied);
        assert_eq!(fs::read(&path).unwrap(), b"old");
        assert_eq!(fs::read_dir(d.path()).unwrap().count(), 1, "nothing left");
    }

    /// In a shared folder another user can put something else (a link to a
    /// file of ours) in the file's place.
    #[cfg(unix)]
    #[test]
    fn in_place_writes_only_the_file_that_was_read() {
        use std::os::unix::fs::symlink;
        let d = tempfile::tempdir().unwrap();
        let (path, mine) = (d.path().join("shared.txt"), d.path().join("mine"));
        fs::write(&path, "old").unwrap();
        fs::write(&mine, "mine").unwrap();
        let meta = fs::metadata(&path).unwrap();
        fs::rename(&path, d.path().join("moved")).unwrap();
        symlink(&mine, &path).unwrap();
        assert!(write_over(&path, b"old", b"new", &meta, None, None, refuse).is_err());
        assert_eq!(fs::read(&mine).unwrap(), b"mine");
        assert_eq!(fs::read(d.path().join("moved")).unwrap(), b"old");
        assert_eq!(fs::read_dir(d.path()).unwrap().count(), 3, "nothing left");
    }

    /// A real refusal: only root can give a file to root.
    #[cfg(unix)]
    #[test]
    fn a_file_cannot_be_given_to_another_user() {
        use std::os::unix::fs::MetadataExt;
        let d = tempfile::tempdir().unwrap();
        let root = fs::metadata("/").unwrap();
        let new = fs::File::create(d.path().join("new")).unwrap();
        let own = new.metadata().unwrap();
        keep_owner(&new, &own, false).unwrap();
        if own.uid() == root.uid() {
            eprintln!("skipped: run as the owner of /");
            return;
        }
        assert!(keep_owner(&new, &root, false).is_err());
        assert_eq!(new.metadata().unwrap().uid(), own.uid());
    }

    #[cfg(unix)]
    #[test]
    fn a_group_matters_when_it_may_do_more_or_less_than_others() {
        for (mode, matters) in [
            (0o644, false),
            (0o600, false),
            (0o755, false),
            (0o666, false),
            (0o4755, false),
            (0o640, true),
            (0o664, true),
            (0o604, true),
            (0o2755, true),
        ] {
            assert_eq!(group_matters(mode), matters, "{mode:o}");
        }
    }

    /// The disk fills during an in-place write of another user's file, whose
    /// time only they can set: the old text is back, the error is still
    /// "disk full", no backup stays, and the next save is no conflict.
    #[test]
    fn a_failed_write_in_place_is_undone_though_the_time_cannot_be_set() {
        let d = tempfile::tempdir().unwrap();
        let path = d.path().join("theirs.txt");
        fs::write(&path, "old").unwrap();
        let long_ago = SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000_000);
        let file = fs::OpenOptions::new().write(true).open(&path).unwrap();
        file.set_modified(long_ago).unwrap();
        drop(file);
        let meta = fs::metadata(&path).unwrap();
        let known = Fingerprint::of(b"old", &meta);
        let mut writes = 0;
        let full = |file: &fs::File, data: &[u8]| {
            writes += 1;
            if writes == 1 {
                overwrite(file, &data[..1])?;
                return Err(io::ErrorKind::StorageFull.into());
            }
            overwrite(file, data)
        };
        let not_mine = |_: &fs::File, _| Err(io::ErrorKind::PermissionDenied.into());
        let e = write_in_place_with(&path, b"old", b"new", &meta, None, None, full, not_mine)
            .unwrap_err();
        assert_eq!(e.kind(), io::ErrorKind::StorageFull);
        assert_eq!(fs::read(&path).unwrap(), b"old");
        assert_eq!(fs::read_dir(d.path()).unwrap().count(), 1, "nothing left");
        assert_ne!(fs::metadata(&path).unwrap().modified().unwrap(), long_ago);
        save(&path, "next", TextEncoding::Utf8, SaveMode::Expect(&known)).unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"next");
    }

    /// When the old text cannot be written back either, the error names a
    /// backup that holds it, which nobody else can read. Another backup
    /// that is there stays as it is, and a long name is no problem.
    #[test]
    fn the_backup_stays_when_the_old_text_cannot_be_written_back() {
        let d = tempfile::tempdir().unwrap();
        let name = format!("{}ä.txt", "x".repeat(240));
        let path = d.path().join(&name);
        fs::write(&path, "old").unwrap();
        let meta = fs::metadata(&path).unwrap();
        let other = backup_names(&path).next().unwrap();
        fs::write(&other, "the only copy of something").unwrap();
        let broken = |file: &fs::File, _: &[u8]| {
            file.set_len(0)?;
            Err(io::Error::other("broken disk"))
        };
        let e = write_in_place_with(&path, b"old", b"new", &meta, None, None, broken, set_time)
            .unwrap_err();
        let backup = backup_names(&path).nth(1).unwrap();
        assert!(e.to_string().contains(&*backup.to_string_lossy()), "{e}");
        assert_eq!(fs::read(&backup).unwrap(), b"old");
        assert_eq!(fs::read(&other).unwrap(), b"the only copy of something");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = fs::metadata(&backup).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o600);
        }
    }

    /// What was read and the metadata are of one file, never of a link that
    /// took its place.
    #[cfg(unix)]
    #[test]
    fn a_link_in_the_files_place_is_not_read_for_a_save() {
        let d = tempfile::tempdir().unwrap();
        let (mine, link) = (d.path().join("mine"), d.path().join("link"));
        fs::write(&mine, "mine").unwrap();
        std::os::unix::fs::symlink(&mine, &link).unwrap();
        let (bytes, meta) = read_same(&mine).unwrap();
        assert_eq!((bytes.as_slice(), meta.len()), (&b"mine"[..], 4));
        assert!(read_same(&link).is_err());
        let gone = read_same(&d.path().join("gone")).unwrap_err();
        assert_eq!(gone.kind(), io::ErrorKind::NotFound);
    }

    /// A named pipe in the file's place is refused at once, not waited for.
    #[cfg(unix)]
    #[test]
    fn a_pipe_in_the_files_place_does_not_hang_the_save() {
        let d = tempfile::tempdir().unwrap();
        let pipe = d.path().join("pipe");
        let made = std::process::Command::new("mkfifo").arg(&pipe).status();
        assert!(made.unwrap().success());
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let meta = fs::symlink_metadata(&pipe).unwrap();
            let alone = (read_same(&pipe).is_err(), open_same(&pipe, &meta).is_err());
            // With a reader the pipe opens for writing. There can be one by
            // chance above too: a process another test starts holds the
            // handle of `read_same` for a moment (#1251).
            let _reader = open_nonblocking(fs::OpenOptions::new().read(true), &pipe).unwrap();
            let _ = tx.send((alone, open_same(&pipe, &meta).is_err()));
        });
        let refused = rx.recv_timeout(std::time::Duration::from_secs(30));
        assert_eq!(refused.expect("it waits"), ((true, true), true));
    }

    /// The app then asks, as it does for any change by another program.
    #[cfg(unix)]
    #[test]
    fn a_file_replaced_during_the_save_is_told_apart() {
        let d = tempfile::tempdir().unwrap();
        let (a, b) = (d.path().join("a"), d.path().join("b"));
        fs::write(&a, "a").unwrap();
        fs::write(&b, "b").unwrap();
        let e = open_same(&a, &fs::metadata(&b).unwrap()).unwrap_err();
        assert!(e.get_ref().unwrap().is::<Replaced>());
    }

    /// #1236: a folder whose files may be written, though nothing can be
    /// put into it. Opened again at the end, or it could not be removed.
    #[cfg(unix)]
    struct Closed(PathBuf);

    #[cfg(unix)]
    impl Closed {
        /// With the file `mine.txt`, and its hard link `twin` if `linked`.
        /// `None` when this user may do everything.
        fn new(d: &Path, linked: bool) -> Option<(Self, PathBuf)> {
            let dir = d.join("closed");
            fs::create_dir(&dir).unwrap();
            let path = dir.join("mine.txt");
            fs::write(&path, "old").unwrap();
            if linked {
                fs::hard_link(&path, dir.join("twin")).unwrap();
            }
            let closed = Self(dir);
            closed.mode(0o555);
            if fs::write(closed.0.join("probe"), "").is_ok() {
                eprintln!("skipped: root may write everywhere");
                return None;
            }
            Some((closed, path))
        }

        fn mode(&self, mode: u32) {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&self.0, fs::Permissions::from_mode(mode)).unwrap();
        }
    }

    #[cfg(unix)]
    impl Drop for Closed {
        fn drop(&mut self) {
            self.mode(0o755);
        }
    }

    #[cfg(unix)]
    #[test]
    fn a_file_in_a_closed_folder_is_saved_with_the_backup_elsewhere() {
        use std::os::unix::fs::{MetadataExt, PermissionsExt};
        let d = tempfile::tempdir().unwrap();
        let Some((_closed, path)) = Closed::new(d.path(), false) else {
            return;
        };
        let before = fs::metadata(&path).unwrap();
        let backups = d.path().join("data").join("backups");
        let save_it = |backups: Option<&Path>| {
            save_replacing(
                &path,
                "new",
                TextEncoding::Utf8,
                SaveMode::Overwrite,
                backups,
            )
        };
        // Without a place for the backup nothing is written.
        let Err(SaveError::Io { source, .. }) = save_it(None) else {
            panic!("not refused");
        };
        assert_eq!(source.kind(), io::ErrorKind::PermissionDenied);
        assert_eq!(fs::read(&path).unwrap(), b"old");

        let written = save_it(Some(&backups)).unwrap();
        assert_eq!(written.before.as_deref(), Some(&b"old"[..]));
        assert_eq!(fs::read(&path).unwrap(), b"new");
        assert_eq!(fs::metadata(&path).unwrap().ino(), before.ino());
        assert_eq!(fs::read_dir(&backups).unwrap().count(), 0, "nothing left");
        let mode = fs::metadata(&backups).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o700);
    }

    /// The backup cannot be made: the file is not touched, and the error is
    /// the folder's, as before.
    #[cfg(unix)]
    #[test]
    fn no_backup_no_write() {
        let d = tempfile::tempdir().unwrap();
        let Some((_closed, path)) = Closed::new(d.path(), false) else {
            return;
        };
        let blocked = d.path().join("a file");
        fs::write(&blocked, "").unwrap();
        let mode = SaveMode::Overwrite;
        let e = save_replacing(&path, "new", TextEncoding::Utf8, mode, Some(&blocked));
        let Err(SaveError::Io { source, .. }) = e else {
            panic!("not refused");
        };
        assert_eq!(source.kind(), io::ErrorKind::PermissionDenied);
        assert_eq!(fs::read(&path).unwrap(), b"old");
    }

    /// A failed write names the backup where it is.
    #[cfg(unix)]
    #[test]
    fn a_backup_elsewhere_stays_when_the_old_text_cannot_be_written_back() {
        let d = tempfile::tempdir().unwrap();
        let Some((_closed, path)) = Closed::new(d.path(), false) else {
            return;
        };
        let meta = fs::metadata(&path).unwrap();
        let backups = d.path().join("backups");
        let broken = |_: &fs::File, _: &[u8]| Err(io::Error::other("broken disk"));
        let to = Some(backups.as_path());
        let e = write_in_place_with(&path, b"old", b"new", &meta, to, None, broken, set_time);
        let e = e.unwrap_err().to_string();
        let backup = fs::read_dir(&backups).unwrap().next().unwrap().unwrap();
        assert!(e.contains(&*backup.path().to_string_lossy()), "{e}");
        assert_eq!(fs::read(backup.path()).unwrap(), b"old");
        use std::os::unix::fs::PermissionsExt;
        let mode = backup.metadata().unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
    }

    /// A new file still needs the right to make one there.
    #[cfg(unix)]
    #[test]
    fn a_new_file_in_a_closed_folder_is_refused() {
        let d = tempfile::tempdir().unwrap();
        let Some((_closed, path)) = Closed::new(d.path(), false) else {
            return;
        };
        let new = path.with_file_name("new.txt");
        let mode = SaveMode::CreateNew;
        let e = save_replacing(&new, "x", TextEncoding::Utf8, mode, Some(d.path()));
        assert!(matches!(e, Err(SaveError::Io { source, .. })
            if source.kind() == io::ErrorKind::PermissionDenied));
        assert!(!new.exists());
    }

    #[cfg(unix)]
    #[test]
    fn a_file_with_hard_links_in_a_closed_folder_is_saved() {
        let d = tempfile::tempdir().unwrap();
        let Some((closed, path)) = Closed::new(d.path(), true) else {
            return;
        };
        let (to, mode) = (d.path().join("backups"), SaveMode::Overwrite);
        save_replacing(&path, "new", TextEncoding::Utf8, mode, Some(&to)).unwrap();
        assert_eq!(fs::read(closed.0.join("twin")).unwrap(), b"new");
        assert_eq!(fs::read_dir(&to).unwrap().count(), 0, "nothing left");
    }

    /// Only the folder's refusal is a reason to write in place, and only
    /// with a place for the backup.
    #[test]
    fn what_a_closed_folder_is() {
        let (dir, refused) = (Path::new("x"), io::ErrorKind::PermissionDenied.into());
        assert_eq!(closed(&refused, Some(dir)), cfg!(unix));
        assert!(!closed(&refused, None));
        let full = io::ErrorKind::StorageFull.into();
        assert!(!closed(&full, Some(dir)));
    }

    /// A folder where files can be made but not replaced: macOS has access
    /// control lists for it, like a shared folder with other people's files.
    #[cfg(target_os = "macos")]
    #[test]
    fn a_file_that_may_not_be_replaced_is_written_in_place() {
        use std::os::unix::fs::MetadataExt;
        let d = tempfile::tempdir().unwrap();
        let dir = d.path().join("shared");
        fs::create_dir(&dir).unwrap();
        let path = dir.join("theirs.txt");
        fs::write(&path, "old").unwrap();
        let acl = |how: &[&str], on: &Path| {
            let mut chmod = std::process::Command::new("/bin/chmod");
            assert!(chmod.args(how).arg(on).status().unwrap().success());
        };
        acl(&["+a", "everyone deny delete"], &path);
        acl(&["+a", "everyone deny delete_child"], &dir);
        assert!(
            fs::rename(&path, dir.join("moved")).is_err(),
            "it can be moved"
        );
        let ino = fs::metadata(&path).unwrap().ino();
        let (to, mode) = (d.path().join("backups"), SaveMode::Overwrite);
        let result = save_replacing(&path, "new", TextEncoding::Utf8, mode, Some(&to));
        acl(&["-N"], &path);
        acl(&["-N"], &dir);
        result.unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"new");
        assert_eq!(fs::metadata(&path).unwrap().ino(), ino);
        assert_eq!(fs::read_dir(&to).unwrap().count(), 0, "nothing left");
        // The temporary file could not be removed, but holds no text.
        for entry in fs::read_dir(&dir).unwrap().map(Result::unwrap) {
            let len = entry.metadata().unwrap().len();
            assert!(entry.path() == path || len == 0, "{:?}", entry.path());
        }
    }

    /// The recovery folder cannot take the backup: it goes next to the file.
    #[cfg(unix)]
    #[test]
    fn the_backup_is_next_to_the_file_when_it_cannot_be_elsewhere() {
        let d = tempfile::tempdir().unwrap();
        let dir = d.path().join("dir");
        fs::create_dir(&dir).unwrap();
        let (path, blocked) = (dir.join("a.txt"), d.path().join("a file"));
        fs::write(&path, "old").unwrap();
        fs::write(&blocked, "").unwrap();
        let meta = fs::metadata(&path).unwrap();
        let seen = std::cell::Cell::new(false);
        let write = |file: &fs::File, data: &[u8]| {
            let backup = backup_names(&path).next().unwrap();
            seen.set(fs::read(backup).unwrap() == b"old");
            overwrite(file, data)
        };
        let to = Some(blocked.as_path());
        write_in_place_with(&path, b"old", b"new", &meta, to, None, write, set_time).unwrap();
        assert!(seen.get(), "the backup was there during the write");
        assert_eq!(fs::read(&path).unwrap(), b"new");
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 1, "nothing left");
    }

    /// #1246: the Mac App Store build may write a file the user chose, but
    /// nothing else in its folder. This test runs itself again under such a
    /// sandbox.
    #[cfg(target_os = "macos")]
    #[test]
    fn files_the_user_chose_are_saved_in_a_sandbox() {
        const INSIDE: &str = "TEXT3_TEST_SANDBOXED_FOLDER";
        if let Some(root) = std::env::var_os(INSIDE) {
            let root = PathBuf::from(root);
            let (docs, backups) = (root.join("docs"), root.join("data/backups"));
            assert!(fs::write(docs.join("probe"), "").is_err(), "no sandbox");
            let save_it = |name: &str, mode| {
                let path = docs.join(name);
                save_replacing(&path, "new", TextEncoding::Utf8, mode, Some(&backups)).unwrap();
            };
            let known = load(&docs.join("old.txt")).unwrap().fingerprint;
            save_it("old.txt", SaveMode::Expect(&known));
            assert_eq!(crate::cut::records_made(), 1, "also in the sandbox");
            save_it("as.txt", SaveMode::Overwrite);
            save_it("again.txt", SaveMode::CreateNew);
            export(&docs.join("old.zip"), b"new", Some(&backups)).unwrap();
            export(&docs.join("new.zip"), b"new", Some(&backups)).unwrap();
            return;
        }
        let d = tempfile::tempdir().unwrap();
        let root = d.path().canonicalize().unwrap();
        fs::create_dir(root.join("docs")).unwrap();
        fs::create_dir(root.join("data")).unwrap();
        fs::write(root.join("docs/old.txt"), "a longer old text").unwrap();
        fs::write(root.join("docs/old.zip"), "a longer old zip").unwrap();
        let names = ["again.txt", "as.txt", "new.zip", "old.txt", "old.zip"];
        let at = root.display();
        let chosen: String = names
            .iter()
            .map(|n| format!("(literal \"{at}/docs/{n}\")"))
            .collect();
        let profile = format!(
            "(version 1)(allow default)(deny file-write* (subpath \"{at}\"))\
             (allow file-write* {chosen}(subpath \"{at}/data\"))"
        );
        let out = std::process::Command::new("/usr/bin/sandbox-exec")
            .args(["-p", &profile])
            .arg(std::env::current_exe().unwrap())
            .args(["--exact", "--nocapture"])
            .arg("file::tests::files_the_user_chose_are_saved_in_a_sandbox")
            .env(INSIDE, &root)
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&out.stdout) + String::from_utf8_lossy(&out.stderr);
        let nested = said.contains("sandbox_apply: Operation not permitted");
        if nested && std::env::var_os("CI").is_none() {
            eprintln!("skipped: already in a sandbox, which cannot hold another");
            return;
        }
        assert!(out.status.success() && said.contains("1 passed"), "{said}");
        let mut found: Vec<_> = fs::read_dir(root.join("docs"))
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        found.sort();
        assert_eq!(found, names);
        for name in names {
            assert_eq!(
                fs::read(root.join("docs").join(name)).unwrap(),
                b"new",
                "{name}"
            );
        }
        let left = fs::read_dir(root.join("data/backups")).unwrap().count();
        assert_eq!(left, 0);
    }

    /// A file system that takes only short names (eCryptfs and some shares)
    /// refuses a save's own name for its backup: the numbered one it had
    /// before is used instead.
    #[test]
    fn a_name_too_long_for_a_token_gets_a_numbered_one() {
        let at = Path::new("dir").join("n".repeat(100));
        let token = "0".repeat(32);
        let short_only = |names: &mut dyn Iterator<Item = PathBuf>| {
            let name = names.next().unwrap();
            if name.file_name().unwrap().len() > 143 {
                return Err(io::ErrorKind::InvalidFilename.into());
            }
            Ok(name)
        };
        let (name, own) = own_or_numbered(&at, Some(&token), short_only).unwrap();
        assert_eq!((name, own), (backup_name(&at, ""), false));

        let any = |names: &mut dyn Iterator<Item = PathBuf>| Ok(names.next().unwrap());
        let (name, own) = own_or_numbered(&at, Some(&token), any).unwrap();
        assert_eq!((name, own), (backup_name(&at, &format!("-{token}")), true));
        let (name, own) = own_or_numbered(&at, None, any).unwrap();
        assert_eq!((name, own), (backup_name(&at, ""), false));

        // Any other error is not a reason to try again.
        let mut tries = 0;
        let full = |_: &mut dyn Iterator<Item = PathBuf>| -> io::Result<PathBuf> {
            tries += 1;
            Err(io::ErrorKind::StorageFull.into())
        };
        let e = own_or_numbered(&at, Some(&token), full).unwrap_err();
        assert_eq!((e.kind(), tries), (io::ErrorKind::StorageFull, 1));
    }

    /// A file only its owner may read stays so when exported over.
    #[cfg(unix)]
    #[test]
    fn an_export_keeps_the_mode_of_the_file() {
        use std::os::unix::fs::PermissionsExt;
        let d = tempfile::tempdir().unwrap();
        let path = d.path().join("s.zip");
        fs::write(&path, "old").unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
        export(&path, b"new", None).unwrap();
        let mode = fs::metadata(&path).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
        assert_eq!(fs::read(&path).unwrap(), b"new");
    }

    /// #1302: a read-only file is not exported over, as Save refuses it. On
    /// Windows this is the read-only attribute.
    #[test]
    fn an_export_never_replaces_a_read_only_file() {
        let d = tempfile::tempdir().unwrap();
        let backups = tempfile::tempdir().unwrap();
        let path = d.path().join("s.zip");
        fs::write(&path, "old").unwrap();
        let writable = fs::metadata(&path).unwrap().permissions();
        let mut read_only = writable.clone();
        read_only.set_readonly(true);
        fs::set_permissions(&path, read_only).unwrap();
        for to in [None, Some(backups.path())] {
            let e = export(&path, b"new", to).unwrap_err();
            assert_eq!(e.kind(), io::ErrorKind::PermissionDenied, "{to:?}");
            assert!(e.get_ref().is_none(), "no words of ours: {e}");
            assert_eq!(fs::read(&path).unwrap(), b"old", "{to:?}");
            assert!(fs::metadata(&path).unwrap().permissions().readonly());
        }
        assert_eq!(fs::read_dir(d.path()).unwrap().count(), 1, "nothing left");
        assert_eq!(fs::read_dir(backups.path()).unwrap().count(), 0);
        // Windows removes no read-only file.
        fs::set_permissions(&path, writable).unwrap();
    }

    /// Outside a sandbox an export replaces what is there, as it always did:
    /// another name of the old file keeps the old export.
    #[test]
    fn an_export_replaces_the_file() {
        let d = tempfile::tempdir().unwrap();
        let (path, other) = (d.path().join("s.zip"), d.path().join("other.zip"));
        export(&path, b"first", None).unwrap();
        fs::hard_link(&path, &other).unwrap();
        export(&path, b"second", None).unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"second");
        assert_eq!(fs::read(&other).unwrap(), b"first");
        assert_eq!(fs::read_dir(d.path()).unwrap().count(), 2, "nothing left");
    }

    #[cfg(unix)]
    #[test]
    fn an_export_in_a_closed_folder_is_written_in_place_or_refused() {
        use std::os::unix::fs::PermissionsExt;
        let d = tempfile::tempdir().unwrap();
        let Some((_closed, path)) = Closed::new(d.path(), false) else {
            return;
        };
        let to = d.path().join("backups");
        export(&path, b"new", Some(&to)).unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"new");
        fs::set_permissions(&path, fs::Permissions::from_mode(0o444)).unwrap();
        let new = path.with_file_name("new.zip");
        for refused in [&path, &new] {
            let e = export(refused, b"newer", Some(&to)).unwrap_err();
            assert_eq!(e.kind(), io::ErrorKind::PermissionDenied);
        }
        assert_eq!(fs::read(&path).unwrap(), b"new");
        assert!(!new.exists());
    }

    /// Somebody else's file that took the place of ours is not removed.
    #[cfg(unix)]
    #[test]
    fn a_failed_first_write_removes_only_its_own_file() {
        let d = tempfile::tempdir().unwrap();
        let (path, theirs) = (d.path().join("new.txt"), d.path().join("theirs"));
        fs::write(&theirs, "theirs").unwrap();
        let taken = |_: &fs::File, _: &[u8]| {
            fs::rename(&theirs, &path)?;
            Err(io::ErrorKind::StorageFull.into())
        };
        write_first(&path, b"x", taken).unwrap_err();
        assert_eq!(fs::read(&path).unwrap(), b"theirs");
    }

    /// A file made under its own name never replaces one, and a failed
    /// write leaves nothing under that name.
    #[test]
    fn a_first_write_replaces_nothing_and_leaves_no_half() {
        let d = tempfile::tempdir().unwrap();
        let path = d.path().join("new.txt");
        let broken = |file: &fs::File, _: &[u8]| {
            overwrite(file, b"ha")?;
            Err(io::ErrorKind::StorageFull.into())
        };
        let e = write_first(&path, b"half", broken).unwrap_err();
        assert_eq!(e.kind(), io::ErrorKind::StorageFull);
        assert!(!path.exists());
        let meta = write_first(&path, b"all", overwrite).unwrap();
        assert_eq!(meta.len(), 3);
        let e = write_first(&path, b"other", overwrite).unwrap_err();
        assert!(e.get_ref().unwrap().is::<Replaced>());
        assert_eq!(fs::read(&path).unwrap(), b"all");
    }
}
