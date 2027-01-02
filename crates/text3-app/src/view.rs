//! The text editing surface: renders only visible lines from the rope and
//! translates input into editor commands.

use crate::surface::Surface;
use eframe::egui::{
    self, Align2, CursorIcon, Event, EventFilter, FontId, Galley, ImeEvent, Key, Pos2, Rect, Sense,
    Stroke, Ui, Vec2, pos2, text::CCursor, vec2,
};
use std::{
    cell::RefCell,
    hash::{Hash, Hasher},
    rc::Rc,
    sync::Arc,
};
use text3_app::syntax::CharSpan;
use text3_app::{Command, Editor};
use text3_core::selection::{LineAt, LineSpan, LineWalker, line_content_end};
use text3_core::{
    Document,
    columns::{Line, LongLines},
};

use crate::guides::Guides;
use crate::invisibles::{Marks, joins, line_end as end_name, mark_of};
use crate::tabstops::{Moved, Stops};
use crate::theme;
use crate::wordlist::{ListKey, WordList};

/// Keep linewise provenance only for text this app put on the clipboard.
/// Clipboard events carry plain text, so a later paste must also match it.
pub(crate) fn mark_line_copy(ctx: &egui::Context, text: Option<&str>) {
    let signature = text.map(|text| {
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        text.hash(&mut hasher);
        (text.len(), hasher.finish())
    });
    ctx.data_mut(|d| {
        d.insert_temp(egui::Id::unique("linewise-clipboard"), signature);
    });
}

pub(crate) fn is_line_paste(ctx: &egui::Context, text: &str) -> bool {
    ctx.data(|d| {
        d.get_temp::<Option<(usize, u64)>>(egui::Id::unique("linewise-clipboard"))
            .flatten()
            .is_some_and(|(len, digest)| {
                if len != text.len() {
                    return false;
                }
                let mut hasher = std::collections::hash_map::DefaultHasher::new();
                text.hash(&mut hasher);
                digest == hasher.finish()
            })
    })
}

/// A copy made while another window owns focus has no linewise provenance.
pub(crate) fn forget_line_copy_when_unfocused(ctx: &egui::Context) {
    if ctx.input(|i| {
        !i.focused
            || i.events
                .iter()
                .any(|e| matches!(e, Event::WindowFocused(false)))
    }) {
        mark_line_copy(ctx, None);
    }
}

/// Bound the automatic Linux PRIMARY offer. Copy remains explicit and can
/// carry larger selections; a too-large offer clears a previously offered
/// selection instead of leaving stale text available to middle click.
#[cfg(any(target_os = "linux", test))]
fn primary_selection_text(editor: &Editor) -> Option<String> {
    const MAX_PRIMARY_BYTES: usize = 1024 * 1024;
    let rope = editor.document().rope();
    let mut bytes = 0usize;
    let mut selected = false;
    for selection in editor.selections().iter().filter(|s| !s.is_empty()) {
        if selected {
            bytes = bytes.saturating_add(1); // Join separate selections with LF.
        }
        selected = true;
        bytes = bytes.saturating_add(rope.slice(selection.range()).len_bytes());
        if bytes > MAX_PRIMARY_BYTES {
            return Some(String::new());
        }
    }
    selected.then(|| editor.selected_text().unwrap_or_default())
}

/// Per-frame options from user settings.
#[derive(Debug, Clone)]
pub struct ViewOptions {
    pub font_size: f32,
    /// Text inserted by the Tab key.
    pub indent: String,
    /// Tab width in columns, for indentation-based folding.
    pub tab_width: usize,
    /// Soft-wrap long lines to the window width.
    pub wrap: bool,
    /// Localized labels for the right-click menu.
    pub menu: ContextLabels,
    /// Bookmarked lines (0-based, ascending), marked in the gutter.
    pub marks: Vec<usize>,
    /// Lines changed since the last commit (#466), marked at the gutter's
    /// left edge.
    pub changes: Option<ChangeMarks>,
    /// Line numbers and fold markers (hidden in distraction-free mode).
    pub gutter: bool,
    /// Index in `highlights` of the match the find bar is on (#934).
    pub current_match: Option<usize>,
    /// The minimap strip at the right edge (View › Minimap).
    pub minimap: bool,
    /// Spaces, tabs, line ends and characters without a width are shown.
    pub invisibles: bool,
    /// The column a thin line is drawn after.
    pub guide: Option<usize>,
    /// Indent guides, a level this many columns wide; `None` for off and in
    /// files without a language for them.
    pub indent_guides: Option<usize>,
    /// Colour values get a bar of their colour; `None` for off and in files
    /// where they are not likely.
    pub swatches: Option<Swatches>,
    /// The other places of a selected word are outlined.
    pub mark_word: bool,
    /// Misspelled words (absolute char ranges, ascending), underlined.
    pub spelling: Vec<std::ops::Range<usize>>,
    /// The misspelled word at the caret with its suggestions, for the
    /// right-click menu.
    pub spell_menu: Option<SpellMenu>,
    /// Word completion's indexes and whether its list opens by itself
    /// (#465).
    pub words: crate::wordlist::WordSources,
    /// Close brackets and quotes while typing (#1132); `None` for off and
    /// in files without a language for it.
    pub pairs: Option<text3_app::pairs::PairRules>,
    /// The Vim key mode (#959) with its mode names; `None` is Standard
    /// and costs nothing in the typing path.
    pub vim: Option<VimLabels>,
}

/// How colour values are found (#1158).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Swatches {
    pub lang: text3_language::Lang,
    /// The revision the highlighting was made for; `None` without it.
    pub spans_at: Option<text3_core::Revision>,
}

/// The mode names read out when the Vim mode changes (#959).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VimLabels {
    pub normal: String,
    pub insert: String,
    pub visual: String,
    pub visual_line: String,
}

impl VimLabels {
    pub fn of(&self, mode: text3_core::vim::Mode) -> &str {
        use text3_core::vim::Mode;
        match mode {
            Mode::Normal => &self.normal,
            Mode::Insert => &self.insert,
            Mode::Visual => &self.visual,
            Mode::VisualLine => &self.visual_line,
        }
    }
}

/// What the Vim layer does with one input event (#959).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum VimRoute {
    /// Not for the layer: the editor handles it as usual.
    Pass,
    /// Belongs to the layer's modes but means nothing there: dropped, so
    /// typing in Normal mode never inserts text.
    Swallow,
    Feed(text3_core::vim::Key),
}

/// Input that cannot be the name or target a command waits for ends it;
/// after `c` the keys are then ignored, as for any `c` that fails.
fn not_a_target(editor: &mut Editor, layer: &mut text3_app::editor::VimLayer) {
    use text3_core::vim::{Key as VKey, KeyCode};
    if !layer.vim.deaf() && !layer.vim.refuse_change() {
        editor.vim_key(layer, VKey::new(KeyCode::Esc));
    }
}

/// In Insert mode the layer types at one plain caret. Several carets and a
/// selection to replace are the editor's; Esc ends the mode.
fn vim_insert_owns(editor: &Editor, event: &Event) -> bool {
    let cur = editor.selections().primary();
    let esc = matches!(
        event,
        Event::Key {
            key: Key::Escape,
            ..
        }
    );
    editor.selections().len() == 1 && (cur.anchor == cur.head || esc)
}

/// Route `event` for the Vim layer in `mode`. Cmd, Ctrl and Alt chords
/// (the menus' and the palette's shortcuts) always pass, except Ctrl+R in
/// Normal mode. Navigation keys pass, except that the arrows, Home and End
/// are motions in Visual mode, so that they extend the selection.
pub(crate) fn vim_route(event: &Event, mode: text3_core::vim::Mode) -> VimRoute {
    use text3_core::vim::{Key as VKey, KeyCode, Mode};
    let insert = mode == Mode::Insert;
    let visual = matches!(mode, Mode::Visual | Mode::VisualLine);
    match event {
        Event::Text(t) => {
            let mut chars = t.chars();
            match (chars.next(), chars.next()) {
                (Some(c), None) => VimRoute::Feed(VKey::ch(c)),
                _ if insert => VimRoute::Pass,
                _ => VimRoute::Swallow,
            }
        }
        Event::Key {
            key,
            pressed: true,
            modifiers: m,
            ..
        } => {
            if *key == Key::R && m.ctrl && !m.alt && !m.mac_cmd && mode == Mode::Normal {
                return VimRoute::Feed(VKey::ctrl('r'));
            }
            // Vim's block mode, which is not supported; elsewhere Ctrl+V is
            // Paste and arrives as that.
            if *key == Key::V && m.ctrl && !m.command && !m.alt && mode == Mode::Normal {
                return VimRoute::Feed(VKey::ctrl('v'));
            }
            if m.command || m.alt || m.ctrl || m.mac_cmd {
                return VimRoute::Pass;
            }
            match key {
                Key::Escape => VimRoute::Feed(VKey::esc()),
                // Vim's `i`; with Shift it is Paste.
                Key::Insert if mode == Mode::Normal && !m.shift => VimRoute::Feed(VKey::ch('i')),
                Key::Enter if insert => VimRoute::Feed(VKey::new(KeyCode::Enter)),
                Key::Backspace if insert => VimRoute::Feed(VKey::new(KeyCode::Backspace)),
                Key::ArrowUp if visual => VimRoute::Feed(VKey::ch('k')),
                Key::ArrowDown if visual => VimRoute::Feed(VKey::ch('j')),
                Key::ArrowLeft if visual => VimRoute::Feed(VKey::ch('h')),
                Key::ArrowRight if visual => VimRoute::Feed(VKey::ch('l')),
                Key::Home if visual => VimRoute::Feed(VKey::ch('0')),
                Key::End if visual => VimRoute::Feed(VKey::ch('$')),
                Key::ArrowUp
                | Key::ArrowDown
                | Key::ArrowLeft
                | Key::ArrowRight
                | Key::Home
                | Key::End
                | Key::PageUp
                | Key::PageDown => VimRoute::Pass,
                _ if insert => VimRoute::Pass,
                _ => VimRoute::Swallow,
            }
        }
        _ => VimRoute::Pass,
    }
}

/// `ranges` (ascending, at revision `since`) where they are in `doc` now;
/// none when the edits since are no longer known. Ranges emptied by the
/// edits are dropped.
pub(crate) fn moved_through_edits<'a>(
    doc: &text3_core::Document,
    since: text3_core::Revision,
    ranges: &'a [std::ops::Range<usize>],
) -> std::borrow::Cow<'a, [std::ops::Range<usize>]> {
    if doc.revision() == since {
        return std::borrow::Cow::Borrowed(ranges);
    }
    let mut ends: Vec<usize> = ranges.iter().flat_map(|r| [r.start, r.end]).collect();
    if !doc.map_since(since, &mut ends) {
        return std::borrow::Cow::Owned(Vec::new());
    }
    std::borrow::Cow::Owned(
        ends.chunks(2)
            .map(|e| e[0]..e[1])
            .filter(|r| r.start < r.end)
            .collect(),
    )
}

/// Change marks to draw and their hover texts (added, changed, deleted).
#[derive(Debug, Clone)]
pub struct ChangeMarks {
    pub list: Arc<Vec<text3_tools::changes::Change>>,
    pub tips: [String; 3],
}

/// The width of a change bar; `wide` in high contrast.
const fn change_bar_width(wide: bool) -> f32 {
    if wide { 4.0 } else { 3.0 }
}

/// The room left of the line numbers: 1.5 columns, or what a change bar
/// and a bookmark dot need where the font is small (#899).
fn number_margin(char_w: f32, wide: bool) -> f32 {
    (1.5 * char_w).max(change_bar_width(wide) + 4.0)
}

/// The bookmark dot's centre and radius, from the gutter's left edge:
/// at `x`, or further right to stay clear of a change bar (#899). Where
/// the line numbers, which start at `numbers`, leave little room (small
/// fonts), the dot shrinks to fit between the two.
fn bookmark_dot(x: f32, numbers: f32, wide: bool) -> (f32, f32) {
    let bar = change_bar_width(wide);
    let room = numbers - bar;
    let r = ((room - 2.0) / 2.0).clamp(1.5, 2.5);
    let gap = (room - 2.0 * r - 0.5).clamp(0.5, 1.5);
    (x.max(bar + gap + r), r)
}

/// Paint a change mark (#466 G1) for a row, `row` starting at the
/// gutter's left edge: a solid bar for added lines, a striped one (3 on, 2 off,
/// in document coordinates from `top`) for changed ones, both in the
/// accent colour; `wide` in high contrast.
fn change_bar(
    painter: &egui::Painter,
    kind: text3_tools::changes::MarkKind,
    row: Rect,
    top: f32,
    wide: bool,
    color: egui::Color32,
) {
    let (x, y, h) = (row.left(), row.top(), row.height());
    let w = change_bar_width(wide);
    if kind == text3_tools::changes::MarkKind::Added {
        painter.rect_filled(Rect::from_min_size(pos2(x, y), vec2(w, h)), 0.0, color);
        return;
    }
    let mut t = y - (y - top).rem_euclid(5.0);
    while t < y + h {
        let (a, b) = (t.max(y), (t + 3.0).min(y + h));
        if b > a {
            painter.rect_filled(Rect::from_min_max(pos2(x, a), pos2(x + w, b)), 0.0, color);
        }
        t += 5.0;
    }
}

/// Paint the mark for deleted lines: a right-pointing triangle centred on
/// the line boundary at `y`, in the error colour.
fn deleted_mark(painter: &egui::Painter, x: f32, y: f32, wide: bool, color: egui::Color32) {
    let w = if wide { 7.0 } else { 5.0 };
    let pts = vec![pos2(x, y - 4.0), pos2(x + w, y), pos2(x, y + 4.0)];
    painter.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
}

/// The spelling part of the right-click menu.
#[derive(Debug, Clone, Default)]
pub struct SpellMenu {
    pub range: std::ops::Range<usize>,
    pub word: String,
    pub suggestions: Vec<String>,
    pub no_suggestions: String,
    pub add: String,
    pub ignore: String,
}

/// A spelling choice made in the right-click menu (the shell acts on it;
/// a suggestion is applied by the view itself).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SpellAction {
    Add(String),
    Ignore(String),
}

/// Localized labels of the editor's right-click menu.
#[derive(Debug, Clone, Default)]
pub struct ContextLabels {
    pub cut: String,
    pub copy: String,
    pub paste: String,
    pub select_all: String,
    /// Stage Change and Discard Change, shown with a change at the caret
    /// (#929).
    pub stage_change: String,
    pub discard_change: String,
    /// Open Link…, shown first with an address at the clicked place (#1194).
    pub open_link: String,
}

/// The keys held with the main button: those of its press or, when that was
/// in an earlier frame, of its release. In a slow frame the keys held at the
/// end may be others (#1295). Without either the keys held now.
fn click_modifiers(i: &egui::InputState) -> egui::Modifiers {
    let of = |down: bool| {
        i.events.iter().rev().find_map(move |e| match e {
            Event::PointerButton {
                button: egui::PointerButton::Primary,
                pressed,
                modifiers,
                ..
            } if *pressed == down => Some(*modifiers),
            _ => None,
        })
    };
    of(true).or_else(|| of(false)).unwrap_or(i.modifiers)
}

/// Whether the held keys make a click open an address: Ctrl, or Cmd on
/// macOS, alone. Ctrl there is the context menu.
fn opens_links(m: egui::Modifiers) -> bool {
    m.command && !m.shift && !m.alt && !(m.mac_cmd && m.ctrl)
}

/// The widest text in a popup menu (points): a spelling suggestion in
/// the right-click menu ends in "…" past it (#413); an error line in the
/// status bar's language menu wraps at it (#467). The right-click menu's
/// own labels stay within it in every UI language (tested, #558), so they
/// are never wrapped.
pub(crate) const MENU_TEXT_MAX_WIDTH: f32 = 320.0;

/// A suggestion in the right-click menu: bold, on one line, cut short with
/// "…" past [`MENU_TEXT_MAX_WIDTH`]. Its accessible name is the whole
/// word, shown as a tooltip only when it is cut short.
fn suggestion_button(ui: &mut Ui, word: &str) -> egui::Response {
    let text = egui::RichText::new(word).strong();
    let full = egui::WidgetText::from(text.clone())
        .into_galley(
            ui,
            Some(egui::TextWrapMode::Extend),
            f32::INFINITY,
            egui::TextStyle::Button,
        )
        .size()
        .x
        + 2.0 * ui.spacing().button_padding.x;
    if full <= MENU_TEXT_MAX_WIDTH {
        return ui.add(egui::Button::new(text));
    }
    ui.scope(|ui| {
        ui.set_max_width(MENU_TEXT_MAX_WIDTH);
        ui.add(egui::Button::new(text).truncate())
    })
    .inner
    .on_hover_text(word)
}

/// Unwrapped lines longer than this (chars) are laid out only around the
/// visible columns: a multi-megabyte line would otherwise produce more
/// vertices than the GPU accepts.
pub(crate) const LONG_LINE: usize = 4096;

/// A laid-out display row: chars `from..to` of the document, drawn
/// `x` points right of the text origin (non-zero only for clipped long
/// lines).
struct RowLayout {
    galley: Arc<Galley>,
    from: usize,
    to: usize,
    x: f32,
    clipped: bool,
}

impl RowLayout {
    /// Character under the pointer, in document char indices. egui rounds
    /// to the nearest caret boundary; shifting half a monospace cell left
    /// instead finds the character whose cell contains the pointer.
    fn character_at(&self, x: f32, char_w: f32, last: bool) -> usize {
        let local_x = x - self.x;
        if let Some(row) = self.galley.rows.first() {
            for (i, glyph) in row.row.glyphs.iter().enumerate() {
                if glyph.chr == '\t' && (glyph.pos.x..glyph.max_x()).contains(&local_x) {
                    return (self.from + i).min(self.to);
                }
            }
        }
        let cursor = self.galley.cursor_from_pos(vec2(
            (local_x - char_w / 2.0).max(0.0),
            self.galley.size().y / 2.0,
        ));
        // A wrapped row's end belongs to the next row. Empty rows remain
        // at their start; ordinary line ends may point to the line break.
        let end = if last {
            self.to
        } else {
            self.to.saturating_sub(1).max(self.from)
        };
        (self.from + cursor.index.0).min(end)
    }
}

/// Wrapping a document afresh (first wrap, new width, folds toggled) runs
/// on a background thread above this size (about 10 ms of work); edits
/// update the rows in place at any size.
const WRAP_SYNC_CHARS: usize = 2_000_000;

/// Chars of rows an edit left to wrap later (#633) wrapped in a frame
/// (once a frame): about half a millisecond of ASCII on an M-class Mac.
const FINISH_CHARS: usize = 1 << 19;

/// Display rows for wrapping and what they were made from: kept up to date
/// with edits in place, built afresh when the width or folds change.
#[derive(Debug)]
struct WrapState {
    rope: ropey::Rope,
    rev: text3_core::Revision,
    folds: text3_core::folding::FoldMap,
    cols: usize,
    tab: usize,
    map: Arc<text3_core::wrap::RowMap>,
}

/// A fresh wrap being built on a background thread.
#[derive(Debug)]
struct WrapJob {
    rev: text3_core::Revision,
    folds: text3_core::folding::FoldMap,
    cols: usize,
    tab: usize,
    rx: std::sync::mpsc::Receiver<WrapState>,
    /// Set when the job is no longer wanted (replaced by one for another
    /// width or folds, or the view goes): its wrap stops within a line
    /// instead of keeping cores busy, as during a window drag (#312).
    cancel: Arc<std::sync::atomic::AtomicBool>,
}

impl Drop for WrapJob {
    fn drop(&mut self) {
        self.cancel
            .store(true, std::sync::atomic::Ordering::Relaxed);
    }
}

/// One display row: chars `start..end` (`None`: to the line end) of `line`.
#[derive(Debug, Clone, Copy)]
struct Seg {
    line: usize,
    start: usize,
    end: Option<usize>,
    last: bool,
}

/// Display rows: folding only, or folding and wrapping.
#[derive(Debug, Clone)]
enum Rows {
    Folds(text3_core::folding::FoldMap, usize),
    Wrap(Arc<text3_core::wrap::RowMap>),
    /// Wrapping while a large document's rows are built on a thread.
    Partial(Arc<Window>),
}

/// Most chars a [`Window`] wraps on the UI thread: a window over longer
/// lines is not made, its lines stay unwrapped until the thread is done.
const WINDOW_CHARS: usize = 1 << 18;

/// While a large document is wrapped on a thread (#547): the rows of the
/// lines `start..end` around the caret or the top of the view, wrapped
/// at once, and one row per visible line elsewhere (an estimate until
/// the thread is done).
#[derive(Debug)]
struct Window {
    rev: text3_core::Revision,
    cols: usize,
    tab: usize,
    folds: text3_core::folding::FoldMap,
    lines: usize,
    start: usize,
    end: usize,
    /// The display row of `start`: the visible lines before it.
    base: usize,
    /// The visible lines in `start..end` (their rows in the estimate).
    est: usize,
    /// All rows: the estimate's, with the window's in place of its own.
    count: usize,
    map: text3_core::wrap::RowMap,
}

impl Window {
    /// Wrap the lines around `anchor`: `screen` of them before it and
    /// twice that after, so a view that shows `anchor` lies inside. None
    /// when that is more than [`WINDOW_CHARS`].
    fn new(
        rope: &ropey::Rope,
        rev: text3_core::Revision,
        folds: text3_core::folding::FoldMap,
        cols: usize,
        tab: usize,
        anchor: usize,
        screen: usize,
    ) -> Option<Self> {
        let lines = rope.len_lines();
        let anchor = anchor.min(lines.saturating_sub(1));
        let mut start = anchor.saturating_sub(screen + 2);
        let mut end = (anchor + 2 * screen + 4).min(lines);
        // Start on a visible line (a fold's first line), and take in a
        // fold that starts at or reaches past the end: rows outside the
        // window are then one per visible line.
        if let Some(r) = folds.hidden().iter().find(|r| r.contains(&start)) {
            start = if r.start > 0 { r.start - 1 } else { r.end };
        }
        while let Some(r) = folds
            .hidden()
            .iter()
            .find(|r| r.start <= end && end < r.end)
        {
            end = r.end;
        }
        if start >= end
            || rope
                .line_to_char(end)
                .saturating_sub(rope.line_to_char(start))
                > WINDOW_CHARS
        {
            return None;
        }
        let map = text3_core::wrap::RowMap::build_lines_tab(rope, &folds, cols, tab, start..end);
        let base = folds.rows(start);
        let est = folds.rows(end) - base;
        let count = folds.rows(lines) - est + map.len();
        Some(Self {
            rev,
            cols,
            tab,
            folds,
            lines,
            start,
            end,
            base,
            est,
            count,
            map,
        })
    }

    /// The line of an estimated row (one per visible line).
    fn line_of(&self, row: usize) -> Seg {
        Seg {
            line: self
                .folds
                .line_of_row(row)
                .min(self.lines.saturating_sub(1)),
            start: 0,
            end: None,
            last: true,
        }
    }
}

impl Rows {
    fn count(&self) -> usize {
        match self {
            Rows::Folds(f, lines) => f.rows(*lines),
            Rows::Wrap(m) => m.len(),
            Rows::Partial(w) => w.count,
        }
    }

    fn at(&self, row: usize) -> Seg {
        let wrapped = |m: &text3_core::wrap::RowMap, row: usize| match m.row(row) {
            Some(r) => Seg {
                line: r.line,
                start: r.start,
                end: if r.last { None } else { Some(r.end) },
                last: r.last,
            },
            None => Seg {
                line: 0,
                start: 0,
                end: None,
                last: true,
            },
        };
        match self {
            Rows::Folds(f, lines) => Seg {
                line: f.line_of_row(row).min(lines.saturating_sub(1)),
                start: 0,
                end: None,
                last: true,
            },
            Rows::Wrap(m) => wrapped(m, row.min(m.len().saturating_sub(1))),
            Rows::Partial(w) => {
                let row = row.min(w.count.saturating_sub(1));
                if row < w.base {
                    w.line_of(row)
                } else if row - w.base < w.map.len() {
                    wrapped(&w.map, row - w.base)
                } else {
                    w.line_of(row - w.map.len() + w.est)
                }
            }
        }
    }

    fn row_of(&self, line: usize, col: usize) -> usize {
        match self {
            Rows::Folds(f, _) => f.row_of_line(line),
            Rows::Wrap(m) => m.row_of(line, col),
            Rows::Partial(w) if line < w.start => w.folds.row_of_line(line),
            Rows::Partial(w) if line < w.end => w.base + w.map.row_of(line, col),
            Rows::Partial(w) => w.folds.row_of_line(line) + w.map.len() - w.est,
        }
    }

    /// Where the display row of `head` starts or (`to_end`) ends, if the
    /// rows there are wrapped.
    fn row_edge(&self, rope: &ropey::Rope, head: usize, to_end: bool) -> Option<usize> {
        match self {
            Rows::Folds(..) => None,
            Rows::Wrap(m) => Some(m.row_edge(rope, head, to_end)),
            Rows::Partial(w) => {
                let line = rope.char_to_line(head.min(rope.len_chars()));
                (w.start..w.end)
                    .contains(&line)
                    .then(|| w.map.row_edge(rope, head, to_end))
            }
        }
    }
}

/// The rows a frame was drawn with, to keep the caret or the top of the
/// view in place when the rows change under them without an edit: a
/// background wrap arriving, its window moving, a new width (#547).
#[derive(Debug)]
struct Shown {
    rows: Rows,
    rev: text3_core::Revision,
    /// The scroll offset the next frame starts with.
    top: f32,
    height: f32,
}

#[derive(Debug)]
struct ColumnMode {
    anchor: (usize, usize),
    head: (usize, usize),
}

/// Shift+Alt arrows already duplicate lines. Add physical Control on all
/// platforms (Control+Option+Shift on macOS), without Command on macOS.
pub(crate) fn column_key(event: &Event) -> Option<Key> {
    match event {
        Event::Key {
            key, modifiers: m, ..
        } if m.ctrl
            && m.alt
            && m.shift
            && !m.mac_cmd
            && matches!(
                key,
                Key::ArrowUp | Key::ArrowDown | Key::ArrowLeft | Key::ArrowRight
            ) =>
        {
            Some(*key)
        }
        _ => None,
    }
}

/// Modifiers that turn Home/End into document start/end: Cmd on macOS,
/// Ctrl elsewhere (Cmd+Up/Down on macOS are handled separately).
pub(crate) fn document_edge_mods(m: &egui::Modifiers) -> bool {
    m.command || (m.ctrl && !cfg!(target_os = "macos"))
}

/// `pairs` (one per selection, in order) with the primary's last, the
/// order `SetSelections` takes.
fn primary_last(
    mut pairs: Vec<(usize, usize)>,
    sels: &text3_core::selection::Selections,
) -> Vec<(usize, usize)> {
    let primary = sels.primary();
    if let Some(i) = sels.iter().position(|s| *s == primary)
        && i < pairs.len()
    {
        let p = pairs.remove(i);
        pairs.push(p);
    }
    pairs
}

/// What the last frame drew, to keep a line in place over a zoom.
#[derive(Debug, Clone, Copy)]
struct Drawn {
    surface: Surface,
    offset: Vec2,
    row_h: f32,
    char_w: f32,
    gutter_w: f32,
}

/// The place in the text under the pointer of a zoom (#1193): the row's
/// line and first column, how far down the row, and where in the view.
#[derive(Debug, Clone, Copy)]
struct ZoomAnchor {
    line: usize,
    col: usize,
    down: f32,
    at: Vec2,
}

#[derive(Debug, Default)]
pub struct EditorView {
    drawn: Option<Drawn>,
    /// Last Linux PRIMARY selection offered to the window backend. Keep the
    /// positions, not the text, so a drag or idle frame never copies a rope.
    #[cfg(any(target_os = "linux", test))]
    primary_offered: Option<(text3_core::Revision, text3_core::selection::Selections)>,
    /// The pointer of a zoom step, for the next frame shown.
    zoom_at: Option<Pos2>,
    /// The line a zoom keeps in place while a large document wraps again.
    zoom_hold: Option<(usize, usize)>,
    /// The scroll offset (points) of the last frame, for tests.
    #[cfg(test)]
    scroll_top: f32,
    /// Whether the primary caret's row was wholly in view in the last
    /// frame, for tests.
    #[cfg(test)]
    caret_shown: bool,
    /// Rows laid out and drawn so far.
    #[cfg(test)]
    rows_drawn: usize,
    /// IME composition text, shown at the caret until committed.
    preedit: String,
    /// Logical anchor and moving corner for keyboard rectangular selection.
    column_mode: Option<ColumnMode>,
    /// Widest line seen so far, for the horizontal scroll extent.
    max_width: f32,
    /// The tab width `max_width` was measured with.
    display_tab: usize,
    long_lines: Rc<RefCell<LongLines>>,
    tabbed: Rc<RefCell<Moved>>,
    focus_requested: bool,
    reveal_requested: bool,
    /// The scroll offset a Page Up/Down (in the pass egui runs again at
    /// once, #290) or a minimap drag asked for, applied when the scroll
    /// area starts.
    page_offset: Option<f32>,
    /// The sideways offset that goes with a page move (#1275).
    page_offset_x: Option<f32>,
    /// Paging through the text, down or up, and the scroll offset the last
    /// page key left: the page that comes next is laid out while there is
    /// nothing to do (#1284).
    paging: Option<(bool, f32)>,
    /// The rows laid out ahead in the last pass.
    #[cfg(test)]
    ahead: std::ops::Range<usize>,
    /// Where an Alt+drag block selection started (relative to the text
    /// area's origin).
    block_from: Option<Vec2>,
    /// Goal x positions for Up/Down by display row and Page Up/Down, with
    /// the caret positions they belong to: carets moved by anything else
    /// (a command from the menu, Find) get fresh goals.
    goal_x: Option<(Vec<usize>, Vec<f32>)>,
    /// Display rows for wrapping (see [`WrapState`]).
    wrap_cache: Option<WrapState>,
    /// A large document's fresh wrap, under way.
    wrap_job: Option<WrapJob>,
    /// To repaint when a background wrap is ready.
    wrap_ctx: Option<egui::Context>,
    /// The frame (egui's count) an edit was last applied to the rows in:
    /// rows left to wrap later are not wrapped in it or the next (#633).
    edit_frame: Option<u64>,
    /// The frame whose first call of [`EditorView::rows`] has passed: rows
    /// left to wrap later are wrapped only there.
    finish_frame: Option<u64>,
    /// Rows wrapped at once around [`EditorView::anchor_line`] while the
    /// wrap thread works.
    window: Option<Arc<Window>>,
    /// The line the view keeps in place this frame: the caret's, or the
    /// top row's when the caret is out of view.
    anchor_line: usize,
    /// Rows the last frame showed, in whole rows.
    screen_rows: usize,
    /// The last frame's rows and scroll offset (see [`Shown`]).
    shown: Option<Shown>,
    /// Tests: hold background wraps until [`EditorView::release_wrap`].
    #[cfg(test)]
    hold_wrap: bool,
    #[cfg(test)]
    held_wrap: Vec<(std::sync::mpsc::Sender<()>, std::thread::JoinHandle<()>)>,
    /// The editor widget's id, to tell it apart from other focused fields.
    pub widget_id: Option<egui::Id>,
    /// Document lines drawn in the last frame (for spell checking).
    pub visible_lines: std::ops::Range<usize>,
    /// The document chars drawn in the last frame on lines longer than
    /// [`LONG_LINE`], one range per run of rows: spell checking reads
    /// only these parts of such lines (#493).
    pub long_parts: Vec<std::ops::Range<usize>>,
    /// Add to Dictionary / Ignore chosen in the right-click menu.
    pub spell_action: Option<SpellAction>,
    /// Stage (true) or Discard Change chosen in the right-click menu
    /// (#929); the shell runs it.
    pub change_action: Option<bool>,
    /// The address asked for this frame, by Cmd/Ctrl+click or the
    /// right-click menu (#1194). The shell asks before opening it.
    pub link_request: Option<String>,
    /// The address under the last right-click, for the menu it opened.
    menu_link: Option<String>,
    /// The spelling part (word and suggestions) the right-click menu was
    /// last drawn with, while it is open: when it changes the menu is
    /// measured again before it is shown (#413).
    menu_spell: Option<Option<(String, Vec<String>)>>,
    /// The minimap's blocks in strip coordinates, kept until the text, the
    /// first row shown, the strip height, the theme or the highlighting
    /// change.
    minimap_cache: Option<(MiniKey, Arc<egui::Mesh>)>,
    /// Word completion's open suggestion list (#465).
    words: Option<WordList>,
    /// Esc closed the list: it does not open by itself again until the
    /// caret leaves that word.
    words_dismissed: bool,
    /// Complete Word asked for the list.
    words_demand: bool,
    /// Complete Word found nothing (the shell says so).
    pub words_none: bool,
    /// The list opened with this many words (the shell words the
    /// announcement).
    pub words_opened: Option<usize>,
    /// Read out politely when the list opens ("7 suggestions").
    words_announce: String,
    /// Text was typed (the shell starts indexing the tab).
    pub words_typed: bool,
    /// Where the list was drawn last (screen), for pointer checks.
    words_rect: Option<Rect>,
    /// The Vim layer (#959): built when the mode is turned on, dropped
    /// when it is turned off; `None` costs one check a frame.
    vim: Option<Box<text3_app::editor::VimLayer>>,
    /// A counted Vim command was refused as too large (the shell says so).
    pub vim_too_large: bool,
    /// What to say about a Vim macro (the shell does).
    pub vim_notice: Option<text3_core::vim::Notice>,
    /// The last `/`, `?`, `:` or `n` key of the frame (#960): the shell
    /// opens the prompt or steps through the matches.
    pub vim_request: Option<text3_core::vim::Request>,
}

/// What the frame's events did, for the suggestion list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Typed {
    /// Word characters (the list may open or narrow).
    Word,
    /// Backspace or Delete (an open list filters again).
    Back,
    /// Anything else (no list opens).
    Other,
}

/// What the cached minimap mesh depends on.
type MiniKey = (text3_core::Revision, usize, u32, usize, usize, usize, usize);

/// Minimap strip width (points), its row pitch and block height.
const MINI_W: f32 = 80.0;
const MINI_PITCH: f32 = 3.0;
const MINI_BLOCK: f32 = 2.0;
/// Panes narrower than this show no minimap.
const MINI_MIN_PANE: f32 = 400.0;

/// Blank rows below the last one, so the end of the text can scroll up.
const END_ROWS: usize = 4;

/// The first display row the minimap strip shows when the view's top row
/// is `top`. `total` counts every row the view can scroll through (text
/// and `END_ROWS`). Long documents: the strip's window moves with the
/// view, in proportion, so the `on_screen` rows are always in it.
fn minimap_first(top: f32, total: usize, shown: usize, on_screen: f32) -> usize {
    if total <= shown {
        return 0;
    }
    let max_top = (total as f32 - on_screen).max(1.0);
    ((top / max_top).clamp(0.0, 1.0) * (total - shown) as f32).round() as usize
}

/// The view's top row that centres the drawn view box on a pointer `y`
/// points below the strip's top (`total` as for `minimap_first`).
/// Depends on the pointer only, not on the current view: the strip's
/// window moves with the view, so mapping through the current window
/// would move the target every frame while the pointer is held still
/// (#402).
fn minimap_drag_top(y: f32, total: usize, shown: usize, on_screen: f32) -> f32 {
    let max_top = (total as f32 - on_screen).max(0.0);
    // Wanted top of the view box, in strip rows.
    let boxed = y / MINI_PITCH - on_screen / 2.0;
    if total <= shown {
        return boxed.clamp(0.0, max_top);
    }
    // The box sits at `top - first(top)` = `top * (shown - on_screen) /
    // max_top` rows (see `minimap_first`); invert that.
    let travel = shown as f32 - on_screen;
    if travel < 1.0 {
        // The view is taller than the strip: plain proportion.
        return (y / (shown as f32 * MINI_PITCH)).clamp(0.0, 1.0) * max_top;
    }
    (boxed * max_top.max(1.0) / travel).clamp(0.0, max_top)
}

/// The minimap's blocks for display rows `first..first + count`: per row,
/// runs of non-blank characters with one colour, as (row offset, first
/// column, columns, colour). At most 80 columns per row; a tab advances to
/// the next multiple of `tab`. Colours come from `syntax` (char ranges,
/// ascending), else `plain`.
#[allow(clippy::too_many_arguments)]
fn minimap_blocks(
    rope: &ropey::Rope,
    rows: &Rows,
    first: usize,
    count: usize,
    tab: usize,
    syntax: &[CharSpan],
    palette: &theme::Palette,
    plain: egui::Color32,
) -> Vec<(usize, u16, u16, egui::Color32)> {
    let tab = tab.max(1);
    let total = rows.count();
    let mut out = Vec::new();
    for k in 0..count {
        let r = first + k;
        if r >= total {
            break;
        }
        let seg = rows.at(r);
        let line_start = rope.line_to_char(seg.line);
        let content_end = line_content_end(rope, seg.line);
        let start = (line_start + seg.start).min(content_end);
        let end = seg
            .end
            .map_or(content_end, |e| (line_start + e).min(content_end));
        let mut span_at = syntax.partition_point(|s| s.end() <= start);
        let mut col = 0usize;
        let mut run: Option<(u16, u16, egui::Color32)> = None;
        for (i, c) in rope.slice(start..end).chars().enumerate() {
            if col >= MINI_W as usize {
                break;
            }
            let at = start + i;
            if c.is_whitespace() {
                if let Some(b) = run.take() {
                    out.push((k, b.0, b.1, b.2));
                }
                col = if c == '\t' {
                    (col / tab + 1) * tab
                } else {
                    col + 1
                };
                continue;
            }
            while span_at < syntax.len() && syntax[span_at].end() <= at {
                span_at += 1;
            }
            let colour = syntax
                .get(span_at)
                .filter(|s| s.start() <= at)
                .map_or(plain, |s| theme::syntax(palette, s.style));
            match &mut run {
                Some((_, len, c0)) if *c0 == colour => *len += 1,
                _ => {
                    if let Some(b) = run.take() {
                        out.push((k, b.0, b.1, b.2));
                    }
                    run = Some((col as u16, 1, colour));
                }
            }
            col += 1;
        }
        if let Some(b) = run.take() {
            out.push((k, b.0, b.1, b.2));
        }
    }
    out
}

impl EditorView {
    fn rows(&mut self, editor: &mut Editor, tab: usize, wrap_cols: Option<usize>) -> Rows {
        let folds = editor.fold_map(tab).clone();
        let lines = editor.document().rope().len_lines();
        let Some(cols) = wrap_cols else {
            self.wrap_cache = None;
            self.wrap_job = None;
            return Rows::Folds(folds, lines);
        };
        let doc = editor.document();
        let rev = doc.revision();
        // Edits since: wrap again only the lines they touched.
        let frame = self
            .wrap_ctx
            .as_ref()
            .map(egui::Context::cumulative_frame_nr);
        if self.wrap_cache.as_ref().is_some_and(|c| c.rev != rev) {
            self.edit_frame = frame;
        }
        // (The text a frame's input edits is applied in its second call
        // here; the frame after an edit counts as typing too.)
        let edited = frame.zip(self.edit_frame).is_some_and(|(f, e)| f <= e + 1);
        let first_call = frame.is_some() && self.finish_frame != frame;
        self.finish_frame = frame;
        if let Some(c) = &mut self.wrap_cache
            && c.rev != rev
        {
            let ok = doc.edits_since(c.rev).is_some_and(|edits| {
                Arc::make_mut(&mut c.map).update(
                    &c.rope,
                    &c.folds,
                    doc.rope(),
                    &folds,
                    c.cols,
                    &edits,
                )
            });
            if ok {
                c.rope = doc.rope().clone();
                c.rev = rev;
                c.folds = folds.clone();
            } else {
                self.wrap_cache = None;
            }
        }
        let current = self
            .wrap_cache
            .as_ref()
            .is_some_and(|c| c.rev == rev && c.cols == cols && c.tab == tab && c.folds == folds);
        if current {
            self.wrap_job = None;
            // Rows an edit left to wrap later: a part each frame without
            // an edit (#633), so typing frames stay short; once a frame, in
            // its first call here (before the frame's input, while nothing
            // else holds the rows), so they do not change within a frame.
            if let Some(c) = &mut self.wrap_cache
                && c.map.is_pending()
            {
                let done = first_call
                    && !edited
                    && Arc::make_mut(&mut c.map).finish(&c.rope, &c.folds, c.cols, FINISH_CHARS);
                if !done && let Some(ctx) = &self.wrap_ctx {
                    ctx.request_repaint();
                }
            }
        } else if doc.len_chars() <= WRAP_SYNC_CHARS {
            self.wrap_job = None;
            self.wrap_cache = Some(WrapState {
                map: Arc::new(text3_core::wrap::RowMap::build_tab(
                    doc.rope(),
                    &folds,
                    cols,
                    tab,
                )),
                rope: doc.rope().clone(),
                rev,
                folds: folds.clone(),
                cols,
                tab,
            });
        } else if !self
            .wrap_job
            .as_ref()
            .is_some_and(|j| j.cols == cols && j.tab == tab && (j.folds == folds || j.rev != rev))
        {
            // Large: build on a thread; meanwhile the rows already there
            // (an older width) or plain lines are shown. A job for an
            // older revision is kept: edits made meanwhile are applied to
            // its result above, as to any cached rows.
            let (tx, rx) = std::sync::mpsc::channel();
            let (rope, f, ctx) = (doc.rope().clone(), folds.clone(), self.wrap_ctx.clone());
            let cancel = Arc::new(std::sync::atomic::AtomicBool::new(false));
            let stop = cancel.clone();
            let work = move || {
                let Some(map) =
                    text3_core::wrap::RowMap::build_unless_tab(&rope, &f, cols, tab, &stop)
                else {
                    return;
                };
                let map = Arc::new(map);
                if tx
                    .send(WrapState {
                        rope,
                        rev,
                        folds: f,
                        cols,
                        tab,
                        map,
                    })
                    .is_ok()
                    && let Some(ctx) = ctx
                {
                    ctx.request_repaint();
                }
            };
            #[cfg(test)]
            if self.hold_wrap {
                let (go, wait) = std::sync::mpsc::channel::<()>();
                let job = std::thread::spawn(move || {
                    if wait.recv().is_ok() {
                        work();
                    }
                });
                self.held_wrap.push((go, job));
            } else {
                std::thread::spawn(work);
            }
            #[cfg(not(test))]
            std::thread::spawn(work);
            self.wrap_job = Some(WrapJob {
                rev,
                folds: folds.clone(),
                cols,
                tab,
                rx,
                cancel,
            });
        }
        match &self.wrap_cache {
            // Rows for an older width are still right for this text and
            // these folds (edits are applied above), just not re-flowed yet.
            Some(c) if c.rev == rev && c.tab == tab && c.folds == folds => {
                Rows::Wrap(c.map.clone())
            }
            _ => self.window(editor, folds, cols, tab),
        }
    }

    /// Rows while the wrap thread works: the lines around
    /// [`EditorView::anchor_line`] wrapped at once, the rest one row per
    /// line (#547). The window is made again when the text, the width or
    /// the folds change or the anchor nears its edge.
    fn window(
        &mut self,
        editor: &Editor,
        folds: text3_core::folding::FoldMap,
        cols: usize,
        tab: usize,
    ) -> Rows {
        let doc = editor.document();
        let rev = doc.revision();
        let screen = self.screen_rows.clamp(20, 1000);
        let anchor = self.anchor_line;
        let fits = |w: &Window| {
            w.rev == rev
                && w.cols == cols
                && w.tab == tab
                && w.folds == folds
                && (w.start == 0 || anchor >= w.start + screen)
                && (w.end == w.lines || anchor + screen * 3 / 2 < w.end)
        };
        if !self.window.as_deref().is_some_and(fits) {
            self.window = Window::new(doc.rope(), rev, folds.clone(), cols, tab, anchor, screen)
                .map(Arc::new);
        }
        match &self.window {
            Some(w) => Rows::Partial(w.clone()),
            None => Rows::Folds(folds, doc.rope().len_lines()),
        }
    }

    /// Take a finished background wrap (once a frame, before the rows are
    /// first asked for: they never change in the middle of a frame).
    fn poll_wrap(&mut self) {
        if let Some(job) = &self.wrap_job
            && let Ok(done) = job.rx.try_recv()
        {
            self.wrap_cache = Some(done);
            self.wrap_job = None;
            self.window = None;
        }
    }

    /// Before the scroll area: take a finished wrap, choose the line to
    /// keep in place (the caret's if it was in view, else the top row's)
    /// and, if its row moved without an edit (new rows from the wrap
    /// thread, the window moved, a new width), the scroll offset that
    /// keeps it where it was on screen.
    fn keep_in_place(
        &mut self,
        editor: &mut Editor,
        tab: usize,
        wrap_cols: Option<usize>,
        row_h: f32,
    ) -> Option<f32> {
        let shown = self.shown.take();
        if wrap_cols.is_none() {
            self.window = None;
            return None;
        }
        self.poll_wrap();
        let rope = editor.document().rope();
        let (line, col) = text3_core::selection::line_col(rope, editor.selections().primary().head);
        self.anchor_line = line;
        let prev = shown.filter(|s| s.rev == editor.document().revision())?;
        let top = self.page_offset.unwrap_or(prev.top);
        let caret = prev.rows.row_of(line, col);
        let y = caret as f32 * row_h - top;
        let held = self.zoom_hold.and_then(|(line, col)| {
            let row = prev.rows.row_of(line, col);
            let y = row as f32 * row_h - top;
            (y > -row_h && y < prev.height).then_some((line, col, row))
        });
        let (line, col, row) = if let Some(held) = held {
            held
        } else if y >= -0.5 && y + row_h <= prev.height + 0.5 {
            (line, col, caret)
        } else {
            let seg = prev.rows.at((top / row_h).floor().max(0.0) as usize);
            (seg.line, seg.start, prev.rows.row_of(seg.line, seg.start))
        };
        // Its rows are let go first: the wrap's rows are shared while
        // two hold them, and an edit would copy them.
        drop(prev);
        self.anchor_line = line;
        let y = row as f32 * row_h - top;
        let now = self.rows(editor, tab, wrap_cols).row_of(line, col);
        if self.wrap_job.is_none() {
            self.zoom_hold = None;
        }
        (now != row).then(|| (now as f32 * row_h - y).max(0.0))
    }

    /// Tests: let the held background wraps finish (their rows are taken
    /// by the next frame).
    #[cfg(test)]
    fn release_wrap(&mut self) {
        for (go, job) in self.held_wrap.drain(..) {
            let _ = go.send(());
            let _ = job.join();
        }
    }

    /// The kept goal x positions, if they belong to these selections.
    fn take_goal_x(&mut self, sels: &[text3_core::selection::Selection]) -> Option<Vec<f32>> {
        self.goal_x
            .take()
            .filter(|(heads, _)| heads.iter().eq(sels.iter().map(|s| &s.head)))
            .map(|(_, xs)| xs)
    }

    /// Keep goal x positions (one per selection, in order) for the next
    /// vertical move. Moves keep the carets' order, so the goals still
    /// pair with them unless carets merged; then they are dropped.
    fn keep_goal_x(&mut self, editor: &Editor, xs: Vec<f32>) {
        let sels = editor.selections();
        self.goal_x = (sels.len() == xs.len()).then(|| (sels.iter().map(|s| s.head).collect(), xs));
    }

    /// Rows an edit left to wrap later are still waiting (#633; benches).
    #[cfg(test)]
    pub(crate) fn rows_waiting(&self) -> bool {
        self.wrap_cache.as_ref().is_some_and(|c| c.map.is_pending())
    }

    /// Edit › Complete Word: open the suggestion list for the word before
    /// the caret on the next frame (#465).
    pub fn complete_word(&mut self) {
        self.words_demand = true;
    }

    /// Whether the suggestion list is open (it was shown last frame).
    pub fn words_open(&self, frame: u64) -> bool {
        self.words.as_ref().is_some_and(|l| l.frame + 1 >= frame)
    }

    /// The open list's words.
    #[cfg(test)]
    pub fn words_items(&self) -> Vec<String> {
        self.words
            .as_ref()
            .map(|l| l.items.clone())
            .unwrap_or_default()
    }

    /// The suggestion list's announcement ("7 suggestions").
    pub fn announce_words(&mut self, text: String) {
        self.words_announce = text;
    }

    /// Which match an operator waiting for a search wants (#1269).
    pub fn vim_search_count(&self) -> Option<usize> {
        self.vim.as_ref().and_then(|l| l.vim.search_count())
    }

    /// Answer that search: the operator acts up to `to`. Returns what the
    /// layer asks for next (`!` asks for its command line).
    pub fn vim_search_to(
        &mut self,
        editor: &mut Editor,
        to: usize,
    ) -> Option<text3_core::vim::Request> {
        use text3_core::vim::{Key as VKey, KeyCode};
        let layer = self.vim.as_deref_mut()?;
        let r = editor.vim_key(layer, VKey::new(KeyCode::SearchTo(to)));
        self.vim_too_large |= r.too_large;
        r.request
    }

    /// Whether the Vim layer ignores keys until Esc.
    pub fn vim_deaf(&self) -> bool {
        self.vim.as_ref().is_some_and(|l| l.vim.deaf())
    }

    /// The name of the Vim macro being recorded.
    pub fn vim_recording(&self) -> Option<char> {
        self.vim.as_ref().and_then(|l| l.vim.recording())
    }

    /// Drop an operator that waits for a search; nothing changes.
    pub fn vim_cancel_search(&mut self) {
        if let Some(layer) = self.vim.as_deref_mut() {
            layer.vim.cancel_search();
        }
    }

    /// The Vim mode and the keys pending (`2d`), while the mode is on.
    pub fn vim_state(&self) -> Option<(text3_core::vim::Mode, String)> {
        self.vim.as_ref().map(|v| (v.vim.mode(), v.vim.pending()))
    }

    #[cfg(test)]
    pub fn in_column_mode(&self) -> bool {
        self.column_mode.is_some()
    }

    /// Native menu shortcuts may never produce an egui key event.
    pub fn end_column_mode(&mut self) {
        self.column_mode = None;
    }

    pub fn request_focus(&mut self) {
        self.focus_requested = true;
    }

    /// Whether keyboard focus was asked for since the last call (tests:
    /// the view is not drawn there).
    #[cfg(test)]
    pub fn take_focus_request(&mut self) -> bool {
        std::mem::take(&mut self.focus_requested)
    }

    /// Paint the minimap in `strip` and let a click or drag there move the
    /// view (centred on the pointer). Never touches the caret, selection or
    /// keyboard focus; hidden from screen readers.
    #[allow(clippy::too_many_arguments)]
    fn minimap(
        &mut self,
        ui: &mut Ui,
        id: egui::Id,
        strip: Rect,
        rows: &Rows,
        editor: &Editor,
        syntax: &[CharSpan],
        palette: &theme::Palette,
        tab: usize,
        row_h: f32,
        viewport: Rect,
    ) {
        // Every row the view scrolls through, the blank end rows too.
        let total = rows.count() + END_ROWS;
        let shown = (strip.height() / MINI_PITCH).floor().max(1.0) as usize;
        let top = viewport.min.y / row_h;
        let on_screen = viewport.height() / row_h;
        // Long documents: the strip's window moves with the view, in
        // proportion, so the rows on screen are always in it.
        let first = minimap_first(top, total, shown, on_screen);
        let key: MiniKey = (
            editor.document().revision(),
            first,
            strip.height() as u32,
            std::ptr::from_ref(palette) as usize,
            syntax.len(),
            total,
            tab,
        );
        let mesh = match &self.minimap_cache {
            Some((k, m)) if *k == key => m.clone(),
            _ => {
                let alpha = if palette.high_contrast { 1.0 } else { 0.6 };
                let blocks = minimap_blocks(
                    editor.document().rope(),
                    rows,
                    first,
                    shown,
                    tab,
                    syntax,
                    palette,
                    palette.text,
                );
                let mut mesh = egui::Mesh::default();
                for (row, col, len, c) in blocks {
                    let r = Rect::from_min_size(
                        pos2(f32::from(col), row as f32 * MINI_PITCH),
                        vec2(f32::from(len), MINI_BLOCK),
                    );
                    mesh.add_colored_rect(r, c.gamma_multiply(alpha));
                }
                let m = Arc::new(mesh);
                self.minimap_cache = Some((key, m.clone()));
                m
            }
        };
        let painter = ui.painter_at(strip.expand2(vec2(1.0, 0.0)));
        painter.rect_filled(strip, 0.0, palette.minimap_bg());
        painter.vline(
            strip.left() - 0.5,
            strip.y_range(),
            Stroke::new(1.0, palette.border),
        );
        let mut m = (*mesh).clone();
        m.translate(strip.min.to_vec2());
        painter.add(egui::Shape::mesh(m));
        // The rows on screen.
        let view = Rect::from_min_size(
            pos2(
                strip.left(),
                strip.top() + (top - first as f32) * MINI_PITCH,
            ),
            vec2(MINI_W, (on_screen * MINI_PITCH).max(2.0)),
        );
        if let Some(c) = palette.ui.minimap_view {
            // The theme's own colour (#935): a faint fill, a solid outline.
            painter.rect(
                view,
                0.0,
                c.gamma_multiply(0.25),
                Stroke::new(if palette.high_contrast { 2.0 } else { 1.0 }, c),
                egui::StrokeKind::Inside,
            );
        } else if palette.high_contrast {
            painter.rect_stroke(
                view,
                0.0,
                Stroke::new(2.0, palette.text),
                egui::StrokeKind::Inside,
            );
        } else {
            painter.rect(
                view,
                0.0,
                palette.text.gamma_multiply(0.08),
                Stroke::new(1.0, palette.text.gamma_multiply(0.2)),
                egui::StrokeKind::Inside,
            );
        }
        // Clicks and drags only: no keyboard focus, so the caret and the
        // editor's focus stay as they are.
        let resp = ui.interact(strip, id.with("minimap"), Sense::CLICK | Sense::DRAG);
        crate::structured::hide_from_accessibility(ui, resp.id);
        if resp.dragged() {
            ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
        } else if resp.hover_pos().is_some_and(|p| view.contains(p)) {
            ui.ctx().set_cursor_icon(CursorIcon::Grab);
        }
        if (resp.clicked() || resp.dragged())
            && let Some(p) = resp.interact_pointer_pos()
        {
            // An absolute offset, not a delta: egui applies a scroll delta
            // through its animation target a frame late, so deltas taken
            // against this frame's offset added up and overshot while the
            // pointer was held still (#402).
            let target = minimap_drag_top(p.y - strip.top(), total, shown, on_screen) * row_h;
            if (target - viewport.min.y).abs() > 0.01 {
                self.page_offset = Some(target);
                ui.ctx().request_repaint();
            }
        }
    }

    /// The middle of the cell at column `col` of display row `row`, as the
    /// last frame drew an unfolded monospace text.
    #[cfg(test)]
    pub(crate) fn cell(&self, row: usize, col: usize) -> Pos2 {
        let d = self.drawn.expect("a frame was drawn");
        d.surface.rect.min - d.offset
            + vec2(
                d.gutter_w + (col as f32 + 0.5) * d.char_w,
                (row as f32 + 0.5) * d.row_h,
            )
    }

    /// The scroll offset (points) of the last frame drawn.
    #[cfg(test)]
    pub(crate) fn scroll_top(&self) -> f32 {
        self.scroll_top
    }

    /// Whether the primary caret's row was wholly in view in the last
    /// frame drawn.
    #[cfg(test)]
    pub(crate) fn caret_shown(&self) -> bool {
        self.caret_shown
    }

    /// Where the last frame drew this view.
    pub fn surface(&self) -> Option<Surface> {
        self.drawn.map(|d| d.surface)
    }

    /// The font size changes this frame: keep the line at `pos` there.
    pub fn zoom_at(&mut self, pos: Pos2) {
        self.zoom_at = Some(pos);
    }

    /// The place at `pos` in the last frame's rows.
    fn anchor_at(&self, editor: &mut Editor, tab: usize, pos: Pos2) -> Option<ZoomAnchor> {
        let d = self.drawn?;
        let rows = match &self.shown {
            Some(s) => s.rows.clone(),
            None => Rows::Folds(
                editor.fold_map(tab).clone(),
                editor.document().rope().len_lines(),
            ),
        };
        let at = pos - d.surface.rect.min;
        let y = (d.offset.y + at.y) / d.row_h;
        let row = (y.floor().max(0.0) as usize).min(rows.count().saturating_sub(1));
        let seg = rows.at(row);
        Some(ZoomAnchor {
            line: seg.line,
            col: seg.start,
            down: y - row as f32,
            at,
        })
    }

    /// The scroll offset that draws `a` where it was, as far as the
    /// document allows.
    fn zoom_offset(
        &mut self,
        editor: &mut Editor,
        a: ZoomAnchor,
        tab: usize,
        wrap_cols: Option<usize>,
        (row_h, char_w, gutter_w): (f32, f32, f32),
    ) -> Option<Vec2> {
        let d = self.drawn?;
        self.anchor_line = a.line;
        let rows = self.rows(editor, tab, wrap_cols);
        self.zoom_hold = wrap_cols.map(|_| (a.line, a.col));
        let row = rows.row_of(a.line, a.col) as f32 + a.down;
        let end = (rows.count() + END_ROWS) as f32 * row_h - d.surface.rect.height();
        let top = (row * row_h - a.at.y).min(end).max(0.0);
        let ratio = char_w / d.char_w;
        self.max_width *= ratio;
        let left = if wrap_cols.is_none() && d.offset.x > 0.0 {
            ((d.offset.x + a.at.x - d.gutter_w) * ratio + gutter_w - a.at.x).max(0.0)
        } else {
            0.0
        };
        Some(vec2(left, top))
    }

    /// Scroll the primary caret into view on the next frame.
    pub fn reveal(&mut self) {
        self.reveal_requested = true;
    }

    /// Tests and measurements: a background wrap is under way.
    #[cfg(test)]
    pub(crate) fn wrap_pending(&self) -> bool {
        self.wrap_job.is_some()
    }

    /// Returns true when the document or selection changed.
    /// `highlights` are ascending, non-overlapping char ranges (search
    /// matches) painted behind the text.
    pub fn show(
        &mut self,
        ui: &mut Ui,
        editor: &mut Editor,
        accessible_name: &str,
        highlights: &[std::ops::Range<usize>],
        syntax: &[CharSpan],
        opts: &ViewOptions,
    ) -> bool {
        // The revision `opts.spelling` was found at, before this frame's
        // edits.
        let spelling_rev = editor.document().revision();
        let font = FontId::monospace(opts.font_size);
        if self.display_tab != opts.tab_width.max(1) {
            self.max_width = 0.0;
            self.display_tab = opts.tab_width.max(1);
        }
        let (row_h, char_w, space_w) = ui.fonts_mut(|f| {
            (
                f.row_height(&font),
                f.glyph_width(&font, '0'),
                f.glyph_width(&font, ' '),
            )
        });
        let palette = theme::palette(ui.ctx());
        let id = ui.make_persistent_id("text3-editor");
        self.widget_id = Some(id);
        let mut changed = false;
        // A list from a frame this view was not shown in (another tab or
        // pane was) is gone; column mode as the frame starts blocks it.
        let frame_nr = ui.ctx().cumulative_frame_nr();
        if !self.words_open(frame_nr) {
            self.words = None;
        }
        let column_active = self.column_mode.is_some();
        // The Vim layer follows the setting; the common case is one check.
        if opts.vim.is_some() != self.vim.is_some() {
            self.vim = opts.vim.is_some().then(Box::default);
        }
        // Raw events include shortcuts consumed by the shell before the view.
        // Mouse presses anywhere and consumed keys also end the mode.
        // Unconsumed keys are handled in order below, including mixed frames.
        if ui.input(|i| {
            i.raw.events.iter().any(|event| {
                matches!(event, Event::PointerButton { pressed: true, .. })
                    || (matches!(event, Event::Key { pressed: true, .. })
                        && column_key(event).is_none()
                        && !i.events.contains(event))
            })
        }) {
            self.column_mode = None;
        }

        // Wrap to the visible width (minus gutter and scroll bar).
        let line_count0 = editor.document().rope().len_lines();
        let digits = line_count0.to_string().len().max(3) as f32;
        // Line numbers, then a fold marker column.
        let gutter_w = if opts.gutter {
            number_margin(char_w, palette.high_contrast) + (digits + 2.0) * char_w
        } else {
            char_w
        };
        // The minimap takes its strip and a border line from the text.
        let mini = opts.minimap && ui.available_width() >= MINI_MIN_PANE;
        let mini_w = if mini { MINI_W + 1.0 } else { 0.0 };
        let wrap_cols = (opts.wrap && editor.document().len_chars() <= text3_core::wrap::MAX_CHARS)
            .then(|| {
                (((ui.available_width() - gutter_w - 3.0 * char_w - 14.0 - mini_w) / char_w).floor()
                    as usize)
                    .max(10)
            });

        if wrap_cols.is_some() {
            self.wrap_ctx = Some(ui.ctx().clone());
        }
        let scroll = if wrap_cols.is_some() {
            egui::ScrollArea::vertical()
        } else {
            egui::ScrollArea::both()
        };
        // A jump to the caret (Find, Go to line, Ctrl/Cmd+End) lands in
        // the next frame (#520). Even egui's zero-length animation (the
        // theme's) takes one frame more: it reaches its target only after
        // that frame's viewport is fixed. Wheel scrolling is not affected.
        let scroll = scroll.animated(false);
        // A zoom at the pointer (#1193): read the last frame's rows
        // before they are let go.
        let tab_w = opts.tab_width.max(1);
        let anchor = match self.zoom_at.take() {
            Some(pos) => self.anchor_at(editor, tab_w, pos),
            None => None,
        };
        let kept = self.keep_in_place(editor, opts.tab_width.max(1), wrap_cols, row_h);
        let zoomed = anchor
            .and_then(|a| self.zoom_offset(editor, a, tab_w, wrap_cols, (row_h, char_w, gutter_w)));
        let kept = zoomed.map(|o| o.y).or(kept);
        let scroll = match kept.or(self.page_offset.take()) {
            Some(top) => {
                self.page_offset = None;
                scroll.vertical_scroll_offset(top)
            }
            None => scroll,
        };
        let page_x = self.page_offset_x.take();
        let scroll = match zoomed.map(|o| o.x).or(page_x) {
            Some(x) if wrap_cols.is_none() => scroll.horizontal_scroll_offset(x),
            _ => scroll,
        };
        // Rows that grew (the wrap thread's) put the kept offset past the
        // last frame's end of the content, where egui would spring it
        // back as an overscroll: not in this frame.
        let rubber_band = ui.spacing().scroll.kinetic.rubber_band;
        if kept.is_some() {
            ui.spacing_mut().scroll.kinetic.rubber_band = false;
        }
        let out = scroll.auto_shrink(false).show_viewport(ui, |ui, viewport| {
            #[cfg(test)]
            {
                self.scroll_top = viewport.min.y;
            }
            let tab = opts.tab_width.max(1);
            let rows = self.rows(editor, tab, wrap_cols);
            let size = vec2(
                if wrap_cols.is_some() {
                    ui.available_width()
                } else {
                    (gutter_w + self.max_width + 4.0 * char_w + mini_w).max(ui.available_width())
                },
                ((rows.count() + END_ROWS) as f32 * row_h).max(ui.available_height()),
            );
            let content_h = size.y;
            let (_, rect) = ui.allocate_space(size);
            let response = ui.interact(rect, id, Sense::click_and_drag());
            let response = response.on_hover_cursor(CursorIcon::Text);
            // A press or click on the suggestion list (drawn above the
            // text) is not "elsewhere": the editor keeps its focus, so the
            // list is still there when the click lands on a row.
            let on_list = self.words.is_some()
                && self.words_rect.is_some_and(|r| {
                    ui.input(|i| {
                        (i.pointer.any_pressed() || i.pointer.any_released())
                            && i.pointer.interact_pos().is_some_and(|p| r.contains(p))
                    })
                });
            if on_list && !response.has_focus() {
                response.request_focus();
            }
            // The caret shows focus here: no ring (#438).
            crate::theme::focus_ring_at(ui.ctx(), id, crate::theme::RingAt::None);
            response.widget_info(|| {
                egui::WidgetInfo::labeled(egui::Role::MultilineTextInput, true, accessible_name)
            });
            let origin = rect.min;
            let text_x = origin.x + gutter_w;
            // Where a middle click reaches the text: short of the minimap
            // and the scrollbars at the visible right and bottom edges, even
            // when horizontal scrolling widens `rect`.
            #[cfg(any(target_os = "linux", test))]
            let paste_max = {
                let bar = ui.spacing().scroll.bar_width + ui.spacing().scroll.bar_outer_margin;
                let tall = (rows.count() + END_ROWS) as f32 * row_h > viewport.height();
                let wide = wrap_cols.is_none() && rect.width() > viewport.width();
                let seen = viewport.translate(origin.to_vec2()).intersect(rect);
                let right = if mini || tall { bar } else { 0.0 };
                let bottom = if wide { bar } else { 0.0 };
                pos2(seen.right() - right - mini_w, seen.bottom() - bottom)
            };

            if self.focus_requested {
                response.request_focus();
                self.focus_requested = false;
            }
            if response.has_focus() {
                ui.memory_mut(|m| {
                    m.set_focus_lock_filter(
                        id,
                        EventFilter {
                            tab: true,
                            horizontal_arrows: true,
                            vertical_arrows: true,
                            // Esc collapses multiple cursors, closes the
                            // suggestion list or goes to the Vim layer.
                            // With none of them egui would drop the focus
                            // and typed text would be lost (#1065); F6
                            // leaves the editor.
                            escape: true,
                        },
                    );
                });
            }

            let tabbed = Rc::clone(&self.tabbed);
            // One row of text that starts at column `col` of its line.
            let lay_out = |ui: &Ui, job: egui::text::LayoutJob, col: usize| -> Arc<Galley> {
                let galley = ui.fonts_mut(|f| f.layout_job(job));
                let stops = Stops { tab, col };
                tabbed.borrow_mut().row(ui.ctx(), galley, stops, space_w)
            };
            // A whole line, unwrapped (for accessibility).
            let layout = |ui: &Ui, line: usize, editor: &Editor| -> Arc<Galley> {
                let rope = editor.document().rope();
                let start = rope.line_to_char(line);
                let end = line_content_end(rope, line);
                let text = rope.slice(start..end).to_string();
                lay_out(ui, line_job(text, start, syntax, &font, palette), 0)
            };
            // Columns in view, for clipping very long unwrapped lines.
            let view_col0 = (((viewport.min.x - gutter_w) / char_w).floor().max(0.0) as usize)
                .saturating_sub(8);
            let view_cols = (viewport.width() / char_w).ceil() as usize + 16;
            let long_lines = Rc::clone(&self.long_lines);
            // One display row of the line at `span`, clipped to the
            // visible columns when the (unwrapped) line is very long.
            let layout_line = |ui: &Ui, seg: Seg, at: LineAt, doc: &Document| -> RowLayout {
                let LineSpan {
                    start, content_end, ..
                } = at.span;
                let mut from = (start + seg.start).min(content_end);
                let mut to = seg
                    .end
                    .map_or(content_end, |e| (start + e).min(content_end));
                let clipped = seg.end.is_none() && to - from > LONG_LINE;
                let mut x = 0.0;
                let mut initial_col = 0;
                if clipped {
                    let mut long = long_lines.borrow_mut();
                    let text = at.text.slice(..to - start);
                    let (c0, col) = long.prefix_at(doc, Line { start, text }, tab, view_col0);
                    from = start + c0;
                    initial_col = col;
                    to = (from + view_cols).min(content_end);
                    x = initial_col as f32 * char_w;
                }
                let text = at.text.slice(from - start..to - start).to_string();
                let job = line_job(text, from, syntax, &font, palette);
                RowLayout {
                    galley: lay_out(ui, job, initial_col),
                    from,
                    to,
                    x,
                    clipped,
                }
            };
            let layout_row = |ui: &Ui, seg: Seg, editor: &Editor| -> RowLayout {
                layout_line(
                    ui,
                    seg,
                    LineAt::of(editor.document().rope(), seg.line),
                    editor.document(),
                )
            };
            let row_at = |pos: Pos2, rows: &Rows| -> usize {
                (((pos.y - origin.y) / row_h).floor().max(0.0) as usize)
                    .min(rows.count().saturating_sub(1))
            };
            let hit_row = |ui: &Ui, row: usize, x: f32, rows: &Rows, editor: &Editor| -> usize {
                let seg = rows.at(row);
                let RowLayout {
                    galley,
                    from,
                    x: dx,
                    ..
                } = layout_row(ui, seg, editor);
                let c = galley.cursor_from_pos(vec2(x - text_x - dx, row_h / 2.0));
                let at = from + c.index.0;
                // The end of a wrapped (non-last) row is the next row's
                // start; stay on this row instead.
                if !seg.last && c.index.0 > 0 && c.index.0 == galley.text().chars().count() {
                    at - 1
                } else {
                    at
                }
            };
            // Screen x of a caret at `head`, the goal for vertical moves.
            let caret_x = |ui: &Ui, head: usize, rows: &Rows, editor: &Editor| -> f32 {
                let (line, col) = text3_core::selection::line_col(editor.document().rope(), head);
                let l = layout_row(ui, rows.at(rows.row_of(line, col)), editor);
                let c = head.saturating_sub(l.from);
                text_x + l.x + l.galley.pos_from_cursor(CCursor::new(c)).min.x
            };
            let hit = |ui: &Ui, pos: Pos2, rows: &Rows, editor: &Editor| -> usize {
                hit_row(ui, row_at(pos, rows), pos.x, rows, editor)
            };
            let hit_character = |ui: &Ui, pos: Pos2, rows: &Rows, editor: &Editor| {
                let seg = rows.at(row_at(pos, rows));
                layout_row(ui, seg, editor).character_at(pos.x - text_x, char_w, seg.last)
            };
            // The address written under the pointer, not beside it (#1194):
            // left of the text, past a row's end and below the last row
            // there is none.
            let link_at = |ui: &Ui, pos: Pos2, rows: &Rows, editor: &Editor| {
                if pos.x < text_x || pos.y >= origin.y + rows.count() as f32 * row_h {
                    return None;
                }
                let seg = rows.at(row_at(pos, rows));
                let row = layout_row(ui, seg, editor);
                let x = pos.x - text_x - row.x;
                if !(0.0..=row.galley.size().x).contains(&x) {
                    return None;
                }
                let at = row.character_at(pos.x - text_x, char_w, seg.last);
                text3_core::address::address_at(editor.document().rope(), at, false)
            };
            // A click on the fold marker column toggles the fold.
            let marker_x = (text_x - 1.6 * char_w)..(text_x - 0.2 * char_w);
            let mut toggled = false;
            if response.clicked()
                && let Some(pos) = response.interact_pointer_pos()
                && opts.gutter
                && marker_x.contains(&pos.x)
            {
                toggled = editor.toggle_fold(rows.at(row_at(pos, &rows)).line, tab);
                changed |= toggled;
            }
            // On Linux the middle button pastes: holding or dragging it
            // moves no caret and selects nothing (#1240). Elsewhere a
            // middle drag selects, as before.
            let pasting = cfg!(any(target_os = "linux", test))
                && ui.input(|i| {
                    i.pointer.button_down(egui::PointerButton::Middle)
                        && !i.pointer.primary_down()
                        && !i.pointer.primary_released()
                });
            if let Some(pos) = response
                .interact_pointer_pos()
                .filter(|_| !toggled && !pasting)
            {
                let held = ui.input(click_modifiers);
                let (shift, alt) = (held.shift, held.alt);
                if alt && response.drag_started() {
                    self.block_from = Some(pos - origin);
                }
                if alt && response.clicked() {
                    // Alt+click adds (or removes) a caret.
                    response.request_focus();
                    let at = hit(ui, pos, &rows, editor);
                    editor.execute(Command::AddCaret { at });
                    changed = true;
                } else if let Some(from) = self.block_from.filter(|_| response.dragged()) {
                    // Alt+drag: one selection per display row, between
                    // the start and current x positions.
                    response.request_focus();
                    let from = origin + from;
                    let (r0, r1) = (row_at(from, &rows), row_at(pos, &rows));
                    let range: Vec<usize> = if r0 <= r1 {
                        (r0..=r1).collect()
                    } else {
                        (r1..=r0).rev().collect()
                    };
                    let pairs = range
                        .into_iter()
                        .map(|r| {
                            (
                                hit_row(ui, r, from.x, &rows, editor),
                                hit_row(ui, r, pos.x, &rows, editor),
                            )
                        })
                        .collect();
                    editor.execute(Command::SetSelections(pairs));
                    changed = true;
                } else if response.drag_started() || response.clicked() {
                    response.request_focus();
                    // A drag is reported only after the pointer has moved a
                    // few points: start the selection where the button went
                    // down, not where the pointer is now (#112).
                    let start = if response.drag_started() {
                        ui.input(|i| i.pointer.press_origin()).unwrap_or(pos)
                    } else {
                        pos
                    };
                    let at = hit(ui, start, &rows, editor);
                    editor.execute(Command::PlaceCaret { at, extend: shift });
                    changed = true;
                    // Cmd/Ctrl and a single click on an address asks
                    // about opening it.
                    if response.clicked()
                        && !response.double_clicked()
                        && !response.triple_clicked()
                        && opens_links(held)
                    {
                        self.link_request = link_at(ui, pos, &rows, editor);
                    }
                } else if response.dragged() {
                    let at = hit(ui, pos, &rows, editor);
                    editor.execute(Command::PlaceCaret { at, extend: true });
                    changed = true;
                }
            }

            // Double-click selects the word (or run of spaces or
            // punctuation) at the pointer; triple-click the whole line,
            // with its line break (#113).
            if let Some(pos) = response.interact_pointer_pos().filter(|_| !toggled)
                && (response.double_clicked() || response.triple_clicked())
                && !ui.input(|i| {
                    let held = click_modifiers(i);
                    held.alt || held.shift
                })
            {
                let at = hit_character(ui, pos, &rows, editor);
                let rope = editor.document().rope();
                let range = if response.triple_clicked() {
                    text3_core::selection::line_at(rope, at)
                } else {
                    text3_core::selection::run_at_char(rope, at)
                };
                editor.execute(Command::SetSelections(vec![(range.start, range.end)]));
                changed = true;
            }

            // egui-winit captured PRIMARY when the middle button went down.
            // The editor may not have focus yet, and a tab or popup can own
            // the same click, so only the visible text surface accepts it.
            #[cfg(any(target_os = "linux", test))]
            let middle_pasted = ui.input(|i| {
                i.events.iter().find_map(|e| match e {
                    Event::MiddleClickPaste { pos, text }
                        if !text.is_empty()
                            && !editor.document().is_read_only()
                            && ui.is_enabled()
                            && self.preedit.is_empty()
                            && response.contains_pointer()
                            && response.rect.intersect(ui.clip_rect()).contains(*pos)
                            && pos.x < paste_max.x
                            && pos.y < paste_max.y
                            && !on_list =>
                    {
                        Some((*pos, text.clone()))
                    }
                    _ => None,
                })
            });
            // A paste by pointer: the view follows it as it does a key's.
            let mut pasted = false;
            #[cfg(any(target_os = "linux", test))]
            if let Some((pos, text)) = middle_pasted {
                response.request_focus();
                let at = hit(ui, pos, &rows, editor);
                editor.execute(Command::PlaceCaret { at, extend: false });
                editor.execute(Command::Insert(text));
                self.words = None;
                changed = true;
                pasted = true;
            }

            // Right-click: a caret moves to the pointer unless the click
            // lands inside a selection, which the menu then acts on (#114).
            if response.secondary_clicked()
                && let Some(pos) = response.interact_pointer_pos()
            {
                response.request_focus();
                let at = hit_character(ui, pos, &rows, editor);
                self.menu_link = link_at(ui, pos, &rows, editor);
                let inside = editor
                    .selections()
                    .iter()
                    .any(|s| !s.is_empty() && s.range().contains(&at));
                if !inside {
                    let at = hit(ui, pos, &rows, editor);
                    editor.execute(Command::PlaceCaret { at, extend: false });
                    changed = true;
                }
            }
            // A hand only while the key is held, so that no other frame
            // looks for an address.
            if response.hovered()
                && !response.dragged()
                && ui.input(|i| opens_links(i.modifiers))
                && let Some(pos) = response.hover_pos()
                && link_at(ui, pos, &rows, editor).is_some()
            {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            let can_copy = editor.can_copy();
            let caret = editor.selections().primary().head;
            let mut spell_action = None;
            let mut change_action = None;
            let spell_menu = opts
                .spell_menu
                .as_ref()
                .filter(|m| m.range.start <= caret && caret <= m.range.end);
            let spell_key = spell_menu.map(|m| (m.word.clone(), m.suggestions.clone()));
            // The menu is sized on the frame it opens; when its spelling
            // part arrives or changes later it is measured again, unseen,
            // and the frame is run again: no frame shows it too narrow and
            // wrapped (#413).
            let popup = egui::Popup::context_menu(&response);
            let resize = popup.is_open()
                && self
                    .menu_spell
                    .as_ref()
                    .is_some_and(|shown| *shown != spell_key);
            if resize {
                ui.ctx().request_discard("spelling menu resized");
            }
            let mut menu_shown = false;
            popup.sizing_pass(resize).show(|ui| {
                menu_shown = true;
                // Menu items stay on one line; the menu is as wide as its
                // widest item.
                ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
                let labels = &opts.menu;
                let mut done = false;
                // A misspelled word under the caret: suggestions first.
                if let Some(m) = spell_menu {
                    if m.suggestions.is_empty() {
                        ui.add_enabled(false, egui::Button::new(&m.no_suggestions));
                    }
                    for sug in m.suggestions.iter().take(5) {
                        if suggestion_button(ui, sug).clicked() {
                            editor.execute(Command::SetSelections(vec![(
                                m.range.start,
                                m.range.end,
                            )]));
                            editor.execute(Command::Insert(sug.clone()));
                            done = true;
                        }
                    }
                    ui.separator();
                    if ui.button(&m.add).clicked() {
                        spell_action = Some(SpellAction::Add(m.word.clone()));
                        done = true;
                    }
                    if ui.button(&m.ignore).clicked() {
                        spell_action = Some(SpellAction::Ignore(m.word.clone()));
                        done = true;
                    }
                    ui.separator();
                }
                if let Some(url) = &self.menu_link {
                    if ui.button(&labels.open_link).clicked() {
                        self.link_request = Some(url.clone());
                        done = true;
                    }
                    ui.separator();
                }
                if ui
                    .add_enabled(can_copy, egui::Button::new(&labels.cut))
                    .clicked()
                {
                    let linewise = editor.copy_is_linewise();
                    if let Some(t) = editor.execute(Command::Cut) {
                        mark_line_copy(ui.ctx(), linewise.then_some(&t));
                        ui.ctx().copy_text(t);
                    }
                    done = true;
                }
                if ui
                    .add_enabled(can_copy, egui::Button::new(&labels.copy))
                    .clicked()
                {
                    if let Some(t) = editor.copy() {
                        mark_line_copy(ui.ctx(), editor.copy_is_linewise().then_some(&t));
                        ui.ctx().copy_text(t);
                    }
                    done = true;
                }
                if ui.button(&labels.paste).clicked() {
                    if let Some(t) = arboard::Clipboard::new()
                        .and_then(|mut c| c.get_text())
                        .ok()
                        .filter(|t| !t.is_empty())
                    {
                        let cmd = if is_line_paste(ui.ctx(), &t) {
                            Command::PasteLines(t)
                        } else {
                            Command::Insert(t)
                        };
                        editor.execute(cmd);
                        pasted = true;
                    }
                    done = true;
                }
                ui.separator();
                if ui.button(&labels.select_all).clicked() {
                    editor.execute(Command::SelectAll);
                    done = true;
                }
                // A change at the caret: Stage and Discard (#929).
                let in_change = opts.changes.as_ref().is_some_and(|c| {
                    let rope = editor.document().rope();
                    text3_tools::changes::at_line(
                        &c.list,
                        rope.len_lines(),
                        rope.char_to_line(caret),
                    )
                    .is_some()
                });
                if in_change {
                    ui.separator();
                    if !labels.stage_change.is_empty() && ui.button(&labels.stage_change).clicked()
                    {
                        change_action = Some(true);
                        done = true;
                    }
                    if ui.button(&labels.discard_change).clicked() {
                        change_action = Some(false);
                        done = true;
                    }
                }
                if done {
                    changed = true;
                    response.request_focus();
                    ui.close();
                }
            });
            self.menu_spell = menu_shown.then_some(spell_key);

            if spell_action.is_some() {
                self.spell_action = spell_action;
            }
            if change_action.is_some() {
                self.change_action = change_action;
            }
            if !response.dragged() {
                self.block_from = None;
            }

            // Keyboard and text input.
            let mut moved_by_keyboard = false;
            // Scroll offset after Page Up/Down: the view moves with the
            // caret, so the caret keeps its place on screen.
            let mut page_top: Option<f32> = None;
            // What the frame's events did to the word before the caret.
            let mut typed: Option<Typed> = None;
            let mut close_words = false;
            close_words |= pasted;
            let mut accepted = false;
            editor.settle_closers();
            if response.has_focus() {
                let events = ui.input(|i| i.events.clone());
                for event in events {
                    // What the event before this one did.
                    editor.settle_closers();
                    // The suggestion list's keys come first (not while
                    // composing: the IME owns the keys then).
                    if self.preedit.is_empty()
                        && let Some(list) = &mut self.words
                    {
                        let mut key = list.key(&event);
                        // An earlier event of this frame changed the text
                        // or moved the caret: the list no longer fits, and
                        // the key does what it does without a list.
                        if key == ListKey::Accept && !list.fits(editor) {
                            key = ListKey::Close;
                        }
                        match key {
                            ListKey::Pass => {}
                            ListKey::Close => {
                                close_words = true;
                                self.words = None;
                            }
                            used => {
                                // Only this key press, not a repeat of it
                                // later in the frame.
                                ui.input_mut(|i| {
                                    if let Some(at) = i.events.iter().position(|e| e == &event) {
                                        i.events.remove(at);
                                    }
                                });
                                match used {
                                    ListKey::Accept => {
                                        if let Some(word) = list.selected_word().map(str::to_owned)
                                        {
                                            let prefix = list.prefix.clone();
                                            changed |= editor.complete_word(&prefix, &word);
                                            moved_by_keyboard = true;
                                            self.goal_x = None;
                                        }
                                        accepted = true;
                                        typed = None;
                                        self.words = None;
                                    }
                                    ListKey::Dismiss => {
                                        self.words_dismissed = true;
                                        self.words = None;
                                    }
                                    _ => {}
                                }
                                continue;
                            }
                        }
                    }
                    // A composed character that a waiting Vim command or the
                    // ignored keys are due: never text (#1276).
                    if let Event::Ime(ImeEvent::Commit(t)) = &event
                        && let Some(layer) = self.vim.as_deref_mut()
                        && (layer.vim.awaits_key() || layer.vim.deaf())
                    {
                        use text3_core::vim::Key as VKey;
                        self.preedit.clear();
                        let mut chars = t.chars();
                        match (chars.next(), chars.next()) {
                            (None, _) => {}
                            (Some(c), None) => {
                                let r = editor.vim_key(layer, VKey::ch(c));
                                self.vim_too_large |= r.too_large;
                                self.vim_notice = r.notice.or(self.vim_notice);
                                self.vim_request = r.request.or(self.vim_request);
                            }
                            // Not a target: the command is over.
                            _ => not_a_target(editor, layer),
                        }
                        changed = true;
                        moved_by_keyboard = true;
                        continue;
                    }
                    // The Vim layer (#959), not while composing (the IME owns
                    // the keys) and not for several carets typing in Insert.
                    let mut vim_done = false;
                    let vim_owns = self.vim.as_deref().is_some_and(|l| {
                        l.vim.mode() != text3_core::vim::Mode::Insert
                            || vim_insert_owns(editor, &event)
                    });
                    if let Some(layer) = self.vim.as_deref_mut()
                        && self.preedit.is_empty()
                        && vim_owns
                    {
                        // A selection made since the last key comes first.
                        editor.vim_sync(layer);
                        match vim_route(&event, layer.vim.mode()) {
                            // The Insert key is no name or target either.
                            VimRoute::Feed(_)
                                if matches!(
                                    event,
                                    Event::Key {
                                        key: Key::Insert,
                                        ..
                                    }
                                ) && layer.vim.awaits_key() =>
                            {
                                not_a_target(editor, layer);
                                vim_done = true;
                            }
                            VimRoute::Pass => {}
                            VimRoute::Swallow => vim_done = true,
                            VimRoute::Feed(key) => {
                                if key.code == text3_core::vim::KeyCode::Esc
                                    && editor.selections().len() > 1
                                {
                                    editor.execute(Command::SingleSelection);
                                }
                                // Home after a count is no digit of it.
                                if matches!(event, Event::Key { key: Key::Home, .. }) {
                                    layer.vim.reset_pending();
                                }
                                // Brackets close in Insert mode (#1132), but
                                // not in a macro: it types only its keys.
                                let mut close = None;
                                if let Some(rules) = &opts.pairs
                                    && layer.vim.recording().is_none()
                                    && layer.vim.mode() == text3_core::vim::Mode::Insert
                                {
                                    use text3_core::vim::KeyCode;
                                    match key.code {
                                        KeyCode::Char(c) => {
                                            close = editor.vim_typing(layer, c, rules, syntax);
                                        }
                                        KeyCode::Backspace => editor.vim_backspace(layer),
                                        _ => {}
                                    }
                                }
                                let r = editor.vim_key(layer, key);
                                if let Some(close) = close {
                                    editor.vim_close(layer, &close);
                                }
                                self.vim_too_large |= r.too_large;
                                self.vim_notice = r.notice.or(self.vim_notice);
                                self.vim_request = r.request.or(self.vim_request);
                                vim_done = r.handled;
                            }
                        }
                        if vim_done {
                            changed = true;
                            moved_by_keyboard = true;
                            self.goal_x = None;
                            self.column_mode = None;
                            if layer.vim.mode() != text3_core::vim::Mode::Insert {
                                close_words = true;
                                self.words = None;
                                continue;
                            }
                        }
                    }
                    if matches!(event, Event::Text(_) | Event::Ime(ImeEvent::Commit(_))) {
                        self.words_typed = true;
                    }
                    match words_effect(&event) {
                        Some(Typed::Word) => typed = Some(Typed::Word),
                        Some(Typed::Back) => typed = Some(Typed::Back),
                        Some(Typed::Other) => {
                            typed = Some(Typed::Other);
                            close_words = true;
                            self.words = None;
                        }
                        None => {}
                    }
                    if let Event::MouseWheel { .. } = event
                        && !self.pointer_on_words(ui)
                    {
                        close_words = true;
                    }
                    if vim_done {
                        continue;
                    }
                    if self.handle_column_event(editor, &event, tab) {
                        self.goal_x = None;
                        changed = true;
                        moved_by_keyboard = true;
                        continue;
                    }

                    // With wrapping, Home/End (and Cmd+Left/Right on macOS)
                    // go to the start/end of the display row.
                    if let (
                        Some(_),
                        Event::Key {
                            key,
                            pressed: true,
                            modifiers: m,
                            ..
                        },
                    ) = (wrap_cols, &event)
                        && ((matches!(key, Key::Home | Key::End) && !document_edge_mods(m))
                            || (m.mac_cmd && matches!(key, Key::ArrowLeft | Key::ArrowRight)))
                        && !m.alt
                        && self.preedit.is_empty()
                        // Macros record line-based moves, which replay alike.
                        && !editor.is_recording()
                    {
                        let rows = self.rows(editor, tab, wrap_cols);
                        let to_end = matches!(key, Key::End | Key::ArrowRight);
                        let to_text = !to_end && self.home_to_text();
                        let rope = editor.document().rope();
                        let sels = editor.selections();
                        let primary = sels.primary();
                        // No rows at the primary caret yet (a large file
                        // still being wrapped, far from the view): the
                        // editor's line Home/End below.
                        if rows.row_edge(rope, primary.head, to_end).is_some() {
                            let mut list: Vec<_> =
                                sels.iter().copied().filter(|s| *s != primary).collect();
                            list.push(primary);
                            // Other carets without rows yet: their line's
                            // start or end.
                            let line_edge = |head: usize| {
                                let line = rope.char_to_line(head);
                                if to_end {
                                    line_content_end(rope, line)
                                } else if to_text {
                                    text3_core::selection::line_home(rope, head)
                                } else {
                                    rope.line_to_char(line)
                                }
                            };
                            // On its line's first row Home goes to the
                            // text first (#1195), if that is on the row.
                            let edge = |head: usize| {
                                let at = rows.row_edge(rope, head, to_end)?;
                                if !to_text || at != rope.line_to_char(rope.char_to_line(head)) {
                                    return Some(at);
                                }
                                let home = text3_core::selection::line_home(rope, head);
                                let same = rows.row_edge(rope, home, false) == Some(at);
                                Some(if same { home } else { at })
                            };
                            let pairs: Vec<(usize, usize)> = list
                                .iter()
                                .map(|s| {
                                    let head = edge(s.head).unwrap_or_else(|| line_edge(s.head));
                                    (if m.shift { s.anchor } else { head }, head)
                                })
                                .collect();
                            editor.execute(Command::SetSelections(pairs));
                            self.goal_x = None;
                            changed = true;
                            moved_by_keyboard = true;
                            continue;
                        }
                    }
                    // With wrapping, Up/Down move by display row.
                    if let (
                        Some(_),
                        Event::Key {
                            key,
                            pressed: true,
                            modifiers: m,
                            ..
                        },
                    ) = (wrap_cols, &event)
                        && matches!(key, Key::ArrowUp | Key::ArrowDown)
                        && !m.alt
                        && !m.command
                        && !m.ctrl
                        && self.preedit.is_empty()
                        && !editor.is_recording()
                    {
                        let rows = self.rows(editor, tab, wrap_cols);
                        let down = *key == Key::ArrowDown;
                        let rope = editor.document().rope();
                        let all: Vec<_> = editor.selections().iter().copied().collect();
                        let goals = self.take_goal_x(&all).unwrap_or_else(|| {
                            all.iter()
                                .map(|s| caret_x(ui, s.head, &rows, editor))
                                .collect()
                        });
                        let last_row = rows.count().saturating_sub(1);
                        let len = rope.len_chars();
                        let pairs: Vec<(usize, usize)> = all
                            .iter()
                            .zip(&goals)
                            .map(|(s, &x)| {
                                let (line, col) = text3_core::selection::line_col(rope, s.head);
                                let r = rows.row_of(line, col);
                                let head = match (down, r) {
                                    (false, 0) => 0,
                                    (true, r) if r >= last_row => len,
                                    (false, r) => hit_row(ui, r - 1, x, &rows, editor),
                                    (true, r) => hit_row(ui, r + 1, x, &rows, editor),
                                };
                                (if m.shift { s.anchor } else { head }, head)
                            })
                            .collect();
                        let pairs = primary_last(pairs, editor.selections());
                        editor.execute(Command::SetSelections(pairs));
                        self.keep_goal_x(editor, goals);
                        changed = true;
                        moved_by_keyboard = true;
                        continue;
                    }
                    // Page Up/Down move every caret a screen of display rows
                    // (one less, so a row stays in view), keeping the goal
                    // column, and the view scrolls with them (#209).
                    if let Event::Key {
                        key: key @ (Key::PageUp | Key::PageDown),
                        pressed: true,
                        modifiers: m,
                        ..
                    } = &event
                        && !m.alt
                        && !m.command
                        && !m.ctrl
                        && self.preedit.is_empty()
                    {
                        // Handled here: nothing else may act on it.
                        ui.input_mut(|i| i.events.retain(|e| e != &event));
                        let down = *key == Key::PageDown;
                        let step = ((viewport.height() / row_h).floor() as usize)
                            .saturating_sub(1)
                            .max(1);
                        changed = true;
                        moved_by_keyboard = true;
                        let rows = self.rows(editor, tab, wrap_cols);
                        let rope = editor.document().rope();
                        let row_of = |head: usize| {
                            let (line, col) = text3_core::selection::line_col(rope, head);
                            rows.row_of(line, col)
                        };
                        let all: Vec<_> = editor.selections().iter().copied().collect();
                        let primary = editor.selections().primary();
                        // Goals, one per selection: with wrapping the x
                        // positions Up/Down by display row keep; without,
                        // the editor's goal columns, which Up/Down keep.
                        let goal_x = if wrap_cols.is_some() {
                            let xs = self.take_goal_x(&all).unwrap_or_else(|| {
                                all.iter()
                                    .map(|s| caret_x(ui, s.head, &rows, editor))
                                    .collect()
                            });
                            Some(xs)
                        } else {
                            self.goal_x = None;
                            None
                        };
                        let goal_cols = editor.goal_columns();
                        let last_row = rows.count().saturating_sub(1);
                        let len = rope.len_chars();
                        let land = |i: usize, row: usize| -> usize {
                            if let Some(xs) = &goal_x {
                                return hit_row(ui, row, xs[i], &rows, editor);
                            }
                            let line = rows.at(row).line;
                            let start = rope.line_to_char(line);
                            let at = (start + goal_cols[i]).min(line_content_end(rope, line));
                            if text3_core::grapheme::is_boundary(rope, at) {
                                at
                            } else {
                                text3_core::grapheme::prev_boundary(rope, at)
                            }
                        };
                        let pairs: Vec<(usize, usize)> = all
                            .iter()
                            .enumerate()
                            .map(|(i, s)| {
                                let head = match (down, row_of(s.head)) {
                                    (false, 0) => 0,
                                    (true, r) if r >= last_row => len,
                                    (false, r) => land(i, r.saturating_sub(step)),
                                    (true, r) => land(i, (r + step).min(last_row)),
                                };
                                (if m.shift { s.anchor } else { head }, head)
                            })
                            .collect();
                        let pairs = primary_last(pairs, editor.selections());
                        let old_row = row_of(primary.head);
                        let new_head = pairs.last().map_or(primary.head, |p| p.1);
                        let new_row = row_of(new_head);
                        let base = page_top.unwrap_or(viewport.min.y);
                        let max_top = (content_h - viewport.height()).max(0.0);
                        let dy = (new_row as f32 - old_row as f32) * row_h;
                        page_top = Some((base + dy).clamp(0.0, max_top));
                        if editor.is_recording() {
                            // Macros record line-based moves: as many
                            // document lines as the primary caret crosses
                            // here (at least one), so recording and replay
                            // agree, also over folds and wrapped lines.
                            let lines = rope
                                .char_to_line(new_head)
                                .abs_diff(rope.char_to_line(primary.head))
                                .max(1);
                            editor.execute(Command::Page {
                                down,
                                extend: m.shift,
                                lines,
                            });
                            self.goal_x = None;
                            continue;
                        }
                        editor.execute(Command::SetSelections(pairs));
                        match goal_x {
                            Some(xs) => self.keep_goal_x(editor, xs),
                            None => editor.set_goal_columns(goal_cols),
                        }
                        continue;
                    }
                    // Brackets and quotes close (#1132): typed ones only,
                    // not pasted or composed text.
                    if let Some(rules) = &opts.pairs
                        && self.preedit.is_empty()
                        && match &event {
                            Event::Text(t) => {
                                let mut chars = t.chars();
                                let one = chars.next().filter(|_| chars.next().is_none());
                                one.is_some_and(|c| editor.type_paired(c, rules, syntax))
                            }
                            Event::Key {
                                key: Key::Backspace,
                                pressed: true,
                                modifiers: m,
                                ..
                            } => !m.any() && editor.backspace_pair(),
                            _ => false,
                        }
                    {
                        self.goal_x = None;
                        changed = true;
                        moved_by_keyboard = true;
                        continue;
                    }
                    if let Some(done) = self.handle_event(ui, editor, &event, &opts.indent) {
                        self.goal_x = None;
                        changed = true;
                        moved_by_keyboard |= done;
                    }
                }
            }
            if !response.has_focus() {
                self.column_mode = None;
                // An operator waiting for the search prompt keeps waiting:
                // the prompt has the keyboard (#1269).
                if let Some(v) = self.vim.as_deref_mut()
                    && v.vim.search_count().is_none()
                {
                    v.vim.reset_pending();
                }
            }
            if changed && !moved_by_keyboard {
                self.goal_x = None;
            }
            // A click in the text closes the list.
            if response.clicked() || response.drag_started() || response.secondary_clicked() {
                close_words = true;
            }
            changed |= self.update_words(
                editor,
                opts,
                WordsFrame {
                    typed,
                    close: close_words || !response.has_focus(),
                    accepted,
                    column_active,
                },
            );
            if let Some(list) = &mut self.words {
                list.frame = frame_nr;
            }

            // The mode shown follows the selection, however it was made.
            if let Some(v) = self.vim.as_deref_mut()
                && response.has_focus()
            {
                editor.vim_sync(v);
            }
            // PRIMARY is updated after a drag ends, or immediately for a
            // keyboard selection. Only the focused pane offers it: split
            // panes can show the same document. Comparing positions and
            // revision is cheap even when the selected text is very large.
            #[cfg(any(target_os = "linux", test))]
            if response.has_focus() && ui.input(|i| i.focused && !i.pointer.primary_down()) {
                let revision = editor.document().revision();
                let selections = editor.selections();
                if self
                    .primary_offered
                    .as_ref()
                    .is_none_or(|(rev, old)| *rev != revision || old != selections)
                {
                    if let Some(text) = primary_selection_text(editor) {
                        ui.output_mut(|o| {
                            o.commands
                                .push(egui::OutputCommand::TextSelectionSettled(text));
                        });
                    }
                    self.primary_offered = Some((revision, selections.clone()));
                }
            }
            // Block caret in the Vim Normal and Visual modes (#959).
            let vim_block = self
                .vim
                .as_deref()
                .is_some_and(|v| v.vim.mode() != text3_core::vim::Mode::Insert);
            // Paint visible rows. Text and folds may have changed. The
            // rows from before the frame's events are let go first: while
            // they share the wrap's rows, an edit's update copies them
            // (#821: 3 MiB a keystroke in 2 MiB).
            drop(rows);
            let rows = self.rows(editor, tab, wrap_cols);
            self.screen_rows = (viewport.height() / row_h).ceil() as usize;
            if wrap_cols.is_some() {
                self.shown = Some(Shown {
                    rows: rows.clone(),
                    rev: editor.document().revision(),
                    top: viewport.min.y,
                    height: viewport.height(),
                });
            }
            let visible = viewport.translate(origin.to_vec2()).intersect(rect);
            // A page key scrolls below and egui runs this pass again at once:
            // the page left behind would be laid out for nothing (#1284).
            let drawn_again = page_top.is_some()
                && ui.ctx().current_pass_index() == 0
                && ui.ctx().options(|o| o.max_passes.get()) > 1;
            // The strip sits at the visible area's right edge, left of the
            // scroll bar (which floats over the content's edge).
            let bar = ui.spacing().scroll.bar_width + ui.spacing().scroll.bar_outer_margin;
            // Its top and bottom come from the scroll area's clip, not from
            // `visible`: egui rounds the content's origin to pixels, so
            // `visible` shifts by part of a pixel with the offset, and the
            // drag would turn that into a different offset each frame.
            let clip = ui.clip_rect();
            let strip = mini.then(|| {
                Rect::from_min_max(
                    pos2(visible.right() - bar - MINI_W, clip.top()),
                    pos2(visible.right() - bar, clip.bottom()),
                )
            });
            let text_clip = match strip {
                Some(s) => Rect::from_min_max(visible.min, pos2(s.left() - 1.0, visible.bottom())),
                None => visible,
            };
            let painter = ui.painter_at(text_clip);
            // Bold token styles are drawn into the galleys (#978).
            let bold = palette.ui.styles.has_bold();
            let first = (viewport.min.y / row_h).floor().max(0.0) as usize;
            let last = ((viewport.max.y / row_h).ceil() as usize + 1).min(rows.count());
            let rope = editor.document().rope();
            self.visible_lines = if last > first {
                rows.at(first).line..rows.at(last - 1).line + 1
            } else {
                0..0
            };
            // While paging, the next page is laid out after the frame that
            // shows this one; egui keeps a row's layout as long as every pass
            // asks for it. So the pass that only scrolls asks for the page it
            // goes to, and the next pass finds it done.
            let page = last.saturating_sub(first);
            if let Some(top) = page_top {
                self.paging = Some((top > viewport.min.y, top));
            } else if moved_by_keyboard || changed || !response.has_focus() {
                self.paging = None;
            }
            // Scrolled by anything else, the view is not being paged.
            self.paging = self
                .paging
                .filter(|(_, top)| page_top.is_some() || (viewport.min.y - top).abs() < 1.0);
            let ahead = match (page_top, self.paging) {
                (Some(top), _) if drawn_again => {
                    let first = (top / row_h).floor().max(0.0) as usize;
                    first..(first + page).min(rows.count())
                }
                (None, Some((down, _))) if ui.ctx().current_pass_index() == 0 => {
                    if down {
                        last..(last + page).min(rows.count())
                    } else {
                        first.saturating_sub(page)..first
                    }
                }
                _ => 0..0,
            };
            #[cfg(test)]
            {
                self.ahead = ahead.clone();
            }
            if !ahead.is_empty() {
                let mut lines = LineWalker::new(rope);
                for row in ahead {
                    let seg = rows.at(row);
                    layout_line(ui, seg, lines.get(seg.line), editor.document());
                }
            }
            let last = if drawn_again { first } else { last };
            // Underlines moved through this frame's edits: drawn where they
            // were found, the frame a key is typed showed every underline
            // after it a character out of place (#743).
            let spelling = moved_through_edits(editor.document(), spelling_rev, &opts.spelling);
            // High-contrast palettes draw the spelling underline thicker.
            let spell_stroke = if palette.border == palette.text {
                2.0
            } else {
                1.0
            };
            let sels: Vec<_> = editor.selections().iter().copied().collect();
            let primary_head = editor.selections().primary().head;
            // Lines holding a caret: their numbers stand out (#195).
            let caret_lines: Vec<usize> = sels.iter().map(|s| rope.char_to_line(s.head)).collect();
            // Open-fold markers show while the pointer is over the gutter.
            let gutter_hover = response.hover_pos().is_some_and(|p| p.x < text_x);
            // Change marks' hover text (#466): the pointer over the
            // gutter's left edge.
            let gutter_pointer = response
                .hover_pos()
                .filter(|p| opts.changes.is_some() && p.x < text_x);
            let mut change_tip: Option<&String> = None;
            // The bracket pair at the primary caret, outlined below.
            let brackets = (editor.selections().len() == 1)
                .then(|| text3_core::selection::matching_bracket(rope, primary_head, 20_000))
                .flatten();
            let mut caret_rect = None;
            // The selected word's other places (#1135); Find shows its own.
            let same_words = (opts.mark_word && highlights.is_empty())
                .then(|| editor.selected_word())
                .flatten()
                .map(|word| same_words(rope, word, row_lines(&rows, first..last)))
                .unwrap_or_default();
            // A theme's own gutter background (#934); none unless set.
            if let (true, Some(c)) = (opts.gutter, palette.ui.gutter) {
                painter.rect_filled(
                    Rect::from_min_max(origin, pos2(text_x, origin.y + content_h)),
                    0.0,
                    c,
                );
            }
            // The column guide (#1136), behind the text and the selection.
            // Its place counts cells, so it moves with zoom and scrolling.
            let guide = opts.guide.map(|n| text_x + n as f32 * char_w);
            let guide_line = |y: egui::Rangef| {
                if let Some(x) = guide {
                    painter.vline(x, y, Stroke::new(1.0, palette.control));
                }
            };
            guide_line(ui.clip_rect().y_range());
            // Indent guides (#1157), each row's behind its selection too.
            let levels = opts.indent_guides.map(|step| {
                let lines = row_lines(&rows, first..last);
                Guides::new(rope, lines, tab, step, rope.char_to_line(primary_head))
            });
            // The next pass checks the spelling of what was drawn last.
            if !drawn_again {
                self.long_parts.clear();
            }
            // The rows' lines, read top to bottom (#311).
            let mut lines = LineWalker::new(rope);
            let mut marks = opts
                .invisibles
                .then(|| Marks::new(&painter, palette.muted, font.size, row_h));
            // The columns in view: marks outside them are not drawn.
            let seen = ui.clip_rect().x_range();
            let match_outline = palette.find_match_outline();
            // Opaque, so that a selected match does not mix two fills.
            let selection_fill = palette.text_selection();
            for row in first..last {
                #[cfg(test)]
                {
                    self.rows_drawn += 1;
                }
                let seg = rows.at(row);
                let line = seg.line;
                let y = origin.y + row as f32 * row_h;
                let at = lines.get(line);
                let RowLayout {
                    galley,
                    from: start,
                    to: clip_end,
                    x: dx,
                    clipped,
                } = layout_line(ui, seg, at, editor.document());
                let LineSpan {
                    start: line_start,
                    content_end,
                    end: line_end,
                } = at.span;
                if content_end - line_start > LONG_LINE {
                    match self.long_parts.last_mut() {
                        Some(p) if p.end >= start && p.start <= start => {
                            p.end = p.end.max(clip_end)
                        }
                        _ => self.long_parts.push(start..clip_end),
                    }
                }
                self.max_width = self.max_width.max(if clipped {
                    let mut long = long_lines.borrow_mut();
                    let start = line_start;
                    let text = at.text.slice(..content_end - start);
                    long.width(editor.document(), Line { start, text }, tab) as f32 * char_w
                } else {
                    galley.size().x
                });
                let seg_end = if clipped {
                    clip_end
                } else {
                    seg.end
                        .map_or(content_end, |e| (line_start + e).min(content_end))
                };
                // Where this row's text starts (shifted for clipped lines).
                let gx = text_x + dx;
                // Where this row's chars end for selection purposes: a
                // wrapped row ends where the next begins.
                let row_end = if seg.last { line_end } else { seg_end };
                let x_of = |idx: usize| -> f32 {
                    let col = idx.clamp(start, seg_end) - start;
                    gx + galley.pos_from_cursor(CCursor::new(col)).min.x
                };

                // A theme's current-line colour (#934); none unless set.
                if let Some(c) = palette.ui.current_line
                    && caret_lines.contains(&line)
                    && seg.start == 0
                {
                    painter.rect_filled(
                        Rect::from_min_max(pos2(text_x, y), pos2(rect.right(), y + row_h)),
                        0.0,
                        c,
                    );
                    guide_line(egui::Rangef::new(y, y + row_h));
                }
                // A wrapped line's further rows start at the edge.
                if let (Some(levels), 0) = (&levels, seg.start) {
                    for (cells, own) in levels.of(line) {
                        let x = text_x + cells * char_w;
                        if !seen.contains(x) {
                            continue;
                        }
                        // `border` and `control` are one colour there.
                        let width = if own && palette.high_contrast {
                            2.0
                        } else {
                            1.0
                        };
                        let color = if own { palette.control } else { palette.border };
                        let y = egui::Rangef::new(y, y + row_h);
                        painter.vline(x, y, Stroke::new(width, color));
                    }
                }
                // Find matches: fills under the selection, cues over it.
                let first_hit = highlights.partition_point(|h| h.end <= start);
                let hits = || {
                    highlights[first_hit..]
                        .iter()
                        .enumerate()
                        .take_while(|(_, h)| h.start < row_end)
                        .map(|(i, h)| {
                            let x0 = x_of(h.start.max(start));
                            let x1 = x_of(h.end.min(seg_end)).max(x0 + 2.0);
                            (
                                opts.current_match == Some(first_hit + i),
                                Rect::from_min_max(pos2(x0, y), pos2(x1, y + row_h)),
                            )
                        })
                };
                for (current, at) in hits() {
                    painter.rect_filled(
                        at,
                        2.0,
                        if current {
                            palette.find_match_current_bg()
                        } else {
                            palette.find_match_bg()
                        },
                    );
                }

                for s in &sels {
                    let r = s.range();
                    // A selection starting at the next line's first char
                    // does not touch this line's break.
                    let starts_after =
                        r.start > row_end || (r.start == row_end && row_end > seg_end);
                    if r.is_empty() || r.end <= start || starts_after || r.start >= row_end {
                        continue;
                    }
                    let x0 = x_of(r.start.max(start));
                    let mut x1 = x_of(r.end.min(seg_end));
                    if seg.last && r.end > content_end && line_end > content_end {
                        x1 += char_w * 0.6; // show that the line break is selected
                    }
                    painter.rect_filled(
                        Rect::from_min_max(pos2(x0, y), pos2(x1, y + row_h)),
                        0.0,
                        selection_fill,
                    );
                }
                for (current, at) in hits() {
                    // A theme's own `match-current` shows while selected.
                    if let (true, Some(c)) = (current, palette.ui.find_match_current) {
                        painter.rect_filled(at, 2.0, c);
                    }
                    // A fill that needs no outline still shows as one
                    // where the selection covers it.
                    let c = match_outline.unwrap_or(if current {
                        palette.find_match_current_bg()
                    } else {
                        palette.find_match_bg()
                    });
                    let width = if current { 2.0 } else { 1.0 };
                    painter.rect_stroke(
                        at,
                        2.0,
                        egui::Stroke::new(width, c),
                        egui::StrokeKind::Inside,
                    );
                }

                // An outline only, where matches of Find are filled.
                let first_same = same_words.partition_point(|w| w.end <= start);
                for w in same_words[first_same..]
                    .iter()
                    .take_while(|w| w.start < seg_end)
                {
                    let at = Rect::from_min_max(
                        pos2(x_of(w.start.max(start)), y),
                        pos2(x_of(w.end.min(seg_end)), y + row_h),
                    );
                    let width = if palette.high_contrast { 2.0 } else { 1.0 };
                    painter.rect_stroke(
                        at,
                        2.0,
                        Stroke::new(width, palette.muted),
                        egui::StrokeKind::Inside,
                    );
                }

                // A colour's bar (#1158), behind the letters that reach
                // down to it.
                if let Some(swatches) = opts.swatches {
                    use crate::swatches::BESIDE;
                    let from = start.saturating_sub(BESIDE).max(line_start);
                    let to = (seg_end + BESIDE).min(content_end);
                    let text: Vec<char> = rope.slice(from..to).chars().collect();
                    let style = |i: usize| {
                        let doc = editor.document();
                        text3_app::pairs::style_at(doc, swatches.spans_at?, syntax, from + i)
                    };
                    for (value, [r, g, b, a]) in crate::swatches::find(&text, swatches.lang, style)
                    {
                        let (a0, a1) = (from + value.start, from + value.end);
                        let (a0, a1) = (a0.max(start), a1.min(seg_end));
                        if a0 >= a1 {
                            continue;
                        }
                        // Under the baseline, so that the feet of the letters
                        // stay clear of it (#1180).
                        let pixel = 1.0 / ui.pixels_per_point();
                        let (least, outline) = if palette.high_contrast {
                            (4.0, 1.0)
                        } else {
                            (3.0, pixel)
                        };
                        let bottom = y + row_h;
                        let baseline = galley.rows.first().and_then(|row| {
                            let glyph = row.row.glyphs.get(a0 - start)?;
                            Some(y + row.pos.y + glyph.pos.y)
                        });
                        let top = baseline.map_or(bottom, |b| (b / pixel).ceil() * pixel);
                        let top = top.min(bottom - least);
                        let color = egui::Color32::from_rgba_unmultiplied(r, g, b, a);
                        painter.rect(
                            Rect::from_min_max(pos2(x_of(a0), top), pos2(x_of(a1), bottom)),
                            0.0,
                            crate::theme::over(color, palette.canvas),
                            Stroke::new(outline, palette.control),
                            egui::StrokeKind::Inside,
                        );
                    }
                }

                let caret_line = caret_lines.contains(&line);
                // Bookmark: a small accent dot in the margin left of the
                // number, first row of the line only.
                if seg.start == 0 && opts.gutter && opts.marks.binary_search(&line).is_ok() {
                    let digits_w = (line_count0.to_string().len().max(3)) as f32 * char_w;
                    let numbers = text_x - 2.0 * char_w - digits_w - origin.x;
                    let (x, r) =
                        bookmark_dot(numbers - 0.6 * char_w, numbers, palette.high_contrast);
                    painter.circle_filled(pos2(origin.x + x, y + row_h / 2.0), r, palette.accent);
                }
                // Change marks (#466): every row of the line; a folded
                // row stands for the lines it hides.
                if let Some(ch) = &opts.changes {
                    use text3_tools::changes::{deleted_before, kind_at, kind_in};
                    let wide = palette.high_contrast;
                    let next_line = if seg.last {
                        if row + 1 < rows.count() {
                            rows.at(row + 1).line
                        } else {
                            line_count0
                        }
                    } else {
                        line + 1
                    };
                    let kind = if next_line > line + 1 {
                        kind_in(&ch.list, line..next_line)
                    } else {
                        kind_at(&ch.list, line)
                    };
                    let gx0 = origin.x;
                    if let Some(k) = kind {
                        let row_rect = Rect::from_min_size(pos2(gx0, y), vec2(0.0, row_h));
                        let c = if k == text3_tools::changes::MarkKind::Added {
                            palette.change_added_colour()
                        } else {
                            palette.change_modified_colour()
                        };
                        change_bar(&painter, k, row_rect, origin.y, wide, c);
                    }
                    let deleted_here = seg.start == 0 && deleted_before(&ch.list, line);
                    let deleted_end = seg.last
                        && line + 1 == line_count0
                        && deleted_before(&ch.list, line_count0);
                    if deleted_here {
                        deleted_mark(&painter, gx0, y, wide, palette.change_deleted_colour());
                    }
                    if deleted_end {
                        deleted_mark(
                            &painter,
                            gx0,
                            y + row_h,
                            wide,
                            palette.change_deleted_colour(),
                        );
                    }
                    if let Some(p) = gutter_pointer
                        && p.x < gx0 + 8.0
                        && p.y >= y
                        && p.y < y + row_h
                    {
                        let near_top = deleted_here && p.y < y + 4.0;
                        let near_bottom = deleted_end && p.y > y + row_h - 4.0;
                        change_tip = if near_top || near_bottom {
                            Some(&ch.tips[2])
                        } else {
                            match kind {
                                Some(text3_tools::changes::MarkKind::Added) => Some(&ch.tips[0]),
                                Some(_) => Some(&ch.tips[1]),
                                None if deleted_here || deleted_end => Some(&ch.tips[2]),
                                None => None,
                            }
                        };
                    }
                }
                if seg.start == 0 && opts.gutter {
                    painter.text(
                        pos2(text_x - 2.0 * char_w, y),
                        Align2::RIGHT_TOP,
                        (line + 1).to_string(),
                        font.clone(),
                        if caret_line {
                            palette.line_number_active_colour()
                        } else {
                            palette.muted
                        },
                    );
                }
                let folded = editor.is_folded_at(line_start);
                if seg.start == 0
                    && opts.gutter
                    && (folded || ((gutter_hover || caret_line) && editor.is_fold_start(line, tab)))
                {
                    painter.text(
                        pos2(text_x - 0.9 * char_w, y),
                        Align2::CENTER_TOP,
                        if folded { "▸" } else { "▾" },
                        font.clone(),
                        palette.muted,
                    );
                }
                let shown = if bold {
                    theme::emboldened(ui.ctx(), galley.clone())
                } else {
                    galley.clone()
                };
                painter.galley(pos2(gx, y), shown, palette.text);
                if let Some(marks) = &mut marks {
                    for (i, c) in rope.chars_at(start).take(seg_end - start).enumerate() {
                        let Some(mark) = mark_of(c) else { continue };
                        let i = start + i;
                        let x0 = x_of(i);
                        if x0 > seen.max {
                            break;
                        }
                        let x1 = x_of(i + 1);
                        // The joiner inside an emoji shows in the emoji.
                        let inside = c == '\u{200D}'
                            && !text3_core::grapheme::is_boundary(rope, i + 1)
                            && rope.get_char(i + 1).is_some_and(joins);
                        if x1 >= seen.min && !inside {
                            marks.character(mark, x0, x1, y);
                        }
                    }
                    if seg.last && seg_end == content_end {
                        // After the sign of a folded part.
                        let fold = if folded { 4.0 * char_w } else { 0.0 };
                        let line_break: String = rope.slice(content_end..line_end).into();
                        marks.line_end(end_name(&line_break), x_of(seg_end) + fold, y);
                    }
                    marks.end_row();
                }
                // Misspelled words: a wavy line under the text, after the
                // selection so it shows on selected text too.
                let first_sp = spelling.partition_point(|r| r.end <= start);
                for r in spelling[first_sp..]
                    .iter()
                    .take_while(|r| r.start < seg_end)
                {
                    let x0 = x_of(r.start.max(start));
                    let x1 = x_of(r.end.min(seg_end));
                    if x1 <= x0 {
                        continue;
                    }
                    let base = y + font.size * 1.05 + 2.0;
                    let step = 2.0;
                    let mut pts = Vec::new();
                    let mut x = x0;
                    let mut up = true;
                    while x <= x1 {
                        pts.push(pos2(x, if up { base - 1.5 } else { base + 0.5 }));
                        x += step;
                        up = !up;
                    }
                    painter.add(egui::Shape::line(
                        pts,
                        Stroke::new(spell_stroke, palette.error),
                    ));
                }
                if folded && seg.last {
                    let x = gx + galley.size().x + char_w;
                    let r = Rect::from_min_size(pos2(x, y + 2.0), vec2(char_w * 3.0, row_h - 4.0));
                    painter.rect_filled(r, 3.0, palette.surface);
                    painter.text(
                        r.center(),
                        Align2::CENTER_CENTER,
                        "…",
                        font.clone(),
                        palette.muted,
                    );
                }

                if let Some((a, b)) = brackets {
                    for i in [a, b] {
                        if i >= start && i < seg_end {
                            let r = Rect::from_min_max(
                                pos2(x_of(i), y + 1.0),
                                pos2(x_of(i + 1).max(x_of(i) + 2.0), y + row_h - 1.0),
                            );
                            painter.rect_stroke(
                                r,
                                2.0,
                                Stroke::new(1.0, palette.bracket_match_colour()),
                                egui::StrokeKind::Inside,
                            );
                        }
                    }
                }
                for s in &sels {
                    // A caret at a wrap point shows at the next row's start.
                    let on_row = s.head >= start
                        && (s.head < seg_end
                            || (seg.last
                                && s.head <= content_end
                                && (!clipped || s.head == seg_end)));
                    if !on_row {
                        continue;
                    }
                    let x = x_of(s.head);
                    let caret = Rect::from_min_size(pos2(x, y), vec2(2.0, row_h));
                    if s.head == primary_head {
                        caret_rect = Some(caret);
                        if !self.preedit.is_empty() {
                            let g = ui.fonts_mut(|f| {
                                f.layout_no_wrap(self.preedit.clone(), font.clone(), palette.text)
                            });
                            let bg = Rect::from_min_size(pos2(x, y), g.size());
                            painter.rect_filled(bg, 0.0, palette.surface);
                            painter.galley(pos2(x, y), g.clone(), palette.text);
                            painter.line_segment(
                                [
                                    pos2(x, y + row_h - 1.0),
                                    pos2(x + g.size().x, y + row_h - 1.0),
                                ],
                                Stroke::new(1.0, palette.text),
                            );
                        }
                    }
                    if vim_block {
                        // Normal and Visual: a block, translucent so the
                        // letter under it stays readable.
                        let block = Rect::from_min_size(pos2(x, y), vec2(char_w, row_h));
                        painter.rect_filled(block, 0.0, palette.text.gamma_multiply(0.5));
                    } else {
                        painter.rect_filled(caret, 0.0, palette.text);
                    }
                }
            }

            if let Some(strip) = strip {
                self.minimap(
                    ui, id, strip, &rows, editor, syntax, palette, tab, row_h, viewport,
                );
            }

            if let Some(tip) = change_tip {
                egui::Tooltip::always_open(
                    ui.ctx().clone(),
                    ui.layer_id(),
                    response.id.with("change-tip"),
                    egui::PopupAnchor::Pointer,
                )
                .show(|ui| ui.label(tip.as_str()));
            }
            // Caret rect for IME placement and scrolling, even off-screen.
            let caret_rect = caret_rect.unwrap_or_else(|| {
                let (line, col) = text3_core::selection::line_col(rope, primary_head);
                let row = rows.row_of(line, col);
                let l = layout_row(ui, rows.at(row), editor);
                let x = if (l.from..=l.to).contains(&primary_head) {
                    let c = primary_head - l.from;
                    text_x + l.x + l.galley.pos_from_cursor(CCursor::new(c)).min.x
                } else {
                    // Outside a clipped window: by its column.
                    let mut long = long_lines.borrow_mut();
                    text_x
                        + long.column_of(editor.document(), Line::of(rope, line), tab, col) as f32
                            * char_w
                };
                Rect::from_min_size(pos2(x, origin.y + row as f32 * row_h), vec2(2.0, row_h))
            });
            #[cfg(test)]
            {
                let y = caret_rect.min.y - origin.y;
                self.caret_shown = y >= viewport.min.y - 0.5 && y + row_h <= viewport.max.y + 0.5;
            }
            let reveal = std::mem::take(&mut self.reveal_requested);
            // After Page Up/Down, scroll by the caret's move, unless that
            // leaves the caret out of view (it was off screen, or later
            // keys in this frame moved it on).
            let paged = page_top.filter(|&top| {
                let y = caret_rect.min.y - origin.y;
                !reveal && y >= top - 0.5 && y + row_h <= top + viewport.height() + 0.5
            });
            // Where a scroll to the caret puts it: with some room beside
            // and under it, and clear of the minimap (#1275). Less room in a
            // pane too narrow for it, or egui would not scroll at all.
            let spare = viewport.width() - mini_w - caret_rect.width();
            let beside = (spare / 2.0 - ui.spacing().item_spacing.x)
                .min(char_w * 4.0)
                .max(0.0);
            let around = Rect::from_min_max(
                caret_rect.min - vec2(beside, row_h),
                caret_rect.max + vec2(beside + mini_w, row_h),
            );
            // The caret's place along its row; a line wider than any seen
            // before widens the content in the next pass.
            let along = caret_rect.max.x - text_x;
            let content_w = gutter_w + self.max_width.max(along) + 4.0 * char_w + mini_w;
            if let Some(top) = paged {
                // The new offset is set when the scroll area starts, and egui
                // runs this pass again at once: Page Down shows the new page
                // in this frame instead of first drawing the old one (#290).
                // Without the second pass it lands in the next frame.
                self.page_offset = Some(top);
                // Sideways as well (#1275), in that same pass.
                if wrap_cols.is_none() {
                    let (left, right) = (around.min.x - origin.x, around.max.x - origin.x);
                    let x = if right > viewport.max.x {
                        Some(right - viewport.width())
                    } else {
                        (left < viewport.min.x).then_some(left.max(0.0))
                    };
                    if let Some(x) = x {
                        self.max_width = self.max_width.max(along);
                        self.page_offset_x = Some(x);
                    }
                }
                ui.ctx().request_discard("page scroll");
                // A frame to lay out the page after this one in.
                ui.ctx()
                    .request_repaint_after(std::time::Duration::from_millis(30));
            } else if moved_by_keyboard || pasted || reveal {
                ui.scroll_to_rect(around, None);
                // The content was sized before this frame's edits: a caret
                // past its end, or past the widest line seen, can be
                // scrolled to only in the next pass, which egui runs at once
                // (#1272).
                // Only when this pass's scroll, which stops at the
                // content's end, would leave the caret out of the text:
                // typing on at a long line's end stays one pass.
                let cover = if mini { bar + mini_w } else { 0.0 };
                let wider = wrap_cols.is_none()
                    && caret_rect.max.x + cover > rect.max.x + 0.5
                    && content_w.max(viewport.width()) > rect.width() + 0.5;
                if wider || caret_rect.max.y > rect.max.y + 0.5 {
                    if wider {
                        self.max_width = self.max_width.max(along);
                    }
                    self.reveal_requested = true;
                    ui.ctx().request_discard("caret past the content");
                }
            }
            if drawn_again && paged.is_none() {
                ui.ctx().request_discard("page without text");
            }
            // The suggestion list under the caret's row (#465).
            self.words_rect = None;
            let mut clicked_word = None;
            // The caret's row scrolled out of view (the scroll bar): the
            // list has nothing to stand under. Typing that takes the caret
            // past the edge keeps it: the view follows the caret.
            if !moved_by_keyboard && !reveal && !ui.clip_rect().intersects(caret_rect) {
                self.words = None;
            }
            if let Some(list) = &mut self.words {
                let x = crate::wordlist::word_x(ui, &list.prefix, &font, caret_rect, palette);
                let (clicked, r) = crate::wordlist::show(
                    ui,
                    id,
                    list,
                    &opts.words.name,
                    &font,
                    x,
                    caret_rect,
                    ui.clip_rect(),
                    palette,
                );
                self.words_rect = Some(r);
                if let Some(word) = clicked.and_then(|i| list.items.get(i).cloned())
                    && list.fits(editor)
                {
                    clicked_word = Some((list.prefix.clone(), word));
                }
            }
            if response.has_focus() {
                ui.output_mut(|o| {
                    o.ime = Some(egui::output::IMEOutput {
                        purpose: egui::IMEPurpose::Normal,
                        rect,
                        cursor_rect: caret_rect,
                        should_interrupt_composition: false,
                    });
                });
            }
            // Screen readers: expose the caret's line as text with the
            // caret/selection inside it. egui only builds this when an
            // accessibility client is active.
            if response.has_focus() {
                let sel = editor.selections().primary();
                let (line, col) = text3_core::selection::line_col(rope, sel.head);
                let line_start = rope.line_to_char(line);
                let line_end = line_content_end(rope, line);
                // Very long lines: expose a window around the caret.
                let (start, end) = if line_end - line_start > LONG_LINE {
                    let a = line_start + col.saturating_sub(LONG_LINE / 2);
                    (a, (a + LONG_LINE).min(line_end))
                } else {
                    (line_start, line_end)
                };
                let galley = if (start, end) == (line_start, line_end) {
                    layout(ui, line, editor)
                } else {
                    let text = rope.slice(start..end).to_string();
                    let mut long = long_lines.borrow_mut();
                    let col = long.column_of(
                        editor.document(),
                        Line::of(rope, line),
                        tab,
                        start - line_start,
                    );
                    lay_out(ui, line_job(text, start, syntax, &font, palette), col)
                };
                let col = sel.head.clamp(start, end) - start;
                let head = CCursor::new(col.min(end - start));
                let anchor = if (start..=end).contains(&sel.anchor) {
                    CCursor::new(sel.anchor - start)
                } else if sel.anchor < start {
                    CCursor::new(0)
                } else {
                    CCursor::new(end - start)
                };
                let range = egui::text_selection::CCursorRange::two(anchor, head);
                let origin = vec2(text_x, origin.y + rows.row_of(line, 0) as f32 * row_h);
                egui::text_selection::accesskit_text::update_accesskit_for_text_widget(
                    ui.ctx(),
                    id,
                    Some(range),
                    egui::emath::TSTransform::from_translation(origin),
                    &galley,
                );
                let text = galley.text().to_owned();
                let active = self
                    .words
                    .as_ref()
                    .map(|l| crate::wordlist::row_id(id, l.selected).accesskit_id());
                ui.ctx().accesskit_node_builder(id, |node| {
                    node.set_value(text);
                    if let Some(row) = active {
                        node.set_active_descendant(row);
                    }
                });
                // The list's announcement: set when it opens, kept while
                // typing narrows it (not read on every keystroke). There
                // once word completion has indexes, so the live region is
                // in place before the first list opens.
                if !opts.words.indexes.is_empty() {
                    let status = id.with("word-count");
                    ui.interact(
                        Rect::from_min_size(rect.min, vec2(1.0, 1.0)),
                        status,
                        Sense::hover(),
                    );
                    let said = self.words_announce.clone();
                    ui.ctx().accesskit_node_builder(status, |node| {
                        node.set_role(egui::accesskit::Role::Status);
                        node.set_label(said);
                        node.set_live(egui::accesskit::Live::Polite);
                    });
                }
            }
            // The Vim mode, read out politely when it changes (#959).
            if let (Some(v), Some(l)) = (self.vim.as_deref(), opts.vim.as_ref()) {
                let status = id.with("vim-mode");
                ui.interact(
                    Rect::from_min_size(rect.min, vec2(1.0, 1.0)),
                    status,
                    Sense::hover(),
                );
                let said = l.of(v.vim.mode()).to_owned();
                ui.ctx().accesskit_node_builder(status, |node| {
                    node.set_role(egui::accesskit::Role::Status);
                    node.set_label(said);
                    node.set_live(egui::accesskit::Live::Polite);
                });
            }
            // A clicked suggestion: accepted, and the editor keeps focus.
            if let Some((prefix, word)) = clicked_word {
                self.words = None;
                self.words_announce.clear();
                changed |= editor.complete_word(&prefix, &word);
                response.request_focus();
                ui.ctx().request_repaint();
            }
        });
        ui.spacing_mut().scroll.kinetic.rubber_band = rubber_band;
        // Where the next frame starts (after wheel scrolling and jumps to
        // the caret this frame asked for), unless a page move sets it.
        if let Some(s) = &mut self.shown {
            s.top = out.state.clamped_offset().y;
        }
        self.drawn = Some(Drawn {
            surface: Surface::new(ui, out.inner_rect),
            offset: out.state.clamped_offset(),
            row_h,
            char_w,
            gutter_w,
        });
        changed
    }

    /// Open, narrow or close the suggestion list after the frame's events
    /// (#465 G1 findings 3-7). Returns whether the text changed (Complete
    /// Word with a single word inserts it at once).
    fn update_words(&mut self, editor: &mut Editor, opts: &ViewOptions, f: WordsFrame) -> bool {
        use text3_app::completion::{AUTO_MIN_CHARS, completes};
        use text3_core::words;
        let src = &opts.words;
        let head = editor.selections().primary().head;
        let rev = editor.document().revision();
        let mut changed = false;
        if f.close || !self.preedit.is_empty() {
            self.words = None;
        }
        // Changed some other way than typing (a menu command, Find): the
        // list no longer fits.
        if f.typed.is_none()
            && self
                .words
                .as_ref()
                .is_some_and(|l| l.revision != rev || l.head != head)
        {
            self.words = None;
        }
        // Nothing to do (no list, no typing in a tab where one opens, no
        // Complete Word): the word before the caret is not even looked at.
        let may_open = f.typed == Some(Typed::Word) && src.auto && !src.indexes.is_empty();
        if self.words.is_none() && !may_open && !self.words_demand && !self.words_dismissed {
            self.words_announce.clear();
            return false;
        }
        // Esc's word is forgotten once the caret leaves it: a caret move,
        // a click, a non-word character, or no word before the caret.
        let typed_word = crate::wordlist::typed_word(editor);
        if f.close || typed_word.is_none() {
            self.words_dismissed = false;
        }
        match (f.typed, &mut self.words) {
            (Some(Typed::Word | Typed::Back), Some(list)) => {
                let min = if list.on_demand { 1 } else { AUTO_MIN_CHARS };
                // The same word, longer or shorter (its start moves when
                // other carets type before it).
                let next = typed_word
                    .filter(|(_, prefix)| {
                        (prefix.starts_with(&list.prefix) || list.prefix.starts_with(prefix))
                            && prefix.chars().count() >= min
                    })
                    .map(|(start, prefix)| {
                        // A longer word on demand: prefix matches looked
                        // up again, fuzzy ones narrowed from the list (no
                        // new scan of every word per keystroke).
                        let narrow = list.on_demand
                            && f.typed == Some(Typed::Word)
                            && prefix.starts_with(&list.prefix);
                        let items = if narrow {
                            let mut items = src.lookup(&prefix, false);
                            let n = prefix.chars().count();
                            let more: Vec<String> = list
                                .items
                                .iter()
                                .filter(|w| {
                                    w.chars().count() > n
                                        && !items.contains(w)
                                        && text3_app::fuzzy::matches(&prefix, w)
                                })
                                .cloned()
                                .collect();
                            items.extend(more);
                            items.truncate(text3_app::completion::MAX_ITEMS);
                            items
                        } else {
                            src.lookup(&prefix, list.on_demand)
                        };
                        (start, prefix, items)
                    })
                    .filter(|(_, _, items)| !items.is_empty());
                match next {
                    Some((start, prefix, items)) => {
                        list.start = start;
                        list.refilter(items, prefix);
                    }
                    None => self.words = None,
                }
            }
            (Some(Typed::Word), None)
                if !f.accepted
                    && may_open
                    && !f.column_active
                    && self.preedit.is_empty()
                    && editor
                        .selections()
                        .iter()
                        .all(|s| !words::continues_at(editor.document().rope(), s.head)) =>
            {
                if let Some((start, prefix)) = typed_word
                    && prefix.chars().count() >= AUTO_MIN_CHARS
                    && !self.words_dismissed
                {
                    let items = src.lookup(&prefix, false);
                    if !items.is_empty() {
                        self.words_opened = Some(items.len());
                        self.words = Some(WordList::new(items, start, prefix, false));
                    }
                }
            }
            _ => {}
        }
        if std::mem::take(&mut self.words_demand) {
            let found = crate::wordlist::typed_word(editor)
                .filter(|(_, prefix)| completes(prefix) && self.preedit.is_empty());
            let items = found
                .as_ref()
                .map(|(_, prefix)| src.lookup(prefix, true))
                .unwrap_or_default();
            self.words = None;
            match found {
                Some((_, prefix)) if items.len() == 1 => {
                    changed |= editor.complete_word(&prefix, &items[0]);
                }
                Some((start, prefix)) if items.len() > 1 => {
                    self.words_opened = Some(items.len());
                    self.words = Some(WordList::new(items, start, prefix, true));
                }
                _ => self.words_none = true,
            }
        }
        match &mut self.words {
            Some(list) => {
                list.revision = editor.document().revision();
                list.head = editor.selections().primary().head;
            }
            None => self.words_announce.clear(),
        }
        changed
    }

    /// Whether the pointer is over the suggestion list.
    fn pointer_on_words(&self, ui: &Ui) -> bool {
        let at = ui.input(|i| i.pointer.hover_pos());
        self.words_rect.zip(at).is_some_and(|(r, p)| r.contains(p))
    }

    fn handle_column_event(&mut self, editor: &mut Editor, event: &Event, tab: usize) -> bool {
        if let Some(key) = column_key(event) {
            if !matches!(event, Event::Key { pressed: true, .. }) || !self.preedit.is_empty() {
                return false;
            }
            let rope = editor.document().rope();
            let mode = self.column_mode.get_or_insert_with(|| {
                let anchor = text3_core::selection::logical_position(
                    rope,
                    editor.selections().primary().head,
                    tab,
                );
                ColumnMode {
                    anchor,
                    head: anchor,
                }
            });
            match key {
                Key::ArrowUp => mode.head.0 = mode.head.0.saturating_sub(1),
                Key::ArrowDown => mode.head.0 = (mode.head.0 + 1).min(rope.len_lines() - 1),
                Key::ArrowLeft => mode.head.1 = mode.head.1.saturating_sub(1),
                Key::ArrowRight => mode.head.1 = mode.head.1.saturating_add(1),
                _ => unreachable!(),
            }
            let pairs =
                text3_core::selection::rectangular_selections(rope, mode.anchor, mode.head, tab);
            editor.execute(Command::SetSelections(pairs));
            return true;
        }
        if matches!(
            event,
            Event::Key { pressed: true, .. }
                | Event::Text(_)
                | Event::Paste(_)
                | Event::Copy
                | Event::Cut
                | Event::Ime(_)
                | Event::PointerButton { pressed: true, .. }
        ) {
            self.column_mode = None;
        }
        false
    }

    /// An input method is composing text that is not in the document yet.
    pub fn composing(&self) -> bool {
        !self.preedit.is_empty()
    }

    /// Whether Home goes to the line's text first (#1195). In Vim's Normal
    /// and Visual modes it is `0`, the line's start.
    fn home_to_text(&self) -> bool {
        self.vim
            .as_deref()
            .is_none_or(|l| l.vim.mode() == text3_core::vim::Mode::Insert)
    }

    /// Handle one input event. Returns `Some(scroll)` if it changed state,
    /// where `scroll` asks to bring the caret into view.
    fn handle_event(
        &mut self,
        ui: &Ui,
        editor: &mut Editor,
        event: &Event,
        indent: &str,
    ) -> Option<bool> {
        let cmd = match event {
            Event::Text(t) if !t.is_empty() => Command::Insert(t.clone()),
            Event::Paste(t) if !t.is_empty() => {
                if is_line_paste(ui.ctx(), t) {
                    Command::PasteLines(t.clone())
                } else {
                    Command::Insert(t.clone())
                }
            }
            Event::Ime(ImeEvent::Preedit { text: t, .. }) => {
                self.preedit = t.clone();
                return Some(false);
            }
            Event::Ime(ImeEvent::Commit(t)) => {
                self.preedit.clear();
                if t.is_empty() {
                    return Some(false);
                }
                Command::Insert(t.clone())
            }
            Event::Ime(ImeEvent::DeleteSurrounding {
                before_chars,
                after_chars,
            }) => {
                let head = editor.selections().primary().head;
                let len = editor.document().len_chars();
                editor.execute(Command::PlaceCaret {
                    at: head.saturating_sub(*before_chars),
                    extend: false,
                });
                editor.execute(Command::PlaceCaret {
                    at: (head + after_chars).min(len),
                    extend: true,
                });
                Command::Insert(String::new())
            }
            Event::Copy => {
                if let Some(t) = editor.copy() {
                    mark_line_copy(ui.ctx(), editor.copy_is_linewise().then_some(&t));
                    ui.ctx().copy_text(t);
                }
                return None;
            }
            Event::Cut => {
                let linewise = editor.copy_is_linewise();
                let t = editor.execute(Command::Cut)?;
                mark_line_copy(ui.ctx(), linewise.then_some(&t));
                ui.ctx().copy_text(t);
                return Some(true);
            }
            Event::Key {
                key,
                pressed: true,
                modifiers: m,
                ..
            } => {
                // While composing, the IME owns navigation keys.
                if !self.preedit.is_empty() {
                    return None;
                }
                let extend = m.shift;
                // Word navigation: Option on macOS, Ctrl elsewhere.
                let word = if cfg!(target_os = "macos") {
                    m.alt
                } else {
                    m.ctrl
                };
                match key {
                    Key::Enter if !m.command => Command::NewLine,
                    Key::Escape if editor.selections().len() > 1 => Command::SingleSelection,
                    // Tab with a selection over several lines indents them;
                    // Shift+Tab outdents the caret's or the selected lines.
                    Key::Tab if !m.command && !m.shift && spans_lines(editor) => {
                        Command::IndentLines(indent.to_owned())
                    }
                    Key::Tab if !m.command && m.shift => {
                        let width = if indent == "\t" {
                            4
                        } else {
                            indent.len().max(1)
                        };
                        Command::OutdentLines(width)
                    }
                    Key::Tab if !m.command && !m.shift => Command::Insert(indent.to_owned()),
                    Key::ArrowUp if m.alt && m.shift => Command::DuplicateLine,
                    Key::ArrowDown if m.alt && m.shift => Command::DuplicateLine,
                    Key::ArrowUp if m.alt && !m.command => Command::MoveLineUp,
                    Key::ArrowDown if m.alt && !m.command => Command::MoveLineDown,
                    Key::K if m.command && m.shift => Command::DeleteLine,
                    Key::Backspace if word => Command::DeleteWordBackward,
                    Key::Delete if word => Command::DeleteWordForward,
                    Key::ArrowLeft if word => Command::WordLeft { extend },
                    Key::ArrowRight if word => Command::WordRight { extend },
                    Key::Backspace => Command::Backspace,
                    Key::Delete => Command::Delete,
                    Key::ArrowLeft if m.mac_cmd && self.home_to_text() => {
                        Command::LineHome { extend }
                    }
                    Key::ArrowLeft if m.mac_cmd => Command::LineStart { extend },
                    Key::ArrowRight if m.mac_cmd => Command::LineEnd { extend },
                    Key::ArrowLeft => Command::Left { extend },
                    Key::ArrowRight => Command::Right { extend },
                    // Document start/end (#215): Cmd+Up/Down on macOS,
                    // Ctrl+Home/End elsewhere (Cmd+Home/End on macOS too).
                    Key::ArrowUp if m.mac_cmd && !m.alt => Command::DocumentStart { extend },
                    Key::ArrowDown if m.mac_cmd && !m.alt => Command::DocumentEnd { extend },
                    Key::Home if document_edge_mods(m) => Command::DocumentStart { extend },
                    Key::End if document_edge_mods(m) => Command::DocumentEnd { extend },
                    Key::ArrowUp => Command::Up { extend },
                    Key::ArrowDown => Command::Down { extend },
                    Key::Home if self.home_to_text() => Command::LineHome { extend },
                    Key::Home => Command::LineStart { extend },
                    Key::End => Command::LineEnd { extend },
                    Key::A if m.command => Command::SelectAll,
                    Key::Z if m.command && m.shift => Command::Redo,
                    Key::Z if m.command => Command::Undo,
                    Key::Y if m.command && !m.mac_cmd => Command::Redo,
                    _ => return None,
                }
            }
            _ => return None,
        };
        editor.execute(cmd);
        Some(true)
    }
}

/// What the frame's events did for the suggestion list.
struct WordsFrame {
    typed: Option<Typed>,
    close: bool,
    /// A word was accepted this frame (the list does not open again).
    accepted: bool,
    /// Column mode was on as the frame began.
    column_active: bool,
}

/// What an event does to the word being typed: word characters may open
/// or narrow the list, Backspace and Delete narrow an open one, and other
/// edits, caret moves and shortcuts close it.
fn words_effect(event: &Event) -> Option<Typed> {
    match event {
        Event::Text(t) if !t.is_empty() => {
            Some(if t.chars().all(text3_core::words::is_word_char) {
                Typed::Word
            } else {
                Typed::Other
            })
        }
        Event::Key {
            key: Key::Backspace | Key::Delete,
            pressed: true,
            modifiers: m,
            ..
        } if !m.command && !m.mac_cmd => Some(Typed::Back),
        Event::Key {
            key,
            pressed: true,
            modifiers: m,
            ..
        } => {
            // Ctrl+Alt is AltGr on Windows and Linux: it types characters.
            let alt_gr = m.ctrl && m.alt && !cfg!(target_os = "macos");
            let shortcut = (m.command || m.ctrl || m.mac_cmd) && !alt_gr;
            let moves = matches!(
                key,
                Key::ArrowLeft
                    | Key::ArrowRight
                    | Key::ArrowUp
                    | Key::ArrowDown
                    | Key::Home
                    | Key::End
                    | Key::PageUp
                    | Key::PageDown
                    | Key::Enter
                    | Key::Tab
                    | Key::Escape
            );
            (shortcut || moves).then_some(Typed::Other)
        }
        Event::Paste(_) | Event::Cut => Some(Typed::Other),
        Event::Ime(ImeEvent::Preedit { text, .. }) if !text.is_empty() => Some(Typed::Other),
        // A committed composition never opens the list by itself.
        Event::Ime(ImeEvent::Commit(_)) => Some(Typed::Other),
        _ => None,
    }
}

/// Build a layout job for one line's text (starting at document char
/// `start`), colouring the parts covered by syntax spans.
/// Whether any selection covers more than one line.
fn spans_lines(editor: &Editor) -> bool {
    let rope = editor.document().rope();
    editor
        .selections()
        .iter()
        .any(|s| rope.char_to_line(s.range().start) != rope.char_to_line(s.range().end))
}

/// The lines of the display rows `shown`, without those folded away.
fn row_lines(rows: &Rows, shown: std::ops::Range<usize>) -> Vec<usize> {
    let mut lines: Vec<usize> = shown.map(|r| rows.at(r).line).collect();
    lines.dedup();
    lines
}

/// The other places in `lines` of the word at `word`, whole words with the
/// same letters. Lines longer than [`LONG_LINE`] are left out.
fn same_words(
    rope: &ropey::Rope,
    word: std::ops::Range<usize>,
    lines: Vec<usize>,
) -> Vec<std::ops::Range<usize>> {
    let letters: String = rope.slice(word.clone()).into();
    let mut found = Vec::new();
    for line in lines {
        let text = rope.line(line);
        if text.len_chars() > LONG_LINE {
            continue;
        }
        let text: String = text.into();
        let (mut at, mut byte) = (rope.line_to_char(line), 0);
        for (b, _) in text.match_indices(&letters) {
            at += text[byte..b].chars().count();
            byte = b;
            let place = at..at + word.len();
            if place != word && text3_core::selection::stands_alone(rope, place.clone()) {
                found.push(place);
            }
        }
    }
    found
}

fn line_job(
    text: String,
    start: usize,
    syntax: &[CharSpan],
    font: &FontId,
    palette: &theme::Palette,
) -> egui::text::LayoutJob {
    use egui::text::{LayoutJob, TextFormat};
    let plain = TextFormat::simple(font.clone(), palette.text);
    let end = start + text.chars().count();
    let first = syntax.partition_point(|s| s.end() <= start);
    let spans = syntax[first..].iter().take_while(|s| s.start() < end);
    // Spans ascend, so walk char → byte offsets incrementally.
    let (mut chr, mut byte) = (0usize, 0usize);
    let advance = |chr: &mut usize, byte: &mut usize, to: usize| -> usize {
        while *chr < to {
            match text[*byte..].chars().next() {
                Some(c) => *byte += c.len_utf8(),
                None => break,
            }
            *chr += 1;
        }
        *byte
    };
    let mut job = LayoutJob::default();
    let mut cursor = 0usize; // byte offset in `text` already appended
    for s in spans {
        let from = s.start().max(start) - start;
        let to = s.end().min(end) - start;
        if from < chr {
            continue; // overlapping span; keep the first
        }
        let a = advance(&mut chr, &mut byte, from);
        let b = advance(&mut chr, &mut byte, to);
        if a >= b {
            continue;
        }
        if a > cursor {
            job.append(&text[cursor..a], 0.0, plain.clone());
        }
        let color = theme::syntax(palette, s.style);
        let bits = theme::syntax_font(palette, s.style);
        let fmt = if bits == 0 {
            TextFormat::simple(font.clone(), color)
        } else {
            theme::token_format(font, color, bits)
        };
        job.append(&text[a..b], 0.0, fmt);
        cursor = b;
    }
    if cursor < text.len() || job.sections.is_empty() {
        job.append(&text[cursor..], 0.0, plain);
    }
    job
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clipped_tab_line_exposes_its_full_horizontal_extent() {
        let mut p = Probe::new(&"\t".repeat(LONG_LINE + 1), false, SCREEN);
        p.opts.tab_width = 8;
        p.frame(Vec::new());
        let cell = p
            .ctx
            .fonts_mut(|f| f.glyph_width(&FontId::monospace(16.0), '0'));
        assert!(p.view.max_width >= (LONG_LINE + 1) as f32 * 8.0 * cell);
    }

    /// The caret at the end of a very long line with tabs is scrolled to
    /// where it is drawn, not to its count of characters.
    #[test]
    fn a_caret_far_along_a_line_with_tabs_comes_into_view() {
        for count in [LONG_LINE, 20 * LONG_LINE] {
            let mut p = Probe::new(&"ab\t".repeat(count), false, SCREEN);
            p.opts.tab_width = 8;
            p.frame(Vec::new());
            p.key(Key::End, egui::Modifiers::NONE);
            let (x, right) = (p.caret_x(), p.size.x);
            assert!(x > 0.0 && x < right, "{count}: the caret at {x} of {right}");
            // Back, and there again.
            p.key(Key::Home, egui::Modifiers::NONE);
            assert!(p.caret_x() < right / 2.0);
            p.key(Key::End, egui::Modifiers::NONE);
            assert!((p.caret_x() - x).abs() < 1.0);
        }
    }

    #[test]
    fn editor_view_caret_reaches_configured_tab_stops_with_wrap_on_or_off() {
        for wrap in [false, true] {
            for (tab, stop) in [(1, 3), (2, 4), (3, 3), (4, 4), (8, 8)] {
                let mut p = Probe::new("ab\tc\tz\n", wrap, SCREEN);
                p.opts.tab_width = tab;
                p.place(0, 2);
                let before = p.caret_x();
                p.place(0, 3);
                let after = p.caret_x();
                let cell = p
                    .ctx
                    .fonts_mut(|f| f.glyph_width(&FontId::monospace(16.0), '0'));
                let expected = (stop - 2) as f32 * cell;
                assert!(
                    ((after - before) - expected).abs() < 0.8,
                    "wrap {wrap}, tab {tab}: {} vs {expected}",
                    after - before
                );
            }
        }
    }

    /// The bookmark dot touches neither the change bar nor the line
    /// number (#899), also in the narrowest font at the smallest size
    /// (4 pt columns).
    #[test]
    fn bookmark_dot_is_clear_of_the_change_bar_and_the_number() {
        for wide in [false, true] {
            for char_w in [4.0, 4.8, 5.4, 7.2, 12.0, 30.0] {
                let numbers = number_margin(char_w, wide);
                let (x, r) = bookmark_dot(numbers - 0.6 * char_w, numbers, wide);
                let bar = change_bar_width(wide);
                assert!(x - r >= bar + 0.5, "{char_w} {wide}: bar");
                assert!(x + r <= numbers - 0.49, "{char_w} {wide}: number");
            }
            assert_eq!(bookmark_dot(36.0, 40.0, wide), (36.0, 2.5));
        }
    }

    /// Font styles reach the layout job (#936): none set gives the plain
    /// format (same galley cache key as before), italic and underline
    /// differ, bold alone draws as regular.
    #[test]
    fn line_job_applies_token_font_styles() {
        use crate::theme::{SyntaxStyles, font};
        use text3_language::Style;
        let font_id = FontId::monospace(14.0);
        let spans = [CharSpan {
            range: 0..2,
            style: Style::Keyword,
        }];
        let base = theme::DARK;
        let plain = line_job("fn x".into(), 0, &spans, &font_id, &base);
        let want = egui::text::TextFormat::simple(font_id.clone(), base.syntax.keyword);
        assert_eq!(plain.sections[0].format, want);
        let mut p = base;
        p.ui.styles = SyntaxStyles {
            keyword: font::ITALIC | font::UNDERLINE,
            ..SyntaxStyles::NONE
        };
        let job = line_job("fn x".into(), 0, &spans, &font_id, &p);
        let f = &job.sections[0].format;
        assert!(f.italics);
        assert_eq!(f.underline.color, base.syntax.keyword);
        assert!(!job.sections[1].format.italics, "plain text stays plain");
        p.ui.styles.keyword = font::BOLD;
        let job = line_job("fn x".into(), 0, &spans, &font_id, &p);
        let f = &job.sections[0].format;
        // The same face as regular text: bold is a second pass (#978).
        assert_eq!(f.font_id, want.font_id);
        assert_eq!(f.color.to_array()[..3], want.color.to_array()[..3]);
        assert!(theme::is_bold(f.color));
        assert!(!theme::is_bold(job.sections[1].format.color));
    }

    /// Bold never moves a column (#978): a bold theme's row has the plain
    /// theme's glyph positions and advances, also after a tab, wide
    /// characters, ligature candidates and a line break, and emboldening
    /// moves no glyph either. Each copy sits right after its original,
    /// stays inside the cell and keeps a selection's vertex ranges whole.
    #[test]
    fn bold_tokens_keep_every_advance() {
        use crate::theme::{SyntaxStyles, emboldened, font};
        use text3_language::Style;
        let text = "fn\tnäin 漢字 = \"a mw b\"\n// ffi ->";
        let spans = [
            CharSpan {
                range: 0..2,
                style: Style::Keyword,
            },
            CharSpan {
                range: 13..21,
                style: Style::String,
            },
        ];
        let base = theme::DARK;
        let mut p = base;
        p.ui.styles = SyntaxStyles {
            keyword: font::BOLD,
            string: font::BOLD | font::ITALIC | font::UNDERLINE,
            ..SyntaxStyles::NONE
        };
        // Sizes in physical pixels with the step each gets.
        for (size, ppp, step) in [
            (14.0, 1.0, 1.0),
            (12.0, 2.0, 1.0),
            (13.5, 2.0, 1.5),
            (14.0, 2.0, 1.5),
            (15.0, 2.0, 1.5),
            (16.0, 2.0, 2.0),
        ] {
            let font_id = FontId::monospace(size);
            let plain = line_job(text.into(), 0, &spans, &font_id, &base);
            let bold = line_job(text.into(), 0, &spans, &font_id, &p);
            let ctx = egui::Context::default();
            ctx.set_pixels_per_point(ppp);
            let mut seen = Vec::new();
            let mut out = ctx.run_ui(Default::default(), |ui| {
                seen = [plain.clone(), bold.clone()]
                    .map(|job| ui.fonts_mut(|f| f.layout_job(job)))
                    .into();
                let same = emboldened(ui.ctx(), seen[0].clone());
                assert!(Arc::ptr_eq(&same, &seen[0]), "no bold, no work");
                seen.push(emboldened(ui.ctx(), seen[1].clone()));
            });
            out.textures_delta.clear();
            let layout = |g: &egui::Galley| -> Vec<_> {
                g.rows
                    .iter()
                    .flat_map(|r| &r.row.glyphs)
                    .map(|c| (c.chr, c.pos, c.advance_width))
                    .collect()
            };
            assert_eq!(layout(&seen[1]), layout(&seen[0]));
            assert_eq!(layout(&seen[2]), layout(&seen[0]));
            assert_eq!(seen[2].size(), seen[0].size());
            let mut copies = 0;
            for (row, over) in seen[1].rows.iter().zip(&seen[2].rows) {
                let (old, new) = (&row.row.visuals, &over.row.visuals);
                for (a, b) in row.row.glyphs.iter().zip(&over.row.glyphs) {
                    if a.uv_rect.is_nothing() {
                        continue;
                    }
                    let (i, j) = (a.first_vertex as usize, b.first_vertex as usize);
                    let quad = &old.mesh.vertices[i..i + 4];
                    assert_eq!(&new.mesh.vertices[j..j + 4], quad);
                    if !theme::is_bold(quad[0].color) {
                        continue;
                    }
                    copies += 1;
                    let copy = &new.mesh.vertices[j + 4..j + 8];
                    assert_eq!((copy[0].pos.x - quad[0].pos.x) * ppp, step, "{size}");
                    let cell = a.pos.x + a.advance_width - 1.0 / ppp;
                    for k in [1, 3] {
                        let right = copy[k].pos.x;
                        // Never past the cell unless the original is, and
                        // then never at all.
                        assert!(right <= cell.max(copy[k - 1].pos.x) + 0.01, "{}", a.chr);
                        assert!(right <= quad[k].pos.x + step / ppp + 0.01);
                    }
                }
                let added = new.mesh.vertices.len() - old.mesh.vertices.len();
                assert_eq!(
                    new.mesh.indices.len() - old.mesh.indices.len(),
                    added / 4 * 6
                );
                assert_eq!(
                    new.glyph_vertex_range.len() - old.glyph_vertex_range.len(),
                    added
                );
                assert!(new.mesh.is_valid());
            }
            // f n " a m w b "
            assert_eq!(copies, 8);
            assert_eq!(
                seen[2].num_vertices,
                seen[1].num_vertices + 4 * copies,
                "{size}"
            );
        }
    }

    /// The characters of `galley` that are drawn twice.
    fn bolded(ctx: &egui::Context, galley: &Arc<Galley>) -> String {
        let over = theme::emboldened(ctx, galley.clone());
        let mut out = String::new();
        for (row, over) in galley.rows.iter().zip(&over.rows) {
            for (i, c) in over.row.glyphs.iter().enumerate() {
                let end = over
                    .row
                    .glyphs
                    .get(i + 1)
                    .map_or(over.row.visuals.glyph_vertex_range.end as u32, |n| {
                        n.first_vertex
                    });
                if end - c.first_vertex == 8 {
                    out.push(row.row.glyphs[i].chr);
                }
            }
        }
        out
    }

    /// Bold falls on the bold token's glyphs whatever comes before it:
    /// egui makes extra glyphs for right-to-left runs (#1093 review), in
    /// one row and across the lines of a preview code block.
    #[test]
    fn bold_stays_on_its_token_after_any_script() {
        use crate::theme::{SyntaxStyles, font};
        use text3_language::Style;
        let mut p = theme::DARK;
        p.ui.styles = SyntaxStyles {
            keyword: font::BOLD,
            ..SyntaxStyles::NONE
        };
        // Only the tokens use these letters.
        let token = "retun";
        for before in [
            "\"שלום עולם\" + ",
            "\"مرحبا\" + ",
            "e\u{301}a\u{301} ",
            "👨\u{200d}👩 🇫🇮 ",
            "漢字 かな ",
            "a\t",
        ] {
            for code in [
                format!("{before}{token} x"),
                format!("{before}{token} x;\n{before}y {token}\n{token}"),
            ] {
                let spans: Vec<CharSpan> = code
                    .match_indices(token)
                    .map(|(b, _)| {
                        let at = code[..b].chars().count();
                        CharSpan {
                            range: at as u32..(at + token.len()) as u32,
                            style: Style::Keyword,
                        }
                    })
                    .collect();
                let job = line_job(code.clone(), 0, &spans, &FontId::monospace(14.0), &p);
                let ctx = egui::Context::default();
                let mut got = String::new();
                let mut out = ctx.run_ui(Default::default(), |ui| {
                    let galley = ui.fonts_mut(|f| f.layout_job(job.clone()));
                    got = bolded(ui.ctx(), &galley);
                });
                out.textures_delta.clear();
                assert_eq!(got, token.repeat(spans.len()), "{code:?}");
            }
        }
    }

    /// Minimap blocks: runs of non-blank characters per display row, tabs
    /// to the next stop, folded lines skipped.
    #[test]
    fn minimap_blocks_follow_tabs_and_folds() {
        let rope = ropey::Rope::from_str("\tab cd\nhidden\nx\n");
        let folds = text3_core::folding::FoldMap::new(std::iter::once(1..2).collect());
        let rows = Rows::Folds(folds, rope.len_lines());
        let p = &crate::theme::LIGHT;
        let b = minimap_blocks(&rope, &rows, 0, 10, 4, &[], p, p.text);
        let cols: Vec<(usize, u16, u16)> = b.iter().map(|x| (x.0, x.1, x.2)).collect();
        assert_eq!(cols, [(0, 4, 2), (0, 7, 2), (1, 0, 1)]);
        // A long line stops at 80 columns.
        let long = ropey::Rope::from_str(&"a".repeat(200));
        let rows = Rows::Folds(Default::default(), 1);
        let b = minimap_blocks(&long, &rows, 0, 1, 4, &[], p, p.text);
        assert_eq!(b, [(0, 0, 80, p.text)]);
    }

    /// Dragging the minimap with the pointer held still keeps the view
    /// still, although the strip's window moves with the view (#402), and
    /// the drawn view box stays centred on the pointer.
    #[test]
    fn minimap_drag_is_stable_while_the_strip_scrolls() {
        let (total, shown, on_screen) = (5000, 200, 25.0);
        for y in [0.0, 40.0, 150.0, 300.0, 599.0] {
            let mut top = 0.0;
            let mut seen = Vec::new();
            for _ in 0..6 {
                // The strip's window follows the view's latest top.
                let first = minimap_first(top, total, shown, on_screen) as f32;
                top = minimap_drag_top(y, total, shown, on_screen);
                seen.push((top, first));
            }
            assert!(
                seen.windows(2).skip(1).all(|w| w[0] == w[1]),
                "pointer at {y}: view moved between frames {seen:?}"
            );
            let first = minimap_first(top, total, shown, on_screen) as f32;
            let centre = (top - first + on_screen / 2.0) * MINI_PITCH;
            let max_centre = (shown as f32 - on_screen / 2.0) * MINI_PITCH;
            let want = y.clamp(on_screen / 2.0 * MINI_PITCH, max_centre);
            assert!(
                (centre - want).abs() <= MINI_PITCH,
                "pointer at {y}: box centre {centre}, want {want}"
            );
        }
        // Fixed point: pointing at the centre of the drawn box keeps the
        // view where it is, for short and long documents, the end too.
        for (total, shown) in [(5004, 200), (104, 200)] {
            let max_top = total as f32 - on_screen;
            for top in [0.0, 13.0, 97.0, 2500.0, max_top - 1.0, max_top] {
                let top = top.min(max_top);
                let first = minimap_first(top, total, shown, on_screen) as f32;
                let centre = (top - first + on_screen / 2.0) * MINI_PITCH;
                let again = minimap_drag_top(centre, total, shown, on_screen);
                assert!(
                    (again - top).abs() <= 0.5 * max_top / (shown as f32 - on_screen),
                    "{total} rows: top {top} maps to {again}"
                );
            }
        }
        // The view follows the pointer monotonically.
        let tops: Vec<f32> = (0..=600)
            .map(|y| minimap_drag_top(y as f32, total, shown, on_screen))
            .collect();
        assert!(tops.windows(2).all(|w| w[0] <= w[1]));
        // Short documents: the strip does not scroll; row under pointer.
        assert_eq!(minimap_drag_top(30.0, 50, 200, 10.0), 5.0);
    }

    /// Pressing and holding the pointer still in the minimap keeps the
    /// view still, in short and long documents and at fractional display
    /// scales (#402); a plain click scrolls.
    #[test]
    fn minimap_hold_still_keeps_the_view_still() {
        for lines in [100, 3000] {
            for ppp in [1.0, 1.25, 1.5] {
                let mut p = Probe::new(&numbered_lines(lines), false, SCREEN);
                p.ctx.set_pixels_per_point(ppp);
                p.opts.minimap = true;
                p.settle();
                let at = pos2(SCREEN.x - 50.0, 233.0);
                let press = |pressed| Event::PointerButton {
                    pos: at,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                };
                p.frame(vec![Event::PointerMoved(at)]);
                p.frame(vec![press(true)]);
                // Held past the click time, the press turns into a drag.
                let mut tops = Vec::new();
                for _ in 0..30 {
                    p.frame(vec![Event::PointerMoved(at)]);
                    tops.push(p.view.scroll_top);
                }
                let last = &tops[tops.len() - 8..];
                assert!(last[0] > 0.0, "{lines} lines at {ppp}: the drag scrolled");
                assert!(
                    last.iter().all(|&t| t == last[0]),
                    "{lines} lines at {ppp}: view moved while held still {last:?}"
                );
                p.frame(vec![press(false)]);
                p.settle();
                // A plain click scrolls away from the top.
                let mut q = Probe::new(&numbered_lines(lines), false, SCREEN);
                q.ctx.set_pixels_per_point(ppp);
                q.opts.minimap = true;
                q.settle();
                q.frame(vec![Event::PointerMoved(at)]);
                q.frame(vec![press(true)]);
                q.frame(vec![press(false)]);
                q.settle();
                assert!(q.view.scroll_top > 0.0, "{lines} lines at {ppp}: click");
            }
        }
    }

    /// The minimap adds no visible accessibility node, and clicking it
    /// scrolls without moving the caret.
    #[test]
    fn minimap_is_silent_and_keeps_the_caret() {
        let text: String = (0..300).map(|n| format!("line {n}\n")).collect();
        let visible = |p: &mut Probe| {
            let out = p.frame(Vec::new());
            out.platform_output
                .accesskit_update
                .map(|u| u.nodes.iter().filter(|(_, n)| !n.is_hidden()).count())
                .unwrap_or(0)
        };
        let mut off = Probe::new(&text, true, vec2(800.0, 400.0));
        let without = visible(&mut off);
        let mut on = Probe::new(&text, true, vec2(800.0, 400.0));
        on.opts.minimap = true;
        on.frame(Vec::new());
        assert_eq!(visible(&mut on), without, "no visible minimap node");
        // Click near the bottom of the strip (right edge, left of the bar).
        let at = pos2(800.0 - 20.0 - 30.0, 380.0);
        let press = |pressed| Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        on.frame(vec![Event::PointerMoved(at)]);
        on.frame(vec![press(true)]);
        on.frame(vec![press(false)]);
        on.settle();
        assert_eq!(on.editor.selections().primary().head, 0, "the caret stays");
    }

    fn column_event(key: Key) -> Event {
        Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::CTRL | egui::Modifiers::ALT | egui::Modifiers::SHIFT,
        }
    }

    #[test]
    fn column_extension_then_typing_in_one_frame_keeps_every_row() {
        for wrap in [false, true] {
            let ctx = egui::Context::default();
            let mut editor = Editor::new();
            editor.execute(Command::Insert("abcd\nx\nwxyz".into()));
            editor.execute(Command::PlaceCaret {
                at: 2,
                extend: false,
            });
            let mut view = EditorView::default();
            let opts = ViewOptions {
                font_size: 16.0,
                indent: "    ".into(),
                tab_width: 4,
                wrap,
                menu: ContextLabels::default(),
                marks: Vec::new(),
                changes: None,
                gutter: true,
                current_match: None,
                spelling: Vec::new(),
                spell_menu: None,
                minimap: false,
                invisibles: false,
                guide: None,
                indent_guides: None,
                swatches: None,
                mark_word: false,
                words: Default::default(),
                pairs: None,
                vim: None,
            };
            let mut text_key = column_event(Key::Q);
            if let Event::Key { modifiers, .. } = &mut text_key {
                *modifiers = egui::Modifiers::NONE;
            }
            for events in [
                vec![column_event(Key::ArrowDown), column_event(Key::ArrowDown)],
                vec![
                    column_event(Key::ArrowRight),
                    text_key,
                    Event::Text("Q".into()),
                ],
            ] {
                view.request_focus();
                let mut output = ctx.run_ui(
                    egui::RawInput {
                        events,
                        ..Default::default()
                    },
                    |ui| {
                        view.show(ui, &mut editor, "Editor", &[], &[], &opts);
                    },
                );
                output.textures_delta.clear();
            }
            assert_eq!(editor.document().text(), "abQd\nxQ\nwxQz");
            assert!(view.column_mode.is_none());
        }
    }

    /// #991: selected text has one opaque fill behind it, also on a find
    /// match; the match outlines are drawn over it, the current match's
    /// thicker. A theme's own `match-current` shows while selected.
    #[test]
    fn a_selected_match_has_one_fill_and_its_outline_on_top() {
        let own = egui::Color32::from_rgb(1, 2, 3);
        let mut with_current = crate::theme::DARK;
        with_current.ui.find_match_current = Some(own);
        // A fill clear enough to have no outline of its own.
        let mut strong = crate::theme::DARK;
        strong.ui.find_match = Some(egui::Color32::from_gray(150));
        assert!(strong.find_match_outline().is_none());
        for p in [
            &crate::theme::DARK,
            Box::leak(Box::new(with_current)),
            Box::leak(Box::new(strong)),
        ] {
            let ctx = egui::Context::default();
            crate::theme::install(&ctx);
            crate::theme::set_override(&ctx, Some(p));
            let mut editor = Editor::new();
            editor.execute(Command::Insert("foo foo".into()));
            editor.select(0..3);
            let mut view = EditorView::default();
            let opts = ViewOptions {
                font_size: 16.0,
                indent: "    ".into(),
                tab_width: 4,
                wrap: false,
                menu: ContextLabels::default(),
                marks: Vec::new(),
                changes: None,
                gutter: true,
                current_match: Some(0),
                spelling: Vec::new(),
                spell_menu: None,
                minimap: false,
                invisibles: false,
                guide: None,
                indent_guides: None,
                swatches: None,
                mark_word: false,
                words: Default::default(),
                pairs: None,
                vim: None,
            };
            let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
                view.show(ui, &mut editor, "Editor", &[0..3, 4..7], &[], &opts);
            });
            out.textures_delta.clear();
            crate::theme::set_override(&ctx, None);
            let rects: Vec<_> = out
                .shapes
                .iter()
                .filter_map(|c| match &c.shape {
                    egui::Shape::Rect(r) => Some(r),
                    _ => None,
                })
                .collect();
            let sel = rects
                .iter()
                .position(|r| r.fill == p.text_selection())
                .expect("an opaque selection");
            let outline = p
                .find_match_outline()
                .unwrap_or(egui::Color32::from_gray(150));
            let on = |x: &&&egui::epaint::RectShape| x.rect.left() == rects[sel].rect.left();
            // What is drawn on the selected match after the selection.
            let over: Vec<_> = rects[sel + 1..].iter().filter(on).collect();
            let cue = over.iter().find(|r| r.stroke.color == outline).unwrap();
            assert_eq!(cue.stroke.width, 2.0, "the current match");
            let fills: Vec<_> = over
                .iter()
                .map(|r| r.fill)
                .filter(|f| *f != egui::Color32::TRANSPARENT)
                .collect();
            assert_eq!(fills, Vec::from_iter(p.ui.find_match_current));
            let other = rects
                .iter()
                .filter(|r| r.stroke.color == outline && r.stroke.width == 1.0);
            assert_eq!(other.count(), 1, "the other match");
        }
    }

    /// How many outlines without a fill are drawn when `select` is.
    fn word_outlines(p: &mut Probe, select: std::ops::Range<usize>) -> usize {
        p.editor.select(select);
        outlines_drawn(p, &[])
    }

    /// The same with the selections as they are and Find's `matches`.
    fn outlines_drawn(p: &mut Probe, matches: &[std::ops::Range<usize>]) -> usize {
        p.matches = matches.to_vec();
        let out = p.settle();
        let muted = crate::theme::palette(&p.ctx).muted;
        let outlines = out.shapes.iter().filter(|c| match &c.shape {
            egui::Shape::Rect(r) => r.stroke.color == muted && r.fill == egui::Color32::TRANSPARENT,
            _ => false,
        });
        outlines.count()
    }

    #[test]
    fn other_places_of_a_selected_word_are_outlined() {
        let text = "net = net_sum; Net + net\n(net) neté net\u{301}\r\nnet";
        let mut p = Probe::new(text, false, SCREEN);
        assert_eq!(word_outlines(&mut p, 0..3), 0, "off");
        p.opts.mark_word = true;
        // Whole words with the same letters, without the selected one.
        assert_eq!(word_outlines(&mut p, 0..3), 3);
        assert_eq!(word_outlines(&mut p, 21..24), 3);
        // Nothing, a part of a word, more than a word, no word.
        for select in [0..0, 0..2, 6..9, 0..4, 3..4, 0..9, 14..15] {
            assert_eq!(word_outlines(&mut p, select.clone()), 0, "{select:?}");
        }
    }

    #[test]
    fn no_word_outlines_with_matches_shown_several_carets_or_long_lines() {
        let mut p = Probe::new("net net\nnet", false, SCREEN);
        p.opts.mark_word = true;
        assert_eq!(word_outlines(&mut p, 0..3), 2);
        let carets = vec![(8, 8), (0, 3)];
        p.editor.execute(Command::SetSelections(carets));
        assert_eq!(outlines_drawn(&mut p, &[]), 0);
        p.editor.select(0..3);
        assert_eq!(outlines_drawn(&mut p, &[]), 2);
        let found = 4..7;
        assert_eq!(outlines_drawn(&mut p, &[found]), 0, "Find's matches");
        let long = format!("net net\nnet {}", "x ".repeat(LONG_LINE));
        let mut p = Probe::new(&long, false, SCREEN);
        p.opts.mark_word = true;
        assert_eq!(word_outlines(&mut p, 0..3), 1);
    }

    #[test]
    fn folded_lines_are_not_searched_for_the_word() {
        let mut p = Probe::new("net\n    net\n    net\nnet", false, SCREEN);
        p.opts.mark_word = true;
        assert!(p.editor.toggle_fold(0, 4));
        let rows = p.view.rows(&mut p.editor, 4, None);
        assert_eq!(row_lines(&rows, 0..rows.count()), [0, 3]);
        assert_eq!(word_outlines(&mut p, 0..3), 1);
    }

    /// The frame reads the word and its neighbours, not the whole run it
    /// is in: a second each in a debug build otherwise.
    #[test]
    fn a_selection_in_a_huge_run_costs_nothing() {
        let text = "0".repeat(4_000_000);
        let mut ed = Editor::new();
        ed.execute(Command::Insert(text));
        ed.select(2_000_000..2_000_003);
        let start = std::time::Instant::now();
        for _ in 0..100 {
            assert_eq!(ed.selected_word(), None);
        }
        assert!(start.elapsed() < std::time::Duration::from_secs(1));
        let line = "0".repeat(4000) + " 0\n";
        let rope = ropey::Rope::from_str(&line.repeat(10));
        let start = std::time::Instant::now();
        assert_eq!(same_words(&rope, 4001..4002, (0..10).collect()).len(), 9);
        assert!(start.elapsed() < std::time::Duration::from_secs(5));
    }

    #[test]
    fn a_word_over_two_rows_is_outlined_in_both() {
        let word = "w".repeat(70);
        let mut p = Probe::new(&format!("{word}\n{word}\n"), true, vec2(400.0, 400.0));
        p.opts.mark_word = true;
        let rows = word_outlines(&mut p, 0..70);
        assert!(rows >= 2, "{rows}");
    }

    #[test]
    fn marks_of_a_clipped_long_line_stand_at_its_characters() {
        let mut p = Probe::new(&("abc ".repeat(2000) + "\nx"), false, SCREEN);
        p.opts.invisibles = true;
        p.place(0, 8000);
        let caret = p.caret_x();
        let out = p.settle();
        let char_w = p
            .ctx
            .fonts_mut(|f| f.glyph_width(&FontId::monospace(16.0), 'a'));
        let mut dots: Vec<f32> = Vec::new();
        for c in &out.shapes {
            if let egui::Shape::Mesh(m) = &c.shape
                && m.vertices[0].color == crate::theme::palette(&p.ctx).muted
            {
                let quads = m.vertices.chunks(4);
                dots.extend(quads.map(|q| (q[0].pos.x + q[3].pos.x) / 2.0));
            }
        }
        // The last space ends at the caret; the others stand four apart.
        let last = dots.last().unwrap();
        assert!(
            (last - (caret - char_w / 2.0)).abs() < 1.0,
            "{last} {caret}"
        );
        for w in dots.windows(2) {
            assert!((w[1] - w[0] - 4.0 * char_w).abs() < 1.1, "{w:?}");
        }
        assert!((8..40).contains(&dots.len()));
        assert_eq!(drawn_rows(&out).iter().filter(|t| *t == "LF").count(), 1);
    }

    #[test]
    fn composed_text_covers_the_marks_under_it() {
        let mut p = Probe::new("ab      cd", false, SCREEN);
        p.opts.invisibles = true;
        p.place(0, 2);
        p.view.preedit = "abc".into();
        let out = p.settle();
        let last = |f: &dyn Fn(&egui::Shape) -> bool| out.shapes.iter().rposition(|c| f(&c.shape));
        let dots = last(&|s| matches!(s, egui::Shape::Mesh(_)));
        let composed = last(&|s| matches!(s, egui::Shape::Text(t) if t.galley.text() == "abc"));
        assert!(dots.unwrap() < composed.unwrap());
    }

    #[test]
    fn the_column_guide_stands_after_its_column_in_every_view() {
        let guides = |p: &mut Probe| -> Vec<(f32, bool)> {
            let out = p.settle();
            let control = crate::theme::palette(&p.ctx).control;
            let mut found = Vec::new();
            let mut text_before = false;
            for c in &out.shapes {
                match &c.shape {
                    egui::Shape::LineSegment { points, stroke }
                        if stroke.color == control && points[0].x == points[1].x =>
                    {
                        found.push((points[0].x, text_before))
                    }
                    egui::Shape::Text(_) => text_before = true,
                    _ => {}
                }
            }
            found
        };
        for wrap in [false, true] {
            // Ten wide characters and tabs: the guide counts cells.
            let mut p = Probe::new("0123456789\n\t日本\n", wrap, SCREEN);
            assert_eq!(guides(&mut p), []);
            p.place(0, 10);
            let at_ten = p.caret_x();
            p.opts.guide = Some(10);
            let found = guides(&mut p);
            assert_eq!(found.len(), 1);
            assert!((found[0].0 - at_ten).abs() < 0.5, "{found:?} {at_ten}");
            assert!(!found[0].1, "behind the text");
        }
    }

    /// The indent guides drawn: how far right of the text's left edge in
    /// cells, on which row, and whether as the caret's block; and whether
    /// any was drawn over text or a selection.
    fn indent_guides(p: &mut Probe) -> (Vec<(f32, usize, bool)>, bool) {
        let out = p.settle();
        let palette = crate::theme::palette(&p.ctx);
        let texts = |c: &egui::epaint::ClippedShape| match &c.shape {
            egui::Shape::Text(t) if t.galley.text() == "edge" => Some(t.pos),
            _ => None,
        };
        let edge = out.shapes.iter().find_map(texts).unwrap();
        let (row_h, char_w) = p.ctx.fonts_mut(|f| {
            let font = egui::FontId::monospace(16.0);
            (f.row_height(&font), f.glyph_width(&font, ' '))
        });
        let mut found = Vec::new();
        let (mut covered, mut over) = (false, false);
        let selection = palette.text_selection();
        for c in &out.shapes {
            match &c.shape {
                egui::Shape::LineSegment { points, stroke } if points[0].x == points[1].x => {
                    let own = if palette.high_contrast {
                        stroke.width == 2.0
                    } else {
                        stroke.color == palette.control
                    };
                    assert!(own || stroke.color == palette.border);
                    let row = ((points[0].y - edge.y) / row_h).round() as usize;
                    found.push(((points[0].x - edge.x) / char_w, row, own));
                    over |= covered;
                }
                egui::Shape::Rect(r) if r.fill == selection => covered = true,
                _ => {}
            }
        }
        (found, over)
    }

    #[test]
    fn indent_guides_stand_under_the_text_that_opens_the_block() {
        let near = |found: &[(f32, usize, bool)], want: &[(f32, usize, bool)]| {
            assert_eq!(found.len(), want.len(), "{found:?}");
            for (f, w) in found.iter().zip(want) {
                assert!(
                    (f.0 - w.0).abs() < 0.1 && f.1 == w.1 && f.2 == w.2,
                    "{found:?}"
                );
            }
        };
        for contrast in [false, true] {
            let mut p = Probe::new("edge\n    b\n\n\t\tc\n", false, SCREEN);
            if contrast {
                crate::theme::set_override(&p.ctx, Some(&crate::theme::HIGH_CONTRAST));
            }
            near(&indent_guides(&mut p).0, &[]);
            p.opts.indent_guides = Some(4);
            let own = [(0.0, 1, true), (0.0, 2, true), (4.0, 2, false)];
            let last = [(0.0, 3, true), (4.0, 3, false)];
            near(&indent_guides(&mut p).0, &[&own[..], &last[..]].concat());
        }
    }

    #[test]
    fn indent_guides_are_behind_a_selection_and_not_on_wrapped_rows() {
        let text = format!("edge\n    {}\n", "word ".repeat(60));
        let mut p = Probe::new(&text, true, SCREEN);
        p.opts.indent_guides = Some(4);
        let out = p.settle();
        let words = |c: &&egui::epaint::ClippedShape| matches!(&c.shape, egui::Shape::Text(t) if t.galley.text().contains("word"));
        assert!(out.shapes.iter().filter(words).count() > 2, "it wraps");
        let (found, _) = indent_guides(&mut p);
        assert_eq!(found.iter().map(|g| g.1).collect::<Vec<_>>(), [1]);
        let mut p = Probe::new("edge\n    b\n", false, SCREEN);
        p.opts.indent_guides = Some(4);
        p.place(1, 0);
        p.editor.execute(Command::PlaceCaret {
            at: 10,
            extend: true,
        });
        let (found, over) = indent_guides(&mut p);
        assert_eq!((found.len(), over), (1, false));
    }

    #[test]
    fn indent_guides_stand_where_the_caret_would() {
        for (tab, step) in [(4, 4), (8, 8), (2, 2)] {
            let mut p = Probe::new("edge\n\t\t\tb\n", false, SCREEN);
            p.opts.tab_width = tab;
            p.opts.indent_guides = Some(step);
            let char_w = {
                p.place(0, 0);
                let left = p.caret_x();
                p.place(0, 4);
                (p.caret_x() - left) / 4.0
            };
            p.place(0, 0);
            let left = p.caret_x();
            let found = indent_guides(&mut p).0;
            assert_eq!(found.len(), 3);
            for (level, guide) in found.iter().enumerate() {
                p.place(1, level);
                let at = (p.caret_x() - left) / char_w;
                assert!((guide.0 - at).abs() < 0.1, "tab {tab}, level {level}");
            }
        }
    }

    /// The colour bars drawn: their fill and place, and whether all came
    /// before the text and after the selection.
    fn swatches(p: &mut Probe) -> (Vec<(egui::Color32, Rect)>, bool) {
        let out = p.settle();
        let palette = crate::theme::palette(&p.ctx);
        let (mut bars, mut text, mut early) = (Vec::new(), false, true);
        for c in &out.shapes {
            match &c.shape {
                egui::Shape::Rect(r)
                    if r.stroke.color == palette.control && r.rect.height() < 8.0 =>
                {
                    bars.push((r.fill, r.rect));
                    early &= !text;
                }
                egui::Shape::Text(t) if t.galley.text().contains("rgb") => text = true,
                egui::Shape::Rect(r) if r.fill == palette.text_selection() => {
                    early &= bars.is_empty()
                }
                _ => {}
            }
        }
        (bars, early)
    }

    #[test]
    fn a_colour_gets_a_bar_under_its_value() {
        let css = Swatches {
            lang: text3_language::Lang::Css,
            spans_at: None,
        };
        let mut p = Probe::new("a: rgb(1,2,3);\n", false, SCREEN);
        p.editor.execute(Command::SelectAll);
        assert!(swatches(&mut p).0.is_empty());
        let before = p.view.max_width;
        p.opts.swatches = Some(css);
        let (bars, in_order) = swatches(&mut p);
        assert!(in_order);
        assert_eq!(bars.len(), 1);
        assert_eq!(bars[0].0, egui::Color32::from_rgb(1, 2, 3));
        assert_eq!(p.view.max_width, before);
        p.place(0, 3);
        let left = p.caret_x();
        p.place(0, 13);
        let right = p.caret_x();
        let bar = bars[0].1;
        assert!((bar.left() - left).abs() < 1.0 && (bar.right() - right).abs() < 1.0);
        // One that shows through is mixed with the background.
        let mut p = Probe::new("a: rgb(255 0 0 / 0%);\n", false, SCREEN);
        p.opts.swatches = Some(css);
        let canvas = crate::theme::palette(&p.ctx).canvas;
        assert_eq!(swatches(&mut p).0[0].0, canvas);
        // A part on each row of a wrapped value.
        let text = "a: rgb(100, 120, 130);\n";
        let mut p = Probe::new(text, true, vec2(180.0, 400.0));
        p.opts.swatches = Some(css);
        assert!(swatches(&mut p).0.len() > 1);
    }

    /// The bar is under the baseline, so the feet of the letters stay clear
    /// of it (#1180).
    #[test]
    fn a_colour_bar_leaves_the_letters_alone() {
        let sizes = [
            (1.0, 14.0),
            (2.0, 14.0),
            (2.0, 6.0),
            (1.5, 16.0),
            (2.0, 72.0),
        ];
        let cases = [false, true].map(|hc| sizes.map(|(ppp, size)| (hc, ppp, size)));
        for (hc, ppp, size) in cases.into_iter().flatten() {
            let mut p = Probe::new("a: #e5a13b;\n", false, SCREEN);
            crate::theme::set_high_contrast(&p.ctx, hc);
            p.ctx.set_pixels_per_point(ppp);
            p.opts.font_size = size;
            p.opts.swatches = Some(Swatches {
                lang: text3_language::Lang::Css,
                spans_at: None,
            });
            let out = p.settle();
            let control = crate::theme::palette(&p.ctx).control;
            let mut baseline = None;
            let mut bar = None;
            for c in &out.shapes {
                match &c.shape {
                    egui::Shape::Rect(r) if r.fill == egui::Color32::from_rgb(0xe5, 0xa1, 0x3b) => {
                        bar = Some((r.rect, r.stroke));
                    }
                    egui::Shape::Text(t) if t.galley.text().contains('#') => {
                        let row = &t.galley.rows[0];
                        baseline = Some(t.pos.y + row.pos.y + row.row.glyphs[3].pos.y);
                    }
                    _ => {}
                }
            }
            let ((bar, stroke), baseline) = (bar.unwrap(), baseline.unwrap());
            let font = egui::FontId::monospace(size);
            let row = p.ctx.fonts_mut(|f| f.row_height(&font));
            let (pixel, at) = (1.0 / ppp, format!("{size} pt at {ppp}, {hc}"));
            let width = if hc { 1.0 } else { pixel };
            assert_eq!(stroke, Stroke::new(width, control), "{at}");
            // From the baseline down, but never too thin to be seen.
            let want = (bar.bottom() - baseline).max(if hc { 4.0 } else { 3.0 });
            assert!(
                (bar.height() - want).abs() <= pixel,
                "{at}: {bar:?} {baseline}"
            );
            if size >= 14.0 && !hc {
                assert!(bar.top() >= baseline - 0.01, "{at}: {bar:?} {baseline}");
            }
            assert!(bar.height() < row * 0.6, "{at}");
        }
        crate::theme::set_high_contrast(&egui::Context::default(), false);
    }

    #[test]
    fn a_bar_stays_while_the_highlighting_is_behind() {
        let text = "x\nlet a = \"#abc\"; // \"#def\"\n";
        let mut p = Probe::new(text, false, SCREEN);
        let spans = text3_language::Highlighter::new()
            .highlight(text3_language::Lang::JavaScript, text.as_bytes(), None)
            .unwrap();
        p.syntax = text3_app::syntax::to_char_spans(text, &spans);
        p.opts.swatches = Some(Swatches {
            lang: text3_language::Lang::JavaScript,
            spans_at: Some(p.editor.document().revision()),
        });
        let first = swatches_filled(&mut p);
        assert_eq!(first, [egui::Color32::from_rgb(0xaa, 0xbb, 0xcc)]);
        p.place(0, 1);
        p.editor.execute(Command::Insert("\n\n    ".into()));
        assert_eq!(swatches_filled(&mut p), first);
    }

    fn swatches_filled(p: &mut Probe) -> Vec<egui::Color32> {
        let out = p.settle();
        let control = crate::theme::palette(&p.ctx).control;
        let bar = |c: &egui::epaint::ClippedShape| match &c.shape {
            egui::Shape::Rect(r) if r.stroke.color == control && r.rect.height() < 8.0 => {
                Some(r.fill)
            }
            _ => None,
        };
        out.shapes.iter().filter_map(bar).collect()
    }

    #[test]
    #[ignore = "a measurement"]
    fn cost_of_swatches_in_a_frame() {
        let row = "  border: 1px solid #1a2b3c; background: rgb(1, 2, 3);\n";
        for (name, on) in [("off", false), ("on", true), ("off", false), ("on", true)] {
            let mut p = Probe::new(&row.repeat(5_000), false, vec2(1200.0, 1000.0));
            p.opts.swatches = on.then_some(Swatches {
                lang: text3_language::Lang::Css,
                spans_at: None,
            });
            p.settle();
            let t = std::time::Instant::now();
            for _ in 0..200 {
                p.frame(Vec::new());
            }
            println!("{name}: {:?} a frame", t.elapsed() / 200);
        }
    }

    /// What the marks of invisible characters drew: dots, line segments,
    /// rings, squares, triangles, and the small texts.
    fn invisible_marks(text: &str, on: bool) -> ([usize; 5], Vec<String>) {
        let mut p = Probe::new(text, false, SCREEN);
        p.opts.gutter = false;
        let count = |out: &egui::FullOutput| {
            let mut n = [0; 5];
            let mut names = Vec::new();
            for c in &out.shapes {
                match &c.shape {
                    egui::Shape::Mesh(m) => n[0] += m.vertices.len() / 4,
                    egui::Shape::LineSegment { .. } => n[1] += 1,
                    egui::Shape::Circle(_) => n[2] += 1,
                    egui::Shape::Rect(r) if r.fill == egui::Color32::TRANSPARENT => n[3] += 1,
                    egui::Shape::Path(p) if p.points.len() == 3 => n[4] += 1,
                    egui::Shape::Text(t) if t.galley.job.sections[0].format.font_id.size < 16.0 => {
                        names.push(t.galley.text().to_owned())
                    }
                    _ => {}
                }
            }
            (n, names)
        };
        let before = p.settle();
        let (base, _) = count(&before);
        p.opts.invisibles = on;
        let out = p.settle();
        let (mut n, names) = count(&out);
        for (n, b) in n.iter_mut().zip(base) {
            *n -= b;
        }
        let rows = |out: &egui::FullOutput| -> Vec<(String, Pos2)> {
            let texts = out.shapes.iter().filter_map(|c| match &c.shape {
                egui::Shape::Text(t) if t.galley.job.sections[0].format.font_id.size == 16.0 => {
                    Some((t.galley.text().to_owned(), t.pos))
                }
                _ => None,
            });
            texts.collect()
        };
        assert_eq!(rows(&before), rows(&out), "the text does not move");
        (n, names)
    }

    #[test]
    fn invisible_characters_show_their_marks_and_line_ends() {
        let text = "a b  \r\n\tx\n\u{A0}\u{3000}\u{200B}\r\u{2028}end";
        let (n, names) = invisible_marks(text, true);
        // Three dots; an arrow of three lines and one tick; a ring; a
        // square; a triangle.
        assert_eq!(n, [3, 4, 1, 1, 1]);
        assert_eq!(names, ["CRLF", "LF", "CR", "LS"], "none at the end");
        assert_eq!(invisible_marks(text, false), ([0; 5], Vec::new()));
        // The joiner of an emoji is part of it, one alone is not.
        let (n, _) = invisible_marks("👩\u{200D}💻 x\u{200D}", true);
        assert_eq!((n[0], n[4]), (1, 1));
    }

    #[test]
    fn a_wrapped_line_names_its_end_once_and_a_long_one_only_in_view() {
        let mut p = Probe::new(&"ab ".repeat(100), true, SCREEN);
        p.opts.invisibles = true;
        p.editor.execute(Command::DocumentEnd { extend: false });
        p.editor.execute(Command::Insert("\n".into()));
        let ends = |out: &egui::FullOutput| drawn_rows(out).iter().filter(|t| *t == "LF").count();
        let out = p.settle();
        assert_eq!(ends(&out), 1);
        p.opts.wrap = false;
        p.place(0, 0);
        let out = p.settle();
        let dots: usize = out
            .shapes
            .iter()
            .map(|c| match &c.shape {
                egui::Shape::Mesh(m) => m.vertices.len() / 4,
                _ => 0,
            })
            .sum();
        assert!((10..40).contains(&dots), "{dots}");
    }

    /// Change marks (#466 G1): a solid accent bar for an added line, a
    /// striped one for a changed line, a triangle in the error colour for
    /// deleted lines, all at the gutter's left edge; nothing without marks.
    #[test]
    fn change_marks_are_drawn_at_the_gutter_edge() {
        use text3_tools::changes::{Change, MarkKind};
        let shapes = |changes: Option<ChangeMarks>| {
            let ctx = egui::Context::default();
            let mut editor = Editor::new();
            editor.execute(Command::Insert("a\nb\nc\nd\n".into()));
            let mut view = EditorView::default();
            let opts = ViewOptions {
                font_size: 16.0,
                indent: "    ".into(),
                tab_width: 4,
                wrap: false,
                menu: ContextLabels::default(),
                marks: Vec::new(),
                changes,
                gutter: true,
                current_match: None,
                spelling: Vec::new(),
                spell_menu: None,
                minimap: false,
                invisibles: false,
                guide: None,
                indent_guides: None,
                swatches: None,
                mark_word: false,
                words: Default::default(),
                pairs: None,
                vim: None,
            };
            let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
                view.show(ui, &mut editor, "Editor", &[], &[], &opts);
            });
            out.textures_delta.clear();
            let p = crate::theme::palette(&ctx);
            let mut bars = Vec::new();
            let mut triangles = 0;
            for c in &out.shapes {
                match &c.shape {
                    egui::Shape::Rect(r) if r.fill == p.accent && r.rect.width() == 3.0 => {
                        bars.push(r.rect)
                    }
                    egui::Shape::Path(path) if path.fill == p.error && path.points.len() == 3 => {
                        triangles += 1
                    }
                    _ => {}
                }
            }
            (bars, triangles)
        };
        let (bars, triangles) = shapes(None);
        assert!(
            bars.is_empty() && triangles == 0,
            "no marks without changes"
        );
        let list = vec![
            Change {
                lines: 0..1,
                kind: MarkKind::Added,
                base: 0..0,
            },
            Change {
                lines: 1..2,
                kind: MarkKind::Changed,
                base: 1..2,
            },
            Change {
                lines: 3..3,
                kind: MarkKind::Deleted,
                base: 3..4,
            },
        ];
        let (bars, triangles) = shapes(Some(ChangeMarks {
            list: Arc::new(list),
            tips: Default::default(),
        }));
        assert_eq!(triangles, 1, "one deletion");
        let left = bars.iter().map(|r| r.left()).fold(f32::MAX, f32::min);
        assert!(bars.iter().all(|r| r.left() == left), "one column");
        let tallest = bars.iter().map(|r| r.height()).fold(0.0, f32::max);
        assert!(tallest > 10.0, "the added line's solid bar");
        let dashes = bars.iter().filter(|r| r.height() <= 3.0).count();
        assert!(dashes >= 3, "the changed line's stripes: {bars:?}");
    }

    #[test]
    fn column_keyboard_keeps_anchor_and_replaces_every_row() {
        let mut editor = Editor::new();
        editor.execute(Command::Insert("abcd\nx\nwxyz".into()));
        editor.execute(Command::PlaceCaret {
            at: 2,
            extend: false,
        });
        let mut view = EditorView::default();
        for key in [Key::ArrowDown, Key::ArrowDown, Key::ArrowRight] {
            assert!(view.handle_column_event(&mut editor, &column_event(key), 4));
        }
        let pairs: Vec<_> = editor
            .selections()
            .iter()
            .map(|s| (s.anchor, s.head))
            .collect();
        assert_eq!(pairs, vec![(2, 3), (6, 6), (9, 10)]);
        assert_eq!(view.column_mode.as_ref().unwrap().anchor, (0, 2));
        assert!(!view.handle_column_event(&mut editor, &Event::Text("Q".into()), 4));
        assert!(view.column_mode.is_none());
        editor.execute(Command::Insert("Q".into()));
        assert_eq!(editor.document().text(), "abQd\nxQ\nwxQz");
        assert!(view.handle_column_event(&mut editor, &column_event(Key::ArrowUp), 4));
        assert_eq!(view.column_mode.as_ref().unwrap().anchor, (2, 3));
    }

    #[test]
    fn column_mode_ends_on_other_keys_and_clicks_but_not_arrow_release() {
        let mut editor = Editor::new();
        let mut view = EditorView::default();
        view.handle_column_event(&mut editor, &column_event(Key::ArrowRight), 4);
        let mut release = column_event(Key::ArrowRight);
        if let Event::Key { pressed, .. } = &mut release {
            *pressed = false;
        }
        view.handle_column_event(&mut editor, &release, 4);
        assert!(view.column_mode.is_some());
        view.handle_column_event(&mut editor, &column_event(Key::F1), 4);
        assert!(view.column_mode.is_none());
        view.handle_column_event(&mut editor, &column_event(Key::ArrowRight), 4);
        view.handle_column_event(
            &mut editor,
            &Event::PointerButton {
                pos: Pos2::ZERO,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
            4,
        );
        assert!(view.column_mode.is_none());
    }

    #[test]
    fn column_shortcut_does_not_conflict_with_default_menu_bindings() {
        let keymap = text3_app::keymap::Keymap::default();
        for key in [
            Key::ArrowUp,
            Key::ArrowDown,
            Key::ArrowLeft,
            Key::ArrowRight,
        ] {
            let event = column_event(key);
            assert_eq!(column_key(&event), Some(key));
            let Event::Key { modifiers, .. } = event else {
                unreachable!()
            };
            for action in crate::menu::MenuAction::ALL {
                if let Some(shortcut) = action.shortcut(&keymap) {
                    assert!(
                        shortcut.logical_key != key || !modifiers.matches_exact(shortcut.modifiers),
                        "{action:?}"
                    );
                }
            }
        }
        for modifiers in [
            egui::Modifiers::ALT | egui::Modifiers::SHIFT,
            egui::Modifiers::COMMAND | egui::Modifiers::ALT,
            egui::Modifiers::ALT,
        ] {
            let mut event = column_event(Key::ArrowDown);
            if let Event::Key { modifiers: m, .. } = &mut event {
                *m = modifiers;
            }
            assert_eq!(column_key(&event), None);
        }
    }

    #[test]
    fn character_hit_testing_uses_both_halves_of_each_cell() {
        let ctx = egui::Context::default();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let ctx = ui.ctx();
            let font = FontId::monospace(16.0);
            let char_w = ctx.fonts_mut(|f| f.glyph_width(&font, '0'));
            for text in ["a.b", "a b", "ä.b"] {
                let galley = ctx.fonts_mut(|f| {
                    f.layout_no_wrap(text.into(), font.clone(), egui::Color32::WHITE)
                });
                // Nonzero offsets also exercise clipped/scrolled rows.
                let row = RowLayout {
                    galley,
                    from: 10,
                    to: 13,
                    x: 40.0,
                    clipped: true,
                };
                for col in 0..3 {
                    for fraction in [0.25, 0.75] {
                        let x = row.x + (col as f32 + fraction) * char_w;
                        let at = row.character_at(x, char_w, true);
                        assert_eq!(at, row.from + col, "{text}, {col}, {fraction}");
                        let selection = text3_core::selection::Selection::new(13, 10);
                        assert!(selection.range().contains(&at));
                    }
                }
                assert_eq!(row.character_at(-100.0, char_w, true), 10);
                assert_eq!(row.character_at(1000.0, char_w, true), 13);
                assert_eq!(row.character_at(1000.0, char_w, false), 12);
                assert!(!(10..13).contains(&row.character_at(1000.0, char_w, true)));
            }
            let empty = RowLayout {
                galley: ctx.fonts_mut(|f| {
                    f.layout_no_wrap(String::new(), font.clone(), egui::Color32::WHITE)
                }),
                from: 10,
                to: 10,
                x: 0.0,
                clipped: false,
            };
            assert_eq!(empty.character_at(100.0, char_w, true), 10);
            assert_eq!(empty.character_at(100.0, char_w, false), 10);
        });
        output.textures_delta.clear();
    }

    /// Drives an `EditorView` over a screen of a given size.
    struct Probe {
        ctx: egui::Context,
        view: EditorView,
        editor: Editor,
        opts: ViewOptions,
        size: Vec2,
        time: f64,
        matches: Vec<std::ops::Range<usize>>,
        syntax: Vec<CharSpan>,
        /// How many parts of long lines each pass of the last frame found
        /// drawn before it: what the shell checks the spelling of.
        parts: Vec<usize>,
    }

    impl Probe {
        fn new(text: &str, wrap: bool, size: Vec2) -> Self {
            Self::with_view(text, wrap, size, EditorView::default())
        }

        /// Wrapped, with background wraps held until `release_wrap`.
        fn held(text: &str) -> Self {
            let view = EditorView {
                hold_wrap: true,
                ..EditorView::default()
            };
            Self::with_view(text, true, SCREEN, view)
        }

        fn with_view(text: &str, wrap: bool, size: Vec2, view: EditorView) -> Self {
            let mut editor = Editor::new();
            editor.execute(Command::Insert(text.into()));
            editor.execute(Command::PlaceCaret {
                at: 0,
                extend: false,
            });
            let ctx = egui::Context::default();
            ctx.enable_accesskit();
            let mut p = Self {
                ctx,
                view,
                editor,
                opts: ViewOptions {
                    font_size: 16.0,
                    indent: "    ".into(),
                    tab_width: 4,
                    wrap,
                    menu: ContextLabels::default(),
                    marks: Vec::new(),
                    changes: None,
                    gutter: true,
                    current_match: None,
                    spelling: Vec::new(),
                    spell_menu: None,
                    minimap: false,
                    invisibles: false,
                    guide: None,
                    indent_guides: None,
                    swatches: None,
                    mark_word: false,
                    words: Default::default(),
                    pairs: None,
                    vim: None,
                },
                size,
                time: 0.0,
                matches: Vec::new(),
                syntax: Vec::new(),
                parts: Vec::new(),
            };
            p.frame(Vec::new());
            p
        }

        fn frame(&mut self, events: Vec<Event>) -> egui::FullOutput {
            self.view.request_focus();
            self.frame_keeping_focus(events)
        }

        /// A frame that leaves the keyboard focus as it is, as in the app.
        fn frame_keeping_focus(&mut self, events: Vec<Event>) -> egui::FullOutput {
            self.frame_enabled(events, true)
        }

        fn frame_enabled(&mut self, events: Vec<Event>, enabled: bool) -> egui::FullOutput {
            self.time += 0.05;
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.size)),
                time: Some(self.time),
                events,
                ..Default::default()
            };
            let (view, editor, opts) = (&mut self.view, &mut self.editor, &self.opts);
            let matches = &self.matches;
            let syntax = &self.syntax;
            let parts = &mut self.parts;
            parts.clear();
            let mut out = self.ctx.run_ui(input, |ui| {
                parts.push(view.long_parts.len());
                if enabled {
                    view.show(ui, editor, "Editor", matches, syntax, opts);
                } else {
                    ui.add_enabled_ui(false, |ui| {
                        view.show(ui, editor, "Editor", matches, syntax, opts);
                    });
                }
            });
            out.textures_delta.clear();
            out
        }

        /// Press `key`, then let the scroll settle; the last frame's output.
        fn key(&mut self, key: Key, modifiers: egui::Modifiers) -> egui::FullOutput {
            self.frame(vec![key_event(key, modifiers)]);
            self.settle()
        }

        /// Idle frames until layout and wrapping settle. Jumps need no
        /// waiting: the editor does not animate them (#520).
        fn settle(&mut self) -> egui::FullOutput {
            for _ in 0..10 {
                self.frame(Vec::new());
            }
            self.frame(Vec::new())
        }

        fn place(&mut self, line: usize, col: usize) {
            self.editor.go_to(line, col);
            self.view.reveal();
            self.settle();
        }

        fn head(&self) -> usize {
            self.editor.selections().primary().head
        }

        fn line_col(&self) -> (usize, usize) {
            text3_core::selection::line_col(self.editor.document().rope(), self.head())
        }

        fn caret_x(&mut self) -> f32 {
            let out = self.settle();
            let text = crate::theme::palette(&self.ctx).text;
            let caret = out.shapes.iter().find_map(|c| match &c.shape {
                egui::Shape::Rect(r) if r.fill == text && r.rect.width() == 2.0 => Some(r.rect),
                _ => None,
            });
            caret.unwrap().left()
        }

        fn caret_y(&mut self) -> f32 {
            let out = self.frame(Vec::new());
            out.platform_output.ime.unwrap().cursor_rect.min.y
        }

        fn pairs(&self) -> Vec<(usize, usize)> {
            self.editor
                .selections()
                .iter()
                .map(|s| (s.anchor, s.head))
                .collect()
        }
    }

    fn key_event(key: Key, modifiers: egui::Modifiers) -> Event {
        Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        }
    }

    const NONE: egui::Modifiers = egui::Modifiers::NONE;
    const SCREEN: Vec2 = vec2(600.0, 400.0);

    fn numbered_lines(n: usize) -> String {
        (0..n)
            .map(|i| format!("line {i:03} abcdefgh"))
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Display rows one Page Down moves on `SCREEN`.
    fn page_step() -> usize {
        let mut p = Probe::new(&numbered_lines(300), false, SCREEN);
        p.key(Key::PageDown, NONE);
        let (line, col) = p.line_col();
        assert_eq!(col, 0);
        line
    }

    #[test]
    fn page_down_shows_the_new_page_in_the_same_frame() {
        // #290: the scroll used to land a frame later, so a Page Down took
        // two frames to reach the screen.
        let mut p = Probe::new(&numbered_lines(300), false, SCREEN);
        p.place(100, 4);
        let y0 = p.caret_y();
        let out = p.frame(vec![key_event(Key::PageDown, NONE)]);
        let y1 = out.platform_output.ime.unwrap().cursor_rect.min.y;
        assert!((y1 - y0).abs() < 1.0, "caret on screen at once: {y0} {y1}");
        assert_eq!(out.platform_output.num_completed_passes, 2);
        // Typing in view stays a single pass.
        let out = p.frame(vec![Event::Text("x".into())]);
        assert_eq!(out.platform_output.num_completed_passes, 1);
    }

    /// The page left behind is not drawn again on the way to the new one.
    #[test]
    fn page_down_draws_one_page() {
        let mut p = Probe::new(&numbered_lines(300), false, SCREEN);
        p.place(100, 4);
        let before = p.view.rows_drawn;
        p.frame(vec![Event::Text("x".into())]);
        let page = p.view.rows_drawn - before;
        assert!((10..=24).contains(&page), "{page}");
        for key in [Key::PageDown, Key::PageUp] {
            let before = p.view.rows_drawn;
            p.frame(vec![key_event(key, NONE)]);
            assert_eq!(p.view.rows_drawn - before, page, "{key:?}");
        }
        // Long lines' parts are still known when the new page is drawn.
        let mut long = Probe::new(&"word ".repeat(LONG_LINE), true, SCREEN);
        long.frame(vec![key_event(Key::PageDown, NONE)]);
        assert_eq!(long.parts, [1, 1]);
        // A caret out of view is shown, and so is the text around it.
        p.view.page_offset = Some(0.0);
        p.frame(vec![]);
        let before = p.view.rows_drawn;
        let out = p.frame(vec![key_event(Key::PageDown, NONE)]);
        assert!(p.view.rows_drawn > before);
        assert_eq!(out.platform_output.num_completed_passes, 2);
        p.frame(vec![]);
        assert!(p.view.caret_shown);
    }

    /// While paging, the page that comes next is laid out in the frame after
    /// a page key, kept until the next one, and let go by anything else.
    #[test]
    fn the_next_page_is_laid_out_ahead() {
        let mut p = Probe::new(&numbered_lines(300), false, SCREEN);
        p.place(100, 4);
        let laid_out = |p: &Probe| p.ctx.fonts(|f| f.num_galleys_in_cache());
        p.frame(vec![]);
        p.frame(vec![]);
        let one = laid_out(&p);
        for key in [Key::PageDown, Key::PageUp] {
            p.frame(vec![key_event(key, NONE)]);
            p.frame(vec![]);
            p.frame(vec![]);
            let two = laid_out(&p);
            assert!(two >= one + 15, "{key:?}: {one} then {two}");
            let (ahead, seen) = (p.view.ahead.clone(), p.view.visible_lines.clone());
            // Found again by the page key's own frame: nothing new but the
            // page after that, which waits for the next frame.
            let out = p.frame(vec![key_event(key, NONE)]);
            assert_eq!(out.platform_output.num_completed_passes, 2);
            assert!(laid_out(&p) <= two + 4, "{key:?}: {two}");
            for line in p.view.visible_lines.clone() {
                let found = ahead.contains(&line) || seen.contains(&line);
                assert!(found, "{key:?}: {line} not in {ahead:?} or {seen:?}");
            }
        }
        p.frame(vec![Event::Text("x".into())]);
        p.frame(vec![]);
        assert!(laid_out(&p) <= one + 4);
        // Scrolled by something else, the view is not being paged.
        p.frame(vec![key_event(Key::PageDown, NONE)]);
        p.frame(vec![]);
        assert!(!p.view.ahead.is_empty());
        p.view.page_offset = Some(0.0);
        p.frame(vec![]);
        assert!(p.view.ahead.is_empty());
        // At the document's ends there is nothing to lay out.
        for (line, key) in [(0, Key::PageUp), (299, Key::PageDown)] {
            p.place(line, 0);
            p.frame(vec![key_event(key, NONE)]);
            p.frame(vec![]);
        }
    }

    #[test]
    fn page_keys_move_a_screen_less_one_row_and_keep_the_caret_on_screen() {
        let k = page_step();
        // About 400 / 19 rows are visible.
        assert!((10..=22).contains(&k), "{k}");
        let mut p = Probe::new(&numbered_lines(300), false, SCREEN);
        p.place(100, 4);
        let y0 = p.caret_y();
        p.key(Key::PageDown, NONE);
        assert_eq!(p.line_col(), (100 + k, 4));
        let y1 = p.caret_y();
        assert!((y1 - y0).abs() < 1.0, "caret keeps its screen y: {y0} {y1}");
        p.key(Key::PageDown, NONE);
        assert_eq!(p.line_col(), (100 + 2 * k, 4));
        assert!((p.caret_y() - y0).abs() < 1.0);
        p.key(Key::PageUp, NONE);
        p.key(Key::PageUp, NONE);
        assert_eq!(p.line_col(), (100, 4));
        assert!((p.caret_y() - y0).abs() < 1.0);
    }

    #[test]
    fn page_keys_keep_the_goal_column_through_short_lines() {
        let k = page_step();
        let text: Vec<String> = (0..300)
            .map(|i| {
                if i == 50 + k {
                    "ab".to_owned()
                } else {
                    format!("line {i:03} abcdefgh")
                }
            })
            .collect();
        let mut p = Probe::new(&text.join("\n"), false, SCREEN);
        p.place(50, 10);
        p.key(Key::PageDown, NONE);
        assert_eq!(p.line_col(), (50 + k, 2));
        p.key(Key::PageDown, NONE);
        assert_eq!(p.line_col(), (50 + 2 * k, 10));
        p.key(Key::PageUp, NONE);
        assert_eq!(p.line_col(), (50 + k, 2));
        p.key(Key::PageUp, NONE);
        assert_eq!(p.line_col(), (50, 10));
    }

    #[test]
    fn page_keys_stop_at_the_edge_rows_then_go_to_the_document_ends() {
        let k = page_step();
        let mut p = Probe::new(&numbered_lines(300), false, SCREEN);
        p.place(3, 5);
        p.key(Key::PageUp, NONE);
        assert_eq!(p.line_col(), (0, 5), "first row, at the goal column");
        p.key(Key::PageUp, NONE);
        assert_eq!(p.head(), 0, "already on the first row");
        let y = p.caret_y();
        assert!((0.0..SCREEN.y).contains(&y), "{y}");
        p.place(299 - k / 2, 5);
        p.key(Key::PageDown, NONE);
        assert_eq!(p.line_col(), (299, 5), "last row, at the goal column");
        p.key(Key::PageDown, NONE);
        assert_eq!(p.head(), p.editor.document().len_chars());
        let y = p.caret_y();
        assert!((0.0..SCREEN.y).contains(&y), "{y}");
        // Shift on the edge row selects to the document start.
        p.place(0, 5);
        p.key(Key::PageUp, egui::Modifiers::SHIFT);
        assert_eq!(p.pairs(), vec![(5, 0)]);
    }

    #[test]
    fn shift_page_extends_from_each_anchor_and_carets_move_independently() {
        let k = page_step();
        let mut p = Probe::new(&numbered_lines(300), false, SCREEN);
        let rope = p.editor.document().rope().clone();
        let at = |line: usize, col: usize| rope.line_to_char(line) + col;
        p.editor.execute(Command::SetSelections(vec![
            (at(20, 2), at(20, 2)),
            (at(60, 7), at(60, 7)),
        ]));
        p.key(Key::PageDown, egui::Modifiers::SHIFT);
        assert_eq!(
            p.pairs(),
            vec![(at(20, 2), at(20 + k, 2)), (at(60, 7), at(60 + k, 7))]
        );
        p.key(Key::PageUp, NONE);
        assert_eq!(
            p.pairs(),
            vec![(at(20, 2), at(20, 2)), (at(60, 7), at(60, 7))]
        );
        // Carets that land on the same place merge.
        p.editor.execute(Command::SetSelections(vec![
            (at(1, 3), at(1, 3)),
            (at(2, 3), at(2, 3)),
        ]));
        p.key(Key::PageUp, NONE);
        assert_eq!(p.pairs(), vec![(at(0, 3), at(0, 3))]);
    }

    #[test]
    fn page_keys_count_wrapped_display_rows() {
        let k = page_step();
        let long = "x".repeat(3000);
        let text = format!("{long}\n{long}");
        let mut by_page = Probe::new(&text, true, SCREEN);
        by_page.place(0, 3);
        by_page.key(Key::PageDown, NONE);
        let mut by_rows = Probe::new(&text, true, SCREEN);
        by_rows.place(0, 3);
        for _ in 0..k {
            by_rows.key(Key::ArrowDown, NONE);
        }
        assert_eq!(by_page.line_col().0, 0, "still inside the first line");
        assert!(by_page.head() > 3 + k);
        assert_eq!(by_page.head(), by_rows.head());
        by_page.key(Key::PageUp, NONE);
        assert_eq!(by_page.head(), 3);
    }

    /// The wrapped rows the view holds, if they are for the current text.
    fn wrapped_rows(p: &Probe) -> Option<usize> {
        let rev = p.editor.document().revision();
        p.view
            .wrap_cache
            .as_ref()
            .filter(|c| c.rev == rev)
            .map(|c| c.map.len())
    }

    #[test]
    fn documents_over_a_million_chars_wrap_and_update_in_place() {
        // 300-char lines: each wraps into several rows.
        let line = format!("{}\n", "word ".repeat(60));
        for (chars, background) in [(1_500_000, false), (2_500_000, true)] {
            let text = line.repeat(chars / line.len());
            let lines = text.lines().count();
            let mut p = Probe::new(&text, true, SCREEN);
            if background {
                // Built on a thread: plain lines first, rows when ready.
                for _ in 0..400 {
                    if wrapped_rows(&p).is_some() {
                        break;
                    }
                    std::thread::sleep(std::time::Duration::from_millis(10));
                    p.frame(Vec::new());
                }
            }
            let rows = wrapped_rows(&p).expect("wrapped");
            assert!(
                rows > 2 * lines,
                "{chars} chars: {rows} rows for {lines} lines"
            );
            // Typing updates the rows in place, as a fresh wrap would.
            p.place(10, 0);
            p.frame(vec![Event::Text("x".repeat(400))]);
            let c = p.view.wrap_cache.as_ref().unwrap();
            assert_eq!(c.rev, p.editor.document().revision(), "{chars}: same frame");
            let fresh =
                text3_core::wrap::RowMap::build(p.editor.document().rope(), &c.folds, c.cols);
            assert_eq!(*c.map, fresh);
            assert!(c.map.len() > rows, "the typed line wraps further");
        }
    }

    /// Lines of 300 chars (several rows each on `SCREEN`), numbered, over
    /// the size wrapped on a thread.
    fn large_wrapped_text() -> String {
        let text: String = (0..9000)
            .map(|i| format!("L{i:05} {}\n", "word ".repeat(59)))
            .collect();
        assert!(text.len() > WRAP_SYNC_CHARS);
        text
    }

    fn wheel(dy: f32) -> Vec<Event> {
        vec![
            Event::PointerMoved(pos2(300.0, 200.0)),
            Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: vec2(0.0, dy),
                phase: egui::TouchPhase::Move,
                modifiers: NONE,
                source: egui::MouseWheelSource::Wheel,
            },
        ]
    }

    /// The rows drawn, which are all a row's width or less: wrapped.
    fn wrapped_on_screen(out: &egui::FullOutput) -> Vec<String> {
        let rows = drawn_rows(out);
        assert!(rows.len() > 10, "{rows:?}");
        for r in &rows {
            assert!(r.chars().count() < 100, "unwrapped row drawn: {r:?}");
        }
        rows
    }

    /// Let the held wrap finish and draw until its rows are taken.
    fn finish_wrap(p: &mut Probe) -> egui::FullOutput {
        assert!(wrapped_rows(p).is_none(), "already wrapped");
        p.view.release_wrap();
        let out = p.frame(Vec::new());
        assert!(wrapped_rows(p).is_some(), "the wrap arrived");
        out
    }

    #[test]
    fn window_rows_agree_with_the_whole_wrap_and_with_themselves() {
        // Lines of 0 to 40 chars at 7 columns, folds near the window's
        // edges: inside the window the rows are the whole wrap's rows,
        // outside one per visible line; every row maps back to itself.
        use text3_core::folding::FoldMap;
        let text: String = (0..120)
            .map(|i| format!("{}\n", "ab cd ".repeat(i * 7 % 8)))
            .collect();
        let rope = ropey::Rope::from_str(&text);
        let rev = text3_core::Revision::fresh();
        for folds in [
            FoldMap::default(),
            FoldMap::new(vec![3..6, 40..44, 49..52, 70..75]),
            FoldMap::new(std::iter::once(1..60).collect()),
        ] {
            let full = text3_core::wrap::RowMap::build(&rope, &folds, 7);
            for anchor in [0, 2, 30, 45, 50, 60, 72, 119, 120] {
                let Some(w) = Window::new(&rope, rev, folds.clone(), 7, 4, anchor, 5) else {
                    panic!("no window at {anchor}");
                };
                assert!(!folds.is_hidden(w.start), "starts on a visible line");
                assert!(w.start <= anchor.min(119) && anchor.min(119) < w.end.max(1));
                let rows = Rows::Partial(Arc::new(w));
                let Rows::Partial(w) = &rows else {
                    unreachable!()
                };
                let shift = full.row_of(w.start, 0) - w.base;
                for line in w.start..w.end {
                    for col in [0, 3, 7, 20] {
                        assert_eq!(
                            rows.row_of(line, col) + shift,
                            full.row_of(line, col),
                            "{anchor}: {line}:{col}"
                        );
                    }
                }
                for r in 0..rows.count() {
                    let seg = rows.at(r);
                    assert!(!folds.is_hidden(seg.line), "{anchor}: row {r}");
                    assert_eq!(rows.row_of(seg.line, seg.start), r, "{anchor}: row {r}");
                }
                for line in 0..rope.len_lines() {
                    let r = rows.row_of(line, 0);
                    assert!(r < rows.count(), "{anchor}: line {line}");
                    let shown = rows.at(r).line;
                    assert!(
                        shown == line || (folds.is_hidden(line) && shown < line),
                        "{anchor}: line {line} at row {r} shows {shown}"
                    );
                }
            }
        }
    }

    /// #312 review: a wrap no longer wanted (the width changed while it
    /// was running, as in a window drag) is told to stop; the one for the
    /// new width is not.
    #[test]
    fn a_replaced_wrap_job_is_cancelled() {
        let mut p = Probe::held(&large_wrapped_text());
        p.settle();
        let first = p.view.wrap_job.as_ref().expect("a wrap job").cancel.clone();
        assert!(!first.load(std::sync::atomic::Ordering::Relaxed));
        p.size.x -= 200.0;
        p.settle();
        let second = p.view.wrap_job.as_ref().expect("a new job").cancel.clone();
        assert!(
            first.load(std::sync::atomic::Ordering::Relaxed),
            "old job told"
        );
        assert!(
            !second.load(std::sync::atomic::Ordering::Relaxed),
            "new job runs"
        );
        drop(finish_wrap(&mut p));
    }

    #[test]
    fn a_large_file_shows_wrapped_rows_before_its_wrap_is_done() {
        // #547: the lines in view are wrapped at once; the whole file's
        // rows come from a thread.
        let mut p = Probe::held(&large_wrapped_text());
        let out = p.settle();
        assert!(wrapped_rows(&p).is_none(), "held");
        let rows = wrapped_on_screen(&out);
        assert!(rows[0].starts_with("L00000 word"), "{rows:?}");
        // Home and End go to the display row's edges there too.
        p.place(3, 0);
        p.key(Key::ArrowDown, NONE);
        let row_start = p.head();
        assert_eq!(p.line_col().0, 3, "the line's second row");
        p.key(Key::End, NONE);
        assert_eq!(p.line_col().0, 3, "same line");
        assert!(p.head() > row_start, "row end");
        assert!(p.line_col().1 < 200, "not the line end: {:?}", p.line_col());
        let out = p.key(Key::Home, NONE);
        assert_eq!(p.head(), row_start);
        let before = drawn_rows(&out);
        let out = finish_wrap(&mut p);
        assert_eq!(drawn_rows(&out), before);
    }

    #[test]
    fn caret_and_view_stay_put_when_the_wrap_arrives() {
        let mut p = Probe::held(&large_wrapped_text());
        // Far down, caret in view: the caret keeps its place on screen.
        p.place(5000, 120);
        assert!(p.view.caret_shown);
        let y = p.caret_y();
        let out = p.frame(Vec::new());
        let before = wrapped_on_screen(&out);
        let out = finish_wrap(&mut p);
        assert_eq!(p.line_col(), (5000, 120));
        assert!(p.view.caret_shown);
        assert!(
            (p.caret_y() - y).abs() < 0.5,
            "caret moved: {y} -> {}",
            p.caret_y()
        );
        assert_eq!(drawn_rows(&out), before, "same rows on screen");

        // Caret scrolled out of view: the top row stays.
        let mut p = Probe::held(&large_wrapped_text());
        p.place(6000, 0);
        for _ in 0..5 {
            p.frame(wheel(-700.0));
        }
        let out = p.settle();
        assert!(!p.view.caret_shown, "scrolled away from the caret");
        let before = wrapped_on_screen(&out);
        let top = p.view.scroll_top();
        let out = finish_wrap(&mut p);
        let after = drawn_rows(&out);
        assert_eq!(after[0], before[0], "top row");
        assert_eq!(after, before);
        assert!(
            p.view.scroll_top() > top,
            "rows above the view now count in full"
        );
        // And then the window rests: no frame asked for.
        let out = p.settle();
        let delay = out.viewport_output[&egui::ViewportId::ROOT].repaint_delay;
        assert_eq!(delay, std::time::Duration::MAX, "still repainting");
    }

    #[test]
    fn home_and_end_with_carets_in_and_out_of_the_window_while_wrapping() {
        // #547 review: the primary caret in the wrapped window goes to its
        // display row's edge, a caret far outside it to its line's.
        let mut p = Probe::held(&large_wrapped_text());
        p.settle();
        let rope = p.editor.document().rope().clone();
        let far = rope.line_to_char(8000) + 100;
        let near = rope.line_to_char(3) + 120;
        p.editor
            .execute(Command::SetSelections(vec![(far, far), (near, near)]));
        p.settle();
        assert_eq!(p.head(), near, "primary");
        let heads =
            |p: &Probe| -> Vec<usize> { p.editor.selections().iter().map(|s| s.head).collect() };
        p.key(Key::End, NONE);
        let end = heads(&p);
        assert!(end.contains(&line_content_end(&rope, 8000)), "{end:?}");
        let row_end = *end.iter().find(|&&h| h < far).unwrap();
        assert!(
            row_end > near && row_end < line_content_end(&rope, 3),
            "display row end: {row_end}"
        );
        p.key(Key::Home, NONE);
        let home = heads(&p);
        assert!(home.contains(&rope.line_to_char(8000)), "{home:?}");
        let row_start = *home.iter().find(|&&h| h < far).unwrap();
        assert!(
            row_start > rope.line_to_char(3) && row_start <= near,
            "display row start: {row_start}"
        );
        assert!(wrapped_rows(&p).is_none(), "still held");
    }

    #[test]
    fn go_to_line_and_page_down_before_the_wrap_is_done() {
        let mut p = Probe::held(&large_wrapped_text());
        p.settle();
        p.editor.go_to(7000, 0);
        p.view.reveal();
        let out = p.settle();
        assert!(p.view.caret_shown, "Go to line shows the line");
        let rows = wrapped_on_screen(&out);
        assert!(rows.iter().any(|r| r.starts_with("L07000 ")), "{rows:?}");
        // Page Down moves by display rows, the caret stays in view.
        let k = page_step();
        p.key(Key::PageDown, NONE);
        assert!(p.view.caret_shown);
        let (line, col) = p.line_col();
        assert!(line > 7000 && line < 7000 + k, "{line}:{col}");
        let y = p.caret_y();
        let at = p.line_col();
        finish_wrap(&mut p);
        assert_eq!(p.line_col(), at);
        assert!(p.view.caret_shown);
        assert!((p.caret_y() - y).abs() < 0.5);
        // The same Page Down from the same place with all rows built.
        let mut q = Probe::new(&large_wrapped_text(), true, SCREEN);
        while wrapped_rows(&q).is_none() {
            std::thread::sleep(std::time::Duration::from_millis(5));
            q.frame(Vec::new());
        }
        q.place(7000, 0);
        q.key(Key::PageDown, NONE);
        assert_eq!(q.line_col(), at);
    }

    #[test]
    fn edits_while_a_large_file_is_wrapped_end_in_the_same_rows() {
        let mut p = Probe::held(&large_wrapped_text());
        p.place(2000, 10);
        for (i, t) in ["typed ", "more words ", "\n", "x"]
            .iter()
            .cycle()
            .take(40)
            .enumerate()
        {
            p.frame(vec![Event::Text(t.repeat(1 + i % 3))]);
            if i % 7 == 0 {
                p.key(Key::Backspace, NONE);
            }
        }
        let out = p.frame(Vec::new());
        wrapped_on_screen(&out);
        assert!(p.view.caret_shown);
        let y = p.caret_y();
        let at = p.head();
        finish_wrap(&mut p);
        // The thread's rows (for the text as it was) were brought up to
        // date with the edits: the same as wrapping the text now.
        let c = p.view.wrap_cache.as_ref().unwrap();
        let fresh = text3_core::wrap::RowMap::build(p.editor.document().rope(), &c.folds, c.cols);
        assert_eq!(*c.map, fresh);
        assert_eq!(p.head(), at);
        assert!((p.caret_y() - y).abs() < 0.5);
        // And typing goes on in place.
        p.frame(vec![Event::Text("end".into())]);
        let c = p.view.wrap_cache.as_ref().unwrap();
        assert_eq!(c.rev, p.editor.document().revision());
    }

    /// Typing near the start of a wrapped line of a megabyte of minified
    /// JSON (every edit moves every later row): each frame wraps only
    /// around the edit and a part of the rest, the caret stays put, and
    /// once idle the rows are a full wrap's (#633).
    #[test]
    fn typing_in_a_huge_minified_line_finishes_its_rows() {
        let mut json = String::from("[");
        let mut n = 0;
        while json.len() < 1 << 20 {
            json.push_str(&format!("{{\"id\":{n},\"name\":\"item{n}\"}},"));
            n += 1;
        }
        json.push_str("{}]\n");
        let mut p = Probe::new(&json, true, SCREEN);
        p.frame(Vec::new());
        p.place(0, 30);
        p.frame(Vec::new());
        let y = p.caret_y();
        for k in 0..10 {
            p.frame(vec![Event::Text(char::from(b'a' + k).to_string())]);
            let c = p.view.wrap_cache.as_ref().unwrap();
            assert_eq!(
                c.rev,
                p.editor.document().revision(),
                "rows not updated in place"
            );
            assert!(
                c.map.is_pending(),
                "the rest of the line was wrapped at once"
            );
        }
        assert!(
            (p.caret_y() - y).abs() < 0.5,
            "the caret moved down a row or more"
        );
        let mut frames = 0;
        while p.view.wrap_cache.as_ref().unwrap().map.is_pending() {
            p.frame(Vec::new());
            frames += 1;
            assert!(frames < 100);
        }
        let c = p.view.wrap_cache.as_ref().unwrap();
        let fresh = text3_core::wrap::RowMap::build(p.editor.document().rope(), &c.folds, c.cols);
        assert_eq!(*c.map, fresh);
    }

    #[test]
    fn page_keys_skip_folded_lines_with_and_without_wrapping() {
        let k = page_step();
        let mut text = String::from("block:\n");
        for _ in 0..40 {
            text.push_str("    folded\n");
        }
        text.push_str(&numbered_lines(200));
        for wrap in [false, true] {
            let mut p = Probe::new(&text, wrap, SCREEN);
            assert!(p.editor.toggle_fold(0, 4));
            p.frame(Vec::new());
            p.key(Key::PageDown, NONE);
            // Row 1 is line 41, after the 40 hidden lines.
            assert_eq!(p.line_col(), (40 + k, 0), "wrap {wrap}");
            p.key(Key::PageUp, NONE);
            assert_eq!(p.line_col(), (0, 0), "wrap {wrap}");
        }
    }

    /// Every open path drawn (spelling underlines among them), flattened.
    fn drawn_paths(out: &egui::FullOutput) -> Vec<Vec<Pos2>> {
        fn walk(s: &egui::Shape, out: &mut Vec<Vec<Pos2>>) {
            match s {
                egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, out)),
                egui::Shape::Path(p) if !p.closed => out.push(p.points.clone()),
                _ => {}
            }
        }
        let mut paths = Vec::new();
        out.shapes.iter().for_each(|c| walk(&c.shape, &mut paths));
        paths
    }

    /// #743: the underlines were found before the frame's key was typed;
    /// that frame draws them where the words are after it, not a character
    /// (or a line) out of place until the next frame.
    #[test]
    #[allow(clippy::single_range_in_vec_init)] // one underlined word
    fn spelling_underlines_follow_the_key_typed_in_the_same_frame() {
        let mut p = Probe::new("aaa\nbbb wrold\nccc", false, SCREEN);
        p.opts.spelling = vec![8..13];
        let before = drawn_paths(&p.frame(Vec::new()));
        assert!(!before.is_empty(), "an underline is drawn");
        let typed = drawn_paths(&p.frame(vec![Event::Text("x".into())]));
        assert_eq!(
            p.editor.document().rope().to_string(),
            "xaaa\nbbb wrold\nccc"
        );
        // As the next spell check finds it.
        p.opts.spelling = vec![9..14];
        let after = drawn_paths(&p.frame(Vec::new()));
        assert_eq!(typed, after);
        assert_eq!(before, after, "the word did not move on screen");
    }

    /// The underlines a frame draws with `spelling`, without edits.
    fn drawn_with(p: &mut Probe, spelling: Vec<std::ops::Range<usize>>) -> Vec<Vec<Pos2>> {
        p.opts.spelling = spelling;
        drawn_paths(&p.frame(Vec::new()))
    }

    /// #753 review: a key typed at several carets moves each underline by
    /// the characters typed before it.
    #[test]
    fn spelling_underlines_follow_typing_at_several_carets() {
        let mut p = Probe::new("aaa\nbbb wrold\nccc wrold\n", false, SCREEN);
        p.editor.execute(Command::AddCaret { at: 4 });
        p.opts.spelling = vec![8..13, 18..23];
        p.frame(Vec::new());
        let typed = drawn_paths(&p.frame(vec![Event::Text("x".into())]));
        assert_eq!(
            p.editor.document().rope().to_string(),
            "xaaa\nxbbb wrold\nccc wrold\n"
        );
        assert_eq!(typed, drawn_with(&mut p, vec![10..15, 20..25]));
    }

    /// #753 review: a deletion that takes the start of an underlined word
    /// keeps the rest of the underline on the rest of the word.
    #[test]
    #[allow(clippy::single_range_in_vec_init)] // one underlined word
    fn spelling_underlines_follow_a_deletion_into_the_word() {
        let mut p = Probe::new("aaa\nab wrold cd\n", false, SCREEN);
        p.editor.execute(Command::PlaceCaret {
            at: 5,
            extend: false,
        });
        p.editor.execute(Command::PlaceCaret {
            at: 9,
            extend: true,
        });
        p.opts.spelling = vec![7..12];
        p.frame(Vec::new());
        let deleted = drawn_paths(&p.frame(vec![key_event(Key::Backspace, NONE)]));
        assert_eq!(p.editor.document().rope().to_string(), "aaa\naold cd\n");
        assert_eq!(deleted, drawn_with(&mut p, vec![5..8]));
    }

    /// #753 review: typing and undoing (and redoing) in one frame maps the
    /// underlines through every step.
    #[test]
    #[allow(clippy::single_range_in_vec_init)] // one underlined word
    fn spelling_underlines_follow_undo_and_redo_in_the_same_frame() {
        let mut p = Probe::new("aaa\nbbb wrold\nccc", false, SCREEN);
        p.opts.spelling = vec![8..13];
        let before = drawn_paths(&p.frame(Vec::new()));
        let undone = drawn_paths(&p.frame(vec![
            Event::Text("x".into()),
            key_event(Key::Z, egui::Modifiers::COMMAND),
        ]));
        assert_eq!(
            p.editor.document().rope().to_string(),
            "aaa\nbbb wrold\nccc"
        );
        assert_eq!(undone, before);
        let redone = drawn_paths(&p.frame(vec![key_event(
            Key::Z,
            egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
        )]));
        assert_eq!(
            p.editor.document().rope().to_string(),
            "xaaa\nbbb wrold\nccc"
        );
        assert_eq!(redone, drawn_with(&mut p, vec![9..14]));
    }

    /// The text of every row drawn, top to bottom (line numbers and fold
    /// markers in the gutter left out).
    fn drawn_rows(out: &egui::FullOutput) -> Vec<String> {
        out.shapes
            .iter()
            .filter_map(|c| match &c.shape {
                egui::Shape::Text(t) => Some(t.galley.text().to_owned()),
                _ => None,
            })
            .filter(|t| {
                !t.is_empty() && !t.chars().all(|c| c.is_ascii_digit()) && t != "▸" && t != "▾"
            })
            .collect()
    }

    #[test]
    fn rows_show_each_lines_text_over_mixed_breaks_folds_and_wrapping() {
        // #311: the rows' lines are read one after the other; every kind
        // of line break, a fold longer than the walk skips and the wrapped
        // rows of one line must still show each line's own text.
        let mut text = String::from("crlf\r\ncr\rlf\nblock:\r\n");
        for i in 0..40 {
            text.push_str(&format!("    hidden {i}\r\n"));
        }
        text.push_str("after\u{2028}sep\n");
        let long = "long ".repeat(40);
        text.push_str(&long);
        text.push_str("\r\nend");
        let head = ["crlf", "cr", "lf", "block:", "…", "after", "sep"];
        for wrap in [false, true] {
            let mut p = Probe::new(&text, wrap, SCREEN);
            assert!(p.editor.toggle_fold(3, 4));
            let rows = drawn_rows(&p.settle());
            assert_eq!(rows[..head.len()], head, "wrap {wrap}");
            assert_eq!(rows.last().map(String::as_str), Some("end"), "wrap {wrap}");
            let middle = &rows[head.len()..rows.len() - 1];
            assert_eq!(middle.concat(), long, "wrap {wrap}");
            assert_eq!(middle.len() > 1, wrap, "{middle:?}");
        }
    }

    #[test]
    fn goals_are_dropped_when_carets_merge() {
        let k = page_step();
        for wrap in [true, false] {
            let mut p = Probe::new(&numbered_lines(100), wrap, SCREEN);
            let rope = p.editor.document().rope().clone();
            let at = |line: usize, col: usize| rope.line_to_char(line) + col;
            p.editor.execute(Command::SetSelections(vec![
                (at(0, 3), at(0, 3)),
                (at(0, 5), at(0, 5)),
                (at(60, 15), at(60, 15)),
            ]));
            // The two carets on the first row merge at the start.
            p.key(Key::ArrowUp, NONE);
            assert_eq!(p.pairs(), vec![(0, 0), (at(59, 15), at(59, 15))]);
            p.key(Key::ArrowUp, NONE);
            assert_eq!(p.line_col(), (58, 15), "wrap {wrap}");
            p.key(Key::PageUp, NONE);
            assert_eq!(p.line_col(), (58 - k, 15), "wrap {wrap}");
            // And the same when a page move merges them.
            p.editor.execute(Command::SetSelections(vec![
                (at(0, 3), at(0, 3)),
                (at(0, 5), at(0, 5)),
                (at(60, 15), at(60, 15)),
            ]));
            p.key(Key::PageUp, NONE);
            assert_eq!(p.line_col(), (60 - k, 15), "wrap {wrap}");
            assert_eq!(p.editor.selections().len(), 2);
            p.key(Key::PageUp, NONE);
            assert_eq!(p.line_col(), (60 - 2 * k, 15), "wrap {wrap}");
            p.key(Key::ArrowUp, NONE);
            assert_eq!(p.line_col(), (59 - 2 * k, 15), "wrap {wrap}");
        }
    }

    #[test]
    fn page_and_arrow_keys_share_one_goal_column() {
        let k = page_step();
        let text: Vec<String> = (0..300)
            .map(|i| {
                if i == 50 + k {
                    "ab".to_owned()
                } else {
                    format!("line {i:03} abcdefgh")
                }
            })
            .collect();
        let text = text.join("\n");
        for wrap in [false, true] {
            let mut p = Probe::new(&text, wrap, SCREEN);
            p.place(50, 10);
            p.key(Key::PageDown, NONE);
            assert_eq!(p.line_col(), (50 + k, 2), "wrap {wrap}");
            p.key(Key::ArrowDown, NONE);
            assert_eq!(p.line_col(), (51 + k, 10), "wrap {wrap}");
            // The other way round: an arrow into the short line, then a page.
            p.place(49 + k, 10);
            p.key(Key::ArrowDown, NONE);
            assert_eq!(p.line_col(), (50 + k, 2), "wrap {wrap}");
            p.key(Key::PageDown, NONE);
            assert_eq!(p.line_col(), (50 + 2 * k, 10), "wrap {wrap}");
            p.key(Key::ArrowUp, NONE);
            p.key(Key::PageUp, NONE);
            assert_eq!(p.line_col(), (49 + k, 10), "wrap {wrap}");
        }
    }

    #[test]
    fn recorded_page_moves_count_the_lines_crossed_over_folds() {
        let k = page_step();
        let mut text = String::from("block:\n");
        for _ in 0..40 {
            text.push_str("    folded\n");
        }
        text.push_str(&numbered_lines(200));
        for wrap in [false, true] {
            let mut p = Probe::new(&text, wrap, SCREEN);
            assert!(p.editor.toggle_fold(0, 4));
            p.frame(Vec::new());
            p.editor.start_recording();
            p.key(Key::PageDown, NONE);
            let steps = p.editor.stop_recording();
            assert_eq!(p.line_col(), (40 + k, 0), "wrap {wrap}");
            assert!(p.editor.is_folded(0), "the fold stays closed");
            assert_eq!(
                steps,
                vec![Command::Page {
                    down: true,
                    extend: false,
                    lines: 40 + k
                }]
            );
            let mut replay = Editor::new();
            replay.execute(Command::Insert(text.clone()));
            replay.go_to(0, 0);
            replay.play(&steps);
            assert_eq!(
                replay.selections().primary(),
                p.editor.selections().primary()
            );
        }
    }

    #[test]
    fn page_keys_move_one_row_in_a_view_shorter_than_two_rows() {
        // A scroll area is at least 64 points tall; 48 pt text leaves room
        // for one row only.
        let mut p = Probe::new(&numbered_lines(50), false, vec2(600.0, 20.0));
        p.opts.font_size = 48.0;
        p.settle();
        p.key(Key::PageDown, NONE);
        assert_eq!(p.line_col(), (1, 0));
        p.key(Key::PageDown, NONE);
        assert_eq!(p.line_col(), (2, 0));
        p.key(Key::PageUp, NONE);
        assert_eq!(p.line_col(), (1, 0));
    }

    #[test]
    fn page_keys_record_line_moves_that_replay_alike() {
        let k = page_step();
        let text = numbered_lines(300);
        let mut p = Probe::new(&text, true, SCREEN);
        p.place(10, 4);
        p.editor.start_recording();
        p.key(Key::PageDown, egui::Modifiers::SHIFT);
        p.key(Key::PageUp, NONE);
        p.key(Key::PageDown, NONE);
        let steps = p.editor.stop_recording();
        let page = |down, extend| Command::Page {
            down,
            extend,
            lines: k,
        };
        assert_eq!(
            steps,
            vec![page(true, true), page(false, false), page(true, false)]
        );
        assert_eq!(p.line_col(), (10 + k, 4));
        let mut replay = Editor::new();
        replay.execute(Command::Insert(text));
        replay.go_to(10, 4);
        replay.play(&steps);
        assert_eq!(
            replay.selections().primary(),
            p.editor.selections().primary()
        );
    }

    #[test]
    fn page_keys_wait_for_ime_end_column_mode_and_are_consumed() {
        let mut p = Probe::new(&numbered_lines(100), false, SCREEN);
        p.frame(vec![Event::Ime(ImeEvent::Preedit {
            text: "k".into(),
            active_range_chars: None,
        })]);
        p.key(Key::PageDown, NONE);
        assert_eq!(p.head(), 0, "the IME owns navigation keys");
        p.frame(vec![Event::Ime(ImeEvent::Commit(String::new()))]);
        p.frame(vec![column_event(Key::ArrowDown)]);
        assert!(p.view.column_mode.is_some());
        p.frame(vec![key_event(Key::PageDown, NONE)]);
        assert!(p.view.column_mode.is_none());
        assert!(p.line_col().0 > 1);
        let left = p.ctx.input(|i| {
            i.events.iter().any(|e| {
                matches!(
                    e,
                    Event::Key {
                        key: Key::PageDown,
                        ..
                    }
                )
            })
        });
        assert!(!left, "the key event is consumed");
    }

    fn vim_probe(text: &str) -> Probe {
        let mut p = Probe::new(text, false, SCREEN);
        p.opts.vim = Some(VimLabels {
            normal: "Normal mode".into(),
            insert: "Insert mode".into(),
            visual: "Visual mode".into(),
            visual_line: "Visual line mode".into(),
        });
        p.frame(Vec::new());
        p
    }

    /// A typed character: the key press and its text, as egui sends them.
    fn typed(c: char) -> Vec<Event> {
        let key = Key::from_name(&c.to_ascii_uppercase().to_string()).unwrap_or(Key::Space);
        vec![key_event(key, NONE), Event::Text(c.to_string())]
    }

    fn type_str(p: &mut Probe, s: &str) {
        for c in s.chars() {
            p.frame(typed(c));
        }
    }

    #[test]
    fn vim_off_costs_nothing_and_typing_inserts() {
        let mut p = Probe::new("abc", false, SCREEN);
        assert!(p.view.vim.is_none());
        p.frame(typed('x'));
        assert_eq!(p.editor.document().text(), "xabc");
        assert!(p.view.vim_state().is_none());
    }

    #[test]
    fn vim_typing_in_each_mode() {
        use text3_core::vim::Mode;
        let mut p = vim_probe("one two\nthree");
        let mode = |p: &Probe| p.view.vim_state().unwrap().0;
        // Normal: letters are commands, never text.
        assert_eq!(mode(&p), Mode::Normal);
        type_str(&mut p, "w");
        assert_eq!(p.head(), 4);
        // A command that is not supported.
        type_str(&mut p, "K");
        assert_eq!(p.editor.document().text(), "one two\nthree");
        // Enter and Backspace mean nothing in Normal mode.
        p.frame(vec![key_event(Key::Enter, NONE)]);
        p.frame(vec![key_event(Key::Backspace, NONE)]);
        assert_eq!(p.editor.document().text(), "one two\nthree");
        // Insert: typing inserts, Esc returns to Normal.
        type_str(&mut p, "i");
        assert_eq!(mode(&p), Mode::Insert);
        type_str(&mut p, "ab");
        assert_eq!(p.editor.document().text(), "one abtwo\nthree");
        p.frame(vec![key_event(Key::Escape, NONE)]);
        assert_eq!(mode(&p), Mode::Normal);
        // Visual: a selection from the anchor, then d deletes it.
        type_str(&mut p, "0v");
        assert_eq!(mode(&p), Mode::Visual);
        type_str(&mut p, "ld");
        assert_eq!(p.editor.document().text(), "e abtwo\nthree");
        assert_eq!(mode(&p), Mode::Normal);
    }

    #[test]
    fn vim_insert_session_and_command_are_one_undo_step_each() {
        let mut p = vim_probe("abc\n");
        type_str(&mut p, "ixyz");
        p.frame(vec![key_event(Key::Escape, NONE)]);
        type_str(&mut p, "dd");
        assert_eq!(p.editor.document().text(), "");
        type_str(&mut p, "u");
        assert_eq!(p.editor.document().text(), "xyzabc\n");
        type_str(&mut p, "u");
        assert_eq!(p.editor.document().text(), "abc\n");
        // Ctrl+R redoes (the only Ctrl chord the layer takes).
        let ctrl = egui::Modifiers::CTRL;
        p.frame(vec![key_event(Key::R, ctrl)]);
        assert_eq!(p.editor.document().text(), "xyzabc\n");
    }

    #[test]
    fn vim_shows_pending_keys_and_resets_them_on_esc() {
        let mut p = vim_probe("a b c d e f\n");
        type_str(&mut p, "2d");
        assert_eq!(p.view.vim_state().unwrap().1, "2d");
        p.frame(vec![key_event(Key::Escape, NONE)]);
        assert_eq!(p.view.vim_state().unwrap().1, "");
    }

    #[test]
    fn vim_bypasses_chords_and_the_ime() {
        let mut p = vim_probe("abc");
        // Cmd/Ctrl/Alt chords are never the layer's (Ctrl+A is not R).
        for m in [
            egui::Modifiers::COMMAND,
            egui::Modifiers::CTRL,
            egui::Modifiers::ALT,
        ] {
            assert_eq!(
                vim_route(&key_event(Key::A, m), text3_core::vim::Mode::Normal),
                VimRoute::Pass
            );
            assert_eq!(
                vim_route(&key_event(Key::R, m), text3_core::vim::Mode::Insert),
                VimRoute::Pass
            );
        }
        // Composing: the text goes in even in Normal mode, and the
        // layer's state is untouched.
        p.frame(vec![Event::Ime(ImeEvent::Preedit {
            text: "か".into(),
            active_range_chars: None,
        })]);
        p.frame(vec![Event::Text("x".into())]);
        assert_eq!(p.editor.document().text(), "xabc");
        p.frame(vec![Event::Ime(ImeEvent::Commit("か".into()))]);
        assert_eq!(p.editor.document().text(), "xかabc");
        assert_eq!(p.view.vim_state().unwrap().0, text3_core::vim::Mode::Normal);
    }

    #[test]
    fn vim_navigation_keys_and_multi_caret_insert_pass() {
        use text3_core::vim::Mode;
        assert_eq!(
            vim_route(&key_event(Key::ArrowLeft, NONE), Mode::Normal),
            VimRoute::Pass
        );
        assert_eq!(
            vim_route(&key_event(Key::Tab, NONE), Mode::Normal),
            VimRoute::Swallow
        );
        assert_eq!(
            vim_route(&key_event(Key::Tab, NONE), Mode::Insert),
            VimRoute::Pass
        );
        assert_eq!(
            vim_route(&Event::Text("ab".into()), Mode::Insert),
            VimRoute::Pass
        );
        assert_eq!(
            vim_route(&Event::Text("ab".into()), Mode::Normal),
            VimRoute::Swallow
        );
        let mut p = vim_probe("ab\nab");
        type_str(&mut p, "i");
        p.editor
            .execute(Command::SetSelections(vec![(0, 0), (3, 3)]));
        p.frame(typed('z'));
        assert_eq!(
            p.editor.document().text(),
            "zab\nzab",
            "carets type together"
        );
    }

    fn esc(p: &mut Probe) {
        p.frame(vec![key_event(Key::Escape, NONE)]);
    }

    #[test]
    fn vim_macro_plays_until_it_cannot_and_undoes_as_one() {
        use text3_core::vim::{Mode, Notice};
        let mut p = vim_probe("one\ntwo\nthree\nfour");
        // A comma at each line's end, and the next line.
        type_str(&mut p, "qaA,");
        esc(&mut p);
        type_str(&mut p, "jq");
        assert_eq!(p.editor.document().text(), "one,\ntwo\nthree\nfour");
        type_str(&mut p, "99@a");
        assert_eq!(p.editor.document().text(), "one,\ntwo,\nthree,\nfour,");
        assert_eq!(p.view.vim_state().unwrap(), (Mode::Normal, String::new()));
        type_str(&mut p, "u");
        assert_eq!(p.editor.document().text(), "one,\ntwo\nthree\nfour");
        type_str(&mut p, "@b");
        assert_eq!(p.view.vim_notice.take(), Some(Notice::Missing('b')));
        assert_eq!(p.editor.document().text(), "one,\ntwo\nthree\nfour");
    }

    #[test]
    fn vim_macro_calls_others_and_itself() {
        let mut p = vim_probe("ab\nab\nab\nab\nab");
        type_str(&mut p, "qbxq");
        type_str(&mut p, "jqa@bjq");
        assert_eq!(p.editor.document().text(), "b\nb\nab\nab\nab");
        // `c` calls `a`, then itself, to the end of the text.
        type_str(&mut p, "kkqc@a@cq");
        let before = p.editor.document().text();
        assert_eq!(before, "\nb\nab\nab\nab");
        type_str(&mut p, "@c");
        assert_eq!(p.editor.document().text(), "\n\nb\nb\nb");
        type_str(&mut p, "u");
        assert_eq!(p.editor.document().text(), before);
    }

    #[test]
    fn vim_macro_that_never_ends_is_ended() {
        use text3_core::vim::Notice;
        let mut p = vim_probe("a");
        // Twice the text each time.
        type_str(&mut p, "qaggyGPq");
        // A text of one line gets the line ending of the system.
        let before = p.editor.document().text();
        assert_eq!(before.lines().collect::<Vec<_>>(), ["a", "a"]);
        type_str(&mut p, "99999@a");
        assert_eq!(p.view.vim_notice.take(), Some(Notice::Ended));
        type_str(&mut p, "u");
        assert_eq!(p.editor.document().text(), before);
    }

    #[test]
    fn vim_macro_with_a_click_or_an_arrow_key_is_not_kept() {
        use text3_core::vim::Notice;
        let mut p = vim_probe("one two");
        type_str(&mut p, "qax");
        p.frame(vec![key_event(Key::ArrowRight, NONE)]);
        type_str(&mut p, "xq");
        assert_eq!(p.view.vim_notice.take(), Some(Notice::NotKept('a')));
        let text = p.editor.document().text();
        type_str(&mut p, "@a");
        assert_eq!(p.editor.document().text(), text);
        assert_eq!(p.view.vim_notice.take(), Some(Notice::Missing('a')));
        // Undo is a key like the others.
        type_str(&mut p, "qaxuxq@a");
        assert_eq!(p.view.vim_notice.take(), None);
    }

    /// What was typed for a command given up is no part of a macro: played,
    /// it would act on the keys after it.
    #[test]
    fn vim_macro_with_a_command_dropped_on_the_way_is_not_kept() {
        use text3_core::vim::Notice;
        // The focus leaves the editor after the first keys.
        for (first, rest) in [("d", "jq"), ("3", "xq")] {
            let mut p = vim_probe("one\ntwo\nthree");
            type_str(&mut p, "qa");
            type_str(&mut p, first);
            p.view.vim.as_mut().unwrap().vim.reset_pending();
            type_str(&mut p, rest);
            assert_eq!(p.view.vim_notice.take(), Some(Notice::NotKept('a')));
        }
        // Home gives a count up.
        let mut p = vim_probe("one two three");
        type_str(&mut p, "wqav3");
        p.frame(vec![key_event(Key::Home, NONE)]);
        type_str(&mut p, "ldq");
        assert_eq!(p.view.vim_notice.take(), Some(Notice::NotKept('a')));
        // The Insert key is no target of `cf`.
        let mut p = vim_probe("one two three");
        type_str(&mut p, "qacf");
        p.frame(vec![key_event(Key::Insert, NONE)]);
        type_str(&mut p, "wfoo");
        esc(&mut p);
        type_str(&mut p, "q");
        assert_eq!(p.editor.document().text(), "one two three");
        assert_eq!(p.view.vim_notice.take(), Some(Notice::NotKept('a')));
    }

    #[test]
    fn vim_macro_with_an_undo_in_it_undoes_as_one() {
        let mut p = vim_probe("abcdefgh");
        type_str(&mut p, "xqbuxxq");
        assert_eq!(p.editor.document().text(), "cdefgh");
        type_str(&mut p, "x");
        assert_eq!(p.editor.document().text(), "defgh");
        type_str(&mut p, "@b");
        assert_eq!(p.editor.document().text(), "efgh");
        type_str(&mut p, "u");
        assert_eq!(p.editor.document().text(), "cdefgh");
    }

    #[test]
    fn vim_macro_types_the_brackets_it_was_typed_with() {
        let mut p = pairing(vim_probe("\n\n"));
        type_str(&mut p, "qai(x)");
        esc(&mut p);
        type_str(&mut p, "jq");
        assert_eq!(p.editor.document().text(), "(x)\n\n");
        type_str(&mut p, "0@a");
        assert_eq!(p.editor.document().text(), "(x)\n(x)\n");
    }

    fn pairing(mut p: Probe) -> Probe {
        p.opts.pairs = Some(text3_app::pairs::PairRules {
            language: text3_language::Lang::C.into(),
            spans_at: Some(p.editor.document().revision()),
        });
        p
    }

    fn at_caret(p: &Probe) -> String {
        let mut text = p.editor.document().text();
        text.insert(p.editor.selections().primary().head, '|');
        text
    }

    #[test]
    fn typed_brackets_close_but_pasted_and_composed_ones_do_not() {
        let mut p = pairing(Probe::new("", false, SCREEN));
        type_str(&mut p, "f(a[");
        assert_eq!(at_caret(&p), "f(a[|])");
        p.frame(vec![key_event(Key::Backspace, NONE)]);
        type_str(&mut p, ")");
        assert_eq!(at_caret(&p), "f(a)|");
        // Away and back within one frame: it is no longer Text³'s.
        type_str(&mut p, "(");
        p.frame(vec![
            key_event(Key::ArrowRight, NONE),
            key_event(Key::ArrowLeft, NONE),
            Event::Text(")".into()),
        ]);
        assert_eq!(at_caret(&p), "f(a)()|)");
        for event in [
            Event::Paste("(".into()),
            Event::Ime(ImeEvent::Commit("\"".into())),
            Event::Text("((".into()),
        ] {
            let mut p = pairing(Probe::new("", false, SCREEN));
            p.frame(vec![event]);
            assert_eq!(p.editor.document().len_chars(), at_caret(&p).len() - 1);
            assert!(at_caret(&p).ends_with('|'));
        }
        // Off.
        let mut p = Probe::new("", false, SCREEN);
        type_str(&mut p, "(");
        assert_eq!(at_caret(&p), "(|");
    }

    #[test]
    fn vim_insert_mode_pairs_and_repeats_what_was_typed() {
        let mut p = pairing(vim_probe("\n\n"));
        type_str(&mut p, "(\"");
        assert_eq!(p.editor.document().text(), "\n\n", "Normal mode commands");
        p.frame(vec![key_event(Key::Escape, NONE)]);
        p.place(0, 0);
        type_str(&mut p, "if(a)");
        assert_eq!(at_caret(&p), "f(a)|\n\n");
        p.frame(vec![key_event(Key::Escape, NONE)]);
        type_str(&mut p, "j.");
        assert_eq!(p.editor.document().text(), "f(a)\nf(a)\n");
        type_str(&mut p, "uu");
        assert_eq!(p.editor.document().text(), "\n\n", "one step each");
        // Backspace between the two, and a count, which repeats inside.
        type_str(&mut p, "i(");
        assert_eq!(p.editor.document().text().trim_end(), "()");
        p.frame(vec![key_event(Key::Backspace, NONE)]);
        assert_eq!(p.editor.document().text(), "\n\n");
        p.frame(vec![key_event(Key::Escape, NONE)]);
        type_str(&mut p, "3i(");
        p.frame(vec![key_event(Key::Escape, NONE)]);
        assert_eq!(p.editor.document().text().trim_end(), "(((");
        // Typed over in another Insert session: still one step.
        let mut p = pairing(vim_probe(""));
        type_str(&mut p, "if(a");
        p.frame(vec![key_event(Key::Escape, NONE)]);
        type_str(&mut p, "a)");
        assert_eq!(at_caret(&p), "f(a)|");
        p.frame(vec![key_event(Key::Escape, NONE)]);
        type_str(&mut p, "u");
        assert_eq!(p.editor.document().text(), "f(a)");
        type_str(&mut p, "u");
        assert_eq!(p.editor.document().text(), "");
    }

    #[test]
    fn typed_tags_close_but_pasted_ones_do_not_and_vim_repeats_them() {
        let html = |mut p: Probe| {
            p.opts.pairs = Some(text3_app::pairs::PairRules {
                language: text3_language::Lang::Html.into(),
                spans_at: Some(p.editor.document().revision()),
            });
            p
        };
        let mut p = html(Probe::new("", false, SCREEN));
        type_str(&mut p, "<b>x");
        assert_eq!(at_caret(&p), "<b>x|</b>");
        let mut p = html(Probe::new("<b", false, SCREEN));
        p.place(0, 2);
        p.frame(vec![Event::Paste(">".into())]);
        assert_eq!(at_caret(&p), "<b>|");
        // Vim: `.` repeats what was typed, as with brackets, and the tag
        // is part of the one undo step.
        let mut p = html(vim_probe("\n\n"));
        p.place(0, 0);
        type_str(&mut p, "i<b>x");
        assert_eq!(at_caret(&p), "<b>x|</b>\n\n");
        p.frame(vec![key_event(Key::Escape, NONE)]);
        type_str(&mut p, "j0.");
        assert_eq!(p.editor.document().text(), "<b>x</b>\n<b>x\n");
        type_str(&mut p, "uu");
        assert_eq!(p.editor.document().text(), "\n\n");
    }

    #[test]
    fn vim_mode_is_announced_politely_and_turning_off_drops_the_layer() {
        let mut p = vim_probe("abc");
        let find = |out: &egui::FullOutput| {
            out.platform_output.accesskit_update.as_ref().and_then(|u| {
                u.nodes
                    .iter()
                    .find(|(_, n)| {
                        n.label() == Some("Normal mode") || n.label() == Some("Insert mode")
                    })
                    .map(|(_, n)| (n.label().unwrap().to_owned(), n.live()))
            })
        };
        let out = p.frame(Vec::new());
        assert_eq!(
            find(&out),
            Some(("Normal mode".into(), Some(egui::accesskit::Live::Polite)))
        );
        let out = p.frame(typed('i'));
        let out2 = p.frame(Vec::new());
        assert!(find(&out).is_some() || find(&out2).is_some());
        assert_eq!(find(&out2).unwrap().0, "Insert mode");
        p.opts.vim = None;
        p.frame(Vec::new());
        assert!(p.view.vim.is_none());
        p.frame(typed('x'));
        assert!(p.editor.document().text().contains('x'));
    }

    #[test]
    fn vim_visual_selection_is_inclusive_so_copy_matches_y() {
        let mut p = vim_probe("abcdef\nxy\nz");
        type_str(&mut p, "vlll");
        assert_eq!(p.editor.copy().as_deref(), Some("abcd"));
        // Cmd+C is the editor's copy of that selection.
        p.frame(vec![Event::Copy]);
        assert_eq!(p.editor.copy().as_deref(), Some("abcd"));
        // Moving on keeps the layer's head, not the selection's end.
        type_str(&mut p, "h");
        assert_eq!(p.editor.copy().as_deref(), Some("abc"));
        type_str(&mut p, "y");
        assert_eq!(p.editor.copy().as_deref(), Some("abcdef\n"));
        assert_eq!(p.head(), 0);
    }

    #[test]
    fn clipboard_events_distinguish_line_copy_from_plain_paste() {
        let mut p = Probe::new("alpha\nbeta", false, SCREEN);
        p.place(0, 2);
        p.frame(vec![Event::Copy]);
        assert!(is_line_paste(&p.ctx, "alpha\n"));
        p.place(1, 2);
        p.frame(vec![Event::Paste("alpha\n".into())]);
        assert_eq!(p.editor.document().text(), "alpha\nalpha\nbeta");
        assert_eq!(p.line_col(), (2, 2));

        mark_line_copy(&p.ctx, None);
        p.frame(vec![Event::Paste("other\n".into())]);
        assert_eq!(p.editor.document().text(), "alpha\nalpha\nbeother\nta");
    }

    #[test]
    fn middle_click_pastes_at_pointer_as_one_edit_without_copying() {
        let mut p = Probe::new("abcd", false, SCREEN);
        p.place(0, 2);
        let at = pos2(p.caret_x(), p.caret_y() + 5.0);
        p.place(0, 0);
        // The middle button itself does not focus a text widget. Start
        // without focus to exercise the event's positional route.
        p.ctx
            .memory_mut(|m| m.surrender_focus(p.view.widget_id.unwrap()));
        let out = p.frame_keeping_focus(vec![
            Event::PointerMoved(at),
            Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Middle,
                pressed: true,
                modifiers: NONE,
            },
            Event::MiddleClickPaste {
                pos: at,
                text: "X".into(),
            },
        ]);
        assert_eq!(p.editor.document().text(), "abXcd");
        assert_eq!(p.head(), 3);
        assert!(
            out.platform_output
                .commands
                .iter()
                .all(|c| !matches!(c, egui::OutputCommand::CopyText(_)))
        );
        p.editor.execute(Command::Undo);
        assert_eq!(p.editor.document().text(), "abcd");
        p.editor.execute(Command::Undo);
        assert_eq!(p.editor.document().text(), "");
    }

    #[test]
    fn middle_click_pastes_visible_text_at_right_edge_without_vertical_scrollbar() {
        let original = "a".repeat(150);
        let mut p = Probe::new(&original, false, SCREEN);
        let at = pos2(SCREEN.x - 5.0, p.caret_y() + 5.0);
        p.frame(vec![
            Event::PointerMoved(at),
            Event::MiddleClickPaste {
                pos: at,
                text: "X".into(),
            },
        ]);
        assert_eq!(p.editor.document().len_chars(), original.len() + 1);
        assert!(p.editor.document().text().contains('X'));
        p.editor.execute(Command::Undo);
        assert_eq!(p.editor.document().text(), original);
    }

    #[test]
    fn primary_utf8_crlf_middle_paste_round_trips_through_undo_and_redo() {
        let selected = "é🙂\r\n界";
        let mut source = Probe::new(selected, false, SCREEN);
        source.editor.set_selection(0, selected.chars().count());
        let out = source.frame(Vec::new());
        let offered = out
            .platform_output
            .commands
            .into_iter()
            .find_map(|command| match command {
                egui::OutputCommand::TextSelectionSettled(text) => Some(text),
                _ => None,
            })
            .unwrap();
        assert_eq!(offered.as_bytes(), selected.as_bytes());

        let original = "αβ\r\nγδ";
        let expected = "αé🙂\r\n界β\r\nγδ";
        let mut target = Probe::new(original, false, SCREEN);
        target.place(0, 1);
        let at = pos2(target.caret_x(), target.caret_y() + 5.0);
        target.frame(vec![
            Event::PointerMoved(at),
            Event::MiddleClickPaste {
                pos: at,
                text: offered,
            },
        ]);
        assert_eq!(
            target.editor.document().text().as_bytes(),
            expected.as_bytes()
        );
        target.editor.execute(Command::Undo);
        assert_eq!(
            target.editor.document().text().as_bytes(),
            original.as_bytes()
        );
        target.editor.execute(Command::Redo);
        assert_eq!(
            target.editor.document().text().as_bytes(),
            expected.as_bytes()
        );
    }

    #[test]
    fn middle_click_outside_editor_or_on_read_only_text_does_nothing() {
        let mut p = Probe::new("abcd", false, SCREEN);
        let outside = pos2(-10.0, -10.0);
        p.frame(vec![Event::MiddleClickPaste {
            pos: outside,
            text: "X".into(),
        }]);
        assert_eq!(p.editor.document().text(), "abcd");
        p.editor.set_read_only(true);
        let at = pos2(p.caret_x(), p.caret_y() + 5.0);
        p.frame(vec![
            Event::PointerMoved(at),
            Event::MiddleClickPaste {
                pos: at,
                text: "X".into(),
            },
        ]);
        assert_eq!(p.editor.document().text(), "abcd");
        assert_eq!(p.head(), 0);
    }

    #[test]
    fn middle_click_behind_a_dialog_does_not_edit() {
        let mut p = Probe::new("abcd", false, SCREEN);
        let at = pos2(p.caret_x(), p.caret_y() + 5.0);
        p.frame_enabled(
            vec![
                Event::PointerMoved(at),
                Event::MiddleClickPaste {
                    pos: at,
                    text: "X".into(),
                },
            ],
            false,
        );
        assert_eq!(p.editor.document().text(), "abcd");
        assert_eq!(p.head(), 0);
    }

    #[test]
    fn middle_click_on_minimap_does_not_edit() {
        let mut p = Probe::new(&numbered_lines(300), false, SCREEN);
        p.opts.minimap = true;
        p.settle();
        let at = pos2(SCREEN.x - 50.0, 100.0);
        let before = p.editor.document().text();
        p.frame(vec![
            Event::PointerMoved(at),
            Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Middle,
                pressed: true,
                modifiers: NONE,
            },
            Event::MiddleClickPaste {
                pos: at,
                text: "X".into(),
            },
        ]);
        assert_eq!(p.editor.document().text(), before);
    }

    #[test]
    fn middle_click_on_minimap_without_scrollbar_does_not_edit() {
        let original = "a".repeat(150);
        let mut p = Probe::new(&original, false, SCREEN);
        p.opts.minimap = true;
        p.settle();
        // The left edge of the strip remains offset from the visible
        // boundary even while no vertical scrollbar is needed.
        let at = pos2(SCREEN.x - MINI_W - 5.0, 100.0);
        p.frame(vec![
            Event::PointerMoved(at),
            Event::MiddleClickPaste {
                pos: at,
                text: "X".into(),
            },
        ]);
        assert_eq!(p.editor.document().text(), original);
    }

    #[test]
    fn primary_selection_is_offered_only_after_it_settles() {
        let mut p = Probe::new("alpha beta", false, SCREEN);
        let selected = |out: egui::FullOutput| {
            assert!(
                out.platform_output
                    .commands
                    .iter()
                    .all(|c| !matches!(c, egui::OutputCommand::CopyText(_)))
            );
            out.platform_output
                .commands
                .into_iter()
                .filter_map(|c| match c {
                    egui::OutputCommand::TextSelectionSettled(text) => Some(text),
                    _ => None,
                })
                .collect::<Vec<_>>()
        };
        p.place(0, 5);
        let end = pos2(p.caret_x(), p.caret_y() + 5.0);
        p.place(0, 0);
        let at = pos2(p.caret_x(), p.caret_y() + 5.0);
        p.frame(vec![
            Event::PointerMoved(at),
            Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: NONE,
            },
        ]);
        p.frame(vec![Event::PointerMoved(end)]);
        p.frame(vec![Event::PointerMoved(end)]);
        p.editor.set_selection(0, 5);
        assert!(selected(p.frame(Vec::new())).is_empty(), "while held");
        assert!(
            selected(p.frame(Vec::new())).is_empty(),
            "no drag-frame copy"
        );
        assert_eq!(
            selected(p.frame(vec![Event::PointerButton {
                pos: end,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: NONE,
            }])),
            ["alpha"]
        );
        assert!(selected(p.frame(Vec::new())).is_empty(), "only once");
        p.editor.set_selection(6, 10);
        assert_eq!(
            selected(p.frame(Vec::new())),
            ["beta"],
            "keyboard selection"
        );
        assert!(selected(p.frame(Vec::new())).is_empty());
        p.editor.set_read_only(true);
        p.editor.set_selection(0, 5);
        assert_eq!(selected(p.frame(Vec::new())), ["alpha"]);
    }

    #[test]
    fn oversized_primary_selection_clears_the_previous_offer() {
        let mut p = Probe::new("small", false, SCREEN);
        p.editor.set_selection(0, 5);
        let offered = |out: egui::FullOutput| {
            out.platform_output
                .commands
                .into_iter()
                .find_map(|command| match command {
                    egui::OutputCommand::TextSelectionSettled(text) => Some(text),
                    _ => None,
                })
        };
        assert_eq!(offered(p.frame(Vec::new())).as_deref(), Some("small"));

        let large = "🙂".repeat(1024 * 1024 / 4 + 1);
        p.editor = Editor::new();
        p.editor.execute(Command::Insert(large));
        p.editor.set_selection(0, p.editor.document().len_chars());
        assert_eq!(offered(p.frame(Vec::new())).as_deref(), Some(""));
        assert!(offered(p.frame(Vec::new())).is_none());
    }

    #[test]
    fn two_panes_showing_one_tab_offer_primary_once() {
        let mut p = Probe::new("alpha", false, SCREEN);
        let mut other = EditorView::default();
        let frame = |p: &mut Probe, other: &mut EditorView| {
            p.time += 0.05;
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, p.size)),
                time: Some(p.time),
                ..Default::default()
            };
            let (view, editor, opts) = (&mut p.view, &mut p.editor, &p.opts);
            let mut out = p.ctx.run_ui(input, |ui| {
                ui.columns(2, |cols| {
                    cols[0].push_id((1, 0), |ui| {
                        view.show(ui, editor, "Editor", &[], &[], opts);
                    });
                    cols[1].push_id((1, 1), |ui| {
                        other.show(ui, editor, "Editor", &[], &[], opts);
                    });
                });
            });
            out.textures_delta.clear();
            out
        };
        p.view.request_focus();
        frame(&mut p, &mut other);
        p.editor.set_selection(0, 5);
        let out = frame(&mut p, &mut other);
        assert_eq!(
            out.platform_output
                .commands
                .iter()
                .filter(|c| matches!(c, egui::OutputCommand::TextSelectionSettled(_)))
                .count(),
            1
        );
    }

    fn middle_button(pos: Pos2, pressed: bool, modifiers: egui::Modifiers) -> Event {
        Event::PointerButton {
            pos,
            button: egui::PointerButton::Middle,
            pressed,
            modifiers,
        }
    }

    /// The frame egui-winit makes of a middle press with PRIMARY text.
    fn middle_press(p: &mut Probe, at: Pos2, text: &str, modifiers: egui::Modifiers) {
        p.time += 1.0; // Not a double click with what came before.
        p.frame(vec![
            Event::ModifiersChanged(modifiers),
            Event::PointerMoved(at),
            middle_button(at, true, modifiers),
            Event::MiddleClickPaste {
                pos: at,
                text: text.into(),
            },
        ]);
    }

    /// A caret position on the first line, and its point on screen.
    fn point_at(p: &mut Probe, col: usize) -> Pos2 {
        p.place(0, col);
        let at = pos2(p.caret_x(), p.caret_y() + 5.0);
        p.place(0, 0);
        at
    }

    #[test]
    fn holding_the_middle_button_leaves_the_caret_after_the_paste() {
        let mut p = Probe::new("abcd", false, SCREEN);
        let at = point_at(&mut p, 2);
        middle_press(&mut p, at, "PRIMARY", NONE);
        for _ in 0..40 {
            p.frame(Vec::new());
        }
        p.frame(vec![middle_button(at, false, NONE)]);
        assert_eq!(p.editor.document().text(), "abPRIMARYcd");
        assert_eq!(p.pairs(), [(9, 9)]);
    }

    /// A window that loses the focus may never hear of the middle button's
    /// release: left clicks still work.
    #[test]
    fn left_click_works_while_the_middle_button_is_down() {
        let mut p = Probe::new("abcd", false, SCREEN);
        let at = point_at(&mut p, 2);
        let start = point_at(&mut p, 0);
        middle_press(&mut p, at, "PRIMARY", NONE);
        p.time += 1.0;
        for pressed in [true, false] {
            p.frame(vec![
                Event::PointerMoved(start),
                Event::PointerButton {
                    pos: start,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: NONE,
                },
            ]);
        }
        assert_eq!(p.editor.document().text(), "abPRIMARYcd");
        assert_eq!(p.pairs(), [(0, 0)]);
    }

    #[test]
    fn dragging_the_middle_button_selects_nothing() {
        // Jitter and a longer drag, also with Alt (a column drag).
        let alt = egui::Modifiers::ALT;
        for (dx, dy, mods) in [
            (12.0, 0.0, NONE),
            (-12.0, 0.0, NONE),
            (50.0, 0.0, NONE),
            (60.0, 40.0, alt),
        ] {
            let mut p = Probe::new("abcd\nefgh\nijkl", false, SCREEN);
            let at = point_at(&mut p, 2);
            p.time += 1.0;
            middle_press(&mut p, at, "PRIMARY", mods);
            let to = at + vec2(dx, dy);
            p.frame(vec![Event::PointerMoved(to)]);
            p.frame(Vec::new());
            let out = p.frame(vec![middle_button(to, false, mods)]);
            assert_eq!(p.editor.document().text(), "abPRIMARYcd\nefgh\nijkl");
            assert_eq!(p.pairs(), [(9, 9)], "drag by {dx} {dy}");
            assert!(
                out.platform_output
                    .commands
                    .iter()
                    .all(|c| !matches!(c, egui::OutputCommand::TextSelectionSettled(_)))
            );
        }
    }

    #[test]
    fn middle_click_on_the_horizontal_scroll_bar_does_not_edit() {
        let original = "a".repeat(400);
        let mut p = Probe::new(&original, false, SCREEN);
        p.settle();
        let at = pos2(200.0, SCREEN.y - 3.0);
        middle_press(&mut p, at, "X", NONE);
        assert_eq!(p.editor.document().text(), original);
        assert_eq!(p.head(), 0);
        // Without the bar the bottom edge is text.
        let mut p = Probe::new("abcd", false, SCREEN);
        middle_press(&mut p, at, "X", NONE);
        assert_eq!(p.editor.document().len_chars(), 5);
    }

    #[test]
    fn a_long_middle_paste_keeps_the_caret_in_view() {
        for paste in [numbered_lines(100), "b".repeat(300)] {
            let mut p = Probe::new("abcd", false, SCREEN);
            let at = point_at(&mut p, 2);
            middle_press(&mut p, at, &paste, NONE);
            p.frame(vec![middle_button(at, false, NONE)]);
            p.settle();
            assert_eq!(p.editor.document().len_chars(), 4 + paste.len());
            assert!(p.view.caret_shown);
            let cursor = p.frame(Vec::new()).platform_output.ime.unwrap().cursor_rect;
            assert!(
                (0.0..=SCREEN.x).contains(&cursor.min.x),
                "caret x {}",
                cursor.min.x
            );
        }
    }

    /// The caret of `out` is left of the minimap and the scroll bar, and
    /// not left of the view (#1275).
    #[track_caller]
    fn assert_caret_in_text(p: &Probe, out: &egui::FullOutput, what: &str) {
        let cursor = out.platform_output.ime.as_ref().unwrap().cursor_rect;
        let scroll = p.ctx.global_style().spacing.scroll;
        let right = if p.opts.minimap {
            p.size.x - scroll.bar_width - scroll.bar_outer_margin - MINI_W - 1.0
        } else {
            p.size.x
        };
        assert!(
            cursor.min.x >= 0.0 && cursor.max.x <= right,
            "{what}: caret {}..{} outside 0..{right}",
            cursor.min.x,
            cursor.max.x
        );
    }

    /// Page Up and Page Down bring the caret into view sideways too, in the
    /// frame that shows the new page, also onto a line drawn wider than any
    /// seen before; the line, column and screen row are as before (#1275).
    #[test]
    fn page_keys_keep_the_caret_in_the_text_area() {
        let k = page_step();
        for (minimap, wide) in [(false, "a"), (true, "a"), (false, "\u{6f22}"), (true, "\t")] {
            // Blocks of a page each: long plain lines, short ones, long wide
            // ones, short ones.
            let text = (0..12 * k)
                .map(|i| match (i / k) % 4 {
                    0 => "a".repeat(200),
                    2 => wide.repeat(200),
                    _ => "ab".into(),
                })
                .collect::<Vec<_>>()
                .join("\n");
            let mut p = Probe::new(&text, false, SCREEN);
            p.opts.minimap = minimap;
            p.place(4 * k + 3, 150);
            let y = p.caret_y();
            let mut line = 4 * k + 3;
            for (key, col) in [
                (Key::PageDown, 2),
                (Key::PageDown, 150),
                (Key::PageDown, 2),
                (Key::PageDown, 150),
                (Key::PageUp, 2),
                (Key::PageUp, 150),
            ] {
                line = if key == Key::PageDown {
                    line + k
                } else {
                    line - k
                };
                let what = format!("minimap {minimap}, {wide:?}, {key:?} to line {line}");
                let out = p.frame(vec![key_event(key, NONE)]);
                assert_eq!(p.line_col(), (line, col), "{what}");
                assert_caret_in_text(&p, &out, &what);
                let cursor = out.platform_output.ime.unwrap().cursor_rect;
                assert!((cursor.min.y - y).abs() < 1.0, "{what}: row moved");
                let out = p.settle();
                assert_caret_in_text(&p, &out, &what);
                assert!(p.view.caret_shown, "{what}");
            }
        }
    }

    /// A view scrolled back to the lines' starts, away from the caret, comes
    /// to it again with a page key (#1275).
    #[test]
    fn a_page_key_brings_back_a_caret_scrolled_off_to_the_right() {
        for minimap in [false, true] {
            let text = vec!["a".repeat(200); 100].join("\n");
            let mut p = Probe::new(&text, false, SCREEN);
            p.opts.minimap = minimap;
            for key in [Key::PageDown, Key::PageUp] {
                p.place(50, 150);
                p.frame(vec![Event::PointerMoved(pos2(200.0, 200.0))]);
                p.frame(vec![Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: vec2(1e5, 0.0),
                    source: egui::MouseWheelSource::Wheel,
                    phase: egui::TouchPhase::Move,
                    modifiers: NONE,
                }]);
                let out = p.settle();
                let cursor = out.platform_output.ime.unwrap().cursor_rect;
                assert!(cursor.min.x > SCREEN.x, "scrolled away: {}", cursor.min.x);
                let out = p.frame(vec![key_event(key, NONE)]);
                assert_eq!(p.line_col().1, 150);
                assert_caret_in_text(&p, &out, &format!("minimap {minimap}, {key:?}"));
            }
        }
    }

    /// Typing, a paste and End leave the caret beside the minimap, not under
    /// it (#1275).
    #[test]
    fn the_caret_does_not_end_up_under_the_minimap() {
        for minimap in [false, true] {
            let new = |text: &str| {
                let mut p = Probe::new(text, false, SCREEN);
                p.opts.minimap = minimap;
                p.settle();
                p
            };
            let mut p = new("");
            for i in 0..90 {
                p.frame(vec![Event::Text("x".into())]);
                let out = p.frame(Vec::new());
                assert_caret_in_text(&p, &out, &format!("minimap {minimap}, typed {i}"));
            }
            for len in [55, 60, 300] {
                let mut p = new("");
                p.frame(vec![Event::Paste("p".repeat(len))]);
                let out = p.settle();
                assert_caret_in_text(&p, &out, &format!("minimap {minimap}, paste {len}"));
            }
            for len in [55, 60, 300, 2 * LONG_LINE] {
                let mut p = new(&"e".repeat(len));
                let out = p.key(Key::End, NONE);
                assert_caret_in_text(&p, &out, &format!("minimap {minimap}, End {len}"));
                let out = p.key(Key::Home, NONE);
                assert_caret_in_text(&p, &out, &format!("minimap {minimap}, Home {len}"));
            }
        }
    }

    /// Following the caret along the widest line costs no second pass a
    /// key.
    #[test]
    fn typing_on_at_the_end_of_a_long_line_takes_one_pass() {
        for minimap in [false, true] {
            let mut p = Probe::new(&"e".repeat(200), false, SCREEN);
            p.opts.minimap = minimap;
            p.key(Key::End, NONE);
            for i in 0..10 {
                let out = p.frame(vec![Event::Text("x".into())]);
                assert_eq!(out.platform_output.num_completed_passes, 1, "{i}");
                let out = p.frame(Vec::new());
                assert_caret_in_text(&p, &out, &format!("minimap {minimap}, typed {i}"));
            }
        }
    }

    /// The room kept beside the caret shrinks in a pane too narrow for it,
    /// so that the view still follows the caret.
    #[test]
    fn large_text_beside_the_minimap_still_follows_the_caret() {
        for width in [240.0, 260.0, 280.0, 300.0, 320.0, 420.0] {
            let mut p = Probe::new(&"e".repeat(100), false, vec2(width, 400.0));
            p.opts.minimap = true;
            p.opts.font_size = 72.0;
            p.settle();
            // A step at a time, the room wanted on both sides of the caret
            // is out of view at once.
            for i in 0..12 {
                let out = p.key(Key::ArrowRight, NONE);
                assert_caret_in_text(&p, &out, &format!("width {width}, step {i}"));
            }
            let out = p.key(Key::End, NONE);
            assert_caret_in_text(&p, &out, &format!("width {width}, End"));
        }
    }

    /// The caret is drawn inside the screen, both ways (#1272).
    #[track_caller]
    fn assert_caret_in_view(p: &mut Probe, what: &str) {
        let cursor = p.settle().platform_output.ime.unwrap().cursor_rect;
        assert!(p.view.caret_shown, "{what}: caret y {}", cursor.min.y);
        assert!(
            (0.0..=SCREEN.x).contains(&cursor.min.x),
            "{what}: caret x {}",
            cursor.min.x
        );
    }

    fn paste(text: &str) -> Vec<Event> {
        vec![Event::Paste(text.into())]
    }

    #[test]
    fn a_long_paste_and_its_redo_keep_the_caret_in_view() {
        for wrap in [false, true] {
            let mut p = Probe::new("a\nb\nc\nd", wrap, SCREEN);
            p.place(3, 1);
            p.frame(paste(&numbered_lines(100)));
            let pasted = p.editor.document().len_chars();
            assert_eq!(pasted, 7 + numbered_lines(100).len(), "pasted once");
            assert_caret_in_view(&mut p, "paste");
            p.frame(vec![key_event(Key::Z, egui::Modifiers::COMMAND)]);
            assert_eq!(p.editor.document().rope().len_lines(), 4);
            assert_caret_in_view(&mut p, "undo");
            let redo = egui::Modifiers::COMMAND | egui::Modifiers::SHIFT;
            p.frame(vec![key_event(Key::Z, redo)]);
            assert!(p.editor.document().rope().len_lines() > 100);
            assert_caret_in_view(&mut p, "redo");
        }
    }

    #[test]
    fn a_long_undo_keeps_the_caret_in_view() {
        let mut p = Probe::new(&numbered_lines(100), false, SCREEN);
        p.editor.execute(Command::SelectAll);
        p.editor.execute(Command::Insert("a".into()));
        p.settle();
        p.frame(vec![key_event(Key::Z, egui::Modifiers::COMMAND)]);
        assert!(p.editor.document().rope().len_lines() >= 100);
        assert_caret_in_view(&mut p, "undo");
    }

    #[test]
    fn a_pasted_long_line_keeps_the_caret_in_view() {
        // Wrapped into many rows, then unwrapped and far to the right.
        for (wrap, text) in [(true, "word ".repeat(1000)), (false, "b".repeat(300))] {
            let mut p = Probe::new("a\nb\nc\nd", wrap, SCREEN);
            p.place(3, 1);
            p.frame(paste(&text));
            assert_caret_in_view(&mut p, "paste");
        }
        // Narrower than a line already seen: nothing new is wider.
        let text = format!("{}\nd", "x".repeat(300));
        let mut p = Probe::new(&text, false, SCREEN);
        p.place(1, 1);
        p.frame(paste(&"b".repeat(200)));
        assert_caret_in_view(&mut p, "narrower paste");
    }

    #[test]
    fn a_paste_too_large_for_one_screen_of_wrapping_keeps_the_caret_in_view() {
        let mut p = Probe::new("a\nb\nc\nd", true, SCREEN);
        p.place(3, 1);
        p.frame(paste(&large_wrapped_text()));
        assert_caret_in_view(&mut p, "paste");
    }

    #[test]
    fn enter_at_the_very_end_keeps_the_caret_in_view() {
        let mut p = Probe::new(&numbered_lines(100), false, SCREEN);
        p.key(Key::End, egui::Modifiers::COMMAND);
        for _ in 0..8 {
            let out = p.frame(vec![key_event(Key::Enter, egui::Modifiers::NONE)]);
            assert_eq!(out.platform_output.num_completed_passes, 1);
        }
        assert_caret_in_view(&mut p, "enter");
    }

    #[test]
    fn typing_needs_one_pass_and_moves_no_visible_view() {
        let mut p = Probe::new(&numbered_lines(100), false, SCREEN);
        p.place(50, 0);
        let top = p.view.scroll_top;
        let out = p.frame(vec![Event::Text("x".into())]);
        assert_eq!(out.platform_output.num_completed_passes, 1);
        p.settle();
        assert_eq!(p.view.scroll_top, top);
        // Scrolled away without editing: the view stays there.
        p.frame(wheel(-400.0));
        p.settle();
        let away = p.view.scroll_top;
        assert_ne!(away, top);
        p.settle();
        assert_eq!(p.view.scroll_top, away);
    }

    #[test]
    fn middle_click_during_composition_does_nothing() {
        let mut p = Probe::new("abcd", false, SCREEN);
        let at = point_at(&mut p, 2);
        p.frame(vec![Event::Ime(ImeEvent::Preedit {
            text: "n".into(),
            active_range_chars: None,
        })]);
        middle_press(&mut p, at, "X", NONE);
        assert_eq!(p.editor.document().text(), "abcd");
        assert_eq!(p.head(), 0);
    }

    #[test]
    fn middle_click_in_an_unfocused_pane_pastes_there_only() {
        let mut p = Probe::new("alpha", false, SCREEN);
        let mut other = EditorView::default();
        let mut second = Editor::new();
        second.execute(Command::Insert("beta".into()));
        second.set_selection(0, 4);
        let mut frame = |p: &mut Probe, events| {
            p.time += 0.05;
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, p.size)),
                time: Some(p.time),
                events,
                ..Default::default()
            };
            let (view, editor, opts) = (&mut p.view, &mut p.editor, &p.opts);
            let mut out = p.ctx.run_ui(input, |ui| {
                ui.columns(2, |cols| {
                    cols[0].push_id((1, 0), |ui| {
                        view.show(ui, editor, "Editor", &[], &[], opts);
                    });
                    cols[1].push_id((1, 1), |ui| {
                        other.show(ui, &mut second, "Editor", &[], &[], opts);
                    });
                });
            });
            out.textures_delta.clear();
            out
        };
        p.view.request_focus();
        let first = frame(&mut p, Vec::new());
        let y = first.platform_output.ime.unwrap().cursor_rect.min.y;
        // Well past the end of "beta": the caret goes to the line's end.
        let at = pos2(SCREEN.x - 100.0, y + 5.0);
        let out = frame(
            &mut p,
            vec![
                Event::PointerMoved(at),
                middle_button(at, true, NONE),
                Event::MiddleClickPaste {
                    pos: at,
                    text: "X".into(),
                },
            ],
        );
        let next = frame(&mut p, vec![middle_button(at, false, NONE)]);
        assert_eq!(p.editor.document().text(), "alpha");
        assert_eq!(second.document().text(), "betaX");
        assert!(
            out.platform_output
                .commands
                .iter()
                .chain(&next.platform_output.commands)
                .all(|c| !matches!(c, egui::OutputCommand::TextSelectionSettled(_)))
        );
    }

    #[test]
    fn middle_click_on_a_folded_line_keeps_the_hidden_lines() {
        let original = "a\n    b\n    c\nd";
        let mut p = Probe::new(original, false, SCREEN);
        assert!(p.editor.toggle_fold(0, 4));
        let at = point_at(&mut p, 1);
        middle_press(&mut p, at, "X", NONE);
        p.frame(vec![middle_button(at, false, NONE)]);
        assert_eq!(p.editor.document().text(), "aX\n    b\n    c\nd");
        // The row below the fold is the line after the hidden ones.
        let row_h = p.caret_y();
        p.place(3, 0);
        let below = pos2(p.caret_x(), p.caret_y() + 5.0);
        assert!(p.caret_y() > row_h);
        middle_press(&mut p, below, "Y", NONE);
        assert_eq!(p.editor.document().text(), "aX\n    b\n    c\nYd");
    }

    #[test]
    fn cut_and_paste_events_move_a_whole_line() {
        let mut p = Probe::new("one\ntwo", false, SCREEN);
        p.place(0, 1);
        p.frame(vec![Event::Cut]);
        assert_eq!(p.editor.document().text(), "two");
        assert!(is_line_paste(&p.ctx, "one\n"));
        p.frame(vec![Event::Paste("one\n".into())]);
        assert_eq!(p.editor.document().text(), "one\ntwo");
        assert_eq!(p.line_col(), (1, 0));
        p.editor.execute(Command::Undo);
        assert_eq!(p.editor.document().text(), "two");
        p.editor.execute(Command::Undo);
        assert_eq!(p.editor.document().text(), "one\ntwo");
    }

    #[test]
    fn focus_loss_forgets_linewise_clipboard_provenance() {
        let ctx = egui::Context::default();
        mark_line_copy(&ctx, Some("same\n"));
        assert!(is_line_paste(&ctx, "same\n"));
        let mut out = ctx.run_ui(
            egui::RawInput {
                focused: false,
                ..Default::default()
            },
            |ui| forget_line_copy_when_unfocused(ui.ctx()),
        );
        out.textures_delta.clear();
        assert!(!is_line_paste(&ctx, "same\n"));
    }

    #[test]
    fn vim_backward_visual_includes_the_anchor_and_head_chars() {
        let mut p = vim_probe("abcdef");
        type_str(&mut p, "lll");
        type_str(&mut p, "v");
        type_str(&mut p, "hh");
        // Anchor d (3), head b (1): b, c, d.
        assert_eq!(p.editor.copy().as_deref(), Some("bcd"));
        type_str(&mut p, "d");
        assert_eq!(p.editor.document().text(), "aef");
    }

    #[test]
    fn vim_visual_head_on_a_multibyte_char() {
        let mut p = vim_probe("aä😀b");
        type_str(&mut p, "vll");
        assert_eq!(p.editor.copy().as_deref(), Some("aä😀"));
        type_str(&mut p, "d");
        assert_eq!(p.editor.document().text(), "b");
    }

    #[test]
    fn vim_visual_line_selects_whole_lines_with_their_breaks() {
        let mut p = vim_probe("one\ntwo\nthree\n");
        type_str(&mut p, "Vj");
        assert_eq!(p.editor.copy().as_deref(), Some("one\ntwo\n"));
        type_str(&mut p, "j");
        assert_eq!(p.editor.copy().as_deref(), Some("one\ntwo\nthree\n"));
        // Backward from the second line.
        p.frame(vec![key_event(Key::Escape, NONE)]);
        p.editor.set_selection(5, 5);
        type_str(&mut p, "Vk");
        assert_eq!(p.editor.copy().as_deref(), Some("one\ntwo\n"));
        type_str(&mut p, "d");
        assert_eq!(p.editor.document().text(), "three\n");
    }

    #[test]
    fn vim_arrows_home_and_end_extend_the_visual_selection() {
        let mut p = vim_probe("abcdef\nxyz");
        type_str(&mut p, "vll");
        p.frame(vec![key_event(Key::ArrowRight, NONE)]);
        assert_eq!(p.editor.copy().as_deref(), Some("abcd"));
        p.frame(vec![key_event(Key::ArrowLeft, NONE)]);
        assert_eq!(p.editor.copy().as_deref(), Some("abc"));
        p.frame(vec![key_event(Key::End, NONE)]);
        assert_eq!(p.editor.copy().as_deref(), Some("abcdef"));
        // Home is a key of its own, not the digit in a count.
        type_str(&mut p, "2");
        p.frame(vec![key_event(Key::Home, NONE)]);
        assert_eq!(p.editor.copy().as_deref(), Some("a"));
        p.frame(vec![key_event(Key::ArrowDown, NONE)]);
        assert_eq!(p.editor.copy().as_deref(), Some("abcdef\nx"));
        p.frame(vec![key_event(Key::ArrowUp, NONE)]);
        type_str(&mut p, "d");
        assert_eq!(p.editor.document().text(), "bcdef\nxyz");
    }

    #[test]
    fn vim_visual_ends_when_something_else_changes_the_selection() {
        use text3_core::vim::Mode;
        for line in [false, true] {
            // Page Down, a click and a command from a menu.
            for how in 0..3 {
                let text = numbered_lines(100);
                let mut p = vim_probe(&text);
                type_str(&mut p, if line { "Vj" } else { "vll" });
                match how {
                    0 => {
                        p.frame(vec![key_event(Key::PageDown, NONE)]);
                    }
                    1 => p.editor.set_selection(20, 20),
                    _ => {
                        p.editor.execute(Command::SelectAll);
                    }
                }
                p.frame(typed('d'));
                if how == 2 {
                    // Select All is shown as selected, so `d` deletes it.
                    assert_eq!(p.editor.document().text(), "");
                    continue;
                }
                assert_eq!(p.editor.document().text(), text, "{line} {how}");
                let (mode, pending) = p.view.vim_state().unwrap();
                assert_eq!((mode, pending.as_str()), (Mode::Normal, "d"));
            }
        }
        // The mode shown follows at once, without another key.
        let mut p = vim_probe("abcdef");
        type_str(&mut p, "vll");
        p.editor.set_selection(5, 5);
        p.frame(Vec::new());
        assert_eq!(p.view.vim_state().unwrap().0, Mode::Normal);
    }

    #[test]
    fn vim_acts_on_a_selection_it_did_not_make() {
        use text3_core::vim::Mode;
        for (from, to) in [(1, 4), (4, 1)] {
            let mut p = vim_probe("abcdef");
            p.editor.set_selection(from, to);
            p.frame(Vec::new());
            assert_eq!(p.view.vim_state().unwrap().0, Mode::Visual);
            assert_eq!(p.editor.copy().as_deref(), Some("bcd"));
            type_str(&mut p, "x");
            assert_eq!(p.editor.document().text(), "aef");
            // Undo brings the text back and leaves a caret in Normal mode.
            type_str(&mut p, "u");
            assert_eq!(p.editor.document().text(), "abcdef");
            assert_eq!(p.editor.copy().as_deref(), Some("abcdef"));
            assert_eq!(p.view.vim_state().unwrap().0, Mode::Normal);
        }
        // In Insert mode the editor replaces or deletes the selection.
        let mut p = vim_probe("abcdef");
        type_str(&mut p, "i");
        p.editor.set_selection(1, 4);
        p.frame(vec![key_event(Key::Backspace, NONE)]);
        assert_eq!(p.editor.document().text(), "aef");
        p.editor.set_selection(1, 3);
        p.frame(typed('Z'));
        assert_eq!(p.editor.document().text(), "aZ");
        p.editor.set_selection(0, 2);
        p.frame(vec![key_event(Key::Escape, NONE)]);
        assert_eq!(p.view.vim_state().unwrap().0, Mode::Normal);
        assert_eq!(p.editor.copy().as_deref(), Some("aZ"));
    }

    #[test]
    fn vim_leaving_an_adopted_selection_keeps_a_crlf_whole() {
        for (from, to) in [(0, 5), (5, 0)] {
            for keys in ["viZ", "VViZ", "oviZ", "oVViZ"] {
                let mut p = vim_probe("abc\r\ndef\r\n");
                p.editor.set_selection(from, to);
                p.frame(Vec::new());
                type_str(&mut p, keys);
                let text = p.editor.document().text();
                assert_eq!(text.replace('Z', ""), "abc\r\ndef\r\n");
                assert!(!text.contains("\rZ"), "{from} {keys} {text:?}");
            }
        }
    }

    #[test]
    fn vim_count_and_dot_do_not_bring_replaced_text_back() {
        let mut p = vim_probe("");
        type_str(&mut p, "3iab");
        p.editor.set_selection(0, 2);
        type_str(&mut p, "Z");
        p.frame(vec![key_event(Key::Escape, NONE)]);
        assert_eq!(p.editor.document().text(), "Z");
        type_str(&mut p, ".");
        assert_eq!(p.editor.document().text(), "Z");
        // Nor does `.` run the command before the insert.
        let mut p = vim_probe("one\ntwo\nthree\n");
        type_str(&mut p, "ddi");
        p.editor.set_selection(0, 3);
        type_str(&mut p, "Z");
        p.frame(vec![key_event(Key::Escape, NONE)]);
        type_str(&mut p, ".");
        assert_eq!(p.editor.document().text(), "Z\nthree\n");
    }

    /// #1048: with a selection shown in Insert mode, Copy and the arrows
    /// change no text, so a count and `.` still know what was typed.
    #[test]
    fn vim_copy_and_arrows_in_insert_keep_the_session() {
        let still = [
            Event::Copy,
            key_event(Key::ArrowLeft, egui::Modifiers::SHIFT),
            key_event(Key::ArrowRight, NONE),
        ];
        for event in still {
            let mut p = vim_probe("");
            type_str(&mut p, "iab");
            p.editor.set_selection(0, 2);
            p.frame(vec![event.clone()]);
            p.frame(vec![key_event(Key::Escape, NONE)]);
            type_str(&mut p, "0.");
            assert_eq!(p.editor.document().text(), "abab", "{event:?}");
        }
        // Whatever changes the text ends it, also without a selection.
        for event in [
            Event::Paste("Z".into()),
            Event::Cut,
            Event::Ime(ImeEvent::Commit("Z".into())),
            key_event(Key::Delete, NONE),
        ] {
            let mut p = vim_probe("");
            type_str(&mut p, "iab");
            p.editor.set_selection(0, 1);
            p.frame(vec![event.clone()]);
            p.frame(vec![key_event(Key::Escape, NONE)]);
            let text = p.editor.document().text();
            assert_ne!(text, "ab", "{event:?}");
            type_str(&mut p, ".");
            assert_eq!(p.editor.document().text(), text, "{event:?}");
        }
        let mut p = vim_probe("");
        type_str(&mut p, "3iab");
        p.frame(vec![Event::Paste("Z".into())]);
        p.frame(vec![key_event(Key::Escape, NONE)]);
        assert_eq!(p.editor.document().text(), "abZ");
    }

    /// #1047, in the editor: `u` and Ctrl+R, and undo outside Vim mode.
    #[test]
    fn vim_undo_puts_the_caret_at_the_start_of_the_change() {
        let mut p = vim_probe("one two\nthree\n");
        type_str(&mut p, "dwu");
        assert_eq!(
            (p.editor.document().text().as_str(), p.head()),
            ("one two\nthree\n", 0)
        );
        type_str(&mut p, ".");
        assert_eq!(p.editor.document().text(), "two\nthree\n");
        type_str(&mut p, "u");
        p.frame(vec![key_event(Key::R, egui::Modifiers::CTRL)]);
        assert_eq!(
            (p.editor.document().text().as_str(), p.head()),
            ("two\nthree\n", 0)
        );
        let mut p = Probe::new("one two", false, SCREEN);
        p.editor.set_selection(0, 4);
        p.editor.execute(Command::Backspace);
        p.editor.execute(Command::Undo);
        assert_eq!(
            (p.editor.document().text().as_str(), p.head()),
            ("one two", 4)
        );
    }

    #[test]
    fn vim_forgets_its_selection_after_cut_paste_and_turning_off() {
        for how in 0..3 {
            let mut p = vim_probe("abcdef\nsecond\n");
            type_str(&mut p, "vl");
            match how {
                0 => {
                    p.frame(vec![Event::Cut]);
                }
                1 => {
                    p.frame(vec![Event::Paste("Q".into())]);
                }
                _ => {
                    let labels = p.opts.vim.take();
                    p.frame(Vec::new());
                    p.opts.vim = labels;
                }
            }
            let line = p.editor.document().text().find("second").unwrap();
            p.editor.set_selection(line, line);
            type_str(&mut p, "x");
            let text = p.editor.document().text();
            assert!(text.ends_with("\necond\n"), "{how} {text:?}");
        }
    }

    #[test]
    fn vim_in_two_panes_acts_on_the_selection_shown() {
        let mut p = vim_probe("abcdefgh\n");
        type_str(&mut p, "vlll");
        let mut other = EditorView::default();
        std::mem::swap(&mut p.view, &mut other);
        p.frame(Vec::new());
        // The other pane shows the same selection; make it another one.
        p.frame(vec![key_event(Key::Escape, NONE)]);
        type_str(&mut p, "v");
        assert_eq!(p.editor.copy().as_deref(), Some("d"));
        std::mem::swap(&mut p.view, &mut other);
        type_str(&mut p, "d");
        assert_eq!(p.editor.document().text(), "abcefgh\n");
    }

    #[test]
    fn vim_past_the_end_of_a_line_and_on_a_crlf() {
        for (text, append, delete) in [
            ("abc\ndef", "abcZ\ndef", "abcdef"),
            ("abc\r\ndef", "abcZ\r\ndef", "abcdef"),
        ] {
            // `v` there selects the break, and `d` takes all of it.
            assert_eq!(
                {
                    let mut p = vim_probe(text);
                    type_str(&mut p, "yl");
                    p.frame(vec![key_event(Key::End, NONE)]);
                    type_str(&mut p, "p");
                    p.editor.document().text()
                },
                append.replace('Z', "a")
            );
            for (keys, want) in [("aZ", append), ("iZ", append), ("x", text), ("vd", delete)] {
                let mut p = vim_probe(text);
                p.frame(vec![key_event(Key::End, NONE)]);
                type_str(&mut p, keys);
                assert_eq!(p.editor.document().text(), want, "{keys}");
            }
        }
        // An empty line's break is taken whole, in both directions.
        for keys in ["jvd", "jvhd"] {
            let mut p = vim_probe("a\r\n\r\nb\r\n");
            type_str(&mut p, keys);
            assert_eq!(p.editor.document().text(), "a\r\nb\r\n", "{keys}");
        }
    }

    #[test]
    fn vim_pending_operator_is_dropped_when_the_caret_moves_otherwise() {
        let mut p = vim_probe("one two three four");
        type_str(&mut p, "d");
        p.frame(vec![key_event(Key::ArrowRight, NONE)]);
        type_str(&mut p, "w");
        assert_eq!(p.editor.document().text(), "one two three four");
        // And it is not part of what `.` repeats.
        type_str(&mut p, "x.");
        assert_eq!(p.editor.document().text(), "one o three four");
    }

    #[test]
    fn vim_too_large_count_sets_the_notice_flag() {
        let mut p = vim_probe("abcdefghij");
        // yy then a count of p that exceeds the cap.
        type_str(&mut p, "yy");
        type_str(&mut p, "99999999999p");
        assert!(p.view.vim_too_large);
    }

    #[test]
    fn accessible_caret_after_page_down_lies_in_the_exposed_line() {
        let mut p = Probe::new(&numbered_lines(100), false, SCREEN);
        p.place(0, 6);
        p.frame(vec![key_event(Key::PageDown, NONE)]);
        let out = p.frame(Vec::new());
        let (line, col) = p.line_col();
        assert!(line > 1);
        let update = out.platform_output.accesskit_update.unwrap();
        let id = p.view.widget_id.unwrap().accesskit_id();
        let node = |id| {
            update
                .nodes
                .iter()
                .find(|(n, _)| *n == id)
                .map(|(_, node)| node)
                .unwrap()
        };
        let editor = node(id);
        let expected = format!("line {line:03} abcdefgh");
        assert_eq!(editor.value(), Some(expected.as_str()));
        let sel = editor.text_selection().unwrap();
        let run = node(sel.focus.node);
        let run_len = run.value().unwrap().chars().count();
        assert!(sel.focus.character_index <= run_len);
        assert_eq!(sel.focus.character_index, col);
    }

    #[test]
    fn document_start_and_end_keys_on_each_modifier_convention() {
        use egui::Modifiers as M;
        let mut combos = vec![
            (Key::Home, Key::End, M::COMMAND),
            // macOS: Cmd+Up/Down (egui sets both mac_cmd and command).
            (Key::ArrowUp, Key::ArrowDown, M::MAC_CMD | M::COMMAND),
        ];
        if !cfg!(target_os = "macos") {
            // Windows and Linux: the physical Ctrl key.
            combos.push((Key::Home, Key::End, M::CTRL));
            combos.push((Key::Home, Key::End, M::CTRL | M::COMMAND));
        }
        for wrap in [false, true] {
            for &(start, end, mods) in &combos {
                let mut p = Probe::new(&numbered_lines(200), wrap, SCREEN);
                let len = p.editor.document().len_chars();
                let rope = p.editor.document().rope().clone();
                let at = |line: usize, col: usize| rope.line_to_char(line) + col;
                let two = vec![(at(5, 1), at(5, 1)), (at(9, 2), at(9, 4))];
                p.editor.execute(Command::SetSelections(two.clone()));
                p.key(end, mods);
                assert_eq!(p.pairs(), vec![(len, len)], "{wrap} {mods:?}");
                let y = p.caret_y();
                assert!((0.0..SCREEN.y).contains(&y), "end is scrolled into view");
                p.key(start, mods);
                assert_eq!(p.pairs(), vec![(0, 0)], "{wrap} {mods:?}");
                // Shift extends from the primary anchor; carets collapse.
                p.editor.execute(Command::SetSelections(two));
                p.key(end, mods | M::SHIFT);
                assert_eq!(p.pairs(), vec![(at(9, 2), len)], "{wrap} {mods:?}");
                p.key(start, mods | M::SHIFT);
                assert_eq!(p.pairs(), vec![(at(9, 2), 0)], "{wrap} {mods:?}");
            }
            // Plain Home/End still go to the line (or row) edges.
            let mut p = Probe::new(&numbered_lines(20), wrap, SCREEN);
            p.place(4, 3);
            p.key(Key::End, M::NONE);
            assert_eq!(p.line_col(), (4, 17));
            p.key(Key::Home, M::NONE);
            assert_eq!(p.line_col(), (4, 0));
        }
    }

    #[test]
    fn home_goes_to_the_text_then_to_the_line_start() {
        // #1195, wrapped or not, with Cmd+Left on macOS and with Shift.
        use egui::Modifiers as M;
        let text = format!("fn a\n    {}\n", "word ".repeat(200));
        for wrap in [false, true] {
            for (key, mods) in [
                (Key::Home, M::NONE),
                (Key::ArrowLeft, M::MAC_CMD | M::COMMAND),
            ] {
                let mut p = Probe::new(&text, wrap, SCREEN);
                p.place(1, 12);
                p.key(key, mods);
                assert_eq!(p.line_col(), (1, 4), "{wrap} {key:?}");
                p.key(key, mods);
                assert_eq!(p.line_col(), (1, 0), "{wrap} {key:?}");
                p.key(key, mods);
                assert_eq!(p.line_col(), (1, 4), "{wrap} {key:?}");
                p.place(1, 12);
                p.key(key, mods | M::SHIFT);
                assert_eq!(p.pairs(), [(17, 9)], "{wrap} {key:?}");
            }
        }
        // A later row of the line: the row's start, as before.
        let mut p = Probe::new(&text, true, SCREEN);
        p.place(1, 4);
        p.key(Key::ArrowDown, M::NONE);
        p.key(Key::ArrowRight, M::NONE);
        let inside = p.head();
        p.key(Key::Home, M::NONE);
        let row = p.head();
        assert!(row < inside && p.line_col().0 == 1 && p.line_col().1 > 4);
        p.key(Key::Home, M::NONE);
        assert_eq!(p.head(), row);
    }

    #[test]
    fn home_is_the_line_start_in_vim_normal_mode() {
        // #1195: Vim's `0`; in Insert mode Home is the editor's.
        for wrap in [false, true] {
            let mut p = vim_probe("    abc def");
            p.opts.wrap = wrap;
            p.place(0, 6);
            p.key(Key::Home, NONE);
            assert_eq!(p.head(), 0, "{wrap}");
            p.place(0, 6);
            type_str(&mut p, "i");
            p.key(Key::Home, NONE);
            assert_eq!(p.head(), 4, "{wrap}");
        }
    }

    #[test]
    fn wrapped_home_with_several_carets_and_a_wide_indentation() {
        // #1195: each caret by itself; text beyond the first row is not
        // where Home goes from that row.
        let text = format!("    ab\n{}cd\n  ef", " ".repeat(400));
        let mut p = Probe::new(&text, true, SCREEN);
        let last = text.len() - 1;
        p.editor
            .execute(Command::SetSelections(vec![(6, 6), (last, last)]));
        p.key(Key::Home, NONE);
        assert_eq!(p.pairs(), [(4, 4), (text.len() - 2, text.len() - 2)]);
        p.place(1, 3);
        p.key(Key::Home, NONE);
        assert_eq!(p.line_col(), (1, 0));
    }

    // Word completion's list (#465).

    /// A probe whose words come from `words`, list on by itself (a code
    /// file) unless `auto` is false, caret at the end of `text`.
    fn words_probe(text: &str, words: &str, auto: bool) -> Probe {
        let mut p = Probe::new(text, false, SCREEN);
        let index = text3_app::completion::WordIndex::build(words, 50_000);
        p.opts.words = crate::wordlist::WordSources {
            indexes: Arc::new(vec![Arc::new(index)]),
            auto,
            name: "Suggestions".into(),
        };
        let end = p.editor.document().len_chars();
        p.editor.execute(Command::PlaceCaret {
            at: end,
            extend: false,
        });
        p.frame(Vec::new());
        p
    }

    const WORDS: &str = "config configure confide const console";

    fn text(t: &str) -> Event {
        Event::Text(t.into())
    }

    fn items(p: &Probe) -> Vec<String> {
        p.view
            .words
            .as_ref()
            .map(|l| l.items.clone())
            .unwrap_or_default()
    }

    fn open(p: &Probe) -> bool {
        p.view.words.is_some()
    }

    #[test]
    fn list_opens_after_three_word_characters_in_code() {
        let mut p = words_probe("x ", WORDS, true);
        p.frame(vec![text("c"), text("o")]);
        assert!(!open(&p), "two characters");
        p.frame(vec![text("n")]);
        assert_eq!(
            items(&p),
            ["confide", "config", "configure", "console", "const"]
        );
        assert_eq!(
            p.view.words_opened,
            Some(5),
            "the shell announces the count"
        );
        p.frame(vec![text("f")]);
        assert_eq!(items(&p), ["confide", "config", "configure"], "narrowed");
        assert_eq!(p.view.words.as_ref().unwrap().selected, 0);
        // Backspace narrows again; below three characters it closes.
        p.frame(vec![key_event(Key::Backspace, NONE)]);
        assert_eq!(items(&p).len(), 5);
        p.frame(vec![key_event(Key::Backspace, NONE)]);
        assert!(!open(&p));
        // A non-word character closes it.
        p.frame(vec![text("n")]);
        assert!(open(&p));
        p.frame(vec![text(".")]);
        assert!(!open(&p));
    }

    #[test]
    fn list_stays_shut_in_prose_inside_words_and_with_a_selection() {
        // Prose (Markdown, plain text, untitled): not by itself.
        let mut p = words_probe("x ", WORDS, false);
        p.frame(vec![text("con")]);
        assert!(!open(&p));
        // A word character after the caret: inside a word.
        let mut p = words_probe("x zz", WORDS, true);
        p.editor.execute(Command::PlaceCaret {
            at: 2,
            extend: false,
        });
        p.frame(vec![text("con")]);
        assert!(!open(&p), "inside a word");
        // A selection.
        let mut p = words_probe("x abc", WORDS, true);
        p.editor.execute(Command::SetSelections(vec![(2, 5)]));
        p.frame(vec![text("c")]);
        p.editor.execute(Command::SetSelections(vec![(2, 3)]));
        p.frame(vec![text("on")]);
        assert!(!open(&p), "typing over a selection");
        // Only the word already typed: nothing to offer.
        let mut p = words_probe("x ", "const", true);
        p.frame(vec![text("const")]);
        assert!(!open(&p));
        // A word starting with a digit.
        let mut p = words_probe("x ", "x1con x1config", true);
        p.frame(vec![text("1con")]);
        assert!(!open(&p));
        // No index ready: no list, and no waiting.
        let mut p = words_probe("x ", WORDS, true);
        p.opts.words.indexes = Arc::new(Vec::new());
        p.frame(vec![text("con")]);
        assert!(!open(&p));
    }

    #[test]
    fn tab_accepts_and_return_only_on_demand_or_after_a_move() {
        // Tab accepts the first word.
        let mut p = words_probe("x ", WORDS, true);
        p.frame(vec![text("conf")]);
        p.frame(vec![key_event(Key::Tab, NONE)]);
        assert_eq!(p.editor.document().text(), "x confide");
        assert!(!open(&p));
        // Return after typing starts a new line and closes the list.
        let mut p = words_probe("x ", WORDS, true);
        p.frame(vec![text("conf")]);
        p.frame(vec![key_event(Key::Enter, NONE)]);
        assert_eq!(p.editor.document().text().replace("\r\n", "\n"), "x conf\n");
        assert!(!open(&p));
        // After Down, Return accepts the selected word.
        let mut p = words_probe("x ", WORDS, true);
        p.frame(vec![text("conf")]);
        p.frame(vec![key_event(Key::ArrowDown, NONE)]);
        p.frame(vec![key_event(Key::Enter, NONE)]);
        assert_eq!(p.editor.document().text(), "x config");
        // Opened with Complete Word, Return accepts at once.
        let mut p = words_probe("x ", WORDS, false);
        p.frame(vec![text("co")]);
        p.view.complete_word();
        p.frame(Vec::new());
        assert!(open(&p), "on demand also in prose");
        p.frame(vec![key_event(Key::Enter, NONE)]);
        assert_eq!(p.editor.document().text(), "x confide");
    }

    #[test]
    fn arrows_wrap_pages_move_by_eight_and_keys_stay_in_the_list() {
        let words: String = (0..20).map(|i| format!("item{i:02} ")).collect();
        let mut p = words_probe("x ", &words, true);
        p.frame(vec![text("ite")]);
        assert_eq!(items(&p).len(), 20);
        let sel = |p: &Probe| p.view.words.as_ref().unwrap().selected;
        p.frame(vec![key_event(Key::ArrowUp, NONE)]);
        assert_eq!(sel(&p), 19, "Up from the first wraps to the last");
        p.frame(vec![key_event(Key::ArrowDown, NONE)]);
        assert_eq!(sel(&p), 0, "Down from the last wraps to the first");
        p.frame(vec![key_event(Key::PageDown, NONE)]);
        assert_eq!(sel(&p), 8);
        p.frame(vec![key_event(Key::PageDown, NONE)]);
        p.frame(vec![key_event(Key::PageDown, NONE)]);
        assert_eq!(sel(&p), 19, "Page Down stops at the last");
        p.frame(vec![key_event(Key::PageUp, NONE)]);
        assert_eq!(sel(&p), 11);
        assert_eq!(p.head(), 5, "the caret did not move");
        assert_eq!(p.editor.document().text(), "x ite");
        // Left, Right, Home and End close it and move the caret.
        p.frame(vec![key_event(Key::ArrowLeft, NONE)]);
        assert!(!open(&p));
        assert_eq!(p.head(), 4);
    }

    /// Esc with one caret and nothing open has nothing to close, and it
    /// must not take the keyboard from the text either (#1065).
    #[test]
    fn escape_keeps_the_keyboard_in_the_text() {
        let mut p = Probe::new("one", false, SCREEN);
        // egui takes the key filter of a widget focused since last frame.
        p.frame_keeping_focus(Vec::new());
        let focused = |p: &Probe| p.ctx.memory(|m| m.focused());
        let editor = focused(&p);
        assert!(editor.is_some());
        p.frame_keeping_focus(vec![key_event(Key::Escape, NONE)]);
        p.frame_keeping_focus(Vec::new());
        assert_eq!(focused(&p), editor, "the editor keeps the focus");
        p.frame_keeping_focus(vec![text("x")]);
        assert_eq!(p.editor.document().text(), "xone");
    }

    #[test]
    fn escape_closes_only_the_list_and_it_stays_shut_for_that_word() {
        let mut p = words_probe("con\ncon", WORDS, true);
        // Two carets with the same word before them.
        p.editor
            .execute(Command::SetSelections(vec![(3, 3), (7, 7)]));
        p.frame(vec![text("f")]);
        p.frame(vec![text("i")]);
        assert!(open(&p), "same word at every caret: {:?}", p.pairs());
        p.frame(vec![key_event(Key::Escape, NONE)]);
        assert!(!open(&p));
        assert_eq!(p.editor.selections().len(), 2, "both carets kept");
        p.frame(vec![text("d")]);
        assert!(!open(&p), "not again for this word");
        // A new word: it opens again.
        p.frame(vec![text(" ")]);
        p.frame(vec![text("con")]);
        assert!(open(&p));
        // Esc again closes the list, then a second Esc collapses carets.
        p.frame(vec![key_event(Key::Escape, NONE)]);
        assert_eq!(p.editor.selections().len(), 2);
        p.frame(vec![key_event(Key::Escape, NONE)]);
        assert_eq!(p.editor.selections().len(), 1);
    }

    /// Keys in the same frame as the edit before them (#476 review): the
    /// list made for the old word never accepts into the new text; the
    /// key does what it does without a list.
    #[test]
    fn a_list_made_for_an_earlier_word_never_accepts() {
        // Backspace and Tab together: Tab indents, nothing is replaced.
        let mut p = words_probe("x ", WORDS, true);
        p.frame(vec![text("conf")]);
        assert!(open(&p));
        p.frame(vec![
            key_event(Key::Backspace, NONE),
            key_event(Key::Tab, NONE),
        ]);
        assert_eq!(p.editor.document().text(), "x con    ");
        // The case-changing path (it used to replace the space).
        let mut p = words_probe("x ", "Config Configure", true);
        p.frame(vec![text("conf")]);
        assert!(open(&p));
        p.frame(vec![
            key_event(Key::Backspace, NONE),
            key_event(Key::Tab, NONE),
        ]);
        assert_eq!(p.editor.document().text(), "x con    ");
        // Typing then Tab, and a caret move then Return after Down.
        let mut p = words_probe("x ", WORDS, true);
        p.frame(vec![text("conf")]);
        p.frame(vec![text("i"), key_event(Key::Tab, NONE)]);
        assert_eq!(p.editor.document().text(), "x confi    ");
        let mut p = words_probe("x ", WORDS, true);
        p.frame(vec![text("conf")]);
        p.frame(vec![key_event(Key::ArrowDown, NONE)]);
        p.frame(vec![
            key_event(Key::ArrowLeft, NONE),
            key_event(Key::Enter, NONE),
        ]);
        assert_eq!(p.editor.document().text().replace("\r\n", "\n"), "x con\nf");
    }

    #[test]
    fn several_carets_complete_together_in_one_undo_step() {
        let mut p = words_probe("a\nb", WORDS, true);
        p.editor
            .execute(Command::SetSelections(vec![(1, 1), (3, 3)]));
        p.frame(vec![text(" ")]);
        p.frame(vec![text("cons")]);
        assert_eq!(items(&p), ["console", "const"]);
        p.frame(vec![key_event(Key::Tab, NONE)]);
        assert_eq!(p.editor.document().text(), "a console\nb console");
        p.frame(vec![key_event(Key::Z, egui::Modifiers::COMMAND)]);
        assert_eq!(
            p.editor.document().text(),
            "a cons\nb cons",
            "one step back"
        );
        assert!(!open(&p), "Undo does not open the list");
        p.frame(Vec::new());
        assert!(!open(&p));
        // Different words before the carets: no list, on demand nothing.
        let mut p = words_probe("con\nconf", WORDS, true);
        p.editor
            .execute(Command::SetSelections(vec![(3, 3), (8, 8)]));
        p.frame(vec![text("s")]);
        assert!(!open(&p));
        p.view.complete_word();
        p.frame(Vec::new());
        assert!(!open(&p));
        assert!(p.view.words_none, "No suggestions");
    }

    #[test]
    fn complete_word_inserts_a_single_word_and_finds_fuzzy_ones() {
        let mut p = words_probe("x ", "configure other", false);
        p.frame(vec![text("cnf")]);
        p.view.complete_word();
        p.frame(Vec::new());
        assert_eq!(
            p.editor.document().text(),
            "x configure",
            "fuzzy, one word: at once"
        );
        assert!(!open(&p));
        let mut p = words_probe("x ", WORDS, false);
        p.frame(vec![text("zz")]);
        p.view.complete_word();
        p.frame(Vec::new());
        assert!(p.view.words_none);
        // The prefix's case is replaced by the word's.
        let mut p = words_probe("x ", "Configure", false);
        p.frame(vec![text("con")]);
        p.view.complete_word();
        p.frame(Vec::new());
        assert_eq!(p.editor.document().text(), "x Configure");
        // Deleting the whole prefix closes an on-demand list.
        let mut p = words_probe("x ", WORDS, false);
        p.frame(vec![text("c")]);
        p.view.complete_word();
        p.frame(Vec::new());
        assert!(open(&p));
        p.frame(vec![key_event(Key::Backspace, NONE)]);
        assert!(!open(&p));
    }

    #[test]
    fn ime_composition_never_opens_or_feeds_the_list() {
        let mut p = words_probe("x ", "konnichiwa konbanwa", true);
        p.frame(vec![text("ko")]);
        p.frame(vec![Event::Ime(ImeEvent::Preedit {
            text: "n".into(),
            active_range_chars: None,
        })]);
        assert!(!open(&p), "not while composing");
        p.frame(vec![Event::Ime(ImeEvent::Commit("n".into()))]);
        assert_eq!(p.editor.document().text(), "x kon");
        assert!(!open(&p), "a commit does not open it");
        // An open list closes when a composition starts.
        p.frame(vec![text("b")]);
        assert!(open(&p));
        p.frame(vec![Event::Ime(ImeEvent::Preedit {
            text: "a".into(),
            active_range_chars: None,
        })]);
        assert!(!open(&p));
        // The IME keeps the keys while composing: Tab inserts nothing.
        p.frame(vec![key_event(Key::Tab, NONE)]);
        assert_eq!(p.editor.document().text(), "x konb");
    }

    #[test]
    fn column_mode_and_clicks_close_or_block_the_list() {
        let mut p = words_probe("x \nx ", WORDS, true);
        p.frame(vec![text("con")]);
        assert!(open(&p));
        // A click in the text closes it.
        let at = egui::pos2(300.0, 300.0);
        p.frame(vec![
            Event::PointerMoved(at),
            Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: NONE,
            },
            Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: NONE,
            },
        ]);
        assert!(!open(&p));
        // Typing right after a keyboard block selection.
        let mut p = words_probe("ab\nab", WORDS, true);
        p.editor.execute(Command::PlaceCaret {
            at: 2,
            extend: false,
        });
        p.frame(vec![column_event(Key::ArrowDown)]);
        assert_eq!(p.editor.selections().len(), 2);
        p.frame(vec![text("con")]);
        assert!(!open(&p), "column mode");
    }

    #[test]
    fn list_sits_under_the_caret_row_lined_up_with_the_word() {
        let mut p = words_probe("x ", WORDS, true);
        p.frame(vec![text("con")]);
        let out = p.frame(Vec::new());
        let caret = out.platform_output.ime.unwrap().cursor_rect;
        let list = p.view.words_rect.expect("drawn");
        assert!(list.top() >= caret.bottom() - 0.5, "below the caret row");
        let char_w = p
            .ctx
            .fonts_mut(|f| f.glyph_width(&FontId::monospace(16.0), '0'));
        let word_x = caret.left() - 3.0 * char_w;
        // The frame's margin, its edge and the row padding sit left of
        // the words' text column.
        let pad = list.left() + p.ctx.global_style().spacing.menu_margin.leftf() + 1.0 + 8.0;
        assert!(
            (pad - word_x).abs() < 1.0,
            "text at {pad}, word at {word_x}"
        );
        assert!(list.width() >= 160.0 && list.width() <= 480.0 + 40.0);
        // Near the bottom of the pane it flips above the row.
        let lines = "x\n".repeat(60);
        let mut p = words_probe(&lines, WORDS, true);
        p.view.reveal();
        p.settle();
        p.frame(vec![text("con")]);
        let out = p.frame(Vec::new());
        let caret = out.platform_output.ime.unwrap().cursor_rect;
        let list = p.view.words_rect.expect("drawn");
        assert!(list.bottom() <= caret.top() + 0.5, "above the caret row");
        assert!(list.height() <= 8.0 * 30.0 + 40.0, "at most eight rows");
    }

    #[test]
    fn list_is_an_accessible_list_box_with_the_editor_pointing_at_it() {
        let mut p = words_probe("x ", WORDS, true);
        p.frame(vec![text("con")]);
        p.view.announce_words("5 suggestions".into());
        p.frame(vec![key_event(Key::ArrowDown, NONE)]);
        let out = p.frame(Vec::new());
        let update = out.platform_output.accesskit_update.unwrap();
        let find = |pred: &dyn Fn(&egui::accesskit::Node) -> bool| {
            update
                .nodes
                .iter()
                .find(|(_, n)| pred(n))
                .map(|(id, n)| (*id, n.clone()))
        };
        let (_, list) = find(&|n| n.role() == egui::accesskit::Role::ListBox).expect("a list box");
        assert_eq!(list.label(), Some("Suggestions"));
        let (row, option) = find(&|n| {
            n.role() == egui::accesskit::Role::ListBoxOption && n.is_selected() == Some(true)
        })
        .expect("the selected option");
        assert_eq!(option.label(), Some("config"));
        assert_eq!(option.position_in_set(), Some(2));
        assert_eq!(option.size_of_set(), Some(5));
        let editor = p.view.widget_id.unwrap().accesskit_id();
        let (_, ed) = find(&|n| n.role() == egui::accesskit::Role::MultilineTextInput).unwrap();
        assert_eq!(ed.active_descendant(), Some(row));
        let _ = editor;
        let (_, status) = find(&|n| n.role() == egui::accesskit::Role::Status).unwrap();
        assert_eq!(status.label(), Some("5 suggestions"));
        assert_eq!(status.live(), Some(egui::accesskit::Live::Polite));
        // Narrowing by typing keeps the announcement (not read again).
        p.frame(vec![text("s")]);
        let out = p.frame(Vec::new());
        let update = out.platform_output.accesskit_update.unwrap();
        let said = update
            .nodes
            .iter()
            .find(|(_, n)| n.role() == egui::accesskit::Role::Status)
            .and_then(|(_, n)| n.label().map(str::to_owned));
        assert_eq!(said.as_deref(), Some("5 suggestions"));
        // Closed: nothing is said, and no list box is left.
        p.frame(vec![key_event(Key::Escape, NONE)]);
        let out = p.frame(Vec::new());
        let update = out.platform_output.accesskit_update.unwrap();
        assert!(
            !update
                .nodes
                .iter()
                .any(|(_, n)| n.role() == egui::accesskit::Role::ListBox)
        );
    }

    #[test]
    fn a_long_run_before_the_caret_is_not_looked_at() {
        let long = "a".repeat(5000);
        let mut p = words_probe(&long, &format!("{long}b"), true);
        p.frame(vec![text("a")]);
        assert!(!open(&p));
        p.view.complete_word();
        p.frame(Vec::new());
        assert!(p.view.words_none);
    }
}
