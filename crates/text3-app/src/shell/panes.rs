//! Pane layout, split view and focus regions (part of #772).

use super::*;

impl Shell {
    pub(super) fn is_markdown(ed: &Editor) -> bool {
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
    pub(super) fn pane_mode(&self, id: TabId, width: Option<f32>) -> PaneContent {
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
    pub(super) fn tab_md_mode(&self, id: TabId, width: Option<f32>) -> MdMode {
        let large = self.md_auto_source.contains(&id) || self.md_over_split_limit(id);
        md_mode(self.md_modes.get(&id).copied(), large, width)
    }

    pub(super) fn md_over_split_limit(&self, id: TabId) -> bool {
        self.ws.position(id).is_some_and(|i| {
            self.ws.tabs()[i].editor.document().rope().len_bytes() > DEFAULT_SPLIT_MAX_BYTES
        })
    }

    /// The content of one pane: `pane` is its slot (0 in a single area).
    /// Returns whether its editor was interacted with.
    pub(super) fn pane_area(&mut self, ui: &mut egui::Ui, id: TabId, pane: usize) -> bool {
        // A Markdown tab that once goes above the limit stays the source.
        if !self.md_modes.contains_key(&id)
            && self.md_over_split_limit(id)
            && self
                .ws
                .position(id)
                .is_some_and(|i| Self::is_markdown(&self.ws.tabs()[i].editor))
        {
            self.md_auto_source.insert(id);
        }
        let md_width = ui.available_width() - ui.spacing().item_spacing.x;
        // Distraction-free mode draws the active tab alone, as slot 0,
        // whichever pane of a split is focused.
        if self.focus_mode.is_some() || self.split.as_ref().is_none_or(|s| s.focused().slot == pane)
        {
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
    pub(super) fn pane_entry(&self, id: TabId, slot: usize) -> Option<egui::Id> {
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
    pub(super) fn focus_pane(&mut self, slot: usize) {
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
    pub(super) fn activate_focused_pane(&mut self) {
        let Some(split) = &self.split else {
            return;
        };
        if let Some(i) = self.ws.position(split.focused().tab) {
            self.ws.activate(i);
        }
    }

    /// Keep the split consistent with the tabs: the focused pane shows the
    /// active tab; a pane whose tab closed takes the active tab.
    pub(super) fn sync_split(&mut self) {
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
    pub(super) fn split_pane(&mut self, dir: Direction) {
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
    pub(super) fn close_pane(&mut self) {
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
    pub(super) fn cycle_pane(&mut self, forward: bool) {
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
    pub(super) fn go_region(&mut self, region: Region, entry: FocusEntry) {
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
    pub(super) fn cycle_region(&mut self, forward: bool) {
        let ctx = self.ctx.clone();
        let current = ctx
            .memory(|m| m.focused())
            .and_then(|f| self.focus.region_of(&ctx, f));
        if let Some(r) = crate::focus::step(&self.focus.order(), current, forward) {
            self.go_region(r, FocusEntry::Main);
        }
    }

    /// Act on focus noted by an edge stop this frame.
    pub(super) fn take_focus_go(&mut self) {
        if let Some((r, e)) = self.focus.go.take() {
            self.go_region(r, e);
        }
    }

    /// Before anything is drawn: Tab through the tab strip and the status
    /// bar in their visual order and out of them to the neighbouring
    /// region, and Escape from them back to the document.
    pub(super) fn focus_frame_start(&mut self, ctx: &egui::Context) {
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
    pub(super) fn split_area(&mut self, ui: &mut egui::Ui) -> bool {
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
}
