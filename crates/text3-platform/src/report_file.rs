//! A diagnostic report file Text³ writes into the temporary folder
//! (#354), such as the Windows title bar report: created afresh at its
//! fixed name and never through a link, so whatever a link there points
//! to (a user's file) is never overwritten or appended to.

use std::fs::{File, OpenOptions};
use std::io;
use std::path::Path;

/// Windows `FILE_FLAG_OPEN_REPARSE_POINT`: open a symbolic link or
/// junction itself, not what it points to (with `create_new`, a link
/// already there makes the open fail).
#[cfg(windows)]
const OPEN_REPARSE_POINT: u32 = 0x0020_0000;

/// Create the report file `path` for writing, empty. Whatever is at
/// `path` first (an old report, a symbolic link, a hard link to another
/// file) is removed as a name, never followed; the file is then created
/// only if nothing has taken its place meanwhile (`create_new`, which
/// does not follow a link either), else this fails and no report is
/// written. Write through the returned handle only: opening `path`
/// again would follow a link put there later.
pub(crate) fn create_report(path: &Path) -> io::Result<File> {
    match std::fs::remove_file(path) {
        Ok(()) => {}
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => return Err(e),
    }
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(windows)]
    std::os::windows::fs::OpenOptionsExt::custom_flags(&mut options, OPEN_REPARSE_POINT);
    options.open(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write as _;
    use std::path::PathBuf;

    /// A new empty folder for one test.
    fn folder(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("text3-report-file-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn report(path: &Path, text: &str) -> io::Result<()> {
        create_report(path)?.write_all(text.as_bytes())
    }

    /// An old report is replaced, not appended to.
    #[test]
    fn old_report_is_replaced() {
        let dir = folder("old");
        let path = dir.join("report.txt");
        report(&path, "first, longer report").unwrap();
        report(&path, "second").unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "second");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// #354: a hard link at the report's name to another file leaves that
    /// file as it was.
    #[test]
    fn hard_link_target_is_kept() {
        let dir = folder("hard");
        let path = dir.join("report.txt");
        let user = dir.join("notes.txt");
        std::fs::write(&user, b"user's notes\r\n").unwrap();
        std::fs::hard_link(&user, &path).unwrap();
        report(&path, "report").unwrap();
        assert_eq!(std::fs::read(&user).unwrap(), b"user's notes\r\n");
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "report");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// #354: a symbolic link at the report's name to another file leaves
    /// that file as it was, and a dangling one creates nothing at its
    /// target; the report is a plain file in the link's place.
    #[test]
    fn symlink_is_not_followed() {
        let dir = folder("sym");
        let path = dir.join("report.txt");
        let user = dir.join("notes.txt");
        let missing = dir.join("missing.txt");
        std::fs::write(&user, b"user's notes\n").unwrap();
        #[cfg(unix)]
        let link = |to: &Path| std::os::unix::fs::symlink(to, &path);
        // Creating a symbolic link needs Developer Mode or an
        // administrator on Windows; without it the test has nothing to do.
        #[cfg(windows)]
        let link = |to: &Path| std::os::windows::fs::symlink_file(to, &path);
        let linked = link(&user);
        #[cfg(unix)]
        linked.unwrap();
        #[cfg(windows)]
        if linked.is_err() {
            std::fs::remove_dir_all(&dir).unwrap();
            return;
        }
        report(&path, "report").unwrap();
        assert_eq!(std::fs::read(&user).unwrap(), b"user's notes\n");
        assert!(!std::fs::symlink_metadata(&path).unwrap().is_symlink());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "report");

        std::fs::remove_file(&path).unwrap();
        link(&missing).unwrap();
        report(&path, "report").unwrap();
        assert!(!missing.exists(), "nothing created at a dangling target");
        assert!(!std::fs::symlink_metadata(&path).unwrap().is_symlink());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
