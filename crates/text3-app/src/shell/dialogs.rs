//! Modal dialogs and the windows opened from them (part of #772).

use super::*;

/// Set once the dialog's default button has taken the focus.
pub(super) fn focus_key() -> egui::Id {
    egui::Id::unique("text3-dialog-focused")
}

/// The text's scroll offset and how far it goes, last frame.
pub(super) fn scroll_key() -> egui::Id {
    egui::Id::unique("text3-dialog-scroll")
}

/// The text of a dialog, at most `max` tall. A longer one scrolls: with the
/// arrow, Page, Home and End keys too, while the focus stays on the buttons
/// (#1102). `first` starts it at the top.
fn scrolled_text(ui: &mut egui::Ui, max: f32, first: bool, text: impl FnOnce(&mut egui::Ui)) {
    use egui::{Key, Modifiers as M};
    let key = scroll_key();
    let mut area = egui::ScrollArea::vertical()
        .max_height(max)
        .min_scrolled_height(0.0);
    // The offset and how far it goes, when the text was too long last frame.
    let last = ui.ctx().data(|d| d.get_temp::<(f32, f32)>(key));
    if first {
        area = area.vertical_scroll_offset(0.0);
    } else if let Some((offset, end)) = last.filter(|(_, end)| *end > 0.0) {
        let line = ui.text_style_height(&egui::TextStyle::Body) + ui.spacing().item_spacing.y;
        let page = (max - line).max(line);
        let by = ui.input_mut(|i| {
            [
                (Key::ArrowDown, line),
                (Key::ArrowUp, -line),
                (Key::PageDown, page),
                (Key::PageUp, -page),
                (Key::End, end),
                (Key::Home, -end),
            ]
            .into_iter()
            .map(|(k, by)| i.count_and_consume_key(M::NONE, k) as f32 * by)
            .sum::<f32>()
        });
        if by != 0.0 {
            area = area.vertical_scroll_offset((offset + by).clamp(0.0, end));
        }
    }
    // The bar shows without the pointer: it says that there is more.
    let scroll = &mut ui.spacing_mut().scroll;
    scroll.dormant_handle_opacity = scroll.active_handle_opacity;
    scroll.floating_allocated_width = scroll.floating_width + 4.0;
    let out = area.show(ui, text);
    let end = (out.content_size.y - out.inner_rect.height()).max(0.0);
    let state = (out.state.clamped_offset().y, end);
    ui.ctx().data_mut(|d| d.insert_temp(key, state));
    // Up and Down scroll instead of moving the focus.
    if let Some(focused) = ui.memory(|m| m.focused()) {
        let filter = egui::EventFilter {
            vertical_arrows: end > 0.0,
            ..Default::default()
        };
        ui.memory_mut(|m| m.set_focus_lock_filter(focused, filter));
    }
}

impl Shell {
    pub(super) fn encoding_label(&self, e: TextEncoding) -> String {
        match e {
            TextEncoding::Legacy(enc) => {
                let id = format!("enc-{}", enc.name().to_ascii_lowercase());
                format!("{} ({})", self.t(&id, &[]), enc.name())
            }
            other => other.name().to_owned(),
        }
    }

    pub(super) fn encoding_window(&mut self, ctx: &egui::Context) {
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
                    .width(ui.available_width().min(360.0))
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
                        disabled: false,
                    },
                    Button {
                        label: cancel_label.clone(),
                        role: Role::Cancel,
                        disabled: false,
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

    pub(super) fn about_window(&mut self, ctx: &egui::Context) {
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
        let (sponsor_l, star_l, support_t, link_hint) = (
            self.t("about-sponsor", &[]),
            self.t("about-star", &[]),
            self.t(
                if text3_app::STORE {
                    "about-support-store"
                } else {
                    "about-support"
                },
                &[],
            ),
            self.t("support-link-hint", &[]),
        );
        let buy_l = crate::menu::purchases().then(|| self.t("app-support", &[]));
        let mut open = true;
        let mut support = false;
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
                    // Donations (#88, #917). Not in store builds: App Review
                    // 3.1.1/3.2.1 allow donation links only for approved
                    // nonprofits; they keep the star link.
                    ui.add_space(14.0);
                    ui.add(egui::Label::new(egui::RichText::new(support_t).color(p.muted)).wrap());
                    if !text3_app::STORE {
                        ui.add_space(4.0);
                        let r = ui.link(sponsor_l);
                        let d = link_hint.clone();
                        ui.ctx()
                            .accesskit_node_builder(r.id, |n| n.set_description(d));
                        if r.clicked() {
                            link = Some(SPONSORS);
                        }
                    }
                    // The support window with its purchases (#1262).
                    if let Some(l) = buy_l {
                        ui.add_space(4.0);
                        support |= ui.link(l).clicked();
                    }
                    ui.add_space(4.0);
                    let r = ui.link(star_l);
                    ui.ctx()
                        .accesskit_node_builder(r.id, |n| n.set_description(link_hint));
                    if r.clicked() {
                        link = Some(REPO);
                    }
                    ui.add_space(8.0);
                });
            },
        );
        self.note_floating(Floating::About, shown);
        if support {
            self.open_support(ctx);
        }
        if !open {
            self.about_open = false;
            self.focus_active();
        }
        if let Some(url) = link {
            // The usual confirmation before leaving the app.
            self.dialog = Some(Dialog::OpenLink(url.to_owned()));
        }
    }

    pub(super) fn replace_preview_window(&mut self, ctx: &egui::Context) {
        let Some(pv) = &self.replace_preview else {
            return;
        };
        let p = theme::palette(ctx);
        let n = pv.count as i64;
        let (title, confirm_l) = match &pv.recipe {
            Some(r) => {
                #[cfg(feature = "extension-code")]
                let confirm = match r.command {
                    Some(_) => "button-apply",
                    None => "recipe-preview-confirm",
                };
                #[cfg(not(feature = "extension-code"))]
                let confirm = "recipe-preview-confirm";
                (
                    self.t("recipe-preview-title", &[("name", r.name.clone().into())]),
                    self.t(confirm, &[]),
                )
            }
            None => (
                self.t("replace-preview-title", &[("count", n.into())]),
                self.t("replace-preview-confirm", &[("count", n.into())]),
            ),
        };
        let more = pv.lines.len() == PREVIEW_LINES;
        let (cancel_l, more_l) = (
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
            #[cfg(feature = "extension-code")]
            if let Some(r) = pv.recipe.as_ref().filter(|r| r.command.is_some()) {
                self.extension_stale(&r.name);
                return;
            }
            self.status = Some((self.t("replace-preview-stale", &[]), true));
            return;
        }
        #[cfg(feature = "extension-code")]
        if let Some(r) = &pv.recipe
            && let Some(package) = &r.command
        {
            // Turned off or removed while the preview was open.
            if self.extension_on(package) {
                self.apply_extension_result(&r.input, r.after.clone(), &r.name);
            } else {
                self.extension_cancelled(&r.name);
            }
            return;
        }
        if let Some(r) = pv.recipe {
            self.apply_recipe_result(&r.input, r.after, r.steps);
            return;
        }
        let Some(tx) = &pv.tx else { return };
        self.editor_mut().apply_replacement(tx);
        let msg = self.t("status-replaced", &[("count", (pv.count as i64).into())]);
        self.status = Some((msg, false));
        let id = self.ws.active().id;
        self.active_view(id).reveal();
    }

    pub(super) fn dialogs(&mut self, ctx: &egui::Context) {
        let focus_key = focus_key();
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
        // An area of its own per kind: egui lays out an area from its size
        // before, and one short dialog would squeeze the next.
        let kind = std::mem::discriminant(&dialog);
        let modal_id = egui::Id::unique("text3-dialog").with(kind);
        let (cut, readable) = match dialog {
            Dialog::CutSave => self.cut_dialog().unzip(),
            _ => (None, None),
        };
        if matches!(dialog, Dialog::CutSave) {
            if cut.is_none() {
                self.dialog = None;
                return;
            }
            // The close and quit shortcuts, where no native menu brings them.
            if !self.has_native_menu() {
                let pressed = |a: MenuAction| {
                    a.shortcut(&self.settings.keymap)
                        .is_some_and(|s| ctx.input_mut(|i| i.consume_shortcut(&s)))
                };
                if pressed(MenuAction::Quit) {
                    self.dispatch(MenuAction::Quit, ctx);
                    return;
                }
                if pressed(MenuAction::CloseTab) {
                    self.dispatch(MenuAction::CloseTab, ctx);
                    return;
                }
            }
        }
        if matches!(dialog, Dialog::CutSave) {
            self.cut_shown();
        }
        let guard_over = self.cut_guard_over(ctx, &dialog);
        let extension = match dialog {
            Dialog::CutSave => cut,
            Dialog::ConfirmExtension => self.extension_confirmation(),
            Dialog::ImportSettings => self.settings_import.as_ref().map(|i| i.text.clone()),
            _ => None,
        };
        egui::Modal::new(modal_id).show(ctx, |ui| {
            // The room inside the frame, 16 points from the window's edges.
            let frame = egui::Frame::popup(ui.style()).total_margin().sum();
            let most = ui.ctx().content_rect().size() - egui::vec2(32.0, 32.0) - frame;
            ui.set_max_width(most.x.min(420.0));
            let (title, body) = match &dialog {
                Dialog::Unsaved(_) => (
                    self.t("dialog-unsaved-title", &[("name", name.clone().into())]),
                    self.t("dialog-unsaved-body", &[]),
                ),
                Dialog::Conflict => (
                    self.t("dialog-conflict-title", &[("name", name.clone().into())]),
                    if self.cut_conflict(self.ws.active().id) {
                        self.t("save-cut-conflict-body", &[])
                    } else {
                        self.t("dialog-conflict-body", &[])
                    },
                ),
                Dialog::UnsavedRecipe(_) => (
                    self.t(
                        "dialog-unsaved-title",
                        &[("name", self.edited_recipe_name().into())],
                    ),
                    self.t("dialog-unsaved-body", &[]),
                ),
                Dialog::ChangedRecipe(_) => (
                    self.t(
                        "dialog-conflict-title",
                        &[("name", self.edited_recipe_name().into())],
                    ),
                    self.t("dialog-conflict-body", &[]),
                ),
                Dialog::ReadOnly => (
                    self.t("dialog-readonly-title", &[("name", name.clone().into())]),
                    self.t("dialog-readonly-body", &[]),
                ),
                Dialog::Error(msg) => (msg.clone(), String::new()),
                Dialog::OpenLink(url) => {
                    let title = if url.starts_with("mailto:") {
                        "dialog-open-mail-title"
                    } else {
                        "dialog-open-link-title"
                    };
                    (self.t(title, &[]), url.clone())
                }
                Dialog::ConfirmRevert => (
                    self.t("revert-title", &[("name", self.display_name().into())]),
                    self.t("revert-body", &[]),
                ),
                Dialog::ConfirmPurge => (
                    self.t("history-purge-title", &[]),
                    self.t("history-purge-body", &[]),
                ),
                Dialog::ConfirmTrash(path, count) => {
                    let bin = self.bin_name();
                    let name = path
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_default();
                    (
                        self.t(
                            "sidebar-trash-title",
                            &[("name", name.into()), ("bin", bin.clone().into())],
                        ),
                        self.t(
                            "sidebar-trash-body",
                            &[("count", (*count as i64).into()), ("bin", bin.into())],
                        ),
                    )
                }
                Dialog::RemoveExtension { name, count, .. } => {
                    let bin = self.bin_name();
                    (
                        self.t(
                            "sidebar-trash-title",
                            &[("name", name.clone().into()), ("bin", bin.clone().into())],
                        ),
                        self.t(
                            "sidebar-trash-body",
                            &[("count", (*count as i64).into()), ("bin", bin.into())],
                        ),
                    )
                }
                Dialog::ConfirmExtension | Dialog::ImportSettings | Dialog::CutSave => {
                    match &extension {
                        Some(c) => (
                            c.title.clone(),
                            c.lines
                                .iter()
                                .map(|(l, _)| l.as_str())
                                .collect::<Vec<_>>()
                                .join("\n"),
                        ),
                        None => Default::default(),
                    }
                }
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
            use crate::dialogbuttons::{Button, Role};
            enum Then {
                Close(Option<Action>),
                Open(String),
            }
            let b = |label: String, role: Role| Button {
                label,
                role,
                disabled: false,
            };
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
                        Button {
                            disabled: !guard_over,
                            ..b(self.t("button-overwrite", &[]), Role::Destructive)
                        },
                        cancel(),
                    ],
                    vec![
                        Then::Close(Some(Action::SaveAs)),
                        Then::Close(Some(Action::Overwrite)),
                        Then::Close(None),
                    ],
                    0,
                ),
                // No name or no step yet: there is nothing to save.
                Dialog::UnsavedRecipe(next) if !self.recipe_can_be_saved() => (
                    vec![
                        b(self.t("button-dont-save", &[]), Role::Destructive),
                        cancel(),
                    ],
                    vec![
                        Then::Close(Some(Action::DiscardRecipe(*next))),
                        Then::Close(None),
                    ],
                    1,
                ),
                Dialog::UnsavedRecipe(next) => (
                    vec![
                        b(self.t("button-save", &[]), Role::Primary),
                        b(self.t("button-dont-save", &[]), Role::Destructive),
                        cancel(),
                    ],
                    vec![
                        Then::Close(Some(Action::SaveRecipe(*next, false))),
                        Then::Close(Some(Action::DiscardRecipe(*next))),
                        Then::Close(None),
                    ],
                    0,
                ),
                Dialog::ChangedRecipe(next) => (
                    vec![
                        b(self.t("button-overwrite", &[]), Role::Destructive),
                        cancel(),
                    ],
                    vec![
                        Then::Close(Some(Action::SaveRecipe(*next, true))),
                        Then::Close(None),
                    ],
                    1,
                ),
                Dialog::ReadOnly => (
                    vec![b(self.t("button-save-as", &[]), Role::Primary), cancel()],
                    vec![Then::Close(Some(Action::SaveAs)), Then::Close(None)],
                    0,
                ),
                Dialog::CutSave => {
                    let delete = Button {
                        disabled: !guard_over,
                        ..b(self.t("save-cut-delete", &[]), Role::Destructive)
                    };
                    let mut row = vec![
                        (delete, Action::CutDelete),
                        (
                            b(self.t("save-cut-later", &[]), Role::Cancel),
                            Action::CutLater,
                        ),
                    ];
                    // Open is the default; without it, Later.
                    let mut default = 1;
                    if readable == Some(true) {
                        let open = extension.as_ref().map(|c| c.button.clone());
                        let open = b(open.unwrap_or_default(), Role::Primary);
                        row.insert(0, (open, Action::CutOpen));
                        default = 0;
                    }
                    let (buttons, actions): (Vec<_>, Vec<_>) = row.into_iter().unzip();
                    let thens = actions.into_iter().map(|a| Then::Close(Some(a))).collect();
                    (buttons, thens, default)
                }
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
                Dialog::ConfirmTrash(..) | Dialog::RemoveExtension { .. } => (
                    vec![b(self.t("sidebar-trash", &[]), Role::Primary), cancel()],
                    vec![Then::Close(Some(Action::TrashFolder)), Then::Close(None)],
                    1,
                ),
                Dialog::ConfirmExtension | Dialog::ImportSettings => (
                    vec![
                        b(
                            extension
                                .as_ref()
                                .map(|c| c.button.clone())
                                .unwrap_or_default(),
                            Role::Primary,
                        ),
                        cancel(),
                    ],
                    vec![
                        Then::Close(Some(match dialog {
                            Dialog::ImportSettings => Action::ImportSettings,
                            _ => Action::InstallExtension,
                        })),
                        Then::Close(None),
                    ],
                    // What is installed is someone else's: Cancel.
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
            let first = !ui
                .ctx()
                .data(|d| d.get_temp::<bool>(focus_key).unwrap_or(false));
            // The text scrolls when it does not fit; the buttons stay.
            let gap = 8.0;
            let below = gap
                + 2.0 * ui.spacing().item_spacing.y
                + crate::dialogbuttons::height(ui, &buttons);
            let two_lines = 2.0 * ui.text_style_height(&egui::TextStyle::Body);
            let max = (most.y - below).max(two_lines);
            scrolled_text(ui, max, first, |ui| {
                ui.strong(title);
                if let Some(c) = &extension {
                    for (line, hash) in &c.lines {
                        let text = egui::RichText::new(line);
                        let text = if *hash { text.monospace() } else { text };
                        ui.add(egui::Label::new(text).selectable(*hash).wrap());
                    }
                } else if !body.is_empty() {
                    if let Dialog::OpenLink(url) = &dialog {
                        // Above the address, so that it is seen however long
                        // the address is.
                        let link = text3_markdown::external_address(url);
                        if let Some(host) = link.and_then(|l| l.goes_to) {
                            let host = ("host", host.into());
                            ui.label(self.t("dialog-open-link-host", &[host]));
                        }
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
            });
            ui.add_space(gap);
            let p = crate::theme::palette(ui.ctx());
            ui.ctx().data_mut(|d| d.insert_temp(focus_key, true));
            if let Some(i) = crate::dialogbuttons::row(ui, p, &buttons, default, first) {
                close = true;
                match &thens[i] {
                    Then::Close(a) => after = *a,
                    // Checked again just before opening, whoever asked.
                    Then::Open(url) => {
                        if let Some(link) = text3_markdown::external_address(url) {
                            ui.ctx().open_url(egui::OpenUrl::new_tab(link.address));
                        }
                    }
                }
            }
        });
        if close {
            self.dialog = None;
            self.cut_closed();
            // One that follows at once starts afresh too: its default button
            // focused, its text at the top.
            ctx.data_mut(|d| d.remove::<bool>(focus_key));
            if after.is_none() {
                // Cancelled: a later quit records the session afresh (the
                // texts hot exit wrote stay as ordinary checkpoints).
                self.quit_recorded = false;
                self.hot_exited.clear();
                self.quit_history_done = false;
                // Cancel removes the copy.
                if matches!(dialog, Dialog::ConfirmExtension) {
                    self.cancel_install();
                }
                self.settings_import = None;
            }
            self.leave_overlay();
            match after {
                Some(Action::SaveThen(then)) => {
                    if self.save() {
                        self.proceed(then, ctx);
                    }
                }
                Some(Action::Proceed(then)) => self.proceed(then, ctx),
                Some(Action::SaveRecipe(next, overwrite)) => {
                    self.save_edited_recipe(next, overwrite, ctx);
                }
                Some(Action::DiscardRecipe(next)) => self.go_on_from_recipe(next, ctx),
                Some(Action::SaveAs) => {
                    self.save_as();
                }
                Some(Action::Revert) => self.revert(),
                Some(Action::CutOpen) => self.cut_open(),
                Some(Action::CutDelete) => self.cut_delete(),
                Some(Action::CutLater) => self.cut_later(),
                Some(Action::ReplaceInFiles) => self.replace_in_files(ctx),
                Some(Action::PurgeHistory) => self.purge_history(),
                Some(Action::InstallExtension) => self.finish_install(),
                Some(Action::ImportSettings) => self.finish_import(),
                Some(Action::TrashFolder) => {
                    if let Dialog::ConfirmTrash(path, _) = &dialog {
                        self.sidebar_trash(path);
                    }
                    if let Dialog::RemoveExtension { id, name, .. } = &dialog {
                        self.remove_extension(id, name);
                    }
                }
                Some(Action::Overwrite) => {
                    let o = self.editor_mut().save_overwrite();
                    self.handle_save(o);
                }
                None => {}
            }
        }
    }
}
