//! Regression tests for #1080: a FIFO or a device file must not hang or
//! exhaust memory when Text³ loads it.

#![allow(clippy::unwrap_used)]
#![cfg(unix)]

mod special_file_tests {
    use std::path::Path;
    use std::sync::mpsc;
    use std::time::Duration;

    use text3_io::{TextEncoding, load_as, load_into, load_with_bytes, read_file};

    /// Each entry point that reads a file, reduced to "was it refused".
    /// The fn-pointer type is `Send`, so a worker thread can run it.
    type Refuses = fn(&Path) -> bool;

    const ENTRY_POINTS: [(&str, Refuses); 4] = [
        ("load_into", |p| load_into(p, &mut |_| {}).is_err()),
        ("load_as", |p| load_as(p, TextEncoding::Utf8).is_err()),
        ("load_with_bytes", |p| load_with_bytes(p).is_err()),
        ("read_file", |p| read_file(p).is_err()),
    ];

    /// Runs `refuses` on `path` on a worker thread and checks that it
    /// returns a refusal within 5 s. On unfixed code the open of a FIFO
    /// blocks until a writer appears, so the wait has a timeout.
    fn assert_refused_promptly(name: &str, refuses: Refuses, path: &Path) {
        let (tx, rx) = mpsc::channel();
        let p = path.to_owned();
        std::thread::spawn(move || {
            let _ = tx.send(refuses(&p));
        });
        match rx.recv_timeout(Duration::from_secs(5)) {
            Ok(true) => {}
            Ok(false) => panic!("{name} on {} succeeded; expected a refusal", path.display()),
            Err(_) => panic!("{name} on {} did not return within 5 s", path.display()),
        }
    }

    /// A FIFO and a symlink to a character device are refused promptly by
    /// every entry point that reads a file (#1080). The device is
    /// `/dev/null`, not `/dev/zero`: on unfixed code `/dev/zero` would be
    /// read until memory runs out.
    #[test]
    fn fifo_and_device_symlink_are_refused_without_blocking() {
        let dir = tempfile::tempdir().unwrap();
        let fifo = dir.path().join("pipe");
        let made = std::process::Command::new("/usr/bin/mkfifo")
            .arg(&fifo)
            .status()
            .unwrap();
        assert!(made.success(), "mkfifo failed");
        let link = dir.path().join("null-link");
        std::os::unix::fs::symlink("/dev/null", &link).unwrap();

        for path in [fifo, link] {
            for (name, refuses) in ENTRY_POINTS {
                assert_refused_promptly(name, refuses, &path);
            }
        }
    }
}
