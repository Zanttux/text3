use super::disk::DiskNotice;
use super::*;

/// The status bar's row, taken before the editor and drawn after it
/// (#737): the panel's rect, its content rect and clip, its layer and
/// its `Ui` (the segments' parent in the accessibility tree).
pub(super) struct StatusSlot {
    pub(super) panel: egui::Rect,
    rect: egui::Rect,
    clip: egui::Rect,
    layer: egui::LayerId,
    parent: egui::Id,
}

impl Shell {
    /// The status message as a chip at the bottom centre for three seconds,
    /// while the status bar is hidden; announced politely.
    pub(super) fn status_chip(&mut self, ctx: &egui::Context) {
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
                // Long translated recovery instructions stay inside a
                // narrow window when the regular status bar is hidden.
                ui.set_max_width((ctx.content_rect().width() - 48.0).max(120.0));
                egui::Frame::NONE
                    .fill(p.surface)
                    .stroke(egui::Stroke::new(1.0, p.border))
                    .corner_radius(12.0)
                    .inner_margin(egui::Margin::symmetric(12, 6))
                    .show(ui, |ui| {
                        let r = ui.add(
                            egui::Label::new(egui::RichText::new(&msg).color(if is_error {
                                p.error
                            } else {
                                p.text
                            }))
                            .wrap(),
                        );
                        crate::structured::announce(ui, r.id);
                    });
            });
    }

    /// The Vim mode's status text (`NORMAL`, `NORMAL 2d`) and its spoken
    /// form (#959); `None` in Standard key mode.
    pub(super) fn vim_status(&self, id: TabId) -> Option<(String, String)> {
        use text3_core::vim::Mode;
        if !self.settings.vim_keys {
            return None;
        }
        let slot = self.split.as_ref().map_or(0, |s| s.focused().slot);
        let view = if slot == 0 {
            self.views.get(&id)
        } else {
            self.pane_views.get(&(slot, id))
        };
        let (mode, pending) = view
            .and_then(|v| v.vim_state())
            .unwrap_or((Mode::Normal, String::new()));
        let key = match mode {
            Mode::Normal => "normal",
            Mode::Insert => "insert",
            Mode::Visual => "visual",
            Mode::VisualLine => "visual-line",
        };
        let name = self.t(&format!("vim-mode-{key}"), &[]);
        let said = self.t(&format!("vim-announce-{key}"), &[]);
        // A macro being recorded (#1290), as the keys that began it.
        let (name, said) = match view.and_then(|v| v.vim_recording()) {
            Some(c) => {
                let recording = self.t("macro-recording", &[]);
                (
                    format!("{name} q{c}\u{2026}"),
                    format!("{said}, {recording} {c}"),
                )
            }
            None => (name, said),
        };
        Some(if pending.is_empty() {
            (name, said)
        } else {
            (format!("{name} {pending}"), format!("{said}, {pending}"))
        })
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
    pub(super) fn status_panel(&mut self, ui: &mut egui::Ui) -> egui::Rect {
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
    pub(super) fn status_slot(&self, ui: &mut egui::Ui) -> StatusSlot {
        let p = theme::palette(ui.ctx());
        // The size includes the border line above (the frame's outer
        // margin).
        let r = egui::Panel::bottom("status")
            .exact_size(crate::barwidgets::STATUS_HEIGHT + 1.0)
            .frame(
                egui::Frame::NONE
                    .fill(p.statusbar_bg())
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
    pub(super) fn status_fill(&mut self, ui: &mut egui::Ui, slot: &StatusSlot) {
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
    pub(super) fn status_bar(&mut self, ui: &mut egui::Ui) {
        use crate::barwidgets::{self as bw, Segment};
        if self.ws.active().viewer {
            self.viewer_status_bar(ui);
            return;
        }
        let p = theme::palette(ui.ctx());
        let id = self.ws.active().id;
        let mut choice: Option<language_pick::LangChoice> = None;
        let mut action: Option<MenuAction> = None;
        let mut keep = false;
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
        // What happened to the file on disk goes before why it was not
        // saved: one at a time.
        let disk = self.disk_notice(id);
        let refused = match disk {
            Some(d) => Some(self.t(d.label(), &[])),
            None => self.auto_save_refused(id),
        };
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
        // The Vim mode (#959): its name in words, never colour alone, with
        // room kept for the longest name and some pending keys.
        let vim_seg = self.vim_status(id).map(|(label, spoken)| {
            let room = ["normal", "insert", "visual", "visual-line"]
                .iter()
                .map(|m| self.t(&format!("vim-mode-{m}"), &[]))
                .max_by_key(|t| t.chars().count())
                .unwrap_or_default();
            let room_w = width(&text(&format!("{room} 8888")));
            let g = text(&label);
            (room_w, g, spoken)
        });
        let vim_w = vim_seg.as_ref().map_or(0.0, |(room, _, _)| *room);
        let selections = selections.map(|s| (text(&s), s));
        // The counts' room at the wider of their two forms, so the bar
        // does not change as a selection starts and ends.
        let counts_w = count_view.as_ref().map_or(0.0, |v| {
            width(&text(&self.count_label(v).0)).max(width(&text(&self.count_widest_label(v))))
        });
        let counts = counts.map(|(label, spoken)| (text(&label), spoken));
        let message = self.status.clone();
        let message_w = message.as_ref().map_or(0.0, |(m, _)| width(&text(m)));
        let refused_w = refused.as_ref().map_or(0.0, |n| width(&text(n)));
        let notice_w = notice.as_ref().map_or(0.0, |n| width(&text(n)));
        let [indent_g, enc_g, le_g, lang_g] = [&indent, &encoding, &le, &lang].map(|t| text(t));
        let fit = bw::fit_status(
            ui.available_width(),
            bw::StatusWidths {
                fixed: width(&pos_g) + vim_w,
                recording: recording.as_ref().map_or(0.0, |(g, _, _)| width(g)),
                recording_dot: recording.as_ref().map_or(0.0, |(_, d, _)| width(d)),
                message: message_w,
                counts: counts.as_ref().map_or(0.0, |_| counts_w),
                selections: selections.as_ref().map_or(0.0, |(g, _)| width(g)),
                notice: notice_w,
                refused: refused_w,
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
            if let Some((room, g, spoken)) = vim_seg {
                let used = width(&g);
                bw::status_segment(ui, "vim-mode", g, p.text, Segment::Static, &spoken, None);
                ui.add_space((room - used).max(0.0));
            }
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
                let r =
                    bw::status_segment(ui, "selections", g, p.muted, Segment::Static, &name, None);
                // Said when it changes (#1192).
                crate::structured::announce(ui, r.id);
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
            // Changed or gone on disk (#1190), or not saved automatically
            // (#1138): click for what can be done.
            let refused_stop = refused.and_then(|why| {
                let kind = match disk {
                    Some(DiskNotice::Changed | DiskNotice::Gone) => Segment::Menu,
                    Some(DiskNotice::Unreadable) | None => Segment::Button,
                };
                let r = bw::status_elastic(ui, "refused", &why, p.text, kind, fit.refused);
                if let Some(d) = disk.filter(|_| kind == Segment::Menu) {
                    bw::status_menu(ui, &r, |ui| {
                        let items: &[MenuAction] = if d == DiskNotice::Changed {
                            &[MenuAction::Revert, MenuAction::CompareSaved]
                        } else {
                            &[MenuAction::Save, MenuAction::SaveAs]
                        };
                        for a in items {
                            if ui.button(self.t(a.label_id(), &[])).clicked() {
                                action = Some(*a);
                                ui.close();
                            }
                        }
                        if d == DiskNotice::Changed && ui.button(self.t("disk-keep", &[])).clicked()
                        {
                            keep = true;
                            ui.close();
                        }
                    });
                } else if r.clicked() {
                    action = Some(match disk {
                        Some(_) => MenuAction::SaveAs,
                        None => MenuAction::Save,
                    });
                }
                fit.refused.and(stop(&r))
            });
            stops.push(refused_stop);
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
        if keep {
            self.keep_my_version(id);
            ui.ctx().request_repaint();
        }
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
        let color = if crate::dialogbuttons::contrast(p.accent, p.statusbar_bg()) >= 4.5 {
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
}
