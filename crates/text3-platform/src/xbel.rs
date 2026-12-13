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
//! `</xbel>`, comments, unknown references, duplicate files), is over
//! [`MAX_BYTES`], or belongs to another user, is left alone; files are
//! matched on their decoded `href`, in either quote style and any
//! attribute order, and the result is checked to name every file once,
//! since GLib refuses a list with a duplicate and GTK then replaces it
//! with an empty one. GNOME's File History switch
//! (`org.gnome.desktop.privacy remember-recent-files`, which GTK honours
//! too) turns it off.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// A larger file is not read (GTK keeps it far smaller).
pub(crate) const MAX_BYTES: u64 = 16 << 20;

/// Name of Text³'s application entry (as GTK's print dialog writes it,
/// `g_get_prgname`) and its command, as in the desktop file.
const APP: &str = "text3";
const EXEC: &str = "text3 %f";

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

/// One start tag: where it is and its attributes.
#[derive(Debug)]
struct Tag {
    start: usize,
    /// Index of its closing `>`.
    end: usize,
    /// `<… />`.
    empty: bool,
    attrs: Vec<Attr>,
}

#[derive(Debug)]
struct Attr {
    name: String,
    /// The raw value, between its quotes.
    value: std::ops::Range<usize>,
    decoded: String,
}

impl Tag {
    fn get(&self, name: &str) -> Option<&Attr> {
        self.attrs.iter().find(|a| a.name == name)
    }
}

/// `raw` with XML's character references decoded; `None` for one this
/// code does not know (then the list is not understood).
fn decode(raw: &str) -> Option<String> {
    let mut out = String::with_capacity(raw.len());
    let mut rest = raw;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        let end = rest[at..].find(';')? + at;
        let name = &rest[at + 1..end];
        let c = match name {
            "amp" => '&',
            "lt" => '<',
            "gt" => '>',
            "quot" => '"',
            "apos" => '\'',
            _ => {
                let n = if let Some(hex) = name.strip_prefix("#x").or(name.strip_prefix("#X")) {
                    u32::from_str_radix(hex, 16).ok()?
                } else {
                    name.strip_prefix('#')?.parse().ok()?
                };
                char::from_u32(n)?
            }
        };
        out.push(c);
        rest = &rest[end + 1..];
    }
    out.push_str(rest);
    Some(out)
}

/// The start tag at `start` (`text[start..]` begins with `<` and its
/// name); `None` when it is not well formed.
fn parse_tag(text: &str, start: usize) -> Option<Tag> {
    let b = text.as_bytes();
    let mut i = start + 1;
    while i < b.len() && !b[i].is_ascii_whitespace() && b[i] != b'>' && b[i] != b'/' {
        i += 1;
    }
    let mut attrs = Vec::new();
    loop {
        while i < b.len() && b[i].is_ascii_whitespace() {
            i += 1;
        }
        match b.get(i)? {
            b'>' => {
                return Some(Tag {
                    start,
                    end: i,
                    empty: false,
                    attrs,
                });
            }
            b'/' => {
                return (b.get(i + 1) == Some(&b'>')).then_some(Tag {
                    start,
                    end: i + 1,
                    empty: true,
                    attrs,
                });
            }
            _ => {}
        }
        let name_start = i;
        while i < b.len() && !b[i].is_ascii_whitespace() && b[i] != b'=' && b[i] != b'>' {
            i += 1;
        }
        let name = text[name_start..i].to_owned();
        while i < b.len() && b[i].is_ascii_whitespace() {
            i += 1;
        }
        if b.get(i)? != &b'=' || name.is_empty() {
            return None;
        }
        i += 1;
        while i < b.len() && b[i].is_ascii_whitespace() {
            i += 1;
        }
        let quote = *b.get(i)?;
        if quote != b'"' && quote != b'\'' {
            return None;
        }
        let value_start = i + 1;
        let len = text[value_start..].find(quote as char)?;
        let value = value_start..value_start + len;
        let decoded = decode(&text[value.clone()])?;
        i = value.end + 1;
        attrs.push(Attr {
            name,
            value,
            decoded,
        });
    }
}

/// Every start tag named `name` in `text[range]`, in order; `None` when
/// one is not well formed.
fn tags(text: &str, range: std::ops::Range<usize>, name: &str) -> Option<Vec<Tag>> {
    let open = format!("<{name}");
    let mut out = Vec::new();
    let mut from = range.start;
    while let Some(at) = text[from..range.end].find(&open) {
        let at = from + at;
        let next = text.as_bytes().get(at + open.len());
        if next.is_some_and(|c| c.is_ascii_whitespace() || *c == b'>' || *c == b'/') {
            let tag = parse_tag(text, at)?;
            from = tag.end + 1;
            out.push(tag);
        } else {
            from = at + open.len();
        }
    }
    Some(out)
}

/// Set attributes of `tag` to plain ASCII values (no escaping needed),
/// adding the missing ones at its end. Returns the change in length.
fn set_attrs(out: &mut String, tag: &Tag, values: &[(&str, &str)]) -> isize {
    let before = out.len() as isize;
    // Missing ones first, at the end; then the others from the last
    // back, so every range used is still valid.
    let mut order: Vec<_> = values.iter().collect();
    order.sort_by_key(|(n, _)| std::cmp::Reverse(tag.get(n).map_or(usize::MAX, |a| a.value.start)));
    for (name, value) in order {
        match tag.get(name) {
            Some(a) => out.replace_range(a.value.clone(), value),
            None => {
                let at = if tag.empty { tag.end - 1 } else { tag.end };
                out.insert_str(at, &format!(" {name}=\"{value}\""));
            }
        }
    }
    out.len() as isize - before
}

/// The bookmarks' decoded `href`s, which GLib needs unique (it refuses
/// the whole list otherwise, and GTK then starts a new, empty one).
fn hrefs_unique(text: &str) -> Option<bool> {
    let marks = tags(text, 0..text.len(), "bookmark")?;
    let mut seen = std::collections::HashSet::new();
    Some(marks.iter().all(|t| {
        t.get("href")
            .is_some_and(|h| seen.insert(h.decoded.clone()))
    }))
}

/// The file's text with `files` (URI, MIME type) added or refreshed at
/// time `now`, in order. `None` when the text is not a list this code
/// understands, or the result would not be one GLib reads; then the
/// file must be left alone.
pub(crate) fn update(text: &str, files: &[(String, &str)], now: &str) -> Option<String> {
    let mut out = if text.trim().is_empty() {
        format!("{HEADER}</xbel>\n")
    } else {
        text.to_owned()
    };
    // Comments and CDATA could hide or fake tags; GLib writes neither.
    if out.contains("<!--") || out.contains("<![CDATA[") || !hrefs_unique(&out)? {
        return None;
    }
    out.rfind("</xbel>")?;
    for (uri, mime) in files {
        let marks = tags(&out, 0..out.len(), "bookmark")?;
        match marks
            .iter()
            .position(|t| t.get("href").is_some_and(|h| h.decoded == *uri))
        {
            Some(i) => refresh(&mut out, &marks[i], marks.get(i + 1).map(|t| t.start), now)?,
            None => {
                let end = out.rfind("</xbel>")?;
                let entry = format!(
                    "  <bookmark href=\"{href}\" added=\"{now}\" modified=\"{now}\" visited=\"{now}\">\n    <info>\n      <metadata owner=\"http://freedesktop.org\">\n        <mime:mime-type type=\"{mime}\"/>\n        <bookmark:applications>\n          <bookmark:application name=\"{APP}\" exec=\"{EXEC}\" modified=\"{now}\" count=\"1\"/>\n        </bookmark:applications>\n      </metadata>\n    </info>\n  </bookmark>\n",
                    href = attr(uri),
                    mime = attr(mime),
                );
                out.insert_str(end, &entry);
            }
        }
    }
    hrefs_unique(&out)?.then_some(out)
}

/// Refresh `mark`, a bookmark's start tag (the next bookmark starts at
/// `next`): its times and Text³'s application entry.
fn refresh(out: &mut String, mark: &Tag, next: Option<usize>, now: &str) -> Option<()> {
    let shift = set_attrs(out, mark, &[("modified", now), ("visited", now)]);
    if mark.empty {
        // `<bookmark … />`: no applications to update.
        return Some(());
    }
    let body = (mark.end as isize + shift) as usize + 1;
    let limit = next.map_or(out.len(), |n| (n as isize + shift) as usize);
    let Some(len) = out[body..limit].find("</bookmark>") else {
        return Some(());
    };
    let element = body..body + len;
    let apps = tags(out, element.clone(), "bookmark:application")?;
    if let Some(app) = apps
        .iter()
        .find(|t| t.get("name").is_some_and(|n| n.decoded == APP))
    {
        let count = app
            .get("count")
            .and_then(|c| c.decoded.parse::<u64>().ok())
            .unwrap_or(0);
        let count = (count + 1).to_string();
        set_attrs(out, app, &[("modified", now), ("count", &count)]);
    } else if let Some(at) = out[element].find("</bookmark:applications>") {
        let line = format!(
            "  <bookmark:application name=\"{APP}\" exec=\"{EXEC}\" modified=\"{now}\" count=\"1\"/>\n        "
        );
        out.insert_str(body + at, &line);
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
/// turn recent files off), belongs to another user (`sudo -E`: a list
/// left to root would be unreadable for the user, and GTK would then
/// start an empty one), is too large, or is not understood. When another
/// program changes the list meanwhile, it starts again (three times).
pub(crate) fn save(list: &Path, paths: &[PathBuf], now: SystemTime) -> std::io::Result<bool> {
    // SAFETY: geteuid has no preconditions and cannot fail.
    #[allow(unsafe_code)]
    let euid = unsafe { libc::geteuid() };
    save_as(list, paths, now, euid)
}

/// [`save`] for the user `euid`.
fn save_as(list: &Path, paths: &[PathBuf], now: SystemTime, euid: u32) -> std::io::Result<bool> {
    use std::io::Write as _;
    use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt};

    let files: Vec<(String, &str)> = paths
        .iter()
        .filter_map(|p| Some((file_uri(p)?, mime_type(p))))
        .collect();
    if files.is_empty() || !owned_by(list, euid) {
        return Ok(false);
    }
    // The list as read: (device, inode, length, change time), or None.
    let stamp = |m: &std::fs::Metadata| (m.dev(), m.ino(), m.len(), m.mtime(), m.mtime_nsec());
    let dir = list.parent().unwrap_or(Path::new("/"));
    remove_stale_temps(dir, euid);
    for _ in 0..3 {
        let (text, before) = match std::fs::symlink_metadata(list) {
            Ok(m) if !m.is_file() || m.permissions().readonly() || m.len() > MAX_BYTES => {
                return Ok(false);
            }
            Ok(m) => match std::fs::read_to_string(list) {
                Ok(t) => (t, Some(stamp(&m))),
                // Not UTF-8: not GLib's.
                Err(e) if e.kind() == std::io::ErrorKind::InvalidData => return Ok(false),
                Err(e) => return Err(e),
            },
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (String::new(), None),
            Err(e) => return Err(e),
        };
        let Some(out) = update(&text, &files, &timestamp(now)) else {
            return Ok(false);
        };
        // A new data folder is private, as GLib makes it.
        std::fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(dir)?;
        // Written beside it and renamed over it, as GLib does, so a
        // reader never sees half a list.
        let tmp = dir.join(format!("{TEMP_PREFIX}{}", std::process::id()));
        let _ = std::fs::remove_file(&tmp);
        let written = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&tmp)
            .and_then(|mut f| {
                f.write_all(out.as_bytes())?;
                f.sync_all()
            });
        // Changed by another program since it was read: start again
        // rather than drop that change.
        let now_stamp = std::fs::symlink_metadata(list).ok().map(|m| stamp(&m));
        let result = written.and_then(|()| {
            if now_stamp == before {
                std::fs::rename(&tmp, list).map(|()| true)
            } else {
                Ok(false)
            }
        });
        match result {
            Ok(true) => return Ok(true),
            Ok(false) => {
                let _ = std::fs::remove_file(&tmp);
            }
            Err(e) => {
                let _ = std::fs::remove_file(&tmp);
                return Err(e);
            }
        }
    }
    Ok(false)
}

/// Text³'s temporary list beside the real one is this and the writing
/// process's id.
const TEMP_PREFIX: &str = ".recently-used.xbel.text3-";

/// Removes the temporary lists that Text³ processes which have ended left
/// in `dir` (#754): a quit stops the helper thread after half a second,
/// possibly between writing the temporary list and renaming it. Only
/// plain files of the user `euid`, named for a process that no longer
/// exists; a running Text³'s file (another window, another session) is
/// left to it.
fn remove_stale_temps(dir: &Path, euid: u32) {
    use std::os::unix::fs::MetadataExt;
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        // Digits only: `parse` would also take "+123".
        let Some(pid) = name
            .to_str()
            .and_then(|n| n.strip_prefix(TEMP_PREFIX))
            .filter(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
            .and_then(|p| p.parse::<i32>().ok())
            .filter(|&p| p > 0)
        else {
            continue;
        };
        if u32::try_from(pid).ok() == Some(std::process::id()) || process_exists(pid) {
            continue;
        }
        let path = entry.path();
        let ours = std::fs::symlink_metadata(&path).is_ok_and(|m| m.is_file() && m.uid() == euid);
        if ours {
            let _ = std::fs::remove_file(&path);
        }
    }
}

/// Whether a process `pid` exists (of any user).
fn process_exists(pid: i32) -> bool {
    // SAFETY: kill with signal 0 sends nothing; it only checks that the
    // process exists and may be signalled. No memory is involved.
    #[allow(unsafe_code)]
    let r = unsafe { libc::kill(pid, 0) };
    // EPERM: it exists but belongs to someone else.
    r == 0 || std::io::Error::last_os_error().raw_os_error() == Some(libc::EPERM)
}

/// Whether `list` (or, while it does not exist, the nearest folder
/// above it that does) belongs to the user `euid`.
fn owned_by(list: &Path, euid: u32) -> bool {
    use std::os::unix::fs::MetadataExt;
    list.ancestors()
        .find_map(|p| std::fs::symlink_metadata(p).ok())
        .is_some_and(|m| m.uid() == euid)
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
    // Asked at most once a minute: a process per saved file is not
    // needed to notice the switch.
    static ASKED: std::sync::Mutex<Option<(std::time::Instant, bool)>> =
        std::sync::Mutex::new(None);
    let Ok(mut asked) = ASKED.lock() else {
        return true;
    };
    if let Some((at, allowed)) = *asked
        && at.elapsed() < std::time::Duration::from_secs(60)
    {
        return allowed;
    }
    let allowed = match std::process::Command::new(gsettings)
        .args(["list-recursively", "org.gnome.desktop.privacy"])
        .stdin(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .output()
    {
        Ok(out) if out.status.success() => gnome_allows(&String::from_utf8_lossy(&out.stdout)),
        _ => true,
    };
    *asked = Some((std::time::Instant::now(), allowed));
    allowed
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
            "<bookmark:application name=\"text3\" exec=\"text3 %f\" modified=\"{NOW}\" count=\"1\"/>"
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
            "name=\"text3\" exec=\"text3 %f\" modified=\"{NOW}\" count=\"1\"/>"
        )));
        // Again: Text³'s count goes up, nothing else is added.
        let again = update(&out, &[(uri, "text/plain")], "2026-12-07T00:00:00.000000Z").unwrap();
        assert!(again.contains("name=\"text3\" exec=\"text3 %f\" modified=\"2026-12-07T00:00:00.000000Z\" count=\"2\"/>"));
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

    /// A list with one bookmark whose start tag is `tag`.
    fn one(tag: &str) -> String {
        format!(
            "{HEADER}  {tag}>\n    <info>\n      <metadata owner=\"http://freedesktop.org\">\n        <mime:mime-type type=\"text/plain\"/>\n        <bookmark:applications>\n          <bookmark:application name='gedit' exec='gedit %u' modified='2026-01-01T00:00:00Z' count='3'/>\n        </bookmark:applications>\n      </metadata>\n    </info>\n  </bookmark>\n</xbel>\n"
        )
    }

    /// The same file however its href is written (quotes, references,
    /// attribute order) is found, not added a second time: GLib refuses
    /// a list with a duplicate, and GTK then starts an empty one.
    #[test]
    fn a_listed_file_is_found_however_it_is_written() {
        let uri = file_uri(Path::new("/home/u/it's.txt")).unwrap();
        assert_eq!(uri, "file:///home/u/it's.txt");
        for tag in [
            "<bookmark href=\"file:///home/u/it's.txt\" added=\"a\" modified=\"m\" visited=\"v\"",
            "<bookmark href=\"file:///home/u/it&#39;s.txt\" added=\"a\" modified=\"m\" visited=\"v\"",
            "<bookmark href='file:///home/u/it&apos;s.txt' added='a' modified='m' visited='v'",
            "<bookmark added=\"a\" visited=\"v\" modified=\"m\"\n    href=\"file:///home/u/it&#x27;s.txt\"",
            "<bookmark href=\"file:///home/u/it's.txt\" added=\"a\"",
        ] {
            let list = one(tag);
            let out = update(&list, &[(uri.clone(), "text/plain")], NOW).unwrap();
            assert_eq!(out.matches("<bookmark ").count(), 1, "{tag}");
            assert!(out.contains(&format!("modified=\"{NOW}\"")), "{tag}");
            assert_eq!(
                out.matches(NOW).count(),
                3,
                "times and the app entry: {tag}"
            );
            assert!(out.contains(
                "name='gedit' exec='gedit %u' modified='2026-01-01T00:00:00Z' count='3'"
            ));
            assert_eq!(hrefs_unique(&out), Some(true));
        }
        // Text³'s own entry in single quotes and a different order.
        let list = one("<bookmark href=\"file:///a.txt\" added=\"a\" modified=\"m\"").replace(
            "<bookmark:application name='gedit'",
            "<bookmark:application count='7' name='text3' modified='2026-01-01T00:00:00Z' exec='x'/>\n          <bookmark:application name='gedit'",
        );
        let out = update(&list, &[("file:///a.txt".into(), "text/plain")], NOW).unwrap();
        assert!(out.contains(&format!(
            "count='8' name='text3' modified='{NOW}' exec='x'/>"
        )));
        assert_eq!(
            out.matches("name='text3'").count() + out.matches("name=\"text3\"").count(),
            1
        );
    }

    #[test]
    fn a_list_with_duplicates_or_unknown_parts_is_left_alone() {
        let dup = GTK.replacen(
            "  <bookmark href=",
            "  <bookmark href=\"file:///home/u/a%20b&#38;c.txt\" added=\"x\" modified=\"x\"/>\n  <bookmark href=",
            1,
        );
        assert_eq!(hrefs_unique(&dup), Some(false));
        let uri = file_uri(Path::new("/new.txt")).unwrap();
        assert_eq!(update(&dup, &[(uri.clone(), "text/plain")], NOW), None);
        let comment = GTK.replacen("</xbel>", "<!-- <bookmark href=\"x\"> --></xbel>", 1);
        assert_eq!(update(&comment, &[(uri.clone(), "text/plain")], NOW), None);
        let entity = GTK.replacen("a%20b&amp;c", "a%20b&nbsp;c", 1);
        assert_eq!(update(&entity, &[(uri, "text/plain")], NOW), None);
    }

    /// #754: a temporary list left by a Text³ that ended mid-write is
    /// removed with the next write; one of a running process is not.
    #[test]
    fn temporary_lists_of_ended_processes_are_removed() {
        let d = tempfile::tempdir().unwrap();
        let list = d.path().join("recently-used.xbel");
        // A process that has ended: a child that was waited for.
        let mut child = std::process::Command::new("/bin/sh")
            .args(["-c", "exit 0"])
            .spawn()
            .unwrap();
        let ended = child.id();
        child.wait().unwrap();
        assert!(!process_exists(i32::try_from(ended).unwrap()));
        // A process that runs: our parent.
        let running = std::os::unix::process::parent_id();
        assert!(process_exists(i32::try_from(running).unwrap()));
        let stale = d.path().join(format!("{TEMP_PREFIX}{ended}"));
        let live = d.path().join(format!("{TEMP_PREFIX}{running}"));
        let other = d.path().join(".recently-used.xbel.gedit-1");
        let signed = d.path().join(format!("{TEMP_PREFIX}+{ended}"));
        for f in [&stale, &live, &other, &signed] {
            std::fs::write(f, "half a list").unwrap();
        }
        assert!(save(&list, &[d.path().join("a.txt")], SystemTime::now()).unwrap());
        assert!(!stale.exists(), "left by an ended Text³");
        assert!(live.exists(), "a running Text³'s");
        assert!(other.exists(), "another program's");
        assert!(signed.exists(), "not a name Text³ writes");
        assert!(list.exists());
    }

    #[test]
    fn a_list_of_another_user_is_left_alone() {
        use std::os::unix::fs::MetadataExt;
        let d = tempfile::tempdir().unwrap();
        let list = d.path().join("data/recently-used.xbel");
        let me = std::fs::metadata(d.path()).unwrap().uid();
        let a = [d.path().join("a.txt")];
        let now = SystemTime::now();
        // Not there yet: the nearest folder decides.
        assert!(owned_by(&list, me));
        assert!(!owned_by(&list, me + 1));
        assert!(!save_as(&list, &a, now, me + 1).unwrap());
        assert!(!list.exists(), "nothing created for another user");
        assert!(save_as(&list, &a, now, me).unwrap());
        let mode = std::fs::metadata(list.parent().unwrap()).unwrap().mode();
        assert_eq!(mode & 0o777, 0o700, "a new data folder is private");
        let before = std::fs::read(&list).unwrap();
        assert!(!save_as(&list, &a, now, me + 1).unwrap());
        assert_eq!(std::fs::read(&list).unwrap(), before);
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
        assert!(text.contains(
            "name=\"text3\" exec=\"text3 %f\" modified=\"2026-12-01T10:06:49.000000Z\" count=\"2\""
        ));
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
