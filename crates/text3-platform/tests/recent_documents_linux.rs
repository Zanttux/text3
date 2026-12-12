//! The Linux recent-documents worker end to end (#754): files handed to
//! `note_recent_documents` are in `$XDG_DATA_HOME/recently-used.xbel` when
//! `finish_recent_documents` returns, a second call with nothing pending
//! returns at once, and no temporary list is left. Its own test binary,
//! so setting the environment cannot race another test.
#![cfg(target_os = "linux")]
#![allow(clippy::unwrap_used)]

use std::time::{Duration, Instant};

#[test]
fn noted_files_are_in_the_list_when_finish_returns() {
    let d = tempfile::tempdir().unwrap();
    let data = d.path().join("data");
    let config = d.path().join("config");
    std::fs::create_dir_all(&config).unwrap();
    // SAFETY: the only test in this binary, and no other thread of it
    // reads the environment yet (the worker starts with the first
    // `note` below). GSETTINGS_BACKEND=memory gives `gsettings` its
    // defaults (File History on), whatever this machine's setting is.
    #[allow(unsafe_code)]
    unsafe {
        std::env::set_var("XDG_DATA_HOME", &data);
        std::env::set_var("XDG_CONFIG_HOME", &config);
        std::env::set_var("GSETTINGS_BACKEND", "memory");
    }
    let a = d.path().join("a.txt");
    let b = d.path().join("dir with space/b.md");
    text3_platform::note_recent_documents(&[&a]);
    text3_platform::note_recent_documents(&[&b]);
    text3_platform::finish_recent_documents(Duration::from_secs(10));
    let list = data.join("recently-used.xbel");
    let text = std::fs::read_to_string(&list).unwrap();
    assert!(
        text.contains(&format!("href=\"file://{}\"", a.display())),
        "{text}"
    );
    assert!(
        text.contains(&format!(
            "href=\"file://{}/dir%20with%20space/b.md\"",
            d.path().display()
        )),
        "{text}"
    );
    // The second file is the more recent one, after the first.
    assert!(text.find("a.txt").unwrap() < text.find("b.md").unwrap());
    // Nothing pending: at once.
    let t0 = Instant::now();
    text3_platform::finish_recent_documents(Duration::from_secs(10));
    assert!(t0.elapsed() < Duration::from_secs(1), "{:?}", t0.elapsed());
    // Only the list in the folder: no temporary file left.
    let names: Vec<_> = std::fs::read_dir(&data)
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    assert_eq!(names, vec![std::ffi::OsString::from("recently-used.xbel")]);
}
