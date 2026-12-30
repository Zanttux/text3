//! The toolbar row and its add palette (part of #772).

use super::*;

impl Shell {
    /// The toolbar row (#548), when shown: above the sidebar and the tabs,
    /// under the menu bar (the title bar on macOS). Hidden, it costs one
    /// check: its items are worked out only while it is shown.
    pub(super) fn toolbar_row(&mut self, ui: &mut egui::Ui) {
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
            .frame(match theme::palette(ui.ctx()).ui.toolbar {
                Some(c) => egui::Frame::NONE.fill(c),
                None => egui::Frame::NONE,
            })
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
                // The click was outside every floating window; they have
                // not seen it yet this frame (#1127).
                if action.edits_text() {
                    self.floating_now = None;
                    self.floating_last = None;
                }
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
    pub(super) fn toolbar_add_palette(&mut self, ctx: &egui::Context) {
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
            self.toolbar_page.list.focus_list = true;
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
}
