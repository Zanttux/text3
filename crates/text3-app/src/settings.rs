//! User settings, stored as a small versioned text file.
//!
//! Format: first line `text3-settings 1` (the earlier versions'
//! header, [`LEGACY_HEADER`], is read the same way), then `key=value` lines. Unknown
//! keys and invalid values are ignored (the default is kept), so files from
//! newer versions or hand edits never prevent startup.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

const HEADER: &str = "text3-settings 1";
/// The header written by earlier versions (docs/COMPATIBILITY.md).
const LEGACY_HEADER: &str = "sanain-settings 1";

pub const FONT_SIZE_MIN: f32 = 8.0;
pub const FONT_SIZE_MAX: f32 = 40.0;
pub const FONT_SIZE_DEFAULT: f32 = 14.0;

/// Which builds the update check looks for (#295, D38).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum UpdateChannel {
    /// No automatic check (the default: no network use without the
    /// user's choice).
    #[default]
    Off,
    /// Versioned releases (`v*` tags).
    Stable,
    /// The rolling `nightly` pre-release, built from every push to main.
    Nightly,
}

impl UpdateChannel {
    pub const ALL: [UpdateChannel; 3] = [Self::Off, Self::Stable, Self::Nightly];

    pub fn id(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Stable => "stable",
            Self::Nightly => "nightly",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|c| c.id() == id)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeChoice {
    System,
    Light,
    Dark,
    HighContrast,
    /// Black on white (#246); `HighContrast` is the dark one.
    HighContrastLight,
}

/// Name of the marker file that turns on portable mode.
pub const PORTABLE_MARKER: &str = "text3-portable";
/// The marker's name in earlier versions; still honoured, so a portable
/// folder from an earlier version keeps its data folder.
pub const LEGACY_PORTABLE_MARKER: &str = "sanain-portable";

/// Portable mode: with a `text3-portable` (or [`LEGACY_PORTABLE_MARKER`]) file next
/// to the executable (or next to Text³.app on macOS), settings, recovery
/// and history live in a `data` folder beside it instead of the user
/// profile.
pub fn portable_root() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    portable_root_for(&exe)
}

/// [`portable_root`] for a given executable path.
pub fn portable_root_for(exe: &std::path::Path) -> Option<PathBuf> {
    let dir = exe.parent()?;
    // Text³.app/Contents/MacOS/text3 → the folder holding Text³.app.
    let bundle_parent = app_bundle_of(exe).and_then(|app| app.parent());
    [Some(dir), bundle_parent]
        .into_iter()
        .flatten()
        .find(|d| d.join(PORTABLE_MARKER).is_file() || d.join(LEGACY_PORTABLE_MARKER).is_file())
        .map(|d| d.join("data"))
}

/// Microsoft Store (MSIX) build: settings and recovery live in the
/// package's own `LocalState` folder. Windows would otherwise redirect
/// writes under `%APPDATA%` into a private copy that Explorer cannot see,
/// so Open Themes Folder and similar commands would show an empty folder.
/// Uninstalling the package removes the folder. `None` elsewhere.
pub fn package_root() -> Option<PathBuf> {
    if !(crate::STORE && cfg!(windows)) {
        return None;
    }
    let family = text3_platform::package_family_name()?;
    package_root_in(&PathBuf::from(std::env::var_os("LOCALAPPDATA")?), &family)
}

/// [`package_root`] for a given `%LOCALAPPDATA%` and package family name.
pub fn package_root_in(local_app_data: &std::path::Path, family: &str) -> Option<PathBuf> {
    // A family name is `<name>_<publisher hash>`: no separators or dots.
    let plain = !family.is_empty()
        && family
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-' || c == '.')
        && !family.contains("..");
    plain.then(|| {
        local_app_data
            .join("Packages")
            .join(family)
            .join("LocalState")
    })
}

/// The macOS app bundle (`….app`) holding `exe`, if it runs from one
/// (`….app/Contents/MacOS/<exe>`). Only the path is looked at.
pub fn app_bundle_of(exe: &std::path::Path) -> Option<&std::path::Path> {
    exe.parent()
        .filter(|d| d.ends_with("MacOS"))
        .and_then(|d| d.parent())
        .filter(|c| c.ends_with("Contents"))
        .and_then(|c| c.parent())
        .filter(|app| app.extension().is_some_and(|e| e == "app"))
}

/// The per-user configuration folder named `name` on this platform.
fn platform_config_dir(name: &str) -> Option<PathBuf> {
    let env = |k: &str| {
        std::env::var_os(k)
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
    };
    if cfg!(target_os = "macos") {
        env("HOME").map(|h| h.join("Library/Application Support").join(name))
    } else if cfg!(windows) {
        env("APPDATA").map(|d| d.join(name))
    } else {
        env("XDG_CONFIG_HOME")
            .or_else(|| env("HOME").map(|h| h.join(".config")))
            .map(|d| d.join(name))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    /// Editor font size in points.
    pub font_size: f32,
    /// Columns per indentation level (1–16).
    pub tab_width: u8,
    /// Tab key inserts spaces instead of a tab character.
    pub insert_spaces: bool,
    pub theme: ThemeChoice,
    /// Reopen the previous session's files when started without arguments.
    pub restore_session: bool,
    /// Hot exit: quitting keeps unsaved and untitled tabs (in the recovery
    /// folder) instead of asking about each; they come back at the next
    /// start even when `restore_session` is off.
    pub hot_exit: bool,
    /// UI language as a BCP 47 tag; `None` follows the system.
    pub locale: Option<String>,
    pub keymap: crate::keymap::Keymap,
    /// Check GitHub once a day for a newer build on this channel (off by
    /// default: no network use without the user's choice). Earlier
    /// versions' `check_updates=true` reads as [`UpdateChannel::Stable`].
    pub update_channel: UpdateChannel,
    /// Unix time of the last automatic update check.
    pub last_update_check: u64,
    /// Keep a local copy of each saved version (docs/PRIVACY).
    pub local_history: bool,
    /// Soft-wrap long lines to the window width.
    pub word_wrap: bool,
    /// A minimap at the right edge of each editor pane.
    pub minimap: bool,
    /// Spaces, tabs and line ends are shown in the text (#1130).
    pub invisibles: bool,
    /// A thin line after a column (#1136), and which: 1 to 500.
    pub column_guide: bool,
    /// Lines that show the depth of indentation (#1157).
    pub indent_guides: bool,
    /// A bar of its colour under a colour value (#1158).
    pub color_swatches: bool,
    pub guide_column: u16,
    /// Key mode Vim (#959; off = Standard, the default): the modal key
    /// layer of `text3_core::vim`, in the editor only.
    pub vim_keys: bool,
    /// Lines changed since the last commit are marked in the gutter of
    /// files in a Git work tree (#466; on by default).
    pub change_marks: bool,
    /// Word suggestions open by themselves while typing in code,
    /// configuration and data files (#465).
    pub suggest_words: bool,
    /// Typing a bracket or quote in code closes it, or puts it around the
    /// selection (#1132).
    pub close_pairs: bool,
    /// Find in Folder searches, and Go to Anything lists, ignored files and
    /// build folders too (#1137).
    pub search_ignored: bool,
    /// Save named files on leaving them and after a pause (#1138).
    pub auto_save: bool,
    /// Other places of a selected word are outlined (#1135).
    pub mark_word: bool,
    /// Editor font family; `None` uses the built-in monospace font.
    pub editor_font: Option<String>,
    /// A bundled or user colour theme (its id) replacing `theme`.
    pub color_theme: Option<String>,
    /// An icon pack (its folder name in `icons`) replacing the built-in
    /// icons (#937); `None` keeps them.
    pub icon_pack: Option<String>,
    /// Show the character and word count in the status bar.
    pub show_counts: bool,
    /// The built-in example recipes are listed in the palette and Run
    /// Recipe… (#1028; on by default).
    pub show_example_recipes: bool,
    /// The first-start offer to become the default app was answered
    /// (or `--default-apps` was run), so it is not shown again (#164).
    pub default_apps_asked: bool,
    /// The first-start question about update checks was answered (#295);
    /// separate from `default_apps_asked`, so people who answered the
    /// default-apps offer before it existed see it once.
    pub updates_asked: bool,
    /// The version the one-time support note last had its turn in (#917).
    pub support_note_seen_version: Option<String>,
    /// The support note is off ("Don't show this again", Settings).
    pub support_note_off: bool,
    /// The project folder: the folder sidebar's, Find in Folder's and
    /// Go to Anything's (roadmap: folder sidebar).
    pub project_folder: Option<PathBuf>,
    /// The folder sidebar is shown.
    pub sidebar_open: bool,
    /// ‹ › at the left of the tab strip scroll it by one tab while the
    /// tabs overflow (#550; off by default).
    pub tab_scroll_arrows: bool,
    /// Spell check language as the engine names it ("en_US", "fi");
    /// `None` matches the interface language.
    pub spelling_language: Option<String>,
    /// Extension packages the user turned off (#945).
    pub extensions_off: ExtensionsOff,
    /// The toolbar row above the tabs is shown (#548; off by default).
    pub toolbar_visible: bool,
    /// The toolbar's items ([`crate::toolbar`]); `None` is the default
    /// set, so a changed default reaches people who never customised it.
    pub toolbar_items: Option<Vec<String>>,
    pub toolbar_appearance: crate::toolbar::Appearance,
    /// The print dialog's Text³ options as last left there (#468); not in
    /// the Settings window.
    pub print: text3_platform::print::PrintOptions,
    /// The one-time "Go to Anything moved" notice is done (shown, or not
    /// needed). False for a settings file from before Mod+P printed, and
    /// on platforms where it does not print yet, so new installs see it
    /// only where Ctrl+P moves under them (#468).
    pub goto_moved_notice: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            font_size: FONT_SIZE_DEFAULT,
            tab_width: 4,
            insert_spaces: false,
            theme: ThemeChoice::System,
            restore_session: true,
            hot_exit: true,
            locale: None,
            keymap: crate::keymap::Keymap::default(),
            update_channel: UpdateChannel::Off,
            last_update_check: 0,
            local_history: true,
            word_wrap: true,
            invisibles: false,
            column_guide: false,
            indent_guides: true,
            color_swatches: true,
            guide_column: 80,
            minimap: false,
            vim_keys: false,
            change_marks: true,
            suggest_words: true,
            close_pairs: true,
            search_ignored: false,
            auto_save: false,
            mark_word: true,
            editor_font: None,
            color_theme: None,
            icon_pack: None,
            show_counts: true,
            show_example_recipes: true,
            default_apps_asked: false,
            updates_asked: false,
            support_note_seen_version: None,
            support_note_off: false,
            project_folder: None,
            sidebar_open: false,
            tab_scroll_arrows: false,
            spelling_language: None,
            extensions_off: ExtensionsOff::default(),
            toolbar_visible: false,
            toolbar_items: None,
            toolbar_appearance: Default::default(),
            print: text3_platform::print::PrintOptions::default(),
            // Only where Mod+P prints: a fresh install on a platform that
            // cannot print yet still learns of the move when it can.
            goto_moved_notice: text3_platform::print::available(),
        }
    }
}

/// Whether the one-time "Go to Anything moved" notice stays done: only
/// while Mod+P prints here. On Linux that depends on GTK 3 being
/// installed, so where it is gone Mod+P is Go to Anything again and the
/// notice is due for the next switch to Print (G1 on #468, finding 1).
fn notice_done(shown: bool, prints: bool) -> bool {
    shown && prints
}

/// What Settings › Extensions turned off (#945): all packages, or some by
/// their id. Nothing in a package that is off is used but its manifest.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ExtensionsOff {
    pub all: bool,
    pub ids: std::collections::BTreeSet<String>,
}

impl ExtensionsOff {
    /// Ids read from the settings file at most.
    const MAX: usize = 64;

    pub fn has(&self, id: &str) -> bool {
        self.all || self.ids.contains(id)
    }
}

impl Settings {
    /// Per-user configuration directory, e.g.
    /// `~/Library/Application Support/text3` on macOS. `TEXT3_CONFIG_DIR`
    /// (or its earlier name) and portable mode override it.
    pub fn default_dir() -> Option<PathBuf> {
        if let Some(d) = crate::migrate::var_os("CONFIG_DIR") {
            return Some(PathBuf::from(d));
        }
        if let Some(root) = portable_root().or_else(package_root) {
            return Some(root.join("settings"));
        }
        platform_config_dir("text3")
    }

    /// Where earlier versions kept their settings (copied once by
    /// [`crate::migrate`]).
    pub fn legacy_default_dir() -> Option<PathBuf> {
        platform_config_dir(if cfg!(any(target_os = "macos", windows)) {
            "Sanain"
        } else {
            "sanain"
        })
    }

    pub fn encode(&self) -> String {
        let theme = match self.theme {
            ThemeChoice::System => "system",
            ThemeChoice::Light => "light",
            ThemeChoice::Dark => "dark",
            ThemeChoice::HighContrast => "high-contrast",
            ThemeChoice::HighContrastLight => "high-contrast-light",
        };
        let mut out = format!(
            "{HEADER}\nfont_size={}\ntab_width={}\ninsert_spaces={}\ntheme={theme}\nrestore_session={}\n",
            self.font_size, self.tab_width, self.insert_spaces, self.restore_session
        );
        if let Some(l) = &self.locale {
            out.push_str(&format!("locale={l}\n"));
        }
        out.push_str(&format!(
            "update_channel={}\ncheck_updates={}\nlast_update_check={}\nlocal_history={}\nword_wrap={}\nhot_exit={}\nshow_counts={}\ndefault_apps_asked={}\n",
            self.update_channel.id(),
            // Still written for earlier versions reading this file.
            self.update_channel != UpdateChannel::Off,
            self.last_update_check,
            self.local_history,
            self.word_wrap,
            self.hot_exit,
            self.show_counts,
            self.default_apps_asked
        ));
        if self.updates_asked {
            out.push_str("updates_asked=true\n");
        }
        if let Some(v) = &self.support_note_seen_version {
            out.push_str(&format!("support_note_seen_version={v}\n"));
        }
        if self.support_note_off {
            out.push_str("support_note_off=true\n");
        }
        if self.minimap {
            out.push_str("minimap=true\n");
        }
        if self.invisibles {
            out.push_str("invisible_characters=true\n");
        }
        if !self.mark_word {
            out.push_str("mark_selected_word=false\n");
        }
        if !self.indent_guides {
            out.push_str("indent_guides=false\n");
        }
        if !self.color_swatches {
            out.push_str("color_swatches=false\n");
        }
        if self.column_guide {
            out.push_str("column_guide=true\n");
        }
        if self.guide_column != 80 {
            out.push_str(&format!("guide_column={}\n", self.guide_column));
        }
        if self.vim_keys {
            out.push_str("key_mode=vim\n");
        }
        if !self.change_marks {
            out.push_str("change_marks=false\n");
        }
        if self.search_ignored {
            out.push_str("search_ignored=true\n");
        }
        if self.auto_save {
            out.push_str("auto_save=true\n");
        }
        if !self.close_pairs {
            out.push_str("close_pairs=false\n");
        }
        if !self.suggest_words {
            out.push_str("suggest_words=false\n");
        }
        if !self.show_example_recipes {
            out.push_str("show_example_recipes=false\n");
        }
        if let Some(f) = &self.editor_font {
            out.push_str(&format!("editor_font={f}\n"));
        }
        if let Some(t) = &self.color_theme {
            out.push_str(&format!("color_theme={t}\n"));
        }
        if let Some(p) = &self.icon_pack
            && !p.contains('\n')
        {
            out.push_str(&format!("icon_pack={p}\n"));
        }
        if let Some(p) = self.project_folder.as_ref().and_then(|p| p.to_str())
            && !p.contains('\n')
        {
            out.push_str(&format!("project_folder={p}\n"));
        }
        if self.sidebar_open {
            out.push_str("sidebar_open=true\n");
        }
        if self.tab_scroll_arrows {
            out.push_str("tab_scroll_arrows=true\n");
        }
        if let Some(l) = &self.spelling_language {
            out.push_str(&format!("spelling_language={l}\n"));
        }
        if self.extensions_off.all {
            out.push_str("extensions=false\n");
        }
        if !self.extensions_off.ids.is_empty() {
            let ids: Vec<&str> = self.extensions_off.ids.iter().map(String::as_str).collect();
            out.push_str(&format!("extensions_off={}\n", ids.join(",")));
        }
        if self.toolbar_visible {
            out.push_str("toolbar_visible=true\n");
        }
        if let Some(items) = &self.toolbar_items {
            out.push_str(&format!(
                "toolbar_items={}\n",
                crate::toolbar::encode(items)
            ));
        }
        use crate::toolbar::Display;
        match self.toolbar_appearance.display {
            Display::Icons => {}
            Display::IconsAndText => out.push_str("toolbar_display=icons-text\n"),
            Display::Text => out.push_str("toolbar_display=text\n"),
        }
        if self.toolbar_appearance.large {
            out.push_str("toolbar_large=true\n");
        }
        for (action, icon) in &self.toolbar_appearance.icons {
            out.push_str(&format!("toolbar_icon={action}:{icon}\n"));
        }
        let p = self.print;
        for (key, on) in [
            ("print_line_numbers", p.line_numbers),
            ("print_syntax_colors", p.syntax_colors),
            ("print_header_footer", p.header_footer),
        ] {
            if !on {
                out.push_str(&format!("{key}=false\n"));
            }
        }
        if self.goto_moved_notice {
            out.push_str("goto_moved_notice=1\n");
        }
        out.push_str(&self.keymap.encode());
        out
    }

    /// Parse settings; returns defaults for anything missing or invalid.
    /// `None` only if the header is wrong (a different or unknown format).
    pub fn decode(text: &str) -> Option<Self> {
        // A UTF-8 byte-order mark added by some editors is not part of the header.
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        let mut lines = text.lines();
        if !matches!(lines.next()?.trim(), HEADER | LEGACY_HEADER) {
            return None;
        }
        let mut s = Settings {
            // A file without the key was written before Mod+P printed.
            goto_moved_notice: false,
            ..Settings::default()
        };
        // `update_channel` wins over the earlier `check_updates`, in
        // whichever order they appear.
        let mut channel = None;
        let mut check_updates = false;
        for line in lines {
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            let v = v.trim();
            match k.trim() {
                "font_size" => {
                    if let Ok(x) = v.parse::<f32>()
                        && x.is_finite()
                    {
                        s.font_size = x.clamp(FONT_SIZE_MIN, FONT_SIZE_MAX);
                    }
                }
                "tab_width" => {
                    if let Ok(x) = v.parse::<u8>() {
                        s.tab_width = x.clamp(1, 16);
                    }
                }
                "insert_spaces" => s.insert_spaces = v.parse().unwrap_or(s.insert_spaces),
                "restore_session" => s.restore_session = v.parse().unwrap_or(s.restore_session),
                "theme" => {
                    s.theme = match v {
                        "light" => ThemeChoice::Light,
                        "dark" => ThemeChoice::Dark,
                        "high-contrast" => ThemeChoice::HighContrast,
                        "high-contrast-light" => ThemeChoice::HighContrastLight,
                        _ => ThemeChoice::System,
                    }
                }
                "locale" if !v.is_empty() && v.len() <= 35 => s.locale = Some(v.to_owned()),
                "update_channel" => channel = UpdateChannel::from_id(v).or(channel),
                "check_updates" => check_updates = v.parse().unwrap_or(false),
                "last_update_check" => s.last_update_check = v.parse().unwrap_or(0),
                "local_history" => s.local_history = v.parse().unwrap_or(true),
                "word_wrap" => s.word_wrap = v.parse().unwrap_or(true),
                "minimap" => s.minimap = v.parse().unwrap_or(false),
                "mark_selected_word" => s.mark_word = v.parse().unwrap_or(true),
                "indent_guides" => s.indent_guides = v.parse().unwrap_or(true),
                "color_swatches" => s.color_swatches = v.parse().unwrap_or(true),
                "column_guide" => s.column_guide = v.parse().unwrap_or(false),
                "guide_column" => {
                    s.guide_column = v.parse().map_or(80, |n: u16| n.clamp(1, 500));
                }
                "invisible_characters" => s.invisibles = v.parse().unwrap_or(false),
                "key_mode" => s.vim_keys = v == "vim",
                "change_marks" => s.change_marks = v.parse().unwrap_or(true),
                "auto_save" => s.auto_save = v.parse().unwrap_or(false),
                "search_ignored" => s.search_ignored = v.parse().unwrap_or(false),
                "close_pairs" => s.close_pairs = v.parse().unwrap_or(true),
                "suggest_words" => s.suggest_words = v.parse().unwrap_or(true),
                "hot_exit" => s.hot_exit = v.parse().unwrap_or(true),
                "show_counts" => s.show_counts = v.parse().unwrap_or(true),
                "show_example_recipes" => s.show_example_recipes = v.parse().unwrap_or(true),
                "default_apps_asked" => s.default_apps_asked = v.parse().unwrap_or(false),
                "updates_asked" => s.updates_asked = v.parse().unwrap_or(false),
                "support_note_seen_version" if !v.is_empty() && v.len() <= 40 => {
                    s.support_note_seen_version = Some(v.to_owned())
                }
                "support_note_off" => s.support_note_off = v.parse().unwrap_or(false),
                "editor_font" if !v.is_empty() && v.len() <= 200 => {
                    s.editor_font = Some(v.to_owned())
                }
                "color_theme" if !v.is_empty() && v.len() <= 200 => {
                    s.color_theme = Some(v.to_owned())
                }
                "icon_pack" if !v.is_empty() && v.len() <= 200 => s.icon_pack = Some(v.to_owned()),
                "project_folder" if !v.is_empty() && v.len() <= 4096 => {
                    s.project_folder = Some(PathBuf::from(v))
                }
                "sidebar_open" => s.sidebar_open = v.parse().unwrap_or(false),
                "tab_scroll_arrows" => s.tab_scroll_arrows = v.parse().unwrap_or(false),
                "print_line_numbers" => s.print.line_numbers = v.parse().unwrap_or(true),
                "print_syntax_colors" => s.print.syntax_colors = v.parse().unwrap_or(true),
                "print_header_footer" => s.print.header_footer = v.parse().unwrap_or(true),
                "goto_moved_notice" => s.goto_moved_notice = !v.is_empty(),
                "spelling_language" if !v.is_empty() && v.len() <= 35 => {
                    s.spelling_language = Some(v.to_owned())
                }
                "extensions" => s.extensions_off.all = v == "false",
                "extensions_off" => {
                    s.extensions_off.ids = v
                        .split(',')
                        .filter(|id| crate::extinstall::valid_id(id))
                        .take(ExtensionsOff::MAX)
                        .map(str::to_owned)
                        .collect();
                }
                "toolbar_visible" => s.toolbar_visible = v.parse().unwrap_or(false),
                "toolbar_display" => {
                    s.toolbar_appearance.display = match v {
                        "icons-text" => crate::toolbar::Display::IconsAndText,
                        "text" => crate::toolbar::Display::Text,
                        _ => crate::toolbar::Display::Icons,
                    }
                }
                "toolbar_large" => s.toolbar_appearance.large = v.parse().unwrap_or(false),
                "toolbar_icon" => s.toolbar_appearance.read_icon(v),
                "toolbar_items" => s.toolbar_items = Some(crate::toolbar::parse(v)),
                other => {
                    s.keymap.read_line(other, v);
                }
            }
        }
        s.update_channel = channel.unwrap_or(if check_updates {
            UpdateChannel::Stable
        } else {
            UpdateChannel::Off
        });
        s.goto_moved_notice = notice_done(s.goto_moved_notice, text3_platform::print::available());
        Some(s)
    }

    /// Take from `own` what belongs to one computer or one installation
    /// and does not travel in an exported settings file (#1139): paths,
    /// what was asked and shown, and the packages and icons installed.
    pub fn keep_own(&mut self, own: &Self) {
        self.last_update_check = own.last_update_check;
        self.default_apps_asked = own.default_apps_asked;
        self.updates_asked = own.updates_asked;
        self.support_note_seen_version = own.support_note_seen_version.clone();
        self.support_note_off = own.support_note_off;
        self.project_folder = own.project_folder.clone();
        self.sidebar_open = own.sidebar_open;
        self.icon_pack = own.icon_pack.clone();
        self.extensions_off = own.extensions_off.clone();
        self.goto_moved_notice = own.goto_moved_notice;
        self.print.preview = own.print.preview;
    }

    /// Load from `dir/settings`; defaults if missing or unreadable.
    pub fn load(dir: &Path) -> Self {
        fs::read_to_string(dir.join("settings"))
            .ok()
            .and_then(|t| Self::decode(&t))
            .unwrap_or_default()
    }

    /// Write `dir/settings`. If the file there cannot be read or decoded
    /// (bad UTF-8, a different or newer header), it is first copied to
    /// `settings.N.bak` with the same permissions, so saving never loses
    /// hand edits silently.
    pub fn save(&self, dir: &Path) -> io::Result<()> {
        fs::create_dir_all(dir)?;
        let path = dir.join("settings");
        if path.exists() && !Self::fully_readable(&path) {
            let perms = fs::metadata(&path)?.permissions();
            // `write_new` never replaces a file: a backup another window
            // takes first is skipped, and the next free number is used.
            let names = (1u64..).map(|n| dir.join(format!("settings.{n}.bak")));
            // Via a temporary file, so a copy cut short never leaves a
            // half-written backup behind; on failure the original stays.
            text3_io::write_new(dir, &fs::read(&path)?, Some(perms), names)?;
        }
        text3_io::write_linked(&path, self.encode().as_bytes(), None).map(|_| ())
    }

    /// Whether the file at `path` is UTF-8 with a header this version
    /// reads, so rewriting it from loaded settings loses nothing. An empty
    /// file (or one holding only a byte-order mark and whitespace) has
    /// nothing to lose.
    fn fully_readable(path: &Path) -> bool {
        fs::read(path)
            .ok()
            .and_then(|b| String::from_utf8(b).ok())
            .is_some_and(|t| {
                t.trim_start_matches('\u{feff}').trim().is_empty() || Self::decode(&t).is_some()
            })
    }

    /// Text inserted by the Tab key.
    pub fn indent(&self) -> String {
        if self.insert_spaces {
            " ".repeat(usize::from(self.tab_width))
        } else {
            "\t".to_owned()
        }
    }

    pub fn zoom(&mut self, step: f32) {
        self.font_size = (self.font_size + step).clamp(FONT_SIZE_MIN, FONT_SIZE_MAX);
    }
}

#[cfg(test)]
mod tests {

    /// #468: the print options round-trip, and the Go to Anything notice
    /// is due only for a settings file written before Mod+P printed.
    #[test]
    fn print_options_and_goto_notice() {
        let fresh = Settings::default();
        assert_eq!(fresh.goto_moved_notice, text3_platform::print::available());
        assert_eq!(Settings::decode(&fresh.encode()), Some(fresh.clone()));
        let old = Settings::decode(&format!("{HEADER}\nfont_size=14\n")).unwrap();
        assert!(!old.goto_moved_notice);
        assert_eq!(old.print, text3_platform::print::PrintOptions::default());
        let mut s = fresh;
        s.print.syntax_colors = false;
        s.print.header_footer = false;
        let back = Settings::decode(&s.encode()).unwrap();
        assert_eq!(back.print, s.print);
        assert_eq!(back.goto_moved_notice, s.goto_moved_notice);
    }

    /// G1 on #468 (finding 1): on Linux Mod+P prints only while GTK 3 is
    /// installed, so the notice is done only while it prints. A machine
    /// where Mod+P is Go to Anything again keeps the notice for the next
    /// time Mod+P switches to Print.
    #[test]
    fn goto_notice_is_done_only_where_it_prints() {
        assert!(notice_done(true, true));
        assert!(!notice_done(true, false), "GTK 3 removed: due again");
        assert!(!notice_done(false, true));
        assert!(!notice_done(false, false));
        let s = Settings::decode(&format!("{HEADER}\ngoto_moved_notice=1\n")).unwrap();
        assert_eq!(s.goto_moved_notice, text3_platform::print::available());
    }

    #[test]
    fn portable_marker() {
        let d = tempfile::tempdir().unwrap();
        let exe = d.path().join("text3");
        assert_eq!(portable_root_for(&exe), None);
        std::fs::write(d.path().join(PORTABLE_MARKER), "").unwrap();
        assert_eq!(portable_root_for(&exe), Some(d.path().join("data")));
        let mac = d.path().join("Text³.app/Contents/MacOS/text3");
        std::fs::create_dir_all(mac.parent().unwrap()).unwrap();
        assert_eq!(
            portable_root_for(&mac),
            Some(d.path().join("data")),
            "marker next to Text³.app"
        );
    }

    #[test]
    fn app_bundle_is_recognised_from_the_path() {
        let exe = std::path::Path::new("/Applications/Text³.app/Contents/MacOS/text3");
        assert_eq!(
            app_bundle_of(exe),
            Some(std::path::Path::new("/Applications/Text³.app"))
        );
        for plain in [
            "/usr/local/bin/text3",
            "/x/target/release/text3",
            "/x/Contents/MacOS/text3",
            "/x/Text³.app/MacOS/text3",
        ] {
            assert_eq!(app_bundle_of(std::path::Path::new(plain)), None, "{plain}");
        }
    }

    /// A portable folder from an earlier version keeps using its data.
    #[test]
    fn legacy_portable_marker() {
        let d = tempfile::tempdir().unwrap();
        let exe = d.path().join("text3");
        std::fs::write(d.path().join(LEGACY_PORTABLE_MARKER), "").unwrap();
        assert_eq!(portable_root_for(&exe), Some(d.path().join("data")));
    }

    #[test]
    fn new_and_legacy_folders_differ_only_in_name() {
        let (Some(new), Some(old)) = (platform_config_dir("text3"), Settings::legacy_default_dir())
        else {
            return; // no HOME/APPDATA in this environment
        };
        assert_eq!(new.parent(), old.parent());
        assert_eq!(new.file_name().unwrap(), "text3");
        assert!(old.ends_with("Sanain") || old.ends_with("sanain"));
    }
    use super::*;

    #[test]
    fn the_store_package_keeps_its_data_in_local_state() {
        let local = Path::new("/u/AppData/Local");
        assert_eq!(
            package_root_in(local, "Text3_1a2b3c4d5e6f7"),
            Some(local.join("Packages/Text3_1a2b3c4d5e6f7/LocalState"))
        );
        for odd in ["", "..", "a/b", "a\\b", "x..y"] {
            assert_eq!(package_root_in(local, odd), None, "{odd:?}");
        }
        // Not packaged (tests run from a plain executable).
        assert_eq!(package_root(), None);
    }

    #[test]
    fn both_high_contrast_themes_survive_a_round_trip() {
        for t in [ThemeChoice::HighContrast, ThemeChoice::HighContrastLight] {
            let s = Settings {
                theme: t,
                ..Settings::default()
            };
            assert_eq!(Settings::decode(&s.encode()).unwrap().theme, t);
        }
        let mut text = Settings::default().encode();
        text = text.replace("theme=system", "theme=sepia");
        assert_eq!(
            Settings::decode(&text).unwrap().theme,
            ThemeChoice::System,
            "unknown values fall back"
        );
    }

    /// Written as Text³; files from earlier versions are still read (docs/COMPATIBILITY.md).
    #[test]
    fn header_new_and_legacy() {
        let s = Settings {
            tab_width: 3,
            ..Settings::default()
        };
        assert!(s.encode().starts_with("text3-settings 1\n"));
        let old = Settings::decode("sanain-settings 1\ntab_width=3\n").unwrap();
        assert_eq!(old.tab_width, 3);
        assert_eq!(Settings::decode("other-settings 1\ntab_width=3\n"), None);
    }

    #[test]
    fn round_trip() {
        let s = Settings {
            font_size: 16.5,
            tab_width: 2,
            insert_spaces: true,
            theme: ThemeChoice::Light,
            restore_session: false,
            hot_exit: false,
            locale: Some("fi-FI".into()),
            keymap: {
                let mut k = crate::keymap::Keymap::default();
                k.read_line("keymap", "notepad++");
                k.read_line("key.file.save", "Mod+Alt+S");
                k
            },
            update_channel: UpdateChannel::Nightly,
            last_update_check: 1_764_000_000,
            local_history: false,
            word_wrap: false,
            minimap: false,
            invisibles: true,
            column_guide: true,
            indent_guides: false,
            color_swatches: false,
            guide_column: 100,
            vim_keys: true,
            change_marks: false,
            suggest_words: false,
            close_pairs: false,
            search_ignored: true,
            auto_save: true,
            mark_word: false,
            editor_font: Some("JetBrains Mono".into()),
            color_theme: Some("nord".into()),
            icon_pack: Some("outline-lite".into()),
            show_counts: false,
            show_example_recipes: false,
            default_apps_asked: true,
            updates_asked: true,
            support_note_seen_version: Some("0.2.5".into()),
            support_note_off: true,
            project_folder: Some(PathBuf::from("/home/me/project")),
            sidebar_open: true,
            tab_scroll_arrows: true,
            spelling_language: Some("en_GB".into()),
            extensions_off: ExtensionsOff {
                all: true,
                ids: ["my-pack".to_owned(), "other".to_owned()].into(),
            },
            toolbar_visible: true,
            toolbar_items: Some(vec!["file.save".into(), "|".into(), "future.cmd".into()]),
            toolbar_appearance: Default::default(),
            print: text3_platform::print::PrintOptions {
                line_numbers: false,
                syntax_colors: true,
                header_footer: false,
                preview: false,
            },
            goto_moved_notice: true,
        };
        assert_eq!(Settings::decode(&s.encode()), Some(s.clone()));
        let hc = Settings {
            theme: ThemeChoice::HighContrast,
            ..Settings::default()
        };
        assert_eq!(Settings::decode(&hc.encode()), Some(hc));
        let dir = tempfile::tempdir().unwrap();
        s.save(dir.path()).unwrap();
        assert_eq!(Settings::load(dir.path()), s);
    }

    #[test]
    fn key_mode_is_standard_by_default_and_vim_is_saved() {
        assert!(!Settings::default().vim_keys);
        assert!(!Settings::default().encode().contains("key_mode"));
        let vim = Settings {
            vim_keys: true,
            ..Settings::default()
        };
        assert!(vim.encode().contains("key_mode=vim\n"));
        assert!(Settings::decode(&vim.encode()).unwrap().vim_keys);
        assert!(
            !Settings::decode("sanain-settings 1\nkey_mode=other\n")
                .unwrap()
                .vim_keys
        );
    }

    #[test]
    fn invalid_values_fall_back_and_clamp() {
        let s = Settings::decode(
            "sanain-settings 1\nfont_size=NaN\ntab_width=200\ninsert_spaces=maybe\ntheme=purple\nnew_key=1\nnoequals\n",
        )
        .unwrap();
        assert_eq!(s.font_size, FONT_SIZE_DEFAULT);
        assert_eq!(s.tab_width, 16);
        assert!(!s.insert_spaces);
        assert_eq!(s.theme, ThemeChoice::System);
        assert_eq!(Settings::decode("font_size=12"), None);
        assert_eq!(
            Settings::decode("sanain-settings 1\nfont_size=999")
                .unwrap()
                .font_size,
            FONT_SIZE_MAX
        );
    }

    /// Word suggestions (#465): on by default and for settings written
    /// before the setting existed; off is kept.
    #[test]
    fn suggest_words_defaults_on_and_persists_off() {
        assert!(Settings::default().suggest_words);
        assert!(!Settings::default().encode().contains("suggest_words"));
        assert!(
            Settings::decode("text3-settings 1\n")
                .unwrap()
                .suggest_words
        );
        let off = Settings {
            suggest_words: false,
            ..Settings::default()
        };
        assert!(!Settings::decode(&off.encode()).unwrap().suggest_words);
    }

    /// Tab scroll arrows (#550): off by default and for settings written
    /// before the setting existed, not written while off; on is kept.
    #[test]
    fn tab_scroll_arrows_default_off_and_persist_on() {
        assert!(!Settings::default().tab_scroll_arrows);
        assert!(!Settings::default().encode().contains("tab_scroll_arrows"));
        assert!(
            !Settings::decode("text3-settings 1\n")
                .unwrap()
                .tab_scroll_arrows
        );
        let on = Settings {
            tab_scroll_arrows: true,
            ..Settings::default()
        };
        assert!(on.encode().contains("tab_scroll_arrows=true\n"));
        assert!(Settings::decode(&on.encode()).unwrap().tab_scroll_arrows);
        let dir = tempfile::tempdir().unwrap();
        on.save(dir.path()).unwrap();
        assert!(Settings::load(dir.path()).tab_scroll_arrows);
    }

    /// Earlier versions' check box becomes the Stable channel (#295); the
    /// new key wins, and earlier versions still read their own key.
    #[test]
    fn update_check_setting_migrates_to_a_channel() {
        let read = |t: &str| Settings::decode(&format!("text3-settings 1\n{t}")).unwrap();
        assert_eq!(read("").update_channel, UpdateChannel::Off);
        assert_eq!(
            read("check_updates=true\n").update_channel,
            UpdateChannel::Stable
        );
        assert_eq!(
            read("check_updates=false\n").update_channel,
            UpdateChannel::Off
        );
        for t in [
            "check_updates=true\nupdate_channel=nightly\n",
            "update_channel=nightly\ncheck_updates=true\n",
        ] {
            assert_eq!(read(t).update_channel, UpdateChannel::Nightly, "{t}");
        }
        assert_eq!(
            read("check_updates=true\nupdate_channel=off\n").update_channel,
            UpdateChannel::Off
        );
        assert_eq!(
            read("check_updates=true\nupdate_channel=weekly\n").update_channel,
            UpdateChannel::Stable,
            "an unknown channel falls back"
        );
        let on = Settings {
            update_channel: UpdateChannel::Nightly,
            ..Settings::default()
        };
        assert!(on.encode().contains("\ncheck_updates=true\n"));
        assert!(
            Settings::default()
                .encode()
                .contains("\ncheck_updates=false\n")
        );
        assert!(!read("").updates_asked);
        assert!(read("updates_asked=true\n").updates_asked);
    }

    /// The toolbar (#548): hidden and the default set unless saved;
    /// an emptied list stays empty, unknown ids survive a save.
    #[test]
    fn toolbar_settings_default_and_round_trip() {
        let d = Settings::default();
        assert!(!d.toolbar_visible);
        assert_eq!(d.toolbar_items, None);
        let text = d.encode();
        assert!(!text.contains("toolbar"), "{text}");
        let read = |t: &str| Settings::decode(&format!("text3-settings 1\n{t}")).unwrap();
        let s = read("toolbar_visible=true\ntoolbar_items=edit.undo,|,from.newer-version\n");
        assert!(s.toolbar_visible);
        assert_eq!(
            s.toolbar_items.as_deref(),
            Some(
                &[
                    "edit.undo".to_owned(),
                    "|".into(),
                    "from.newer-version".into()
                ][..]
            )
        );
        assert!(
            s.encode()
                .contains("\ntoolbar_items=edit.undo,|,from.newer-version\n")
        );
        let empty = read("toolbar_items=\n");
        assert_eq!(empty.toolbar_items, Some(Vec::new()));
        assert_eq!(Settings::decode(&empty.encode()), Some(empty));
        assert!(!read("toolbar_visible=maybe\n").toolbar_visible);
    }

    #[test]
    fn toolbar_appearance_round_trip_and_invalid_input() {
        use crate::toolbar::Display;
        let mut s = Settings::default();
        let encoded = s.encode();
        assert!(!encoded.contains("toolbar_display="));
        assert!(!encoded.contains("toolbar_large="));
        assert!(!encoded.contains("toolbar_icon="));
        for display in [Display::Icons, Display::IconsAndText, Display::Text] {
            s.toolbar_appearance.display = display;
            s.toolbar_appearance.large = true;
            s.toolbar_appearance.read_icon("file.new:file.save");
            s.toolbar_appearance.read_icon("future.action:future.icon");
            assert_eq!(Settings::decode(&s.encode()), Some(s.clone()));
        }
        s.toolbar_appearance.icons.remove("file.new");
        assert!(
            !Settings::decode(&s.encode())
                .unwrap()
                .toolbar_appearance
                .icons
                .contains_key("file.new")
        );
        let invalid = Settings::decode("text3-settings 1\ntoolbar_display=invalid\ntoolbar_large=maybe\ntoolbar_icon=|:file.save\ntoolbar_icon=file.new:/tmp/image.png\ntoolbar_icon=missing-pair\n").unwrap();
        assert_eq!(invalid.toolbar_appearance, Default::default());
    }

    #[test]
    fn missing_file_gives_defaults() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(Settings::load(dir.path()), Settings::default());
    }

    #[test]
    fn indent_and_zoom() {
        let mut s = Settings::default();
        assert_eq!(s.indent(), "\t");
        s.insert_spaces = true;
        s.tab_width = 2;
        assert_eq!(s.indent(), "  ");
        s.zoom(100.0);
        assert_eq!(s.font_size, FONT_SIZE_MAX);
    }
}
