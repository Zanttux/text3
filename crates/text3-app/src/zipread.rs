//! A strict reader of `.zip` files for installing an extension package
//! (#943, ADR 0007). Written from PKWARE's APPNOTE.TXT 6.3.10, sections
//! 4.3 (records) and 4.4 (fields), and the Unix file type bits of POSIX
//! `st_mode`. Inflating is `miniz_oxide`'s.
//!
//! It reads only what a package needs and refuses the rest: stored and
//! deflate only; no ZIP64, encryption, several disks, data before the
//! first entry or between entries, links or devices; local and central
//! headers must agree. Every entry is unpacked and counted here, whatever
//! its headers claim, so nothing is written before the whole archive has
//! passed.

use miniz_oxide::inflate::stream::{InflateState, inflate};
use miniz_oxide::{DataFormat, MZFlush, MZStatus};

/// Entries in an archive or in a source folder.
pub const MAX_ENTRIES: usize = 256;
/// Unpacked bytes of one archive, all entries together ([`Apart`] aside).
pub const MAX_TOTAL: usize = 8 * 1024 * 1024;
/// Unpacked bytes for one packed byte, at most.
pub const MAX_RATIO: usize = 100;

const LOCAL: u32 = 0x0403_4b50;
const CENTRAL: u32 = 0x0201_4b50;
const END: u32 = 0x0605_4b50;
const DESCRIPTOR: u32 = 0x0807_4b50;
const END_LEN: usize = 22;

/// Encrypted (bit 0), strong encryption (6) or a masked directory (13).
const ENCRYPTED: u16 = 1 | 1 << 6 | 1 << 13;
/// Sizes and CRC-32 follow the data.
const HAS_DESCRIPTOR: u16 = 1 << 3;
/// The deflate level (1, 2), the descriptor (3) and UTF-8 names (11).
const KNOWN_FLAGS: u16 = 1 << 1 | 1 << 2 | HAS_DESCRIPTOR | 1 << 11;

/// Why an archive or a source folder is refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refused {
    /// Not a zip file, damaged, encrypted or of a kind not read.
    Damaged,
    /// A name, or a kind of file, that is not allowed.
    Entry(String),
    /// A symbolic link.
    Link(String),
    /// Two names that are one file on some system.
    Duplicate(String),
    /// More than [`MAX_ENTRIES`].
    TooMany,
    /// More than [`MAX_TOTAL`] bytes, or packed more than [`MAX_RATIO`].
    TooBig,
    /// An entry with a limit of its own is past it.
    Apart(String),
}

/// One entry, checked and unpacked.
#[derive(Debug)]
pub struct Entry {
    /// `/`-separated, relative; a directory has no trailing `/`.
    pub path: String,
    pub dir: bool,
    pub data: Vec<u8>,
}

fn bytes(d: &[u8], at: usize, len: usize) -> Result<&[u8], Refused> {
    at.checked_add(len)
        .and_then(|end| d.get(at..end))
        .ok_or(Refused::Damaged)
}

fn u16_at(d: &[u8], at: usize) -> Result<u16, Refused> {
    let b = bytes(d, at, 2)?;
    Ok(u16::from_le_bytes([b[0], b[1]]))
}

fn u32_at(d: &[u8], at: usize) -> Result<u32, Refused> {
    let b = bytes(d, at, 4)?;
    Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}

fn size_at(d: &[u8], at: usize) -> Result<usize, Refused> {
    usize::try_from(u32_at(d, at)?).map_err(|_| Refused::Damaged)
}

/// Where the end of central directory record is: the one whose comment
/// ends exactly at the end of the file. Two such places are ambiguous.
fn find_end(d: &[u8]) -> Result<usize, Refused> {
    let last = d.len().checked_sub(END_LEN).ok_or(Refused::Damaged)?;
    let first = last.saturating_sub(usize::from(u16::MAX));
    let mut found = (first..=last).filter(|&at| {
        u32_at(d, at) == Ok(END) && u16_at(d, at + 20).is_ok_and(|c| usize::from(c) == last - at)
    });
    match (found.next(), found.next()) {
        (Some(at), None) => Ok(at),
        _ => Err(Refused::Damaged),
    }
}

/// An extra field block: well formed, no ZIP64 and no second name that
/// differs from the header's (Info-ZIP Unicode Path, 0x7075).
fn check_extra(mut extra: &[u8], name: &[u8]) -> Result<(), Refused> {
    while !extra.is_empty() {
        let id = u16_at(extra, 0)?;
        let len = usize::from(u16_at(extra, 2)?);
        let body = bytes(extra, 4, len)?;
        match id {
            0x0001 => return Err(Refused::Damaged),
            // Version (1), CRC-32 of the header name (4), UTF-8 name.
            0x7075 if body.get(5..) != Some(name) => return Err(Refused::Damaged),
            _ => {}
        }
        extra = &extra[4 + len..];
    }
    Ok(())
}

/// One record of the central directory.
struct Central<'a> {
    name: &'a [u8],
    flags: u16,
    method: u16,
    crc: u32,
    packed: usize,
    size: usize,
    /// Unix mode, or 0.
    mode: u32,
    dos: u32,
    offset: usize,
}

fn central(d: &[u8], at: usize) -> Result<(Central<'_>, usize), Refused> {
    if u32_at(d, at)? != CENTRAL {
        return Err(Refused::Damaged);
    }
    let name_len = usize::from(u16_at(d, at + 28)?);
    let extra_len = usize::from(u16_at(d, at + 30)?);
    let comment_len = usize::from(u16_at(d, at + 32)?);
    if u16_at(d, at + 34)? != 0 {
        return Err(Refused::Damaged);
    }
    let name = bytes(d, at + 46, name_len)?;
    check_extra(bytes(d, at + 46 + name_len, extra_len)?, name)?;
    bytes(d, at + 46 + name_len + extra_len, comment_len)?;
    let attributes = u32_at(d, at + 38)?;
    let record = Central {
        name,
        flags: u16_at(d, at + 8)?,
        method: u16_at(d, at + 10)?,
        crc: u32_at(d, at + 16)?,
        packed: size_at(d, at + 20)?,
        size: size_at(d, at + 24)?,
        mode: attributes >> 16,
        dos: attributes & 0xffff,
        offset: size_at(d, at + 42)?,
    };
    Ok((record, at + 46 + name_len + extra_len + comment_len))
}

/// The packed data of `c` and where its whole record ends. The local
/// header must say what the central one says.
fn local<'a>(d: &'a [u8], c: &Central<'_>) -> Result<(&'a [u8], usize), Refused> {
    let at = c.offset;
    if u32_at(d, at)? != LOCAL || u16_at(d, at + 6)? != c.flags || u16_at(d, at + 8)? != c.method {
        return Err(Refused::Damaged);
    }
    let name_len = usize::from(u16_at(d, at + 26)?);
    let extra_len = usize::from(u16_at(d, at + 28)?);
    let name = bytes(d, at + 30, name_len)?;
    if name != c.name {
        return Err(Refused::Damaged);
    }
    check_extra(bytes(d, at + 30 + name_len, extra_len)?, name)?;
    let sizes = (
        u32_at(d, at + 14)?,
        size_at(d, at + 18)?,
        size_at(d, at + 22)?,
    );
    let described = c.flags & HAS_DESCRIPTOR != 0;
    if sizes != (c.crc, c.packed, c.size) && !(described && sizes == (0, 0, 0)) {
        return Err(Refused::Damaged);
    }
    let start = at + 30 + name_len + extra_len;
    let data = bytes(d, start, c.packed)?;
    let mut end = start + c.packed;
    if described {
        // The signature is optional (4.3.9.3).
        if u32_at(d, end)? == DESCRIPTOR {
            end += 4;
        }
        if (u32_at(d, end)?, size_at(d, end + 4)?, size_at(d, end + 8)?)
            != (c.crc, c.packed, c.size)
        {
            return Err(Refused::Damaged);
        }
        end += 12;
    }
    Ok((data, end))
}

/// Unpack a raw deflate stream that must use all of `packed`, stopping as
/// soon as it gives more than `limit` bytes.
fn inflate_bounded(packed: &[u8], limit: usize) -> Result<Vec<u8>, Refused> {
    let mut state = InflateState::new_boxed(DataFormat::Raw);
    let mut chunk = vec![0; 32 * 1024];
    let mut out = Vec::new();
    let mut input = packed;
    loop {
        let step = inflate(&mut state, input, &mut chunk, MZFlush::None);
        input = &input[step.bytes_consumed..];
        if step.bytes_written > limit - out.len() {
            return Err(Refused::TooBig);
        }
        out.extend_from_slice(&chunk[..step.bytes_written]);
        match step.status {
            Ok(MZStatus::StreamEnd) if input.is_empty() => return Ok(out),
            Ok(MZStatus::Ok) if step.bytes_consumed + step.bytes_written > 0 => {}
            _ => return Err(Refused::Damaged),
        }
    }
}

/// Is the entry a plain file or a directory? DOS attributes: 0x40 device,
/// 0x400 reparse point.
fn check_kind(c: &Central<'_>, path: &str, dir: bool) -> Result<(), Refused> {
    let kind = c.mode & 0o170_000;
    if kind == 0o120_000 || c.dos & 0x400 != 0 {
        return Err(Refused::Link(path.to_owned()));
    }
    let expected = if dir { 0o040_000 } else { 0o100_000 };
    if (kind != 0 && kind != expected) || c.dos & 0x40 != 0 {
        return Err(Refused::Entry(path.to_owned()));
    }
    Ok(())
}

/// A file with room of its own: the one `pick` names, of all the files in
/// the archive, has `max` unpacked bytes and takes none of [`MAX_TOTAL`].
#[derive(Debug, Clone, Copy)]
pub struct Apart {
    pub pick: fn(&[&str]) -> Option<String>,
    pub max: usize,
}

/// Read every entry of the archive `d`. `check` judges each name before
/// anything of it is unpacked.
pub fn read(
    d: &[u8],
    check: impl FnMut(&str, bool) -> Result<(), Refused>,
) -> Result<Vec<Entry>, Refused> {
    read_apart(d, None, check)
}

/// [`read`] with the file of `apart` counted on its own. Every other
/// check holds for them too.
pub fn read_apart(
    d: &[u8],
    apart: Option<Apart>,
    mut check: impl FnMut(&str, bool) -> Result<(), Refused>,
) -> Result<Vec<Entry>, Refused> {
    let end = find_end(d)?;
    // One disk, the whole directory on it.
    let count = u16_at(d, end + 10)?;
    if u16_at(d, end + 4)? != 0 || u16_at(d, end + 6)? != 0 || u16_at(d, end + 8)? != count {
        return Err(Refused::Damaged);
    }
    let count = usize::from(count);
    if count > MAX_ENTRIES {
        return Err(Refused::TooMany);
    }
    let dir_len = size_at(d, end + 12)?;
    let dir_at = size_at(d, end + 16)?;
    // Right before the end record: no ZIP64 records, nothing prepended.
    if dir_at.checked_add(dir_len) != Some(end) {
        return Err(Refused::Damaged);
    }
    let mut records = Vec::with_capacity(count);
    let mut at = dir_at;
    for _ in 0..count {
        let (record, next) = central(&d[..end], at)?;
        records.push(record);
        at = next;
    }
    if at != end {
        return Err(Refused::Damaged);
    }
    // In file order each record starts where the one before ends: no
    // overlap (one part counted many times) and no hidden entry between.
    records.sort_by_key(|c| c.offset);
    let mut next = 0;
    let mut total = 0;
    let own_path = apart.and_then(|a| {
        let names = records
            .iter()
            .filter_map(|c| std::str::from_utf8(c.name).ok());
        let files: Vec<&str> = names.filter(|n| !n.ends_with('/')).collect();
        Some(((a.pick)(&files)?, a.max))
    });
    let mut out = Vec::with_capacity(count);
    for c in &records {
        if c.offset != next {
            return Err(Refused::Damaged);
        }
        if c.flags & ENCRYPTED != 0 || c.flags & !KNOWN_FLAGS != 0 {
            return Err(Refused::Damaged);
        }
        let name = std::str::from_utf8(c.name)
            .map_err(|_| Refused::Entry(String::from_utf8_lossy(c.name).into_owned()))?;
        let (path, dir) = match name.strip_suffix('/') {
            Some(path) => (path, true),
            None => (name, false),
        };
        check_kind(c, path, dir)?;
        check(path, dir)?;
        // Two entries of one name are refused by `check`.
        let own = own_path.as_ref().filter(|(p, _)| !dir && p == path);
        let left = own.map_or(MAX_TOTAL - total, |(_, max)| *max);
        let over = || match own {
            Some(_) => Refused::Apart(path.to_owned()),
            None => Refused::TooBig,
        };
        // The declared size first, so a bomb that says so costs nothing.
        if c.size > left {
            return Err(over());
        }
        let (packed, after) = local(&d[..dir_at], c)?;
        next = after;
        let data = match c.method {
            0 if packed.len() <= left => packed.to_vec(),
            0 => return Err(over()),
            8 => inflate_bounded(packed, left).map_err(|e| match e {
                Refused::TooBig => over(),
                e => e,
            })?,
            _ => return Err(Refused::Damaged),
        };
        if data.len() > packed.len().saturating_mul(MAX_RATIO) {
            return Err(Refused::TooBig);
        }
        if data.len() != c.size || crc32fast::hash(&data) != c.crc || (dir && !data.is_empty()) {
            return Err(Refused::Damaged);
        }
        if own.is_none() {
            total += data.len();
        }
        out.push(Entry {
            path: path.to_owned(),
            dir,
            data,
        });
    }
    if next != dir_at {
        return Err(Refused::Damaged);
    }
    Ok(out)
}
