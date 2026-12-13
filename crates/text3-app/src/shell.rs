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

/// Background font work for the editor font setting.
enum FontMsg {
    Families(text3_app::fonts::FontList),
    /// (family, regular face bytes and index); `None` if not found.
    Loaded(String, Option<(Vec<u8>, u32)>),
}

/// The system interface font and the interface language's CJK font
/// (#185), found once at start.
#[derive(Default, Clone)]
struct UiFonts {
    ui: Option<text3_app::fonts::Face>,
    cjk: Option<text3_app::fonts::Face>,
    /// The other CJK languages' faces, after the interface language's:
    /// Korean in a Japanese or Chinese interface draws with a Korean face,
    /// kana in a Korean or Chinese one with a Japanese face, simplified
    /// Chinese characters a Japanese face lacks with a Chinese one (#703).
    /// With each face its measure, where it has one (see
    /// [`text3_app::fonts::other_cjk_face`]).
    cjk_more: Vec<CjkMore>,
}

/// Names of the faces for CJK text after the first one (`text3-cjk`), by
/// the language whose face they are (#703).
const CJK_MORE: [(&str, &str); 3] = [
    ("text3-cjk-ja", "ja"),
    ("text3-cjk-ko", "ko"),
    ("text3-cjk-zh", "zh-CN"),
];

/// The faces of the CJK languages other than `locale`'s, for a CJK
/// interface that has its own CJK face (none otherwise): Japanese, Korean
/// and Simplified Chinese, as found, never another face of the first
/// one's file (#707 review).
/// A CJK face after the first: its name, face and measure.
type CjkMore = (
    &'static str,
    text3_app::fonts::Face,
    Option<text3_app::fonts::CjkMetrics>,
);

/// `first` is the interface's own CJK face (`cjk_face(locale)`), measured
/// once here for all the others (#719 review).
fn cjk_more(locale: &str, first: Option<&text3_app::fonts::Face>) -> Vec<CjkMore> {
    let (Some((file, _)), Some(face)) = (text3_app::fonts::cjk_file(locale), first) else {
        return Vec::new();
    };
    let darkness = text3_app::fonts::darkness(face);
    let mut more: Vec<CjkMore> = cjk_more_languages(locale)
        .into_iter()
        .filter_map(|(name, l)| {
            text3_app::fonts::other_cjk_face(l, Some(&file), darkness)
                .map(|(f, measure)| (name, f, measure))
        })
        .collect();
    // Kana from the Japanese face, before the interface's own (#720).
    if let Some(kana) = more
        .iter()
        .find(|(name, ..)| *name == "text3-cjk-ja")
        .and_then(|(_, ja, measure)| kana_face(ja).map(|k| (CJK_KANA, k, *measure)))
    {
        more.push(kana);
    }
    more
}

/// The name of the kana-only face (see [`kana_face`]).
pub(super) const CJK_KANA: &str = "text3-cjk-kana";

/// Kana (hiragana, katakana, their marks and half-width forms; not the
/// middle dots ・ and ･, which are punctuation, #724 review) of the
/// Japanese face `ja`, as a font of their own, for a Korean or Chinese
/// interface (#720): its own face has kana too, which egui would take
/// first, and Malgun Gothic's are small and widely spaced. Put before the
/// interface's face, it changes kana and nothing else; Hanja, punctuation
/// and symbols stay the interface's. `None` for a face that cannot be cut
/// (CFF outlines: the macOS faces, whose kana match).
fn kana_face(ja: &text3_app::fonts::Face) -> Option<text3_app::fonts::Face> {
    let kana = |c: u32| matches!(c, 0x3041..=0x3096 | 0x3099..=0x30fa | 0x30fc..=0x30ff | 0x31f0..=0x31ff | 0xff66..=0xff9f);
    let cut = text3_app::fonts::subset::subset((*ja.0).as_ref(), ja.1, kana)?;
    Some((std::sync::Arc::new(cut), 0))
}

/// Which of [`CJK_MORE`] follow `locale`'s own CJK face: the other
/// languages' (Simplified Chinese also after Traditional, whose fonts may
/// lack some of its characters); none for an interface in another
/// language.
fn cjk_more_languages(locale: &str) -> Vec<(&'static str, &'static str)> {
    let lang = locale.to_ascii_lowercase();
    if !["ja", "ko", "zh"].iter().any(|p| lang.starts_with(p)) {
        return Vec::new();
    }
    // The full tag for Chinese: zh-TW is not zh-CN.
    let own = |l: &str| {
        if l.starts_with("zh") {
            ["zh-cn", "zh-sg", "zh-hans"]
                .iter()
                .any(|p| lang.starts_with(p))
                || lang == "zh"
        } else {
            lang.starts_with(&l[..2])
        }
    };
    CJK_MORE.iter().copied().filter(|(_, l)| !own(l)).collect()
}

/// The name of CJK face `name`'s copy for the monospaced family: each
/// family gets its own, lowered onto that family's first face (#711).
pub(super) fn mono_name(name: &str) -> String {
    format!("{name}-mono")
}

/// Adds a CJK face as `name` (and as [`mono_name`] for the monospaced
/// family) after the first face of each family and the CJK faces before
/// it, lowered onto the shared baseline: the first CJK face so that its
/// ideographs centre on that family's first face's capitals (#711; 0.2
/// when either cannot be measured, as tuned on Hiragino and SF Pro), a
/// later face, whose first face's measure is `first`, sized and lowered
/// to match the first (#708). The bytes are shared, not copied. Returns
/// the face's measure (once per face, #717 review), for the faces after it.
fn install_cjk(
    fonts: &mut egui::FontDefinitions,
    name: &str,
    face: &text3_app::fonts::Face,
    first: Option<&text3_app::fonts::CjkMetrics>,
    own: Option<text3_app::fonts::CjkMetrics>,
) -> Option<text3_app::fonts::CjkMetrics> {
    // The face's own measure, unless given (a lighter weight without 日,
    // #718).
    let measured = own.or_else(|| text3_app::fonts::cjk_metrics(face));
    for (family, key) in [
        (egui::FontFamily::Proportional, name.to_owned()),
        (egui::FontFamily::Monospace, mono_name(name)),
    ] {
        let latin = fonts
            .families
            .get(&family)
            .and_then(|l| l.first())
            .and_then(|n| fonts.font_data.get(n))
            .map(|d| (d.font.clone(), d.index));
        let first_key = if family == egui::FontFamily::Proportional {
            "text3-cjk".to_owned()
        } else {
            mono_name("text3-cjk")
        };
        let first_offset = match first {
            // The first face, installed before this one.
            Some(_) => fonts
                .font_data
                .get(&first_key)
                .map_or(CJK_Y_OFFSET, |d| d.tweak.y_offset_factor),
            None => latin
                .as_ref()
                .zip(measured.as_ref())
                .and_then(|(l, m)| text3_app::fonts::cjk_first_offset(l, m))
                .unwrap_or(CJK_Y_OFFSET),
        };
        let mut data = egui::FontData::from_blob(face.0.clone(), face.1);
        data.tweak.y_offset_factor = first_offset;
        if let Some((scale, offset)) = first
            .zip(measured.as_ref())
            .and_then(|(f, m)| text3_app::fonts::cjk_fallback_tweak(f, m, first_offset))
        {
            data.tweak.scale = scale;
            data.tweak.y_offset_factor = offset;
        }
        fonts
            .font_data
            .insert(key.clone(), std::sync::Arc::new(data));
        if let Some(list) = fonts.families.get_mut(&family) {
            // After the main face and the CJK faces already in, before the
            // built-in fallbacks.
            let at = if name == CJK_KANA {
                // Before the first CJK face, which has kana too (#720).
                1
            } else {
                1 + list
                    .iter()
                    .skip(1)
                    .take_while(|n| n.starts_with("text3-cjk"))
                    .count()
            };
            list.insert(at.min(list.len()), key);
        }
    }
    measured
}

/// See [`apply_editor_font`].
const CJK_Y_OFFSET: f32 = 0.2;

/// Counts font installs, so cached text sizes know the fonts changed.
static FONTS_GENERATION: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Install the fonts: the system interface font first for proportional
/// text, `face` first for monospace (`None`: the built-in one), the CJK
/// font after each, and egui's built-in fonts as fallbacks.
fn apply_editor_font(ctx: &egui::Context, face: Option<(Vec<u8>, u32)>, ui: &UiFonts) {
    let mut fonts = egui::FontDefinitions::default();
    let blob = |(data, index): &text3_app::fonts::Face| {
        std::sync::Arc::new(egui::FontData::from_blob(data.clone(), *index))
    };
    if let Some(f) = &ui.ui {
        fonts.font_data.insert("text3-ui".into(), blob(f));
        if let Some(prop) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
            prop.insert(0, "text3-ui".into());
        }
    }
    // The editor's face first: the CJK faces are lowered onto it (#711).
    if let Some((bytes, index)) = face {
        let mut data = egui::FontData::from_owned(bytes);
        data.index = index;
        fonts
            .font_data
            .insert("text3-editor".into(), std::sync::Arc::new(data));
        if let Some(mono) = fonts.families.get_mut(&egui::FontFamily::Monospace) {
            mono.insert(0, "text3-editor".into());
        }
    }
    if let Some(f) = &ui.cjk {
        // The first face measured once for all the others (#709 review).
        let measured = install_cjk(&mut fonts, "text3-cjk", f, None, None);
        for (name, more, own) in &ui.cjk_more {
            install_cjk(&mut fonts, name, more, measured.as_ref(), *own);
        }
    }
    ctx.set_fonts(fonts);
    FONTS_GENERATION.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
}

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
    Appearance,
    /// The toolbar's items (#548).
    Toolbar,
    Shortcuts,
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

mod bench;
mod default_apps;
pub(crate) mod end_session;
#[cfg(test)]
mod frame_bench;
mod goto_anything;
mod language_pick;
mod mdprint;
mod pacing;
#[cfg(test)]
mod preview_bench;
mod print;
mod quit_wait;
mod spelling;
#[cfg(test)]
mod syntax_tests;
mod system_recent;
mod terminate;
#[cfg(test)]
mod test_render;
mod theme_errors;
#[cfg(test)]
mod toolbar_tests;
mod user_languages;
mod user_themes;
mod words;

/// A theme choice as applied: Text³ theme, colour theme, and the
/// system's high-contrast palette under Match system.
type ThemeKey = (ThemeChoice, Option<String>, Option<egui::Theme>);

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
    tx: text3_core::Transaction,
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

/// A tab's file, its `.editorconfig` indentation and the indentation
/// guessed from its text (#563).
type TabIndent = (
    Option<std::path::PathBuf>,
    text3_app::editorconfig::Indent,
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
    ReplaceInFiles,
    Revert,
    SaveThen(Then),
    Proceed(Then),
    SaveAs,
    Overwrite,
}

/// The privacy policy linked from About (App Review 5.1.1(i), #226); the
/// same address as the store listing in docs/APP_STORE.md.
const PRIVACY_POLICY_URL: &str = "https://github.com/Zanttux/text3/blob/main/PRIVACY.md";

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
    /// Confirm discarding unsaved changes to reload the file from disk.
    ConfirmRevert,
    Conflict,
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
    views: HashMap<TabId, EditorView>,
    l10n: Localizer,
    dialog: Option<Dialog>,
    status: Option<(String, bool)>,
    title: String,
    allow_close: bool,
    find: FindBar,
    folder: crate::folderpanel::FolderPanel,
    /// Folder access in the sandboxed store build (#229).
    folder_access: FolderAccess,
    /// Background highlighting, started when a tab first needs it; it
    /// wakes the window with each result (#512).
    syntax: Option<SyntaxWorker>,
    /// Word completion's indexes (#465).
    words: words::WordState,
    /// File › Print… in progress (#468).
    print: print::PrintState,
    /// This frame's Print came from its keyboard shortcut (for the
    /// one-time "Go to Anything moved" notice).
    print_keyed: bool,
    /// Latest highlight result, with its request's sequence number, and
    /// the request made last, per tab.
    spans: HashMap<TabId, (u64, Vec<CharSpan>)>,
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
    about_open: bool,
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
    palette: Palette,
    /// Spell check (roadmap): per-tab switch, engine, caches.
    spell: spelling::SpellState,
    /// Comparison tabs (#187), by their tab.
    compares: HashMap<TabId, Compare>,
    /// Distraction-free mode, and whether the window was full screen
    /// before it (then it stays so on leaving).
    focus_mode: Option<bool>,
    /// The status message shown as a chip in distraction-free mode, and
    /// when it appeared (shown for a few seconds).
    status_chip: Option<(String, f64)>,
    /// The folder sidebar (roadmap); listed only while shown.
    sidebar: crate::sidebar::Sidebar,
    /// The floating window with keyboard focus, this frame and the last
    /// (Close Tab is dispatched before the windows are drawn).
    floating_now: Option<Floating>,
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
    /// Window focus and system theme last frame, to notice those changes.
    seen_system: (bool, Option<egui::Theme>),
    /// Bundled and user colour themes, and user theme files that failed
    /// (#501: the folder is read in the background).
    themes: user_themes::UserThemes,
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
    /// macOS: the wait after an input frame for the display the window is
    /// on, when and for which window place it was asked (shell/pacing.rs,
    /// D44).
    display_hold: Option<(pacing::HoldKey, std::time::Instant, std::time::Duration)>,
}

/// The status bar's row, taken before the editor and drawn after it
/// (#737): the panel's rect, its content rect and clip, its layer and
/// its `Ui` (the segments' parent in the accessibility tree).
struct StatusSlot {
    panel: egui::Rect,
    rect: egui::Rect,
    clip: egui::Rect,
    layer: egui::LayerId,
    parent: egui::Id,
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
                .map(text3_app::editorconfig::indent_for)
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
            .map_or((Default::default(), None), |(_, c, g)| (*c, *g));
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

    fn tab_width_of(&self, id: TabId) -> usize {
        let config = self.tab_indent.get(&id).map(|(_, c, _)| c.size);
        self.indent_override
            .get(&id)
            .and_then(|o| o.size)
            .or(config.flatten())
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

    /// How the window was created from the session's window lines `saved`
    /// (`None`: the default window); with `keep_visible` it is at its saved
    /// place. The saved frame is kept until the window shows a normal one
    /// (with its place on Linux and Wayland, which do not report it).
    pub fn set_window_start(
        &mut self,
        start: text3_app::screenfit::Start,
        saved: Option<text3_app::screenfit::Saved>,
        keep_visible: bool,
    ) {
        self.window.start = saved.map(|_| start);
        self.window.keep_visible = keep_visible;
        self.window.tracker = text3_app::screenfit::Tracker::new(saved);
    }

    /// Follow the window's last normal frame and whether it is maximized,
    /// for the session (#421). Reads what the window library reported for
    /// this frame; nothing is asked of the system unless the frame changed
    /// (macOS).
    fn track_window(&mut self, ctx: &egui::Context) {
        let (outer, inner, minimized, maximized, fullscreen) = ctx.input(|i| {
            let v = i.viewport();
            (
                v.outer_rect,
                v.inner_rect
                    .map_or_else(|| i.viewport_rect().size(), |r| r.size()),
                v.minimized == Some(true),
                v.maximized == Some(true),
                v.fullscreen == Some(true),
            )
        });
        // macOS reports the maximized (zoomed) state only when the window
        // is made: a frame that fills a work area counts as zoomed.
        #[cfg(target_os = "macos")]
        let maximized = {
            let _ = maximized;
            let w = &mut self.window;
            if outer.is_some() && outer != w.last_outer {
                w.zoomed = match (w.last_outer, outer) {
                    (None, _) => w.start.is_some_and(|s| s.maximized),
                    (_, Some(o)) => {
                        text3_app::screenfit::fills(o.min.into(), o.size().into(), &work_areas(ctx))
                    }
                    _ => w.zoomed,
                };
                w.last_outer = outer;
            }
            w.zoomed
        };
        // Windows keeps the place in physical pixels (see `screenfit::pixels`).
        let scale = if cfg!(windows) {
            ctx.pixels_per_point()
        } else {
            1.0
        };
        self.window.tracker.see(text3_app::screenfit::Seen {
            outer_pos: outer.map(|r| text3_app::screenfit::pixels(r.min.into(), scale)),
            inner_size: inner.into(),
            minimized,
            maximized,
            fullscreen,
        });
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
            title: String::new(),
            allow_close: false,
            find: FindBar::default(),
            // The project folder from the last run (its store-build access
            // comes back with the remembered bookmarks).
            folder: {
                let mut f = crate::folderpanel::FolderPanel::default();
                f.root = settings.project_folder.clone().filter(|p| p.is_dir());
                f
            },
            folder_access: FolderAccess::default(),
            syntax: None,
            words: words::WordState::default(),
            print: print::PrintState::default(),
            print_keyed: false,
            spans: HashMap::new(),
            requested: HashMap::new(),
            counts: None,
            counts_open: false,
            session_file,
            settings,
            settings_dir,
            settings_open: false,
            history: None,
            history_job: None,
            purge_job: None,
            history_open: false,
            macro_cmds: Vec::new(),
            saved_macros,
            replace_preview: None,
            about_open: false,
            about_logo: [None, None],
            headings: None,
            goto: Default::default(),
            default_apps: None,
            outline_open: false,
            lang_override: HashMap::new(),
            lang_pick: None,
            user_langs: Default::default(),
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
            position: std::cell::Cell::new(None),
            split: None,
            window: WindowPlace::default(),
            pane_views: HashMap::new(),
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
            palette: Palette::default(),
            compares: HashMap::new(),
            focus_mode: None,
            status_chip: None,
            sidebar: crate::sidebar::Sidebar::default(),
            spell: Default::default(),
            floating_now: None,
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
            seen_system: (true, None),
            themes: Default::default(),
            quit_recorded: false,
            quit_wait: None,
            quit_history_done: false,
            history_name: None,
            native_window: Default::default(),
            terminating: false,
            deferred_opens: Vec::new(),
            hot_exited: Vec::new(),
            owner: None,
            tab_in_view: None,
            tab_scroll: TabScroll::default(),
            tab_arrow_hold: None,
            tab_scroll_to: None,
            focus: Default::default(),
            #[cfg(target_os = "macos")]
            native_menu: None,
            #[cfg(target_os = "macos")]
            menu_pending: false,
            bench: text3_app::benchprobe::config().map(bench::Driver::new),
            last_frame: None,
            last_input: false,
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
                        tx,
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

    fn save(&mut self) -> bool {
        let outcome = self.editor_mut().save();
        self.handle_save(outcome)
    }

    fn save_as(&mut self) -> bool {
        let name = self.display_name();
        let dir = self
            .editor()
            .file()
            .and_then(|f| f.path.parent().map(Path::to_path_buf));
        let chosen = self.native_dialog(|d| {
            let d = d.set_file_name(name);
            match dir {
                Some(dir) => d.set_directory(dir),
                None => d,
            }
            .save_file()
        });
        match chosen {
            Some(path) => self.save_as_path(&path),
            None => false,
        }
    }

    /// Save the active tab as `path`. A new name can mean another
    /// language (untitled to `.pas`, `.txt` to `.rs`): the tab is then
    /// highlighted and its keywords taken again at once, not at the next
    /// edit (#505).
    fn save_as_path(&mut self, path: &Path) -> bool {
        let id = self.ws.active().id;
        let before = self.language(id, self.editor());
        let outcome = self.editor_mut().save_as(path);
        let saved = matches!(outcome, SaveOutcome::Saved);
        let done = self.handle_save(outcome);
        if saved && self.language(id, self.editor()) != before {
            self.highlight_again(id);
            self.words.resend(id);
        }
        done
    }

    fn handle_save(&mut self, outcome: SaveOutcome) -> bool {
        let name = self.display_name();
        match outcome {
            SaveOutcome::Saved => {
                self.record_history();
                let path = self.editor().file().map(|f| f.path.clone());
                if let Some(path) = &path {
                    self.note_recent(path);
                }
                self.status = Some((self.t("status-saved", &[("name", name.into())]), false));
                // A `.language` file: load it and say how that went.
                if let Some(path) = &path {
                    self.user_language_saved(path);
                }
                return true;
            }
            SaveOutcome::NeedsPath => return self.save_as(),
            SaveOutcome::Conflict => self.dialog = Some(Dialog::Conflict),
            SaveOutcome::ReadOnly => self.dialog = Some(Dialog::ReadOnly),
            SaveOutcome::Failed(e) => {
                // Common causes get a plain explanation; the rest keep the
                // system's message. Either way nothing was overwritten.
                let kind = match &e {
                    text3_io::SaveError::Io { source, .. } => Some(source.kind()),
                    _ => None,
                };
                let msg = match kind {
                    Some(std::io::ErrorKind::StorageFull | std::io::ErrorKind::QuotaExceeded) => {
                        self.t("error-save-disk-full", &[("name", name.into())])
                    }
                    Some(std::io::ErrorKind::PermissionDenied) => {
                        self.t("error-save-permission", &[("name", name.into())])
                    }
                    Some(std::io::ErrorKind::ReadOnlyFilesystem) => {
                        self.t("error-save-read-only-volume", &[("name", name.into())])
                    }
                    _ => {
                        let reason = match &e {
                            text3_io::SaveError::Io { source, .. } => source.to_string(),
                            other => other.to_string(),
                        };
                        self.t(
                            "error-save",
                            &[("name", name.into()), ("reason", reason.into())],
                        )
                    }
                };
                self.dialog = Some(Dialog::Error(msg));
            }
        }
        false
    }

    /// Close a tab, asking first if it has unsaved changes.
    fn request_close_tab(&mut self, id: TabId, ctx: &egui::Context) {
        // Not while a quit waits for what it keeps (#604).
        if self.quit_wait.is_some() {
            return;
        }
        let Some(i) = self.ws.position(id) else {
            return;
        };
        if self.ws.tabs()[i].editor.document().is_dirty() {
            self.ws.activate(i);
            self.dialog = Some(Dialog::Unsaved(Then::CloseTab(id)));
        } else {
            self.proceed(Then::CloseTab(id), ctx);
        }
    }

    /// Close every tab except `keep` (or all), leaving pinned tabs and tabs
    /// with unsaved changes open; the status bar says how many stayed.
    fn close_many(&mut self, keep: Option<TabId>, ctx: &egui::Context) {
        if self.quit_wait.is_some() {
            return;
        }
        let ids: Vec<(TabId, bool)> = self
            .ws
            .tabs()
            .iter()
            .filter(|t| Some(t.id) != keep && !t.pinned)
            .map(|t| (t.id, t.editor.document().is_dirty()))
            .collect();
        let mut kept = 0i64;
        for (id, dirty) in ids {
            if dirty {
                kept += 1;
            } else {
                self.proceed(Then::CloseTab(id), ctx);
            }
        }
        if let Some(i) = keep.and_then(|id| self.ws.position(id)) {
            self.ws.activate(i);
        }
        self.status = (kept > 0).then(|| {
            (
                self.t("tabs-kept-unsaved", &[("count", kept.into())]),
                false,
            )
        });
        self.focus_active();
    }

    /// Put a tab's file path on the clipboard.
    /// The file a tab shows: its document's, or a log tab's log.
    fn tab_path(&self, id: TabId) -> Option<std::path::PathBuf> {
        if let Some(log) = self.logs.get(&id) {
            return Some(log.path.clone());
        }
        self.ws
            .position(id)
            .and_then(|i| self.ws.tabs()[i].editor.file().map(|f| f.path.clone()))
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
            | A::ClearHistory
            | A::FocusNextRegion
            | A::FocusPrevRegion
            | A::About => true,
            A::Find | A::GoToLine | A::CopyPath | A::Reveal | A::LogFollow => log,
            A::CompareIgnoreWhitespace => !log,
            _ => false,
        }
    }

    fn copy_path(&mut self, id: TabId) {
        if let Some(path) = self.tab_path(id) {
            self.copy_path_of(&path);
        }
    }

    fn copy_path_of(&mut self, path: &Path) {
        let text = path.to_string_lossy().into_owned();
        if arboard::Clipboard::new()
            .and_then(|mut c| c.set_text(text))
            .is_ok()
        {
            self.status = Some((self.t("status-path-copied", &[]), false));
        }
    }

    /// Show a tab's file in the system file manager.
    fn reveal(&mut self, id: TabId) {
        if let Some(path) = self.tab_path(id) {
            self.reveal_path(&path);
        }
    }

    fn reveal_path(&mut self, path: &Path) {
        let path = path.to_owned();
        // System programs by full path: a bare name is looked up in the
        // folder of text3.exe first on Windows (planted explorer.exe).
        use text3_platform::{SystemDir, system_program};
        let missing = || std::io::Error::other("the system folder was not found");
        // macOS: ask Finder through NSWorkspace (also inside the App Store
        // sandbox, which cannot start programs); `open -R` as a fallback.
        if cfg!(target_os = "macos") && text3_platform::reveal_in_finder(&path) {
            return;
        }
        let spawned = if cfg!(target_os = "macos") {
            system_program("open", SystemDir::System)
                .ok_or_else(missing)
                .and_then(|open| {
                    std::process::Command::new(open)
                        .arg("-R")
                        .arg(&path)
                        .spawn()
                })
        } else if cfg!(windows) {
            let mut arg = std::ffi::OsString::from("/select,");
            arg.push(&path);
            system_program("explorer.exe", SystemDir::Windows)
                .ok_or_else(missing)
                .and_then(|explorer| std::process::Command::new(explorer).arg(arg).spawn())
        } else {
            let dir = path.parent().unwrap_or(&path).to_owned();
            std::process::Command::new("xdg-open").arg(dir).spawn()
        };
        if let Err(e) = spawned {
            self.status = Some((e.to_string(), true));
        }
    }

    /// Quit. With hot exit on, unsaved tabs are kept for the next start
    /// without asking; any that cannot be kept (and all of them with hot
    /// exit off) are asked about in turn.
    fn request_quit(&mut self, ctx: &egui::Context) {
        // A print job still running goes first; quitting goes on after it.
        if self.quit_waits_for_print() {
            return;
        }
        // Quit again while the quit waits for writes (#604).
        if self.quit_wait.is_some() {
            self.quit_again(ctx);
            return;
        }
        // Keep unsaved tabs on every step of the flow (a tab already on
        // disk at its revision is not written again). The writes are sent
        // and the window keeps drawing while they finish (#604). The
        // session is recorded once per attempt, before the flow starts
        // closing tabs; an attempt that ends without quitting is reset in
        // `ui`.
        if self.settings.hot_exit {
            let deadline = std::time::Instant::now() + HOT_EXIT_WAIT;
            let pending = self
                .ws
                .hot_exit_start(text3_io::recovery::MAX_TEXT, deadline);
            if pending.is_waiting() {
                self.wait_to_quit(Some(pending), None);
                return;
            }
            self.kept_unsaved(pending.result());
        }
        self.quit_after_hot_exit(ctx);
    }

    /// A quit attempt that neither closed the window nor left a dialog
    /// open or a wait running is over: the next one starts afresh, and
    /// waits for local history again.
    fn end_unfinished_quit(&mut self) {
        if self.quit_recorded
            && !self.allow_close
            && self.dialog.is_none()
            && self.quit_wait.is_none()
        {
            self.quit_recorded = false;
            self.hot_exited.clear();
            self.quit_history_done = false;
        }
    }

    /// The quit once hot exit has its result: ask about a tab it could not
    /// keep, wait for local history still being written, or close.
    fn quit_after_hot_exit(&mut self, ctx: &egui::Context) {
        if !std::mem::replace(&mut self.quit_recorded, true) {
            self.save_session();
        }
        let ask = self.ws.first_unkept(&self.hot_exited);
        match ask {
            Some(i) => {
                self.stop_waiting_to_quit();
                self.ws.activate(i);
                self.dialog = Some(Dialog::Unsaved(Then::Quit));
            }
            None => {
                // Pending checkpoints are flushed by `on_exit` (after the
                // window is hidden).
                if !self.quit_history_done && self.history_running() {
                    let start = self
                        .quit_wait
                        .as_ref()
                        .map_or_else(std::time::Instant::now, |w| w.since);
                    let deadline =
                        history_exit_deadline(start, std::time::Instant::now(), HISTORY_EXIT_WAIT);
                    self.wait_to_quit(None, Some(deadline));
                    return;
                }
                self.finish_quit(ctx);
            }
        }
    }

    /// Hot exit's result: the tabs kept for the next start. Tabs that
    /// could not be written are left to the quit prompts, and the status
    /// bar says why.
    fn kept_unsaved(&mut self, result: text3_app::workspace::HotExit) {
        self.hot_exited = result.kept;
        let name_of = |id: TabId| {
            self.ws
                .position(id)
                .map(|i| self.name_of(&self.ws.tabs()[i].editor))
                .unwrap_or_default()
        };
        let too_large = result
            .failed
            .iter()
            .find(|(_, e)| *e == text3_app::recovery::KeepError::TooLarge);
        let msg = match (too_large, result.failed.first()) {
            (Some((id, _)), _) => Some(self.t(
                "status-hot-exit-too-large",
                &[("name", name_of(*id).into())],
            )),
            (None, Some((_, text3_app::recovery::KeepError::Failed(reason)))) => Some(self.t(
                "status-hot-exit-failed",
                &[("reason", reason.clone().into())],
            )),
            _ => None,
        };
        if let Some(msg) = msg {
            self.status = Some((msg, true));
        }
    }

    /// Show a native file dialog: `show` gets a new one and runs it. The
    /// only place a file dialog is made (a test checks), so every one is
    /// preceded by [`Self::before_native_dialog`].
    fn native_dialog<T>(&mut self, show: impl FnOnce(rfd::FileDialog) -> T) -> T {
        self.before_native_dialog();
        show(rfd::FileDialog::new())
    }

    /// Call just before a blocking native dialog (a file or folder panel,
    /// the print dialog): its modal loop draws no frames, so checkpoints
    /// stop for as long as it is open (#606). Unsaved changes not yet
    /// written are queued now, without waiting, and the session is
    /// recorded, so a crash, sign-out or restart meanwhile loses nothing.
    /// The session is left alone within a quit attempt (the one recorded
    /// at its start stays) and while other instances run (the session
    /// file is shared; each records it when it quits).
    pub(super) fn before_native_dialog(&mut self) {
        self.ws.checkpoint_now();
        if !self.quit_recorded && self.ws.other_instances() == 0 {
            self.save_session();
        }
    }

    /// Write the session file, with the tabs hot exit kept and the window.
    fn save_session(&self) {
        let Some(f) = &self.session_file else { return };
        let mut session = self.ws.session_with(self.split.as_ref(), &self.hot_exited);
        session.window = self.window.tracker.saved();
        if let Err(e) = session.save(f) {
            eprintln!("text3: could not save session: {e}");
        }
    }

    /// The process is ending without the quit flow having finished (the
    /// system is logging out or shutting down, or the app was quit from
    /// outside, e.g. the Dock): nothing can be asked any more. Every
    /// unsaved tab is written to the recovery folder, so it comes back at
    /// the next start; with hot exit on, the session records them too.
    fn exiting(&mut self) {
        // Nothing frozen stays on screen while this waits (#604, #616).
        // The handle is still good: eframe calls `on_exit` before it drops
        // its windows (and with them winit's X11 or Wayland connection),
        // and the Windows session end (`end_session`) does not hide.
        text3_platform::hide_window(self.native_window.unwrap_or_default());
        // A file saved in the last frame still reaches the system's
        // recent documents (#722): handed over now, waited for only
        // after the unsaved text is kept.
        self.hand_over_system_recent();
        let history_wait = if self.quit_history_done {
            std::time::Duration::ZERO
        } else {
            HISTORY_EXIT_WAIT
        };
        self.exit_by(history_wait, None);
        Self::wait_system_recent(std::time::Instant::now() + system_recent::EXIT_WAIT);
        // Other instances may restore what is left once this one is gone.
        drop(self.owner.take());
    }

    /// The Windows session is ending (#603). `close_app` is the Restart
    /// Manager's request (`ENDSESSION_CLOSEAPP`, an installer replacing
    /// Text³), after which the process goes on running; otherwise the
    /// session is logging off, restarting or shutting down and Windows
    /// ends the process once this returns, without `on_exit`. `block` is
    /// given the reason Windows shows while this waits.
    pub fn end_session(&mut self, close_app: bool, block: &dyn Fn(&str)) {
        // Handed over now; waited for only with time left after the
        // unsaved text is kept, within the same bound (#722).
        self.hand_over_system_recent();
        let plan = session_end(close_app, self.settings.hot_exit);
        if plan != SessionEnd::Close {
            block(&self.tr("end-session-saving"));
            let until = std::time::Instant::now() + END_SESSION_WAIT;
            self.exit_by(END_SESSION_WAIT, Some(until));
            Self::wait_system_recent(until);
        }
        match plan {
            SessionEnd::Exit => drop(self.owner.take()),
            // Kept; the owner file goes when the process does (`on_exit`),
            // so no other instance takes this one's texts meanwhile. A tab
            // hot exit could not keep (a write error, too large, no
            // recovery folder, out of time) is asked about as on any quit.
            SessionEnd::KeepThenClose => {
                if self.ws.first_unkept(&self.hot_exited).is_none() {
                    self.allow_close = true;
                }
                self.ctx.send_viewport_cmd(ViewportCommand::Close);
                self.ctx.request_repaint();
            }
            // The usual quit, which asks about unsaved tabs.
            SessionEnd::Close => {
                self.ctx.send_viewport_cmd(ViewportCommand::Close);
                self.ctx.request_repaint();
            }
        }
    }

    /// [`Self::exiting`] without letting go of the recovery folder: every
    /// unsaved tab written, the session, pending checkpoints and local
    /// history (waited for as [`history_exit_deadline`] says for
    /// `history_wait`). With `until`, no wait goes past it, not even the
    /// least time local history gets. Whether every history record reached
    /// disk.
    fn exit_by(
        &mut self,
        history_wait: std::time::Duration,
        until: Option<std::time::Instant>,
    ) -> bool {
        let start = std::time::Instant::now();
        let mut hot_exit_deadline = start + HOT_EXIT_WAIT;
        if let Some(until) = until {
            hot_exit_deadline = hot_exit_deadline.min(until);
        }
        // Also after a finished quit flow, as a backstop: tabs already on
        // disk at their revision are not written again.
        let result = self
            .ws
            .hot_exit_by(text3_io::recovery::MAX_TEXT, hot_exit_deadline);
        for (id, e) in &result.failed {
            eprintln!("text3: unsaved tab {id} could not be kept: {e:?}");
        }
        if !self.allow_close {
            self.hot_exited = if self.settings.hot_exit {
                result.kept
            } else {
                Vec::new()
            };
            self.save_session();
        }
        self.ws.flush_by(until);
        let mut history_deadline =
            history_exit_deadline(start, std::time::Instant::now(), history_wait);
        if let Some(until) = until {
            history_deadline = history_deadline.min(until);
        }
        let history_done = self.wait_for_history(history_deadline);
        if !history_done {
            eprintln!("text3: local history was still being written at exit");
        }
        history_done
    }

    /// Hold the recovery folder's owner lock until the app exits.
    pub fn set_owner_lock(&mut self, lock: Option<text3_io::recovery::OwnerLock>) {
        self.owner = lock;
    }

    /// Tell the user about restored tabs whose file changed on disk or is
    /// gone. A changed file opens the external-change dialog for its tab:
    /// the recovered text stays in the tab and the file is not touched
    /// until the user chooses.
    pub fn show_restore_notes(&mut self) {
        let mut messages = Vec::new();
        for (id, state) in self.ws.take_restore_notes() {
            let Some(i) = self.ws.position(id) else {
                continue;
            };
            let name = self.name_of(&self.ws.tabs()[i].editor);
            match state {
                Restored::ChangedOnDisk => {
                    messages.push(self.t("status-restored-changed", &[("name", name.into())]));
                    if self.dialog.is_none() {
                        self.ws.activate(i);
                        self.dialog = Some(Dialog::Conflict);
                    }
                }
                Restored::Missing => {
                    messages.push(self.t("status-restored-missing", &[("name", name.into())]))
                }
                Restored::Applied => {}
            }
        }
        if !messages.is_empty() {
            self.status = Some((messages.join(" "), true));
        }
    }

    /// Scroll each tab to its restored selection when it is first shown.
    pub fn reveal_restored_carets(&mut self) {
        let ids: Vec<TabId> = self
            .ws
            .tabs()
            .iter()
            .filter(|t| t.editor.selections().primary().head > 0)
            .map(|t| t.id)
            .collect();
        for id in ids {
            self.views.entry(id).or_default().reveal();
        }
    }

    /// Continue after the active tab was saved or its changes declined.
    fn proceed(&mut self, then: Then, ctx: &egui::Context) {
        match then {
            Then::CloseTab(id) => {
                if let Some(i) = self.ws.position(id) {
                    self.ws.close(i);
                    self.views.remove(&id);
                    self.pane_views.retain(|(_, t), _| *t != id);
                    self.spans.remove(&id);
                    self.requested.remove(&id);
                    if let Some(w) = &self.syntax {
                        w.forget(id);
                    }
                    self.words.forget(id);
                    if let Some(c) = &mut self.counts {
                        c.forget(id);
                    }
                    self.spell_forget(id);
                    if let Some(model) = self.md_cache.remove(&id)
                        && let Some(parser) = &self.md_parser
                    {
                        parser.retire(model);
                    }
                    self.md_requested.retain(|(t, _), _| *t != id);
                    self.md_modes.remove(&id);
                    self.md_auto_source.remove(&id);
                    self.md_synced.retain(|(t, _), _| *t != id);
                    self.md_layout.retain(|(t, _), _| *t != id);
                    self.md_anchor.remove(&id);
                    self.structured.remove(&id);
                    self.structured_cache.remove(&id);
                    self.csv_delimiter.remove(&id);
                    self.csv_grids.remove(&id);
                    self.trees.remove(&id);
                    self.logs.remove(&id);
                    self.compares.remove(&id);
                    self.indent_override.remove(&id);
                    self.indent_converts.remove(&id);
                    // Comparisons of this tab close with it (#187).
                    let gone: Vec<TabId> = self
                        .compares
                        .iter()
                        .filter(|(_, c)| c.left == id || matches!(c.right, Side::Tab(r) if r == id))
                        .map(|(&t, _)| t)
                        .collect();
                    for t in gone {
                        self.proceed(Then::CloseTab(t), ctx);
                    }
                }
            }
            Then::Quit => {
                let id = self.ws.active().id;
                let i = self.ws.active_index();
                self.ws.close(i);
                self.views.remove(&id);
                self.request_quit(ctx);
                return;
            }
        }
        self.status = None;
        self.focus_active();
    }

    fn open_dialog(&mut self) {
        let Some(paths) = self.native_dialog(|d| d.pick_files()) else {
            return;
        };
        for p in paths {
            self.open(&p);
        }
    }

    /// Files at least this large open in the log viewer instead of an
    /// editor tab (editing loads the whole file into memory).
    const LARGE_FILE: u64 = 256 * 1024 * 1024;

    fn open_log(&mut self, path: &Path, ctx: &egui::Context) {
        // Already open: switch to its tab, where it is.
        let same = |a: &Path| {
            a == path || matches!((a.canonicalize(), path.canonicalize()), (Ok(x), Ok(y)) if x == y)
        };
        if let Some((&id, _)) = self.logs.iter().find(|(_, l)| same(&l.path))
            && let Some(i) = self.ws.position(id)
        {
            self.ws.activate(i);
            self.status = None;
            return;
        }
        match crate::logview::LogView::open(path, ctx) {
            Ok(v) => {
                let id = self.ws.add_viewer(None);
                self.logs.insert(id, v);
                self.status = None;
            }
            Err(e) => {
                self.dialog = Some(Dialog::Error(describe_load_error(
                    &self.l10n,
                    path,
                    &LoadError::Io {
                        path: path.to_owned(),
                        source: e,
                    },
                )))
            }
        }
    }

    /// Whether `path` is big enough to open in the log viewer.
    pub fn is_large(path: &Path) -> bool {
        std::fs::metadata(path).is_ok_and(|m| m.is_file() && m.len() >= Self::LARGE_FILE)
    }

    /// Open a large file in the log viewer and say why.
    pub fn open_large(&mut self, path: &Path, ctx: &egui::Context) {
        self.open_log(path, ctx);
        if self.active_log().is_some() {
            let name = path
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            self.status = Some((self.t("log-opened-large", &[("name", name.into())]), false));
        }
    }

    fn open(&mut self, path: &Path) {
        if Self::is_large(path) {
            let ctx = self.ctx.clone();
            self.open_large(path, &ctx);
            return;
        }
        match self.ws.open(path) {
            Ok(_) => {
                self.note_recent(path);
                self.status = None;
                self.focus_active();
            }
            // Not valid UTF-8/UTF-16: let the user pick an encoding instead
            // of failing.
            Err(LoadError::Decode { .. }) => self.start_reopen(path),
            Err(e) => self.dialog = Some(Dialog::Error(describe_load_error(&self.l10n, path, &e))),
        }
    }

    fn save_settings(&mut self) {
        if let Some(dir) = &self.settings_dir
            && let Err(e) = self.settings.save(dir)
        {
            let msg = self.t("settings-save-failed", &[("reason", e.to_string().into())]);
            self.status = Some((msg, true));
        }
    }

    /// Read the system's contrast setting again when the window regains
    /// focus or the system theme changes (no polling), and the user's
    /// theme files while Settings › Appearance is open.
    fn check_system_appearance(&mut self, ctx: &egui::Context) {
        let now = (ctx.input(|i| i.focused), ctx.system_theme());
        if now == self.seen_system {
            return;
        }
        let regained = now.0 && !self.seen_system.0;
        let theme_changed = now.1 != self.seen_system.1;
        self.seen_system = now;
        if regained || theme_changed {
            self.os_high_contrast = text3_platform::high_contrast();
            self.themes_maybe_edited();
        }
    }

    /// Which high-contrast palette "Match system" shows, if any (#246):
    /// Windows high contrast by its scheme's window colour; macOS
    /// "Increase contrast" and GTK by the light or dark appearance.
    fn system_high_contrast(&self, ctx: &egui::Context) -> Option<egui::Theme> {
        if self.settings.theme != ThemeChoice::System || !self.os_high_contrast {
            return None;
        }
        let light = text3_platform::high_contrast_is_light()
            .unwrap_or(ctx.system_theme() != Some(egui::Theme::Dark));
        Some(if light {
            egui::Theme::Light
        } else {
            egui::Theme::Dark
        })
    }

    pub(crate) fn apply_theme(&mut self, ctx: &egui::Context) {
        let Some(key) = self.theme_to_apply(ctx) else {
            return;
        };
        let os_hc = key.2;
        if let Some(p) = self.chosen_palette() {
            theme::set_override(ctx, Some(p));
        } else {
            theme::set_override(ctx, None);
            theme::set_high_contrast(
                ctx,
                matches!(
                    self.settings.theme,
                    ThemeChoice::HighContrast | ThemeChoice::HighContrastLight
                ) || os_hc.is_some(),
            );
            ctx.set_theme(match (self.settings.theme, os_hc) {
                (ThemeChoice::System, Some(egui::Theme::Dark)) => egui::ThemePreference::Dark,
                (ThemeChoice::System, Some(egui::Theme::Light)) => egui::ThemePreference::Light,
                (ThemeChoice::System, None) => egui::ThemePreference::System,
                (ThemeChoice::Light | ThemeChoice::HighContrastLight, _) => {
                    egui::ThemePreference::Light
                }
                (ThemeChoice::Dark | ThemeChoice::HighContrast, _) => egui::ThemePreference::Dark,
            });
        }
        self.applied_theme = Some(key);
        // The window is cleared with the canvas colour (`clear_color`),
        // which wgpu reads after this frame's `ui`: this frame clears with
        // the new theme behind text laid out in the old one. Draw the next
        // frame too, also when no input comes (an edited theme file, the
        // system's contrast setting).
        ctx.request_repaint();
    }

    /// The theme choice to apply, if it differs from the applied one. On
    /// the first frame this reads the chosen user theme's file, not the
    /// themes folder (#501).
    fn theme_to_apply(&mut self, ctx: &egui::Context) -> Option<ThemeKey> {
        let os_hc = self.system_high_contrast(ctx);
        let key = (
            self.settings.theme,
            self.settings.color_theme.clone(),
            os_hc,
        );
        if self.applied_theme.as_ref() == Some(&key) {
            return None;
        }
        if self.themes.list.is_empty() {
            self.load_chosen_theme();
        }
        Some(key)
    }

    /// Keep the Windows title bar dark or light as Text³ draws itself
    /// (#341), also under "Match system": winit sets it back to the
    /// system's app mode on every system setting change, and its idea of
    /// that mode need not be the theme egui resolved. Does nothing unless
    /// the drawn theme changed, apart from repainting the caption twice
    /// once the window is shown (which should bring back caption buttons
    /// missing at start on some PCs).
    #[cfg(windows)]
    fn keep_title_bar(&mut self, ctx: &egui::Context, frame: &eframe::Frame) {
        use raw_window_handle::{HasWindowHandle, RawWindowHandle};
        let want = (
            theme::title_bar_dark(ctx),
            ctx.options(|o| o.theme_preference) == egui::ThemePreference::System,
        );
        if self.title_bar_dark == Some(want) && !self.caption_pending {
            return;
        }
        let Ok(handle) = frame.window_handle() else {
            return;
        };
        let RawWindowHandle::Win32(h) = handle.as_raw() else {
            return;
        };
        let hwnd = h.hwnd.get();
        if self.title_bar_dark != Some(want) {
            if self.title_bar_dark.is_none()
                && let Some(path) = theme::title_bar_report_path(
                    text3_app::migrate::var("DEBUG_TITLEBAR").as_deref(),
                )
            {
                self.debug_title_bar(ctx, frame, path);
            }
            if self.title_bar_dark.is_none()
                && !text3_platform::use_program_icons(hwnd)
                && text3_platform::program_icon_embedded()
            {
                // Once, before the window is shown; the title bar's
                // window procedure keeps them for its DPI (#529). eframe
                // was given no icon because the executable has one: if it
                // could not be loaded, the window gets the PNG instead of
                // none.
                eprintln!("text3: window icon not loaded; using the built-in one");
                ctx.send_viewport_cmd(egui::ViewportCommand::Icon(Some(crate::png_icon())));
            }
            text3_platform::keep_title_bar_theme(hwnd, want.0, want.1);
            self.title_bar_dark = Some(want);
        }
        if self.caption_pending && ctx.cumulative_frame_nr() == 0 {
            // The caption repaints wait for the window, which is shown
            // once this frame is presented; nothing else need bring the
            // next frame.
            ctx.request_repaint();
        } else if self.caption_pending {
            match text3_platform::repaint_caption(hwnd, std::time::Instant::now()) {
                // Showing or restoring the window brings the next frame.
                text3_platform::CaptionRepaint::Hidden => {}
                text3_platform::CaptionRepaint::More(wait) => ctx.request_repaint_after(wait),
                text3_platform::CaptionRepaint::Done => self.caption_pending = false,
            }
        }
    }

    /// Start the title bar report (#341, `TEXT3_DEBUG_TITLEBAR=1`).
    #[cfg(windows)]
    fn debug_title_bar(
        &self,
        ctx: &egui::Context,
        frame: &eframe::Frame,
        path: std::path::PathBuf,
    ) {
        let renderer = match frame.wgpu_render_state() {
            Some(rs) => {
                let i = rs.adapter.get_info();
                format!("wgpu {:?} {} ({:?})", i.backend, i.name, i.device_type)
            }
            None => "glow (OpenGL)".to_owned(),
        };
        let note = format!(
            "Text³ {}, renderer {renderer}, theme {:?}, colour theme {:?}, preference {:?}, system theme {:?}",
            env!("CARGO_PKG_VERSION"),
            self.settings.theme,
            self.settings.color_theme,
            ctx.options(|o| o.theme_preference),
            ctx.system_theme(),
        );
        text3_platform::debug_title_bar(path, &note);
    }

    /// Remember which floating window has keyboard focus this frame: Close
    /// Tab then closes it instead of a tab (#192).
    fn note_floating(&mut self, kind: Floating, shown: crate::floating::Shown) {
        if shown.focused {
            self.floating_now = Some(kind);
        }
    }

    /// The floating windows open now.
    fn open_floating(&self) -> Vec<Floating> {
        [
            (Floating::Settings, self.settings_open),
            (Floating::Encoding, self.encoding_pick.is_some()),
            (Floating::History, self.history_open),
            (Floating::About, self.about_open),
            (Floating::ReplacePreview, self.replace_preview.is_some()),
            (Floating::DefaultApps, self.default_apps.is_some()),
        ]
        .into_iter()
        .filter_map(|(k, open)| open.then_some(k))
        .collect()
    }

    /// One floating window at a time (#192), so Escape and Close Tab act on
    /// the one in front: a window that just opened closes the others.
    fn one_floating_window(&mut self) {
        let now = self.open_floating();
        if now.len() > 1
            && let Some(&newest) = now.iter().find(|k| !self.floating_open.contains(k))
        {
            for k in now.iter().copied().filter(|k| *k != newest) {
                self.shut_floating(k);
            }
        }
        self.floating_open = self.open_floating();
    }

    /// Close a floating window (Close Tab while it has focus) and go back
    /// to the editor.
    fn close_floating(&mut self, kind: Floating) {
        self.shut_floating(kind);
        self.focus_active();
    }

    fn shut_floating(&mut self, kind: Floating) {
        match kind {
            Floating::Settings => self.settings_open = false,
            Floating::Encoding => {
                self.encoding_pick = None;
                self.ctx
                    .data_mut(|d| d.remove::<bool>(egui::Id::unique("text3-encoding-shown")));
            }
            Floating::History => self.history_open = false,
            Floating::About => self.about_open = false,
            Floating::ReplacePreview => self.replace_preview = None,
            Floating::DefaultApps => {
                if let Some(state) = self.default_apps.take() {
                    self.setup_answered(&state);
                }
            }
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

    /// The palette of the chosen colour theme, if it is in the list.
    fn chosen_palette(&self) -> Option<&'static theme::Palette> {
        let id = self.settings.color_theme.as_ref()?;
        self.themes
            .list
            .iter()
            .find(|t| &t.id == id)
            .map(|t| t.palette)
    }

    fn settings_window(&mut self, ctx: &egui::Context) {
        self.appearance_shown(self.settings_open && self.settings_tab == SettingsTab::Appearance);
        if !self.settings_open {
            return;
        }
        let before = self.settings.clone();
        // Spelling languages, asked of the system once Settings › Editor
        // is shown, with their names (#451); the setting keeps the code.
        let spell_langs: Vec<(String, String)> = if self.settings_tab == SettingsTab::Editor {
            self.spell_language_names().to_vec()
        } else {
            Vec::new()
        };
        let theme_list = self.themes.list.clone();
        let theme_errors: Vec<String> = self
            .themes
            .errors
            .iter()
            .map(|e| self.theme_error(e))
            .collect();
        let themes_dir = self.settings_dir.as_ref().map(|d| d.join("themes"));
        let mut open_themes = false;
        let mut open = true;
        let title = self.t("settings-title", &[]);
        let l = |id: &str| tr(&self.l10n, id, &[]);
        let s = &mut self.settings;
        let recording = &mut self.recording;
        let moved = &mut self.shortcut_moved;
        let import_note = &mut self.shortcut_import;
        let l10n = &self.l10n;
        let tab = &mut self.settings_tab;
        let filter = &mut self.shortcut_filter;
        let font_pick = &mut self.font_pick;
        let theme_pick = &mut self.theme_pick;
        let families = self.font_families.clone();
        let scanning = self.font_rx.is_some();
        let mut scan_fonts = false;
        let mut open_default_apps = false;
        let mut import_npp = false;
        let was_recording = recording.is_some();
        let mut focus_search = false;
        let focus_tab = std::mem::take(&mut self.settings_focus);
        let toolbar_page = &mut self.toolbar_page;
        let mut add_to_toolbar = false;
        let close_l = l("window-close");
        const SECTIONS: [(SettingsTab, &str); 5] = [
            (SettingsTab::General, "settings-tab-general"),
            (SettingsTab::Editor, "settings-tab-editor"),
            (SettingsTab::Appearance, "settings-tab-appearance"),
            (SettingsTab::Toolbar, "settings-tab-toolbar"),
            (SettingsTab::Shortcuts, "settings-shortcuts"),
        ];
        let list_w = settings_list_width(ctx, SECTIONS.iter().map(|(_, id)| l(id)));
        let separator = settings_separator(&ctx.global_style());
        // Dragged no narrower than the layout needs without wrapping; only
        // a narrow main window makes Settings narrower (#445).
        let size = crate::floating::Size {
            min_width: Some(list_w + separator + SETTINGS_PAGE),
            ..crate::floating::SETTINGS
        };
        let (_, shown) = crate::floating::window(
            ctx,
            "text3-settings",
            &title,
            size,
            &mut open,
            &close_l,
            !was_recording,
            |ui| {
                ui.horizontal_top(|ui| {
                    // Section list: a tab list. Only the selected tab is a
                    // Tab stop; arrow keys move between the tabs, Tab goes on
                    // into the section.
                    ui.vertical(|ui| {
                        // Left-aligned items, 8 px in from the selection
                        // fill, as wide as the longest translated name
                        // (#361); a longer one wraps. In a narrow main
                        // window, where the page would get less than its
                        // 440 px, the list gives way down to 140 px (#445).
                        ui.spacing_mut().button_padding.x = 8.0;
                        let room = ui.available_width() - separator - SETTINGS_PAGE;
                        let w = list_w.min(room.max(140.0));
                        ui.set_width(w);
                        ui.ctx().accesskit_node_builder(ui.unique_id(), |n| {
                            n.set_role(egui::accesskit::Role::TabList);
                            n.set_label(l("a11y-settings-sections"));
                        });
                        let mut ids = [egui::Id::NULL; SECTIONS.len()];
                        let mut focused = None;
                        for (k, (t, id)) in SECTIONS.into_iter().enumerate() {
                            let selected = *tab == t;
                            let sense = if selected {
                                egui::Sense::click()
                            } else {
                                egui::Sense::CLICK
                            };
                            let r = ui
                                .allocate_ui_with_layout(
                                    egui::vec2(w, 26.0),
                                    // `left_to_right` centres along the
                                    // row; the text starts at the left.
                                    egui::Layout::left_to_right(egui::Align::Center)
                                        .with_main_align(egui::Align::Min)
                                        .with_main_justify(true),
                                    |ui| {
                                        ui.add(
                                            egui::Button::selectable(selected, l(id))
                                                .wrap()
                                                .min_size(egui::vec2(0.0, 26.0))
                                                .sense(sense),
                                        )
                                    },
                                )
                                .inner;
                            ui.ctx().accesskit_node_builder(r.id, |n| {
                                n.set_role(egui::accesskit::Role::Tab);
                                n.clear_toggled();
                                n.set_selected(selected);
                            });
                            ids[k] = r.id;
                            if r.has_focus() {
                                focused = Some(k);
                            }
                            if selected && focus_tab {
                                ui.memory_mut(|m| m.request_focus(r.id));
                            }
                            if r.clicked() {
                                if t == SettingsTab::Shortcuts && *tab != t {
                                    focus_search = true;
                                }
                                *tab = t;
                            }
                        }
                        if let Some(k) = focused {
                            ui.memory_mut(|m| {
                                m.set_focus_lock_filter(
                                    ids[k],
                                    egui::EventFilter {
                                        horizontal_arrows: true,
                                        vertical_arrows: true,
                                        ..Default::default()
                                    },
                                );
                            });
                            let n = SECTIONS.len();
                            let to = ui.input_mut(|i| {
                                use egui::{Key, Modifiers as M};
                                if i.consume_key(M::NONE, Key::ArrowDown)
                                    || i.consume_key(M::NONE, Key::ArrowRight)
                                {
                                    Some((k + 1) % n)
                                } else if i.consume_key(M::NONE, Key::ArrowUp)
                                    || i.consume_key(M::NONE, Key::ArrowLeft)
                                {
                                    Some((k + n - 1) % n)
                                } else if i.consume_key(M::NONE, Key::Home) {
                                    Some(0)
                                } else if i.consume_key(M::NONE, Key::End) {
                                    Some(n - 1)
                                } else {
                                    None
                                }
                            });
                            if let Some(j) = to {
                                *tab = SECTIONS[j].0;
                                ui.memory_mut(|m| m.request_focus(ids[j]));
                            }
                        }
                    });
                    ui.separator();
                    let section = SECTIONS
                        .iter()
                        .find(|(t, _)| *t == *tab)
                        .map_or(String::new(), |(_, id)| l(id));
                    ui.vertical(|ui| {
                        ui.ctx().accesskit_node_builder(ui.unique_id(), |n| {
                            n.set_role(egui::accesskit::Role::TabPanel);
                            n.set_label(section);
                        });
                        ui.set_min_height(ui.available_height());
                        // 440 px, or what a narrow main window leaves
                        // (#445): the page wraps and scrolls instead of
                        // pushing Settings past the window's edges.
                        ui.set_min_width(ui.available_width().min(SETTINGS_PAGE));
                        match *tab {
                            SettingsTab::General => {
                                // A long page scrolls; the window keeps its
                                // size (#390).
                                settings_page(ui, "settings-general", |ui| {
                                    egui::Grid::new("settings-general")
                                        .num_columns(2)
                                        .spacing([16.0, 10.0])
                                        .show(ui, |ui| {
                                            ui.label(l("settings-language"));
                                            let current = s
                                                .locale
                                                .as_deref()
                                                .and_then(|t| {
                                                    text3_i18n::LANGUAGES
                                                        .iter()
                                                        .find(|(tag, _)| *tag == t)
                                                })
                                                .map_or_else(
                                                    || l("settings-language-system"),
                                                    |(_, name)| (*name).to_owned(),
                                                );
                                            let id = "settings-language";
                                            // Cut short with "…" in a narrow
                                            // main window (#445).
                                            let hint = current.clone();
                                            let lang = egui::ComboBox::from_id_salt(id)
                                                .selected_text(current)
                                                .truncate()
                                                .show_ui(ui, |ui| {
                                                    ui.selectable_value(
                                                        &mut s.locale,
                                                        None,
                                                        l("settings-language-system"),
                                                    );
                                                    // Language names in their own language.
                                                    for (tag, name) in text3_i18n::LANGUAGES {
                                                        ui.selectable_value(
                                                            &mut s.locale,
                                                            Some((*tag).to_owned()),
                                                            *name,
                                                        );
                                                    }
                                                })
                                                .response;
                                            let lang = cut_hint(ui, lang, &hint);
                                            reveal(&lang);
                                            ui.end_row();
                                            setting_detail_at(
                                                ui,
                                                &lang,
                                                &l("settings-language-note"),
                                                0.0,
                                            );
                                            ui.label("");
                                            setting_check(
                                                ui,
                                                &mut s.restore_session,
                                                l("settings-restore-session"),
                                            );
                                            ui.end_row();
                                            ui.label("");
                                            let r = setting_check(
                                                ui,
                                                &mut s.hot_exit,
                                                l("settings-hot-exit"),
                                            );
                                            ui.end_row();
                                            let detail = l("settings-hot-exit-detail");
                                            setting_detail(ui, &r, &detail);
                                            ui.label("");
                                            let r = setting_check(
                                                ui,
                                                &mut s.local_history,
                                                l("settings-local-history"),
                                            );
                                            ui.end_row();
                                            let detail = l("settings-local-history-detail");
                                            setting_detail(ui, &r, &detail);
                                            // The App Store build: updates come from the
                                            // store; the sandbox cannot change defaults.
                                            if !text3_app::STORE {
                                                // One choice: Off, stable or
                                                // nightly (#295).
                                                let name = l("settings-check-updates");
                                                ui.label(&name);
                                                let label = |c: UpdateChannel| {
                                                    l(match c {
                                                        UpdateChannel::Off => {
                                                            "settings-updates-off"
                                                        }
                                                        UpdateChannel::Stable => {
                                                            "settings-updates-stable"
                                                        }
                                                        UpdateChannel::Nightly => {
                                                            "settings-updates-nightly"
                                                        }
                                                    })
                                                };
                                                let r = egui::ComboBox::from_id_salt(
                                                    "settings-check-updates",
                                                )
                                                .selected_text(label(s.update_channel))
                                                .show_ui(ui, |ui| {
                                                    for c in UpdateChannel::ALL {
                                                        ui.selectable_value(
                                                            &mut s.update_channel,
                                                            c,
                                                            label(c),
                                                        );
                                                    }
                                                })
                                                .response;
                                                reveal(&r);
                                                ui.ctx().accesskit_node_builder(r.id, |n| {
                                                    n.set_label(name.clone())
                                                });
                                                ui.end_row();
                                                let nightly =
                                                    s.update_channel == UpdateChannel::Nightly;
                                                let detail = if nightly {
                                                    l("settings-updates-nightly-detail")
                                                } else {
                                                    l("settings-check-updates-detail")
                                                };
                                                setting_detail_at(ui, &r, &detail, 0.0);
                                                ui.label(l("settings-default-apps"));
                                                let r =
                                                    ui.button(l("settings-default-apps-button"));
                                                reveal(&r);
                                                if r.clicked() {
                                                    open_default_apps = true;
                                                }
                                                ui.end_row();
                                            }
                                        });
                                });
                            }
                            SettingsTab::Editor => {
                                settings_page(ui, "settings-editor", |ui| {
                                    egui::Grid::new("settings-editor")
                                        .num_columns(2)
                                        .spacing([16.0, 10.0])
                                        .show(ui, |ui| {
                                            ui.label(l("settings-tab-width"));
                                            let r = ui.add(
                                                egui::DragValue::new(&mut s.tab_width)
                                                    .range(1..=16),
                                            );
                                            reveal(&r);
                                            ui.end_row();
                                            ui.label("");
                                            setting_check(
                                                ui,
                                                &mut s.insert_spaces,
                                                l("settings-insert-spaces"),
                                            );
                                            ui.end_row();
                                            ui.label("");
                                            setting_check(
                                                ui,
                                                &mut s.word_wrap,
                                                l("settings-word-wrap"),
                                            );
                                            ui.end_row();
                                            ui.label("");
                                            setting_check(
                                                ui,
                                                &mut s.minimap,
                                                l("settings-minimap"),
                                            );
                                            ui.end_row();
                                            ui.label("");
                                            let r = setting_check(
                                                ui,
                                                &mut s.suggest_words,
                                                l("settings-suggest-words"),
                                            );
                                            ui.end_row();
                                            let detail = l("settings-suggest-words-detail");
                                            setting_detail(ui, &r, &detail);
                                            ui.label("");
                                            setting_check(
                                                ui,
                                                &mut s.show_counts,
                                                l("settings-show-counts"),
                                            );
                                            ui.end_row();
                                            let name = l("settings-spelling-language");
                                            ui.label(&name);
                                            let match_l = l("settings-spelling-match");
                                            // A code not on this system (set
                                            // elsewhere) is named among the
                                            // system's, so it keeps its region.
                                            let selected = match &s.spelling_language {
                                                None => match_l.clone(),
                                                Some(code) => spell_langs
                                                    .iter()
                                                    .find(|(c, _)| c == code)
                                                    .map(|(_, n)| n.clone())
                                                    .unwrap_or_else(|| {
                                                        let mut codes: Vec<String> = spell_langs
                                                            .iter()
                                                            .map(|(c, _)| c.clone())
                                                            .collect();
                                                        codes.push(code.clone());
                                                        text3_i18n::dictionary_names(&codes)
                                                            .pop()
                                                            .unwrap_or_default()
                                                    }),
                                            };
                                            let r =
                                                egui::ComboBox::from_id_salt("settings-spelling")
                                                    .selected_text(selected)
                                                    .show_ui(ui, |ui| {
                                                        ui.selectable_value(
                                                            &mut s.spelling_language,
                                                            None,
                                                            match_l,
                                                        );
                                                        for (code, lang) in &spell_langs {
                                                            ui.selectable_value(
                                                                &mut s.spelling_language,
                                                                Some(code.clone()),
                                                                lang,
                                                            );
                                                        }
                                                    })
                                                    .response;
                                            ui.ctx().accesskit_node_builder(r.id, |n| {
                                                n.set_label(name)
                                            });
                                            reveal(&r);
                                            ui.end_row();
                                        });
                                });
                            }
                            SettingsTab::Appearance => {
                                // One grid like General and Editor (#362):
                                // Theme, then Font, then one preview of both.
                                // The pane scrolls, not the list.
                                settings_page(ui, "settings-appearance", |ui| {
                                    egui::Grid::new("settings-appearance-grid")
                                        .num_columns(2)
                                        .spacing([16.0, 10.0])
                                        .show(ui, |ui| {
                                            let name = l("settings-theme");
                                            ui.label(&name);
                                            let rows = theme_rows(&theme_list, &l);
                                            let was = match &s.color_theme {
                                                Some(id) => ThemePick::Color(id.clone()),
                                                None => ThemePick::Builtin(s.theme),
                                            };
                                            let current = rows
                                                .iter()
                                                .find(|r| r.value == was)
                                                .or_else(|| {
                                                    let b = ThemePick::Builtin(s.theme);
                                                    rows.iter().find(|r| r.value == b)
                                                })
                                                .map_or_else(String::new, |r| r.label.clone());
                                            let mut chosen = was.clone();
                                            let r = grouped_picker(
                                                ui,
                                                "settings-theme",
                                                &name,
                                                current,
                                                &rows,
                                                &mut chosen,
                                                theme_pick,
                                                None,
                                            );
                                            if chosen != was {
                                                match chosen {
                                                    ThemePick::Builtin(v) => {
                                                        s.theme = v;
                                                        s.color_theme = None;
                                                    }
                                                    ThemePick::Color(id) => {
                                                        s.color_theme = Some(id);
                                                    }
                                                }
                                            }
                                            ui.end_row();
                                            if s.color_theme.is_none()
                                                && s.theme == ThemeChoice::System
                                            {
                                                setting_detail_at(
                                                    ui,
                                                    &r,
                                                    &l("settings-theme-system-detail"),
                                                    0.0,
                                                );
                                            }
                                            ui.label("");
                                            ui.vertical(|ui| {
                                                let r = ui.button(l("settings-theme-open-folder"));
                                                let r = match &themes_dir {
                                                    Some(d) => {
                                                        r.on_hover_text(d.display().to_string())
                                                    }
                                                    None => r,
                                                };
                                                if r.clicked() {
                                                    open_themes = true;
                                                }
                                                let warning = theme::palette(ui.ctx()).warning;
                                                // Wrapped at the column, never cut
                                                // short (#479).
                                                for err in &theme_errors {
                                                    detail_text_at(ui, err, warning, 0.0);
                                                }
                                            });
                                            ui.end_row();
                                            ui.label("");
                                            let r = setting_check(
                                                ui,
                                                &mut s.tab_scroll_arrows,
                                                l("settings-tab-scroll-arrows"),
                                            );
                                            ui.end_row();
                                            let detail = l("settings-tab-scroll-arrows-detail");
                                            setting_detail(ui, &r, &detail);
                                            let name = l("settings-font");
                                            ui.label(&name);
                                            let default_name = l("settings-font-default");
                                            let current = s
                                                .editor_font
                                                .clone()
                                                .unwrap_or_else(|| default_name.clone());
                                            match &families {
                                                None => {
                                                    scan_fonts = !scanning;
                                                    ui.horizontal(|ui| {
                                                        ui.spinner();
                                                        ui.weak(l("settings-font-loading"));
                                                    });
                                                }
                                                Some(list) => {
                                                    let labels = FontPickLabels {
                                                        name,
                                                        default: default_name,
                                                        filter: l("settings-font-filter"),
                                                        none: l("settings-font-none"),
                                                        count: &|n| {
                                                            tr(
                                                                l10n,
                                                                "settings-font-count",
                                                                &[("count", (n as i64).into())],
                                                            )
                                                        },
                                                    };
                                                    font_picker(
                                                        ui,
                                                        current,
                                                        list,
                                                        &mut s.editor_font,
                                                        font_pick,
                                                        &labels,
                                                    );
                                                }
                                            }
                                            ui.end_row();
                                            let name = l("settings-font-size");
                                            ui.label(&name);
                                            ui.add(
                                                egui::DragValue::new(&mut s.font_size)
                                                    .range(
                                                        text3_app::settings::FONT_SIZE_MIN
                                                            ..=text3_app::settings::FONT_SIZE_MAX,
                                                    )
                                                    .speed(0.25)
                                                    .suffix(" pt"),
                                            )
                                            .accessible_name(name);
                                            ui.end_row();
                                            ui.label("");
                                            font_preview(ui, s.font_size);
                                            ui.end_row();
                                        });
                                });
                            }
                            SettingsTab::Toolbar => {
                                settings_page(ui, "settings-toolbar", |ui| {
                                    use crate::toolbarview::{PageEvent, PageStrings, plain_label};
                                    let defaults = toolbar_defaults();
                                    let moved_l = |command: &str, position: usize, count: usize| {
                                        tr(
                                            l10n,
                                            "settings-toolbar-moved",
                                            &[
                                                ("command", command.to_owned().into()),
                                                ("position", (position as i64).into()),
                                                ("count", (count as i64).into()),
                                            ],
                                        )
                                    };
                                    let strings = PageStrings {
                                        show: l("settings-toolbar-show"),
                                        items: l("settings-toolbar-items"),
                                        move_up: l("settings-toolbar-move-up"),
                                        move_down: l("settings-toolbar-move-down"),
                                        remove: l("settings-toolbar-remove"),
                                        add_command: l("settings-toolbar-add-command"),
                                        add_separator: l("settings-toolbar-add-separator"),
                                        reset: l("settings-toolbar-reset"),
                                        hint: l("settings-toolbar-hint"),
                                        separator: l("settings-toolbar-separator"),
                                        empty: l("settings-toolbar-empty"),
                                        moved: &moved_l,
                                    };
                                    let describe = |id: &str| match MenuAction::from_id(id) {
                                        Some(a) => (plain_label(&l(a.label_id())), Some(a)),
                                        None => (id.to_owned(), None),
                                    };
                                    let event = toolbar_page.show(
                                        ui,
                                        &mut s.toolbar_visible,
                                        &mut s.toolbar_appearance,
                                        &l,
                                        &mut s.toolbar_items,
                                        &defaults,
                                        &toolbar_knows,
                                        &describe,
                                        &strings,
                                    );
                                    if event == Some(PageEvent::AddCommand) {
                                        add_to_toolbar = true;
                                    }
                                });
                            }
                            SettingsTab::Shortcuts => {
                                use text3_app::keymap::Preset;
                                // The fields above the list keep the list's
                                // right margin, so the search field ends
                                // where the rows and Change buttons do (#450).
                                let header = egui::Frame::NONE.inner_margin(egui::Margin {
                                    right: SETTINGS_PAGE_MARGIN,
                                    ..Default::default()
                                });
                                header.show(ui, |ui| {
                                    let presets = [
                                        (Preset::Default, l("settings-keymap-default")),
                                        (Preset::NotepadPlusPlus, l("settings-keymap-notepadpp")),
                                    ];
                                    let preset_l = l("settings-keymap-preset");
                                    let row = |ui: &mut egui::Ui| {
                                        ui.label(&preset_l);
                                        for (p, name) in &presets {
                                            ui.radio_value(&mut s.keymap.preset, *p, name);
                                        }
                                    };
                                    // One row; it wraps only in a narrow main
                                    // window (#445), where it would not fit.
                                    if preset_row_width(ui, &preset_l, &presets)
                                        <= ui.available_width()
                                    {
                                        ui.horizontal(row);
                                    } else {
                                        ui.horizontal_wrapped(row);
                                    }
                                    ui.horizontal_wrapped(|ui| {
                                        // The file dialog opens after
                                        // this window is drawn (#606).
                                        if ui
                                            .button(l("settings-shortcut-import-npp"))
                                            .on_hover_text(l("settings-shortcut-import-npp-hint"))
                                            .clicked()
                                        {
                                            import_npp = true;
                                        }
                                        if let Some((text, error)) = import_note.as_ref() {
                                            let p = theme::palette(ui.ctx());
                                            let r = ui.colored_label(
                                                if *error { p.warning } else { p.text },
                                                text,
                                            );
                                            crate::structured::announce(ui, r.id);
                                        }
                                    });
                                    let search = ui
                                        .add(
                                            egui::TextEdit::singleline(filter)
                                                .hint_text(l("settings-shortcut-search"))
                                                .desired_width(f32::INFINITY),
                                        )
                                        .accessible_name(l("settings-shortcut-search"));
                                    if focus_search {
                                        search.request_focus();
                                    }
                                    if !moved.is_empty() {
                                        let r = ui.colored_label(
                                            theme::palette(ui.ctx()).warning,
                                            format!(
                                                "{} {}",
                                                l("settings-shortcut-moved"),
                                                moved.join(", ")
                                            ),
                                        );
                                        crate::structured::announce(ui, r.id);
                                    }
                                });
                                let needle = filter.to_lowercase();
                                // Grouped by menu, in menu order.
                                const GROUPS: [&str; 6] =
                                    ["file", "edit", "view", "tools", "window", "app"];
                                let groups: Vec<(&str, Vec<ShortcutRow>)> = GROUPS
                                    .into_iter()
                                    .map(|g| {
                                        let rows = MenuAction::ALL
                                            .into_iter()
                                            .filter(|a| a.command_id().split('.').next() == Some(g))
                                            .filter(|a| menu::prints() || *a != MenuAction::Print)
                                            .filter(|a| {
                                                menu::exports() || *a != MenuAction::ExportPdf
                                            })
                                            .map(|a| {
                                                let label = l(a.label_id())
                                                    .trim_end_matches('…')
                                                    .to_owned();
                                                let keys = a
                                                    .shortcut(&s.keymap)
                                                    .map(|k| ctx.format_shortcut(&k))
                                                    .unwrap_or_default();
                                                (a, label, keys)
                                            })
                                            .filter(|(_, label, keys)| {
                                                needle.is_empty()
                                                    || label.to_lowercase().contains(&needle)
                                                    || keys.to_lowercase().contains(&needle)
                                            })
                                            .collect::<Vec<_>>();
                                        (g, rows)
                                    })
                                    .filter(|(_, rows)| !rows.is_empty())
                                    .collect();
                                let change_l = l("settings-shortcut-change");
                                let reset_l = l("settings-shortcut-reset");
                                // Scrolls like the other pages, with the
                                // handle showing (#450); sideways only when
                                // the window is too narrow even for wrapped
                                // names (#363).
                                settings_page(ui, "settings-shortcuts", |ui| {
                                    // One set of column widths for every
                                    // group, so the columns line up (#363).
                                    let cols = shortcut_columns(
                                        ui,
                                        groups.iter().flat_map(|(_, rows)| {
                                            rows.iter().map(|(_, n, k)| (n.as_str(), k.as_str()))
                                        }),
                                        &change_l,
                                        &reset_l,
                                    );
                                    // The row stripes end at the content
                                    // edge with the Change buttons, not
                                    // 2 px past it (#450).
                                    let edge = ui.max_rect().left() + cols.width();
                                    ui.shrink_clip_rect(egui::Rect::everything_left_of(edge));
                                    for (g, rows) in groups {
                                        ui.add_space(6.0);
                                        ui.strong(match g {
                                            "app" => "Text³".to_owned(),
                                            other => l(&format!("menu-{other}")),
                                        });
                                        egui::Grid::new(("shortcuts", g))
                                            .num_columns(3)
                                            .striped(true)
                                            .spacing([cols.gap, 4.0])
                                            .show(ui, |ui| {
                                                for (a, label, keys) in rows {
                                                    // The command takes the
                                                    // rest of the row and wraps.
                                                    fixed_label(ui, cols.name, &label);
                                                    let waiting = *recording == Some(a);
                                                    let text = if waiting {
                                                        l("settings-shortcut-press")
                                                    } else {
                                                        keys.clone()
                                                    };
                                                    // The prompt wraps inside the
                                                    // column instead of widening it.
                                                    fixed_label(
                                                        ui,
                                                        cols.keys,
                                                        egui::RichText::new(text).monospace(),
                                                    );
                                                    // The buttons name their command for
                                                    // screen readers; while waiting for a
                                                    // chord, Change says so.
                                                    let lt = |id: &str| {
                                                        tr(
                                                            l10n,
                                                            id,
                                                            &[("command", label.clone().into())],
                                                        )
                                                    };
                                                    let change_name = if waiting {
                                                        l("settings-shortcut-press")
                                                    } else if keys.is_empty() {
                                                        lt("a11y-shortcut-change")
                                                    } else {
                                                        tr(
                                                            l10n,
                                                            "a11y-shortcut-change-current",
                                                            &[
                                                                ("command", label.clone().into()),
                                                                ("keys", keys.clone().into()),
                                                            ],
                                                        )
                                                    };
                                                    let custom = s
                                                        .keymap
                                                        .custom
                                                        .contains_key(a.command_id());
                                                    let reset = custom.then(|| {
                                                        (
                                                            reset_l.as_str(),
                                                            lt("a11y-shortcut-reset"),
                                                        )
                                                    });
                                                    let (change, reset) = shortcut_buttons(
                                                        ui,
                                                        &cols,
                                                        (&change_l, change_name),
                                                        reset,
                                                    );
                                                    if change {
                                                        *recording = Some(a);
                                                    }
                                                    if reset {
                                                        s.keymap.custom.remove(a.command_id());
                                                    }
                                                    ui.end_row();
                                                }
                                            });
                                    }
                                });
                            }
                        }
                    });
                });
                if let Some(a) = *recording {
                    // Capture the next chord; Escape cancels.
                    let pressed = ui.input(|i| {
                        i.events.iter().find_map(|e| match e {
                            egui::Event::Key {
                                key,
                                pressed: true,
                                modifiers,
                                ..
                            } => Some((*key, *modifiers)),
                            _ => None,
                        })
                    });
                    match pressed {
                        Some((egui::Key::Escape, _)) => *recording = None,
                        Some((key, m)) => {
                            if let Some(chord) = menu::chord_from_press(key, m) {
                                let clash: Vec<String> = MenuAction::ALL
                                    .into_iter()
                                    .filter(|o| {
                                        *o != a
                                            && o.shortcut(&s.keymap) == menu::chord_to_egui(&chord)
                                    })
                                    .map(|o| l(o.label_id()))
                                    .collect();
                                // The other command loses this shortcut.
                                for o in MenuAction::ALL {
                                    if o != a
                                        && o.shortcut(&s.keymap) == menu::chord_to_egui(&chord)
                                    {
                                        s.keymap.custom.insert(o.command_id().to_owned(), None);
                                    }
                                }
                                s.keymap
                                    .custom
                                    .insert(a.command_id().to_owned(), Some(chord));
                                *recording = None;
                                *moved = clash;
                            }
                        }
                        None => {}
                    }
                }
            },
        );
        if open_default_apps {
            self.open_default_apps();
        }
        if add_to_toolbar {
            self.palette.open(crate::palette::Mode::AddToToolbar);
        }
        if open_themes && let Some(dir) = themes_dir {
            self.open_settings_folder(&dir, "settings-theme-folder-failed");
        }
        if import_npp
            && let Some(path) = self.native_dialog(|d| d.add_filter("XML", &["xml"]).pick_file())
        {
            self.shortcut_import = Some(import_npp_shortcuts(
                &path,
                &mut self.settings.keymap,
                &self.l10n,
            ));
            self.shortcut_moved.clear();
            ctx.request_repaint();
        }
        if scan_fonts {
            self.font_job(|| FontMsg::Families(text3_app::fonts::monospace_families()));
        }
        if self.settings.editor_font != before.editor_font {
            self.request_editor_font();
        }
        if self.settings != before {
            self.save_settings();
        }
        // Keep the native menu's shortcuts in step; clear them while
        // recording so the menu does not swallow the key press.
        #[cfg(target_os = "macos")]
        if let Some(m) = &self.native_menu {
            if self.recording.is_some() && !was_recording {
                m.clear_shortcuts();
                text3_platform::skip_menu_search_for_plain_keys(Default::default());
            } else if (was_recording && self.recording.is_none())
                || self.settings.keymap != before.keymap
            {
                m.apply_keymap(&self.settings.keymap);
                // The menu's own keys without ⌘ or ⌃ changed (#649).
                text3_platform::skip_menu_search_for_plain_keys(Default::default());
            }
        }
        #[cfg(not(target_os = "macos"))]
        let _ = was_recording;
        self.note_floating(Floating::Settings, shown);
        if !open {
            self.settings_open = false;
            self.focus_active();
        }
    }

    /// Run a text tool on the selection (or whole document) as one edit.
    fn run_tool(&mut self, action: MenuAction) {
        use text3_tools::{Newline, json};
        let indent = self.settings.indent();
        let newline = match self.editor().line_ending() {
            LineEnding::CrLf => "\r\n",
            LineEnding::Cr => "\r",
            _ => "\n",
        };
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

    /// A file that is not UTF-8: open UTF-16 without a BOM directly (it
    /// round-trips exactly), otherwise ask, suggesting a guessed encoding.
    fn start_reopen(&mut self, path: &std::path::Path) {
        use std::io::Read;
        const GUESS_LIMIT: u64 = 16 * 1024 * 1024;
        let mut bytes = Vec::new();
        let read =
            std::fs::File::open(path).and_then(|f| f.take(GUESS_LIMIT + 1).read_to_end(&mut bytes));
        if let Err(e) = read {
            self.dialog = Some(Dialog::Error(e.to_string()));
            return;
        }
        // Larger files: guess from the start; opening still checks that
        // the whole file decodes and round-trips exactly.
        let suggested = if bytes.len() as u64 <= GUESS_LIMIT {
            text3_io::guess(&bytes)
        } else {
            text3_io::guess_head(&bytes[..64 * 1024])
        };
        if let Some(enc) = suggested.filter(|e| text3_io::is_confident(*e))
            && self.reopen_as(path, enc).is_ok()
        {
            let msg = self.t("encoding-detected", &[("encoding", enc.name().into())]);
            self.status = Some((msg, false));
            self.focus_active();
            return;
        }
        let choices = encoding_choices(true);
        // Windows-1252, the most common legacy case, unless guessed.
        let default = choices
            .iter()
            .position(|e| *e == TextEncoding::Legacy(text3_io::LEGACY[0]))
            .unwrap_or(0);
        let selected = suggested
            .and_then(|s| choices.iter().position(|e| *e == s))
            .unwrap_or(default);
        bytes.truncate(64 * 1024);
        self.encoding_pick = Some(EncodingPick::Reopen {
            path: path.to_owned(),
            head: bytes,
            selected,
            error: None,
            suggested,
        });
    }

    fn encoding_label(&self, e: TextEncoding) -> String {
        match e {
            TextEncoding::Legacy(enc) => {
                let id = format!("enc-{}", enc.name().to_ascii_lowercase());
                format!("{} ({})", self.t(&id, &[]), enc.name())
            }
            other => other.name().to_owned(),
        }
    }

    fn encoding_window(&mut self, ctx: &egui::Context) {
        let Some(pick) = &self.encoding_pick else {
            return;
        };
        let reopen = matches!(pick, EncodingPick::Reopen { .. });
        let choices = encoding_choices(reopen);
        let labels: Vec<String> = choices.iter().map(|e| self.encoding_label(*e)).collect();
        let title = if reopen {
            self.t("encoding-reopen-title", &[])
        } else {
            self.t("encoding-save-title", &[])
        };
        let (ok_label, cancel_label) = (
            self.t(if reopen { "button-open" } else { "button-save" }, &[]),
            self.t("button-cancel", &[]),
        );
        let p = theme::palette(ctx);
        let mut open = true;
        let mut confirm = false;
        let mut cancel = false;
        let Some(pick) = &self.encoding_pick else {
            return;
        };
        let preview = match pick {
            EncodingPick::Reopen { head, selected, .. } => {
                let enc = choices
                    .get(*selected)
                    .copied()
                    .unwrap_or(TextEncoding::Utf8);
                let text = match enc {
                    TextEncoding::Legacy(e) => e.decode_without_bom_handling(head).0.into_owned(),
                    TextEncoding::Utf16Le | TextEncoding::Utf16Be => {
                        let le = enc == TextEncoding::Utf16Le;
                        let units: Vec<u16> = head
                            .as_chunks::<2>()
                            .0
                            .iter()
                            .map(|c| {
                                if le {
                                    u16::from_le_bytes(*c)
                                } else {
                                    u16::from_be_bytes(*c)
                                }
                            })
                            .collect();
                        String::from_utf16_lossy(&units)
                    }
                    _ => String::from_utf8_lossy(head).into_owned(),
                };
                Some(text.chars().take(1200).collect::<String>())
            }
            EncodingPick::Save { .. } => None,
        };
        // Return confirms only a preview without undecodable bytes (#192);
        // otherwise Cancel is the default.
        let clean = preview.as_ref().is_none_or(|t| !t.contains('\u{FFFD}'));
        let first_key = egui::Id::unique("text3-encoding-shown");
        let first = ctx.data(|d| d.get_temp::<bool>(first_key)).is_none();
        ctx.data_mut(|d| d.insert_temp(first_key, true));
        let suggestion = match pick {
            EncodingPick::Reopen {
                suggested: Some(e), ..
            } => Some(self.t(
                "encoding-suggested",
                &[("encoding", self.encoding_label(*e).into())],
            )),
            _ => None,
        };
        let close_l = self.t("window-close", &[]);
        let (selected, error) = match &mut self.encoding_pick {
            Some(
                EncodingPick::Reopen {
                    selected, error, ..
                }
                | EncodingPick::Save { selected, error },
            ) => (selected, error),
            None => return,
        };
        let (_, shown) = crate::floating::window(
            ctx,
            "text3-encoding",
            &title,
            crate::floating::ENCODING,
            &mut open,
            &close_l,
            true,
            |ui| {
                if let Some(s) = &suggestion {
                    ui.colored_label(p.muted, s);
                    ui.add_space(4.0);
                }
                // Arrow keys move through the encodings (the list is
                // closed; an open list handles them itself).
                if !egui::Popup::is_any_open(ui.ctx()) {
                    let step = ui.input_mut(|i| {
                        use egui::{Key, Modifiers as M};
                        if i.consume_key(M::NONE, Key::ArrowDown) {
                            1
                        } else if i.consume_key(M::NONE, Key::ArrowUp) {
                            -1
                        } else {
                            0
                        }
                    });
                    if step != 0 && !labels.is_empty() {
                        *selected = (*selected as isize + step).clamp(0, labels.len() as isize - 1)
                            as usize;
                        *error = None;
                    }
                }
                egui::ComboBox::from_id_salt("encoding-choice")
                    .width(360.0)
                    .selected_text(labels.get(*selected).cloned().unwrap_or_default())
                    .show_ui(ui, |ui| {
                        for (i, l) in labels.iter().enumerate() {
                            if ui.selectable_value(selected, i, l).changed() {
                                *error = None;
                            }
                        }
                    });
                if let Some(text) = &preview {
                    ui.add_space(6.0);
                    egui::Frame::NONE
                        .fill(p.canvas)
                        .stroke(egui::Stroke::new(1.0, p.border))
                        .inner_margin(egui::Margin::same(8))
                        .show(ui, |ui| {
                            egui::ScrollArea::vertical()
                                .max_height(220.0)
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.label(egui::RichText::new(text).monospace());
                                });
                        });
                }
                if let Some(err) = error.as_ref() {
                    ui.colored_label(p.error, err);
                }
                ui.add_space(6.0);
                use crate::dialogbuttons::{Button, Role};
                let buttons = [
                    Button {
                        label: ok_label.clone(),
                        role: Role::Primary,
                    },
                    Button {
                        label: cancel_label.clone(),
                        role: Role::Cancel,
                    },
                ];
                let default = if clean { 0 } else { 1 };
                match crate::dialogbuttons::row(ui, p, &buttons, default, first) {
                    Some(0) => confirm = true,
                    Some(_) => cancel = true,
                    None => {}
                }
            },
        );
        self.note_floating(Floating::Encoding, shown);
        if !open || cancel || confirm {
            ctx.data_mut(|d| d.remove::<bool>(first_key));
        }
        if !open || cancel {
            // Escape and × are Cancel: the encoding is never applied.
            self.encoding_pick = None;
            self.focus_active();
            return;
        }
        if !confirm {
            return;
        }
        let Some(pick) = self.encoding_pick.take() else {
            return;
        };
        match pick {
            EncodingPick::Reopen {
                path,
                head,
                selected,
                suggested,
                ..
            } => {
                let enc = choices.get(selected).copied().unwrap_or(TextEncoding::Utf8);
                match self.reopen_as(&path, enc) {
                    Ok(_) => self.focus_active(),
                    Err(LoadError::Decode { source, .. }) => {
                        let msg = self.t(
                            "encoding-not-exact",
                            &[("reason", source.to_string().into())],
                        );
                        self.encoding_pick = Some(EncodingPick::Reopen {
                            path,
                            head,
                            selected,
                            error: Some(msg),
                            suggested,
                        });
                    }
                    Err(e) => {
                        self.dialog =
                            Some(Dialog::Error(describe_load_error(&self.l10n, &path, &e)))
                    }
                }
            }
            EncodingPick::Save { selected, .. } => {
                let enc = choices.get(selected).copied().unwrap_or(TextEncoding::Utf8);
                match self.editor_mut().save_with_encoding(enc) {
                    SaveOutcome::Failed(text3_io::SaveError::Unencodable { source, .. }) => {
                        let msg = self.t(
                            "encoding-unencodable",
                            &[
                                ("character", source.character.to_string().into()),
                                ("encoding", source.encoding.into()),
                            ],
                        );
                        // Show where the problem is.
                        self.editor_mut().select(source.index..source.index + 1);
                        self.encoding_pick = Some(EncodingPick::Save {
                            selected,
                            error: Some(msg),
                        });
                    }
                    outcome => {
                        self.handle_save(outcome);
                    }
                }
            }
        }
    }

    /// Ask GitHub for the latest release in the background. `manual`
    /// checks report every outcome; automatic ones only a new version.
    fn start_update_check(&mut self, ctx: &egui::Context, manual: bool) {
        if self.update.is_some() {
            return;
        }
        let channel = self.check_channel();
        let build = self.build;
        let (tx, rx) = std::sync::mpsc::channel();
        let ctx = ctx.clone();
        let spawned = std::thread::Builder::new()
            .name("text3-update".into())
            .spawn(move || {
                let _ = tx.send(text3_app::update::check(
                    env!("CARGO_PKG_VERSION"),
                    channel,
                    build,
                ));
                ctx.request_repaint();
            });
        if spawned.is_ok() {
            self.update = Some((rx, manual));
            if manual {
                self.status = Some((self.t("update-checking", &[]), false));
            }
        }
    }

    /// The channel a check asks about: the chosen one, or for a manual
    /// check with automatic checks off, the one this build came from.
    fn check_channel(&self) -> UpdateChannel {
        match self.settings.update_channel {
            UpdateChannel::Off => self.default_channel(),
            c => c,
        }
    }

    /// The channel turning update checks on picks: nightly builds keep to
    /// nightlies, so they are never offered an older stable release.
    fn default_channel(&self) -> UpdateChannel {
        if self.build.is_some_and(|b| b.nightly) {
            UpdateChannel::Nightly
        } else {
            UpdateChannel::Stable
        }
    }

    fn poll_update(&mut self) {
        let Some((rx, manual)) = &self.update else {
            return;
        };
        let Ok(result) = rx.try_recv() else { return };
        let manual = *manual;
        self.update = None;
        self.update_found(result, manual);
    }

    /// Report a finished check. Asked for: a dialog for a newer build and
    /// a status message otherwise. Automatic: only a newer build, as a
    /// status-bar notice instead of a dialog (#295).
    fn update_found(&mut self, result: Result<UpdateStatus, UpdateError>, manual: bool) {
        let found = match &result {
            Ok(UpdateStatus::Available(r)) => Some(FoundUpdate::Release(
                format!(
                    "{}.{}.{}",
                    r.version.major, r.version.minor, r.version.patch
                ),
                r.page.clone(),
            )),
            Ok(UpdateStatus::NightlyAvailable(n)) => {
                Some(FoundUpdate::Nightly(n.date(), n.page.clone()))
            }
            _ => None,
        };
        if let Some(found) = found {
            if manual {
                self.update_notice = None;
                self.dialog = Some(Dialog::Update(found));
            } else {
                self.update_notice = Some(found);
            }
            return;
        }
        match result {
            Ok(UpdateStatus::UpToDate) if manual => {
                let msg = self.t(
                    "update-up-to-date",
                    &[("version", env!("CARGO_PKG_VERSION").into())],
                );
                self.status = Some((msg, false));
            }
            Ok(UpdateStatus::NoReleases) if manual => {
                self.status = Some((self.t("update-no-releases", &[]), false));
            }
            Err(e) if manual => {
                let reason = match e {
                    UpdateError::Network(m) => m,
                    UpdateError::Invalid => self.t("update-invalid", &[]),
                };
                self.status = Some((self.t("update-failed", &[("reason", reason.into())]), true));
            }
            _ => {}
        }
    }

    /// Run the daily automatic check if the user enabled it.
    pub fn auto_update_check(&mut self, ctx: &egui::Context) {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        if !text3_app::STORE
            && self.settings.update_channel != UpdateChannel::Off
            && now.saturating_sub(self.settings.last_update_check) >= 24 * 3600
        {
            self.settings.last_update_check = now;
            self.save_settings();
            self.start_update_check(ctx, false);
        }
    }

    /// Copy the just-saved file into local history on a background
    /// thread, after the bytes the save replaced: the first save of a file
    /// keeps the version it had when opened, later saves add one version
    /// each. Each thread waits for the previous one, so versions are
    /// stored in save order.
    fn record_history(&mut self) {
        // Always taken, so the bytes are not kept in memory.
        let saved = self.editor_mut().take_saved_bytes();
        let (Some(store), true, Some(saved)) =
            (self.history.clone(), self.settings.local_history, saved)
        else {
            return;
        };
        let Some(path) = self.editor().file().map(|f| f.path.clone()) else {
            return;
        };
        // Taken now: if history is cleared before the copy runs, it is
        // dropped instead of landing after the clear.
        let generation = store.generation();
        self.history_name = Some(self.display_name());
        let previous = self.history_job.take();
        // Without a thread it is written here, after the earlier ones.
        self.history_job = history_thread("text3-history", move || {
            if let Some(previous) = previous {
                let _ = previous.join();
            }
            if let Err(e) = store.record_save(
                generation,
                &path,
                saved.before.as_deref(),
                saved.after.as_deref(),
                text3_io::history::Retention::default(),
            ) {
                eprintln!("text3: local history not recorded: {e}");
            }
        });
    }

    /// Wait until `deadline` for the local-history threads (queued
    /// records and a clear) and return whether they finished. A thread
    /// still running then is cut off when the process ends: versions are
    /// written atomically, so a record is missing at worst, never
    /// half-written.
    fn wait_for_history(&mut self, deadline: std::time::Instant) -> bool {
        let running = |s: &Self| {
            s.history_job.as_ref().is_some_and(|j| !j.is_finished())
                || s.purge_job.as_ref().is_some_and(|j| !j.is_finished())
        };
        while running(self) {
            if std::time::Instant::now() >= deadline {
                return false;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        if let Some(job) = self.history_job.take() {
            let _ = job.join();
        }
        true
    }

    /// Clear all local history. The UI thread only marks it cleared (so
    /// records still queued are dropped and the list is empty at once);
    /// the files are deleted in the background, which may wait for a
    /// record being written.
    fn purge_history(&mut self) {
        let Some(store) = self.history.clone() else {
            return;
        };
        self.history_open = false;
        store.begin_purge();
        let ctx = self.ctx.clone();
        let previous = self.purge_job.take();
        let worker = store.clone();
        let job = std::thread::Builder::new()
            .name("text3-history-purge".into())
            .spawn(move || {
                // An earlier clear's error is not dropped: it is shown.
                let earlier = previous.map_or(Ok(()), |p| {
                    p.join()
                        .unwrap_or_else(|_| Err(std::io::ErrorKind::Other.into()))
                });
                let result = worker.finish_purge();
                ctx.request_repaint();
                earlier.and(result)
            });
        match job {
            Ok(job) => self.purge_job = Some(job),
            // No thread: delete here rather than leave it pending.
            Err(_) => self.purge_done(store.finish_purge()),
        }
    }

    fn poll_purge(&mut self) {
        if self.purge_job.as_ref().is_some_and(|j| j.is_finished())
            && let Some(job) = self.purge_job.take()
        {
            let result = job
                .join()
                .unwrap_or_else(|_| Err(std::io::ErrorKind::Other.into()));
            self.purge_done(result);
        }
    }

    fn purge_done(&mut self, result: std::io::Result<()>) {
        self.status = Some(match result {
            Ok(()) => (self.t("history-purged", &[]), false),
            Err(e) => (e.to_string(), true),
        });
    }

    fn history_window(&mut self, ctx: &egui::Context) {
        if !self.history_open {
            return;
        }
        let Some(path) = self.editor().file().map(|f| f.path.clone()) else {
            self.history_open = false;
            return;
        };
        let versions = self
            .history
            .as_ref()
            .and_then(|h| h.list(&path).ok())
            .unwrap_or_default();
        let now = std::time::SystemTime::now();
        let ago = |t: std::time::SystemTime| -> String {
            let s = now.duration_since(t).map_or(0, |d| d.as_secs()) as i64;
            let (id, n) = match s {
                s if s < 60 => ("history-just-now", 0),
                s if s < 3600 => ("history-minutes-ago", s / 60),
                s if s < 86_400 => ("history-hours-ago", s / 3600),
                s => ("history-days-ago", s / 86_400),
            };
            self.t(id, &[("count", n.into())])
        };
        let rows: Vec<(String, u64, usize)> = versions
            .iter()
            .enumerate()
            .map(|(i, v)| (ago(v.saved), v.size, i))
            .collect();
        let title = self.t("history-title", &[("name", self.display_name().into())]);
        let (open_l, restore_l, empty_l) = (
            self.t("history-open", &[]),
            self.t("history-restore", &[]),
            self.t("history-empty", &[]),
        );
        let mut open = true;
        let mut action: Option<(usize, bool)> = None;
        let close_l = self.t("window-close", &[]);
        let (_, shown) = crate::floating::window(
            ctx,
            "text3-history",
            &title,
            crate::floating::INSPECTOR,
            &mut open,
            &close_l,
            true,
            |ui| {
                if rows.is_empty() {
                    ui.weak(empty_l);
                }
                egui::ScrollArea::vertical()
                    .max_height(320.0)
                    .show(ui, |ui| {
                        egui::Grid::new("history-grid")
                            .num_columns(3)
                            .striped(true)
                            .show(ui, |ui| {
                                for (when, size, i) in &rows {
                                    ui.label(when);
                                    ui.weak(format!("{size} B"));
                                    ui.horizontal(|ui| {
                                        if ui.small_button(&open_l).clicked() {
                                            action = Some((*i, false));
                                        }
                                        if ui.small_button(&restore_l).clicked() {
                                            action = Some((*i, true));
                                        }
                                    });
                                    ui.end_row();
                                }
                            });
                    });
            },
        );
        self.note_floating(Floating::History, shown);
        if !open {
            self.history_open = false;
            self.focus_active();
        }
        let Some((i, restore)) = action else { return };
        let Some(bytes) = versions.get(i).and_then(|v| v.read().ok()) else {
            return;
        };
        let enc = self.editor().encoding();
        let text =
            text3_io::decode_as(&bytes, enc).or_else(|_| text3_io::decode(&bytes).map(|(t, _)| t));
        let Ok(text) = text else {
            self.status = Some((self.t("history-unreadable", &[]), true));
            return;
        };
        if restore {
            // One undoable edit; the user decides whether to save.
            let len = self.editor().document().len_chars();
            self.editor_mut().replace_range(0..len, &text);
            self.editor_mut().select(0..0);
        } else {
            self.ws.new_tab();
            self.editor_mut().execute(Command::Insert(text));
            self.editor_mut().select(0..0);
        }
        self.history_open = false;
        self.focus_active();
    }

    /// Go to Line and Go to Heading, shown in the palette popup.
    fn goto_palette(&mut self, ctx: &egui::Context) {
        use crate::palette::Mode;
        let target = match self.palette.mode {
            Mode::GoToLine => {
                let lines = match self.active_log() {
                    Some(log) => log.line_count() as i64,
                    None => self.editor().document().rope().len_lines() as i64,
                };
                let hint = self.t("goto-line-hint", &[]);
                let note = self.t("goto-line-note", &[("count", lines.into())]);
                match self.palette.show_input(ctx, &hint, &note) {
                    Some(text) => match text3_app::editor::parse_line_target(&text) {
                        Some(t) => Some(t),
                        None => {
                            self.status = Some((self.t("goto-line-invalid", &[]), true));
                            None
                        }
                    },
                    None => None,
                }
            }
            Mode::Headings => {
                let outline = self.outline(false);
                let entries: Vec<Entry<usize>> = outline
                    .into_iter()
                    .map(|(level, title, line)| Entry {
                        action: line.saturating_sub(1),
                        label: format!(
                            "{}{title}",
                            "    ".repeat(usize::from(level.saturating_sub(1)))
                        ),
                        shortcut: format!("{line}"),
                        enabled: true,
                    })
                    .collect();
                let hint = self.t(
                    if entries.is_empty() {
                        "goto-heading-none"
                    } else {
                        "goto-heading-hint"
                    },
                    &[],
                );
                self.palette
                    .show(ctx, &entries, &hint)
                    .map(|line| (line, 0))
            }
            Mode::Recent => {
                let paths = self.recent.existing();
                let entries: Vec<Entry<usize>> = paths
                    .iter()
                    .enumerate()
                    .map(|(i, p)| Entry {
                        action: i,
                        label: p
                            .file_name()
                            .map(|n| n.to_string_lossy().into_owned())
                            .unwrap_or_default(),
                        shortcut: p.parent().map(short_dir).unwrap_or_default(),
                        enabled: true,
                    })
                    .collect();
                let hint = self.t(
                    if entries.is_empty() {
                        "recent-none"
                    } else {
                        "recent-hint"
                    },
                    &[],
                );
                if let Some(i) = self.palette.show(ctx, &entries, &hint)
                    && let Some(p) = paths.get(i)
                {
                    let p = p.clone();
                    self.open(&p);
                }
                None
            }
            Mode::MacroTimes => {
                let hint = self.t("macro-times-hint", &[]);
                let note = self.t(
                    "macro-times-note",
                    &[("max", (MACRO_TIMES_MAX as i64).into())],
                );
                if let Some(text) = self.palette.show_input(ctx, &hint, &note) {
                    match text.trim().parse::<usize>() {
                        Ok(n) if (1..=MACRO_TIMES_MAX).contains(&n) => {
                            let cmds = self.macro_cmds.clone();
                            self.editor_mut().play_times(&cmds, n);
                            let id = self.ws.active().id;
                            self.active_view(id).reveal();
                        }
                        _ => {
                            self.status = Some((
                                self.t(
                                    "macro-times-invalid",
                                    &[("max", (MACRO_TIMES_MAX as i64).into())],
                                ),
                                true,
                            ))
                        }
                    }
                }
                None
            }
            Mode::Bookmarks => {
                let tab = self.ws.active_mut();
                let lines = tab.marks.lines(tab.editor.document());
                let rope = self.editor().document().rope();
                let entries: Vec<Entry<usize>> = lines
                    .iter()
                    .map(|&l| {
                        let text: String = rope
                            .line(l)
                            .chars()
                            .take(60)
                            .collect::<String>()
                            .trim_end()
                            .to_owned();
                        Entry {
                            action: l,
                            label: format!(
                                "{}  {text}",
                                self.t("bookmark-line", &[("line", (l as i64 + 1).into())])
                            ),
                            shortcut: String::new(),
                            enabled: true,
                        }
                    })
                    .collect();
                let hint = self.t(
                    if entries.is_empty() {
                        "bookmark-none"
                    } else {
                        "bookmark-hint"
                    },
                    &[],
                );
                if let Some(l) = self.palette.show(ctx, &entries, &hint) {
                    self.palette.open = false;
                    self.go_to_bookmark(l);
                }
                None
            }
            Mode::InsertAtCursors => {
                let hint = self.t("insert-at-cursors-hint", &[]);
                let n = self.editor().selections().len();
                let input = self.palette.query().to_owned();
                let note = self.insert_at_cursors_note(&input, n);
                if let Some(text) = self.palette.show_input(ctx, &hint, &note) {
                    match text3_tools::sequence::expand(&text, n) {
                        Ok(values) => {
                            self.editor_mut().insert_at_cursors(&values);
                            let id = self.ws.active().id;
                            self.active_view(id).reveal();
                        }
                        Err(_) => {
                            let msg =
                                format!("{note} {}", self.t("insert-at-cursors-nothing", &[]));
                            self.status = Some((msg, true));
                        }
                    }
                }
                None
            }
            Mode::MacroSave => {
                let hint = self.t("macro-save-hint", &[]);
                let note = self.t("macro-save-note", &[]);
                if let Some(name) = self.palette.show_input(ctx, &hint, &note) {
                    self.save_macro(&name);
                }
                None
            }
            Mode::CompareWith => {
                // The other document tabs, in tab order; the folder tells
                // equal names apart.
                let active = self.ws.active().id;
                let others: Vec<(TabId, String, String)> = self
                    .ws
                    .tabs()
                    .iter()
                    .filter(|t| t.id != active && !t.viewer)
                    .map(|t| {
                        let dir = t
                            .editor
                            .file()
                            .and_then(|f| f.path.parent().map(|d| d.display().to_string()))
                            .unwrap_or_default();
                        (t.id, self.name_of(&t.editor), dir)
                    })
                    .collect();
                let entries: Vec<Entry<TabId>> = others
                    .iter()
                    .map(|(id, name, dir)| Entry {
                        action: *id,
                        label: name.clone(),
                        shortcut: dir.clone(),
                        enabled: true,
                    })
                    .collect();
                let hint = self.t(
                    "compare-pick-placeholder",
                    &[("name", self.display_name().into())],
                );
                if let Some(id) = self.palette.show(ctx, &entries, &hint) {
                    self.palette.open = false;
                    self.start_compare(Side::Tab(id));
                }
                None
            }
            Mode::MacroPlaySaved | Mode::MacroDeleteSaved => {
                let names: Vec<String> = self
                    .saved_macros
                    .sorted()
                    .into_iter()
                    .map(|m| m.name.clone())
                    .collect();
                let entries: Vec<Entry<usize>> = names
                    .iter()
                    .enumerate()
                    .map(|(i, name)| Entry {
                        action: i,
                        label: name.clone(),
                        shortcut: String::new(),
                        enabled: true,
                    })
                    .collect();
                let hint = self.t(
                    if entries.is_empty() {
                        "macro-saved-none"
                    } else {
                        "macro-saved-hint"
                    },
                    &[],
                );
                let delete = self.palette.mode == Mode::MacroDeleteSaved;
                if let Some(i) = self.palette.show(ctx, &entries, &hint)
                    && let Some(name) = names.get(i)
                {
                    if delete {
                        self.delete_saved_macro(name);
                    } else {
                        self.play_saved_macro(name);
                    }
                }
                None
            }
            Mode::Anything => {
                self.goto_anything(ctx);
                None
            }
            Mode::Language => {
                self.language_palette(ctx);
                None
            }
            Mode::AddToToolbar => {
                self.toolbar_add_palette(ctx);
                None
            }
            Mode::Commands => None,
        };
        let log_id = self.ws.active().id;
        if let (Some((line, _)), Some(log)) = (target, self.logs.get_mut(&log_id))
            && self.palette.mode == Mode::GoToLine
        {
            log.jump = Some(line);
        } else if let Some((line, col)) = target {
            if self.palette.mode == Mode::GoToLine {
                // The column as the status bar counts it (#624).
                self.go_to_line_column(line, col);
            } else {
                self.editor_mut().go_to(line, col);
            }
            let id = self.ws.active().id;
            self.active_view(id).reveal();
        }
        if !self.palette.open {
            self.focus_active();
        }
    }

    /// Save the recorded macro as `name`, replacing one with that name.
    /// The file is re-read first so macros saved by another window are
    /// kept.
    fn save_macro(&mut self, name: &str) {
        let mut store = match &self.settings_dir {
            Some(dir) => MacroStore::load(dir),
            None => self.saved_macros.clone(),
        };
        let msg = match store.insert(name, &self.macro_cmds) {
            Ok(name) => match self.write_macros(store) {
                Ok(()) => Ok(self.t("macro-saved", &[("name", name.into())])),
                Err(e) => Err(e),
            },
            Err(MacroError::Empty) => Err(self.t("macro-save-empty", &[])),
            Err(MacroError::InvalidName) => Err(self.t(
                "macro-name-invalid",
                &[("max", (text3_app::macros::NAME_MAX as i64).into())],
            )),
            Err(MacroError::TooLarge) => Err(self.t("macro-save-too-large", &[])),
            Err(MacroError::Full) => Err(self.t(
                "macro-save-full",
                &[("max", (text3_app::macros::MAX_MACROS as i64).into())],
            )),
        };
        self.status = Some(match msg {
            Ok(m) => (m, false),
            Err(m) => (m, true),
        });
    }

    /// Store `store` as the saved macros and write it to the config folder;
    /// the localized error message on failure.
    fn write_macros(&mut self, store: MacroStore) -> Result<(), String> {
        if let Some(dir) = &self.settings_dir
            && let Err(e) = store.save(dir)
        {
            return Err(self.t("macro-save-failed", &[("error", e.to_string().into())]));
        }
        self.saved_macros = store;
        Ok(())
    }

    /// Play a saved macro at the cursor as one undo step. It also becomes
    /// the macro Play Macro repeats.
    fn play_saved_macro(&mut self, name: &str) {
        let Some(m) = self.saved_macros.get(name) else {
            return;
        };
        let cmds = m.steps.clone();
        self.editor_mut().play(&cmds);
        self.macro_cmds = cmds;
        let id = self.ws.active().id;
        self.active_view(id).reveal();
    }

    fn delete_saved_macro(&mut self, name: &str) {
        let mut store = match &self.settings_dir {
            Some(dir) => MacroStore::load(dir),
            None => self.saved_macros.clone(),
        };
        store.remove(name);
        self.status = Some(match self.write_macros(store) {
            Ok(()) => (self.t("macro-deleted", &[("name", name.into())]), false),
            Err(m) => (m, true),
        });
    }

    /// Start a background job whose result arrives as a [`FontMsg`].
    fn font_job(&mut self, job: impl FnOnce() -> FontMsg + Send + 'static) {
        let (tx, rx) = std::sync::mpsc::channel();
        let ctx = self.ctx.clone();
        let _ = std::thread::Builder::new()
            .name("text3-fonts".into())
            .spawn(move || {
                let _ = tx.send(job());
                ctx.request_repaint();
            });
        self.font_rx = Some(rx);
    }

    /// At startup: load the saved editor font in the background.
    pub fn start_editor_font(&mut self, ctx: &egui::Context) {
        self.ctx = ctx.clone();
        // Before the first frame: the files are only mapped (#185).
        let locale = self.l10n.locale();
        let cjk = text3_app::fonts::cjk_face(&locale);
        let cjk_more = cjk_more(&locale, cjk.as_ref());
        self.ui_fonts = UiFonts {
            ui: text3_app::fonts::ui_face(),
            cjk,
            cjk_more,
        };
        apply_editor_font(ctx, None, &self.ui_fonts);
        if self.settings.editor_font.is_some() {
            self.request_editor_font();
        }
    }

    /// Load (or reset) the editor font from the settings.
    fn request_editor_font(&mut self) {
        self.font_wanted = self.settings.editor_font.clone();
        match self.settings.editor_font.clone() {
            Some(family) => self.font_job(move || {
                let face = text3_app::fonts::load_family(&family);
                FontMsg::Loaded(family, face)
            }),
            None => apply_editor_font(&self.ctx, None, &self.ui_fonts),
        }
    }

    fn poll_fonts(&mut self, ctx: &egui::Context) {
        let Some(rx) = &self.font_rx else { return };
        let Ok(msg) = rx.try_recv() else { return };
        self.font_rx = None;
        match msg {
            FontMsg::Families(f) => self.font_families = Some(f),
            FontMsg::Loaded(family, face) => {
                if self.font_wanted.as_deref() != Some(family.as_str()) {
                    return;
                }
                if face.is_none() {
                    let msg = self.t("settings-font-missing", &[("font", family.into())]);
                    self.status = Some((msg, true));
                }
                apply_editor_font(ctx, face, &self.ui_fonts);
            }
        }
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
                if !was {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(true));
                }
                self.status = Some((self.t("focus-mode-on", &[]), false));
            }
            Some(was) => {
                if !was {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
                }
                self.status = Some((self.t("focus-mode-off", &[]), false));
            }
        }
        self.focus_active();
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
            || self.words_list_open(ctx);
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

    /// The status message as a chip at the bottom centre for three seconds,
    /// while the status bar is hidden; announced politely.
    fn status_chip(&mut self, ctx: &egui::Context) {
        let now = ctx.input(|i| i.time);
        let Some((msg, is_error)) = self.status.clone() else {
            self.status_chip = None;
            return;
        };
        let since = match &self.status_chip {
            Some((m, t)) if *m == msg => *t,
            _ => {
                self.status_chip = Some((msg.clone(), now));
                now
            }
        };
        if now - since > 3.0 {
            return;
        }
        ctx.request_repaint_after(std::time::Duration::from_secs_f64(3.0 - (now - since)));
        let p = theme::palette(ctx);
        egui::Area::new(egui::Id::unique("text3-status-chip"))
            .anchor(egui::Align2::CENTER_BOTTOM, egui::vec2(0.0, -24.0))
            .interactable(false)
            .show(ctx, |ui| {
                egui::Frame::NONE
                    .fill(p.surface)
                    .stroke(egui::Stroke::new(1.0, p.border))
                    .corner_radius(12.0)
                    .inner_margin(egui::Margin::symmetric(12, 6))
                    .show(ui, |ui| {
                        let r = ui.colored_label(if is_error { p.error } else { p.text }, &msg);
                        crate::structured::announce(ui, r.id);
                    });
            });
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

    /// Markdown headings (level, title, 1-based line) of the active tab,
    /// parsed once per revision. They come from the preview's model when
    /// the tab has one. With `stale_ok`, a document of
    /// [`BACKGROUND_FROM`](crate::mdparse::BACKGROUND_FROM) bytes or more
    /// keeps its last headings while its new text is parsed off the UI
    /// thread (#435): the model's, or without one only the headings, so
    /// no blocks are kept for a document nobody previews.
    fn outline(&mut self, stale_ok: bool) -> Vec<(u8, String, usize)> {
        let id = self.ws.active().id;
        let mut key = (id, self.editor().document().revision());
        let len = self.editor().document().rope().len_bytes();
        let model = (len <= preview::MAX_PREVIEW_BYTES && self.md_cache.contains_key(&id))
            .then(|| self.md_model(id, stale_ok, false))
            .flatten();
        if let Some((rev, blocks, _)) = model {
            key.1 = rev;
            if self.headings.as_ref().map(|(k, _)| *k) != Some(key) {
                self.headings = Some((key, text3_markdown::outline(&blocks)));
            }
        } else if self.headings.as_ref().map(|(k, _)| *k) != Some(key)
            && !(stale_ok && len >= crate::mdparse::BACKGROUND_FROM && self.outline_later(key))
        {
            let text = self.editor().document().text();
            let outline = text3_markdown::outline(&text3_markdown::parse(&text));
            self.headings = Some((key, outline));
        }
        self.headings
            .as_ref()
            .map(|(_, o)| o.clone())
            .unwrap_or_default()
    }

    /// The Markdown outline side panel (View › Outline).
    /// Keep the project folder in the settings (sidebar, Find in Folder and
    /// Go to Anything share it); saved when it changes.
    fn sync_project_folder(&mut self) {
        if self.folder.root.is_some() && self.folder.root != self.settings.project_folder {
            self.settings.project_folder = self.folder.root.clone();
            self.save_settings();
        }
    }

    fn set_sidebar_open(&mut self, open: bool) {
        if self.settings.sidebar_open != open {
            self.settings.sidebar_open = open;
            self.save_settings();
        }
        if open {
            self.sidebar.focus = true;
        } else {
            self.focus_active();
        }
    }

    /// File › Open Folder…: choose the project folder and show it.
    fn open_folder(&mut self) {
        if let Some(dir) = self.choose_folder(None, "") {
            self.folder.root = Some(dir);
            self.sync_project_folder();
            self.set_sidebar_open(true);
        }
    }

    /// The folder sidebar at the far left (roadmap: folder sidebar); nothing
    /// is listed while it is hidden.
    fn sidebar_panel(&mut self, ui: &mut egui::Ui) {
        self.sync_project_folder();
        if !self.settings.sidebar_open {
            return;
        }
        let root = self.folder.root.clone().filter(|r| r.is_dir());
        self.sidebar.tree.set_root(root.clone());
        let no_access = root
            .as_ref()
            .filter(|r| (self.folder_access.denied)(r))
            .map(|r| {
                self.t(
                    "goto-anything-no-access",
                    &[("folder", folder_name(r).into())],
                )
            });
        let folder = root.as_ref().map(|r| folder_name(r)).unwrap_or_default();
        let l10n = &self.l10n;
        let more = move |n: usize| tr(l10n, "sidebar-more", &[("count", (n as i64).into())]);
        let failed = move |e: &str| tr(l10n, "sidebar-failed", &[("reason", e.to_owned().into())]);
        let labels = crate::sidebar::Labels {
            name: if root.is_some() {
                self.t("sidebar-name", &[("folder", folder.into())])
            } else {
                self.t("sidebar-name-empty", &[])
            },
            open_folder: self.t("file-open-folder", &[]),
            refresh: self.t("sidebar-refresh", &[]),
            close: self.t("sidebar-close", &[]),
            empty_title: self.t("sidebar-empty-title", &[]),
            empty_body: self.t("sidebar-empty-body", &[]),
            loading: self.t("sidebar-loading", &[]),
            more: &more,
            failed: &failed,
            open: self.t("sidebar-open", &[]),
            open_other_pane: self.t("sidebar-open-other-pane", &[]),
            copy_path: self.t("file-copy-path", &[]),
            reveal: self.t(crate::menu::REVEAL_LABEL, &[]),
            no_access,
        };
        let active = self.editor().file().map(|f| f.path.clone());
        let p = theme::palette(ui.ctx());
        let mut event = None;
        let focus = &mut self.focus;
        let sidebar = &mut self.sidebar;
        let r = egui::Panel::left("folder-sidebar")
            .resizable(true)
            .default_size(240.0)
            .frame(egui::Frame::NONE.fill(p.surface))
            .show(ui, |ui| {
                focus.edge(ui, Region::Sidebar, Edge::Head);
                event = sidebar.show(ui, &labels, active.as_deref());
                focus.edge(ui, Region::Sidebar, Edge::Tail);
            });
        self.focus.now.layout.sidebar = true;
        self.focus
            .now
            .rects
            .push((Region::Sidebar, r.response.rect));
        use crate::sidebar::SidebarEvent as E;
        match event {
            Some(E::Open(path)) => {
                self.open(&path);
                self.focus_active();
            }
            Some(E::OpenInOtherPane(path)) => {
                if self.split.is_none() {
                    self.split_pane(Direction::Right);
                }
                if let Some(split) = &mut self.split {
                    split.focus_next();
                }
                self.activate_focused_pane();
                self.open(&path);
                self.focus_active();
            }
            Some(E::CopyPath(path)) => self.copy_path_of(&path),
            Some(E::Reveal(path)) => self.reveal_path(&path),
            Some(E::OpenFolder) => self.open_folder(),
            Some(E::Close) => self.set_sidebar_open(false),
            Some(E::Leave) => {
                ui.ctx()
                    .memory_mut(|m| m.surrender_focus(crate::sidebar::tree_id()));
                self.focus_active();
            }
            None => {}
        }
    }

    /// View › Reveal Active File in Sidebar: show the sidebar with the
    /// active file selected (the project folder becomes the file's folder
    /// when the file is outside it).
    fn reveal_in_sidebar(&mut self) {
        let Some(path) = self.editor().file().map(|f| f.path.clone()) else {
            return;
        };
        let inside = self
            .folder
            .root
            .as_ref()
            .is_some_and(|r| path.starts_with(r));
        if !inside {
            self.folder.root = path.parent().map(Path::to_path_buf);
            self.sync_project_folder();
        }
        self.set_sidebar_open(true);
        self.sidebar.tree.set_root(self.folder.root.clone());
        self.sidebar.tree.reveal(&path);
        self.sidebar.scroll = true;
    }

    fn outline_panel(&mut self, ui: &mut egui::Ui) {
        if !self.outline_open || !Self::is_markdown(self.editor()) || self.ws.active().viewer {
            return;
        }
        let outline = self.outline(true);
        let rope = self.editor().document().rope();
        let caret = self
            .editor()
            .selections()
            .primary()
            .head
            .min(rope.len_chars());
        let caret_line = rope.char_to_line(caret) + 1;
        // The section the caret is in: the last heading at or above it.
        let current = outline.iter().rposition(|(_, _, line)| *line <= caret_line);
        let title = self.t("view-outline", &[]);
        let empty = self.t("outline-empty", &[]);
        let close_label = self.t("outline-close", &[]);
        let p = theme::palette(ui.ctx());
        let mut jump = None;
        let mut close = false;
        let mut leave = false;
        let focus = &mut self.focus;
        let r = egui::Panel::left("outline")
            .resizable(true)
            .default_size(220.0)
            .frame(egui::Frame::NONE.fill(p.surface))
            .show(ui, |ui| {
                focus.edge(ui, Region::Outline, Edge::Head);
                let panel = ui.max_rect();
                // The title and × in the shared tool bar (#193).
                crate::barwidgets::toolbar(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.strong(title.trim_end_matches('…'));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if crate::barwidgets::close_button(ui, &close_label, None).clicked() {
                                close = true;
                            }
                        });
                    });
                });
                // Escape in the outline goes back to the document; the
                // outline stays open.
                let focused_here = ui
                    .memory(|m| m.focused())
                    .and_then(|f| ui.ctx().read_response(f))
                    .is_some_and(|r| panel.contains_rect(r.rect));
                if focused_here && ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                    leave = true;
                }
                egui::Frame::NONE
                    .inner_margin(egui::Margin::same(8))
                    .show(ui, |ui| {
                        if outline.is_empty() {
                            ui.colored_label(p.muted, empty);
                        }
                        egui::ScrollArea::vertical().show(ui, |ui| {
                            for (i, (level, text, line)) in outline.iter().enumerate() {
                                ui.horizontal(|ui| {
                                    ui.add_space(f32::from(level.saturating_sub(1)) * 12.0);
                                    let r = ui.selectable_label(Some(i) == current, text);
                                    // A list row: the ring goes inside.
                                    theme::focus_ring_at(ui.ctx(), r.id, theme::RingAt::Inside);
                                    if Some(i) == current && self.outline_follow {
                                        r.scroll_to_me(None);
                                    }
                                    if r.clicked() {
                                        jump = Some(*line);
                                    }
                                });
                            }
                        });
                    });
                focus.edge(ui, Region::Outline, Edge::Tail);
            });
        self.focus.now.layout.outline = true;
        self.focus
            .now
            .rects
            .push((Region::Outline, r.response.rect));
        self.outline_follow = false;
        if close {
            self.outline_open = false;
            self.focus_active();
        }
        if leave {
            self.focus_active();
        }
        if let Some(line) = jump {
            self.editor_mut().go_to(line.saturating_sub(1), 0);
            let id = self.ws.active().id;
            self.active_view(id).reveal();
            self.focus_active();
        }
    }

    /// Replace the folder search matches in the files of its results: in
    /// the tab for open files (undoable, not saved), on disk otherwise.
    fn replace_in_files(&mut self, ctx: &egui::Context) {
        // It writes files: not while a quit waits (#604).
        if self.quit_wait.is_some() {
            return;
        }
        // The matcher of the shown results, not the query as edited since.
        let Some(matcher) = self.folder.hits_matcher() else {
            return;
        };
        let with = self.folder.replace.clone();
        let history = self.history.clone().filter(|_| self.settings.local_history);
        let same = |a: &Path, b: &Path| {
            a == b || matches!((a.canonicalize(), b.canonicalize()), (Ok(x), Ok(y)) if x == y)
        };
        let (mut count, mut files, mut in_tabs) = (0usize, 0usize, 0usize);
        let mut failed: Vec<String> = Vec::new();
        for path in self.folder.hit_files() {
            let tab = self
                .ws
                .tabs()
                .iter()
                .position(|t| t.editor.file().is_some_and(|f| same(&f.path, &path)));
            let n = if let Some(i) = tab {
                let n = self
                    .ws
                    .tab_mut(i)
                    .map_or(0, |t| t.editor.replace_all(&matcher, &with));
                if n > 0 {
                    in_tabs += 1;
                }
                n
            } else {
                match text3_app::replacefiles::replace_in_file(
                    &path,
                    &matcher,
                    &with,
                    history.as_ref(),
                ) {
                    Ok(n) => n,
                    Err(e) => {
                        failed.push(format!("{}: {e}", path.display()));
                        0
                    }
                }
            };
            if n > 0 {
                count += n;
                files += 1;
            }
        }
        let mut msg = self.t(
            "replace-files-done",
            &[
                ("count", (count as i64).into()),
                ("files", (files as i64).into()),
                ("open", (in_tabs as i64).into()),
            ],
        );
        if let Some(first) = failed.first() {
            msg.push(' ');
            msg.push_str(&self.t(
                "replace-files-failed",
                &[
                    ("failed", (failed.len() as i64).into()),
                    ("first", first.clone().into()),
                ],
            ));
        }
        self.status = Some((msg, !failed.is_empty()));
        // Show what is left.
        self.folder.start(ctx);
    }

    /// Reload the active file from disk in its encoding (no undo across).
    fn revert(&mut self) {
        let Some(path) = self.editor().file().map(|f| f.path.clone()) else {
            return;
        };
        let enc = self.editor().encoding();
        match self.reopen_as(&path, enc) {
            Ok(_) => {
                let msg = self.t("revert-done", &[("name", self.display_name().into())]);
                self.status = Some((msg, false));
                self.focus_active();
            }
            Err(e) => self.dialog = Some(Dialog::Error(describe_load_error(&self.l10n, &path, &e))),
        }
    }

    /// Save every modified tab that has a file, stopping at the first one
    /// that needs the user (conflict, error).
    fn save_all(&mut self) {
        let current = self.ws.active_index();
        let dirty: Vec<TabId> = self
            .ws
            .tabs()
            .iter()
            .filter(|t| t.editor.document().is_dirty() && t.editor.file().is_some())
            .map(|t| t.id)
            .collect();
        let mut saved = 0i64;
        for id in dirty {
            let Some(i) = self.ws.position(id) else {
                continue;
            };
            self.ws.activate(i);
            if !self.save() {
                return; // its dialog or error is now showing for this tab
            }
            saved += 1;
        }
        self.ws.activate(current);
        self.status = Some((
            self.t("status-saved-all", &[("count", saved.into())]),
            false,
        ));
    }

    fn about_window(&mut self, ctx: &egui::Context) {
        if !self.about_open {
            return;
        }
        const REPO: &str = "https://github.com/Zanttux/text3";
        const SPONSORS: &str = "https://github.com/sponsors/Zanttux";
        let p = theme::palette(ctx);
        let version = self.t(
            "about-version",
            &[("version", env!("CARGO_PKG_VERSION").into())],
        );
        // The dark lockup (light wordmark) in dark and high-contrast dark
        // themes, without a plate (docs/BRAND.md).
        let dark = ctx.global_style().visuals.dark_mode;
        let logo = self.about_logo[usize::from(dark)]
            .get_or_insert_with(|| {
                let color = image::load_from_memory(about_lockup_png(dark)).map_or_else(
                    |_| egui::ColorImage::new([1, 1], vec![egui::Color32::TRANSPARENT]),
                    |i| {
                        let rgba = i.into_rgba8();
                        let size = [rgba.width() as usize, rgba.height() as usize];
                        egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw())
                    },
                );
                let name = if dark {
                    "text3-about-logo-dark"
                } else {
                    "text3-about-logo"
                };
                ctx.load_texture(name, color, egui::TextureOptions::LINEAR)
            })
            .clone();
        let (license, ai, notices, repo_l, privacy_l) = (
            self.t("about-license", &[]),
            self.t("about-ai", &[]),
            self.t("about-notices", &[]),
            self.t("about-source", &[]),
            self.t("about-privacy", &[]),
        );
        let sponsor_l = self.t("about-sponsor", &[]);
        let mut open = true;
        let mut link: Option<&'static str> = None;
        let about_title = self.t("app-about", &[]).trim_end_matches('…').to_owned();
        let close_l = self.t("window-close", &[]);
        let (_, shown) = crate::floating::window(
            ctx,
            "text3-about",
            &about_title,
            crate::floating::ABOUT,
            &mut open,
            &close_l,
            true,
            |ui| {
                ui.vertical_centered(|ui| {
                    ui.add_space(20.0);
                    let [w, h] = logo.size();
                    let width = 280.0;
                    let size = egui::vec2(width, width * h as f32 / w.max(1) as f32);
                    let resp = ui.add(egui::Image::new((logo.id(), size)));
                    resp.widget_info(|| {
                        egui::WidgetInfo::labeled(egui::Role::Image, true, "Text³")
                    });
                    ui.add_space(20.0);
                    ui.label(version);
                    ui.add_space(12.0);
                    ui.label(license);
                    ui.add_space(4.0);
                    ui.label(egui::RichText::new(ai).color(p.muted));
                    ui.add_space(4.0);
                    ui.label(egui::RichText::new(notices).color(p.muted));
                    ui.add_space(8.0);
                    if ui.link(repo_l).clicked() {
                        link = Some(REPO);
                    }
                    ui.add_space(4.0);
                    // App Review 5.1.1(i) asks for this inside the app; it is
                    // shown on every build, not only the store one (#226).
                    if ui.link(privacy_l).clicked() {
                        link = Some(PRIVACY_POLICY_URL);
                    }
                    // Donations (#88). Not in store builds: App Review
                    // 3.1.1/3.2.1 allow donation links only for approved
                    // nonprofits.
                    if !text3_app::STORE {
                        ui.add_space(4.0);
                        if ui.link(sponsor_l).clicked() {
                            link = Some(SPONSORS);
                        }
                    }
                    ui.add_space(8.0);
                });
            },
        );
        self.note_floating(Floating::About, shown);
        if !open {
            self.about_open = false;
            self.focus_active();
        }
        if let Some(url) = link {
            // The usual confirmation before leaving the app.
            self.dialog = Some(Dialog::OpenLink(url.to_owned()));
        }
    }

    fn replace_preview_window(&mut self, ctx: &egui::Context) {
        let Some(pv) = &self.replace_preview else {
            return;
        };
        let p = theme::palette(ctx);
        let n = pv.count as i64;
        let title = self.t("replace-preview-title", &[("count", n.into())]);
        let more = pv.lines.len() == PREVIEW_LINES;
        let (confirm_l, cancel_l, more_l) = (
            self.t("replace-preview-confirm", &[("count", n.into())]),
            self.t("button-cancel", &[]),
            self.t("replace-preview-more", &[]),
        );
        let font = egui::FontId::monospace(self.settings.font_size * 0.9);
        let mut decision: Option<bool> = None;
        let mut open = true;
        let close_l = self.t("window-close", &[]);
        let (_, shown) = crate::floating::window(
            ctx,
            "text3-replace-preview",
            &title,
            crate::floating::INSPECTOR,
            &mut open,
            &close_l,
            true,
            |ui| {
                egui::ScrollArea::vertical()
                    .max_height(360.0)
                    .show(ui, |ui| {
                        egui::Grid::new("replace-preview-grid")
                            .num_columns(2)
                            .spacing([12.0, 2.0])
                            .show(ui, |ui| {
                                let cut = |s: &str| -> String {
                                    let t: String = s.chars().take(160).collect();
                                    if s.chars().count() > 160 {
                                        format!("{t}…")
                                    } else {
                                        t
                                    }
                                };
                                for (line, before, after) in &pv.lines {
                                    ui.label(
                                        egui::RichText::new(format!("{}", line + 1))
                                            .font(font.clone())
                                            .color(p.muted),
                                    );
                                    ui.vertical(|ui| {
                                        ui.label(
                                            egui::RichText::new(format!("− {}", cut(before)))
                                                .font(font.clone())
                                                .color(p.error),
                                        );
                                        ui.label(
                                            egui::RichText::new(format!("+ {}", cut(after)))
                                                .font(font.clone())
                                                .color(p.accent),
                                        );
                                    });
                                    ui.end_row();
                                }
                            });
                        if more {
                            ui.weak(more_l);
                        }
                    });
                ui.separator();
                ui.horizontal(|ui| {
                    if ui.button(confirm_l).clicked() {
                        decision = Some(true);
                    }
                    if ui.button(cancel_l).clicked() {
                        decision = Some(false);
                    }
                });
            },
        );
        // Esc and × cancel; confirming takes the button (Enter may belong
        // to the find field underneath).
        self.note_floating(Floating::ReplacePreview, shown);
        if !open {
            decision = Some(false);
            self.focus_active();
        }
        let Some(go) = decision else { return };
        let Some(pv) = self.replace_preview.take() else {
            return;
        };
        if !go {
            return;
        }
        let fresh =
            self.ws.active().id == pv.tab && self.editor().document().revision() == pv.revision;
        if !fresh {
            self.status = Some((self.t("replace-preview-stale", &[]), true));
            return;
        }
        self.editor_mut().apply_replacement(&pv.tx);
        let msg = self.t("status-replaced", &[("count", (pv.count as i64).into())]);
        self.status = Some((msg, false));
        let id = self.ws.active().id;
        self.active_view(id).reveal();
    }

    fn data_kind(ed: &Editor) -> Option<DataKind> {
        let ext = ed.file()?.path.extension()?.to_str()?.to_ascii_lowercase();
        match ext.as_str() {
            "csv" => Some(DataKind::Csv),
            "tsv" | "tab" => Some(DataKind::Tsv),
            "json" | "geojson" => Some(DataKind::Json),
            "xml" | "xsd" | "xsl" | "xslt" | "svg" | "plist" | "xaml" | "csproj" | "fsproj"
            | "vbproj" | "props" | "targets" | "resx" | "xhtml" | "rss" | "atom" | "gpx"
            | "kml" => Some(DataKind::Xml),
            "yaml" | "yml" => Some(DataKind::Yaml),
            _ => None,
        }
    }

    /// Draw the structured view if enabled for the active tab.
    /// The log viewer, when open, replaces the editor area.
    fn log_area(&mut self, ui: &mut egui::Ui) -> bool {
        let tab = self.ws.active().id;
        let Some(log) = self.logs.get_mut(&tab) else {
            return false;
        };
        log.tick();
        let p = theme::palette(ui.ctx());
        let tr_ = |id: &str, args: &[(&str, FluentValue<'static>)]| tr(&self.l10n, id, args);
        let progress = log
            .progress()
            .map(|pc| tr_("log-indexing", &[("percent", i64::from(pc).into())]));
        let matches = log.matches().map(|(n, running)| {
            let t = tr_("log-matches", &[("count", (n as i64).into())]);
            if running { format!("{t} …") } else { t }
        });
        let (hint, regex_l, follow_l, bad_l) = (
            tr_("log-filter-hint", &[]),
            tr_("find-regex", &[]),
            tr_("log-follow", &[]),
            tr_("log-bad-pattern", &[]),
        );
        let mut changed = false;
        // Page keys (#216). With the rows focused all reading keys work;
        // from the filter field (or with nothing focused) only Page
        // Up/Down, since the field uses the edge keys for its caret.
        let focused = ui.memory(|m| m.focused());
        let rows_focused = focused == Some(log_rows_id());
        let nav = if rows_focused {
            crate::pagekeys::take_where(ui, |n| {
                use crate::pagekeys::Nav;
                matches!(n, Nav::Up | Nav::Down | Nav::PageUp | Nav::PageDown)
                    || n.document_edge().is_some()
            })
        } else if focused.is_none() || focused == Some(log_filter_id()) {
            use crate::pagekeys::Nav;
            crate::pagekeys::take(ui, &[Nav::PageUp, Nav::PageDown])
        } else {
            None
        };
        if let Some(n) = nav {
            use crate::pagekeys::Nav;
            // Reading back from the end stops following, as a jump does.
            if matches!(n, Nav::Up | Nav::PageUp) || n.document_edge() == Some(false) {
                log.follow = false;
            }
        }
        let field_w = crate::barwidgets::field_width(ui);
        crate::barwidgets::toolbar(ui, |ui| {
            ui.horizontal(|ui| {
                // The name, line count and encoding are in the tab and
                // the status bar (#187).
                let r = ui.add(
                    egui::TextEdit::singleline(&mut log.query)
                        .id(log_filter_id())
                        .hint_text(hint.as_str())
                        .desired_width(field_w),
                );
                crate::barwidgets::name_field(ui, &r, &hint);
                changed |= r.changed();
                // The same ".*" toggle as Find (#193).
                changed |= crate::barwidgets::toggle(ui, &mut log.regex, ".*", &regex_l).clicked();
                if log.bad_pattern {
                    ui.colored_label(p.error, bad_l);
                } else if let Some(m) = &matches {
                    ui.colored_label(p.muted, m);
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    crate::barwidgets::check_box(ui, &mut log.follow, follow_l);
                    if let Some(pr) = &progress {
                        ui.colored_label(p.muted, pr);
                    }
                });
            });
        });
        if changed {
            log.set_query();
        }
        if let Some(e) = log.error.take() {
            self.status = Some((e, true));
        }
        let font = egui::FontId::monospace(self.settings.font_size);
        let row_h = ui.fonts_mut(|f| f.row_height(&font));
        let rows = log.rows();
        let digits = log.line_count().max(1).to_string().len();
        let follow = log.follow;
        // Rows are exactly `row_h` apart, so offsets are simple products.
        ui.spacing_mut().item_spacing.y = 0.0;
        // The row area as one keyboard stop (Tab, F6), with a focus ring.
        let rows_rect = ui.available_rect_before_wrap();
        let rows_focus = ui.interact(
            rows_rect,
            log_rows_id(),
            egui::Sense::focusable_noninteractive(),
        );
        let rows_label = tr_("a11y-log-lines", &[]);
        ui.ctx().accesskit_node_builder(log_rows_id(), |n| {
            n.set_role(egui::accesskit::Role::Log);
            n.set_label(rows_label);
        });
        crate::theme::own_focus_ring(ui, rows_focus.id, rows_rect);
        let mut area = egui::ScrollArea::both().auto_shrink(false);
        if let Some(line) = log.jump.take() {
            log.follow = false;
            area = area.vertical_scroll_offset(log.row_of_line(line) as f32 * row_h);
        } else if follow {
            // Like `tail -f`: stay at the end; turn Follow off to scroll.
            let end = rows as f32 * row_h - ui.available_height() + row_h;
            area = area.vertical_scroll_offset(end.max(0.0));
        }
        area.show_rows(ui, row_h, rows, |ui, range| {
            if let Some(n) = nav {
                crate::pagekeys::scroll(ui, n, row_h);
            }
            // Every row exactly `row_h` tall (egui's minimum is larger).
            ui.spacing_mut().interact_size.y = row_h;
            for (line, text, cut) in log.row_lines(range) {
                ui.horizontal(|ui| {
                    ui.add_space(6.0);
                    ui.label(
                        egui::RichText::new(format!("{:>digits$}", line + 1))
                            .font(font.clone())
                            .color(p.muted),
                    );
                    ui.add_space(10.0);
                    let color = match text3_io::logfile::level(&text) {
                        Some(text3_io::logfile::Level::Error) => p.error,
                        Some(text3_io::logfile::Level::Warn) => p.warning,
                        Some(text3_io::logfile::Level::Debug) => p.muted,
                        _ => p.text,
                    };
                    let shown = if cut { format!("{text}…") } else { text };
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(shown).font(font.clone()).color(color),
                        )
                        .wrap_mode(egui::TextWrapMode::Extend)
                        .selectable(true),
                    );
                });
            }
        });
        true
    }

    /// A log's encoding as the status bar shows it.
    fn log_encoding_label(&self, log: &crate::logview::LogView) -> String {
        if log.encoding == text3_io::logfile::UTF_8 {
            "UTF-8".to_owned()
        } else if log.encoding == text3_io::logfile::UTF_16LE {
            "UTF-16 LE".to_owned()
        } else if log.encoding == text3_io::logfile::UTF_16BE {
            "UTF-16 BE".to_owned()
        } else {
            let id = format!("enc-{}", log.encoding.name().to_ascii_lowercase());
            format!("{} ({})", self.t(&id, &[]), log.encoding.name())
        }
    }

    /// The tree or grid view of a data tab.
    fn structured_area(&mut self, ui: &mut egui::Ui, id: TabId) {
        let Some(i) = self.ws.position(id) else {
            return;
        };
        let ed = &self.ws.tabs()[i].editor;
        let Some(kind) = Self::data_kind(ed) else {
            return;
        };
        let rev = ed.document().revision();
        let override_delim = self.csv_delimiter.get(&id).copied();
        let fresh = self
            .structured_cache
            .get(&id)
            .is_some_and(|(r, d, _)| *r == rev && *d == override_delim);
        if !fresh {
            let ed = &self.ws.tabs()[i].editor;
            let text = ed.document().text();
            let read_only = ed.file().is_some_and(|f| {
                std::fs::metadata(&f.path).is_ok_and(|m| m.permissions().readonly())
            });
            let data = match kind {
                DataKind::Json => Structured::Json(text3_tools::json::doc(&text), read_only),
                DataKind::Xml => Structured::Xml(text3_tools::xml::doc(&text), read_only),
                DataKind::Yaml => Structured::Yaml(text3_tools::yaml::doc(&text), read_only),
                DataKind::Csv | DataKind::Tsv => {
                    let hint = override_delim.or((kind == DataKind::Tsv).then_some('\t'));
                    let d = text3_tools::csv::detect_delimiter(&text, hint);
                    Structured::Csv(text3_tools::csv::parse(&text, d), read_only)
                }
            };
            self.structured_cache
                .insert(id, (rev, override_delim, data));
        }
        let p = theme::palette(ui.ctx());
        let size = self.settings.font_size;
        let l10n = &self.l10n;
        let Some((_, _, data)) = self.structured_cache.get(&id) else {
            return;
        };
        let mut pick = None;
        let mut grid_actions = Vec::new();
        let mut tree_actions = Vec::new();
        let mut xml_actions = Vec::new();
        let mut yaml_actions = Vec::new();
        let ax_tr = |id: &str, args: &[(&str, FluentValue<'_>)]| tr(l10n, id, args);
        match data {
            Structured::Csv(table, read_only) => {
                crate::barwidgets::toolbar(ui, |ui| {
                    ui.horizontal(|ui| {
                        let label = tr(l10n, "csv-delimiter", &[]);
                        ui.label(&label);
                        let names = [
                            (',', "csv-delimiter-comma"),
                            (';', "csv-delimiter-semicolon"),
                            ('\t', "csv-delimiter-tab"),
                            ('|', "csv-delimiter-pipe"),
                        ];
                        let current = names
                            .iter()
                            .find(|(c, _)| *c == table.delimiter)
                            .map_or_else(
                                || table.delimiter.to_string(),
                                |(_, id)| tr(l10n, id, &[]),
                            );
                        let r = egui::ComboBox::from_id_salt(("csv-delimiter", id))
                            .selected_text(&current)
                            .show_ui(ui, |ui| {
                                for (c, name) in names {
                                    if ui
                                        .radio(table.delimiter == c, tr(l10n, name, &[]))
                                        .clicked()
                                    {
                                        pick = Some(c);
                                        ui.close();
                                    }
                                }
                            })
                            .response;
                        ui.ctx().accesskit_node_builder(r.id, |n| {
                            n.set_label(label);
                            n.set_value(current);
                        });
                        // The first row is shown as the header.
                        let rows = table.rows.len().saturating_sub(1) as i64;
                        ui.colored_label(p.muted, tr(l10n, "csv-rows", &[("count", rows.into())]));
                        if let Some(line) = table.unterminated_quote {
                            let msg =
                                tr(l10n, "csv-unterminated", &[("line", (line as i64).into())]);
                            ui.colored_label(p.error, msg);
                        }
                        if table.truncated {
                            ui.colored_label(p.muted, tr(l10n, "csv-truncated", &[]));
                        }
                        if *read_only {
                            ui.colored_label(p.muted, tr(l10n, "csv-read-only", &[]));
                        }
                    });
                });
                let labels = crate::structured::GridLabels {
                    edit_cell: tr(l10n, "csv-edit-cell", &[]),
                    insert_row_below: tr(l10n, "csv-insert-row-below", &[]),
                    delete_row: tr(l10n, "csv-delete-row", &[]),
                };
                let editable = !*read_only && table.unterminated_quote.is_none();
                let state = self.csv_grids.entry(id).or_default();
                grid_actions = crate::structured::csv(
                    ui,
                    grid_id(id),
                    table,
                    p,
                    size,
                    true,
                    editable,
                    state,
                    &labels,
                    &ax_tr,
                );
            }
            Structured::Json(Ok(doc), read_only) => {
                let more = |n: usize| tr(l10n, "json-more", &[("count", (n as i64).into())]);
                if *read_only {
                    egui::Frame::NONE
                        .fill(p.surface)
                        .inner_margin(egui::Margin::symmetric(8, 6))
                        .show(ui, |ui| {
                            ui.colored_label(p.muted, tr(l10n, "json-read-only", &[]));
                        });
                }
                let labels = crate::structured::TreeLabels {
                    edit_value: tr(l10n, "json-edit-value", &[]),
                    rename_key: tr(l10n, "json-rename-key", &[]),
                    add_after: tr(l10n, "json-add-after", &[]),
                    add_inside: tr(l10n, "json-add-inside", &[]),
                    delete: tr(l10n, "json-delete-node", &[]),
                    invalid_value: tr(l10n, "json-invalid-value", &[]),
                    duplicate_key: tr(l10n, "json-duplicate-key", &[]),
                };
                let state = self.trees.entry(id).or_default();
                tree_actions = crate::structured::json(
                    ui,
                    tree_id(id),
                    doc,
                    p,
                    !*read_only,
                    state,
                    &labels,
                    &more,
                    &ax_tr,
                );
            }
            Structured::Xml(Ok(doc), read_only) => {
                let more = |n: usize| tr(l10n, "json-more", &[("count", (n as i64).into())]);
                if *read_only {
                    egui::Frame::NONE
                        .fill(p.surface)
                        .inner_margin(egui::Margin::symmetric(8, 6))
                        .show(ui, |ui| {
                            ui.colored_label(p.muted, tr(l10n, "json-read-only", &[]));
                        });
                }
                let labels = crate::structured::XmlLabels {
                    edit_value: tr(l10n, "xml-edit-value", &[]),
                    edit_text: tr(l10n, "xml-edit-text", &[]),
                    rename: tr(l10n, "xml-rename", &[]),
                    add_attribute: tr(l10n, "xml-add-attribute", &[]),
                    add_child: tr(l10n, "xml-add-child", &[]),
                    add_after: tr(l10n, "xml-add-after", &[]),
                    delete: tr(l10n, "xml-delete", &[]),
                    invalid_name: tr(l10n, "xml-invalid-name", &[]),
                    duplicate_attribute: tr(l10n, "xml-duplicate-attribute", &[]),
                    not_well_formed: tr(l10n, "xml-not-well-formed", &[]),
                };
                let state = self.trees.entry(id).or_default();
                xml_actions = crate::structured::xml(
                    ui,
                    tree_id(id),
                    doc,
                    p,
                    !*read_only,
                    state,
                    &labels,
                    &more,
                    &ax_tr,
                );
            }
            Structured::Yaml(Ok(doc), read_only) => {
                let more = |n: usize| tr(l10n, "json-more", &[("count", (n as i64).into())]);
                if *read_only {
                    egui::Frame::NONE
                        .fill(p.surface)
                        .inner_margin(egui::Margin::symmetric(8, 6))
                        .show(ui, |ui| {
                            ui.colored_label(p.muted, tr(l10n, "json-read-only", &[]));
                        });
                }
                let labels = crate::structured::YamlLabels {
                    edit_value: tr(l10n, "json-edit-value", &[]),
                    rename_key: tr(l10n, "json-rename-key", &[]),
                    add_after: tr(l10n, "json-add-after", &[]),
                    add_inside: tr(l10n, "json-add-inside", &[]),
                    delete: tr(l10n, "json-delete-node", &[]),
                    duplicate_key: tr(l10n, "json-duplicate-key", &[]),
                    key_too_long: tr(l10n, "yaml-key-too-long", &[]),
                    not_preserved: tr(l10n, "yaml-not-preserved", &[]),
                    locks: yaml_lock_labels(l10n),
                };
                let state = self.trees.entry(id).or_default();
                yaml_actions = crate::structured::yaml(
                    ui,
                    tree_id(id),
                    doc,
                    p,
                    !*read_only,
                    state,
                    &labels,
                    &more,
                    &ax_tr,
                );
            }
            Structured::Json(Err(e), _) => {
                let msg = tr(
                    l10n,
                    "tools-json-error",
                    &[
                        ("line", (e.line as i64).into()),
                        ("column", (e.column as i64).into()),
                        ("reason", tr(l10n, &json_reason_id(e.message), &[]).into()),
                    ],
                );
                ui.colored_label(p.error, msg);
            }
            Structured::Yaml(Err(e), _) | Structured::Xml(Err(e), _) => {
                let format = match data {
                    Structured::Xml(..) => "format-xml",
                    _ => "format-yaml",
                };
                let msg = tr(
                    l10n,
                    "tools-tree-error",
                    &[
                        ("format", tr(l10n, format, &[]).into()),
                        ("line", (e.line as i64).into()),
                        ("column", (e.column as i64).into()),
                        ("reason", e.message.clone().into()),
                    ],
                );
                egui::Frame::NONE
                    .inner_margin(egui::Margin::same(12))
                    .show(ui, |ui| ui.colored_label(p.error, msg));
            }
        }
        if let Some(c) = pick {
            self.csv_delimiter.insert(id, c);
        }
        for a in grid_actions {
            self.apply_grid_action(id, a);
        }
        for a in tree_actions {
            self.apply_tree_action(id, a);
        }
        for a in xml_actions {
            self.apply_xml_action(id, a);
        }
        for a in yaml_actions {
            self.apply_yaml_action(id, a);
        }
    }

    /// Apply a YAML tree change to the tab's text as one undoable edit,
    /// computed from the tree shown (the cache is for this revision).
    fn apply_yaml_action(&mut self, id: TabId, action: crate::structured::TreeAction) {
        use crate::structured::{Field, TreeAction};
        use text3_tools::yaml::Kind;
        let Some((rev, _, Structured::Yaml(Ok(doc), false))) = self.structured_cache.get(&id)
        else {
            return;
        };
        let Some(i) = self.ws.position(id) else {
            return;
        };
        if self.ws.tabs()[i].editor.document().revision() != *rev {
            return;
        }
        // The edits, the node to select afterwards and a field to open on it.
        let (edits, select, open) = match &action {
            TreeAction::SetValue { path, text } => (
                doc.find(path)
                    .and_then(|n| doc.set_value(n, text).ok().flatten()),
                Some(path.clone()),
                None,
            ),
            TreeAction::RenameKey { path, name } => (
                doc.find(path)
                    .and_then(|n| doc.rename_key(n, name).ok().flatten()),
                Some(path.clone()),
                None,
            ),
            TreeAction::Delete(path) => {
                let n = doc.find(path);
                // Select the next sibling, else the previous one, else the parent.
                let siblings = n
                    .and_then(|n| doc.items[n].parent)
                    .map_or(0, |p| doc.items[p].children.len());
                let mut sel = path.clone();
                match sel.last_mut() {
                    Some(k) if *k + 1 < siblings => {}
                    Some(k) if *k > 0 => *k -= 1,
                    _ => {
                        sel.pop();
                    }
                }
                (n.and_then(|n| doc.delete(n).ok()), Some(sel), None)
            }
            TreeAction::AddAfter(path) => {
                let n = doc.find(path);
                let parent = n.and_then(|n| doc.items[n].parent);
                let map = parent.is_some_and(|p| doc.items[p].kind == Kind::Mapping);
                let key = parent.filter(|_| map).map(|p| doc.unique_key(p, "key"));
                let mut sel = path.clone();
                if let Some(k) = sel.last_mut() {
                    *k += 1;
                }
                let field = if map { Field::Key } else { Field::Value };
                (
                    n.and_then(|n| doc.add_after(n, key.as_deref()).ok()),
                    Some(sel.clone()),
                    Some((sel, field)),
                )
            }
            TreeAction::AddInside(path) => {
                let n = doc.find(path);
                let map = n.is_some_and(|n| doc.items[n].kind == Kind::Mapping);
                let key = n.filter(|_| map).map(|n| doc.unique_key(n, "key"));
                let mut sel = path.clone();
                sel.push(n.map_or(0, |n| doc.items[n].children.len()));
                let field = if map { Field::Key } else { Field::Value };
                (
                    n.and_then(|n| doc.add_child(n, key.as_deref()).ok()),
                    Some(sel.clone()),
                    Some((sel, field)),
                )
            }
            TreeAction::AddAttribute(_) => return,
        };
        let Some(edits) = edits.filter(|e| !e.is_empty()) else {
            return;
        };
        let Some(tab) = self.ws.tab_mut(i) else {
            return;
        };
        if let [e] = edits.as_slice() {
            tab.editor.replace_range(e.range.clone(), &e.text);
        } else {
            let mut tx = text3_core::Transaction::new();
            for e in edits.iter().rev() {
                tx.push(text3_core::Change::replace(e.range.clone(), e.text.clone()));
            }
            tab.editor.apply_replacement(&tx);
        }
        let state = self.trees.entry(id).or_default();
        state.selected = select;
        state.selected_field = open.as_ref().map(|(_, f)| *f);
        state.pending = open;
    }

    /// Apply an XML tree change to the tab's text as one undoable edit
    /// (renaming an element changes both its tags in that one step).
    fn apply_xml_action(&mut self, id: TabId, action: crate::structured::TreeAction) {
        use crate::structured::{Field, TreeAction};
        use text3_tools::xml::Kind;
        let Some((rev, _, Structured::Xml(Ok(doc), false))) = self.structured_cache.get(&id) else {
            return;
        };
        let Some(i) = self.ws.position(id) else {
            return;
        };
        if self.ws.tabs()[i].editor.document().revision() != *rev {
            return;
        }
        // The edits, the node to select afterwards, and for a new node the
        // kind to find at the inserted text (its name field opens).
        let (edits, select, added) = match &action {
            TreeAction::SetValue { path, text } => (
                doc.find(path)
                    .and_then(|n| doc.set_value(n, text).ok().flatten()),
                Some(path.clone()),
                None,
            ),
            TreeAction::RenameKey { path, name } => (
                doc.find(path)
                    .and_then(|n| doc.rename(n, name).ok().flatten()),
                Some(path.clone()),
                None,
            ),
            TreeAction::Delete(path) => {
                let n = doc.find(path);
                // Select the next sibling, else the previous one, else the parent.
                let siblings = n
                    .and_then(|n| doc.items[n].parent)
                    .map_or(0, |p| doc.items[p].children.len());
                let mut sel = path.clone();
                match sel.last_mut() {
                    Some(k) if *k + 1 < siblings => {}
                    Some(k) if *k > 0 => *k -= 1,
                    _ => {
                        sel.pop();
                    }
                }
                (n.and_then(|n| doc.delete(n).ok()), Some(sel), None)
            }
            TreeAction::AddAttribute(path) => {
                // On an attribute: add to its element.
                let e = doc.find(path).map(|n| match doc.items[n].kind {
                    Kind::Attribute => doc.items[n].parent.unwrap_or(n),
                    _ => n,
                });
                let edits = e.and_then(|e| {
                    let name = doc.unique_attribute(e, "attribute");
                    doc.add_attribute(e, &name, "").ok()
                });
                (edits, None, Some(Kind::Attribute))
            }
            TreeAction::AddAfter(path) => (
                doc.find(path)
                    .and_then(|n| doc.add_after(n, "element").ok()),
                None,
                Some(Kind::Element),
            ),
            TreeAction::AddInside(path) => (
                doc.find(path)
                    .and_then(|n| doc.add_child(n, "element").ok()),
                None,
                Some(Kind::Element),
            ),
        };
        let Some(edits) = edits.filter(|e| !e.is_empty()) else {
            return;
        };
        // Where the new node starts: the inserted attribute's leading space,
        // or the new element's `<`.
        let at = edits.first().map(|e| {
            let skip = match added {
                Some(Kind::Element) => e.text.find('<').unwrap_or(0),
                _ => 0,
            };
            e.range.start + e.text[..skip].chars().count()
        });
        let Some(tab) = self.ws.tab_mut(i) else {
            return;
        };
        if let [e] = edits.as_slice() {
            tab.editor.replace_range(e.range.clone(), &e.text);
        } else {
            let mut tx = text3_core::Transaction::new();
            for e in edits.iter().rev() {
                tx.push(text3_core::Change::replace(e.range.clone(), e.text.clone()));
            }
            tab.editor.apply_replacement(&tx);
        }
        let mut select = select;
        let mut open = None;
        if let (Some(kind), Some(at)) = (added, at) {
            let text = tab.editor.document().text();
            if let Ok(new) = text3_tools::xml::doc(&text)
                && let Some(n) = (0..new.items.len())
                    .find(|&n| new.items[n].kind == kind && new.items[n].spans.whole.start == at)
            {
                let path = new.path_of(n);
                select = Some(path.clone());
                open = Some((path, Field::Key));
            }
        }
        let state = self.trees.entry(id).or_default();
        state.selected = select;
        state.selected_field = open.as_ref().map(|(_, f)| *f);
        state.pending = open;
    }

    /// Apply a JSON tree change to the tab's text as one undoable edit,
    /// computed from the tree shown (the cache is for this revision).
    fn apply_tree_action(&mut self, id: TabId, action: crate::structured::TreeAction) {
        use crate::structured::{Field, TreeAction};
        use text3_tools::json::Kind;
        let Some((rev, _, Structured::Json(Ok(doc), false))) = self.structured_cache.get(&id)
        else {
            return;
        };
        let Some(i) = self.ws.position(id) else {
            return;
        };
        if self.ws.tabs()[i].editor.document().revision() != *rev {
            return;
        }
        // The edit, the node to select afterwards and a field to open on it.
        let (edit, select, open) = match &action {
            TreeAction::SetValue { path, text } => (
                doc.find(path)
                    .and_then(|n| doc.set_value(n, text).ok().flatten()),
                Some(path.clone()),
                None,
            ),
            TreeAction::RenameKey { path, name } => (
                doc.find(path)
                    .and_then(|n| doc.rename_key(n, name).ok().flatten()),
                Some(path.clone()),
                None,
            ),
            TreeAction::Delete(path) => {
                let n = doc.find(path);
                // Select the next sibling, else the previous one, else the parent.
                let siblings = n
                    .and_then(|n| doc.items[n].parent)
                    .map_or(0, |p| doc.items[p].children.len());
                let mut sel = path.clone();
                match sel.last_mut() {
                    Some(k) if *k + 1 < siblings => {}
                    Some(k) if *k > 0 => *k -= 1,
                    _ => {
                        sel.pop();
                    }
                }
                (n.and_then(|n| doc.delete(n)), Some(sel), None)
            }
            TreeAction::AddAfter(path) => {
                let n = doc.find(path);
                let parent = n.and_then(|n| doc.items[n].parent);
                let object = parent.is_some_and(|p| doc.items[p].kind == Kind::Object);
                let key = parent.filter(|_| object).map(|p| doc.unique_key(p, "key"));
                let mut sel = path.clone();
                if let Some(k) = sel.last_mut() {
                    *k += 1;
                }
                let field = if object { Field::Key } else { Field::Value };
                (
                    n.and_then(|n| doc.add_after(n, key.as_deref(), "null").ok()),
                    Some(sel.clone()),
                    Some((sel, field)),
                )
            }
            TreeAction::AddInside(path) => {
                let n = doc.find(path);
                let object = n.is_some_and(|n| doc.items[n].kind == Kind::Object);
                let key = n.filter(|_| object).map(|n| doc.unique_key(n, "key"));
                let mut sel = path.clone();
                sel.push(n.map_or(0, |n| doc.items[n].children.len()));
                let field = if object { Field::Key } else { Field::Value };
                (
                    n.and_then(|n| doc.add_child(n, key.as_deref(), "null").ok()),
                    Some(sel.clone()),
                    Some((sel, field)),
                )
            }
            TreeAction::AddAttribute(_) => return,
        };
        let Some(edit) = edit else {
            return;
        };
        if let Some(tab) = self.ws.tab_mut(i) {
            tab.editor.replace_range(edit.range, &edit.text);
        }
        let state = self.trees.entry(id).or_default();
        state.selected = select;
        state.selected_field = open.as_ref().map(|(_, f)| *f);
        state.pending = open;
    }

    /// Apply a grid change to the tab's text as one undoable edit, computed
    /// from the table the grid showed (the cache is for this revision).
    fn apply_grid_action(&mut self, id: TabId, action: crate::structured::GridAction) {
        use crate::structured::GridAction;
        let Some((rev, _, Structured::Csv(table, false))) = self.structured_cache.get(&id) else {
            return;
        };
        let Some(i) = self.ws.position(id) else {
            return;
        };
        if self.ws.tabs()[i].editor.document().revision() != *rev {
            return;
        }
        let edit = match &action {
            GridAction::SetCell { row, col, value } => table.edit_cell(*row, *col, value),
            GridAction::InsertRowAfter(r) => table.insert_row_after(*r),
            GridAction::DeleteRow(r) => table.delete_row(*r),
        };
        let Some(edit) = edit else {
            return;
        };
        if let Some(tab) = self.ws.tab_mut(i) {
            tab.editor.replace_range(edit.range, &edit.text);
        }
        if let (GridAction::InsertRowAfter(r), Some(g)) = (&action, self.csv_grids.get_mut(&id)) {
            g.selected = Some((r + 1, g.selected.map_or(0, |(_, c)| c)));
        }
    }

    /// Show two open files side by side (`text3 --diff LEFT RIGHT`). Does
    /// nothing if either is not open (its load error is already reported).
    pub fn compare_files(&mut self, left: &Path, right: &Path) {
        let same = |a: &Path, b: &Path| {
            a == b || matches!((a.canonicalize(), b.canonicalize()), (Ok(x), Ok(y)) if x == y)
        };
        let find = |p: &Path| {
            self.ws
                .tabs()
                .iter()
                .find(|t| t.editor.file().is_some_and(|f| same(&f.path, p)))
                .map(|t| t.id)
        };
        let (Some(l), Some(r)) = (find(left), find(right)) else {
            return;
        };
        if l == r {
            return;
        }
        if let Some(i) = self.ws.position(l) {
            self.ws.activate(i);
        }
        self.start_compare(Side::Tab(r));
    }

    /// Compare the active tab with `right` in a comparison tab right after
    /// it (#187); the same pair already compared switches to its tab.
    fn start_compare(&mut self, right: Side) {
        let left = self.ws.active().id;
        if let Side::Tab(r) = right
            && let Some((&id, _)) = self
                .compares
                .iter()
                .find(|(_, c)| c.left == left && matches!(c.right, Side::Tab(x) if x == r))
            && let Some(i) = self.ws.position(id)
        {
            self.ws.activate(i);
            return;
        }
        let id = self.ws.add_viewer(Some(self.ws.active_index()));
        self.compares.insert(
            id,
            Compare {
                left,
                right,
                revs: (Revision(u64::MAX), Revision(u64::MAX)),
                diff: Default::default(),
                texts: Default::default(),
                ignore_whitespace: false,
            },
        );
    }

    fn tab_text(&self, id: TabId) -> Option<(Revision, String)> {
        let i = self.ws.position(id)?;
        let d = self.ws.tabs()[i].editor.document();
        Some((d.revision(), d.text()))
    }

    /// Draw the comparison if the active tab is its left side. Returns
    /// whether it was drawn.
    fn compare_area(&mut self, ui: &mut egui::Ui) -> bool {
        let tab = self.ws.active().id;
        let Some(c) = self.compares.get(&tab) else {
            return false;
        };
        let left = c.left;
        let rev_of = |id: TabId| {
            self.ws
                .position(id)
                .map(|i| self.ws.tabs()[i].editor.document().revision())
        };
        let right_rev = match &c.right {
            Side::Tab(id) => rev_of(*id),
            Side::Text { .. } => Some(Revision(0)),
        };
        let (Some(lrev), Some(rrev)) = (rev_of(left), right_rev) else {
            // A side is closing; its comparison tab closes with it.
            return true;
        };
        // Copy the texts only when a side changed.
        if c.revs != (lrev, rrev) {
            let ltext = self.tab_text(left).map(|t| t.1).unwrap_or_default();
            let rtext = match &c.right {
                Side::Tab(id) => self.tab_text(*id).map(|t| t.1).unwrap_or_default(),
                Side::Text { text, .. } => text.clone(),
            };
            if let Some(c) = self.compares.get_mut(&tab) {
                c.diff = text3_tools::diff::diff_lines_with(&ltext, &rtext, c.ignore_whitespace);
                c.revs = (lrev, rrev);
                c.texts = (std::sync::Arc::new(ltext), std::sync::Arc::new(rtext));
            }
        }
        let Some(c) = self.compares.get(&tab) else {
            return false;
        };
        let (ltext, rtext) = (c.texts.0.clone(), c.texts.1.clone());
        let p = theme::palette(ui.ctx());
        let right_editable = matches!(c.right, Side::Tab(_));
        let mut ignore_ws = c.ignore_whitespace;
        // The names are in the tab and the change count in the status bar
        // (#187); closing is the tab's.
        crate::barwidgets::toolbar(ui, |ui| {
            ui.horizontal(|ui| {
                crate::barwidgets::check_box(
                    ui,
                    &mut ignore_ws,
                    self.t("compare-ignore-whitespace", &[]),
                );
            });
        });
        let labels = crate::diffview::Labels {
            to_left: self.t("compare-to-left", &[]),
            to_right: right_editable.then(|| self.t("compare-to-right", &[])),
        };
        let action = crate::diffview::show(
            ui,
            &c.diff,
            &ltext,
            &rtext,
            p,
            self.settings.font_size,
            &labels,
        );
        if let Some(c) = self.compares.get_mut(&tab)
            && c.ignore_whitespace != ignore_ws
        {
            // Recompute on the next frame with the new option.
            c.ignore_whitespace = ignore_ws;
            c.revs = (Revision(u64::MAX), Revision(u64::MAX));
            ui.ctx().request_repaint();
            return true;
        }
        if let Some(a) = action {
            self.apply_hunk(tab, a, &ltext, &rtext);
        }
        true
    }

    /// Copy one hunk across, unless either side changed since the diff was
    /// computed (then the comparison refreshes instead).
    fn apply_hunk(&mut self, tab: TabId, a: crate::diffview::ApplyDir, ltext: &str, rtext: &str) {
        use crate::diffview::ApplyDir;
        let Some(c) = self.compares.get(&tab) else {
            return;
        };
        let left = c.left;
        let right = match &c.right {
            Side::Tab(id) => Some(*id),
            Side::Text { .. } => None,
        };
        let now = (
            self.tab_text(left).map(|t| t.0),
            match right {
                Some(id) => self.tab_text(id).map(|t| t.0),
                None => Some(Revision(0)),
            },
        );
        if now != (Some(c.revs.0), Some(c.revs.1)) {
            self.status = Some((self.t("compare-stale", &[]), true));
            return;
        }
        let (target, bytes, text, target_text) = match a {
            ApplyDir::ToLeft(h) => {
                let Some(h) = c.diff.hunks.get(h) else { return };
                (
                    left,
                    h.left_bytes.clone(),
                    &rtext[h.right_bytes.clone()],
                    ltext,
                )
            }
            ApplyDir::ToRight(h) => {
                let Some(h) = c.diff.hunks.get(h) else { return };
                let Some(right) = right else { return };
                (
                    right,
                    h.right_bytes.clone(),
                    &ltext[h.left_bytes.clone()],
                    rtext,
                )
            }
        };
        let start = target_text[..bytes.start].chars().count();
        let end = start + target_text[bytes.clone()].chars().count();
        let text = text.to_owned();
        if let Some(i) = self.ws.position(target) {
            let current = self.ws.active_index();
            self.ws.activate(i);
            self.editor_mut().replace_range(start..end, &text);
            self.ws.activate(current);
        }
    }

    fn is_markdown(ed: &Editor) -> bool {
        ed.file()
            .and_then(|f| f.path.extension())
            .and_then(|e| e.to_str())
            .is_some_and(|e| {
                matches!(
                    e.to_ascii_lowercase().as_str(),
                    "md" | "markdown" | "mdown" | "mkd"
                )
            })
    }

    /// What a pane showing this tab draws, the same in either pane.
    /// `width` is the pane's, when known: a narrow pane shows the source
    /// alone by default.
    fn pane_mode(&self, id: TabId, width: Option<f32>) -> PaneContent {
        let Some(i) = self.ws.position(id) else {
            return PaneContent::Editor;
        };
        let ed = &self.ws.tabs()[i].editor;
        let structured = Self::data_kind(ed).is_some() && self.structured.contains(&id);
        let md = Self::is_markdown(ed).then(|| self.tab_md_mode(id, width));
        pane_content(structured, md)
    }

    /// The Markdown mode of tab `id` with `width` for its columns
    /// (`md_mode`).
    fn tab_md_mode(&self, id: TabId, width: Option<f32>) -> MdMode {
        let large = self.md_auto_source.contains(&id) || self.md_over_split_limit(id);
        md_mode(self.md_modes.get(&id).copied(), large, width)
    }

    fn md_over_split_limit(&self, id: TabId) -> bool {
        self.ws.position(id).is_some_and(|i| {
            self.ws.tabs()[i].editor.document().rope().len_bytes() > DEFAULT_SPLIT_MAX_BYTES
        })
    }

    /// The content of one pane: `pane` is its slot (0 in a single area).
    /// Returns whether its editor was interacted with.
    fn pane_area(&mut self, ui: &mut egui::Ui, id: TabId, pane: usize) -> bool {
        // A Markdown tab that once goes above the limit stays the source.
        if !self.md_modes.contains_key(&id) && self.md_over_split_limit(id) {
            self.md_auto_source.insert(id);
        }
        let md_width = ui.available_width() - ui.spacing().item_spacing.x;
        if self.split.as_ref().is_none_or(|s| s.focused().slot == pane) {
            self.md_pane_width = Some(md_width);
        }
        match self.pane_mode(id, Some(md_width)) {
            PaneContent::Editor => self.editor_area(ui, id, pane),
            PaneContent::Preview => {
                self.preview_area(ui, id, pane);
                false
            }
            PaneContent::EditorAndPreview => {
                let mut touched = false;
                ui.columns(2, |cols| {
                    touched = self.editor_area(&mut cols[0], id, pane);
                    self.preview_area(&mut cols[1], id, pane);
                });
                touched
            }
            PaneContent::Structured => {
                self.structured_area(ui, id);
                // Tab past the grid's last cell: on to the next region (the
                // pane is drawn before it is listed, so it is the next one).
                if let Some(forward) = self.csv_grids.get_mut(&id).and_then(|g| g.leave.take()) {
                    // Shift+Tab before the first cell: the widget before
                    // the grid, as egui would.
                    if !forward {
                        self.focus.back_from = Some(grid_id(id));
                        ui.ctx().request_repaint();
                        return false;
                    }
                    let pane = Region::Pane(self.focus.now.panes.len());
                    let order = self.focus.order();
                    if let Some(r) = crate::focus::step(&order, Some(pane), forward) {
                        let entry = if forward {
                            FocusEntry::First
                        } else {
                            FocusEntry::Last
                        };
                        self.focus.go.get_or_insert((r, entry));
                    }
                }
                false
            }
        }
    }

    /// The widget that takes keyboard focus in a pane showing `id`.
    fn pane_entry(&self, id: TabId, slot: usize) -> Option<egui::Id> {
        match self.pane_mode(id, None) {
            PaneContent::Editor | PaneContent::EditorAndPreview => if slot == 0 {
                self.views.get(&id)
            } else {
                self.pane_views.get(&(slot, id))
            }
            .and_then(|v| v.widget_id),
            PaneContent::Preview => Some(preview_focus_id(id, slot)),
            PaneContent::Structured => {
                let ed = &self.ws.tabs()[self.ws.position(id)?].editor;
                Some(match Self::data_kind(ed) {
                    Some(DataKind::Csv | DataKind::Tsv) => grid_id(id),
                    _ => tree_id(id),
                })
            }
        }
    }

    /// Give the split pane in `slot` focus and make its tab active. Does
    /// nothing without a split.
    fn focus_pane(&mut self, slot: usize) {
        let Some(split) = &mut self.split else {
            return;
        };
        if let Some(i) = split.index_of_slot(slot)
            && i != split.focus()
        {
            split.set_focus(i);
            self.activate_focused_pane();
        }
    }

    /// Make the focused pane's tab the active tab.
    fn activate_focused_pane(&mut self) {
        let Some(split) = &self.split else {
            return;
        };
        if let Some(i) = self.ws.position(split.focused().tab) {
            self.ws.activate(i);
        }
    }

    /// Keep the split consistent with the tabs: the focused pane shows the
    /// active tab; a pane whose tab closed takes the active tab.
    fn sync_split(&mut self) {
        // A viewer tab is never placed in a pane (#187).
        if self.ws.active().viewer {
            return;
        }
        let active = self.ws.active().id;
        let Some(split) = &mut self.split else {
            return;
        };
        split.set_tab(split.focus(), active);
        for i in 0..split.len() {
            if split
                .get(i)
                .is_some_and(|p| self.ws.position(p.tab).is_none())
            {
                split.set_tab(i, active);
            }
        }
    }

    /// Add a pane next to the focused one. It starts with the tab after
    /// the active one, or the same document when only one is open; focus
    /// stays put.
    fn split_pane(&mut self, dir: Direction) {
        self.status = None;
        let active = self.ws.active().id;
        let i = self.ws.active_index();
        let other = self
            .ws
            .tabs()
            .get((i + 1) % self.ws.len())
            .map_or(active, |t| t.id);
        let split = self.split.get_or_insert_with(|| Panes::new(active));
        if !split.split(dir, other) {
            let msg = self.t("status-pane-limit", &[("max", MAX_PANES.into())]);
            self.status = Some((msg, false));
        }
        self.focus_active();
    }

    /// Close the focused split pane; the last one stays.
    fn close_pane(&mut self) {
        self.status = None;
        let Some(split) = &mut self.split else {
            return;
        };
        if let Some(closed) = split.close_focused()
            && closed.slot != 0
        {
            self.pane_views.retain(|(s, _), _| *s != closed.slot);
            self.md_synced.retain(|(_, s), _| *s != closed.slot);
            self.md_layout.retain(|(_, s), _| *s != closed.slot);
        }
        self.activate_focused_pane();
        if self.split.as_ref().is_some_and(|s| !s.is_split()) {
            self.split = None;
        }
        self.focus_active();
    }

    /// Focus the next (or previous) split pane.
    fn cycle_pane(&mut self, forward: bool) {
        self.status = None;
        let Some(split) = &mut self.split else {
            return;
        };
        if forward {
            split.focus_next();
        } else {
            split.focus_prev();
        }
        self.activate_focused_pane();
        self.focus_active();
    }

    /// Move keyboard focus into `region`: a listed stop at once; a region
    /// whose widgets are not listed through its edge stop, before the
    /// next regions are drawn.
    fn go_region(&mut self, region: Region, entry: FocusEntry) {
        let ctx = self.ctx.clone();
        let d = &self.focus.last;
        let target = match region {
            Region::Tabs => match entry {
                FocusEntry::First => d.tabs.first().copied(),
                FocusEntry::Last => d.tabs.last().copied(),
                FocusEntry::Main => d.active_tab.or_else(|| d.tabs.first().copied()),
            },
            Region::Status => match entry {
                FocusEntry::Last => d.status.last().copied(),
                FocusEntry::First | FocusEntry::Main => d.status.first().copied(),
            },
            // One Tab stop, the button last moved to (#548).
            Region::Toolbar => d.toolbar_current.or_else(|| d.toolbar.first().copied()),
            Region::Pane(n) => {
                let Some(pane) = d.panes.get(n).copied() else {
                    return;
                };
                self.focus_pane(pane.slot);
                // Tab: the pane's first widget (a grid's delimiter
                // buttons come before the grid); F6 and Shift+Tab: its
                // view.
                pane.entry.filter(|_| entry != FocusEntry::First)
            }
            Region::Sidebar => {
                self.sidebar.focus = true;
                self.folder
                    .root
                    .is_some()
                    .then_some(crate::sidebar::tree_id())
            }
            Region::Find | Region::Outline | Region::Folder => None,
        };
        match target {
            Some(id) => ctx.memory_mut(|m| m.request_focus(id)),
            // Before anything is drawn (next frame, or this one when
            // called from the frame start).
            None => {
                self.focus.pending = Some((region, entry));
                ctx.request_repaint();
            }
        }
    }

    /// F6 / Shift+F6: the next (previous) region.
    fn cycle_region(&mut self, forward: bool) {
        let ctx = self.ctx.clone();
        let current = ctx
            .memory(|m| m.focused())
            .and_then(|f| self.focus.region_of(&ctx, f));
        if let Some(r) = crate::focus::step(&self.focus.order(), current, forward) {
            self.go_region(r, FocusEntry::Main);
        }
    }

    /// Act on focus noted by an edge stop this frame.
    fn take_focus_go(&mut self) {
        if let Some((r, e)) = self.focus.go.take() {
            self.go_region(r, e);
        }
    }

    /// Before anything is drawn: Tab through the tab strip and the status
    /// bar in their visual order and out of them to the neighbouring
    /// region, and Escape from them back to the document.
    fn focus_frame_start(&mut self, ctx: &egui::Context) {
        let tab = self.focus.note_tab(ctx);
        // Ctrl+Shift+Tab switches tabs; egui on macOS would also take it
        // as Shift+Tab (it ignores Control there).
        if ctx.input(|i| {
            i.events.iter().any(|e| {
                matches!(e, egui::Event::Key { key: egui::Key::Tab, pressed: true, modifiers, .. }
                    if modifiers.ctrl || modifiers.command || modifiers.alt)
            })
        }) {
            ctx.memory_mut(|m| m.move_focus(egui::FocusDirection::None));
        }
        if self.dialog.is_some() {
            return;
        }
        let focused = ctx.memory(|m| m.focused());
        // The toolbar is one Tab stop (#548): Tab leaves it.
        if let (Some(forward), Some(f)) = (tab, focused)
            && self.focus.last.toolbar.contains(&f)
        {
            ctx.memory_mut(|m| m.move_focus(egui::FocusDirection::None));
            ctx.input_mut(|i| {
                i.consume_key(egui::Modifiers::SHIFT, egui::Key::Tab)
                    || i.consume_key(egui::Modifiers::NONE, egui::Key::Tab)
            });
            let order = self.focus.order();
            if let Some(next) = crate::focus::step(&order, Some(Region::Toolbar), forward) {
                let entry = if forward {
                    FocusEntry::First
                } else {
                    FocusEntry::Last
                };
                self.go_region(next, entry);
            }
        } else if let (Some(forward), Some(f)) = (tab, focused) {
            let d = &self.focus.last;
            let found = [(Region::Tabs, &d.tabs), (Region::Status, &d.status)]
                .into_iter()
                .find_map(|(r, stops)| {
                    stops
                        .iter()
                        .position(|s| *s == f)
                        .map(|k| (r, k, stops.clone()))
                });
            if let Some((region, k, stops)) = found {
                // egui would follow creation order: take the key over.
                ctx.memory_mut(|m| m.move_focus(egui::FocusDirection::None));
                ctx.input_mut(|i| {
                    i.consume_key(egui::Modifiers::SHIFT, egui::Key::Tab)
                        || i.consume_key(egui::Modifiers::NONE, egui::Key::Tab)
                });
                match crate::focus::stop_step(stops.len(), k, forward) {
                    Some(j) => ctx.memory_mut(|m| m.request_focus(stops[j])),
                    None => {
                        let order = self.focus.order();
                        if let Some(next) = crate::focus::step(&order, Some(region), forward) {
                            let entry = if forward {
                                FocusEntry::First
                            } else {
                                FocusEntry::Last
                            };
                            self.go_region(next, entry);
                        }
                    }
                }
            }
        }
        let escape = ctx.input(|i| i.key_pressed(egui::Key::Escape) && i.modifiers.is_none());
        let d = &self.focus.last;
        if let Some(f) = self.focus.prev_focus
            && escape
            && (d.status.contains(&f) || d.tabs.contains(&f) || d.toolbar.contains(&f))
        {
            if self.focus.popup_was_open {
                // Escape closed the button's menu: stay on the button.
                ctx.memory_mut(|m| m.request_focus(f));
            } else {
                self.focus_active();
            }
        }
    }

    /// Up to four panes, side by side or stacked, each showing its tab as
    /// the single area would. Interacting with a pane makes its tab
    /// active, so menus and shortcuts act on it. Dragging a divider resizes
    /// the panes on both sides; double-clicking it shares the space evenly.
    fn split_area(&mut self, ui: &mut egui::Ui) -> bool {
        self.sync_split();
        let Some(split) = self.split.clone() else {
            return false;
        };
        let p = theme::palette(ui.ctx());
        let area = ui.available_rect_before_wrap();
        let gap = ui.spacing().item_spacing.x.max(4.0);
        let focus_slot = split.focused().slot;
        let count = split.len();
        let mut touched = None;
        for (n, (pane, f)) in split.panes().zip(split.fractions()).enumerate() {
            let (id, slot) = (pane.tab, pane.slot);
            if self.ws.position(id).is_none() {
                continue;
            }
            let x = |t: f32| area.left() + t * area.width();
            let y = |t: f32| area.top() + t * area.height();
            // Leave half a gap on each inner edge.
            let inner = |t: f32| if t > 0.0 && t < 1.0 { gap / 2.0 } else { 0.0 };
            let rect = egui::Rect::from_min_max(
                egui::pos2(x(f.x0) + inner(f.x0), y(f.y0) + inner(f.y0)),
                egui::pos2(x(f.x1) - inner(f.x1), y(f.y1) - inner(f.y1)),
            );
            let mut child = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(rect)
                    .layout(egui::Layout::top_down_justified(egui::Align::LEFT)),
            );
            child.set_clip_rect(rect.intersect(ui.clip_rect()));
            // For screen readers: a group per pane, named by its place and
            // tab, holding what the pane shows.
            let tab_name = self
                .ws
                .position(id)
                .map(|i| self.name_of(&self.ws.tabs()[i].editor))
                .unwrap_or_default();
            let args = [
                ("pane", ((n + 1) as i64).into()),
                ("count", (count as i64).into()),
                ("name", tab_name.into()),
            ];
            let pane_name = self.t(
                if slot == focus_slot {
                    "a11y-pane-active"
                } else {
                    "a11y-pane"
                },
                &args,
            );
            child
                .ctx()
                .accesskit_node_builder(child.unique_id(), |node| {
                    node.set_role(egui::accesskit::Role::Group);
                    node.set_label(pane_name);
                    node.set_bounds(egui::accesskit::Rect {
                        x0: rect.min.x.into(),
                        y0: rect.min.y.into(),
                        x1: rect.max.x.into(),
                        y1: rect.max.y.into(),
                    });
                });
            self.pane_ax = Some(self.t("a11y-pane-editor", &args));
            // A click anywhere in the pane (preview, tree) focuses it.
            let pressed =
                child.input(|i| i.pointer.any_pressed()) && child.rect_contains_pointer(rect);
            let k = self.focus.now.panes.len();
            let used = child
                .push_id((id, slot), |ui| {
                    self.focus.edge(ui, Region::Pane(k), Edge::Head);
                    let used = self.pane_area(ui, id, slot);
                    self.focus.edge(ui, Region::Pane(k), Edge::Tail);
                    used
                })
                .inner;
            self.focus.now.panes.push(crate::focus::PaneStop {
                slot,
                entry: self.pane_entry(id, slot),
                rect,
            });
            self.pane_ax = None;
            // Drawn after the content so a filled preview cannot hide it.
            if slot == focus_slot {
                ui.painter().hline(
                    rect.x_range(),
                    rect.top() + 1.0,
                    egui::Stroke::new(2.0, p.accent),
                );
            }
            if used || (pressed && self.dialog.is_none()) {
                touched = Some(slot);
            }
        }
        // Dividers last, so they sit above the panes' edges and win the
        // pointer there.
        let interactive = self.dialog.is_none();
        for d in split.dividers() {
            let (along, across) = if d.vertical {
                (area.y_range(), area.x_range())
            } else {
                (area.x_range(), area.y_range())
            };
            let at = across.min + d.at * across.span();
            let (from, to) = (
                along.min + d.from * along.span(),
                along.min + d.to * along.span(),
            );
            // Stop half a gap short of a crossing divider.
            let trim = |t: f32| if t > 0.0 && t < 1.0 { gap / 2.0 } else { 0.0 };
            let span = egui::Rangef::new(from + trim(d.from), to - trim(d.to));
            let hit = DIVIDER_HIT.max(gap);
            let hit_rect = if d.vertical {
                egui::Rect::from_x_y_ranges(egui::Rangef::new(at - hit / 2.0, at + hit / 2.0), span)
            } else {
                egui::Rect::from_x_y_ranges(span, egui::Rangef::new(at - hit / 2.0, at + hit / 2.0))
            };
            let sense = if interactive {
                egui::Sense::click_and_drag()
            } else {
                egui::Sense::hover()
            };
            let resp = ui.interact(
                hit_rect,
                ui.make_persistent_id(("pane-divider", d.id)),
                sense,
            );
            // Only while the button is held: should a release go missing,
            // the divider must not keep following the pointer.
            let dragging = resp.dragged() && ui.input(|i| i.pointer.primary_down());
            let active = interactive && (resp.hovered() || dragging);
            if active {
                ui.ctx().set_cursor_icon(if d.vertical {
                    egui::CursorIcon::ResizeHorizontal
                } else {
                    egui::CursorIcon::ResizeVertical
                });
            }
            if resp.double_clicked() {
                if let Some(s) = &mut self.split {
                    s.reset_divider(d.id);
                }
            } else if dragging
                && let Some(pos) = resp.interact_pointer_pos()
                && let Some(s) = &mut self.split
            {
                let extent = across.span().max(1.0);
                let t = ((if d.vertical { pos.x } else { pos.y }) - across.min) / extent;
                let min = (MIN_PANE_PX / extent).clamp(0.05, 0.5);
                s.move_divider(d.id, t, min);
                ui.ctx().request_repaint();
            }
            let stroke = if active {
                egui::Stroke::new(2.0, p.accent)
            } else {
                egui::Stroke::new(1.0, p.border)
            };
            if d.vertical {
                ui.painter().vline(at, span, stroke);
            } else {
                ui.painter().hline(span, at, stroke);
            }
        }
        ui.advance_cursor_after_rect(area);
        if let Some(slot) = touched {
            self.status = None;
            self.focus_pane(slot);
        }
        true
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
            gutter: self.focus_mode.is_none(),
            spelling,
            spell_menu,
            minimap: self.settings.minimap && self.focus_mode.is_none(),
            words,
        };
        let highlights: &[std::ops::Range<usize>] = if self.find.open && active {
            &self.find.matches.ranges
        } else {
            &[]
        };
        let mut touched = false;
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
        if touched {
            self.status = None;
        }
        self.after_words(id, pane);
        if let Some(a) = spell_action {
            self.spell_action(id, a);
        }
        touched
    }

    /// The Markdown preview of a pane's tab, following that tab's caret.
    fn preview_area(&mut self, ui: &mut egui::Ui, id: TabId, pane: usize) {
        let Some(i) = self.ws.position(id) else {
            return;
        };
        let tab = &self.ws.tabs()[i];
        let rev = tab.editor.document().revision();
        let doc = tab.editor.document();
        let p = theme::palette(ui.ctx());
        if doc.rope().len_bytes() > preview::MAX_PREVIEW_BYTES {
            ui.colored_label(p.muted, self.t("preview-too-large", &[]));
            return;
        }
        // The first preview of a tab waits one frame, so the text it opens
        // with is on screen without the parse and layout (#364).
        if !self.md_cache.contains_key(&id) {
            let first = preview_focus_id(id, pane).with("deferred");
            if ui.ctx().data_mut(|d| d.get_temp::<()>(first).is_none()) {
                ui.ctx().data_mut(|d| d.insert_temp(first, ()));
                self.preview_waiting(ui, id, pane);
                ui.ctx().request_repaint();
                return;
            }
        }
        let Some((model, blocks, digest)) = self.md_model(id, true, true) else {
            // A large document's first parse is under way (#387).
            self.preview_waiting(ui, id, pane);
            return;
        };
        // A model the outline parsed has no digest yet.
        let digest = digest.unwrap_or_else(|| {
            let d = std::sync::Arc::new(preview::digest(&blocks, false));
            if let Some(m) = self.md_cache.get_mut(&id)
                && std::sync::Arc::ptr_eq(&m.1, &blocks)
            {
                m.2 = Some(d.clone());
            }
            d
        });
        let ed = &self.ws.tabs()[i].editor;
        let head = ed.selections().primary().head;
        let caret_line = text3_core::selection::line_col(ed.document().rope(), head).0 + 1;
        // The caret's block when its line changed; while an older text's
        // model is shown, once the current one is in (its blocks' lines
        // are the caret's).
        let current = model == rev;
        let scroll = current && self.md_synced.get(&(id, pane)) != Some(&caret_line);
        // An anchor click scrolls once, on the next frame, in the focused
        // pane (the one clicked).
        let focused = self.split.as_ref().is_none_or(|s| s.focused().slot == pane);
        let anchor = if focused {
            self.md_anchor.remove(&id)
        } else {
            None
        };
        let mut event = None;
        if current {
            self.md_synced.insert((id, pane), caret_line);
        }
        let l10n = &self.l10n;
        let untranslated = |key: &str| tr(l10n, key, &[]);
        let doc_dir = ed
            .file()
            .and_then(|f| f.path.parent().map(std::path::Path::to_path_buf));
        let ctx = ui.ctx().clone();
        self.ctx = ctx.clone();
        let images = &self.images;
        let allowed = &self.allowed_image_dirs;
        let image = |url: &str| {
            use crate::imagecache::ImageView;
            use text3_app::images::ImageSource;
            match text3_app::images::resolve(url, doc_dir.as_deref()) {
                ImageSource::Local(path) => images.borrow_mut().get(&ctx, &path),
                ImageSource::Outside(path) if allowed.iter().any(|d| path.starts_with(d)) => {
                    images.borrow_mut().get(&ctx, &path)
                }
                ImageSource::Outside(path) => {
                    ImageView::Ask(path.parent().map(Path::to_path_buf).unwrap_or(path))
                }
                ImageSource::Remote => ImageView::Note("image-remote"),
                ImageSource::Blocked => ImageView::Note("image-blocked"),
            }
        };
        self.images.borrow_mut().poll(&ctx);
        let format = |id: &str, args: &[(&str, FluentValue<'_>)]| tr(l10n, id, args);
        let style = preview::Style {
            p,
            size: self.settings.font_size + 1.0,
            untranslated: &untranslated,
            format: &format,
            image: &image,
            generation: self.md_generation(),
            print: None,
        };
        // Focusable as a whole (Tab, F6), so a preview-only pane has a
        // keyboard stop; links inside follow it.
        let region = egui::UiBuilder::new()
            .scope_id(preview_focus_id(id, pane))
            .sense(egui::Sense::focusable_noninteractive())
            .accessibility_role(egui::accesskit::Role::Document)
            .accessibility_label(tr(l10n, "view-markdown-preview", &[]));
        let shown = ui.scope_builder(region, |ui| {
            egui::Frame::NONE
                .fill(p.canvas)
                .inner_margin(egui::Margin::symmetric(24, 16))
                .show(ui, |ui| {
                    let layout = self.md_layout.entry((id, pane)).or_default();
                    // Not animated: a page key moves the view in the pass
                    // that takes it, so the offset the preview keeps its
                    // blocks in place with (`take_scroll`) includes it.
                    let mut area = egui::ScrollArea::vertical()
                        .id_salt(("md-preview", id))
                        .auto_shrink(false)
                        .animated(false);
                    if let Some(y) = layout.take_scroll() {
                        area = area.vertical_scroll_offset(y);
                    }
                    let scrolled = area.show_viewport(ui, |ui, viewport| {
                        ui.set_max_width(760.0_f32.min(ui.available_width()));
                        // Page keys with the preview or a link in it
                        // focused (#216), judged by last frame's
                        // content rectangle. The caret does not move,
                        // so the caret sync leaves the new position.
                        let content_id = preview_focus_id(id, pane).with("content");
                        let content: Option<egui::Rect> = ui.ctx().data(|d| d.get_temp(content_id));
                        let layer = ui.layer_id();
                        let focus_in = ui.ctx().memory(|m| m.focused()).is_some_and(|f| {
                            f == preview_focus_id(id, pane)
                                || ui.ctx().read_response(f).is_some_and(|r| {
                                    r.layer_id == layer
                                        && content.is_some_and(|c| c.contains(r.rect.center()))
                                })
                        });
                        if focus_in
                            && let Some(n) = crate::pagekeys::take_where(ui, |n| {
                                use crate::pagekeys::Nav;
                                matches!(n, Nav::PageUp | Nav::PageDown)
                                    || n.document_edge().is_some()
                            })
                        {
                            let line_h = ui.text_style_height(&egui::TextStyle::Body);
                            crate::pagekeys::scroll(ui, n, line_h);
                        }
                        event = preview::show(
                            ui,
                            &blocks,
                            &digest,
                            layout,
                            viewport,
                            &style,
                            caret_line,
                            scroll,
                            anchor.as_deref(),
                        );
                        let rect = ui.min_rect();
                        ui.ctx().data_mut(|d| d.insert_temp(content_id, rect));
                    });
                    layout.scrolled(scrolled.state.clamped_offset().y);
                    #[cfg(test)]
                    ui.ctx().data_mut(|d| {
                        let key = preview_focus_id(id, pane).with("offset");
                        d.insert_temp(key, scrolled.state.clamped_offset().y);
                    });
                });
        });
        self.md_speaks = self
            .md_layout
            .get(&(id, pane))
            .is_some_and(preview::Layout::speaks);
        // The whole preview is one stop: its ring goes inside the pane.
        theme::own_focus_ring(ui, preview_focus_id(id, pane), shown.response.rect);
        if event.is_some() {
            // Links resolve against the active tab: the clicked pane's.
            self.focus_pane(pane);
        }
        match event {
            Some(preview::Event::LinkClicked(url)) => self.follow_link(&url),
            Some(preview::Event::AllowImages(dir)) => self.allow_images(dir),
            None => {}
        }
    }

    /// The preview pane before its first model is in: empty, but the same
    /// focusable document region, so keyboard focus given to the preview
    /// (Tab, F6, a preview-only tab) stays there until it is drawn.
    fn preview_waiting(&self, ui: &mut egui::Ui, id: TabId, pane: usize) {
        let p = theme::palette(ui.ctx());
        let region = egui::UiBuilder::new()
            .scope_id(preview_focus_id(id, pane))
            .sense(egui::Sense::focusable_noninteractive())
            .accessibility_role(egui::accesskit::Role::Document)
            .accessibility_label(self.t("view-markdown-preview", &[]));
        let shown = ui.scope_builder(region, |ui| {
            let rect = ui.available_rect_before_wrap();
            ui.painter().rect_filled(rect, 0.0, p.canvas);
            ui.allocate_rect(rect, egui::Sense::hover());
        });
        theme::own_focus_ring(ui, preview_focus_id(id, pane), shown.response.rect);
    }

    /// The parsed Markdown of tab `id` and the revision it was parsed at:
    /// the current text's, parsed here if need be (with the layout's
    /// digest when `digest`). With `stale_ok`, a document of
    /// [`BACKGROUND_FROM`](crate::mdparse::BACKGROUND_FROM) bytes or more
    /// that has a model keeps it while its new text is parsed off the UI
    /// thread (#435); the worker asks for a frame when it is done, and the
    /// newer model replaces it here. Such a document without a model has
    /// none (`None`) until its first parse comes in the same way (#387).
    fn md_model(&mut self, id: TabId, stale_ok: bool, digest: bool) -> Option<MdModel> {
        match self.md_parser.as_ref().map(|p| p.poll()) {
            Some(Some(parsed)) => self.take_parsed(parsed),
            Some(None) => self.lose_md_parser(),
            None => {}
        }
        let doc = self.ws.tabs()[self.ws.position(id)?].editor.document();
        let rev = doc.revision();
        let mut lost = false;
        let model = self.md_cache.get(&id);
        if let Some(model) = model
            && model.0 == rev
        {
            return Some(model.clone());
        }
        // A large document's first model is parsed off the UI thread too
        // (50 ms at 2 MiB, #387): until it is in, there is none.
        if stale_ok
            && model.is_none_or(|m| m.0 < rev)
            && doc.rope().len_bytes() >= crate::mdparse::BACKGROUND_FROM
        {
            if self.md_parser.is_none() && !self.md_parser_lost {
                let ctx = self.ctx.clone();
                self.md_parser = crate::mdparse::MdParser::start(move || ctx.request_repaint());
            }
            if let Some(parser) = &self.md_parser {
                parser.speak(self.md_speaks);
                if self.md_requested.get(&(id, false)) == Some(&rev)
                    || parser.submit(id, rev, doc.rope().clone(), false)
                {
                    self.md_requested.insert((id, false), rev);
                    return model.cloned();
                }
                lost = true;
            }
        }
        if lost {
            self.lose_md_parser();
        }
        let doc = self.ws.tabs()[self.ws.position(id)?].editor.document();
        let blocks = text3_markdown::parse(&doc.text());
        let digest = digest.then(|| std::sync::Arc::new(preview::digest(&blocks, false)));
        let model = (rev, std::sync::Arc::new(blocks), digest);
        self.keep_model(id, model.clone());
        Some(model)
    }

    /// Have the active tab's headings at `key` made off the UI thread while
    /// its older ones stay. Whether that is under way: false when there
    /// are no older headings of the tab or no worker.
    fn outline_later(&mut self, key: (TabId, Revision)) -> bool {
        let (id, rev) = key;
        if let Some(parsed) = self.md_parser.as_ref().map(|p| p.poll()) {
            match parsed {
                Some(parsed) => self.take_parsed(parsed),
                None => self.lose_md_parser(),
            }
        }
        if self.headings.as_ref().is_some_and(|(k, _)| *k == key) {
            return true;
        }
        let older = self
            .headings
            .as_ref()
            .is_some_and(|((t, r), _)| *t == id && *r < rev);
        if !older {
            return false;
        }
        if self.md_parser.is_none() && !self.md_parser_lost {
            let ctx = self.ctx.clone();
            self.md_parser = crate::mdparse::MdParser::start(move || ctx.request_repaint());
        }
        let Some(parser) = &self.md_parser else {
            return false;
        };
        let rope = self.editor().document().rope().clone();
        if self.md_requested.get(&(id, true)) == Some(&rev) || parser.submit(id, rev, rope, true) {
            self.md_requested.insert((id, true), rev);
            return true;
        }
        self.lose_md_parser();
        false
    }

    /// The worker died (a parser panic): parse in place from now on.
    fn lose_md_parser(&mut self) {
        eprintln!("text3: background Markdown parsing stopped; parsing in place");
        self.md_parser = None;
        self.md_parser_lost = true;
        self.md_requested.clear();
    }

    /// Keep the worker's results that are newer than what their tab has:
    /// never an older model over a newer one (a parse in place may have
    /// overtaken the worker), and nothing for closed tabs.
    fn take_parsed(&mut self, parsed: Vec<crate::mdparse::Parsed>) {
        use crate::mdparse::Content;
        for r in parsed {
            if self.ws.position(r.tab).is_none() {
                continue;
            }
            match r.content {
                Content::Model { blocks, digest } => {
                    let newer = self
                        .md_cache
                        .get(&r.tab)
                        .is_none_or(|(rev, ..)| *rev < r.revision);
                    if newer {
                        self.keep_model(r.tab, (r.revision, blocks, Some(digest)));
                    }
                }
                // Headings for the outline alone: kept when they are the
                // active tab's and newer than its headings.
                Content::Outline(outline) => {
                    if self
                        .headings
                        .as_ref()
                        .is_some_and(|((t, rev), _)| *t == r.tab && *rev < r.revision)
                    {
                        self.headings = Some(((r.tab, r.revision), outline));
                    }
                }
            }
        }
    }

    /// Make `model` tab `id`'s; the model it replaces is freed on the
    /// worker thread when there is one.
    fn keep_model(&mut self, id: TabId, model: MdModel) {
        let old = self.md_cache.insert(id, model);
        if let (Some(old), Some(parser)) = (old, &self.md_parser) {
            parser.retire(old);
        }
    }

    /// What else sizes preview blocks: the interface language and the
    /// installed fonts (#387).
    fn md_generation(&self) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut h = std::hash::DefaultHasher::new();
        self.l10n.locale().hash(&mut h);
        FONTS_GENERATION
            .load(std::sync::atomic::Ordering::Relaxed)
            .hash(&mut h);
        h.finish()
    }

    /// Show the preview's images from `dir` (for this session).
    fn allow_images(&mut self, dir: std::path::PathBuf) {
        self.allowed_image_dirs.push(dir);
        self.md_layout
            .values_mut()
            .for_each(preview::Layout::forget_images);
    }

    /// Act on a link clicked in the preview. Web links need confirmation;
    /// local files open in a tab; anchors scroll; everything else is refused.
    fn follow_link(&mut self, url: &str) {
        use text3_markdown::LinkKind;
        match text3_markdown::classify_link(url) {
            LinkKind::External => self.dialog = Some(Dialog::OpenLink(url.trim().to_owned())),
            LinkKind::Anchor => {
                let id = self.ws.active().id;
                self.md_anchor
                    .insert(id, url.trim().trim_start_matches('#').to_owned());
            }
            LinkKind::Relative => {
                let target = url
                    .split(['#', '?'])
                    .next()
                    .unwrap_or("")
                    .replace("%20", " ");
                let base = self
                    .editor()
                    .file()
                    .and_then(|f| f.path.parent().map(std::path::Path::to_path_buf));
                match base.map(|b| b.join(&target)).filter(|p| p.is_file()) {
                    Some(path) => self.open(&path),
                    None => {
                        let msg = self.t("link-not-found", &[("target", target.into())]);
                        self.status = Some((msg, true));
                    }
                }
            }
            LinkKind::Blocked => self.status = Some((self.t("link-blocked", &[]), true)),
        }
    }

    /// Language of a tab: the user's choice, else the file name (a user
    /// language's file names and extensions first, #467), else the first
    /// line of the text.
    fn language(&self, id: TabId, ed: &Editor) -> Option<Language> {
        if let Some(choice) = self.lang_override.get(&id) {
            return choice.clone();
        }
        self.detected_language(ed)
    }

    /// The language automatic detection gives a tab.
    fn detected_language(&self, ed: &Editor) -> Option<Language> {
        let path = ed.file().map(|f| f.path.as_path());
        if let Some(u) = path.and_then(|p| text3_language::user::detect(&self.user_langs.list, p)) {
            return Some(Language::User(u.clone()));
        }
        path.and_then(Lang::from_path)
            .or_else(|| {
                let rope = ed.document().rope();
                let end = rope.len_chars().min(512);
                Lang::from_content(&rope.slice(..end).to_string())
            })
            .map(Language::Builtin)
    }

    /// Ask for highlighting of the tab in every shown pane (the active tab
    /// without a split) if its text changed, and collect finished results.
    /// The worker wakes the window with each result, so no frames are
    /// asked for while a tab waits (#512).
    fn update_syntax(&mut self, ctx: &egui::Context) {
        let done = self
            .syntax
            .as_mut()
            .map(SyntaxWorker::poll)
            .unwrap_or_default();
        for h in done {
            self.take_highlight(h);
        }
        // The active tab and, while the split is shown, the other panes'
        // tabs: a pane that never had focus, as after a restored split, is
        // coloured too (#426). Each tab is requested once per revision, so
        // typing in one pane costs the others nothing. The worker takes
        // the requests in no particular order.
        let mut shown = [self.ws.active().id; MAX_PANES + 1];
        let mut count = 1;
        let split_shown = self.focus_mode.is_none() && !self.ws.active().viewer;
        for pane in self
            .split
            .iter()
            .filter(|_| split_shown)
            .flat_map(|s| s.panes())
        {
            if !shown[..count].contains(&pane.tab) {
                shown[count] = pane.tab;
                count += 1;
            }
        }
        for &id in &shown[..count] {
            self.request_syntax(ctx, id);
        }
        // Their analyses stay with the worker whatever their size (#570);
        // after the requests, which start the worker if needed.
        if let Some(worker) = &mut self.syntax {
            worker.set_shown(&shown[..count]);
        }
    }

    /// Ask for highlighting of tab `id` if its text changed since the last
    /// request, starting the worker (woken frames come from `ctx`) if
    /// needed. Whether it is waiting for spans of its current text: never
    /// without a language, above [`MAX_BYTES`] or once the worker has
    /// stopped, which stay plain.
    fn request_syntax(&mut self, ctx: &egui::Context, id: TabId) -> bool {
        let Some(i) = self.ws.position(id) else {
            return false;
        };
        let tab = &self.ws.tabs()[i];
        let rev = tab.editor.document().revision();
        let too_big = tab.editor.document().rope().len_bytes() > MAX_BYTES;
        let stopped = self.syntax.as_ref().is_some_and(SyntaxWorker::stopped);
        let lang = if too_big || stopped {
            None
        } else {
            self.language(id, &tab.editor)
        };
        let asked = self.requested.get(&id).copied();
        let latest = match (lang, asked) {
            (None, _) => None,
            (Some(_), Some(a)) if a.revision == rev => Some(a.seq),
            (Some(lang), _) => {
                let rope = self.ws.tabs()[i].editor.document().rope().clone();
                let worker = self.syntax.get_or_insert_with(|| {
                    let ctx = ctx.clone();
                    SyntaxWorker::start(move || ctx.request_repaint())
                });
                // `None`: the worker has stopped (above `MAX_BYTES`
                // is not asked for).
                let seq = worker.submit(id, rev, lang, rope);
                if let Some(seq) = seq {
                    self.requested.insert(id, SyntaxAsk { revision: rev, seq });
                }
                seq
            }
        };
        let Some(latest) = latest else {
            // Plain: without a syntax tree, folding goes by indentation.
            if let Some(t) = self.ws.tab_mut(i) {
                t.editor.clear_syntax_folds();
            }
            self.spans.remove(&id);
            // Asked again from scratch if the tab gains a language at
            // this revision (saved as `.txt`, then as `.rs`).
            self.requested.remove(&id);
            return false;
        };
        // Waiting until the latest request's result is in (the spans
        // shown meanwhile are older ones); the worker wakes the window.
        !self.spans.get(&id).is_some_and(|(s, _)| *s == latest)
    }

    /// Use a finished highlight while its tab has a request out. A tab
    /// highlighted again ([`Self::highlight_again`]) has none until the
    /// next frame sends one, and that frame reads the finished results
    /// first: those queued for the old language are dropped (#509). The
    /// worker sends results in the order it makes them, so any later one
    /// is soon replaced by the latest request's.
    fn take_highlight(&mut self, h: Highlighted) {
        if !self.requested.contains_key(&h.tab) {
            return;
        }
        if let Some(t) = self.ws.position(h.tab).and_then(|i| self.ws.tab_mut(i)) {
            t.editor.set_syntax_folds(h.revision, h.folds);
        }
        self.spans.insert(h.tab, (h.seq, h.spans));
    }

    /// Highlight tab `id` again on the next frame although its text is the
    /// same: its language, or the language's rules, changed. The old spans
    /// and syntax folds stay until the new ones arrive (no plain frame, no
    /// folds jumping open); results already queued for the old language
    /// are dropped, and the worker wakes the window when the new result
    /// is in.
    pub(super) fn highlight_again(&mut self, id: TabId) {
        self.requested.remove(&id);
    }

    /// The toolbar row (#548), when shown: above the sidebar and the tabs,
    /// under the menu bar (the title bar on macOS). Hidden, it costs one
    /// check: its items are worked out only while it is shown.
    fn toolbar_row(&mut self, ui: &mut egui::Ui) {
        use crate::toolbarview::{Event, Slot, Strings};
        if !self.settings.toolbar_visible {
            return;
        }
        let fresh = self
            .toolbar_slots
            .as_ref()
            .is_some_and(|(from, _)| *from == self.settings.toolbar_items);
        if !fresh {
            let list = self
                .settings
                .toolbar_items
                .clone()
                .unwrap_or_else(toolbar_defaults);
            let slots = text3_app::toolbar::bar(&list, toolbar_knows)
                .into_iter()
                .map(|i| {
                    let slot = match MenuAction::from_id(&list[i]) {
                        Some(a) => Slot::Command(a),
                        None => Slot::Separator,
                    };
                    (i, slot)
                })
                .collect();
            self.toolbar_slots = Some((self.settings.toolbar_items.clone(), slots));
        }
        let slots = self
            .toolbar_slots
            .as_ref()
            .map(|(_, s)| s.clone())
            .unwrap_or_default();
        // Hidden while it has nothing to show.
        if slots.is_empty() {
            return;
        }
        let strings = Strings {
            name: self.t("a11y-toolbar", &[]),
            more: self.t("toolbar-more", &[]),
            customize: self.t("toolbar-customize", &[]),
            hide: self.t("toolbar-hide", &[]),
            remove: self.t("toolbar-remove-item", &[]),
        };
        // A press or click on the row leaves the keyboard focus where it
        // is (the editor, typically), so typing goes on after a click and
        // a command sees the focus a menu would: nothing gives it up this
        // frame. Judged by the row's place in the last frame.
        let last = self
            .focus
            .last
            .rects
            .iter()
            .find(|(r, _)| *r == Region::Toolbar);
        let ours = last.is_some_and(|(_, rect)| {
            ui.input(|i| {
                let inside = |p: Option<egui::Pos2>| p.is_some_and(|p| rect.contains(p));
                (i.pointer.any_pressed() && inside(i.pointer.press_origin()))
                    || (i.pointer.any_released() && inside(i.pointer.latest_pos()))
            })
        });
        if ours && self.toolbar_surrender.is_none() {
            let rule = ui.ctx().options(|o| o.input_options.surrender_focus_on);
            self.toolbar_surrender = Some(rule);
            ui.ctx().options_mut(|o| {
                o.input_options.surrender_focus_on = egui::SurrenderFocusOn::Never
            });
        }
        let mut bar = std::mem::take(&mut self.toolbar);
        let (mut event, mut drawn) = (None, Default::default());
        let r = egui::Panel::top("toolbar")
            .frame(egui::Frame::NONE)
            .show(ui, |ui| {
                let label = |id: &str| self.t(id, &[]);
                let state = |a| self.item_state(a);
                (event, drawn) = bar.show(
                    ui,
                    &self.settings.toolbar_appearance,
                    &slots,
                    &strings,
                    &label,
                    &state,
                    &self.settings.keymap,
                );
            });
        self.toolbar = bar;
        let drawn: crate::toolbarview::Drawn = drawn;
        let rect = r.response.rect;
        self.focus.now.layout.toolbar = true;
        self.focus.now.toolbar = drawn.stops;
        self.focus.now.toolbar_current = drawn.current;
        self.focus.now.rects.push((Region::Toolbar, rect));
        let ctx = ui.ctx().clone();
        // Waiting to quit (#615): commands are gated in `dispatch` (and
        // shown disabled); the toolbar's own changes wait too.
        if self.quit_wait.is_some() && !matches!(event, Some(Event::Run(_))) {
            event = None;
        }
        match event {
            // From More (⋯) the focus went to the menu: back to the
            // document unless the command moved it (as from the palette).
            Some(Event::Run(action)) => {
                self.dispatch(action, &ctx);
                self.refocus = true;
            }
            Some(Event::Customize) => {
                self.settings_open = true;
                self.settings_tab = SettingsTab::Toolbar;
                self.settings_focus = true;
            }
            Some(Event::Appearance(display, large)) => {
                self.settings.toolbar_appearance.display = display;
                self.settings.toolbar_appearance.large = large;
                self.save_settings();
            }
            Some(Event::Hide) => {
                self.settings.toolbar_visible = false;
                self.save_settings();
                self.refocus = true;
            }
            Some(Event::Remove(i)) => {
                let list = self
                    .settings
                    .toolbar_items
                    .get_or_insert_with(toolbar_defaults);
                if i < list.len() {
                    list.remove(i);
                }
                self.save_settings();
                self.refocus = true;
            }
            None => {}
        }
    }

    /// Add to toolbar (#548): every command in the palette; the chosen
    /// one goes after the selected row of Settings › Toolbar, or its row
    /// is selected when it is already there.
    fn toolbar_add_palette(&mut self, ctx: &egui::Context) {
        let items = self
            .settings
            .toolbar_items
            .clone()
            .unwrap_or_else(toolbar_defaults);
        let on = self.t("palette-on-toolbar", &[]);
        let entries: Vec<Entry> = MenuAction::ALL
            .into_iter()
            .filter(|a| a.available())
            .map(|a| Entry {
                action: a,
                label: crate::toolbarview::plain_label(&self.t(a.label_id(), &[])),
                shortcut: if text3_app::toolbar::contains(&items, a.command_id()) {
                    on.clone()
                } else {
                    a.shortcut(&self.settings.keymap)
                        .map(|s| ctx.format_shortcut(&s))
                        .unwrap_or_default()
                },
                enabled: true,
            })
            .collect();
        let hint = self.t("palette-add-to-toolbar", &[]);
        self.palette.notes = true;
        let chosen = self.palette.show(ctx, &entries, &hint);
        self.palette.notes = false;
        if let Some(a) = chosen {
            let defaults = toolbar_defaults();
            self.toolbar_page.add(
                &mut self.settings.toolbar_items,
                &defaults,
                &toolbar_knows,
                a.command_id(),
            );
            self.save_settings();
        } else if !self.palette.open {
            self.toolbar_page.focus_list = true;
        }
    }

    /// Whether tab `id` shows the finished highlighting of its current
    /// text: the result of the latest request, made at this revision, is
    /// in. The workload driver waits for it (#600); nothing else reads it.
    pub(super) fn highlighted(&self, id: TabId) -> bool {
        let Some(tab) = self.ws.position(id).map(|i| &self.ws.tabs()[i]) else {
            return false;
        };
        let rev = tab.editor.document().revision();
        self.requested.get(&id).is_some_and(|a| {
            a.revision == rev && self.spans.get(&id).is_some_and(|(s, _)| *s == a.seq)
        })
    }

    /// What the menus show for `action` this frame (#188).
    fn item_state(&self, action: MenuAction) -> menu::ItemState {
        let id = self.ws.active().id;
        let ed = self.editor();
        let markdown = Self::is_markdown(ed);
        // As the focused pane was last drawn, else the window's width.
        let width = self
            .md_pane_width
            .unwrap_or_else(|| self.ctx.content_rect().width());
        let md = self.tab_md_mode(id, Some(width));
        let (indent_tabs, indent_width) = self.indent_of(id);
        let checked = match action {
            MenuAction::WordWrap => self.settings.word_wrap,
            MenuAction::CheckSpelling => self.spell_enabled(id),
            MenuAction::Minimap => self.settings.minimap,
            MenuAction::Toolbar => self.settings.toolbar_visible,
            MenuAction::Outline => self.outline_open,
            MenuAction::FolderSidebar => self.settings.sidebar_open,
            MenuAction::StructuredView => {
                Self::data_kind(ed).is_some() && self.structured.contains(&id)
            }
            MenuAction::PinTab => self.ws.active().pinned,
            MenuAction::DistractionFree => self.focus_mode.is_some(),
            MenuAction::LogFollow => self.logs.get(&id).is_some_and(|l| l.follow),
            MenuAction::CompareIgnoreWhitespace => {
                self.compares.get(&id).is_some_and(|c| c.ignore_whitespace)
            }
            // Not Markdown: all three off (and disabled).
            MenuAction::MarkdownSource => markdown && md == MdMode::Source,
            MenuAction::MarkdownSplit => markdown && md == MdMode::Split,
            MenuAction::MarkdownPreview => markdown && md == MdMode::Preview,
            // Mixed endings: neither is checked.
            MenuAction::ToLf => matches!(ed.line_ending(), LineEnding::Lf | LineEnding::None),
            MenuAction::ToCrLf => ed.line_ending() == LineEnding::CrLf,
            MenuAction::IndentDefault => !self.indent_override.contains_key(&id),
            MenuAction::IndentSpaces => !indent_tabs,
            MenuAction::IndentTabs => indent_tabs,
            MenuAction::IndentWidth2 => indent_width == 2,
            MenuAction::IndentWidth4 => indent_width == 4,
            MenuAction::IndentWidth8 => indent_width == 8,
            _ => false,
        };
        let label_id = match action {
            MenuAction::RecordMacro if ed.is_recording() => "menu-stop-macro",
            MenuAction::RecordMacro => "menu-record-macro",
            MenuAction::ToLf => "menu-line-ending-lf",
            MenuAction::ToCrLf => "menu-line-ending-crlf",
            a => a.label_id(),
        };
        menu::ItemState {
            enabled: self.enabled(action),
            checked,
            label_id,
        }
    }

    fn enabled(&self, action: MenuAction) -> bool {
        if self.quit_wait.is_some() && !quit_wait::allowed_while_quitting(action) {
            return false;
        }
        let doc = self.editor().document();
        if self.ws.active().viewer && !self.viewer_allows(action) {
            return false;
        }
        self.dialog.is_none()
            && match action {
                MenuAction::Undo => doc.can_undo(),
                MenuAction::Redo => doc.can_redo(),
                MenuAction::Cut | MenuAction::Copy => self.editor().copy().is_some(),
                MenuAction::NextTab | MenuAction::PrevTab => self.ws.len() > 1,
                MenuAction::MoveTabLeft | MenuAction::MoveTabRight => {
                    let i = self.ws.active_index();
                    let to = if matches!(action, MenuAction::MoveTabLeft) {
                        i.checked_sub(1)
                    } else {
                        Some(i + 1).filter(|&t| t < self.ws.len())
                    };
                    // Pinned and unpinned tabs stay in their own groups.
                    to.is_some_and(|t| self.ws.tabs()[t].pinned == self.ws.tabs()[i].pinned)
                }
                MenuAction::MarkdownSource
                | MenuAction::MarkdownSplit
                | MenuAction::MarkdownPreview => Self::is_markdown(self.editor()),
                MenuAction::StructuredView => Self::data_kind(self.editor()).is_some(),
                MenuAction::ReopenWithEncoding => self.editor().file().is_some(),
                MenuAction::LocalHistory => {
                    self.editor().file().is_some() && self.history.is_some()
                }
                MenuAction::ClearHistory => self.history.is_some(),
                MenuAction::OpenLanguagesFolder => self.settings_dir.is_some(),
                MenuAction::GoToHeading => Self::is_markdown(self.editor()),
                // Not in the grid or tree (F2 edits a cell there) nor in a
                // preview on its own.
                MenuAction::ToggleBookmark
                | MenuAction::NextBookmark
                | MenuAction::PrevBookmark
                | MenuAction::GoToBookmark
                | MenuAction::ClearBookmarks => matches!(
                    self.pane_mode(self.ws.active().id, None),
                    PaneContent::Editor | PaneContent::EditorAndPreview
                ),
                // Markdown source only, not the preview on its own.
                MenuAction::MdBold
                | MenuAction::MdItalic
                | MenuAction::MdCode
                | MenuAction::MdLink
                | MenuAction::MdHeading
                | MenuAction::MdBullet
                | MenuAction::MdNumbered
                | MenuAction::MdTask
                | MenuAction::MdQuote => {
                    Self::is_markdown(self.editor())
                        && self.tab_md_mode(self.ws.active().id, None) != MdMode::Preview
                }
                MenuAction::CompareSaved
                | MenuAction::Revert
                | MenuAction::CopyPath
                | MenuAction::Reveal => self.tab_path(self.ws.active().id).is_some(),
                MenuAction::PlayMacro | MenuAction::PlayMacroTimes => {
                    !self.macro_cmds.is_empty() && !self.editor().is_recording()
                }
                MenuAction::SaveMacro | MenuAction::PlaySavedMacro => !self.editor().is_recording(),
                MenuAction::UnpinTab => self.ws.active().pinned,
                MenuAction::NextSpellingError | MenuAction::PrevSpellingError => {
                    self.spell_enabled(self.ws.active().id)
                }
                MenuAction::LogFollow => self.active_log().is_some(),
                MenuAction::Print => menu::prints() && !self.printing() && !self.ws.active().viewer,
                MenuAction::ExportPdf => {
                    menu::exports() && !self.printing() && !self.ws.active().viewer
                }
                MenuAction::CompareIgnoreWhitespace => {
                    self.compares.contains_key(&self.ws.active().id)
                }
                _ => true,
            }
    }

    /// Whether a text field other than the editor has keyboard focus. The
    /// CSV grid's own focus (not its cell editor) counts as the editor, so
    /// undo and redo reach the document.
    fn text_field_focused(&self, ctx: &egui::Context) -> bool {
        let active = self.ws.active().id;
        let editor = self.views.get(&active).and_then(|v| v.widget_id);
        ctx.memory(|m| m.focused())
            .is_some_and(|f| Some(f) != editor && f != grid_id(active) && f != tree_id(active))
    }

    fn dispatch(&mut self, action: MenuAction, ctx: &egui::Context) {
        // Native menu accelerators can bypass egui's raw key events.
        for view in self.views.values_mut().chain(self.pane_views.values_mut()) {
            view.end_column_mode();
        }
        if self.dialog.is_some() {
            return;
        }
        // Settings › Toolbar's list has the focus: its keys are its own,
        // also when a native menu's key equivalent brings them here (macOS
        // Option+Up would move a line in the document). Handed to the list.
        if ctx.memory(|m| m.focused()) == Some(crate::toolbarview::list_id())
            && let Some(s) = action
                .shortcut(&self.settings.keymap)
                .filter(|s| crate::toolbarview::is_list_key(s.logical_key))
        {
            ctx.input_mut(|i| {
                i.events.push(egui::Event::Key {
                    key: s.logical_key,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: s.modifiers,
                })
            });
            return;
        }
        if self.quit_wait.is_some() && !quit_wait::allowed_while_quitting(action) {
            return;
        }
        if self.ws.active().viewer {
            if !self.viewer_allows(action) {
                return;
            }
            // Find in a log tab is its filter field.
            if action == MenuAction::Find {
                ctx.memory_mut(|m| m.request_focus(log_filter_id()));
                return;
            }
        }
        // Menu shortcuts reach us even when a field like the find bar has
        // focus: hand clipboard and undo there instead of to the document.
        if self.text_field_focused(ctx) {
            use egui::{Event, Key, Modifiers};
            let key = |key, modifiers| Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers,
            };
            let event = match action {
                MenuAction::Copy => Some(Event::Copy),
                MenuAction::Cut => Some(Event::Cut),
                MenuAction::Paste => arboard::Clipboard::new()
                    .and_then(|mut c| c.get_text())
                    .ok()
                    .map(Event::Paste),
                MenuAction::SelectAll => Some(key(Key::A, Modifiers::COMMAND)),
                MenuAction::Undo => Some(key(Key::Z, Modifiers::COMMAND)),
                MenuAction::Redo => Some(key(Key::Z, Modifiers::COMMAND.plus(Modifiers::SHIFT))),
                _ => None,
            };
            if let Some(e) = event {
                ctx.input_mut(|i| i.events.push(e));
                return;
            }
        }
        let editor_cmd = |cmd| Some(cmd);
        let (tab_indent, _) = self.tab_indent(self.ws.active().id);
        // Outdent removes one level as Tab inserts it.
        let (_, indent_width) = self.indent_of(self.ws.active().id);
        let cmd = match action {
            MenuAction::New => {
                self.ws.new_tab();
                None
            }
            MenuAction::Open => {
                self.open_dialog();
                None
            }
            MenuAction::Save => {
                self.save();
                None
            }
            MenuAction::SaveAs => {
                self.save_as();
                None
            }
            MenuAction::CloseTab => {
                // A floating window with focus closes instead (#192).
                if let Some(k) = self.floating_now.or(self.floating_last) {
                    self.floating_now = None;
                    self.floating_last = None;
                    self.close_floating(k);
                } else {
                    let id = self.ws.active().id;
                    self.request_close_tab(id, ctx);
                }
                None
            }
            MenuAction::ReopenTab => {
                if let Some(Err(e)) = self.ws.reopen_closed() {
                    let path = match &e {
                        LoadError::Io { path, .. } | LoadError::Decode { path, .. } => path.clone(),
                    };
                    self.dialog = Some(Dialog::Error(describe_load_error(&self.l10n, &path, &e)));
                } else {
                    self.focus_active();
                }
                None
            }
            MenuAction::NextTab => {
                self.ws.cycle(true);
                None
            }
            MenuAction::PrevTab => {
                self.ws.cycle(false);
                None
            }
            MenuAction::MoveTabLeft | MenuAction::MoveTabRight => {
                let i = self.ws.active_index();
                let to = if matches!(action, MenuAction::MoveTabLeft) {
                    i.saturating_sub(1)
                } else {
                    i + 1
                };
                self.ws.move_tab(i, to);
                None
            }
            // Goes through close_requested, which guards unsaved changes.
            MenuAction::Quit => {
                ctx.send_viewport_cmd(ViewportCommand::Close);
                None
            }
            MenuAction::Find | MenuAction::Replace => {
                let seed = self.editor().copy();
                self.find.open(action == MenuAction::Replace, seed);
                return;
            }
            MenuAction::FindNext | MenuAction::FindPrev => {
                if !self.find.open {
                    self.find.open(false, None);
                }
                self.find_step(action == MenuAction::FindNext);
                return;
            }
            MenuAction::MarkdownSource
            | MenuAction::MarkdownSplit
            | MenuAction::MarkdownPreview => {
                if Self::is_markdown(self.editor()) {
                    let mode = match action {
                        MenuAction::MarkdownSplit => MdMode::Split,
                        MenuAction::MarkdownPreview => MdMode::Preview,
                        _ => MdMode::Source,
                    };
                    let id = self.ws.active().id;
                    self.md_modes.insert(id, mode);
                    self.md_auto_source.remove(&id);
                }
                None
            }
            MenuAction::CommandPalette => {
                self.palette.open(crate::palette::Mode::Commands);
                return;
            }
            MenuAction::OpenLanguagesFolder => {
                if let Some(dir) = self.languages_dir() {
                    self.open_settings_folder(&dir, "language-folder-failed");
                }
                return;
            }
            MenuAction::PinTab | MenuAction::UnpinTab => {
                // Pin Tab toggles (the menus show it checked when pinned).
                let i = self.ws.active_index();
                let pin = action == MenuAction::PinTab && !self.ws.active().pinned;
                self.ws.set_pinned(i, pin);
                return;
            }
            MenuAction::OpenLog => {
                if let Some(p) = self.native_dialog(|d| d.pick_file()) {
                    self.open_log(&p, ctx);
                }
                return;
            }
            MenuAction::LocalHistory => {
                self.history_open = self.editor().file().is_some();
                return;
            }
            MenuAction::ClearHistory => {
                self.dialog = Some(Dialog::ConfirmPurge);
                return;
            }
            MenuAction::CheckUpdates => {
                if !text3_app::STORE {
                    self.start_update_check(ctx, true);
                }
                return;
            }
            MenuAction::FolderSidebar => {
                let open = !self.settings.sidebar_open;
                self.set_sidebar_open(open);
                return;
            }
            MenuAction::OpenFolder => {
                self.open_folder();
                return;
            }
            MenuAction::RevealInSidebar => {
                self.reveal_in_sidebar();
                return;
            }
            MenuAction::FindInFolder => {
                let dir = self
                    .editor()
                    .file()
                    .and_then(|f| f.path.parent().map(std::path::Path::to_path_buf));
                self.folder.show_panel(dir);
                if self.folder.root.is_none() {
                    self.folder.root = self.choose_folder(None, "");
                }
                return;
            }
            MenuAction::Fold => {
                // The width tabs are drawn at, as the gutter's fold uses.
                let tab = self.tab_width_of(self.ws.active().id);
                self.editor_mut().fold_at_caret(tab);
                None
            }
            MenuAction::Unfold => {
                self.editor_mut().unfold_at_caret();
                None
            }
            MenuAction::UnfoldAll => {
                self.editor_mut().unfold_all();
                None
            }
            MenuAction::ReopenWithEncoding => {
                match self.editor().file().map(|f| f.path.clone()) {
                    Some(_) if self.editor().document().is_dirty() => {
                        self.status = Some((self.t("encoding-save-first", &[]), true));
                    }
                    Some(path) => self.start_reopen(&path),
                    None => {}
                }
                None
            }
            MenuAction::SaveWithEncoding => {
                let current = self.editor().encoding();
                let selected = encoding_choices(false)
                    .iter()
                    .position(|e| *e == current)
                    .unwrap_or(0);
                self.encoding_pick = Some(EncodingPick::Save {
                    selected,
                    error: None,
                });
                None
            }
            MenuAction::StructuredView => {
                if Self::data_kind(self.editor()).is_some() {
                    let id = self.ws.active().id;
                    if !self.structured.remove(&id) {
                        self.structured.insert(id);
                    }
                }
                None
            }
            MenuAction::CompareTabs => {
                // Other document tabs (not viewers).
                let active = self.ws.active().id;
                let others: Vec<TabId> = self
                    .ws
                    .tabs()
                    .iter()
                    .filter(|t| !t.viewer && t.id != active)
                    .map(|t| t.id)
                    .collect();
                match others.as_slice() {
                    [] => self.status = Some((self.t("compare-need-two", &[]), false)),
                    [other] => self.start_compare(Side::Tab(*other)),
                    _ => self.palette.open(crate::palette::Mode::CompareWith),
                }
                None
            }
            MenuAction::JsonValidate
            | MenuAction::JsonFormat
            | MenuAction::JsonMinify
            | MenuAction::SortLines
            | MenuAction::SortLinesDesc
            | MenuAction::UniqueLines
            | MenuAction::TrimTrailing
            | MenuAction::UpperCase
            | MenuAction::LowerCase
            | MenuAction::ToLf
            | MenuAction::ToCrLf => {
                // The line-ending radio item already checked does nothing.
                let le = self.editor().line_ending();
                let already = match action {
                    MenuAction::ToLf => matches!(le, LineEnding::Lf | LineEnding::None),
                    MenuAction::ToCrLf => le == LineEnding::CrLf,
                    _ => false,
                };
                if !already {
                    self.run_tool(action);
                }
                None
            }
            MenuAction::Settings => {
                self.settings_open = true;
                self.settings_focus = true;
                return;
            }
            MenuAction::IndentDefault
            | MenuAction::IndentSpaces
            | MenuAction::IndentTabs
            | MenuAction::IndentWidth2
            | MenuAction::IndentWidth4
            | MenuAction::IndentWidth8 => {
                let id = self.ws.active().id;
                if action == MenuAction::IndentDefault {
                    self.indent_override.remove(&id);
                } else {
                    let o = self.indent_override.entry(id).or_default();
                    match action {
                        MenuAction::IndentSpaces => o.tabs = Some(false),
                        MenuAction::IndentTabs => o.tabs = Some(true),
                        MenuAction::IndentWidth2 => o.size = Some(2),
                        MenuAction::IndentWidth4 => o.size = Some(4),
                        _ => o.size = Some(8),
                    }
                }
                return;
            }
            MenuAction::IndentToSpaces | MenuAction::IndentToTabs => {
                let id = self.ws.active().id;
                let (_, width) = self.indent_of(id);
                // Tabs in the text count as wide as they are drawn (#568).
                let tab = self.tab_width_of(id);
                let to_tabs = action == MenuAction::IndentToTabs;
                let result = self.editor_mut().transform(|t| {
                    Ok::<_, std::convert::Infallible>(text3_tools::convert_indentation(
                        t, to_tabs, width, tab,
                    ))
                });
                let changed = matches!(result, Ok(true));
                if changed {
                    // Guess the indentation again from the converted text,
                    // and again when Undo or Redo steps over the conversion.
                    self.tab_indent.remove(&id);
                    if let Some(edit) = self.editor().document().last_edit() {
                        self.indent_converts.insert(id, (edit, true));
                    }
                }
                let msg = self.t(
                    if changed {
                        "tools-done"
                    } else {
                        "tools-no-change"
                    },
                    &[],
                );
                self.status = Some((msg, false));
                return;
            }
            MenuAction::LogFollow => {
                if let Some(l) = self.active_log_mut() {
                    l.follow = !l.follow;
                }
                return;
            }
            MenuAction::CompareIgnoreWhitespace => {
                let id = self.ws.active().id;
                if let Some(c) = self.compares.get_mut(&id) {
                    c.ignore_whitespace = !c.ignore_whitespace;
                    c.revs = (Revision(u64::MAX), Revision(u64::MAX));
                }
                return;
            }
            MenuAction::IndentSettings => {
                self.settings_tab = SettingsTab::Editor;
                self.settings_open = true;
                self.settings_focus = true;
                return;
            }
            MenuAction::CloseOthers => {
                let id = self.ws.active().id;
                self.close_many(Some(id), ctx);
                return;
            }
            MenuAction::CloseAll => {
                self.close_many(None, ctx);
                return;
            }
            MenuAction::CopyPath => {
                let id = self.ws.active().id;
                self.copy_path(id);
                return;
            }
            MenuAction::Reveal => {
                let id = self.ws.active().id;
                self.reveal(id);
                return;
            }
            MenuAction::ExportPdf => {
                self.start_export(ctx);
                return;
            }
            MenuAction::Print => {
                self.start_print(ctx);
                if self.print_keyed {
                    self.goto_moved_notice();
                }
                return;
            }
            MenuAction::OpenRecent => {
                self.palette.open(crate::palette::Mode::Recent);
                return;
            }
            MenuAction::SaveAll => {
                self.save_all();
                return;
            }
            MenuAction::Revert => {
                if self.editor().document().is_dirty() {
                    self.dialog = Some(Dialog::ConfirmRevert);
                } else {
                    self.revert();
                }
                return;
            }
            MenuAction::XmlValidate | MenuAction::YamlValidate => {
                let text = self.editor().document().text();
                let (format, result) = if action == MenuAction::XmlValidate {
                    ("format-xml", text3_tools::markup::xml_tree(&text).map(drop))
                } else {
                    (
                        "format-yaml",
                        text3_tools::markup::yaml_tree(&text).map(drop),
                    )
                };
                let format = self.t(format, &[]);
                match result {
                    Ok(()) => {
                        let msg = self.t("tools-markup-valid", &[("format", format.into())]);
                        self.status = Some((msg, false));
                    }
                    Err(e) => {
                        // Put the caret on the problem (the parser counts
                        // chars; the message counts columns as the status
                        // bar does, #624).
                        self.editor_mut()
                            .go_to(e.line.saturating_sub(1), e.column.saturating_sub(1));
                        let (line, column) = self.caret_line_column();
                        let id = self.ws.active().id;
                        self.active_view(id).reveal();
                        let msg = self.t(
                            "tools-tree-error",
                            &[
                                ("format", format.into()),
                                ("line", ((line + 1) as i64).into()),
                                ("column", ((column + 1) as i64).into()),
                                ("reason", e.message.into()),
                            ],
                        );
                        self.status = Some((msg, true));
                    }
                }
                return;
            }
            MenuAction::XmlFormat => {
                let range = self.editor().tool_range();
                let result = self
                    .editor_mut()
                    .transform(|t| text3_tools::markup::format_xml(t, &tab_indent));
                match result {
                    Ok(changed) => {
                        let id = if changed {
                            "tools-done"
                        } else {
                            "tools-no-change"
                        };
                        self.status = Some((self.t(id, &[]), false));
                    }
                    Err(e) => {
                        // Put the caret on the problem; the position is
                        // relative to the formatted range.
                        let rope = self.editor().document().rope();
                        let first = rope.char_to_line(range.start);
                        let line = first + e.line.saturating_sub(1);
                        let mut column = e.column.saturating_sub(1);
                        if e.line <= 1 {
                            column += range.start - rope.line_to_char(first);
                        }
                        self.editor_mut().go_to(line, column);
                        let (line, column) = self.caret_line_column();
                        let id = self.ws.active().id;
                        self.active_view(id).reveal();
                        let format = self.t("format-xml", &[]);
                        let msg = self.t(
                            "tools-tree-error",
                            &[
                                ("format", format.into()),
                                ("line", ((line + 1) as i64).into()),
                                ("column", ((column + 1) as i64).into()),
                                ("reason", e.message.into()),
                            ],
                        );
                        self.status = Some((msg, true));
                    }
                }
                None
            }
            MenuAction::About => {
                self.about_open = true;
                return;
            }
            MenuAction::SplitEditor => {
                self.split_pane(Direction::Right);
                return;
            }
            MenuAction::SplitDown => {
                self.split_pane(Direction::Down);
                return;
            }
            MenuAction::ClosePane => {
                self.close_pane();
                return;
            }
            MenuAction::FocusNextPane => {
                self.cycle_pane(true);
                return;
            }
            MenuAction::FocusPrevPane => {
                self.cycle_pane(false);
                return;
            }
            MenuAction::FocusNextRegion => {
                self.cycle_region(true);
                return;
            }
            MenuAction::FocusPrevRegion => {
                self.cycle_region(false);
                return;
            }
            MenuAction::CompareSaved => {
                let Some(path) = self.editor().file().map(|f| f.path.clone()) else {
                    return;
                };
                let enc = self.editor().encoding();
                let text = std::fs::read(&path)
                    .map_err(|e| e.to_string())
                    .and_then(|b| text3_io::decode_as(&b, enc).map_err(|e| e.to_string()));
                match text {
                    Ok(text) => {
                        let label = self.t(
                            "compare-saved-label",
                            &[("name", self.display_name().into())],
                        );
                        self.start_compare(Side::Text { label, text });
                    }
                    Err(reason) => {
                        self.status = Some((
                            self.t("compare-saved-failed", &[("reason", reason.into())]),
                            true,
                        ));
                    }
                }
                return;
            }
            MenuAction::CompareClipboard => {
                match arboard::Clipboard::new().and_then(|mut c| c.get_text()) {
                    Ok(text) => {
                        let label = self.t("compare-clipboard-label", &[]);
                        self.start_compare(Side::Text { label, text });
                    }
                    Err(_) => self.status = Some((self.t("compare-clipboard-empty", &[]), true)),
                }
                return;
            }
            MenuAction::CompareFile => {
                let Some(path) = self.native_dialog(|d| d.pick_file()) else {
                    return;
                };
                let name = path
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default();
                match text3_io::load(&path) {
                    Ok(loaded) => self.start_compare(Side::Text {
                        label: name,
                        text: loaded.text,
                    }),
                    Err(e) => {
                        self.status = Some((
                            self.t(
                                "compare-file-failed",
                                &[("name", name.into()), ("reason", e.to_string().into())],
                            ),
                            true,
                        ));
                    }
                }
                return;
            }
            MenuAction::RecordMacro => {
                if self.editor().is_recording() {
                    self.macro_cmds = self.editor_mut().stop_recording();
                    let n = self.macro_cmds.len() as i64;
                    self.status = Some((self.t("macro-recorded", &[("count", n.into())]), false));
                } else {
                    self.editor_mut().start_recording();
                    self.status = None;
                }
                return;
            }
            MenuAction::PlayMacro => {
                let cmds = self.macro_cmds.clone();
                self.editor_mut().play(&cmds);
                let id = self.ws.active().id;
                self.active_view(id).reveal();
                self.focus_active();
                return;
            }
            MenuAction::CheckSpelling => {
                self.toggle_spelling(ctx);
                return;
            }
            MenuAction::NextSpellingError | MenuAction::PrevSpellingError => {
                self.next_spelling_error(ctx, action == MenuAction::NextSpellingError);
                return;
            }
            MenuAction::GoToLine => {
                self.palette.open(crate::palette::Mode::GoToLine);
                return;
            }
            MenuAction::InsertAtCursors => {
                self.palette.open(crate::palette::Mode::InsertAtCursors);
                return;
            }
            MenuAction::ToggleBookmark => {
                let rope = self.editor().document().rope();
                let line = rope.char_to_line(self.editor().selections().primary().head);
                let tab = self.ws.active_mut();
                let added = tab.marks.toggle(tab.editor.document(), line);
                let n = ("line", (line as i64 + 1).into());
                let msg = if added {
                    self.t("bookmark-added", &[n])
                } else {
                    self.t("bookmark-removed", &[n])
                };
                self.status = Some((msg, false));
                return;
            }
            MenuAction::NextBookmark | MenuAction::PrevBookmark => {
                let forward = action == MenuAction::NextBookmark;
                let rope = self.editor().document().rope();
                let from = rope.char_to_line(self.editor().selections().primary().head);
                let tab = self.ws.active_mut();
                match tab.marks.step(tab.editor.document(), from, forward) {
                    Some((line, wrapped)) => {
                        self.go_to_bookmark(line);
                        self.status = wrapped.then(|| {
                            let id = if forward {
                                "bookmark-wrapped-first"
                            } else {
                                "bookmark-wrapped-last"
                            };
                            (self.t(id, &[]), false)
                        });
                    }
                    None => self.status = Some((self.t("bookmark-none", &[]), false)),
                }
                return;
            }
            MenuAction::GoToBookmark => {
                self.palette.open(crate::palette::Mode::Bookmarks);
                return;
            }
            MenuAction::ChooseLanguage => {
                self.open_language_pick();
                return;
            }
            MenuAction::ClearBookmarks => {
                self.ws.active_mut().marks.clear();
                self.status = Some((self.t("bookmark-cleared", &[]), false));
                return;
            }
            MenuAction::DistractionFree => {
                self.toggle_focus_mode(ctx);
                return;
            }
            MenuAction::PlayMacroTimes => {
                self.palette.open(crate::palette::Mode::MacroTimes);
                return;
            }
            MenuAction::SaveMacro => {
                if self.macro_cmds.is_empty() {
                    self.status = Some((self.t("macro-save-empty", &[]), true));
                } else {
                    self.palette.open(crate::palette::Mode::MacroSave);
                }
                return;
            }
            MenuAction::PlaySavedMacro => {
                self.palette.open(crate::palette::Mode::MacroPlaySaved);
                return;
            }
            MenuAction::DeleteSavedMacro => {
                self.palette.open(crate::palette::Mode::MacroDeleteSaved);
                return;
            }
            MenuAction::GoToHeading => {
                self.palette.open(crate::palette::Mode::Headings);
                return;
            }
            MenuAction::GotoAnything => {
                self.start_goto();
                return;
            }
            MenuAction::Outline => {
                self.outline_open = !self.outline_open;
                self.outline_follow = true;
                return;
            }
            MenuAction::Minimap => {
                self.settings.minimap = !self.settings.minimap;
                self.save_settings();
                return;
            }
            MenuAction::Toolbar => {
                self.settings.toolbar_visible = !self.settings.toolbar_visible;
                self.save_settings();
                return;
            }
            MenuAction::WordWrap => {
                self.settings.word_wrap = !self.settings.word_wrap;
                self.save_settings();
                let id = if self.settings.word_wrap {
                    "status-wrap-on"
                } else {
                    "status-wrap-off"
                };
                self.status = Some((self.t(id, &[]), false));
                return;
            }
            MenuAction::ZoomIn | MenuAction::ZoomOut | MenuAction::ZoomReset => {
                match action {
                    MenuAction::ZoomIn => self.settings.zoom(1.0),
                    MenuAction::ZoomOut => self.settings.zoom(-1.0),
                    _ => self.settings.font_size = FONT_SIZE_DEFAULT,
                }
                self.save_settings();
                return;
            }
            MenuAction::Undo => editor_cmd(Command::Undo),
            MenuAction::Redo => editor_cmd(Command::Redo),
            MenuAction::SelectAll => editor_cmd(Command::SelectAll),
            MenuAction::DuplicateLine => editor_cmd(Command::DuplicateLine),
            MenuAction::IndentLines => editor_cmd(Command::IndentLines(tab_indent)),
            MenuAction::OutdentLines => editor_cmd(Command::OutdentLines(indent_width)),
            MenuAction::MdBold
            | MenuAction::MdItalic
            | MenuAction::MdCode
            | MenuAction::MdLink
            | MenuAction::MdHeading
            | MenuAction::MdBullet
            | MenuAction::MdNumbered
            | MenuAction::MdTask
            | MenuAction::MdQuote => {
                use text3_app::editor::MdCmd;
                // Not a Markdown source (or a text field has the keys):
                // the shortcut does nothing.
                if !self.enabled(action) || self.text_field_focused(ctx) {
                    return;
                }
                let md = match action {
                    MenuAction::MdBold => MdCmd::Bold,
                    MenuAction::MdItalic => MdCmd::Italic,
                    MenuAction::MdCode => MdCmd::Code,
                    MenuAction::MdLink => MdCmd::Link,
                    MenuAction::MdHeading => MdCmd::Heading,
                    MenuAction::MdBullet => MdCmd::Bullet,
                    MenuAction::MdNumbered => MdCmd::Numbered,
                    MenuAction::MdTask => MdCmd::Task,
                    _ => MdCmd::Quote,
                };
                let before = (md == MdCmd::Heading).then(|| {
                    text3_core::markdown_edit::next_heading(
                        self.editor().document().rope(),
                        self.editor().selections(),
                    )
                });
                if let Some(level) = before {
                    // Said politely: the level is not visible from the caret.
                    let msg = match level {
                        Some(n) => self.t("md-heading-level", &[("level", i64::from(n).into())]),
                        None => self.t("md-heading-removed", &[]),
                    };
                    self.status = Some((msg, false));
                }
                editor_cmd(Command::Markdown(md))
            }
            MenuAction::ToggleComment => {
                match self
                    .language(self.ws.active().id, self.editor())
                    .and_then(|l| l.line_comment().map(str::to_owned))
                {
                    Some(prefix) => editor_cmd(Command::ToggleComment(prefix)),
                    None => {
                        self.status = Some((self.t("comment-unsupported", &[]), false));
                        None
                    }
                }
            }
            MenuAction::CompleteWord => {
                if !self.text_field_focused(ctx) {
                    self.complete_word();
                }
                None
            }
            MenuAction::SelectNextOccurrence => editor_cmd(Command::SelectNextOccurrence),
            MenuAction::SkipOccurrence => editor_cmd(Command::SkipOccurrence),
            MenuAction::AddCursorAbove => editor_cmd(Command::AddCaretVertical { down: false }),
            MenuAction::AddCursorBelow => editor_cmd(Command::AddCaretVertical { down: true }),
            MenuAction::DeleteLine => editor_cmd(Command::DeleteLine),
            MenuAction::MoveLineUp => editor_cmd(Command::MoveLineUp),
            MenuAction::MoveLineDown => editor_cmd(Command::MoveLineDown),
            MenuAction::Copy => {
                if let Some(t) = self.editor().copy() {
                    ctx.copy_text(t);
                }
                None
            }
            MenuAction::Cut => {
                if let Some(t) = self.editor_mut().execute(Command::Cut) {
                    ctx.copy_text(t);
                }
                None
            }
            MenuAction::Paste => arboard::Clipboard::new()
                .and_then(|mut c| c.get_text())
                .ok()
                .filter(|t| !t.is_empty())
                .map(Command::Insert),
        };
        if let Some(cmd) = cmd {
            self.editor_mut().execute(cmd);
        }
        self.focus_active();
    }

    fn tab_bar(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let p = theme::palette(ctx);
        let mut activate = None;
        let mut close = None;
        let mut pin: Option<(usize, bool)> = None;
        let mut tab_cmd: Option<(TabId, MenuAction)> = None;
        let (close_others_l, close_all_l, copy_path_l, reveal_l) = (
            self.t("tab-close-others", &[]),
            self.t("tab-close-all", &[]),
            self.t("file-copy-path", &[]),
            self.t(crate::menu::REVEAL_LABEL, &[]),
        );
        let mut rects: Vec<egui::Rect> = Vec::new();
        let mut dragging: Option<usize> = None;
        let mut dropped: Option<usize> = None;
        let (pin_l, unpin_l, close_l) = (
            self.t("tab-pin", &[]),
            self.t("tab-unpin", &[]),
            self.t("file-close-tab", &[]),
        );
        let (strip_l, close_tab_l) = (self.t("a11y-tab-strip", &[]), self.t("tab-close", &[]));
        let missing_l = self.t("tab-missing-on-disk", &[]);
        let read_only_l = self.t("tab-read-only", &[]);
        let new_tab_l = self.t(MenuAction::New.label_id(), &[]);
        // The tooltip's shortcut symbols (⌘, ⌥) are formatted only when it
        // shows: `format_shortcut` checks the font has them, and ⌥ is not
        // in the built-in fonts, so on the first frame it would wait for
        // the system font list (20–35 ms on macOS). The accessible
        // description is not drawn, so it needs no glyph check.
        let new_tab_key = MenuAction::New.shortcut(&self.settings.keymap);
        let new_tab_desc = new_tab_key.map(|s| {
            let mac = ctx.os().is_mac();
            let names = if mac {
                egui::ModifierNames::SYMBOLS
            } else {
                egui::ModifierNames::NAMES
            };
            format!("{new_tab_l} ({})", s.format(&names, mac))
        });
        // Keyboard stops: each tab with its close button, then "+".
        let mut tab_stops: Vec<(egui::Id, Option<egui::Id>)> = Vec::new();
        let mut active_stop = None;
        let mut new_tab = false;
        let mut in_view = self.tab_in_view;
        // The "+" button follows the last tab; when the tabs overflow, the
        // scrolling part stops short of it so it stays at the strip's end.
        const NEW_TAB_W: f32 = 28.0;
        // Tab scroll arrows (#550): drawn from the last pass's layout, only
        // with the setting on and the tabs overflowing.
        let arrows_on = self.settings.tab_scroll_arrows;
        let drawn = self.tab_scroll;
        let arrows = arrows_on && drawn.arrows;
        let arrow_names = arrows.then(|| {
            [
                self.t("tabs-scroll-left", &[]),
                self.t("tabs-scroll-right", &[]),
            ]
        });
        let prev_hold = self.tab_arrow_hold;
        let mut held: Option<bool> = None;
        let mut step: Option<bool> = None;
        let scroll_to = self.tab_scroll_to.take();
        let outer = ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            // The scrolling part's width without the arrows.
            let fit_w = (ui.available_width() - NEW_TAB_W).max(0.0);
            if let Some(names) = &arrow_names {
                // Not keyboard stops (G1 #550): the tabs are reached with
                // the strip's arrow keys and Ctrl+Tab, and the focused tab
                // scrolls into view. Named buttons for screen readers and
                // voice control; Sense::CLICK without FOCUSABLE.
                let h = drawn.height;
                for (right, name) in [(false, &names[0]), (true, &names[1])] {
                    let enabled = if right {
                        !drawn.at_end
                    } else {
                        !drawn.at_start
                    };
                    let (rect, _) =
                        ui.allocate_exact_size(egui::vec2(TAB_ARROW_W, h), egui::Sense::hover());
                    let id = egui::Id::unique(("text3-tab-scroll", right));
                    let sense = if enabled {
                        egui::Sense::CLICK
                    } else {
                        egui::Sense::hover()
                    };
                    let r = ui.interact(rect, id, sense);
                    let r = r.on_hover_text(name.as_str());
                    // Role, name, bounds, Click and the disabled state.
                    r.widget_info(|| {
                        egui::WidgetInfo::labeled(egui::Role::Button, enabled, name.as_str())
                    });
                    // Pressed here and still held over it; egui's own
                    // pressed state ends when a press outlasts a click.
                    let down = enabled
                        && r.contains_pointer()
                        && ui.input(|i| {
                            i.pointer.primary_down()
                                && i.pointer.press_origin().is_some_and(|o| rect.contains(o))
                        });
                    if down {
                        held = Some(right);
                    }
                    // A click from the keyboard or a screen reader (a
                    // pointer press already scrolled).
                    if enabled && r.clicked() && prev_hold.is_none() && held.is_none() {
                        step = Some(right);
                    }
                    if ui.is_rect_visible(rect) {
                        let painter = ui.painter();
                        if enabled && (down || r.hovered()) {
                            crate::barwidgets::paint_hover(painter, rect, 0.0, p, down);
                        }
                        let color = if !enabled {
                            p.muted.gamma_multiply(0.4)
                        } else if r.hovered() {
                            p.text
                        } else {
                            p.muted
                        };
                        let width = if p.high_contrast { 2.0 } else { 1.5 };
                        paint_chevron(
                            painter,
                            rect.center(),
                            right,
                            egui::Stroke::new(width, color),
                        );
                        painter.hline(
                            rect.x_range(),
                            rect.bottom() - 0.5,
                            egui::Stroke::new(1.0, p.border),
                        );
                    }
                }
                // A divider between the arrows and the tabs.
                let (rect, _) = ui.allocate_exact_size(egui::vec2(1.0, h), egui::Sense::hover());
                ui.painter().vline(
                    rect.center().x,
                    rect.y_range(),
                    egui::Stroke::new(1.0, p.border),
                );
            }
            let arrows_w = if arrows { 2.0 * TAB_ARROW_W + 1.0 } else { 0.0 };
            // An id of its own: ids inside (the close buttons') never
            // depend on what comes before, so the arrows coming or going
            // keep the keyboard focus.
            let strip = egui::UiBuilder::new().scope_id(egui::Id::unique("text3-tab-strip"));
            let scroll = ui
                .scope_builder(strip, |ui| {
                    let mut area = egui::ScrollArea::horizontal()
                        .max_width((fit_w - arrows_w).max(0.0))
                        .scroll_bar_visibility(
                            egui::scroll_area::ScrollBarVisibility::AlwaysHidden,
                        );
                    // An arrow's step, applied before the tabs are laid out.
                    if let Some(x) = scroll_to {
                        area = area.horizontal_scroll_offset(x);
                    }
                    area.show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.ctx().accesskit_node_builder(ui.unique_id(), |n| {
                                n.set_role(egui::accesskit::Role::TabList);
                                n.set_label(strip_l.as_str());
                            });
                            ui.spacing_mut().item_spacing.x = 0.0;
                            let active = self.ws.active_index();
                            for (i, tab) in self.ws.tabs().iter().enumerate() {
                                let is_active = i == active;
                                let dirty = tab.editor.document().is_dirty();
                                let name = self.tab_title(tab);
                                let missing = tab.editor.is_missing();
                                let is_log = self.logs.contains_key(&tab.id);
                                let mut ax_name = if let Some(c) = self.compares.get(&tab.id) {
                                    let (l, r) = self.compare_names(c);
                                    self.t(
                                        "a11y-tab-compare",
                                        &[("left", l.into()), ("right", r.into())],
                                    )
                                } else if is_log {
                                    self.t("a11y-tab-log", &[("name", name.as_str().into())])
                                } else if dirty {
                                    self.t("a11y-tab-unsaved", &[("name", name.as_str().into())])
                                } else {
                                    name.clone()
                                };
                                if missing {
                                    ax_name = format!("{ax_name}, {missing_l}");
                                }
                                let frame = egui::Frame::NONE
                                    .fill(if is_active { p.canvas } else { p.surface })
                                    // A 24×24 close target (WCAG 2.5.8) in the
                                    // same tab height (#195).
                                    .inner_margin(egui::Margin {
                                        left: 12,
                                        right: 2,
                                        top: 3,
                                        bottom: 3,
                                    });
                                // Where the close button is: the tab-wide click/drag
                                // area below is registered later and wins egui's hit
                                // test, so clicks on × are matched by position.
                                let mut close_rect: Option<egui::Rect> = None;
                                let mut close_id = None;
                                let r = frame.show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = 6.0;
                                        let color = if is_active { p.text } else { p.muted };
                                        if is_log {
                                            // Read-only: a padlock (a pin marks
                                            // pinned tabs).
                                            let (r, painter) = ui.allocate_painter(
                                                egui::vec2(12.0, 16.0),
                                                egui::Sense::hover(),
                                            );
                                            crate::icons::paint(
                                                &painter,
                                                r.rect,
                                                crate::icons::PADLOCK,
                                                p.muted,
                                                crate::icons::stroke_width(p.high_contrast),
                                            );
                                            r.on_hover_text(read_only_l.as_str());
                                        }
                                        // Clicks go to the whole tab (below). A file
                                        // that is gone is struck through.
                                        let mut text = egui::RichText::new(&name).color(color);
                                        if missing {
                                            text = text.strikethrough();
                                        }
                                        let label =
                                            ui.add(egui::Label::new(text).selectable(false));
                                        if missing {
                                            label.on_hover_text(missing_l.as_str());
                                        }
                                        if tab.pinned && !dirty {
                                            // Pinned tabs show a pin, not a close
                                            // button (closing stays in the menus).
                                            let (r, painter) = ui.allocate_painter(
                                                egui::vec2(24.0, 24.0),
                                                egui::Sense::hover(),
                                            );
                                            crate::icons::paint(
                                                &painter,
                                                r.rect,
                                                crate::icons::PIN,
                                                p.muted,
                                                crate::icons::stroke_width(p.high_contrast),
                                            );
                                            return;
                                        }
                                        // Unsaved marker doubles as the close button,
                                        // as in most native editors.
                                        let glyph = if dirty { "●" } else { "×" };
                                        let btn = ui
                                            .add(
                                                egui::Button::new(
                                                    egui::RichText::new(glyph).color(p.muted),
                                                )
                                                .frame(false)
                                                .min_size(egui::vec2(24.0, 24.0)),
                                            )
                                            .on_hover_text(close_tab_l.as_str());
                                        if btn.hovered() {
                                            crate::barwidgets::paint_hover(
                                                ui.painter(),
                                                btn.rect.shrink(2.0),
                                                4.0,
                                                p,
                                                false,
                                            );
                                            ui.painter().text(
                                                btn.rect.center(),
                                                egui::Align2::CENTER_CENTER,
                                                glyph,
                                                egui::TextStyle::Button.resolve(ui.style()),
                                                p.text,
                                            );
                                        }
                                        ui.ctx().accesskit_node_builder(btn.id, |n| {
                                            n.set_label(close_tab_l.as_str());
                                        });
                                        theme::focus_ring_at(
                                            ui.ctx(),
                                            btn.id,
                                            theme::RingAt::Inside,
                                        );
                                        close_rect = Some(btn.rect);
                                        close_id = Some(btn.id);
                                        if btn.clicked() {
                                            close = Some(tab.id);
                                        }
                                    });
                                });
                                let rect = r.response.rect;
                                let painter = ui.painter();
                                painter.vline(
                                    rect.right(),
                                    rect.y_range(),
                                    egui::Stroke::new(1.0, p.border),
                                );
                                if is_active {
                                    let top = egui::Rect::from_min_size(
                                        rect.min,
                                        egui::vec2(rect.width(), 2.0),
                                    );
                                    painter.rect_filled(top, 0.0, p.accent);
                                } else {
                                    painter.hline(
                                        rect.x_range(),
                                        rect.bottom() - 0.5,
                                        egui::Stroke::new(1.0, p.border),
                                    );
                                }
                                rects.push(rect);
                                if is_active && in_view != Some(tab.id) {
                                    ui.scroll_to_rect(rect, None);
                                    in_view = Some(tab.id);
                                }
                                // A widget of its own over the tab: the frame's id is
                                // re-registered without focus every frame, which
                                // would drop keyboard focus.
                                let r = ui.interact(
                                    rect,
                                    egui::Id::unique(("text3-tab", tab.id)),
                                    egui::Sense::click_and_drag(),
                                );
                                ui.ctx().accesskit_node_builder(r.id, |n| {
                                    n.set_role(egui::accesskit::Role::Tab);
                                    n.set_label(ax_name.as_str());
                                    n.set_selected(is_active);
                                    n.add_action(egui::accesskit::Action::Click);
                                });
                                theme::focus_ring_at(ui.ctx(), r.id, theme::RingAt::Inside);
                                tab_stops.push((r.id, close_id));
                                if is_active {
                                    active_stop = Some(r.id);
                                }
                                if r.clicked() {
                                    let on_close = close_rect.is_some_and(|c| {
                                        r.interact_pointer_pos().is_some_and(|p| c.contains(p))
                                    });
                                    if on_close {
                                        close = Some(tab.id);
                                    } else {
                                        activate = Some(i);
                                    }
                                }
                                if r.middle_clicked() {
                                    close = Some(tab.id);
                                }
                                if r.dragged() {
                                    dragging = Some(i);
                                }
                                if r.drag_stopped() {
                                    dropped = Some(i);
                                }
                                r.context_menu(|ui| {
                                    let (label, on) = if tab.pinned {
                                        (&unpin_l, false)
                                    } else {
                                        (&pin_l, true)
                                    };
                                    // Viewer tabs are not pinned (#187).
                                    if ui
                                        .add_enabled(!tab.viewer, egui::Button::new(label))
                                        .clicked()
                                    {
                                        pin = Some((i, on));
                                        ui.close();
                                    }
                                    if ui.button(&close_l).clicked() {
                                        close = Some(tab.id);
                                        ui.close();
                                    }
                                    if ui.button(&close_others_l).clicked() {
                                        tab_cmd = Some((tab.id, MenuAction::CloseOthers));
                                        ui.close();
                                    }
                                    if ui.button(&close_all_l).clicked() {
                                        tab_cmd = Some((tab.id, MenuAction::CloseAll));
                                        ui.close();
                                    }
                                    if tab.editor.file().is_some() || is_log {
                                        ui.separator();
                                        if ui.button(&copy_path_l).clicked() {
                                            tab_cmd = Some((tab.id, MenuAction::CopyPath));
                                            ui.close();
                                        }
                                        if ui.button(&reveal_l).clicked() {
                                            tab_cmd = Some((tab.id, MenuAction::Reveal));
                                            ui.close();
                                        }
                                    }
                                });
                            }
                        });
                    })
                })
                .inner;
            let h = scroll.content_size.y.max(ui.spacing().interact_size.y);
            if arrows_on {
                // Hold to repeat, from the press on.
                let now = ui.input(|i| i.time);
                self.tab_arrow_hold = held.map(|right| match prev_hold {
                    Some((d, next)) if d == right => {
                        if now < next {
                            return (d, next);
                        }
                        step = Some(right);
                        (d, (next + TAB_ARROW_REPEAT).max(now))
                    }
                    _ => {
                        step = Some(right);
                        (right, now + TAB_ARROW_DELAY)
                    }
                });
                if let Some((_, next)) = self.tab_arrow_hold {
                    ui.ctx()
                        .request_repaint_after(std::time::Duration::from_secs_f64(
                            (next - now).max(0.0),
                        ));
                }
                let offset = scroll.state.clamped_offset().x;
                let view = scroll.inner_rect.x_range();
                let max = (scroll.content_size.x - view.span()).max(0.0);
                if let Some(right) = step {
                    let tabs: Vec<egui::Rangef> = rects.iter().map(|r| r.x_range()).collect();
                    self.tab_scroll_to = Some(tab_scroll_step(&tabs, view, offset, max, right));
                    ui.ctx().request_repaint();
                }
                self.tab_scroll = TabScroll {
                    arrows: scroll.content_size.x > fit_w + 0.5,
                    at_start: offset <= 0.5,
                    at_end: offset >= max - 0.5,
                    height: h,
                };
            } else {
                self.tab_scroll = TabScroll::default();
                self.tab_arrow_hold = None;
            }
            // An explicit id: the arrows before it would change an
            // automatic one, and with it the keyboard focus.
            let (rect, _) = ui.allocate_exact_size(egui::vec2(NEW_TAB_W, h), egui::Sense::hover());
            let r = ui.interact(
                rect,
                egui::Id::unique("text3-new-tab"),
                egui::Sense::click(),
            );
            let r = r.on_hover_ui(|ui| {
                ui.set_max_width(ui.spacing().tooltip_width);
                let tip = match &new_tab_key {
                    Some(s) => format!("{new_tab_l} ({})", ui.ctx().format_shortcut(s)),
                    None => new_tab_l.clone(),
                };
                ui.label(tip);
            });
            ui.ctx().accesskit_node_builder(r.id, |n| {
                n.set_role(egui::accesskit::Role::Button);
                n.set_label(new_tab_l.as_str());
                if let Some(d) = &new_tab_desc {
                    n.set_description(d.as_str());
                }
            });
            if ui.is_rect_visible(rect) {
                let painter = ui.painter();
                if r.hovered() || r.is_pointer_button_down_on() {
                    // Visible on the neutral surface (#191); an outline in
                    // high contrast (#549).
                    let pressed = r.is_pointer_button_down_on();
                    crate::barwidgets::paint_hover(painter, rect, 0.0, p, pressed);
                }
                painter.hline(
                    rect.x_range(),
                    rect.bottom() - 0.5,
                    egui::Stroke::new(1.0, p.border),
                );
                let color = if r.hovered() || r.has_focus() {
                    p.text
                } else {
                    p.muted
                };
                let width = crate::icons::stroke_width(p.high_contrast);
                crate::icons::paint(painter, rect, crate::icons::PLUS, color, width);
            }
            // A strip widget: the ring goes inside (#438).
            theme::focus_ring_at(ui.ctx(), r.id, theme::RingAt::Inside);
            if r.clicked() {
                new_tab = true;
            }
            r.id
        });
        let new_tab_id = outer.inner;
        // Double-clicking the empty strip after the tabs opens a new tab.
        let rest = egui::Rect::from_min_max(
            egui::pos2(outer.response.rect.right(), outer.response.rect.top()),
            egui::pos2(ui.max_rect().right(), outer.response.rect.bottom()),
        );
        if rest.width() > 0.0 {
            // Pointer only: not a keyboard stop of its own.
            let id = egui::Id::unique("text3-tab-strip-rest");
            let r = ui.interact(rest, id, egui::Sense::CLICK);
            ui.ctx().accesskit_node_builder(id, |n| n.set_hidden());
            if r.double_clicked() {
                new_tab = true;
            }
        }
        self.tab_in_view = in_view;
        let now = self.tab_scroll;
        if arrows_on && arrows != now.arrows {
            // The arrows appear or go: lay out again at once rather than
            // show a pass with the strip at the wrong width, and keep the
            // active tab in the new view.
            self.tab_in_view = None;
            ctx.request_discard("tab scroll arrows");
            if !ctx.will_discard() {
                ctx.request_repaint();
            }
        } else if arrows && now != drawn {
            // An arrow's enabled state (or the height) changed, as after a
            // wheel scroll: the next frame shows it; no extra pass.
            ctx.request_repaint();
        }
        self.focus.now.tabs = crate::focus::tab_strip_stops(tab_stops, Some(new_tab_id));
        self.focus.now.active_tab = active_stop;
        // Drag to reorder: the drop position is the gap nearest the pointer.
        let target = |x: f32| rects.iter().take_while(|r| r.center().x < x).count();
        if let (Some(from), Some(pos)) = (dragging, ctx.pointer_latest_pos()) {
            let gap = target(pos.x);
            if gap != from && gap != from + 1 {
                let x = rects
                    .get(gap)
                    .map_or_else(|| rects.last().map_or(0.0, |r| r.right()), |r| r.left());
                let y = rects
                    .first()
                    .map_or(egui::Rangef::new(0.0, 0.0), |r| r.y_range());
                ui.painter().vline(x, y, egui::Stroke::new(2.0, p.accent));
            }
            ctx.set_cursor_icon(egui::CursorIcon::Grabbing);
        }
        if let (Some(from), Some(pos)) = (dropped, ctx.pointer_latest_pos()) {
            let gap = target(pos.x);
            let to = if gap > from { gap - 1 } else { gap };
            self.ws.move_tab(from, to);
        }
        if new_tab {
            self.dispatch(MenuAction::New, ctx);
        }
        if let Some((i, on)) = pin {
            self.ws.set_pinned(i, on);
        }
        match tab_cmd {
            Some((id, MenuAction::CloseOthers)) => self.close_many(Some(id), ctx),
            Some((_, MenuAction::CloseAll)) => self.close_many(None, ctx),
            Some((id, MenuAction::CopyPath)) => self.copy_path(id),
            Some((id, MenuAction::Reveal)) => self.reveal(id),
            _ => {}
        }
        if let Some(i) = activate {
            self.ws.activate(i);
            self.focus_active();
        }
        if let Some(id) = close {
            self.request_close_tab(id, ctx);
        }
    }

    /// The count item's text and its full spoken form.
    fn count_label(&self, v: &text3_app::counts::View) -> (String, String) {
        let num = |n: Option<u64>| n.map_or_else(|| "—".to_owned(), |n| self.l10n.number(n));
        let doc = v.doc.map(|s| s.counts);
        let sel = v.sel.map(|s| s.counts);
        let label = if v.selected {
            self.t(
                "count-status-selection",
                &[
                    ("chars", num(sel.map(|c| c.chars)).into()),
                    ("total-chars", num(doc.map(|c| c.chars)).into()),
                    ("words", num(sel.map(|c| c.words)).into()),
                    ("total-words", num(doc.map(|c| c.words)).into()),
                ],
            )
        } else {
            self.t(
                "count-status",
                &[
                    ("chars", num(doc.map(|c| c.chars)).into()),
                    ("words", num(doc.map(|c| c.words)).into()),
                ],
            )
        };
        let missing = doc.is_none() || (v.selected && sel.is_none());
        let spoken = if missing {
            self.t("count-a11y-pending", &[])
        } else {
            label.clone()
        };
        (label, spoken)
    }

    /// The counts in their wider form (the selection's of the document's,
    /// with the document's numbers), for the room the bar keeps for them.
    fn count_widest_label(&self, v: &text3_app::counts::View) -> String {
        let num = |n: Option<u64>| n.map_or_else(|| "—".to_owned(), |n| self.l10n.number(n));
        let doc = v.doc.map(|s| s.counts);
        let chars = num(doc.map(|c| c.chars));
        let words = num(doc.map(|c| c.words));
        self.t(
            "count-status-selection",
            &[
                ("chars", chars.clone().into()),
                ("total-chars", chars.into()),
                ("words", words.clone().into()),
                ("total-words", words.into()),
            ],
        )
    }

    /// The counts summary: characters with and without spaces, words,
    /// lines and bytes, for the selection and the document.
    fn count_summary(&self, ui: &mut egui::Ui, v: &text3_app::counts::View, enc: TextEncoding) {
        use text3_app::counts::Stats;
        let num = |n: Option<u64>| n.map_or_else(|| "—".to_owned(), |n| self.l10n.number(n));
        let mut columns: Vec<(Option<String>, Option<Stats>)> = Vec::new();
        if v.selected {
            columns.push((Some(self.t("count-heading-selection", &[])), v.sel));
            columns.push((Some(self.t("count-heading-document", &[])), v.doc));
        } else {
            columns.push((None, v.doc));
        }
        type Field = fn(&Stats) -> Option<u64>;
        let rows: [(String, Field); 5] = [
            (self.t("count-characters", &[]), |s| Some(s.counts.chars)),
            (self.t("count-characters-no-spaces", &[]), |s| {
                Some(s.counts.non_space)
            }),
            (self.t("count-words", &[]), |s| Some(s.counts.words)),
            (self.t("count-lines", &[]), |s| Some(s.counts.lines)),
            (
                self.t("count-bytes", &[("encoding", enc.name().into())]),
                |s| s.bytes,
            ),
        ];
        ui.set_min_width(240.0);
        egui::Grid::new("count-summary")
            .num_columns(columns.len() + 1)
            .spacing([16.0, 4.0])
            .striped(true)
            .show(ui, |ui| {
                if v.selected {
                    ui.label("");
                    for (head, _) in &columns {
                        ui.strong(head.clone().unwrap_or_default());
                    }
                    ui.end_row();
                }
                for (name, get) in &rows {
                    ui.label(name);
                    for (_, stats) in &columns {
                        ui.label(num(stats.as_ref().and_then(get)));
                    }
                    ui.end_row();
                }
            });
        let unencodable = columns
            .iter()
            .any(|(_, s)| s.is_some_and(|s| s.bytes.is_none()));
        if unencodable {
            ui.weak(self.t("count-unencodable", &[("encoding", enc.name().into())]));
        }
        if v.pending {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.weak(self.t("count-counting", &[]));
            });
        }
    }

    /// The status bar (#549): one 24 px row of flat segments on the
    /// surface, a border line above it, 4 px side margins. Both steps at
    /// once; the window itself takes the row before the editor and draws
    /// it after ([`Self::status_slot`], #737).
    #[cfg(test)]
    fn status_panel(&mut self, ui: &mut egui::Ui) -> egui::Rect {
        let slot = self.status_slot(ui);
        self.status_fill(ui, &slot);
        slot.panel
    }

    /// Takes the status bar's row at the bottom of the window, empty.
    /// The segments are drawn by [`Self::status_fill`] after the editor
    /// has taken this frame's keys and clicks, so Ln/Col and the count
    /// request follow a key in the frame that shows it. Drawn before the
    /// editor, as egui lays panels out, they showed the caret of the
    /// frame before and caught up a refresh (16.7 ms at 60 Hz) later
    /// (#737).
    fn status_slot(&self, ui: &mut egui::Ui) -> StatusSlot {
        let p = theme::palette(ui.ctx());
        // The size includes the border line above (the frame's outer
        // margin).
        let r = egui::Panel::bottom("status")
            .exact_size(crate::barwidgets::STATUS_HEIGHT + 1.0)
            .frame(
                egui::Frame::NONE
                    .fill(p.surface)
                    .inner_margin(egui::Margin::symmetric(4, 0)),
            )
            .show(ui, |ui| {
                (ui.max_rect(), ui.clip_rect(), ui.layer_id(), ui.unique_id())
            });
        let (rect, clip, layer, parent) = r.inner;
        StatusSlot {
            panel: r.response.rect,
            rect,
            clip,
            layer,
            parent,
        }
    }

    /// Draws the status bar's segments into the row [`Self::status_slot`]
    /// took, with the panel as their parent in the accessibility tree.
    fn status_fill(&mut self, ui: &mut egui::Ui, slot: &StatusSlot) {
        let mut row = ui.new_child(
            egui::UiBuilder::new()
                .scope_id(egui::Id::unique("text3-status-bar"))
                .max_rect(slot.rect)
                .layer_id(slot.layer)
                .layout(egui::Layout::top_down(egui::Align::Min))
                .accessibility_parent(slot.parent),
        );
        row.set_clip_rect(slot.clip);
        self.status_bar(&mut row);
    }

    /// The status bar's segments (#549), left to right: [macro recording]
    /// Ln/Col, selections, counts, the message and the update notice;
    /// at the right indentation, encoding, line endings and language. In
    /// a narrow window the message elides, then the counts, the
    /// selections and the indentation hide ([`barwidgets::fit_status`]).
    fn status_bar(&mut self, ui: &mut egui::Ui) {
        use crate::barwidgets::{self as bw, Segment};
        if self.ws.active().viewer {
            self.viewer_status_bar(ui);
            return;
        }
        let p = theme::palette(ui.ctx());
        let id = self.ws.active().id;
        let mut choice: Option<language_pick::LangChoice> = None;
        let mut action: Option<MenuAction> = None;
        // Worked out here too, so the first frame shows the file's own.
        self.tab_indent(id);
        let (indent_tabs, indent_width) = self.indent_of(id);
        let data_label = match self.lang_override.get(&id) {
            None => match Self::data_kind(self.editor()) {
                Some(DataKind::Csv) => Some("CSV"),
                Some(DataKind::Tsv) => Some("TSV"),
                _ => None,
            },
            Some(_) => None,
        };
        let goto_tip = self.t("status-position-choose", &[]);
        let plain_l = self.t("language-plain", &[]);
        let lang_tip = self.t("language-choose", &[]);
        let enc_tip = self.t("status-encoding-choose", &[]);
        let indent_tip = self.t("status-indent-choose", &[]);
        let le_tip = self.t("status-line-ending-choose", &[]);
        let count_tip = self.t("count-choose", &[]);
        // The menu's first shown frame: scroll to the current choice.
        let reveal_lang = !self.user_langs.menu_open || self.user_langs.reveal;
        let mut revealed = false;
        let mut lang_menu_open = false;
        let can_reopen = self.enabled(MenuAction::ReopenWithEncoding);
        // Character and word count; not for the log viewer. A finished
        // count wakes the window (#512).
        let count_view = (self.settings.show_counts && !self.ws.active().viewer).then(|| {
            let tab = self.ws.active();
            let ed = &tab.editor;
            let doc = ed.document();
            let counts = self.counts.get_or_insert_with(|| {
                let ctx = ui.ctx().clone();
                text3_app::counts::Counter::start(move || ctx.request_repaint())
            });
            counts.view(
                tab.id,
                doc.rope(),
                doc.revision(),
                &|since, max| {
                    // A cheap bound first: collecting a large paste's
                    // edits every frame while it is counted would not be.
                    (doc.inserted_bytes_since(since)? <= max)
                        .then(|| doc.edits_since(since))
                        .flatten()
                },
                ed.encoding(),
                ed.selections().iter().map(|s| s.range()),
                self.counts_open,
            )
        });
        let mut counts_open = false;
        let editor = self.editor();
        // The texts, left to right.
        let recording = editor
            .is_recording()
            .then(|| self.t("macro-recording", &[]));
        let sels = editor.selections();
        // Columns are characters as the caret steps over them: an emoji
        // sequence is one (#624).
        let (line, col) = self.caret_line_column();
        let pos = self.t(
            "status-position",
            &[
                ("line", (line as i64 + 1).into()),
                ("column", (col as i64 + 1).into()),
            ],
        );
        let selections = (sels.len() > 1).then(|| {
            self.t(
                "status-selections",
                &[("count", (sels.len() as i64).into())],
            )
        });
        let counts = count_view.as_ref().map(|v| self.count_label(v));
        let notice = self.update_notice_text();
        let indent = if indent_tabs {
            self.t("status-indent-tabs", &[])
        } else {
            self.t(
                "status-indent-spaces",
                &[("count", (indent_width as i64).into())],
            )
        };
        let encoding = editor.encoding().name().to_owned();
        let current_le = editor.line_ending();
        let le = self.t(
            match current_le {
                LineEnding::CrLf => "line-ending-crlf",
                LineEnding::Cr => "line-ending-cr",
                LineEnding::Mixed => "line-ending-mixed",
                LineEnding::Lf | LineEnding::None => "line-ending-lf",
            },
            &[],
        );
        let lang = match (self.language(id, editor), data_label) {
            (Some(l), _) => l.name().to_owned(),
            (None, Some(d)) => d.to_owned(),
            (None, None) => plain_l.clone(),
        };
        // Their widths, and what fits.
        let text = |t: &str| bw::status_text(ui, bw::status_job(ui, t), None);
        let width = |g: &std::sync::Arc<egui::Galley>| g.size().x + 2.0 * bw::STATUS_PAD;
        // Macro recording: "● Recording macro", or only the "●" for
        // lack of room.
        let recording = recording.map(|name| {
            let font = egui::TextStyle::Body.resolve(ui.style());
            let mut job = egui::text::LayoutJob::default();
            job.append("●", 0.0, egui::TextFormat::simple(font.clone(), p.error));
            let dot = bw::status_text(ui, job.clone(), None);
            job.append(&name, 4.0, egui::TextFormat::simple(font, p.text));
            (bw::status_text(ui, job, None), dot, name)
        });
        let pos_g = text(&pos);
        let selections = selections.map(|s| (text(&s), s));
        // The counts' room at the wider of their two forms, so the bar
        // does not change as a selection starts and ends.
        let counts_w = count_view.as_ref().map_or(0.0, |v| {
            width(&text(&self.count_label(v).0)).max(width(&text(&self.count_widest_label(v))))
        });
        let counts = counts.map(|(label, spoken)| (text(&label), spoken));
        let message = self.status.clone();
        let message_w = message.as_ref().map_or(0.0, |(m, _)| width(&text(m)));
        let notice_w = notice.as_ref().map_or(0.0, |n| width(&text(n)));
        let [indent_g, enc_g, le_g, lang_g] = [&indent, &encoding, &le, &lang].map(|t| text(t));
        let fit = bw::fit_status(
            ui.available_width(),
            bw::StatusWidths {
                fixed: width(&pos_g),
                recording: recording.as_ref().map_or(0.0, |(g, _, _)| width(g)),
                recording_dot: recording.as_ref().map_or(0.0, |(_, d, _)| width(d)),
                message: message_w,
                counts: counts.as_ref().map_or(0.0, |_| counts_w),
                selections: selections.as_ref().map_or(0.0, |(g, _)| width(g)),
                notice: notice_w,
                indent: width(&indent_g),
                encoding: width(&enc_g),
                line_ending: width(&le_g),
                language: width(&lang_g),
            },
        );
        // Encoding, line endings and language, elided as a last resort.
        let fitted = |g: std::sync::Arc<egui::Galley>, t: &str, w: f32| {
            if w.is_finite() {
                bw::status_text(ui, bw::status_job(ui, t), Some(w))
            } else {
                g
            }
        };
        let enc_g = fitted(enc_g, &encoding, fit.encoding);
        let le_g = fitted(le_g, &le, fit.line_ending);
        let lang_g = fitted(lang_g, &lang, fit.language);
        let right = width(&enc_g)
            + width(&le_g)
            + width(&lang_g)
            + if fit.indent { width(&indent_g) } else { 0.0 };
        // Keyboard stops, left to right (absent ones `None`).
        let mut stops: Vec<Option<egui::Id>> = Vec::new();
        let mut open_notice = false;
        bw::status_row(ui, |ui| {
            // A stop only when wholly in the bar (#549): never a clipped
            // one in a window narrower than the bar's minimum.
            let row = ui.max_rect();
            let stop = |r: &egui::Response| (r.rect.right() <= row.right() + 0.5).then_some(r.id);
            if let Some((g, dot, name)) = recording {
                // Collapsed: still named in full, and in the tooltip.
                let (g, tip) = if fit.recording_label {
                    (g, None)
                } else {
                    (dot, Some(name.as_str()))
                };
                bw::status_segment(ui, "recording", g, p.text, Segment::Static, &name, tip);
            }
            // Click for Go to Line.
            let r = bw::status_segment(
                ui,
                "position",
                pos_g,
                p.muted,
                Segment::Button,
                &pos,
                Some(&goto_tip),
            );
            if r.clicked() {
                action = Some(MenuAction::GoToLine);
            }
            stops.push(stop(&r));
            if let Some((g, name)) = selections.filter(|_| fit.selections) {
                bw::status_segment(ui, "selections", g, p.muted, Segment::Static, &name, None);
            }
            // Characters and words: click for the full summary.
            let mut count_stop = None;
            if let (Some(v), Some((g, spoken))) = (&count_view, counts.filter(|_| fit.counts)) {
                let r = bw::status_segment(
                    ui,
                    "counts",
                    g,
                    p.muted,
                    Segment::Menu,
                    &spoken,
                    Some(&count_tip),
                );
                bw::status_menu(ui, &r, |ui| {
                    counts_open = true;
                    self.count_summary(ui, v, editor.encoding());
                });
                count_stop = stop(&r);
            }
            stops.push(count_stop);
            if let Some((msg, is_error)) = &message {
                let color = if *is_error { p.error } else { p.muted };
                bw::status_elastic(ui, "message", msg, color, Segment::Static, fit.message);
            }
            let notice_stop = notice.and_then(|text| {
                let r = self.notice_segment(ui, &text, fit.notice);
                open_notice = r.clicked();
                fit.notice.and(stop(&r))
            });
            stops.push(notice_stop);
            ui.add_space((ui.available_width() - right).max(0.0));
            // Indentation of this tab; the same items as Tools ›
            // Indentation.
            let mut indent_stop = None;
            if fit.indent {
                let r = bw::status_segment(
                    ui,
                    "indentation",
                    indent_g,
                    p.muted,
                    Segment::Menu,
                    &indent,
                    Some(&indent_tip),
                );
                bw::status_menu(ui, &r, |ui| {
                    for item in menu::INDENT_ITEMS {
                        match item {
                            menu::Item::A(a) => {
                                let st = self.item_state(*a);
                                let text = self.t(st.label_id, &[]);
                                let clicked = if a.check().is_some() {
                                    ui.selectable_label(st.checked, text).clicked()
                                } else {
                                    ui.add_enabled(st.enabled, egui::Button::new(text))
                                        .clicked()
                                };
                                if clicked {
                                    action = Some(*a);
                                    ui.close();
                                }
                            }
                            menu::Item::Sep => {
                                ui.separator();
                            }
                            menu::Item::Sub(..) => {}
                        }
                    }
                });
                indent_stop = stop(&r);
            }
            stops.push(indent_stop);
            // Encoding: reopen or save with another one.
            let r = bw::status_segment(
                ui,
                "encoding",
                enc_g,
                p.muted,
                Segment::Menu,
                &encoding,
                Some(&enc_tip),
            );
            bw::status_menu(ui, &r, |ui| {
                for (a, enabled) in [
                    (MenuAction::ReopenWithEncoding, can_reopen),
                    (MenuAction::SaveWithEncoding, true),
                ] {
                    if ui
                        .add_enabled(enabled, egui::Button::new(self.t(a.label_id(), &[])))
                        .clicked()
                    {
                        action = Some(a);
                        ui.close();
                    }
                }
            });
            stops.push(stop(&r));
            // Line endings: convert the document.
            let r = bw::status_segment(
                ui,
                "line-endings",
                le_g,
                p.muted,
                Segment::Menu,
                &le,
                Some(&le_tip),
            );
            bw::status_menu(ui, &r, |ui| {
                for (a, label, on) in [
                    (
                        MenuAction::ToLf,
                        "line-ending-lf",
                        matches!(current_le, LineEnding::Lf | LineEnding::None),
                    ),
                    (
                        MenuAction::ToCrLf,
                        "line-ending-crlf",
                        current_le == LineEnding::CrLf,
                    ),
                ] {
                    if ui.selectable_label(on, self.t(label, &[])).clicked() {
                        action = Some(a);
                        ui.close();
                    }
                }
            });
            stops.push(stop(&r));
            // Click the language to choose another one for this tab.
            let r = bw::status_segment(
                ui,
                "language",
                lang_g,
                p.muted,
                Segment::Menu,
                &lang,
                Some(&lang_tip),
            );
            bw::status_menu(ui, &r, |ui| {
                lang_menu_open = true;
                // The palette's Choose Syntax Language… list has the
                // same rows (#479): Detect automatically and Plain Text,
                // then bundled and user languages in one list by name
                // (#467).
                let rows = self.language_rows();
                let current = self.language_row(id, &rows);
                let (fixed, langs) = rows.split_at(2);
                for (i, (label, c)) in fixed.iter().enumerate() {
                    if ui.selectable_label(i == current, label).clicked() {
                        choice = Some(c.clone());
                        ui.close();
                    }
                }
                ui.separator();
                let mut list = egui::ScrollArea::vertical().max_height(LANG_LIST_HEIGHT);
                // The current choice in view as the menu opens (#481);
                // not in the invisible sizing pass of its first frame,
                // whose scrolling is not kept.
                if reveal_lang && !ui.is_sizing_pass() {
                    revealed = true;
                    if let Some(row) = current.checked_sub(2) {
                        let s = ui.spacing();
                        let text = ui.text_style_height(&egui::TextStyle::Button);
                        let step = s.interact_size.y.max(text + 2.0 * s.button_padding.y)
                            + s.item_spacing.y;
                        let offset = crate::palette::centred_offset(row, step, LANG_LIST_HEIGHT);
                        list = list.vertical_scroll_offset(offset);
                    }
                }
                list.show(ui, |ui| {
                    for (i, (label, c)) in langs.iter().enumerate() {
                        let on = i + 2 == current;
                        let r = ui.selectable_label(on, label);
                        if r.clicked() {
                            choice = Some(c.clone());
                            ui.close();
                        }
                    }
                });
                self.language_menu_footer(ui, &mut action);
            });
            stops.push(stop(&r));
        });
        self.focus.now.status = crate::focus::status_bar_stops(stops);
        self.counts_open = counts_open;
        // The language menu opened: pick up edited `.language` files.
        if lang_menu_open && !self.user_langs.menu_open {
            self.refresh_user_languages();
        }
        self.user_langs.menu_open = lang_menu_open;
        self.user_langs.reveal = lang_menu_open && reveal_lang && !revealed;
        if open_notice {
            self.open_update_notice();
        }
        // A choice here changes what the editor, drawn before the bar
        // (#737), showed this frame: one more frame shows it.
        if let Some(a) = action {
            let ctx = ui.ctx().clone();
            self.dispatch(a, &ctx);
            ctx.request_repaint();
        }
        if let Some(c) = choice {
            self.choose_language(id, c);
            ui.ctx().request_repaint();
        }
    }

    /// The status bar of a viewer tab (#187): the message and the update
    /// notice, and at the right the log's line count and encoding, or the
    /// comparison's number of changes, in the same segments (#549).
    fn viewer_status_bar(&mut self, ui: &mut egui::Ui) {
        use crate::barwidgets::{self as bw, Segment};
        let p = theme::palette(ui.ctx());
        let id = self.ws.active().id;
        // Left to right.
        let items: Vec<String> = if let Some(log) = self.logs.get(&id) {
            vec![
                self.t("log-lines", &[("count", (log.line_count() as i64).into())]),
                self.log_encoding_label(log),
            ]
        } else if let Some(c) = self.compares.get(&id) {
            vec![self.t(
                "compare-count",
                &[("count", (c.diff.hunks.len() as i64).into())],
            )]
        } else {
            Vec::new()
        };
        let text = |t: &str| bw::status_text(ui, bw::status_job(ui, t), None);
        let width = |g: &std::sync::Arc<egui::Galley>| g.size().x + 2.0 * bw::STATUS_PAD;
        let items: Vec<_> = items.into_iter().map(|t| (text(&t), t)).collect();
        let notice = self.update_notice_text();
        let message = self.status.clone();
        let right: f32 = items.iter().map(|(g, _)| width(g)).sum();
        let fit = bw::fit_status(
            ui.available_width(),
            bw::StatusWidths {
                fixed: right,
                message: message.as_ref().map_or(0.0, |(m, _)| width(&text(m))),
                notice: notice.as_ref().map_or(0.0, |n| width(&text(n))),
                ..Default::default()
            },
        );
        let mut open_notice = false;
        let mut notice_stop = None;
        bw::status_row(ui, |ui| {
            if let Some((msg, is_error)) = &message {
                let color = if *is_error { p.error } else { p.muted };
                bw::status_elastic(ui, "message", msg, color, Segment::Static, fit.message);
            }
            if let Some(text) = notice {
                let r = self.notice_segment(ui, &text, fit.notice);
                open_notice = r.clicked();
                notice_stop = fit.notice.map(|_| r.id);
            }
            ui.add_space((ui.available_width() - right).max(0.0));
            for (i, (g, item)) in items.into_iter().enumerate() {
                let key = format!("viewer-{i}");
                bw::status_segment(ui, &key, g, p.muted, Segment::Static, &item, None);
            }
        });
        self.focus.now.status = notice_stop.into_iter().collect();
        if open_notice {
            self.open_update_notice();
        }
    }

    /// The update notice's text (#295), if an automatic check found one.
    fn update_notice_text(&self) -> Option<String> {
        Some(match self.update_notice.as_ref()? {
            FoundUpdate::Release(version, _) => self.t(
                "update-status-available",
                &[("version", version.clone().into())],
            ),
            FoundUpdate::Nightly(date, _) => {
                self.t("update-status-nightly", &[("date", date.clone().into())])
            }
        })
    }

    /// The update notice in the status bar (#295, #549): a flat segment
    /// in the accent (the text colour where a theme's accent is below
    /// 4.5:1 on the bar) that opens the Update dialog, announced politely
    /// when it appears; elided (or, `fit` `None`, hidden) for lack of
    /// room.
    fn notice_segment(
        &self,
        ui: &mut egui::Ui,
        text: &str,
        fit: crate::barwidgets::Shown,
    ) -> egui::Response {
        use crate::barwidgets::{self as bw, Segment};
        let p = theme::palette(ui.ctx());
        let color = if crate::dialogbuttons::contrast(p.accent, p.surface) >= 4.5 {
            p.accent
        } else {
            p.text
        };
        bw::status_elastic(ui, "notice", text, color, Segment::Button, fit)
    }

    /// Clicking the notice: the Update dialog, and the notice is gone.
    fn open_update_notice(&mut self) {
        if let Some(found) = self.update_notice.take() {
            self.dialog = Some(Dialog::Update(found));
        }
    }

    fn dialogs(&mut self, ctx: &egui::Context) {
        let focus_key = egui::Id::unique("text3-dialog-focused");
        let Some(dialog) = self.dialog.clone() else {
            // The next dialog's default button takes focus again.
            ctx.data_mut(|d| d.remove::<bool>(focus_key));
            return;
        };
        let name = self.display_name();
        let mut close = false;
        let mut after: Option<Action> = None;
        let history_on = self.history.is_some() && self.settings.local_history;
        // `focus_key` is set once the default button has taken focus.
        // The backdrop does not close the dialog (a choice is never lost
        // to a stray click); Escape picks Cancel in the button row.
        let modal_id = egui::Id::unique("text3-dialog");
        egui::Modal::new(modal_id).show(ctx, |ui| {
            ui.set_max_width(420.0);
            let (title, body) = match &dialog {
                Dialog::Unsaved(_) => (
                    self.t("dialog-unsaved-title", &[("name", name.clone().into())]),
                    self.t("dialog-unsaved-body", &[]),
                ),
                Dialog::Conflict => (
                    self.t("dialog-conflict-title", &[("name", name.clone().into())]),
                    self.t("dialog-conflict-body", &[]),
                ),
                Dialog::ReadOnly => (
                    self.t("dialog-readonly-title", &[("name", name.clone().into())]),
                    self.t("dialog-readonly-body", &[]),
                ),
                Dialog::Error(msg) => (msg.clone(), String::new()),
                Dialog::OpenLink(url) => (self.t("dialog-open-link-title", &[]), url.clone()),
                Dialog::ConfirmRevert => (
                    self.t("revert-title", &[("name", self.display_name().into())]),
                    self.t("revert-body", &[]),
                ),
                Dialog::ConfirmPurge => (
                    self.t("history-purge-title", &[]),
                    self.t("history-purge-body", &[]),
                ),
                Dialog::ConfirmReplaceFiles(count, files) => (
                    self.t(
                        "replace-files-title",
                        &[
                            ("count", (*count as i64).into()),
                            ("files", (*files as i64).into()),
                        ],
                    ),
                    self.t("replace-files-body", &[]),
                ),
                Dialog::Update(FoundUpdate::Release(version, _)) => (
                    self.t(
                        "update-available-title",
                        &[("version", version.clone().into())],
                    ),
                    self.t("update-available-body", &[]),
                ),
                Dialog::Update(FoundUpdate::Nightly(date, _)) => (
                    self.t("update-nightly-title", &[]),
                    self.t("update-nightly-body", &[("date", date.clone().into())]),
                ),
            };
            let body = match &dialog {
                Dialog::ConfirmReplaceFiles(..) if !history_on => {
                    format!("{body} {}", self.t("replace-files-no-history", &[]))
                }
                _ => body,
            };
            // For screen readers: a dialog named by its title.
            let (name_a11y, desc) = (title.clone(), body.clone());
            ui.ctx().accesskit_node_builder(modal_id, |n| {
                n.set_role(egui::accesskit::Role::Dialog);
                n.set_label(name_a11y);
                if !desc.is_empty() {
                    n.set_description(desc);
                }
            });
            ui.strong(title);
            if !body.is_empty() {
                if matches!(dialog, Dialog::OpenLink(_)) {
                    // The whole address, selectable, scheme and host first.
                    ui.add(
                        egui::Label::new(egui::RichText::new(&body).monospace())
                            .selectable(true)
                            .wrap(),
                    );
                } else {
                    ui.label(body);
                }
            }
            ui.add_space(8.0);
            use crate::dialogbuttons::{Button, Role};
            enum Then {
                Close(Option<Action>),
                Open(String),
            }
            let b = |label: String, role: Role| Button { label, role };
            let cancel = || b(self.t("button-cancel", &[]), Role::Cancel);
            // (buttons, what each does, the default button)
            let (buttons, thens, default): (Vec<Button>, Vec<Then>, usize) = match &dialog {
                Dialog::Unsaved(then) => (
                    vec![
                        b(self.t("button-save", &[]), Role::Primary),
                        b(self.t("button-dont-save", &[]), Role::Destructive),
                        cancel(),
                    ],
                    vec![
                        Then::Close(Some(Action::SaveThen(*then))),
                        Then::Close(Some(Action::Proceed(*then))),
                        Then::Close(None),
                    ],
                    0,
                ),
                Dialog::Conflict => (
                    vec![
                        b(self.t("button-save-as", &[]), Role::Primary),
                        b(self.t("button-overwrite", &[]), Role::Destructive),
                        cancel(),
                    ],
                    vec![
                        Then::Close(Some(Action::SaveAs)),
                        Then::Close(Some(Action::Overwrite)),
                        Then::Close(None),
                    ],
                    0,
                ),
                Dialog::ReadOnly => (
                    vec![b(self.t("button-save-as", &[]), Role::Primary), cancel()],
                    vec![Then::Close(Some(Action::SaveAs)), Then::Close(None)],
                    0,
                ),
                Dialog::ConfirmRevert => (
                    vec![
                        b(self.t("revert-confirm", &[]), Role::Destructive),
                        cancel(),
                    ],
                    vec![Then::Close(Some(Action::Revert)), Then::Close(None)],
                    1,
                ),
                Dialog::ConfirmReplaceFiles(_, files) => (
                    vec![
                        b(
                            self.t(
                                "replace-files-confirm",
                                &[("files", (*files as i64).into())],
                            ),
                            Role::Destructive,
                        ),
                        cancel(),
                    ],
                    vec![Then::Close(Some(Action::ReplaceInFiles)), Then::Close(None)],
                    1,
                ),
                Dialog::ConfirmPurge => (
                    vec![
                        b(self.t("history-purge-confirm", &[]), Role::Destructive),
                        cancel(),
                    ],
                    vec![Then::Close(Some(Action::PurgeHistory)), Then::Close(None)],
                    1,
                ),
                Dialog::Update(found) => (
                    vec![
                        b(self.t("update-open-page", &[]), Role::Primary),
                        b(self.t("update-later", &[]), Role::Cancel),
                    ],
                    vec![Then::Open(found.page().to_owned()), Then::Close(None)],
                    0,
                ),
                // The address comes from a document: a stray Return must
                // not open it, so Cancel is the default.
                Dialog::OpenLink(url) => (
                    vec![b(self.t("button-open", &[]), Role::Primary), cancel()],
                    vec![Then::Open(url.clone()), Then::Close(None)],
                    1,
                ),
                Dialog::Error(_) => (
                    vec![b(self.t("button-ok", &[]), Role::Cancel)],
                    vec![Then::Close(None)],
                    0,
                ),
            };
            let p = crate::theme::palette(ui.ctx());
            let first = !ui
                .ctx()
                .data(|d| d.get_temp::<bool>(focus_key).unwrap_or(false));
            ui.ctx().data_mut(|d| d.insert_temp(focus_key, true));
            if let Some(i) = crate::dialogbuttons::row(ui, p, &buttons, default, first) {
                close = true;
                match &thens[i] {
                    Then::Close(a) => after = *a,
                    Then::Open(url) => ui.ctx().open_url(egui::OpenUrl::new_tab(url)),
                }
            }
        });
        if close {
            self.dialog = None;
            if after.is_none() {
                // Cancelled: a later quit records the session afresh (the
                // texts hot exit wrote stay as ordinary checkpoints).
                self.quit_recorded = false;
                self.hot_exited.clear();
                self.quit_history_done = false;
            }
            self.focus_active();
            match after {
                Some(Action::SaveThen(then)) => {
                    if self.save() {
                        self.proceed(then, ctx);
                    }
                }
                Some(Action::Proceed(then)) => self.proceed(then, ctx),
                Some(Action::SaveAs) => {
                    self.save_as();
                }
                Some(Action::Revert) => self.revert(),
                Some(Action::ReplaceInFiles) => self.replace_in_files(ctx),
                Some(Action::PurgeHistory) => self.purge_history(),
                Some(Action::Overwrite) => {
                    let o = self.editor_mut().save_overwrite();
                    self.handle_save(o);
                }
                None => {}
            }
        }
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
        self.poll_quit_wait(ctx);
        self.poll_terminate(ctx);
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.ctx = ctx.clone();
        if self.native_window.is_none() {
            self.native_window = Some(native_window(frame));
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
        self.poll_fonts(&ctx);
        self.poll_user_languages();
        self.poll_themes();
        if self.print_needs_poll() {
            self.poll_print(&ctx);
        }
        self.focus_frame_start(&ctx);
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
        // A close a signal asked for (#616) is not stopped either: unlike
        // `allow_close`, on_exit still records the session then.
        if ctx.input(|i| i.viewport().close_requested()) && !self.allow_close && !self.terminating {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            if self.dialog.is_none() {
                self.request_quit(&ctx);
            }
        }

        let mut actions = Vec::new();
        // Cmd/Ctrl+= also zooms in (US layouts), whatever the menu shows.
        if self.dialog.is_none() {
            let eq = egui::KeyboardShortcut::new(egui::Modifiers::COMMAND, egui::Key::Equals);
            let plus = egui::KeyboardShortcut::new(egui::Modifiers::COMMAND, egui::Key::Plus);
            if ctx.input_mut(|i| i.consume_shortcut(&eq) || i.consume_shortcut(&plus)) {
                actions.push(MenuAction::ZoomIn);
            }
        }
        // Which of them came from a keyboard shortcut.
        let mut keyed = Vec::new();
        #[cfg(target_os = "macos")]
        if let Some(m) = &self.native_menu {
            for (a, key) in m.poll() {
                actions.push(a);
                if key {
                    keyed.push(a);
                }
            }
        }
        // Without a native menu, file, tab and quit shortcuts are handled
        // here; editing shortcuts arrive as key events in the view.
        if !self.has_native_menu() && self.dialog.is_none() && self.recording.is_none() {
            let text_field = self.text_field_focused(&ctx);
            // Settings › Toolbar's list moves items with Alt+Up/Down (#548).
            let toolbar_list = ctx.memory(|m| m.focused()) == Some(crate::toolbarview::list_id());
            for a in MenuAction::ALL {
                // Clipboard shortcuts arrive as clipboard events; editing
                // commands belong to the focused text field if it is not
                // the editor.
                let skip = matches!(a, MenuAction::Cut | MenuAction::Copy | MenuAction::Paste)
                    || (text_field && a.edits_text())
                    || (toolbar_list
                        && a.shortcut(&self.settings.keymap)
                            .is_some_and(|s| crate::toolbarview::is_list_key(s.logical_key)));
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
                            i.consume_shortcut(&s)
                        }
                    })
                {
                    actions.push(a);
                    keyed.push(a);
                }
            }
        }

        if !self.has_native_menu() && self.focus_mode.is_none() {
            let p = theme::palette(&ctx);
            let frame = egui::Frame::NONE
                .fill(p.surface)
                .inner_margin(egui::Margin::symmetric(6, 2));
            egui::Panel::top("menu").frame(frame).show(ui, |ui| {
                let label = |id: &str| self.t(id, &[]);
                let state = |a| self.item_state(a);
                if let Some(a) = menu::in_window(ui, &label, &state, &self.settings.keymap) {
                    actions.push(a);
                }
            });
        }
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
        self.update_syntax(&ctx);
        self.update_words();
        let mut status_slot = None;
        if focus_mode {
            self.status_chip(&ctx);
        } else {
            let slot = self.status_slot(ui);
            self.focus.now.rects.push((Region::Status, slot.panel));
            status_slot = Some(slot);
        }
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
        self.take_focus_go();
        if let Some(rule) = self.toolbar_surrender.take() {
            ctx.options_mut(|o| o.input_options.surrender_focus_on = rule);
        }

        self.poll_update();
        self.poll_purge();
        self.dialogs(&ctx);
        self.floating_last = self.floating_now.take();
        self.one_floating_window();
        self.settings_window(&ctx);
        self.default_apps_window(&ctx);
        self.history_window(&ctx);
        self.replace_preview_window(&ctx);
        self.about_window(&ctx);
        self.encoding_window(&ctx);
        // After a command run from the palette: keyboard focus goes back
        // to the document unless the command moved it somewhere (a dialog,
        // another prompt, a window's field).
        if std::mem::take(&mut self.refocus)
            && !self.palette.open
            && self.dialog.is_none()
            && ctx
                .memory(|m| m.focused())
                .is_none_or(|f| Some(f) == self.palette.field)
        {
            self.focus_active();
        }
        if !self.palette.open || self.palette.mode != crate::palette::Mode::Anything {
            self.end_goto();
        }
        if self.palette.open
            && self.dialog.is_none()
            && self.palette.mode != crate::palette::Mode::Commands
        {
            self.goto_palette(&ctx);
        } else if self.palette.open && self.dialog.is_none() {
            let entries: Vec<Entry> = MenuAction::ALL
                .into_iter()
                .filter(|a| *a != MenuAction::CommandPalette)
                .filter(|a| a.available())
                .map(|a| Entry {
                    action: a,
                    label: self.t(a.label_id(), &[]).trim_end_matches('…').to_owned(),
                    shortcut: a
                        .shortcut(&self.settings.keymap)
                        .map(|s| ctx.format_shortcut(&s))
                        .unwrap_or_default(),
                    enabled: self.enabled(a),
                })
                .collect();
            let hint = self.t("palette-placeholder", &[]);
            if let Some(a) = self.palette.show(&ctx, &entries, &hint) {
                self.dispatch(a, &ctx);
                self.refocus = true;
                ctx.request_repaint();
            } else if !self.palette.open {
                self.focus_active();
            }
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
    }

    fn raw_input_hook(&mut self, _ctx: &egui::Context, raw_input: &mut egui::RawInput) {
        raw_input.max_texture_side = raw_input.max_texture_side.map(atlas_side);
        if self.bench.is_some() {
            self.bench_input(raw_input);
        }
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

/// The window's size and place (#421).
#[derive(Debug, Default)]
struct WindowPlace {
    /// How the window was created from the session; `None` for the
    /// default window. Linux: the window manager keeps it on the screen.
    #[cfg_attr(not(any(windows, target_os = "macos")), allow(dead_code))]
    start: Option<text3_app::screenfit::Start>,
    /// A restored window at its saved place (no other instance running).
    #[cfg_attr(not(any(windows, target_os = "macos")), allow(dead_code))]
    keep_visible: bool,
    tracker: text3_app::screenfit::Tracker,
    /// macOS: the last frame seen, and whether it filled a work area.
    #[cfg(target_os = "macos")]
    last_outer: Option<egui::Rect>,
    #[cfg(target_os = "macos")]
    zoomed: bool,
}

/// The monitors' work areas in points (#342, #421). Windows gives physical
/// pixels, converted with the window's own scale, as egui converts the
/// window's place; macOS already gives points.
#[cfg(any(target_os = "windows", target_os = "macos"))]
fn work_areas(ctx: &egui::Context) -> Vec<text3_app::screenfit::Area> {
    let scale = if cfg!(windows) {
        ctx.pixels_per_point() as f64
    } else {
        1.0
    };
    text3_platform::work_areas()
        .into_iter()
        .map(|[l, t, r, b]| text3_app::screenfit::Area {
            pos: [(l / scale) as f32, (t / scale) as f32],
            size: [((r - l) / scale) as f32, ((b - t) / scale) as f32],
        })
        .collect()
}

impl Shell {
    /// First frame, Windows and macOS: keep the window on a connected
    /// screen. The default window (Windows only: small or scaled screens,
    /// where Windows cascades it partly off the screen, #342) and a window
    /// restored from the session (#421: a monitor that is gone, a scale
    /// change, another instance's shift) are moved back inside a work area
    /// and shrunk only if moving is not enough; a restored window at its
    /// saved place stays while its title bar can be grabbed. eframe keeps
    /// the window hidden until the first frame is drawn, so the change does
    /// not show. If the window's place is not known yet, nothing is done.
    #[cfg(any(target_os = "windows", target_os = "macos"))]
    fn fit_to_screen(&mut self, ctx: &egui::Context) {
        use text3_app::screenfit::{Window, check};
        let start = self.window.start;
        // macOS places a default window well itself.
        if cfg!(target_os = "macos") && start.is_none() {
            return;
        }
        let (outer, inner, full) = ctx.input(|i| {
            let v = i.viewport();
            (v.outer_rect, v.inner_rect, v.fullscreen == Some(true))
        });
        let (Some(outer), Some(inner)) = (outer, inner) else {
            return;
        };
        if full {
            return;
        }
        let areas = work_areas(ctx);
        let keep = self.window.keep_visible;
        // A maximized window is placed by the system; the normal frame it
        // returns to must be reachable too.
        if let Some(s) = start.filter(|s| s.maximized) {
            let Some(saved_pos) = s.outer_pos else { return };
            // Windows: saved in pixels; this window's points.
            let scale = if cfg!(windows) {
                ctx.pixels_per_point()
            } else {
                1.0
            };
            let pos = text3_app::screenfit::points(saved_pos, scale);
            let frame = (outer.size() - inner.size()).max(egui::Vec2::ZERO);
            let normal = Window {
                outer_pos: pos,
                outer_size: [s.inner_size[0] + frame.x, s.inner_size[1] + frame.y],
                inner_size: s.inner_size,
            };
            let Some(fit) = check(normal, &areas, keep) else {
                return;
            };
            // Rare (its monitor is gone): leave and re-enter maximized.
            let size = fit.inner_size.unwrap_or(s.inner_size);
            let pos = fit.outer_pos.unwrap_or(pos);
            ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(size.into()));
            ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(pos.into()));
            ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(true));
            self.window.tracker =
                text3_app::screenfit::Tracker::new(Some(text3_app::screenfit::Saved {
                    outer_pos: text3_app::screenfit::pixels(pos, scale),
                    inner_size: size,
                    maximized: true,
                }));
            return;
        }
        let window = Window {
            outer_pos: outer.min.into(),
            outer_size: outer.size().into(),
            inner_size: inner.size().into(),
        };
        let Some(fit) = check(window, &areas, keep && start.is_some()) else {
            return;
        };
        if let Some(size) = fit.inner_size {
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(size.into()));
        }
        if let Some(pos) = fit.outer_pos {
            ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(pos.into()));
        }
    }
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
mod tab_strip_tests {
    use super::*;

    struct Harness {
        shell: Shell,
        ctx: egui::Context,
        time: f64,
        width: f32,
        /// Textures kept for pictures ([`shoot`]); dropped otherwise.
        textures: Option<test_render::Textures>,
    }

    impl Harness {
        fn new(width: f32) -> Self {
            Self::with(width, false)
        }

        /// `pictures`: keep egui's textures, for [`shoot`].
        fn with(width: f32, pictures: bool) -> Self {
            let shell = Shell::new(
                Workspace::new(None),
                Localizer::new(&["en-US"]).unwrap(),
                Vec::new(),
                0,
                None,
                Settings::default(),
                None,
            );
            let ctx = egui::Context::default();
            theme::install(&ctx);
            assert_eq!(
                ctx.global_style().scroll_animation,
                egui::style::ScrollAnimation::none()
            );
            let mut h = Self {
                shell,
                ctx,
                time: 0.0,
                width,
                textures: pictures.then(test_render::Textures::default),
            };
            h.frame(Vec::new());
            h
        }

        /// One frame; the AccessKit update when AccessKit is on.
        fn frame(&mut self, events: Vec<egui::Event>) -> Option<egui::accesskit::TreeUpdate> {
            self.time += 0.05;
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(self.width, 300.0),
                )),
                time: Some(self.time),
                events,
                ..Default::default()
            };
            let shell = &mut self.shell;
            let mut out = self.ctx.run_ui(input, |ui| {
                let ctx = ui.ctx().clone();
                egui::Panel::top("tabs").show(ui, |ui| shell.tab_bar(ui, &ctx));
                shell.focus.end_frame(&ctx);
            });
            match &mut self.textures {
                Some(t) => t.apply(&mut out.textures_delta),
                None => out.textures_delta.clear(),
            }
            out.platform_output.accesskit_update
        }

        fn button(&self, pos: egui::Pos2, pressed: bool) -> egui::Event {
            egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            }
        }

        fn click(&mut self, pos: egui::Pos2) {
            self.frame(vec![egui::Event::PointerMoved(pos)]);
            self.frame(vec![self.button(pos, true)]);
            self.frame(vec![self.button(pos, false)]);
            // Layout settles (and scrolling applies) a pass later; widget
            // rectangles read back are a pass behind.
            self.frame(Vec::new());
            self.frame(Vec::new());
            self.frame(Vec::new());
        }

        /// The new-tab button: the strip's last keyboard stop.
        fn plus(&self) -> egui::Rect {
            let id = *self.shell.focus.last.tabs.last().unwrap();
            self.ctx.read_response(id).unwrap().rect
        }
    }

    /// The 24×24 close target keeps the tab's height (#195): measured
    /// 30 px with the earlier 16 px button and 5 px margins.
    #[test]
    fn tabs_keep_their_height_with_the_larger_close_target() {
        let h = Harness::new(600.0);
        let id = h.shell.focus.last.tabs[0];
        let tab = h.ctx.read_response(id).unwrap().rect;
        assert_eq!(tab.height(), 30.0);
    }

    #[test]
    fn plus_button_opens_a_new_tab_after_the_last_one() {
        let mut h = Harness::new(800.0);
        assert_eq!(h.shell.ws.len(), 1);
        // Tab, close button, then "+" right after the tab.
        assert_eq!(h.shell.focus.last.tabs.len(), 3);
        let tab = h
            .ctx
            .read_response(h.shell.focus.last.tabs[0])
            .unwrap()
            .rect;
        let plus = h.plus();
        assert!((plus.left() - tab.right()).abs() < 1.0, "{tab:?} {plus:?}");
        h.click(plus.center());
        assert_eq!(h.shell.ws.len(), 2);
        assert_eq!(h.shell.ws.active_index(), 1);
        assert_eq!(h.shell.focus.last.tabs.len(), 5);
        let plus = h.plus();
        assert!(plus.left() > tab.right() + 10.0, "after the second tab");
        h.click(plus.center());
        assert_eq!(h.shell.ws.len(), 3);
    }

    #[test]
    fn plus_button_stays_in_view_when_tabs_overflow() {
        let mut h = Harness::new(400.0);
        for _ in 0..30 {
            h.shell.ws.new_tab();
        }
        h.frame(Vec::new());
        h.frame(Vec::new());
        h.frame(Vec::new());
        let plus = h.plus();
        assert!(plus.right() <= 400.0 + 0.5, "{plus:?}");
        assert!(plus.left() >= 0.0);
        h.click(plus.center());
        assert_eq!(h.shell.ws.len(), 32);
        // The new (active) tab is scrolled into view, left of "+", without
        // frames of scroll animation to wait for (#520; it took 20): egui
        // applies a scroll target one pass after it is set, and rectangles
        // read back are a pass behind.
        h.frame(Vec::new());
        let active = h.shell.focus.last.active_tab.unwrap();
        let tab = h.ctx.read_response(active).unwrap().rect;
        let plus = h.plus();
        assert!(tab.right() <= plus.left() + 0.5, "{tab:?} {plus:?}");
        assert!(tab.left() >= 0.0, "{tab:?}");
    }

    /// The step rule alone (#550), with 100 px tabs and a 250 px view.
    #[test]
    fn tab_scroll_step_moves_by_one_tab() {
        let tabs_at = |offset: f32| -> Vec<egui::Rangef> {
            (0..6)
                .map(|i| {
                    let x = i as f32 * 100.0 - offset;
                    egui::Rangef::new(x, x + 100.0)
                })
                .collect()
        };
        let view = egui::Rangef::new(0.0, 250.0);
        let max = 600.0 - 250.0;
        // ›: tab 2 (200–300) is cut; its end comes to the view's end.
        assert_eq!(tab_scroll_step(&tabs_at(0.0), view, 0.0, max, true), 50.0);
        assert_eq!(
            tab_scroll_step(&tabs_at(50.0), view, 50.0, max, true),
            150.0
        );
        // At the end it stays.
        assert_eq!(tab_scroll_step(&tabs_at(max), view, max, max, true), max);
        // ‹: the first fully visible tab at 150 is tab 2; tab 1 to the start.
        assert_eq!(
            tab_scroll_step(&tabs_at(150.0), view, 150.0, max, false),
            100.0
        );
        // Tab 0 partly hidden: it comes to the start.
        assert_eq!(tab_scroll_step(&tabs_at(50.0), view, 50.0, max, false), 0.0);
        assert_eq!(tab_scroll_step(&tabs_at(0.0), view, 0.0, max, false), 0.0);
        // A tab wider than the view: › shows its start first, then its end.
        let wide = [
            egui::Rangef::new(0.0, 100.0),
            egui::Rangef::new(100.0, 500.0),
        ];
        assert_eq!(tab_scroll_step(&wide, view, 0.0, 250.0, true), 100.0);
        let wide = [
            egui::Rangef::new(-100.0, 0.0),
            egui::Rangef::new(0.0, 400.0),
        ];
        assert_eq!(tab_scroll_step(&wide, view, 100.0, 250.0, true), 250.0);
    }

    /// The step rule with tabs of mixed widths (80, 150, 60, 200, 90 and
    /// 120 px) in a 250 px view (#550 review), including ‹ with a tab
    /// partly hidden on the left.
    #[test]
    fn tab_scroll_step_with_mixed_widths() {
        let widths = [80.0, 150.0, 60.0, 200.0, 90.0, 120.0];
        let tabs_at = |offset: f32| -> Vec<egui::Rangef> {
            let mut x = -offset;
            widths
                .iter()
                .map(|w| {
                    let t = egui::Rangef::new(x, x + w);
                    x += w;
                    t
                })
                .collect()
        };
        let view = egui::Rangef::new(0.0, 250.0);
        let max = 700.0 - 250.0;
        let step =
            |offset: f32, right: bool| tab_scroll_step(&tabs_at(offset), view, offset, max, right);
        // ›: each cut-off tab in turn ends at the view's end.
        assert_eq!(step(0.0, true), 40.0, "the 60 px tab");
        assert_eq!(step(40.0, true), 240.0, "the 200 px tab");
        assert_eq!(step(240.0, true), 330.0, "the 90 px tab");
        assert_eq!(step(330.0, true), max, "the last tab");
        assert_eq!(step(max, true), max, "at the end");
        // ‹ at 240: the 60 px tab is at −10…50, partly hidden; the first
        // fully visible is the 200 px tab, so the 60 px tab comes to the
        // start.
        assert_eq!(step(240.0, false), 230.0);
        // Then the 150 px tab, then the first.
        assert_eq!(step(230.0, false), 80.0);
        assert_eq!(step(80.0, false), 0.0);
        // A partly hidden first tab comes fully into view.
        assert_eq!(step(30.0, false), 0.0);
    }

    /// A strip with the tab scroll arrows' setting `on` and `tabs` tabs,
    /// the first active (scrolled to the start), with AccessKit.
    fn arrows(width: f32, tabs: usize, on: bool) -> Harness {
        arrows_with(width, tabs, on, false)
    }

    /// [`arrows`], keeping textures for pictures when `pictures`.
    fn arrows_with(width: f32, tabs: usize, on: bool, pictures: bool) -> Harness {
        let mut h = Harness::with(width, pictures);
        h.ctx.enable_accesskit();
        h.shell.settings.tab_scroll_arrows = on;
        for _ in 1..tabs {
            h.shell.ws.new_tab();
        }
        h.shell.ws.activate(0);
        for _ in 0..4 {
            h.frame(Vec::new());
        }
        h
    }

    /// What a frame shows of the strip: the arrows' AccessKit nodes by
    /// name (id, node) and the tabs' horizontal extents.
    struct Strip {
        left: Option<(egui::accesskit::NodeId, egui::accesskit::Node)>,
        right: Option<(egui::accesskit::NodeId, egui::accesskit::Node)>,
        tabs: Vec<egui::Rangef>,
    }

    impl Harness {
        fn strip(&mut self) -> Strip {
            let update = self.frame(Vec::new()).expect("AccessKit is on");
            let (left_l, right_l) = (
                self.shell.t("tabs-scroll-left", &[]),
                self.shell.t("tabs-scroll-right", &[]),
            );
            let find = |label: &str| {
                update
                    .nodes
                    .iter()
                    .find(|(_, n)| n.label() == Some(label))
                    .map(|(id, n)| (*id, n.clone()))
            };
            // Each tab's stop is followed by its close button's.
            let stops = &self.shell.focus.last.tabs;
            let tabs: Vec<egui::Rangef> = stops[..stops.len() - 1]
                .iter()
                .step_by(2)
                .map(|id| self.ctx.read_response(*id).unwrap().rect.x_range())
                .collect();
            Strip {
                left: find(&left_l),
                right: find(&right_l),
                tabs,
            }
        }

        fn bounds(node: &egui::accesskit::Node) -> egui::Rect {
            let b = node.bounds().expect("laid out");
            egui::Rect::from_min_max(
                egui::pos2(b.x0 as f32, b.y0 as f32),
                egui::pos2(b.x1 as f32, b.y1 as f32),
            )
        }

        /// The strip's visible part for tabs: after the arrows, before +.
        fn view(&mut self) -> egui::Rangef {
            let s = self.strip();
            let start = s
                .right
                .as_ref()
                .map_or(0.0, |(_, n)| Self::bounds(n).right() + 1.0);
            egui::Rangef::new(start, self.plus().left())
        }
    }

    /// The arrows show only with the setting on and the tabs overflowing,
    /// and reserve no space otherwise (#550).
    #[test]
    fn tab_scroll_arrows_show_only_when_on_and_overflowing() {
        let mut off = arrows(400.0, 30, false);
        let s = off.strip();
        assert!(s.left.is_none() && s.right.is_none(), "setting off");
        // The strip's start (the panel's margin).
        let start = s.tabs[0].min;
        let mut fits = arrows(800.0, 2, true);
        let s = fits.strip();
        assert!(s.left.is_none() && s.right.is_none(), "everything fits");
        assert_eq!(s.tabs[0].min, start, "no space reserved");
        let mut over = arrows(400.0, 30, true);
        let s = over.strip();
        let (_, left) = s.left.expect("‹ by its name");
        let (_, right) = s.right.expect("› by its name");
        assert_eq!(left.role(), egui::accesskit::Role::Button);
        assert_eq!(right.role(), egui::accesskit::Role::Button);
        let (l, r) = (Harness::bounds(&left), Harness::bounds(&right));
        assert_eq!(l.left(), start, "at the strip's left end");
        assert_eq!((l.width(), r.width()), (24.0, 24.0));
        assert_eq!(l.height(), over.plus().height(), "the strip's height");
        assert!(r.left() >= l.right() - 0.5);
        assert!(
            s.tabs[0].min >= r.right() + 0.5,
            "the tabs follow the arrows"
        );
        // The + stays at the strip's end.
        let plus = over.plus();
        assert!(plus.right() <= 400.5 && plus.left() > 300.0, "{plus:?}");
        // Closing tabs until they fit hides the arrows again.
        while over.shell.ws.len() > 2 {
            over.shell.ws.close(over.shell.ws.len() - 1);
        }
        // Rectangles read back are a pass behind.
        over.frame(Vec::new());
        let s = over.strip();
        assert!(s.left.is_none() && s.right.is_none(), "fits again");
        assert_eq!(s.tabs[0].min, start);
    }

    /// Each arrow is disabled at its end; neither is a keyboard stop, and
    /// the strip's focus cycle is unchanged (#550).
    #[test]
    fn tab_scroll_arrows_disabled_at_their_ends_and_not_tab_stops() {
        let mut h = arrows(400.0, 30, true);
        let s = h.strip();
        let (_, left) = s.left.unwrap();
        let (_, right) = s.right.unwrap();
        assert!(left.is_disabled(), "‹ at the start");
        assert!(!right.is_disabled());
        assert!(right.supports_action(egui::accesskit::Action::Click));
        assert!(!right.supports_action(egui::accesskit::Action::Focus));
        // Each tab and its close button, then +: nothing for the arrows.
        assert_eq!(h.shell.focus.last.tabs.len(), 2 * 30 + 1);
        h.shell.ws.activate(29);
        for _ in 0..3 {
            h.frame(Vec::new());
        }
        let s = h.strip();
        assert!(!s.left.unwrap().1.is_disabled());
        assert!(s.right.unwrap().1.is_disabled(), "› at the end");
    }

    /// One click scrolls by one tab and never switches tabs (#550): ›
    /// brings the first cut-off tab fully into view, ‹ brings the tab
    /// before the first fully visible one to the start.
    #[test]
    fn tab_scroll_arrows_scroll_by_one_tab() {
        let mut h = arrows(400.0, 30, true);
        let view = h.view();
        let before = h.strip().tabs;
        let cut = before
            .iter()
            .position(|t| t.max > view.max + 0.5)
            .expect("a tab cut off");
        let (_, right) = h.strip().right.unwrap();
        h.click(Harness::bounds(&right).center());
        assert_eq!(h.shell.ws.active_index(), 0, "the active tab stays");
        let after = h.strip().tabs;
        assert!(
            (after[cut].max - view.max).abs() < 0.5,
            "tab {cut} ends at the view's end: {:?} {view:?}",
            after[cut]
        );
        let shift = before[cut].max - after[cut].max;
        assert!(shift > 0.0 && shift < before[cut].span() + 1.0, "{shift}");
        // ‹: the tab before the first fully visible one, at the start.
        let first = after.iter().position(|t| t.min >= view.min - 0.5).unwrap();
        assert!(first > 0);
        let (_, left) = h.strip().left.unwrap();
        assert!(!left.is_disabled());
        h.click(Harness::bounds(&left).center());
        let back = h.strip().tabs;
        assert!(
            (back[first - 1].min - view.min).abs() < 0.5,
            "{:?} {view:?}",
            back[first - 1]
        );
        assert_eq!(h.shell.ws.active_index(), 0);
        // From a screen reader or voice control: Click by its name.
        let (id, _) = h.strip().right.unwrap();
        let before = h.strip().tabs;
        h.frame(vec![egui::Event::AccessKitActionRequest(
            egui::accesskit::ActionRequest {
                action: egui::accesskit::Action::Click,
                target_tree: egui::accesskit::TreeId::ROOT,
                target_node: id,
                data: None,
            },
        )]);
        h.frame(Vec::new());
        h.frame(Vec::new());
        let after = h.strip().tabs;
        assert!(after[0].min < before[0].min - 1.0, "scrolled right");
        assert_eq!(h.shell.ws.active_index(), 0);
    }

    /// A new tab that makes the strip overflow, and with it brings in the
    /// arrows, is still scrolled fully into view (#550).
    #[test]
    fn new_tab_stays_in_view_when_the_arrows_appear() {
        let mut h = arrows(400.0, 1, true);
        for _ in 0..30 {
            let plus = h.plus();
            h.click(plus.center());
            let view = h.view();
            let s = h.strip();
            let active = s.tabs[h.shell.ws.active_index()];
            // Within a pixel: egui rounds the scroll target (as without
            // the arrows).
            assert!(
                active.min >= view.min - 1.0 && active.max <= view.max + 1.0,
                "tab {}: {active:?} in {view:?}",
                h.shell.ws.len()
            );
        }
        assert!(h.strip().right.is_some(), "the arrows are shown");
    }

    /// A focused close button keeps the keyboard focus when the arrows
    /// appear or go before it (#550 review): ids in the strip do not
    /// depend on what comes before the scrolling part.
    #[test]
    fn focus_stays_on_a_close_button_when_the_arrows_toggle() {
        let mut h = arrows(400.0, 9, true);
        // Tab 0's close button, focused; the arrows are shown.
        let close = h.shell.focus.last.tabs[1];
        h.ctx.memory_mut(|m| m.request_focus(close));
        h.frame(Vec::new());
        assert!(h.strip().right.is_some(), "overflowing");
        assert_eq!(h.ctx.memory(|m| m.focused()), Some(close));
        // Wider: everything fits and the arrows go.
        h.width = 1600.0;
        for _ in 0..3 {
            h.frame(Vec::new());
        }
        assert!(h.strip().right.is_none(), "fits");
        assert_eq!(h.shell.focus.last.tabs[1], close, "the same id");
        assert_eq!(h.ctx.memory(|m| m.focused()), Some(close), "focus kept");
        // Narrower again: the arrows come back.
        h.width = 400.0;
        for _ in 0..3 {
            h.frame(Vec::new());
        }
        assert!(h.strip().right.is_some(), "overflowing again");
        assert_eq!(h.shell.focus.last.tabs[1], close, "the same id");
        assert_eq!(h.ctx.memory(|m| m.focused()), Some(close), "focus kept");
    }

    /// Holding an arrow repeats (after 0.4 s, every 0.15 s) until its end,
    /// where it is disabled (#550).
    #[test]
    fn holding_a_tab_scroll_arrow_repeats_to_the_end() {
        let mut h = arrows(400.0, 30, true);
        let view = h.view();
        let (_, right) = h.strip().right.unwrap();
        let at = Harness::bounds(&right).center();
        let hidden = |tabs: &[egui::Rangef]| tabs.iter().filter(|t| t.min < view.min - 0.5).count();
        h.frame(vec![egui::Event::PointerMoved(at)]);
        h.frame(vec![h.button(at, true)]);
        // 0.3 s held: only the press has scrolled.
        for _ in 0..5 {
            h.frame(Vec::new());
        }
        let one = hidden(&h.strip().tabs);
        assert!((1..=2).contains(&one), "{one}");
        // 1 s more: about six repeats.
        for _ in 0..20 {
            h.frame(Vec::new());
        }
        let more = hidden(&h.strip().tabs);
        assert!(more >= one + 4, "{one} → {more}");
        // Held long enough, it reaches the end and is disabled.
        for _ in 0..200 {
            h.frame(Vec::new());
        }
        let s = h.strip();
        assert!(s.right.unwrap().1.is_disabled(), "at the end");
        let last = *s.tabs.last().unwrap();
        assert!((last.max - view.max).abs() < 0.5, "{last:?} {view:?}");
        h.frame(vec![h.button(at, false)]);
        h.frame(Vec::new());
        assert_eq!(h.shell.ws.active_index(), 0);
    }

    /// Headless pictures of the tab scroll arrows for the G1 review
    /// (#550): the strip drawn by egui's tessellator and a small software
    /// rasterizer, in each built-in theme, at the start (› hovered) and
    /// scrolled (‹ hovered), at 100 % and 200 %, with the setting off for
    /// reference. Not a check; run alone, as the theme is global:
    /// `TEXT3_SHOTS=<dir> cargo test -p text3-app --bin text3
    /// tab_scroll_arrow_pictures -- --ignored --test-threads=1`.
    #[test]
    #[ignore = "writes pictures for review"]
    fn tab_scroll_arrow_pictures() {
        let Some(dir) = std::env::var_os("TEXT3_SHOTS") else {
            return;
        };
        let dir = std::path::PathBuf::from(dir);
        std::fs::create_dir_all(&dir).unwrap();
        let themes: [(&str, &'static theme::Palette); 4] = [
            ("light", &theme::LIGHT),
            ("dark", &theme::DARK),
            ("hc-dark", &theme::HIGH_CONTRAST),
            ("hc-light", &theme::LIGHT_HIGH_CONTRAST),
        ];
        for (name, palette) in themes {
            for ppp in [1.0, 2.0] {
                if ppp == 2.0 && name != "light" && name != "hc-dark" {
                    continue;
                }
                for on in [true, false] {
                    if !on && (ppp != 1.0 || name != "light") {
                        continue;
                    }
                    let mut h = arrows_with(520.0, 30, on, true);
                    theme::set_override(&h.ctx, Some(palette));
                    h.ctx.set_pixels_per_point(ppp);
                    for _ in 0..4 {
                        h.frame(Vec::new());
                    }
                    let tag = format!("{name}-{}x", ppp as u32);
                    if !on {
                        shoot(&mut h, None, &dir.join(format!("{tag}-setting-off.png")));
                        continue;
                    }
                    let s = h.strip();
                    let right = Harness::bounds(&s.right.unwrap().1).center();
                    shoot(&mut h, Some(right), &dir.join(format!("{tag}-start.png")));
                    for _ in 0..3 {
                        h.click(right);
                    }
                    let left = Harness::bounds(&h.strip().left.unwrap().1).center();
                    shoot(&mut h, Some(left), &dir.join(format!("{tag}-scrolled.png")));
                }
            }
        }
        let mut fits = arrows_with(520.0, 2, true, true);
        theme::set_override(&fits.ctx, Some(&theme::LIGHT));
        shoot(&mut fits, None, &dir.join("light-1x-fits.png"));
        theme::set_override(&fits.ctx, None);
        // Settings › Appearance with the check box and its wrapped detail
        // line, in two long languages.
        for locale in ["de-DE", "fi-FI"] {
            let ctx = egui::Context::default();
            let mut textures = test_render::Textures::default();
            theme::install(&ctx);
            theme::set_override(&ctx, Some(&theme::LIGHT));
            let mut shell = Shell::new(
                Workspace::new(None),
                Localizer::new(&[locale]).unwrap(),
                Vec::new(),
                0,
                None,
                Settings {
                    tab_scroll_arrows: true,
                    ..Settings::default()
                },
                None,
            );
            shell.settings_open = true;
            shell.settings_tab = SettingsTab::Appearance;
            shell.font_families = Some(text3_app::fonts::FontList {
                recommended: vec!["Menlo".into()],
                others: Vec::new(),
            });
            let size = egui::vec2(900.0, 640.0);
            let mut last = None;
            for i in 0..5 {
                let input = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
                    time: Some(i as f64 * 0.05),
                    ..Default::default()
                };
                let mut out = ctx.run_ui(input, |ui| {
                    let ctx = ui.ctx().clone();
                    shell.settings_window(&ctx);
                });
                textures.apply(&mut out.textures_delta);
                last = Some(out);
            }
            let path = dir.join(format!("settings-appearance-{locale}.png"));
            let bg = theme::LIGHT.canvas;
            test_render::save(&ctx, last.unwrap(), size, bg, &textures, &path);
            theme::set_override(&ctx, None);
        }
    }

    /// One frame of `h` with the pointer at `hover`, as the window draws
    /// the strip, rasterized to `path` (see [`test_render`]).
    fn shoot(h: &mut Harness, hover: Option<egui::Pos2>, path: &std::path::Path) {
        let at = hover.unwrap_or(egui::pos2(-10.0, -10.0));
        let size = egui::vec2(h.width, 46.0);
        // Hover settles over a few frames.
        let mut last = None;
        for _ in 0..4 {
            h.time += 0.05;
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
                time: Some(h.time),
                events: vec![egui::Event::PointerMoved(at)],
                ..Default::default()
            };
            let shell = &mut h.shell;
            let mut out = h.ctx.run_ui(input, |ui| {
                let ctx = ui.ctx().clone();
                let fill = theme::palette(&ctx).surface;
                egui::Panel::top("tabs")
                    .frame(egui::Frame::NONE.fill(fill))
                    .show(ui, |ui| shell.tab_bar(ui, &ctx));
                shell.focus.end_frame(&ctx);
            });
            h.textures.as_mut().unwrap().apply(&mut out.textures_delta);
            last = Some(out);
        }
        let bg = theme::palette(&h.ctx).surface;
        let textures = h.textures.as_ref().unwrap();
        test_render::save(&h.ctx, last.unwrap(), size, bg, textures, path);
    }

    #[test]
    fn double_click_on_the_empty_strip_opens_a_new_tab() {
        let mut h = Harness::new(800.0);
        let plus = h.plus();
        let empty = egui::pos2(700.0, plus.center().y);
        h.click(empty);
        assert_eq!(h.shell.ws.len(), 1, "a single click does nothing");
        h.frame(vec![egui::Event::PointerMoved(empty)]);
        for _ in 0..2 {
            h.frame(vec![h.button(empty, true)]);
            h.frame(vec![h.button(empty, false)]);
        }
        h.frame(Vec::new());
        assert_eq!(h.shell.ws.len(), 2);
    }
}

#[cfg(test)]
mod count_tests {
    use super::*;

    struct Harness {
        shell: Shell,
        ctx: egui::Context,
        time: f64,
        width: f32,
        /// The status bar's rectangle in the last frame.
        panel: egui::Rect,
    }

    impl Harness {
        fn new(settings: Settings) -> Self {
            Self::with_locale(settings, "en-US")
        }

        fn with_locale(settings: Settings, locale: &str) -> Self {
            let shell = Shell::new(
                Workspace::new(None),
                Localizer::new(&[locale]).unwrap(),
                Vec::new(),
                0,
                None,
                settings,
                None,
            );
            let ctx = egui::Context::default();
            ctx.enable_accesskit();
            Self {
                shell,
                ctx,
                time: 0.0,
                width: 1000.0,
                panel: egui::Rect::NOTHING,
            }
        }

        /// One frame of the status bar; returns the AccessKit update.
        fn frame(&mut self, events: Vec<egui::Event>) -> Option<egui::accesskit::TreeUpdate> {
            self.time += 0.05;
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(self.width, 300.0),
                )),
                time: Some(self.time),
                events,
                ..Default::default()
            };
            let shell = &mut self.shell;
            let panel = &mut self.panel;
            let mut out = self.ctx.run_ui(input, |ui| {
                let ctx = ui.ctx().clone();
                *panel = shell.status_panel(ui);
                shell.focus.end_frame(&ctx);
            });
            out.textures_delta.clear();
            out.platform_output.accesskit_update
        }

        /// Frames until the counts arrive; the count item's spoken label.
        fn settle(&mut self) -> String {
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
            // In the harness's language: the Finnish tests waited for
            // nothing, and the count's name changed later (#562 on
            // Windows CI).
            let pending = self.shell.t("count-a11y-pending", &[]);
            loop {
                let update = self.frame(Vec::new());
                // Left to right: Ln/Col, then the count.
                let id = self.shell.focus.last.status[1];
                let label = update
                    .and_then(|u| {
                        u.nodes
                            .into_iter()
                            .find(|(n, _)| *n == id.accesskit_id())
                            .and_then(|(_, node)| node.label().map(str::to_owned))
                    })
                    .unwrap_or_default();
                if !label.is_empty() && label != pending || std::time::Instant::now() > deadline {
                    return label;
                }
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
        }
    }

    #[test]
    fn status_bar_shows_document_and_selection_counts() {
        let mut h = Harness::new(Settings::default());
        h.shell
            .editor_mut()
            .replace_range(0..0, "Hello world,\r\nhow are you today?\r\n");
        let label = h.settle();
        assert_eq!(label, "Characters: 30 · Words: 6");
        // Ln/Col, count, language, line endings, indentation, encoding.
        assert_eq!(h.shell.focus.last.status.len(), 6);
        h.shell.editor_mut().select(0..5);
        let label = h.settle();
        assert_eq!(label, "Characters: 5 of 30 · Words: 1 of 6");
    }

    /// Col counts characters as the caret steps over them: an emoji
    /// sequence or a letter with an accent is one (#624); Go to Line with
    /// a column lands on the same place.
    #[test]
    fn status_column_counts_emoji_sequences_as_one() {
        let mut h = Harness::new(Settings::default());
        let line = "a\u{2764}\u{fe0f}b👨\u{200d}👩\u{200d}👧e\u{301}c";
        h.shell.editor_mut().replace_range(0..0, line);
        h.settle();
        let id = h.shell.focus.last.status[0];
        let label = |h: &mut Harness| {
            h.frame(Vec::new())
                .and_then(|u| {
                    u.nodes
                        .into_iter()
                        .find(|(n, _)| *n == id.accesskit_id())
                        .and_then(|(_, node)| node.label().map(str::to_owned))
                })
                .unwrap_or_default()
        };
        let expect = |h: &Harness, col: i64| {
            h.shell.t(
                "status-position",
                &[("line", 1.into()), ("column", col.into())],
            )
        };
        // a, ❤️, b, the family, é, c: the end is column 7.
        let end = line.chars().count();
        h.shell.editor_mut().select(end..end);
        assert!(
            label(&mut h).starts_with(&expect(&h, 7)),
            "{}",
            label(&mut h)
        );
        h.shell.editor_mut().select(3..3);
        assert!(label(&mut h).starts_with(&expect(&h, 3)), "after b");
        // Go to Line 1, column 5 (1-based): just after the family.
        h.shell.go_to_line_column(0, 4);
        assert_eq!(h.shell.editor().selections().primary().head, 9);
    }

    /// The Go to Line dialog takes the column as the status bar counts
    /// it, and a line past the end keeps its column on the last line
    /// (#624).
    #[test]
    fn go_to_line_dialog_counts_columns_as_the_status_bar() {
        let mut h = Harness::new(Settings::default());
        let ctx = h.ctx.clone();
        let text = "x\na\u{2764}\u{fe0f}b👨\u{200d}👩\u{200d}👧c\nlast line";
        h.shell.editor_mut().replace_range(0..0, text);
        let enter = egui::Event::Key {
            key: egui::Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        let line2 = h.shell.editor().document().rope().line_to_char(1);
        let line3 = h.shell.editor().document().rope().line_to_char(2);
        for (query, head) in [
            // Column 4 on line 2: after a, ❤️ and b (four chars).
            ("2:4", line2 + 4),
            // Column 5: after the family (five chars more).
            ("2:5", line2 + 9),
            ("99:5", line3 + 4),
        ] {
            h.shell.dispatch(MenuAction::GoToLine, &ctx);
            h.shell.palette.set_query(query);
            // A frame of the dialog itself, Enter pressed.
            let input = egui::RawInput {
                events: vec![enter.clone()],
                ..Default::default()
            };
            let shell = &mut h.shell;
            let mut out = ctx.run_ui(input, |ui| shell.goto_palette(&ui.ctx().clone()));
            out.textures_delta.clear();
            assert_eq!(
                h.shell.editor().selections().primary().head,
                head,
                "{query}"
            );
        }
    }

    /// The status bar's column follows caret moves along a long line by
    /// counting only what the caret passed, and agrees with a full count
    /// (#624).
    #[test]
    fn status_column_follows_caret_moves() {
        let mut h = Harness::new(Settings::default());
        let line = "ab\u{2764}\u{fe0f}cd e\u{301} ".repeat(500);
        h.shell.editor_mut().replace_range(0..0, &line);
        let rope = h.shell.editor().document().rope().clone();
        let mut at = 0;
        for step in [7usize, 3, 900, 1, 40] {
            at = text3_core::grapheme::next_boundary(&rope, (at + step).min(rope.len_chars()));
            h.shell.editor_mut().select(at..at);
            assert_eq!(
                h.shell.caret_line_column(),
                text3_core::wrap::line_column(&rope, at)
            );
        }
        for step in [5usize, 300, 2] {
            at = text3_core::grapheme::prev_boundary(&rope, at.saturating_sub(step) + 1);
            h.shell.editor_mut().select(at..at);
            assert_eq!(
                h.shell.caret_line_column(),
                text3_core::wrap::line_column(&rope, at)
            );
        }
    }

    /// A caret placed inside a cluster (Find selects raw chars) and then
    /// moved: the column is counted in full, not from the odd place.
    #[test]
    fn status_column_after_a_caret_inside_a_cluster() {
        let mut h = Harness::new(Settings::default());
        h.shell
            .editor_mut()
            .replace_range(0..0, "e\u{301}x e\u{301}y");
        let rope = h.shell.editor().document().rope().clone();
        // Find "e": the match ends inside "é".
        h.shell.editor_mut().select(0..1);
        assert_eq!(
            h.shell.caret_line_column(),
            text3_core::wrap::line_column(&rope, 1)
        );
        h.shell
            .editor_mut()
            .execute(text3_app::Command::Right { extend: false });
        let head = h.shell.editor().selections().primary().head;
        assert_eq!(
            h.shell.caret_line_column(),
            text3_core::wrap::line_column(&rope, head)
        );
        for at in [5usize, 6, 7, 2] {
            h.shell.editor_mut().select(at..at);
            assert_eq!(
                h.shell.caret_line_column(),
                text3_core::wrap::line_column(&rope, at),
                "at {at}"
            );
        }
    }

    /// Validating JSON names the column as the status bar counts it and
    /// puts the caret there (#624).
    #[test]
    fn parser_errors_name_columns_as_the_status_bar() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("bad.json");
        std::fs::write(&path, "{\"\u{2764}\u{fe0f}\u{2764}\u{fe0f}\": 1,, }\n").unwrap();
        let mut h = Harness::new(Settings::default());
        let ctx = h.ctx.clone();
        h.shell.open(&path);
        h.shell.dispatch(MenuAction::JsonValidate, &ctx);
        let (msg, error) = h.shell.status.clone().expect("a message");
        assert!(error);
        let (line, col) = h.shell.caret_line_column();
        assert_eq!(line, 0);
        assert!(
            msg.contains(&format!("{}", col + 1)),
            "{msg} (column {})",
            col + 1
        );
        // The parser's char column is two more than the clusters before.
        let head = h.shell.editor().selections().primary().head;
        let (_, chars) = text3_core::selection::line_col(h.shell.editor().document().rope(), head);
        assert_eq!(chars, col + 2, "{msg}");
    }

    #[test]
    fn large_numbers_are_grouped() {
        let mut h = Harness::new(Settings::default());
        h.shell
            .editor_mut()
            .replace_range(0..0, &"word ".repeat(1500));
        assert_eq!(h.settle(), "Characters: 7,500 · Words: 1,500");
    }

    #[test]
    fn clicking_the_count_opens_the_summary() {
        let mut h = Harness::new(Settings::default());
        h.shell.editor_mut().replace_range(0..0, "one two");
        h.settle();
        let id = h.shell.focus.last.status[1];
        let at = h.ctx.read_response(id).unwrap().rect.center();
        let button = |pressed| egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        h.frame(vec![egui::Event::PointerMoved(at)]);
        h.frame(vec![button(true)]);
        h.frame(vec![button(false)]);
        h.frame(Vec::new());
        assert!(h.shell.counts_open, "the summary popup is open");
    }

    #[test]
    fn the_setting_hides_the_count() {
        let settings = Settings {
            show_counts: false,
            ..Settings::default()
        };
        let mut h = Harness::new(settings);
        h.shell.editor_mut().replace_range(0..0, "one two");
        h.frame(Vec::new());
        h.frame(Vec::new());
        // Everything but the count.
        assert_eq!(h.shell.focus.last.status.len(), 5);
        assert!(!h.shell.counts_open);
    }

    fn click(h: &mut Harness, id: egui::Id) {
        let at = h.ctx.read_response(id).unwrap().rect.center();
        let button = |pressed| egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        h.frame(vec![egui::Event::PointerMoved(at)]);
        h.frame(vec![button(true)]);
        h.frame(vec![button(false)]);
        h.frame(Vec::new());
    }

    #[test]
    fn clicking_the_position_opens_go_to_line() {
        let mut h = Harness::new(Settings::default());
        h.shell.editor_mut().replace_range(0..0, "one\ntwo");
        h.frame(Vec::new());
        let id = h.shell.focus.last.status[0];
        let node = h.frame(Vec::new()).and_then(|u| {
            u.nodes
                .into_iter()
                .find(|(n, _)| *n == id.accesskit_id())
                .map(|(_, n)| n)
        });
        let node = node.expect("Ln/Col is in the accessibility tree");
        assert_eq!(node.role(), egui::accesskit::Role::Button);
        assert_eq!(node.label(), Some("Ln 2, Col 4"));
        click(&mut h, id);
        assert_eq!(h.shell.palette.mode, crate::palette::Mode::GoToLine);
    }

    fn nightly_found() -> Result<UpdateStatus, UpdateError> {
        Ok(UpdateStatus::NightlyAvailable(text3_app::update::Nightly {
            commit: "b34ca490123456789abcdef0123456789abcdef0".into(),
            published: 1_796_120_430,
            page: "https://github.com/Zanttux/text3/releases/tag/nightly".into(),
        }))
    }

    /// An automatic check that finds a newer build shows a status-bar
    /// notice, not a dialog (#295): the last stop on the left, a button
    /// announced politely, naming the nightly's date; clicking it opens
    /// the Update dialog and removes it.
    #[test]
    fn automatic_update_check_shows_a_status_notice() {
        let mut h = Harness::new(Settings::default());
        h.shell.update_found(nightly_found(), false);
        assert!(h.shell.dialog.is_none(), "no dialog at start-up");
        h.frame(Vec::new());
        // After Ln/Col and the count, before the right-hand group (#549).
        let id = h.shell.focus.last.status[2];
        let node = h.frame(Vec::new()).and_then(|u| {
            u.nodes
                .into_iter()
                .find(|(n, _)| *n == id.accesskit_id())
                .map(|(_, n)| n)
        });
        let node = node.expect("the notice is in the accessibility tree");
        assert_eq!(node.role(), egui::accesskit::Role::Button);
        assert_eq!(
            node.label(),
            Some("A newer nightly build is available (2026-12-01)")
        );
        assert_eq!(node.live(), Some(egui::accesskit::Live::Polite));
        // Ln/Col, count, language, line endings, indentation, encoding
        // and the notice.
        assert_eq!(h.shell.focus.last.status.len(), 7);
        click(&mut h, id);
        assert!(h.shell.update_notice.is_none(), "gone once clicked");
        assert!(matches!(
            h.shell.dialog,
            Some(Dialog::Update(FoundUpdate::Nightly(ref d, _))) if d == "2026-12-01"
        ));
    }

    /// Check for Updates… keeps the dialog, and a release names its version.
    #[test]
    fn manual_update_check_opens_the_dialog() {
        let mut h = Harness::new(Settings::default());
        h.shell.update_found(nightly_found(), false);
        h.shell.update_found(nightly_found(), true);
        assert!(h.shell.update_notice.is_none());
        assert!(matches!(h.shell.dialog, Some(Dialog::Update(_))));
        let mut h = Harness::new(Settings::default());
        let release = text3_app::update::parse_release(
            r#"{"tag_name":"v9.1.0","html_url":"https://github.com/Zanttux/text3/releases/tag/v9.1.0"}"#,
        )
        .unwrap();
        h.shell
            .update_found(Ok(UpdateStatus::Available(release)), false);
        h.frame(Vec::new());
        let label = h
            .shell
            .t("update-status-available", &[("version", "9.1.0".into())]);
        let shown = h
            .frame(Vec::new())
            .is_some_and(|u| u.nodes.iter().any(|(_, n)| n.label() == Some(&label)));
        assert!(shown, "{label}");
        // Nothing found on an automatic check: nothing shown.
        let mut h = Harness::new(Settings::default());
        h.shell.update_found(Ok(UpdateStatus::UpToDate), false);
        h.shell
            .update_found(Err(UpdateError::Network("offline".into())), false);
        assert!(h.shell.update_notice.is_none() && h.shell.status.is_none());
        assert!(h.shell.dialog.is_none());
    }

    /// A manual check with automatic checks off asks about the channel the
    /// build came from.
    #[test]
    fn check_channel_follows_the_build() {
        let mut h = Harness::new(Settings::default());
        h.shell.build = None;
        assert_eq!(h.shell.check_channel(), UpdateChannel::Stable);
        h.shell.build = Some(text3_app::update::Build {
            commit: "b34ca490123456789abcdef0123456789abcdef0",
            time: 0,
            nightly: true,
        });
        assert_eq!(h.shell.check_channel(), UpdateChannel::Nightly);
        h.shell.settings.update_channel = UpdateChannel::Stable;
        assert_eq!(h.shell.check_channel(), UpdateChannel::Stable);
    }

    /// The status bar's nodes in the AccessKit tree, left to right:
    /// (name, description, x, width, height).
    fn segments(h: &mut Harness) -> Vec<(String, Option<String>, f64, f64, f64)> {
        let update = h.frame(Vec::new()).expect("an AccessKit update");
        let mut out: Vec<_> = update
            .nodes
            .iter()
            .filter(|(_, n)| {
                matches!(
                    n.role(),
                    egui::accesskit::Role::Button | egui::accesskit::Role::Label
                )
            })
            .filter_map(|(_, n)| {
                let b = n.bounds()?;
                // egui names a label by its value.
                Some((
                    n.label().or(n.value())?.to_owned(),
                    n.description().map(str::to_owned),
                    b.x0,
                    b.x1 - b.x0,
                    b.y1 - b.y0,
                ))
            })
            .collect();
        out.sort_by(|a, b| a.2.total_cmp(&b.2));
        out
    }

    /// #549: one row of flat 24 px segments, left to right: Ln/Col,
    /// selections, counts, the message and the update notice; then
    /// indentation, encoding, line endings and language, each menu named
    /// by its text with its tooltip as the description. Tab walks them
    /// in that order.
    #[test]
    fn status_bar_segments_follow_the_visual_order() {
        let mut h = Harness::new(Settings::default());
        h.shell.update_found(nightly_found(), false);
        h.shell.editor_mut().replace_range(0..0, "one two\nthree");
        h.shell
            .editor_mut()
            .execute(text3_app::editor::Command::AddCaret { at: 3 });
        h.shell.status = Some(("Saved notes.txt".into(), false));
        h.settle();
        let all = segments(&mut h);
        // 24 px of segments under a 1 px border line.
        let pos = h.ctx.read_response(h.shell.focus.last.status[0]);
        let pos = pos.unwrap().rect;
        assert_eq!(h.panel.y_range(), egui::Rangef::new(275.0, 300.0));
        assert_eq!(pos.y_range(), egui::Rangef::new(276.0, 300.0));
        let names: Vec<String> = all.iter().map(|s| s.0.clone()).collect();
        let t = |id: &str| h.shell.t(id, &[]);
        let tab = h.shell.ws.active().id;
        let indent = match h.shell.indent_of(tab) {
            (true, _) => t("status-indent-tabs"),
            (false, n) => h
                .shell
                .t("status-indent-spaces", &[("count", (n as i64).into())]),
        };
        assert_eq!(
            names,
            [
                "Ln 1, Col 4".to_owned(),
                "2 selections".into(),
                "Characters: 12 · Words: 3".into(),
                "Saved notes.txt".into(),
                "A newer nightly build is available (2026-12-01)".into(),
                indent.clone(),
                "UTF-8".into(),
                "LF".into(),
                t("language-plain"),
            ]
        );
        for (name, desc, _, _, height) in &all {
            assert_eq!(*height, 24.0, "{name} fills the bar");
            let tip = match name.as_str() {
                "UTF-8" => Some(t("status-encoding-choose")),
                "LF" => Some(t("status-line-ending-choose")),
                "Ln 1, Col 4" => Some(t("status-position-choose")),
                n if n == indent => Some(t("status-indent-choose")),
                n if n == t("language-plain") => Some(t("language-choose")),
                n if n.starts_with("Characters") => Some(t("count-choose")),
                _ => None,
            };
            assert_eq!(desc, &tip, "{name}");
        }
        // No gaps: each segment ends where the next begins, on the left.
        for pair in all[..5].windows(2) {
            assert_eq!(
                pair[0].2 + pair[0].3,
                pair[1].2,
                "{} | {}",
                pair[0].0,
                pair[1].0
            );
        }
        // The right-hand group ends 4 px from the window's edge.
        let last = all.last().unwrap();
        assert_eq!(last.2 + last.3, f64::from(h.width) - 4.0);
        // Tab: Ln/Col, count, notice, indentation, encoding, line endings,
        // language.
        let stops = h.shell.focus.last.status.clone();
        let x = |id: egui::Id| h.ctx.read_response(id).unwrap().rect.left();
        assert_eq!(stops.len(), 7);
        assert!(stops.windows(2).all(|w| x(w[0]) < x(w[1])), "left to right");
    }

    /// #549: the menus say whether they are open.
    #[test]
    fn status_bar_menus_expose_expanded() {
        let mut h = Harness::new(Settings::default());
        h.frame(Vec::new());
        // Ln/Col, count, indentation, encoding.
        let enc = h.shell.focus.last.status[3];
        let node = |h: &mut Harness| {
            h.frame(Vec::new()).and_then(|u| {
                u.nodes
                    .into_iter()
                    .find(|(n, _)| *n == enc.accesskit_id())
                    .map(|(_, n)| n)
            })
        };
        let n = node(&mut h).expect("the encoding segment");
        assert_eq!(n.label(), Some("UTF-8"));
        assert_eq!(n.has_popup(), Some(egui::accesskit::HasPopup::Menu));
        assert_eq!(n.is_expanded(), Some(false));
        click(&mut h, enc);
        assert_eq!(node(&mut h).unwrap().is_expanded(), Some(true));
    }

    /// #549: in a narrow window the message elides first (its whole text
    /// stays its name), then hides; then the counts, the
    /// selections and the indentation give way. Position, encoding, line
    /// endings and language stay, on one row.
    #[test]
    fn narrow_status_bar_gives_way_in_order() {
        let mut h = Harness::with_locale(Settings::default(), "fi");
        h.shell
            .editor_mut()
            .replace_range(0..0, "yksi kaksi\nkolme");
        h.shell
            .editor_mut()
            .execute(text3_app::editor::Command::AddCaret { at: 3 });
        let msg = "Tallennettu muistiinpanot-joulukuu-2026.txt".to_owned();
        h.shell.status = Some((msg.clone(), false));
        h.settle();
        let wide = segments(&mut h);
        // Counted before narrowing: the count keeps its name below.
        let pending = h.shell.t("count-a11y-pending", &[]);
        assert!(wide.iter().all(|s| s.0 != pending), "{wide:?}");
        let full = wide.iter().find(|s| s.0 == msg).unwrap().3;
        let has = |s: &[(String, Option<String>, f64, f64, f64)], name: &str| {
            s.iter().any(|x| x.0 == name && x.3 > 0.0)
        };
        // Narrow it until the message is elided: same (whole) name,
        // narrower, the name again in the tooltip but not as a
        // description.
        let mut width = h.width;
        let elided = loop {
            width -= 10.0;
            h.width = width;
            let s = segments(&mut h);
            let m = s.iter().find(|x| x.0 == msg).cloned().unwrap();
            if m.3 < full {
                break (s, m);
            }
        };
        assert_eq!(elided.1.1, None);
        assert_eq!(elided.0.len(), wide.len(), "only the message gave way");
        // Order of giving way, width by width.
        let mut gone: Vec<String> = Vec::new();
        let before: Vec<String> = wide.iter().map(|s| s.0.clone()).collect();
        while width > 150.0 {
            width -= 10.0;
            h.width = width;
            let s = segments(&mut h);
            for name in &before {
                if !has(&s, name) && !gone.contains(name) {
                    gone.push(name.clone());
                }
            }
            // Never a second row.
            assert!(s.iter().all(|x| x.4 == 24.0));
        }
        // Left to right: Ln/Col, selections, counts, message, then
        // indentation, encoding, line endings, language.
        assert_eq!(before.len(), 8, "{before:?}");
        assert_eq!(
            gone,
            [
                msg.clone(),
                before[2].clone(),
                before[1].clone(),
                before[4].clone()
            ],
            "position, encoding, line endings and language stay"
        );
        // The message is still read out while hidden.
        let update = h.frame(Vec::new()).unwrap();
        assert!(
            update
                .nodes
                .iter()
                .any(|(_, n)| n.value() == Some(msg.as_str()))
        );
    }

    /// The status bar fits the window (#549 review): its last segment ends
    /// 4 px from the right edge, and every keyboard stop lies wholly in
    /// the bar. Returns the stops' names.
    fn assert_fits(h: &mut Harness, what: &str) -> Vec<String> {
        let all = segments(h);
        let right = all
            .iter()
            .filter(|s| s.3 > 0.0)
            .map(|s| s.2 + s.3)
            .fold(0.0, f64::max);
        let edge = f64::from(h.width) - 4.0;
        assert!(
            right <= edge + 0.01,
            "{what}: ends at {right} > {edge}: {all:?}"
        );
        let names: Vec<String> = h
            .shell
            .focus
            .last
            .status
            .iter()
            .map(|id| {
                let rect = h.ctx.read_response(*id).unwrap().rect;
                assert!(
                    h.panel.contains_rect(rect) && rect.width() > 0.0,
                    "{what}: stop {rect:?} outside {:?}",
                    h.panel
                );
                let x = f64::from(rect.left());
                all.iter()
                    .find(|s| s.2 == x)
                    .map_or_else(String::new, |s| s.0.clone())
            })
            .collect();
        names
    }

    /// #549 review: with a nightly's notice, long labels, macro recording
    /// and narrow windows nothing is pushed off the bar: the notice elides
    /// or hides after the message and the optional items, recording
    /// collapses to its "●", then the language and encoding elide. Encoding, line endings and language stay stops.
    #[test]
    fn long_labels_and_the_notice_stay_in_the_bar() {
        for locale in ["fi-FI", "de-DE", "fr-FR"] {
            for width in [360.0, 420.0, 500.0] {
                let mut h = Harness::with_locale(Settings::default(), locale);
                h.width = width;
                h.shell.update_found(nightly_found(), false);
                h.shell.editor_mut().replace_range(0..0, "yksi kaksi");
                h.shell.status = Some(("Tallennettu muistiinpanot.txt".into(), false));
                h.settle();
                let stops = assert_fits(&mut h, &format!("{locale} at {width}"));
                assert!(stops.len() >= 4, "{locale} at {width}: {stops:?}");
                let enc = stops[stops.len() - 3].clone();
                assert!(enc.starts_with("UTF-8"), "{locale} at {width}: {stops:?}");
            }
        }
        // Recording a macro, on a five-digit line: the label collapses to
        // its "●" (still named in full) before any label elides.
        for (locale, width) in [
            ("en-US", 360.0),
            ("fi-FI", 360.0),
            ("el-GR", 360.0),
            ("ru-RU", 420.0),
        ] {
            let mut h = Harness::with_locale(Settings::default(), locale);
            h.width = width;
            h.shell.update_found(nightly_found(), false);
            let text = "x\n".repeat(12_344);
            h.shell.editor_mut().replace_range(0..0, &text);
            h.shell
                .editor_mut()
                .execute(text3_app::Command::PlaceCaret {
                    at: text.len(),
                    extend: false,
                });
            h.shell.editor_mut().start_recording();
            h.settle();
            let what = format!("recording, {locale} at {width}");
            let stops = assert_fits(&mut h, &what);
            assert!(stops[0].contains("12"), "{what}: {stops:?}");
            assert!(stops.len() >= 4, "{what}: {stops:?}");
            let recording = h.shell.t("macro-recording", &[]);
            let shown = segments(&mut h);
            let node = shown.iter().find(|s| s.0 == recording);
            assert!(node.is_some_and(|s| s.3 > 0.0), "{what}: {shown:?}");
        }
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("vanha.txt");
        std::fs::write(&path, b"caf\xe9\r\nna\xefve\nfin\r\n").unwrap();
        for locale in ["pl-PL", "fi-FI"] {
            let mut h = Harness::with_locale(Settings::default(), locale);
            h.width = 360.0;
            h.shell.update_found(nightly_found(), false);
            let legacy = text3_io::TextEncoding::Legacy(encoding_rs::WINDOWS_1252);
            h.shell.ws.open_as(&path, legacy).unwrap();
            assert_eq!(h.shell.editor().line_ending(), LineEnding::Mixed);
            h.settle();
            let stops = assert_fits(&mut h, locale);
            // Encoding, line endings and language: still stops, named in
            // full.
            let n = stops.len();
            assert!(n >= 4, "{locale}: {stops:?}");
            let ids = h.shell.focus.last.status.clone();
            let names: Vec<String> = h
                .frame(Vec::new())
                .unwrap()
                .nodes
                .into_iter()
                .filter(|(id, _)| ids[n - 3..].iter().any(|s| s.accesskit_id() == *id))
                .filter_map(|(_, node)| node.label().map(str::to_owned))
                .collect();
            let mixed = h.shell.t("line-ending-mixed", &[]);
            assert!(
                names.contains(&"windows-1252".to_owned()),
                "{locale}: {names:?}"
            );
            assert!(names.contains(&mixed), "{locale}: {names:?}");
        }
    }

    /// #549 review: segments keep their ids as others appear, so the
    /// message (a live region) is not read out again when a second
    /// cursor shows the selections count, and an open menu stays open.
    #[test]
    fn status_segment_ids_are_stable() {
        let mut h = Harness::new(Settings::default());
        h.shell.editor_mut().replace_range(0..0, "one two\nthree");
        h.shell.status = Some(("Saved notes.txt".into(), false));
        h.settle();
        let id_of = |h: &mut Harness, name: &str| {
            h.frame(Vec::new())
                .unwrap()
                .nodes
                .into_iter()
                .find(|(_, n)| n.label().or(n.value()) == Some(name))
                .map(|(id, _)| id)
                .unwrap_or_else(|| panic!("{name}"))
        };
        let message = id_of(&mut h, "Saved notes.txt");
        let enc = *h.shell.focus.last.status.iter().rev().nth(2).unwrap();
        click(&mut h, enc);
        assert!(egui::Popup::is_id_open(
            &h.ctx,
            egui::Popup::default_response_id(&h.ctx.read_response(enc).unwrap())
        ));
        h.shell
            .editor_mut()
            .execute(text3_app::editor::Command::AddCaret { at: 3 });
        h.settle();
        assert_eq!(id_of(&mut h, "Saved notes.txt"), message);
        assert!(segments(&mut h).iter().any(|s| s.0 == "2 selections"));
        assert_eq!(*h.shell.focus.last.status.iter().rev().nth(2).unwrap(), enc);
        assert!(egui::Popup::is_id_open(
            &h.ctx,
            egui::Popup::default_response_id(&h.ctx.read_response(enc).unwrap())
        ));
    }

    /// #549 review: the "…" of an elided status text has a glyph with the
    /// fonts a Chinese interface installs (the system UI and CJK fonts,
    /// egui's own fonts after them), so it never shows as a box.
    #[test]
    fn the_ellipsis_has_a_glyph_in_chinese() {
        let ctx = egui::Context::default();
        let fonts = UiFonts {
            ui: text3_app::fonts::ui_face(),
            cjk: text3_app::fonts::cjk_face("zh-CN"),
            cjk_more: Vec::new(),
        };
        apply_editor_font(&ctx, None, &fonts);
        let mut out = ctx.run_ui(egui::RawInput::default(), |_| {});
        out.textures_delta.clear();
        let font = egui::TextStyle::Body.resolve(&ctx.global_style());
        assert!(ctx.fonts_mut(|f| f.has_glyph(&font, '…')));
        let wrap = egui::text::TextWrapping::truncate_at_width(48.0);
        assert_eq!(wrap.overflow_character, Some('…'));
    }

    /// A Japanese or Chinese interface draws Korean with a Korean face,
    /// and a Korean one kana with a Japanese face (#703): the other CJK
    /// languages' faces come after the interface's.
    #[test]
    fn other_cjk_scripts_have_their_faces() {
        for (locale, c) in [("ja", '한'), ("zh-CN", '한'), ("ko", 'の')] {
            let Some(cjk) = text3_app::fonts::cjk_face(locale) else {
                continue;
            };
            let more = cjk_more(locale, Some(&cjk));
            if more.is_empty() {
                continue; // No other CJK system font here.
            }
            let ctx = egui::Context::default();
            let fonts = UiFonts {
                ui: text3_app::fonts::ui_face(),
                cjk: Some(cjk),
                cjk_more: more,
            };
            apply_editor_font(&ctx, None, &fonts);
            let mut out = ctx.run_ui(egui::RawInput::default(), |_| {});
            out.textures_delta.clear();
            let font = egui::TextStyle::Body.resolve(&ctx.global_style());
            assert!(ctx.fonts_mut(|f| f.has_glyph(&font, c)), "{locale}: {c}");
            // The interface's face stays first among them (but for the
            // kana-only face, #720).
            let order = ctx
                .fonts_mut(|f| f.definitions().families[&egui::FontFamily::Proportional].clone());
            let cjk: Vec<&String> = order
                .iter()
                .filter(|n| n.starts_with("text3-cjk") && n.as_str() != CJK_KANA)
                .collect();
            assert_eq!(cjk[0], "text3-cjk", "{locale}: {order:?}");
        }
        // Not in other interfaces.
        assert!(cjk_more("en-US", None).is_empty());
    }

    /// Each family has its own copy of the first CJK face, lowered onto
    /// that family's first face (#711): the interface face for
    /// proportional text, the editor font for monospaced text.
    #[test]
    fn cjk_faces_are_lowered_per_family() {
        let (Some(ui), Some(cjk)) = (
            text3_app::fonts::ui_face(),
            text3_app::fonts::cjk_face("ja"),
        ) else {
            return;
        };
        let m = text3_app::fonts::cjk_metrics(&cjk).expect("an ideograph");
        let mut fonts = egui::FontDefinitions::default();
        fonts.font_data.insert(
            "text3-ui".into(),
            std::sync::Arc::new(egui::FontData::from_blob(ui.0.clone(), ui.1)),
        );
        if let Some(p) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
            p.insert(0, "text3-ui".into());
        }
        let _ = install_cjk(&mut fonts, "text3-cjk", &cjk, None, None);
        let offset = |name: &str| fonts.font_data[name].tweak.y_offset_factor;
        let first = |family| {
            let name = fonts.families[&family][0].clone();
            let d = &fonts.font_data[&name];
            (d.font.clone(), d.index)
        };
        let want =
            |family| text3_app::fonts::cjk_first_offset(&first(family), &m).unwrap_or(CJK_Y_OFFSET);
        assert_eq!(offset("text3-cjk"), want(egui::FontFamily::Proportional));
        assert_eq!(
            offset(&mono_name("text3-cjk")),
            want(egui::FontFamily::Monospace)
        );
        assert_eq!(
            fonts.families[&egui::FontFamily::Proportional][1],
            "text3-cjk"
        );
        assert_eq!(
            fonts.families[&egui::FontFamily::Monospace][1],
            mono_name("text3-cjk")
        );
    }

    /// A Korean or Chinese interface takes kana from the Japanese face
    /// (#720): a face of only its kana comes first among the CJK faces,
    /// so the interface's face still gives Hanja and punctuation. Where
    /// the Japanese face cannot be cut (CFF on macOS) or is the same file
    /// (Linux), there is none.
    #[test]
    fn kana_come_from_the_japanese_face() {
        use skrifa::MetadataProvider;
        for locale in ["ko", "zh-CN"] {
            let Some(first) = text3_app::fonts::cjk_face(locale) else {
                continue;
            };
            let started = std::time::Instant::now();
            let more = cjk_more(locale, Some(&first));
            let took = started.elapsed();
            let Some((_, kana, _)) = more.iter().find(|(n, ..)| *n == CJK_KANA) else {
                continue;
            };
            println!(
                "{locale}: kana face {} bytes; faces in {took:?}",
                (*kana.0).as_ref().len()
            );
            let font = skrifa::FontRef::new((*kana.0).as_ref()).expect("a font");
            let map = font.charmap();
            assert!(
                map.map('の').is_some() && map.map('カ').is_some(),
                "{locale}"
            );
            assert!(
                map.map('漢').is_none() && map.map('。').is_none(),
                "{locale}"
            );
            let mut fonts = egui::FontDefinitions::default();
            let measured = install_cjk(&mut fonts, "text3-cjk", &first, None, None);
            for (name, face, own) in &more {
                install_cjk(&mut fonts, name, face, measured.as_ref(), *own);
            }
            assert_eq!(fonts.families[&egui::FontFamily::Proportional][1], CJK_KANA);
            assert_eq!(
                fonts.families[&egui::FontFamily::Monospace][1],
                mono_name(CJK_KANA)
            );
        }
    }

    /// The CJK faces after the interface's own, by interface language
    /// (#707 review): a Traditional Chinese one is followed by the
    /// Simplified Chinese face as well; Simplified Chinese, Japanese and
    /// Korean by the two others.
    #[test]
    fn other_cjk_faces_follow_the_full_tag() {
        let langs = |locale| -> Vec<&str> {
            cjk_more_languages(locale)
                .into_iter()
                .map(|(_, l)| l)
                .collect()
        };
        assert_eq!(langs("zh-TW"), ["ja", "ko", "zh-CN"]);
        assert_eq!(langs("zh-CN"), ["ja", "ko"]);
        assert_eq!(langs("ja"), ["ko", "zh-CN"]);
        assert_eq!(langs("ko-KR"), ["ja", "zh-CN"]);
        assert!(langs("fi").is_empty());
        // No face of its own (macOS has no Traditional Chinese file in
        // the list): no others are mapped either.
        if text3_app::fonts::cjk_file("zh-TW").is_none() {
            assert!(cjk_more("zh-TW", text3_app::fonts::cjk_face("zh-TW").as_ref()).is_empty());
        }
    }

    /// Headless pictures of the preview with Japanese, Korean and Chinese
    /// text and inline code, in Japanese, Chinese and Korean interfaces,
    /// with only the interface's CJK face (before #703) and with the other
    /// languages' faces after it. Not a check:
    /// `TEXT3_SHOTS=<dir> cargo test -p text3-app --bin text3
    /// cjk_preview_pictures -- --ignored --test-threads=1`.
    #[test]
    #[ignore = "writes pictures for review"]
    fn cjk_preview_pictures() {
        let Some(dir) = std::env::var_os("TEXT3_SHOTS") else {
            return;
        };
        let dir = std::path::PathBuf::from(dir);
        std::fs::create_dir_all(&dir).unwrap();
        let md = "日本語のテキスト `コード` とテキスト。\n\n\
                  한국어 `코드` 텍스트와 日本語。\n\n\
                  正文里的行内代码 `代码` 和 `打印预览` 应保持完整宽度，`mixed 中文 code` 也一样。\n\n\
                  Latin before `code` after text.\n\n\
                  ```\nlet 名前 = \"日本語\"; // コメント HJ\nfn main() { println!(\"你好 世界\"); } // 中文\n```\n";
        let blocks = text3_markdown::parse(md);
        let untranslated = |s: &str| s.to_owned();
        let format = |id: &str, _: &[(&str, text3_i18n::FluentValue<'_>)]| id.to_owned();
        let image = |_: &str| crate::imagecache::ImageView::Note("image-remote");
        let st = crate::preview::Style {
            p: &theme::LIGHT,
            size: 14.0,
            untranslated: &untranslated,
            format: &format,
            image: &image,
            generation: 0,
            print: None,
        };
        for locale in ["ja", "ko", "zh-CN"] {
            let first = text3_app::fonts::cjk_face(locale);
            for (tag, more) in [
                ("before", Vec::new()),
                ("after", cjk_more(locale, first.as_ref())),
            ] {
                let ctx = egui::Context::default();
                let mut textures = test_render::Textures::default();
                theme::install(&ctx);
                theme::set_override(&ctx, Some(&theme::LIGHT));
                ctx.set_pixels_per_point(2.0);
                let fonts = UiFonts {
                    ui: text3_app::fonts::ui_face(),
                    cjk: text3_app::fonts::cjk_face(locale),
                    cjk_more: more,
                };
                apply_editor_font(&ctx, None, &fonts);
                let size = egui::vec2(620.0, 260.0);
                let mut last = None;
                for i in 0..3 {
                    let input = egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
                        time: Some(i as f64 * 0.05),
                        ..Default::default()
                    };
                    let mut out = ctx.run_ui(input, |ui| {
                        egui::CentralPanel::default()
                            .frame(egui::Frame::NONE.fill(theme::LIGHT.canvas).inner_margin(12))
                            .show(ui, |ui| {
                                for b in &blocks {
                                    crate::preview::print_block(ui, b, &st);
                                }
                            });
                    });
                    textures.apply(&mut out.textures_delta);
                    last = Some(out);
                }
                let path = dir.join(format!("preview-cjk-{locale}-{tag}.png"));
                test_render::save(
                    &ctx,
                    last.unwrap(),
                    size,
                    theme::LIGHT.canvas,
                    &textures,
                    &path,
                );
                theme::set_override(&ctx, None);
            }
        }
    }

    /// #549 review: a log tab's status bar: the message and the notice at
    /// the left, the line count and the encoding at the right; the notice
    /// is its only keyboard stop; a long message elides, with its whole
    /// text as its name and tooltip and no separate description.
    #[test]
    fn viewer_status_bar_uses_the_same_segments() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("app.log");
        std::fs::write(&path, "one\ntwo\nthree\n").unwrap();
        let mut h = Harness::new(Settings::default());
        let ctx = h.ctx.clone();
        h.shell.open_log(&path, &ctx);
        assert!(h.shell.active_log().is_some());
        h.shell.update_found(nightly_found(), false);
        let msg = "Reading the whole of a very long log file name takes a while.log".to_owned();
        h.shell.status = Some((msg.clone(), false));
        let mut names = Vec::new();
        for _ in 0..200 {
            names = segments(&mut h)
                .into_iter()
                .map(|s| s.0)
                .collect::<Vec<_>>();
            if names.iter().any(|n| n.contains("lines")) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        let lines = names.iter().find(|n| n.contains("lines")).cloned().unwrap();
        assert_eq!(
            names,
            [
                msg.clone(),
                "A newer nightly build is available (2026-12-01)".to_owned(),
                lines,
                "UTF-8".into(),
            ]
        );
        let stops = h.shell.focus.last.status.clone();
        assert_eq!(stops.len(), 1, "the notice only");
        let notice = h.ctx.read_response(stops[0]).unwrap().rect;
        let all = segments(&mut h);
        assert_eq!(f64::from(notice.left()), all[1].2);
        // Narrow: the message elides first.
        let full = all[0].3;
        h.width = 560.0;
        let all = segments(&mut h);
        let m = all.iter().find(|s| s.0 == msg).unwrap();
        assert!(m.3 > 0.0 && m.3 < full, "{} < {full}", m.3);
        assert_eq!(m.1, None, "the tooltip says no more than the name");
        assert_eq!(all.len(), 4);
        assert_fits(&mut h, "log at 560");
    }

    #[test]
    fn indentation_menu_overrides_this_tab_only() {
        let mut h = Harness::new(Settings::default());
        let tab = h.shell.ws.active().id;
        let default = h.shell.indent_of(tab);
        let ctx = h.ctx.clone();
        h.shell.dispatch(MenuAction::IndentTabs, &ctx);
        h.shell.dispatch(MenuAction::IndentWidth8, &ctx);
        assert_eq!(h.shell.indent_of(tab), (true, 8));
        assert!(h.shell.item_state(MenuAction::IndentTabs).checked);
        assert!(!h.shell.item_state(MenuAction::IndentDefault).checked);
        h.shell.editor_mut().replace_range(0..0, "a\n        b\n");
        h.shell.dispatch(MenuAction::IndentToTabs, &ctx);
        assert_eq!(h.shell.editor().document().rope().to_string(), "a\n\tb\n");
        h.shell.dispatch(MenuAction::IndentSpaces, &ctx);
        assert_eq!(h.shell.indent_of(tab), (false, 8));
        h.shell.dispatch(MenuAction::IndentDefault, &ctx);
        assert_eq!(h.shell.indent_of(tab), default);
        assert!(h.shell.item_state(MenuAction::IndentDefault).checked);
    }

    /// A file's own indentation shows in the status bar and is what Tab
    /// inserts, over the settings (#563); the file is saved byte for byte.
    #[test]
    fn indentation_follows_the_file() {
        let dir = tempfile::tempdir().unwrap();
        // A long continuation list and conditionals indented with spaces,
        // one recipe line: the lines alone would say spaces.
        let make_list = format!(
            "SRCS = main.c \\\n{}       last.c\n\nifdef DEBUG\n  CFLAGS += -g\n  LDFLAGS += -g\nelse\n  CFLAGS += -O2\nendif\n\nall:\n\tcc $(SRCS)\n",
            "       util.c \\\n".repeat(20)
        );
        assert!(matches!(
            text3_core::indent::guess(&ropey::Rope::from_str(&make_list)),
            Some(text3_core::indent::IndentGuess::Spaces(_))
        ));
        let samples: [(&str, &[u8], (bool, usize)); 7] = [
            ("main.rs", b"fn main() {\r\n    let x = 1;\r\n    if x > 0 {\r\n        go();\r\n    }\r\n}\r\n", (false, 4)),
            ("app.py", b"def f(x):\n    if x:\n        return 1\n    return 2\n", (false, 4)),
            ("ci.yml", b"jobs:\n  build:\n    steps:\n      - run: make\n", (false, 2)),
            ("Makefile", b"all: app\n\napp: main.o\n\t$(CC) -o $@ $^\n", (true, 3)),
            // Automake and configure templates too (#568).
            ("Makefile.am", make_list.as_bytes(), (true, 3)),
            // Makefiles: always tabs.
            ("rules.mk", make_list.as_bytes(), (true, 3)),
            ("main.go", b"package main\n\nfunc main() {\n\tfor {\n\t\tbreak\n\t}\n}\n", (true, 3)),
        ];
        // Settings say spaces, 3 wide: what differs comes from the file.
        let mut h = Harness::new(Settings {
            insert_spaces: true,
            tab_width: 3,
            ..Settings::default()
        });
        let ctx = h.ctx.clone();
        for (name, bytes, want) in samples {
            let path = dir.path().join(name);
            std::fs::write(&path, bytes).unwrap();
            h.shell.open(&path);
            let tab = h.shell.ws.active().id;
            // The status bar's first frame shows the file's indentation.
            assert_eq!(indent_label(&mut h), expected_label(&h, want), "{name}");
            assert_eq!(h.shell.indent_of(tab), want, "{name}");
            // Tab characters keep the settings' width.
            assert_eq!(h.shell.tab_width_of(tab), 3, "{name}");
            // Indent the first line as Tab does, save: every byte the user
            // did not change is kept.
            h.shell.dispatch(MenuAction::IndentLines, &ctx);
            let level = if want.0 {
                "\t".to_owned()
            } else {
                " ".repeat(want.1)
            };
            h.shell.dispatch(MenuAction::Save, &ctx);
            assert_eq!(
                std::fs::read(&path).unwrap(),
                [level.as_bytes(), bytes].concat(),
                "{name}"
            );
        }
        // No indentation in the file: the settings.
        let flat = dir.path().join("notes.txt");
        std::fs::write(&flat, "one\ntwo\n").unwrap();
        h.shell.open(&flat);
        assert_eq!(indent_label(&mut h), expected_label(&h, (false, 3)));
        // `.editorconfig` comes before the file's indentation.
        let sub = dir.path().join("sub");
        std::fs::create_dir(&sub).unwrap();
        std::fs::write(
            sub.join(".editorconfig"),
            "root = true\n[*]\nindent_style = tab\n",
        )
        .unwrap();
        let rs = sub.join("lib.rs");
        std::fs::write(&rs, "fn f() {\n    g();\n}\n").unwrap();
        h.shell.open(&rs);
        assert_eq!(indent_label(&mut h), expected_label(&h, (true, 3)));
        // Converting the indentation guesses again.
        let py = dir.path().join("conv.py");
        std::fs::write(&py, "if x:\n    y()\n").unwrap();
        h.shell.open(&py);
        assert_eq!(indent_label(&mut h), expected_label(&h, (false, 4)));
        h.shell.dispatch(MenuAction::IndentToTabs, &ctx);
        assert_eq!(indent_label(&mut h), expected_label(&h, (true, 3)));
        // So does Revert, which reads the file again in place.
        h.shell.dispatch(MenuAction::Save, &ctx);
        assert!(!h.shell.editor().document().is_dirty());
        std::fs::write(&py, "if x:\n  y()\n").unwrap();
        h.shell.dispatch(MenuAction::Revert, &ctx);
        assert_eq!(h.shell.editor().document().text(), "if x:\n  y()\n");
        assert_eq!(indent_label(&mut h), expected_label(&h, (false, 2)));
    }

    /// Convert to Spaces counts tabs at the width they are drawn, not at
    /// the indentation width guessed from the file's spaces (#568): a
    /// stray tab keeps its place. Only leading whitespace changes, line
    /// breaks stay, and Undo restores every byte.
    #[test]
    fn convert_to_spaces_keeps_tabs_where_they_are_drawn() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("conf.yml");
        let bytes = "a:\r\n  b: 1\r\n  c:\r\n    d: 2\r\n\te: 3\r\n";
        std::fs::write(&path, bytes).unwrap();
        let mut h = Harness::new(Settings {
            tab_width: 8,
            ..Settings::default()
        });
        let ctx = h.ctx.clone();
        h.shell.open(&path);
        let tab = h.shell.ws.active().id;
        assert_eq!(indent_label(&mut h), expected_label(&h, (false, 2)));
        assert_eq!(h.shell.tab_width_of(tab), 8);
        h.shell.dispatch(MenuAction::IndentToSpaces, &ctx);
        assert_eq!(
            h.shell.editor().document().text(),
            "a:\r\n  b: 1\r\n  c:\r\n    d: 2\r\n        e: 3\r\n"
        );
        h.shell.dispatch(MenuAction::Undo, &ctx);
        assert_eq!(h.shell.editor().document().text(), bytes);
        h.shell.dispatch(MenuAction::Save, &ctx);
        assert_eq!(std::fs::read(&path).unwrap(), bytes.as_bytes());
    }

    /// View › Fold measures tabs at the width they are drawn, as the
    /// gutter's fold does (#568), not the settings' width.
    #[test]
    fn menu_fold_uses_the_drawn_tab_width() {
        let mut h = Harness::new(Settings {
            tab_width: 8,
            ..Settings::default()
        });
        let ctx = h.ctx.clone();
        // Drawn 4 wide, line 1 (one tab) opens a fold over line 2 (six
        // spaces); at the settings' 8 it would not.
        h.shell.dispatch(MenuAction::IndentWidth4, &ctx);
        let tab = h.shell.ws.active().id;
        assert_eq!(h.shell.tab_width_of(tab), 4);
        h.shell
            .editor_mut()
            .replace_range(0..0, "a\n\tb\n      c\n\td\ne\n");
        h.shell.editor_mut().go_to(1, 1);
        assert!(h.shell.editor().is_fold_start(1, 4));
        assert!(!h.shell.editor().is_fold_start(1, 8));
        h.shell.dispatch(MenuAction::Fold, &ctx);
        assert!(h.shell.editor().is_folded(1), "line 1 not folded");
        assert!(!h.shell.editor().is_folded(0));
    }

    /// Undo and Redo over Convert Indentation guess the file's indentation
    /// again, so the status bar and the Tab key follow the text (#568).
    #[test]
    fn undo_over_convert_indentation_guesses_again() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("conv.py");
        std::fs::write(&path, "if x:\n    y()\n").unwrap();
        let mut h = Harness::new(Settings {
            insert_spaces: true,
            tab_width: 3,
            ..Settings::default()
        });
        let ctx = h.ctx.clone();
        h.shell.open(&path);
        let spaces = expected_label(&h, (false, 4));
        let tabs = expected_label(&h, (true, 3));
        assert_eq!(indent_label(&mut h), spaces);
        h.shell.dispatch(MenuAction::IndentToTabs, &ctx);
        assert_eq!(indent_label(&mut h), tabs);
        h.shell.dispatch(MenuAction::Undo, &ctx);
        assert_eq!(h.shell.editor().document().text(), "if x:\n    y()\n");
        assert_eq!(indent_label(&mut h), spaces);
        h.shell.dispatch(MenuAction::Redo, &ctx);
        assert_eq!(h.shell.editor().document().text(), "if x:\n\ty()\n");
        assert_eq!(indent_label(&mut h), tabs);
        // An edit after it: the conversion stays and so does its guess.
        let end = h.shell.editor().document().rope().len_chars();
        h.shell.editor_mut().replace_range(end..end, "z\n");
        assert_eq!(indent_label(&mut h), tabs);
        h.shell.dispatch(MenuAction::Undo, &ctx);
        assert_eq!(indent_label(&mut h), tabs);
        h.shell.dispatch(MenuAction::Undo, &ctx);
        assert_eq!(indent_label(&mut h), spaces);
    }

    /// The status bar's indentation label after one frame.
    fn indent_label(h: &mut Harness) -> String {
        let update = h.frame(Vec::new()).unwrap();
        // Left to right (#549): indentation, encoding, line endings,
        // language at the end.
        let stops = &h.shell.focus.last.status;
        let id = stops[stops.len() - 4];
        update
            .nodes
            .into_iter()
            .find(|(n, _)| *n == id.accesskit_id())
            .and_then(|(_, node)| node.label().map(str::to_owned))
            .unwrap_or_default()
    }

    fn expected_label(h: &Harness, (tabs, width): (bool, usize)) -> String {
        if tabs {
            h.shell.t("status-indent-tabs", &[])
        } else {
            h.shell
                .t("status-indent-spaces", &[("count", (width as i64).into())])
        }
    }
}

#[cfg(test)]
mod about_tests {
    use super::*;

    fn frame(
        shell: &mut Shell,
        ctx: &egui::Context,
        time: &mut f64,
        events: Vec<egui::Event>,
    ) -> Option<egui::accesskit::TreeUpdate> {
        *time += 0.05;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1000.0, 700.0),
            )),
            time: Some(*time),
            events,
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| {
            let ctx = ui.ctx().clone();
            shell.about_window(&ctx);
        });
        out.textures_delta.clear();
        out.platform_output.accesskit_update
    }

    /// Both About links are links a screen reader can name and activate,
    /// and each asks before leaving the app with its own address (#226).
    #[test]
    fn about_links_to_source_and_privacy_policy() {
        let mut links = vec![
            (
                "Source code and issues on GitHub",
                "https://github.com/Zanttux/text3",
            ),
            ("Privacy policy", PRIVACY_POLICY_URL),
        ];
        // Store builds leave the sponsor link out (App Review 3.1.1/3.2.1).
        if !text3_app::STORE {
            links.push((
                "Sponsor Text³ on GitHub",
                "https://github.com/sponsors/Zanttux",
            ));
        }
        for (label, url) in links {
            let mut shell = Shell::new(
                Workspace::new(None),
                Localizer::new(&["en-US"]).unwrap(),
                Vec::new(),
                0,
                None,
                Settings::default(),
                None,
            );
            shell.about_open = true;
            let ctx = egui::Context::default();
            ctx.enable_accesskit();
            let mut time = 0.0;
            frame(&mut shell, &ctx, &mut time, Vec::new());
            let update = frame(&mut shell, &ctx, &mut time, Vec::new()).unwrap();
            let target_node = update
                .nodes
                .into_iter()
                .find_map(|(id, n)| {
                    (n.role() == egui::accesskit::Role::Link && n.label() == Some(label))
                        .then_some(id)
                })
                .unwrap_or_else(|| panic!("no link {label:?}"));
            frame(
                &mut shell,
                &ctx,
                &mut time,
                vec![egui::Event::AccessKitActionRequest(
                    egui::accesskit::ActionRequest {
                        action: egui::accesskit::Action::Click,
                        target_tree: egui::accesskit::TreeId::ROOT,
                        target_node,
                        data: None,
                    },
                )],
            );
            match &shell.dialog {
                Some(Dialog::OpenLink(u)) => assert_eq!(u, url),
                other => panic!("{label:?}: expected the link confirmation, got {other:?}"),
            }
        }
    }

    /// About shows the light wordmark in dark themes and the ink one in
    /// light themes, each transparent (no white plate, #725).
    #[test]
    fn about_lockup_follows_the_theme() {
        // Mean brightness of the opaque wordmark pixels (right of the icon).
        let wordmark = |dark: bool| {
            let img = image::load_from_memory(about_lockup_png(dark))
                .unwrap()
                .into_rgba8();
            assert_eq!(img.get_pixel(0, 0)[3], 0, "transparent corner");
            let (mut sum, mut n) = (0u64, 0u64);
            for (x, _, p) in img.enumerate_pixels() {
                if x > img.width() / 2 && p[3] == 255 && p[0].abs_diff(p[2]) < 8 {
                    sum += u64::from(p[0]);
                    n += 1;
                }
            }
            sum / n.max(1)
        };
        assert!(wordmark(true) > 200, "light wordmark on dark");
        assert!(wordmark(false) < 60, "ink wordmark on light");
        for dark in [false, true] {
            let mut shell = Shell::new(
                Workspace::new(None),
                Localizer::new(&["en-US"]).unwrap(),
                Vec::new(),
                0,
                None,
                Settings::default(),
                None,
            );
            shell.about_open = true;
            let ctx = egui::Context::default();
            ctx.set_visuals(if dark {
                egui::Visuals::dark()
            } else {
                egui::Visuals::light()
            });
            let mut time = 0.0;
            frame(&mut shell, &ctx, &mut time, Vec::new());
            assert!(shell.about_logo[usize::from(dark)].is_some(), "{dark}");
            assert!(shell.about_logo[usize::from(!dark)].is_none(), "{dark}");
        }
    }
}

#[cfg(test)]
mod page_key_tests {
    use super::*;
    use egui::{Event, Key, Modifiers};

    struct Harness {
        shell: Shell,
        ctx: egui::Context,
        time: f64,
        _dir: tempfile::TempDir,
    }

    fn key(key: Key, modifiers: Modifiers) -> Event {
        Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        }
    }

    impl Harness {
        /// The log viewer on a 1,000-line log, indexed.
        fn log() -> Self {
            let dir = tempfile::tempdir().unwrap();
            let path = dir.path().join("app.log");
            let text: String = (1..=1000).map(|n| format!("line {n:04}\n")).collect();
            std::fs::write(&path, text).unwrap();
            let shell = Shell::new(
                Workspace::new(None),
                Localizer::new(&["en-US"]).unwrap(),
                Vec::new(),
                0,
                None,
                Settings::default(),
                None,
            );
            let ctx = egui::Context::default();
            ctx.enable_accesskit();
            let mut h = Self {
                shell,
                ctx,
                time: 0.0,
                _dir: dir,
            };
            let ctx = h.ctx.clone();
            h.shell.open_log(&path, &ctx);
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
            while h.shell.active_log().unwrap().line_count() < 1000
                || h.shell.active_log().unwrap().progress().is_some()
            {
                assert!(std::time::Instant::now() < deadline, "log not indexed");
                h.frame(Vec::new());
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            h.shell.active_log_mut().unwrap().follow = false;
            h.settle();
            h
        }

        fn frame(&mut self, events: Vec<Event>) -> egui::accesskit::TreeUpdate {
            self.time += 0.05;
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(800.0, 400.0),
                )),
                time: Some(self.time),
                events,
                ..Default::default()
            };
            let shell = &mut self.shell;
            let mut out = self.ctx.run_ui(input, |ui| {
                egui::CentralPanel::default().show(ui, |ui| {
                    shell.log_area(ui);
                });
            });
            out.textures_delta.clear();
            out.platform_output.accesskit_update.unwrap()
        }

        fn settle(&mut self) -> egui::accesskit::TreeUpdate {
            self.frame(Vec::new());
            self.frame(Vec::new())
        }

        /// One frame of the tab strip; returns the AccessKit update.
        fn tabs_frame(&mut self) -> egui::accesskit::TreeUpdate {
            self.time += 0.05;
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(800.0, 400.0),
                )),
                time: Some(self.time),
                ..Default::default()
            };
            let shell = &mut self.shell;
            let mut out = self.ctx.run_ui(input, |ui| {
                let ctx = ui.ctx().clone();
                egui::Panel::top("tabs").show(ui, |ui| shell.tab_bar(ui, &ctx));
            });
            out.textures_delta.clear();
            out.platform_output.accesskit_update.unwrap()
        }

        /// The labels of the tab strip's tabs.
        fn tab_labels(&mut self) -> Vec<String> {
            self.tabs_frame();
            self.tabs_frame()
                .nodes
                .into_iter()
                .filter(|(_, n)| n.role() == egui::accesskit::Role::Tab)
                .filter_map(|(_, n)| n.label().map(str::to_owned))
                .collect()
        }

        /// The first log line on screen (rows are labelled "line NNNN").
        fn first_line(&mut self) -> usize {
            let update = self.settle();
            update
                .nodes
                .iter()
                .filter_map(|(_, n)| {
                    let text = n.label().or(n.value())?;
                    text.trim().strip_prefix("line ")?.parse().ok()
                })
                .min()
                .unwrap()
        }

        fn press(&mut self, k: Key, m: Modifiers) -> usize {
            self.frame(vec![key(k, m)]);
            self.first_line()
        }

        fn focus_rows(&mut self) {
            self.ctx.memory_mut(|m| m.request_focus(log_rows_id()));
            self.settle();
        }
    }

    /// Page keys scroll the log by a screen less one row, also from the
    /// filter field; paging back up stops Follow (#216).
    #[test]
    fn log_viewer_pages_and_stops_following() {
        let mut h = Harness::log();
        assert_eq!(h.first_line(), 1);
        let after_one = h.press(Key::PageDown, Modifiers::NONE);
        assert!(after_one > 5, "Page Down moved to {after_one}");
        let after_two = h.press(Key::PageDown, Modifiers::NONE);
        assert_eq!(after_two - after_one, after_one - 1, "pages are equal");
        h.shell.active_log_mut().unwrap().follow = true;
        assert_eq!(h.press(Key::PageUp, Modifiers::NONE), after_one);
        assert!(!h.shell.active_log().unwrap().follow);

        // From the filter field: Page keys scroll, the edge keys stay
        // with the field.
        h.ctx.memory_mut(|m| m.request_focus(log_filter_id()));
        h.settle();
        assert_eq!(h.press(Key::PageDown, Modifiers::NONE), after_two);
        assert_eq!(h.press(Key::Home, Modifiers::COMMAND), after_two);

        // With the rows focused: lines and document ends.
        h.focus_rows();
        assert_eq!(h.press(Key::ArrowDown, Modifiers::NONE), after_two + 1);
        let end = h.press(Key::End, Modifiers::COMMAND);
        assert!(end > 950, "end shows {end}");
        assert_eq!(h.press(Key::Home, Modifiers::COMMAND), 1);
    }

    /// How far the preview is scrolled down, as last drawn (negated, so
    /// it reads like the content's top edge).
    fn content_top(ctx: &egui::Context, id: TabId) -> f32 {
        let key = preview_focus_id(id, 0).with("offset");
        -ctx.data(|d| d.get_temp::<f32>(key)).unwrap()
    }

    fn preview_frame(
        shell: &mut Shell,
        ctx: &egui::Context,
        time: &mut f64,
        events: Vec<Event>,
    ) -> egui::accesskit::TreeUpdate {
        preview_frame_sized(shell, ctx, time, events, 800.0).0
    }

    /// A preview frame in a window `width` pt wide; also whether egui
    /// asked for the next frame right away.
    fn preview_frame_sized(
        shell: &mut Shell,
        ctx: &egui::Context,
        time: &mut f64,
        events: Vec<Event>,
        width: f32,
    ) -> (egui::accesskit::TreeUpdate, bool) {
        preview_frame_in(shell, ctx, time, events, egui::vec2(width, 400.0))
    }

    /// A preview frame in a window of `size` pt; also whether egui asked
    /// for the next frame right away.
    fn preview_frame_in(
        shell: &mut Shell,
        ctx: &egui::Context,
        time: &mut f64,
        events: Vec<Event>,
        size: egui::Vec2,
    ) -> (egui::accesskit::TreeUpdate, bool) {
        *time += 0.05;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
            time: Some(*time),
            events,
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                let id = shell.ws.active().id;
                shell.preview_area(ui, id, 0);
            });
        });
        out.textures_delta.clear();
        let again = out
            .viewport_output
            .values()
            .any(|v| v.repaint_delay.is_zero());
        (out.platform_output.accesskit_update.unwrap(), again)
    }

    /// Page keys scroll the focused preview and the caret sync does not
    /// undo it on later frames (#216).
    #[test]
    fn preview_pages_and_keeps_its_position() {
        let mut shell = Shell::new(
            Workspace::new(None),
            Localizer::new(&["en-US"]).unwrap(),
            Vec::new(),
            0,
            None,
            Settings::default(),
            None,
        );
        let text: String = (1..=200).map(|n| format!("Paragraph {n:03}\n\n")).collect();
        shell.editor_mut().replace_range(0..0, &text);
        shell.editor_mut().set_selection(0, 0);
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut time = 0.0;
        let id = shell.ws.active().id;
        for _ in 0..3 {
            preview_frame(&mut shell, &ctx, &mut time, Vec::new());
        }
        ctx.memory_mut(|m| m.request_focus(preview_focus_id(id, 0)));
        let start = {
            preview_frame(&mut shell, &ctx, &mut time, Vec::new());
            content_top(&ctx, id)
        };
        preview_frame(
            &mut shell,
            &ctx,
            &mut time,
            vec![key(Key::PageDown, Modifiers::NONE)],
        );
        let paged = {
            preview_frame(&mut shell, &ctx, &mut time, Vec::new());
            content_top(&ctx, id)
        };
        assert!(start - paged > 200.0, "moved {}", start - paged);
        assert!(
            start - paged < 400.0 - 24.0,
            "more than a screen: {}",
            start - paged
        );
        for _ in 0..5 {
            preview_frame(&mut shell, &ctx, &mut time, Vec::new());
        }
        let later = {
            preview_frame(&mut shell, &ctx, &mut time, Vec::new());
            content_top(&ctx, id)
        };
        assert_eq!(later, paged, "the caret sync moved the preview back");
        preview_frame(
            &mut shell,
            &ctx,
            &mut time,
            vec![key(Key::Home, Modifiers::COMMAND)],
        );
        let top = {
            preview_frame(&mut shell, &ctx, &mut time, Vec::new());
            content_top(&ctx, id)
        };
        assert_eq!(top, start);
    }

    /// A focused link keeps focus when Page Down scrolls it out of view,
    /// although the preview lays out only the blocks in view (#387), so
    /// paging goes on.
    #[test]
    fn focused_preview_link_keeps_focus_out_of_view() {
        let mut shell = Shell::new(
            Workspace::new(None),
            Localizer::new(&["en-US"]).unwrap(),
            Vec::new(),
            0,
            None,
            Settings::default(),
            None,
        );
        let mut text = String::from("[A link](https://example.org/)\n\n");
        text.extend((1..=200).map(|n| format!("Paragraph {n:03}\n\n")));
        shell.editor_mut().replace_range(0..0, &text);
        shell.editor_mut().set_selection(0, 0);
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut time = 0.0;
        let id = shell.ws.active().id;
        for _ in 0..3 {
            preview_frame(&mut shell, &ctx, &mut time, Vec::new());
        }
        ctx.memory_mut(|m| m.request_focus(preview_focus_id(id, 0)));
        preview_frame(&mut shell, &ctx, &mut time, Vec::new());
        preview_frame(
            &mut shell,
            &ctx,
            &mut time,
            vec![key(Key::Tab, Modifiers::NONE)],
        );
        preview_frame(&mut shell, &ctx, &mut time, Vec::new());
        // The link is the preview's only focusable widget.
        let link = ctx.memory(|m| m.focused()).expect("focus");
        assert_ne!(link, preview_focus_id(id, 0), "Tab moved to the link");
        let mut tops = vec![content_top(&ctx, id)];
        for _ in 0..3 {
            preview_frame(
                &mut shell,
                &ctx,
                &mut time,
                vec![key(Key::PageDown, Modifiers::NONE)],
            );
            preview_frame(&mut shell, &ctx, &mut time, Vec::new());
            tops.push(content_top(&ctx, id));
            assert_eq!(ctx.memory(|m| m.focused()), Some(link), "focus lost");
        }
        for w in tops.windows(2) {
            assert!(w[0] - w[1] > 200.0, "pages moved {tops:?}");
        }
    }

    /// Ctrl/Cmd+End before the blocks below the view were measured still
    /// goes to the very end (#387): the blocks that fill the view from the
    /// end are measured, and the end is drawn at the bottom of the view.
    #[test]
    fn preview_end_key_reaches_the_end_before_everything_is_measured() {
        let mut shell = Shell::new(
            Workspace::new(None),
            Localizer::new(&["en-US"]).unwrap(),
            Vec::new(),
            0,
            None,
            Settings::default(),
            None,
        );
        shell.editor_mut().replace_range(0..0, &uneven_markdown());
        shell.editor_mut().set_selection(0, 0);
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut time = 0.0;
        let id = shell.ws.active().id;
        until_current(&mut shell, &ctx, &mut time);
        assert!(!shell.md_layout[&(id, 0)].measured(), "measured too soon");
        ctx.memory_mut(|m| m.request_focus(preview_focus_id(id, 0)));
        preview_frame(&mut shell, &ctx, &mut time, Vec::new());
        let end = |shell: &mut Shell, time: &mut f64| {
            preview_frame(shell, &ctx, time, vec![key(Key::End, Modifiers::COMMAND)]);
            let update = preview_frame(shell, &ctx, time, Vec::new());
            // The lowest text drawn reaches the bottom of the 400 pt
            // window: the view is not past the content.
            let bottom = lowest_text(&update);
            assert!(bottom > 300.0, "text ends at {bottom}");
            assert!(heading_y(&update, 299).is_some(), "the last heading");
            bottom
        };
        let early = end(&mut shell, &mut time);
        assert!(!shell.md_layout[&(id, 0)].measured(), "measured in one go");
        while !shell.md_layout[&(id, 0)].measured() {
            preview_frame(&mut shell, &ctx, &mut time, Vec::new());
        }
        ctx.memory_mut(|m| m.request_focus(preview_focus_id(id, 0)));
        let settled = end(&mut shell, &mut time);
        // The last text ends where it does once everything is measured,
        // give or take the pixel the scroll area rounds its content to
        // (the view's offset differs, being made of estimates).
        assert!(
            (early - settled).abs() <= 1.0,
            "Cmd+End stopped short: the text ends at {early}, not {settled}"
        );
    }

    /// A model made by parsing only around an edit (#765) keeps the
    /// heights of the blocks around it: once measured they are those of
    /// a preview of the edited text made afresh.
    #[test]
    fn preview_heights_after_an_edit_equal_a_fresh_preview() {
        fn measured(shell: &mut Shell, ctx: &egui::Context) -> Vec<Option<f32>> {
            let mut time = 0.0;
            let id = shell.ws.active().id;
            until_current(shell, ctx, &mut time);
            while !shell.md_layout[&(id, 0)].measured() {
                preview_frame(shell, ctx, &mut time, Vec::new());
            }
            let layout = &shell.md_layout[&(id, 0)];
            (0..shell.md_cache[&id].1.len())
                .map(|i| layout.height(i))
                .collect()
        }
        let context = || {
            let ctx = egui::Context::default();
            ctx.enable_accesskit();
            ctx
        };
        let text = uneven_markdown();
        let mut shell = shell_with(&text);
        let ctx = context();
        measured(&mut shell, &ctx);
        // The first edit's model is the worker's first for the tab.
        let mut edited = text.clone();
        for (k, insert) in [(150, "Edited.\n\n"), (40, "```\nnew code\n```\n\n")] {
            let at = edited.find(&format!("## Heading {k}\n")).unwrap();
            shell.editor_mut().replace_range(at..at, insert);
            edited.insert_str(at, insert);
            measured(&mut shell, &ctx);
        }
        let heights = measured(&mut shell, &ctx);
        assert_eq!(
            shell.md_cache[&shell.ws.active().id].1.as_slice(),
            text3_markdown::parse(&edited).as_slice()
        );
        let fresh = measured(&mut shell_with(&edited), &context());
        assert_eq!(heights, fresh);
    }

    fn shell_with(text: &str) -> Shell {
        let mut shell = Shell::new(
            Workspace::new(None),
            Localizer::new(&["en-US"]).unwrap(),
            Vec::new(),
            0,
            None,
            Settings::default(),
            None,
        );
        shell.editor_mut().replace_range(0..0, text);
        shell.editor_mut().set_selection(0, 0);
        shell
    }

    fn heading_line(text: &str, k: usize) -> usize {
        let want = format!("## Heading {k}");
        text.lines().position(|l| l == want).unwrap()
    }

    /// A new width (window resize, divider drag) keeps the heading at the
    /// top of the view in place while the blocks above it are measured
    /// again a few at a time (#387).
    #[test]
    fn new_width_keeps_the_top_heading_in_place() {
        let text = uneven_markdown();
        let mut shell = shell_with(&text);
        shell.editor_mut().go_to(heading_line(&text, 150), 0);
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut time = 0.0;
        let id = shell.ws.active().id;
        let mut update = until_current(&mut shell, &ctx, &mut time);
        for _ in 0..30 {
            update = preview_frame(&mut shell, &ctx, &mut time, Vec::new());
        }
        let y = heading_y(&update, 150).expect("heading 150 drawn");
        for width in [700.0, 700.0, 640.0, 640.0, 640.0] {
            for _ in 0..4 {
                let (update, _) =
                    preview_frame_sized(&mut shell, &ctx, &mut time, Vec::new(), width);
                let now = heading_y(&update, 150).expect("heading 150 drawn");
                assert!((now - y).abs() < 0.5, "moved from {y} to {now} at {width}");
            }
        }
        assert!(!shell.md_layout[&(id, 0)].measured(), "measured in one go");
    }

    /// Where the lowest text drawn in the preview ends.
    fn lowest_text(update: &egui::accesskit::TreeUpdate) -> f64 {
        update
            .nodes
            .iter()
            .filter(|(_, n)| n.role() == egui::accesskit::Role::Label)
            .filter_map(|(_, n)| n.bounds().map(|b| b.y1))
            .fold(f64::MIN, f64::max)
    }

    /// Dragging to the end before everything is measured (no key, so the
    /// view is found at the end) ends at the real end too, and stays
    /// there, the last text not moving, while the blocks above are
    /// measured (#387).
    #[test]
    fn view_at_the_end_stays_at_the_end_while_measuring() {
        // Blocks a frame measures: a count, not the time a frame may spend
        // (3 or 8 ms), so a slow runner takes the same frames as a fast
        // one; and several counts, as where the sums of heights with half
        // a pixel in them fall on the pixel grid depends on it (#816).
        for per_frame in [1, 3, 5, 8] {
            preview::tests::MEASURE_PER_FRAME.with(|m| m.set(Some(per_frame)));
            view_stays_at_the_end(per_frame);
        }
        preview::tests::MEASURE_PER_FRAME.with(|m| m.set(None));
    }

    fn view_stays_at_the_end(per_frame: usize) {
        let mut shell = shell_with(&uneven_markdown());
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut time = 0.0;
        let id = shell.ws.active().id;
        until_current(&mut shell, &ctx, &mut time);
        let wheel = || {
            vec![
                Event::PointerMoved(egui::pos2(400.0, 200.0)),
                Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: egui::vec2(0.0, -1.0e7),
                    phase: egui::TouchPhase::Move,
                    modifiers: Modifiers::NONE,
                    source: egui::MouseWheelSource::Wheel,
                },
            ]
        };
        assert!(!shell.md_layout[&(id, 0)].measured(), "measured too soon");
        // Wheeled far down: the view lands on the estimated end.
        for _ in 0..3 {
            preview_frame(&mut shell, &ctx, &mut time, wheel());
        }
        // The wheel then glides on for some frames, egui pushing the view
        // to the end it finds in each of them: the view is not "staying"
        // while it is still being scrolled. Wait for it to come to rest.
        for _ in 0..200 {
            if !ctx.input(|i| i.is_scrolling()) {
                break;
            }
            preview_frame(&mut shell, &ctx, &mut time, Vec::new());
        }
        assert!(!ctx.input(|i| i.is_scrolling()), "the wheel never stopped");
        let mut update = preview_frame(&mut shell, &ctx, &mut time, Vec::new());
        assert!(
            !shell.md_layout[&(id, 0)].measured(),
            "{per_frame} a frame: measured while the wheel glided"
        );
        let early = lowest_text(&update);
        assert!(heading_y(&update, 299).is_some(), "the last heading");
        while !shell.md_layout[&(id, 0)].measured() {
            update = preview_frame(&mut shell, &ctx, &mut time, Vec::new());
            assert_eq!(
                early,
                lowest_text(&update),
                "moved while measuring, {per_frame} a frame"
            );
        }
        preview_frame(&mut shell, &ctx, &mut time, wheel());
        for _ in 0..3 {
            update = preview_frame(&mut shell, &ctx, &mut time, Vec::new());
        }
        // The real end is flush with the view's bottom. At 5 or more
        // blocks a frame the last line ends 1 px higher than while
        // measuring (364.5 -> 363.5): a known shift, #819. Remove this
        // allowance when #819 is fixed; any other shift fails.
        let late = lowest_text(&update);
        let allowed = if per_frame >= 5 { 1.0 } else { 0.0 };
        assert!(
            (0.0..=allowed).contains(&(early - late)),
            "stopped short of the end, {per_frame} a frame: {early} not {late}"
        );
    }

    /// A preview at the end stays at the end through any resize, like the
    /// editor: a shorter window does not cut the last paragraph off below
    /// the view, a taller one or a new width keeps it at the bottom, and
    /// the preview then stops asking for frames (#523).
    #[test]
    fn preview_at_the_end_stays_at_the_end_through_resizes() {
        let mut shell = shell_with(&uneven_markdown());
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut time = 0.0;
        let id = shell.ws.active().id;
        until_current(&mut shell, &ctx, &mut time);
        ctx.memory_mut(|m| m.request_focus(preview_focus_id(id, 0)));
        preview_frame(&mut shell, &ctx, &mut time, Vec::new());
        preview_frame(
            &mut shell,
            &ctx,
            &mut time,
            vec![key(Key::End, Modifiers::COMMAND)],
        );
        let frame = |shell: &mut Shell, time: &mut f64, size: egui::Vec2| {
            preview_frame_in(shell, &ctx, time, Vec::new(), size)
        };
        let tall = egui::vec2(800.0, 400.0);
        // The last text ends this far above the window's bottom edge (the
        // last paragraph is taller than the shortest views).
        let margin = |update: &egui::accesskit::TreeUpdate, size: egui::Vec2| {
            f64::from(size.y) - lowest_text(update)
        };
        // Once at the end in a shorter window, while measuring and after.
        let mut update = frame(&mut shell, &mut time, tall).0;
        assert!(heading_y(&update, 299).is_some(), "the last heading");
        let at_end = margin(&update, tall);
        assert!((0.0..40.0).contains(&at_end), "text ends {at_end} above");
        let short = egui::vec2(800.0, 300.0);
        for _ in 0..4 {
            update = frame(&mut shell, &mut time, short).0;
            let now = margin(&update, short);
            assert!(
                (now - at_end).abs() <= 1.0,
                "end cut off: {now} not {at_end}"
            );
        }
        while !shell.md_layout[&(id, 0)].measured() {
            frame(&mut shell, &mut time, tall);
        }
        let mut sizes = vec![short, egui::vec2(800.0, 250.0), tall];
        sizes.extend([700.0, 640.0, 800.0].map(|w| egui::vec2(w, 400.0)));
        sizes.extend([egui::vec2(640.0, 300.0), egui::vec2(800.0, 350.0), tall]);
        for size in sizes {
            for _ in 0..4 {
                update = frame(&mut shell, &mut time, size).0;
                let now = margin(&update, size);
                assert!(
                    (now - at_end).abs() <= 1.0,
                    "at {size:?} the text ends {now} above the bottom, not {at_end}"
                );
            }
        }
        // Measured again at the last width, the end still in place.
        while !shell.md_layout[&(id, 0)].measured() {
            update = frame(&mut shell, &mut time, tall).0;
            assert!((margin(&update, tall) - at_end).abs() <= 1.0, "moved");
        }
        // egui itself may ask for a frame or two more after a change.
        let quiet = (0..10).any(|_| !frame(&mut shell, &mut time, tall).1);
        assert!(quiet, "still repainting");
        for _ in 0..3 {
            assert!(!frame(&mut shell, &mut time, tall).1, "repainting again");
        }
    }

    /// A view scrolled up from the end in the pass that showed the end is
    /// no longer at the end: a new height right after keeps it where the
    /// user scrolled it (#523).
    #[test]
    fn preview_scrolled_up_from_the_end_stays_up_through_a_resize() {
        let mut shell = shell_with(&uneven_markdown());
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut time = 0.0;
        let id = shell.ws.active().id;
        until_current(&mut shell, &ctx, &mut time);
        while !shell.md_layout[&(id, 0)].measured() {
            preview_frame(&mut shell, &ctx, &mut time, Vec::new());
        }
        ctx.memory_mut(|m| m.request_focus(preview_focus_id(id, 0)));
        preview_frame(&mut shell, &ctx, &mut time, Vec::new());
        preview_frame(
            &mut shell,
            &ctx,
            &mut time,
            vec![key(Key::End, Modifiers::COMMAND)],
        );
        for _ in 0..3 {
            preview_frame(&mut shell, &ctx, &mut time, Vec::new());
        }
        let end = content_top(&ctx, id);
        let wheel = vec![
            Event::PointerMoved(egui::pos2(400.0, 200.0)),
            Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: egui::vec2(0.0, 300.0),
                phase: egui::TouchPhase::Move,
                modifiers: Modifiers::NONE,
                source: egui::MouseWheelSource::Wheel,
            },
        ];
        preview_frame(&mut shell, &ctx, &mut time, wheel);
        // The next frame is shorter; the wheel's smooth scroll ends a few
        // frames later.
        let shorter = egui::vec2(800.0, 380.0);
        for _ in 0..8 {
            preview_frame_in(&mut shell, &ctx, &mut time, Vec::new(), shorter);
        }
        let up = content_top(&ctx, id) - end;
        assert!((up - 300.0).abs() <= 1.0, "{up} pt up, not 300");
    }

    /// The revision the preview's model was parsed at, and the text's.
    fn model_and_text(shell: &Shell) -> (Revision, Revision) {
        let tab = shell.ws.active();
        (shell.md_cache[&tab.id].0, tab.editor.document().revision())
    }

    /// Preview frames, a few milliseconds apart, until the preview shows
    /// the current text (#435); the last frame's update.
    fn until_current(
        shell: &mut Shell,
        ctx: &egui::Context,
        time: &mut f64,
    ) -> egui::accesskit::TreeUpdate {
        let start = std::time::Instant::now();
        loop {
            let update = preview_frame(shell, ctx, time, Vec::new());
            let tab = shell.ws.active();
            let text = tab.editor.document().revision();
            if shell
                .md_cache
                .get(&tab.id)
                .is_some_and(|(r, ..)| *r == text)
            {
                return update;
            }
            assert!(
                start.elapsed() < std::time::Duration::from_secs(20),
                "the preview never showed the edit"
            );
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
    }

    /// An edit in a large document is parsed off the UI thread: the frame
    /// of the edit keeps the last model, and a later one shows the edit
    /// (#435).
    #[test]
    fn large_document_edits_reach_the_preview_from_the_background() {
        let text = uneven_markdown();
        assert!(text.len() >= crate::mdparse::BACKGROUND_FROM);
        let mut shell = shell_with(&text);
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut time = 0.0;
        until_current(&mut shell, &ctx, &mut time);
        let (before, _) = model_and_text(&shell);
        shell.editor_mut().replace_range(0..0, "# Edited title\n\n");
        preview_frame(&mut shell, &ctx, &mut time, Vec::new());
        assert_eq!(model_and_text(&shell).0, before, "parsed on the UI thread");
        let update = until_current(&mut shell, &ctx, &mut time);
        let id = shell.ws.active().id;
        assert!(matches!(
            &*shell.md_cache[&id].1[0].kind,
            text3_markdown::BlockKind::Heading { level: 1, .. }
        ));
        let drawn = update
            .nodes
            .iter()
            .any(|(_, n)| n.value() == Some("Edited title"));
        assert!(drawn, "the new heading is not drawn");
        // With accessibility on, the worker also made the blocks' screen
        // reader text (#443).
        let digest = shell.md_cache[&id].2.as_ref().unwrap();
        assert!(
            digest
                .spoken()
                .is_some_and(|t| t.starts_with("Edited title\n"))
        );
        // A small document is parsed in place, with the keystroke.
        let mut small = shell_with("# One\n\ntext\n");
        for _ in 0..3 {
            preview_frame(&mut small, &ctx, &mut time, Vec::new());
        }
        small.editor_mut().replace_range(0..0, "x");
        preview_frame(&mut small, &ctx, &mut time, Vec::new());
        let (model, text) = model_and_text(&small);
        assert_eq!(model, text);
    }

    /// Screen reader nodes of the preview out of view: (role, label) in
    /// tree order.
    fn text_nodes_of(update: &egui::accesskit::TreeUpdate) -> Vec<(egui::accesskit::Role, String)> {
        use egui::accesskit::Role;
        let nodes: std::collections::HashMap<_, _> = update.nodes.iter().cloned().collect();
        let mut out = Vec::new();
        let mut stack = vec![update.tree.as_ref().unwrap().root];
        while let Some(id) = stack.pop() {
            if let Some(n) = nodes.get(&id) {
                if matches!(n.role(), Role::Heading | Role::Paragraph)
                    && let Some(l) = n.label()
                {
                    out.push((n.role(), l.to_owned()));
                }
                stack.extend(n.children().iter().rev());
            }
        }
        out
    }

    /// With accessibility off no screen reader text is made, neither for
    /// the first model nor by the worker after an edit (#443).
    #[test]
    fn no_screen_reader_text_without_accessibility() {
        let mut shell = shell_with(&uneven_markdown());
        let ctx = egui::Context::default();
        let mut time = 0.0;
        let mut frame = |shell: &mut Shell| {
            time += 0.05;
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(800.0, 400.0),
                )),
                time: Some(time),
                ..Default::default()
            };
            let mut out = ctx.run_ui(input, |ui| {
                egui::CentralPanel::default().show(ui, |ui| {
                    let id = shell.ws.active().id;
                    shell.preview_area(ui, id, 0);
                });
            });
            out.textures_delta.clear();
            assert!(out.platform_output.accesskit_update.is_none());
        };
        let id = shell.ws.active().id;
        // The first model comes from the worker too (#387).
        let start = std::time::Instant::now();
        while !shell.md_cache.contains_key(&id) {
            assert!(start.elapsed() < std::time::Duration::from_secs(20));
            std::thread::sleep(std::time::Duration::from_millis(2));
            frame(&mut shell);
        }
        frame(&mut shell);
        assert_eq!(shell.md_cache[&id].2.as_ref().unwrap().spoken(), None);
        assert_eq!(shell.md_layout[&(id, 0)].spoken(), None);
        shell.editor_mut().replace_range(0..0, "# Edited title\n\n");
        let rev = shell.editor().document().revision();
        let start = std::time::Instant::now();
        while shell.md_cache[&id].0 != rev {
            assert!(start.elapsed() < std::time::Duration::from_secs(20));
            std::thread::sleep(std::time::Duration::from_millis(2));
            frame(&mut shell);
        }
        frame(&mut shell);
        assert!(shell.md_parser.is_some(), "not parsed by the worker");
        assert_eq!(shell.md_cache[&id].2.as_ref().unwrap().spoken(), None);
        assert_eq!(shell.md_layout[&(id, 0)].spoken(), None);
    }

    /// The screen reader nodes are the same whether their text was made
    /// on the UI thread (by the layout, for a model parsed without it) or
    /// by the worker with the model (#443).
    #[test]
    fn screen_reader_text_from_the_worker_matches_the_ui_threads() {
        let mut shell = shell_with(&uneven_markdown());
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut time = 0.0;
        // The first model, parsed while accessibility was not known to be
        // on: the layout makes the text.
        until_current(&mut shell, &ctx, &mut time);
        let update = preview_frame(&mut shell, &ctx, &mut time, Vec::new());
        let id = shell.ws.active().id;
        assert!(shell.md_cache[&id].2.as_ref().unwrap().spoken().is_none());
        let lazy = text_nodes_of(&update);
        assert!(lazy.len() > 100, "{} nodes", lazy.len());
        // An edit undone in the same frame: the same text, now parsed by
        // the worker.
        shell.editor_mut().replace_range(0..0, "x");
        shell.editor_mut().replace_range(0..1, "");
        until_current(&mut shell, &ctx, &mut time);
        let update = preview_frame(&mut shell, &ctx, &mut time, Vec::new());
        assert!(shell.md_cache[&id].2.as_ref().unwrap().spoken().is_some());
        assert_eq!(text_nodes_of(&update), lazy);
    }

    /// A result of the worker older than the model shown is dropped: here
    /// the text shrank below the background size, so the next frame
    /// parsed it in place before the worker's answer was taken in (#435).
    #[test]
    fn older_parse_never_replaces_a_newer_one() {
        let mut shell = shell_with(&uneven_markdown());
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut time = 0.0;
        until_current(&mut shell, &ctx, &mut time);
        shell.editor_mut().replace_range(0..0, "a");
        preview_frame(&mut shell, &ctx, &mut time, Vec::new());
        // The worker's answer, held back until the text has moved on.
        let start = std::time::Instant::now();
        let stale = loop {
            let got = shell.md_parser.as_ref().unwrap().poll().unwrap();
            if !got.is_empty() {
                break got;
            }
            assert!(start.elapsed() < std::time::Duration::from_secs(20));
            std::thread::sleep(std::time::Duration::from_millis(2));
        };
        let len = shell.editor().document().rope().len_chars();
        shell.editor_mut().replace_range(100..len, "");
        preview_frame(&mut shell, &ctx, &mut time, Vec::new());
        let (model, text) = model_and_text(&shell);
        assert_eq!(model, text, "a small text is parsed in place");
        assert!(stale.iter().all(|p| p.revision < text));
        shell.take_parsed(stale);
        preview_frame(&mut shell, &ctx, &mut time, Vec::new());
        assert_eq!(model_and_text(&shell), (text, text));
        assert!(shell.md_cache[&shell.ws.active().id].1.len() < 5);
    }

    /// The outline alone (no preview) of a large document follows edits
    /// from the worker too, with only the headings kept, not the blocks;
    /// Go to Heading parses in place (#435).
    #[test]
    fn outline_alone_gets_headings_from_the_background() {
        let mut shell = shell_with(&uneven_markdown());
        let id = shell.ws.active().id;
        assert_eq!(shell.outline(true).len(), 300);
        shell.editor_mut().replace_range(0..0, "# New\n\n");
        assert_eq!(shell.outline(true).len(), 300, "parsed on the UI thread");
        let start = std::time::Instant::now();
        while shell.outline(true).len() == 300 {
            assert!(start.elapsed() < std::time::Duration::from_secs(20));
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        assert_eq!(shell.outline(true)[0], (1, "New".to_owned(), 1));
        assert!(!shell.md_cache.contains_key(&id), "blocks kept");
        shell.editor_mut().replace_range(0..0, "# Newer\n\n");
        assert_eq!(shell.outline(false)[0], (1, "Newer".to_owned(), 1));
        assert!(!shell.md_cache.contains_key(&id), "blocks kept");
    }

    /// A tab closed while its text is parsed: the result is dropped, and
    /// the other tab's preview goes on (#435).
    #[test]
    fn tab_closed_while_parsing() {
        let mut shell = shell_with(&uneven_markdown());
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut time = 0.0;
        until_current(&mut shell, &ctx, &mut time);
        let closed = shell.ws.active().id;
        shell.editor_mut().replace_range(0..0, "a");
        preview_frame(&mut shell, &ctx, &mut time, Vec::new());
        assert!(shell.md_requested.contains_key(&(closed, false)));
        let i = shell.ws.new_tab();
        shell.ws.activate(i);
        shell.editor_mut().replace_range(0..0, &uneven_markdown());
        let other = shell.ws.active().id;
        // As after "Don't save" in the close dialog.
        shell.proceed(Then::CloseTab(closed), &ctx);
        assert!(shell.ws.position(closed).is_none());
        assert!(!shell.md_cache.contains_key(&closed));
        for _ in 0..3 {
            preview_frame(&mut shell, &ctx, &mut time, Vec::new());
        }
        shell.editor_mut().replace_range(0..0, "b");
        until_current(&mut shell, &ctx, &mut time);
        std::thread::sleep(std::time::Duration::from_millis(50));
        preview_frame(&mut shell, &ctx, &mut time, Vec::new());
        assert!(
            !shell.md_cache.contains_key(&closed),
            "a closed tab's model"
        );
        assert_eq!(model_and_text(&shell).0, model_and_text(&shell).1);
        assert_eq!(shell.ws.active().id, other);
    }

    /// When the worker dies (a parser panic), the preview parses in place
    /// again instead of keeping its old model for good (#435).
    #[test]
    fn dead_worker_falls_back_to_parsing_in_place() {
        let mut shell = shell_with(&uneven_markdown());
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut time = 0.0;
        for _ in 0..3 {
            preview_frame(&mut shell, &ctx, &mut time, Vec::new());
        }
        shell.md_parser = crate::mdparse::MdParser::start_with(
            || {},
            |_| panic!("parser bug (expected by the test)"),
        );
        shell.editor_mut().replace_range(0..0, "# Edited title\n\n");
        preview_frame(&mut shell, &ctx, &mut time, Vec::new());
        until_current(&mut shell, &ctx, &mut time);
        assert!(shell.md_parser.is_none() && shell.md_parser_lost);
        // And from then on, without starting another worker.
        shell.editor_mut().replace_range(0..0, "x");
        preview_frame(&mut shell, &ctx, &mut time, Vec::new());
        assert_eq!(model_and_text(&shell).0, model_and_text(&shell).1);
        assert!(shell.md_parser.is_none());
    }

    /// When the caret moved while the preview showed an older text's
    /// model, the preview follows the caret again once the current model
    /// is in: lines added above it moved its block (#435).
    #[test]
    fn caret_sync_follows_the_new_model() {
        let text = uneven_markdown();
        let mut shell = shell_with(&text);
        shell.editor_mut().go_to(heading_line(&text, 200), 0);
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut time = 0.0;
        let settle = |shell: &mut Shell, ctx: &egui::Context, time: &mut f64| {
            let mut update = until_current(shell, ctx, time);
            for _ in 0..20 {
                update = preview_frame(shell, ctx, time, Vec::new());
            }
            update
        };
        let top = {
            let mut fresh = shell_with(&text);
            let ctx = egui::Context::default();
            ctx.enable_accesskit();
            heading_y(&settle(&mut fresh, &ctx, &mut 0.0), 0).unwrap()
        };
        assert_heading_on_top(&settle(&mut shell, &ctx, &mut time), 200, top);
        let intro: String = (0..60).map(|n| format!("Intro {n}\n\n")).collect();
        shell.editor_mut().replace_range(0..0, &intro);
        let moved = heading_line(&format!("{intro}{text}"), 200);
        shell.editor_mut().go_to(moved, 0);
        // The edit's frame shows the old model and does not scroll in it
        // (its lines are not the caret's); the new model's frame does.
        preview_frame(&mut shell, &ctx, &mut time, Vec::new());
        assert!(model_and_text(&shell).0 < model_and_text(&shell).1);
        assert_heading_on_top(&settle(&mut shell, &ctx, &mut time), 200, top);
    }

    /// Once a large document's edit is in the preview, nothing keeps
    /// asking for frames (#435).
    #[test]
    fn background_parse_leaves_no_repaint_loop() {
        let mut shell = shell_with(&uneven_markdown());
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut time = 0.0;
        let id = shell.ws.active().id;
        let measured = |shell: &mut Shell, time: &mut f64| {
            let mut frames = 0;
            while !shell.md_layout.get(&(id, 0)).is_some_and(|l| l.measured()) {
                preview_frame(shell, &ctx, time, Vec::new());
                frames += 1;
                assert!(frames < 5000, "never measured");
            }
        };
        // The worker the shell would start, counting its wakes, in place
        // before the first frame: a large document's first parse runs on
        // it too (#387). It sends a result before it asks for a frame, so
        // a frame may take the result before the wake comes (late on a
        // slow runner, #506).
        let woke = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        assert!(shell.md_parser.is_none(), "a worker was started already");
        shell.md_parser = crate::mdparse::MdParser::start_with(
            {
                let (ctx, woke) = (ctx.clone(), woke.clone());
                move || {
                    ctx.request_repaint();
                    woke.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                }
            },
            text3_markdown::parse,
        );
        // Each parse's wake has come: what follows is the shell's own.
        let wakes = |n: usize| {
            let start = std::time::Instant::now();
            while woke.load(std::sync::atomic::Ordering::SeqCst) < n {
                assert!(
                    start.elapsed() < std::time::Duration::from_secs(20),
                    "the worker never woke the UI"
                );
                std::thread::sleep(std::time::Duration::from_millis(1));
            }
        };
        until_current(&mut shell, &ctx, &mut time);
        wakes(1);
        measured(&mut shell, &mut time);
        assert_eq!(woke.load(std::sync::atomic::Ordering::SeqCst), 1);
        shell.editor_mut().replace_range(0..0, "# New\n\n");
        until_current(&mut shell, &ctx, &mut time);
        wakes(2);
        measured(&mut shell, &mut time);
        let quiet =
            (0..10).any(|_| !preview_frame_sized(&mut shell, &ctx, &mut time, Vec::new(), 800.0).1);
        assert!(quiet, "still repainting");
        std::thread::sleep(std::time::Duration::from_millis(50));
        for _ in 0..3 {
            let (_, again) = preview_frame_sized(&mut shell, &ctx, &mut time, Vec::new(), 800.0);
            assert!(!again, "repainting again");
        }
        // The first parse and the edit's, nothing more.
        let wakes = woke.load(std::sync::atomic::Ordering::SeqCst);
        assert_eq!(wakes, 2, "parsed again");
    }

    /// Once every block is measured the preview stops asking for frames.
    #[test]
    fn preview_stops_repainting_once_measured() {
        let mut shell = shell_with(&uneven_markdown());
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut time = 0.0;
        let id = shell.ws.active().id;
        let mut frames = 0;
        while !shell.md_layout.get(&(id, 0)).is_some_and(|l| l.measured()) {
            preview_frame(&mut shell, &ctx, &mut time, Vec::new());
            frames += 1;
            assert!(frames < 5000, "never measured");
        }
        // egui itself may ask for a frame or two more after a change.
        let quiet =
            (0..10).any(|_| !preview_frame_sized(&mut shell, &ctx, &mut time, Vec::new(), 800.0).1);
        assert!(quiet, "still repainting");
        for _ in 0..3 {
            let (_, again) = preview_frame_sized(&mut shell, &ctx, &mut time, Vec::new(), 800.0);
            assert!(!again, "repainting again");
        }
    }

    /// Tab and Shift+Tab reach links above and below the view, which are
    /// not laid out with the view, and scroll to them (#387).
    #[test]
    fn tab_reaches_links_out_of_view() {
        let mut text = String::from("[First](https://example.org/1)\n\n");
        text.extend((1..=100).map(|n| format!("Paragraph {n:03}\n\n")));
        text.push_str("[Far](https://example.org/2)\n\n");
        text.extend((101..=200).map(|n| format!("Paragraph {n:03}\n\n")));
        let mut shell = shell_with(&text);
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut time = 0.0;
        let id = shell.ws.active().id;
        for _ in 0..3 {
            preview_frame(&mut shell, &ctx, &mut time, Vec::new());
        }
        ctx.memory_mut(|m| m.request_focus(preview_focus_id(id, 0)));
        preview_frame(&mut shell, &ctx, &mut time, Vec::new());
        let tab = |shell: &mut Shell, time: &mut f64, shift: bool| {
            let m = if shift {
                Modifiers::SHIFT
            } else {
                Modifiers::NONE
            };
            preview_frame(shell, &ctx, time, vec![key(Key::Tab, m)]);
            for _ in 0..10 {
                preview_frame(shell, &ctx, time, Vec::new());
            }
            (ctx.memory(|m| m.focused()), content_top(&ctx, id))
        };
        let (first, top) = tab(&mut shell, &mut time, false);
        assert!(first.is_some_and(|f| f != preview_focus_id(id, 0)));
        let (far, down) = tab(&mut shell, &mut time, false);
        assert!(
            far.is_some() && far != first,
            "Tab did not reach the far link"
        );
        assert!(top - down > 1000.0, "not scrolled to it: {top} -> {down}");
        let (back, up) = tab(&mut shell, &mut time, true);
        assert_eq!(back, first, "Shift+Tab did not reach the first link");
        assert!(up > down + 1000.0, "not scrolled back: {down} -> {up}");
    }

    /// A link reached by Tab past paragraphs whose heights are far from
    /// any estimate (long, wrapping, never measured) ends up in view.
    #[test]
    fn tab_to_a_far_link_past_unmeasured_paragraphs_shows_it() {
        let long = "word ".repeat(300);
        let mut text = String::from("[First](https://example.org/1)\n\n");
        text.extend((0..150).map(|n| format!("Paragraph {n} {long}\n\n")));
        text.push_str("[Far](https://example.org/2)\n\n");
        text.extend((0..20).map(|n| format!("After {n}\n\n")));
        let mut shell = shell_with(&text);
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut time = 0.0;
        let id = shell.ws.active().id;
        until_current(&mut shell, &ctx, &mut time);
        assert!(!shell.md_layout[&(id, 0)].measured(), "measured too soon");
        ctx.memory_mut(|m| m.request_focus(preview_focus_id(id, 0)));
        preview_frame(&mut shell, &ctx, &mut time, Vec::new());
        for _ in 0..2 {
            preview_frame(
                &mut shell,
                &ctx,
                &mut time,
                vec![key(Key::Tab, Modifiers::NONE)],
            );
            preview_frame(&mut shell, &ctx, &mut time, Vec::new());
        }
        for _ in 0..10 {
            preview_frame(&mut shell, &ctx, &mut time, Vec::new());
        }
        let far = ctx.memory(|m| m.focused()).expect("focus");
        let rect = ctx.read_response(far).expect("far link drawn").rect;
        assert!(
            rect.top() >= 0.0 && rect.bottom() <= 400.0,
            "far link at {rect:?}, outside the 400 pt window"
        );
    }

    /// A focused block out of view below is read in its place: after the
    /// text before it and before the text after it.
    #[test]
    fn focused_block_below_the_view_keeps_reading_order() {
        let mut text: String = (1..=60).map(|n| format!("Paragraph {n:03}\n\n")).collect();
        text.push_str("[Middle](https://example.org/)\n\n");
        text.extend((61..=120).map(|n| format!("Paragraph {n:03}\n\n")));
        let mut shell = shell_with(&text);
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut time = 0.0;
        let id = shell.ws.active().id;
        // Show the link (caret on its line), focus it, back to the top.
        let line = text
            .lines()
            .position(|l| l.starts_with("[Middle]"))
            .unwrap();
        shell.editor_mut().go_to(line, 0);
        for _ in 0..20 {
            preview_frame(&mut shell, &ctx, &mut time, Vec::new());
        }
        ctx.memory_mut(|m| m.request_focus(preview_focus_id(id, 0)));
        preview_frame(&mut shell, &ctx, &mut time, Vec::new());
        preview_frame(
            &mut shell,
            &ctx,
            &mut time,
            vec![key(Key::Tab, Modifiers::NONE)],
        );
        preview_frame(&mut shell, &ctx, &mut time, Vec::new());
        let link = ctx.memory(|m| m.focused()).expect("focus");
        assert_ne!(link, preview_focus_id(id, 0));
        preview_frame(
            &mut shell,
            &ctx,
            &mut time,
            vec![key(Key::Home, Modifiers::COMMAND)],
        );
        let update = preview_frame(&mut shell, &ctx, &mut time, Vec::new());
        assert_eq!(ctx.memory(|m| m.focused()), Some(link), "focus lost");
        assert!(content_top(&ctx, id) > -1.0, "not back at the top");
        let order = tree_order(&update);
        let at = |id: egui::accesskit::NodeId| order.iter().position(|&o| o == id).unwrap();
        // The node with this text (out of view, with the blocks around it
        // in one node).
        let text_node = |want: &str| {
            update
                .nodes
                .iter()
                .find(|(_, n)| {
                    n.label().is_some_and(|l| l.contains(want))
                        || n.value().is_some_and(|v| v.contains(want))
                })
                .map(|(id, _)| *id)
                .unwrap_or_else(|| panic!("no node {want}"))
        };
        let (before, after) = (text_node("Paragraph 060"), text_node("Paragraph 061"));
        let focus = link.accesskit_id();
        assert!(
            at(before) < at(focus) && at(focus) < at(after),
            "out of reading order"
        );
    }

    /// Node ids of an accessibility tree, depth first.
    fn tree_order(update: &egui::accesskit::TreeUpdate) -> Vec<egui::accesskit::NodeId> {
        let nodes: std::collections::HashMap<_, _> = update.nodes.iter().cloned().collect();
        let mut order = Vec::new();
        let mut stack = vec![update.tree.as_ref().unwrap().root];
        while let Some(id) = stack.pop() {
            order.push(id);
            if let Some(n) = nodes.get(&id) {
                stack.extend(n.children().iter().rev());
            }
        }
        order
    }

    /// Opens `text` as docs/a.md in a fresh shell under `dir`, caret on
    /// the line of `## Heading {k}`, and draws the preview until settled.
    fn deep_preview(dir: &Path, text: &str, k: usize) -> (Shell, egui::Context, f64) {
        let docs = dir.join("docs");
        std::fs::create_dir_all(&docs).unwrap();
        let md = docs.join("a.md");
        std::fs::write(&md, text).unwrap();
        let mut shell = Shell::new(
            Workspace::new(None),
            Localizer::new(&["en-US"]).unwrap(),
            Vec::new(),
            0,
            None,
            Settings::default(),
            None,
        );
        shell.open(&md);
        let want = format!("## Heading {k}");
        let line = text.lines().position(|l| l == want).unwrap();
        shell.editor_mut().go_to(line, 0);
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut time = 0.0;
        for _ in 0..10 {
            preview_frame(&mut shell, &ctx, &mut time, Vec::new());
        }
        (shell, ctx, time)
    }

    /// Index of the first block of the preview matching `f`.
    fn block_index(shell: &Shell, f: impl Fn(&text3_markdown::Block) -> bool) -> usize {
        let id = shell.ws.active().id;
        shell.md_cache[&id].1.iter().position(f).unwrap()
    }

    /// An image block above the view, measured while it showed the "allow"
    /// note, is measured again once its folder is allowed and the image is
    /// in, so scrolling up to it does not push the text down (#387).
    #[test]
    fn image_blocks_out_of_view_are_measured_again_when_allowed() {
        let dir = tempfile::tempdir().unwrap();
        let pics = dir.path().join("pics");
        std::fs::create_dir_all(&pics).unwrap();
        image::RgbaImage::new(40, 300)
            .save(pics.join("tall.png"))
            .unwrap();
        let text: String = (0..60)
            .map(|k| {
                format!(
                    "## Heading {k}\n\n![tall](../pics/tall.png)\n\n{}\n\n",
                    "word ".repeat(200)
                )
            })
            .collect();
        let (mut shell, ctx, mut time) = deep_preview(dir.path(), &text, 40);
        let id = shell.ws.active().id;
        let pic = block_index(&shell, |b| {
            matches!(&*b.kind, text3_markdown::BlockKind::Paragraph(i)
                if matches!(i.first(), Some(text3_markdown::Inline::Image { .. })))
        });
        let height = |s: &Shell| s.md_layout[&(id, 0)].height(pic).unwrap();
        assert!(height(&shell) < 100.0, "note measured {}", height(&shell));
        // The folder the "allow" note offers: the image's, canonical.
        shell.allow_images(pics.canonicalize().unwrap());
        // The block is measured again, which starts loading the image.
        preview_frame(&mut shell, &ctx, &mut time, Vec::new());
        shell.images.borrow_mut().wait(&ctx);
        preview_frame(&mut shell, &ctx, &mut time, Vec::new());
        assert!(
            height(&shell) >= 300.0,
            "image block still {} pt",
            height(&shell)
        );
    }

    /// A table measured out of view has the height it is drawn with, so
    /// scrolling up past it does not move the text below (#387).
    #[test]
    fn tables_out_of_view_are_measured_as_drawn() {
        let dir = tempfile::tempdir().unwrap();
        let rows: String = (0..10)
            .map(|r| format!("| c | row {r} another fairly long centred cell text |\n"))
            .collect();
        let text: String = (0..60)
            .map(|k| {
                format!(
                    "## Heading {k}\n\n| Name | Description |\n|---|:---:|\n\
                     | a | a rather long sentence that is in this cell {k} |\n| b | short |\n{rows}\n"
                )
            })
            .collect();
        let (mut shell, ctx, mut time) = deep_preview(dir.path(), &text, 40);
        let id = shell.ws.active().id;
        let table = block_index(&shell, |b| {
            matches!(*b.kind, text3_markdown::BlockKind::Table { .. })
        });
        let measured = shell.md_layout[&(id, 0)].height(table).unwrap();
        // Back to the top: the table is drawn, which records its height.
        shell.editor_mut().go_to(0, 0);
        for _ in 0..10 {
            preview_frame(&mut shell, &ctx, &mut time, Vec::new());
        }
        let drawn = shell.md_layout[&(id, 0)].height(table).unwrap();
        assert!(
            (measured - drawn).abs() < 0.01,
            "measured {measured}, drawn {drawn}"
        );
    }

    /// Sections whose heights are far from any estimate: one-line
    /// paragraphs that wrap many times and code blocks of up to 24 lines.
    fn uneven_markdown() -> String {
        let mut s = String::new();
        for k in 0..300 {
            s.push_str(&format!("## Heading {k}\n\n"));
            s.push_str(&"word ".repeat(20 + (k * 37) % 400));
            s.push_str("\n\n");
            if k % 3 == 0 {
                s.push_str("```\n");
                for l in 0..k % 25 {
                    s.push_str(&format!("line {l}\n"));
                }
                s.push_str("```\n\n");
            }
        }
        s
    }

    /// Where heading `k` is drawn, if it is.
    fn heading_y(update: &egui::accesskit::TreeUpdate, k: usize) -> Option<f64> {
        let want = format!("Heading {k}");
        let (_, node) = update.nodes.iter().find(|(_, n)| {
            n.role() == egui::accesskit::Role::Label && n.value() == Some(want.as_str())
        })?;
        Some(node.bounds()?.y0)
    }

    /// Heading `k` is the first thing in the preview's view: where the
    /// first heading is with the preview at its top (`top`, give or take
    /// the item spacing a scroll to the heading leaves above it), and the
    /// heading before it is not in view.
    fn assert_heading_on_top(update: &egui::accesskit::TreeUpdate, k: usize, top: f64) {
        let y = heading_y(update, k).unwrap_or_else(|| panic!("Heading {k} not drawn"));
        assert!(
            (top..top + 8.0).contains(&y),
            "Heading {k} at {y}, top {top}"
        );
        if let Some(prev) = heading_y(update, k - 1) {
            assert!(prev < top, "Heading {} is in view at {prev}", k - 1);
        }
    }

    /// A screen reader reads the whole preview in document order with only
    /// heading `shown` laid out among headings 0, `shown` and 299: far
    /// blocks have plain-text nodes (#387), a heading's own and one for
    /// the blocks up to the next heading (#443).
    fn assert_text_in_document_order(update: &egui::accesskit::TreeUpdate, shown: usize) {
        use egui::accesskit::Role;
        let find = |role: Role, k: usize| {
            let want = format!("Heading {k}");
            update
                .nodes
                .iter()
                .find(|(_, n)| {
                    n.role() == role
                        && (n.label() == Some(want.as_str()) || n.value() == Some(want.as_str()))
                })
                .map(|(id, _)| *id)
                .unwrap_or_else(|| panic!("no {role:?} node for Heading {k}"))
        };
        let (above, here, below) = (
            find(Role::Heading, 0),
            find(Role::Label, shown),
            find(Role::Heading, 299),
        );
        let words = update.nodes.iter().any(|(_, n)| {
            n.role() == Role::Paragraph && n.label().is_some_and(|l| l.starts_with("word word"))
        });
        assert!(words, "no paragraph text out of view");
        // A section's blocks out of view are one node (#443).
        let section = update.nodes.iter().any(|(_, n)| {
            n.role() == Role::Paragraph
                && n.label()
                    .is_some_and(|l| l.starts_with("word word") && l.contains("\nline 0\nline 1"))
        });
        assert!(section, "a section out of view is more than one node");
        // Depth-first order of the tree.
        let nodes: std::collections::HashMap<_, _> = update.nodes.iter().cloned().collect();
        let mut order = Vec::new();
        let mut stack = vec![update.tree.as_ref().unwrap().root];
        while let Some(id) = stack.pop() {
            order.push(id);
            if let Some(n) = nodes.get(&id) {
                stack.extend(n.children().iter().rev());
            }
        }
        let at = |id| order.iter().position(|&o| o == id).unwrap();
        assert!(
            at(above) < at(here) && at(here) < at(below),
            "out of document order"
        );
    }

    /// An edit that changes the height of a block above the view, with
    /// the caret on the same line (so the caret sync does not move the
    /// preview), leaves what the view shows where it was: the new model's
    /// blocks are matched to the old ones and the first block in view is
    /// kept in place while the edited block is measured (#387).
    #[test]
    fn edit_above_the_view_keeps_the_view_in_place() {
        let text = uneven_markdown();
        for measured in [true, false] {
            let mut shell = shell_with(&text);
            // The caret in the first section's paragraph.
            shell.editor_mut().go_to(2, 0);
            let ctx = egui::Context::default();
            ctx.enable_accesskit();
            let mut time = 0.0;
            let id = shell.ws.active().id;
            until_current(&mut shell, &ctx, &mut time);
            let wheel = vec![
                Event::PointerMoved(egui::pos2(400.0, 200.0)),
                Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: egui::vec2(0.0, -6000.0),
                    phase: egui::TouchPhase::Move,
                    modifiers: Modifiers::NONE,
                    source: egui::MouseWheelSource::Wheel,
                },
            ];
            preview_frame(&mut shell, &ctx, &mut time, wheel);
            // Frames until the wheel's smooth scroll has ended.
            let mut update = preview_frame(&mut shell, &ctx, &mut time, Vec::new());
            let mut last = content_top(&ctx, id);
            for _ in 0..20 {
                update = preview_frame(&mut shell, &ctx, &mut time, Vec::new());
                let now = content_top(&ctx, id);
                if now == last {
                    break;
                }
                last = now;
            }
            while measured && !shell.md_layout[&(id, 0)].measured() {
                update = preview_frame(&mut shell, &ctx, &mut time, Vec::new());
            }
            assert_eq!(shell.md_layout[&(id, 0)].measured(), measured);
            // The last heading drawn, and where.
            let k = (0..300)
                .rev()
                .find(|&k| heading_y(&update, k).is_some())
                .expect("a heading in view");
            assert!(k > 5, "not scrolled: heading {k}");
            let y = heading_y(&update, k).unwrap();
            let before = shell.md_layout[&(id, 0)].height(1);

            // Words typed into the first paragraph: it wraps to more lines.
            let at = shell.editor().document().rope().line_to_char(2);
            shell
                .editor_mut()
                .replace_range(at..at, &"more ".repeat(400));
            update = until_current(&mut shell, &ctx, &mut time);
            assert_eq!(heading_y(&update, k), Some(y), "moved by the new model");
            for _ in 0..400 {
                if shell.md_layout[&(id, 0)].measured() {
                    break;
                }
                update = preview_frame(&mut shell, &ctx, &mut time, Vec::new());
                assert_eq!(heading_y(&update, k), Some(y), "moved while measuring");
            }
            for _ in 0..5 {
                update = preview_frame(&mut shell, &ctx, &mut time, Vec::new());
            }
            assert_eq!(heading_y(&update, k), Some(y), "moved once measured");
            let after = shell.md_layout[&(id, 0)].height(1);
            if measured {
                assert!(
                    after.unwrap() > before.unwrap() + 20.0,
                    "{after:?} after {before:?}"
                );
            }
        }
    }

    /// Typing at the end of a paragraph that straddles the top of the view
    /// (its first lines above it) leaves the text below it where it was:
    /// the paragraph grows upwards (#387). On main the next heading moved
    /// down by the paragraph's growth.
    #[test]
    fn edit_in_a_paragraph_across_the_top_keeps_the_view_in_place() {
        let text = uneven_markdown();
        let mut shell = shell_with(&text);
        // Section 2's paragraph (about a hundred words, no code block after
        // it): the caret sync puts it at the top of the view.
        let para = heading_line(&text, 2) + 2;
        shell.editor_mut().go_to(para, 0);
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut time = 0.0;
        let id = shell.ws.active().id;
        until_current(&mut shell, &ctx, &mut time);
        while !shell.md_layout[&(id, 0)].measured() {
            preview_frame(&mut shell, &ctx, &mut time, Vec::new());
        }
        let synced = content_top(&ctx, id);
        // Down by 60 pt: the paragraph's first lines are above the view.
        let wheel = vec![
            Event::PointerMoved(egui::pos2(400.0, 200.0)),
            Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: egui::vec2(0.0, -60.0),
                phase: egui::TouchPhase::Move,
                modifiers: Modifiers::NONE,
                source: egui::MouseWheelSource::Wheel,
            },
        ];
        preview_frame(&mut shell, &ctx, &mut time, wheel);
        let mut update = preview_frame(&mut shell, &ctx, &mut time, Vec::new());
        for _ in 0..20 {
            update = preview_frame(&mut shell, &ctx, &mut time, Vec::new());
        }
        let down = synced - content_top(&ctx, id);
        assert!((59.0..=61.0).contains(&down), "scrolled {down} pt");
        assert!(heading_y(&update, 2).is_none(), "heading 2 still in view");
        let y = heading_y(&update, 3).expect("heading 3 in view");

        // Typed at the end of the paragraph, on the caret's line.
        let end = shell.editor().document().rope().line_to_char(para + 1) - 1;
        shell
            .editor_mut()
            .replace_range(end..end, &" more".repeat(150));
        update = until_current(&mut shell, &ctx, &mut time);
        assert_eq!(heading_y(&update, 3), Some(y), "moved by the new model");
        for _ in 0..10 {
            update = preview_frame(&mut shell, &ctx, &mut time, Vec::new());
            assert_eq!(heading_y(&update, 3), Some(y), "moved once measured");
        }
    }

    /// The caret sync (as after an outline jump) and heading links put
    /// their block at the top of the view although the preview lays out
    /// only the blocks in view and the blocks above it were never drawn
    /// (#387); once measured, a frame lays out only a screenful.
    #[test]
    fn preview_scrolls_to_far_blocks_laying_out_only_the_view() {
        let mut shell = Shell::new(
            Workspace::new(None),
            Localizer::new(&["en-US"]).unwrap(),
            Vec::new(),
            0,
            None,
            Settings::default(),
            None,
        );
        let text = uneven_markdown();
        shell.editor_mut().replace_range(0..0, &text);
        let line = |k: usize| {
            let want = format!("## Heading {k}");
            text.lines().position(|l| l == want).unwrap()
        };
        // As an outline jump does: the caret to the heading's line, here
        // before the preview was ever drawn.
        shell.editor_mut().go_to(line(200), 0);
        let settle = |shell: &mut Shell, ctx: &egui::Context, time: &mut f64| {
            let mut update = until_current(shell, ctx, time);
            for _ in 0..20 {
                update = preview_frame(shell, ctx, time, Vec::new());
            }
            update
        };
        // Where the top of the view is: the first heading in a preview
        // that has not scrolled.
        let top = {
            let mut fresh = Shell::new(
                Workspace::new(None),
                Localizer::new(&["en-US"]).unwrap(),
                Vec::new(),
                0,
                None,
                Settings::default(),
                None,
            );
            fresh.editor_mut().replace_range(0..0, &text);
            fresh.editor_mut().set_selection(0, 0);
            let ctx = egui::Context::default();
            ctx.enable_accesskit();
            heading_y(&settle(&mut fresh, &ctx, &mut 0.0), 0).unwrap()
        };
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut time = 0.0;
        let id = shell.ws.active().id;
        let update = settle(&mut shell, &ctx, &mut time);
        assert_heading_on_top(&update, 200, top);
        assert_text_in_document_order(&update, 200);

        // Every block gets measured a few at a time; then a frame lays
        // out only the blocks in view.
        let blocks = shell.md_cache[&id].1.len();
        assert!(blocks > 500, "{blocks} blocks");
        let few = (0..2000).any(|_| {
            preview_frame(&mut shell, &ctx, &mut time, Vec::new());
            shell.md_layout[&(id, 0)].laid_out < 20
        });
        assert!(
            few,
            "{} blocks laid out",
            shell.md_layout[&(id, 0)].laid_out
        );
        assert_heading_on_top(&settle(&mut shell, &ctx, &mut time), 200, top);

        shell.editor_mut().go_to(line(50), 0);
        assert_heading_on_top(&settle(&mut shell, &ctx, &mut time), 50, top);
        shell.md_anchor.insert(id, "heading-250".to_owned());
        assert_heading_on_top(&settle(&mut shell, &ctx, &mut time), 250, top);
    }

    /// A large document's first preview is parsed off the UI thread
    /// (#387): the frames until it is in draw the empty pane, then the
    /// worker's model is shown.
    #[test]
    fn large_document_first_preview_is_parsed_in_the_background() {
        let mut shell = shell_with(&uneven_markdown());
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut time = 0.0;
        let id = shell.ws.active().id;
        // The opening frame waits; the next hands the text to the worker.
        preview_frame(&mut shell, &ctx, &mut time, Vec::new());
        preview_frame(&mut shell, &ctx, &mut time, Vec::new());
        assert!(shell.md_parser.is_some(), "no worker");
        assert!(
            shell.md_requested.contains_key(&(id, false)),
            "not handed over"
        );
        let update = until_current(&mut shell, &ctx, &mut time);
        assert!(heading_y(&update, 0).is_some(), "the preview is not drawn");
        // A small document is still parsed in place, at once.
        let mut small = shell_with("# One\n\ntext\n");
        preview_frame(&mut small, &ctx, &mut time, Vec::new());
        preview_frame(&mut small, &ctx, &mut time, Vec::new());
        assert!(small.md_parser.is_none());
        let (model, text) = model_and_text(&small);
        assert_eq!(model, text);
    }

    /// A jump (outline, caret sync, Find) to a far heading before the
    /// blocks above it are measured lays out about a view of blocks, not
    /// every block above it, puts the heading at the top of the view and
    /// keeps it exactly there while the blocks above are measured (#387).
    #[test]
    fn far_jump_before_measuring_stays_in_place() {
        let text = uneven_markdown();
        let mut shell = shell_with(&text);
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut time = 0.0;
        let id = shell.ws.active().id;
        let update = until_current(&mut shell, &ctx, &mut time);
        let top = heading_y(&update, 0).expect("heading 0 at the top");
        assert!(!shell.md_layout[&(id, 0)].measured(), "measured too soon");
        let jump = |shell: &mut Shell, time: &mut f64, k: usize| {
            shell.editor_mut().go_to(heading_line(&text, k), 0);
            preview_frame(shell, &ctx, time, Vec::new());
            let laid = shell.md_layout[&(id, 0)].laid_out;
            assert!(laid < 100, "{laid} blocks laid out for the jump");
            let update = preview_frame(shell, &ctx, time, Vec::new());
            assert_heading_on_top(&update, k, top);
            heading_y(&update, k).unwrap()
        };
        let y = jump(&mut shell, &mut time, 250);
        let mut frames = 0;
        while !shell.md_layout[&(id, 0)].measured() {
            let update = preview_frame(&mut shell, &ctx, &mut time, Vec::new());
            assert_eq!(heading_y(&update, 250), Some(y), "moved while measuring");
            frames += 1;
        }
        assert!(frames > 1, "measured in one go");
        // And back up, once everything is measured.
        jump(&mut shell, &mut time, 20);

        // Find moves the caret to its match: the preview follows.
        let mut shell = shell_with(&text);
        until_current(&mut shell, &ctx, &mut time);
        shell.find.open(false, Some("Heading 180".to_owned()));
        let start = std::time::Instant::now();
        while shell.editor().selections().primary().range().is_empty() {
            assert!(start.elapsed() < std::time::Duration::from_secs(20));
            shell.find_step(true);
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        preview_frame(&mut shell, &ctx, &mut time, Vec::new());
        let update = preview_frame(&mut shell, &ctx, &mut time, Vec::new());
        assert_heading_on_top(&update, 180, top);
    }

    /// A jump near the end before the blocks are measured, where the
    /// estimates put the content's end further down than it is, never
    /// leaves the view past the end: egui would spring back from there
    /// for seconds, a frame each (#387).
    #[test]
    fn far_jump_near_the_end_never_scrolls_past_it() {
        let text = uneven_markdown();
        let mut shell = shell_with(&text);
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut time = 0.0;
        let id = shell.ws.active().id;
        until_current(&mut shell, &ctx, &mut time);
        shell.editor_mut().go_to(heading_line(&text, 299), 0);
        let mut frames = 0;
        loop {
            let (update, again) =
                preview_frame_sized(&mut shell, &ctx, &mut time, Vec::new(), 800.0);
            frames += 1;
            assert!(frames < 2000, "never settled");
            // The last text never ends above the bottom of the view.
            if frames > 2 {
                let low = lowest_text(&update);
                assert!(low > 350.0, "past the end: the text ends at {low}");
            }
            if !again {
                break;
            }
        }
        assert!(shell.md_layout[&(id, 0)].measured());
    }

    /// Keyboard focus given to the preview of a large document before its
    /// first parse is in (a preview-only tab) stays on it while the
    /// worker parses, and the empty pane is already the named document
    /// region (#387).
    #[test]
    fn preview_keeps_focus_while_the_first_parse_runs() {
        let mut shell = shell_with(&uneven_markdown());
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut time = 0.0;
        let id = shell.ws.active().id;
        let region = preview_focus_id(id, 0);
        ctx.memory_mut(|m| m.request_focus(region));
        let mut frames = 0;
        loop {
            let update = preview_frame(&mut shell, &ctx, &mut time, Vec::new());
            assert_eq!(ctx.memory(|m| m.focused()), Some(region), "focus lost");
            let named = update.nodes.iter().any(|(_, n)| {
                n.role() == egui::accesskit::Role::Document
                    && n.label().is_some_and(|l| l.contains("Markdown Preview"))
            });
            assert!(named, "no document region");
            if shell.md_cache.contains_key(&id) {
                break;
            }
            frames += 1;
            assert!(frames < 10_000, "the preview never came");
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        assert!(frames >= 2, "not parsed in the background");
    }

    /// Once every block is measured the preview stops asking for frames:
    /// after a jump and after a width change, at 1 and 2 pixels per point.
    /// A correction of half a pixel must not flip the view by a pixel back
    /// and forth forever (#387).
    #[test]
    fn preview_goes_idle_after_jumps_and_width_changes() {
        let text = uneven_markdown();
        for ppp in [1.0, 2.0] {
            let mut shell = shell_with(&text);
            let ctx = egui::Context::default();
            ctx.enable_accesskit();
            ctx.set_pixels_per_point(ppp);
            let mut time = 0.0;
            let id = shell.ws.active().id;
            until_current(&mut shell, &ctx, &mut time);
            // Frames at `width` until egui stops asking for one, which
            // must be soon once every block is measured.
            let idle = |shell: &mut Shell, time: &mut f64, width: f32, what: &str| {
                // The first frame sees the new caret line or width.
                preview_frame_sized(shell, &ctx, time, Vec::new(), width);
                // Frames that ask for another with every block measured,
                // in a row. (Fonts installed by a test running beside this
                // one measure every block again: that is not a loop.)
                let mut busy = 0;
                for frame in 0.. {
                    assert!(frame < 10_000, "{what}: never idle");
                    let measured = shell.md_layout[&(id, 0)].measured();
                    let (_, again) = preview_frame_sized(shell, &ctx, time, Vec::new(), width);
                    if !again {
                        break;
                    }
                    busy = if measured { busy + 1 } else { 0 };
                    assert!(
                        busy < 10,
                        "{what} at {ppp} px/pt: still repainting: {:?}",
                        ctx.repaint_causes()
                    );
                }
            };
            for k in [250, 120, 299] {
                shell.editor_mut().go_to(heading_line(&text, k), 0);
                idle(&mut shell, &mut time, 800.0, "jump");
            }
            for width in [700.0, 640.0, 800.0] {
                idle(&mut shell, &mut time, width, "width change");
                shell.editor_mut().go_to(heading_line(&text, 180), 0);
                idle(&mut shell, &mut time, width, "jump after a width change");
            }
        }
    }

    /// Page Down in the preview while blocks above the view are still
    /// being measured moves the view a page: keeping the view in place
    /// does not undo the key (#387).
    #[test]
    fn page_down_while_measuring_moves_a_page() {
        let mut shell = shell_with(&uneven_markdown());
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut time = 0.0;
        let id = shell.ws.active().id;
        until_current(&mut shell, &ctx, &mut time);
        ctx.memory_mut(|m| m.request_focus(preview_focus_id(id, 0)));
        // Somewhere below the blocks measured so far.
        shell
            .editor_mut()
            .go_to(heading_line(&uneven_markdown(), 200), 0);
        preview_frame(&mut shell, &ctx, &mut time, Vec::new());
        preview_frame(&mut shell, &ctx, &mut time, Vec::new());
        for _ in 0..3 {
            assert!(!shell.md_layout[&(id, 0)].measured(), "measured too soon");
            let before = preview_frame(&mut shell, &ctx, &mut time, Vec::new());
            preview_frame(
                &mut shell,
                &ctx,
                &mut time,
                vec![key(Key::PageDown, Modifiers::NONE)],
            );
            preview_frame(&mut shell, &ctx, &mut time, Vec::new());
            let after = preview_frame(&mut shell, &ctx, &mut time, Vec::new());
            // The last line of text that started in view before the key
            // moved up by about a page.
            let tops = |u: &egui::accesskit::TreeUpdate| -> Vec<(egui::accesskit::NodeId, f64)> {
                u.nodes
                    .iter()
                    .filter(|(_, n)| n.role() == egui::accesskit::Role::Label)
                    .filter_map(|(id, n)| n.bounds().map(|b| (*id, b.y0)))
                    .collect()
            };
            let (node, y) = tops(&before)
                .into_iter()
                .filter(|(_, y)| *y < 400.0)
                .max_by(|a, b| a.1.total_cmp(&b.1))
                .unwrap();
            let now = tops(&after)
                .into_iter()
                .find(|(id, _)| *id == node)
                .map(|(_, y)| y)
                .expect("the text is still drawn");
            assert!(y - now > 200.0, "moved {}", y - now);
        }
    }

    /// The preview's text out of view is screen reader nodes only, not
    /// egui widgets (a widget each was most of the cost of a frame with
    /// accessibility on, #474): still in document order, and a screen
    /// reader moving to one still scrolls the preview to it.
    #[test]
    fn far_preview_text_is_nodes_not_widgets_and_scrolls_into_view() {
        use egui::accesskit::{Action, ActionRequest, Role, TreeId};
        let mut shell = shell_with(&uneven_markdown());
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut time = 0.0;
        // The first model comes from the worker (#387).
        until_current(&mut shell, &ctx, &mut time);
        let mut settle = |shell: &mut Shell, events: Vec<Event>| {
            let mut update = preview_frame(shell, &ctx, &mut time, events);
            for _ in 0..20 {
                update = preview_frame(shell, &ctx, &mut time, Vec::new());
            }
            update
        };
        let mut update = settle(&mut shell, Vec::new());
        // Every block measured, so the scroll lands where the heading is
        // and not where it was estimated (a few blocks a frame under load).
        let tab = shell.ws.active().id;
        let start = std::time::Instant::now();
        while !shell.md_layout[&(tab, 0)].measured() {
            assert!(start.elapsed() < std::time::Duration::from_secs(20));
            update = settle(&mut shell, Vec::new());
        }
        assert!(heading_y(&update, 250).is_none(), "Heading 250 in view");
        let (node, _) = update
            .nodes
            .iter()
            .find(|(_, n)| n.role() == Role::Heading && n.label() == Some("Heading 250"))
            .expect("no node for Heading 250");
        // Gathered in a container that screen readers do not show.
        let parent = update
            .nodes
            .iter()
            .find(|(_, n)| n.children().contains(node))
            .map(|(_, n)| n.role());
        assert_eq!(parent, Some(Role::GenericContainer));
        // Platform adapters offer "scroll to visible" for it.
        let heading = update.nodes.iter().find(|(id, _)| id == node).unwrap();
        assert!(heading.1.supports_action(Action::ScrollIntoView));

        let request = Event::AccessKitActionRequest(ActionRequest {
            action: Action::ScrollIntoView,
            target_tree: TreeId::ROOT,
            target_node: *node,
            data: None,
        });
        let update = settle(&mut shell, vec![request]);
        assert!(
            heading_y(&update, 250).is_some(),
            "Heading 250 not scrolled into view"
        );
    }

    /// The row area is a named keyboard stop for screen readers.
    #[test]
    fn log_rows_are_a_named_focus_stop() {
        let mut h = Harness::log();
        h.focus_rows();
        let update = h.settle();
        let node = update
            .nodes
            .iter()
            .find(|(id, _)| *id == log_rows_id().accesskit_id())
            .map(|(_, n)| n)
            .expect("row area node");
        assert_eq!(node.role(), egui::accesskit::Role::Log);
        assert_eq!(node.label(), Some("Log lines"));
        assert_eq!(update.focus, log_rows_id().accesskit_id());
    }

    #[test]
    fn a_log_is_a_read_only_tab_of_its_own() {
        let mut h = Harness::log();
        // The untouched untitled tab gave way.
        assert_eq!(h.shell.ws.len(), 1);
        assert!(h.shell.ws.active().viewer);
        assert_eq!(h.shell.display_name(), "app.log");
        assert_eq!(h.tab_labels(), ["app.log, log viewer, read-only"]);
        // Opening it again switches to it.
        let path = h.shell.active_log().unwrap().path.clone();
        let ctx = h.ctx.clone();
        h.shell.ws.new_tab();
        h.shell.open_log(&path, &ctx);
        assert_eq!(h.shell.ws.len(), 2);
        assert_eq!(h.shell.ws.active_index(), 0);
        // Document commands are off; the window's and Find stay.
        for a in [
            MenuAction::Undo,
            MenuAction::Paste,
            MenuAction::PinTab,
            MenuAction::Save,
        ] {
            assert!(!h.shell.enabled(a), "{a:?}");
        }
        for a in [MenuAction::CloseTab, MenuAction::Find, MenuAction::CopyPath] {
            assert!(h.shell.enabled(a), "{a:?}");
        }
        h.shell.dispatch(MenuAction::Find, &ctx);
        h.frame(Vec::new());
        assert_eq!(h.ctx.memory(|m| m.focused()), Some(log_filter_id()));
    }

    #[test]
    fn a_comparison_is_a_tab_after_its_left_side() {
        let mut h = Harness::log();
        let ctx = h.ctx.clone();
        // Two documents after the log: a, b (empty, nothing to save).
        h.shell.ws.new_tab();
        h.shell.ws.new_tab();
        let a = h.shell.ws.tabs()[1].id;
        h.shell.ws.activate(1);
        // Two other documents would ask which; the log is not one.
        h.shell.dispatch(MenuAction::CompareTabs, &ctx);
        assert_eq!(h.shell.ws.active_index(), 2, "right after its left side");
        assert!(h.shell.ws.active().viewer);
        assert_eq!(h.shell.display_name(), "Untitled ↔ Untitled");
        let labels = h.tab_labels();
        assert!(
            labels
                .iter()
                .any(|l| l == "Untitled compared with Untitled"),
            "{labels:?}"
        );
        assert!(!h.shell.enabled(MenuAction::Find));
        // Again: back to the same tab, wherever it is.
        h.shell.ws.activate(1);
        h.shell.dispatch(MenuAction::CompareTabs, &ctx);
        assert_eq!(h.shell.ws.active_index(), 2);
        assert_eq!(h.shell.ws.len(), 4);
        // Closing a side closes its comparison.
        h.shell.request_close_tab(a, &ctx);
        assert_eq!(h.shell.ws.len(), 2);
        assert!(h.shell.compares.is_empty());
    }
}

#[cfg(test)]
mod dialog_tests {
    use super::*;
    use egui::{Event, Key, Modifiers};

    struct Harness {
        shell: Shell,
        ctx: egui::Context,
        time: f64,
    }

    impl Harness {
        fn new(dialog: Dialog) -> Self {
            let mut shell = Shell::new(
                Workspace::new(None),
                Localizer::new(&["en-US"]).unwrap(),
                Vec::new(),
                0,
                None,
                Settings::default(),
                None,
            );
            shell.dialog = Some(dialog);
            // Cancelling clears this; the confirmed action keeps it.
            shell.quit_recorded = true;
            let ctx = egui::Context::default();
            ctx.enable_accesskit();
            Self {
                shell,
                ctx,
                time: 0.0,
            }
        }

        fn frame(&mut self, events: Vec<Event>) -> egui::accesskit::TreeUpdate {
            self.time += 0.05;
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(800.0, 400.0),
                )),
                time: Some(self.time),
                events,
                ..Default::default()
            };
            let shell = &mut self.shell;
            let mut out = self.ctx.run_ui(input, |ui| {
                let ctx = ui.ctx().clone();
                shell.dialogs(&ctx);
            });
            out.textures_delta.clear();
            out.platform_output.accesskit_update.unwrap()
        }

        fn press(&mut self, key: Key) {
            self.frame(vec![Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            }]);
        }

        fn cancelled(&self) -> bool {
            self.shell.dialog.is_none() && !self.shell.quit_recorded
        }
    }

    /// The default button has focus when the dialog opens, and the dialog
    /// is announced by its title (#186).
    #[test]
    fn opens_with_the_default_button_focused() {
        let mut h = Harness::new(Dialog::ConfirmRevert);
        h.frame(Vec::new());
        let update = h.frame(Vec::new());
        let label = |id| {
            update
                .nodes
                .iter()
                .find(|(n, _)| *n == id)
                .and_then(|(_, n)| n.label().map(str::to_owned))
        };
        // Revert discards edits: Cancel is the default, not Revert.
        assert_eq!(label(update.focus).as_deref(), Some("Cancel"));
        assert!(update.nodes.iter().any(|(_, n)| {
            n.role() == egui::accesskit::Role::Dialog
                && n.label().is_some_and(|l| l.starts_with("Discard changes"))
        }));
    }

    #[test]
    fn escape_cancels() {
        let mut h = Harness::new(Dialog::ConfirmPurge);
        h.frame(Vec::new());
        h.press(Key::Escape);
        assert!(h.cancelled());
    }

    #[test]
    fn return_never_confirms_a_destructive_dialog() {
        for d in [
            Dialog::ConfirmRevert,
            Dialog::ConfirmPurge,
            Dialog::ConfirmReplaceFiles(3, 2),
            Dialog::OpenLink("https://example.invalid/".into()),
        ] {
            let mut h = Harness::new(d);
            h.frame(Vec::new());
            h.frame(Vec::new());
            h.press(Key::Enter);
            assert!(h.cancelled());
        }
    }

    #[test]
    fn clicking_outside_keeps_the_dialog() {
        let mut h = Harness::new(Dialog::ConfirmRevert);
        h.frame(Vec::new());
        let at = egui::pos2(5.0, 5.0);
        h.frame(vec![Event::PointerMoved(at)]);
        for pressed in [true, false] {
            h.frame(vec![Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            }]);
        }
        h.frame(Vec::new());
        assert!(h.shell.dialog.is_some());
    }
}

/// The file name of `path`, for titles.
fn file_label(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

#[cfg(test)]
mod csv_toolbar_tests {
    use super::*;

    /// The delimiter is a drop-down named "Delimiter" whose value is the
    /// current choice (#195).
    #[test]
    fn delimiter_is_a_named_drop_down() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("t.csv");
        std::fs::write(&path, "a;b\n1;2\n").unwrap();
        let mut shell = Shell::new(
            Workspace::new(None),
            Localizer::new(&["en-US"]).unwrap(),
            Vec::new(),
            0,
            None,
            Settings::default(),
            None,
        );
        shell.open(&path);
        let id = shell.ws.active().id;
        shell.structured.insert(id);
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut found = None;
        for n in 0..3 {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(800.0, 400.0),
                )),
                time: Some(n as f64 * 0.05),
                ..Default::default()
            };
            let mut out = ctx.run_ui(input, |ui| {
                egui::CentralPanel::default().show(ui, |ui| shell.structured_area(ui, id));
            });
            out.textures_delta.clear();
            let update = out.platform_output.accesskit_update.unwrap();
            if let Some((_, node)) = update
                .nodes
                .into_iter()
                .find(|(_, node)| node.label() == Some("Delimiter"))
            {
                found = Some(node);
            }
        }
        let node = found.expect("a node named Delimiter");
        assert_eq!(node.value(), Some("Semicolon"));
    }
}

#[cfg(test)]
mod floating_tests {
    use super::*;

    fn shell() -> Shell {
        Shell::new(
            Workspace::new(None),
            Localizer::new(&["en-US"]).unwrap(),
            Vec::new(),
            0,
            None,
            Settings::default(),
            None,
        )
    }

    fn esc() -> egui::Event {
        egui::Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }
    }

    /// Draw the floating windows for one frame.
    fn frame(ctx: &egui::Context, shell: &mut Shell, events: Vec<egui::Event>) {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1000.0, 800.0),
            )),
            events,
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| {
            let ctx = ui.ctx().clone();
            shell.floating_last = shell.floating_now.take();
            shell.one_floating_window();
            shell.settings_window(&ctx);
            shell.about_window(&ctx);
            shell.encoding_window(&ctx);
        });
        out.textures_delta.clear();
    }

    /// Escape closes Settings, About and the encoding chooser (as Cancel),
    /// each with the focus in it or nowhere (#192).
    #[test]
    fn escape_closes_each_window() {
        let ctx = egui::Context::default();
        let mut s = shell();
        s.settings_open = true;
        frame(&ctx, &mut s, Vec::new());
        frame(&ctx, &mut s, vec![esc()]);
        assert!(!s.settings_open, "Settings");
        s.about_open = true;
        frame(&ctx, &mut s, Vec::new());
        frame(&ctx, &mut s, vec![esc()]);
        assert!(!s.about_open, "About");
        s.encoding_pick = Some(EncodingPick::Save {
            selected: 0,
            error: None,
        });
        frame(&ctx, &mut s, Vec::new());
        frame(&ctx, &mut s, vec![esc()]);
        assert!(s.encoding_pick.is_none(), "encoding chooser");
    }

    /// Close Tab with the focus in a window closes the window, not the tab;
    /// opening a second window closes the first.
    #[test]
    fn close_tab_closes_the_focused_window_and_one_is_open() {
        let ctx = egui::Context::default();
        let mut s = shell();
        s.settings_open = true;
        s.settings_focus = true;
        frame(&ctx, &mut s, Vec::new());
        frame(&ctx, &mut s, Vec::new());
        assert_eq!(s.floating_now, Some(Floating::Settings));
        let tabs = s.ws.len();
        s.dispatch(MenuAction::CloseTab, &ctx);
        assert!(!s.settings_open);
        assert_eq!(s.ws.len(), tabs);
        s.settings_open = true;
        frame(&ctx, &mut s, Vec::new());
        s.about_open = true;
        frame(&ctx, &mut s, Vec::new());
        assert!(s.about_open && !s.settings_open, "the newest one stays");
    }

    /// Compare with… is a quick-pick of the other tabs when there are two
    /// or more (#192).
    #[test]
    fn compare_with_is_a_quick_pick() {
        let ctx = egui::Context::default();
        let mut s = shell();
        s.ws.new_tab();
        s.ws.new_tab();
        s.dispatch(MenuAction::CompareTabs, &ctx);
        assert!(s.palette.open);
        assert_eq!(s.palette.mode, crate::palette::Mode::CompareWith);
    }
}

/// The width of the Settings Preset row on one line (#445): the label
/// and a radio button per preset, with the spacing between them.
fn preset_row_width<P>(ui: &egui::Ui, label: &str, presets: &[(P, String)]) -> f32 {
    let text = |t: &str| {
        egui::WidgetText::from(t)
            .into_galley(
                ui,
                Some(egui::TextWrapMode::Extend),
                f32::INFINITY,
                egui::TextStyle::Body,
            )
            .size()
            .x
    };
    let sp = ui.spacing();
    let radios: f32 = presets
        .iter()
        .map(|(_, name)| sp.icon_width + sp.icon_spacing + text(name))
        .sum();
    text(label) + radios + sp.item_spacing.x * presets.len() as f32
}

/// The whole name of a drop-down as its tooltip when a narrow main
/// window cuts it short with "…" (#445).
fn cut_hint(ui: &egui::Ui, r: egui::Response, text: &str) -> egui::Response {
    let sp = ui.spacing();
    let full = egui::WidgetText::from(text)
        .into_galley(
            ui,
            Some(egui::TextWrapMode::Extend),
            f32::INFINITY,
            egui::TextStyle::Button,
        )
        .size()
        .x
        + sp.icon_spacing
        + sp.icon_width
        + 2.0 * sp.button_padding.x;
    if r.rect.width() + 1.0 < full {
        r.on_hover_text(text)
    } else {
        r
    }
}

/// The width of a Settings page when the main window leaves room for it.
const SETTINGS_PAGE: f32 = 440.0;

/// The width of the Settings section list (#361): the widest name plus
/// the 8 px padding on both sides, between 140 and 200 px.
fn settings_list_width(ctx: &egui::Context, names: impl Iterator<Item = String>) -> f32 {
    let font = egui::TextStyle::Button.resolve(&ctx.global_style());
    let widest = names
        .map(|n| {
            ctx.fonts_mut(|f| f.layout_no_wrap(n, font.clone(), egui::Color32::PLACEHOLDER))
                .size()
                .x
        })
        .fold(0.0, f32::max);
    (widest + 2.0 * 8.0).clamp(140.0, 200.0)
}

/// The separator between the Settings section list and the page: its
/// 6 px and the item spacing on both sides of it.
fn settings_separator(style: &egui::Style) -> f32 {
    style.spacing.item_spacing.x * 2.0 + 6.0
}

/// A shortcut table row: the command, its name and its formatted keys.
type ShortcutRow = (MenuAction, String, String);

/// The x gap between the shortcut table's columns, half of it in a
/// narrow page (#450).
const SHORTCUT_COL_GAP: f32 = 16.0;

/// The shortcut table's column widths, shared by every menu group (#363).
#[derive(Debug, Clone, Copy)]
struct ShortcutColumns {
    name: f32,
    keys: f32,
    actions: f32,
    /// Reset goes under Change instead of beside it: a narrow page has
    /// no room for both side by side (#450).
    stacked: bool,
    /// The gap between the columns.
    gap: f32,
    /// The Change and Reset buttons' widths side by side.
    change: f32,
    reset: f32,
}

impl ShortcutColumns {
    /// The table's width: its columns and the gaps between them.
    fn width(&self) -> f32 {
        self.name + self.keys + self.actions + 2.0 * self.gap
    }
}

/// Measure the shortcut table from the rows shown, each a command name
/// and its keys: the keys column fits the widest shortcut (at least
/// 64 px), the actions column fits Change and Reset (Reset always
/// reserved), and the command name takes the rest, so the table fills
/// the page at any width (#363, #445).
///
/// In a narrow page (#450): where Change and Reset side by side would
/// leave the name less than 8 em of body text or half the longest name
/// (more than two lines), Reset goes under Change, the column fits the
/// wider of the two and the gaps halve. The name is never narrower than
/// its widest word, so no word breaks; when that leaves too little room,
/// the keys column gives way and long shortcuts wrap after "+" instead.
/// Only the smallest main window still scrolls sideways (64 px names).
/// The actions column takes the part of a pixel the name's whole-pixel
/// width leaves, so Change ends right at the edge.
fn shortcut_columns<'a>(
    ui: &egui::Ui,
    rows: impl Iterator<Item = (&'a str, &'a str)>,
    change: &str,
    reset: &str,
) -> ShortcutColumns {
    let galley = |t: egui::WidgetText, style: egui::TextStyle| {
        t.into_galley(ui, Some(egui::TextWrapMode::Extend), f32::INFINITY, style)
    };
    let width = |t: egui::WidgetText, style: egui::TextStyle| galley(t, style).size().x;
    // The widest piece between break points: spaces, and after `after`.
    let widest_piece = |g: &egui::Galley, after: &[char]| {
        let mut widest = 0.0_f32;
        let mut start = 0.0;
        for row in &g.rows {
            for gl in &row.glyphs {
                if gl.chr.is_whitespace() {
                    start = gl.max_x();
                } else {
                    widest = widest.max(gl.max_x() - start);
                    if after.contains(&gl.chr) {
                        start = gl.max_x();
                    }
                }
            }
        }
        widest
    };
    let (mut keys, mut key_piece, mut longest, mut word) = (64.0_f32, 0.0_f32, 0.0_f32, 0.0_f32);
    for (name, k) in rows {
        let g = galley(name.into(), egui::TextStyle::Body);
        longest = longest.max(g.size().x);
        word = word.max(widest_piece(&g, &['-']));
        if !k.is_empty() {
            let g = galley(
                egui::RichText::new(k).monospace().into(),
                egui::TextStyle::Monospace,
            );
            keys = keys.max(g.size().x);
            key_piece = key_piece.max(widest_piece(&g, &['+']));
        }
    }
    let keys = keys.ceil();
    let pad = 2.0 * ui.spacing().button_padding.x;
    let button = |t: &str| width(t.into(), egui::TextStyle::Button) + pad;
    let (change, reset) = (button(change), button(reset));
    let room = |gap: f32| ui.available_width() - 2.0 * gap;
    let side_by_side = (change + ui.spacing().item_spacing.x + reset).ceil();
    let em = egui::TextStyle::Body.resolve(ui.style()).size;
    let word = word.ceil();
    let want = (8.0 * em).max(longest / 2.0).max(word);
    let stacked = room(SHORTCUT_COL_GAP) - keys - side_by_side < want;
    let (actions, gap) = if stacked {
        (change.max(reset).ceil(), SHORTCUT_COL_GAP / 2.0)
    } else {
        (side_by_side, SHORTCUT_COL_GAP)
    };
    let room = room(gap);
    // The keys give way to the name's widest word, down to their own
    // widest piece between "+"s.
    let keys = keys.min((room - actions - word).max(key_piece.ceil()));
    let name = (room - keys - actions).floor().max(64.0);
    let actions = actions.max(room - keys - name);
    ShortcutColumns {
        name,
        keys,
        actions,
        stacked,
        gap,
        change,
        reset,
    }
}

/// A shortcut row's Change button and, for a customised shortcut, its
/// Reset button, in the actions column; returns which was clicked. The
/// Reset slot is always kept, so customising a shortcut does not move
/// the columns (#363). Change ends at the content edge with Reset to its
/// left, or under it at the column's width in a narrow page (#450). Tab
/// follows the order on screen. `change` and `reset` are each a button's
/// text and accessible name.
fn shortcut_buttons(
    ui: &mut egui::Ui,
    cols: &ShortcutColumns,
    change: (&str, String),
    reset: Option<(&str, String)>,
) -> (bool, bool) {
    const H: f32 = 24.0;
    let sp = ui.spacing().item_spacing;
    let tall = cols.stacked && reset.is_some();
    let h = if tall { 2.0 * H + sp.y } else { H };
    let (cell, _) = ui.allocate_exact_size(egui::vec2(cols.actions, h), egui::Sense::hover());
    let row = |y: f32, x0: f32, x1: f32| {
        egui::Rect::from_min_max(egui::pos2(x0, y), egui::pos2(x1, y + H))
    };
    let (change_at, reset_at) = if cols.stacked {
        let x = (cell.min.x, cell.max.x);
        (
            row(cell.min.y, x.0, x.1),
            row(cell.min.y + H + sp.y, x.0, x.1),
        )
    } else {
        let c = cell.max.x - cols.change;
        let r = c - sp.x;
        (
            row(cell.min.y, c, cell.max.x),
            row(cell.min.y, r - cols.reset, r),
        )
    };
    let button = |ui: &mut egui::Ui, at: egui::Rect, (text, name): (&str, String)| {
        let r = ui.put(at, egui::Button::new(text)).accessible_name(name);
        reveal(&r);
        r.clicked()
    };
    match reset {
        // Side by side, Reset comes first on screen and in Tab order.
        Some(reset) if !cols.stacked => {
            let reset = button(ui, reset_at, reset);
            (button(ui, change_at, change), reset)
        }
        Some(reset) => {
            let change = button(ui, change_at, change);
            (change, button(ui, reset_at, reset))
        }
        None => (button(ui, change_at, change), false),
    }
}

/// Text in a grid cell exactly `w` wide, wrapped at `w`. Drawn without a
/// child `Ui` per cell, which the shortcut table's rows would otherwise
/// pay for every frame.
fn fixed_label(ui: &mut egui::Ui, w: f32, text: impl Into<egui::WidgetText>) -> egui::Response {
    let galley =
        text.into()
            .into_galley(ui, Some(egui::TextWrapMode::Wrap), w, egui::TextStyle::Body);
    let (rect, r) = ui.allocate_exact_size(egui::vec2(w, galley.size().y), egui::Sense::hover());
    if ui.is_rect_visible(rect) {
        let color = ui.visuals().text_color();
        ui.painter().galley(rect.min, galley.clone(), color);
    }
    r.widget_info(|| {
        egui::WidgetInfo::labeled(egui::accesskit::Role::Label, ui.is_enabled(), galley.text())
    });
    r
}

/// The height of the status-bar language menu's list.
const LANG_LIST_HEIGHT: f32 = 320.0;

/// Explanation text indented by `indent` (a check box's text, or 0 under a
/// combo box), wrapped at 440 px. Laid out top-down so that every wrapped
/// line counts toward the row's height and pushes the next row down
/// (#318); a horizontal row centred the text on one line's height instead.
fn detail_text_at(ui: &mut egui::Ui, text: &str, color: egui::Color32, indent: f32) {
    // Top-down, so the row is as tall as the text: in a grid cell's
    // centred row the text kept the height of the first, narrow layout
    // pass when the column was not known yet (#390).
    ui.vertical(|ui| {
        egui::Frame::NONE
            .inner_margin(egui::Margin {
                left: indent.round() as i8,
                ..Default::default()
            })
            .show(ui, |ui| {
                // Never wider than the column it is in (#362).
                ui.set_max_width(ui.available_width().min(440.0));
                let label = egui::Label::new(egui::RichText::new(text).color(color));
                ui.add(label.wrap_mode(settings_wrap(ui)));
            });
    });
}

/// A check box in the settings grid's second column whose label wraps at
/// the column's width, 440 px at most like [`detail_text_at`], so a long
/// translation never widens Settings (#390). Only the check box wraps:
/// a combo box would wrap its selected text too.
/// The box stays on the label's first line (#438).
fn setting_check(ui: &mut egui::Ui, checked: &mut bool, text: String) -> egui::Response {
    ui.vertical(|ui| {
        ui.set_max_width(ui.available_width().min(440.0));
        ui.style_mut().wrap_mode = Some(settings_wrap(ui));
        let r = crate::barwidgets::check_box(ui, checked, text);
        reveal(&r);
        r
    })
    .inner
}

/// Scrolls a settings control into view when Tab brings the focus to it
/// (#390): egui 0.37 scrolls only for a screen reader's request.
fn reveal(r: &egui::Response) {
    if r.gained_focus() {
        r.scroll_to_me(None);
    }
}

/// A settings page (#390): it scrolls when it is longer than the window,
/// which keeps its size, and sideways only when a narrow main window
/// leaves less room than a row needs even wrapped (#445). The floating
/// scroll bar's thin handle stays visible while the page overflows, so
/// the rows below are not hidden without a cue; a page that fits shows
/// no bar. The text keeps clear of the handle, always, so nothing
/// reflows when it appears, and the last row keeps one row gap from the
/// bottom.
fn settings_page(ui: &mut egui::Ui, id: &str, add: impl FnOnce(&mut egui::Ui)) {
    ui.scope(|ui| {
        let scroll = &mut ui.spacing_mut().scroll;
        scroll.dormant_handle_opacity = scroll.active_handle_opacity;
        egui::ScrollArea::both()
            .id_salt(id)
            .content_margin(egui::Margin {
                right: SETTINGS_PAGE_MARGIN,
                bottom: 10,
                ..Default::default()
            })
            .show(ui, add);
    });
}

/// The margin between a settings page's content and its right edge,
/// where the scroll handle runs.
const SETTINGS_PAGE_MARGIN: i8 = 8;

/// Wrap, except in a new grid's sizing pass: egui 0.37 gives the last
/// column only the width of its widest cell so far there, and text
/// wrapped that narrow would make Settings tall for good (#390).
fn settings_wrap(ui: &egui::Ui) -> egui::TextWrapMode {
    if ui.is_sizing_pass() {
        egui::TextWrapMode::Truncate
    } else {
        egui::TextWrapMode::Wrap
    }
}

/// The explanation under a setting (#190), in a row of its own in the
/// settings grid's second column: muted, wrapped, indented to the check
/// box's text, and the control's accessible description.
fn setting_detail(ui: &mut egui::Ui, control: &egui::Response, text: &str) {
    let indent = ui.spacing().icon_width + ui.spacing().icon_spacing;
    setting_detail_at(ui, control, text, indent);
}

/// [`setting_detail`] with its own indent (0 under a combo box).
fn setting_detail_at(ui: &mut egui::Ui, control: &egui::Response, text: &str, indent: f32) {
    let p = theme::palette(ui.ctx());
    ui.label("");
    detail_text_at(ui, text, p.muted, indent);
    ui.end_row();
    let text = text.to_owned();
    ui.ctx()
        .accesskit_node_builder(control.id, |n| n.set_description(text));
}

#[cfg(test)]
mod settings_tests {
    use super::*;

    fn shell() -> Shell {
        Shell::new(
            Workspace::new(None),
            Localizer::new(&["en-US"]).unwrap(),
            Vec::new(),
            0,
            None,
            Settings::default(),
            None,
        )
    }

    /// Reading the themes folder again shows the edits to the theme in
    /// use without choosing it again (#394), and leaves a theme alone
    /// whose file did not change.
    #[test]
    fn reloading_themes_reapplies_an_edited_current_theme() {
        let d = tempfile::tempdir().unwrap();
        std::fs::create_dir(d.path().join("themes")).unwrap();
        let file = d.path().join("themes/ocean.theme");
        std::fs::write(&file, "name = Ocean\ncanvas = #001122\n").unwrap();
        let mut s = Shell::new(
            Workspace::new(None),
            Localizer::new(&["en-US"]).unwrap(),
            Vec::new(),
            0,
            None,
            Settings::default(),
            Some(d.path().to_path_buf()),
        );
        s.settings.color_theme = Some("user:ocean".to_owned());
        s.reload_themes();
        let key = (s.settings.theme, s.settings.color_theme.clone(), None);
        s.applied_theme = Some(key.clone());

        s.reload_themes();
        assert_eq!(s.applied_theme, Some(key.clone()), "unchanged file");

        std::fs::write(&file, "name = Ocean\ncanvas = #334455\n").unwrap();
        s.reload_themes();
        assert_eq!(s.applied_theme, None, "the edited theme is applied again");

        // A removed file falls back to the plain theme, applied again too.
        std::fs::remove_file(&file).unwrap();
        s.applied_theme = Some(key.clone());
        s.reload_themes();
        assert_eq!(s.applied_theme, None, "the fallback is applied");
    }

    fn frame(
        ctx: &egui::Context,
        shell: &mut Shell,
        system_theme: Option<egui::Theme>,
    ) -> egui::accesskit::TreeUpdate {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(900.0, 700.0),
            )),
            system_theme,
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| {
            let ctx = ui.ctx().clone();
            shell.settings_window(&ctx);
        });
        out.textures_delta.clear();
        out.platform_output.accesskit_update.unwrap()
    }

    /// Settings › Editor › "Suggest words while typing in code" (#465):
    /// a check box after Show minimap, on by default, its detail as its
    /// description.
    #[test]
    fn suggest_words_check_box_is_on_and_described() {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut shell = shell();
        shell.settings_open = true;
        shell.settings_tab = SettingsTab::Editor;
        frame(&ctx, &mut shell, None);
        let update = frame(&ctx, &mut shell, None);
        let name = shell.t("settings-suggest-words", &[]);
        let detail = shell.t("settings-suggest-words-detail", &[]);
        let find = |label: &str| {
            update
                .nodes
                .iter()
                .find(|(_, n)| n.label() == Some(label))
                .map(|(_, n)| n.clone())
        };
        let node = find(&name).expect("the check box");
        assert_eq!(node.role(), egui::accesskit::Role::CheckBox);
        assert_eq!(node.toggled(), Some(egui::accesskit::Toggled::True));
        assert_eq!(node.description(), Some(detail.as_str()));
        let minimap = find(&shell.t("settings-minimap", &[])).expect("Show minimap");
        let (b, m) = (node.bounds().unwrap(), minimap.bounds().unwrap());
        assert!(b.y0 > m.y0, "after Show minimap");
    }

    /// The explanation under a setting is visible and is the check box's
    /// accessible description (#190).
    #[test]
    fn setting_details_are_shown_and_described() {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut shell = shell();
        shell.settings_open = true;
        frame(&ctx, &mut shell, None);
        let update = frame(&ctx, &mut shell, None);
        let detail = shell.t("settings-hot-exit-detail", &[]);
        let hot_exit = shell.t("settings-hot-exit", &[]);
        let node = update
            .nodes
            .iter()
            .find(|(_, n)| n.label() == Some(hot_exit.as_str()))
            .map(|(_, n)| n)
            .expect("the hot exit check box");
        assert_eq!(node.description(), Some(detail.as_str()));
        let shown = update.nodes.iter().any(|(_, n)| {
            n.role() == egui::accesskit::Role::Label && n.value() == Some(detail.as_str())
                || n.label() == Some(detail.as_str())
        });
        assert!(shown, "the detail is drawn as text");
    }

    /// A detail that wraps to several lines pushes the next row down
    /// instead of drawing over it (#318), in English and in the longest
    /// languages, in every settings tab that has details.
    #[test]
    fn wrapped_details_push_the_next_row_down() {
        use egui::accesskit::Role;
        let details = [
            (SettingsTab::General, "settings-hot-exit-detail"),
            (SettingsTab::General, "settings-local-history-detail"),
            (SettingsTab::General, "settings-check-updates-detail"),
            (SettingsTab::Editor, "settings-suggest-words-detail"),
            (SettingsTab::Appearance, "settings-theme-system-detail"),
            (SettingsTab::Appearance, "settings-tab-scroll-arrows-detail"),
        ];
        for locale in ["en-US", "fi-FI", "de-DE"] {
            let mut wrapped = false;
            for (tab, id) in details {
                if text3_app::STORE && id == "settings-check-updates-detail" {
                    continue;
                }
                let ctx = egui::Context::default();
                ctx.enable_accesskit();
                let mut shell = Shell::new(
                    Workspace::new(None),
                    Localizer::new(&[locale]).unwrap(),
                    Vec::new(),
                    0,
                    None,
                    Settings::default(),
                    None,
                );
                shell.settings_open = true;
                shell.settings_tab = tab;
                // Grid row heights settle on the frame after the first.
                for _ in 0..3 {
                    frame(&ctx, &mut shell, None);
                }
                let update = frame(&ctx, &mut shell, None);
                let text = shell.t(id, &[]);
                let rect = |n: &egui::accesskit::Node| n.bounds().expect("laid out");
                let detail = update
                    .nodes
                    .iter()
                    .map(|(_, n)| n)
                    .find(|n| n.value() == Some(text.as_str()) || n.label() == Some(text.as_str()))
                    .map(rect)
                    .unwrap_or_else(|| panic!("{locale}: {id} is shown"));
                wrapped |= detail.height() > 30.0;
                // The next row: the nearest control or text starting below
                // the detail's top, not a container around it.
                let next = update
                    .nodes
                    .iter()
                    .map(|(_, n)| n)
                    .filter(|n| {
                        matches!(
                            n.role(),
                            Role::Label
                                | Role::CheckBox
                                | Role::RadioButton
                                | Role::Button
                                | Role::ComboBox
                        )
                    })
                    .filter_map(|n| n.bounds())
                    .filter(|b| b.y0 > detail.y0 + 1.0 && b.x0 < detail.x1 && b.x1 > detail.x0)
                    .min_by(|a, b| a.y0.total_cmp(&b.y0));
                if let Some(next) = next {
                    assert!(
                        detail.y1 <= next.y0,
                        "{locale}: {id} ends at {} but the next row starts at {}",
                        detail.y1,
                        next.y0
                    );
                }
            }
            assert!(
                wrapped,
                "{locale}: some detail wraps, or the test proves nothing"
            );
        }
    }

    /// Settings › General: one combo box named "Check for updates" (#295),
    /// whose description follows the channel; nightly says untested (and
    /// nothing about signing). Choosing an item from the keyboard or a screen reader
    /// sets the channel.
    #[test]
    fn update_channel_combo_box() {
        if text3_app::STORE {
            return;
        }
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut shell = shell();
        shell.settings_open = true;
        let name = shell.t("settings-check-updates", &[]);
        let find = |u: &egui::accesskit::TreeUpdate, label: &str| {
            u.nodes
                .iter()
                .find(|(_, n)| n.label() == Some(label))
                .map(|(id, n)| (*id, n.clone()))
        };
        frame(&ctx, &mut shell, None);
        let update = frame(&ctx, &mut shell, None);
        let (combo, node) = find(&update, &name).expect("the combo box, by its name");
        assert_eq!(node.role(), egui::accesskit::Role::ComboBox);
        assert_eq!(
            node.description(),
            Some(shell.t("settings-check-updates-detail", &[]).as_str())
        );
        assert_eq!(
            node.value(),
            Some(shell.t("settings-updates-off", &[]).as_str())
        );
        // Open it as a screen reader would, then pick Nightly builds.
        let click = |target_node| {
            vec![egui::Event::AccessKitActionRequest(
                egui::accesskit::ActionRequest {
                    action: egui::accesskit::Action::Click,
                    target_tree: egui::accesskit::TreeId::ROOT,
                    target_node,
                    data: None,
                },
            )]
        };
        let run = |shell: &mut Shell, events| {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(900.0, 700.0),
                )),
                events,
                ..Default::default()
            };
            let mut out = ctx.run_ui(input, |ui| {
                let ctx = ui.ctx().clone();
                shell.settings_window(&ctx);
            });
            out.textures_delta.clear();
            out.platform_output.accesskit_update.unwrap()
        };
        run(&mut shell, click(combo));
        let update = run(&mut shell, Vec::new());
        let nightly = shell.t("settings-updates-nightly", &[]);
        let (item, _) = find(&update, &nightly).expect("the open list");
        run(&mut shell, click(item));
        run(&mut shell, Vec::new());
        assert_eq!(shell.settings.update_channel, UpdateChannel::Nightly);
        let update = run(&mut shell, Vec::new());
        let (_, node) = find(&update, &name).unwrap();
        let detail = shell.t("settings-updates-nightly-detail", &[]);
        assert_eq!(node.description(), Some(detail.as_str()));
        assert!(detail.contains("not tested") && !detail.contains("sign"));
    }

    /// One frame of Settings in `locale`; returns the AccessKit update and
    /// the text drawn, as (text, rect).
    fn frame_with_text(
        ctx: &egui::Context,
        shell: &mut Shell,
    ) -> (egui::accesskit::TreeUpdate, Vec<(String, egui::Rect)>) {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(900.0, 700.0),
            )),
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| {
            let ctx = ui.ctx().clone();
            shell.settings_window(&ctx);
        });
        out.textures_delta.clear();
        let mut texts = Vec::new();
        for c in &out.shapes {
            if let egui::Shape::Text(t) = &c.shape {
                texts.push((
                    t.galley.text().to_owned(),
                    t.galley.rect.translate(t.pos.to_vec2()),
                ));
            }
        }
        (out.platform_output.accesskit_update.unwrap(), texts)
    }

    fn localized_shell(locale: &str) -> Shell {
        Shell::new(
            Workspace::new(None),
            Localizer::new(&[locale]).unwrap(),
            Vec::new(),
            0,
            None,
            Settings::default(),
            None,
        )
    }

    /// The section list is left-aligned (#361): every tab starts at the
    /// same left edge, its text sits 8 px in and vertically centred, and
    /// the list is wide enough for the longest name (Greek), so no text
    /// runs past its tab.
    #[test]
    fn section_list_is_left_aligned_and_fits_its_names() {
        for locale in ["en-US", "el-GR", "fi-FI", "ja-JP"] {
            let ctx = egui::Context::default();
            ctx.enable_accesskit();
            let mut shell = localized_shell(locale);
            shell.settings_open = true;
            for _ in 0..2 {
                frame_with_text(&ctx, &mut shell);
            }
            let (update, texts) = frame_with_text(&ctx, &mut shell);
            let tabs: Vec<_> = update
                .nodes
                .iter()
                .filter(|(_, n)| n.role() == egui::accesskit::Role::Tab)
                .map(|(_, n)| {
                    let b = n.bounds().expect("laid out");
                    let label = n.label().or(n.value()).unwrap_or_default().to_owned();
                    (label, b)
                })
                .collect();
            assert_eq!(tabs.len(), 5, "{locale}: five sections");
            for (label, b) in &tabs {
                assert!(
                    (b.x0 - tabs[0].1.x0).abs() < 0.5,
                    "{locale}: {label} shares the left edge"
                );
                assert!(
                    b.height() >= 24.0,
                    "{locale}: {label} row is {}",
                    b.height()
                );
                let (_, text) = texts
                    .iter()
                    .find(|(t, _)| t == label)
                    .unwrap_or_else(|| panic!("{locale}: {label} is drawn"));
                let inset = f64::from(text.left()) - b.x0;
                assert!(
                    (inset - 8.0).abs() < 1.0,
                    "{locale}: {label} text starts {inset} px in"
                );
                assert!(
                    f64::from(text.right()) <= b.x1,
                    "{locale}: {label} text ends inside its tab"
                );
                let dy = f64::from(text.center().y) - (b.y0 + b.y1) / 2.0;
                assert!(dy.abs() < 2.0, "{locale}: {label} is centred ({dy})");
            }
        }
    }

    /// The shortcut table's columns line up across all menu groups and
    /// the command names wrap instead of pushing the keys over (#363), in
    /// the longest languages and with the narrowest page. The names keep
    /// one column gap from the keys: 16 px, or 8 px where Reset stacks
    /// under Change (#450).
    #[test]
    fn shortcut_columns_line_up_and_names_wrap() {
        for locale in ["en-US", "fi-FI", "el-GR", "uk-UA"] {
            let ctx = egui::Context::default();
            ctx.enable_accesskit();
            let mut shell = localized_shell(locale);
            shell.settings_open = true;
            shell.settings_tab = SettingsTab::Shortcuts;
            // One customised row without keys shows where Reset goes.
            let custom = MenuAction::ALL
                .into_iter()
                .find(|a| a.shortcut(&shell.settings.keymap).is_none())
                .unwrap();
            shell
                .settings
                .keymap
                .custom
                .insert(custom.command_id().to_owned(), None);
            for _ in 0..3 {
                frame(&ctx, &mut shell, None);
            }
            let update = frame(&ctx, &mut shell, None);
            let command = shell.t(custom.label_id(), &[]);
            let command = command.trim_end_matches('…').to_owned();
            let button = |id: &str| {
                let name = shell.t(id, &[("command", command.clone().into())]);
                update
                    .nodes
                    .iter()
                    .find(|(_, n)| {
                        n.role() == egui::accesskit::Role::Button && n.label() == Some(&name)
                    })
                    .and_then(|(_, n)| n.bounds())
                    .unwrap_or_else(|| panic!("{locale}: {name}"))
            };
            let (change, reset) = (
                button("a11y-shortcut-change"),
                button("a11y-shortcut-reset"),
            );
            let stacked = reset.y0 >= change.y1;
            let gap = if stacked {
                SHORTCUT_COL_GAP / 2.0
            } else {
                SHORTCUT_COL_GAP
            };
            eprintln!("{locale}: stacked {stacked}");
            let bounds = |text: &str| {
                update
                    .nodes
                    .iter()
                    .map(|(_, n)| n)
                    .filter(|n| n.role() == egui::accesskit::Role::Label)
                    .find(|n| n.value() == Some(text) || n.label() == Some(text))
                    .and_then(|n| n.bounds())
            };
            let mut keys_x = None;
            let mut groups = std::collections::BTreeSet::new();
            let mut wrapped = 0;
            for a in MenuAction::ALL {
                let Some(k) = a.shortcut(&shell.settings.keymap) else {
                    continue;
                };
                let keys = ctx.format_shortcut(&k);
                let label = shell.t(a.label_id(), &[]);
                let label = label.trim_end_matches('…');
                let key_b = bounds(&keys).unwrap_or_else(|| panic!("{locale}: {keys} shown"));
                let name_b = bounds(label).unwrap_or_else(|| panic!("{locale}: {label} shown"));
                let x = *keys_x.get_or_insert(key_b.x0);
                assert!(
                    (key_b.x0 - x).abs() < 0.5,
                    "{locale}: {label}: keys at {} not {x}",
                    key_b.x0
                );
                assert!(
                    name_b.x1 + f64::from(gap) - 0.5 <= key_b.x0,
                    "{locale}: {label} ends at {} into the keys at {}",
                    name_b.x1,
                    key_b.x0
                );
                groups.insert(a.command_id().split('.').next().unwrap_or_default());
                if name_b.height() > 24.0 {
                    wrapped += 1;
                }
            }
            assert!(groups.len() > 3, "{locale}: rows from several groups");
            eprintln!("{locale}: {wrapped} names wrapped");
            if locale == "fi-FI" {
                assert!(wrapped > 0, "a long name wraps, or the test proves nothing");
            }
            // While a row waits for a chord, its prompt wraps inside the
            // keys column instead of moving it.
            shell.recording = Some(MenuAction::Save);
            for _ in 0..3 {
                frame(&ctx, &mut shell, None);
            }
            let update = frame(&ctx, &mut shell, None);
            let prompt = shell.t("settings-shortcut-press", &[]);
            let find = |text: &str| {
                update
                    .nodes
                    .iter()
                    .map(|(_, n)| n)
                    .filter(|n| n.role() == egui::accesskit::Role::Label)
                    .find(|n| n.value() == Some(text) || n.label() == Some(text))
                    .and_then(|n| n.bounds())
            };
            let p = find(&prompt).expect("the prompt");
            let x = keys_x.unwrap();
            assert!(
                (p.x0 - x).abs() < 0.5,
                "{locale}: the prompt is in the column"
            );
            let other = MenuAction::Open.shortcut(&shell.settings.keymap).unwrap();
            let other = find(&ctx.format_shortcut(&other)).unwrap();
            assert!((other.x0 - x).abs() < 0.5, "{locale}: the column stays put");
        }
    }

    /// Settings › Appearance (#362): Theme, the tab scroll arrows' check
    /// box (#550), Font and Font size are found by
    /// their names in that focus order after the section tabs, Match
    /// system's explanation is the Theme picker's description, and Dark
    /// is chosen with Down and Return; browsing alone changes nothing.
    #[test]
    fn appearance_controls_are_named_and_keyboard_usable() {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut shell = shell();
        shell.settings_open = true;
        shell.settings_tab = SettingsTab::Appearance;
        shell.font_families = Some(text3_app::fonts::FontList {
            recommended: vec!["Menlo".into()],
            others: Vec::new(),
        });
        let run = |shell: &mut Shell, events: Vec<egui::Event>| {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(900.0, 700.0),
                )),
                events,
                ..Default::default()
            };
            let mut out = ctx.run_ui(input, |ui| {
                let ctx = ui.ctx().clone();
                shell.settings_window(&ctx);
            });
            out.textures_delta.clear();
            out.platform_output.accesskit_update.unwrap()
        };
        let find = |u: &egui::accesskit::TreeUpdate, label: &str| {
            u.nodes
                .iter()
                .find(|(_, n)| n.label() == Some(label))
                .map(|(id, n)| (*id, n.clone()))
        };
        let key = |key| egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        run(&mut shell, Vec::new());
        let update = run(&mut shell, Vec::new());
        let theme_l = shell.t("settings-theme", &[]);
        let names = [
            theme_l.clone(),
            shell.t("settings-theme-open-folder", &[]),
            shell.t("settings-tab-scroll-arrows", &[]),
            shell.t("settings-font", &[]),
            shell.t("settings-font-size", &[]),
        ];
        let ids: Vec<_> = names
            .iter()
            .map(|n| find(&update, n).unwrap_or_else(|| panic!("{n} by its name")))
            .collect();
        assert_eq!(ids[0].1.role(), egui::accesskit::Role::ComboBox);
        assert_eq!(ids[2].1.role(), egui::accesskit::Role::CheckBox);
        assert_eq!(
            ids[2].1.description(),
            Some(shell.t("settings-tab-scroll-arrows-detail", &[]).as_str())
        );
        assert_eq!(ids[3].1.role(), egui::accesskit::Role::ComboBox);
        assert_eq!(
            ids[0].1.description(),
            Some(shell.t("settings-theme-system-detail", &[]).as_str())
        );
        // Tab order: the selected section tab, Theme, Open Themes Folder,
        // Show arrows to scroll the tabs, Font, Font size.
        shell.settings_focus = true;
        run(&mut shell, Vec::new());
        for (n, (id, _)) in names.iter().zip(&ids) {
            let update = run(&mut shell, vec![key(egui::Key::Tab)]);
            assert_eq!(update.focus, *id, "Tab reaches {n} next");
        }
        // From the keyboard alone: Tab to Theme, Space opens the list,
        // Down twice browses (nothing changes yet), Return picks Dark.
        shell.settings_focus = true;
        run(&mut shell, Vec::new());
        let update = run(&mut shell, vec![key(egui::Key::Tab)]);
        assert_eq!(update.focus, ids[0].0, "Theme has the focus");
        run(&mut shell, vec![key(egui::Key::Space)]);
        run(&mut shell, Vec::new());
        assert!(egui::Popup::is_any_open(&ctx), "Space opens the list");
        run(&mut shell, vec![key(egui::Key::ArrowDown)]);
        run(&mut shell, vec![key(egui::Key::ArrowDown)]);
        assert_eq!(shell.settings.theme, ThemeChoice::System, "browsing");
        let update = run(&mut shell, Vec::new());
        assert_eq!(update.focus, ids[0].0, "the arrows keep the focus on Theme");
        run(&mut shell, vec![key(egui::Key::Enter)]);
        run(&mut shell, Vec::new());
        assert_eq!(shell.settings.theme, ThemeChoice::Dark);
        assert_eq!(shell.settings.color_theme, None);
        let update = run(&mut shell, Vec::new());
        let (_, node) = find(&update, &theme_l).unwrap();
        assert_eq!(node.description(), None, "the detail is Match system's");
        assert_eq!(
            node.value(),
            Some(shell.t("settings-theme-dark", &[]).as_str())
        );
        // Escape closes the list and leaves the focus on Theme.
        run(&mut shell, vec![key(egui::Key::Space)]);
        run(&mut shell, Vec::new());
        assert!(egui::Popup::is_any_open(&ctx));
        run(&mut shell, vec![key(egui::Key::Escape)]);
        let update = run(&mut shell, Vec::new());
        assert!(!egui::Popup::is_any_open(&ctx), "Escape closes the list");
        assert!(shell.settings_open, "and not Settings");
        assert_eq!(update.focus, ids[0].0, "the focus stays on Theme");
    }

    /// No translation widens or lengthens Settings (#362, #390): on every
    /// page and in every language, opened there or reached from Keyboard
    /// Shortcuts, the window ends where English Keyboard Shortcuts ends
    /// and is as tall, its default size; a long page scrolls. With
    /// Greek's widest section list the
    /// page is the narrowest the layout allows (440 px plus the
    /// separator), where the shortcut table still lines up (#363). Long
    /// check boxes and the language note wrap instead: in Greek, Restore
    /// session takes more than one line and keeps its whole name, and the
    /// note is the Language list's description.
    #[test]
    fn long_translations_do_not_widen_settings() {
        use egui::accesskit::Role;
        let locales: std::collections::BTreeSet<&str> = text3_i18n::tags().collect();
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../locales");
        let folders: std::collections::BTreeSet<String> = std::fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().path())
            .filter(|p| p.is_dir())
            .map(|p| p.file_name().unwrap().to_str().unwrap().to_owned())
            .collect();
        assert!(
            folders
                .iter()
                .map(String::as_str)
                .eq(locales.iter().copied()),
            "locales/ {folders:?} is not text3_i18n::tags() {locales:?}"
        );
        let tabs = [
            SettingsTab::Shortcuts,
            SettingsTab::General,
            SettingsTab::Editor,
            SettingsTab::Appearance,
            SettingsTab::Toolbar,
        ];
        // Settings opened on the first page, then each next page shown.
        let visit = |locale: &str, pages: &[SettingsTab]| {
            let ctx = egui::Context::default();
            ctx.enable_accesskit();
            let mut shell = localized_shell(locale);
            shell.settings_open = true;
            // No font scan: Editor and Appearance list these.
            shell.font_families = Some(text3_app::fonts::FontList {
                recommended: vec!["Menlo".into()],
                others: Vec::new(),
            });
            let mut update = None;
            for &tab in pages {
                shell.settings_tab = tab;
                for _ in 0..4 {
                    update = Some(frame(&ctx, &mut shell, None));
                }
            }
            (update.unwrap(), shell)
        };
        let render = |locale: &str, tab: SettingsTab| visit(locale, &[tab]);
        let height = |update: &egui::accesskit::TreeUpdate| {
            let b = update
                .nodes
                .iter()
                .filter(|(_, n)| n.role() == Role::Window)
                .find_map(|(_, n)| n.bounds())
                .expect("the Settings window");
            b.y1 - b.y0
        };
        let edges = |update: &egui::accesskit::TreeUpdate| {
            let right = update
                .nodes
                .iter()
                .filter_map(|(_, n)| n.bounds())
                .map(|b| b.x1)
                .fold(0.0, f64::max);
            // The page: from the section list to the right edge.
            let list = update
                .nodes
                .iter()
                .filter(|(_, n)| n.role() == Role::Tab)
                .filter_map(|(_, n)| n.bounds())
                .map(|b| b.x1)
                .fold(0.0, f64::max);
            (right, right - list)
        };
        let (en_shortcuts, _) = render("en-US", SettingsTab::Shortcuts);
        let (first, _) = edges(&en_shortcuts);
        let tall = height(&en_shortcuts);
        let mut wrong = Vec::new();
        for &locale in &locales {
            for tab in tabs {
                for (how, pages) in [
                    ("opened", &[tab][..]),
                    ("from Shortcuts", &[SettingsTab::Shortcuts, tab][..]),
                ] {
                    let (update, _) = visit(locale, pages);
                    let (right, page) = edges(&update);
                    let h = height(&update);
                    // Greek has the widest section list, so the narrowest page.
                    let narrow = locale != "el-GR" || page < 500.0;
                    if (right - first).abs() >= 0.5 || (h - tall).abs() >= 0.5 || !narrow {
                        wrong.push(format!(
                            "{locale} {tab:?} {how}: ends at {right}, {h} px tall, page {page}"
                        ));
                    }
                }
            }
        }
        assert!(
            wrong.is_empty(),
            "en-US Shortcuts ends at {first} and is {tall} px tall; not so: {wrong:#?}"
        );

        // English needs no scrolling: the first layout pass of a page does
        // not wrap at a narrow column and leave it tall.
        for tab in [SettingsTab::General, SettingsTab::Editor] {
            let (update, _) = render("en-US", tab);
            let window = update
                .nodes
                .iter()
                .filter(|(_, n)| n.role() == Role::Window)
                .find_map(|(_, n)| n.bounds())
                .unwrap();
            let bottom = update
                .nodes
                .iter()
                // The window and its resize handles are not content.
                .filter(|(_, n)| !matches!(n.role(), Role::Window | Role::Splitter))
                .filter_map(|(_, n)| n.bounds())
                .map(|b| b.y1)
                .fold(0.0, f64::max);
            assert!(bottom <= window.y1, "{tab:?} ends at {bottom}: {window:?}");
        }

        // Wrapped, not cut: the Greek check box is taller and named in full.
        let restore = |locale: &str| {
            let (update, shell) = render(locale, SettingsTab::General);
            let name = shell.t("settings-restore-session", &[]);
            let node = update
                .nodes
                .iter()
                .find(|(_, n)| n.role() == Role::CheckBox && n.label() == Some(name.as_str()))
                .map(|(_, n)| n.clone())
                .unwrap_or_else(|| panic!("{locale}: Restore session by its whole name"));
            let b = node.bounds().unwrap();
            b.y1 - b.y0
        };
        let (en, el) = (restore("en-US"), restore("el-GR"));
        assert!(el > en + 1.0, "Greek wraps: {el} px, English {en} px");

        // Each row is as tall as its wrapped text: the narrow first layout
        // pass leaves no gap under the Greek Keep unsaved changes detail.
        let (update, shell) = render("el-GR", SettingsTab::General);
        let bounds = |key: &str| {
            let text = shell.t(key, &[]);
            update
                .nodes
                .iter()
                .find(|(_, n)| n.label() == Some(text.as_str()) || n.value() == Some(text.as_str()))
                .and_then(|(_, n)| n.bounds())
                .unwrap_or_else(|| panic!("{key} is shown"))
        };
        let detail = bounds("settings-hot-exit-detail");
        let next = bounds("settings-local-history");
        let gap = next.y0 - detail.y1;
        assert!((gap - 10.0).abs() < 1.0, "{gap} px under the detail");

        // The language note describes the Language list.
        let (update, shell) = render("el-GR", SettingsTab::General);
        let note = shell.t("settings-language-note", &[]);
        let system = shell.t("settings-language-system", &[]);
        let combo = update
            .nodes
            .iter()
            .find(|(_, n)| n.role() == Role::ComboBox && n.value() == Some(system.as_str()))
            .map(|(_, n)| n)
            .expect("the Language list");
        assert_eq!(combo.description(), Some(note.as_str()));
    }

    /// Tab brings a control below the fold into view (#390, G3): in Greek
    /// General is longer than the window, and Tab to Default apps scrolls
    /// the page until the button is inside it.
    #[test]
    fn tab_scrolls_the_focused_setting_into_view() {
        use egui::accesskit::Role;
        if text3_app::STORE {
            return; // No Default apps row in the App Store build.
        }
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut shell = localized_shell("el-GR");
        shell.settings_open = true;
        shell.settings_focus = true;
        let mut time = 0.0;
        let mut run = |shell: &mut Shell, events: Vec<egui::Event>| {
            time += 0.5;
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(900.0, 700.0),
                )),
                time: Some(time),
                events,
                ..Default::default()
            };
            let mut out = ctx.run_ui(input, |ui| {
                let ctx = ui.ctx().clone();
                shell.settings_window(&ctx);
            });
            out.textures_delta.clear();
            out.platform_output.accesskit_update.unwrap()
        };
        let tab = egui::Event::Key {
            key: egui::Key::Tab,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        let name = shell.t("settings-default-apps-button", &[]);
        let bounds = |u: &egui::accesskit::TreeUpdate, role: Role, label: Option<&str>| {
            u.nodes
                .iter()
                .find(|(_, n)| n.role() == role && (label.is_none() || n.label() == label))
                .and_then(|(id, n)| n.bounds().map(|b| (*id, b)))
        };
        for _ in 0..4 {
            run(&mut shell, Vec::new());
        }
        let update = run(&mut shell, Vec::new());
        let (button, below) = bounds(&update, Role::Button, Some(&name)).unwrap();
        // The scroll bar spans the page's visible height.
        let (_, page) = bounds(&update, Role::ScrollBar, None).expect("the page scrolls");
        assert!(
            below.y1 > page.y1,
            "the button starts below the fold: {below:?} {page:?}"
        );
        let mut focused = false;
        for _ in 0..12 {
            let update = run(&mut shell, vec![tab.clone()]);
            if update.focus == button {
                focused = true;
                break;
            }
        }
        assert!(focused, "Tab reaches Default apps");
        let mut update = run(&mut shell, Vec::new());
        for _ in 0..8 {
            update = run(&mut shell, Vec::new());
        }
        let (_, shown) = bounds(&update, Role::Button, Some(&name)).unwrap();
        let (_, page) = bounds(&update, Role::ScrollBar, None).unwrap();
        assert!(
            shown.y0 >= page.y0 && shown.y1 <= page.y1,
            "the focused button is inside the page: {shown:?} {page:?}"
        );
    }

    /// The Theme list has three groups (#362): the Text³ themes (Match
    /// system without a swatch), the bundled themes, then the user's own.
    #[test]
    fn theme_rows_are_grouped() {
        let (themes, _) = crate::themes::all(None);
        let mut with_user = themes.clone();
        with_user.push(crate::themes::ThemeEntry {
            id: "user:mine".into(),
            name: "Mine".into(),
            palette: &theme::DARK,
        });
        let rows = theme_rows(&with_user, &|id: &str| id.to_owned());
        assert_eq!(rows.len(), 5 + themes.len() + 1);
        assert_eq!(rows[0].value, ThemePick::Builtin(ThemeChoice::System));
        assert!(rows[0].swatch.is_none());
        assert!(rows[1..].iter().all(|r| r.swatch.is_some()));
        let groups: Vec<u8> = rows.iter().map(|r| r.group).collect();
        assert!(groups.is_sorted(), "groups follow each other: {groups:?}");
        assert_eq!(groups[4..7], [0, 1, 1]);
        assert_eq!(rows.last().unwrap().group, 2);
    }

    /// The preview is cut at its frame, so 40 pt does not widen Settings
    /// (#362).
    #[test]
    fn large_font_preview_does_not_widen_the_page() {
        let width = |size: f32| {
            let ctx = egui::Context::default();
            ctx.enable_accesskit();
            let mut shell = shell();
            shell.settings_open = true;
            shell.settings_tab = SettingsTab::Appearance;
            shell.settings.font_size = size;
            for _ in 0..3 {
                frame(&ctx, &mut shell, None);
            }
            let update = frame(&ctx, &mut shell, None);
            // The right edge of everything drawn.
            update
                .nodes
                .iter()
                .filter_map(|(_, n)| n.bounds())
                .map(|b| b.x1)
                .fold(0.0, f64::max)
        };
        let normal = width(13.0);
        let large = width(text3_app::settings::FONT_SIZE_MAX);
        assert!(normal > 0.0 && large <= normal + 0.5, "{large} > {normal}");
    }

    /// Settings stays inside a narrow main window (#445): at 560 × 400 pt
    /// and at the smallest main window, on every page in English and in
    /// Greek (the widest section list), the window is inside the screen.
    /// At 560 pt nothing on a page runs past the window either: the
    /// section list gives way, names and rows wrap, drop-downs narrow and
    /// long pages scroll; only the smallest window scrolls sideways.
    #[test]
    fn settings_fits_a_narrow_main_window() {
        use egui::accesskit::Role;
        let mut wrong = Vec::new();
        for size in [
            egui::vec2(560.0, 400.0),
            egui::Vec2::from(text3_app::screenfit::MIN_INNER),
        ] {
            let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, size);
            // Every language at 560 pt; at the smallest window English
            // and Greek, the widest section list.
            let locales: Vec<&str> = if size.x >= 560.0 {
                text3_i18n::tags().collect()
            } else {
                vec!["en-US", "el-GR"]
            };
            for &locale in &locales {
                for tab in [
                    SettingsTab::General,
                    SettingsTab::Editor,
                    SettingsTab::Appearance,
                    SettingsTab::Toolbar,
                    SettingsTab::Shortcuts,
                ] {
                    let ctx = egui::Context::default();
                    ctx.enable_accesskit();
                    let mut shell = localized_shell(locale);
                    shell.settings_open = true;
                    shell.settings_tab = tab;
                    shell.font_families = Some(text3_app::fonts::FontList {
                        recommended: vec!["Menlo".into()],
                        others: Vec::new(),
                    });
                    let mut update = None;
                    for _ in 0..4 {
                        let input = egui::RawInput {
                            screen_rect: Some(screen),
                            ..Default::default()
                        };
                        let mut out = ctx.run_ui(input, |ui| {
                            let ctx = ui.ctx().clone();
                            shell.settings_window(&ctx);
                        });
                        out.textures_delta.clear();
                        update = out.platform_output.accesskit_update;
                    }
                    let update = update.unwrap();
                    let window = update
                        .nodes
                        .iter()
                        .filter(|(_, n)| n.role() == Role::Window)
                        .find_map(|(_, n)| n.bounds())
                        .expect("the Settings window");
                    let inside = |b: egui::accesskit::Rect| {
                        b.x0 >= -0.5
                            && b.y0 >= -0.5
                            && b.x1 <= f64::from(size.x) + 0.5
                            && b.y1 <= f64::from(size.y) + 0.5
                    };
                    // Clear of the main window's edges, too.
                    let clear = window.x0 >= 4.0 && window.x1 <= f64::from(size.x) - 4.0;
                    if !inside(window) || !clear {
                        wrong.push(format!("{size:?} {locale} {tab:?}: window {window:?}"));
                    }
                    let right = update
                        .nodes
                        .iter()
                        .filter(|(_, n)| !matches!(n.role(), Role::Window | Role::Splitter))
                        .filter_map(|(_, n)| n.bounds())
                        .map(|b| b.x1)
                        .fold(0.0, f64::max);
                    // At 560 pt every page fits without sideways
                    // scrolling: nothing runs into the window's 12 px
                    // margin and 1 px stroke.
                    if size.x >= 560.0 && right > window.x1 - 13.0 + 0.5 {
                        wrong.push(format!(
                            "{size:?} {locale} {tab:?}: content to {right}, window {window:?}"
                        ));
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "outside: {wrong:#?}");
    }

    /// Dragged narrower in a wide main window, Settings stops at its
    /// layout's natural width (#445): the section list, the separator and
    /// the 440 px page, so Change buttons and rows never need sideways
    /// scrolling there. The Preset row stays one line of label height.
    #[test]
    fn settings_drag_stops_at_its_natural_width() {
        use egui::accesskit::Role;
        for locale in ["en-US", "hu-HU", "el-GR"] {
            let ctx = egui::Context::default();
            ctx.enable_accesskit();
            let mut shell = localized_shell(locale);
            shell.settings_open = true;
            shell.settings_tab = SettingsTab::Shortcuts;
            let mut step = |events: Vec<egui::Event>| {
                let input = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(900.0, 700.0),
                    )),
                    events,
                    ..Default::default()
                };
                let mut out = ctx.run_ui(input, |ui| {
                    let ctx = ui.ctx().clone();
                    shell.settings_window(&ctx);
                });
                out.textures_delta.clear();
                out.platform_output.accesskit_update.unwrap()
            };
            let mut update = step(Vec::new());
            for _ in 0..3 {
                update = step(Vec::new());
            }
            let edge = update
                .nodes
                .iter()
                .find(|(_, n)| {
                    n.role() == Role::Splitter
                        && n.label().is_some_and(|l| l.contains("right edge"))
                })
                .and_then(|(_, n)| n.bounds())
                .expect("the right resize edge");
            let y = ((edge.y0 + edge.y1) / 2.0) as f32;
            let at = egui::pos2(((edge.x0 + edge.x1) / 2.0) as f32, y);
            let button = |pos, pressed| egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            step(vec![egui::Event::PointerMoved(at)]);
            step(vec![button(at, true)]);
            for x in [at.x - 100.0, at.x - 300.0, 0.0] {
                step(vec![egui::Event::PointerMoved(egui::pos2(x, y))]);
            }
            step(vec![button(egui::pos2(0.0, y), false)]);
            for _ in 0..3 {
                update = step(Vec::new());
            }
            let window = update
                .nodes
                .iter()
                .filter(|(_, n)| n.role() == Role::Window)
                .find_map(|(_, n)| n.bounds())
                .expect("the Settings window");
            let names = [
                "settings-tab-general",
                "settings-tab-editor",
                "settings-tab-appearance",
                "settings-shortcuts",
            ]
            .map(|id| shell.t(id, &[]));
            // The body plus the 12 px margin and 1 px stroke on both sides.
            let natural = settings_list_width(&ctx, names.into_iter())
                + settings_separator(&ctx.global_style())
                + SETTINGS_PAGE
                + 26.0;
            let width = (window.x1 - window.x0) as f32;
            assert!(
                (width - natural).abs() < 1.5,
                "{locale}: dragged to {width} px, natural {natural}"
            );
            let right = update
                .nodes
                .iter()
                .filter(|(_, n)| !matches!(n.role(), Role::Window | Role::Splitter))
                .filter_map(|(_, n)| n.bounds())
                .map(|b| b.x1)
                .fold(0.0, f64::max);
            assert!(
                right <= window.x1 - 12.5,
                "{locale}: content to {right}: {window:?}"
            );
            let preset = shell.t("settings-keymap-preset", &[]);
            let label = update
                .nodes
                .iter()
                .find(|(_, n)| n.role() == Role::Label && n.value() == Some(preset.as_str()))
                .and_then(|(_, n)| n.bounds())
                .expect("the Preset label");
            assert!(label.y1 - label.y0 < 18.0, "{locale}: Preset is {label:?}");
        }
    }

    /// Settings › Editor names the spelling dictionaries, not their codes
    /// (#451): the combo box is named "Spelling language" and shows the
    /// chosen dictionary's name, the list names each one (with the region
    /// where two share a language), and choosing one keeps its code.
    #[test]
    fn spelling_languages_are_named() {
        use egui::accesskit::{Action, ActionRequest, Role, TreeId, TreeUpdate};
        const UK: &str = "English (United Kingdom)";
        const US: &str = "English (United States)";
        for locale in ["en-US", "fi-FI"] {
            let ctx = egui::Context::default();
            ctx.enable_accesskit();
            let mut shell = localized_shell(locale);
            shell.spell.langs = Some(vec!["en_US".into(), "en_GB".into(), "fi_FI".into()]);
            shell.settings.spelling_language = Some("en_GB".into());
            shell.settings_open = true;
            shell.settings_tab = SettingsTab::Editor;
            let run = |shell: &mut Shell, events| {
                let input = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(900.0, 1000.0),
                    )),
                    events,
                    ..Default::default()
                };
                let mut out = ctx.run_ui(input, |ui| {
                    let ctx = ui.ctx().clone();
                    shell.settings_window(&ctx);
                });
                out.textures_delta.clear();
                out.platform_output.accesskit_update.unwrap()
            };
            let click = |target_node| {
                vec![egui::Event::AccessKitActionRequest(ActionRequest {
                    action: Action::Click,
                    target_tree: TreeId::ROOT,
                    target_node,
                    data: None,
                })]
            };
            let find = |u: &TreeUpdate, label: &str| {
                u.nodes
                    .iter()
                    .find(|(_, n)| n.label() == Some(label))
                    .map(|(id, n)| (*id, n.clone()))
            };
            let no_codes = |u: &TreeUpdate| {
                for (_, n) in &u.nodes {
                    for text in [n.label(), n.value()].into_iter().flatten() {
                        for code in ["en_US", "en_GB", "fi_FI"] {
                            assert!(!text.contains(code), "{locale}: {code} shown in {text:?}");
                        }
                    }
                }
            };
            let name = shell.t("settings-spelling-language", &[]);
            run(&mut shell, Vec::new());
            let update = run(&mut shell, Vec::new());
            let (combo, node) =
                find(&update, &name).unwrap_or_else(|| panic!("{locale}: the combo box"));
            assert_eq!(node.role(), Role::ComboBox);
            assert_eq!(node.value(), Some(UK), "{locale}: the selected text");
            no_codes(&update);
            run(&mut shell, click(combo));
            let update = run(&mut shell, Vec::new());
            no_codes(&update);
            let match_l = shell.t("settings-spelling-match", &[]);
            for item in [match_l.as_str(), US, UK, "Suomi"] {
                assert!(find(&update, item).is_some(), "{locale}: {item} listed");
            }
            let (suomi, _) = find(&update, "Suomi").unwrap();
            run(&mut shell, click(suomi));
            run(&mut shell, Vec::new());
            assert_eq!(
                shell.settings.spelling_language.as_deref(),
                Some("fi_FI"),
                "{locale}: the setting keeps the code"
            );
            let update = run(&mut shell, Vec::new());
            let (_, node) = find(&update, &name).unwrap();
            assert_eq!(node.value(), Some("Suomi"), "{locale}");
            // A stored dictionary this system lacks keeps its region, and
            // a new list is named again.
            shell.spell.langs = Some(vec!["en_US".into(), "fi_FI".into()]);
            shell.settings.spelling_language = Some("en_GB".into());
            run(&mut shell, Vec::new());
            let update = run(&mut shell, Vec::new());
            let (_, node) = find(&update, &name).unwrap();
            assert_eq!(node.value(), Some(UK), "{locale}: a missing code");
            let named: Vec<&str> = shell
                .spell_language_names()
                .iter()
                .map(|(_, n)| n.as_str())
                .collect();
            assert_eq!(named, ["English", "Suomi"], "{locale}");
        }
    }

    /// The shortcut list scrolls like the other Settings pages (#450):
    /// at 560 × 420 pt and at the default main window, in English and
    /// Hungarian, its thin handle shows at rest while the list overflows,
    /// the last row scrolls fully into view with the 10 px inset below
    /// it, and every Change button ends at the content edge, where the
    /// search field and the row stripes end.
    #[test]
    fn shortcut_list_scrolls_and_aligns_to_the_content_edge() {
        use egui::accesskit::Role;
        let mut wrong = Vec::new();
        for size in [
            egui::vec2(560.0, 420.0),
            egui::Vec2::from(text3_app::screenfit::DEFAULT_INNER),
        ] {
            for locale in ["en-US", "hu-HU"] {
                let ctx = egui::Context::default();
                ctx.enable_accesskit();
                let mut shell = localized_shell(locale);
                shell.settings_open = true;
                shell.settings_tab = SettingsTab::Shortcuts;
                let mut time = 0.0;
                let mut step = |shell: &mut Shell, events: Vec<egui::Event>| {
                    time += 0.5;
                    let input = egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
                        time: Some(time),
                        events,
                        ..Default::default()
                    };
                    let mut out = ctx.run_ui(input, |ui| {
                        let ctx = ui.ctx().clone();
                        shell.settings_window(&ctx);
                    });
                    out.textures_delta.clear();
                    (out.platform_output.accesskit_update.unwrap(), out.shapes)
                };
                for _ in 0..4 {
                    step(&mut shell, Vec::new());
                }
                let (update, shapes) = step(&mut shell, Vec::new());
                let find = |u: &egui::accesskit::TreeUpdate, role: Role, label: Option<&str>| {
                    u.nodes
                        .iter()
                        .filter(|(_, n)| n.role() == role)
                        .filter(|(_, n)| label.is_none() || n.label() == label)
                        .find_map(|(_, n)| n.bounds())
                };
                let at = format!("{size:?} {locale}");
                let search_name = shell.t("settings-shortcut-search", &[]);
                let search = find(&update, Role::TextInput, Some(&search_name))
                    .unwrap_or_else(|| panic!("{at}: the search field"));
                // The vertical bar; the list never scrolls sideways.
                let bars = |u: &egui::accesskit::TreeUpdate| {
                    let all: Vec<_> = u
                        .nodes
                        .iter()
                        .filter(|(_, n)| n.role() == Role::ScrollBar)
                        .filter_map(|(_, n)| n.bounds())
                        .collect();
                    let sideways = all.iter().any(|b| b.width() > b.height());
                    (all.into_iter().find(|b| b.height() > b.width()), sideways)
                };
                let (bar, sideways) = bars(&update);
                let bar = bar.unwrap_or_else(|| panic!("{at}: the list overflows and has a bar"));
                if sideways {
                    wrong.push(format!("{at}: the list scrolls sideways"));
                }
                // The thin handle is drawn at rest, not only on hover.
                let handle = shapes.iter().any(|c| match &c.shape {
                    egui::Shape::Rect(r) => {
                        f64::from(r.rect.min.x) >= bar.x0 - 0.5
                            && f64::from(r.rect.max.x) <= bar.x1 + 0.5
                            && r.rect.height() > 8.0
                            && r.fill.a() > 0
                    }
                    _ => false,
                });
                if !handle {
                    wrong.push(format!("{at}: no handle at rest"));
                }
                // Every Change button's accessible name.
                // In the list's order: grouped by menu, in menu order.
                let rows = ["file", "edit", "view", "tools", "window", "app"]
                    .into_iter()
                    .flat_map(|g| {
                        MenuAction::ALL
                            .into_iter()
                            .filter(move |a| a.command_id().split('.').next() == Some(g))
                            .filter(|a| menu::prints() || *a != MenuAction::Print)
                            .filter(|a| menu::exports() || *a != MenuAction::ExportPdf)
                    });
                let rows: Vec<MenuAction> = rows.collect();
                let last_action = *rows.last().unwrap();
                let change_names: Vec<String> = rows
                    .iter()
                    .copied()
                    .map(|a| {
                        let label = shell.t(a.label_id(), &[]);
                        let label = label.trim_end_matches('…').to_owned();
                        match a.shortcut(&shell.settings.keymap) {
                            Some(k) => shell.t(
                                "a11y-shortcut-change-current",
                                &[
                                    ("command", label.into()),
                                    ("keys", ctx.format_shortcut(&k).into()),
                                ],
                            ),
                            None => shell.t("a11y-shortcut-change", &[("command", label.into())]),
                        }
                    })
                    .collect();
                let stripes = |shapes: &[egui::epaint::ClippedShape]| {
                    let fill = ctx.global_style().visuals.faint_bg_color;
                    shapes
                        .iter()
                        .filter_map(|c| match &c.shape {
                            egui::Shape::Rect(r) if r.fill == fill => {
                                let shown = r.rect.intersect(c.clip_rect);
                                shown.is_positive().then_some(shown)
                            }
                            _ => None,
                        })
                        .collect::<Vec<_>>()
                };
                let shown = stripes(&shapes);
                if shown.is_empty() {
                    wrong.push(format!("{at}: no row stripes"));
                }
                for s in &shown {
                    if (f64::from(s.max.x) - search.x1).abs() > 0.5
                        || (f64::from(s.min.x) - search.x0).abs() > 0.5
                    {
                        wrong.push(format!("{at}: stripe {s:?}, search {search:?}"));
                        break;
                    }
                }
                let mut seen = 0;
                for name in &change_names {
                    if let Some(b) = find(&update, Role::Button, Some(name))
                        && b.y1 <= bar.y1
                    {
                        seen += 1;
                        if (b.x1 - search.x1).abs() > 0.5 {
                            wrong.push(format!(
                                "{at}: {name} ends at {}, search at {}",
                                b.x1, search.x1
                            ));
                            break;
                        }
                    }
                }
                if seen == 0 {
                    wrong.push(format!("{at}: no Change button in view"));
                }
                // Wheel to the end of the list.
                let over = egui::pos2(
                    ((search.x0 + search.x1) / 2.0) as f32,
                    ((search.y1 + bar.y1) / 2.0) as f32,
                );
                let wheel = || {
                    vec![
                        egui::Event::PointerMoved(over),
                        egui::Event::MouseWheel {
                            unit: egui::MouseWheelUnit::Point,
                            delta: egui::vec2(0.0, -1.0e5),
                            phase: egui::TouchPhase::Move,
                            modifiers: egui::Modifiers::NONE,
                            source: egui::MouseWheelSource::Wheel,
                        },
                    ]
                };
                for _ in 0..3 {
                    step(&mut shell, wheel());
                }
                for _ in 0..3 {
                    step(&mut shell, Vec::new());
                }
                let (update, _) = step(&mut shell, Vec::new());
                let window = find(&update, Role::Window, None).expect("the Settings window");
                let bar = bars(&update).0.expect("the bar");
                let last = change_names.last().unwrap();
                let Some(b) = find(&update, Role::Button, Some(last)) else {
                    wrong.push(format!("{at}: the last Change button is not drawn"));
                    continue;
                };
                // Inside the page with the 10 px inset below, and inside
                // the window and the screen.
                if b.y1 > bar.y1 - 10.0 + 0.5
                    || b.y0 < bar.y0
                    || b.y1 > window.y1 - 13.0 + 0.5
                    || b.y1 > f64::from(size.y)
                {
                    wrong.push(format!(
                        "{at}: last Change {b:?}, page {bar:?}, window {window:?}"
                    ));
                }
                if (b.x1 - search.x1).abs() > 0.5 {
                    wrong.push(format!(
                        "{at}: last Change ends at {}, search at {}",
                        b.x1, search.x1
                    ));
                }
                // A customised last row shows Reset beside Change, or under
                // it in a narrow page; Change stays at the edge, and both
                // stay in view at the end of the list.
                let a = last_action;
                shell
                    .settings
                    .keymap
                    .custom
                    .insert(a.command_id().to_owned(), None);
                for _ in 0..3 {
                    step(&mut shell, wheel());
                }
                for _ in 0..3 {
                    step(&mut shell, Vec::new());
                }
                let (update, _) = step(&mut shell, Vec::new());
                let label = shell.t(a.label_id(), &[]);
                let label = label.trim_end_matches('…').to_owned();
                let change = shell.t("a11y-shortcut-change", &[("command", label.clone().into())]);
                let reset = shell.t("a11y-shortcut-reset", &[("command", label.into())]);
                let bar = bars(&update).0.expect("the bar");
                let (Some(c), Some(r)) = (
                    find(&update, Role::Button, Some(&change)),
                    find(&update, Role::Button, Some(&reset)),
                ) else {
                    wrong.push(format!("{at}: Change and Reset of a customised row"));
                    continue;
                };
                // Under Change at the same width in a narrow page, beside
                // it otherwise. The headless context spells modifiers out,
                // like Windows and Linux (Ctrl+Shift+PageDown), and there
                // Hungarian stacks at 960 pt too, which keeps its longest
                // names to two lines.
                let narrow = size.x < 600.0;
                let stacked = narrow || locale == "hu-HU";
                let placed = if stacked {
                    r.y0 >= c.y1 && (r.x0 - c.x0).abs() < 0.5 && (r.x1 - c.x1).abs() < 0.5
                } else {
                    r.x1 <= c.x0 && (r.y0 - c.y0).abs() < 0.5
                };
                if !placed || (c.x1 - search.x1).abs() > 0.5 || r.y1 > bar.y1 - 10.0 + 0.5 {
                    wrong.push(format!("{at}: Change {c:?}, Reset {r:?}, page {bar:?}"));
                }
                // PM decision on PR #469: at 960 pt names wrap to two lines
                // at most; at 560 pt more lines of a long name are accepted
                // (the narrow edge case; keys wrapping in every row would
                // be worse). At any size names break only between words or
                // after a hyphen, shortcuts only after "+", and every row's
                // text stays in its own cell.
                let label_at = |text: &str| {
                    update
                        .nodes
                        .iter()
                        .filter(|(_, n)| n.role() == Role::Label && n.value() == Some(text))
                        .filter_map(|(_, n)| n.bounds())
                        .find(|b| b.x0 >= search.x0 - 0.5)
                };
                let body = egui::TextStyle::Body.resolve(&ctx.global_style());
                let line = ctx.fonts_mut(|f| {
                    f.layout_no_wrap("Ag".into(), body.clone(), egui::Color32::PLACEHOLDER)
                        .size()
                        .y
                });
                let mut prev: Option<(egui::accesskit::Rect, egui::accesskit::Rect)> = None;
                for &a in &rows {
                    let name = shell.t(a.label_id(), &[]);
                    let name = name.trim_end_matches('…').to_owned();
                    let keys = a
                        .shortcut(&shell.settings.keymap)
                        .map(|k| ctx.format_shortcut(&k))
                        .unwrap_or_default();
                    let change_name = if keys.is_empty() {
                        shell.t("a11y-shortcut-change", &[("command", name.clone().into())])
                    } else {
                        shell.t(
                            "a11y-shortcut-change-current",
                            &[
                                ("command", name.clone().into()),
                                ("keys", keys.clone().into()),
                            ],
                        )
                    };
                    let (Some(n), Some(c)) = (
                        label_at(&name),
                        find(&update, Role::Button, Some(&change_name)),
                    ) else {
                        wrong.push(format!("{at}: row {name} not found"));
                        continue;
                    };
                    if !narrow && n.height() > 2.0 * f64::from(line) + 0.5 {
                        wrong.push(format!(
                            "{at}: {name} is {} tall, one line {line}",
                            n.height()
                        ));
                    }
                    // Laid out at the column's width: each line ends at a
                    // break point, and nothing is wider than the column.
                    let breaks_well = |text: &str, w: f64, style: egui::TextStyle, after: char| {
                        let font = style.resolve(&ctx.global_style());
                        let g = ctx.fonts_mut(|f| {
                            f.layout(text.to_owned(), font, egui::Color32::PLACEHOLDER, w as f32)
                        });
                        let chars: Vec<char> = text.chars().collect();
                        let mut i: usize = 0;
                        let mut ok = g.size().x <= w as f32 + 0.5;
                        for row in &g.rows[..g.rows.len().saturating_sub(1)] {
                            i += row.char_count_including_newline().0;
                            let before = chars.get(i.wrapping_sub(1));
                            let next = chars.get(i);
                            ok &= before.is_some_and(|c| c.is_whitespace() || *c == after)
                                || next.is_some_and(|c| c.is_whitespace());
                        }
                        ok
                    };
                    if !breaks_well(&name, n.width(), egui::TextStyle::Body, '-') {
                        wrong.push(format!(
                            "{at}: {name} breaks inside a word at {}",
                            n.width()
                        ));
                    }
                    // In its cell: the name ends before the keys, the keys
                    // before the buttons; rows do not overlap.
                    let right = if keys.is_empty() {
                        c.x0
                    } else {
                        let Some(k) = label_at(&keys) else {
                            wrong.push(format!("{at}: keys {keys} not found"));
                            continue;
                        };
                        if !breaks_well(&keys, k.width(), egui::TextStyle::Monospace, '+') {
                            wrong.push(format!("{at}: {keys} breaks inside a key"));
                        }
                        if k.x1 > c.x0 + 0.5 || k.x0 < n.x1 - 0.5 {
                            wrong.push(format!("{at}: keys {k:?} overlap {n:?} or {c:?}"));
                        }
                        k.x0
                    };
                    if n.x1 > right + 0.5 {
                        wrong.push(format!("{at}: {name} {n:?} runs into {right}"));
                    }
                    if let Some((pn, pc)) = prev
                        && (n.y0 < pn.y1 - 0.5 || c.y0 < pc.y1 - 0.5)
                        && n.y0 > pn.y0
                    {
                        wrong.push(format!("{at}: {name} overlaps the row above"));
                    }
                    prev = Some((n, c));
                }
                // Tab from the top of the list reaches both buttons in the
                // order they are on screen and scrolls each into view.
                let id_of = |u: &egui::accesskit::TreeUpdate, name: &str| {
                    u.nodes
                        .iter()
                        .find(|(_, n)| n.role() == Role::Button && n.label() == Some(name))
                        .map(|(id, _)| *id)
                };
                let order = if stacked {
                    [change.clone(), reset.clone()]
                } else {
                    [reset.clone(), change.clone()]
                };
                let up = egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: egui::vec2(0.0, 1.0e5),
                    phase: egui::TouchPhase::Move,
                    modifiers: egui::Modifiers::NONE,
                    source: egui::MouseWheelSource::Wheel,
                };
                step(&mut shell, vec![egui::Event::PointerMoved(over), up]);
                shell.settings_focus = true;
                for _ in 0..3 {
                    step(&mut shell, Vec::new());
                }
                let tab = egui::Event::Key {
                    key: egui::Key::Tab,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: egui::Modifiers::NONE,
                };
                let mut next = 0;
                for _ in 0..400 {
                    let (u, _) = step(&mut shell, vec![tab.clone()]);
                    if id_of(&u, &order[next]) == Some(u.focus) {
                        let mut u = u;
                        for _ in 0..6 {
                            u = step(&mut shell, Vec::new()).0;
                        }
                        let b = find(&u, Role::Button, Some(&order[next])).unwrap();
                        let bar = bars(&u).0.expect("the bar");
                        if b.y0 < bar.y0 - 0.5 || b.y1 > bar.y1 + 0.5 {
                            wrong.push(format!("{at}: Tab to {} left it at {b:?}", order[next]));
                        }
                        next += 1;
                        if next == order.len() {
                            break;
                        }
                    } else if order[next..]
                        .iter()
                        .skip(1)
                        .any(|n| id_of(&u, n) == Some(u.focus))
                    {
                        wrong.push(format!("{at}: Tab out of order"));
                        break;
                    }
                }
                if next < order.len() {
                    wrong.push(format!("{at}: Tab did not reach {}", order[next]));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// "Match system" follows the system's contrast setting (#190, #246).
    #[test]
    fn match_system_follows_system_contrast() {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut shell = shell();
        shell.os_high_contrast = true;
        // Off Windows the appearance picks the variant (#246); on Windows
        // the high-contrast scheme does.
        if !cfg!(windows) {
            frame(&ctx, &mut shell, Some(egui::Theme::Dark));
            assert_eq!(shell.system_high_contrast(&ctx), Some(egui::Theme::Dark));
            frame(&ctx, &mut shell, Some(egui::Theme::Light));
            assert_eq!(shell.system_high_contrast(&ctx), Some(egui::Theme::Light));
        }
        shell.settings.theme = ThemeChoice::Light;
        frame(&ctx, &mut shell, Some(egui::Theme::Dark));
        assert_eq!(
            shell.system_high_contrast(&ctx),
            None,
            "an explicit choice wins"
        );
    }
}

#[cfg(test)]
mod ui_font_tests {
    use super::*;

    /// Every letter and digit of every interface language has a glyph in the
    /// fonts that language gets before any system fallback (#185): the
    /// built-in fonts and the system interface font for all, plus the CJK
    /// font for ja, ko and zh (skipped, and said so, where it is missing).
    #[test]
    fn every_language_renders_without_missing_glyphs() {
        for tag in text3_i18n::tags() {
            let source = text3_i18n::source(tag).unwrap();
            let chars: std::collections::BTreeSet<char> = source
                .lines()
                .filter(|l| !l.trim_start().starts_with('#'))
                .map(|l| l.split_once(" = ").map_or(l, |(_, v)| v))
                .flat_map(str::chars)
                // Letters and digits: the scripts. Symbols such as "●"
                // may come from the system font fallback at run time.
                .filter(|c| c.is_alphanumeric())
                .collect();
            let cjk = ["ja", "ko", "zh"].iter().any(|p| tag.starts_with(p));
            let ui = UiFonts {
                ui: text3_app::fonts::ui_face(),
                cjk: text3_app::fonts::cjk_face(tag),
                cjk_more: cjk_more(tag, text3_app::fonts::cjk_face(tag).as_ref()),
            };
            if cjk && ui.cjk.is_none() {
                eprintln!("{tag}: skipped, no CJK system font on this machine");
                continue;
            }
            let ctx = egui::Context::default();
            apply_editor_font(&ctx, None, &ui);
            let mut out = ctx.run_ui(egui::RawInput::default(), |_| {});
            out.textures_delta.clear();
            let font = egui::FontId::proportional(14.0);
            let missing: String =
                ctx.fonts_mut(|f| chars.iter().filter(|c| !f.has_glyph(&font, **c)).collect());
            if !missing.is_empty() && ui.ui.is_none() {
                // No system interface font here (a bare CI image): these
                // come from the system font fallback at run time.
                eprintln!("{tag}: skipped, no system interface font for {missing:?}");
                continue;
            }
            assert!(missing.is_empty(), "{tag}: no glyph for {missing:?}");
        }
    }
}

/// A grouped picker's filter and highlighted row (#198, #362).
#[derive(Debug, Default)]
struct PickState {
    query: String,
    highlight: usize,
    /// The list was open last frame (a new opening resets the filter).
    open: bool,
}

struct FontPickLabels<'a> {
    /// The drop-down's accessible name ("Font").
    name: String,
    default: String,
    filter: String,
    none: String,
    count: &'a dyn Fn(usize) -> String,
}

/// Whether `name` matches `query`: case and spaces ignored, so
/// "jetbrainsmono" finds "JetBrains Mono".
fn font_matches(name: &str, query: &str) -> bool {
    let norm = |t: &str| -> String {
        t.chars()
            .filter(|c| !c.is_whitespace())
            .flat_map(char::to_lowercase)
            .collect()
    };
    norm(name).contains(&norm(query))
}

/// What the Theme picker chooses (#190, #362): a Text³ theme, or a
/// colour theme that overrides it.
#[derive(Debug, Clone, PartialEq)]
enum ThemePick {
    Builtin(ThemeChoice),
    Color(String),
}

/// The Theme picker's rows: the Text³ themes, the bundled themes in
/// THEMES.md order, then the user's own, each group after a separator.
fn theme_rows(
    themes: &[crate::themes::ThemeEntry],
    l: &dyn Fn(&str) -> String,
) -> Vec<PickRow<ThemePick>> {
    let builtin: [(ThemeChoice, &str, Option<&'static theme::Palette>); 5] = [
        (ThemeChoice::System, "settings-theme-system", None),
        (
            ThemeChoice::Light,
            "settings-theme-light",
            Some(&theme::LIGHT),
        ),
        (ThemeChoice::Dark, "settings-theme-dark", Some(&theme::DARK)),
        (
            ThemeChoice::HighContrastLight,
            "settings-theme-high-contrast-light",
            Some(&theme::LIGHT_HIGH_CONTRAST),
        ),
        (
            ThemeChoice::HighContrast,
            "settings-theme-high-contrast",
            Some(&theme::HIGH_CONTRAST),
        ),
    ];
    let mut rows: Vec<PickRow<ThemePick>> = builtin
        .into_iter()
        .map(|(v, id, swatch)| PickRow {
            value: ThemePick::Builtin(v),
            label: l(id),
            group: 0,
            swatch,
        })
        .collect();
    rows.extend(themes.iter().map(|t| PickRow {
        value: ThemePick::Color(t.id.clone()),
        label: t.name.clone(),
        group: if t.id.starts_with("user:") { 2 } else { 1 },
        swatch: Some(t.palette),
    }));
    rows
}

/// Settings › Appearance's one preview (#362): a line of code in the
/// chosen font and size, in the chosen theme's colours (Settings apply
/// the theme live), cut at the frame's width so a large size does not
/// widen the page. Not a Tab stop.
fn font_preview(ui: &mut egui::Ui, size: f32) {
    let p = theme::palette(ui.ctx());
    let font = egui::FontId::monospace(size);
    let x = &p.syntax;
    let mut job = egui::text::LayoutJob::default();
    for (t, c) in [
        ("fn", x.keyword),
        (" ", p.text),
        ("main", x.function),
        ("() { ", p.text),
        ("let", x.keyword),
        (" 0O = ", p.text),
        ("1", x.number),
        ("lI; } ", p.text),
        ("// äö → ≠", x.comment),
    ] {
        job.append(t, 0.0, egui::TextFormat::simple(font.clone(), c));
    }
    egui::Frame::new()
        .fill(p.canvas)
        .stroke(egui::Stroke::new(
            if p.high_contrast { 2.0 } else { 1.0 },
            p.control,
        ))
        .inner_margin(8)
        .corner_radius(ui.visuals().widgets.inactive.corner_radius)
        .show(ui, |ui| {
            let w = ui.available_width();
            ui.set_width(w);
            job.wrap = egui::text::TextWrapping::truncate_at_width(w);
            let galley = ui.fonts_mut(|f| f.layout_job(job));
            let (rect, _) = ui.allocate_exact_size(galley.size(), egui::Sense::hover());
            ui.painter().galley(rect.min, galley, p.text);
        });
}

/// One row of a [`grouped_picker`].
struct PickRow<V> {
    value: V,
    label: String,
    /// Rows of one group follow each other; a separator divides groups.
    group: u8,
    /// A colour sample drawn right of the name (themes).
    swatch: Option<&'static theme::Palette>,
}

/// A theme's colours as a 54×16 sample: its canvas with text, keyword,
/// string and function dots, edged in the current `control` colour so a
/// light sample shows on a light list. Decorative: no AccessKit node.
fn theme_swatch(ui: &egui::Ui, rect: egui::Rect, p: &theme::Palette) {
    let painter = ui.painter();
    painter.rect_filled(rect, 3.0, p.canvas);
    painter.rect_stroke(
        rect,
        3.0,
        egui::Stroke::new(1.0, theme::palette(ui.ctx()).control),
        egui::StrokeKind::Inside,
    );
    for (i, c) in [p.text, p.syntax.keyword, p.syntax.string, p.syntax.function]
        .into_iter()
        .enumerate()
    {
        let x = rect.left() + 6.0 + i as f32 * 12.0;
        painter.circle_filled(egui::pos2(x, rect.center().y), 4.0, c);
    }
}

/// Settings › Appearance › Font (#198, #362): the font rows (Default,
/// recommended, others) in a [`grouped_picker`] with a filter field.
fn font_picker(
    ui: &mut egui::Ui,
    current: String,
    list: &text3_app::fonts::FontList,
    chosen: &mut Option<String>,
    pick: &mut PickState,
    labels: &FontPickLabels<'_>,
) -> egui::Response {
    let row = |value: Option<String>, label: String, group| PickRow {
        value,
        label,
        group,
        swatch: None,
    };
    let mut rows = vec![row(None, labels.default.clone(), 0)];
    rows.extend(
        list.recommended
            .iter()
            .map(|f| row(Some(f.clone()), f.clone(), 0)),
    );
    rows.extend(
        list.others
            .iter()
            .map(|f| row(Some(f.clone()), f.clone(), 1)),
    );
    grouped_picker(
        ui,
        "settings-font",
        &labels.name,
        current,
        &rows,
        chosen,
        pick,
        Some(labels),
    )
}

/// A drop-down of grouped rows (#198, #362), optionally starting with a
/// filter field. Typing keeps the matching rows in order; Up/Down move the
/// highlight, Return or a click picks it (so browsing does not apply
/// each row), Escape closes the list only. The drop-down is named `name`.
#[allow(clippy::too_many_arguments)]
fn grouped_picker<V: PartialEq + Clone>(
    ui: &mut egui::Ui,
    id_salt: &str,
    name: &str,
    current: String,
    rows: &[PickRow<V>],
    chosen: &mut V,
    pick: &mut PickState,
    filter: Option<&FontPickLabels<'_>>,
) -> egui::Response {
    // While the list is open, Return picks and Space does nothing: taken
    // before the drop-down's button sees them as a click that would close
    // the list (it keeps the focus when there is no filter field).
    let enter = pick.open
        && ui.input_mut(|i| {
            if filter.is_none() {
                i.consume_key(egui::Modifiers::NONE, egui::Key::Space);
            }
            i.consume_key(egui::Modifiers::NONE, egui::Key::Enter)
        });
    // 240 px, or the rest of the row in a narrow main window (#445), where
    // a long name is cut with "…" (its whole name is the value read out);
    // the full width in a grid's sizing pass, which offers only a guess.
    let width = if ui.is_sizing_pass() {
        240.0
    } else {
        ui.available_width().clamp(120.0, 240.0)
    };
    let hint = current.clone();
    let r = egui::ComboBox::from_id_salt(id_salt)
        .selected_text(current)
        .width(width)
        .truncate()
        .height(320.0)
        .show_ui(ui, |ui| {
            let opened = !pick.open;
            if opened {
                pick.query.clear();
                pick.highlight = rows.iter().position(|r| r.value == *chosen).unwrap_or(0);
            }
            // Escape closes the list and goes no further (not Settings).
            if ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
                ui.close();
                return;
            }
            let field = filter.map(|labels| {
                let field = ui.add(
                    egui::TextEdit::singleline(&mut pick.query)
                        .hint_text(labels.filter.as_str())
                        .desired_width(f32::INFINITY),
                );
                if opened {
                    field.request_focus();
                }
                field
            });
            let shown: Vec<usize> = (0..rows.len())
                .filter(|&i| font_matches(&rows[i].label, &pick.query))
                .collect();
            if let (Some(field), Some(labels)) = (&field, filter) {
                // Named, with the number of matches as its description.
                let count = (labels.count)(shown.len());
                let name = labels.filter.clone();
                ui.ctx().accesskit_node_builder(field.id, |n| {
                    n.set_label(name);
                    n.set_description(count);
                });
            }
            // The highlight is a position in `shown`.
            let mut at = shown.iter().position(|&i| i == pick.highlight);
            if field.as_ref().is_some_and(egui::Response::changed) || at.is_none() {
                at = (!shown.is_empty()).then_some(0);
            }
            let (down, up) = ui.input_mut(|i| {
                use egui::{Key, Modifiers as M};
                (
                    i.consume_key(M::NONE, Key::ArrowDown),
                    i.consume_key(M::NONE, Key::ArrowUp),
                )
            });
            let mut scroll = opened;
            if let Some(a) = at.as_mut() {
                if down && *a + 1 < shown.len() {
                    *a += 1;
                    scroll = true;
                }
                if up && *a > 0 {
                    *a -= 1;
                    scroll = true;
                }
            }
            if let Some(field) = &field
                && (down || up || enter)
            {
                field.request_focus();
            }
            pick.highlight = at.map_or(usize::MAX, |a| shown[a]);
            if enter && let Some(a) = at {
                *chosen = rows[shown[a]].value.clone();
                ui.close();
                return;
            }
            if shown.is_empty()
                && let Some(labels) = filter
            {
                let p = theme::palette(ui.ctx());
                ui.colored_label(p.muted, &labels.none);
            }
            let mut last_group = None;
            for (k, &i) in shown.iter().enumerate() {
                let row = &rows[i];
                if last_group.is_some_and(|g| g != row.group) {
                    ui.separator();
                }
                last_group = Some(row.group);
                let selected = at == Some(k);
                let r = match row.swatch {
                    None => ui.selectable_label(selected, &row.label),
                    Some(p) => {
                        let swatch = egui::Atom::paint(egui::vec2(54.0, 16.0), move |ui, a| {
                            theme_swatch(ui, a.rect, p);
                        });
                        ui.add(egui::Button::selectable(
                            selected,
                            (row.label.as_str(), egui::Atom::grow(), swatch),
                        ))
                    }
                };
                if scroll && selected {
                    r.scroll_to_me(Some(egui::Align::Center));
                }
                if r.clicked() {
                    *chosen = row.value.clone();
                    ui.close();
                }
            }
        });
    pick.open = r.inner.is_some();
    let r = r.response;
    if pick.open && filter.is_none() && r.has_focus() {
        // No filter field to hold the focus: the arrows move the
        // highlight, not the focus to the next control.
        ui.memory_mut(|m| {
            m.set_focus_lock_filter(
                r.id,
                egui::EventFilter {
                    vertical_arrows: true,
                    escape: true,
                    ..Default::default()
                },
            );
        });
    }
    let name = name.to_owned();
    ui.ctx().accesskit_node_builder(r.id, |n| n.set_label(name));
    cut_hint(ui, r, &hint)
}

#[cfg(test)]
mod font_pick_tests {
    use super::*;

    #[test]
    fn matching_ignores_case_and_spaces() {
        assert!(font_matches("JetBrains Mono", "jetbrainsmono"));
        assert!(font_matches("JetBrains Mono", "Brains m"));
        assert!(!font_matches("Fira Code", "mono"));
        assert!(font_matches("Anything", ""));
    }

    /// Open the list, type "fira", press Return: Fira Code is chosen, and
    /// the filter field is named with the match count (#198).
    #[test]
    fn type_and_return_picks_the_first_match() {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let list = text3_app::fonts::FontList {
            recommended: vec!["JetBrains Mono".into(), "Fira Code".into()],
            others: vec!["Menlo".into()],
        };
        let mut chosen: Option<String> = None;
        let mut pick = PickState::default();
        let count = |n: usize| format!("{n} fonts");
        let labels = FontPickLabels {
            name: "Font".into(),
            default: "Built-in monospace".into(),
            filter: "Filter fonts".into(),
            none: "No matching fonts".into(),
            count: &count,
        };
        let mut rect = egui::Rect::NOTHING;
        let mut last = None;
        let step = |events: Vec<egui::Event>,
                    chosen: &mut Option<String>,
                    pick: &mut PickState,
                    rect: &mut egui::Rect| {
            let input = egui::RawInput {
                events,
                ..Default::default()
            };
            let mut out = ctx.run_ui(input, |ui| {
                *rect = font_picker(
                    ui,
                    "Built-in monospace".into(),
                    &list,
                    chosen,
                    pick,
                    &labels,
                )
                .rect;
            });
            out.textures_delta.clear();
            out.platform_output.accesskit_update
        };
        step(Vec::new(), &mut chosen, &mut pick, &mut rect);
        let at = rect.center();
        let button = |pressed| egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        step(
            vec![egui::Event::PointerMoved(at)],
            &mut chosen,
            &mut pick,
            &mut rect,
        );
        step(vec![button(true)], &mut chosen, &mut pick, &mut rect);
        step(vec![button(false)], &mut chosen, &mut pick, &mut rect);
        step(Vec::new(), &mut chosen, &mut pick, &mut rect);
        assert!(pick.open, "the list is open");
        step(
            vec![egui::Event::Text("fira".into())],
            &mut chosen,
            &mut pick,
            &mut rect,
        );
        for _ in 0..2 {
            last = step(Vec::new(), &mut chosen, &mut pick, &mut rect);
        }
        let update = last.expect("accesskit");
        let field = update
            .nodes
            .iter()
            .find(|(_, n)| n.label() == Some("Filter fonts"))
            .map(|(_, n)| n)
            .expect("the named filter field");
        assert_eq!(field.description(), Some("1 fonts"));
        let enter = egui::Event::Key {
            key: egui::Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        step(vec![enter], &mut chosen, &mut pick, &mut rect);
        assert_eq!(chosen.as_deref(), Some("Fira Code"));
    }
}

#[cfg(test)]
mod insert_at_cursors_tests {
    use super::*;

    /// Insert Text or Numbers puts a sequence at three cursors in one step,
    /// and its note says how the input is read (Column Editor, roadmap).
    #[test]
    fn numbers_at_three_cursors() {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut s = Shell::new(
            Workspace::new(None),
            Localizer::new(&["en-US"]).unwrap(),
            Vec::new(),
            0,
            None,
            Settings::default(),
            None,
        );
        s.editor_mut().replace_range(0..0, "a\nb\nc");
        s.editor_mut().select(0..0);
        s.dispatch(MenuAction::AddCursorBelow, &ctx);
        s.dispatch(MenuAction::AddCursorBelow, &ctx);
        assert_eq!(s.editor().selections().len(), 3);
        assert_eq!(
            s.insert_at_cursors_note("001", 3),
            "Inserts 001, 002, 003 at 3 cursors"
        );
        assert_eq!(s.insert_at_cursors_note("'7", 1), "Inserts “7” at 1 cursor");
        assert!(
            s.insert_at_cursors_note("2-1", 4)
                .starts_with("The sequence goes below 0 at cursor 4.")
        );
        s.dispatch(MenuAction::InsertAtCursors, &ctx);
        let frame = |s: &mut Shell, events: Vec<egui::Event>| {
            let input = egui::RawInput {
                events,
                ..Default::default()
            };
            let mut out = ctx.run_ui(input, |ui| {
                let ctx = ui.ctx().clone();
                s.goto_palette(&ctx);
            });
            out.textures_delta.clear();
            out.platform_output.accesskit_update
        };
        frame(&mut s, Vec::new());
        frame(&mut s, vec![egui::Event::Text("001".into())]);
        let update = frame(&mut s, Vec::new()).expect("accesskit");
        let hint = s.t("insert-at-cursors-hint", &[]);
        let field = update
            .nodes
            .iter()
            .find(|(_, n)| n.label() == Some(hint.as_str()))
            .map(|(_, n)| n)
            .expect("the field is named by its hint");
        assert_eq!(
            field.description(),
            Some("Inserts 001, 002, 003 at 3 cursors")
        );
        let enter = egui::Event::Key {
            key: egui::Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        frame(&mut s, vec![enter]);
        assert_eq!(s.editor().document().rope().to_string(), "001a\n002b\n003c");
        assert!(s.editor_mut().document().can_undo());
    }
}

#[cfg(test)]
mod markdown_command_tests {
    use super::*;

    /// Edit › Markdown formats Markdown source, and does nothing in other
    /// files (its shortcuts insert nothing there).
    #[test]
    fn bold_in_markdown_only() {
        let ctx = egui::Context::default();
        let dir = tempfile::tempdir().unwrap();
        let md = dir.path().join("a.md");
        let txt = dir.path().join("a.txt");
        std::fs::write(&md, "a word\n").unwrap();
        std::fs::write(&txt, "a word\n").unwrap();
        let mut s = Shell::new(
            Workspace::new(None),
            Localizer::new(&["en-US"]).unwrap(),
            Vec::new(),
            0,
            None,
            Settings::default(),
            None,
        );
        s.open(&md);
        s.editor_mut().select(3..3);
        s.dispatch(MenuAction::MdBold, &ctx);
        assert_eq!(s.editor().document().rope().to_string(), "a **word**\n");
        s.dispatch(MenuAction::MdHeading, &ctx);
        assert_eq!(s.editor().document().rope().to_string(), "# a **word**\n");
        assert_eq!(
            s.status.as_ref().map(|m| m.0.as_str()),
            Some("Heading level 1.")
        );
        s.open(&txt);
        assert!(!s.enabled(MenuAction::MdBold));
        s.dispatch(MenuAction::MdBold, &ctx);
        assert_eq!(s.editor().document().rope().to_string(), "a word\n");
    }

    /// A 200 KiB Markdown file, above the old 64 KiB limit, opens with the
    /// preview beside it; one of 300 KiB opens as the source (#436).
    #[test]
    fn markdown_up_to_256_kib_opens_split() {
        let dir = tempfile::tempdir().unwrap();
        let mut s = md_shell();
        for (kib, split) in [(200, true), (300, false)] {
            let path = dir.path().join(format!("{kib}.md"));
            std::fs::write(&path, "word ".repeat(kib * 1024 / 5)).unwrap();
            s.open(&path);
            let id = s.ws.active().id;
            let want = if split {
                PaneContent::EditorAndPreview
            } else {
                PaneContent::Editor
            };
            assert_eq!(s.pane_mode(id, Some(1200.0)), want, "{kib} KiB");
        }
    }

    /// Files in the new default range (#436) open in Split and their edits
    /// are parsed on the worker: the frame of an edit still shows the last
    /// model, a later one the edit.
    #[test]
    fn split_markdown_up_to_the_limit_parses_edits_in_the_background() {
        let ctx = egui::Context::default();
        let dir = tempfile::tempdir().unwrap();
        let mut s = md_shell();
        for kib in [100, 200, 250] {
            let path = dir.path().join(format!("{kib}.md"));
            let section = "## Section\n\nSome *text* and a [link](https://example.org).\n\n";
            let text = section.repeat(kib * 1024 / section.len());
            assert!(text.len() <= DEFAULT_SPLIT_MAX_BYTES);
            std::fs::write(&path, &text).unwrap();
            s.open(&path);
            let id = s.ws.active().id;
            assert_eq!(s.pane_mode(id, Some(1200.0)), PaneContent::EditorAndPreview);
            let current = |s: &Shell| {
                let rev = s.ws.active().editor.document().revision();
                s.md_cache.get(&id).is_some_and(|m| m.0 == rev)
            };
            let until_current = |s: &mut Shell| {
                let start = std::time::Instant::now();
                while !current(s) {
                    assert!(start.elapsed().as_secs() < 20, "{kib} KiB: no model");
                    draw_pane(s, &ctx, 1200.0);
                    std::thread::sleep(std::time::Duration::from_millis(2));
                }
                draw_pane(s, &ctx, 1200.0);
            };
            until_current(&mut s);
            s.editor_mut().replace_range(0..0, "# Edited\n\n");
            draw_pane(&mut s, &ctx, 1200.0);
            assert!(!current(&s), "{kib} KiB: parsed on the UI thread");
            until_current(&mut s);
            assert!(
                matches!(
                    &*s.md_cache[&id].1[0].kind,
                    text3_markdown::BlockKind::Heading { level: 1, .. }
                ),
                "{kib} KiB: the edit is not in the model"
            );
            assert_eq!(s.pane_mode(id, Some(1200.0)), PaneContent::EditorAndPreview);
        }
    }

    /// Markdown opens with source and preview side by side (#364); other
    /// files, new tabs and Markdown above `DEFAULT_SPLIT_MAX_BYTES` show
    /// the editor, and a mode picked for a tab stays.
    #[test]
    fn markdown_opens_split_unless_picked_or_too_large() {
        let ctx = egui::Context::default();
        let dir = tempfile::tempdir().unwrap();
        let md = dir.path().join("a.markdown");
        let txt = dir.path().join("a.txt");
        let big = dir.path().join("big.md");
        std::fs::write(&md, "# Title\n").unwrap();
        std::fs::write(&txt, "# Title\n").unwrap();
        std::fs::write(&big, "a\n".repeat(DEFAULT_SPLIT_MAX_BYTES / 2 + 1)).unwrap();
        let mut s = Shell::new(
            Workspace::new(None),
            Localizer::new(&["en-US"]).unwrap(),
            Vec::new(),
            0,
            None,
            Settings::default(),
            None,
        );
        let untitled = s.ws.active().id;
        assert_eq!(s.pane_mode(untitled, None), PaneContent::Editor);
        s.open(&md);
        let id = s.ws.active().id;
        assert_eq!(s.pane_mode(id, Some(1200.0)), PaneContent::EditorAndPreview);
        assert!(s.item_state(MenuAction::MarkdownSplit).checked);
        // Too narrow for two columns: the source until it is wider.
        assert_eq!(s.pane_mode(id, Some(500.0)), PaneContent::Editor);
        s.dispatch(MenuAction::MarkdownSource, &ctx);
        assert_eq!(s.pane_mode(id, Some(1200.0)), PaneContent::Editor);
        assert!(s.item_state(MenuAction::MarkdownSource).checked);
        s.open(&txt);
        assert_eq!(
            s.pane_mode(s.ws.active().id, Some(1200.0)),
            PaneContent::Editor
        );
        // The picked mode is still there on going back.
        s.open(&md);
        assert_eq!(s.ws.active().id, id);
        assert_eq!(s.pane_mode(id, Some(1200.0)), PaneContent::Editor);
        s.open(&big);
        let big_id = s.ws.active().id;
        assert_eq!(s.pane_mode(big_id, Some(1200.0)), PaneContent::Editor);
        // Picked explicitly, it is shown.
        s.dispatch(MenuAction::MarkdownSplit, &ctx);
        assert_eq!(
            s.pane_mode(big_id, Some(1200.0)),
            PaneContent::EditorAndPreview
        );
    }

    fn md_shell() -> Shell {
        Shell::new(
            Workspace::new(None),
            Localizer::new(&["en-US"]).unwrap(),
            Vec::new(),
            0,
            None,
            Settings::default(),
            None,
        )
    }

    /// Draws the active tab in one pane `width` points wide, in a window
    /// 1400 points wide (as with the sidebar or outline open).
    fn draw_pane(s: &mut Shell, ctx: &egui::Context, width: f32) {
        let id = s.ws.active().id;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1400.0, 600.0),
            )),
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| {
            ui.allocate_ui(egui::vec2(width, 600.0), |ui| {
                ui.set_max_width(width);
                s.pane_area(ui, id, 0);
            });
        });
        out.textures_delta.clear();
    }

    /// A Markdown file that grows past the split limit switches to the
    /// source and stays there when it shrinks back, so the preview does not
    /// turn off and on while editing at the limit; picking a mode clears it.
    #[test]
    fn markdown_past_the_split_limit_stays_source() {
        let ctx = egui::Context::default();
        let dir = tempfile::tempdir().unwrap();
        let md = dir.path().join("a.md");
        let body = "a\n".repeat(DEFAULT_SPLIT_MAX_BYTES / 2);
        std::fs::write(&md, &body).unwrap();
        let mut s = md_shell();
        s.open(&md);
        let id = s.ws.active().id;
        draw_pane(&mut s, &ctx, 1200.0);
        assert_eq!(s.pane_mode(id, Some(1200.0)), PaneContent::EditorAndPreview);
        let end = body.len();
        s.editor_mut().replace_range(end..end, "b");
        draw_pane(&mut s, &ctx, 1200.0);
        assert_eq!(s.pane_mode(id, Some(1200.0)), PaneContent::Editor);
        s.editor_mut().replace_range(end..end + 1, "");
        draw_pane(&mut s, &ctx, 1200.0);
        assert_eq!(s.pane_mode(id, Some(1200.0)), PaneContent::Editor);
        // Picking a mode wins and forgets it.
        s.dispatch(MenuAction::MarkdownSplit, &ctx);
        assert!(!s.md_auto_source.contains(&id));
        assert_eq!(s.pane_mode(id, Some(1200.0)), PaneContent::EditorAndPreview);
    }

    /// View › Markdown checks what the focused pane shows: the source in a
    /// pane too narrow for two columns, though the window is wide.
    #[test]
    fn markdown_check_mark_follows_a_narrow_pane() {
        let ctx = egui::Context::default();
        let dir = tempfile::tempdir().unwrap();
        let md = dir.path().join("a.md");
        std::fs::write(&md, "# Title\n").unwrap();
        let mut s = md_shell();
        s.open(&md);
        draw_pane(&mut s, &ctx, 500.0);
        assert!(s.item_state(MenuAction::MarkdownSource).checked);
        assert!(!s.item_state(MenuAction::MarkdownSplit).checked);
        // Two columns of 320 pt and the gap between them fit.
        let gap = ctx.global_style().spacing.item_spacing.x;
        draw_pane(&mut s, &ctx, 2.0 * MIN_MD_COLUMN + gap);
        assert!(s.item_state(MenuAction::MarkdownSplit).checked);
    }

    /// Saving a file as Markdown shows the preview beside it; saving
    /// Markdown as another type shows the editor alone.
    #[test]
    fn save_as_to_and_from_markdown() {
        let dir = tempfile::tempdir().unwrap();
        let txt = dir.path().join("a.txt");
        std::fs::write(&txt, "# Title\n").unwrap();
        let mut s = md_shell();
        s.open(&txt);
        let id = s.ws.active().id;
        assert_eq!(s.pane_mode(id, Some(1200.0)), PaneContent::Editor);
        let md = dir.path().join("a.md");
        assert!(matches!(s.editor_mut().save_as(&md), SaveOutcome::Saved));
        assert_eq!(s.pane_mode(id, Some(1200.0)), PaneContent::EditorAndPreview);
        let back = dir.path().join("b.txt");
        assert!(matches!(s.editor_mut().save_as(&back), SaveOutcome::Saved));
        assert_eq!(s.pane_mode(id, Some(1200.0)), PaneContent::Editor);
    }

    /// A tab's first preview waits a frame, so opening shows the text
    /// without the parse and layout; the next frame has it (#364).
    #[test]
    fn first_preview_of_a_tab_waits_one_frame() {
        let ctx = egui::Context::default();
        let dir = tempfile::tempdir().unwrap();
        let md = dir.path().join("a.md");
        std::fs::write(&md, "# Title\n\ntext\n").unwrap();
        let mut s = Shell::new(
            Workspace::new(None),
            Localizer::new(&["en-US"]).unwrap(),
            Vec::new(),
            0,
            None,
            Settings::default(),
            None,
        );
        s.open(&md);
        let id = s.ws.active().id;
        let frame = |s: &mut Shell| {
            let mut out = ctx.run_ui(egui::RawInput::default(), |ui| s.preview_area(ui, id, 0));
            out.textures_delta.clear();
            out.viewport_output
                .values()
                .any(|v| v.repaint_delay.is_zero())
        };
        assert!(frame(&mut s), "asks for the next frame");
        assert!(!s.md_cache.contains_key(&id));
        frame(&mut s);
        assert!(s.md_cache.contains_key(&id));
    }
}

#[cfg(test)]
mod bookmark_tests {
    use super::*;

    /// Toggle, Next with wrap-around, and a mark gone with its line.
    #[test]
    fn toggle_next_and_follow_edits() {
        let ctx = egui::Context::default();
        let mut s = Shell::new(
            Workspace::new(None),
            Localizer::new(&["en-US"]).unwrap(),
            Vec::new(),
            0,
            None,
            Settings::default(),
            None,
        );
        s.editor_mut().replace_range(0..0, "a\nb\nc\nd\n");
        s.editor_mut().go_to(1, 0);
        s.dispatch(MenuAction::ToggleBookmark, &ctx);
        assert_eq!(s.status.as_ref().unwrap().0, "Bookmark added on line 2.");
        s.editor_mut().go_to(3, 0);
        s.dispatch(MenuAction::ToggleBookmark, &ctx);
        s.dispatch(MenuAction::NextBookmark, &ctx);
        let line = |s: &Shell| {
            let ed = s.editor();
            ed.document()
                .rope()
                .char_to_line(ed.selections().primary().head)
        };
        assert_eq!(line(&s), 1, "wrapped to the first");
        assert_eq!(
            s.status.as_ref().unwrap().0,
            "Wrapped to the first bookmark."
        );
        // Delete line "b": its bookmark goes with it.
        s.editor_mut().replace_range(2..4, "");
        let tab = s.ws.active_mut();
        assert_eq!(tab.marks.lines(tab.editor.document()), [2]);
        s.dispatch(MenuAction::ClearBookmarks, &ctx);
        s.dispatch(MenuAction::NextBookmark, &ctx);
        assert_eq!(
            s.status.as_ref().unwrap().0,
            "This document has no bookmarks."
        );
    }
}

#[cfg(test)]
mod focus_mode_tests {
    use super::*;

    fn esc_frame(ctx: &egui::Context, s: &mut Shell) {
        let input = egui::RawInput {
            events: vec![egui::Event::Key {
                key: egui::Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }],
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| {
            let ctx = ui.ctx().clone();
            s.focus_mode_escape(&ctx);
        });
        out.textures_delta.clear();
    }

    /// Escape leaves distraction-free mode last: after the find bar and a
    /// selection; the menu item shows the state.
    #[test]
    fn escape_leaves_last() {
        let ctx = egui::Context::default();
        let mut s = Shell::new(
            Workspace::new(None),
            Localizer::new(&["en-US"]).unwrap(),
            Vec::new(),
            0,
            None,
            Settings::default(),
            None,
        );
        s.editor_mut().replace_range(0..0, "some text");
        s.dispatch(MenuAction::DistractionFree, &ctx);
        assert!(s.focus_mode.is_some());
        assert!(s.item_state(MenuAction::DistractionFree).checked);
        assert_eq!(
            s.status.as_ref().unwrap().0,
            "Distraction-free mode. Press Esc to leave."
        );
        s.find.open = true;
        esc_frame(&ctx, &mut s);
        assert!(s.focus_mode.is_some(), "the find bar takes Escape first");
        s.find.open = false;
        s.editor_mut().select(0..4);
        esc_frame(&ctx, &mut s);
        assert!(s.focus_mode.is_some(), "then the selection");
        assert!(s.editor().selections().primary().range().is_empty());
        esc_frame(&ctx, &mut s);
        assert!(s.focus_mode.is_none(), "then the mode");
        assert_eq!(s.status.as_ref().unwrap().0, "Distraction-free mode off");
    }
}

#[cfg(test)]
mod sidebar_tests {
    use super::*;
    use egui::accesskit::Role;

    fn key(k: egui::Key) -> egui::Event {
        egui::Event::Key {
            key: k,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }
    }

    struct H {
        s: Shell,
        ctx: egui::Context,
        t: f64,
    }

    impl H {
        fn frame(&mut self, events: Vec<egui::Event>) -> egui::accesskit::TreeUpdate {
            self.t += 0.05;
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(900.0, 600.0),
                )),
                time: Some(self.t),
                events,
                ..Default::default()
            };
            let s = &mut self.s;
            let mut out = self.ctx.run_ui(input, |ui| {
                s.sidebar_panel(ui);
            });
            out.textures_delta.clear();
            out.platform_output.accesskit_update.unwrap()
        }

        /// Frames until the listings are in.
        fn settle(&mut self) -> egui::accesskit::TreeUpdate {
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
            loop {
                self.frame(Vec::new());
                let busy = self
                    .s
                    .sidebar
                    .tree
                    .dirs
                    .values()
                    .any(|d| matches!(d, text3_app::foldertree::Dir::Loading { .. }));
                if !busy {
                    return self.frame(Vec::new());
                }
                assert!(std::time::Instant::now() < deadline, "listing");
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
        }
    }

    fn item<'a>(
        u: &'a egui::accesskit::TreeUpdate,
        name: &str,
    ) -> Option<&'a egui::accesskit::Node> {
        u.nodes
            .iter()
            .find(|(_, n)| n.role() == Role::TreeItem && n.label() == Some(name))
            .map(|(_, n)| n)
    }

    /// The sidebar is a tree with named items (level, expanded, selected),
    /// driven from the keyboard; Enter opens a file, Escape leaves.
    #[test]
    fn keyboard_and_accessibility() {
        let d = tempfile::tempdir().unwrap();
        std::fs::create_dir(d.path().join("src")).unwrap();
        std::fs::write(d.path().join("src/main.rs"), "fn main() {}\n").unwrap();
        std::fs::write(d.path().join("README.md"), "# hi\n").unwrap();
        let settings = Settings {
            sidebar_open: true,
            project_folder: Some(d.path().to_path_buf()),
            ..Settings::default()
        };
        let s = Shell::new(
            Workspace::new(None),
            Localizer::new(&["en-US"]).unwrap(),
            Vec::new(),
            0,
            None,
            settings,
            None,
        );
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut h = H { s, ctx, t: 0.0 };
        let u = h.settle();
        let tree = u
            .nodes
            .iter()
            .find(|(_, n)| n.role() == Role::Tree)
            .map(|(_, n)| n)
            .expect("a tree");
        let folder = d.path().file_name().unwrap().to_string_lossy().into_owned();
        assert_eq!(
            tree.label(),
            Some(format!("Folder sidebar: {folder}").as_str())
        );
        let src = item(&u, "src").expect("src row");
        assert_eq!(src.level(), Some(1));
        assert_eq!(src.is_expanded(), Some(false));
        assert!(item(&u, "README.md").is_some());
        // Focus the tree: the first row (src) is selected.
        h.s.sidebar.focus = true;
        h.frame(Vec::new());
        let u = h.frame(Vec::new());
        assert_eq!(item(&u, "src").unwrap().is_selected(), Some(true));
        // Right expands src; then its child is one level deeper.
        h.frame(vec![key(egui::Key::ArrowRight)]);
        let u = h.settle();
        assert_eq!(item(&u, "src").unwrap().is_expanded(), Some(true));
        assert_eq!(item(&u, "main.rs").unwrap().level(), Some(2));
        // Right again goes to the first child, Left back to the parent.
        h.frame(vec![key(egui::Key::ArrowRight)]);
        let u = h.frame(Vec::new());
        assert_eq!(item(&u, "main.rs").unwrap().is_selected(), Some(true));
        h.frame(vec![key(egui::Key::ArrowLeft)]);
        let u = h.frame(Vec::new());
        assert_eq!(item(&u, "src").unwrap().is_selected(), Some(true));
        // Down twice: README.md (after main.rs); Enter opens it.
        h.frame(vec![key(egui::Key::ArrowDown)]);
        h.frame(vec![key(egui::Key::ArrowDown)]);
        h.frame(vec![key(egui::Key::Enter)]);
        assert!(
            h.s.editor()
                .file()
                .is_some_and(|f| f.path.ends_with("README.md")),
            "Enter opens the file"
        );
        // Escape from the tree goes back to the editor, the sidebar stays.
        h.s.sidebar.focus = true;
        h.frame(Vec::new());
        h.frame(vec![key(egui::Key::Escape)]);
        assert!(h.s.settings.sidebar_open);
        assert_ne!(
            h.ctx.memory(|m| m.focused()),
            Some(crate::sidebar::tree_id())
        );
    }

    /// Without a folder: the empty state with Open Folder… (no listing).
    #[test]
    fn empty_state() {
        let settings = Settings {
            sidebar_open: true,
            ..Settings::default()
        };
        let s = Shell::new(
            Workspace::new(None),
            Localizer::new(&["en-US"]).unwrap(),
            Vec::new(),
            0,
            None,
            settings,
            None,
        );
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut h = H { s, ctx, t: 0.0 };
        h.frame(Vec::new());
        let u = h.frame(Vec::new());
        let has = |text: &str| {
            u.nodes
                .iter()
                .any(|(_, n)| n.label() == Some(text) || n.value() == Some(text))
        };
        assert!(has("No folder open"));
        assert!(has("Open Folder…"));
        assert!(h.s.sidebar.tree.dirs.is_empty());
    }
}

#[cfg(test)]
mod atlas_tests {
    use super::{ATLAS_SIDE_MAX, atlas_side};
    use eframe::egui;

    #[test]
    fn atlas_width_is_capped() {
        assert_eq!(atlas_side(16384), 4096);
        assert_eq!(atlas_side(8192), 4096);
        assert_eq!(atlas_side(4096), 4096);
        // A smaller GPU limit is kept.
        assert_eq!(atlas_side(2048), 2048);
    }

    /// How full the atlas is after a few frames of `glyphs` distinct glyphs
    /// near `size` points at 2×, with the GPU offering `gpu` px.
    fn fill_ratio(gpu: usize, size: f32, glyphs: usize) -> (f32, [usize; 2]) {
        let ctx = egui::Context::default();
        let mut input = egui::RawInput {
            max_texture_side: Some(atlas_side(gpu)),
            ..Default::default()
        };
        input
            .viewports
            .entry(egui::ViewportId::ROOT)
            .or_default()
            .native_pixels_per_point = Some(2.0);
        // The default fonts have no CJK, so distinct glyphs come from the
        // printable ASCII set at slightly different sizes. With sub-pixel
        // binning each takes up to four slots, about the area of one CJK
        // glyph (which is wider but never binned).
        let ascii: String = ('!'..='~').collect();
        let per_size = ascii.len();
        let mut ratio = 0.0;
        for _ in 0..3 {
            let mut out = ctx.run_ui(input.clone(), |ui| {
                for k in 0..glyphs.div_ceil(per_size) {
                    let font = egui::FontId::proportional(size - k as f32 * 0.05);
                    ui.label(egui::RichText::new(ascii.clone()).font(font));
                }
            });
            out.textures_delta.clear();
            ratio = ctx.fonts(|f| f.font_atlas_fill_ratio());
        }
        (ratio, ctx.fonts(|f| f.font_image_size()))
    }

    /// A 1512 x 982 pt window (a 14-inch laptop at 2×) filled with
    /// distinct glyphs at the largest font size (40 pt, 37 x 24 cells)
    /// fits the capped atlas without coming near the 80 % at which egui
    /// clears and rebuilds it (or overflowing, which garbles text).
    #[test]
    fn capped_atlas_holds_a_screen_of_large_glyphs() {
        let (ratio, size) = fill_ratio(16384, 40.0, 37 * 24);
        assert_eq!(size[0], ATLAS_SIDE_MAX);
        assert!(ratio < 0.4, "atlas {ratio:.2} full ({size:?})");
        // The same screen at the default size (14 pt, 108 x 70 cells).
        let (ratio, _) = fill_ratio(16384, 14.0, 108 * 70);
        assert!(ratio < 0.4, "atlas {ratio:.2} full at 14 pt");
    }
}

#[cfg(test)]
mod history_tests {
    use super::*;
    use text3_io::history::HistoryStore;

    fn shell_with(store: &HistoryStore) -> Shell {
        let mut shell = Shell::new(
            Workspace::new(None),
            Localizer::new(&["en-US"]).unwrap(),
            Vec::new(),
            0,
            None,
            Settings::default(),
            None,
        );
        shell.set_history(Some(store.clone()));
        shell
    }

    /// Wait for the history threads started so far.
    fn settle(shell: &mut Shell) {
        if let Some(job) = shell.history_job.take() {
            job.join().unwrap();
        }
        if let Some(job) = shell.purge_job.take() {
            job.join().unwrap().unwrap();
        }
    }

    fn contents(store: &HistoryStore, path: &Path) -> Vec<Vec<u8>> {
        let list = store.list(path).unwrap();
        list.iter().map(|v| v.read().unwrap()).collect()
    }

    /// Saving an opened file keeps the version it had when opened and the
    /// saved one; a second save adds one more (#367).
    #[test]
    fn save_then_history_lists_original_and_saved() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("notes.txt");
        let original = b"\xEF\xBB\xBFone\r\ntwo \xC3\xA4\r\n"; // BOM, CRLF
        std::fs::write(&path, original).unwrap();
        let store = HistoryStore::open(dir.path().join("History")).unwrap();
        let mut shell = shell_with(&store);
        shell.open(&path);
        assert!(
            store.list(&path).unwrap().is_empty(),
            "opening records nothing"
        );
        shell.editor_mut().execute(Command::Insert("A".into()));
        assert!(shell.save());
        let first = std::fs::read(&path).unwrap();
        shell.editor_mut().execute(Command::Insert("B".into()));
        // Saved again before the first record finished: order is kept.
        assert!(shell.save());
        settle(&mut shell);
        let second = std::fs::read(&path).unwrap();
        assert_eq!(
            contents(&store, &path),
            [second, first, original.to_vec()],
            "newest first, byte-exact"
        );
    }

    /// Overwriting after an external change keeps the external version.
    #[test]
    fn overwrite_keeps_external_change() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("notes.txt");
        std::fs::write(&path, "mine\n").unwrap();
        let store = HistoryStore::open(dir.path().join("History")).unwrap();
        let mut shell = shell_with(&store);
        shell.open(&path);
        shell.editor_mut().execute(Command::Insert("edit ".into()));
        std::fs::write(&path, "theirs, longer\n").unwrap();
        let outcome = shell.editor_mut().save();
        assert!(matches!(outcome, SaveOutcome::Conflict));
        let outcome = shell.editor_mut().save_overwrite();
        assert!(shell.handle_save(outcome));
        settle(&mut shell);
        assert_eq!(
            contents(&store, &path),
            [b"edit mine\n".to_vec(), b"theirs, longer\n".to_vec()]
        );
    }

    /// Save As over another existing file keeps that file's old contents
    /// in its own history.
    #[test]
    fn save_as_over_existing_file_keeps_it() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.txt");
        let other = dir.path().join("b.txt");
        std::fs::write(&path, "a\n").unwrap();
        std::fs::write(&other, "old b\n").unwrap();
        let store = HistoryStore::open(dir.path().join("History")).unwrap();
        let mut shell = shell_with(&store);
        shell.open(&path);
        let outcome = shell.editor_mut().save_as(&other);
        assert!(shell.handle_save(outcome));
        settle(&mut shell);
        assert_eq!(
            contents(&store, &other),
            [b"a\n".to_vec(), b"old b\n".to_vec()]
        );
        assert!(store.list(&path).unwrap().is_empty(), "a.txt was not saved");
    }

    /// A history thread that runs until `release` is dropped or sent to,
    /// standing in for a slow earlier record the next one queues behind.
    fn block_history(shell: &mut Shell) -> std::sync::mpsc::Sender<()> {
        let (release, wait) = std::sync::mpsc::channel::<()>();
        shell.history_job = Some(std::thread::spawn(move || {
            let _ = wait.recv();
        }));
        release
    }

    /// Saving and quitting at once still keeps the save in history: exit
    /// waits for the queued record (#384).
    #[test]
    fn exit_waits_for_queued_record() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("notes.txt");
        std::fs::write(&path, "before\n").unwrap();
        let store = HistoryStore::open(dir.path().join("History")).unwrap();
        let mut shell = shell_with(&store);
        shell.open(&path);
        let release = block_history(&mut shell);
        shell.editor_mut().execute(Command::Insert("after ".into()));
        assert!(shell.save());
        // The earlier record ends while quitting; exit waits for the
        // queued one behind it, whenever that is. The bound is far off so
        // a slow disk cannot end the wait first (#596); that it is bounded
        // is `exit_wait_for_history_is_bounded`.
        std::thread::spawn(move || release.send(()));
        let far = std::time::Duration::from_secs(120);
        assert!(shell.exit_by(far, None), "exit saw the records written");
        assert_eq!(
            contents(&store, &path),
            [b"after before\n".to_vec(), b"before\n".to_vec()]
        );
    }

    /// A clear cut off when the app last ended is finished at start, in
    /// the background, without a save.
    #[test]
    fn cut_off_clear_is_finished_at_start() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("notes.txt");
        let root = dir.path().join("History");
        let store = HistoryStore::open(&root).unwrap();
        store
            .record(&path, b"old", text3_io::history::Retention::default())
            .unwrap();
        let folders = || {
            std::fs::read_dir(&root)
                .unwrap()
                .filter(|e| e.as_ref().unwrap().file_name() != "clearing")
                .count()
        };
        assert_eq!(folders(), 1);
        std::thread::sleep(std::time::Duration::from_millis(50));
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::fs::create_dir_all(root.join("clearing")).unwrap();
        std::fs::write(root.join("clearing").join(format!("1-{now}")), b"").unwrap();
        let store = HistoryStore::open(&root).unwrap();
        let mut shell = shell_with(&store);
        settle(&mut shell);
        assert!(!store.purge_pending());
        assert_eq!(folders(), 0, "old version and marker deleted");
    }

    /// Waiting returns only once the history thread has ended.
    #[test]
    fn wait_for_history_waits_for_the_job_to_end() {
        use std::sync::atomic::{AtomicBool, Ordering};
        let dir = tempfile::tempdir().unwrap();
        let store = HistoryStore::open(dir.path().join("History")).unwrap();
        let mut shell = shell_with(&store);
        let (release, wait) = std::sync::mpsc::channel::<()>();
        let ended = std::sync::Arc::new(AtomicBool::new(false));
        let flag = ended.clone();
        shell.history_job = Some(std::thread::spawn(move || {
            let _ = wait.recv();
            flag.store(true, Ordering::SeqCst);
        }));
        std::thread::spawn(move || release.send(()));
        let far = std::time::Instant::now() + std::time::Duration::from_secs(30);
        assert!(shell.wait_for_history(far));
        assert!(ended.load(Ordering::SeqCst));
        assert!(shell.history_job.is_none());
    }

    /// The wait at exit is bounded: a stuck history thread does not keep
    /// the app from quitting.
    #[test]
    fn exit_wait_for_history_is_bounded() {
        let dir = tempfile::tempdir().unwrap();
        let store = HistoryStore::open(dir.path().join("History")).unwrap();
        let mut shell = shell_with(&store);
        let _release = block_history(&mut shell);
        let start = std::time::Instant::now();
        let done = shell.wait_for_history(start + std::time::Duration::from_millis(50));
        assert!(!done, "still running");
        assert!(start.elapsed() < std::time::Duration::from_secs(1));
        // Quitting too: the stuck thread is left behind, the app ends.
        let start = std::time::Instant::now();
        assert!(!shell.exit_by(std::time::Duration::from_millis(50), None));
        assert!(start.elapsed() < std::time::Duration::from_secs(1));
    }

    /// History gets the whole exit wait counted from the start of the
    /// exit, and at least 2 s more after a slow hot exit (#596).
    #[test]
    fn exit_deadline_keeps_a_minimum_after_hot_exit() {
        let start = std::time::Instant::now();
        let s = std::time::Duration::from_secs;
        let wait = HISTORY_EXIT_WAIT;
        assert_eq!(history_exit_deadline(start, start, wait), start + wait);
        assert_eq!(
            history_exit_deadline(start, start + s(1), wait),
            start + wait,
            "a quick hot exit: the deadline is unchanged"
        );
        assert_eq!(
            history_exit_deadline(start, start + s(30), wait),
            start + s(32),
            "hot exit took longer than the whole wait"
        );
        let short = std::time::Duration::from_millis(50);
        assert_eq!(
            history_exit_deadline(start, start + s(1), short),
            start + s(1) + short,
            "a shorter wait is not lengthened"
        );
    }

    /// Without a thread the record is written on the calling thread,
    /// after the earlier record it queues behind (#596).
    #[test]
    fn record_without_a_thread_is_written_in_order() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("notes.txt");
        std::fs::write(&path, "before\n").unwrap();
        let store = HistoryStore::open(dir.path().join("History")).unwrap();
        let mut shell = shell_with(&store);
        shell.open(&path);
        let release = block_history(&mut shell);
        std::thread::spawn(move || release.send(()));
        NO_HISTORY_THREADS.with(|f| f.set(true));
        shell.editor_mut().execute(Command::Insert("after ".into()));
        let saved = shell.save();
        NO_HISTORY_THREADS.with(|f| f.set(false));
        assert!(saved);
        assert!(shell.history_job.is_none(), "earlier record joined");
        assert_eq!(
            contents(&store, &path),
            [b"after before\n".to_vec(), b"before\n".to_vec()]
        );
    }

    /// The end of a Windows session waits no longer than its bound for a
    /// stuck history thread either (#603).
    #[test]
    fn end_session_wait_is_bounded() {
        let dir = tempfile::tempdir().unwrap();
        let store = HistoryStore::open(dir.path().join("History")).unwrap();
        let mut shell = shell_with(&store);
        let _release = block_history(&mut shell);
        let start = std::time::Instant::now();
        let until = start + std::time::Duration::from_millis(50);
        assert!(!shell.exit_by(END_SESSION_WAIT, Some(until)));
        assert!(start.elapsed() < std::time::Duration::from_secs(1));
    }

    /// Records still queued when history is cleared do not come back
    /// after it, and saves made after clearing are kept (#384).
    #[test]
    fn purge_drops_queued_records_and_keeps_later_ones() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("notes.txt");
        std::fs::write(&path, "one\n").unwrap();
        let store = HistoryStore::open(dir.path().join("History")).unwrap();
        let mut shell = shell_with(&store);
        shell.open(&path);
        shell.editor_mut().execute(Command::Insert("a".into()));
        assert!(shell.save());
        settle(&mut shell);
        assert_eq!(contents(&store, &path).len(), 2);
        let release = block_history(&mut shell);
        shell.editor_mut().execute(Command::Insert("b".into()));
        assert!(shell.save());
        shell.purge_history();
        drop(release);
        settle(&mut shell);
        assert!(contents(&store, &path).is_empty(), "queued record dropped");
        shell.editor_mut().execute(Command::Insert("c".into()));
        assert!(shell.save());
        settle(&mut shell);
        assert_eq!(
            contents(&store, &path),
            [b"abcone\n".to_vec(), b"abone\n".to_vec()]
        );
    }
}

#[cfg(test)]
mod split_syntax_tests {
    use super::*;
    use text3_app::session::Session;

    /// The whole window, headless.
    fn frame(shell: &mut Shell, ctx: &egui::Context, frame: &mut eframe::Frame, time: &mut f64) {
        *time += 0.05;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1000.0, 600.0),
            )),
            time: Some(*time),
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| eframe::App::ui(shell, ui, frame));
        out.textures_delta.clear();
    }

    /// A shell with `left.rs` and `right.rs` (`right_bytes` long) side by
    /// side, the left pane focused.
    fn split_shell(dir: &std::path::Path, right_bytes: usize) -> (Shell, [TabId; 2]) {
        let left = dir.join("left.rs");
        let right = dir.join("right.rs");
        std::fs::write(&left, "fn main() {}\n").unwrap();
        let mut big = "// x\n".repeat(right_bytes / 5 + 1);
        big.truncate(right_bytes);
        std::fs::write(&right, big).unwrap();
        let mut ws = Workspace::new(None);
        let r = ws.open(&right).unwrap();
        let r = ws.tabs()[r].id;
        let l = ws.open(&left).unwrap();
        let l = ws.tabs()[l].id;
        let mut shell = Shell::new(
            ws,
            Localizer::new(&["en-US"]).unwrap(),
            Vec::new(),
            0,
            None,
            Settings::default(),
            None,
        );
        let mut split = Panes::new(l);
        split.split(Direction::Right, r);
        split.set_focus(0);
        shell.set_split(Some(split));
        assert_eq!(shell.ws.active().id, l);
        (shell, [l, r])
    }

    /// Runs only the highlighting step; whether it asked for a repaint.
    fn syntax_frame(shell: &mut Shell, ctx: &egui::Context) -> bool {
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            shell.update_syntax(ui.ctx());
        });
        out.textures_delta.clear();
        out.viewport_output
            .values()
            .any(|v| v.repaint_delay != std::time::Duration::MAX)
    }

    /// A file too large to highlight stays plain without keeping the
    /// window drawing frames, in an unfocused pane or the focused one.
    #[test]
    fn a_pane_too_large_to_highlight_lets_the_window_idle() {
        let dir = tempfile::tempdir().unwrap();
        let (mut shell, [left, right]) = split_shell(dir.path(), MAX_BYTES + 1);
        let ctx = egui::Context::default();
        for focus in [left, right] {
            let i = shell.ws.position(focus).unwrap();
            shell.ws.activate(i);
            let pane = (focus == right) as usize;
            shell.split.as_mut().unwrap().set_focus(pane);
            // Frames until the left pane's colours are in (the worker
            // wakes the window for them) and no frame asks for another.
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
            while syntax_frame(&mut shell, &ctx)
                | !shell.spans.get(&left).is_some_and(|(_, s)| !s.is_empty())
            {
                assert!(
                    std::time::Instant::now() < deadline,
                    "still asking for frames"
                );
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            assert!(!syntax_frame(&mut shell, &ctx));
            assert!(shell.spans.get(&left).is_some_and(|(_, s)| !s.is_empty()));
            assert!(!shell.spans.contains_key(&right));
            assert!(!shell.requested.contains_key(&right));
        }
    }

    /// The workload driver's readiness signal (#600): set once the
    /// current text's highlighting is in, cleared by an edit until the
    /// edited text's is; a tab too large to highlight never has it.
    #[test]
    fn highlighted_follows_the_latest_result() {
        let dir = tempfile::tempdir().unwrap();
        let (mut shell, [left, right]) = split_shell(dir.path(), MAX_BYTES + 1);
        let ctx = egui::Context::default();
        assert!(!shell.highlighted(left));
        // The worker wakes the window when a result is in (#512), so
        // run frames until the tab is highlighted rather than until the
        // window stops asking for frames.
        let until_highlighted = |shell: &mut Shell| {
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
            loop {
                syntax_frame(shell, &ctx);
                if shell.highlighted(left) {
                    break;
                }
                assert!(std::time::Instant::now() < deadline, "never highlighted");
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
        };
        until_highlighted(&mut shell);
        assert!(!shell.highlighted(right));
        shell.editor_mut().execute(Command::Insert("x".into()));
        assert!(!shell.highlighted(left));
        until_highlighted(&mut shell);
    }

    /// Panes hidden by distraction-free mode or a log viewer or
    /// comparison in front are not highlighted until they are shown.
    #[test]
    fn hidden_panes_wait_until_the_split_is_shown() {
        let dir = tempfile::tempdir().unwrap();
        let (mut shell, [left, right]) = split_shell(dir.path(), 100);
        let ctx = egui::Context::default();
        shell.focus_mode = Some(false);
        syntax_frame(&mut shell, &ctx);
        assert!(shell.requested.contains_key(&left));
        assert!(!shell.requested.contains_key(&right));
        shell.focus_mode = None;
        let i = shell.ws.position(left).unwrap();
        shell.ws.tab_mut(i).unwrap().viewer = true;
        syntax_frame(&mut shell, &ctx);
        assert!(!shell.requested.contains_key(&right));
        shell.ws.tab_mut(i).unwrap().viewer = false;
        syntax_frame(&mut shell, &ctx);
        assert!(shell.requested.contains_key(&right));
    }

    /// A split session restored at start-up highlights the tab in every
    /// pane, not only in the focused one, without the focus moving (#426).
    #[test]
    fn a_restored_split_highlights_every_pane() {
        for focus in [0, 1] {
            let dir = tempfile::tempdir().unwrap();
            let paths = ["left.rs", "right.rs"].map(|n| dir.path().join(n));
            for p in &paths {
                std::fs::write(p, "fn main() {\n    let x = 1; // one\n}\n").unwrap();
            }
            // The session as the previous run saved it.
            let mut before = Workspace::new(None);
            let ids = paths.each_ref().map(|p| {
                let i = before.open(p).unwrap();
                before.tabs()[i].id
            });
            let mut split = Panes::new(ids[0]);
            split.split(Direction::Right, ids[1]);
            split.set_focus(focus);
            let text = before.session(Some(&split)).encode();
            assert!(text.contains("split=right"), "{text}");

            let session = Session::decode(&text).unwrap();
            let mut ws = Workspace::new(None);
            let split = ws.restore_session(&session, true).unwrap();
            let mut shell = Shell::new(
                ws,
                Localizer::new(&["en-US"]).unwrap(),
                Vec::new(),
                2,
                None,
                Settings::default(),
                None,
            );
            shell.set_split(Some(split));
            let tabs: Vec<TabId> = shell
                .split
                .as_ref()
                .unwrap()
                .panes()
                .map(|p| p.tab)
                .collect();
            assert_eq!(tabs.len(), 2);
            let focused = shell.split.as_ref().unwrap().focused().tab;
            assert_eq!(focused, tabs[focus]);

            let ctx = egui::Context::default();
            let mut eframe_frame = eframe::Frame::_new_kittest();
            let mut time = 0.0;
            let highlighted = |s: &Shell, id: TabId| {
                let i = s.ws.position(id).unwrap();
                let rev = s.ws.tabs()[i].editor.document().revision();
                let latest = s.requested.get(&id).filter(|a| a.revision == rev);
                s.spans.get(&id).is_some_and(|(seq, spans)| {
                    latest.is_some_and(|a| a.seq == *seq) && !spans.is_empty()
                })
            };
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
            loop {
                frame(&mut shell, &ctx, &mut eframe_frame, &mut time);
                if tabs.iter().all(|&id| highlighted(&shell, id)) {
                    break;
                }
                assert!(
                    std::time::Instant::now() < deadline,
                    "focus={focus}: pane highlighted {:?}",
                    tabs.iter()
                        .map(|&id| highlighted(&shell, id))
                        .collect::<Vec<_>>()
                );
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            // Nothing moved the focus to get there.
            assert_eq!(shell.split.as_ref().unwrap().focused().tab, focused);
            assert_eq!(shell.ws.active().id, focused);
        }
    }
}

#[cfg(test)]
mod scroll_jump_tests {
    use super::*;

    /// The whole window, headless, with Text³'s styles.
    struct Window {
        shell: Shell,
        ctx: egui::Context,
        frame: eframe::Frame,
        time: f64,
    }

    impl Window {
        /// A 3,000-line document with "needle" only on line 2,500, the
        /// caret at the start.
        fn new() -> Self {
            let shell = Shell::new(
                Workspace::new(None),
                Localizer::new(&["en-US"]).unwrap(),
                Vec::new(),
                0,
                None,
                Settings::default(),
                None,
            );
            let ctx = egui::Context::default();
            theme::install(&ctx);
            assert_eq!(
                ctx.global_style().scroll_animation,
                egui::style::ScrollAnimation::none()
            );
            let mut w = Self {
                shell,
                ctx,
                frame: eframe::Frame::_new_kittest(),
                time: 0.0,
            };
            let text: String = (0..3000)
                .map(|n| {
                    if n == 2500 {
                        "needle\n".to_owned()
                    } else {
                        format!("line {n:04}\n")
                    }
                })
                .collect();
            w.shell.editor_mut().execute(Command::Insert(text));
            w.shell.editor_mut().execute(Command::PlaceCaret {
                at: 0,
                extend: false,
            });
            let id = w.shell.ws.active().id;
            w.shell.active_view(id).reveal();
            for _ in 0..20 {
                w.frame(Vec::new());
            }
            assert_eq!(w.top(), 0.0);
            w
        }

        fn frame(&mut self, events: Vec<egui::Event>) {
            self.time += 0.05;
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1000.0, 600.0),
                )),
                time: Some(self.time),
                events,
                ..Default::default()
            };
            let (shell, frame) = (&mut self.shell, &mut self.frame);
            let mut out = self
                .ctx
                .run_ui(input, |ui| eframe::App::ui(shell, ui, frame));
            out.textures_delta.clear();
        }

        /// The editor's scroll offset in the last frame.
        fn top(&mut self) -> f32 {
            let id = self.shell.ws.active().id;
            self.shell.active_view(id).scroll_top()
        }

        /// The scroll offset of each frame after the one that asked for
        /// the jump, until it has stood still for five frames.
        fn after(&mut self) -> Vec<f32> {
            let mut tops = Vec::new();
            let mut still = 0;
            while still < 5 {
                assert!(tops.len() < 100, "never settled: {tops:?}");
                self.frame(Vec::new());
                let top = self.top();
                still = if tops.last() == Some(&top) {
                    still + 1
                } else {
                    0
                };
                tops.push(top);
            }
            tops.truncate(tops.len() - 5);
            tops
        }

        /// The jump reached its target: the view scrolled down and the
        /// caret's row is wholly in view.
        fn landed(&mut self, tops: &[f32]) {
            assert!(self.top() > 0.0, "nothing scrolled: {tops:?}");
            let id = self.shell.ws.active().id;
            assert!(
                self.shell.active_view(id).caret_shown(),
                "caret out of view at {}: {tops:?}",
                self.top()
            );
        }

        /// Find Next to the far match; the offsets it scrolls through.
        fn find_far(&mut self) -> Vec<f32> {
            self.shell.find.open(false, Some("needle".into()));
            self.frame(Vec::new());
            self.shell.find_step(true);
            let sel = self.shell.editor().selections().primary().range();
            let at = self.shell.editor().document().rope().line_to_char(2500);
            assert_eq!(sel, at..at + "needle".len());
            // This frame asks the scroll area to show the match.
            self.frame(Vec::new());
            self.after()
        }
    }

    /// #520: a far Find jump lands in the next frame, as Page Down and
    /// the preview do. With egui's default scroll animation it took 7
    /// frames (6 of them repaints between the two places, about 0.3 s).
    #[test]
    fn a_far_find_jump_lands_in_one_frame() {
        let mut w = Window::new();
        let tops = w.find_far();
        assert_eq!(tops.len(), 1, "one frame to land, not {tops:?}");
        w.landed(&tops);
    }

    /// Go to line lands at once too.
    #[test]
    fn go_to_line_lands_in_one_frame() {
        let mut w = Window::new();
        w.shell.editor_mut().go_to(2900, 0);
        let id = w.shell.ws.active().id;
        w.shell.active_view(id).reveal();
        w.frame(Vec::new());
        let tops = w.after();
        assert_eq!(tops.len(), 1, "{tops:?}");
        w.landed(&tops);
    }

    /// So does Ctrl/Cmd+End, from the keyboard.
    #[test]
    fn ctrl_end_lands_in_one_frame() {
        let mut w = Window::new();
        w.frame(vec![egui::Event::Key {
            key: egui::Key::End,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::COMMAND,
        }]);
        let end = w.shell.editor().document().len_chars();
        assert_eq!(w.shell.editor().selections().primary().head, end);
        let tops = w.after();
        assert_eq!(tops.len(), 1, "{tops:?}");
        w.landed(&tops);
    }

    /// Mouse wheel scrolling stays smooth: egui spreads a wheel notch
    /// over a few frames, apart from the jump animation turned off here.
    #[test]
    fn wheel_scrolling_stays_smooth() {
        let mut w = Window::new();
        w.frame(vec![
            egui::Event::PointerMoved(egui::pos2(500.0, 300.0)),
            egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Line,
                delta: egui::vec2(0.0, -3.0),
                phase: egui::TouchPhase::Move,
                modifiers: egui::Modifiers::NONE,
                source: egui::MouseWheelSource::Wheel,
            },
        ]);
        let first = w.top();
        let tops = w.after();
        let last = *tops.last().unwrap();
        assert!(last > 0.0, "scrolled down: {first} {tops:?}");
        assert!(first < last, "spread over frames: {first} {tops:?}");
        assert!(tops.len() >= 2, "{first} {tops:?}");
    }
}

#[cfg(test)]
mod save_as_language_tests {
    use std::time::{Duration, Instant};

    use super::*;
    use text3_app::completion::candidates;

    const PASCAL: &str =
        "name = Pascal\nextensions = pas\nline_comment = //\nkeywords = begin end\n";
    /// Rust to the eye, but untitled: no language until it is saved.
    const CODE: &str = "fn main() {\n    let begin = 1; // continue\n}\n";

    fn until(what: &str, mut done: impl FnMut() -> bool) {
        let deadline = Instant::now() + Duration::from_secs(10);
        while !done() {
            assert!(Instant::now() < deadline, "waited for {what}");
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    /// The spans of tab `id`'s current text, highlighting it as the
    /// frames would.
    fn spans(shell: &mut Shell, ctx: &egui::Context, id: TabId) -> Vec<CharSpan> {
        until("highlighting", || {
            let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
                shell.update_syntax(ui.ctx())
            });
            out.textures_delta.clear();
            !shell.request_syntax(ctx, id)
        });
        shell
            .spans
            .get(&id)
            .map(|(_, s)| s.clone())
            .unwrap_or_default()
    }

    /// Whether tab `id`'s keywords hold `word` (a list never offers the
    /// whole word typed, so ask for all but its last letter).
    fn keyword(shell: &Shell, id: TabId, word: &str) -> bool {
        let prefix = &word[..word.len() - 1];
        shell
            .words
            .keywords_of(id)
            .is_some_and(|k| candidates(&[k], prefix, false).iter().any(|c| c == word))
    }

    /// Save As to another language highlights the tab and takes its
    /// keywords again at once, without an edit; to the same language it
    /// does nothing (#505).
    #[test]
    fn save_as_to_another_language_highlights_and_completes_it_at_once() {
        let dir = tempfile::tempdir().unwrap();
        let langs = dir.path().join(text3_app::languages::FOLDER);
        std::fs::create_dir_all(&langs).unwrap();
        std::fs::write(langs.join("pascal.language"), PASCAL).unwrap();
        let ctx = egui::Context::default();
        let mut shell = Shell::new(
            Workspace::new(None),
            Localizer::new(&["en-US"]).unwrap(),
            Vec::new(),
            0,
            None,
            Settings::default(),
            Some(dir.path().to_path_buf()),
        );
        shell.start_user_languages(&ctx);
        until("the user languages", || {
            shell.poll_user_languages();
            !shell.user_langs.list.is_empty()
        });
        // The same text as Rust and as Pascal, highlighted on their own.
        let mut reference = |name: &str| {
            let path = dir.path().join(name);
            std::fs::write(&path, CODE).unwrap();
            shell.open(&path);
            let id = shell.ws.active().id;
            spans(&mut shell, &ctx, id)
        };
        let rust = reference("ref.rs");
        let pascal = reference("ref.pas");
        assert_ne!(rust, pascal);

        // Untitled, indexed by Complete Word's way: no keywords yet.
        let i = shell.ws.new_tab();
        shell.ws.activate(i);
        let id = shell.ws.active().id;
        shell.editor_mut().replace_range(0..0, CODE);
        assert!(spans(&mut shell, &ctx, id).is_empty(), "plain");
        shell.index_words_now();
        until("the index", || {
            shell.update_words();
            shell.words_ready()
        });
        assert!(!keyword(&shell, id, "continue"));
        let rev = shell.editor().document().revision();

        let rs = dir.path().join("a.rs");
        assert!(shell.save_as_path(&rs));
        assert_eq!(spans(&mut shell, &ctx, id), rust, "Rust");
        until("Rust's keywords", || {
            shell.update_words();
            keyword(&shell, id, "continue")
        });

        let pas = dir.path().join("a.pas");
        assert!(shell.save_as_path(&pas));
        assert_eq!(spans(&mut shell, &ctx, id), pascal, "Pascal");
        until("Pascal's keywords", || {
            shell.update_words();
            !keyword(&shell, id, "continue") && keyword(&shell, id, "begin")
        });
        assert_eq!(shell.editor().document().revision(), rev, "no edit");

        // The same language under another name: nothing to do again.
        let again = dir.path().join("b.pas");
        assert!(shell.save_as_path(&again));
        assert!(shell.requested.contains_key(&id));
        assert!(shell.spans.contains_key(&id));
        assert!(shell.words.sent(id));
    }
}

#[cfg(test)]
mod native_dialog_tests {
    use super::*;
    use std::cell::RefCell;
    use std::path::PathBuf;
    use text3_app::session::Session;
    use text3_io::recovery::RecoveryStore;

    thread_local! {
        /// The session file the stand-in folder panel looks at, and the
        /// files the session named when the panel opened.
        static SESSION: RefCell<Option<PathBuf>> = const { RefCell::new(None) };
        static SEEN: RefCell<Option<Vec<Option<PathBuf>>>> = const { RefCell::new(None) };
    }

    fn panel(_: Option<&Path>, _: &str) -> Option<PathBuf> {
        let named = SESSION
            .with(|s| s.borrow().clone())
            .and_then(|f| Session::load(&f))
            .map(|s| s.tabs.into_iter().map(|t| t.path).collect());
        SEEN.with(|s| *s.borrow_mut() = named);
        None // cancelled
    }

    /// A native dialog's modal loop draws no frames, so checkpoints would
    /// wait until it closes (#606). Just before it opens, an untitled tab
    /// typed in a moment ago is queued for the recovery folder without
    /// waiting for the interval, a clean file tab is not, and the session
    /// is on disk; within a quit attempt its session is left as recorded.
    #[test]
    fn unsaved_text_is_checkpointed_before_a_native_dialog_opens() {
        let dir = tempfile::tempdir().unwrap();
        let store = RecoveryStore::open(dir.path().join("recovery")).unwrap();
        let session_file = dir.path().join("session");
        let file = dir.path().join("clean.txt");
        std::fs::write(&file, "as is\r\n").unwrap();
        let mut ws = Workspace::new(Some(store.clone()));
        ws.active_mut()
            .editor
            .execute(text3_app::Command::Insert("typed just now".into()));
        ws.open(&file).unwrap();
        let mut shell = Shell::new(
            ws,
            Localizer::new(&["en-US"]).unwrap(),
            Vec::new(),
            0,
            Some(session_file.clone()),
            Settings::default(),
            None,
        );
        shell.folder_access = FolderAccess {
            denied: |_| false,
            choose: Some(panel),
        };
        SESSION.with(|s| *s.borrow_mut() = Some(session_file.clone()));

        assert!(shell.choose_folder(None, "").is_none());
        assert_eq!(
            SEEN.with(|s| s.borrow_mut().take()),
            Some(vec![Some(file.clone())]),
            "the session was on disk when the panel opened"
        );
        shell.ws.flush();
        let texts: Vec<String> = store
            .list()
            .unwrap()
            .into_iter()
            .flatten()
            .map(|e| e.snapshot.text)
            .collect();
        assert_eq!(texts, ["typed just now"], "only the unsaved tab");
        assert_eq!(std::fs::read(&file).unwrap(), b"as is\r\n");

        // During a quit attempt the session recorded at its start stays.
        std::fs::remove_file(&session_file).unwrap();
        shell.quit_recorded = true;
        shell.choose_folder(None, "");
        assert_eq!(SEEN.with(|s| s.borrow_mut().take()), None);
        assert!(!session_file.exists());
    }

    /// Every native file dialog is made in `Shell::native_dialog`, so none
    /// opens without the checkpoint first (#606).
    #[test]
    fn file_dialogs_are_made_only_in_native_dialog() {
        // A Windows checkout may have CRLF line endings.
        let src = include_str!("shell.rs").replace("\r\n", "\n");
        let src = src.as_str();
        let start = src.find("    fn native_dialog<T>(").expect("the helper");
        let end = start + src[start..].find("\n    }\n").expect("its end");
        let needle = ["rfd", "::"].concat();
        let outside: Vec<usize> = src
            .match_indices(&needle)
            .map(|(i, _)| i)
            .filter(|i| !(start..end).contains(i))
            .map(|i| src[..i].lines().count())
            .collect();
        assert!(
            outside.is_empty(),
            "file dialog made outside native_dialog: lines {outside:?}"
        );
        assert_eq!(src[start..end].matches(&needle).count(), 2);
    }
}

#[cfg(test)]
mod toolbar_picture_tests {
    use super::*;

    /// Headless pictures of the toolbar for the G1 review and for
    /// refactors that must not change it (#572, #567): a hovered button
    /// and the overflow menu open, in each built-in theme at 100 % and
    /// 200 %. Not a check; run alone, as the theme is global:
    /// `TEXT3_SHOTS=<dir> cargo test -p text3-app --bin text3
    /// toolbar_pictures -- --ignored --test-threads=1`.
    #[test]
    #[ignore = "writes pictures for review"]
    fn toolbar_pictures() {
        let Some(dir) = std::env::var_os("TEXT3_SHOTS") else {
            return;
        };
        let dir = std::path::PathBuf::from(dir);
        std::fs::create_dir_all(&dir).unwrap();
        let themes: [(&str, &'static theme::Palette); 4] = [
            ("light", &theme::LIGHT),
            ("dark", &theme::DARK),
            ("hc-dark", &theme::HIGH_CONTRAST),
            ("hc-light", &theme::LIGHT_HIGH_CONTRAST),
        ];
        for (name, palette) in themes {
            for ppp in [1.0f32, 2.0] {
                for (state, at, click) in [
                    ("hover", egui::pos2(22.0, 12.0), false),
                    ("more-open", egui::pos2(256.0, 12.0), true),
                ] {
                    let ctx = egui::Context::default();
                    let mut textures = test_render::Textures::default();
                    theme::install(&ctx);
                    theme::set_override(&ctx, Some(palette));
                    ctx.set_pixels_per_point(ppp);
                    let mut shell = Shell::new(
                        Workspace::new(None),
                        Localizer::new(&["en-US"]).unwrap(),
                        Vec::new(),
                        0,
                        None,
                        Settings {
                            toolbar_visible: true,
                            ..Settings::default()
                        },
                        None,
                    );
                    let size = egui::vec2(300.0, 260.0);
                    let mut last = None;
                    for i in 0..8 {
                        let mut events = vec![egui::Event::PointerMoved(at)];
                        if click && i == 3 {
                            for pressed in [true, false] {
                                events.push(egui::Event::PointerButton {
                                    pos: at,
                                    button: egui::PointerButton::Primary,
                                    pressed,
                                    modifiers: egui::Modifiers::NONE,
                                });
                            }
                        }
                        let input = egui::RawInput {
                            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
                            time: Some(i as f64 * 0.05),
                            events,
                            ..Default::default()
                        };
                        let mut out = ctx.run_ui(input, |ui| {
                            let ctx = ui.ctx().clone();
                            let fill = theme::palette(&ctx).surface;
                            egui::Panel::top("toolbar")
                                .frame(egui::Frame::NONE.fill(fill))
                                .show(ui, |ui| shell.toolbar_row(ui));
                            shell.focus.end_frame(&ctx);
                        });
                        textures.apply(&mut out.textures_delta);
                        last = Some(out);
                    }
                    let path = dir.join(format!("{name}-{}x-{state}.png", ppp as u32));
                    let bg = palette.canvas;
                    test_render::save(&ctx, last.unwrap(), size, bg, &textures, &path);
                    theme::set_override(&ctx, None);
                }
            }
        }
    }
}

#[cfg(test)]
mod tab_glyph_picture_tests {
    use super::*;

    /// Headless pictures of the tab strip's own glyphs for the G1 review
    /// (#567): a log tab's padlock, a pinned tab's pin and the + button
    /// (plain and hovered), in each built-in theme at 100 % and 200 %.
    /// Not a check; run alone, as the theme is global:
    /// `TEXT3_SHOTS=<dir> cargo test -p text3-app --bin text3
    /// tab_glyph_pictures -- --ignored --test-threads=1`.
    #[test]
    #[ignore = "writes pictures for review"]
    fn tab_glyph_pictures() {
        let Some(dir) = std::env::var_os("TEXT3_SHOTS") else {
            return;
        };
        let dir = std::path::PathBuf::from(dir);
        std::fs::create_dir_all(&dir).unwrap();
        let files = tempfile::tempdir().unwrap();
        let log = files.path().join("app.log");
        std::fs::write(&log, "2026-12-06 INFO started\n").unwrap();
        let notes = files.path().join("notes.txt");
        std::fs::write(&notes, "pinned\n").unwrap();
        let themes: [(&str, &'static theme::Palette); 4] = [
            ("light", &theme::LIGHT),
            ("dark", &theme::DARK),
            ("hc-dark", &theme::HIGH_CONTRAST),
            ("hc-light", &theme::LIGHT_HIGH_CONTRAST),
        ];
        for (name, palette) in themes {
            for ppp in [1.0f32, 2.0] {
                for (state, hover_plus) in [("plain", false), ("plus-hovered", true)] {
                    let ctx = egui::Context::default();
                    let mut textures = test_render::Textures::default();
                    theme::install(&ctx);
                    theme::set_override(&ctx, Some(palette));
                    ctx.set_pixels_per_point(ppp);
                    let mut shell = Shell::new(
                        Workspace::new(None),
                        Localizer::new(&["en-US"]).unwrap(),
                        Vec::new(),
                        0,
                        None,
                        Settings::default(),
                        None,
                    );
                    shell.open_log(&log, &ctx);
                    shell.open(&notes);
                    let i = shell.ws.active_index();
                    shell.ws.set_pinned(i, true);
                    let size = egui::vec2(420.0, 46.0);
                    let mut plus = egui::pos2(-10.0, -10.0);
                    let mut last = None;
                    for i in 0..8 {
                        let pointer = if hover_plus && i > 3 {
                            plus
                        } else {
                            egui::pos2(-10.0, -10.0)
                        };
                        let input = egui::RawInput {
                            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
                            time: Some(i as f64 * 0.05),
                            events: vec![egui::Event::PointerMoved(pointer)],
                            ..Default::default()
                        };
                        let mut out = ctx.run_ui(input, |ui| {
                            let ctx = ui.ctx().clone();
                            let fill = theme::palette(&ctx).surface;
                            egui::Panel::top("tabs")
                                .frame(egui::Frame::NONE.fill(fill))
                                .show(ui, |ui| shell.tab_bar(ui, &ctx));
                            shell.focus.end_frame(&ctx);
                        });
                        textures.apply(&mut out.textures_delta);
                        last = Some(out);
                        // The + button: the strip's last stop.
                        if let Some(id) = shell.focus.last.tabs.last()
                            && let Some(r) = ctx.read_response(*id)
                        {
                            plus = r.rect.center();
                        }
                    }
                    let path = dir.join(format!("{name}-{}x-{state}.png", ppp as u32));
                    let bg = palette.surface;
                    test_render::save(&ctx, last.unwrap(), size, bg, &textures, &path);
                    theme::set_override(&ctx, None);
                }
            }
        }
    }
}

/// #744: the window is cleared with the editor's canvas, which is not
/// painted again; egui still sees it as the background (scroll fades).
#[cfg(test)]
mod canvas_tests {
    use super::*;

    fn shell() -> Shell {
        Shell::new(
            Workspace::new(None),
            Localizer::new(&["en-US"]).unwrap(),
            Vec::new(),
            0,
            None,
            Settings::default(),
            None,
        )
    }

    #[test]
    fn the_window_is_cleared_with_each_themes_canvas() {
        let (_, user) =
            crate::themes::parse("name = Ocean\ndark = true\ncanvas = #001122\ntext = #ddeeff\n")
                .unwrap();
        let user: &'static theme::Palette = Box::leak(Box::new(user));
        let shell = shell();
        for (name, p) in [
            ("light", &theme::LIGHT),
            ("dark", &theme::DARK),
            ("high contrast", &theme::HIGH_CONTRAST),
            ("light high contrast", &theme::LIGHT_HIGH_CONTRAST),
            ("user", user),
        ] {
            let ctx = egui::Context::default();
            theme::install(&ctx);
            theme::set_override(&ctx, Some(p));
            let visuals = ctx.global_style().visuals.clone();
            assert_eq!(
                eframe::App::clear_color(&shell, &visuals),
                p.canvas.to_normalized_gamma_f32(),
                "{name}"
            );
            theme::set_override(&ctx, None);
        }
    }

    /// The Windows wrapper passes it on (it implements `App` itself).
    #[test]
    fn the_session_wrapper_clears_with_the_shells_colour() {
        let ctx = egui::Context::default();
        theme::install(&ctx);
        theme::set_override(&ctx, Some(&theme::DARK));
        let visuals = ctx.global_style().visuals.clone();
        let wrapped = end_session::Shared::new_for_test(shell());
        assert_eq!(
            eframe::App::clear_color(&wrapped, &visuals),
            theme::DARK.canvas.to_normalized_gamma_f32()
        );
        theme::set_override(&ctx, None);
    }

    /// The editor's bottom edge fades into the canvas colour although the
    /// area is not filled (egui takes the colour from the frame stack).
    #[test]
    fn the_editors_scroll_fade_is_drawn_in_the_canvas_colour() {
        let ctx = egui::Context::default();
        theme::install(&ctx);
        let mut shell = shell();
        let text: String = (0..500).map(|n| format!("line {n}\n")).collect();
        shell.editor_mut().execute(Command::Insert(text));
        shell.editor_mut().execute(Command::PlaceCaret {
            at: 0,
            extend: false,
        });
        let canvas = theme::palette(&ctx).canvas;
        let mut frame = eframe::Frame::_new_kittest();
        let mut out = None;
        for i in 0..5 {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(900.0, 600.0),
                )),
                time: Some(f64::from(i) * 0.05),
                ..Default::default()
            };
            let mut o = ctx.run_ui(input, |ui| eframe::App::ui(&mut shell, ui, &mut frame));
            o.textures_delta.clear();
            out = Some(o);
        }
        let faded = canvas.gamma_multiply(ctx.global_style().spacing.scroll.fade.strength);
        let mut found = false;
        for c in &out.unwrap().shapes {
            if let egui::Shape::Mesh(m) = &c.shape
                && m.vertices.iter().any(|v| v.color == faded)
                && m.vertices
                    .iter()
                    .any(|v| v.color == egui::Color32::TRANSPARENT)
            {
                found = true;
            }
        }
        assert!(found, "no fade in {faded:?}");
    }
}

#[cfg(test)]
mod status_same_frame_tests {
    use super::*;

    /// The whole window, headless, with the accessibility tree on.
    struct Win {
        shell: Shell,
        ctx: egui::Context,
        frame: eframe::Frame,
        time: f64,
    }

    /// What one frame put out: its repaint delay and its accessibility
    /// nodes (label, centre).
    struct Out {
        repaint: std::time::Duration,
        nodes: Vec<(String, egui::Pos2)>,
    }

    impl Win {
        fn new() -> Self {
            let shell = Shell::new(
                Workspace::new(None),
                Localizer::new(&["en-US"]).unwrap(),
                Vec::new(),
                0,
                None,
                Settings::default(),
                None,
            );
            let ctx = egui::Context::default();
            theme::install(&ctx);
            ctx.enable_accesskit();
            let mut w = Self {
                shell,
                ctx,
                frame: eframe::Frame::_new_kittest(),
                time: 0.0,
            };
            for _ in 0..5 {
                w.frame(Vec::new());
            }
            w
        }

        fn frame(&mut self, events: Vec<egui::Event>) -> Out {
            self.time += 0.05;
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1000.0, 600.0),
                )),
                time: Some(self.time),
                events,
                ..Default::default()
            };
            let (shell, frame) = (&mut self.shell, &mut self.frame);
            let mut out = self
                .ctx
                .run_ui(input, |ui| eframe::App::ui(shell, ui, frame));
            out.textures_delta.clear();
            let repaint = out
                .viewport_output
                .get(&egui::ViewportId::ROOT)
                .map_or(std::time::Duration::MAX, |v| v.repaint_delay);
            let nodes = out
                .platform_output
                .accesskit_update
                .map(|u| {
                    u.nodes
                        .into_iter()
                        .filter_map(|(_, n)| {
                            let b = n.bounds()?;
                            let c = egui::pos2(
                                ((b.x0 + b.x1) / 2.0) as f32,
                                ((b.y0 + b.y1) / 2.0) as f32,
                            );
                            n.label().map(|l| (l.to_owned(), c))
                        })
                        .collect()
                })
                .unwrap_or_default();
            Out { repaint, nodes }
        }

        /// Labels starting with `prefix` in a frame without input.
        fn labels(&mut self, prefix: &str) -> Vec<String> {
            let out = self.frame(Vec::new());
            Self::starting(&out, prefix)
        }

        fn starting(out: &Out, prefix: &str) -> Vec<String> {
            out.nodes
                .iter()
                .filter(|(l, _)| l.starts_with(prefix))
                .map(|(l, _)| l.clone())
                .collect()
        }

        /// Clicks the node labelled `label`; the release frame's output.
        fn click(&mut self, label: &str) -> Out {
            let at = self
                .frame(Vec::new())
                .nodes
                .into_iter()
                .find(|(l, _)| l == label)
                .unwrap_or_else(|| panic!("no {label:?}"))
                .1;
            let button = |pressed| egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            self.frame(vec![egui::Event::PointerMoved(at)]);
            self.frame(vec![button(true)]);
            self.frame(vec![button(false)])
        }
    }

    /// #737: the status bar is drawn after the editor, so the frame that
    /// shows a typed character also shows the caret's new column. Drawn
    /// before it, the bar showed the column of the frame before and caught
    /// up a frame (a held refresh, 16.7 ms at 60 Hz) later.
    #[test]
    fn a_typed_key_moves_the_column_in_its_own_frame() {
        let mut w = Win::new();
        assert_eq!(w.shell.caret_line_column(), (0, 0));
        let out = w.frame(vec![egui::Event::Text("m".into())]);
        assert_eq!(
            w.shell.editor().document().text(),
            "m",
            "the key reached the editor"
        );
        assert_eq!(Win::starting(&out, "Ln "), vec!["Ln 1, Col 2".to_owned()]);
    }

    /// #749: the word and character counts change in the frame of the
    /// key too, counted from the last counts and the edited line; before,
    /// they came from the background a frame (a held refresh) later.
    #[test]
    fn a_typed_word_is_counted_in_its_own_frame() {
        let mut w = Win::new();
        w.shell.editor_mut().replace_range(0..0, "one two\nthree\n");
        w.shell
            .editor_mut()
            .execute(text3_app::Command::PlaceCaret {
                at: 7,
                extend: false,
            });
        // The first count of the document comes from the background.
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
        while w.labels("Characters: 12 · Words: 3").is_empty() {
            assert!(
                std::time::Instant::now() < deadline,
                "never counted: {:?}",
                w.frame(Vec::new()).nodes
            );
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        let out = w.frame(vec![egui::Event::Text(" four".into())]);
        assert_eq!(w.shell.editor().document().text(), "one two four\nthree\n");
        assert_eq!(
            Win::starting(&out, "Characters:"),
            vec!["Characters: 17 · Words: 4".to_owned()]
        );
    }

    /// #748 review: a choice in a status bar menu changes the document
    /// after the editor was drawn in that frame, so that frame asks for
    /// another at once, which shows the change in the bar and the editor.
    /// (egui asks for one here already, as the menu closes; the bar's own
    /// request keeps it so for choices that close nothing.)
    #[test]
    fn a_status_menu_choice_draws_one_more_frame() {
        let mut w = Win::new();
        w.shell.editor_mut().replace_range(0..0, "one\ntwo\n");
        assert_eq!(w.labels("LF"), vec!["LF".to_owned()]);
        w.click("LF");
        w.frame(Vec::new());
        let out = w.click("CRLF");
        assert_eq!(out.repaint, std::time::Duration::ZERO, "one more frame");
        assert_eq!(w.shell.editor().line_ending(), LineEnding::CrLf);
        assert_eq!(w.shell.editor().document().text(), "one\r\ntwo\r\n");
        assert_eq!(w.labels("CRLF"), vec!["CRLF".to_owned()]);
    }
}
