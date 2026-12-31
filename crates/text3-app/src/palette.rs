//! Command palette: fuzzy-search every menu command and run it. The same
//! popup lists headings (Go to Heading) and takes a line number (Go to
//! Line).

use eframe::egui::{self, Key};
use text3_app::fuzzy;

use crate::menu::MenuAction;
use crate::theme;

/// What the palette is showing.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    #[default]
    Commands,
    GoToLine,
    Headings,
    Recent,
    /// How many times to play the recorded macro.
    MacroTimes,
    /// Name for saving the recorded macro.
    MacroSave,
    /// Pick a saved macro to play.
    MacroPlaySaved,
    /// Text or a number sequence for every cursor (Column Editor).
    InsertAtCursors,
    /// Pick the tab to compare the active one with (#192).
    CompareWith,
    /// Pick a bookmarked line of the active tab.
    Bookmarks,
    /// Pick a saved macro to delete.
    MacroDeleteSaved,
    /// Goto Anything: files, `:line`, `@symbol`, `#text`.
    Anything,
    /// Pick the syntax language of the active tab (#479).
    Language,
    /// Pick a command to add to the toolbar (#548).
    AddToToolbar,
    /// Pick a recipe to run (#956).
    Recipes,
    /// Pick an example recipe to copy (#1028).
    CopyExample,
    /// Pick a recipe to edit (#1030).
    RecipeEdit,
    /// Pick a step to add to the recipe being edited (#1030).
    RecipeStep,
    /// Name for saving the last actions as a recipe (#957).
    RecipeSave,
    /// Pick a text command of an extension to run (#1211).
    #[cfg(feature = "extension-code")]
    ExtensionCommands,
}

/// One runnable entry as shown in the palette.
pub struct Entry<T = MenuAction> {
    pub action: T,
    pub label: String,
    pub shortcut: String,
    pub enabled: bool,
}

#[derive(Default)]
pub struct Palette {
    pub open: bool,
    pub mode: Mode,
    /// Counts [`Self::open`], so that a list can be kept for one opening.
    pub opening: u32,
    query: String,
    selected: usize,
    /// The entry highlighted when last shown, and how many entries there
    /// were.
    highlighted: Option<(usize, usize)>,
    /// How many entries at the end were the same ones before the list grew
    /// ([`Self::keep_tail`]).
    keep_tail: Option<usize>,
    /// Counts those changes: part of each row's id, so that a click begun
    /// on a row does not land on the one that took its place.
    generation: u32,
    /// The input time of the first shown frame.
    opened_at: Option<f64>,
    /// The user has moved the selection or typed since opening.
    touched: bool,
    focus: bool,
    /// Start the list at the top when the palette opens.
    scroll_reset: bool,
    /// Scroll the selected row into view on the next shown frame
    /// ([`Self::open_at`]).
    reveal_selected: bool,
    /// The input field's widget id, last shown.
    pub field: Option<egui::Id>,
    /// The last choice was made with Cmd/Ctrl+Enter.
    pub command_enter: bool,
    /// The right-hand text of the entries is a note ("On the toolbar",
    /// #548), not a shortcut: screen readers hear it as the option's
    /// description instead of part of its name.
    pub notes: bool,
}

const MAX_ROWS: usize = 12;

/// Rows that arrive this soon (seconds) after opening, before the user has
/// done anything, do not take the highlight away from the top.
const EARLY_ROWS: f64 = 0.3;

/// The scroll offset that puts row `row` of a list in the middle of its
/// scroll area, `view` tall, when every row takes `step` (its height and
/// the spacing after it): the current choice when a list opens (#479,
/// #481). Set before the rows are laid out, so the first shown frame is
/// already scrolled. The scroll area keeps it within the list.
pub fn centred_offset(row: usize, step: f32, view: f32) -> f32 {
    (row as f32 * step + step / 2.0 - view / 2.0).max(0.0)
}

impl Palette {
    pub fn open(&mut self, mode: Mode) {
        self.open = true;
        self.opening = self.opening.wrapping_add(1);
        self.mode = mode;
        self.scroll_reset = true;
        self.query.clear();
        self.selected = 0;
        self.highlighted = None;
        self.keep_tail = None;
        self.opened_at = None;
        self.touched = false;
        self.focus = true;
        self.command_enter = false;
        self.reveal_selected = false;
    }

    /// Open on row `row` of the unfiltered list (the current choice),
    /// scrolled into view on the first frame.
    pub fn open_at(&mut self, mode: Mode, row: usize) {
        self.open(mode);
        self.selected = row;
        self.reveal_selected = true;
    }

    /// Select row `row` of the unfiltered list and scroll it into view on
    /// the next shown frame (the list changed under an empty query).
    pub fn select(&mut self, row: usize) {
        self.selected = row;
        self.reveal_selected = true;
    }

    /// Rows are about to be put into the list before its last `tail`
    /// entries (files read in the background, #1028). Entries before those
    /// keep their index. The next shown frame keeps the highlight on its
    /// entry; but when that comes within [`EARLY_ROWS`] of opening and the
    /// user has not moved, typed, pressed Enter or used the pointer button,
    /// the list starts again at its first row.
    pub fn keep_tail(&mut self, tail: usize) {
        self.keep_tail = Some(tail);
        self.generation = self.generation.wrapping_add(1);
    }

    /// Put back text typed before (the palette reopened).
    pub fn set_query(&mut self, query: &str) {
        query.clone_into(&mut self.query);
    }

    /// The text typed so far.
    pub fn query(&self) -> &str {
        &self.query
    }

    /// Draw the palette; returns the command to run, if one was chosen.
    /// Entries are fuzzy-filtered by their labels.
    pub fn show<T: Copy>(
        &mut self,
        ctx: &egui::Context,
        entries: &[Entry<T>],
        hint: &str,
    ) -> Option<T> {
        if !self.open {
            return None;
        }
        let labels: Vec<&str> = entries.iter().map(|e| e.label.as_str()).collect();
        let ranked: Vec<usize> = fuzzy::rank(&self.query, &labels);
        self.show_ranked(ctx, entries, &ranked, hint, None)
    }

    /// Draw the palette with the caller's ranking of `entries` (indices,
    /// best first) for the current [`Self::query`], and an optional note
    /// under the list.
    pub fn show_ranked<T: Copy>(
        &mut self,
        ctx: &egui::Context,
        entries: &[Entry<T>],
        ranked: &[usize],
        hint: &str,
        note: Option<&str>,
    ) -> Option<T> {
        if !self.open {
            return None;
        }
        let p = theme::palette(ctx);
        if self.selected >= ranked.len() {
            self.selected = ranked.len().saturating_sub(1);
        }
        let (down, up, mut enter, escape, command) = ctx.input(|i| {
            (
                i.key_pressed(Key::ArrowDown),
                i.key_pressed(Key::ArrowUp),
                i.key_pressed(Key::Enter),
                i.key_pressed(Key::Escape),
                i.modifiers.command,
            )
        });
        let (time, pointer) = ctx.input(|i| {
            let p = &i.pointer;
            (i.time, p.any_down() || p.any_pressed() || p.any_released())
        });
        let early = time - *self.opened_at.get_or_insert(time) <= EARLY_ROWS;
        let landed = self.keep_tail.take();
        let moved = landed.zip(self.highlighted);
        let followed = moved.is_some();
        // Nothing was highlighted before the list grew: Enter in that frame
        // would run an entry nobody has seen. The field keeps the keys.
        if landed.is_some() && self.highlighted.is_none() && enter {
            enter = false;
            self.focus = true;
        }
        if let Some((tail, (was, len))) = moved {
            if early && !self.touched && self.query.is_empty() && !enter && !pointer {
                self.selected = 0;
                self.scroll_reset = true;
            } else {
                // From the end for the tail, which moved; else from the start.
                let now = if was + tail >= len {
                    entries.len().checked_sub(len - was)
                } else {
                    Some(was)
                };
                if let Some(row) = ranked.iter().position(|&i| Some(i) == now) {
                    self.selected = row;
                    self.reveal_selected = true;
                }
            }
        }
        // Enter in the frame where the list grew was pressed at the list as
        // it was: an arrow in the same frame would choose an unseen row.
        let (down, up) = if followed && enter {
            (false, false)
        } else {
            (down, up)
        };
        self.touched |= down || up;
        if down && !ranked.is_empty() {
            self.selected = (self.selected + 1) % ranked.len();
        }
        if up && !ranked.is_empty() {
            self.selected = (self.selected + ranked.len() - 1) % ranked.len();
        }
        let mut chosen = None;
        let mut typed = false;
        let width = 520.0_f32.min(ctx.content_rect().width() - 32.0);
        let area = egui::Area::new(egui::Id::unique("text3-palette"))
            .order(egui::Order::Foreground)
            .anchor(egui::Align2::CENTER_TOP, egui::vec2(0.0, 56.0))
            .show(ctx, |ui| {
                egui::Frame::popup(ui.style())
                    .fill(p.surface)
                    .stroke(egui::Stroke::new(1.0, p.border))
                    .inner_margin(egui::Margin::same(8))
                    .show(ui, |ui| {
                        ui.set_width(width);
                        let field = egui::TextEdit::singleline(&mut self.query)
                            .id_salt("text3-palette-query")
                            .hint_text(hint)
                            .desired_width(f32::INFINITY);
                        let r = ui.add(field).accessible_name(hint);
                        self.field = Some(r.id);
                        if std::mem::take(&mut self.focus) {
                            r.request_focus();
                        }
                        typed = r.changed();
                        if typed {
                            self.touched = true;
                            self.selected = 0;
                        }

                        ui.add_space(4.0);
                        // Row: text, frame margins (2 × 4) and the spacing between rows.
                        // (A horizontal row is at least `interact_size.y` tall.)
                        let row_h = ui
                            .text_style_height(&egui::TextStyle::Body)
                            .max(ui.spacing().interact_size.y)
                            + 8.0
                            + ui.spacing().item_spacing.y;
                        let mut list = egui::ScrollArea::vertical();
                        if std::mem::take(&mut self.scroll_reset) {
                            list = list.vertical_scroll_offset(0.0);
                        }
                        // The current choice in view ([`Self::open_at`]);
                        // not in an invisible sizing pass, whose scrolling
                        // is not kept.
                        if !ui.is_sizing_pass() && std::mem::take(&mut self.reveal_selected) {
                            let view = row_h * MAX_ROWS as f32;
                            list = list.vertical_scroll_offset(centred_offset(
                                self.selected,
                                row_h,
                                view,
                            ));
                        }
                        // For screen readers: a list box whose options
                        // carry the selection; the selected one is spoken
                        // as it changes while typing goes on in the field.
                        ui.ctx().accesskit_node_builder(ui.unique_id(), |n| {
                            n.set_role(egui::accesskit::Role::ListBox);
                            n.set_label(hint);
                        });
                        list.max_height(row_h * MAX_ROWS as f32)
                            .min_scrolled_height(row_h * ranked.len().min(MAX_ROWS) as f32)
                            .auto_shrink([false, true])
                            .show(ui, |ui| {
                                for (row, &i) in ranked.iter().enumerate() {
                                    let e = &entries[i];
                                    let active = row == self.selected;
                                    let fill = if active {
                                        p.accent.gamma_multiply(0.25)
                                    } else {
                                        egui::Color32::TRANSPARENT
                                    };
                                    // What the row shows is part of its node's id:
                                    // a screen reader's click aimed at an entry
                                    // that has gone finds nothing (#1091).
                                    let key = (
                                        "text3-palette-option",
                                        self.mode as u8,
                                        row,
                                        &e.label,
                                        &e.shortcut,
                                    );
                                    let framed = ui
                                        .push_id(key, |ui| {
                                            egui::Frame::NONE
                                        .fill(fill)
                                        .corner_radius(4.0)
                                        .inner_margin(egui::Margin::symmetric(8, 4))
                                        .show(ui, |ui| {
                                            ui.ctx().accesskit_node_builder(ui.unique_id(), |n| {
                                                n.set_role(egui::accesskit::Role::ListBoxOption);
                                            });
                                            ui.set_width(ui.available_width());
                                            ui.horizontal(|ui| {
                                                let color =
                                                    if e.enabled { p.text } else { p.muted };
                                                let label = egui::Label::new(
                                                    egui::RichText::new(&e.label).color(color),
                                                );
                                                // A command of an extension
                                                // (#1211) has a long name: on
                                                // two lines, so that it never
                                                // pushes the list out of a
                                                // narrow window.
                                                if cfg!(feature = "extension-code")
                                                    && e.shortcut.is_empty()
                                                {
                                                    ui.add(label.wrap());
                                                } else {
                                                    ui.add(label);
                                                }
                                                ui.with_layout(
                                                    egui::Layout::right_to_left(
                                                        egui::Align::Center,
                                                    ),
                                                    |ui| {
                                                        ui.label(
                                                            egui::RichText::new(&e.shortcut)
                                                                .color(p.muted),
                                                        )
                                                    },
                                                );
                                            });
                                            ui.unique_id()
                                        })
                                        })
                                        .inner;
                                    let resp = ui.interact(
                                        framed.response.rect,
                                        egui::Id::unique((
                                            "text3-palette-row",
                                            self.generation,
                                            row,
                                        )),
                                        egui::Sense::click(),
                                    );
                                    // The option node below speaks for the row.
                                    ui.ctx().accesskit_node_builder(resp.id, |n| n.set_hidden());
                                    let rect = resp.rect;
                                    ui.ctx().accesskit_node_builder(framed.inner, |n| {
                                        if self.notes {
                                            n.set_label(e.label.clone());
                                            if !e.shortcut.is_empty() {
                                                n.set_description(e.shortcut.clone());
                                            }
                                        } else if e.shortcut.is_empty() {
                                            n.set_label(e.label.clone());
                                        } else {
                                            n.set_label(format!("{}  {}", e.label, e.shortcut));
                                        }
                                        n.set_selected(active);
                                        if active {
                                            n.set_live(egui::accesskit::Live::Polite);
                                        }
                                        if e.enabled {
                                            n.add_action(egui::accesskit::Action::Click);
                                        } else {
                                            n.set_disabled();
                                        }
                                        n.set_bounds(egui::accesskit::Rect {
                                            x0: rect.min.x.into(),
                                            y0: rect.min.y.into(),
                                            x1: rect.max.x.into(),
                                            y1: rect.max.y.into(),
                                        });
                                    });
                                    if active && (up || down) {
                                        resp.scroll_to_me(None);
                                    }
                                    if resp.hovered()
                                        && ctx.input(|i| i.pointer.delta() != egui::Vec2::ZERO)
                                    {
                                        self.selected = row;
                                        self.touched = true;
                                    }
                                    let asked = ctx.input(|i| {
                                        i.has_accesskit_action_request(
                                            framed.inner,
                                            egui::accesskit::Action::Click,
                                        )
                                    });
                                    if (resp.clicked() || asked) && e.enabled {
                                        chosen = Some(e.action);
                                    }
                                }
                            });
                        if let Some(note) = note {
                            ui.add_space(4.0);
                            ui.colored_label(p.muted, note);
                        }
                    });
            });
        // Typed this frame: the ranking is of the text before, so what it
        // puts first is not yet the choice.
        let shown = ranked.get(self.selected).filter(|_| !typed);
        self.highlighted = shown.map(|&i| (i, entries.len()));
        if enter
            && let Some(&i) = ranked.get(self.selected)
            && entries[i].enabled
        {
            chosen = Some(entries[i].action);
            self.command_enter = command;
        }
        let clicked_outside = ctx.input(|i| i.pointer.any_pressed())
            && ctx
                .pointer_interact_pos()
                .is_some_and(|pos| !area.response.rect.contains(pos));
        if chosen.is_some() || escape || clicked_outside {
            self.open = false;
        }
        chosen
    }

    /// A single input line (Go to Line). Returns the text on Enter.
    pub fn show_input(&mut self, ctx: &egui::Context, hint: &str, note: &str) -> Option<String> {
        if !self.open {
            return None;
        }
        let p = theme::palette(ctx);
        let (enter, escape) =
            ctx.input(|i| (i.key_pressed(Key::Enter), i.key_pressed(Key::Escape)));
        let width = 360.0_f32.min(ctx.content_rect().width() - 32.0);
        let area = egui::Area::new(egui::Id::unique("text3-goto"))
            .order(egui::Order::Foreground)
            .anchor(egui::Align2::CENTER_TOP, egui::vec2(0.0, 56.0))
            .show(ctx, |ui| {
                egui::Frame::popup(ui.style())
                    .fill(p.surface)
                    .stroke(egui::Stroke::new(1.0, p.border))
                    .inner_margin(egui::Margin::same(8))
                    .show(ui, |ui| {
                        ui.set_width(width);
                        let r = ui
                            .add(
                                egui::TextEdit::singleline(&mut self.query)
                                    .id_salt("text3-goto-query")
                                    .hint_text(hint)
                                    .desired_width(f32::INFINITY),
                            )
                            .accessible_name(hint);
                        self.field = Some(r.id);
                        ui.ctx()
                            .accesskit_node_builder(r.id, |n| n.set_description(note));
                        if std::mem::take(&mut self.focus) {
                            r.request_focus();
                        }
                        ui.colored_label(p.muted, note);
                    });
            });
        let clicked_outside = ctx.input(|i| i.pointer.any_pressed())
            && ctx
                .pointer_interact_pos()
                .is_some_and(|pos| !area.response.rect.contains(pos));
        if enter || escape || clicked_outside {
            self.open = false;
        }
        enter.then(|| self.query.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::accesskit::{Action, ActionRequest, Node, NodeId, TreeId};

    fn entries(labels: &[&str]) -> Vec<Entry<usize>> {
        labels
            .iter()
            .enumerate()
            .map(|(i, l)| Entry {
                action: i,
                label: (*l).to_owned(),
                shortcut: String::new(),
                enabled: *l != "Off",
            })
            .collect()
    }

    struct Harness {
        palette: Palette,
        ctx: egui::Context,
        time: f64,
    }

    impl Harness {
        fn new() -> Self {
            let ctx = egui::Context::default();
            ctx.enable_accesskit();
            let mut palette = Palette::default();
            palette.open(Mode::Commands);
            Self {
                palette,
                ctx,
                time: 0.0,
            }
        }

        fn frame(
            &mut self,
            labels: &[&str],
            events: Vec<egui::Event>,
        ) -> (Option<usize>, Vec<(NodeId, Node)>) {
            self.time += 0.05;
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(800.0, 600.0),
                )),
                time: Some(self.time),
                events,
                ..Default::default()
            };
            let entries = entries(labels);
            let palette = &mut self.palette;
            let mut chosen = None;
            let mut out = self.ctx.run_ui(input, |ui| {
                let ctx = ui.ctx().clone();
                chosen = chosen.or(palette.show(&ctx, &entries, "Commands"));
            });
            out.textures_delta.clear();
            (chosen, out.platform_output.accesskit_update.unwrap().nodes)
        }

        /// The row named `label` in the tree of a frame showing `labels`.
        fn row(&mut self, labels: &[&str], label: &str) -> (NodeId, Node) {
            self.frame(labels, Vec::new());
            let (_, nodes) = self.frame(labels, Vec::new());
            nodes
                .into_iter()
                .find(|(_, n)| {
                    n.role() == egui::accesskit::Role::ListBoxOption && n.label() == Some(label)
                })
                .unwrap_or_else(|| panic!("no row {label:?}"))
        }
    }

    fn click(target_node: NodeId) -> Vec<egui::Event> {
        vec![egui::Event::AccessKitActionRequest(ActionRequest {
            action: Action::Click,
            target_tree: TreeId::ROOT,
            target_node,
            data: None,
        })]
    }

    #[test]
    fn a_screen_readers_click_runs_the_row() {
        let list = ["Open", "Save", "Close"];
        let mut h = Harness::new();
        let (id, node) = h.row(&list, "Save");
        assert!(node.supports_action(Action::Click));
        assert_eq!(h.frame(&list, click(id)).0, Some(1));
        assert!(!h.palette.open, "closed, as after a pointer click");
    }

    #[test]
    fn a_click_on_a_disabled_row_runs_nothing() {
        let list = ["Open", "Off"];
        let mut h = Harness::new();
        let (id, node) = h.row(&list, "Off");
        assert!(!node.supports_action(Action::Click));
        assert_eq!(h.frame(&list, click(id)).0, None);
        assert!(h.palette.open);
    }

    /// The same name in another picker (Play and Delete Saved Macro).
    #[test]
    fn a_click_meant_for_another_picker_runs_nothing() {
        let mut h = Harness::new();
        h.palette.open(Mode::MacroPlaySaved);
        let (id, _) = h.row(&["Tidy"], "Tidy");
        h.palette.open(Mode::MacroDeleteSaved);
        assert_eq!(h.frame(&["Tidy"], click(id)).0, None);
    }

    /// The reader aims at the tree of an earlier frame: another entry may
    /// have taken the row's place since.
    #[test]
    fn a_click_on_a_replaced_row_runs_nothing() {
        let mut h = Harness::new();
        let (id, _) = h.row(&["Open", "Save", "Close"], "Save");
        assert_eq!(h.frame(&["Open", "Delete", "Close"], click(id)).0, None);
        assert!(h.palette.open);
    }
}
