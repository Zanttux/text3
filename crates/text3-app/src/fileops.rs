//! File operations of the folder sidebar (#928), without GUI types: names
//! typed by the user, creating, renaming and moving inside the project
//! folder, counting what a folder holds, and where open tabs go after a
//! rename.
//!
//! Data safety comes first. Nothing here replaces an existing file
//! (creating uses `create_new`, renaming [`text3_platform::rename_noreplace`]),
//! nothing deletes for good (trashing is the system trash or an error),
//! and a path typed by the user never leaves the project folder.

use std::io;
use std::path::{Path, PathBuf};

/// Characters a name may not hold (the set Windows forbids, which also
/// keeps names portable between systems), and `/` is the separator of a
/// move.
const FORBIDDEN: &[char] = &['\\', ':', '*', '?', '"', '<', '>', '|'];

/// Why an operation was refused or failed.
#[derive(Debug)]
pub enum OpError {
    /// The name is empty (after trimming).
    Empty,
    /// The name holds a forbidden character, a control character, an empty
    /// part or `.`.
    Invalid,
    /// The target is not inside the project folder (`..`, an absolute
    /// path, a folder that is not under it), or a folder would move into
    /// itself.
    Outside,
    /// Something is already there; nothing was changed.
    Exists,
    /// The system refused or failed; nothing was changed.
    Io(io::Error),
}

impl From<io::Error> for OpError {
    fn from(e: io::Error) -> Self {
        if e.kind() == io::ErrorKind::AlreadyExists {
            OpError::Exists
        } else {
            OpError::Io(e)
        }
    }
}

impl OpError {
    /// The system's words for [`OpError::Io`], for the message.
    pub fn reason(&self) -> String {
        match self {
            OpError::Io(e) => e.to_string(),
            other => format!("{other:?}"),
        }
    }
}

/// Names Windows keeps for devices, with or without an extension.
fn reserved(part: &str) -> bool {
    let stem = part.split('.').next().unwrap_or("").trim_end_matches(' ');
    let up = stem.to_uppercase();
    matches!(
        up.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
    ) || ["COM", "LPT"].iter().any(|d| {
        up.strip_prefix(d).is_some_and(|n| {
            let mut c = n.chars();
            matches!(
                (c.next(), c.next()),
                (Some('1'..='9' | '¹' | '²' | '³'), None)
            )
        })
    })
}

/// One part of a name: not empty, not `.` or `..`, no forbidden or control
/// character, no Windows device name, and no trailing `.` or space (Windows
/// drops them, so the item would not have the name typed). Refused on every
/// system, so a project moves between them.
fn valid_part(part: &str) -> bool {
    !part.is_empty()
        && part != "."
        && part != ".."
        && !part.ends_with(['.', ' '])
        && !reserved(part)
        && !part
            .chars()
            .any(|c| c.is_control() || FORBIDDEN.contains(&c))
}

/// Where `input` points. A name without `/` is in `base` (the folder of
/// the item being renamed or the folder a new item goes in); a path with
/// `/` is relative to `root`, the project folder. Never leaves `root`, and
/// the folder it names must exist (nothing is created on the way).
///
/// # Errors
///
/// [`OpError::Empty`], [`OpError::Invalid`] or [`OpError::Outside`]; an
/// I/O error when the folder cannot be looked at.
pub fn resolve(root: &Path, base: &Path, input: &str) -> Result<PathBuf, OpError> {
    let input = input.trim();
    if input.is_empty() {
        return Err(OpError::Empty);
    }
    if input.starts_with('/') {
        return Err(OpError::Outside);
    }
    let parts: Vec<&str> = input.split('/').collect();
    if parts.contains(&"..") {
        return Err(OpError::Outside);
    }
    if !parts.iter().all(|p| valid_part(p)) {
        return Err(OpError::Invalid);
    }
    let start = if parts.len() == 1 { base } else { root };
    let mut target = start.to_path_buf();
    target.extend(&parts);
    // A link inside the folder may lead out of it: look at where the
    // target's folder really is.
    let parent = target.parent().unwrap_or(root);
    let real = parent.canonicalize()?;
    if !real.starts_with(root.canonicalize()?) {
        return Err(OpError::Outside);
    }
    Ok(target)
}

/// Create an empty file; fails with [`OpError::Exists`] when anything is
/// there (also when it appeared a moment ago).
///
/// # Errors
///
/// As above, or the system's.
pub fn create_file(path: &Path) -> Result<(), OpError> {
    std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)?;
    Ok(())
}

/// Create one folder (its parent must exist); [`OpError::Exists`] when
/// anything is there.
///
/// # Errors
///
/// As above, or the system's.
pub fn create_dir(path: &Path) -> Result<(), OpError> {
    std::fs::create_dir(path)?;
    Ok(())
}

/// Rename or move `from` to `to`, never replacing anything. A change of
/// letter case only (`a.txt` to `A.txt`) is allowed on a file system that
/// ignores case, where the new name looks like an existing one. Does
/// nothing when both are the same path.
///
/// # Errors
///
/// [`OpError::Exists`] when `to` is taken; [`OpError::Outside`] when a
/// folder would move into itself; the system's otherwise. On any error
/// `from` is where it was, unless a case-only rename could not be undone;
/// then the error names the temporary file.
pub fn rename(from: &Path, to: &Path) -> Result<(), OpError> {
    if from == to {
        return Ok(());
    }
    if to.starts_with(from) {
        return Err(OpError::Outside);
    }
    match text3_platform::rename_noreplace(from, to) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists && same_item(from, to) => {
            case_only_rename(from, to)
        }
        Err(e) => Err(e.into()),
    }
}

/// Whether both paths name the same item (a case-insensitive file system
/// resolves `A.txt` to `a.txt`), by where each really is.
fn same_item(a: &Path, b: &Path) -> bool {
    matches!((a.canonicalize(), b.canonicalize()), (Ok(x), Ok(y)) if x == y)
        && a.parent() == b.parent()
        && a.file_name().map(|n| n.to_string_lossy().to_lowercase())
            == b.file_name().map(|n| n.to_string_lossy().to_lowercase())
}

/// Put `temp` back at `from` after `cause`. If that fails too, the error
/// names `temp`, so the user can find the file.
fn undo_rename(temp: &Path, from: &Path, cause: io::Error) -> OpError {
    match text3_platform::rename_noreplace(temp, from) {
        Ok(()) => cause.into(),
        Err(_) => OpError::Io(io::Error::other(format!("{cause}: {}", temp.display()))),
    }
}

/// Two renames through a free temporary name; if the second fails, the
/// first is undone.
fn case_only_rename(from: &Path, to: &Path) -> Result<(), OpError> {
    let dir = from.parent().unwrap_or(Path::new("."));
    for n in 0..100u32 {
        let temp = dir.join(format!(".text3-rename-{}-{n}", std::process::id()));
        match text3_platform::rename_noreplace(from, &temp) {
            Ok(()) => {
                return match text3_platform::rename_noreplace(&temp, to) {
                    Ok(()) => Ok(()),
                    Err(e) => Err(undo_rename(&temp, from, e)),
                };
            }
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e.into()),
        }
    }
    Err(OpError::Exists)
}

/// How many files and folders are under `dir`, counting at most `cap`.
/// Links are counted, not followed.
pub fn count_items(dir: &Path, cap: usize) -> usize {
    let mut count = 0;
    let mut todo = vec![dir.to_path_buf()];
    while let Some(d) = todo.pop() {
        let Ok(rd) = std::fs::read_dir(&d) else {
            continue;
        };
        for e in rd.flatten() {
            count += 1;
            if count >= cap {
                return cap;
            }
            if e.file_type().is_ok_and(|t| t.is_dir()) {
                todo.push(e.path());
            }
        }
    }
    count
}

/// Move to the system trash (never a permanent delete). The function is
/// a parameter of the shell so tests do not fill the real trash.
pub type TrashFn = fn(&Path) -> io::Result<()>;

/// The system trash.
pub fn system_trash(path: &Path) -> io::Result<()> {
    text3_platform::move_to_trash(path)
}

/// `base` joined with `rest`, which may be empty (joining an empty path
/// would add a trailing separator, naming a file as a folder).
pub fn join_rel(base: &Path, rest: &Path) -> PathBuf {
    if rest.as_os_str().is_empty() {
        base.to_owned()
    } else {
        base.join(rest)
    }
}

/// Where `path` is after `old` became `new`: `path` itself when it is
/// `old`, or under it; `None` when it is elsewhere.
pub fn retarget(path: &Path, old: &Path, new: &Path) -> Option<PathBuf> {
    path.strip_prefix(old).ok().map(|rest| join_rel(new, rest))
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_rename_that_cannot_be_undone_says_where_the_file_is() {
        let d = tempfile::tempdir().unwrap();
        let (temp, from) = (d.path().join(".temp"), d.path().join("a.txt"));
        std::fs::write(&temp, "mine").unwrap();
        std::fs::write(&from, "newer").unwrap();
        let cause = io::Error::other("refused");
        let e = super::undo_rename(&temp, &from, cause);
        assert!(e.reason().contains(&temp.display().to_string()), "{e:?}");
        assert_eq!(std::fs::read(&temp).unwrap(), b"mine");
        assert_eq!(std::fs::read(&from).unwrap(), b"newer");
    }

    use super::*;

    fn project() -> (tempfile::TempDir, PathBuf) {
        let d = tempfile::tempdir().unwrap();
        let root = d.path().join("projekti ä ö");
        std::fs::create_dir_all(root.join("alikansio ü")).unwrap();
        (d, root)
    }

    #[test]
    fn names_are_checked() {
        let (_d, root) = project();
        let at = |s: &str| resolve(&root, &root, s);
        assert!(matches!(at("  "), Err(OpError::Empty)));
        for bad in [
            "a:b", "a*b", "a?b", "a\"b", "a<b", "a>b", "a|b", "a\\b", "a\nb",
        ] {
            assert!(matches!(at(bad), Err(OpError::Invalid)), "{bad:?}");
        }
        for bad in [
            "a//b",
            ".",
            "a/./b",
            "alikansio ü/",
            "CON",
            "con",
            "Nul.txt",
            "aux.tar.gz",
            "COM1",
            "lpt9.log",
            "COM³",
            "ends.",
            "a /b",
            "sub/PRN ",
            "a/CON.md",
        ] {
            assert!(matches!(at(bad), Err(OpError::Invalid)), "{bad:?}");
        }
        for out in ["../x.txt", "alikansio ü/../../x", "/etc/passwd"] {
            assert!(matches!(at(out), Err(OpError::Outside)), "{out:?}");
        }
        // Look-alikes that are not device names are fine.
        for ok in [
            "COM0",
            "COM10",
            "CONSOLE",
            "console.txt",
            "NULL",
            "my.con",
            "a.b",
        ] {
            assert!(at(ok).is_ok(), "{ok:?}");
        }
        assert_eq!(at(" näytä me.txt ").unwrap(), root.join("näytä me.txt"));
    }

    #[test]
    fn a_name_is_beside_the_item_a_path_is_from_the_root() {
        let (_d, root) = project();
        let sub = root.join("alikansio ü");
        assert_eq!(resolve(&root, &sub, "x.txt").unwrap(), sub.join("x.txt"));
        assert_eq!(
            resolve(&root, &sub, "alikansio ü/x.txt").unwrap(),
            sub.join("x.txt")
        );
        // The folder must exist: nothing is made on the way.
        assert!(matches!(
            resolve(&root, &sub, "uusi/x.txt"),
            Err(OpError::Io(_))
        ));
        assert!(!root.join("uusi").exists());
    }

    #[cfg(unix)]
    #[test]
    fn a_link_out_of_the_folder_is_outside() {
        let (d, root) = project();
        let elsewhere = d.path().join("muualla");
        std::fs::create_dir(&elsewhere).unwrap();
        std::os::unix::fs::symlink(&elsewhere, root.join("linkki")).unwrap();
        assert!(matches!(
            resolve(&root, &root, "linkki/x.txt"),
            Err(OpError::Outside)
        ));
    }

    #[test]
    fn create_never_replaces() {
        let (_d, root) = project();
        let f = root.join("uusi tiedosto.txt");
        create_file(&f).unwrap();
        std::fs::write(&f, "mine").unwrap();
        assert!(matches!(create_file(&f), Err(OpError::Exists)));
        assert!(matches!(create_dir(&f), Err(OpError::Exists)));
        assert!(matches!(
            create_dir(&root.join("alikansio ü")),
            Err(OpError::Exists)
        ));
        assert_eq!(std::fs::read(&f).unwrap(), b"mine");
    }

    #[test]
    fn rename_and_move_keep_the_bytes_and_refuse_to_replace() {
        let (_d, root) = project();
        let a = root.join("a b.txt");
        let bytes = b"\xEF\xBB\xBFa\r\nb\xE4\r\n";
        std::fs::write(&a, bytes).unwrap();
        let taken = root.join("alikansio ü").join("a b.txt");
        std::fs::write(&taken, "theirs").unwrap();
        assert!(matches!(rename(&a, &taken), Err(OpError::Exists)));
        assert_eq!(std::fs::read(&a).unwrap(), bytes);
        assert_eq!(std::fs::read(&taken).unwrap(), b"theirs");
        let moved = root.join("alikansio ü").join("c.txt");
        rename(&a, &moved).unwrap();
        assert!(!a.exists());
        assert_eq!(std::fs::read(&moved).unwrap(), bytes);
        rename(&moved, &moved).unwrap();
    }

    #[test]
    fn a_folder_does_not_move_into_itself() {
        let (_d, root) = project();
        let sub = root.join("alikansio ü");
        std::fs::create_dir(sub.join("in")).unwrap();
        assert!(matches!(
            rename(&sub, &sub.join("in").join("sub")),
            Err(OpError::Outside)
        ));
        assert!(sub.join("in").is_dir());
    }

    #[test]
    fn a_change_of_case_is_a_rename_where_the_file_system_ignores_case() {
        let (_d, root) = project();
        let (a, b) = (root.join("readme.md"), root.join("README.md"));
        std::fs::write(&a, "x").unwrap();
        rename(&a, &b).unwrap();
        let names: Vec<String> = std::fs::read_dir(&root)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert!(names.contains(&"README.md".to_owned()), "{names:?}");
        assert!(!names.contains(&"readme.md".to_owned()), "{names:?}");
        assert!(names.iter().all(|n| !n.starts_with(".text3-rename")));
        assert_eq!(std::fs::read(&b).unwrap(), b"x");
    }

    #[test]
    fn items_are_counted_up_to_a_cap() {
        let (_d, root) = project();
        for i in 0..5 {
            std::fs::write(root.join(format!("f{i}")), "").unwrap();
        }
        std::fs::write(root.join("alikansio ü/g"), "").unwrap();
        assert_eq!(count_items(&root, 100), 7);
        assert_eq!(count_items(&root, 3), 3);
        assert_eq!(count_items(&root.join("puuttuu"), 3), 0);
    }

    #[test]
    fn paths_follow_a_renamed_folder() {
        let (old, new) = (Path::new("/p/a b"), Path::new("/p/ä"));
        assert_eq!(
            retarget(Path::new("/p/a b/x/y.txt"), old, new),
            Some(PathBuf::from("/p/ä/x/y.txt"))
        );
        assert_eq!(retarget(Path::new("/p/a b"), old, new), Some(new.into()));
        assert_eq!(retarget(Path::new("/p/a bc/y.txt"), old, new), None);
        assert_eq!(retarget(Path::new("/q/a b"), old, new), None);
    }
}
