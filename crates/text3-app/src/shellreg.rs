//! Register Text³ with the desktop's file manager for the current user
//! (`text3 --register` / `--unregister`). No administrator rights; undone
//! by `--unregister`; never makes Text³ the default application.
//!
//! - Linux and other freedesktop systems: a `.desktop` entry in
//!   `$XDG_DATA_HOME/applications` listing the text MIME types, so file
//!   managers offer "Open With Text³".
//! - Windows: per-user registry keys (HKCU) for "Edit with Text³" in the
//!   Explorer context menu of every file and an "Open with" entry, written
//!   through the registry API, plus the ProgID and capabilities that list
//!   Text³ in Settings › Default apps ([`crate::defaults::windows_reg_commands`]).
//! - Both `--register` and `--unregister` also remove what earlier
//!   versions registered under the previous name, so no stale entry
//!   pointing at a removed program is left behind.
//! - macOS: nothing to register; Info.plist declares the document types and
//!   text3-platform handles Finder's open events (ADR 0003).

use std::path::{Path, PathBuf};

/// File name of the desktop entry (reverse-DNS, as freedesktop recommends).
pub const DESKTOP_FILE: &str = "io.github.zanttux.text3.desktop";

/// Icon name in the hicolor theme (installed by [`register_freedesktop`]).
pub const ICON_NAME: &str = "io.github.zanttux.text3";
const ICON_PNG: &[u8] = include_bytes!("../../../packaging/icons/text3-256.png");

/// Desktop entry and icon name written by earlier versions.
pub const LEGACY_DESKTOP_FILE: &str = "io.github.zanttux.Sanain.desktop";
pub const LEGACY_ICON_NAME: &str = "io.github.zanttux.Sanain";

/// MIME types offered in "Open With": text and common code/data formats.
pub const MIME_TYPES: &[&str] = &[
    "text/plain",
    "text/markdown",
    "text/x-markdown",
    "text/csv",
    "text/tab-separated-values",
    "text/x-log",
    "text/xml",
    "application/xml",
    "application/json",
    "application/x-yaml",
    "application/toml",
    "text/x-csrc",
    "text/x-chdr",
    "text/x-c++src",
    "text/x-csharp",
    "text/x-go",
    "text/x-java",
    "text/x-python",
    "text/x-ruby",
    "text/rust",
    "text/x-shellscript",
    "application/x-shellscript",
    "text/css",
    "text/html",
    "text/javascript",
    "application/javascript",
    "text/x-typescript",
    "text/x-c++hdr",
    "text/x-python3",
    "text/x-lua",
    "application/sql",
    "text/x-patch",
    "text/x-diff",
    "application/yaml",
];

/// The `.desktop` entry for the executable at `exe`.
pub fn desktop_entry(exe: &Path) -> String {
    // Exec quoting per the Desktop Entry spec: double quotes, with `"`,
    // `` ` ``, `$` and `\` escaped by a backslash.
    let mut quoted = String::from("\"");
    for c in exe.to_string_lossy().chars() {
        if matches!(c, '"' | '`' | '$' | '\\') {
            quoted.push('\\');
        }
        quoted.push(c);
    }
    quoted.push('"');
    format!(
        "[Desktop Entry]\nType=Application\nName=Text³\nGenericName=Text Editor\n\
         Comment=Native text editor\nExec={quoted} %F\nIcon={ICON_NAME}\n\
         Terminal=false\nCategories=Utility;TextEditor;Development;\n\
         MimeType={};\nStartupNotify=true\nStartupWMClass=text3\n",
        MIME_TYPES.join(";")
    )
}

fn applications_dir() -> Option<PathBuf> {
    std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
        .map(|d| d.join("applications"))
}

/// Write the desktop entry; returns its path.
pub fn register_freedesktop(exe: &Path, apps: Option<PathBuf>) -> std::io::Result<PathBuf> {
    let dir = apps
        .or_else(applications_dir)
        .ok_or_else(|| std::io::Error::other("no home folder"))?;
    std::fs::create_dir_all(&dir)?;
    let path = dir.join(DESKTOP_FILE);
    text3_io::write_atomic(&path, desktop_entry(exe).as_bytes(), None)?;
    remove_legacy_freedesktop(&dir);
    if let Some(icon) = icon_path(&dir, ICON_NAME) {
        if let Some(parent) = icon.parent() {
            std::fs::create_dir_all(parent)?;
        }
        text3_io::write_atomic(&icon, ICON_PNG, None)?;
    }
    refresh_desktop_database(&dir);
    Ok(path)
}

/// Remove the desktop entry; returns whether one existed.
pub fn unregister_freedesktop(apps: Option<PathBuf>) -> std::io::Result<bool> {
    let Some(dir) = apps.or_else(applications_dir) else {
        return Ok(false);
    };
    if let Some(icon) = icon_path(&dir, ICON_NAME) {
        let _ = std::fs::remove_file(icon);
    }
    let legacy = remove_legacy_freedesktop(&dir);
    match std::fs::remove_file(dir.join(DESKTOP_FILE)) {
        Ok(()) => {
            refresh_desktop_database(&dir);
            Ok(true)
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            if legacy {
                refresh_desktop_database(&dir);
            }
            Ok(legacy)
        }
        Err(e) => Err(e),
    }
}

/// Remove the earlier versions' desktop entry and icon; returns whether the entry existed.
fn remove_legacy_freedesktop(apps: &Path) -> bool {
    if let Some(icon) = icon_path(apps, LEGACY_ICON_NAME) {
        let _ = std::fs::remove_file(icon);
    }
    std::fs::remove_file(apps.join(LEGACY_DESKTOP_FILE)).is_ok()
}

/// `<data>/icons/hicolor/256x256/apps/<name>.png` next to `<data>/applications`.
fn icon_path(apps: &Path, name: &str) -> Option<PathBuf> {
    apps.parent().map(|data| {
        data.join("icons/hicolor/256x256/apps")
            .join(format!("{name}.png"))
    })
}

/// Best effort: file managers also notice the change without it.
/// Started by full path from /usr/bin or /usr/local/bin (G6, #337),
/// skipped when absent.
fn refresh_desktop_database(dir: &Path) {
    let Some(tool) = crate::defaults::tool_in(
        "update-desktop-database",
        crate::defaults::XDG_MIME_DIRS.iter().map(Path::new),
    ) else {
        return;
    };
    let _ = std::process::Command::new(tool)
        .arg(dir)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status();
}

/// A path without the Windows verbatim prefix (`\\?\C:\…` → `C:\…`,
/// `\\?\UNC\server\share` → `\\server\share`), which `canonicalize`
/// adds and Explorer cannot start. Other paths are returned unchanged.
pub fn plain_path(p: &Path) -> PathBuf {
    let s = p.to_string_lossy();
    if let Some(rest) = s.strip_prefix(r"\\?\UNC\") {
        return PathBuf::from(format!(r"\\{rest}"));
    }
    match s.strip_prefix(r"\\?\") {
        Some(rest) if rest.as_bytes().get(1) == Some(&b':') => PathBuf::from(rest),
        _ => p.to_path_buf(),
    }
}

/// Keys earlier versions wrote; removed by register and unregister.
pub const LEGACY_WINDOWS_KEYS: [&str; 2] = [
    r"HKCU\Software\Classes\*\shell\Sanain",
    r"HKCU\Software\Classes\Applications\sanain.exe",
];

/// `reg.exe`-style argument lists ([`reg_op`]) that register (`true`) or remove the Windows
/// per-user keys for `exe`. Both also delete the earlier versions' keys.
pub fn windows_reg_commands(exe: &Path, register: bool) -> Vec<Vec<String>> {
    let exe = exe.to_string_lossy().into_owned();
    let name = Path::new(&exe).file_name().map_or_else(
        || "text3.exe".to_owned(),
        |n| n.to_string_lossy().into_owned(),
    );
    let menu = r"HKCU\Software\Classes\*\shell\Text3".to_owned();
    let app = format!(r"HKCU\Software\Classes\Applications\{name}");
    let command = format!("\"{exe}\" \"%1\"");
    let s = |v: &[&str]| v.iter().map(|x| (*x).to_owned()).collect::<Vec<_>>();
    let legacy = LEGACY_WINDOWS_KEYS.iter().map(|k| s(&["delete", k, "/f"]));
    if register {
        let mut cmds = vec![
            s(&["add", &menu, "/ve", "/d", "Edit with Text³", "/f"]),
            s(&["add", &menu, "/v", "Icon", "/d", &exe, "/f"]),
            s(&[
                "add",
                &format!(r"{menu}\command"),
                "/ve",
                "/d",
                &command,
                "/f",
            ]),
            s(&["add", &app, "/v", "FriendlyAppName", "/d", "Text³", "/f"]),
            s(&[
                "add",
                &format!(r"{app}\shell\open\command"),
                "/ve",
                "/d",
                &command,
                "/f",
            ]),
        ];
        cmds.extend(legacy);
        cmds.extend(crate::defaults::windows_reg_commands(&exe, true));
        cmds
    } else {
        let mut cmds = vec![s(&["delete", &menu, "/f"]), s(&["delete", &app, "/f"])];
        cmds.extend(legacy);
        cmds.extend(crate::defaults::windows_reg_commands(&exe, false));
        cmds
    }
}

/// One registry change, read from a `reg.exe`-style argument list of
/// [`windows_reg_commands`] (the lists stay plain data the tests read).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RegOp<'a> {
    /// `add KEY (/ve | /v NAME) [/t REG_NONE] [/d DATA] /f`.
    Set {
        key: &'a str,
        name: Option<&'a str>,
        value: text3_platform::registry::Value<'a>,
    },
    /// `delete KEY /f`: the key and everything under it.
    DeleteKey(&'a str),
    /// `delete KEY /v NAME /f`.
    DeleteValue { key: &'a str, name: &'a str },
}

/// The change an argument list describes, with the key relative to
/// `HKEY_CURRENT_USER`; `None` for anything outside the small form
/// [`windows_reg_commands`] produces or a key not under `HKCU\`.
pub fn reg_op(args: &[String]) -> Option<RegOp<'_>> {
    use text3_platform::registry::Value;
    let key = args.get(1)?.strip_prefix(r"HKCU\")?;
    if key.trim_matches('\\').is_empty() {
        return None;
    }
    let (mut name, mut default, mut none, mut data) = (None, false, false, None);
    let mut rest = args.get(2..)?.iter();
    while let Some(flag) = rest.next() {
        match flag.as_str() {
            "/ve" => default = true,
            "/v" => name = Some(rest.next()?.as_str()),
            "/t" if rest.next()? == "REG_NONE" => none = true,
            "/d" => data = Some(rest.next()?.as_str()),
            "/f" => {}
            _ => return None,
        }
    }
    if default && name.is_some() {
        return None;
    }
    match args[0].as_str() {
        "add" if default || name.is_some() => Some(RegOp::Set {
            key,
            name,
            value: match (none, data) {
                (true, None) => Value::None,
                (false, d) => Value::String(d.unwrap_or("")),
                (true, Some(_)) => return None,
            },
        }),
        "delete" if !default && !none && data.is_none() => Some(match name {
            Some(name) => RegOp::DeleteValue { key, name },
            None => RegOp::DeleteKey(key),
        }),
        _ => None,
    }
}

/// The key's folder under which another program's `Applications\<name>`
/// entry may live; see [`foreign_app_key`].
const APPLICATIONS: &str = r"Software\Classes\Applications\";

/// Whether `--unregister` must leave `key` alone: an `Applications\<exe
/// name>` key that Text³ did not write (its FriendlyAppName is not
/// "Text³", e.g. another program also called `text3.exe`). The earlier
/// versions' keys are always removed.
pub fn foreign_app_key(key: &str, friendly_name: Option<&str>) -> bool {
    key.starts_with(APPLICATIONS)
        && !LEGACY_WINDOWS_KEYS
            .iter()
            .any(|l| l.strip_prefix(r"HKCU\") == Some(key))
        && friendly_name != Some("Text³")
}

/// Apply the Windows registration through the registry API: no process
/// per key (#314: about fifty `reg.exe` runs before, so registering is
/// about 20 times faster). Deletions are best effort (a missing key is
/// normal); additions must succeed. Registering refuses an executable
/// path that is not valid Unicode rather than writing a mangled one.
pub fn windows_apply(exe: &Path, register: bool) -> std::io::Result<()> {
    use text3_platform::registry;
    if register && exe.to_str().is_none() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            format!("the program path is not valid Unicode: {}", exe.display()),
        ));
    }
    let cmds = windows_reg_commands(exe, register);
    // Read every change first, so a malformed list changes nothing.
    let ops = cmds
        .iter()
        .map(|args| {
            reg_op(args).ok_or_else(|| std::io::Error::other(format!("reg {}", args.join(" "))))
        })
        .collect::<std::io::Result<Vec<_>>>()?;
    for op in ops {
        match op {
            RegOp::Set { key, name, value } => registry::set(key, name, value)
                .map_err(|e| std::io::Error::new(e.kind(), format!(r"HKCU\{key}: {e}")))?,
            RegOp::DeleteKey(key) => {
                if key.starts_with(APPLICATIONS) {
                    let friendly = registry::get_string(key, Some("FriendlyAppName"))
                        .ok()
                        .flatten();
                    if foreign_app_key(key, friendly.as_deref()) {
                        continue;
                    }
                }
                let _ = registry::delete_key(key);
            }
            RegOp::DeleteValue { key, name } => {
                let _ = registry::delete_value(key, name);
            }
        }
    }
    registry::associations_changed();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn desktop_entry_quotes_and_lists_types() {
        let e = desktop_entry(Path::new("/opt/my apps/$x/text3"));
        assert!(e.contains("Exec=\"/opt/my apps/\\$x/text3\" %F\n"));
        assert!(e.contains("MimeType=text/plain;text/markdown;"));
        assert!(e.starts_with("[Desktop Entry]\nType=Application\nName=Text³\n"));
    }

    #[test]
    fn freedesktop_register_round_trip() {
        let d = tempfile::tempdir().unwrap();
        let apps = d.path().join("applications");
        let p = register_freedesktop(Path::new("/usr/bin/text3"), Some(apps.clone())).unwrap();
        assert!(
            std::fs::read_to_string(&p)
                .unwrap()
                .contains("Exec=\"/usr/bin/text3\" %F")
        );
        let icon = d
            .path()
            .join("icons/hicolor/256x256/apps/io.github.zanttux.text3.png");
        assert!(icon.is_file(), "icon installed");
        assert!(unregister_freedesktop(Some(apps.clone())).unwrap());
        assert!(!p.exists());
        assert!(!icon.exists(), "icon removed");
        assert!(
            !unregister_freedesktop(Some(apps)).unwrap(),
            "second time: nothing to remove"
        );
    }

    /// The earlier entry and icon go away on register and on unregister.
    #[test]
    fn freedesktop_removes_the_earlier_entry() {
        let d = tempfile::tempdir().unwrap();
        let apps = d.path().join("applications");
        let old_icon = d
            .path()
            .join("icons/hicolor/256x256/apps/io.github.zanttux.Sanain.png");
        let plant = || {
            std::fs::create_dir_all(&apps).unwrap();
            std::fs::create_dir_all(old_icon.parent().unwrap()).unwrap();
            std::fs::write(apps.join(LEGACY_DESKTOP_FILE), "[Desktop Entry]\n").unwrap();
            std::fs::write(&old_icon, b"png").unwrap();
        };
        plant();
        register_freedesktop(Path::new("/usr/bin/text3"), Some(apps.clone())).unwrap();
        assert!(!apps.join(LEGACY_DESKTOP_FILE).exists());
        assert!(!old_icon.exists());
        assert!(apps.join(DESKTOP_FILE).is_file());
        unregister_freedesktop(Some(apps.clone())).unwrap();
        plant();
        assert!(
            unregister_freedesktop(Some(apps.clone())).unwrap(),
            "only the earlier entry: still reported as removed"
        );
        assert!(!apps.join(LEGACY_DESKTOP_FILE).exists());
        assert!(!old_icon.exists());
    }

    #[test]
    fn verbatim_prefix_removed() {
        assert_eq!(
            plain_path(Path::new(
                r"\\?\C:\Users\Me\AppData\Local\Programs\Text3\text3.exe"
            )),
            PathBuf::from(r"C:\Users\Me\AppData\Local\Programs\Text3\text3.exe")
        );
        assert_eq!(
            plain_path(Path::new(r"\\?\UNC\server\share\text3.exe")),
            PathBuf::from(r"\\server\share\text3.exe")
        );
        assert_eq!(
            plain_path(Path::new("/usr/bin/text3")),
            PathBuf::from("/usr/bin/text3")
        );
    }

    #[test]
    fn windows_commands() {
        let cmds = windows_reg_commands(Path::new(r"C:\Apps\Text3\text3.exe"), true);
        assert!(
            cmds.iter()
                .any(|c| c.contains(&r#""C:\Apps\Text3\text3.exe" "%1""#.to_owned()))
        );
        assert!(
            cmds.iter().all(|c| c[1].starts_with(r"HKCU\")),
            "per user only"
        );
        let undo = windows_reg_commands(Path::new(r"C:\Apps\Text3\text3.exe"), false);
        assert_eq!(
            undo.len(),
            4 + crate::defaults::windows_reg_commands("x", false).len()
        );
        for key in LEGACY_WINDOWS_KEYS {
            let delete = vec!["delete".to_owned(), key.to_owned(), "/f".to_owned()];
            assert!(undo.contains(&delete), "unregister removes {key}");
            assert!(cmds.contains(&delete), "register removes {key}");
        }
        assert!(undo.iter().all(|c| c[0] == "delete"));
    }

    /// What `--register` writes: the canonical executable path without the
    /// verbatim prefix Explorer cannot run.
    #[cfg(windows)]
    #[test]
    fn registered_exe_path_is_plain() {
        let exe = std::env::current_exe().unwrap().canonicalize().unwrap();
        assert!(
            exe.to_string_lossy().starts_with(r"\\?\"),
            "canonicalize adds it"
        );
        let plain = plain_path(&exe);
        assert!(!plain.to_string_lossy().starts_with(r"\\?\"));
        assert!(
            plain.is_file(),
            "still names the executable: {}",
            plain.display()
        );
    }

    /// Every command of both lists is a change `windows_apply` can make,
    /// and the names users read keep their "³".
    #[test]
    fn every_command_is_a_registry_change() {
        use text3_platform::registry::Value;
        let exe = Path::new(r"C:\Apps\Text3\text3.exe");
        let add = windows_reg_commands(exe, true);
        let ops: Vec<_> = add
            .iter()
            .map(|c| reg_op(c).unwrap_or_else(|| panic!("{c:?}")))
            .collect();
        // The Applications key is named after the file (on Unix the whole
        // Windows path is one file name, so match by the value name).
        assert!(ops.iter().any(|o| matches!(o, RegOp::Set {
            key,
            name: Some("FriendlyAppName"),
            value: Value::String("Text³"),
        } if key.starts_with(r"Software\Classes\Applications\")
            && key.ends_with("text3.exe"))));
        assert!(ops.contains(&RegOp::Set {
            key: r"Software\Classes\*\shell\Text3",
            name: None,
            value: Value::String("Edit with Text³"),
        }));
        assert!(ops.contains(&RegOp::Set {
            key: crate::defaults::WINDOWS_CAPABILITIES,
            name: Some("ApplicationName"),
            value: Value::String("Text³"),
        }));
        assert!(ops.contains(&RegOp::Set {
            key: r"Software\Classes\.txt\OpenWithProgids",
            name: Some(crate::defaults::WINDOWS_PROGID),
            value: Value::None,
        }));
        assert!(ops.contains(&RegOp::DeleteKey(r"Software\Classes\*\shell\Sanain")));
        let undo = windows_reg_commands(exe, false);
        let undo: Vec<_> = undo.iter().map(|c| reg_op(c).unwrap()).collect();
        assert!(undo.iter().all(|o| !matches!(o, RegOp::Set { .. })));
        assert!(undo.contains(&RegOp::DeleteValue {
            key: r"Software\RegisteredApplications",
            name: crate::defaults::WINDOWS_REGISTERED_NAME,
        }));
    }

    #[test]
    fn reg_op_rejects_other_forms() {
        let v = |a: &[&str]| a.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
        for bad in [
            v(&["add", r"HKLM\Software\X", "/ve", "/d", "x", "/f"]),
            v(&["add", r"HKCU\", "/ve", "/d", "x", "/f"]),
            v(&["delete", r"HKCU\"]),
            v(&["add", r"HKCU\Software\X", "/f"]),
            v(&["add", r"HKCU\Software\X", "/ve", "/v", "n", "/f"]),
            v(&[
                "add",
                r"HKCU\Software\X",
                "/v",
                "n",
                "/t",
                "REG_DWORD",
                "/d",
                "1",
            ]),
            v(&["add", r"HKCU\Software\X", "/v"]),
            v(&["delete", r"HKCU\Software\X", "/ve"]),
            v(&["query", r"HKCU\Software\X"]),
            v(&["delete"]),
        ] {
            assert_eq!(reg_op(&bad), None, "{bad:?}");
        }
    }

    /// No program is started to register (#314): the apply path goes
    /// through the registry API only.
    #[test]
    fn windows_apply_starts_no_process() {
        let src = include_str!("shellreg.rs");
        let start = src.find("pub fn reg_op(").unwrap();
        let end = src.find("#[cfg(test)]").unwrap();
        let body = &src[start..end];
        assert!(body.contains("pub fn windows_apply("));
        for needle in ["Command", "process::", "spawn", "reg_exe"] {
            assert!(!body.contains(needle), "{needle} in the apply path");
        }
    }

    /// Writes real per-user keys, so only on CI runners (throwaway VMs).
    /// Reads them back through the API: "Text³" arrives intact.
    #[cfg(windows)]
    #[test]
    fn windows_registry_round_trip_on_ci() {
        use text3_platform::registry;
        if std::env::var_os("CI").is_none() {
            return;
        }
        let exe = Path::new(r"C:\Temp\text3-test\text3.exe");
        windows_apply(exe, true).unwrap();
        let get = |k: &str, n: Option<&str>| registry::get_string(k, n).unwrap();
        assert_eq!(
            get(r"Software\Classes\*\shell\Text3\command", None).as_deref(),
            Some(r#""C:\Temp\text3-test\text3.exe" "%1""#)
        );
        assert_eq!(
            get(
                r"Software\Classes\Applications\text3.exe",
                Some("FriendlyAppName")
            )
            .as_deref(),
            Some("Text³")
        );
        assert_eq!(
            get(
                crate::defaults::WINDOWS_CAPABILITIES,
                Some("ApplicationName")
            )
            .as_deref(),
            Some("Text³")
        );
        assert_eq!(
            get(r"Software\Classes\*\shell\Text3", None).as_deref(),
            Some("Edit with Text³")
        );
        assert!(registry::key_exists(r"Software\Classes\.txt\OpenWithProgids").unwrap());
        windows_apply(exe, false).unwrap();
        assert!(!registry::key_exists(r"Software\Classes\*\shell\Text3").unwrap());
        assert!(!registry::key_exists(r"Software\Classes\Applications\text3.exe").unwrap());
        assert!(!registry::key_exists(r"Software\Text3").unwrap());
        assert_eq!(
            get(
                r"Software\RegisteredApplications",
                Some(crate::defaults::WINDOWS_REGISTERED_NAME)
            ),
            None
        );
        // Unregistering twice is fine: deletions are best effort.
        windows_apply(exe, false).unwrap();
        // Another program's Applications\text3.exe stays.
        let other = r"Software\Classes\Applications\text3.exe";
        registry::set(
            other,
            Some("FriendlyAppName"),
            registry::Value::String("Other"),
        )
        .unwrap();
        windows_apply(exe, false).unwrap();
        assert!(registry::key_exists(other).unwrap());
        registry::delete_key(other).unwrap();
    }

    #[test]
    fn unregister_keeps_other_programs_applications_key() {
        let key = r"Software\Classes\Applications\text3.exe";
        assert!(!foreign_app_key(key, Some("Text³")));
        assert!(foreign_app_key(key, Some("Other editor")));
        assert!(foreign_app_key(key, None));
        // The earlier versions' key goes whatever it says.
        assert!(!foreign_app_key(
            r"Software\Classes\Applications\sanain.exe",
            Some("Sanain")
        ));
        assert!(!foreign_app_key(r"Software\Classes\*\shell\Text3", None));
    }

    /// A path that is not Unicode is refused before anything is written.
    #[cfg(unix)]
    #[test]
    fn register_refuses_a_non_unicode_path() {
        use std::os::unix::ffi::OsStrExt;
        let exe = Path::new(std::ffi::OsStr::from_bytes(b"/opt/t\xffx/text3.exe"));
        let e = windows_apply(exe, true).unwrap_err();
        assert_eq!(e.kind(), std::io::ErrorKind::InvalidInput);
    }
}
