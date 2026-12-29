//! Regression tests for #1080: a FIFO or a device file must not hang or
//! exhaust memory when Text³ loads it.

#![allow(clippy::unwrap_used)]
#![cfg(unix)]

mod special_file_tests {
    use std::sync::mpsc;
    use std::time::Duration;

    use text3_io::load_into;

    /// A FIFO and a symlink to a character device are refused by
    /// `load_into` promptly (#1080). The device is `/dev/null`, not
    /// `/dev/zero`: on unfixed code `/dev/zero` would be read until memory
    /// runs out. On unfixed code the open of a FIFO blocks until a writer
    /// appears, so the load never returns and the wait has a timeout.
    #[test]
    fn fifo_and_device_symlink_are_refused_without_blocking() {
        let dir = tempfile::tempdir().unwrap();
        let fifo = dir.path().join("pipe");
        let made = std::process::Command::new("mkfifo")
            .arg(&fifo)
            .status()
            .unwrap();
        assert!(made.success(), "mkfifo failed");
        let link = dir.path().join("null-link");
        std::os::unix::fs::symlink("/dev/null", &link).unwrap();

        for path in [fifo, link] {
            let (tx, rx) = mpsc::channel();
            let p = path.clone();
            std::thread::spawn(move || {
                let refused = load_into(&p, &mut |_| {}).is_err();
                let _ = tx.send(refused);
            });
            match rx.recv_timeout(Duration::from_secs(5)) {
                Ok(true) => {}
                Ok(false) => panic!("loading {} succeeded; expected a refusal", path.display()),
                Err(_) => panic!("loading {} did not return within 5 s", path.display()),
            }
        }
    }
}
