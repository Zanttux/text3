//! Log, structured and data views of a tab (part of #772).

use super::*;

impl Shell {
    pub(super) fn data_kind(ed: &Editor) -> Option<DataKind> {
        let ext = ed.file()?.path.extension()?.to_str()?.to_ascii_lowercase();
        match ext.as_str() {
            "csv" => Some(DataKind::Csv),
            "tsv" | "tab" => Some(DataKind::Tsv),
            "json" | "geojson" => Some(DataKind::Json),
            "xml" | "xsd" | "xsl" | "xslt" | "svg" | "plist" | "xaml" | "csproj" | "fsproj"
            | "vbproj" | "props" | "targets" | "resx" | "xhtml" | "rss" | "atom" | "gpx"
            | "kml" => Some(DataKind::Xml),
            "yaml" | "yml" => Some(DataKind::Yaml),
            _ => None,
        }
    }

    /// Draw the structured view if enabled for the active tab.
    /// The log viewer, when open, replaces the editor area.
    pub(super) fn log_area(&mut self, ui: &mut egui::Ui) -> bool {
        let tab = self.ws.active().id;
        let Some(log) = self.logs.get_mut(&tab) else {
            return false;
        };
        log.tick();
        let p = theme::palette(ui.ctx());
        let tr_ = |id: &str, args: &[(&str, FluentValue<'static>)]| tr(&self.l10n, id, args);
        let progress = log
            .progress()
            .map(|pc| tr_("log-indexing", &[("percent", i64::from(pc).into())]));
        let matches = log.matches().map(|(n, running)| {
            let t = tr_("log-matches", &[("count", (n as i64).into())]);
            if running { format!("{t} …") } else { t }
        });
        let (hint, regex_l, follow_l, bad_l) = (
            tr_("log-filter-hint", &[]),
            tr_("find-regex", &[]),
            tr_("log-follow", &[]),
            tr_("log-bad-pattern", &[]),
        );
        let mut changed = false;
        // Page keys (#216). With the rows focused all reading keys work;
        // from the filter field (or with nothing focused) only Page
        // Up/Down, since the field uses the edge keys for its caret.
        let focused = ui.memory(|m| m.focused());
        let rows_focused = focused == Some(log_rows_id());
        let nav = if rows_focused {
            crate::pagekeys::take_where(ui, |n| {
                use crate::pagekeys::Nav;
                matches!(n, Nav::Up | Nav::Down | Nav::PageUp | Nav::PageDown)
                    || n.document_edge().is_some()
            })
        } else if focused.is_none() || focused == Some(log_filter_id()) {
            use crate::pagekeys::Nav;
            crate::pagekeys::take(ui, &[Nav::PageUp, Nav::PageDown])
        } else {
            None
        };
        if let Some(n) = nav {
            use crate::pagekeys::Nav;
            // Reading back from the end stops following, as a jump does.
            if matches!(n, Nav::Up | Nav::PageUp) || n.document_edge() == Some(false) {
                log.follow = false;
            }
        }
        let field_w = crate::barwidgets::field_width(ui);
        crate::barwidgets::toolbar(ui, |ui| {
            ui.horizontal(|ui| {
                // The name, line count and encoding are in the tab and
                // the status bar (#187).
                let r = ui.add(
                    egui::TextEdit::singleline(&mut log.query)
                        .id(log_filter_id())
                        .hint_text(hint.as_str())
                        .desired_width(field_w),
                );
                crate::barwidgets::name_field(ui, &r, &hint);
                changed |= r.changed();
                // The same ".*" toggle as Find (#193).
                changed |= crate::barwidgets::toggle(ui, &mut log.regex, ".*", &regex_l).clicked();
                if log.bad_pattern {
                    ui.colored_label(p.error, bad_l);
                } else if let Some(m) = &matches {
                    ui.colored_label(p.muted, m);
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    crate::barwidgets::check_box(ui, &mut log.follow, follow_l);
                    if let Some(pr) = &progress {
                        ui.colored_label(p.muted, pr);
                    }
                });
            });
        });
        if changed {
            log.set_query();
        }
        if let Some(e) = log.error.take() {
            self.status = Some((e, true));
        }
        let font = egui::FontId::monospace(self.settings.font_size);
        let (row_h, char_w) = ui.fonts_mut(|f| (f.row_height(&font), f.glyph_width(&font, '0')));
        let zoomed = log.take_zoom(row_h, char_w);
        let rows = log.rows();
        let digits = log.line_count().max(1).to_string().len();
        let follow = log.follow;
        // Rows are exactly `row_h` apart, so offsets are simple products.
        ui.spacing_mut().item_spacing.y = 0.0;
        // The row area as one keyboard stop (Tab, F6), with a focus ring.
        let rows_rect = ui.available_rect_before_wrap();
        let rows_focus = ui.interact(
            rows_rect,
            log_rows_id(),
            egui::Sense::focusable_noninteractive(),
        );
        let rows_label = tr_("a11y-log-lines", &[]);
        ui.ctx().accesskit_node_builder(log_rows_id(), |n| {
            n.set_role(egui::accesskit::Role::Log);
            n.set_label(rows_label);
        });
        crate::theme::own_focus_ring(ui, rows_focus.id, rows_rect);
        let mut area = egui::ScrollArea::both().auto_shrink(false);
        if let Some(line) = log.jump.take() {
            log.follow = false;
            area = area.vertical_scroll_offset(log.row_of_line(line) as f32 * row_h);
        } else if follow {
            // Like `tail -f`: stay at the end; turn Follow off to scroll.
            let end = rows as f32 * row_h - ui.available_height() + row_h;
            area = area.vertical_scroll_offset(end.max(0.0));
        } else if let Some(to) = zoomed {
            area = area.scroll_offset(to);
        }
        let out = area.show_rows(ui, row_h, rows, |ui, range| {
            if let Some(n) = nav {
                crate::pagekeys::scroll(ui, n, row_h);
            }
            // Every row exactly `row_h` tall (egui's minimum is larger).
            ui.spacing_mut().interact_size.y = row_h;
            for (line, text, cut) in log.row_lines(range) {
                ui.horizontal(|ui| {
                    ui.add_space(6.0);
                    ui.label(
                        egui::RichText::new(format!("{:>digits$}", line + 1))
                            .font(font.clone())
                            .color(p.muted),
                    );
                    ui.add_space(10.0);
                    let color = match text3_io::logfile::level(&text) {
                        Some(text3_io::logfile::Level::Error) => p.error,
                        Some(text3_io::logfile::Level::Warn) => p.warning,
                        Some(text3_io::logfile::Level::Debug) => p.muted,
                        _ => p.text,
                    };
                    let shown = if cut { format!("{text}…") } else { text };
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(shown).font(font.clone()).color(color),
                        )
                        .wrap_mode(egui::TextWrapMode::Extend)
                        .selectable(true),
                    );
                });
            }
        });
        let surface = crate::surface::Surface::new(ui, out.inner_rect);
        log.note_drawn(surface, out.state.clamped_offset(), row_h, char_w);
        true
    }

    /// A log's encoding as the status bar shows it.
    pub(super) fn log_encoding_label(&self, log: &crate::logview::LogView) -> String {
        if log.encoding == text3_io::logfile::UTF_8 {
            "UTF-8".to_owned()
        } else if log.encoding == text3_io::logfile::UTF_16LE {
            "UTF-16 LE".to_owned()
        } else if log.encoding == text3_io::logfile::UTF_16BE {
            "UTF-16 BE".to_owned()
        } else {
            let id = format!("enc-{}", log.encoding.name().to_ascii_lowercase());
            format!("{} ({})", self.t(&id, &[]), log.encoding.name())
        }
    }

    /// The tree or grid view of a data tab.
    pub(super) fn structured_area(&mut self, ui: &mut egui::Ui, id: TabId) {
        let Some(i) = self.ws.position(id) else {
            return;
        };
        let ed = &self.ws.tabs()[i].editor;
        let Some(kind) = Self::data_kind(ed) else {
            return;
        };
        let rev = ed.document().revision();
        let override_delim = self.csv_delimiter.get(&id).copied();
        let fresh = self
            .structured_cache
            .get(&id)
            .is_some_and(|(r, d, _)| *r == rev && *d == override_delim);
        if !fresh {
            let ed = &self.ws.tabs()[i].editor;
            let text = ed.document().text();
            let read_only = ed.file().is_some_and(|f| {
                std::fs::metadata(&f.path).is_ok_and(|m| m.permissions().readonly())
            });
            let data = match kind {
                DataKind::Json => Structured::Json(text3_tools::json::doc(&text), read_only),
                DataKind::Xml => Structured::Xml(text3_tools::xml::doc(&text), read_only),
                DataKind::Yaml => Structured::Yaml(text3_tools::yaml::doc(&text), read_only),
                DataKind::Csv | DataKind::Tsv => {
                    let hint = override_delim.or((kind == DataKind::Tsv).then_some('\t'));
                    let d = text3_tools::csv::detect_delimiter(&text, hint);
                    Structured::Csv(text3_tools::csv::parse(&text, d), read_only)
                }
            };
            self.structured_cache
                .insert(id, (rev, override_delim, data));
        }
        let p = theme::palette(ui.ctx());
        let size = self.settings.font_size;
        let l10n = &self.l10n;
        let Some((_, _, data)) = self.structured_cache.get(&id) else {
            return;
        };
        let mut pick = None;
        let mut grid_actions = Vec::new();
        let mut tree_actions = Vec::new();
        let mut xml_actions = Vec::new();
        let mut yaml_actions = Vec::new();
        let ax_tr = |id: &str, args: &[(&str, FluentValue<'_>)]| tr(l10n, id, args);
        match data {
            Structured::Csv(table, read_only) => {
                crate::barwidgets::toolbar(ui, |ui| {
                    ui.horizontal(|ui| {
                        let label = tr(l10n, "csv-delimiter", &[]);
                        ui.label(&label);
                        let names = [
                            (',', "csv-delimiter-comma"),
                            (';', "csv-delimiter-semicolon"),
                            ('\t', "csv-delimiter-tab"),
                            ('|', "csv-delimiter-pipe"),
                        ];
                        let current = names
                            .iter()
                            .find(|(c, _)| *c == table.delimiter)
                            .map_or_else(
                                || table.delimiter.to_string(),
                                |(_, id)| tr(l10n, id, &[]),
                            );
                        let r = egui::ComboBox::from_id_salt(("csv-delimiter", id))
                            .selected_text(&current)
                            .show_ui(ui, |ui| {
                                for (c, name) in names {
                                    if ui
                                        .radio(table.delimiter == c, tr(l10n, name, &[]))
                                        .clicked()
                                    {
                                        pick = Some(c);
                                        ui.close();
                                    }
                                }
                            })
                            .response;
                        ui.ctx().accesskit_node_builder(r.id, |n| {
                            n.set_label(label);
                            n.set_value(current);
                        });
                        // The first row is shown as the header.
                        let rows = table.rows.len().saturating_sub(1) as i64;
                        ui.colored_label(p.muted, tr(l10n, "csv-rows", &[("count", rows.into())]));
                        if let Some(line) = table.unterminated_quote {
                            let msg =
                                tr(l10n, "csv-unterminated", &[("line", (line as i64).into())]);
                            ui.colored_label(p.error, msg);
                        }
                        if table.truncated {
                            ui.colored_label(p.muted, tr(l10n, "csv-truncated", &[]));
                        }
                        if *read_only {
                            ui.colored_label(p.muted, tr(l10n, "csv-read-only", &[]));
                        }
                    });
                });
                let labels = crate::structured::GridLabels {
                    edit_cell: tr(l10n, "csv-edit-cell", &[]),
                    insert_row_below: tr(l10n, "csv-insert-row-below", &[]),
                    delete_row: tr(l10n, "csv-delete-row", &[]),
                };
                let editable = !*read_only && table.unterminated_quote.is_none();
                let state = self.csv_grids.entry(id).or_default();
                grid_actions = crate::structured::csv(
                    ui,
                    grid_id(id),
                    table,
                    p,
                    size,
                    true,
                    editable,
                    state,
                    &labels,
                    &ax_tr,
                );
            }
            Structured::Json(Ok(doc), read_only) => {
                let more = |n: usize| tr(l10n, "json-more", &[("count", (n as i64).into())]);
                if *read_only {
                    egui::Frame::NONE
                        .fill(p.surface)
                        .inner_margin(egui::Margin::symmetric(8, 6))
                        .show(ui, |ui| {
                            ui.colored_label(p.muted, tr(l10n, "json-read-only", &[]));
                        });
                }
                let labels = crate::structured::TreeLabels {
                    edit_value: tr(l10n, "json-edit-value", &[]),
                    rename_key: tr(l10n, "json-rename-key", &[]),
                    add_after: tr(l10n, "json-add-after", &[]),
                    add_inside: tr(l10n, "json-add-inside", &[]),
                    delete: tr(l10n, "json-delete-node", &[]),
                    invalid_value: tr(l10n, "json-invalid-value", &[]),
                    duplicate_key: tr(l10n, "json-duplicate-key", &[]),
                };
                let state = self.trees.entry(id).or_default();
                tree_actions = crate::structured::json(
                    ui,
                    tree_id(id),
                    doc,
                    p,
                    !*read_only,
                    state,
                    &labels,
                    &more,
                    &ax_tr,
                );
            }
            Structured::Xml(Ok(doc), read_only) => {
                let more = |n: usize| tr(l10n, "json-more", &[("count", (n as i64).into())]);
                if *read_only {
                    egui::Frame::NONE
                        .fill(p.surface)
                        .inner_margin(egui::Margin::symmetric(8, 6))
                        .show(ui, |ui| {
                            ui.colored_label(p.muted, tr(l10n, "json-read-only", &[]));
                        });
                }
                let labels = crate::structured::XmlLabels {
                    edit_value: tr(l10n, "xml-edit-value", &[]),
                    edit_text: tr(l10n, "xml-edit-text", &[]),
                    rename: tr(l10n, "xml-rename", &[]),
                    add_attribute: tr(l10n, "xml-add-attribute", &[]),
                    add_child: tr(l10n, "xml-add-child", &[]),
                    add_after: tr(l10n, "xml-add-after", &[]),
                    delete: tr(l10n, "xml-delete", &[]),
                    invalid_name: tr(l10n, "xml-invalid-name", &[]),
                    duplicate_attribute: tr(l10n, "xml-duplicate-attribute", &[]),
                    not_well_formed: tr(l10n, "xml-not-well-formed", &[]),
                };
                let state = self.trees.entry(id).or_default();
                xml_actions = crate::structured::xml(
                    ui,
                    tree_id(id),
                    doc,
                    p,
                    !*read_only,
                    state,
                    &labels,
                    &more,
                    &ax_tr,
                );
            }
            Structured::Yaml(Ok(doc), read_only) => {
                let more = |n: usize| tr(l10n, "json-more", &[("count", (n as i64).into())]);
                if *read_only {
                    egui::Frame::NONE
                        .fill(p.surface)
                        .inner_margin(egui::Margin::symmetric(8, 6))
                        .show(ui, |ui| {
                            ui.colored_label(p.muted, tr(l10n, "json-read-only", &[]));
                        });
                }
                let labels = crate::structured::YamlLabels {
                    edit_value: tr(l10n, "json-edit-value", &[]),
                    rename_key: tr(l10n, "json-rename-key", &[]),
                    add_after: tr(l10n, "json-add-after", &[]),
                    add_inside: tr(l10n, "json-add-inside", &[]),
                    delete: tr(l10n, "json-delete-node", &[]),
                    duplicate_key: tr(l10n, "json-duplicate-key", &[]),
                    key_too_long: tr(l10n, "yaml-key-too-long", &[]),
                    not_preserved: tr(l10n, "yaml-not-preserved", &[]),
                    locks: yaml_lock_labels(l10n),
                };
                let state = self.trees.entry(id).or_default();
                yaml_actions = crate::structured::yaml(
                    ui,
                    tree_id(id),
                    doc,
                    p,
                    !*read_only,
                    state,
                    &labels,
                    &more,
                    &ax_tr,
                );
            }
            Structured::Json(Err(e), _) => {
                let msg = tr(
                    l10n,
                    "tools-json-error",
                    &[
                        ("line", (e.line as i64).into()),
                        ("column", (e.column as i64).into()),
                        ("reason", tr(l10n, &json_reason_id(e.message), &[]).into()),
                    ],
                );
                ui.colored_label(p.error, msg);
            }
            Structured::Yaml(Err(e), _) | Structured::Xml(Err(e), _) => {
                let format = match data {
                    Structured::Xml(..) => "format-xml",
                    _ => "format-yaml",
                };
                let msg = tr(
                    l10n,
                    "tools-tree-error",
                    &[
                        ("format", tr(l10n, format, &[]).into()),
                        ("line", (e.line as i64).into()),
                        ("column", (e.column as i64).into()),
                        ("reason", e.message.clone().into()),
                    ],
                );
                egui::Frame::NONE
                    .inner_margin(egui::Margin::same(12))
                    .show(ui, |ui| ui.colored_label(p.error, msg));
            }
        }
        if let Some(c) = pick {
            self.csv_delimiter.insert(id, c);
        }
        for a in grid_actions {
            self.apply_grid_action(id, a);
        }
        for a in tree_actions {
            self.apply_tree_action(id, a);
        }
        for a in xml_actions {
            self.apply_xml_action(id, a);
        }
        for a in yaml_actions {
            self.apply_yaml_action(id, a);
        }
    }

    /// Apply a YAML tree change to the tab's text as one undoable edit,
    /// computed from the tree shown (the cache is for this revision).
    pub(super) fn apply_yaml_action(&mut self, id: TabId, action: crate::structured::TreeAction) {
        use crate::structured::{Field, TreeAction};
        use text3_tools::yaml::Kind;
        let Some((rev, _, Structured::Yaml(Ok(doc), false))) = self.structured_cache.get(&id)
        else {
            return;
        };
        let Some(i) = self.ws.position(id) else {
            return;
        };
        if self.ws.tabs()[i].editor.document().revision() != *rev {
            return;
        }
        // The edits, the node to select afterwards and a field to open on it.
        let (edits, select, open) = match &action {
            TreeAction::SetValue { path, text } => (
                doc.find(path)
                    .and_then(|n| doc.set_value(n, text).ok().flatten()),
                Some(path.clone()),
                None,
            ),
            TreeAction::RenameKey { path, name } => (
                doc.find(path)
                    .and_then(|n| doc.rename_key(n, name).ok().flatten()),
                Some(path.clone()),
                None,
            ),
            TreeAction::Delete(path) => {
                let n = doc.find(path);
                // Select the next sibling, else the previous one, else the parent.
                let siblings = n
                    .and_then(|n| doc.items[n].parent)
                    .map_or(0, |p| doc.items[p].children.len());
                let mut sel = path.clone();
                match sel.last_mut() {
                    Some(k) if *k + 1 < siblings => {}
                    Some(k) if *k > 0 => *k -= 1,
                    _ => {
                        sel.pop();
                    }
                }
                (n.and_then(|n| doc.delete(n).ok()), Some(sel), None)
            }
            TreeAction::AddAfter(path) => {
                let n = doc.find(path);
                let parent = n.and_then(|n| doc.items[n].parent);
                let map = parent.is_some_and(|p| doc.items[p].kind == Kind::Mapping);
                let key = parent.filter(|_| map).map(|p| doc.unique_key(p, "key"));
                let mut sel = path.clone();
                if let Some(k) = sel.last_mut() {
                    *k += 1;
                }
                let field = if map { Field::Key } else { Field::Value };
                (
                    n.and_then(|n| doc.add_after(n, key.as_deref()).ok()),
                    Some(sel.clone()),
                    Some((sel, field)),
                )
            }
            TreeAction::AddInside(path) => {
                let n = doc.find(path);
                let map = n.is_some_and(|n| doc.items[n].kind == Kind::Mapping);
                let key = n.filter(|_| map).map(|n| doc.unique_key(n, "key"));
                let mut sel = path.clone();
                sel.push(n.map_or(0, |n| doc.items[n].children.len()));
                let field = if map { Field::Key } else { Field::Value };
                (
                    n.and_then(|n| doc.add_child(n, key.as_deref()).ok()),
                    Some(sel.clone()),
                    Some((sel, field)),
                )
            }
            TreeAction::AddAttribute(_) => return,
        };
        let Some(edits) = edits.filter(|e| !e.is_empty()) else {
            return;
        };
        let Some(tab) = self.ws.tab_mut(i) else {
            return;
        };
        if let [e] = edits.as_slice() {
            tab.editor.replace_range(e.range.clone(), &e.text);
        } else {
            let mut tx = text3_core::Transaction::new();
            for e in edits.iter().rev() {
                tx.push(text3_core::Change::replace(e.range.clone(), e.text.clone()));
            }
            tab.editor.apply_replacement(&tx);
        }
        let state = self.trees.entry(id).or_default();
        state.selected = select;
        state.selected_field = open.as_ref().map(|(_, f)| *f);
        state.pending = open;
    }

    /// Apply an XML tree change to the tab's text as one undoable edit
    /// (renaming an element changes both its tags in that one step).
    pub(super) fn apply_xml_action(&mut self, id: TabId, action: crate::structured::TreeAction) {
        use crate::structured::{Field, TreeAction};
        use text3_tools::xml::Kind;
        let Some((rev, _, Structured::Xml(Ok(doc), false))) = self.structured_cache.get(&id) else {
            return;
        };
        let Some(i) = self.ws.position(id) else {
            return;
        };
        if self.ws.tabs()[i].editor.document().revision() != *rev {
            return;
        }
        // The edits, the node to select afterwards, and for a new node the
        // kind to find at the inserted text (its name field opens).
        let (edits, select, added) = match &action {
            TreeAction::SetValue { path, text } => (
                doc.find(path)
                    .and_then(|n| doc.set_value(n, text).ok().flatten()),
                Some(path.clone()),
                None,
            ),
            TreeAction::RenameKey { path, name } => (
                doc.find(path)
                    .and_then(|n| doc.rename(n, name).ok().flatten()),
                Some(path.clone()),
                None,
            ),
            TreeAction::Delete(path) => {
                let n = doc.find(path);
                // Select the next sibling, else the previous one, else the parent.
                let siblings = n
                    .and_then(|n| doc.items[n].parent)
                    .map_or(0, |p| doc.items[p].children.len());
                let mut sel = path.clone();
                match sel.last_mut() {
                    Some(k) if *k + 1 < siblings => {}
                    Some(k) if *k > 0 => *k -= 1,
                    _ => {
                        sel.pop();
                    }
                }
                (n.and_then(|n| doc.delete(n).ok()), Some(sel), None)
            }
            TreeAction::AddAttribute(path) => {
                // On an attribute: add to its element.
                let e = doc.find(path).map(|n| match doc.items[n].kind {
                    Kind::Attribute => doc.items[n].parent.unwrap_or(n),
                    _ => n,
                });
                let edits = e.and_then(|e| {
                    let name = doc.unique_attribute(e, "attribute");
                    doc.add_attribute(e, &name, "").ok()
                });
                (edits, None, Some(Kind::Attribute))
            }
            TreeAction::AddAfter(path) => (
                doc.find(path)
                    .and_then(|n| doc.add_after(n, "element").ok()),
                None,
                Some(Kind::Element),
            ),
            TreeAction::AddInside(path) => (
                doc.find(path)
                    .and_then(|n| doc.add_child(n, "element").ok()),
                None,
                Some(Kind::Element),
            ),
        };
        let Some(edits) = edits.filter(|e| !e.is_empty()) else {
            return;
        };
        // Where the new node starts: the inserted attribute's leading space,
        // or the new element's `<`.
        let at = edits.first().map(|e| {
            let skip = match added {
                Some(Kind::Element) => e.text.find('<').unwrap_or(0),
                _ => 0,
            };
            e.range.start + e.text[..skip].chars().count()
        });
        let Some(tab) = self.ws.tab_mut(i) else {
            return;
        };
        if let [e] = edits.as_slice() {
            tab.editor.replace_range(e.range.clone(), &e.text);
        } else {
            let mut tx = text3_core::Transaction::new();
            for e in edits.iter().rev() {
                tx.push(text3_core::Change::replace(e.range.clone(), e.text.clone()));
            }
            tab.editor.apply_replacement(&tx);
        }
        let mut select = select;
        let mut open = None;
        if let (Some(kind), Some(at)) = (added, at) {
            let text = tab.editor.document().text();
            if let Ok(new) = text3_tools::xml::doc(&text)
                && let Some(n) = (0..new.items.len())
                    .find(|&n| new.items[n].kind == kind && new.items[n].spans.whole.start == at)
            {
                let path = new.path_of(n);
                select = Some(path.clone());
                open = Some((path, Field::Key));
            }
        }
        let state = self.trees.entry(id).or_default();
        state.selected = select;
        state.selected_field = open.as_ref().map(|(_, f)| *f);
        state.pending = open;
    }

    /// Apply a JSON tree change to the tab's text as one undoable edit,
    /// computed from the tree shown (the cache is for this revision).
    pub(super) fn apply_tree_action(&mut self, id: TabId, action: crate::structured::TreeAction) {
        use crate::structured::{Field, TreeAction};
        use text3_tools::json::Kind;
        let Some((rev, _, Structured::Json(Ok(doc), false))) = self.structured_cache.get(&id)
        else {
            return;
        };
        let Some(i) = self.ws.position(id) else {
            return;
        };
        if self.ws.tabs()[i].editor.document().revision() != *rev {
            return;
        }
        // The edit, the node to select afterwards and a field to open on it.
        let (edit, select, open) = match &action {
            TreeAction::SetValue { path, text } => (
                doc.find(path)
                    .and_then(|n| doc.set_value(n, text).ok().flatten()),
                Some(path.clone()),
                None,
            ),
            TreeAction::RenameKey { path, name } => (
                doc.find(path)
                    .and_then(|n| doc.rename_key(n, name).ok().flatten()),
                Some(path.clone()),
                None,
            ),
            TreeAction::Delete(path) => {
                let n = doc.find(path);
                // Select the next sibling, else the previous one, else the parent.
                let siblings = n
                    .and_then(|n| doc.items[n].parent)
                    .map_or(0, |p| doc.items[p].children.len());
                let mut sel = path.clone();
                match sel.last_mut() {
                    Some(k) if *k + 1 < siblings => {}
                    Some(k) if *k > 0 => *k -= 1,
                    _ => {
                        sel.pop();
                    }
                }
                (n.and_then(|n| doc.delete(n)), Some(sel), None)
            }
            TreeAction::AddAfter(path) => {
                let n = doc.find(path);
                let parent = n.and_then(|n| doc.items[n].parent);
                let object = parent.is_some_and(|p| doc.items[p].kind == Kind::Object);
                let key = parent.filter(|_| object).map(|p| doc.unique_key(p, "key"));
                let mut sel = path.clone();
                if let Some(k) = sel.last_mut() {
                    *k += 1;
                }
                let field = if object { Field::Key } else { Field::Value };
                (
                    n.and_then(|n| doc.add_after(n, key.as_deref(), "null").ok()),
                    Some(sel.clone()),
                    Some((sel, field)),
                )
            }
            TreeAction::AddInside(path) => {
                let n = doc.find(path);
                let object = n.is_some_and(|n| doc.items[n].kind == Kind::Object);
                let key = n.filter(|_| object).map(|n| doc.unique_key(n, "key"));
                let mut sel = path.clone();
                sel.push(n.map_or(0, |n| doc.items[n].children.len()));
                let field = if object { Field::Key } else { Field::Value };
                (
                    n.and_then(|n| doc.add_child(n, key.as_deref(), "null").ok()),
                    Some(sel.clone()),
                    Some((sel, field)),
                )
            }
            TreeAction::AddAttribute(_) => return,
        };
        let Some(edit) = edit else {
            return;
        };
        if let Some(tab) = self.ws.tab_mut(i) {
            tab.editor.replace_range(edit.range, &edit.text);
        }
        let state = self.trees.entry(id).or_default();
        state.selected = select;
        state.selected_field = open.as_ref().map(|(_, f)| *f);
        state.pending = open;
    }

    /// Apply a grid change to the tab's text as one undoable edit, computed
    /// from the table the grid showed (the cache is for this revision).
    pub(super) fn apply_grid_action(&mut self, id: TabId, action: crate::structured::GridAction) {
        use crate::structured::GridAction;
        let Some((rev, _, Structured::Csv(table, false))) = self.structured_cache.get(&id) else {
            return;
        };
        let Some(i) = self.ws.position(id) else {
            return;
        };
        if self.ws.tabs()[i].editor.document().revision() != *rev {
            return;
        }
        let edit = match &action {
            GridAction::SetCell { row, col, value } => table.edit_cell(*row, *col, value),
            GridAction::InsertRowAfter(r) => table.insert_row_after(*r),
            GridAction::DeleteRow(r) => table.delete_row(*r),
        };
        let Some(edit) = edit else {
            return;
        };
        if let Some(tab) = self.ws.tab_mut(i) {
            tab.editor.replace_range(edit.range, &edit.text);
        }
        if let (GridAction::InsertRowAfter(r), Some(g)) = (&action, self.csv_grids.get_mut(&id)) {
            g.selected = Some((r + 1, g.selected.map_or(0, |(_, c)| c)));
        }
    }
}
