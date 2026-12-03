//! Word completion's suggestion list (#465, docs/UX.md rule 2): a short
//! list under the caret's row, lined up with the word being completed.
//! The editor keeps keyboard focus; this module holds the list's state,
//! its keys and its drawing. Candidates come from
//! [`text3_app::completion`].

use std::sync::Arc;

use eframe::egui::{self, Event, FontId, Id, Key, Rect, Sense, Stroke, Ui, pos2, vec2};
use text3_app::Editor;
use text3_app::completion::WordIndex;
use text3_core::Revision;
use text3_core::words;

use crate::theme::Palette;

/// Rows shown at once; more scroll.
pub const VISIBLE_ROWS: usize = 8;
/// The list's width range (points).
const MIN_WIDTH: f32 = 160.0;
const MAX_WIDTH: f32 = 480.0;
/// Row padding (spacing tokens).
const PAD_X: f32 = 8.0;
const PAD_Y: f32 = 4.0;
/// The longest word typed so far that is looked up (graphemes); a caret
/// after a longer run (encoded data) gets no list and costs nothing more.
const MAX_PREFIX: usize = 100;

/// What the shell gives a view for word completion.
#[derive(Debug, Clone, Default)]
pub struct WordSources {
    /// The current document's words, the other open tabs', the language's
    /// keywords, in that order; empty while no index is ready.
    pub indexes: Arc<Vec<Arc<WordIndex>>>,
    /// The list may open by itself while typing (a code, configuration or
    /// data file up to the highlighting limit, the setting on).
    pub auto: bool,
    /// The list's accessible name ("Suggestions").
    pub name: String,
}

impl WordSources {
    pub fn lookup(&self, prefix: &str, fuzzy: bool) -> Vec<String> {
        let list: Vec<&WordIndex> = self.indexes.iter().map(|i| &**i).collect();
        text3_app::completion::candidates(&list, prefix, fuzzy)
    }
}

/// An open suggestion list.
#[derive(Debug)]
pub struct WordList {
    pub items: Vec<String>,
    pub selected: usize,
    /// Where the primary caret's word starts (char index).
    pub start: usize,
    /// The word typed so far (the same before every caret).
    pub prefix: String,
    /// Opened with Complete Word (Return accepts, fuzzy matches included).
    pub on_demand: bool,
    /// Up/Down moved the selection (then Return accepts).
    pub moved: bool,
    /// The text and caret the list was made for.
    pub revision: Revision,
    pub head: usize,
    /// The frame the list was last shown in.
    pub frame: u64,
    /// Scroll the rows to this offset (rows) when drawn next.
    pub scroll_to: Option<usize>,
    /// The first row in view, for paging.
    pub top: usize,
}

/// What a key does to an open list.
#[derive(Debug, PartialEq, Eq)]
pub enum ListKey {
    /// Taken by the list (moved the selection).
    Moved,
    /// Accept the selected word.
    Accept,
    /// Esc: close, and do not open again for this word.
    Dismiss,
    /// Close the list; the editor handles the key as usual.
    Close,
    /// Not a list key.
    Pass,
}

impl WordList {
    pub fn new(items: Vec<String>, start: usize, prefix: String, on_demand: bool) -> Self {
        Self {
            items,
            selected: 0,
            start,
            prefix,
            on_demand,
            moved: false,
            revision: Revision(0),
            head: 0,
            frame: 0,
            scroll_to: Some(0),
            top: 0,
        }
    }

    pub fn selected_word(&self) -> Option<&str> {
        self.items.get(self.selected).map(String::as_str)
    }

    /// New candidates for a longer or shorter prefix: the first one is
    /// selected again.
    pub fn refilter(&mut self, items: Vec<String>, prefix: String) {
        self.items = items;
        self.prefix = prefix;
        self.selected = 0;
        self.moved = false;
        self.scroll_to = Some(0);
    }

    /// Whether the list still fits the text: the same word before the
    /// same caret as when it was last made (no edit since).
    pub fn fits(&self, editor: &Editor) -> bool {
        editor.document().revision() == self.revision
            && editor.selections().primary().head == self.head
            && typed_word(editor)
                .is_some_and(|(start, prefix)| start == self.start && prefix == self.prefix)
    }

    /// Up/Down wrap, Page Up/Down move a page, Tab accepts, Return accepts
    /// only on demand or after Up/Down (#465 G1 finding 2), Esc closes.
    pub fn key(&mut self, event: &Event) -> ListKey {
        let Event::Key {
            key,
            pressed: true,
            modifiers: m,
            ..
        } = event
        else {
            return ListKey::Pass;
        };
        let plain = m.is_none();
        let n = self.items.len().max(1);
        match key {
            Key::ArrowDown | Key::ArrowUp if plain => {
                self.selected = if *key == Key::ArrowDown {
                    (self.selected + 1) % n
                } else {
                    (self.selected + n - 1) % n
                };
                self.moved = true;
                self.follow();
                ListKey::Moved
            }
            Key::PageDown | Key::PageUp if plain => {
                self.selected = if *key == Key::PageDown {
                    (self.selected + VISIBLE_ROWS).min(n - 1)
                } else {
                    self.selected.saturating_sub(VISIBLE_ROWS)
                };
                self.moved = true;
                self.follow();
                ListKey::Moved
            }
            Key::Tab if plain => ListKey::Accept,
            Key::Enter if plain && (self.on_demand || self.moved) => ListKey::Accept,
            Key::Escape if plain => ListKey::Dismiss,
            // Return after typing starts a new line; caret moves, other
            // keys and shortcuts close the list.
            Key::Enter
            | Key::ArrowLeft
            | Key::ArrowRight
            | Key::ArrowUp
            | Key::ArrowDown
            | Key::Home
            | Key::End
            | Key::PageUp
            | Key::PageDown
            | Key::Tab
            | Key::Escape => ListKey::Close,
            _ if m.command || m.ctrl || m.mac_cmd => ListKey::Close,
            _ => ListKey::Pass,
        }
    }

    /// Keep the selected row in view.
    fn follow(&mut self) {
        if self.selected < self.top {
            self.top = self.selected;
        } else if self.selected >= self.top + VISIBLE_ROWS {
            self.top = self.selected + 1 - VISIBLE_ROWS;
        }
        self.scroll_to = Some(self.top);
    }
}

/// The word typed before the carets: `(start of the primary's word,
/// the word so far)`, when nothing is selected and every caret has the
/// same word before it (#465 G1 finding 7).
pub fn typed_word(editor: &Editor) -> Option<(usize, String)> {
    let sels = editor.selections();
    if sels.iter().any(|s| !s.is_empty()) {
        return None;
    }
    let rope = editor.document().rope();
    let head = sels.primary().head;
    let start = words::start_before(rope, head, MAX_PREFIX)?;
    if start == head {
        return None;
    }
    let len = head - start;
    let prefix: String = rope.slice(start..head).into();
    let same = sels.iter().all(|s| {
        s.head >= len
            && words::start_before(rope, s.head, MAX_PREFIX) == Some(s.head - len)
            && rope.slice(s.head - len..s.head) == prefix.as_str()
    });
    same.then_some((start, prefix))
}

/// Ids of the list (its area) and its rows.
pub fn list_id(editor: Id) -> Id {
    editor.with("word-list")
}

pub fn row_id(editor: Id, row: usize) -> Id {
    list_id(editor).with(row)
}

/// Draw `list` with its words' text column at `word_x`, under the
/// caret's row `caret` (above when there is no room below), inside
/// `pane`. Returns the row clicked and the list's rectangle.
#[allow(clippy::too_many_arguments)]
pub fn show(
    ui: &Ui,
    editor: Id,
    list: &mut WordList,
    name: &str,
    font: &FontId,
    word_x: f32,
    caret: Rect,
    pane: Rect,
    palette: &Palette,
) -> (Option<usize>, Rect) {
    let ctx = ui.ctx();
    let id = list_id(editor);
    let row_h = ui.fonts_mut(|f| f.row_height(font)) + 2.0 * PAD_Y;
    // Monospace: the word with the most characters is (about) the widest;
    // one layout instead of one per word on every keystroke.
    let longest = list
        .items
        .iter()
        .max_by_key(|w| w.chars().count())
        .cloned()
        .unwrap_or_default();
    let text_w = ui
        .fonts_mut(|f| f.layout_no_wrap(longest, font.clone(), palette.text))
        .size()
        .x;
    let w = (text_w + 2.0 * PAD_X).clamp(MIN_WIDTH, MAX_WIDTH);
    let stroke = Stroke::new(
        if palette.high_contrast { 2.0 } else { 1.0 },
        palette.control,
    );
    let frame = egui::Frame::menu(ui.style()).stroke(stroke);
    let margin = frame.inner_margin;
    let edge = stroke.width;
    let chrome = margin.sum().y + 2.0 * edge;
    // Under the caret's row, or above it when there is more room there;
    // never over the row: fewer rows show when neither side has room.
    let room_below = pane.bottom() - caret.max.y;
    let room_above = caret.min.y - pane.top();
    let full = list.items.len().min(VISIBLE_ROWS) as f32 * row_h + chrome;
    let below = full <= room_below || room_below >= room_above;
    let room = if below { room_below } else { room_above };
    let fit = (((room - chrome) / row_h).floor().max(1.0)) as usize;
    let shown = list.items.len().min(VISIBLE_ROWS).min(fit);
    let size = vec2(
        w + margin.sum().x + 2.0 * edge,
        shown as f32 * row_h + chrome,
    );
    let x = (word_x - PAD_X - f32::from(margin.left) - edge)
        .min(pane.right() - size.x)
        .max(pane.left());
    let y = if below {
        caret.max.y
    } else {
        caret.min.y - size.y
    };
    let pos = pos2(x, y);
    // A new list area is laid out unseen on its first frame; run the
    // frame again so it shows at once.
    if egui::AreaState::load(ctx, id).is_none() {
        ctx.request_discard("word list");
    }
    let mut clicked = None;
    let n = list.items.len();
    let scroll_to = list.scroll_to.take();
    let response = egui::Area::new(id)
        .order(egui::Order::Foreground)
        .fixed_pos(pos)
        .constrain_to(pane)
        .fade_in(false)
        .accessibility_parent(editor)
        .role(egui::accesskit::Role::ListBox)
        .accessible_name(name)
        .show(ctx, |ui| {
            frame.show(ui, |ui| {
                ui.spacing_mut().item_spacing = egui::Vec2::ZERO;
                let mut area = egui::ScrollArea::vertical()
                    .id_salt("rows")
                    .max_height(shown as f32 * row_h)
                    .auto_shrink([true, true]);
                if let Some(top) = scroll_to {
                    area = area.vertical_scroll_offset(top as f32 * row_h);
                }
                let out = area.show_rows(ui, row_h, n, |ui, rows| {
                    for i in rows {
                        let (rect, _) = ui.allocate_exact_size(vec2(w, row_h), Sense::hover());
                        let rid = row_id(editor, i);
                        // Hover only: the row never takes the pointer or
                        // focus from the editor; a click over it accepts.
                        let r = ui.interact(rect, rid, Sense::hover());
                        let selected = i == list.selected;
                        if selected {
                            ui.painter().rect_filled(rect, 0.0, palette.selection());
                        }
                        let word = &list.items[i];
                        let mut job = egui::text::LayoutJob::simple_singleline(
                            word.clone(),
                            font.clone(),
                            palette.text,
                        );
                        job.wrap = egui::text::TextWrapping::truncate_at_width(w - 2.0 * PAD_X);
                        let galley = ui.fonts_mut(|f| f.layout_job(job));
                        ui.painter()
                            .galley(rect.min + vec2(PAD_X, PAD_Y), galley, palette.text);
                        ctx.accesskit_node_builder(rid, |node| {
                            node.set_role(egui::accesskit::Role::ListBoxOption);
                            node.set_label(word.clone());
                            node.set_selected(selected);
                            node.set_position_in_set(i + 1);
                            node.set_size_of_set(n);
                            node.set_bounds(egui::accesskit::Rect {
                                x0: rect.min.x.into(),
                                y0: rect.min.y.into(),
                                x1: rect.max.x.into(),
                                y1: rect.max.y.into(),
                            });
                        });
                        if r.contains_pointer() && ui.input(|i| i.pointer.primary_clicked()) {
                            clicked = Some(i);
                        }
                    }
                });
                list.top = (out.state.clamped_offset().y / row_h).round() as usize;
            });
        });
    (clicked, response.response.rect)
}

/// Where a list for the word `prefix` ending at the caret `caret` lines
/// its text up: the x of the word's first character.
pub fn word_x(ui: &Ui, prefix: &str, font: &FontId, caret: Rect, palette: &Palette) -> f32 {
    let w = ui
        .fonts_mut(|f| f.layout_no_wrap(prefix.to_owned(), font.clone(), palette.text))
        .size()
        .x;
    caret.min.x - w
}
