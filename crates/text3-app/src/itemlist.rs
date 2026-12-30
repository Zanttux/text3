//! A list whose items a person puts in order: Settings › Toolbar (#548)
//! and the steps of a recipe (#1030). The list is one focusable widget
//! under its rows (as the folder sidebar's tree): the rows take the
//! pointer, the list the keys, and its active option is the selection.
//!
//! Up/Down/Home/End select, Alt+Up/Down move the selected item, Delete or
//! Backspace removes it, dragging moves one. The caller changes its items
//! by the returned [`Op`] and says where the item went ([`ItemList::moved`]).

use eframe::egui::{self, Id, Rect, Sense, Ui};

use crate::barwidgets::Announcer;
use crate::theme;

/// A row's height: a 24 px target (UX rule 9).
pub const ROW: f32 = 24.0;
/// The list is at least this many rows tall.
const MIN_ROWS: usize = 4;

/// Settings › Toolbar's list.
pub fn toolbar_id() -> Id {
    Id::unique("text3-toolbar-items")
}

/// The recipe editor's steps.
pub fn steps_id() -> Id {
    Id::unique("text3-recipe-steps")
}

/// Whether one of the lists has the keyboard: its keys are then its own,
/// not the editor's shortcuts.
pub fn focused(ctx: &egui::Context) -> bool {
    ctx.memory(|m| m.focused())
        .is_some_and(|f| f == toolbar_id() || f == steps_id())
}

/// The keys a list uses itself (with or without Alt).
pub fn is_list_key(key: egui::Key) -> bool {
    use egui::Key;
    matches!(
        key,
        Key::ArrowUp | Key::ArrowDown | Key::Home | Key::End | Key::Delete | Key::Backspace
    )
}

/// One row as it is drawn.
pub struct Row {
    pub name: String,
    /// Drawn weaker (a separator).
    pub muted: bool,
}

/// What a person did to the items, at most one thing a frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    /// Row, up.
    Move(usize, bool),
    /// From row, before row (drag and drop).
    MoveTo(usize, usize),
    Remove(usize),
}

/// The list's state between frames.
#[derive(Default)]
pub struct ItemList {
    /// The selected row.
    pub selected: Option<usize>,
    /// The row being dragged.
    drag: Option<usize>,
    /// Read out after a move ("Undo, position 5 of 13").
    announcer: Announcer,
    announce: String,
    /// Give the list keyboard focus on the next frame.
    pub focus_list: bool,
    /// Scroll the selected row into view (moved by keys or a button).
    pub reveal: bool,
}

impl ItemList {
    /// Draw the list, `width` wide and as tall as its rows (the page
    /// scrolls), at least a few rows, so the empty text and drops have
    /// room. `icon` draws the picture of a row in its square.
    #[allow(clippy::too_many_arguments)]
    pub fn show(
        &mut self,
        ui: &mut Ui,
        id: Id,
        name: &str,
        width: f32,
        rows: &[Row],
        empty: &str,
        icon: &dyn Fn(&egui::Painter, Rect, usize),
    ) -> Option<Op> {
        if self.selected.is_some_and(|s| s >= rows.len()) {
            self.selected = rows.len().checked_sub(1);
        }
        let mut op = None;
        let height = ROW * rows.len().max(MIN_ROWS) as f32;
        let area = Rect::from_min_size(ui.cursor().min, egui::vec2(width, height));
        let list_r = ui.interact(area, id, Sense::focusable_noninteractive());
        // Asked for last frame (a row was clicked, an item added).
        if std::mem::take(&mut self.focus_list) {
            list_r.request_focus();
        }
        let options = ui
            .scope_builder(
                egui::UiBuilder::new()
                    .max_rect(area)
                    .layout(egui::Layout::top_down(egui::Align::Min)),
                |ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    ui.set_min_height(height);
                    self.rows(ui, rows, empty, icon, &mut op)
                },
            )
            .inner;
        let selected = self.selected.and_then(|s| options.get(s).copied());
        ui.ctx().accesskit_node_builder(id, |n| {
            n.set_role(egui::accesskit::Role::ListBox);
            n.set_label(name.to_owned());
            set_bounds(n, area);
            if let Some(o) = selected {
                n.set_active_descendant(o.accesskit_id());
            }
        });
        theme::focus_ring_at(ui.ctx(), list_r.id, theme::RingAt::Inside);
        if list_r.has_focus() {
            self.keys(ui, list_r.id, rows.len(), &mut op);
        }
        // The announcement after a move, read out at once.
        self.announcer.show(ui, id.with("moved"), &self.announce);
        op
    }

    /// Read `text` out: where an item is now.
    pub fn moved(&mut self, text: String) {
        self.announce = text;
        self.announcer.now();
    }

    /// The rows; returns each option's id. Clicking selects, dragging
    /// moves (a 2 px accent line where it will drop). The rows are not
    /// Tab stops: the list is, and its active option is the selected row.
    fn rows(
        &mut self,
        ui: &mut Ui,
        rows: &[Row],
        empty: &str,
        icon: &dyn Fn(&egui::Painter, Rect, usize),
        op: &mut Option<Op>,
    ) -> Vec<Id> {
        let p = theme::palette(ui.ctx());
        let mut ids = Vec::with_capacity(rows.len());
        if rows.is_empty() {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.add_space(6.0);
                ui.add(egui::Label::new(egui::RichText::new(empty).color(p.muted)).wrap());
            });
            return ids;
        }
        let top = ui.cursor().min.y;
        let width = ui.available_width();
        for (k, row) in rows.iter().enumerate() {
            let (rect, r) =
                ui.allocate_exact_size(egui::vec2(width, ROW), Sense::CLICK | Sense::DRAG);
            let selected = self.selected == Some(k);
            if ui.is_rect_visible(rect) {
                let painter = ui.painter();
                if selected {
                    painter.rect_filled(rect, 3.0, p.selection());
                } else if r.hovered() && self.drag.is_none() {
                    painter.add(crate::barwidgets::hover_shape(rect, 3.0, p, false));
                }
                // The drag grip: three short lines.
                let cy = rect.center().y;
                let grip = egui::Rangef::new(rect.left() + 6.0, rect.left() + 14.0);
                for dy in [-3.0, 0.0, 3.0] {
                    painter.hline(grip, cy + dy, egui::Stroke::new(1.0, p.muted));
                }
                let square = Rect::from_center_size(
                    egui::pos2(rect.left() + 28.0, cy),
                    egui::vec2(crate::icons::GRID, crate::icons::GRID),
                );
                icon(painter, square, k);
                let text =
                    egui::WidgetText::from(egui::RichText::new(&row.name).color(if row.muted {
                        p.muted
                    } else {
                        p.text
                    }))
                    .into_galley(
                        ui,
                        Some(egui::TextWrapMode::Truncate),
                        (rect.width() - 48.0).max(0.0),
                        egui::TextStyle::Body,
                    );
                let at = egui::pos2(rect.left() + 42.0, cy - text.size().y / 2.0);
                ui.painter().galley(at, text, p.text);
            }
            if selected && std::mem::take(&mut self.reveal) {
                ui.scroll_to_rect(rect, None);
            }
            ui.ctx().accesskit_node_builder(r.id, |n| {
                n.set_role(egui::accesskit::Role::ListBoxOption);
                n.set_label(row.name.clone());
                n.set_selected(selected);
                set_bounds(n, rect);
            });
            // The list takes the focus on the next frame: egui gives it up
            // again in a second pass that still sees the click.
            if r.clicked() || r.drag_started() {
                self.selected = Some(k);
                self.focus_list = true;
                ui.ctx().request_repaint();
            }
            if r.drag_started() {
                self.drag = Some(k);
            }
            ids.push(r.id);
        }
        if let Some(from) = self.drag {
            let (pos, released) = ui.input(|i| (i.pointer.interact_pos(), !i.pointer.any_down()));
            match pos {
                Some(pos) => {
                    let to = ((pos.y - top) / ROW + 0.5)
                        .floor()
                        .clamp(0.0, rows.len() as f32);
                    let to = to as usize;
                    let y = top + to as f32 * ROW;
                    let x = egui::Rangef::new(ui.min_rect().left(), ui.min_rect().left() + width);
                    ui.painter().hline(x, y, egui::Stroke::new(2.0, p.accent));
                    if released {
                        *op = Some(Op::MoveTo(from, to));
                        self.drag = None;
                    }
                }
                None => self.drag = None,
            }
        }
        ids
    }

    /// The focused list's keys: Up/Down (Home/End) select, Alt+Up/Down
    /// move the selected item, Delete removes it.
    fn keys(&mut self, ui: &Ui, list_id: Id, n: usize, op: &mut Option<Op>) {
        ui.memory_mut(|m| {
            m.set_focus_lock_filter(
                list_id,
                egui::EventFilter {
                    vertical_arrows: true,
                    ..Default::default()
                },
            )
        });
        if n == 0 {
            return;
        }
        let sel = self.selected;
        let changed = ui.input_mut(|i| {
            use egui::{Key, Modifiers as M};
            if i.consume_key(M::ALT, Key::ArrowUp) {
                *op = sel.map(|s| Op::Move(s, true));
            } else if i.consume_key(M::ALT, Key::ArrowDown) {
                *op = sel.map(|s| Op::Move(s, false));
            } else if i.consume_key(M::NONE, Key::ArrowUp) {
                self.selected = Some(sel.map_or(0, |s| s.saturating_sub(1)));
            } else if i.consume_key(M::NONE, Key::ArrowDown) {
                self.selected = Some(sel.map_or(0, |s| (s + 1).min(n - 1)));
            } else if i.consume_key(M::NONE, Key::Home) {
                self.selected = Some(0);
            } else if i.consume_key(M::NONE, Key::End) {
                self.selected = Some(n - 1);
            } else if i.consume_key(M::NONE, Key::Delete) || i.consume_key(M::NONE, Key::Backspace)
            {
                *op = sel.map(Op::Remove);
            } else {
                return false;
            }
            true
        });
        // Only a key of the list brings the selection into view, not
        // every frame: the page scrolls freely while the list has focus.
        if changed {
            self.reveal = true;
        }
    }
}

/// A node's bounds (containers built here get none of their own).
pub fn set_bounds(n: &mut egui::accesskit::Node, r: Rect) {
    n.set_bounds(egui::accesskit::Rect {
        x0: r.min.x.into(),
        y0: r.min.y.into(),
        x1: r.max.x.into(),
        y1: r.max.y.into(),
    });
}

/// How wide `text` is on a button.
pub fn text_width(ui: &Ui, text: &str) -> f32 {
    egui::WidgetText::from(text)
        .into_galley(
            ui,
            Some(egui::TextWrapMode::Extend),
            f32::INFINITY,
            egui::TextStyle::Button,
        )
        .size()
        .x
}
