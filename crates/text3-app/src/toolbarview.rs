//! The toolbar (#548): one 30 px row of command buttons above the tabs,
//! hidden by default (View › Show › Toolbar), and its list in Settings ›
//! Toolbar. The items are [`text3_app::toolbar`]'s; each button runs its
//! menu command and shows the command's enabled and checked state.
//!
//! Keyboard: the row is one Tab stop and an F6 region; Left/Right/Home/
//! End move between its buttons (roving focus), Enter or Space runs one,
//! Esc returns to the document. A pointer click leaves the keyboard focus
//! where it was (the shell puts it back).

use eframe::egui::{self, Id, Rect, Response, Role, Sense, Ui, WidgetInfo};
use items::{Appearance, Display};
use text3_app::keymap::Keymap;
use text3_app::toolbar as items;

use crate::barwidgets::Announcer;
use crate::icons;
use crate::menu::{self, Item, ItemState, Label, MenuAction};
use crate::theme;

/// An icon button's target: 28 × 24 with a 16 px icon.
pub const BUTTON: egui::Vec2 = egui::vec2(28.0, 24.0);
/// The space between buttons, and on each side of a separator.
pub const GAP: f32 = 4.0;
/// A text button's widest (its label elided beyond).
pub const TEXT_MAX: f32 = 160.0;
/// A text button's padding left and right of its label.
const TEXT_PAD: f32 = 8.0;
/// A separator's width.
const SEPARATOR: f32 = 1.0;

/// One shown item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Slot {
    Command(MenuAction),
    Separator,
}

/// What the row asks the shell to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    /// Run a command.
    Run(MenuAction),
    /// Open Settings › Toolbar.
    Customize,
    /// Turn the toolbar off.
    Hide,
    /// Remove the item at this index of the settings list.
    Remove(usize),
    Appearance(Display, bool),
}

/// The row's own strings.
pub struct Strings {
    /// The row's accessible name.
    pub name: String,
    /// The More button's name and tooltip.
    pub more: String,
    pub customize: String,
    pub hide: String,
    pub remove: String,
}

/// What the row drew, for the shell's keyboard focus.
#[derive(Debug, Default, Clone)]
pub struct Drawn {
    /// The buttons (and More), left to right.
    pub stops: Vec<Id>,
    /// The one that is the row's Tab stop.
    pub current: Option<Id>,
    /// How many of the stops are commands (the rest is More).
    commands: usize,
}

/// The row's state between frames.
#[derive(Debug, Default)]
pub struct Bar {
    /// The button that is the row's Tab stop, by its place in the row.
    current: usize,
    /// The settings-list index of the button the context menu is for.
    menu_on: Option<usize>,
}

/// How many of the items, `widths` wide, fit in `avail` with [`GAP`]s
/// between them: all, or as many as leave room for the More button.
pub fn fit(widths: &[f32], avail: f32) -> usize {
    let total: f32 = widths.iter().sum::<f32>() + GAP * widths.len().saturating_sub(1) as f32;
    if total <= avail {
        return widths.len();
    }
    let room = avail - BUTTON.x - GAP;
    let mut used = 0.0;
    let mut n = 0;
    for w in widths {
        let next = used + w + if n > 0 { GAP } else { 0.0 };
        if next > room {
            break;
        }
        used = next;
        n += 1;
    }
    n
}

/// A command's label without the "…" of a command that asks for more.
pub fn plain_label(label: &str) -> String {
    label.trim_end_matches('…').to_owned()
}

impl Bar {
    /// Draw the row. `slots` are the shown items with their settings-list
    /// indices; `label` resolves message ids, `state` is the menus' state
    /// of each command.
    // Keep borrowed rendering inputs explicit, as in row(); bundling them
    // would only add a second lifetime-bearing view model.
    #[allow(clippy::too_many_arguments)]
    pub fn show(
        &mut self,
        ui: &mut Ui,
        appearance: &Appearance,
        slots: &[(usize, Slot)],
        s: &Strings,
        label: Label<'_>,
        state: &dyn Fn(MenuAction) -> ItemState,
        keymap: &Keymap,
    ) -> (Option<Event>, Drawn) {
        let mut event = None;
        let mut drawn = Drawn::default();
        let r = crate::barwidgets::toolbar(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = GAP;
                self.row(
                    ui, appearance, slots, s, label, state, keymap, &mut event, &mut drawn,
                );
                let (name, rect) = (s.name.clone(), ui.min_rect());
                ui.ctx().accesskit_node_builder(ui.unique_id(), |n| {
                    n.set_role(egui::accesskit::Role::Toolbar);
                    n.set_label(name);
                    set_bounds(n, rect);
                });
            })
            .response
        });
        let row = r.inner;
        if row.container_secondary_clicked() {
            let at = ui.ctx().pointer_interact_pos();
            self.menu_on = at.and_then(|pos| {
                drawn.stops[..drawn.commands]
                    .iter()
                    .zip(slots.iter().filter(|(_, s)| *s != Slot::Separator))
                    .find(|(id, _)| {
                        ui.ctx()
                            .read_response(**id)
                            .is_some_and(|r| r.rect.contains(pos))
                    })
                    .map(|(_, (i, _))| *i)
            });
        }
        let menu_on = self.menu_on;
        row.container_context_menu(|ui| {
            let (mut display, mut large) = (appearance.display, appearance.large);
            appearance_controls(ui, &mut display, &mut large, label);
            if (display, large) != (appearance.display, appearance.large) {
                event = Some(Event::Appearance(display, large));
            }
            ui.separator();
            if ui.button(&s.customize).clicked() {
                event = Some(Event::Customize);
                ui.close();
            }
            if ui.button(&s.hide).clicked() {
                event = Some(Event::Hide);
                ui.close();
            }
            if let Some(i) = menu_on {
                ui.separator();
                if ui.button(&s.remove).clicked() {
                    event = Some(Event::Remove(i));
                    ui.close();
                }
            }
        });
        (event, drawn)
    }

    #[allow(clippy::too_many_arguments)]
    fn row(
        &mut self,
        ui: &mut Ui,
        appearance: &Appearance,
        slots: &[(usize, Slot)],
        s: &Strings,
        label: Label<'_>,
        state: &dyn Fn(MenuAction) -> ItemState,
        keymap: &Keymap,
        event: &mut Option<Event>,
        drawn: &mut Drawn,
    ) {
        // Each command's state, label and look, then the widths.
        struct Shown {
            action: MenuAction,
            state: ItemState,
            name: String,
            icon: Option<icons::Icon>,
            width: f32,
            text: Option<std::sync::Arc<egui::Galley>>,
        }
        let mut shown: Vec<Option<Shown>> = Vec::with_capacity(slots.len());
        let mut widths = Vec::with_capacity(slots.len());
        for (_, slot) in slots {
            match slot {
                Slot::Separator => {
                    shown.push(None);
                    widths.push(SEPARATOR);
                }
                Slot::Command(action) => {
                    let st = state(*action);
                    let name = plain_label(&label(st.label_id));
                    let icon = resolved_icon(appearance, *action);
                    let show_icon = appearance.display != Display::Text;
                    let text =
                        (appearance.display != Display::Icons || icon.is_none()).then(|| {
                            egui::WidgetText::from(name.as_str()).into_galley(
                                ui,
                                Some(egui::TextWrapMode::Truncate),
                                TEXT_MAX - 2.0 * TEXT_PAD,
                                egui::TextStyle::Body,
                            )
                        });
                    let icon_width = if appearance.large { 24.0 } else { icons::GRID };
                    let width =
                        text.as_ref()
                            .map_or(if appearance.large { 36.0 } else { BUTTON.x }, |g| {
                                (g.size().x
                                    + 2.0 * TEXT_PAD
                                    + if show_icon { icon_width + GAP } else { 0.0 })
                                .ceil()
                                .max(BUTTON.y)
                            });
                    widths.push(width);
                    shown.push(Some(Shown {
                        action: *action,
                        state: st,
                        name,
                        icon: if show_icon { icon } else { None },
                        width,
                        text,
                    }));
                }
            }
        }
        let mut n = fit(&widths, ui.available_width());
        // A separator at the cut is dropped.
        while n > 0 && n < slots.len() && shown[n - 1].is_none() {
            n -= 1;
        }
        let overflow: Vec<Item> = shown[n..]
            .iter()
            .flatten()
            .map(|c| Item::A(c.action))
            .collect();
        let buttons = shown[..n].iter().flatten().count() + usize::from(!overflow.is_empty());
        self.current = self.current.min(buttons.saturating_sub(1));
        let p = theme::palette(ui.ctx());
        let mut focused = None;
        let mut k = 0;
        for item in &shown[..n] {
            let Some(c) = item else {
                let (rect, _) =
                    ui.allocate_exact_size(egui::vec2(SEPARATOR, BUTTON.y), Sense::hover());
                ui.painter().vline(
                    rect.center().x,
                    egui::Rangef::new(rect.center().y - 8.0, rect.center().y + 8.0),
                    egui::Stroke::new(1.0, p.border),
                );
                continue;
            };
            let id = Id::unique(("text3-toolbar", c.action.command_id(), k));
            let size = egui::vec2(c.width, BUTTON.y);
            let shortcut = c.action.shortcut(keymap);
            let checked = c.action.check().map(|_| c.state.checked);
            let r = self.button(ui, id, k, size, &c.name, shortcut, c.state.enabled, checked);
            let color = icon_color(p, &r, c.state.enabled, checked == Some(true));
            let icon_size = if appearance.large { 24.0 } else { icons::GRID };
            if let Some(icon) = &c.icon {
                let rect = if c.text.is_some() {
                    Rect::from_center_size(
                        egui::pos2(
                            r.rect.left() + TEXT_PAD + icon_size / 2.0,
                            r.rect.center().y,
                        ),
                        egui::vec2(icon_size, icon_size),
                    )
                } else {
                    r.rect
                };
                icons::paint_scaled(
                    ui.painter(),
                    rect,
                    icon,
                    color,
                    icons::stroke_width(p.high_contrast),
                    icon_size / icons::GRID,
                );
            }
            if let Some(g) = &c.text {
                let offset = TEXT_PAD
                    + if c.icon.is_some() {
                        icon_size + GAP
                    } else {
                        0.0
                    };
                let at = r.rect.left_center() + egui::vec2(offset, -g.size().y / 2.0);
                ui.painter().galley(at, g.clone(), color);
            }
            if r.has_focus() {
                focused = Some(k);
            }
            if r.clicked() && c.state.enabled {
                *event = Some(Event::Run(c.action));
                self.current = k;
            }
            drawn.stops.push(r.id);
            k += 1;
        }
        drawn.commands = drawn.stops.len();
        if !overflow.is_empty() {
            let id = Id::unique("text3-toolbar-more");
            let open = egui::Popup::is_id_open(ui.ctx(), id.with("popup"));
            let r = self.button(ui, id, k, BUTTON, &s.more, None, true, None);
            let color = icon_color(p, &r, true, open);
            icons::paint(
                ui.painter(),
                r.rect,
                icons::pack_glyph("toolbar.more", icons::MORE),
                color,
                icons::stroke_width(p.high_contrast),
            );
            ui.ctx().accesskit_node_builder(r.id, |n| {
                n.set_has_popup(egui::accesskit::HasPopup::Menu);
                n.set_expanded(open);
            });
            let mut chosen = None;
            crate::barwidgets::status_menu(ui, &r, |ui| {
                ui.set_min_width(200.0);
                menu::draw_items(ui, &overflow, label, state, keymap, &mut chosen);
            });
            if let Some(action) = chosen {
                *event = Some(Event::Run(action));
            }
            if r.has_focus() {
                focused = Some(k);
            }
            drawn.stops.push(r.id);
        }
        drawn.current = drawn.stops.get(self.current).copied();
        // Roving focus: arrow keys move between the buttons.
        if let Some(k) = focused {
            let id = drawn.stops[k];
            ui.memory_mut(|m| {
                m.set_focus_lock_filter(
                    id,
                    egui::EventFilter {
                        horizontal_arrows: true,
                        ..Default::default()
                    },
                )
            });
            let count = drawn.stops.len();
            let to = ui.input_mut(|i| {
                use egui::{Key, Modifiers as M};
                if i.consume_key(M::NONE, Key::ArrowRight) {
                    Some((k + 1) % count)
                } else if i.consume_key(M::NONE, Key::ArrowLeft) {
                    Some((k + count - 1) % count)
                } else if i.consume_key(M::NONE, Key::Home) {
                    Some(0)
                } else if i.consume_key(M::NONE, Key::End) {
                    Some(count - 1)
                } else {
                    None
                }
            });
            if let Some(j) = to {
                self.current = j;
                ui.memory_mut(|m| m.request_focus(drawn.stops[j]));
            } else {
                self.current = k;
            }
            drawn.current = drawn.stops.get(self.current).copied();
        }
    }

    /// One button: the target, its hover, press and checked backgrounds,
    /// tooltip, accessible node and focus ring. Only the row's current
    /// button is a Tab stop.
    #[allow(clippy::too_many_arguments)]
    fn button(
        &self,
        ui: &mut Ui,
        id: Id,
        k: usize,
        size: egui::Vec2,
        name: &str,
        shortcut: Option<egui::KeyboardShortcut>,
        enabled: bool,
        checked: Option<bool>,
    ) -> Response {
        let sense = if k == self.current {
            Sense::click()
        } else {
            Sense::CLICK
        };
        let rect = ui.allocate_space(size).1;
        let r = ui.interact(rect, id, sense);
        let keys = shortcut.map(|s| ui.ctx().format_shortcut(&s));
        let tip = match &keys {
            Some(k) => format!("{name} ({k})"),
            None => name.to_owned(),
        };
        let r = r.on_hover_text(tip);
        if ui.is_rect_visible(rect) {
            let p = theme::palette(ui.ctx());
            let painter = ui.painter();
            if checked == Some(true) {
                painter.rect_filled(rect, 4.0, p.selection());
            }
            if enabled && (r.hovered() || r.is_pointer_button_down_on()) {
                painter.add(crate::barwidgets::hover_shape(
                    rect,
                    4.0,
                    p,
                    r.is_pointer_button_down_on(),
                ));
            }
        }
        r.widget_info(|| match checked {
            Some(c) => WidgetInfo::selected(Role::Button, enabled, c, name),
            None => WidgetInfo::labeled(Role::Button, enabled, name),
        });
        if let Some(k) = keys {
            ui.ctx()
                .accesskit_node_builder(r.id, |n| n.set_keyboard_shortcut(k));
        }
        theme::focus_ring_at(ui.ctx(), r.id, theme::RingAt::Inside);
        r
    }
}

/// The colour of a button's icon or text: `muted` at rest, `text` when
/// hovered, pressed, checked or in high contrast; 40 % when disabled.
fn icon_color(p: &theme::Palette, r: &Response, enabled: bool, on: bool) -> egui::Color32 {
    if !enabled {
        return p.muted.gamma_multiply(0.4);
    }
    if p.high_contrast || on || r.hovered() || r.has_focus() {
        p.text
    } else {
        p.muted
    }
}

// ---------------------------------------------------------------------
// Settings › Toolbar

/// The list's state between frames.
#[derive(Default)]
pub struct Page {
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
    reveal: bool,
}

/// The page's strings.
pub struct PageStrings<'a> {
    pub show: String,
    pub items: String,
    pub move_up: String,
    pub move_down: String,
    pub remove: String,
    pub add_command: String,
    pub add_separator: String,
    pub reset: String,
    pub hint: String,
    pub separator: String,
    pub empty: String,
    /// "{command}, position {position} of {count}".
    pub moved: &'a dyn Fn(&str, usize, usize) -> String,
}

/// What the page asks the shell to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PageEvent {
    /// Open the command palette to add a command.
    AddCommand,
}

/// The id of Settings › Toolbar's list: while it has the focus, its
/// arrow keys are its own, not the editor's shortcuts.
pub fn list_id() -> Id {
    Id::unique("text3-toolbar-items")
}

/// The keys the list uses itself (with or without Alt): while it has the
/// focus, shortcuts on them are not the editor's.
pub fn is_list_key(key: egui::Key) -> bool {
    use egui::Key;
    matches!(
        key,
        Key::ArrowUp | Key::ArrowDown | Key::Home | Key::End | Key::Delete | Key::Backspace
    )
}

/// A change to the list, applied once a frame.
enum Op {
    /// Row, up.
    Move(usize, bool),
    /// From row, before row (drag and drop).
    MoveTo(usize, usize),
    Remove(usize),
    Separator,
    Reset,
}

/// A row's height in the list: a 24 px target (UX rule 9).
const ROW: f32 = 24.0;
/// The list's narrowest.
const LIST_MIN: f32 = 160.0;
/// The list is at least this many rows tall.
const MIN_ROWS: usize = 4;

impl Page {
    /// Settings › Toolbar: "Show the toolbar", the list of items with the
    /// buttons beside it, the hint, and Reset to Default. `items` is the
    /// setting (`None`: `defaults`); `describe` gives an id's label and
    /// command.
    #[allow(clippy::too_many_arguments)]
    pub fn show(
        &mut self,
        ui: &mut Ui,
        visible: &mut bool,
        appearance: &mut Appearance,
        label: Label<'_>,
        items: &mut Option<Vec<String>>,
        defaults: &[String],
        known: &dyn Fn(&str) -> bool,
        describe: &dyn Fn(&str) -> (String, Option<MenuAction>),
        l: &PageStrings<'_>,
    ) -> Option<PageEvent> {
        let mut event = None;
        ui.horizontal_wrapped(|ui| {
            crate::barwidgets::check_box(ui, visible, &l.show);
            appearance_controls(ui, &mut appearance.display, &mut appearance.large, label);
        });
        ui.add_space(8.0);
        ui.strong(&l.items);
        ui.add_space(4.0);
        let list: Vec<String> = items.clone().unwrap_or_else(|| defaults.to_vec());
        let rows = items::rows(&list, known);
        if self.selected.is_some_and(|s| s >= rows.len()) {
            self.selected = rows.len().checked_sub(1);
        }
        let mut op = None;
        let change_icon = label("toolbar-change-icon");
        let reset_icon = label("toolbar-reset-icon");
        let labels = [
            &change_icon,
            &reset_icon,
            &l.move_up,
            &l.move_down,
            &l.remove,
            &l.add_command,
            &l.add_separator,
            &l.reset,
        ];
        // As wide as the longest label, so none wraps (de "Auf Standard
        // zurücksetzen") and all are one width.
        let pad = ui.spacing().button_padding.x;
        let column = (labels
            .iter()
            .map(|t| text_width(ui, t))
            .fold(0.0_f32, f32::max)
            + 2.0 * pad)
            .ceil();
        ui.horizontal_top(|ui| {
            let gap = 12.0;
            let p = theme::palette(ui.ctx());
            let frame = egui::Frame::NONE
                .stroke(egui::Stroke::new(1.0, p.control))
                .corner_radius(4.0)
                .inner_margin(2.0);
            let edges = frame.total_margin().sum().x;
            // A narrow main window: the labels wrap rather than push the
            // page sideways; the list keeps 160 px.
            let room = (ui.available_width() - gap - edges - LIST_MIN).max(80.0);
            let wrap = if column <= room {
                egui::TextWrapMode::Extend
            } else {
                egui::TextWrapMode::Wrap
            };
            let column = column.min(room);
            let w = (ui.available_width() - column - gap - edges).max(LIST_MIN);
            frame.show(ui, |ui| {
                ui.set_width(w);
                // The list is one focusable widget under its rows (as the
                // folder sidebar's tree): the rows take the pointer, the
                // list the keys, and its active option is the selection.
                // As tall as its rows (the page scrolls), at least a few
                // rows, so the empty state and drops have room.
                let list_id = list_id();
                let height = ROW * rows.len().max(MIN_ROWS) as f32;
                let area = Rect::from_min_size(ui.cursor().min, egui::vec2(w, height));
                let list_r = ui.interact(area, list_id, Sense::focusable_noninteractive());
                // Asked for last frame (a row was clicked, a command added).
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
                            self.rows(ui, &list, &rows, appearance, describe, l, &mut op)
                        },
                    )
                    .inner;
                let selected = self.selected.and_then(|s| options.get(s).copied());
                let name = l.items.clone();
                ui.ctx().accesskit_node_builder(list_id, |n| {
                    n.set_role(egui::accesskit::Role::ListBox);
                    n.set_label(name);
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
                self.announcer
                    .show(ui, Id::unique("text3-toolbar-moved"), &self.announce);
            });
            ui.vertical(|ui| {
                ui.set_width(column);
                let sel = self.selected;
                let n = rows.len();
                let button = |ui: &mut Ui, text: &str, on: bool| {
                    ui.add_enabled(
                        on,
                        egui::Button::new(text)
                            .wrap_mode(wrap)
                            .min_size(egui::vec2(column, 0.0)),
                    )
                    .clicked()
                };
                if button(ui, &l.move_up, sel.is_some_and(|s| s > 0)) {
                    op = sel.map(|s| Op::Move(s, true));
                }
                if button(ui, &l.move_down, sel.is_some_and(|s| s + 1 < n)) {
                    op = sel.map(|s| Op::Move(s, false));
                }
                if button(ui, &l.remove, sel.is_some()) {
                    op = sel.map(Op::Remove);
                }
                let selected_action = sel
                    .and_then(|s| rows.get(s))
                    .and_then(|&i| MenuAction::from_id(&list[i]));
                ui.add_enabled_ui(selected_action.is_some(), |ui| {
                    appearance_menu(ui, label("toolbar-change-icon"), |ui| {
                        egui::ScrollArea::vertical()
                            .max_height(240.0)
                            .show(ui, |ui| {
                                for action in MenuAction::ALL {
                                    if let Some(icon) = icons::themed(action) {
                                        ui.horizontal(|ui| {
                                            let (rect, _) =
                                                ui.allocate_exact_size(BUTTON, Sense::hover());
                                            icons::paint(
                                                ui.painter(),
                                                rect,
                                                icon,
                                                theme::palette(ui.ctx()).text,
                                                icons::stroke_width(
                                                    theme::palette(ui.ctx()).high_contrast,
                                                ),
                                            );
                                            let choice =
                                                ui.button(plain_label(&label(action.label_id())));
                                            if choice.gained_focus() {
                                                choice.scroll_to_me(None);
                                            }
                                            if choice.clicked() {
                                                if let Some(selected) = selected_action {
                                                    appearance.icons.insert(
                                                        selected.command_id().to_owned(),
                                                        action.command_id().to_owned(),
                                                    );
                                                }
                                                ui.close();
                                            }
                                        });
                                    }
                                }
                            });
                    });
                    if button(
                        ui,
                        &label("toolbar-reset-icon"),
                        selected_action
                            .is_some_and(|a| appearance.icons.contains_key(a.command_id())),
                    ) && let Some(action) = selected_action
                    {
                        appearance.icons.remove(action.command_id());
                    }
                });
                ui.add_space(8.0);
                if button(ui, &l.add_command, true) {
                    event = Some(PageEvent::AddCommand);
                }
                if button(ui, &l.add_separator, true) {
                    op = Some(Op::Separator);
                }
                // Beside the list, not under it: in view however long
                // the list grows.
                ui.add_space(8.0);
                if button(ui, &l.reset, items.is_some()) {
                    op = Some(Op::Reset);
                }
            });
        });
        ui.add_space(4.0);
        let p = theme::palette(ui.ctx());
        ui.add(egui::Label::new(egui::RichText::new(&l.hint).color(p.muted)).wrap());
        let Some(op) = op else {
            return event;
        };
        let list = items.get_or_insert_with(|| defaults.to_vec());
        self.reveal = true;
        match op {
            Op::Move(row, up) => {
                if let Some(to) = items::move_row(list, known, row, up) {
                    self.selected = Some(to);
                    self.moved(list, known, describe, to, l);
                }
            }
            Op::MoveTo(from, to) => {
                if let Some(at) = items::move_to(list, known, from, to) {
                    self.selected = Some(at);
                    if at != from {
                        self.moved(list, known, describe, at, l);
                    }
                }
            }
            Op::Remove(row) => {
                self.selected = items::remove_row(list, known, row);
            }
            Op::Separator => {
                let at = items::insert_after(list, known, self.selected, items::SEPARATOR);
                self.selected = Some(at);
            }
            Op::Reset => {
                *items = None;
                self.selected = None;
            }
        }
        event
    }

    /// Add command `id` after the selected row, or select its row when it
    /// is already on the toolbar (no duplicates).
    pub fn add(
        &mut self,
        items: &mut Option<Vec<String>>,
        defaults: &[String],
        known: &dyn Fn(&str) -> bool,
        id: &str,
    ) {
        let list = items.get_or_insert_with(|| defaults.to_vec());
        let rows = items::rows(list, known);
        if let Some(row) = rows.iter().position(|&i| list[i] == id) {
            self.selected = Some(row);
        } else {
            self.selected = Some(items::insert_after(list, known, self.selected, id));
        }
        self.focus_list = true;
        self.reveal = true;
    }

    fn moved(
        &mut self,
        list: &[String],
        known: &dyn Fn(&str) -> bool,
        describe: &dyn Fn(&str) -> (String, Option<MenuAction>),
        row: usize,
        l: &PageStrings<'_>,
    ) {
        let rows = items::rows(list, known);
        let id = &list[rows[row]];
        let name = if id == items::SEPARATOR {
            l.separator.clone()
        } else {
            describe(id).0
        };
        self.announce = (l.moved)(&name, row + 1, rows.len());
        self.announcer.now();
    }

    /// The rows; returns each option's id. Clicking selects, dragging
    /// moves (a 2 px accent line where it will drop). The rows are not
    /// Tab stops: the list is, and its active option is the selected row.
    #[allow(clippy::too_many_arguments)]
    fn rows(
        &mut self,
        ui: &mut Ui,
        list: &[String],
        rows: &[usize],
        appearance: &Appearance,
        describe: &dyn Fn(&str) -> (String, Option<MenuAction>),
        l: &PageStrings<'_>,
        op: &mut Option<Op>,
    ) -> Vec<Id> {
        let p = theme::palette(ui.ctx());
        let mut ids = Vec::with_capacity(rows.len());
        if rows.is_empty() {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.add_space(6.0);
                ui.add(egui::Label::new(egui::RichText::new(&l.empty).color(p.muted)).wrap());
            });
            return ids;
        }
        let top = ui.cursor().min.y;
        let width = ui.available_width();
        let font = egui::TextStyle::Body.resolve(ui.style());
        for (k, &i) in rows.iter().enumerate() {
            let id = &list[i];
            let sep = id == items::SEPARATOR;
            let (name, action) = if sep {
                (l.separator.clone(), None)
            } else {
                describe(id)
            };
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
                let icon = Rect::from_center_size(
                    egui::pos2(rect.left() + 28.0, cy),
                    egui::vec2(icons::GRID, icons::GRID),
                );
                let width = icons::stroke_width(p.high_contrast);
                match action.and_then(|a| resolved_icon(appearance, a)) {
                    _ if sep => {
                        painter.hline(icon.x_range(), cy, egui::Stroke::new(1.0, p.muted));
                    }
                    Some(shape) => icons::paint(painter, icon, shape, p.text, width),
                    None => {
                        painter.text(
                            icon.center(),
                            egui::Align2::CENTER_CENTER,
                            "Aa",
                            egui::FontId::proportional(font.size * 0.85),
                            p.muted,
                        );
                    }
                }
                let text = egui::WidgetText::from(egui::RichText::new(&name).color(if sep {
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
                n.set_label(name.clone());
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
fn set_bounds(n: &mut egui::accesskit::Node, r: Rect) {
    n.set_bounds(egui::accesskit::Rect {
        x0: r.min.x.into(),
        y0: r.min.y.into(),
        x1: r.max.x.into(),
        y1: r.max.y.into(),
    });
}

fn text_width(ui: &Ui, text: &str) -> f32 {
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

/// Unknown saved icon ids fall back to the action's original drawing.
fn resolved_icon(appearance: &Appearance, action: MenuAction) -> Option<icons::Icon> {
    appearance
        .icons
        .get(action.command_id())
        .and_then(|id| MenuAction::from_id(id))
        .and_then(icons::themed)
        .or_else(|| icons::themed(action))
}

/// Shared settings and context-menu choices, localized only when opened.
fn appearance_controls(ui: &mut Ui, display: &mut Display, large: &mut bool, label: Label<'_>) {
    appearance_menu(ui, label("toolbar-display"), |ui| {
        for (value, key) in [
            (Display::Icons, "toolbar-icons-only"),
            (Display::IconsAndText, "toolbar-icons-text"),
            (Display::Text, "toolbar-text-only"),
        ] {
            if ui.radio_value(display, value, label(key)).clicked() {
                ui.close();
            }
        }
    });
    appearance_menu(ui, label("toolbar-icon-size"), |ui| {
        for (value, key) in [(false, "toolbar-icon-small"), (true, "toolbar-icon-large")] {
            if ui.radio_value(large, value, label(key)).clicked() {
                ui.close();
            }
        }
    });
}

/// Keep keyboard navigation in Settings after choosing an item or dismissing
/// its menu. Otherwise the disappearing menu item leaves focus in the editor.
fn appearance_menu(ui: &mut Ui, name: String, contents: impl FnOnce(&mut Ui)) {
    let menu = ui.menu_button(name, contents);
    let popup = egui::Popup::default_response_id(&menu.response);
    let open = egui::Popup::is_id_open(ui.ctx(), popup);
    let memory = menu.response.id.with("appearance-open");
    let was_open = ui.ctx().data_mut(|d| {
        let previous = d.get_temp::<bool>(memory).unwrap_or(false);
        d.insert_temp(memory, open);
        previous
    });
    if (was_open || menu.inner.is_some()) && !open && !ui.input(|i| i.pointer.any_pressed()) {
        // The enclosing Settings window must not receive the same Escape.
        ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape));
        menu.response.request_focus();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saved_icon_override_changes_the_drawing_and_reset_restores_it() {
        use text3_app::settings::Settings;
        let mut settings = Settings::default();
        let action = MenuAction::from_id("file.new").unwrap();
        let replacement = MenuAction::from_id("file.open").unwrap();
        let original = resolved_icon(&settings.toolbar_appearance, action).unwrap();
        settings.toolbar_appearance.read_icon("file.new:file.open");
        let mut loaded = Settings::decode(&settings.encode()).unwrap();
        let changed = resolved_icon(&loaded.toolbar_appearance, action).unwrap();
        assert_eq!(
            changed,
            icons::Icon::Builtin(icons::of(replacement).unwrap())
        );
        assert_ne!(changed, original);
        loaded.toolbar_appearance.icons.remove("file.new");
        let reset = Settings::decode(&loaded.encode()).unwrap();
        assert_eq!(
            resolved_icon(&reset.toolbar_appearance, action),
            Some(original.clone())
        );
        loaded.toolbar_appearance.read_icon("file.new:future.icon");
        assert_eq!(
            resolved_icon(&loaded.toolbar_appearance, action),
            Some(original.clone())
        );
    }

    #[test]
    fn everything_fits_or_more_takes_the_end() {
        let w = [28.0, 28.0, 1.0, 28.0];
        let total = 28.0 * 3.0 + 1.0 + 3.0 * GAP;
        assert_eq!(fit(&w, total), 4);
        assert_eq!(fit(&w, total - 1.0), 2, "room for two and More");
        assert_eq!(fit(&w, 0.0), 0);
        assert_eq!(fit(&[], 0.0), 0);
    }
}
