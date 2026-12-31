//! What another program did to an open file (#1190): read it, compare it
//! with what the tab knows, and work out the one change that brings the
//! tab's text to the file's. No GUI types; [`start`] does it off the
//! caller's thread.

use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;

use ropey::Rope;
use text3_core::{Change, Revision};
use text3_io::{Fingerprint, LoadError, TextEncoding};

use crate::workspace::TabId;

/// Files this large are not read back into a tab.
const MAX_RELOAD: u64 = 256 * 1024 * 1024;

/// One tab's file, as the tab knows it.
#[derive(Debug)]
pub struct Job {
    pub tab: TabId,
    pub path: PathBuf,
    pub encoding: TextEncoding,
    pub fingerprint: Fingerprint,
    pub revision: Revision,
    /// The tab's text, when it has no unsaved changes and may be replaced.
    pub text: Option<Rope>,
    /// The tab says the file is gone.
    pub missing: bool,
}

/// The file's text for a clean tab.
#[derive(Debug, PartialEq, Eq)]
pub struct Reload {
    /// `None`: the text is the same (only the encoding differs).
    pub change: Option<Change>,
    pub encoding: TextEncoding,
    pub fingerprint: Fingerprint,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Found {
    /// Size and time are as they were: not read.
    Same,
    /// The same bytes, perhaps with a new time.
    Touched(Fingerprint),
    /// Other bytes, for a clean tab.
    Reload(Reload),
    /// Other bytes, and the tab has unsaved changes.
    Differs(Fingerprint),
    /// Changed, and too large to read back: told by size and time.
    TooLarge(Fingerprint),
    Gone,
    /// It is there and cannot be read or decoded.
    Unreadable,
    /// It was being written: nothing to say yet.
    Unsettled,
}

/// The answer to a [`Job`], without its text.
#[derive(Debug)]
pub struct Done {
    pub job: Job,
    pub found: Found,
}

pub fn check(job: &Job) -> Found {
    let meta = match std::fs::metadata(&job.path) {
        Ok(meta) => meta,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Found::Gone,
        Err(_) => return Found::Unreadable,
    };
    if !job.missing && job.fingerprint.same_stamp(&meta) {
        return Found::Same;
    }
    if meta.len() >= MAX_RELOAD {
        let modified = meta.modified().ok();
        let stamp = modified
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map_or(0, |d| d.as_nanos() as u64);
        return Found::TooLarge(Fingerprint::from_parts(meta.len(), modified, stamp));
    }
    let (bytes, fingerprint) = match text3_io::read_settled(&job.path) {
        Ok(Some(read)) => read,
        Ok(None) => return Found::Unsettled,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Found::Gone,
        Err(_) => return Found::Unreadable,
    };
    if fingerprint.same_content(&job.fingerprint) {
        return Found::Touched(fingerprint);
    }
    let Some(old) = &job.text else {
        return Found::Differs(fingerprint);
    };
    match text3_io::decode_again(&bytes, job.encoding) {
        Ok((text, encoding)) => Found::Reload(Reload {
            change: change(old, &text),
            encoding,
            fingerprint,
        }),
        Err(_) => Found::Unreadable,
    }
}

/// The file as it is now, for Revert to Saved: read on the caller's
/// thread, `old` being the text it replaces.
///
/// # Errors
///
/// As opening the file, and [`LoadError::Io`] while it is being written.
pub fn read_again(path: &Path, encoding: TextEncoding, old: &Rope) -> Result<Reload, LoadError> {
    let io_err = |source| LoadError::Io {
        path: path.to_owned(),
        source,
    };
    let (bytes, fingerprint) = text3_io::read_settled(path)
        .map_err(io_err)?
        .ok_or_else(|| io_err(std::io::ErrorKind::ResourceBusy.into()))?;
    let (text, encoding) =
        text3_io::decode_again(&bytes, encoding).map_err(|source| LoadError::Decode {
            path: path.to_owned(),
            source,
        })?;
    Ok(Reload {
        change: change(old, &text),
        encoding,
        fingerprint,
    })
}

/// Check `jobs` on a thread of their own, sending each answer and calling
/// `wake` after it. False when no thread could be started.
pub fn start(jobs: Vec<Job>, out: Sender<Done>, wake: impl Fn() + Send + 'static) -> bool {
    std::thread::Builder::new()
        .name("text3-disk".into())
        .spawn(move || {
            for mut job in jobs {
                let found = check(&job);
                job.text = None;
                if out.send(Done { job, found }).is_ok() {
                    wake();
                }
            }
        })
        .is_ok()
}

/// The change that turns `old` into `new`: what lies between their common
/// start and end, never cutting a character or a CRLF. `None` when they
/// are the same.
pub fn change(old: &Rope, new: &str) -> Option<Change> {
    let bytes = new.as_bytes();
    let old_len = old.len_bytes();
    let mut head = 0;
    for chunk in old.chunks() {
        let same = common(chunk.bytes(), bytes[head..].iter().copied());
        head += same;
        if same < chunk.len() {
            break;
        }
    }
    if head == old_len && head == bytes.len() {
        return None;
    }
    let mut tail = 0;
    let (mut chunks, ..) = old.chunks_at_byte(old_len);
    while let Some(chunk) = chunks.prev() {
        let left = &bytes[..bytes.len() - tail];
        let same = common(chunk.bytes().rev(), left.iter().rev().copied());
        tail += same;
        if same < chunk.len() {
            break;
        }
    }
    // Back to a character boundary; before it the bytes are the same.
    while !new.is_char_boundary(head) {
        head -= 1;
    }
    let lf_next = bytes.get(head) == Some(&b'\n') || (head < old_len && old.byte(head) == b'\n');
    if head > 0 && bytes[head - 1] == b'\r' && lf_next {
        head -= 1;
    }
    // The end never reaches back into the start.
    let mut tail = tail.min(old_len.min(bytes.len()) - head);
    while !new.is_char_boundary(bytes.len() - tail) {
        tail -= 1;
    }
    let (end_new, end_old) = (bytes.len() - tail, old_len - tail);
    let cr_before = (end_new > 0 && bytes[end_new - 1] == b'\r')
        || (end_old > 0 && old.byte(end_old - 1) == b'\r');
    if tail > 0 && bytes[end_new] == b'\n' && cr_before {
        tail -= 1;
    }
    let range = old.byte_to_char(head)..old.byte_to_char(old_len - tail);
    Some(Change::replace(range, &new[head..bytes.len() - tail]))
}

fn common(a: impl Iterator<Item = u8>, b: impl Iterator<Item = u8>) -> usize {
    a.zip(b).take_while(|(a, b)| a == b).count()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn applied(old: &str, new: &str) -> Change {
        let c = change(&Rope::from_str(old), new).unwrap();
        let mut rope = Rope::from_str(old);
        rope.remove(c.range.clone());
        rope.insert(c.range.start, &c.text);
        assert_eq!(rope.to_string(), new, "{old:?} {c:?}");
        c
    }

    #[test]
    fn only_the_changed_middle_is_replaced() {
        assert_eq!(change(&Rope::from_str("same"), "same"), None);
        assert_eq!(
            applied("a\nb\nc\n", "a\nB\nc\n"),
            Change::replace(2..3, "B")
        );
        assert_eq!(applied("x\n", "new\nx\n"), Change::replace(0..0, "new\n"));
        assert_eq!(applied("aaa", "aa").range.len(), 1);
        // é and è share their first byte, 水 and 永 too.
        assert_eq!(applied("aéb", "aèb"), Change::replace(1..2, "è"));
        // A CRLF is never cut in two.
        assert_eq!(applied("a\r\nb", "a\nb"), Change::replace(1..3, "\n"));
        assert_eq!(applied("a\nb", "a\r\nb"), Change::replace(1..2, "\r\n"));
        assert_eq!(applied("a\r\n", "a\r"), Change::replace(1..3, "\r"));
        assert_eq!(applied("a\r\r\n", "a\r\n").range.start, 1);
    }

    #[test]
    fn long_texts_over_many_chunks() {
        let old = "line é 水\r\n".repeat(5_000);
        for at in [0, 9, 1234, 30_000, old.chars().count()] {
            let at_byte = old.char_indices().nth(at).map_or(old.len(), |(i, _)| i);
            let new = format!("{}Q{}", &old[..at_byte], &old[at_byte..]);
            applied(&old, &new);
            applied(&new, &old);
        }
    }
}
