//! Default apps (#164): make Text³ the application that opens chosen
//! groups of file types, as far as each platform allows.
//!
//! - macOS: Launch Services, per content type (UTI), for the user; the
//!   system may ask for confirmation. Only from Text³.app.
//! - Linux and other freedesktop systems: the desktop entry is written
//!   (as `--register` does), then `xdg-mime default` per MIME type;
//!   `xdg-mime` by its full path, and without it the feature is reported
//!   unavailable.
//! - Windows: apps may not set defaults (the user's choice is protected).
//!   `--register` declares Text³ as a capable handler per extension
//!   ([`windows_reg_commands`]) and Windows Settings › Default apps is
//!   opened on Text³'s page for the user to confirm each type.
//!
//! Nothing here runs without the user asking: the first-start offer and
//! the Settings button call [`apply`].

use std::path::{Path, PathBuf};

use crate::shellreg;

/// `CFBundleIdentifier` in packaging/macos/Info.plist (kept from earlier versions, docs/COMPATIBILITY.md).
pub const MAC_BUNDLE_ID: &str = "io.github.zanttux.sanain";

/// Windows ProgID for documents Text³ opens.
pub const WINDOWS_PROGID: &str = "Text3.Document";
/// Resource id of the document icon in text3.exe (packaging/windows/text3.rc);
/// the ProgID's `DefaultIcon` names it as `"exe",-2`.
pub const WINDOWS_DOCUMENT_ICON_ID: u16 = 2;
/// Windows capabilities key (HKCU) listed in `RegisteredApplications`.
pub const WINDOWS_CAPABILITIES: &str = r"Software\Text3\Capabilities";
/// Value name in `RegisteredApplications`; also the Settings deep link.
pub const WINDOWS_REGISTERED_NAME: &str = "Text3";

/// A group of related file types the user turns on or off together.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Group {
    PlainText,
    Markdown,
    Code,
    Data,
    Web,
}

impl Group {
    pub const ALL: [Group; 5] = [
        Group::PlainText,
        Group::Markdown,
        Group::Code,
        Group::Data,
        Group::Web,
    ];

    /// Stable ASCII name (settings, command line).
    pub fn id(self) -> &'static str {
        match self {
            Group::PlainText => "plain",
            Group::Markdown => "markdown",
            Group::Code => "code",
            Group::Data => "data",
            Group::Web => "web",
        }
    }

    pub fn from_id(id: &str) -> Option<Group> {
        Group::ALL.into_iter().find(|g| g.id() == id)
    }

    /// Message id of the group's label.
    pub fn label_id(self) -> &'static str {
        match self {
            Group::PlainText => "default-apps-plain",
            Group::Markdown => "default-apps-markdown",
            Group::Code => "default-apps-code",
            Group::Data => "default-apps-data",
            Group::Web => "default-apps-web",
        }
    }

    /// Ticked in the first-start offer. Web pages are not: most people
    /// want them to open in the browser.
    pub fn preselected(self) -> bool {
        self != Group::Web
    }

    /// File name extensions, without the dot (Windows; shown as examples).
    pub fn extensions(self) -> &'static [&'static str] {
        match self {
            Group::PlainText => &["txt", "text", "log"],
            Group::Markdown => &["md", "markdown"],
            Group::Code => &[
                "c", "h", "cpp", "hpp", "cc", "cs", "go", "java", "py", "rb", "rs", "sh", "bash",
                "zsh", "ps1", "lua", "sql", "diff", "patch",
            ],
            Group::Data => &[
                "json", "xml", "yaml", "yml", "toml", "csv", "tsv", "ini", "cfg", "conf",
            ],
            Group::Web => &["html", "htm", "css", "js", "mjs", "ts"],
        }
    }

    /// MIME types (freedesktop). The first one is checked for the status.
    pub fn mime_types(self) -> &'static [&'static str] {
        match self {
            Group::PlainText => &["text/plain", "text/x-log"],
            Group::Markdown => &["text/markdown", "text/x-markdown"],
            Group::Code => &[
                "text/x-csrc",
                "text/x-chdr",
                "text/x-c++src",
                "text/x-c++hdr",
                "text/x-csharp",
                "text/x-go",
                "text/x-java",
                "text/x-python",
                "text/x-python3",
                "text/x-ruby",
                "text/rust",
                "text/x-shellscript",
                "application/x-shellscript",
                "text/x-lua",
                "application/sql",
                "text/x-patch",
                "text/x-diff",
            ],
            Group::Data => &[
                "application/json",
                "application/xml",
                "text/xml",
                "application/x-yaml",
                "application/yaml",
                "application/toml",
                "text/csv",
                "text/tab-separated-values",
            ],
            Group::Web => &[
                "text/html",
                "text/css",
                "text/javascript",
                "application/javascript",
                "text/x-typescript",
            ],
        }
    }

    /// Content types declared by macOS itself (`.ts` is an MPEG transport
    /// stream there, so TypeScript is left out). The first one is checked
    /// for the status.
    pub fn utis(self) -> &'static [&'static str] {
        match self {
            Group::PlainText => &["public.plain-text", "com.apple.log"],
            Group::Markdown => &["net.daringfireball.markdown"],
            Group::Code => &[
                "public.source-code",
                "public.c-source",
                "public.c-header",
                "public.c-plus-plus-source",
                "public.c-plus-plus-header",
                "com.microsoft.c-sharp",
                "com.sun.java-source",
                "public.python-script",
                "public.ruby-script",
                "public.shell-script",
                "public.bash-script",
                "public.zsh-script",
                "public.patch-file",
            ],
            Group::Data => &[
                "public.json",
                "public.xml",
                "public.yaml",
                "public.toml",
                "public.comma-separated-values-text",
                "public.tab-separated-values-text",
                "com.microsoft.ini",
            ],
            Group::Web => &[
                "public.html",
                "public.css",
                "com.netscape.javascript-source",
            ],
        }
    }
}

/// The groups ticked by default.
pub fn preselected() -> Vec<Group> {
    Group::ALL.into_iter().filter(|g| g.preselected()).collect()
}

/// Groups from a comma-separated list of ids; unknown ids are an error.
pub fn parse_groups(list: &str) -> Result<Vec<Group>, String> {
    let mut out = Vec::new();
    for id in list.split(',').map(str::trim).filter(|s| !s.is_empty()) {
        let g = Group::from_id(id).ok_or_else(|| id.to_owned())?;
        if !out.contains(&g) {
            out.push(g);
        }
    }
    Ok(out)
}

/// What [`apply`] did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Applied {
    /// Text³ is now the default for these groups.
    Set,
    /// Windows Settings was opened for the user to confirm.
    OpenedSettings,
}

/// What the platform lets Text³ do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Support {
    /// Defaults are set directly (macOS from the app bundle, Linux).
    Direct,
    /// The user confirms in the system settings (Windows).
    SystemSettings,
    /// Not possible from this copy (macOS outside Text³.app, portable).
    Unavailable,
}

/// What Text³ can do for the executable at `exe`.
pub fn support(exe: &Path) -> Support {
    if crate::STORE || crate::settings::portable_root_for(exe).is_some() {
        // A portable copy leaves the system alone.
        Support::Unavailable
    } else if cfg!(windows) {
        Support::SystemSettings
    } else if cfg!(target_os = "macos") {
        if crate::settings::app_bundle_of(exe).is_some() {
            Support::Direct
        } else {
            Support::Unavailable
        }
    } else if xdg_mime().is_some() {
        Support::Direct
    } else {
        // Without xdg-utils there is no standard way to set defaults.
        Support::Unavailable
    }
}

/// Whether [`support`] is `Unavailable` only because xdg-utils is
/// missing (Linux and other freedesktop systems), so the window can say
/// what to install.
pub fn needs_xdg_utils(exe: &Path) -> bool {
    !cfg!(any(windows, target_os = "macos"))
        && !crate::STORE
        && crate::settings::portable_root_for(exe).is_none()
        && xdg_mime().is_none()
}

/// Folders searched for `xdg-mime`, in order (G6: by full path, not
/// through `PATH`).
pub const XDG_MIME_DIRS: [&str; 2] = ["/usr/bin", "/usr/local/bin"];

/// Full path of `xdg-mime` (freedesktop systems), `None` when xdg-utils
/// is not installed in [`XDG_MIME_DIRS`].
pub fn xdg_mime() -> Option<PathBuf> {
    xdg_mime_in(XDG_MIME_DIRS.iter().map(Path::new))
}

/// The first `xdg-mime` file in `dirs`.
pub fn xdg_mime_in<'a>(dirs: impl IntoIterator<Item = &'a Path>) -> Option<PathBuf> {
    tool_in("xdg-mime", dirs)
}

/// The first file called `name` in `dirs` (programs by full path, G6).
pub fn tool_in<'a>(name: &str, dirs: impl IntoIterator<Item = &'a Path>) -> Option<PathBuf> {
    dirs.into_iter().map(|d| d.join(name)).find(|p| p.is_file())
}

/// The running executable, canonical and without Windows' `\\?\`.
pub fn current_exe() -> std::io::Result<PathBuf> {
    std::env::current_exe()
        .and_then(|p| p.canonicalize())
        .map(|p| shellreg::plain_path(&p))
}

/// Make Text³ the default for `groups` (or, on Windows, register and
/// open Settings). `exe` is the running executable.
pub fn apply(exe: &Path, groups: &[Group]) -> std::io::Result<Applied> {
    match support(exe) {
        Support::Unavailable => Err(std::io::Error::other(
            "this copy of Text³ cannot change the default apps",
        )),
        Support::SystemSettings => {
            shellreg::windows_apply(exe, true)?;
            open_windows_settings()?;
            Ok(Applied::OpenedSettings)
        }
        Support::Direct if cfg!(target_os = "macos") => {
            let mut failed = Vec::new();
            for uti in groups.iter().flat_map(|g| g.utis()) {
                if let Err(e) = text3_platform::set_default_editor(uti, MAC_BUNDLE_ID) {
                    failed.push(format!("{uti}: {e}"));
                }
            }
            // Types the system does not know fail; the group's main type
            // must succeed.
            let main_failed = groups.iter().any(|g| {
                failed
                    .iter()
                    .any(|f| f.starts_with(&format!("{}:", g.utis()[0])))
            });
            if main_failed {
                return Err(std::io::Error::other(failed.join("; ")));
            }
            Ok(Applied::Set)
        }
        Support::Direct => {
            let xdg_mime = xdg_mime().ok_or_else(|| std::io::Error::other("xdg-mime not found"))?;
            shellreg::register_freedesktop(exe, None)?;
            let status = std::process::Command::new(xdg_mime)
                .args(xdg_mime_args(groups))
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .status()?;
            if status.success() {
                Ok(Applied::Set)
            } else {
                Err(std::io::Error::other("xdg-mime default failed"))
            }
        }
    }
}

/// `xdg-mime default <entry> <mime…>` arguments for `groups`.
pub fn xdg_mime_args(groups: &[Group]) -> Vec<String> {
    let mut args = vec!["default".to_owned(), shellreg::DESKTOP_FILE.to_owned()];
    args.extend(
        groups
            .iter()
            .flat_map(|g| g.mime_types())
            .map(|m| (*m).to_owned()),
    );
    args
}

/// Whether Text³ is already the default for the group's main type.
/// `None` when the platform does not say (Windows) or for a copy that
/// cannot change defaults. Starts `xdg-mime` on Linux: call it off the
/// UI thread ([`current_defaults`]).
pub fn is_default(exe: &Path, group: Group) -> Option<bool> {
    if support(exe) != Support::Direct {
        return None;
    }
    if cfg!(target_os = "macos") {
        let id = text3_platform::default_editor(group.utis()[0]);
        Some(id.is_some_and(|id| id.eq_ignore_ascii_case(MAC_BUNDLE_ID)))
    } else {
        let out = std::process::Command::new(xdg_mime()?)
            .args(["query", "default", group.mime_types()[0]])
            .stdin(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .output()
            .ok()?;
        Some(String::from_utf8_lossy(&out.stdout).trim() == shellreg::DESKTOP_FILE)
    }
}

/// [`is_default`] for every group, in [`Group::ALL`] order.
pub fn current_defaults(exe: &Path) -> [Option<bool>; 5] {
    Group::ALL.map(|g| is_default(exe, g))
}

/// Windows Settings › Default apps, on Text³'s page (Windows 11; Windows
/// 10 opens the general page).
pub fn windows_settings_uri() -> String {
    format!("ms-settings:defaultapps?registeredAppUser={WINDOWS_REGISTERED_NAME}")
}

/// The System32 program that opens [`windows_settings_uri`]: the shell's
/// URL handler (ShellExecute), as Win+R would. explorer.exe opens nothing
/// for an ms-settings URI with a query (`?registeredAppUser=`), checked on
/// Windows 11 (#316).
pub const WINDOWS_SETTINGS_OPENER: &str = "rundll32.exe";

/// The arguments for [`WINDOWS_SETTINGS_OPENER`]. rundll32 hands the rest
/// of its command line to `FileProtocolHandler` unparsed, so neither
/// argument may need quoting (a quoted URI would arrive with its quotes).
pub fn windows_settings_args() -> [String; 2] {
    [
        "url.dll,FileProtocolHandler".to_owned(),
        windows_settings_uri(),
    ]
}

fn open_windows_settings() -> std::io::Result<()> {
    // By full path: a bare name is looked up next to text3.exe first (G6).
    let opener =
        text3_platform::system_program(WINDOWS_SETTINGS_OPENER, text3_platform::SystemDir::System)
            .ok_or_else(|| std::io::Error::other("the Windows system folder was not found"))?;
    std::process::Command::new(opener)
        .args(windows_settings_args())
        .spawn()
        .map(|_| ())
}

/// Every extension of every group (Windows registers them all).
pub fn all_extensions() -> impl Iterator<Item = &'static str> {
    Group::ALL
        .into_iter()
        .flat_map(|g| g.extensions().iter().copied())
}

/// `reg.exe`-style argument lists ([`shellreg::reg_op`]) that declare (`register`) or remove Text³ as
/// a capable handler: the ProgID, an `OpenWithProgids` entry per
/// extension, the capabilities and the `RegisteredApplications` entry.
/// Never touches `UserChoice`, so no default changes without the user.
pub fn windows_reg_commands(exe: &str, register: bool) -> Vec<Vec<String>> {
    let s = |v: &[&str]| v.iter().map(|x| (*x).to_owned()).collect::<Vec<_>>();
    let progid = format!(r"HKCU\Software\Classes\{WINDOWS_PROGID}");
    let caps = format!(r"HKCU\{WINDOWS_CAPABILITIES}");
    let app_root = r"HKCU\Software\Text3";
    let registered = r"HKCU\Software\RegisteredApplications";
    let open_with = |ext: &str| format!(r"HKCU\Software\Classes\.{ext}\OpenWithProgids");
    if !register {
        let mut cmds = vec![
            s(&["delete", &progid, "/f"]),
            s(&["delete", app_root, "/f"]),
            s(&["delete", registered, "/v", WINDOWS_REGISTERED_NAME, "/f"]),
        ];
        cmds.extend(
            all_extensions().map(|e| s(&["delete", &open_with(e), "/v", WINDOWS_PROGID, "/f"])),
        );
        return cmds;
    }
    let command = format!("\"{exe}\" \"%1\"");
    // A negative index is a resource id: the document icon, not the program's.
    let icon = format!("\"{exe}\",-{WINDOWS_DOCUMENT_ICON_ID}");
    let mut cmds = vec![
        s(&["add", &progid, "/ve", "/d", "Text document", "/f"]),
        s(&[
            "add",
            &progid,
            "/v",
            "FriendlyTypeName",
            "/d",
            "Text³",
            "/f",
        ]),
        s(&[
            "add",
            &format!(r"{progid}\DefaultIcon"),
            "/ve",
            "/d",
            &icon,
            "/f",
        ]),
        s(&[
            "add",
            &format!(r"{progid}\shell\open\command"),
            "/ve",
            "/d",
            &command,
            "/f",
        ]),
        s(&["add", &caps, "/v", "ApplicationName", "/d", "Text³", "/f"]),
        s(&[
            "add",
            &caps,
            "/v",
            "ApplicationDescription",
            "/d",
            "Native text editor",
            "/f",
        ]),
        s(&[
            "add",
            registered,
            "/v",
            WINDOWS_REGISTERED_NAME,
            "/d",
            WINDOWS_CAPABILITIES,
            "/f",
        ]),
    ];
    for ext in all_extensions() {
        cmds.push(s(&[
            "add",
            &format!(r"{caps}\FileAssociations"),
            "/v",
            &format!(".{ext}"),
            "/d",
            WINDOWS_PROGID,
            "/f",
        ]));
        cmds.push(s(&[
            "add",
            &open_with(ext),
            "/v",
            WINDOWS_PROGID,
            "/t",
            "REG_NONE",
            "/f",
        ]));
    }
    cmds
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_round_trip_and_parse() {
        for g in Group::ALL {
            assert_eq!(Group::from_id(g.id()), Some(g));
            assert!(!g.extensions().is_empty() && !g.mime_types().is_empty());
            assert!(!g.utis().is_empty());
        }
        assert_eq!(
            parse_groups("plain, code,plain"),
            Ok(vec![Group::PlainText, Group::Code])
        );
        assert_eq!(parse_groups("plain,pdf"), Err("pdf".to_owned()));
        assert_eq!(parse_groups(""), Ok(vec![]));
        assert!(!preselected().contains(&Group::Web));
        assert_eq!(preselected().len(), 4);
    }

    /// `xdg-mime default` only takes types the desktop entry lists.
    #[test]
    fn desktop_entry_lists_every_group_type() {
        for m in Group::ALL.iter().flat_map(|g| g.mime_types()) {
            assert!(
                shellreg::MIME_TYPES.contains(m),
                "{m} missing from MIME_TYPES"
            );
        }
        let args = xdg_mime_args(&[Group::Markdown]);
        assert_eq!(
            args,
            [
                "default",
                shellreg::DESKTOP_FILE,
                "text/markdown",
                "text/x-markdown"
            ]
        );
    }

    /// The bundle id must match the one in Info.plist.
    #[test]
    fn mac_bundle_id_matches_info_plist() {
        let plist = include_str!("../../../packaging/macos/Info.plist");
        assert!(plist.contains(&format!(
            "<key>CFBundleIdentifier</key><string>{MAC_BUNDLE_ID}</string>"
        )));
    }

    #[test]
    fn extensions_unique_lowercase() {
        let all: Vec<_> = all_extensions().collect();
        let mut dedup = all.clone();
        dedup.sort_unstable();
        dedup.dedup();
        assert_eq!(all.len(), dedup.len(), "an extension is in two groups");
        assert!(all.iter().all(|e| {
            e.chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        }));
    }

    #[test]
    fn windows_commands_only_declare() {
        let exe = r"C:\Apps\Text3\text3.exe";
        let add = windows_reg_commands(exe, true);
        assert!(
            add.iter().all(|c| c[1].starts_with(r"HKCU\")),
            "per user only"
        );
        assert!(
            add.iter().all(|c| !c[1].contains("UserChoice")),
            "never the protected choice"
        );
        assert!(add.iter().any(|c| c.contains(&format!("\"{exe}\" \"%1\""))));
        let txt = add
            .iter()
            .find(|c| c[1] == r"HKCU\Software\Classes\.txt\OpenWithProgids")
            .unwrap();
        assert_eq!(txt[3], WINDOWS_PROGID);
        assert!(
            add.iter()
                .any(|c| c[1] == r"HKCU\Software\RegisteredApplications"
                    && c.contains(&WINDOWS_CAPABILITIES.to_owned()))
        );
        let undo = windows_reg_commands(exe, false);
        assert!(undo.iter().all(|c| c[0] == "delete"));
        // Removing only Text³'s value, never the extension keys themselves.
        assert!(
            undo.iter()
                .any(|c| c[1] == r"HKCU\Software\Classes\.txt\OpenWithProgids" && c[2] == "/v")
        );
        assert!(!undo.iter().any(|c| c[1] == r"HKCU\Software\Classes\.txt"));
        assert_eq!(
            windows_settings_uri(),
            "ms-settings:defaultapps?registeredAppUser=Text3"
        );
    }

    /// Files Text³ opens by default show the document icon (resource 2
    /// in packaging/windows/text3.rc), not the program icon (#725).
    #[test]
    fn windows_file_icon_is_the_document_resource() {
        let exe = r"C:\Apps\Text3\text3.exe";
        let add = windows_reg_commands(exe, true);
        let icon = add
            .iter()
            .find(|c| c[1] == format!(r"HKCU\Software\Classes\{WINDOWS_PROGID}\DefaultIcon"))
            .unwrap();
        assert_eq!(icon[4], format!("\"{exe}\",-{WINDOWS_DOCUMENT_ICON_ID}"));
        let rc = include_str!("../../../packaging/windows/text3.rc");
        assert!(
            rc.lines().any(|l| l.trim()
                == format!("{WINDOWS_DOCUMENT_ICON_ID} ICON \"../icons/text3-document.ico\"")),
            "text3.rc embeds the document icon as resource {WINDOWS_DOCUMENT_ICON_ID}"
        );
    }

    /// Open Windows Settings goes through the shell's URL handler, not
    /// explorer.exe, which ignores the query (#316); the arguments reach
    /// rundll32 verbatim.
    #[test]
    fn windows_settings_open_through_the_url_handler() {
        assert_eq!(WINDOWS_SETTINGS_OPENER, "rundll32.exe");
        let args = windows_settings_args();
        assert_eq!(
            args,
            [
                "url.dll,FileProtocolHandler".to_owned(),
                "ms-settings:defaultapps?registeredAppUser=Text3".to_owned(),
            ]
        );
        // Rust quotes an argument with a space, tab or quote, or an empty
        // one; rundll32 would pass such quotes on to the handler.
        for a in &args {
            assert!(!a.is_empty());
            assert!(!a.contains([' ', '\t', '"']), "{a:?}");
        }
        // The registered name is the URI's last part, unescaped.
        assert!(
            WINDOWS_REGISTERED_NAME
                .chars()
                .all(|c| c.is_ascii_alphanumeric())
        );
    }

    #[test]
    fn portable_and_unbundled_copies_leave_the_system_alone() {
        let d = tempfile::tempdir().unwrap();
        let exe = d.path().join("text3");
        std::fs::write(d.path().join(crate::settings::PORTABLE_MARKER), "").unwrap();
        assert_eq!(support(&exe), Support::Unavailable);
        assert_eq!(is_default(&exe, Group::PlainText), None);
        assert!(apply(&exe, &[Group::PlainText]).is_err());
        let loose = Path::new("/opt/text3/text3");
        if crate::STORE {
            // The App Store build never changes system defaults.
            assert_eq!(support(loose), Support::Unavailable);
        } else if cfg!(target_os = "macos") {
            assert_eq!(support(loose), Support::Unavailable);
            assert_eq!(
                support(Path::new("/Applications/Text³.app/Contents/MacOS/text3")),
                Support::Direct
            );
        } else if cfg!(windows) {
            assert_eq!(support(loose), Support::SystemSettings);
        } else {
            // Only where xdg-utils is installed (#319).
            let want = if xdg_mime().is_some() {
                Support::Direct
            } else {
                Support::Unavailable
            };
            assert_eq!(support(loose), want);
        }
    }

    /// xdg-mime by full path: /usr/bin first, then /usr/local/bin, never
    /// a bare name looked up on PATH (#319).
    #[test]
    fn xdg_mime_by_full_path() {
        let d = tempfile::tempdir().unwrap();
        let (usr, local) = (d.path().join("usr-bin"), d.path().join("local-bin"));
        std::fs::create_dir_all(&usr).unwrap();
        std::fs::create_dir_all(&local).unwrap();
        let dirs = || [usr.as_path(), local.as_path()];
        assert_eq!(xdg_mime_in(dirs()), None, "absent: unavailable");
        std::fs::write(local.join("xdg-mime"), "").unwrap();
        assert_eq!(xdg_mime_in(dirs()), Some(local.join("xdg-mime")));
        std::fs::write(usr.join("xdg-mime"), "").unwrap();
        assert_eq!(xdg_mime_in(dirs()), Some(usr.join("xdg-mime")), "order");
        // A folder of that name is not the program.
        let other = d.path().join("other");
        std::fs::create_dir_all(other.join("xdg-mime")).unwrap();
        assert_eq!(xdg_mime_in([other.as_path()]), None);
        assert_eq!(XDG_MIME_DIRS, ["/usr/bin", "/usr/local/bin"]);
        if let Some(p) = xdg_mime() {
            assert!(p.is_absolute());
        }
    }
}
