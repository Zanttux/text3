use super::*;

impl Shell {
    pub(super) fn settings_window(&mut self, ctx: &egui::Context) {
        let appearance = self.settings_open && self.settings_tab == SettingsTab::Appearance;
        self.appearance_shown(appearance);
        self.icon_packs_shown(appearance);
        self.extension_page_shown(
            self.settings_open && self.settings_tab == SettingsTab::Extensions,
        );
        if !self.settings_open {
            return;
        }
        let before = self.settings.clone();
        // Spelling languages, asked of the system once Settings › Editor
        // is shown, with their names (#451); the setting keeps the code.
        let spell_langs: Vec<(String, String)> = if self.settings_tab == SettingsTab::Editor {
            self.spell_language_names().to_vec()
        } else {
            Vec::new()
        };
        let ext_view = self.ext.page.then(|| self.extension_view());
        let mut ext_focus = self.ext.focus.take();
        let mut ext_event = None;
        let theme_list = self.themes.list.clone();
        let theme_contrast = self.theme_contrast_note();
        let mut theme_errors: Vec<String> = self
            .themes
            .errors
            .iter()
            .map(|e| self.theme_error(e))
            .collect();
        theme_errors.extend(self.extension_errors(false, true));
        let themes_dir = self.settings_dir.as_ref().map(|d| d.join("themes"));
        let icons_dir = self.settings_dir.as_ref().map(|d| d.join("icons"));
        let pack_list = self.icon_packs.list.clone();
        let pack_note = self.icon_pack_note();
        let mut open_themes = false;
        let mut import_theme = false;
        let mut open = true;
        let title = self.t("settings-title", &[]);
        let l = |id: &str| tr(&self.l10n, id, &[]);
        let s = &mut self.settings;
        let recording = &mut self.recording;
        let moved = &mut self.shortcut_moved;
        let import_note = &mut self.shortcut_import;
        let theme_note = &self.theme_import;
        let l10n = &self.l10n;
        let tab = &mut self.settings_tab;
        let filter = &mut self.shortcut_filter;
        let font_pick = &mut self.font_pick;
        let theme_pick = &mut self.theme_pick;
        let families = self.font_families.clone();
        let scanning = self.font_rx.is_some();
        let mut scan_fonts = false;
        let mut open_default_apps = false;
        let mut import_npp = false;
        let was_recording = recording.is_some();
        let mut focus_search = false;
        let focus_tab = std::mem::take(&mut self.settings_focus);
        let focus_next = &mut self.settings_focus;
        let toolbar_page = &mut self.toolbar_page;
        let mut add_to_toolbar = false;
        let close_l = l("window-close");
        const SECTIONS: [(SettingsTab, &str); 7] = [
            (SettingsTab::General, "settings-tab-general"),
            (SettingsTab::Editor, "settings-tab-editor"),
            (SettingsTab::View, "menu-view"),
            (SettingsTab::Appearance, "settings-tab-appearance"),
            (SettingsTab::Toolbar, "settings-tab-toolbar"),
            (SettingsTab::Shortcuts, "settings-shortcuts"),
            (SettingsTab::Extensions, "menu-extensions"),
        ];
        let list_w = settings_list_width(ctx, SECTIONS.iter().map(|(_, id)| l(id)));
        let separator = settings_separator(&ctx.global_style());
        // Dragged no narrower than the layout needs without wrapping; only
        // a narrow main window makes Settings narrower (#445).
        let size = crate::floating::Size {
            min_width: Some(list_w + separator + SETTINGS_PAGE),
            ..crate::floating::SETTINGS
        };
        let (_, shown) = crate::floating::window(
            ctx,
            "text3-settings",
            &title,
            size,
            &mut open,
            &close_l,
            !was_recording,
            |ui| {
                ui.horizontal_top(|ui| {
                    // Section list: a tab list. Only the selected tab is a
                    // Tab stop; arrow keys move between the tabs, Tab goes on
                    // into the section.
                    let list = |ui: &mut egui::Ui| {
                        // Left-aligned items, 8 px in from the selection
                        // fill, as wide as the longest translated name
                        // (#361); a longer one wraps. In a narrow main
                        // window, where the page would get less than its
                        // 440 px, the list gives way down to 140 px (#445).
                        ui.spacing_mut().button_padding.x = 8.0;
                        let room = ui.available_width() - separator - SETTINGS_PAGE;
                        let w = list_w.min(room.max(140.0));
                        ui.set_width(w);
                        ui.ctx().accesskit_node_builder(ui.unique_id(), |n| {
                            n.set_role(egui::accesskit::Role::TabList);
                            n.set_label(l("a11y-settings-sections"));
                        });
                        let mut ids = [egui::Id::NULL; SECTIONS.len()];
                        let mut focused = None;
                        for (k, (t, id)) in SECTIONS.into_iter().enumerate() {
                            let selected = *tab == t;
                            let sense = if selected {
                                egui::Sense::click()
                            } else {
                                egui::Sense::CLICK
                            };
                            let r = ui
                                .allocate_ui_with_layout(
                                    egui::vec2(w, 26.0),
                                    // `left_to_right` centres along the
                                    // row; the text starts at the left.
                                    egui::Layout::left_to_right(egui::Align::Center)
                                        .with_main_align(egui::Align::Min)
                                        .with_main_justify(true),
                                    |ui| {
                                        ui.add(
                                            egui::Button::selectable(selected, l(id))
                                                .wrap()
                                                .min_size(egui::vec2(0.0, 26.0))
                                                .sense(sense),
                                        )
                                    },
                                )
                                .inner;
                            ui.ctx().accesskit_node_builder(r.id, |n| {
                                n.set_role(egui::accesskit::Role::Tab);
                                n.clear_toggled();
                                n.set_selected(selected);
                            });
                            ids[k] = r.id;
                            if r.has_focus() {
                                focused = Some(k);
                            }
                            if selected && focus_tab {
                                ui.memory_mut(|m| m.request_focus(r.id));
                                r.scroll_to_me(None);
                            }
                            if r.clicked() {
                                if t == SettingsTab::Shortcuts && *tab != t {
                                    focus_search = true;
                                }
                                *tab = t;
                            }
                        }
                        if let Some(k) = focused {
                            ui.memory_mut(|m| {
                                m.set_focus_lock_filter(
                                    ids[k],
                                    egui::EventFilter {
                                        horizontal_arrows: true,
                                        vertical_arrows: true,
                                        ..Default::default()
                                    },
                                );
                            });
                            let n = SECTIONS.len();
                            let to = ui.input_mut(|i| {
                                use egui::{Key, Modifiers as M};
                                if i.consume_key(M::NONE, Key::ArrowDown)
                                    || i.consume_key(M::NONE, Key::ArrowRight)
                                {
                                    Some((k + 1) % n)
                                } else if i.consume_key(M::NONE, Key::ArrowUp)
                                    || i.consume_key(M::NONE, Key::ArrowLeft)
                                {
                                    Some((k + n - 1) % n)
                                } else if i.consume_key(M::NONE, Key::Home) {
                                    Some(0)
                                } else if i.consume_key(M::NONE, Key::End) {
                                    Some(n - 1)
                                } else {
                                    None
                                }
                            });
                            if let Some(j) = to {
                                *tab = SECTIONS[j].0;
                                ui.memory_mut(|m| m.request_focus(ids[j]));
                                // Into view, once it is laid out as chosen.
                                *focus_next = true;
                            }
                        }
                    };
                    // A low main window has no height for all of them:
                    // the list scrolls there.
                    let height = ui.ctx().content_rect().height();
                    ui.vertical(|ui| {
                        egui::ScrollArea::vertical()
                            .id_salt("settings-sections")
                            .max_height(height - 80.0)
                            .show(ui, list);
                    });
                    ui.separator();
                    let section = SECTIONS
                        .iter()
                        .find(|(t, _)| *t == *tab)
                        .map_or(String::new(), |(_, id)| l(id));
                    ui.vertical(|ui| {
                        ui.ctx().accesskit_node_builder(ui.unique_id(), |n| {
                            n.set_role(egui::accesskit::Role::TabPanel);
                            n.set_label(section);
                        });
                        ui.set_min_height(ui.available_height());
                        // 440 px, or what a narrow main window leaves
                        // (#445): the page wraps and scrolls instead of
                        // pushing Settings past the window's edges.
                        ui.set_min_width(ui.available_width().min(SETTINGS_PAGE));
                        match *tab {
                            SettingsTab::General => {
                                // A long page scrolls; the window keeps its
                                // size (#390).
                                settings_page(ui, "settings-general", |ui| {
                                    egui::Grid::new("settings-general")
                                        .num_columns(2)
                                        .spacing([16.0, 10.0])
                                        .show(ui, |ui| {
                                            ui.label(l("settings-language"));
                                            let current = s
                                                .locale
                                                .as_deref()
                                                .and_then(|t| {
                                                    text3_i18n::LANGUAGES
                                                        .iter()
                                                        .find(|(tag, _)| *tag == t)
                                                })
                                                .map_or_else(
                                                    || l("settings-language-system"),
                                                    |(_, name)| (*name).to_owned(),
                                                );
                                            let id = "settings-language";
                                            // Cut short with "…" in a narrow
                                            // main window (#445).
                                            let hint = current.clone();
                                            let lang = egui::ComboBox::from_id_salt(id)
                                                .selected_text(current)
                                                .truncate()
                                                .show_ui(ui, |ui| {
                                                    ui.selectable_value(
                                                        &mut s.locale,
                                                        None,
                                                        l("settings-language-system"),
                                                    );
                                                    // Language names in their own language.
                                                    for (tag, name) in text3_i18n::LANGUAGES {
                                                        ui.selectable_value(
                                                            &mut s.locale,
                                                            Some((*tag).to_owned()),
                                                            *name,
                                                        );
                                                    }
                                                })
                                                .response;
                                            let lang = cut_hint(ui, lang, &hint);
                                            reveal(&lang);
                                            ui.end_row();
                                            setting_detail_at(
                                                ui,
                                                &lang,
                                                &l("settings-language-note"),
                                                0.0,
                                            );
                                            ui.label("");
                                            setting_check(
                                                ui,
                                                &mut s.restore_session,
                                                l("settings-restore-session"),
                                            );
                                            ui.end_row();
                                            ui.label("");
                                            let r = setting_check(
                                                ui,
                                                &mut s.hot_exit,
                                                l("settings-hot-exit"),
                                            );
                                            ui.end_row();
                                            let detail = l("settings-hot-exit-detail");
                                            setting_detail(ui, &r, &detail);
                                            ui.label("");
                                            let r = setting_check(
                                                ui,
                                                &mut s.auto_save,
                                                l("settings-auto-save"),
                                            );
                                            ui.end_row();
                                            let detail = l("settings-auto-save-detail");
                                            setting_detail(ui, &r, &detail);
                                            ui.label("");
                                            let r = setting_check(
                                                ui,
                                                &mut s.local_history,
                                                l("settings-local-history"),
                                            );
                                            ui.end_row();
                                            let detail = l("settings-local-history-detail");
                                            setting_detail(ui, &r, &detail);
                                            // The App Store build: updates come from the
                                            // store; the sandbox cannot change defaults.
                                            if !text3_app::STORE {
                                                // One choice: Off, stable or
                                                // nightly (#295).
                                                let name = l("settings-check-updates");
                                                ui.label(&name);
                                                let label = |c: UpdateChannel| {
                                                    l(match c {
                                                        UpdateChannel::Off => {
                                                            "settings-updates-off"
                                                        }
                                                        UpdateChannel::Stable => {
                                                            "settings-updates-stable"
                                                        }
                                                        UpdateChannel::Nightly => {
                                                            "settings-updates-nightly"
                                                        }
                                                    })
                                                };
                                                let r = egui::ComboBox::from_id_salt(
                                                    "settings-check-updates",
                                                )
                                                .selected_text(label(s.update_channel))
                                                .show_ui(ui, |ui| {
                                                    for c in UpdateChannel::ALL {
                                                        ui.selectable_value(
                                                            &mut s.update_channel,
                                                            c,
                                                            label(c),
                                                        );
                                                    }
                                                })
                                                .response;
                                                reveal(&r);
                                                ui.ctx().accesskit_node_builder(r.id, |n| {
                                                    n.set_label(name.clone())
                                                });
                                                ui.end_row();
                                                let nightly =
                                                    s.update_channel == UpdateChannel::Nightly;
                                                let detail = if nightly {
                                                    l("settings-updates-nightly-detail")
                                                } else {
                                                    l("settings-check-updates-detail")
                                                };
                                                setting_detail_at(ui, &r, &detail, 0.0);
                                                ui.label(l("settings-default-apps"));
                                                let r =
                                                    ui.button(l("settings-default-apps-button"));
                                                reveal(&r);
                                                if r.clicked() {
                                                    open_default_apps = true;
                                                }
                                                ui.end_row();
                                            }
                                            // The one-time note after an update (#917),
                                            // last: apart from the history group.
                                            // Store builds have no note (#1262).
                                            if !text3_app::STORE {
                                                ui.label("");
                                                let mut note = !s.support_note_off;
                                                setting_check(
                                                    ui,
                                                    &mut note,
                                                    l("settings-support-note"),
                                                );
                                                s.support_note_off = !note;
                                                ui.end_row();
                                            }
                                        });
                                });
                            }
                            SettingsTab::Editor => {
                                settings_page(ui, "settings-editor", |ui| {
                                    egui::Grid::new("settings-editor")
                                        .num_columns(2)
                                        .spacing([16.0, 10.0])
                                        .show(ui, |ui| {
                                            ui.label(l("settings-tab-width"));
                                            let r = ui.add(
                                                egui::DragValue::new(&mut s.tab_width)
                                                    .range(1..=16),
                                            );
                                            reveal(&r);
                                            ui.end_row();
                                            ui.label("");
                                            setting_check(
                                                ui,
                                                &mut s.insert_spaces,
                                                l("settings-insert-spaces"),
                                            );
                                            ui.end_row();
                                            ui.label("");
                                            setting_check(
                                                ui,
                                                &mut s.word_wrap,
                                                l("settings-word-wrap"),
                                            );
                                            ui.end_row();
                                            ui.label("");
                                            let r = setting_check(
                                                ui,
                                                &mut s.suggest_words,
                                                l("settings-suggest-words"),
                                            );
                                            ui.end_row();
                                            let detail = l("settings-suggest-words-detail");
                                            setting_detail(ui, &r, &detail);
                                            ui.label("");
                                            let r = setting_check(
                                                ui,
                                                &mut s.close_pairs,
                                                l("settings-close-pairs"),
                                            );
                                            ui.end_row();
                                            let detail = l("settings-close-pairs-detail");
                                            setting_detail(ui, &r, &detail);
                                            ui.label("");
                                            setting_check(
                                                ui,
                                                &mut s.show_example_recipes,
                                                l("settings-editor-example-recipes"),
                                            );
                                            ui.end_row();
                                            let name = l("settings-spelling-language");
                                            ui.label(&name);
                                            let match_l = l("settings-spelling-match");
                                            // A code not on this system (set
                                            // elsewhere) is named among the
                                            // system's, so it keeps its region.
                                            let selected = match &s.spelling_language {
                                                None => match_l.clone(),
                                                Some(code) => spell_langs
                                                    .iter()
                                                    .find(|(c, _)| c == code)
                                                    .map(|(_, n)| n.clone())
                                                    .unwrap_or_else(|| {
                                                        let mut codes: Vec<String> = spell_langs
                                                            .iter()
                                                            .map(|(c, _)| c.clone())
                                                            .collect();
                                                        codes.push(code.clone());
                                                        text3_i18n::dictionary_names(&codes)
                                                            .pop()
                                                            .unwrap_or_default()
                                                    }),
                                            };
                                            let r =
                                                egui::ComboBox::from_id_salt("settings-spelling")
                                                    .selected_text(selected)
                                                    .show_ui(ui, |ui| {
                                                        ui.selectable_value(
                                                            &mut s.spelling_language,
                                                            None,
                                                            match_l,
                                                        );
                                                        for (code, lang) in &spell_langs {
                                                            ui.selectable_value(
                                                                &mut s.spelling_language,
                                                                Some(code.clone()),
                                                                lang,
                                                            );
                                                        }
                                                    })
                                                    .response;
                                            ui.ctx().accesskit_node_builder(r.id, |n| {
                                                n.set_label(name)
                                            });
                                            reveal(&r);
                                            ui.end_row();
                                        });
                                });
                            }
                            SettingsTab::View => {
                                settings_page(ui, "settings-view", |ui| {
                                    egui::Grid::new("settings-view")
                                        .num_columns(2)
                                        .spacing([16.0, 10.0])
                                        .show(ui, |ui| {
                                            ui.label("");
                                            setting_check(
                                                ui,
                                                &mut s.minimap,
                                                l("settings-minimap"),
                                            );
                                            ui.end_row();
                                            ui.label("");
                                            setting_check(
                                                ui,
                                                &mut s.invisibles,
                                                l("settings-invisibles"),
                                            );
                                            ui.end_row();
                                            ui.label("");
                                            let r = setting_check(
                                                ui,
                                                &mut s.indent_guides,
                                                l("settings-indent-guides"),
                                            );
                                            ui.end_row();
                                            let detail = l("settings-indent-guides-detail");
                                            setting_detail(ui, &r, &detail);
                                            ui.label("");
                                            setting_check(
                                                ui,
                                                &mut s.column_guide,
                                                l("settings-column-guide"),
                                            );
                                            ui.end_row();
                                            let name = ui.label(l("settings-guide-column"));
                                            let r = ui
                                                .add_enabled(
                                                    s.column_guide,
                                                    egui::DragValue::new(&mut s.guide_column)
                                                        .range(1..=500),
                                                )
                                                .labelled_by(name.id);
                                            reveal(&r);
                                            ui.end_row();
                                            ui.label("");
                                            setting_check(
                                                ui,
                                                &mut s.color_swatches,
                                                l("settings-color-swatches"),
                                            );
                                            ui.end_row();
                                            ui.label("");
                                            setting_check(
                                                ui,
                                                &mut s.change_marks,
                                                l("settings-change-marks"),
                                            );
                                            ui.end_row();
                                            ui.label("");
                                            setting_check(
                                                ui,
                                                &mut s.mark_word,
                                                l("settings-mark-word"),
                                            );
                                            ui.end_row();
                                            ui.label("");
                                            setting_check(
                                                ui,
                                                &mut s.show_counts,
                                                l("settings-show-counts"),
                                            );
                                            ui.end_row();
                                        });
                                });
                            }
                            SettingsTab::Appearance => {
                                // One grid like General and Editor (#362):
                                // Theme, then Font, then one preview of both.
                                // The pane scrolls, not the list.
                                settings_page(ui, "settings-appearance", |ui| {
                                    egui::Grid::new("settings-appearance-grid")
                                        .num_columns(2)
                                        .spacing([16.0, 10.0])
                                        .show(ui, |ui| {
                                            let name = l("settings-theme");
                                            ui.label(&name);
                                            let rows = theme_rows(&theme_list, &l);
                                            let was = match &s.color_theme {
                                                Some(id) => ThemePick::Color(id.clone()),
                                                None => ThemePick::Builtin(s.theme),
                                            };
                                            let current = rows
                                                .iter()
                                                .find(|r| r.value == was)
                                                .or_else(|| {
                                                    let b = ThemePick::Builtin(s.theme);
                                                    rows.iter().find(|r| r.value == b)
                                                })
                                                .map_or_else(String::new, |r| r.label.clone());
                                            let mut chosen = was.clone();
                                            let r = grouped_picker(
                                                ui,
                                                "settings-theme",
                                                &name,
                                                current,
                                                &rows,
                                                &mut chosen,
                                                theme_pick,
                                                None,
                                            );
                                            if chosen != was {
                                                match chosen {
                                                    ThemePick::Builtin(v) => {
                                                        s.theme = v;
                                                        s.color_theme = None;
                                                    }
                                                    ThemePick::Color(id) => {
                                                        s.color_theme = Some(id);
                                                    }
                                                }
                                            }
                                            ui.end_row();
                                            if s.color_theme.is_none()
                                                && s.theme == ThemeChoice::System
                                            {
                                                setting_detail_at(
                                                    ui,
                                                    &r,
                                                    &l("settings-theme-system-detail"),
                                                    0.0,
                                                );
                                            }
                                            // In the theme it warns about, so
                                            // in a colour readable there.
                                            if let Some(note) = &theme_contrast {
                                                let ground = ui.visuals().window_fill;
                                                let p = theme::palette(ui.ctx());
                                                let c = crate::themes::readable_warning(p, ground);
                                                setting_note_at(ui, &r, note, c, 0.0);
                                            }
                                            ui.label("");
                                            ui.vertical(|ui| {
                                                let r = ui.button(l("settings-theme-open-folder"));
                                                let r = match &themes_dir {
                                                    Some(d) => {
                                                        r.on_hover_text(d.display().to_string())
                                                    }
                                                    None => r,
                                                };
                                                if r.clicked() {
                                                    open_themes = true;
                                                }
                                                if ui
                                                    .button(l("settings-theme-import"))
                                                    .on_hover_text(l("settings-theme-import-hint"))
                                                    .clicked()
                                                {
                                                    import_theme = true;
                                                }
                                                if let Some((text, error)) = theme_note {
                                                    let p = theme::palette(ui.ctx());
                                                    let c = if *error { p.warning } else { p.text };
                                                    detail_text_at(ui, text, c, 0.0);
                                                }
                                                let warning = theme::palette(ui.ctx()).warning;
                                                // Wrapped at the column, never cut
                                                // short (#479).
                                                for err in &theme_errors {
                                                    detail_text_at(ui, err, warning, 0.0);
                                                }
                                            });
                                            ui.end_row();
                                            let name = l("settings-icons");
                                            ui.label(&name);
                                            let default_l = l("settings-icons-default");
                                            let selected = s
                                                .icon_pack
                                                .clone()
                                                .unwrap_or_else(|| default_l.clone());
                                            let mut r =
                                                egui::ComboBox::from_id_salt("settings-icons")
                                                    .selected_text(selected)
                                                    .show_ui(ui, |ui| {
                                                        ui.selectable_value(
                                                            &mut s.icon_pack,
                                                            None,
                                                            default_l,
                                                        );
                                                        for pack in &pack_list {
                                                            ui.selectable_value(
                                                                &mut s.icon_pack,
                                                                Some(pack.clone()),
                                                                pack,
                                                            );
                                                        }
                                                    })
                                                    .response;
                                            if let Some(d) = &icons_dir {
                                                r = r.on_hover_text(d.display().to_string());
                                            }
                                            ui.ctx().accesskit_node_builder(r.id, |n| {
                                                n.set_label(name)
                                            });
                                            ui.end_row();
                                            if let Some(note) = &pack_note {
                                                ui.label("");
                                                let warning = theme::palette(ui.ctx()).warning;
                                                detail_text_at(ui, note, warning, 0.0);
                                                ui.end_row();
                                            }
                                            ui.label("");
                                            let r = setting_check(
                                                ui,
                                                &mut s.tab_scroll_arrows,
                                                l("settings-tab-scroll-arrows"),
                                            );
                                            ui.end_row();
                                            let detail = l("settings-tab-scroll-arrows-detail");
                                            setting_detail(ui, &r, &detail);
                                            let name = l("settings-font");
                                            ui.label(&name);
                                            let default_name = l("settings-font-default");
                                            let current = s
                                                .editor_font
                                                .clone()
                                                .unwrap_or_else(|| default_name.clone());
                                            match &families {
                                                None => {
                                                    scan_fonts = !scanning;
                                                    ui.horizontal(|ui| {
                                                        ui.spinner();
                                                        ui.weak(l("settings-font-loading"));
                                                    });
                                                }
                                                Some(list) => {
                                                    let labels = FontPickLabels {
                                                        name,
                                                        default: default_name,
                                                        filter: l("settings-font-filter"),
                                                        none: l("settings-font-none"),
                                                        count: &|n| {
                                                            tr(
                                                                l10n,
                                                                "settings-font-count",
                                                                &[("count", (n as i64).into())],
                                                            )
                                                        },
                                                    };
                                                    font_picker(
                                                        ui,
                                                        current,
                                                        list,
                                                        &mut s.editor_font,
                                                        font_pick,
                                                        &labels,
                                                    );
                                                }
                                            }
                                            ui.end_row();
                                            let name = l("settings-font-size");
                                            ui.label(&name);
                                            let (before, after) = around_value(&tr(
                                                l10n,
                                                "settings-font-size-value",
                                                &[("size", VALUE_MARK.into())],
                                            ));
                                            let mut size = egui::DragValue::new(&mut s.font_size)
                                                .range(
                                                    text3_app::settings::FONT_SIZE_MIN
                                                        ..=text3_app::settings::FONT_SIZE_MAX,
                                                )
                                                .speed(0.25)
                                                .suffix(after);
                                            // An empty prefix would still take up space.
                                            if !before.is_empty() {
                                                size = size.prefix(before);
                                            }
                                            ui.add(size).accessible_name(name);
                                            ui.end_row();
                                            ui.label("");
                                            font_preview(ui, s.font_size);
                                            ui.end_row();
                                        });
                                });
                            }
                            SettingsTab::Toolbar => {
                                settings_page(ui, "settings-toolbar", |ui| {
                                    use crate::toolbarview::{PageEvent, PageStrings, plain_label};
                                    let defaults = toolbar_defaults();
                                    let moved_l = |command: &str, position: usize, count: usize| {
                                        tr(
                                            l10n,
                                            "settings-toolbar-moved",
                                            &[
                                                ("command", command.to_owned().into()),
                                                ("position", (position as i64).into()),
                                                ("count", (count as i64).into()),
                                            ],
                                        )
                                    };
                                    let strings = PageStrings {
                                        show: l("settings-toolbar-show"),
                                        items: l("settings-toolbar-items"),
                                        move_up: l("settings-toolbar-move-up"),
                                        move_down: l("settings-toolbar-move-down"),
                                        remove: l("settings-toolbar-remove"),
                                        add_command: l("settings-toolbar-add-command"),
                                        add_separator: l("settings-toolbar-add-separator"),
                                        reset: l("settings-toolbar-reset"),
                                        hint: l("settings-toolbar-hint"),
                                        separator: l("settings-toolbar-separator"),
                                        empty: l("settings-toolbar-empty"),
                                        moved: &moved_l,
                                    };
                                    let describe = |id: &str| match MenuAction::from_id(id) {
                                        Some(a) => (plain_label(&l(a.label_id())), Some(a)),
                                        None => (id.to_owned(), None),
                                    };
                                    let event = toolbar_page.show(
                                        ui,
                                        &mut s.toolbar_visible,
                                        &mut s.toolbar_appearance,
                                        &l,
                                        &mut s.toolbar_items,
                                        &defaults,
                                        &toolbar_knows,
                                        &describe,
                                        &strings,
                                    );
                                    if event == Some(PageEvent::AddCommand) {
                                        add_to_toolbar = true;
                                    }
                                });
                            }
                            SettingsTab::Extensions => {
                                settings_page(ui, "settings-extensions", |ui| {
                                    if let Some(view) = &ext_view {
                                        ext_event = extension_page::show(
                                            ui,
                                            view,
                                            &mut s.extensions_off,
                                            &mut ext_focus,
                                            &l,
                                        );
                                    }
                                });
                            }
                            SettingsTab::Shortcuts => {
                                use text3_app::keymap::Preset;
                                // The fields above the list keep the list's
                                // right margin, so the search field ends
                                // where the rows and Change buttons do (#450).
                                let header = egui::Frame::NONE.inner_margin(egui::Margin {
                                    right: SETTINGS_PAGE_MARGIN,
                                    ..Default::default()
                                });
                                header.show(ui, |ui| {
                                    let presets = [
                                        (Preset::Default, l("settings-keymap-default")),
                                        (Preset::NotepadPlusPlus, l("settings-keymap-notepadpp")),
                                    ];
                                    let preset_l = l("settings-keymap-preset");
                                    let row = |ui: &mut egui::Ui| {
                                        ui.label(&preset_l);
                                        for (p, name) in &presets {
                                            ui.radio_value(&mut s.keymap.preset, *p, name);
                                        }
                                    };
                                    // One row; it wraps only in a narrow main
                                    // window (#445), where it would not fit.
                                    if preset_row_width(ui, &preset_l, &presets)
                                        <= ui.available_width()
                                    {
                                        ui.horizontal(row);
                                    } else {
                                        ui.horizontal_wrapped(row);
                                    }
                                    ui.horizontal_wrapped(|ui| {
                                        // The file dialog opens after
                                        // this window is drawn (#606).
                                        if ui
                                            .button(l("settings-shortcut-import-npp"))
                                            .on_hover_text(l("settings-shortcut-import-npp-hint"))
                                            .clicked()
                                        {
                                            import_npp = true;
                                        }
                                        if let Some((text, error)) = import_note.as_ref() {
                                            let p = theme::palette(ui.ctx());
                                            let r = ui.colored_label(
                                                if *error { p.warning } else { p.text },
                                                text,
                                            );
                                            crate::structured::announce(ui, r.id);
                                        }
                                    });
                                    let search = ui
                                        .add(
                                            egui::TextEdit::singleline(filter)
                                                .hint_text(l("settings-shortcut-search"))
                                                .desired_width(f32::INFINITY),
                                        )
                                        .accessible_name(l("settings-shortcut-search"));
                                    if focus_search {
                                        search.request_focus();
                                    }
                                    if !moved.is_empty() {
                                        let r = ui.colored_label(
                                            theme::palette(ui.ctx()).warning,
                                            format!(
                                                "{} {}",
                                                l("settings-shortcut-moved"),
                                                moved.join(", ")
                                            ),
                                        );
                                        crate::structured::announce(ui, r.id);
                                    }
                                });
                                let needle = filter.to_lowercase();
                                // Grouped by menu, in menu order.
                                const GROUPS: [&str; 6] =
                                    ["file", "edit", "view", "tools", "window", "app"];
                                let groups: Vec<(&str, Vec<ShortcutRow>)> = GROUPS
                                    .into_iter()
                                    .map(|g| {
                                        let rows = MenuAction::ALL
                                            .into_iter()
                                            .filter(|a| a.command_id().split('.').next() == Some(g))
                                            .filter(|a| {
                                                menu::purchases() || *a != MenuAction::Support
                                            })
                                            .filter(|a| menu::prints() || *a != MenuAction::Print)
                                            .filter(|a| {
                                                menu::exports() || *a != MenuAction::ExportPdf
                                            })
                                            .map(|a| {
                                                let label = l(a.label_id())
                                                    .trim_end_matches('…')
                                                    .to_owned();
                                                let keys = a
                                                    .shortcut(&s.keymap)
                                                    .map(|k| ctx.format_shortcut(&k))
                                                    .unwrap_or_default();
                                                (a, label, keys)
                                            })
                                            .filter(|(_, label, keys)| {
                                                needle.is_empty()
                                                    || label.to_lowercase().contains(&needle)
                                                    || keys.to_lowercase().contains(&needle)
                                            })
                                            .collect::<Vec<_>>();
                                        (g, rows)
                                    })
                                    .filter(|(_, rows)| !rows.is_empty())
                                    .collect();
                                let change_l = l("settings-shortcut-change");
                                let reset_l = l("settings-shortcut-reset");
                                // Scrolls like the other pages, with the
                                // handle showing (#450); sideways only when
                                // the window is too narrow even for wrapped
                                // names (#363).
                                settings_page(ui, "settings-shortcuts", |ui| {
                                    // Standard or Vim keys (#959).
                                    ui.horizontal_wrapped(|ui| {
                                        ui.label(l("settings-keymode"));
                                        ui.radio_value(
                                            &mut s.vim_keys,
                                            false,
                                            l("settings-keymode-standard"),
                                        );
                                        ui.radio_value(
                                            &mut s.vim_keys,
                                            true,
                                            l("settings-keymode-vim"),
                                        );
                                    });
                                    // One set of column widths for every
                                    // group, so the columns line up (#363).
                                    let cols = shortcut_columns(
                                        ui,
                                        groups.iter().flat_map(|(_, rows)| {
                                            rows.iter().map(|(_, n, k)| (n.as_str(), k.as_str()))
                                        }),
                                        &change_l,
                                        &reset_l,
                                    );
                                    // The row stripes end at the content
                                    // edge with the Change buttons, not
                                    // 2 px past it (#450).
                                    let edge = ui.max_rect().left() + cols.width();
                                    ui.shrink_clip_rect(egui::Rect::everything_left_of(edge));
                                    for (g, rows) in groups {
                                        ui.add_space(6.0);
                                        ui.strong(match g {
                                            "app" => "Text³".to_owned(),
                                            other => l(&format!("menu-{other}")),
                                        });
                                        egui::Grid::new(("shortcuts", g))
                                            .num_columns(3)
                                            .striped(true)
                                            .spacing([cols.gap, 4.0])
                                            .show(ui, |ui| {
                                                for (a, label, keys) in rows {
                                                    // The command takes the
                                                    // rest of the row and wraps.
                                                    fixed_label(ui, cols.name, &label);
                                                    let waiting = *recording == Some(a);
                                                    let text = if waiting {
                                                        l("settings-shortcut-press")
                                                    } else {
                                                        keys.clone()
                                                    };
                                                    // The prompt wraps inside the
                                                    // column instead of widening it.
                                                    fixed_label(
                                                        ui,
                                                        cols.keys,
                                                        egui::RichText::new(text).monospace(),
                                                    );
                                                    // The buttons name their command for
                                                    // screen readers; while waiting for a
                                                    // chord, Change says so.
                                                    let lt = |id: &str| {
                                                        tr(
                                                            l10n,
                                                            id,
                                                            &[("command", label.clone().into())],
                                                        )
                                                    };
                                                    let change_name = if waiting {
                                                        l("settings-shortcut-press")
                                                    } else if keys.is_empty() {
                                                        lt("a11y-shortcut-change")
                                                    } else {
                                                        tr(
                                                            l10n,
                                                            "a11y-shortcut-change-current",
                                                            &[
                                                                ("command", label.clone().into()),
                                                                ("keys", keys.clone().into()),
                                                            ],
                                                        )
                                                    };
                                                    let custom = s
                                                        .keymap
                                                        .custom
                                                        .contains_key(a.command_id());
                                                    let reset = custom.then(|| {
                                                        (
                                                            reset_l.as_str(),
                                                            lt("a11y-shortcut-reset"),
                                                        )
                                                    });
                                                    let (change, reset) = shortcut_buttons(
                                                        ui,
                                                        &cols,
                                                        (&change_l, change_name),
                                                        reset,
                                                    );
                                                    if change {
                                                        *recording = Some(a);
                                                    }
                                                    if reset {
                                                        s.keymap.custom.remove(a.command_id());
                                                    }
                                                    ui.end_row();
                                                }
                                            });
                                    }
                                });
                            }
                        }
                    });
                });
                if let Some(a) = *recording {
                    // Capture the next chord; Escape cancels.
                    let pressed = ui.input(|i| {
                        i.events.iter().find_map(|e| match e {
                            egui::Event::Key {
                                key,
                                pressed: true,
                                modifiers,
                                ..
                            } => Some((*key, *modifiers)),
                            _ => None,
                        })
                    });
                    match pressed {
                        Some((egui::Key::Escape, _)) => *recording = None,
                        Some((key, m)) => {
                            if let Some(chord) = menu::chord_from_press(key, m) {
                                let clash: Vec<String> = MenuAction::ALL
                                    .into_iter()
                                    .filter(|o| {
                                        *o != a
                                            && o.shortcut(&s.keymap) == menu::chord_to_egui(&chord)
                                    })
                                    .map(|o| l(o.label_id()))
                                    .collect();
                                // The other command loses this shortcut.
                                for o in MenuAction::ALL {
                                    if o != a
                                        && o.shortcut(&s.keymap) == menu::chord_to_egui(&chord)
                                    {
                                        s.keymap.custom.insert(o.command_id().to_owned(), None);
                                    }
                                }
                                s.keymap
                                    .custom
                                    .insert(a.command_id().to_owned(), Some(chord));
                                *recording = None;
                                *moved = clash;
                            }
                        }
                        None => {}
                    }
                }
            },
        );
        if open_default_apps {
            self.open_default_apps();
        }
        if add_to_toolbar {
            self.palette.open(crate::palette::Mode::AddToToolbar);
        }
        if open_themes && let Some(dir) = themes_dir {
            self.open_settings_folder(&dir, "settings-theme-folder-failed");
        }
        if import_theme
            && let Some(path) = self.native_dialog(|d| {
                d.add_filter("Colour theme", &["tmTheme", "json"])
                    .pick_file()
            })
        {
            let dir = self.settings_dir.as_ref().map(|d| d.join("themes"));
            self.theme_import = Some(import_theme_file(&path, dir.as_deref(), &self.l10n));
            self.read_themes();
            ctx.request_repaint();
        }
        if import_npp
            && let Some(path) = self.native_dialog(|d| d.add_filter("XML", &["xml"]).pick_file())
        {
            self.shortcut_import = Some(import_npp_shortcuts(
                &path,
                &mut self.settings.keymap,
                &self.l10n,
            ));
            self.shortcut_moved.clear();
            ctx.request_repaint();
        }
        if scan_fonts {
            self.font_job(|| FontMsg::Families(text3_app::fonts::monospace_families()));
        }
        if self.settings.editor_font != before.editor_font {
            self.request_editor_font();
        }
        if self.settings != before {
            self.save_settings();
        }
        self.ext.focus = ext_focus;
        if self.settings.extensions_off != before.extensions_off {
            self.extensions_changed();
        }
        if let Some(event) = ext_event {
            self.extension_page_event(event);
        }
        // Keep the native menu's shortcuts in step; clear them while
        // recording so the menu does not swallow the key press.
        #[cfg(target_os = "macos")]
        if let Some(m) = &self.native_menu {
            if self.recording.is_some() && !was_recording {
                m.clear_shortcuts();
                text3_platform::skip_menu_search_for_plain_keys(Default::default());
            } else if (was_recording && self.recording.is_none())
                || self.settings.keymap != before.keymap
            {
                m.apply_keymap(&self.settings.keymap);
                // The menu's own keys without ⌘ or ⌃ changed (#649).
                text3_platform::skip_menu_search_for_plain_keys(Default::default());
            }
        }
        #[cfg(not(target_os = "macos"))]
        let _ = was_recording;
        self.note_floating(Floating::Settings, shown);
        if !open {
            self.settings_open = false;
            self.focus_active();
        }
    }
}

/// Stands for the number when a message with a unit is formatted for a
/// number box; no translation contains it.
const VALUE_MARK: &str = "\0";

/// The text before and after [`VALUE_MARK`] in a formatted message: a
/// number box draws and edits the number itself, between the two.
fn around_value(text: &str) -> (String, String) {
    let (before, after) = text.split_once(VALUE_MARK).unwrap_or(("", text));
    (before.to_owned(), after.to_owned())
}

/// The width of the Settings Preset row on one line (#445): the label
/// and a radio button per preset, with the spacing between them.
fn preset_row_width<P>(ui: &egui::Ui, label: &str, presets: &[(P, String)]) -> f32 {
    let text = |t: &str| {
        egui::WidgetText::from(t)
            .into_galley(
                ui,
                Some(egui::TextWrapMode::Extend),
                f32::INFINITY,
                egui::TextStyle::Body,
            )
            .size()
            .x
    };
    let sp = ui.spacing();
    let radios: f32 = presets
        .iter()
        .map(|(_, name)| sp.icon_width + sp.icon_spacing + text(name))
        .sum();
    text(label) + radios + sp.item_spacing.x * presets.len() as f32
}

/// The whole name of a drop-down as its tooltip when a narrow main
/// window cuts it short with "…" (#445).
pub(super) fn cut_hint(ui: &egui::Ui, r: egui::Response, text: &str) -> egui::Response {
    let sp = ui.spacing();
    let full = egui::WidgetText::from(text)
        .into_galley(
            ui,
            Some(egui::TextWrapMode::Extend),
            f32::INFINITY,
            egui::TextStyle::Button,
        )
        .size()
        .x
        + sp.icon_spacing
        + sp.icon_width
        + 2.0 * sp.button_padding.x;
    if r.rect.width() + 1.0 < full {
        r.on_hover_text(text)
    } else {
        r
    }
}

/// The width of a Settings page when the main window leaves room for it.
pub(super) const SETTINGS_PAGE: f32 = 440.0;

/// The width of the Settings section list (#361): the widest name plus
/// the 8 px padding on both sides, between 140 and 200 px.
pub(super) fn settings_list_width(ctx: &egui::Context, names: impl Iterator<Item = String>) -> f32 {
    let font = egui::TextStyle::Button.resolve(&ctx.global_style());
    let widest = names
        .map(|n| {
            ctx.fonts_mut(|f| f.layout_no_wrap(n, font.clone(), egui::Color32::PLACEHOLDER))
                .size()
                .x
        })
        .fold(0.0, f32::max);
    (widest + 2.0 * 8.0).clamp(140.0, 200.0)
}

/// The separator between the Settings section list and the page: its
/// 6 px and the item spacing on both sides of it.
pub(super) fn settings_separator(style: &egui::Style) -> f32 {
    style.spacing.item_spacing.x * 2.0 + 6.0
}

/// A shortcut table row: the command, its name and its formatted keys.
type ShortcutRow = (MenuAction, String, String);

/// The x gap between the shortcut table's columns, half of it in a
/// narrow page (#450).
pub(super) const SHORTCUT_COL_GAP: f32 = 16.0;

/// The shortcut table's column widths, shared by every menu group (#363).
#[derive(Debug, Clone, Copy)]
struct ShortcutColumns {
    name: f32,
    keys: f32,
    actions: f32,
    /// Reset goes under Change instead of beside it: a narrow page has
    /// no room for both side by side (#450).
    stacked: bool,
    /// The gap between the columns.
    gap: f32,
    /// The Change and Reset buttons' widths side by side.
    change: f32,
    reset: f32,
}

impl ShortcutColumns {
    /// The table's width: its columns and the gaps between them.
    fn width(&self) -> f32 {
        self.name + self.keys + self.actions + 2.0 * self.gap
    }
}

/// Measure the shortcut table from the rows shown, each a command name
/// and its keys: the keys column fits the widest shortcut (at least
/// 64 px), the actions column fits Change and Reset (Reset always
/// reserved), and the command name takes the rest, so the table fills
/// the page at any width (#363, #445).
///
/// In a narrow page (#450): where Change and Reset side by side would
/// leave the name less than 8 em of body text or half the longest name
/// (more than two lines), Reset goes under Change, the column fits the
/// wider of the two and the gaps halve. The name is never narrower than
/// its widest word, so no word breaks; when that leaves too little room,
/// the keys column gives way and long shortcuts wrap after "+" instead.
/// Only the smallest main window still scrolls sideways (64 px names).
/// The actions column takes the part of a pixel the name's whole-pixel
/// width leaves, so Change ends right at the edge.
fn shortcut_columns<'a>(
    ui: &egui::Ui,
    rows: impl Iterator<Item = (&'a str, &'a str)>,
    change: &str,
    reset: &str,
) -> ShortcutColumns {
    let galley = |t: egui::WidgetText, style: egui::TextStyle| {
        t.into_galley(ui, Some(egui::TextWrapMode::Extend), f32::INFINITY, style)
    };
    let width = |t: egui::WidgetText, style: egui::TextStyle| galley(t, style).size().x;
    // The widest piece between break points: spaces, and after `after`.
    let widest_piece = |g: &egui::Galley, after: &[char]| {
        let mut widest = 0.0_f32;
        let mut start = 0.0;
        for row in &g.rows {
            for gl in &row.glyphs {
                if gl.chr.is_whitespace() {
                    start = gl.max_x();
                } else {
                    widest = widest.max(gl.max_x() - start);
                    if after.contains(&gl.chr) {
                        start = gl.max_x();
                    }
                }
            }
        }
        widest
    };
    let (mut keys, mut key_piece, mut longest, mut word) = (64.0_f32, 0.0_f32, 0.0_f32, 0.0_f32);
    for (name, k) in rows {
        let g = galley(name.into(), egui::TextStyle::Body);
        longest = longest.max(g.size().x);
        word = word.max(widest_piece(&g, &['-']));
        if !k.is_empty() {
            let g = galley(
                egui::RichText::new(k).monospace().into(),
                egui::TextStyle::Monospace,
            );
            keys = keys.max(g.size().x);
            key_piece = key_piece.max(widest_piece(&g, &['+']));
        }
    }
    let keys = keys.ceil();
    let pad = 2.0 * ui.spacing().button_padding.x;
    let button = |t: &str| width(t.into(), egui::TextStyle::Button) + pad;
    let (change, reset) = (button(change), button(reset));
    let room = |gap: f32| ui.available_width() - 2.0 * gap;
    let side_by_side = (change + ui.spacing().item_spacing.x + reset).ceil();
    let em = egui::TextStyle::Body.resolve(ui.style()).size;
    let word = word.ceil();
    let want = (8.0 * em).max(longest / 2.0).max(word);
    let stacked = room(SHORTCUT_COL_GAP) - keys - side_by_side < want;
    let (actions, gap) = if stacked {
        (change.max(reset).ceil(), SHORTCUT_COL_GAP / 2.0)
    } else {
        (side_by_side, SHORTCUT_COL_GAP)
    };
    let room = room(gap);
    // The keys give way to the name's widest word, down to their own
    // widest piece between "+"s.
    let keys = keys.min((room - actions - word).max(key_piece.ceil()));
    let name = (room - keys - actions).floor().max(64.0);
    let actions = actions.max(room - keys - name);
    ShortcutColumns {
        name,
        keys,
        actions,
        stacked,
        gap,
        change,
        reset,
    }
}

/// A shortcut row's Change button and, for a customised shortcut, its
/// Reset button, in the actions column; returns which was clicked. The
/// Reset slot is always kept, so customising a shortcut does not move
/// the columns (#363). Change ends at the content edge with Reset to its
/// left, or under it at the column's width in a narrow page (#450). Tab
/// follows the order on screen. `change` and `reset` are each a button's
/// text and accessible name.
fn shortcut_buttons(
    ui: &mut egui::Ui,
    cols: &ShortcutColumns,
    change: (&str, String),
    reset: Option<(&str, String)>,
) -> (bool, bool) {
    const H: f32 = 24.0;
    let sp = ui.spacing().item_spacing;
    let tall = cols.stacked && reset.is_some();
    let h = if tall { 2.0 * H + sp.y } else { H };
    let (cell, _) = ui.allocate_exact_size(egui::vec2(cols.actions, h), egui::Sense::hover());
    let row = |y: f32, x0: f32, x1: f32| {
        egui::Rect::from_min_max(egui::pos2(x0, y), egui::pos2(x1, y + H))
    };
    let (change_at, reset_at) = if cols.stacked {
        let x = (cell.min.x, cell.max.x);
        (
            row(cell.min.y, x.0, x.1),
            row(cell.min.y + H + sp.y, x.0, x.1),
        )
    } else {
        let c = cell.max.x - cols.change;
        let r = c - sp.x;
        (
            row(cell.min.y, c, cell.max.x),
            row(cell.min.y, r - cols.reset, r),
        )
    };
    let button = |ui: &mut egui::Ui, at: egui::Rect, (text, name): (&str, String)| {
        let r = ui.put(at, egui::Button::new(text)).accessible_name(name);
        reveal(&r);
        r.clicked()
    };
    match reset {
        // Side by side, Reset comes first on screen and in Tab order.
        Some(reset) if !cols.stacked => {
            let reset = button(ui, reset_at, reset);
            (button(ui, change_at, change), reset)
        }
        Some(reset) => {
            let change = button(ui, change_at, change);
            (change, button(ui, reset_at, reset))
        }
        None => (button(ui, change_at, change), false),
    }
}

/// Text in a grid cell exactly `w` wide, wrapped at `w`. Drawn without a
/// child `Ui` per cell, which the shortcut table's rows would otherwise
/// pay for every frame.
fn fixed_label(ui: &mut egui::Ui, w: f32, text: impl Into<egui::WidgetText>) -> egui::Response {
    let galley =
        text.into()
            .into_galley(ui, Some(egui::TextWrapMode::Wrap), w, egui::TextStyle::Body);
    let (rect, r) = ui.allocate_exact_size(egui::vec2(w, galley.size().y), egui::Sense::hover());
    if ui.is_rect_visible(rect) {
        let color = ui.visuals().text_color();
        ui.painter().galley(rect.min, galley.clone(), color);
    }
    r.widget_info(|| {
        egui::WidgetInfo::labeled(egui::accesskit::Role::Label, ui.is_enabled(), galley.text())
    });
    r
}

/// The height of the status-bar language menu's list.
pub(super) const LANG_LIST_HEIGHT: f32 = 320.0;

/// Explanation text indented by `indent` (a check box's text, or 0 under a
/// combo box), wrapped at 440 px. Laid out top-down so that every wrapped
/// line counts toward the row's height and pushes the next row down
/// (#318); a horizontal row centred the text on one line's height instead.
pub(super) fn detail_text_at(ui: &mut egui::Ui, text: &str, color: egui::Color32, indent: f32) {
    // Top-down, so the row is as tall as the text: in a grid cell's
    // centred row the text kept the height of the first, narrow layout
    // pass when the column was not known yet (#390).
    ui.vertical(|ui| {
        egui::Frame::NONE
            .inner_margin(egui::Margin {
                left: indent.round() as i8,
                ..Default::default()
            })
            .show(ui, |ui| {
                // Never wider than the column it is in (#362).
                ui.set_max_width(ui.available_width().min(440.0));
                let label = egui::Label::new(egui::RichText::new(text).color(color));
                ui.add(label.wrap_mode(settings_wrap(ui)));
            });
    });
}

/// A check box in the settings grid's second column whose label wraps at
/// the column's width, 440 px at most like [`detail_text_at`], so a long
/// translation never widens Settings (#390). Only the check box wraps:
/// a combo box would wrap its selected text too.
/// The box stays on the label's first line (#438).
pub(super) fn setting_check(ui: &mut egui::Ui, checked: &mut bool, text: String) -> egui::Response {
    ui.vertical(|ui| {
        ui.set_max_width(ui.available_width().min(440.0));
        ui.style_mut().wrap_mode = Some(settings_wrap(ui));
        let r = crate::barwidgets::check_box(ui, checked, text);
        reveal(&r);
        r
    })
    .inner
}

/// Scrolls a settings control into view when Tab brings the focus to it
/// (#390): egui 0.37 scrolls only for a screen reader's request.
pub(super) fn reveal(r: &egui::Response) {
    if r.gained_focus() {
        r.scroll_to_me(None);
    }
}

/// A settings page (#390): it scrolls when it is longer than the window,
/// which keeps its size, and sideways only when a narrow main window
/// leaves less room than a row needs even wrapped (#445). The floating
/// scroll bar's thin handle stays visible while the page overflows, so
/// the rows below are not hidden without a cue; a page that fits shows
/// no bar. The text keeps clear of the handle, always, so nothing
/// reflows when it appears, and the last row keeps one row gap from the
/// bottom.
fn settings_page(ui: &mut egui::Ui, id: &str, add: impl FnOnce(&mut egui::Ui)) {
    ui.scope(|ui| {
        let scroll = &mut ui.spacing_mut().scroll;
        scroll.dormant_handle_opacity = scroll.active_handle_opacity;
        egui::ScrollArea::both()
            .id_salt(id)
            .content_margin(egui::Margin {
                right: SETTINGS_PAGE_MARGIN,
                bottom: 10,
                ..Default::default()
            })
            .show(ui, add);
    });
}

/// The margin between a settings page's content and its right edge,
/// where the scroll handle runs.
const SETTINGS_PAGE_MARGIN: i8 = 8;

/// Wrap, except in a new grid's sizing pass: egui 0.37 gives the last
/// column only the width of its widest cell so far there, and text
/// wrapped that narrow would make Settings tall for good (#390).
fn settings_wrap(ui: &egui::Ui) -> egui::TextWrapMode {
    if ui.is_sizing_pass() {
        egui::TextWrapMode::Truncate
    } else {
        egui::TextWrapMode::Wrap
    }
}

/// The explanation under a setting (#190), in a row of its own in the
/// settings grid's second column: muted, wrapped, indented to the check
/// box's text, and the control's accessible description.
fn setting_detail(ui: &mut egui::Ui, control: &egui::Response, text: &str) {
    let indent = ui.spacing().icon_width + ui.spacing().icon_spacing;
    setting_detail_at(ui, control, text, indent);
}

/// [`setting_detail`] with its own indent (0 under a combo box).
fn setting_detail_at(ui: &mut egui::Ui, control: &egui::Response, text: &str, indent: f32) {
    let muted = theme::palette(ui.ctx()).muted;
    setting_note_at(ui, control, text, muted, indent);
}

/// [`setting_detail_at`] in `color`.
fn setting_note_at(
    ui: &mut egui::Ui,
    control: &egui::Response,
    text: &str,
    color: egui::Color32,
    indent: f32,
) {
    ui.label("");
    detail_text_at(ui, text, color, indent);
    ui.end_row();
    let text = text.to_owned();
    ui.ctx()
        .accesskit_node_builder(control.id, |n| n.set_description(text));
}
