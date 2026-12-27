//! Read-only access to the committed (HEAD) version of a file in a Git
//! work tree (#466, docs/adr/0006-git-head-reader.md).
//!
//! Written for Text³ from Git's published format documentation
//! (gitrepository-layout, gitformat-pack "pack-*.pack files" and
//! "Version 2 pack-*.idx files", gitformat-index is not used): loose
//! objects, pack index version 2, pack version 2 and 3 with offset and
//! reference deltas, `HEAD`, loose refs and `packed-refs`, linked work
//! trees (`gitdir:` files and `commondir`), SHA-1 and SHA-256 object ids.
//!
//! Safety rules:
//! - Nothing is ever executed: the `git` program is not started, and no
//!   configuration, hook, filter or attribute is acted on. The only
//!   configuration read is the object format.
//! - Reads are bounded in memory and time: each object's inflated size,
//!   the inflated delta data and the bytes delta application writes per
//!   object, the delta chain depth (a chain that comes back to an object
//!   already on it fails at once), the symbolic ref chain, the size of
//!   `HEAD`, ref, `packed-refs` and `config` files, and the number of
//!   packs looked at. Only regular files are opened (never a FIFO or
//!   device, which could block the reader). A hostile repository can make
//!   a read fail or take bounded time on the change-marks thread (the
//!   worst case was not measured), which callers treat as "no committed version". Not bounded:
//!   the number of folders above a file `discover` looks at (one metadata
//!   call each, up to the root).
//! - Object ids are not re-hashed: the reader trusts the repository the
//!   way any viewer does; a corrupt object gives wrong or no marks, never
//!   a write.

use std::fs::File;
use std::io::{self, BufReader, Read, Seek, SeekFrom};
use std::path::{Component, Path, PathBuf};

use miniz_oxide::inflate::stream::{InflateState, inflate};
use miniz_oxide::{DataFormat, MZFlush, MZStatus};

/// Largest tree, commit or delta base read while finding a file.
const OBJECT_MAX: usize = 64 << 20;
/// Longest delta chain followed: Git's own default depth is 50 and its
/// largest accepted `--depth` is 4095.
const DELTA_DEPTH_MAX: usize = 4_095;
/// Inflated delta data kept while resolving one object's chain.
const DELTA_BYTES_MAX: usize = OBJECT_MAX;
/// Bytes delta application may write for one object, all steps together
/// (bounds the time a long chain of large deltas takes).
const APPLY_BYTES_MAX: usize = 256 << 20;
/// Symbolic refs followed from `HEAD`.
const REF_DEPTH_MAX: usize = 5;
/// Largest `HEAD`, ref, `gitdir:` or `commondir` file read.
const SMALL_FILE_MAX: u64 = 4 << 10;
/// Largest `packed-refs` or `config` read.
const LIST_FILE_MAX: u64 = 32 << 20;
/// Pack index files looked at.
const PACKS_MAX: usize = 1_000;

/// Pack index files opened for one object database (one comparison):
/// about forty full scans of the most packs allowed.
const IDX_OPENS_MAX: usize = 40_000;

/// An object id: 20 bytes (SHA-1) or 32 (SHA-256).
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct ObjectId {
    bytes: [u8; 32],
    len: u8,
}

impl ObjectId {
    fn from_bytes(b: &[u8]) -> Option<Self> {
        if b.len() != 20 && b.len() != 32 {
            return None;
        }
        let mut bytes = [0; 32];
        bytes[..b.len()].copy_from_slice(b);
        Some(Self {
            bytes,
            len: b.len() as u8,
        })
    }

    fn from_hex(s: &str, len: usize) -> Option<Self> {
        let s = s.as_bytes();
        if s.len() != len * 2 {
            return None;
        }
        let digit = |c: u8| (c as char).to_digit(16).map(|d| d as u8);
        let mut out = [0u8; 32];
        for (i, pair) in s.chunks(2).enumerate() {
            out[i] = digit(pair[0])? << 4 | digit(pair[1])?;
        }
        Self::from_bytes(&out[..len])
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes[..self.len as usize]
    }

    fn hex(&self) -> String {
        self.as_bytes().iter().map(|b| format!("{b:02x}")).collect()
    }
}

impl std::fmt::Debug for ObjectId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.hex())
    }
}

/// What the committed version of a file is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileAt {
    /// The commit has no file at that path (untracked, new, or a
    /// submodule or folder there).
    Missing,
    /// Larger than the limit asked for.
    TooLarge,
    /// The file's committed bytes.
    Blob(Vec<u8>),
}

/// A Git work tree found above a file, read-only.
#[derive(Debug, Clone)]
pub struct Repo {
    /// The work tree's root folder (canonical).
    pub work_tree: PathBuf,
    /// The folder holding this work tree's `HEAD`.
    git_dir: PathBuf,
    /// The folder holding `objects`, `refs` and `packed-refs` (the
    /// same as `git_dir` except in a linked work tree).
    common_dir: PathBuf,
    hash_len: usize,
}

fn invalid(what: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, format!("git: {what}"))
}

/// Open for reading without waiting: a FIFO swapped in after the type
/// check must not block the open.
#[cfg(unix)]
fn open_nonblocking(path: &Path) -> io::Result<File> {
    use std::os::unix::fs::OpenOptionsExt;
    // O_NONBLOCK is 0x4 on Linux and 0x4 on the BSDs and macOS.
    std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(o_nonblock())
        .open(path)
}

#[cfg(unix)]
const fn o_nonblock() -> i32 {
    #[cfg(any(target_os = "linux", target_os = "android"))]
    {
        0o4000
    }
    #[cfg(not(any(target_os = "linux", target_os = "android")))]
    {
        0x4
    }
}

#[cfg(not(unix))]
fn open_nonblocking(path: &Path) -> io::Result<File> {
    File::open(path)
}

/// Open `path` only if it is a regular file (after symlinks): a FIFO or
/// device in a hostile repository would block the reader forever.
fn open_file(path: &Path) -> io::Result<File> {
    if !std::fs::metadata(path)?.is_file() {
        return Err(invalid("not a regular file"));
    }
    let f = open_nonblocking(path)?;
    // Swapped between the check and the open: still refused (the open
    // itself did not wait for a writer).
    if !f.metadata()?.is_file() {
        return Err(invalid("not a regular file"));
    }
    Ok(f)
}

/// Read a whole file of at most `max` bytes.
pub fn read_small(path: &Path, max: u64) -> io::Result<Vec<u8>> {
    let f = open_file(path)?;
    let mut out = Vec::new();
    f.take(max + 1).read_to_end(&mut out)?;
    if out.len() as u64 > max {
        return Err(invalid("file too large"));
    }
    Ok(out)
}

fn read_line_file(path: &Path) -> io::Result<String> {
    let b = read_small(path, SMALL_FILE_MAX)?;
    String::from_utf8(b)
        .map(|s| s.trim().to_owned())
        .map_err(|_| invalid("not UTF-8"))
}

impl Repo {
    /// The work tree `file` is in, and the file's path inside it as
    /// components; none outside a work tree (a bare repository has none).
    /// Only looks at the file system: a few metadata calls per folder up
    /// to the root.
    pub fn discover(file: &Path) -> Option<(Repo, Vec<String>)> {
        let file = std::fs::canonicalize(file).ok()?;
        let mut dir = file.parent()?;
        loop {
            let dot = dir.join(".git");
            if let Ok(meta) = std::fs::metadata(&dot) {
                let git_dir = if meta.is_dir() {
                    Some(dot)
                } else if meta.is_file() {
                    read_line_file(&dot).ok().and_then(|l| {
                        let p = l.strip_prefix("gitdir:")?.trim();
                        Some(dir.join(p))
                    })
                } else {
                    None
                };
                // A `.git` that is not a repository: not a work tree here,
                // and Git would not look further up either.
                let repo = git_dir.and_then(|g| Repo::at(dir, g))?;
                let rel = file.strip_prefix(dir).ok()?;
                let mut parts = Vec::new();
                for c in rel.components() {
                    match c {
                        Component::Normal(s) => parts.push(s.to_str()?.to_owned()),
                        _ => return None,
                    }
                }
                // Never anything inside the repository folder itself.
                if parts.first().is_some_and(|p| p == ".git") || parts.is_empty() {
                    return None;
                }
                return Some((repo, parts));
            }
            dir = dir.parent()?;
        }
    }

    fn at(work_tree: &Path, git_dir: PathBuf) -> Option<Repo> {
        if !git_dir.join("HEAD").is_file() {
            return None;
        }
        let common_dir = match read_line_file(&git_dir.join("commondir")) {
            Ok(rel) if !rel.is_empty() => git_dir.join(rel),
            _ => git_dir.clone(),
        };
        if !common_dir.join("objects").is_dir() {
            return None;
        }
        let hash_len = match read_small(&common_dir.join("config"), LIST_FILE_MAX) {
            Ok(cfg) => object_format(&String::from_utf8_lossy(&cfg))?,
            Err(_) => 20,
        };
        Some(Repo {
            work_tree: work_tree.to_path_buf(),
            git_dir,
            common_dir,
            hash_len,
        })
    }

    /// The index file of this work tree.
    pub(crate) fn index_file(&self) -> PathBuf {
        self.git_dir.join("index")
    }

    /// The object database, shared by linked work trees.
    pub(crate) fn objects_dir(&self) -> PathBuf {
        self.common_dir.join("objects")
    }

    /// See [`shared_mode`].
    pub(crate) fn shared_mode(&self) -> Option<String> {
        let config = read_small(&self.common_dir.join("config"), LIST_FILE_MAX).ok()?;
        shared_mode(&String::from_utf8_lossy(&config))
    }

    /// Whether object ids are SHA-256.
    pub(crate) fn sha256(&self) -> bool {
        self.hash_len == 32
    }

    /// The commit `HEAD` points at; none on an unborn branch.
    pub fn head(&self) -> io::Result<Option<ObjectId>> {
        let mut text = read_line_file(&self.git_dir.join("HEAD"))?;
        for _ in 0..REF_DEPTH_MAX {
            let Some(name) = text.strip_prefix("ref:") else {
                return ObjectId::from_hex(&text, self.hash_len)
                    .map(Some)
                    .ok_or_else(|| invalid("bad HEAD"));
            };
            let name = name.trim();
            if !safe_ref_name(name) {
                return Err(invalid("bad ref name"));
            }
            text = match self.loose_ref(name)? {
                Some(t) => t,
                None => match self.packed_ref(name)? {
                    Some(id) => return Ok(Some(id)),
                    None => return Ok(None),
                },
            };
        }
        Err(invalid("ref chain too long"))
    }

    fn loose_ref(&self, name: &str) -> io::Result<Option<String>> {
        // Per-work-tree refs first, then the shared ones.
        for base in [&self.git_dir, &self.common_dir] {
            match read_line_file(&base.join(name)) {
                Ok(t) => return Ok(Some(t)),
                Err(e) if e.kind() == io::ErrorKind::NotFound => {}
                Err(e) => return Err(e),
            }
        }
        Ok(None)
    }

    fn packed_ref(&self, name: &str) -> io::Result<Option<ObjectId>> {
        let bytes = match read_small(&self.common_dir.join("packed-refs"), LIST_FILE_MAX) {
            Ok(b) => b,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e),
        };
        let text = String::from_utf8_lossy(&bytes);
        for line in text.lines() {
            if line.starts_with('#') || line.starts_with('^') {
                continue;
            }
            if let Some((hex, refname)) = line.split_once(' ')
                && refname.trim() == name
            {
                return ObjectId::from_hex(hex, self.hash_len)
                    .map(Some)
                    .ok_or_else(|| invalid("bad packed ref"));
            }
        }
        Ok(None)
    }

    /// The file at `path` (components below the work tree) in `commit`,
    /// if it is at most `max` bytes.
    pub fn file_at(&self, commit: &ObjectId, path: &[String], max: usize) -> io::Result<FileAt> {
        let mut odb = Odb::new(&self.common_dir.join("objects"), self.hash_len);
        let (kind, data) = odb.read(commit, OBJECT_MAX)?;
        if kind != Kind::Commit {
            return Err(invalid("HEAD is not a commit"));
        }
        let tree_hex = data
            .split(|&b| b == b'\n')
            .next()
            .and_then(|l| l.strip_prefix(b"tree "))
            .and_then(|h| std::str::from_utf8(h).ok())
            .ok_or_else(|| invalid("commit without tree"))?;
        let mut id =
            ObjectId::from_hex(tree_hex, self.hash_len).ok_or_else(|| invalid("bad tree id"))?;
        for (i, name) in path.iter().enumerate() {
            let (kind, tree) = odb.read(&id, OBJECT_MAX)?;
            if kind != Kind::Tree {
                return Ok(FileAt::Missing);
            }
            let last = i + 1 == path.len();
            match find_entry(&tree, name.as_bytes(), self.hash_len)? {
                Some((mode, entry)) => {
                    let is_tree = mode == b"40000";
                    let is_blob = mode.starts_with(b"100") || mode == b"120000";
                    if (last && !is_blob) || (!last && !is_tree) {
                        return Ok(FileAt::Missing);
                    }
                    id = entry;
                }
                None => return Ok(FileAt::Missing),
            }
        }
        match odb.read(&id, max) {
            Ok((Kind::Blob, bytes)) => Ok(FileAt::Blob(bytes)),
            Ok(_) => Ok(FileAt::Missing),
            Err(e) if e.kind() == io::ErrorKind::FileTooLarge => Ok(FileAt::TooLarge),
            Err(e) => Err(e),
        }
    }
}

/// The object id length from a repository's `config`: 20 bytes (SHA-1)
/// unless `extensions.objectFormat` names SHA-256; none for another one.
fn object_format(config: &str) -> Option<usize> {
    let mut section = String::new();
    for line in config.lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix('[') {
            section = rest
                .split(']')
                .next()
                .unwrap_or("")
                .trim()
                .to_ascii_lowercase();
            continue;
        }
        if section != "extensions" {
            continue;
        }
        if let Some((key, value)) = line.split_once('=')
            && key.trim().eq_ignore_ascii_case("objectformat")
        {
            let value = value.trim().trim_matches('"');
            return match value.to_ascii_lowercase().as_str() {
                "sha1" => Some(20),
                "sha256" => Some(32),
                _ => None,
            };
        }
    }
    Some(20)
}

/// `core.sharedRepository` as a mode for Git (`0660`, `0664`), when the
/// repository is shared with a group or everyone; none otherwise, or for a
/// value that is not a plain sharing mode. Only this one harmless setting
/// is taken from a repository's `config`.
fn shared_mode(config: &str) -> Option<String> {
    let mut core = false;
    let mut found = None;
    for line in config.lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix('[') {
            let name = rest.split(']').next().unwrap_or("");
            core = name.trim().eq_ignore_ascii_case("core");
        } else if core
            && let Some((key, value)) = line.split_once('=')
            && key.trim().eq_ignore_ascii_case("sharedrepository")
        {
            let v = value.trim().trim_matches('"').to_ascii_lowercase();
            found = match v.as_str() {
                "1" | "group" | "true" => Some("0660".to_owned()),
                "2" | "all" | "world" | "everybody" => Some("0664".to_owned()),
                _ => u32::from_str_radix(&v, 8)
                    .ok()
                    .filter(|m| v.len() == 4 && m & 0o600 == 0o600 && m & !0o666 == 0)
                    .map(|_| v),
            };
        }
    }
    found
}

/// A ref name that stays inside the repository folder.
fn safe_ref_name(name: &str) -> bool {
    name.starts_with("refs/")
        && !name.contains("..")
        && !name.contains('\\')
        && !name.contains(':')
        && !name.split('/').any(|p| p.is_empty() || p.starts_with('.'))
}

/// The mode and id of `name` in a tree object.
fn find_entry<'t>(
    tree: &'t [u8],
    name: &[u8],
    hash_len: usize,
) -> io::Result<Option<(&'t [u8], ObjectId)>> {
    let mut rest = tree;
    while !rest.is_empty() {
        let sp = rest
            .iter()
            .position(|&b| b == b' ')
            .ok_or_else(|| invalid("bad tree"))?;
        let mode = &rest[..sp];
        let after = &rest[sp + 1..];
        let nul = after
            .iter()
            .position(|&b| b == 0)
            .ok_or_else(|| invalid("bad tree"))?;
        let entry_name = &after[..nul];
        let id_bytes = after
            .get(nul + 1..nul + 1 + hash_len)
            .ok_or_else(|| invalid("bad tree"))?;
        if entry_name == name {
            let id = ObjectId::from_bytes(id_bytes).ok_or_else(|| invalid("bad tree"))?;
            return Ok(Some((mode, id)));
        }
        rest = &after[nul + 1 + hash_len..];
    }
    Ok(None)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Commit,
    Tree,
    Blob,
    Tag,
}

impl Kind {
    fn from_name(n: &[u8]) -> Option<Self> {
        Some(match n {
            b"commit" => Self::Commit,
            b"tree" => Self::Tree,
            b"blob" => Self::Blob,
            b"tag" => Self::Tag,
            _ => return None,
        })
    }

    fn from_pack(t: u8) -> Option<Self> {
        Some(match t {
            1 => Self::Commit,
            2 => Self::Tree,
            3 => Self::Blob,
            4 => Self::Tag,
            _ => return None,
        })
    }
}

fn too_large() -> io::Error {
    io::Error::new(io::ErrorKind::FileTooLarge, "git: object too large")
}

/// The object database: loose objects, then packs.
struct Odb {
    dir: PathBuf,
    hash_len: usize,
    /// Pack index paths, listed on first use.
    packs: Option<Vec<PathBuf>>,
    /// Inflated delta data allowed per object ([`DELTA_BYTES_MAX`];
    /// smaller in tests).
    delta_budget: usize,
    /// Pack index files still allowed to be opened for this database
    /// ([`IDX_OPENS_MAX`]; smaller in tests).
    idx_budget: usize,
}

/// Where an object is in a pack.
struct PackEntry {
    pack: PathBuf,
    offset: u64,
}

impl Odb {
    fn new(dir: &Path, hash_len: usize) -> Self {
        Self {
            dir: dir.to_path_buf(),
            hash_len,
            packs: None,
            delta_budget: DELTA_BYTES_MAX,
            idx_budget: IDX_OPENS_MAX,
        }
    }

    fn read(&mut self, id: &ObjectId, max: usize) -> io::Result<(Kind, Vec<u8>)> {
        if id.as_bytes().len() != self.hash_len {
            return Err(invalid("wrong id length"));
        }
        let hex = id.hex();
        let loose = self.dir.join(&hex[..2]).join(&hex[2..]);
        match open_file(&loose) {
            Ok(f) => return read_loose(f, max),
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => return Err(e),
        }
        let entry = self
            .find_in_packs(id)?
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "git: object not found"))?;
        self.read_packed(entry, max)
    }

    fn pack_list(&mut self) -> &[PathBuf] {
        if self.packs.is_none() {
            let mut list: Vec<PathBuf> = std::fs::read_dir(self.dir.join("pack"))
                .map(|rd| {
                    rd.filter_map(Result::ok)
                        .map(|e| e.path())
                        .filter(|p| p.extension().is_some_and(|x| x == "idx"))
                        .take(PACKS_MAX)
                        .collect()
                })
                .unwrap_or_default();
            list.sort();
            self.packs = Some(list);
        }
        self.packs.as_deref().unwrap_or(&[])
    }

    fn find_in_packs(&mut self, id: &ObjectId) -> io::Result<Option<PackEntry>> {
        let hash_len = self.hash_len;
        for idx in self.pack_list().to_vec() {
            // A long delta chain over many packs would open each index
            // thousands of times: stop at a fixed number of opens.
            self.idx_budget = self
                .idx_budget
                .checked_sub(1)
                .ok_or_else(|| invalid("too many pack index lookups"))?;
            if let Some(offset) = idx_lookup(&idx, id, hash_len)? {
                return Ok(Some(PackEntry {
                    pack: idx.with_extension("pack"),
                    offset,
                }));
            }
        }
        Ok(None)
    }

    /// Read a packed object, resolving its delta chain.
    fn read_packed(&mut self, entry: PackEntry, max: usize) -> io::Result<(Kind, Vec<u8>)> {
        // Deltas from the top down; the base is a whole object.
        let mut deltas: Vec<Vec<u8>> = Vec::new();
        let mut delta_bytes = 0usize;
        // Every (pack, offset) on the chain: one seen again is a loop.
        let mut visited: std::collections::HashSet<(PathBuf, u64)> = Default::default();
        let mut at = entry;
        let (kind, mut data) = loop {
            if deltas.len() > DELTA_DEPTH_MAX {
                return Err(invalid("delta chain too long"));
            }
            if !visited.insert((at.pack.clone(), at.offset)) {
                return Err(invalid("delta chain loops"));
            }
            let limit = if deltas.is_empty() { max } else { OBJECT_MAX };
            // The delta data still allowed on this chain.
            let room = self.delta_budget.saturating_sub(delta_bytes);
            let mut r = BufReader::new(open_file(&at.pack)?);
            r.seek(SeekFrom::Start(at.offset))?;
            let (t, size) = read_type_size(&mut r)?;
            match t {
                6 => {
                    let back = read_ofs(&mut r)?;
                    let base = at
                        .offset
                        .checked_sub(back)
                        .filter(|&b| b > 0)
                        .ok_or_else(|| invalid("bad delta offset"))?;
                    let d = inflate_exact(&mut r, size, room)?;
                    delta_bytes += d.len();
                    deltas.push(d);
                    at = PackEntry {
                        pack: at.pack,
                        offset: base,
                    };
                }
                7 => {
                    let mut raw = [0u8; 32];
                    r.read_exact(&mut raw[..self.hash_len])?;
                    let d = inflate_exact(&mut r, size, room)?;
                    delta_bytes += d.len();
                    deltas.push(d);
                    let base_id = ObjectId::from_bytes(&raw[..self.hash_len])
                        .ok_or_else(|| invalid("bad base id"))?;
                    // The base may be in another pack or loose.
                    match self.find_in_packs(&base_id)? {
                        Some(e) => at = e,
                        None => {
                            let (k, d) = self.read(&base_id, OBJECT_MAX)?;
                            break (k, d);
                        }
                    }
                }
                _ => {
                    let kind = Kind::from_pack(t).ok_or_else(|| invalid("bad object type"))?;
                    break (kind, inflate_exact(&mut r, size, limit)?);
                }
            }
        };
        let mut written = 0usize;
        while let Some(delta) = deltas.pop() {
            let limit = if deltas.is_empty() { max } else { OBJECT_MAX };
            let limit = limit.min(APPLY_BYTES_MAX - written);
            data = apply_delta(&data, &delta, limit)?;
            written += data.len();
        }
        Ok((kind, data))
    }
}

/// A loose object: zlib data holding "<type> <size>\0<content>".
fn read_loose(f: File, max: usize) -> io::Result<(Kind, Vec<u8>)> {
    let mut r = BufReader::new(f);
    // The header is at most a type name, a decimal size and a NUL.
    let limit = max.saturating_add(64);
    let all = inflate_stream(&mut r, None, limit)?;
    let nul = all
        .iter()
        .take(64)
        .position(|&b| b == 0)
        .ok_or_else(|| invalid("bad loose object"))?;
    let header = &all[..nul];
    let sp = header
        .iter()
        .position(|&b| b == b' ')
        .ok_or_else(|| invalid("bad loose object"))?;
    let kind = Kind::from_name(&header[..sp]).ok_or_else(|| invalid("bad object type"))?;
    let size: usize = std::str::from_utf8(&header[sp + 1..])
        .ok()
        .and_then(|s| s.parse().ok())
        .ok_or_else(|| invalid("bad object size"))?;
    if size > max {
        return Err(too_large());
    }
    let body = all[nul + 1..].to_vec();
    if body.len() != size {
        return Err(invalid("object size mismatch"));
    }
    Ok((kind, body))
}

/// A pack object header: type (3 bits) and inflated size (variable length).
fn read_type_size(r: &mut impl Read) -> io::Result<(u8, usize)> {
    let mut b = byte(r)?;
    let t = (b >> 4) & 7;
    let mut size = (b & 0x0f) as u64;
    let mut shift = 4;
    while b & 0x80 != 0 {
        b = byte(r)?;
        if shift > 56 {
            return Err(invalid("bad size"));
        }
        size |= ((b & 0x7f) as u64) << shift;
        shift += 7;
    }
    usize::try_from(size)
        .map(|s| (t, s))
        .map_err(|_| too_large())
}

/// An offset delta's distance back to its base (big-endian base-128
/// where each continuation adds one).
fn read_ofs(r: &mut impl Read) -> io::Result<u64> {
    let mut b = byte(r)?;
    let mut off = (b & 0x7f) as u64;
    while b & 0x80 != 0 {
        b = byte(r)?;
        off = off
            .checked_add(1)
            .and_then(|o| o.checked_mul(128))
            .ok_or_else(|| invalid("bad delta offset"))?
            | (b & 0x7f) as u64;
    }
    Ok(off)
}

fn byte(r: &mut impl Read) -> io::Result<u8> {
    let mut b = [0u8; 1];
    r.read_exact(&mut b)?;
    Ok(b[0])
}

/// Inflate a zlib stream of exactly `size` bytes.
fn inflate_exact(r: &mut impl Read, size: usize, max: usize) -> io::Result<Vec<u8>> {
    if size > max {
        return Err(too_large());
    }
    let out = inflate_stream(r, Some(size), max)?;
    if out.len() != size {
        return Err(invalid("object size mismatch"));
    }
    Ok(out)
}

/// Inflate one zlib stream from `r`, at most `max` bytes out.
fn inflate_stream(r: &mut impl Read, expect: Option<usize>, max: usize) -> io::Result<Vec<u8>> {
    let mut state = InflateState::new_boxed(DataFormat::Zlib);
    let mut out = Vec::with_capacity(expect.unwrap_or(4096).min(max).max(1));
    let mut input = vec![0u8; 16 << 10];
    let mut buf = vec![0u8; 32 << 10];
    let (mut start, mut end) = (0, 0);
    loop {
        if start == end {
            end = r.read(&mut input)?;
            start = 0;
            if end == 0 {
                return Err(invalid("truncated object"));
            }
        }
        let res = inflate(&mut state, &input[start..end], &mut buf, MZFlush::None);
        start += res.bytes_consumed;
        if out.len() + res.bytes_written > max {
            return Err(too_large());
        }
        out.extend_from_slice(&buf[..res.bytes_written]);
        match res.status {
            Ok(MZStatus::StreamEnd) => return Ok(out),
            Ok(_) => {}
            // No progress with input left means the output buffer was
            // full; with no input left, read more.
            Err(miniz_oxide::MZError::Buf) if res.bytes_written > 0 || start == end => {}
            Err(_) => return Err(invalid("bad zlib data")),
        }
    }
}

/// A delta's size header (little-endian base-128).
fn delta_size(d: &[u8], at: &mut usize) -> io::Result<usize> {
    let mut size = 0u64;
    let mut shift = 0;
    loop {
        let b = *d.get(*at).ok_or_else(|| invalid("bad delta"))?;
        *at += 1;
        if shift > 56 {
            return Err(invalid("bad delta"));
        }
        size |= ((b & 0x7f) as u64) << shift;
        shift += 7;
        if b & 0x80 == 0 {
            return usize::try_from(size).map_err(|_| too_large());
        }
    }
}

/// Apply a pack delta to `base`: copy and insert instructions.
fn apply_delta(base: &[u8], d: &[u8], max: usize) -> io::Result<Vec<u8>> {
    let mut at = 0;
    if delta_size(d, &mut at)? != base.len() {
        return Err(invalid("delta base size mismatch"));
    }
    let target = delta_size(d, &mut at)?;
    if target > max {
        return Err(too_large());
    }
    let mut out = Vec::with_capacity(target);
    while at < d.len() {
        let op = d[at];
        at += 1;
        if op & 0x80 != 0 {
            let mut offset = 0usize;
            let mut size = 0usize;
            for i in 0..4 {
                if op & (1 << i) != 0 {
                    offset |= (*d.get(at).ok_or_else(|| invalid("bad delta"))? as usize) << (8 * i);
                    at += 1;
                }
            }
            for i in 0..3 {
                if op & (0x10 << i) != 0 {
                    size |= (*d.get(at).ok_or_else(|| invalid("bad delta"))? as usize) << (8 * i);
                    at += 1;
                }
            }
            if size == 0 {
                size = 0x10000;
            }
            let piece = offset
                .checked_add(size)
                .and_then(|end| base.get(offset..end))
                .ok_or_else(|| invalid("delta copy out of range"))?;
            out.extend_from_slice(piece);
        } else if op != 0 {
            let n = op as usize;
            let piece = d.get(at..at + n).ok_or_else(|| invalid("bad delta"))?;
            out.extend_from_slice(piece);
            at += n;
        } else {
            return Err(invalid("bad delta instruction"));
        }
        if out.len() > target {
            return Err(invalid("delta longer than its size"));
        }
    }
    if out.len() != target {
        return Err(invalid("delta size mismatch"));
    }
    Ok(out)
}

/// Find `id` in a version 2 pack index: its offset in the pack.
fn idx_lookup(idx: &Path, id: &ObjectId, hash_len: usize) -> io::Result<Option<u64>> {
    let mut f = open_file(idx)?;
    let file_len = f.metadata()?.len();
    let mut head = [0u8; 8 + 256 * 4];
    f.read_exact(&mut head)?;
    if head[..4] != [0xff, b't', b'O', b'c'] || head[4..8] != [0, 0, 0, 2] {
        return Err(invalid("unsupported pack index"));
    }
    let fan = |i: usize| -> u64 {
        let p = 8 + i * 4;
        u32::from_be_bytes([head[p], head[p + 1], head[p + 2], head[p + 3]]) as u64
    };
    let first = id.as_bytes()[0] as usize;
    let total = fan(255);
    let mut lo = if first == 0 { 0 } else { fan(first - 1) };
    let mut hi = fan(first);
    if lo > hi || hi > total {
        return Err(invalid("bad pack index"));
    }
    let names = 8 + 256 * 4;
    // Names, CRCs and offsets of `total` objects must fit in the file.
    let tables = total
        .checked_mul(hash_len as u64 + 8)
        .and_then(|t| t.checked_add(names));
    if tables.is_none_or(|t| t > file_len) {
        return Err(invalid("bad pack index"));
    }
    let mut name = vec![0u8; hash_len];
    let found = loop {
        if lo >= hi {
            return Ok(None);
        }
        let mid = lo + (hi - lo) / 2;
        f.seek(SeekFrom::Start(names + mid * hash_len as u64))?;
        f.read_exact(&mut name)?;
        match name.as_slice().cmp(id.as_bytes()) {
            std::cmp::Ordering::Equal => break mid,
            std::cmp::Ordering::Less => lo = mid + 1,
            std::cmp::Ordering::Greater => hi = mid,
        }
    };
    let offsets = names + total * hash_len as u64 + total * 4;
    let mut word = [0u8; 4];
    f.seek(SeekFrom::Start(offsets + found * 4))?;
    f.read_exact(&mut word)?;
    let small = u32::from_be_bytes(word);
    if small & 0x8000_0000 == 0 {
        return Ok(Some(small as u64));
    }
    let large = offsets + total * 4 + (small & 0x7fff_ffff) as u64 * 8;
    let mut dword = [0u8; 8];
    f.seek(SeekFrom::Start(large))?;
    f.read_exact(&mut dword)?;
    Ok(Some(u64::from_be_bytes(dword)))
}

#[cfg(test)]
mod tests;
