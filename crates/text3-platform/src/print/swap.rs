//! The steps that swap a finished Export as PDF in for its target on
//! Windows (#613, #618), apart from the calls that do them, so that every
//! failure can be tested on any system with a fake ([`Ops`]).
//!
//! The partial file is hidden while it is written. Before the swap it is
//! flushed and shown again, and both are checked: a step that fails
//! leaves the target as it was. A new target is moved in without ever
//! replacing a file that appeared meanwhile. After the swap the PDF is
//! shown if it ended up hidden while the target was not.

use std::io;
use std::path::Path;

/// `ERROR_UNABLE_TO_REMOVE_REPLACED`: `ReplaceFileW` could not remove the
/// target (another program holds it); both files keep their names, the
/// target is unchanged. Returned as is: the caller keeps the PDF beside
/// the target (`in_use`).
pub(super) const UNABLE_TO_REMOVE_REPLACED: i32 = 1175;

/// `ERROR_UNABLE_TO_MOVE_REPLACEMENT`: `ReplaceFileW` removed the target
/// but could not move the new file in; the new file keeps its own name.
pub(super) const UNABLE_TO_MOVE_REPLACEMENT: i32 = 1176;

/// `ERROR_UNABLE_TO_MOVE_REPLACEMENT_2`: the new file could not be moved
/// in; it is still under its own name, and the target is no longer under
/// its name (moved aside). Handled as 1176: the new file is moved in,
/// exclusively, so whatever has the name by then is never replaced.
pub(super) const UNABLE_TO_MOVE_REPLACEMENT_2: i32 = 1177;

/// The file-system calls the swap needs.
pub(super) trait Ops {
    /// Flushes the file at `path` to disk.
    fn sync(&self, path: &Path) -> io::Result<()>;
    /// Whether the file at `path` is hidden; `None` when it is not there.
    fn hidden(&self, path: &Path) -> Option<bool>;
    /// Hides or shows the file at `path`, keeping its other attributes.
    fn set_hidden(&self, path: &Path, hidden: bool) -> io::Result<()>;
    /// Replaces the existing `target` with `partial` (`ReplaceFileW`).
    fn replace(&self, partial: &Path, target: &Path) -> io::Result<()>;
    /// Moves `partial` to `target`, failing when `target` exists
    /// (`MoveFileExW` without `MOVEFILE_REPLACE_EXISTING`).
    fn move_new(&self, partial: &Path, target: &Path) -> io::Result<()>;
}

/// Swaps the finished `partial` in for `target`. A target that did not
/// exist when the export was planned (`existed` false), or is gone now,
/// is moved in exclusively and never replaces a file that appeared
/// meanwhile. On failure the target is as it was (or, after
/// `ReplaceFileW`'s 1176/1177 and a failed move, gone) and `partial`
/// stays for the caller.
pub(super) fn swap(ops: &impl Ops, partial: &Path, target: &Path, existed: bool) -> io::Result<()> {
    ops.sync(partial)?;
    // Shown before it can take the target's place (#618: checked, so a
    // PDF never ends up hidden under the chosen name unnoticed).
    ops.set_hidden(partial, false)?;
    let was_hidden = if existed { ops.hidden(target) } else { None };
    match was_hidden {
        None => ops.move_new(partial, target)?,
        Some(_) => match ops.replace(partial, target) {
            Ok(()) => {}
            Err(e)
                if matches!(
                    e.raw_os_error(),
                    Some(UNABLE_TO_MOVE_REPLACEMENT | UNABLE_TO_MOVE_REPLACEMENT_2)
                ) =>
            {
                ops.move_new(partial, target)?;
            }
            // Windows could not remove the target (held): it is unchanged
            // and the new file keeps its own name; the caller keeps it
            // beside the target.
            Err(e) if e.raw_os_error() == Some(UNABLE_TO_REMOVE_REPLACED) => return Err(e),
            // Anything else: the target is unchanged.
            Err(e) => return Err(e),
        },
    }
    // The PDF is in place and complete. Should it have come out hidden
    // where the target was not (a new file, or attributes carried over),
    // it is shown; a failure here does not undo a finished export.
    if was_hidden != Some(true) && ops.hidden(target) == Some(true) {
        let _ = ops.set_hidden(target, false);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::path::PathBuf;

    /// Files as name → (contents, hidden); each call can be made to fail.
    #[derive(Default)]
    struct Fake {
        files: RefCell<HashMap<PathBuf, (&'static str, bool)>>,
        fail: RefCell<Vec<(&'static str, i32)>>,
        /// `replace` carries the target's hidden attribute over (as
        /// ReplaceFileW may), or the partial's.
        replace_keeps_partial_attrs: bool,
        /// `set_hidden` on the target fails after the swap.
        stuck_hidden: bool,
    }

    impl Fake {
        fn with(files: &[(&str, &'static str, bool)]) -> Self {
            let f = Self::default();
            for (name, data, hidden) in files {
                f.files
                    .borrow_mut()
                    .insert(PathBuf::from(name), (*data, *hidden));
            }
            f
        }
        fn failing(self, call: &'static str, code: i32) -> Self {
            self.fail.borrow_mut().push((call, code));
            self
        }
        fn check(&self, call: &str) -> io::Result<()> {
            let mut fail = self.fail.borrow_mut();
            if let Some(i) = fail.iter().position(|(c, _)| *c == call) {
                let (_, code) = fail.remove(i);
                return Err(io::Error::from_raw_os_error(code));
            }
            Ok(())
        }
        fn get(&self, name: &str) -> Option<(&'static str, bool)> {
            self.files.borrow().get(Path::new(name)).copied()
        }
    }

    impl Ops for Fake {
        fn sync(&self, path: &Path) -> io::Result<()> {
            self.check("sync")?;
            self.files
                .borrow()
                .get(path)
                .map(|_| ())
                .ok_or_else(|| io::Error::from(io::ErrorKind::NotFound))
        }
        fn hidden(&self, path: &Path) -> Option<bool> {
            self.files.borrow().get(path).map(|f| f.1)
        }
        fn set_hidden(&self, path: &Path, hidden: bool) -> io::Result<()> {
            self.check("set_hidden")?;
            if !hidden && self.stuck_hidden && path == Path::new("t.pdf") {
                return Err(io::Error::from_raw_os_error(5));
            }
            let mut files = self.files.borrow_mut();
            let f = files
                .get_mut(path)
                .ok_or_else(|| io::Error::from(io::ErrorKind::NotFound))?;
            f.1 = hidden;
            Ok(())
        }
        fn replace(&self, partial: &Path, target: &Path) -> io::Result<()> {
            let mut files = self.files.borrow_mut();
            if let Err(e) = self.check("replace") {
                if matches!(
                    e.raw_os_error(),
                    Some(UNABLE_TO_MOVE_REPLACEMENT | UNABLE_TO_MOVE_REPLACEMENT_2)
                ) {
                    files.remove(target);
                }
                return Err(e);
            }
            let new = files.remove(partial).expect("the partial file");
            let old = files.insert(target.to_owned(), new).expect("a target");
            if !self.replace_keeps_partial_attrs {
                files.get_mut(target).expect("in place").1 = old.1;
            }
            Ok(())
        }
        fn move_new(&self, partial: &Path, target: &Path) -> io::Result<()> {
            self.check("move_new")?;
            let mut files = self.files.borrow_mut();
            if files.contains_key(target) {
                return Err(io::Error::from(io::ErrorKind::AlreadyExists));
            }
            let new = files.remove(partial).expect("the partial file");
            files.insert(target.to_owned(), new);
            Ok(())
        }
    }

    const P: &str = ".t.pdf.partial";
    const T: &str = "t.pdf";

    /// The swap of `P` for `T`, which existed when planned when the fake
    /// has it.
    fn run(f: &Fake) -> io::Result<()> {
        let existed = f.get(T).is_some();
        swap(f, Path::new(P), Path::new(T), existed)
    }

    #[test]
    fn a_new_target_is_moved_in_shown() {
        let f = Fake::with(&[(P, "new", true)]);
        run(&f).unwrap();
        assert_eq!(f.get(T), Some(("new", false)));
        assert_eq!(f.get(P), None);
    }

    #[test]
    fn an_existing_target_is_replaced_keeping_its_hidden_state() {
        let f = Fake::with(&[(P, "new", true), (T, "old", false)]);
        run(&f).unwrap();
        assert_eq!(f.get(T), Some(("new", false)));
        // A target the user had hidden stays hidden.
        let f = Fake::with(&[(P, "new", true), (T, "old", true)]);
        run(&f).unwrap();
        assert_eq!(f.get(T), Some(("new", true)));
    }

    /// #618: the partial file cannot be shown (SetFileAttributesW fails):
    /// nothing is swapped, the target is untouched.
    #[test]
    fn a_partial_that_cannot_be_shown_replaces_nothing() {
        for target in [None, Some(("old", false))] {
            let mut files = vec![(P, "new", true)];
            if let Some((d, h)) = target {
                files.push((T, d, h));
            }
            let f = Fake::with(&files).failing("set_hidden", 5);
            assert_eq!(run(&f).unwrap_err().raw_os_error(), Some(5));
            assert_eq!(f.get(T), target);
            assert_eq!(f.get(P), Some(("new", true)), "kept for the caller");
        }
    }

    /// #618: a PDF that came out hidden after the swap is shown again; if
    /// that fails, the finished export still counts.
    #[test]
    fn a_pdf_hidden_after_the_swap_is_shown() {
        // The partial is shown before the swap; `Rehide` hides it again
        // behind the swap's back, standing for attributes that Windows
        // carried over.
        let mut f = Fake::with(&[(P, "new", true), (T, "old", false)]);
        f.replace_keeps_partial_attrs = true;
        struct Rehide<'a>(&'a Fake);
        impl Ops for Rehide<'_> {
            fn sync(&self, p: &Path) -> io::Result<()> {
                self.0.sync(p)
            }
            fn hidden(&self, p: &Path) -> Option<bool> {
                self.0.hidden(p)
            }
            fn set_hidden(&self, p: &Path, h: bool) -> io::Result<()> {
                self.0.set_hidden(p, h)
            }
            fn replace(&self, p: &Path, t: &Path) -> io::Result<()> {
                self.0.files.borrow_mut().get_mut(p).expect("partial").1 = true;
                self.0.replace(p, t)
            }
            fn move_new(&self, p: &Path, t: &Path) -> io::Result<()> {
                self.0.files.borrow_mut().get_mut(p).expect("partial").1 = true;
                self.0.move_new(p, t)
            }
        }
        swap(&Rehide(&f), Path::new(P), Path::new(T), true).unwrap();
        assert_eq!(f.get(T), Some(("new", false)));

        let mut f = Fake::with(&[(P, "new", true)]);
        f.stuck_hidden = true;
        swap(&Rehide(&f), Path::new(P), Path::new(T), false).expect("still exported");
        assert_eq!(f.get(T), Some(("new", true)));
    }

    /// A failed flush (a full disk) or replace leaves the target as it was.
    #[test]
    fn a_failed_flush_or_replace_leaves_the_target() {
        let f = Fake::with(&[(P, "new", true), (T, "old", false)]).failing("sync", 112);
        assert_eq!(run(&f).unwrap_err().raw_os_error(), Some(112));
        assert_eq!(f.get(T), Some(("old", false)));
        assert_eq!(f.get(P), Some(("new", true)));

        let f = Fake::with(&[(P, "new", true), (T, "old", false)]).failing("replace", 32);
        assert_eq!(run(&f).unwrap_err().raw_os_error(), Some(32));
        assert_eq!(f.get(T), Some(("old", false)));
        assert_eq!(f.get(P), Some(("new", false)));
    }

    /// ReplaceFileW 1176 (the target removed, the new file not moved in):
    /// the new file is moved in; if that fails too, it is still there.
    #[test]
    fn replace_1176_moves_the_new_file_in() {
        let f = Fake::with(&[(P, "new", true), (T, "old", false)])
            .failing("replace", UNABLE_TO_MOVE_REPLACEMENT);
        run(&f).unwrap();
        assert_eq!(f.get(T), Some(("new", false)));

        let f = Fake::with(&[(P, "new", true), (T, "old", false)])
            .failing("replace", UNABLE_TO_MOVE_REPLACEMENT)
            .failing("move_new", 5);
        assert_eq!(run(&f).unwrap_err().raw_os_error(), Some(5));
        assert_eq!(f.get(T), None);
        assert_eq!(f.get(P), Some(("new", false)), "the only copy stays");
    }

    /// #618: a file that appears at a new target's name between the check
    /// and the move is never replaced.
    #[test]
    fn a_file_that_appeared_is_not_replaced() {
        struct Appear<'a>(&'a Fake);
        impl Ops for Appear<'_> {
            fn sync(&self, p: &Path) -> io::Result<()> {
                self.0.sync(p)
            }
            fn hidden(&self, p: &Path) -> Option<bool> {
                self.0.hidden(p)
            }
            fn set_hidden(&self, p: &Path, h: bool) -> io::Result<()> {
                self.0.set_hidden(p, h)
            }
            fn replace(&self, p: &Path, t: &Path) -> io::Result<()> {
                self.0.replace(p, t)
            }
            fn move_new(&self, p: &Path, t: &Path) -> io::Result<()> {
                self.0
                    .files
                    .borrow_mut()
                    .insert(t.to_owned(), ("theirs", false));
                self.0.move_new(p, t)
            }
        }
        let f = Fake::with(&[(P, "new", true)]);
        let e = swap(&Appear(&f), Path::new(P), Path::new(T), false).unwrap_err();
        assert_eq!(e.kind(), io::ErrorKind::AlreadyExists);
        assert_eq!(f.get(T), Some(("theirs", false)));
        assert_eq!(f.get(P), Some(("new", false)));
    }

    /// #618 on Windows itself: a hidden partial file comes out shown as a
    /// new PDF and over an existing one; a file that appeared at a new
    /// PDF's name is never replaced.
    #[cfg(windows)]
    #[test]
    fn windows_swaps_show_the_pdf_and_never_replace_a_new_file() {
        use std::os::windows::fs::OpenOptionsExt;
        let dir = std::env::temp_dir().join(format!("text3-swap-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let hidden_partial = |data: &[u8]| {
            let p = dir.join(".notes.pdf.partial");
            let mut o = std::fs::OpenOptions::new();
            o.write(true).create_new(true).attributes(0x2);
            std::io::Write::write_all(&mut o.open(&p).unwrap(), data).unwrap();
            p
        };
        let target = dir.join("notes.pdf");
        let ops = super::super::win::WinOps;
        let p = hidden_partial(b"new");
        assert_eq!(ops.hidden(&p), Some(true));
        super::super::win::replace_file(&p, &target, false).unwrap();
        assert_eq!(std::fs::read(&target).unwrap(), b"new");
        assert_eq!(ops.hidden(&target), Some(false));

        let p = hidden_partial(b"newer");
        super::super::win::replace_file(&p, &target, true).unwrap();
        assert_eq!(std::fs::read(&target).unwrap(), b"newer");
        assert_eq!(ops.hidden(&target), Some(false));

        let p = hidden_partial(b"newest");
        let e = super::super::win::replace_file(&p, &target, false).unwrap_err();
        assert_eq!(e.kind(), io::ErrorKind::AlreadyExists);
        assert_eq!(std::fs::read(&target).unwrap(), b"newer");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// #618: a file that appeared at a new target's name before the swap
    /// looks is never replaced: the plan said new, so there is no
    /// `ReplaceFileW`, only the exclusive move.
    #[test]
    fn a_file_there_before_the_swap_of_a_new_target_is_not_replaced() {
        let f = Fake::with(&[(P, "new", true), (T, "theirs", false)]);
        let e = swap(&f, Path::new(P), Path::new(T), false).unwrap_err();
        assert_eq!(e.kind(), io::ErrorKind::AlreadyExists);
        assert_eq!(f.get(T), Some(("theirs", false)));
        assert_eq!(f.get(P), Some(("new", false)));
    }

    /// ReplaceFileW 1177 is handled as 1176 (the new file moved in); 1175
    /// leaves the target unchanged and is returned for the caller.
    #[test]
    fn replace_1177_moves_in_and_1175_leaves_the_target() {
        let f = Fake::with(&[(P, "new", true), (T, "old", false)])
            .failing("replace", UNABLE_TO_MOVE_REPLACEMENT_2);
        run(&f).unwrap();
        assert_eq!(f.get(T), Some(("new", false)));

        let f = Fake::with(&[(P, "new", true), (T, "old", false)])
            .failing("replace", UNABLE_TO_REMOVE_REPLACED);
        let e = run(&f).unwrap_err();
        assert_eq!(e.raw_os_error(), Some(UNABLE_TO_REMOVE_REPLACED));
        assert_eq!(f.get(T), Some(("old", false)));
        assert_eq!(f.get(P), Some(("new", false)));
    }
}
