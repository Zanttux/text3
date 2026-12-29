//! #1086: saving over a settings file this version cannot read keeps a copy.
//!
//! Uses only the public `Settings` API, so it runs against the unfixed save
//! too (where it fails) and needs no change to `settings.rs` to compile.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::fs;

use text3_app::settings::Settings;

#[test]
fn saving_over_an_unreadable_settings_file_keeps_a_backup() {
    let d = tempfile::tempdir().unwrap();
    let dir = d.path();
    let file = dir.join("settings");
    let s = Settings {
        font_size: 18.0,
        ..Settings::default()
    };
    s.save(dir).unwrap();
    s.save(dir).unwrap();
    assert!(
        !dir.join("settings.1.bak").exists(),
        "readable file: no copy"
    );
    fs::write(&file, "text3-settings 1\nfoo=bar\nfont_size=zz\n").unwrap();
    s.save(dir).unwrap();
    assert!(
        !dir.join("settings.1.bak").exists(),
        "unknown lines: no copy"
    );
    // Not UTF-8, then a header from a newer version: each is copied first.
    for (n, bytes) in [
        (1, b"text3-settings 1\nfont_size=\xff\n".to_vec()),
        (2, b"text3-settings 2\nfont_size=14\n".to_vec()),
    ] {
        fs::write(&file, &bytes).unwrap();
        s.save(dir).unwrap();
        let bak = dir.join(format!("settings.{n}.bak"));
        assert!(bak.is_file(), "unreadable settings: no copy made");
        assert_eq!(
            fs::read(&bak).unwrap(),
            bytes,
            "unreadable settings: copy differs"
        );
    }
    assert_eq!(
        fs::read(dir.join("settings.1.bak")).unwrap(),
        b"text3-settings 1\nfont_size=\xff\n".to_vec(),
        "earlier backup not replaced"
    );
    fs::write(&file, "").unwrap();
    s.save(dir).unwrap();
    assert!(!dir.join("settings.3.bak").exists(), "empty file: no copy");
    assert_eq!(Settings::load(dir), s, "saved settings load back");
    fs::write(&file, "\u{feff}text3-settings 1\nfont_size=14\n").unwrap();
    assert_eq!(
        Settings::load(dir).font_size,
        14.0,
        "byte-order mark ignored"
    );
}
