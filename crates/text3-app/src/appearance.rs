//! The desktop's appearance of the last session (#1239), so the first
//! frame is drawn right before the Linux settings portal has answered.
//! State, not a setting: a small file beside the session.

use std::io::{self, Read as _};
use std::path::Path;

use text3_platform::appearance::Appearance;

/// The two lines the file can hold are shorter than this.
const MAX_BYTES: u64 = 64;

/// The kept values; none from a missing, broken or hostile file.
pub fn load(path: &Path) -> Appearance {
    // A FIFO or device of that name must not be opened.
    if !std::fs::metadata(path).is_ok_and(|m| m.is_file()) {
        return Appearance::default();
    }
    let mut text = String::new();
    let read =
        std::fs::File::open(path).and_then(|f| f.take(MAX_BYTES + 1).read_to_string(&mut text));
    match read {
        Ok(n) if n as u64 <= MAX_BYTES => decode(&text).unwrap_or_default(),
        _ => Appearance::default(),
    }
}

fn decode(text: &str) -> Option<Appearance> {
    let mut out = Appearance::default();
    for line in text.lines() {
        match line {
            "color-scheme=dark" => out.dark = Some(true),
            "color-scheme=light" => out.dark = Some(false),
            "contrast=high" => out.high_contrast = true,
            _ => return None,
        }
    }
    Some(out)
}

/// Replace the kept values.
///
/// # Errors
///
/// Fails when the folder or the file cannot be written.
pub fn save(path: &Path, values: Appearance) -> io::Result<()> {
    let mut text = String::new();
    match values.dark {
        Some(true) => text.push_str("color-scheme=dark\n"),
        Some(false) => text.push_str("color-scheme=light\n"),
        None => {}
    }
    if values.high_contrast {
        text.push_str("contrast=high\n");
    }
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    text3_io::write_atomic(path, text.as_bytes(), None).map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_come_back_and_none_replaces_them() {
        let d = tempfile::tempdir().unwrap();
        let path = d.path().join("state/appearance");
        assert_eq!(load(&path), Appearance::default(), "no file yet");
        for dark in [None, Some(true), Some(false)] {
            for high_contrast in [false, true] {
                let values = Appearance {
                    dark,
                    high_contrast,
                };
                save(&path, values).unwrap();
                assert_eq!(load(&path), values);
            }
        }
    }

    #[test]
    fn a_broken_or_hostile_file_means_no_values() {
        let d = tempfile::tempdir().unwrap();
        let path = d.path().join("appearance");
        for bytes in [
            &b"color-scheme=dark\nsomething else\n"[..],
            b"color-scheme=dark\ncontrast=hi",
            b"\xff\xfe\x00",
            &b"contrast=high\n".repeat(100),
        ] {
            std::fs::write(&path, bytes).unwrap();
            assert_eq!(load(&path), Appearance::default(), "{bytes:?}");
        }
        assert_eq!(load(d.path()), Appearance::default(), "a folder");
        #[cfg(unix)]
        {
            std::fs::remove_file(&path).unwrap();
            std::os::unix::fs::symlink("/dev/zero", &path).unwrap();
            assert_eq!(load(&path), Appearance::default(), "a device");
        }
    }
}
