//! `recently-used.xbel`, the freedesktop list of recently used files
//! (desktop bookmark spec), written directly so GTK is not loaded for it
//! (#722). GTK's file chooser and Files (Recent), and other desktops that
//! read the file, then list what Text³ opened or saved.
//!
//! The file is shared by every program of the user, so it is changed as
//! little as possible: a file already listed gets new `modified` and
//! `visited` times and Text³'s application entry (added, or its count
//! raised); a new one is added before `</xbel>`. Everything else stays
//! byte for byte. A file that does not look like GLib's output (no
//! `</xbel>`), or is over [`MAX_BYTES`], is left alone. GNOME's File
//! History switch (`org.gnome.desktop.privacy remember-recent-files`,
//! which GTK honours too) turns it off.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// A larger file is not read (GTK keeps it far smaller).
pub(crate) const MAX_BYTES: u64 = 16 << 20;

/// Name and command of Text³'s application entry, as GTK writes them
/// for the print dialog (`g_get_prgname`).
const APP: &str = "text3";
const EXEC: &str = "&apos;text3 %u&apos;";

const HEADER: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<xbel version=\"1.0\"\n      xmlns:bookmark=\"http://www.freedesktop.org/standards/desktop-bookmarks\"\n      xmlns:mime=\"http://www.freedesktop.org/standards/shared-mime-info\"\n>\n";

/// `file://` URI of an absolute `path`, escaped as GLib's
/// `g_filename_to_uri` does, so an entry GTK wrote is found again.
pub(crate) fn file_uri(path: &Path) -> Option<String> {
    use std::os::unix::ffi::OsStrExt;
    if !path.is_absolute() {
        return None;
    }
    let mut uri = String::from("file://");
    for &b in path.as_os_str().as_bytes() {
        let keep = b.is_ascii_alphanumeric() || b"-_.~!$&'()*+,=:@/".contains(&b);
        if keep {
            uri.push(b as char);
        } else {
            let _ = write!(uri, "%{b:02X}");
        }
    }
    Some(uri)
}

/// `s` escaped for an XML attribute, as `g_markup_escape_text` does.
fn attr(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            c => out.push(c),
        }
    }
    out
}

/// The MIME type of a text file by its extension; `text/plain` when
/// unknown (Text³ opens text).
pub(crate) fn mime_type(path: &Path) -> &'static str {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(str::to_ascii_lowercase)
        .unwrap_or_default();
    match ext.as_str() {
        "md" | "markdown" => "text/markdown",
        "json" => "application/json",
        "xml" => "application/xml",
        "html" | "htm" => "text/html",
        "css" => "text/css",
        "js" | "mjs" => "text/javascript",
        "ts" => "text/x-typescript",
        "csv" => "text/csv",
        "tsv" => "text/tab-separated-values",
        "yaml" | "yml" => "application/x-yaml",
        "toml" => "application/toml",
        "rs" => "text/rust",
        "py" => "text/x-python",
        "rb" => "text/x-ruby",
        "go" => "text/x-go",
        "java" => "text/x-java",
        "cs" => "text/x-csharp",
        "c" => "text/x-csrc",
        "h" => "text/x-chdr",
        "cpp" | "cc" | "cxx" => "text/x-c++src",
        "hpp" | "hh" | "hxx" => "text/x-c++hdr",
        "sh" | "bash" => "application/x-shellscript",
        "log" => "text/x-log",
        _ => "text/plain",
    }
}

/// `t` as the spec's ISO 8601 UTC time with microseconds.
pub(crate) fn timestamp(t: SystemTime) -> String {
    let d = t.duration_since(UNIX_EPOCH).unwrap_or_default();
    let secs = d.as_secs();
    let (days, rem) = (secs / 86_400, secs % 86_400);
    // Civil date from days since 1970-01-01 (Howard Hinnant's algorithm).
    let z = days as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}.{:06}Z",
        rem / 3600,
        rem / 60 % 60,
        rem % 60,
        d.subsec_micros()
    )
}

/// Replace the value of attribute `name` inside `tag` (one start tag).
fn set_attr(tag: &mut String, name: &str, value: &str) {
    let key = format!(" {name}=\"");
    if let Some(at) = tag.find(&key) {
        let start = at + key.len();
        if let Some(len) = tag[start..].find('"') {
            tag.replace_range(start..start + len, value);
        }
    }
}

/// The file's text with `files` (URI, MIME type) added or refreshed at
/// time `now`, in order. `None` when the text is not a list this code
/// understands; then the file must be left alone.
pub(crate) fn update(text: &str, files: &[(String, &str)], now: &str) -> Option<String> {
    let mut out = if text.trim().is_empty() {
        format!("{HEADER}</xbel>\n")
    } else {
        text.to_owned()
    };
    out.rfind("</xbel>")?;
    for (uri, mime) in files {
        let href = attr(uri);
        let open = format!("<bookmark href=\"{href}\"");
        match out.find(&open) {
            Some(start) => refresh(&mut out, start, now)?,
            None => {
                let end = out.rfind("</xbel>")?;
                let entry = format!(
                    "  <bookmark href=\"{href}\" added=\"{now}\" modified=\"{now}\" visited=\"{now}\">\n    <info>\n      <metadata owner=\"http://freedesktop.org\">\n        <mime:mime-type type=\"{mime}\"/>\n        <bookmark:applications>\n          <bookmark:application name=\"{APP}\" exec=\"{EXEC}\" modified=\"{now}\" count=\"1\"/>\n        </bookmark:applications>\n      </metadata>\n    </info>\n  </bookmark>\n",
                    mime = attr(mime),
                );
                out.insert_str(end, &entry);
            }
        }
    }
    Some(out)
}

/// Refresh the bookmark element starting at `start`: its times and
/// Text³'s application entry.
fn refresh(out: &mut String, start: usize, now: &str) -> Option<()> {
    let tag_end = start + out[start..].find('>')?;
    let mut tag = out[start..tag_end].to_owned();
    set_attr(&mut tag, "modified", now);
    set_attr(&mut tag, "visited", now);
    let empty = tag.ends_with('/');
    out.replace_range(start..tag_end, &tag);
    if empty {
        // `<bookmark … />`: no applications to update (and the next
        // `</bookmark>` belongs to another file).
        return Some(());
    }
    let body = start + out[start..].find('>')? + 1;
    let Some(len) = out[body..].find("</bookmark>") else {
        return Some(());
    };
    let element = &out[body..body + len];
    let app_open = format!("<bookmark:application name=\"{APP}\"");
    if let Some(at) = element.find(&app_open) {
        let at = body + at;
        let end = at + out[at..].find('>')?;
        let mut app = out[at..end].to_owned();
        set_attr(&mut app, "modified", now);
        let count = app
            .split(" count=\"")
            .nth(1)
            .and_then(|r| r.split('"').next())
            .and_then(|n| n.parse::<u64>().ok())
            .unwrap_or(0);
        set_attr(&mut app, "count", &(count + 1).to_string());
        out.replace_range(at..end, &app);
    } else if let Some(at) = element.find("</bookmark:applications>") {
        let at = body + at;
        let line = format!(
            "  <bookmark:application name=\"{APP}\" exec=\"{EXEC}\" modified=\"{now}\" count=\"1\"/>\n        "
        );
        out.insert_str(at, &line);
    }
    Some(())
}

/// Where the list is kept: `$XDG_DATA_HOME/recently-used.xbel`, else
/// `~/.local/share/recently-used.xbel`.
pub(crate) fn list_path() -> Option<PathBuf> {
    let data = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| {
            std::env::var_os("HOME")
                .map(PathBuf::from)
                .filter(|p| p.is_absolute())
                .map(|h| h.join(".local/share"))
        })?;
    Some(data.join("recently-used.xbel"))
}

/// Add or refresh `paths` in the list at `list`, at time `now`. Leaves
/// the list alone (`Ok(false)`) when it is not a plain file the user can
/// write (a link to `/dev/null` or a read-only file is a common way to
/// turn recent files off), too large, or not understood.
pub(crate) fn save(list: &Path, paths: &[PathBuf], now: SystemTime) -> std::io::Result<bool> {
    use std::io::Write as _;
    use std::os::unix::fs::OpenOptionsExt;

    let files: Vec<(String, &str)> = paths
        .iter()
        .filter_map(|p| Some((file_uri(p)?, mime_type(p))))
        .collect();
    if files.is_empty() {
        return Ok(false);
    }
    let text = match std::fs::symlink_metadata(list) {
        Ok(m) if !m.is_file() || m.permissions().readonly() || m.len() > MAX_BYTES => {
            return Ok(false);
        }
        Ok(_) => match std::fs::read_to_string(list) {
            Ok(t) => t,
            // Not UTF-8: not GLib's.
            Err(e) if e.kind() == std::io::ErrorKind::InvalidData => return Ok(false),
            Err(e) => return Err(e),
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(e),
    };
    let Some(out) = update(&text, &files, &timestamp(now)) else {
        return Ok(false);
    };
    let dir = list.parent().unwrap_or(Path::new("/"));
    std::fs::create_dir_all(dir)?;
    // Written beside it and renamed over it, as GLib does, so a reader
    // never sees half a list.
    let tmp = dir.join(format!(".recently-used.xbel.text3-{}", std::process::id()));
    let _ = std::fs::remove_file(&tmp);
    let written = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&tmp)
        .and_then(|mut f| {
            f.write_all(out.as_bytes())?;
            f.sync_all()
        })
        .and_then(|()| std::fs::rename(&tmp, list));
    if written.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    written.map(|()| true)
}

/// Whether GTK's own settings allow recent files: GNOME's
/// `org.gnome.desktop.privacy` keys, as `gsettings list-recursively`
/// prints them (File History off, or kept for 0 days, turns them off).
pub(crate) fn gnome_allows(listing: &str) -> bool {
    !listing.lines().any(|line| {
        let mut words = line.split_whitespace().skip(1);
        matches!(
            (words.next(), words.next()),
            (Some("remember-recent-files"), Some("false"))
                | (Some("recent-files-max-age"), Some("0"))
        )
    })
}

/// The same from a GTK `settings.ini` (desktops without GNOME's
/// settings): `gtk-recent-files-enabled=false` or `…-max-age=0`.
pub(crate) fn gtk_ini_allows(ini: &str) -> bool {
    !ini.lines().any(|line| {
        let Some((key, value)) = line.split_once('=') else {
            return false;
        };
        matches!(
            (key.trim(), value.trim()),
            ("gtk-recent-files-enabled", "false" | "0") | ("gtk-recent-files-max-age", "0")
        )
    })
}

/// Add `paths` to the user's list, unless GTK's settings turn recent
/// files off. Runs on the helper thread of `recent_documents`.
pub(crate) fn note(paths: Vec<PathBuf>) {
    if !allowed() {
        return;
    }
    if let Some(list) = list_path() {
        let _ = save(&list, &paths, SystemTime::now());
    }
}

/// Whether the user's GTK settings allow recent files: `settings.ini`
/// of GTK 3 and 4, then GNOME's privacy settings through `gsettings`
/// (started by its full path; absent on many desktops, which then
/// allow them, as GTK does).
fn allowed() -> bool {
    let config = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| {
            std::env::var_os("HOME")
                .map(PathBuf::from)
                .filter(|p| p.is_absolute())
                .map(|h| h.join(".config"))
        });
    for gtk in ["gtk-3.0", "gtk-4.0"] {
        let Some(ini) = config.as_ref().map(|c| c.join(gtk).join("settings.ini")) else {
            continue;
        };
        let small = std::fs::metadata(&ini).is_ok_and(|m| m.len() <= 64 << 10);
        if small
            && let Ok(text) = std::fs::read_to_string(&ini)
            && !gtk_ini_allows(&text)
        {
            return false;
        }
    }
    let gsettings = [
        "/usr/bin/gsettings",
        "/bin/gsettings",
        "/run/current-system/sw/bin/gsettings",
    ]
    .into_iter()
    .map(Path::new)
    .find(|p| p.is_file());
    let Some(gsettings) = gsettings else {
        return true;
    };
    match std::process::Command::new(gsettings)
        .args(["list-recursively", "org.gnome.desktop.privacy"])
        .stdin(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .output()
    {
        Ok(out) if out.status.success() => gnome_allows(&String::from_utf8_lossy(&out.stdout)),
        _ => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    /// A list as GLib writes it, with another program's entry.
    const GTK: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<xbel version=\"1.0\"\n      xmlns:bookmark=\"http://www.freedesktop.org/standards/desktop-bookmarks\"\n      xmlns:mime=\"http://www.freedesktop.org/standards/shared-mime-info\"\n>\n  <bookmark href=\"file:///home/u/a%20b&amp;c.txt\" added=\"2026-12-05T22:46:49.796290Z\" modified=\"2026-12-05T23:05:49.577611Z\" visited=\"2026-12-05T22:46:49.796290Z\">\n    <info>\n      <metadata owner=\"http://freedesktop.org\">\n        <mime:mime-type type=\"text/plain\"/>\n        <bookmark:applications>\n          <bookmark:application name=\"gedit\" exec=\"&apos;gedit %u&apos;\" modified=\"2026-12-05T23:05:49.577610Z\" count=\"2\"/>\n        </bookmark:applications>\n      </metadata>\n    </info>\n  </bookmark>\n</xbel>";

    const NOW: &str = "2026-12-06T10:00:00.000001Z";

    #[test]
    fn uris_are_escaped_as_glib_does() {
        assert_eq!(
            file_uri(Path::new("/home/u/a b&c.txt")).unwrap(),
            "file:///home/u/a%20b&c.txt"
        );
        assert_eq!(
            file_uri(Path::new("/tmp/ä#%?.md")).unwrap(),
            "file:///tmp/%C3%A4%23%25%3F.md"
        );
        // As GLib 2.80's g_filename_to_uri gives them (checked on Ubuntu).
        assert_eq!(
            file_uri(Path::new("/tmp/x'y(z)!$*+,;=:@~_-.txt")).unwrap(),
            "file:///tmp/x'y(z)!$*+,%3B=:@~_-.txt"
        );
        assert_eq!(
            file_uri(Path::new("/tmp/[a]{b}<c>|d^e`f\\g.txt")).unwrap(),
            "file:///tmp/%5Ba%5D%7Bb%7D%3Cc%3E%7Cd%5Ee%60f%5Cg.txt"
        );
        assert_eq!(file_uri(Path::new("relative.txt")), None);
    }

    #[test]
    fn timestamps_are_utc_with_microseconds() {
        let t = UNIX_EPOCH + Duration::new(1_796_119_609, 796_290_123);
        assert_eq!(timestamp(t), "2026-12-01T10:06:49.796290Z");
        assert_eq!(timestamp(UNIX_EPOCH), "1970-01-01T00:00:00.000000Z");
        // A leap day.
        let t = UNIX_EPOCH + Duration::from_secs(951_782_400);
        assert_eq!(timestamp(t), "2000-02-29T00:00:00.000000Z");
    }

    #[test]
    fn a_new_file_is_added_and_the_rest_kept() {
        let uri = file_uri(Path::new("/home/u/new.md")).unwrap();
        let out = update(GTK, &[(uri, "text/markdown")], NOW).unwrap();
        // Everything before is unchanged, byte for byte.
        let end = GTK.rfind("</xbel>").unwrap();
        assert!(out.starts_with(&GTK[..end]));
        assert!(out.ends_with("</xbel>"));
        let added = &out[end..];
        assert!(added.contains(&format!(
            "<bookmark href=\"file:///home/u/new.md\" added=\"{NOW}\" modified=\"{NOW}\" visited=\"{NOW}\">"
        )));
        assert!(added.contains("<mime:mime-type type=\"text/markdown\"/>"));
        assert!(added.contains(&format!(
            "<bookmark:application name=\"text3\" exec=\"&apos;text3 %u&apos;\" modified=\"{NOW}\" count=\"1\"/>"
        )));
    }

    #[test]
    fn a_listed_file_gets_new_times_and_text3_beside_the_other_program() {
        let uri = file_uri(Path::new("/home/u/a b&c.txt")).unwrap();
        let out = update(GTK, &[(uri.clone(), "text/plain")], NOW).unwrap();
        assert_eq!(out.matches("<bookmark href=").count(), 1, "not added twice");
        assert!(out.contains(&format!(
            "added=\"2026-12-05T22:46:49.796290Z\" modified=\"{NOW}\" visited=\"{NOW}\">"
        )));
        assert!(out.contains("name=\"gedit\" exec=\"&apos;gedit %u&apos;\" modified=\"2026-12-05T23:05:49.577610Z\" count=\"2\"/>"));
        assert!(out.contains(&format!(
            "name=\"text3\" exec=\"&apos;text3 %u&apos;\" modified=\"{NOW}\" count=\"1\"/>"
        )));
        // Again: Text³'s count goes up, nothing else is added.
        let again = update(&out, &[(uri, "text/plain")], "2026-12-07T00:00:00.000000Z").unwrap();
        assert!(again.contains("name=\"text3\" exec=\"&apos;text3 %u&apos;\" modified=\"2026-12-07T00:00:00.000000Z\" count=\"2\"/>"));
        assert_eq!(again.matches("name=\"text3\"").count(), 1);
        assert_eq!(again.len(), out.len());
    }

    #[test]
    fn an_empty_list_is_created_and_a_strange_one_left_alone() {
        let uri = file_uri(Path::new("/a.txt")).unwrap();
        let out = update("", &[(uri.clone(), "text/plain")], NOW).unwrap();
        assert!(out.starts_with(HEADER));
        assert!(out.ends_with("</xbel>\n"));
        assert_eq!(out.matches("<bookmark href=").count(), 1);
        assert_eq!(
            update("<xbel version=\"1.0\">", &[(uri, "text/plain")], NOW),
            None
        );
    }

    #[test]
    fn mime_types_by_extension() {
        assert_eq!(mime_type(Path::new("/a/B.MD")), "text/markdown");
        assert_eq!(mime_type(Path::new("/a/x.rs")), "text/rust");
        assert_eq!(mime_type(Path::new("/a/Makefile")), "text/plain");
    }

    #[test]
    fn an_empty_bookmark_does_not_take_the_next_ones_applications() {
        let list = GTK.replacen(
            "  <bookmark href=",
            "  <bookmark href=\"file:///e.txt\" added=\"x\" modified=\"x\" visited=\"x\"/>\n  <bookmark href=",
            1,
        );
        let out = update(&list, &[("file:///e.txt".into(), "text/plain")], NOW).unwrap();
        assert!(out.contains(&format!(
            "<bookmark href=\"file:///e.txt\" added=\"x\" modified=\"{NOW}\" visited=\"{NOW}\"/>"
        )));
        assert!(
            !out.contains("name=\"text3\""),
            "the next file is not touched"
        );
    }

    #[test]
    fn privacy_settings_turn_it_off() {
        let on = "org.gnome.desktop.privacy remember-recent-files true\norg.gnome.desktop.privacy recent-files-max-age -1\n";
        assert!(gnome_allows(on));
        assert!(gnome_allows(""));
        assert!(!gnome_allows(
            "org.gnome.desktop.privacy remember-recent-files false\n"
        ));
        assert!(!gnome_allows(
            "org.gnome.desktop.privacy recent-files-max-age 0\n"
        ));
        assert!(gtk_ini_allows("[Settings]\ngtk-theme-name=Adwaita\n"));
        assert!(!gtk_ini_allows(
            "[Settings]\ngtk-recent-files-enabled = false\n"
        ));
        assert!(!gtk_ini_allows("[Settings]\ngtk-recent-files-enabled=0\n"));
        assert!(!gtk_ini_allows("[Settings]\ngtk-recent-files-max-age=0\n"));
    }

    #[test]
    fn saving_creates_or_updates_the_list_privately() {
        use std::os::unix::fs::PermissionsExt;
        let d = tempfile::tempdir().unwrap();
        let list = d.path().join("share/recently-used.xbel");
        let a = d.path().join("a.txt");
        let now = UNIX_EPOCH + Duration::from_secs(1_796_119_609);
        assert!(save(&list, std::slice::from_ref(&a), now).unwrap());
        let text = std::fs::read_to_string(&list).unwrap();
        assert!(text.contains(&file_uri(&a).unwrap()));
        let mode = std::fs::metadata(&list).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600, "only the user reads it, as GLib");
        // Another program's file in it stays; the list is replaced whole.
        let other = GTK.replacen("</xbel>", "", 1) + &text[text.find("  <bookmark").unwrap()..];
        std::fs::write(&list, &other).unwrap();
        assert!(save(&list, std::slice::from_ref(&a), now).unwrap());
        let text = std::fs::read_to_string(&list).unwrap();
        assert!(text.contains("name=\"gedit\""));
        assert!(text.contains("name=\"text3\" exec=\"&apos;text3 %u&apos;\" modified=\"2026-12-01T10:06:49.000000Z\" count=\"2\""));
        let names: Vec<_> = std::fs::read_dir(list.parent().unwrap()).unwrap().collect();
        assert_eq!(names.len(), 1, "no temporary file left");
    }

    #[test]
    fn a_list_turned_off_by_hand_is_left_alone() {
        use std::os::unix::fs::PermissionsExt;
        let d = tempfile::tempdir().unwrap();
        let a = [d.path().join("a.txt")];
        let now = SystemTime::now();
        // A link to /dev/null.
        let link = d.path().join("link.xbel");
        std::os::unix::fs::symlink("/dev/null", &link).unwrap();
        assert!(!save(&link, &a, now).unwrap());
        assert!(
            std::fs::symlink_metadata(&link)
                .unwrap()
                .file_type()
                .is_symlink()
        );
        // A read-only list.
        let ro = d.path().join("ro.xbel");
        std::fs::write(&ro, GTK).unwrap();
        std::fs::set_permissions(&ro, std::fs::Permissions::from_mode(0o400)).unwrap();
        assert!(!save(&ro, &a, now).unwrap());
        assert_eq!(std::fs::read_to_string(&ro).unwrap(), GTK);
        // Not UTF-8, or not a list.
        let bad = d.path().join("bad.xbel");
        std::fs::write(&bad, b"\xff\xfe</xbel>").unwrap();
        assert!(!save(&bad, &a, now).unwrap());
        std::fs::write(&bad, "<html>").unwrap();
        assert!(!save(&bad, &a, now).unwrap());
        assert_eq!(std::fs::read(&bad).unwrap(), b"<html>");
    }
}
