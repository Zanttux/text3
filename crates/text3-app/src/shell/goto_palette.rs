//! Go to anything palette (part of #772).

use super::*;

impl Shell {
    /// Go to Line and Go to Heading, shown in the palette popup.
    pub(super) fn goto_palette(&mut self, ctx: &egui::Context) {
        use crate::palette::Mode;
        let target = match self.palette.mode {
            Mode::GoToLine => {
                let lines = match self.active_log() {
                    Some(log) => log.line_count() as i64,
                    None => self.editor().document().rope().len_lines() as i64,
                };
                let hint = self.t("goto-line-hint", &[]);
                let note = self.t("goto-line-note", &[("count", lines.into())]);
                match self.palette.show_input(ctx, &hint, &note) {
                    Some(text) => match text3_app::editor::parse_line_target(&text) {
                        Some(t) => Some(t),
                        None => {
                            self.status = Some((self.t("goto-line-invalid", &[]), true));
                            None
                        }
                    },
                    None => None,
                }
            }
            Mode::Headings => {
                let outline = self.outline(false);
                let entries: Vec<Entry<usize>> = outline
                    .into_iter()
                    .map(|(level, title, line)| Entry {
                        action: line.saturating_sub(1),
                        label: format!(
                            "{}{title}",
                            "    ".repeat(usize::from(level.saturating_sub(1)))
                        ),
                        shortcut: format!("{line}"),
                        enabled: true,
                    })
                    .collect();
                let hint = self.t(
                    if entries.is_empty() {
                        "goto-heading-none"
                    } else {
                        "goto-heading-hint"
                    },
                    &[],
                );
                self.palette
                    .show(ctx, &entries, &hint)
                    .map(|line| (line, 0))
            }
            Mode::Recent => {
                let paths = self.recent.existing();
                let entries: Vec<Entry<usize>> = paths
                    .iter()
                    .enumerate()
                    .map(|(i, p)| Entry {
                        action: i,
                        label: p
                            .file_name()
                            .map(|n| n.to_string_lossy().into_owned())
                            .unwrap_or_default(),
                        shortcut: p.parent().map(short_dir).unwrap_or_default(),
                        enabled: true,
                    })
                    .collect();
                let hint = self.t(
                    if entries.is_empty() {
                        "recent-none"
                    } else {
                        "recent-hint"
                    },
                    &[],
                );
                if let Some(i) = self.palette.show(ctx, &entries, &hint)
                    && let Some(p) = paths.get(i)
                {
                    let p = p.clone();
                    self.open(&p);
                }
                None
            }
            Mode::MacroTimes => {
                let hint = self.t("macro-times-hint", &[]);
                let note = self.t(
                    "macro-times-note",
                    &[("max", (MACRO_TIMES_MAX as i64).into())],
                );
                if let Some(text) = self.palette.show_input(ctx, &hint, &note) {
                    match text.trim().parse::<usize>() {
                        Ok(n) if (1..=MACRO_TIMES_MAX).contains(&n) => {
                            let cmds = self.macro_cmds.clone();
                            self.editor_mut().play_times(&cmds, n);
                            self.report_refusal();
                            let id = self.ws.active().id;
                            self.active_view(id).reveal();
                        }
                        _ => {
                            self.status = Some((
                                self.t(
                                    "macro-times-invalid",
                                    &[("max", (MACRO_TIMES_MAX as i64).into())],
                                ),
                                true,
                            ))
                        }
                    }
                }
                None
            }
            Mode::Bookmarks => {
                let tab = self.ws.active_mut();
                let lines = tab.marks.lines(tab.editor.document());
                let rope = self.editor().document().rope();
                let entries: Vec<Entry<usize>> = lines
                    .iter()
                    .map(|&l| {
                        let text: String = rope
                            .line(l)
                            .chars()
                            .take(60)
                            .collect::<String>()
                            .trim_end()
                            .to_owned();
                        Entry {
                            action: l,
                            label: format!(
                                "{}  {text}",
                                self.t("bookmark-line", &[("line", (l as i64 + 1).into())])
                            ),
                            shortcut: String::new(),
                            enabled: true,
                        }
                    })
                    .collect();
                let hint = self.t(
                    if entries.is_empty() {
                        "bookmark-none"
                    } else {
                        "bookmark-hint"
                    },
                    &[],
                );
                if let Some(l) = self.palette.show(ctx, &entries, &hint) {
                    self.palette.open = false;
                    self.go_to_bookmark(l);
                }
                None
            }
            Mode::InsertAtCursors => {
                let hint = self.t("insert-at-cursors-hint", &[]);
                let n = self.editor().selections().len();
                let input = self.palette.query().to_owned();
                let note = self.insert_at_cursors_note(&input, n);
                if let Some(text) = self.palette.show_input(ctx, &hint, &note) {
                    match text3_tools::sequence::expand(&text, n) {
                        Ok(values) => {
                            self.editor_mut().insert_at_cursors(&values);
                            let id = self.ws.active().id;
                            self.active_view(id).reveal();
                        }
                        Err(_) => {
                            let msg =
                                format!("{note} {}", self.t("insert-at-cursors-nothing", &[]));
                            self.status = Some((msg, true));
                        }
                    }
                }
                None
            }
            Mode::MacroSave => {
                let hint = self.t("macro-save-hint", &[]);
                let note = self.t("macro-save-note", &[]);
                if let Some(name) = self.palette.show_input(ctx, &hint, &note) {
                    self.save_macro(&name);
                }
                None
            }
            Mode::CompareWith => {
                // The other document tabs, in tab order; the folder tells
                // equal names apart.
                let active = self.ws.active().id;
                let others: Vec<(TabId, String, String)> = self
                    .ws
                    .tabs()
                    .iter()
                    .filter(|t| t.id != active && !t.viewer)
                    .map(|t| {
                        let dir = t
                            .editor
                            .file()
                            .and_then(|f| f.path.parent().map(|d| d.display().to_string()))
                            .unwrap_or_default();
                        (t.id, self.name_of(&t.editor), dir)
                    })
                    .collect();
                let entries: Vec<Entry<TabId>> = others
                    .iter()
                    .map(|(id, name, dir)| Entry {
                        action: *id,
                        label: name.clone(),
                        shortcut: dir.clone(),
                        enabled: true,
                    })
                    .collect();
                let hint = self.t(
                    "compare-pick-placeholder",
                    &[("name", self.display_name().into())],
                );
                if let Some(id) = self.palette.show(ctx, &entries, &hint) {
                    self.palette.open = false;
                    self.start_compare(Side::Tab(id));
                }
                None
            }
            Mode::MacroPlaySaved | Mode::MacroDeleteSaved => {
                let names: Vec<String> = self
                    .saved_macros
                    .sorted()
                    .into_iter()
                    .map(|m| m.name.clone())
                    .collect();
                let entries: Vec<Entry<usize>> = names
                    .iter()
                    .enumerate()
                    .map(|(i, name)| Entry {
                        action: i,
                        label: name.clone(),
                        shortcut: String::new(),
                        enabled: true,
                    })
                    .collect();
                let hint = self.t(
                    if entries.is_empty() {
                        "macro-saved-none"
                    } else {
                        "macro-saved-hint"
                    },
                    &[],
                );
                let delete = self.palette.mode == Mode::MacroDeleteSaved;
                if let Some(i) = self.palette.show(ctx, &entries, &hint)
                    && let Some(name) = names.get(i)
                {
                    if delete {
                        self.delete_saved_macro(name);
                    } else {
                        self.play_saved_macro(name);
                    }
                }
                None
            }
            #[cfg(feature = "extension-code")]
            Mode::ExtensionCommands => {
                self.extension_picker(ctx);
                None
            }
            Mode::Recipes => {
                self.recipe_picker(ctx);
                None
            }
            Mode::CopyExample => {
                self.example_picker(ctx);
                None
            }
            Mode::RecipeEdit => {
                self.recipe_edit_picker(ctx);
                None
            }
            Mode::RecipeStep => {
                self.recipe_step_picker(ctx);
                None
            }
            Mode::RecipeSave => {
                self.recipe_name_input(ctx);
                None
            }
            Mode::Anything => {
                self.goto_anything(ctx);
                None
            }
            Mode::Language => {
                self.language_palette(ctx);
                None
            }
            Mode::AddToToolbar => {
                self.toolbar_add_palette(ctx);
                None
            }
            Mode::Commands => None,
        };
        let log_id = self.ws.active().id;
        if let (Some((line, _)), Some(log)) = (target, self.logs.get_mut(&log_id))
            && self.palette.mode == Mode::GoToLine
        {
            log.jump = Some(line);
            self.focus_active();
        } else if let Some((line, col)) = target {
            if self.palette.mode == Mode::GoToLine {
                // The column as the status bar counts it (#624).
                self.go_to_line_column(line, col);
            } else {
                self.editor_mut().go_to(line, col);
            }
            let id = self.ws.active().id;
            self.active_view(id).reveal();
            self.focus_active();
        } else if !self.palette.open {
            self.leave_overlay();
        }
    }
}
