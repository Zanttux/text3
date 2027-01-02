//! Window chrome: menus, tab bar, status bar, file dialogs and
//! confirmations.

use std::collections::HashMap;
use std::path::Path;

use eframe::egui::{self, ViewportCommand};
use text3_app::editor::Restored;
use text3_app::syntax::{CharSpan, Highlighted, MAX_BYTES, SyntaxWorker};
use text3_app::workspace::{TabId, Workspace};
use text3_app::{Command, Editor, SaveOutcome};
use text3_core::LineEnding;
use text3_core::Revision;
use text3_i18n::{FluentValue, Localizer};
use text3_io::{LoadError, TextEncoding};
use text3_language::{Lang, Language};

use crate::find::{FindBar, FindEvent};
use crate::focus::{Edge, Entry as FocusEntry, Region};
use crate::menu::{self, MenuAction};
use crate::palette::{Entry, Palette};
use crate::preview;
use crate::theme;
use crate::view::{ContextLabels, EditorView, ViewOptions};
use text3_app::macros::{MacroError, MacroStore};
use text3_app::panes::{Direction, MAX_PANES, Panes};
use text3_app::settings::{FONT_SIZE_DEFAULT, Settings, ThemeChoice, UpdateChannel};
use text3_app::update::{Status as UpdateStatus, UpdateError};

/// How long after the first frame the allocator's free memory is given
/// back (#309): start-up's transient allocations (glyph rasterizing, first
/// layouts, file decoding) are freed by then. glibc keeps them resident
/// otherwise; in the Linux VM the trim gave back a marginal 0.4 MiB of RSS
/// with an empty window and 0.8 MiB with a 2000-line file. macOS and
/// Windows give freed memory back themselves
/// (`text3_platform::release_free_memory`, #577).
#[cfg(all(target_os = "linux", target_env = "gnu"))]
const RELEASE_FREE_MEMORY_AFTER: std::time::Duration = std::time::Duration::from_secs(5);

/// Gives the allocator's free memory back after
/// [`RELEASE_FREE_MEMORY_AFTER`], on a short-lived thread of its own.
#[cfg(all(target_os = "linux", target_env = "gnu"))]
fn release_free_memory_later() {
    let _ = std::thread::Builder::new()
        .name("text3-release-memory".into())
        .stack_size(64 * 1024)
        .spawn(|| {
            std::thread::sleep(RELEASE_FREE_MEMORY_AFTER);
            text3_platform::release_free_memory();
        });
}

/// Sections of the Settings window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SettingsTab {
    General,
    Editor,
    /// What is drawn in and around the text.
    View,
    Appearance,
    /// The toolbar's items (#548).
    Toolbar,
    Shortcuts,
    /// The installed extension packages (#945).
    Extensions,
}

/// The toolbar's shown items and the setting they were worked out from.
type ToolbarSlots = (Option<Vec<String>>, Vec<(usize, crate::toolbarview::Slot)>);

/// The About lockup: ink wordmark for light themes, light wordmark for
/// dark ones; both transparent, never on a plate (docs/BRAND.md, #725).
fn about_lockup_png(dark: bool) -> &'static [u8] {
    if dark {
        include_bytes!("../../../assets/brand/about-lockup-dark.png")
    } else {
        include_bytes!("../../../assets/brand/about-lockup.png")
    }
}

/// Whether the toolbar shows command `id`: one of this build's.
fn toolbar_knows(id: &str) -> bool {
    MenuAction::from_id(id).is_some_and(MenuAction::available)
}

/// The default toolbar of this build: with Print where it prints.
fn toolbar_defaults() -> Vec<String> {
    text3_app::toolbar::default_items(toolbar_knows("file.print"))
}

/// Upper bound for Play Macro Multiple Times.
const MACRO_TIMES_MAX: usize = 10_000;

mod fonts;
mod pickers;
use fonts::*;
use pickers::*;
use recipes_run::PaletteCmd;
use window_place::WindowPlace;
mod auto_save;
mod bench;
mod bracket_jump;
mod changes;
mod chrome;
mod compare;
mod cut_saves;
mod default_apps;
mod dialogs;
mod disk;
mod dispatch;
pub(crate) mod end_session;
mod extension_install;
mod extension_packages;
mod extension_page;
#[cfg(feature = "extension-code")]
mod extension_run;
#[cfg(all(test, feature = "extension-code"))]
mod extension_run_tests;
mod file_ops;
mod floating_windows;
mod fonts_glue;
#[cfg(test)]
mod frame_bench;
mod from_terminal;
mod goto_anything;
mod goto_palette;
mod history_ui;
mod icon_packs;
mod input_order;
mod language_pick;
#[cfg(test)]
mod link_tests;
#[cfg(target_os = "linux")]
mod linux_file_dialog;
#[cfg(test)]
mod locale_memory_tests;
mod macros;
mod mdprint;
mod pacing;
mod panes;
#[cfg(test)]
mod preview_bench;
mod preview_pane;
mod print;
#[cfg(test)]
mod purchase_tests;
mod quit_wait;
mod recipe_editor;
#[cfg(test)]
mod recipe_editor_tests;
mod recipe_preview;
#[cfg(test)]
mod recipe_save_tests;
mod recipes_run;
#[cfg(test)]
mod recipes_tests;
mod session;
mod settings_transfer;
mod sidebar;
mod sidebar_ops;
mod spelling;
mod structured_view;
mod support_note;
mod syntax_jobs;
#[cfg(test)]
mod syntax_tests;
mod system_recent;
mod tab_bar;
mod tab_close;
mod terminate;
#[cfg(test)]
mod test_render;
mod theme_errors;
mod toolbar;
#[cfg(test)]
mod toolbar_tests;
mod updates;
mod user_languages;
mod user_themes;
mod vim_line;
#[cfg(test)]
mod window_key_tests;
mod window_place;
mod words;
mod zoom;
#[cfg(test)]
mod zoom_tests;

/// A theme choice as applied: Text³ theme, colour theme, and what the
/// system asks for under Match system.
type ThemeKey = (ThemeChoice, Option<String>, Option<SystemLook>);

/// What Match system draws when Text³ has to say, not egui.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct SystemLook {
    theme: egui::Theme,
    high_contrast: bool,
}

/// Parsed Markdown of a tab: the revision it was parsed at, its blocks and
/// their digest for the preview's layout (made when the preview needs it).
type MdModel = (
    Revision,
    std::sync::Arc<Vec<text3_markdown::Block>>,
    Option<std::sync::Arc<preview::Digest>>,
);

/// Markdown outline (level, title, line) for a tab at a revision.
type HeadingCache = ((TabId, Revision), Vec<(u8, String, usize)>);
/// A caret's place for the status bar: tab, text revision, caret, line
/// and column ([`Shell::caret_line_column`]).
type CaretPosition = (TabId, Revision, usize, usize, usize);

/// A replace-all waiting for confirmation.
struct ReplacePreview {
    tab: TabId,
    revision: Revision,
    /// The replacements; a recipe's result (#956) has `recipe` instead.
    tx: Option<text3_core::Transaction>,
    recipe: Option<recipes_run::Pending>,
    count: usize,
    /// (line, before, after) for the first changed lines.
    lines: Vec<(usize, String, String)>,
}

/// Lines shown in the replace-all preview.
const PREVIEW_LINES: usize = 200;

/// The right side of a comparison: another tab, or fixed text such as
/// the saved file or the clipboard (read-only).
enum Side {
    Tab(TabId),
    Text { label: String, text: String },
}

/// An open side-by-side comparison of the active tab with another side.
struct Compare {
    left: TabId,
    right: Side,
    revs: (Revision, Revision),
    diff: text3_tools::diff::Diff,
    /// The texts the diff was computed from (refreshed when a side's
    /// revision changes, not every frame).
    texts: (std::sync::Arc<String>, std::sync::Arc<String>),
    /// Lines differing only in whitespace count as equal.
    ignore_whitespace: bool,
}

/// The encoding picker's purpose.
enum EncodingPick {
    /// Reopen this file with the chosen encoding.
    Reopen {
        path: std::path::PathBuf,
        /// First bytes of the file, for the preview.
        head: Vec<u8>,
        selected: usize,
        error: Option<String>,
        /// The encoding guessed from the file's bytes, if any.
        suggested: Option<TextEncoding>,
    },
    /// Save the active document with the chosen encoding.
    Save {
        selected: usize,
        error: Option<String>,
    },
}

/// A tab's file, what `.editorconfig` configures for it and the indentation
/// guessed from its text (#563).
type TabIndent = (
    Option<std::path::PathBuf>,
    text3_app::editorconfig::Config,
    Option<text3_core::indent::IndentGuess>,
);

/// Encodings offered: Unicode first, then legacy ones.
fn encoding_choices(reopen: bool) -> Vec<TextEncoding> {
    let mut v = vec![TextEncoding::Utf8];
    if !reopen {
        v.extend([
            TextEncoding::Utf8Bom,
            TextEncoding::Utf16LeBom,
            TextEncoding::Utf16BeBom,
        ]);
    }
    v.extend([TextEncoding::Utf16Le, TextEncoding::Utf16Be]);
    v.extend(text3_io::LEGACY.iter().map(|e| TextEncoding::Legacy(e)));
    v
}

/// Keyboard focus id of a tab's CSV grid.
fn grid_id(id: TabId) -> egui::Id {
    egui::Id::unique(("text3-csv-grid", id))
}

/// The log viewer's row area: a keyboard stop for reading with the keys.
fn log_rows_id() -> egui::Id {
    egui::Id::unique("text3-log-rows")
}

fn log_filter_id() -> egui::Id {
    egui::Id::unique("text3-log-filter")
}

/// The Markdown preview of tab `id` in pane slot `slot`, which takes
/// keyboard focus when the pane shows only the preview.
fn preview_focus_id(id: TabId, slot: usize) -> egui::Id {
    egui::Id::unique(("text3-md-preview", id, slot))
}

/// Keyboard focus id of a tab's JSON or XML tree.
fn tree_id(id: TabId) -> egui::Id {
    egui::Id::unique(("text3-json-tree", id))
}

/// Parsed data behind a structured view, for one document revision.
enum Structured {
    /// The table, and whether its file is read-only on disk (no grid edits).
    Csv(text3_tools::csv::Table, bool),
    /// The editable tree, and whether its file is read-only on disk.
    Json(
        Result<text3_tools::json::Doc, text3_tools::json::JsonError>,
        bool,
    ),
    /// The editable tree, and whether its file is read-only on disk.
    Xml(
        Result<text3_tools::xml::Doc, text3_tools::markup::TreeError>,
        bool,
    ),
    /// The editable tree, and whether its file is read-only on disk.
    Yaml(
        Result<text3_tools::yaml::Doc, text3_tools::markup::TreeError>,
        bool,
    ),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DataKind {
    Csv,
    Tsv,
    Json,
    Xml,
    Yaml,
}

/// The floating windows (#192), for Close Tab while one has focus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Floating {
    Settings,
    Encoding,
    History,
    About,
    ReplacePreview,
    DefaultApps,
    Support,
    RecipeEditor,
}

/// How a Markdown tab is shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MdMode {
    Source,
    Split,
    Preview,
}

/// What an editor pane shows for its tab.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PaneContent {
    Editor,
    Preview,
    EditorAndPreview,
    Structured,
}

/// The content of a pane: the structured view when it is on for a data
/// file, else the Markdown mode (`md` is `None` for other files).
/// How long hot exit waits for the unsaved tabs' texts to reach disk (all
/// written side by side) before asking about the tabs not confirmed.
const HOT_EXIT_WAIT: std::time::Duration = std::time::Duration::from_secs(10);

/// What the end of a Windows session does (#603).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SessionEnd {
    /// The session ends and the process with it: keep everything and let
    /// other instances restore it.
    Exit,
    /// An installer asks Text³ to close (`ENDSESSION_CLOSEAPP`) with hot
    /// exit on: keep everything, then close the window without asking.
    KeepThenClose,
    /// The same with hot exit off: close as the user would, asking about
    /// unsaved tabs.
    Close,
}

fn session_end(close_app: bool, hot_exit: bool) -> SessionEnd {
    match (close_app, hot_exit) {
        (false, _) => SessionEnd::Exit,
        (true, true) => SessionEnd::KeepThenClose,
        (true, false) => SessionEnd::Close,
    }
}

/// How long quitting waits for local history still being written (a save
/// made just before quitting is copied on a background thread). Counted
/// from the start of the exit, so it overlaps the hot exit; usually the
/// copy is done long before and there is no wait at all. As long as hot
/// exit's: a record is up to two synced copies of a 10 MB file, which a
/// slow or busy disk can take seconds to write, and one cut off is the
/// only copy of the version the save replaced (#596).
const HISTORY_EXIT_WAIT: std::time::Duration = HOT_EXIT_WAIT;
const _: () = assert!(HISTORY_EXIT_WAIT.as_secs() >= 10);
/// The least time local history still gets after a slow hot exit, which
/// may have used up `HISTORY_EXIT_WAIT` itself.
const HISTORY_EXIT_MIN: std::time::Duration = std::time::Duration::from_secs(2);
/// The longest the end of a Windows session (log-off, shutdown, restart)
/// waits for all of that together (#603). Windows offers to end an app
/// that keeps the session from ending after about 5 s.
const END_SESSION_WAIT: std::time::Duration = std::time::Duration::from_secs(4);

/// When quitting stops waiting for local history: `HISTORY_EXIT_WAIT`
/// after the exit began at `start`, but at least `HISTORY_EXIT_MIN` after
/// `now`, when the rest of the exit is done.
fn history_exit_deadline(
    start: std::time::Instant,
    now: std::time::Instant,
    wait: std::time::Duration,
) -> std::time::Instant {
    (start + wait).max(now + HISTORY_EXIT_MIN.min(wait))
}

#[cfg(test)]
thread_local! {
    /// Tests: starting a local-history thread fails on this thread.
    static NO_HISTORY_THREADS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Run `job` on a new local-history thread; if no thread can be started,
/// run it here instead, so a record is never dropped. Returns the thread.
fn history_thread(
    name: &str,
    job: impl FnOnce() + Send + 'static,
) -> Option<std::thread::JoinHandle<()>> {
    use std::sync::{Arc, Mutex, PoisonError};
    // Shared, so the job is still here if the thread is not started.
    let slot = Arc::new(Mutex::new(Some(job)));
    let theirs = slot.clone();
    fn run<F: FnOnce()>(slot: &Mutex<Option<F>>) {
        let job = slot.lock().unwrap_or_else(PoisonError::into_inner).take();
        if let Some(job) = job {
            job();
        }
    }
    #[cfg(test)]
    let spawned = if NO_HISTORY_THREADS.with(std::cell::Cell::get) {
        drop(theirs);
        Err(std::io::Error::other("no threads in this test"))
    } else {
        std::thread::Builder::new()
            .name(name.into())
            .spawn(move || run(&theirs))
    };
    #[cfg(not(test))]
    let spawned = std::thread::Builder::new()
        .name(name.into())
        .spawn(move || run(&theirs));
    match spawned {
        Ok(thread) => Some(thread),
        Err(e) => {
            eprintln!("text3: local history written on the main thread: {e}");
            run(&slot);
            None
        }
    }
}

/// Width of the strip around a pane divider that can be dragged.
const DIVIDER_HIT: f32 = 6.0;

/// Smallest size dragging a divider leaves a pane, where it fits.
const MIN_PANE_PX: f32 = 120.0;

/// Largest Markdown document that opens with the preview beside the
/// source (#364); larger files open as the source, and the preview is a
/// menu choice away (up to `preview::MAX_PREVIEW_BYTES`). The preview lays
/// out only the blocks in view (#387), so frames do not limit this; what
/// does is the preview's memory (about 21 MiB more than the source alone
/// at 256 KiB, about 60 MiB per MiB) and how soon an edit shows, the
/// whole document parsed again on a worker (about 6 ms at 256 KiB, 22 ms
/// at 1 MiB on an M-class Mac). Raised from 64 KiB in #436.
const DEFAULT_SPLIT_MAX_BYTES: usize = 256 * 1024;

/// Narrowest width a Markdown source or preview column is readable at.
const MIN_MD_COLUMN: f32 = 320.0;

/// The mode a Markdown tab is shown in (#364). A mode the user picked for
/// the tab stays. Otherwise source and preview side by side, except for a
/// `large` document (above `DEFAULT_SPLIT_MAX_BYTES` now or at any time
/// since it opened, so never a "too large" pane on open and no preview
/// turning off and on while editing at the limit) or in a pane too narrow
/// for two readable columns, where it is the source until the pane is
/// wide enough. `width` is what the two columns share (the pane less the
/// gap between them), `None` when it is not known.
fn md_mode(chosen: Option<MdMode>, large: bool, width: Option<f32>) -> MdMode {
    if let Some(mode) = chosen {
        return mode;
    }
    if large || width.is_some_and(|w| w < 2.0 * MIN_MD_COLUMN) {
        MdMode::Source
    } else {
        MdMode::Split
    }
}

fn pane_content(structured: bool, md: Option<MdMode>) -> PaneContent {
    if structured {
        return PaneContent::Structured;
    }
    match md {
        Some(MdMode::Preview) => PaneContent::Preview,
        Some(MdMode::Split) => PaneContent::EditorAndPreview,
        Some(MdMode::Source) | None => PaneContent::Editor,
    }
}

/// A tab's latest highlight request (#509).
#[derive(Debug, Clone, Copy)]
struct SyntaxAsk {
    /// The text's revision it was made for.
    revision: Revision,
    /// Its sequence number, which its result carries.
    seq: u64,
}

/// What to do once a tab's unsaved changes are resolved.
#[derive(Debug, Clone, Copy)]
enum Then {
    /// Close this tab.
    CloseTab(TabId),
    /// Quit: close dirty tabs one by one, then the window.
    Quit,
}

/// A dialog button's follow-up, run after the dialog closes.
#[derive(Debug, Clone, Copy)]
enum Action {
    PurgeHistory,
    InstallExtension,
    ImportSettings,
    TrashFolder,
    ReplaceInFiles,
    Revert,
    SaveThen(Then),
    Proceed(Then),
    SaveAs,
    Overwrite,
    CutOpen,
    CutDelete,
    CutLater,
    /// Save the edited recipe; over a changed file when told.
    SaveRecipe(recipe_editor::Next, bool),
    DiscardRecipe(recipe_editor::Next),
}

/// The privacy policy linked from About (App Review 5.1.1(i), #226); the
/// same address as the store listing in docs/APP_STORE.md.
const PRIVACY_POLICY_URL: &str = "https://github.com/Zanttux/text3/blob/main/PRIVACY.md";

/// Help › Text³ Help: the user guide's front page (#1100).
const GUIDE_URL: &str = "https://github.com/Zanttux/text3/wiki";

/// Help › Report a Problem: the issue forms.
const REPORT_URL: &str = "https://github.com/Zanttux/text3/issues/new/choose";

/// A newer build the update check found (#295).
#[derive(Debug, Clone, PartialEq, Eq)]
enum FoundUpdate {
    /// A versioned release: (version, release page).
    Release(String, String),
    /// The nightly build: (its date, release page).
    Nightly(String, String),
}

impl FoundUpdate {
    fn page(&self) -> &str {
        match self {
            Self::Release(_, page) | Self::Nightly(_, page) => page,
        }
    }
}

#[derive(Debug, Clone)]
enum Dialog {
    Unsaved(Then),
    /// The recipe editor has changes (#1030).
    UnsavedRecipe(recipe_editor::Next),
    /// The file of the edited recipe changed on disk.
    ChangedRecipe(recipe_editor::Next),
    /// Confirm discarding unsaved changes to reload the file from disk.
    ConfirmRevert,
    Conflict,
    /// A save was cut short (#1245): the front of `Shell::cut`.
    CutSave,
    ReadOnly,
    Error(String),
    /// Confirm opening a web link in the system browser.
    OpenLink(String),
    /// A newer release or nightly build exists.
    Update(FoundUpdate),
    /// Confirm Replace in Files: (matches, files).
    ConfirmReplaceFiles(usize, usize),
    /// Confirm deleting all local history.
    ConfirmPurge,
    /// Confirm moving a folder to the trash: (folder, items in it).
    ConfirmTrash(std::path::PathBuf, usize),
    /// Confirm installing the extension package in `Shell::install`.
    ConfirmExtension,
    /// Confirm importing the settings in `Shell::settings_import`.
    ImportSettings,
    /// Confirm moving an extension package to the trash (#945): its name as
    /// shown and the items in its folder.
    RemoveExtension {
        id: String,
        name: String,
        count: usize,
    },
}

/// The tab scroll arrows (#550) as last laid out: they come before the
/// tabs in the strip, but whether the tabs overflow and where the strip
/// is scrolled are known only after the tabs are laid out.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
struct TabScroll {
    /// Shown: the setting is on and the tabs do not fit.
    arrows: bool,
    /// Scrolled to the start (‹ disabled) and to the end (› disabled).
    at_start: bool,
    at_end: bool,
    /// The strip's height.
    height: f32,
}

/// Each tab scroll arrow's width: a 24 px target, as tall as the strip.
const TAB_ARROW_W: f32 = 24.0;
/// Holding a tab scroll arrow repeats after this delay, then at this
/// interval (seconds).
const TAB_ARROW_DELAY: f64 = 0.4;
const TAB_ARROW_REPEAT: f64 = 0.15;

/// Where one press of a tab scroll arrow scrolls the strip (#550): ‹
/// brings the tab before the first fully visible one to the strip's
/// start, › brings the first tab cut off on the right fully into view
/// (a tab wider than the view: its start). `tabs` are the tabs' and
/// `view` the visible part's horizontal extents, on screen; `offset` is
/// the strip's scroll offset and `max` its largest. Returns the new
/// offset.
fn tab_scroll_step(
    tabs: &[egui::Rangef],
    view: egui::Rangef,
    offset: f32,
    max: f32,
    right: bool,
) -> f32 {
    const EPS: f32 = 0.5;
    let delta = if right {
        tabs.iter()
            .find(|t| t.max > view.max + EPS)
            .map_or(max - offset, |t| {
                let to_start = t.min - view.min;
                if t.span() > view.span() && to_start > EPS {
                    to_start
                } else {
                    t.max - view.max
                }
            })
    } else {
        let first = tabs.iter().position(|t| t.min >= view.min - EPS);
        let target = match first {
            Some(i) => i.checked_sub(1),
            None => tabs.iter().rposition(|t| t.min < view.min - EPS),
        };
        target.map_or(-offset, |i| tabs[i].min - view.min)
    };
    (offset + delta).clamp(0.0, max.max(0.0))
}

/// A 16 px chevron pointing left or right, centred on `c`.
fn paint_chevron(painter: &egui::Painter, c: egui::Pos2, right: bool, stroke: egui::Stroke) {
    let s = if right { 1.0 } else { -1.0 };
    let pts = vec![
        c + egui::vec2(-2.5 * s, -5.0),
        c + egui::vec2(2.5 * s, 0.0),
        c + egui::vec2(-2.5 * s, 5.0),
    ];
    painter.add(egui::Shape::line(pts, stroke));
}

pub struct Shell {
    ws: Workspace,
    /// What the command line asked for (#1131).
    terminal: from_terminal::FromTerminal,
    views: HashMap<TabId, EditorView>,
    l10n: Localizer,
    dialog: Option<Dialog>,
    status: Option<(String, bool)>,
    #[cfg(target_os = "linux")]
    file_dialog_probe: Option<linux_file_dialog::DialogProbe>,
    /// The window file dialogs belong to (#1238), from the first frame on.
    #[cfg(target_os = "linux")]
    file_dialog_parent: Option<linux_file_dialog::Parent>,
    title: String,
    allow_close: bool,
    find: FindBar,
    /// Vim mode's `/` or `:` line, while one is open (#960).
    vim_prompt: Option<vim_line::VimPrompt>,
    folder: crate::folderpanel::FolderPanel,
    /// Folder access in the sandboxed store build (#229).
    folder_access: FolderAccess,
    /// Moves an item to the system trash (the folder sidebar, #928); tests
    /// replace it so the real trash stays untouched.
    trash: text3_app::fileops::TrashFn,
    /// Background highlighting, started when a tab first needs it; it
    /// wakes the window with each result (#512).
    syntax: Option<SyntaxWorker>,
    /// Word completion's indexes (#465).
    words: words::WordState,
    /// Change marks against the committed version (#466).
    changes: changes::ChangeState,
    /// File › Print… in progress (#468).
    print: print::PrintState,
    /// This frame's Print came from its keyboard shortcut (for the
    /// one-time "Go to Anything moved" notice).
    print_keyed: bool,
    /// The latest explicit bracket jump; searching a distant pair never
    /// blocks the editor frame.
    bracket_jump: Option<bracket_jump::Pending>,
    /// Latest highlight result, with its request's sequence number, and
    /// the request made last, per tab.
    spans: HashMap<TabId, (u64, Vec<CharSpan>)>,
    /// The result each tab's `spans` came from (`Highlighted::id`): the
    /// worker sends a typing key's change to them (#821).
    span_ids: HashMap<TabId, (u64, text3_core::Revision)>,
    requested: HashMap<TabId, SyntaxAsk>,
    /// Character and word counts (status bar), counted in the background;
    /// started when the status bar first shows them.
    counts: Option<text3_app::counts::Counter>,
    /// The counts summary was open last frame (counts large files too).
    counts_open: bool,
    session_file: Option<std::path::PathBuf>,
    settings: Settings,
    settings_dir: Option<std::path::PathBuf>,
    settings_open: bool,
    /// Zoom with the wheel and a pinch (#1193).
    zoom: zoom::Zoom,
    history: Option<text3_io::history::HistoryStore>,
    /// The latest local-history thread; the next one waits for it.
    history_job: Option<std::thread::JoinHandle<()>>,
    /// Deleting cleared local history in the background.
    purge_job: Option<std::thread::JoinHandle<std::io::Result<()>>>,
    history_open: bool,
    /// The last recorded macro.
    macro_cmds: Vec<Command>,
    /// Saved, named macros (the `macros` file in the config folder).
    saved_macros: MacroStore,
    replace_preview: Option<ReplacePreview>,
    /// A recipe running off the UI thread (#956).
    recipe_job: Option<recipes_run::Running>,
    /// The recipe files, listed when the palette or picker opens and
    /// dropped when it closes: nothing is read before that.
    recipe_list: Option<Vec<text3_app::recipes::Entry>>,
    recipe_listing: Option<text3_app::recipes::Listing>,
    /// An extension package being installed (#943).
    install: Option<extension_install::Install>,
    about_open: bool,
    /// The one-time support note is open (#917), its check box, and the
    /// first frame (Done takes focus).
    support_open: bool,
    support_off: bool,
    /// The support window's purchases (#1262).
    shop: support_note::Shop,
    /// The Text³ lockups shown in About, light and dark (each decoded the
    /// first time About shows it).
    about_logo: [Option<egui::TextureHandle>; 2],
    /// Markdown headings for Go to Heading, per tab and revision.
    headings: Option<HeadingCache>,
    /// Goto Anything's file listing and caches.
    goto: goto_anything::GotoState,
    /// The Default apps window, when open (#164).
    default_apps: Option<default_apps::DefaultApps>,
    /// The Markdown outline side panel is shown.
    outline_open: bool,
    /// Languages chosen by hand per tab (`None` = plain text).
    lang_override: HashMap<TabId, Option<Language>>,
    /// The Choose Syntax Language… list while it is open (#479).
    lang_pick: Option<language_pick::LanguagePick>,
    /// The user's `.language` files (#467).
    user_langs: user_languages::UserLanguages,
    /// Extension packages, data only (#942).
    ext: extension_packages::Extensions,
    /// Their text commands (#1211): the run and what it counts.
    #[cfg(feature = "extension-code")]
    code: extension_run::Code,
    /// Indentation chosen in the status bar for one tab, over
    /// `.editorconfig` and the settings (#194). Not kept across restarts.
    indent_override: HashMap<TabId, text3_app::editorconfig::Indent>,
    /// Section shown in Settings.
    settings_tab: SettingsTab,
    /// The toolbar row's state (#548).
    toolbar: crate::toolbarview::Bar,
    /// Settings › Toolbar's list.
    toolbar_page: crate::toolbarview::Page,
    /// The toolbar's shown items, worked out from the setting they were
    /// made from only while the toolbar is shown (#548): nothing about
    /// the toolbar runs while it is hidden.
    toolbar_slots: Option<ToolbarSlots>,
    /// While a press or click on the toolbar is handled, egui's rule for
    /// giving up the focus, to put back at the end of the frame (#548).
    toolbar_surrender: Option<egui::SurrenderFocusOn>,
    /// Give the selected section tab keyboard focus (Settings opened).
    settings_focus: bool,
    /// Filter text of the shortcut list in Settings.
    shortcut_filter: String,
    /// Installed monospaced families (None until scanned).
    font_families: Option<text3_app::fonts::FontList>,
    /// Results of background font work.
    font_rx: Option<std::sync::mpsc::Receiver<FontMsg>>,
    /// The editor font requested last, to apply only the latest result.
    font_wanted: Option<String>,
    /// Folders outside a document's own folder the user allowed images
    /// from (this session only).
    allowed_image_dirs: Vec<std::path::PathBuf>,
    /// Scroll the outline to the current heading on the next frame.
    outline_follow: bool,
    recent: text3_app::recent::Recent,
    /// Files waiting for the system's recent documents; `None` when they
    /// are not shared (system_recent.rs, #722).
    system_recent: Option<Vec<std::path::PathBuf>>,
    /// `.editorconfig` indentation per tab and the indentation guessed
    /// from its text (#563), keyed by the file they were read for.
    tab_indent: HashMap<TabId, TabIndent>,
    /// Per tab, the history entry of its last Convert Indentation and
    /// whether it was applied when the indentation was last guessed: Undo
    /// or Redo over it guesses again (#568).
    indent_converts: HashMap<TabId, (u64, bool)>,
    /// The Smart Actions run on each tab, for Save Last Actions as Recipe…
    /// (#957), and those the name field is asking about.
    action_runs: HashMap<TabId, text3_app::recipe_save::History>,
    recipe_draft: Vec<text3_app::recipe_save::Action>,
    /// The recipe being edited (#1030); hidden while another window is open.
    recipe_editor: Option<recipe_editor::RecipeEditor>,
    /// The status bar's caret position (tab, text revision, caret, line,
    /// column): counting the grapheme clusters before a caret deep in a
    /// long line is not free, so it is done when the caret or text moves,
    /// and a caret move along the same line counts only what it passed
    /// (#624).
    position: std::cell::Cell<Option<CaretPosition>>,
    /// Split editor: the panes, each showing a tab, and which has focus
    /// (its tab is the active tab). `None` without a split.
    split: Option<Panes<TabId>>,
    /// The window's size and place, kept in the session (#421).
    window: WindowPlace,
    /// Display state of split panes in slots 1 and up, per tab (slot 0
    /// uses `views`, like the single area).
    pane_views: HashMap<(usize, TabId), EditorView>,
    /// The settings file waiting for [`Dialog::ImportSettings`] (#1139).
    settings_import: Option<Box<settings_transfer::Import>>,
    /// Saves cut short by a crash (#1245).
    cut: cut_saves::CutSaves,
    /// Save files automatically (#1138).
    auto_save: auto_save::AutoSave,
    /// Log viewer tabs (#187), by their tab.
    logs: HashMap<TabId, crate::logview::LogView>,
    /// For work started outside a frame (e.g. opening a file).
    ctx: egui::Context,
    /// While a split pane is drawn: its editor's accessible name, which
    /// says which pane it is.
    pane_ax: Option<String>,
    /// A command ran from the palette: give the document keyboard focus
    /// back if nothing else took it.
    refocus: bool,
    /// A running update check and whether the user asked for it.
    update: Option<(
        std::sync::mpsc::Receiver<Result<UpdateStatus, UpdateError>>,
        bool,
    )>,
    /// What an automatic check found: a status-bar notice until it is
    /// clicked or Text³ quits (#295).
    update_notice: Option<FoundUpdate>,
    /// This executable's commit and build time, if it is a published
    /// build (tests set it by hand).
    build: Option<text3_app::update::Build>,
    /// Command whose new shortcut is being recorded in Settings.
    recording: Option<MenuAction>,
    /// Commands that lost their shortcut to the last recorded one.
    shortcut_moved: Vec<String>,
    /// Result of the last Notepad++ shortcut import (text, is error).
    shortcut_import: Option<(String, bool)>,
    /// The result line of the last Import theme (text, is an error).
    theme_import: Option<(String, bool)>,
    palette: Palette,
    /// Spell check (roadmap): per-tab switch, engine, caches.
    spell: spelling::SpellState,
    /// Comparison tabs (#187), by their tab.
    compares: HashMap<TabId, Compare>,
    /// Distraction-free mode, and whether the window was full screen
    /// before it (then it stays so on leaving).
    focus_mode: Option<bool>,
    /// Full screen was reported during this distraction-free session.
    /// A false report before it can be part of the entry transition.
    focus_fullscreen_seen: bool,
    /// The status message shown as a chip in distraction-free mode, and
    /// when it appeared (shown for a few seconds).
    status_chip: Option<(String, f64)>,
    disk: disk::DiskState,
    /// The folder sidebar (roadmap); listed only while shown.
    sidebar: crate::sidebar::Sidebar,
    /// The floating window with keyboard focus, this frame and the last
    /// (Close Tab is dispatched before the windows are drawn).
    floating_now: Option<Floating>,
    /// The floating window and its widget that had the keyboard last, while
    /// the palette, a menu or a dialog has it (#1116).
    floating_home: Option<(Floating, egui::Id)>,
    /// The keyboard goes back to `floating_home` once it can.
    home_due: bool,
    /// An in-window menu is open.
    menu_open: bool,
    floating_last: Option<Floating>,
    /// The floating windows open last frame (one at a time).
    floating_open: Vec<Floating>,
    ui_fonts: UiFonts,
    /// The font list's filter (#198).
    font_pick: PickState,
    /// The Settings › Appearance theme list's highlighted row (#362).
    theme_pick: PickState,
    encoding_pick: Option<EncodingPick>,
    structured: std::collections::HashSet<TabId>,
    structured_cache: HashMap<TabId, (Revision, Option<char>, Structured)>,
    csv_delimiter: HashMap<TabId, char>,
    csv_grids: HashMap<TabId, crate::structured::GridState>,
    trees: HashMap<TabId, crate::structured::TreeState>,
    md_modes: HashMap<TabId, MdMode>,
    /// Markdown tabs with no picked mode that went above
    /// `DEFAULT_SPLIT_MAX_BYTES`: they stay the source (#364).
    md_auto_source: std::collections::HashSet<TabId>,
    /// Width the Markdown columns of the focused pane had when last drawn
    /// (`md_mode`), for the View › Markdown check mark.
    md_pane_width: Option<f32>,
    /// Parsed Markdown per tab, with the revision it was parsed at: the
    /// current one, or an older one while a newer parse runs (#435).
    md_cache: HashMap<TabId, MdModel>,
    /// Parses Markdown of large documents off the UI thread after edits;
    /// started with the first such edit.
    md_parser: Option<crate::mdparse::MdParser>,
    /// The worker died (a parser panic): everything parses in place.
    md_parser_lost: bool,
    /// Accessibility was on for the preview drawn last: the worker makes
    /// the blocks' screen reader text with each model (#443).
    md_speaks: bool,
    /// Revision last handed to `md_parser`, per tab and kind (for the
    /// headings only, or the preview's model).
    md_requested: HashMap<(TabId, bool), Revision>,
    /// Caret line the preview was last scrolled to, per tab and pane.
    md_synced: HashMap<(TabId, usize), usize>,
    /// Block heights of the preview, per tab and pane (#387).
    md_layout: HashMap<(TabId, usize), preview::Layout>,
    /// Heading anchor to scroll the preview to, per tab.
    md_anchor: HashMap<TabId, String>,
    images: std::cell::RefCell<crate::imagecache::ImageCache>,
    applied_theme: Option<ThemeKey>,
    /// The title bar theme handed to Windows (#341), once it has been:
    /// dark, and whether Text³ follows the system.
    #[cfg(windows)]
    title_bar_dark: Option<(bool, bool)>,
    /// The caption still has to be repainted once the window is shown
    /// (#341, [`text3_platform::repaint_caption`]).
    #[cfg(windows)]
    caption_pending: bool,
    /// The system asks for more contrast (#190), read at start, when the
    /// window regains focus and when the system theme changes.
    os_high_contrast: bool,
    /// The Linux desktop's light or dark and contrast (#1239).
    appearance: appearance::SystemAppearance,
    /// Window focus and system theme last frame, to notice those changes.
    seen_system: (bool, Option<egui::Theme>),
    /// Bundled and user colour themes, and user theme files that failed
    /// (#501: the folder is read in the background).
    themes: user_themes::UserThemes,
    /// The icon pack list and the chosen pack's state (#937).
    icon_packs: icon_packs::IconPacks,
    /// Set once the session was recorded for the current quit attempt.
    quit_recorded: bool,
    /// A quit that keeps drawing while writes finish (#604).
    quit_wait: Option<quit_wait::QuitWait>,
    /// The quit already waited for local history, or was told not to:
    /// `on_exit` does not wait for it again.
    quit_history_done: bool,
    /// The file whose local-history copy was queued last (the quit's
    /// status message names it).
    history_name: Option<String>,
    /// The main window as the system knows it (HWND, content NSView, X11
    /// or Wayland window), taken once at the first frame: to hide it
    /// before an exit that waits (#604, #616), for macOS's key path
    /// (#649) and as the owner of the print and save dialogs (#637, #667).
    native_window: Option<text3_platform::NativeWindow>,
    /// SIGTERM or SIGHUP is being handled (#616).
    terminating: bool,
    /// Files dropped or opened from the system while a quit waits
    /// (#604), opened once it no longer does.
    deferred_opens: Vec<std::path::PathBuf>,
    /// Tabs whose unsaved text hot exit kept for the next start during the
    /// current quit attempt, at that revision: they are not asked about
    /// unless edited since.
    hot_exited: Vec<(TabId, Revision)>,
    /// Marks this instance as running to others sharing the recovery folder.
    owner: Option<text3_io::recovery::OwnerLock>,
    /// The tab the strip last scrolled into view (a new or switched-to
    /// tab past the edge of an overflowing strip is brought into view).
    tab_in_view: Option<TabId>,
    /// The tab scroll arrows' state as last laid out (#550).
    tab_scroll: TabScroll,
    /// A tab scroll arrow held down: its direction (true: right) and when
    /// it scrolls again.
    tab_arrow_hold: Option<(bool, f64)>,
    /// Where a tab scroll arrow scrolls the strip to, from the next pass.
    tab_scroll_to: Option<f32>,
    /// Keyboard focus between regions (F6, Tab at region edges).
    focus: crate::focus::FocusCycle,
    /// Input held for the next frame (shell/input_order.rs).
    input_order: input_order::InputOrder,
    #[cfg(target_os = "macos")]
    native_menu: Option<menu::NativeMenu>,
    /// macOS: the native menu is built once the first frame is on screen
    /// (building it takes about 12 ms); until then no in-window menu bar.
    #[cfg(target_os = "macos")]
    menu_pending: bool,
    /// `TEXT3_BENCH`: the workload being measured (shell/bench.rs).
    bench: Option<bench::Driver>,
    /// When the last frame started and whether it had input
    /// (shell/pacing.rs).
    last_frame: Option<std::time::Instant>,
    last_input: bool,
    /// When the last frame with input from the user ([`pacing::user_input`])
    /// started.
    last_user_input: Option<std::time::Instant>,
    /// No waiting for the display's rate: frame times are then work alone.
    #[cfg(test)]
    unpaced: bool,
    /// macOS: the wait after an input frame for the display the window is
    /// on, when and for which window place it was asked (shell/pacing.rs,
    /// D44).
    display_hold: Option<(pacing::HoldKey, std::time::Instant, std::time::Duration)>,
}

impl Shell {
    /// Install the native menu bar where supported. Set
    /// `TEXT3_IN_WINDOW_MENU=1` to force the
    /// in-window menu.
    /// macOS: use the native menu bar. It is built at the start of the
    /// second frame ([`Self::build_pending_menu`]), so the first frame is
    /// not held up.
    pub fn install_menu(&mut self, ctx: &egui::Context) {
        #[cfg(target_os = "macos")]
        if text3_app::migrate::var_os("IN_WINDOW_MENU").is_none() {
            self.menu_pending = true;
            // Make sure the second frame comes without waiting for input.
            ctx.request_repaint();
        }
        #[cfg(not(target_os = "macos"))]
        let _ = ctx;
    }

    /// Build the native menu asked for by [`Self::install_menu`]. If that
    /// fails, the in-window menu bar is shown from this frame on.
    #[cfg(target_os = "macos")]
    fn build_pending_menu(&mut self, ctx: &egui::Context) {
        if !std::mem::take(&mut self.menu_pending) {
            return;
        }
        let ctx = ctx.clone();
        let label = |id: &str| self.t(id, &[]);
        self.native_menu =
            menu::NativeMenu::install(&label, &self.settings.keymap, move || ctx.request_repaint());
        // Keys no menu item can take skip AppKit's menu search, which
        // rebuilds the Window menu on every key (#649).
        #[cfg(target_os = "macos")]
        if self.native_menu.is_some() {
            text3_platform::skip_menu_search_for_plain_keys(self.native_window.unwrap_or_default());
        }
    }

    fn has_native_menu(&self) -> bool {
        #[cfg(target_os = "macos")]
        return self.native_menu.is_some() || self.menu_pending;
        #[cfg(not(target_os = "macos"))]
        false
    }

    /// Indentation text and tab width for a tab, working out (once per
    /// file) what `.editorconfig` configures and the indentation the file
    /// already uses (#563). The text follows [`Self::indent_of`]; tab
    /// characters are drawn [`Self::tab_width_of`] wide.
    fn tab_indent(&mut self, id: TabId) -> (String, usize) {
        let pos = self.ws.position(id);
        let path = pos.and_then(|i| self.ws.tabs()[i].editor.file().map(|f| f.path.clone()));
        // Undo or Redo stepped over a Convert Indentation: guess again.
        if let Some(&(edit, was)) = self.indent_converts.get(&id) {
            match pos.and_then(|i| self.ws.tabs()[i].editor.document().is_applied(edit)) {
                Some(now) if now != was => {
                    self.indent_converts.insert(id, (edit, now));
                    self.tab_indent.remove(&id);
                }
                Some(_) => {}
                None => {
                    self.indent_converts.remove(&id);
                }
            }
        }
        let fresh = self.tab_indent.get(&id).is_some_and(|(p, ..)| *p == path);
        if !fresh {
            let makefile = path
                .as_deref()
                .and_then(Path::file_name)
                .is_some_and(|n| text3_core::indent::needs_tabs(&n.to_string_lossy()));
            let guess = if makefile {
                Some(text3_core::indent::IndentGuess::Tabs)
            } else {
                pos.and_then(|i| {
                    text3_core::indent::guess(self.ws.tabs()[i].editor.document().rope())
                })
            };
            let config = path
                .as_deref()
                .map(text3_app::editorconfig::config_for)
                .unwrap_or_default();
            self.tab_indent.insert(id, (path, config, guess));
        }
        let (tabs, width) = self.indent_of(id);
        let text = if tabs {
            "\t".to_owned()
        } else {
            " ".repeat(width)
        };
        (text, self.tab_width_of(id))
    }

    /// What a tab's Tab key inserts: tabs or not, and the indentation
    /// width. The status-bar choice, else `.editorconfig`, else the file's
    /// own indentation (as last read by [`Self::tab_indent`]), else the
    /// settings.
    fn indent_of(&self, id: TabId) -> (bool, usize) {
        let (config, guess) = self
            .tab_indent
            .get(&id)
            .map_or((Default::default(), None), |(_, c, g)| (c.indent, *g));
        let o = self.indent_override.get(&id).copied().unwrap_or_default();
        let indent = text3_app::editorconfig::Indent {
            tabs: o.tabs.or(config.tabs),
            size: o.size.or(config.size),
        }
        .or_guess(guess);
        (
            indent.tabs.unwrap_or(!self.settings.insert_spaces),
            indent
                .size
                .unwrap_or(usize::from(self.settings.tab_width))
                .clamp(1, 16),
        )
    }

    /// Where the column guide of a tab is: the length `.editorconfig` sets
    /// for its file (none for `off`), else the settings' column. That file
    /// never turns the guide on.
    fn guide_of(&self, id: TabId) -> Option<usize> {
        use text3_app::editorconfig::MaxLine;
        if !self.settings.column_guide {
            return None;
        }
        match self.tab_indent.get(&id).and_then(|(_, c, _)| c.max_line) {
            Some(MaxLine::Off) => None,
            Some(MaxLine::Columns(n)) => Some(n),
            Some(MaxLine::Unset) | None => Some(usize::from(self.settings.guide_column)),
        }
    }

    /// Columns a tab character takes: the status-bar choice, else
    /// `.editorconfig`, else the settings. A width guessed from the file's
    /// spaces does not change how its tabs are drawn.
    /// The active tab's caret line and column, columns counted as the
    /// caret steps (grapheme clusters, #624); see [`Shell::position`].
    fn caret_line_column(&self) -> (usize, usize) {
        let tab = self.ws.active();
        let doc = tab.editor.document();
        let (rope, rev) = (doc.rope(), doc.revision());
        let head = tab.editor.selections().primary().head.min(rope.len_chars());
        if let Some((id, r, h, line, col)) = self.position.get()
            && id == tab.id
            && r == rev
        {
            if h == head {
                return (line, col);
            }
            // Along the same line, nearby, from one cluster edge to another:
            // count only the clusters passed. (A caret Find or a parser
            // error put inside a cluster is counted in full. Deeper than
            // 256 Ki chars into a line that is not all ASCII, this count
            // and a full one may differ: see `wrap::line_column`.)
            let (a, b) = (h.min(head), h.max(head));
            if b - a <= 4096
                && h <= rope.len_chars()
                && rope.char_to_line(head) == line
                && rope.char_to_line(h) == line
                && text3_core::grapheme::is_boundary(rope, h)
                && text3_core::grapheme::is_boundary(rope, head)
            {
                let passed = text3_core::wrap::clusters_in(rope.slice(a..b));
                let col = if head > h {
                    col + passed
                } else {
                    col.saturating_sub(passed)
                };
                self.position.set(Some((id, rev, head, line, col)));
                return (line, col);
            }
        }
        let (line, col) = text3_core::wrap::line_column(rope, head);
        self.position.set(Some((tab.id, rev, head, line, col)));
        (line, col)
    }

    /// How many columns a tab character takes in tab `id`.
    fn tab_width_of(&self, id: TabId) -> usize {
        let config = self.tab_indent.get(&id).map(|(_, c, _)| c);
        let config = config.and_then(|c| c.tab_width.or(c.indent.size));
        self.indent_override
            .get(&id)
            .and_then(|o| o.size)
            .or(config)
            .unwrap_or(usize::from(self.settings.tab_width))
            .clamp(1, 16)
    }

    /// Reopen `path` with `encoding`, replacing its tab in place (Revert,
    /// Reopen with Encoding); its indentation is guessed again.
    fn reopen_as(&mut self, path: &Path, encoding: TextEncoding) -> Result<usize, LoadError> {
        let i = self.ws.open_as(path, encoding)?;
        let id = self.ws.tabs()[i].id;
        self.tab_indent.remove(&id);
        self.indent_converts.remove(&id);
        Ok(i)
    }

    /// Remember a file the user opened or saved in Open Recent and in
    /// the system's recent documents.
    fn note_recent(&mut self, path: &Path) {
        let path = self.remember_recent(path);
        self.queue_system_recent(path);
    }

    /// Remember a file in Open Recent. Returns its canonical path.
    fn remember_recent(&mut self, path: &Path) -> std::path::PathBuf {
        // Commit messages and other programs' temporary files (#1131).
        if self.terminal.waited_for {
            return path.canonicalize().unwrap_or_else(|_| path.to_owned());
        }
        let canonical = self.recent.push(path);
        if let Some(dir) = &self.settings_dir {
            let _ = self.recent.save(dir);
            text3_app::bookmarks::remember(dir, path);
        }
        canonical
    }

    /// The open panel for a folder, started at `at`, with `message` above
    /// it (empty: none). In the store build the chosen folder's access is
    /// kept for later starts (#229).
    fn choose_folder(&mut self, at: Option<&Path>, message: &str) -> Option<std::path::PathBuf> {
        let dir = match self.folder_access.choose {
            Some(choose) => self.native_dialog(|_| choose(at, message)),
            None => self.native_dialog(|mut d| {
                if let Some(at) = at.filter(|_| !message.is_empty()) {
                    d = d.set_directory(at);
                }
                if !message.is_empty() {
                    // The panel's message on macOS (NSOpenPanel setMessage).
                    d = d.set_title(message);
                }
                d.pick_folder()
            }),
        }?;
        if let Some(cfg) = &self.settings_dir {
            text3_app::bookmarks::remember(cfg, &dir);
        }
        Some(dir)
    }

    /// When the store build may not read `dir`: the open panel, started
    /// at `dir`, to let the user give access. Returns the folder to use
    /// (the chosen one, or `dir` itself when no access is needed) or None
    /// when there is still no access.
    fn ask_folder_access(&mut self, dir: &Path) -> Option<std::path::PathBuf> {
        if !(self.folder_access.denied)(dir) {
            return Some(dir.to_owned());
        }
        let name = folder_name(dir);
        let message = self.t("folder-access-message", &[("folder", name.into())]);
        self.choose_folder(Some(dir), &message)
            .filter(|d| !(self.folder_access.denied)(d))
    }

    /// Find in Folder's Search: start it, after getting access to the
    /// folder in the store build.
    fn folder_search(&mut self, ctx: &egui::Context) {
        let Some(root) = self.folder.root.clone() else {
            return;
        };
        if (self.folder_access.denied)(&root) {
            let name = folder_name(&root);
            let refused = self.t("folder-search-no-access", &[("folder", name.into())]);
            self.folder.refuse(refused);
            match self.ask_folder_access(&root) {
                Some(dir) => self.folder.root = Some(dir),
                None => return,
            }
        }
        self.folder.start(ctx);
    }

    /// The Find in Folder check box (#1137): remembered, and a search made
    /// with the other choice is made again.
    fn set_search_ignored(&mut self, on: bool, ctx: &egui::Context) {
        self.settings.search_ignored = on;
        self.folder.search_ignored = on;
        self.save_settings();
        if self.folder.searched() {
            self.folder_search(ctx);
        }
    }

    /// Load the recent-files list and add the files open at startup.
    pub fn init_recent(&mut self) {
        if let Some(dir) = &self.settings_dir {
            self.recent = text3_app::recent::Recent::load(dir);
        }
        let paths: Vec<std::path::PathBuf> = self
            .ws
            .tabs()
            .iter()
            .filter_map(|t| t.editor.file().map(|f| f.path.clone()))
            .collect();
        for p in paths.iter().rev() {
            self.remember_recent(p);
        }
    }

    /// Where saved versions are kept (`None` disables local history).
    /// Show a one-off message in the status bar.
    pub fn notify(&mut self, message: String) {
        self.status = Some((message, false));
    }

    /// A localized message without arguments.
    pub fn tr(&self, id: &str) -> String {
        self.t(id, &[])
    }

    pub fn set_history(&mut self, store: Option<text3_io::history::HistoryStore>) {
        // A clear cut off when the app last ended is finished in the
        // background (rare: only when its marker was found).
        if let Some(store) = store.clone().filter(|s| s.purge_pending()) {
            let previous = self.history_job.take();
            self.history_job = history_thread("text3-history", move || {
                if let Some(previous) = previous {
                    let _ = previous.join();
                }
                if let Err(e) = store.resume_purge() {
                    eprintln!("text3: earlier local history clear not finished: {e}");
                }
            });
        }
        self.history = store;
    }

    /// Show a split layout restored from the session.
    pub fn set_split(&mut self, split: Option<Panes<TabId>>) {
        self.split = split.filter(|s| s.is_split());
    }

    pub fn new(
        ws: Workspace,
        l10n: Localizer,
        load_errors: Vec<(std::path::PathBuf, LoadError)>,
        restored: usize,
        session_file: Option<std::path::PathBuf>,
        settings: Settings,
        settings_dir: Option<std::path::PathBuf>,
    ) -> Self {
        let status = (restored > 0).then(|| (l10n.get("status-recovered"), false));
        let saved_macros = settings_dir
            .as_deref()
            .map(MacroStore::load)
            .unwrap_or_default();
        let mut shell = Self {
            ws,
            views: HashMap::new(),
            l10n,
            dialog: None,
            status,
            #[cfg(target_os = "linux")]
            file_dialog_probe: None,
            #[cfg(target_os = "linux")]
            file_dialog_parent: None,
            title: String::new(),
            allow_close: false,
            find: FindBar::default(),
            vim_prompt: None,
            // The project folder from the last run (its store-build access
            // comes back with the remembered bookmarks).
            folder: {
                let mut f = crate::folderpanel::FolderPanel::default();
                f.root = settings.project_folder.clone().filter(|p| p.is_dir());
                f
            },
            folder_access: FolderAccess::default(),
            trash: text3_app::fileops::system_trash,
            syntax: None,
            words: words::WordState::default(),
            changes: changes::ChangeState::default(),
            print: print::PrintState::default(),
            print_keyed: false,
            bracket_jump: None,
            spans: HashMap::new(),
            span_ids: HashMap::new(),
            requested: HashMap::new(),
            counts: None,
            counts_open: false,
            session_file,
            settings,
            settings_dir,
            settings_open: false,
            zoom: zoom::Zoom::default(),
            history: None,
            history_job: None,
            purge_job: None,
            history_open: false,
            macro_cmds: Vec::new(),
            saved_macros,
            replace_preview: None,
            recipe_job: None,
            #[cfg(feature = "extension-code")]
            code: Default::default(),
            recipe_list: None,
            recipe_listing: None,
            install: None,
            about_open: false,
            support_open: false,
            support_off: false,
            shop: Default::default(),
            about_logo: [None, None],
            headings: None,
            goto: Default::default(),
            default_apps: None,
            outline_open: false,
            lang_override: HashMap::new(),
            lang_pick: None,
            user_langs: Default::default(),
            ext: Default::default(),
            indent_override: HashMap::new(),
            settings_tab: SettingsTab::General,
            toolbar: Default::default(),
            toolbar_page: Default::default(),
            toolbar_slots: None,
            toolbar_surrender: None,
            settings_focus: false,
            shortcut_filter: String::new(),
            font_families: None,
            font_rx: None,
            font_wanted: None,
            allowed_image_dirs: Vec::new(),
            outline_follow: false,
            recent: Default::default(),
            system_recent: None,
            tab_indent: HashMap::new(),
            indent_converts: HashMap::new(),
            action_runs: HashMap::new(),
            recipe_draft: Vec::new(),
            recipe_editor: None,
            position: std::cell::Cell::new(None),
            split: None,
            window: WindowPlace::default(),
            pane_views: HashMap::new(),
            settings_import: None,
            auto_save: auto_save::AutoSave::default(),
            cut: Default::default(),
            logs: HashMap::new(),
            ctx: egui::Context::default(),
            pane_ax: None,
            refocus: false,
            update: None,
            update_notice: None,
            build: text3_app::update::this_build(),
            recording: None,
            shortcut_moved: Vec::new(),
            shortcut_import: None,
            theme_import: None,
            palette: Palette::default(),
            compares: HashMap::new(),
            focus_mode: None,
            focus_fullscreen_seen: false,
            status_chip: None,
            disk: Default::default(),
            sidebar: crate::sidebar::Sidebar::default(),
            spell: Default::default(),
            floating_now: None,
            floating_home: None,
            home_due: false,
            menu_open: false,
            floating_last: None,
            floating_open: Vec::new(),
            ui_fonts: UiFonts::default(),
            font_pick: PickState::default(),
            theme_pick: PickState::default(),
            encoding_pick: None,
            structured: Default::default(),
            structured_cache: HashMap::new(),
            csv_delimiter: HashMap::new(),
            csv_grids: HashMap::new(),
            trees: HashMap::new(),
            md_modes: HashMap::new(),
            md_auto_source: std::collections::HashSet::new(),
            md_pane_width: None,
            md_cache: HashMap::new(),
            md_parser: None,
            md_parser_lost: false,
            md_speaks: false,
            md_requested: HashMap::new(),
            md_synced: HashMap::new(),
            md_layout: HashMap::new(),
            md_anchor: HashMap::new(),
            images: Default::default(),
            applied_theme: None,
            #[cfg(windows)]
            title_bar_dark: None,
            #[cfg(windows)]
            caption_pending: true,
            os_high_contrast: text3_platform::high_contrast(),
            appearance: Default::default(),
            seen_system: (true, None),
            themes: Default::default(),
            icon_packs: Default::default(),
            quit_recorded: false,
            quit_wait: None,
            quit_history_done: false,
            history_name: None,
            native_window: Default::default(),
            terminating: false,
            deferred_opens: Vec::new(),
            terminal: Default::default(),
            hot_exited: Vec::new(),
            owner: None,
            tab_in_view: None,
            tab_scroll: TabScroll::default(),
            tab_arrow_hold: None,
            tab_scroll_to: None,
            focus: Default::default(),
            input_order: Default::default(),
            #[cfg(target_os = "macos")]
            native_menu: None,
            #[cfg(target_os = "macos")]
            menu_pending: false,
            bench: text3_app::benchprobe::config().map(bench::Driver::new),
            last_frame: None,
            last_input: false,
            last_user_input: None,
            #[cfg(test)]
            unpaced: false,
            display_hold: None,
        };
        // Files that are not UTF-8/UTF-16 go to the encoding picker; other
        // failures are reported together.
        let mut messages = Vec::new();
        for (path, e) in &load_errors {
            match e {
                LoadError::Decode { .. } if shell.encoding_pick.is_none() => {
                    shell.start_reopen(path)
                }
                _ => messages.push(describe_load_error(&shell.l10n, path, e)),
            }
        }
        if !messages.is_empty() {
            shell.dialog = Some(Dialog::Error(messages.join("\n")));
        }
        shell.focus_active();
        shell
    }

    fn t(&self, id: &str, args: &[(&str, FluentValue<'_>)]) -> String {
        tr(&self.l10n, id, args)
    }

    /// Labels of the editor's right-click menu.
    fn context_labels(&self) -> ContextLabels {
        ContextLabels {
            cut: self.t("edit-cut", &[]),
            copy: self.t("edit-copy", &[]),
            paste: self.t("edit-paste", &[]),
            select_all: self.t("edit-select-all", &[]),
            stage_change: if text3_app::MAC_STORE {
                String::new()
            } else {
                self.t("edit-stage-change", &[])
            },
            discard_change: self.t("edit-discard-change", &[]),
            open_link: self.t("tools-open-link", &[]),
        }
    }

    /// Move to the next or previous match and select it.
    fn find_step(&mut self, forward: bool) {
        let id = self.ws.active().id;
        self.find.refresh(id, &self.ws.active().editor, &self.ctx);
        let sel = self.editor().selections().primary().range();
        let from = if forward { sel.end } else { sel.start };
        if let Some(i) = self.find.matches.next_from(from, forward) {
            let r = self.find.matches.ranges[i].clone();
            self.editor_mut().select(r);
            self.active_view(id).reveal();
        }
    }

    fn find_event(&mut self, event: FindEvent) {
        let id = self.ws.active().id;
        match event {
            FindEvent::Next => self.find_step(true),
            FindEvent::Prev => self.find_step(false),
            FindEvent::Close => {
                self.find.open = false;
                self.focus_active();
            }
            FindEvent::Replace | FindEvent::ReplaceAll if self.quit_wait.is_some() => {}
            FindEvent::Replace => {
                self.find.refresh(id, &self.ws.active().editor, &self.ctx);
                let with = self.find.replacement.clone();
                if let Some(m) = self.find.matcher().cloned() {
                    self.editor_mut().replace_selected(&m, &with);
                }
                self.find_step(true);
            }
            FindEvent::ReplaceAll => {
                self.find.refresh(id, &self.ws.active().editor, &self.ctx);
                let with = self.find.replacement.clone();
                // Show what would change; nothing is replaced until the
                // user confirms.
                if let Some(m) = self.find.matcher().cloned() {
                    let doc = self.editor().document();
                    let (tx, count) = m.replace_all(doc.rope(), &with);
                    if count == 0 {
                        let msg = self.t("status-replaced", &[("count", 0.into())]);
                        self.status = Some((msg, false));
                        return;
                    }
                    let lines =
                        text3_core::search::Matcher::preview(doc.rope(), &tx, PREVIEW_LINES);
                    self.replace_preview = Some(ReplacePreview {
                        tab: id,
                        revision: doc.revision(),
                        tx: Some(tx),
                        recipe: None,
                        count,
                        lines,
                    });
                }
            }
        }
    }

    fn editor(&self) -> &Editor {
        &self.ws.active().editor
    }

    fn editor_mut(&mut self) -> &mut Editor {
        &mut self.ws.active_mut().editor
    }

    fn name_of(&self, ed: &Editor) -> String {
        ed.file_name().unwrap_or_else(|| self.t("untitled", &[]))
    }

    fn display_name(&self) -> String {
        self.tab_title(self.ws.active())
    }

    /// A tab's title: the file name, or for a viewer tab (#187) the log's
    /// file name or "left ↔ right".
    fn tab_title(&self, tab: &text3_app::workspace::Tab) -> String {
        if let Some(log) = self.logs.get(&tab.id) {
            return file_label(&log.path);
        }
        if let Some(c) = self.compares.get(&tab.id) {
            let (l, r) = self.compare_names(c);
            return format!("{l} ↔ {r}");
        }
        self.name_of(&tab.editor)
    }

    /// The names of a comparison's two sides.
    fn compare_names(&self, c: &Compare) -> (String, String) {
        let name = |id: TabId| {
            self.ws
                .position(id)
                .map(|i| self.name_of(&self.ws.tabs()[i].editor))
                .unwrap_or_default()
        };
        let right = match &c.right {
            Side::Tab(id) => name(*id),
            Side::Text { label, .. } => label.clone(),
        };
        (name(c.left), right)
    }

    /// The log viewer in the active tab, if it is one.
    fn active_log(&self) -> Option<&crate::logview::LogView> {
        self.logs.get(&self.ws.active().id)
    }

    fn active_log_mut(&mut self) -> Option<&mut crate::logview::LogView> {
        self.logs.get_mut(&self.ws.active().id)
    }

    fn focus_active(&mut self) {
        let id = self.ws.active().id;
        if self.pane_mode(id, None) == PaneContent::Structured {
            // The grid or tree takes the keys, as the editor would.
            let ed = &self.ws.active().editor;
            let target = match Self::data_kind(ed) {
                Some(DataKind::Csv | DataKind::Tsv) => grid_id(id),
                _ => tree_id(id),
            };
            self.ctx.memory_mut(|m| m.request_focus(target));
            return;
        }
        if self.pane_mode(id, None) == PaneContent::Preview {
            let slot = self.split.as_ref().map_or(0, |s| s.focused().slot);
            self.ctx
                .memory_mut(|m| m.request_focus(preview_focus_id(id, slot)));
            return;
        }
        self.active_view(id).request_focus();
    }

    /// The view showing the active tab: the focused pane's in a split.
    fn active_view(&mut self, id: TabId) -> &mut EditorView {
        let slot = self.split.as_ref().map_or(0, |s| s.focused().slot);
        self.slot_view(slot, id)
    }

    /// The display state of tab `id` in pane slot `slot`.
    fn slot_view(&mut self, slot: usize, id: TabId) -> &mut EditorView {
        if slot == 0 {
            self.views.entry(id).or_default()
        } else {
            self.pane_views.entry((slot, id)).or_default()
        }
    }

    /// Whether `action` works in a viewer tab (#187): file, window and app
    /// commands; for a log also Find (its filter), Go to Line and the
    /// path commands. Commands on the document are disabled.
    fn viewer_allows(&self, action: MenuAction) -> bool {
        use MenuAction as A;
        let log = self.active_log().is_some();
        match action {
            A::New
            | A::Open
            | A::OpenRecent
            | A::OpenLog
            | A::SaveAll
            | A::Quit
            | A::CloseTab
            | A::CloseOthers
            | A::CloseAll
            | A::ReopenTab
            | A::NextTab
            | A::PrevTab
            | A::MoveTabLeft
            | A::MoveTabRight
            | A::Settings
            | A::ZoomIn
            | A::ZoomOut
            | A::ZoomReset
            | A::CommandPalette
            | A::GotoAnything
            | A::FindInFolder
            | A::Toolbar
            | A::FolderSidebar
            | A::OpenFolder
            | A::CheckUpdates
            | A::OpenLanguagesFolder
            | A::OpenExtensionsFolder
            | A::InstallExtensionFolder
            | A::InstallExtensionFile
            | A::ManageExtensions
            | A::ExportSettings
            | A::ImportSettings
            | A::NewRecipe
            | A::EditRecipe
            | A::ClearHistory
            | A::FocusNextRegion
            | A::FocusPrevRegion
            | A::About
            | A::Help
            | A::KeyboardShortcuts
            | A::ReportProblem
            | A::Support => true,
            A::Find | A::GoToLine | A::CopyPath | A::Reveal | A::LogFollow => log,
            A::CompareIgnoreWhitespace => !log,
            _ => false,
        }
    }

    fn save_settings(&mut self) {
        self.zoom.unsaved = false;
        if let Some(dir) = &self.settings_dir
            && let Err(e) = self.settings.save(dir)
        {
            let msg = self.t("settings-save-failed", &[("reason", e.to_string().into())]);
            self.status = Some((msg, true));
        }
    }

    /// Create a folder in the settings folder (themes, languages) if
    /// needed and show it in the file manager; a failure is reported in
    /// the status bar with the message `failed`.
    fn open_settings_folder(&mut self, dir: &Path, failed: &str) {
        let result = std::fs::create_dir_all(dir).and_then(|()| {
            if text3_platform::open_in_finder(dir) {
                return Ok(());
            }
            use text3_platform::{SystemDir, system_program};
            let missing = || std::io::Error::other("the system folder was not found");
            let program = if cfg!(target_os = "macos") {
                system_program("open", SystemDir::System).ok_or_else(missing)?
            } else if cfg!(windows) {
                system_program("explorer.exe", SystemDir::Windows).ok_or_else(missing)?
            } else {
                "xdg-open".into()
            };
            std::process::Command::new(program)
                .arg(dir)
                .spawn()
                .map(drop)
        });
        if let Err(e) = result {
            let msg = self.t(failed, &[("reason", e.to_string().into())]);
            self.status = Some((msg, true));
        }
    }

    /// The chosen colour theme, if it is in the list.
    fn chosen_entry(&self) -> Option<&crate::themes::ThemeEntry> {
        let id = self.settings.color_theme.as_ref()?;
        self.themes.list.iter().find(|t| &t.id == id)
    }

    /// The palette of the chosen colour theme, if it is in the list.
    fn chosen_palette(&self) -> Option<&'static theme::Palette> {
        self.chosen_entry().map(|t| t.palette)
    }

    /// Run a text tool on the selection (or whole document) as one edit.
    fn run_tool(&mut self, action: MenuAction) {
        use text3_tools::{Newline, case::Style, json};
        let indent = self.settings.indent();
        let newline = self.editor().tool_newline();
        let ok = |s: String| Ok::<_, json::JsonError>(s);
        let result = match action {
            MenuAction::JsonValidate => {
                let range = self.editor().tool_range();
                let text: String = self.editor().document().rope().slice(range.clone()).into();
                json::validate_json(&text).map(|()| false)
            }
            MenuAction::JsonFormat => self
                .editor_mut()
                .transform(|t| json::format(t, &indent, newline)),
            MenuAction::JsonMinify => self.editor_mut().transform(json::minify),
            MenuAction::SortLines => self
                .editor_mut()
                .transform(|t| ok(text3_tools::sort_lines(t, false))),
            MenuAction::SortLinesDesc => self
                .editor_mut()
                .transform(|t| ok(text3_tools::sort_lines(t, true))),
            MenuAction::SortLinesNatural => self
                .editor_mut()
                .transform(|t| ok(text3_tools::sort_lines_natural(t))),
            MenuAction::SortLinesIgnoringCase => self
                .editor_mut()
                .transform(|t| ok(text3_tools::sort_lines_ignoring_case(t))),
            MenuAction::TitleCase => Ok(self.editor_mut().change_case(Style::Title)),
            MenuAction::CamelCase => Ok(self.editor_mut().change_case(Style::Camel)),
            MenuAction::PascalCase => Ok(self.editor_mut().change_case(Style::Pascal)),
            MenuAction::SnakeCase => Ok(self.editor_mut().change_case(Style::Snake)),
            MenuAction::KebabCase => Ok(self.editor_mut().change_case(Style::Kebab)),
            MenuAction::ConstantCase => Ok(self.editor_mut().change_case(Style::Constant)),
            MenuAction::UniqueLines => self
                .editor_mut()
                .transform(|t| ok(text3_tools::unique_lines(t))),
            MenuAction::TrimTrailing => self
                .editor_mut()
                .transform(|t| ok(text3_tools::trim_trailing_whitespace(t))),
            MenuAction::UpperCase => self
                .editor_mut()
                .transform(|t| ok(text3_tools::upper_case(t))),
            MenuAction::LowerCase => self
                .editor_mut()
                .transform(|t| ok(text3_tools::lower_case(t))),
            MenuAction::ToLf => self
                .editor_mut()
                .transform(|t| ok(text3_tools::convert_newlines(t, Newline::Lf))),
            MenuAction::ToCrLf => self
                .editor_mut()
                .transform(|t| ok(text3_tools::convert_newlines(t, Newline::CrLf))),
            _ => return,
        };
        match result {
            Ok(changed) => {
                let id = match (action, changed) {
                    (MenuAction::JsonValidate, _) => "tools-json-valid",
                    (_, true) => "tools-done",
                    (_, false) => "tools-no-change",
                };
                self.status = Some((self.t(id, &[]), false));
            }
            Err(e) => {
                // Put the caret on the problem.
                let range = self.editor().tool_range();
                let text: String = self.editor().document().rope().slice(range.clone()).into();
                let at = range.start + text[..e.offset.min(text.len())].chars().count();
                self.editor_mut().select(at..at);
                // Where the caret now is, columns as the status bar counts
                // them (#624).
                let (line, column) = self.caret_line_column();
                let id = self.ws.active().id;
                self.active_view(id).reveal();
                let msg = self.t(
                    "tools-json-error",
                    &[
                        ("line", ((line + 1) as i64).into()),
                        ("column", ((column + 1) as i64).into()),
                        ("reason", self.t(&json_reason_id(e.message), &[]).into()),
                    ],
                );
                self.status = Some((msg, true));
            }
        }
    }

    /// Smart Actions (#926): Base64, URL, timestamp and UUID conversions
    /// of every selection, or of the whole document when nothing is
    /// selected. All or nothing, one undo step.
    fn run_convert(&mut self, action: MenuAction) {
        use text3_tools::convert as c;
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs() as i64);
        let local = |t: i64| text3_platform::local_utc_offset(t);
        let result = match action {
            MenuAction::InsertUuid if self.editor().document().is_read_only() => Ok(false),
            MenuAction::InsertUuid => {
                let n = self.editor().selections().len();
                let ids: Vec<String> = (0..n).map(|_| c::random_uuid()).collect();
                self.editor_mut().insert_at_cursors(&ids);
                Ok(true)
            }
            MenuAction::Base64Encode => self.editor_mut().convert_each(|t| Ok(c::base64_encode(t))),
            MenuAction::Base64Decode => self.editor_mut().convert_each(c::base64_decode),
            MenuAction::UrlEncode => self.editor_mut().convert_each(|t| Ok(c::url_encode(t))),
            MenuAction::UrlDecode => self.editor_mut().convert_each(c::url_decode),
            MenuAction::TimestampUtc => self
                .editor_mut()
                .convert_each(|t| c::convert_timestamp(t, true, &|_| 0)),
            _ => self
                .editor_mut()
                .convert_each(|t| c::convert_timestamp(t, false, &local)),
        };
        let multi = self.editor().selections().len() > 1;
        let (msg, error) = match result {
            Ok(false) => (self.t("tools-no-change", &[]), false),
            Ok(true)
                if matches!(
                    action,
                    MenuAction::TimestampUtc | MenuAction::TimestampLocal
                ) =>
            {
                let zone = if action == MenuAction::TimestampUtc {
                    "UTC".to_owned()
                } else {
                    let offset = c::format_offset(local(now));
                    self.t("tools-zone-local", &[("offset", offset.into())])
                };
                (
                    self.t("tools-timestamp-done", &[("zone", zone.into())]),
                    false,
                )
            }
            Ok(true) => (self.t("tools-done", &[]), false),
            Err((c::ConvertError::TooLarge, _)) => (self.t("tools-too-large", &[]), true),
            Err((_, failed)) if multi => (
                self.t(
                    "tools-convert-partial",
                    &[("count", (failed as i64).into())],
                ),
                true,
            ),
            Err((e, _)) => {
                let (id, args) = match e {
                    c::ConvertError::Base64 { position } => (
                        "tools-base64-error",
                        vec![("position", (position as i64).into())],
                    ),
                    c::ConvertError::NotUtf8 => ("tools-base64-not-text", vec![]),
                    c::ConvertError::Percent { position } => (
                        "tools-url-error",
                        vec![("position", (position as i64).into())],
                    ),
                    _ => ("tools-timestamp-error", vec![]),
                };
                (self.t(id, &args), true)
            }
        };
        self.status = Some((msg, error));
    }

    /// Put the caret at the start of bookmarked `line` (a caret moved into
    /// a fold opens it).
    fn go_to_bookmark(&mut self, line: usize) {
        let id = self.ws.active().id;
        self.editor_mut().go_to(line, 0);
        self.active_view(id).reveal();
    }

    /// Enter or leave distraction-free mode: full screen, only the text.
    fn toggle_focus_mode(&mut self, ctx: &egui::Context) {
        match self.focus_mode.take() {
            None => {
                let was = ctx.input(|i| i.viewport().fullscreen.unwrap_or(false));
                self.focus_mode = Some(was);
                self.focus_fullscreen_seen = was;
                if !was {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(true));
                }
                self.status = Some((self.t("focus-mode-on", &[]), false));
            }
            Some(was) => {
                self.focus_fullscreen_seen = false;
                if !was {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
                }
                self.status = Some((self.t("focus-mode-off", &[]), false));
            }
        }
        self.focus_active();
    }

    /// Follow a full-screen exit made by the window system (green button,
    /// system shortcut, or View menu), after the mode has reached full screen.
    fn sync_focus_mode_fullscreen(&mut self, ctx: &egui::Context) {
        if self.focus_mode.is_none() {
            return;
        }
        match ctx.input(|i| i.viewport().fullscreen) {
            Some(true) => self.focus_fullscreen_seen = true,
            Some(false) if self.focus_fullscreen_seen => {
                self.focus_mode = None;
                self.focus_fullscreen_seen = false;
                self.status = Some((self.t("focus-mode-off", &[]), false));
                // The window system can leave full screen while a find or
                // dialog field has focus. Do not steal its next keystroke.
                if !self.text_field_focused(ctx) {
                    self.focus_active();
                }
            }
            _ => {}
        }
    }

    /// macOS: Ctrl+Cmd+F enters and leaves full screen, as in Apple's apps
    /// (#1067). The menu item AppKit adds answers only to fn+F since macOS
    /// 27. A command the user gave this chord wins: the native menu takes
    /// the key before the window gets it. It is a window command, so it
    /// also works with a dialog or a text field open.
    fn full_screen_key(&mut self, ctx: &egui::Context) {
        if self.recording.is_some() {
            return;
        }
        let pressed = ctx.input_mut(|i| {
            let mut pressed = false;
            i.events.retain(|e| {
                // Exact modifiers: Shift+Ctrl+Cmd+F is distraction-free mode.
                let hit = matches!(e, egui::Event::Key { key: egui::Key::F, pressed: true, repeat: false, modifiers: m, .. }
                    if m.ctrl && m.command && !m.shift && !m.alt);
                pressed |= hit;
                !hit
            });
            pressed
        });
        if !pressed {
            return;
        }
        if self.focus_mode.is_some() {
            // Out of the mode and of full screen, also when the window was
            // full screen before the mode.
            self.focus_mode = Some(false);
            self.toggle_focus_mode(ctx);
        } else {
            let on = ctx.input(|i| i.viewport().fullscreen.unwrap_or(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(!on));
        }
    }

    /// Escape leaves distraction-free mode only when nothing else wants it:
    /// a dialog, menu, palette, floating window, the find bar, a text field
    /// (an IME composition), several cursors or a selection come first.
    fn focus_mode_escape(&mut self, ctx: &egui::Context) {
        if self.focus_mode.is_none() || !ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            return;
        }
        let busy = self.dialog.is_some()
            || self.palette.open
            || self.find.open
            || !self.open_floating().is_empty()
            || egui::Popup::is_any_open(ctx)
            || self.text_field_focused(ctx)
            || self.editor().selections().len() > 1
            || self.words_list_open(ctx)
            || self.vim_pending();
        if busy {
            return;
        }
        ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape));
        if !self.editor().selections().primary().range().is_empty() {
            let head = self.editor().selections().primary().head;
            self.editor_mut().select(head..head);
            return;
        }
        self.toggle_focus_mode(ctx);
    }

    /// The live note under Insert Text or Numbers: how `input` will be
    /// read at `n` cursors, or why it cannot be.
    fn insert_at_cursors_note(&self, input: &str, n: usize) -> String {
        use text3_tools::sequence;
        if input.is_empty() {
            return self.t("insert-at-cursors-empty", &[]);
        }
        let cursors = ("count", (n as i64).into());
        match sequence::expand(input, n) {
            Err((_, k)) => {
                let id = if sequence::goes_below_zero(input) {
                    "insert-at-cursors-below-zero"
                } else {
                    "insert-at-cursors-too-large"
                };
                self.t(id, &[("n", (k as i64).into())])
            }
            Ok(values) if sequence::is_sequence(input) && !input.starts_with('\'') => {
                let shown = if values.len() <= 3 {
                    values.join(", ")
                } else {
                    format!(
                        "{}, {}, {} … {}",
                        values[0],
                        values[1],
                        values[2],
                        values[values.len() - 1]
                    )
                };
                self.t(
                    "insert-at-cursors-numbers",
                    &[("values", shown.into()), cursors],
                )
            }
            Ok(_) => {
                let text = input.strip_prefix('\'').unwrap_or(input).to_owned();
                self.t("insert-at-cursors-text", &[("text", text.into()), cursors])
            }
        }
    }

    /// The text editor of a pane. Returns whether it was interacted with.
    fn editor_area(&mut self, ui: &mut egui::Ui, id: TabId, pane: usize) -> bool {
        let name = self
            .pane_ax
            .clone()
            .unwrap_or_else(|| self.t("editor-accessible-name", &[]));
        let menu = self.context_labels();
        let interactive = self.dialog.is_none();
        let (indent, tab_width) = self.tab_indent(id);
        let active = id == self.ws.active().id;
        // Spelling of the lines drawn last frame (checked in batches).
        let shown = if pane == 0 {
            self.views.get(&id)
        } else {
            self.pane_views.get(&(pane, id))
        }
        .map_or((0..60, Vec::new()), |v| {
            (v.visible_lines.clone(), v.long_parts.clone())
        });
        let spell_on = self.spell_enabled(id);
        let (spelling, spell_menu) = self.spell_view_drawn(ui.ctx(), id, shown.0.clone(), &shown.1);
        let Some(i) = self.ws.position(id) else {
            return false;
        };
        let words = self.word_sources(id);
        let changes = if self.settings.change_marks {
            self.changes.marks(id).map(|list| crate::view::ChangeMarks {
                list,
                tips: [
                    self.t("change-tip-added", &[]),
                    self.t("change-tip-changed", &[]),
                    self.t("change-tip-deleted", &[]),
                ],
            })
        } else {
            None
        };
        let guide = self.guide_of(id);
        let pairs = self.pair_rules(id);
        let indent_guides = self.indent_guide_step(id, &indent, tab_width);
        let swatches = self.swatches(id);
        let vim = self.settings.vim_keys.then(|| crate::view::VimLabels {
            normal: self.t("vim-announce-normal", &[]),
            insert: self.t("vim-announce-insert", &[]),
            visual: self.t("vim-announce-visual", &[]),
            visual_line: self.t("vim-announce-visual-line", &[]),
        });
        // Field borrows, not `slot_view`, so the tab can be borrowed too.
        let view = if pane == 0 {
            self.views.entry(id).or_default()
        } else {
            self.pane_views.entry((pane, id)).or_default()
        };
        let Some(tab) = self.ws.tab_mut(i) else {
            return false;
        };
        let marks = tab.marks.lines(tab.editor.document());
        let editor = &mut tab.editor;
        // Spans from an older revision are kept until fresh ones arrive;
        // a frame of slightly shifted colour beats flicker.
        let syntax: &[CharSpan] = self.spans.get(&id).map_or(&[], |(_, s)| s);
        let opts = ViewOptions {
            font_size: self.settings.font_size,
            indent,
            tab_width,
            wrap: self.settings.word_wrap,
            menu,
            marks,
            changes,
            gutter: self.focus_mode.is_none(),
            current_match: (self.find.open && active)
                .then(|| {
                    self.find
                        .matches
                        .index_of(&editor.selections().primary().range())
                })
                .flatten(),
            spelling,
            spell_menu,
            minimap: self.settings.minimap && self.focus_mode.is_none(),
            invisibles: self.settings.invisibles,
            guide,
            indent_guides,
            swatches,
            mark_word: self.settings.mark_word,
            words,
            pairs,
            vim,
        };
        let highlights: &[std::ops::Range<usize>] = if self.find.open && active {
            &self.find.matches.ranges
        } else {
            &[]
        };
        let mut touched = false;
        let was_deaf = view.vim_deaf();
        ui.push_id(id, |ui| {
            ui.add_enabled_ui(interactive, |ui| {
                touched = view.show(ui, editor, &name, highlights, syntax, &opts);
            });
        });
        // Spelling was checked for what the view drew last frame. When this
        // frame drew other parts of a long line, or lines past the checked
        // margin (a jump to the end), one more frame checks and underlines
        // them without waiting for input (#493).
        if spell_on {
            let m = spelling::MARGIN;
            let lines = &view.visible_lines;
            if view.long_parts != shown.1
                || lines.start < shown.0.start.saturating_sub(m)
                || lines.end > shown.0.end + m
            {
                ui.ctx().request_repaint();
            }
        }
        let spell_action = view.spell_action.take();
        let vim_too_large = std::mem::take(&mut view.vim_too_large);
        let vim_notice = view.vim_notice.take();
        let change_action = view.change_action.take();
        let link = view.link_request.take();
        // The words about ignored keys stay while they are ignored.
        if touched && !(was_deaf && view.vim_deaf()) {
            self.status = None;
        }
        if let Some(req) = view.vim_request.take() {
            self.vim_request(req);
        }
        if active && pane == self.vim_slot() {
            self.vim_deaf_status(was_deaf);
        }
        if vim_too_large {
            self.status = Some((self.t("vim-too-large", &[]), true));
        }
        if let Some(notice) = vim_notice {
            self.vim_notice(notice);
        }
        self.after_words(id, pane);
        if let Some(a) = spell_action {
            self.spell_action(id, a);
        }
        if let Some(stage) = change_action {
            self.change_command(stage);
        }
        if let Some(url) = link {
            self.follow_link(&url);
        }
        touched
    }

    /// The central area: the panes, or the log, a comparison or the active
    /// tab, or in distraction-free mode the active pane as a column.
    fn central_area(&mut self, ui: &mut egui::Ui, focus_mode: bool) {
        // A viewer tab (#187) fills the area; the split returns
        // with a document tab. Distraction-free mode shows the
        // active pane only, as a centred column.
        if !focus_mode && !self.ws.active().viewer && self.split_area(ui) {
            return;
        }
        if focus_mode {
            let char_w = ui.fonts_mut(|f| {
                f.glyph_width(&egui::FontId::monospace(self.settings.font_size), '0')
            });
            let full = ui.max_rect();
            let w = (86.0 * char_w).min(full.width() - 48.0).max(120.0);
            let col = egui::Rect::from_center_size(full.center(), egui::vec2(w, full.height()));
            ui.scope_builder(egui::UiBuilder::new().max_rect(col), |ui| {
                let id = self.ws.active().id;
                self.pane_area(ui, id, 0);
            });
            return;
        }
        // One area: the log, a comparison or the active tab.
        let rect = ui.max_rect();
        let pane = Region::Pane(0);
        self.focus.edge(ui, pane, Edge::Head);
        let entry = if self.log_area(ui) {
            Some(log_rows_id())
        } else if self.compare_area(ui) {
            None
        } else {
            let id = self.ws.active().id;
            self.pane_area(ui, id, 0);
            self.pane_entry(id, 0)
        };
        self.focus.edge(ui, pane, Edge::Tail);
        self.focus.now.panes.push(crate::focus::PaneStop {
            slot: 0,
            entry,
            rect,
        });
    }
}

impl eframe::App for Shell {
    #[cfg(target_os = "macos")]
    fn on_exit(&mut self) {
        self.exiting();
    }

    // Windows and Linux builds include the glow renderer, which changes the
    // signature.
    #[cfg(not(target_os = "macos"))]
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.exiting();
    }

    /// The editor's canvas: the central panel is not filled (#744).
    fn clear_color(&self, visuals: &egui::Visuals) -> [f32; 4] {
        visuals.extreme_bg_color.to_normalized_gamma_f32()
    }

    /// Before every `ui`, and alone while the window is minimized or
    /// hidden: a waiting quit goes on either way (#604).
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        crate::view::forget_line_copy_when_unfocused(ctx);
        self.poll_quit_wait(ctx);
        self.poll_terminate(ctx);
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.ctx = ctx.clone();
        if self.text_field_focused(&ctx)
            && ctx.input(|i| {
                i.events
                    .iter()
                    .any(|e| matches!(e, egui::Event::Copy | egui::Event::Cut))
            })
        {
            crate::view::mark_line_copy(&ctx, None);
        }
        if self.native_window.is_none() {
            self.native_window = Some(native_window(frame));
            #[cfg(target_os = "linux")]
            {
                self.file_dialog_parent = frame.winit_window().map(linux_file_dialog::parent);
            }
        }
        // TEXT3_MEASURE_EXIT=1: the start-up has been measured.
        if text3_app::startprobe::frame_start() {
            std::process::exit(0);
        }
        self.pace_frame(&ctx);
        // The Metal drawable that waits for the next frame is freed a
        // second after the last frame while another app is active or the
        // window is hidden (#326); in front 4 s after start-up and after
        // 30 s idle (#526).
        // Only this window's: its content view (an address, only
        // compared) picks it out.
        #[cfg(target_os = "macos")]
        let input = ctx.input(|i| pacing::user_input(&i.events) || !i.raw.dropped_files.is_empty());
        #[cfg(target_os = "macos")]
        text3_platform::trim_drawables_when_idle(std::time::Duration::from_secs(1), input, || {
            use raw_window_handle::{HasWindowHandle, RawWindowHandle};
            let view = match frame.window_handle().map(|h| h.as_raw()) {
                Ok(RawWindowHandle::AppKit(h)) => h.ns_view.as_ptr() as usize,
                _ => 0,
            };
            let ctx = ctx.clone();
            (view, Box::new(move || ctx.request_repaint()))
        });
        // TEXT3_BENCH: the next step of the measured workload.
        if self.bench.is_some() {
            self.bench_frame_start(&ctx);
        }
        // The first frame has been presented when the second one starts.
        #[cfg(target_os = "macos")]
        if self.menu_pending && ctx.cumulative_frame_nr() > 0 {
            self.build_pending_menu(&ctx);
        }
        #[cfg(any(target_os = "windows", target_os = "macos"))]
        if ctx.cumulative_frame_nr() == 0 {
            self.fit_to_screen(&ctx);
        }
        // Once start-up has settled, the allocator gives back the free
        // memory start-up left behind (#309). Started on the first frame,
        // since an idle window may never draw a second one; the thread
        // only sleeps until then. Only glibc keeps that memory
        // (`release_free_memory` does nothing elsewhere).
        #[cfg(all(target_os = "linux", target_env = "gnu"))]
        if ctx.cumulative_frame_nr() == 0 {
            release_free_memory_later();
        }
        self.track_window(&ctx);
        self.connect_store_after_first_frame(&ctx);
        self.poll_fonts(&ctx);
        self.poll_bracket_jump(&ctx);
        self.poll_user_languages();
        self.poll_extensions();
        self.poll_install();
        self.poll_themes();
        self.apply_icon_pack();
        self.poll_icon_packs();
        if self.print_needs_poll() {
            self.poll_print(&ctx);
        }
        self.focus_frame_start(&ctx);
        #[cfg(feature = "extension-code")]
        self.extension_escape(&ctx);
        // Files dropped onto the window open in tabs.
        // Files opened from the system (Finder on macOS) are handled the same way.
        let dropped: Vec<std::path::PathBuf> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .map(|f| f.path().to_path_buf())
                .collect()
        });
        // Before this frame's opens, which wait for the next frame.
        self.flush_system_recent(ctx.cumulative_frame_nr(), |paths| {
            text3_platform::note_recent_documents(paths)
        });
        for p in self.files_to_open(dropped) {
            if p.is_file() {
                self.open(&p);
            }
        }

        // A quit attempt that neither closed the window nor left a dialog
        // open (a cancelled Save As, a save that hit a conflict, …) is
        // over: the next attempt starts afresh.
        self.end_unfinished_quit();
        self.poll_terminal(&ctx);
        // A close a signal asked for (#616) is not stopped either: unlike
        // `allow_close`, on_exit still records the session then.
        if ctx.input(|i| i.viewport().close_requested()) && !self.allow_close && !self.terminating {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            self.cut_quit();
            if self.dialog.is_none() {
                self.request_quit(&ctx);
            }
        }

        self.zoom_input(&ctx);

        let mut actions = Vec::new();
        // Cmd/Ctrl+= also zooms in (US layouts), whatever the menu shows.
        if self.dialog.is_none() {
            let eq = egui::KeyboardShortcut::new(egui::Modifiers::COMMAND, egui::Key::Equals);
            let plus = egui::KeyboardShortcut::new(egui::Modifiers::COMMAND, egui::Key::Plus);
            if ctx.input_mut(|i| i.consume_shortcut(&eq) || i.consume_shortcut(&plus)) {
                actions.push(MenuAction::ZoomIn);
            }
        }
        if cfg!(target_os = "macos") {
            self.full_screen_key(&ctx);
        }
        // Which of them came from a keyboard shortcut.
        let mut keyed = Vec::new();
        #[cfg(target_os = "macos")]
        for (a, key) in self.input_order.take_chosen() {
            actions.push(a);
            if key {
                keyed.push(a);
            }
        }
        // Without a native menu, file, tab and quit shortcuts are handled
        // here; editing shortcuts arrive as key events in the view.
        if !self.has_native_menu() && self.dialog.is_none() && self.recording.is_none() {
            let text_field = self.text_field_focused(&ctx);
            // Settings › Toolbar's list and a recipe's steps move items with
            // Alt+Up/Down (#548, #1030).
            let in_list = crate::itemlist::focused(&ctx);
            for a in MenuAction::ALL {
                // Clipboard shortcuts arrive as clipboard events; editing
                // commands belong to the focused text field if it is not
                // the editor.
                let skip = matches!(a, MenuAction::Cut | MenuAction::Copy | MenuAction::Paste)
                    || (text_field && a.edits_text())
                    || (in_list
                        && a.shortcut(&self.settings.keymap)
                            .is_some_and(|s| crate::itemlist::is_list_key(s.logical_key)));
                if skip {
                    continue;
                }
                if let Some(s) = a.shortcut(&self.settings.keymap)
                    && ctx.input_mut(|i| {
                        // Arrow, Tab and function key shortcuts must match
                        // all modifiers: egui's logical matching ignores
                        // extra Shift/Alt and would steal rectangular
                        // selection or duplicate-line keys, and run F6 for
                        // Shift+F6 (Ctrl+Tab for Ctrl+Shift+Tab).
                        use egui::Key as K;
                        if matches!(
                            s.logical_key,
                            K::ArrowUp
                                | K::ArrowDown
                                | K::ArrowLeft
                                | K::ArrowRight
                                | K::Tab
                                | K::F1
                                | K::F2
                                | K::F3
                                | K::F4
                                | K::F5
                                | K::F6
                                | K::F7
                                | K::F8
                                | K::F9
                                | K::F10
                                | K::F11
                                | K::F12
                        ) {
                            let mut consumed = false;
                            i.events.retain(|event| {
                                let matches = matches!(event, egui::Event::Key {
                                    key, pressed: true, modifiers, ..
                                } if *key == s.logical_key && modifiers.matches_exact(s.modifiers));
                                consumed |= matches;
                                !matches
                            });
                            consumed
                        } else {
                            // egui's logical match ignores extra Shift and
                            // Alt: a press that is exactly another command's
                            // chord is that command's (#1192: Ctrl+Shift+L is
                            // not Go to Line's Ctrl+L). Looked up only then.
                            let keymap = &self.settings.keymap;
                            let others = i.events.iter().any(|event| {
                                matches!(event, egui::Event::Key {
                                    key, pressed: true, modifiers, ..
                                } if *key == s.logical_key
                                    && !modifiers.matches_exact(s.modifiers)
                                    && modifiers.matches_logically(s.modifiers)
                                    && MenuAction::ALL.iter().any(|o| {
                                        o.shortcut(keymap).is_some_and(|o| {
                                            o.logical_key == *key
                                                && modifiers.matches_exact(o.modifiers)
                                        })
                                    }))
                            });
                            !others && i.consume_shortcut(&s)
                        }
                    })
                {
                    actions.push(a);
                    keyed.push(a);
                }
            }
        }

        let mut menu_open = false;
        if !self.has_native_menu() && self.focus_mode.is_none() {
            let p = theme::palette(&ctx);
            let frame = egui::Frame::NONE
                .fill(p.surface)
                .inner_margin(egui::Margin::symmetric(6, 2));
            egui::Panel::top("menu").frame(frame).show(ui, |ui| {
                let label = |id: &str| self.t(id, &[]);
                let state = |a| self.item_state(a);
                let (chosen, open) = menu::in_window(ui, &label, &state, &self.settings.keymap);
                actions.extend(chosen);
                menu_open = open;
            });
        }
        let menu_was_open = std::mem::replace(&mut self.menu_open, menu_open);
        crate::floating::hold_keys(&ctx, self.palette.open || menu_open || menu_was_open);
        self.print_keyed = keyed.contains(&MenuAction::Print);
        for a in actions {
            self.dispatch(a, &ctx);
        }
        self.print_keyed = false;
        #[cfg(target_os = "macos")]
        if let Some(m) = &self.native_menu {
            m.update(&|a| self.item_state(a), &|id: &str| self.t(id, &[]));
        }
        if let Some((region, entry)) = self.focus.pending.take() {
            self.focus.enter(&ctx, region, entry);
        }
        if let Some(from) = self.focus.back_from.take() {
            ctx.memory_mut(|m| {
                m.request_focus(from);
                m.move_focus(egui::FocusDirection::Previous);
            });
        }

        self.export_escape(&ctx);
        self.sync_focus_mode_fullscreen(&ctx);
        self.focus_mode_escape(&ctx);
        let p = theme::palette(&ctx);
        let focus_mode = self.focus_mode.is_some();
        if !focus_mode {
            self.toolbar_row(ui);
            self.sidebar_panel(ui);
            egui::Panel::top("tabs")
                .frame(egui::Frame::NONE.fill(p.surface))
                .show(ui, |ui| self.tab_bar(ui, &ctx));
        }
        if self.find.open {
            let tab = self.ws.active().id;
            self.find.refresh(tab, &self.ws.active().editor, &ctx);
            let current = self
                .find
                .matches
                .index_of(&self.editor().selections().primary().range());
            let l10n = &self.l10n;
            let t = |id: &str, a: Option<(&str, i64)>, b: Option<(&str, i64)>| {
                let args: Vec<(&str, FluentValue<'_>)> = [a, b]
                    .into_iter()
                    .flatten()
                    .map(|(k, v)| (k, v.into()))
                    .collect();
                tr(l10n, id, &args)
            };
            self.folder.search_ignored = self.settings.search_ignored;
            let mut event = None;
            let focus = &mut self.focus;
            let r = egui::Panel::top("find")
                .frame(egui::Frame::NONE)
                .show(ui, |ui| {
                    crate::barwidgets::toolbar(ui, |ui| {
                        focus.edge(ui, Region::Find, Edge::Head);
                        event = self.find.show(ui, &t, current);
                        focus.edge(ui, Region::Find, Edge::Tail);
                    });
                });
            self.focus.now.layout.find = true;
            self.focus.now.rects.push((Region::Find, r.response.rect));
            if let Some(e) = event {
                self.find_event(e);
            }
        }
        // Before the editor draws, so it shows what was reloaded.
        self.poll_disk(&ctx);
        #[cfg(target_os = "linux")]
        self.poll_file_dialog_probe();
        self.update_syntax(&ctx);
        self.update_words();
        self.update_changes();
        let mut status_slot = None;
        if focus_mode {
            self.status_chip(&ctx);
        } else {
            let slot = self.status_slot(ui);
            self.focus.now.rects.push((Region::Status, slot.panel));
            status_slot = Some(slot);
        }
        self.vim_prompt_ui(ui);
        if self.folder.open && !focus_mode {
            let l10n = &self.l10n;
            let t = |id: &str, a: Option<(&str, i64)>, b: Option<(&str, i64)>| {
                let args: Vec<(&str, FluentValue<'_>)> = [a, b]
                    .into_iter()
                    .flatten()
                    .map(|(k, v)| (k, v.into()))
                    .collect();
                tr(l10n, id, &args)
            };
            let mut event = None;
            let focus = &mut self.focus;
            let r = egui::Panel::bottom("folder-search")
                .resizable(true)
                .default_size(240.0)
                .frame(egui::Frame::NONE.fill(p.surface))
                .show(ui, |ui| {
                    focus.edge(ui, Region::Folder, Edge::Head);
                    event = self.folder.ui(ui, &t);
                    focus.edge(ui, Region::Folder, Edge::Tail);
                });
            self.focus.now.layout.folder = true;
            self.focus.now.rects.push((Region::Folder, r.response.rect));
            use crate::folderpanel::PanelEvent;
            match event {
                Some(PanelEvent::Leave) => self.focus_active(),
                Some(PanelEvent::Close) => {
                    self.folder.open = false;
                    self.focus_active();
                }
                Some(PanelEvent::ChooseFolder) => {
                    if let Some(dir) = self.choose_folder(None, "") {
                        self.folder.root = Some(dir);
                    }
                }
                Some(PanelEvent::Search) => self.folder_search(ui.ctx()),
                Some(PanelEvent::SearchIgnored(on)) => self.set_search_ignored(on, ui.ctx()),
                Some(PanelEvent::ReplaceInFiles) => {
                    let (count, files) = (self.folder.hit_count(), self.folder.hit_files().len());
                    self.dialog = Some(Dialog::ConfirmReplaceFiles(count, files));
                }
                Some(PanelEvent::OpenHit(hit)) => {
                    self.open(&hit.path);
                    if self.editor().file().is_some_and(|f| f.path == hit.path) {
                        self.editor_mut().select(hit.chars.clone());
                        let id = self.ws.active().id;
                        self.active_view(id).reveal();
                        self.focus_active();
                    }
                }
                None => {}
            }
        }
        if !focus_mode {
            self.outline_panel(ui);
        }
        // Not filled: the window is cleared with the same colour first
        // (`clear_color`), so the canvas is not drawn twice; without a GPU
        // every layer is rasterised on the CPU (#744). Its colour is still
        // the background egui sees (the scroll areas' edge fades).
        let canvas = egui::UiBuilder::new().ui_stack_info(
            egui::UiStackInfo::new(egui::UiKind::Frame)
                .with_frame(egui::Frame::NONE.fill(p.canvas)),
        );
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ui, |ui| {
                ui.scope_builder(canvas, |ui| self.central_area(ui, focus_mode));
            });
        // After the editor: the bar shows the caret and text this frame's
        // keys left (#737).
        if let Some(slot) = status_slot {
            self.status_fill(ui, &slot);
        }
        self.send_changes_shown(&ctx);
        self.take_focus_go();
        if let Some(rule) = self.toolbar_surrender.take() {
            ctx.options_mut(|o| o.input_options.surrender_focus_on = rule);
        }

        self.poll_update();
        self.poll_purge();
        self.cut_saves_frame(&ctx);
        self.dialogs(&ctx);
        self.floating_last = self.floating_now.take();
        self.one_floating_window();
        self.settings_window(&ctx);
        self.default_apps_window(&ctx);
        self.history_window(&ctx);
        self.replace_preview_window(&ctx);
        self.recipe_frame(&ctx);
        #[cfg(feature = "extension-code")]
        self.extension_frame(&ctx);
        self.recipe_editor_window(&ctx);
        self.about_window(&ctx);
        self.support_window(&ctx);
        self.encoding_window(&ctx);
        self.poll_auto_save(&ctx);
        self.note_floating_home(&ctx, menu_was_open);
        // After a command run from the palette: keyboard focus goes back
        // to where it was unless the command moved it somewhere (a dialog,
        // another prompt, a window's field).
        if std::mem::take(&mut self.refocus)
            && !self.palette.open
            && self.dialog.is_none()
            && ctx
                .memory(|m| m.focused())
                .is_none_or(|f| Some(f) == self.palette.field)
        {
            self.leave_overlay();
        }
        self.return_home(&ctx);
        if !self.palette.open || self.palette.mode != crate::palette::Mode::Anything {
            self.end_goto();
        }
        if self.palette.open
            && self.dialog.is_none()
            && self.palette.mode != crate::palette::Mode::Commands
        {
            self.goto_palette(&ctx);
        } else if self.palette.open && self.dialog.is_none() {
            let mut entries: Vec<Entry<PaletteCmd>> = MenuAction::ALL
                .into_iter()
                .filter(|a| *a != MenuAction::CommandPalette)
                .filter(|a| a.available())
                .map(|a| Entry {
                    action: PaletteCmd::Menu(a),
                    label: self.t(a.label_id(), &[]).trim_end_matches('…').to_owned(),
                    shortcut: a
                        .shortcut(&self.settings.keymap)
                        .map(|s| ctx.format_shortcut(&s))
                        .unwrap_or_default(),
                    enabled: self.enabled(a),
                })
                .collect();
            // Built-in commands come first: they win a tie of names.
            #[cfg(feature = "extension-code")]
            let commands = self.extension_rows();
            #[cfg(feature = "extension-code")]
            {
                let can_run = self.enabled(MenuAction::RunExtensionCommand);
                entries.extend(commands.iter().enumerate().map(|(i, c)| Entry {
                    action: PaletteCmd::Extension(i),
                    label: c.label.clone(),
                    shortcut: String::new(),
                    enabled: can_run,
                }));
            }
            entries.extend(self.recipe_palette_entries());
            let hint = self.t("palette-placeholder", &[]);
            if let Some(a) = self.palette.show(&ctx, &entries, &hint) {
                match a {
                    PaletteCmd::Menu(a) => self.dispatch(a, &ctx),
                    PaletteCmd::Recipe(i) => self.run_listed_recipe(i),
                    #[cfg(feature = "extension-code")]
                    PaletteCmd::Extension(i) => self.run_extension_command(&commands[i]),
                }
                self.refocus = true;
                ctx.request_repaint();
            } else if !self.palette.open {
                self.leave_overlay();
            }
        }
        if !self.palette.open {
            self.recipe_list = None;
            self.recipe_listing = None;
        }
        self.check_system_appearance(&ctx);
        self.apply_theme(&ctx);
        // From the first frame on: the title bar has the drawn theme before
        // the window is shown (egui does not set it on Windows, #365).
        #[cfg(windows)]
        self.keep_title_bar(&ctx, frame);
        // The frame (its window handle) is only needed on Windows and macOS.
        #[cfg(not(any(windows, target_os = "macos")))]
        let _ = frame;
        // Last of all drawing: the keyboard focus ring (#438).
        theme::paint_focus_ring(&ctx);
        self.focus.end_frame(&ctx);

        let (wait, error) = self.ws.tick(std::time::Instant::now());
        if let Some(wait) = wait {
            ctx.request_repaint_after(wait);
        }
        if let Some(reason) = error {
            let msg = self.t("status-recovery-failed", &[("reason", reason.into())]);
            self.status = Some((msg, true));
        }

        let dirty = if self.editor().document().is_dirty() {
            "yes"
        } else {
            "no"
        };
        let title = self.t(
            "window-title",
            &[
                ("name", self.display_name().into()),
                ("dirty", dirty.into()),
            ],
        );
        if title != self.title {
            ctx.send_viewport_cmd(ViewportCommand::Title(title.clone()));
            self.title = title;
        }
        if text3_app::startprobe::active() {
            let text_shown =
                self.active_log().is_some() || self.editor().document().len_chars() > 0;
            if text3_app::startprobe::frame_end(text_shown) {
                ctx.request_repaint();
            }
        }
        if self.bench.is_some() {
            self.bench_frame_end(&ctx);
        }
        self.input_order.frame_ran();
        if self.input_order.pending() {
            ctx.request_repaint();
        }
    }

    fn raw_input_hook(&mut self, ctx: &egui::Context, raw_input: &mut egui::RawInput) {
        let key = ctx.options(|o| o.input_options.zoom_modifier);
        self.zoom.filter(raw_input, key);
        raw_input.max_texture_side = raw_input.max_texture_side.map(atlas_side);
        if self.bench.is_some() {
            self.bench_input(raw_input);
        }
        self.order_input(ctx, raw_input);
    }
}

/// The main window for [`text3_platform::hide_window`] and the print
/// dialogs: the HWND on Windows, the content NSView on macOS, the X11 or
/// Wayland window elsewhere (#616, #667).
fn native_window(frame: &eframe::Frame) -> text3_platform::NativeWindow {
    use raw_window_handle::{HasDisplayHandle, HasWindowHandle};
    match (frame.window_handle(), frame.display_handle()) {
        (Ok(window), Ok(display)) => text3_platform::NativeWindow::new(window, display),
        _ => text3_platform::NativeWindow::default(),
    }
}

/// The widest glyph atlas, in pixels (#324). egui makes the font atlas as
/// wide as the GPU allows (up to 16384 px) and only grows its height, so
/// the first 32 rows alone were 2 MiB, held twice (the image and the
/// texture). 4096 px still holds a 2× screen of distinct glyphs at the
/// largest font size with room to spare (test below); 2048 px did not.
/// Preview images are scaled to fit the same limit (`imagecache`).
const ATLAS_SIDE_MAX: usize = 4096;

/// The texture side egui is told about: the GPU's, at most
/// [`ATLAS_SIDE_MAX`].
fn atlas_side(gpu: usize) -> usize {
    gpu.min(ATLAS_SIDE_MAX)
}

/// Localized reasons why part of a YAML tree is read-only.
fn yaml_lock_labels(l10n: &Localizer) -> Vec<(text3_tools::yaml::Lock, String)> {
    use text3_tools::yaml::Lock;
    [
        (Lock::Flow, "yaml-read-only-flow"),
        (Lock::Anchor, "yaml-read-only-anchor"),
        (Lock::Tag, "yaml-read-only-tag"),
        (Lock::Alias, "yaml-read-only-alias"),
        (Lock::BlockScalar, "yaml-read-only-block-scalar"),
        (Lock::ComplexKey, "yaml-read-only-complex-key"),
        (Lock::OtherDocument, "yaml-read-only-document"),
        (Lock::Layout, "yaml-read-only-layout"),
        (Lock::OnlyChild, "yaml-read-only-only-child"),
    ]
    .into_iter()
    .map(|(l, id)| (l, tr(l10n, id, &[])))
    .collect()
}

/// Localization ID for a JSON error reason (see locales: `json-reason-*`).
fn json_reason_id(message: &str) -> String {
    let mut id = String::from("json-reason-");
    let mut dash = false;
    for c in message.chars().flat_map(char::to_lowercase) {
        if c.is_ascii_alphanumeric() {
            if dash && !id.ends_with('-') {
                id.push('-');
            }
            id.push(c);
            dash = false;
        } else {
            dash = true;
        }
    }
    id
}

/// Format a localized message. Fluent's isolation marks are stripped
/// because egui renders them as visible boxes.
/// How Find in Folder and Goto Anything reach folders. Tests replace
/// both functions; the app uses the open panel and the sandbox check.
#[derive(Clone, Copy)]
struct FolderAccess {
    /// The store build may not read this folder yet.
    denied: fn(&Path) -> bool,
    /// A stand-in for the open panel for a folder (start folder,
    /// message); `None`: the system's panel.
    choose: Option<ChooseFolder>,
}

/// A folder panel: start folder, message; the folder chosen.
type ChooseFolder = fn(Option<&Path>, &str) -> Option<std::path::PathBuf>;

impl Default for FolderAccess {
    fn default() -> Self {
        Self {
            denied: text3_app::bookmarks::needs_grant,
            choose: None,
        }
    }
}

/// A folder's own name, as messages show it.
fn folder_name(dir: &Path) -> String {
    dir.file_name().map_or_else(
        || dir.display().to_string(),
        |n| n.to_string_lossy().into_owned(),
    )
}

/// A folder for display in a narrow column: the home folder as `~` and
/// at most 40 characters, keeping the end (`…/project/src`).
fn short_dir(dir: &Path) -> String {
    let mut s = dir.to_string_lossy().into_owned();
    if let Some(home) = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"))
        && let Some(rest) = s.strip_prefix(&*home.to_string_lossy())
    {
        s = format!("~{rest}");
    }
    let n = s.chars().count();
    if n > 40 {
        let tail: String = s.chars().skip(n - 39).collect();
        s = format!("…{tail}");
    }
    s
}

/// Import a Notepad++ `shortcuts.xml` into `keymap`; returns the localized
/// summary and whether it is an error (the keymap is unchanged then).
fn import_npp_shortcuts(
    path: &Path,
    keymap: &mut text3_app::keymap::Keymap,
    l10n: &Localizer,
) -> (String, bool) {
    let lt = |id: &str, args: &[(&str, FluentValue<'_>)]| tr(l10n, id, args);
    use std::io::Read;
    use text3_app::npp_shortcuts::{self, ImportError, MAX_BYTES};
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let fail = |reason: String| {
        (
            lt(
                "settings-shortcut-import-npp-failed",
                &[("name", name.clone().into()), ("reason", reason.into())],
            ),
            true,
        )
    };
    let mut bytes = Vec::new();
    // Read at most one byte past the cap so a huge file is not loaded.
    if let Err(e) =
        std::fs::File::open(path).and_then(|f| f.take(MAX_BYTES as u64 + 1).read_to_end(&mut bytes))
    {
        return fail(e.to_string());
    }
    match npp_shortcuts::parse(&bytes) {
        Ok(import) => {
            let conflicts = menu::apply_import(keymap, &import.entries);
            (
                lt(
                    "settings-shortcut-import-npp-done",
                    &[
                        ("imported", import.entries.len().into()),
                        ("skipped", import.skipped.into()),
                        ("conflicts", conflicts.into()),
                    ],
                ),
                false,
            )
        }
        Err(ImportError::TooLarge) => fail(lt("settings-shortcut-import-npp-too-large", &[])),
        Err(ImportError::Invalid) => fail(lt("settings-shortcut-import-npp-invalid", &[])),
    }
}

fn tr(l10n: &Localizer, id: &str, args: &[(&str, FluentValue<'_>)]) -> String {
    let mut fa = text3_i18n::FluentArgs::new();
    for (k, v) in args {
        fa.set(*k, v.clone());
    }
    l10n.format(id, Some(&fa))
        .replace(['\u{2068}', '\u{2069}'], "")
}

pub fn describe_load_error(l10n: &Localizer, path: &Path, e: &LoadError) -> String {
    let name = path.file_name().map_or_else(
        || path.display().to_string(),
        |n| n.to_string_lossy().into_owned(),
    );
    let mut args = text3_i18n::FluentArgs::new();
    args.set("name", name);
    let id = match e {
        LoadError::Decode { .. } => "error-open-encoding",
        LoadError::Io { .. } => "error-open",
    };
    l10n.format(id, Some(&args))
        .replace(['\u{2068}', '\u{2069}'], "")
}

#[cfg(test)]
mod tests {
    use super::{
        DEFAULT_SPLIT_MAX_BYTES, MIN_MD_COLUMN, MdMode, PaneContent, md_mode, pane_content,
    };
    use crate::preview::MAX_PREVIEW_BYTES;

    #[test]
    fn markdown_opens_with_source_and_preview_side_by_side() {
        assert_eq!(md_mode(None, false, Some(1200.0)), MdMode::Split);
        // Width not known yet (menus, focus): the default still applies.
        assert_eq!(md_mode(None, false, None), MdMode::Split);
    }

    #[test]
    fn large_markdown_opens_as_source() {
        // Never a "too large to preview" pane on open.
        const { assert!(DEFAULT_SPLIT_MAX_BYTES <= MAX_PREVIEW_BYTES) };
        // Documents near the limit normally parse edits on the worker
        // (#435, #436).
        const { assert!(DEFAULT_SPLIT_MAX_BYTES > crate::mdparse::BACKGROUND_FROM) };
        assert_eq!(md_mode(None, true, Some(1200.0)), MdMode::Source);
        assert_eq!(md_mode(None, true, None), MdMode::Source);
    }

    #[test]
    fn narrow_pane_shows_markdown_source_until_wide_enough() {
        let narrow = 2.0 * MIN_MD_COLUMN - 1.0;
        assert_eq!(md_mode(None, false, Some(narrow)), MdMode::Source);
        assert_eq!(
            md_mode(None, false, Some(2.0 * MIN_MD_COLUMN)),
            MdMode::Split
        );
    }

    #[test]
    fn markdown_mode_the_user_picked_is_kept() {
        for mode in [MdMode::Source, MdMode::Split, MdMode::Preview] {
            assert_eq!(md_mode(Some(mode), false, Some(1200.0)), mode);
            assert_eq!(md_mode(Some(mode), false, Some(100.0)), mode);
            assert_eq!(md_mode(Some(mode), true, None), mode);
        }
    }

    #[test]
    fn pane_shows_the_markdown_mode_of_its_tab() {
        assert_eq!(
            pane_content(false, Some(MdMode::Source)),
            PaneContent::Editor
        );
        assert_eq!(
            pane_content(false, Some(MdMode::Preview)),
            PaneContent::Preview
        );
        assert_eq!(
            pane_content(false, Some(MdMode::Split)),
            PaneContent::EditorAndPreview
        );
    }

    #[test]
    fn pane_shows_structured_view_when_on() {
        assert_eq!(pane_content(true, None), PaneContent::Structured);
        // The structured view wins, as in the single area.
        assert_eq!(
            pane_content(true, Some(MdMode::Preview)),
            PaneContent::Structured
        );
    }

    #[test]
    fn other_tabs_show_the_plain_editor() {
        assert_eq!(pane_content(false, None), PaneContent::Editor);
    }

    #[test]
    fn json_reason_ids_exist_in_english() {
        let en = include_str!("../../../locales/en-US/main.ftl");
        for m in [
            "unterminated string",
            "invalid \\u escape",
            "expected ':'",
            "expected ',' or a closing bracket",
            "too deeply nested to format",
        ] {
            let id = super::json_reason_id(m);
            assert!(en.contains(&format!("{id} = ")), "{id} missing");
        }
    }
}

#[cfg(test)]
mod auto_save_tests;

#[cfg(test)]
mod settings_transfer_tests;

#[cfg(test)]
mod tab_strip_tests;

#[cfg(test)]
mod count_tests;
#[cfg(test)]
mod cut_save_tests;

#[cfg(test)]
mod about_tests;
mod appearance;
#[cfg(test)]
mod appearance_tests;
#[cfg(test)]
mod support_tests;

#[cfg(test)]
mod page_key_tests;

#[cfg(test)]
mod dialog_tests;

#[cfg(test)]
mod help_tests;

/// The file name of `path`, for titles.
fn file_label(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

#[cfg(test)]
mod csv_toolbar_tests;

#[cfg(test)]
mod floating_tests;

mod settings_ui;
use settings_ui::{LANG_LIST_HEIGHT, cut_hint, detail_text_at};
#[cfg(test)]
use settings_ui::{SETTINGS_PAGE, SHORTCUT_COL_GAP, settings_list_width, settings_separator};

mod status_bar;

#[cfg(test)]
mod settings_tests;

#[cfg(test)]
mod ui_font_tests;

#[cfg(test)]
mod font_pick_tests;

#[cfg(test)]
#[path = "shell/every_cursor_tests.rs"]
mod every_cursor_tests;
#[cfg(test)]
mod insert_at_cursors_tests;

#[cfg(test)]
mod markdown_command_tests;

#[cfg(test)]
mod bookmark_tests;
#[cfg(test)]
mod change_tests;
#[cfg(test)]
mod disk_tests;

#[cfg(test)]
mod focus_mode_tests;

#[cfg(test)]
mod sidebar_tests;

#[cfg(test)]
mod atlas_tests;

#[cfg(test)]
mod history_tests;

#[cfg(test)]
mod split_syntax_tests;

#[cfg(test)]
mod scroll_jump_tests;

#[cfg(test)]
mod save_as_language_tests;

#[cfg(test)]
mod native_dialog_tests;

#[cfg(test)]
mod toolbar_picture_tests;

#[cfg(test)]
mod tab_glyph_picture_tests;

/// #744: the window is cleared with the editor's canvas, which is not
/// painted again; egui still sees it as the background (scroll fades).
#[cfg(test)]
mod canvas_tests;

#[cfg(test)]
mod status_same_frame_tests;

#[cfg(test)]
mod vim_tests;

/// Convert the chosen `.tmTheme` or VS Code theme into a new `.theme` file
/// in `dir`: the one-line result (text, is an error) for Settings (#938).
fn import_theme_file(path: &Path, dir: Option<&Path>, l10n: &Localizer) -> (String, bool) {
    use crate::theme_import::{self, ImportError, MAX_BYTES};
    use std::io::Read;
    let lt = |id: &str, args: &[(&str, FluentValue<'_>)]| tr(l10n, id, args);
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let fail = |reason: String| {
        (
            lt(
                "settings-theme-import-failed",
                &[("name", name.clone().into()), ("reason", reason.into())],
            ),
            true,
        )
    };
    let Some(dir) = dir else {
        return fail(lt("settings-theme-import-no-folder", &[]));
    };
    let mut bytes = Vec::new();
    // Read at most one byte past the cap so a huge file is not loaded.
    if let Err(e) =
        std::fs::File::open(path).and_then(|f| f.take(MAX_BYTES as u64 + 1).read_to_end(&mut bytes))
    {
        return fail(e.to_string());
    }
    let stem = path
        .file_stem()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    match theme_import::convert(&bytes, &stem) {
        Ok(imported) => match theme_import::write_new(dir, &imported) {
            Ok(file) => (
                lt(
                    "settings-theme-import-done",
                    &[
                        ("file", file.into()),
                        ("colours", imported.colours.into()),
                        ("dropped", imported.dropped.into()),
                    ],
                ),
                false,
            ),
            Err(e) => fail(e.to_string()),
        },
        Err(ImportError::TooLarge) => fail(lt("settings-theme-import-too-large", &[])),
        Err(ImportError::Invalid) => fail(lt("settings-theme-import-invalid", &[])),
        Err(ImportError::NoColours) => fail(lt("settings-theme-import-no-colours", &[])),
    }
}

#[cfg(test)]
#[path = "shell/input_order_tests.rs"]
mod input_order_tests;
