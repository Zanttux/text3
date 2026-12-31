//! The tab strip: scrolling, drag, context menu, close buttons (part of #772).

use super::*;

impl Shell {
    pub(super) fn tab_bar(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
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
        // From the top, not centred: a centred row places each part by the
        // height it has so far, and the first tab stood higher (#1179).
        let outer = ui.horizontal_top(|ui| {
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
                        ui.horizontal_top(|ui| {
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
                                let refused = self.auto_save_refused(tab.id);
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
                                // Room behind the tab for a theme's hover colour (#934).
                                let hover_slot =
                                    p.ui.tab_hover.map(|_| ui.painter().add(egui::Shape::Noop));
                                let frame = egui::Frame::NONE
                                    .fill(if is_active {
                                        p.tab_active_bg()
                                    } else {
                                        p.tab_inactive_bg()
                                    })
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
                                    // As high as the close button from the
                                    // start: what comes before it is centred
                                    // on the same middle (#1185).
                                    ui.spacing_mut().interact_size.y = 24.0;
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
                                                crate::icons::pack_glyph(
                                                    "tab.read-only",
                                                    crate::icons::PADLOCK,
                                                ),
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
                                                crate::icons::pack_glyph(
                                                    "tab.pin",
                                                    crate::icons::PIN,
                                                ),
                                                p.muted,
                                                crate::icons::stroke_width(p.high_contrast),
                                            );
                                            return;
                                        }
                                        // Unsaved marker doubles as the close button,
                                        // as in most native editors.
                                        // "!": it was not saved automatically.
                                        let (glyph, colour, tip) = match &refused {
                                            Some(why) => ("!", p.warning, why.as_str()),
                                            None if dirty => ("●", p.muted, close_tab_l.as_str()),
                                            None => ("×", p.muted, close_tab_l.as_str()),
                                        };
                                        let btn = ui
                                            .add(
                                                egui::Button::new(
                                                    egui::RichText::new(glyph).color(colour),
                                                )
                                                .frame(false)
                                                .min_size(egui::vec2(24.0, 24.0)),
                                            )
                                            .on_hover_text(tip);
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
                                    painter.rect_filled(top, 0.0, p.tab_accent_colour());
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
                                if let (Some(slot), Some(c)) = (hover_slot, p.ui.tab_hover)
                                    && !is_active
                                    && r.hovered()
                                {
                                    ui.painter()
                                        .set(slot, egui::Shape::rect_filled(rect, 0.0, c));
                                }
                                ui.ctx().accesskit_node_builder(r.id, |n| {
                                    n.set_role(egui::accesskit::Role::Tab);
                                    n.set_label(ax_name.as_str());
                                    if let Some(why) = &refused {
                                        n.set_description(why.as_str());
                                    }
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
                crate::icons::paint(
                    painter,
                    rect,
                    crate::icons::pack_glyph("tab.new", crate::icons::PLUS),
                    color,
                    width,
                );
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
}
