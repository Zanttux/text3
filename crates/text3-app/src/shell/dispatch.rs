//! Menu and toolbar actions: which are enabled, and what each does (part of #772).

use super::recipe_editor::Next;
use super::*;
use text3_app::editor::Refusal;
use text3_app::recipe_save;

impl Shell {
    /// What the menus show for `action` this frame (#188).
    pub(super) fn item_state(&self, action: MenuAction) -> menu::ItemState {
        let id = self.ws.active().id;
        let ed = self.editor();
        let markdown = Self::is_markdown(ed);
        // As the focused pane was last drawn, else the window's width.
        let width = self
            .md_pane_width
            .unwrap_or_else(|| self.ctx.content_rect().width());
        let md = self.tab_md_mode(id, Some(width));
        let (indent_tabs, indent_width) = self.indent_of(id);
        let checked = match action {
            MenuAction::WordWrap => self.settings.word_wrap,
            MenuAction::CheckSpelling => self.spell_enabled(id),
            MenuAction::Minimap => self.settings.minimap,
            MenuAction::InvisibleCharacters => self.settings.invisibles,
            MenuAction::IndentGuides => self.settings.indent_guides,
            MenuAction::ColumnGuide => self.settings.column_guide,
            MenuAction::VimMode => self.settings.vim_keys,
            MenuAction::Toolbar => self.settings.toolbar_visible,
            MenuAction::Outline => self.outline_open,
            MenuAction::FolderSidebar => self.settings.sidebar_open,
            MenuAction::StructuredView => {
                Self::data_kind(ed).is_some() && self.structured.contains(&id)
            }
            MenuAction::PinTab => self.ws.active().pinned,
            MenuAction::DistractionFree => self.focus_mode.is_some(),
            MenuAction::LogFollow => self.logs.get(&id).is_some_and(|l| l.follow),
            MenuAction::CompareIgnoreWhitespace => {
                self.compares.get(&id).is_some_and(|c| c.ignore_whitespace)
            }
            // Not Markdown: all three off (and disabled).
            MenuAction::MarkdownSource => markdown && md == MdMode::Source,
            MenuAction::MarkdownSplit => markdown && md == MdMode::Split,
            MenuAction::MarkdownPreview => markdown && md == MdMode::Preview,
            // Mixed endings: neither is checked.
            MenuAction::ToLf => matches!(ed.line_ending(), LineEnding::Lf | LineEnding::None),
            MenuAction::ToCrLf => ed.line_ending() == LineEnding::CrLf,
            MenuAction::IndentDefault => !self.indent_override.contains_key(&id),
            MenuAction::IndentSpaces => !indent_tabs,
            MenuAction::IndentTabs => indent_tabs,
            MenuAction::IndentWidth2 => indent_width == 2,
            MenuAction::IndentWidth4 => indent_width == 4,
            MenuAction::IndentWidth8 => indent_width == 8,
            _ => false,
        };
        let label_id = match action {
            MenuAction::RecordMacro if ed.is_recording() => "menu-stop-macro",
            MenuAction::RecordMacro => "menu-record-macro",
            MenuAction::ToLf => "menu-line-ending-lf",
            MenuAction::ToCrLf => "menu-line-ending-crlf",
            a => a.label_id(),
        };
        menu::ItemState {
            enabled: self.enabled(action),
            checked,
            label_id,
        }
    }

    pub(super) fn enabled(&self, action: MenuAction) -> bool {
        if self.quit_wait.is_some() && !quit_wait::allowed_while_quitting(action) {
            return false;
        }
        // Later and quitting, which the native menu brings only when its
        // items are enabled (#1245).
        if matches!(self.dialog, Some(Dialog::CutSave))
            && matches!(action, MenuAction::CloseTab | MenuAction::Quit)
        {
            return true;
        }
        let doc = self.editor().document();
        if self.ws.active().viewer && !self.viewer_allows(action) {
            return false;
        }
        self.dialog.is_none()
            && match action {
                MenuAction::Undo => doc.can_undo(),
                MenuAction::Redo => doc.can_redo(),
                MenuAction::Cut | MenuAction::Copy => self.editor().can_copy(),
                MenuAction::NextTab | MenuAction::PrevTab => self.ws.len() > 1,
                MenuAction::MoveTabLeft | MenuAction::MoveTabRight => {
                    let i = self.ws.active_index();
                    let to = if matches!(action, MenuAction::MoveTabLeft) {
                        i.checked_sub(1)
                    } else {
                        Some(i + 1).filter(|&t| t < self.ws.len())
                    };
                    // Pinned and unpinned tabs stay in their own groups.
                    to.is_some_and(|t| self.ws.tabs()[t].pinned == self.ws.tabs()[i].pinned)
                }
                MenuAction::MarkdownSource
                | MenuAction::MarkdownSplit
                | MenuAction::MarkdownPreview => Self::is_markdown(self.editor()),
                MenuAction::StructuredView => Self::data_kind(self.editor()).is_some(),
                MenuAction::ReopenWithEncoding => self.editor().file().is_some(),
                MenuAction::LocalHistory => {
                    self.editor().file().is_some() && self.history.is_some()
                }
                MenuAction::ClearHistory => self.history.is_some(),
                MenuAction::OpenLanguagesFolder | MenuAction::OpenExtensionsFolder => {
                    self.settings_dir.is_some()
                }
                MenuAction::InstallExtensionFolder | MenuAction::InstallExtensionFile => {
                    self.settings_dir.is_some() && self.install.is_none()
                }
                MenuAction::GoToHeading => Self::is_markdown(self.editor()),
                MenuAction::GoToMatchingBracket
                | MenuAction::SelectInsideBrackets
                | MenuAction::OpenLink => matches!(
                    self.pane_mode(self.ws.active().id, None),
                    PaneContent::Editor | PaneContent::EditorAndPreview
                ),
                // Not in the grid or tree (F2 edits a cell there) nor in a
                // preview on its own.
                MenuAction::ToggleBookmark
                | MenuAction::NextBookmark
                | MenuAction::PrevBookmark
                | MenuAction::GoToBookmark
                | MenuAction::ClearBookmarks => matches!(
                    self.pane_mode(self.ws.active().id, None),
                    PaneContent::Editor | PaneContent::EditorAndPreview
                ),
                // Markdown source only, not the preview on its own.
                MenuAction::MdBold
                | MenuAction::MdItalic
                | MenuAction::MdCode
                | MenuAction::MdLink
                | MenuAction::MdHeading
                | MenuAction::MdBullet
                | MenuAction::MdNumbered
                | MenuAction::MdTask
                | MenuAction::MdQuote => {
                    Self::is_markdown(self.editor())
                        && self.tab_md_mode(self.ws.active().id, None) != MdMode::Preview
                }
                // A file, in an editor pane, not known to have no
                // committed version (#466).
                MenuAction::NextChange | MenuAction::PrevChange => {
                    let id = self.ws.active().id;
                    self.tab_path(id).is_some()
                        && !self.logs.contains_key(&id)
                        && !self.changes.known_none(id)
                        && matches!(
                            self.pane_mode(id, None),
                            PaneContent::Editor | PaneContent::EditorAndPreview
                        )
                }
                // The same, and a change at the caret (#929).
                MenuAction::StageChange | MenuAction::DiscardChange => {
                    let id = self.ws.active().id;
                    self.tab_path(id).is_some()
                        && !self.logs.contains_key(&id)
                        && !self.changes.known_none(id)
                        && matches!(
                            self.pane_mode(id, None),
                            PaneContent::Editor | PaneContent::EditorAndPreview
                        )
                        && self.change_command_enabled(action == MenuAction::StageChange)
                }
                MenuAction::CompareCommitted => {
                    let id = self.ws.active().id;
                    self.tab_path(id).is_some()
                        && !self.logs.contains_key(&id)
                        && !self.changes.known_none(id)
                }
                MenuAction::CompareSaved
                | MenuAction::Revert
                | MenuAction::CopyPath
                | MenuAction::Reveal => self.tab_path(self.ws.active().id).is_some(),
                MenuAction::RenameFile => self.can_rename_active_file(),
                MenuAction::PlayMacro | MenuAction::PlayMacroTimes => {
                    !self.macro_cmds.is_empty() && !self.editor().is_recording()
                }
                MenuAction::SaveMacro | MenuAction::PlaySavedMacro => !self.editor().is_recording(),
                MenuAction::RunRecipe => {
                    !self.editor().document().is_read_only()
                        && self.recipe_job.is_none()
                        && !self.extension_running()
                }
                #[cfg(feature = "extension-code")]
                MenuAction::RunExtensionCommand => {
                    !self.editor().document().is_read_only()
                        && self.recipe_job.is_none()
                        && !self.extension_running()
                }
                MenuAction::NewRecipe
                | MenuAction::EditRecipe
                | MenuAction::CopyExampleRecipe
                | MenuAction::OpenRecipesFolder => self.settings_dir.is_some(),
                MenuAction::SaveRecipe => {
                    !self.editor().document().is_read_only() && self.settings_dir.is_some()
                }
                MenuAction::UnpinTab => self.ws.active().pinned,
                MenuAction::NextSpellingError | MenuAction::PrevSpellingError => {
                    self.spell_enabled(self.ws.active().id)
                }
                MenuAction::LogFollow => self.active_log().is_some(),
                MenuAction::Print => menu::prints() && !self.printing() && !self.ws.active().viewer,
                MenuAction::ExportPdf => {
                    menu::exports() && !self.printing() && !self.ws.active().viewer
                }
                MenuAction::CompareIgnoreWhitespace => {
                    self.compares.contains_key(&self.ws.active().id)
                }
                _ => true,
            }
    }

    /// A command of an extension is running (#1211): no run of another, or
    /// of a recipe, meanwhile.
    #[cfg(not(feature = "extension-code"))]
    pub(super) fn extension_running(&self) -> bool {
        false
    }

    /// The part of the input for this frame, in the order it was given
    /// (#1267, `input_order`).
    pub(super) fn order_input(&mut self, ctx: &egui::Context, raw: &mut egui::RawInput) {
        #[cfg(target_os = "macos")]
        if let Some(menu) = &self.native_menu {
            self.input_order.choose(menu.poll());
        }
        let field = self.palette.open
            || self.dialog.is_some()
            || self.vim_prompt.is_some()
            || self.text_field_focused(ctx);
        let vim = self.settings.vim_keys && !field;
        let keys = super::input_order::Keys {
            field,
            vim,
            vim_step: vim && !self.vim_inserting(),
            command_down: ctx.input(|i| i.modifiers.command || i.modifiers.ctrl),
            keymap: Some(&self.settings.keymap),
        };
        // Nothing is held back from an app that is about to end.
        let all = self.allow_close || self.terminating || text3_platform::terminate_requested();
        let keymap = &self.settings.keymap;
        let bound = |key, modifiers: egui::Modifiers| {
            MenuAction::ALL.iter().any(|a| {
                a.shortcut(keymap).is_some_and(|s| {
                    s.logical_key == key && modifiers.matches_logically(s.modifiers)
                })
            })
        };
        if self.input_order.split(raw, &bound, keys, all) {
            ctx.request_repaint();
        }
    }

    /// Whether a text field other than the editor has keyboard focus. The
    /// CSV grid's own focus (not its cell editor) counts as the editor, so
    /// undo and redo reach the document.
    pub(super) fn text_field_focused(&self, ctx: &egui::Context) -> bool {
        let active = self.ws.active().id;
        let editor = self.views.get(&active).and_then(|v| v.widget_id);
        ctx.memory(|m| m.focused())
            .is_some_and(|f| Some(f) != editor && f != grid_id(active) && f != tree_id(active))
    }

    /// Select All Occurrences or Add Cursors to Line Ends (#1192).
    fn every_cursor(&mut self, cmd: Command) {
        self.editor_mut().execute(cmd);
        if self.report_refusal() {
            return;
        }
        // The status bar says the number of selections; without it, a
        // message does.
        let count = self.editor().selections().len();
        if self.focus_mode.is_some() && count > 1 {
            let args = [("count", (count as i64).into())];
            self.status = Some((self.t("status-selections", &args), false));
        }
    }

    /// Say why the active document's last command made no cursors.
    pub(super) fn report_refusal(&mut self) -> bool {
        let Some(why) = self.editor_mut().take_refusal() else {
            return false;
        };
        let id = match why {
            Refusal::NoWord => "no-word-at-cursor",
            Refusal::TooMany => "too-many-cursors",
            Refusal::NoBracket => "bracket-no-match",
        };
        self.status = Some((self.t(id, &[]), false));
        true
    }

    pub(super) fn dispatch(&mut self, action: MenuAction, ctx: &egui::Context) {
        // Native menu accelerators can bypass egui's raw key events.
        for view in self.views.values_mut().chain(self.pane_views.values_mut()) {
            view.end_column_mode();
        }
        // A bracket search still running is for where the cursor was.
        self.bracket_jump = None;
        // The dialog about a save cut short takes both as Later (#1245).
        match action {
            MenuAction::CloseTab if matches!(self.dialog, Some(Dialog::CutSave)) => {
                self.cut_later();
                self.dialog = None;
                self.leave_overlay();
                return;
            }
            MenuAction::Quit => self.cut_quit(),
            _ => {}
        }
        if self.dialog.is_some() {
            return;
        }
        // A list of Settings › Toolbar's kind has the focus: its keys are its own,
        // also when a native menu's key equivalent brings them here (macOS
        // Option+Up would move a line in the document). Handed to the list.
        if crate::itemlist::focused(ctx)
            && let Some(s) = action
                .shortcut(&self.settings.keymap)
                .filter(|s| crate::itemlist::is_list_key(s.logical_key))
        {
            ctx.input_mut(|i| {
                i.events.push(egui::Event::Key {
                    key: s.logical_key,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: s.modifiers,
                })
            });
            return;
        }
        if self.quit_wait.is_some() && !quit_wait::allowed_while_quitting(action) {
            return;
        }
        // Copy with text marked in a floating window (a label in About): that
        // text. Dragging over it leaves the focus in the document.
        if action == MenuAction::Copy
            && !self.open_floating().is_empty()
            && ctx
                .plugin::<egui::text_selection::LabelSelectionState>()
                .lock()
                .has_selection()
        {
            crate::view::mark_line_copy(ctx, None);
            ctx.input_mut(|i| i.events.push(egui::Event::Copy));
            return;
        }
        // A floating window was clicked last and nothing has the focus: an
        // editing command's key is not the document's (#1127).
        if self.floating_now.or(self.floating_last).is_some()
            && ctx.memory(|m| m.focused().is_none())
            && action.edits_text()
        {
            return;
        }
        // Save with the keyboard in the recipe editor: its recipe (#1030).
        if action == MenuAction::Save
            && self.floating_now.or(self.floating_last) == Some(Floating::RecipeEditor)
        {
            self.save_edited_recipe(Next::Stay, false, ctx);
            return;
        }
        if self.ws.active().viewer {
            if !self.viewer_allows(action) {
                return;
            }
            // Find in a log tab is its filter field.
            if action == MenuAction::Find {
                ctx.memory_mut(|m| m.request_focus(log_filter_id()));
                return;
            }
        }
        // Menu shortcuts reach us even when a field like the find bar has
        // focus: hand clipboard and undo there instead of to the document.
        if self.text_field_focused(ctx) {
            use egui::{Event, Key, Modifiers};
            if matches!(action, MenuAction::Copy | MenuAction::Cut) {
                crate::view::mark_line_copy(ctx, None);
            }
            let key = |key, modifiers| Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers,
            };
            let event = match action {
                MenuAction::Copy => Some(Event::Copy),
                MenuAction::Cut => Some(Event::Cut),
                MenuAction::Paste => arboard::Clipboard::new()
                    .and_then(|mut c| c.get_text())
                    .ok()
                    .map(Event::Paste),
                MenuAction::SelectAll => Some(key(Key::A, Modifiers::COMMAND)),
                MenuAction::Undo => Some(key(Key::Z, Modifiers::COMMAND)),
                MenuAction::Redo => Some(key(Key::Z, Modifiers::COMMAND.plus(Modifiers::SHIFT))),
                _ => None,
            };
            if let Some(e) = event {
                ctx.input_mut(|i| i.events.push(e));
                return;
            }
        }
        let editor_cmd = |cmd| Some(cmd);
        let (tab_indent, _) = self.tab_indent(self.ws.active().id);
        // Outdent removes one level as Tab inserts it.
        let (_, indent_width) = self.indent_of(self.ws.active().id);
        let cmd = match action {
            MenuAction::New => {
                self.ws.new_tab();
                None
            }
            MenuAction::Open => {
                self.open_dialog();
                None
            }
            MenuAction::Save => {
                self.save();
                None
            }
            MenuAction::SaveAs => {
                self.save_as();
                None
            }
            MenuAction::CloseTab => {
                // A floating window with focus closes instead (#192).
                if let Some(k) = self.floating_now.or(self.floating_last) {
                    self.floating_now = None;
                    self.floating_last = None;
                    self.close_floating(k);
                } else {
                    let id = self.ws.active().id;
                    self.request_close_tab(id, ctx);
                }
                None
            }
            MenuAction::ReopenTab => {
                if let Some(Err(e)) = self.ws.reopen_closed() {
                    let path = match &e {
                        LoadError::Io { path, .. } | LoadError::Decode { path, .. } => path.clone(),
                    };
                    self.dialog = Some(Dialog::Error(describe_load_error(&self.l10n, &path, &e)));
                } else {
                    self.focus_active();
                }
                None
            }
            MenuAction::NextTab => {
                self.ws.cycle(true);
                None
            }
            MenuAction::PrevTab => {
                self.ws.cycle(false);
                None
            }
            MenuAction::MoveTabLeft | MenuAction::MoveTabRight => {
                let i = self.ws.active_index();
                let to = if matches!(action, MenuAction::MoveTabLeft) {
                    i.saturating_sub(1)
                } else {
                    i + 1
                };
                self.ws.move_tab(i, to);
                None
            }
            // Goes through close_requested, which guards unsaved changes.
            MenuAction::Quit => {
                ctx.send_viewport_cmd(ViewportCommand::Close);
                None
            }
            MenuAction::Find | MenuAction::Replace => {
                let seed = self.editor().selected_text();
                self.find.open(action == MenuAction::Replace, seed);
                return;
            }
            MenuAction::FindNext | MenuAction::FindPrev => {
                if !self.find.open {
                    self.find.open(false, None);
                }
                self.find_step(action == MenuAction::FindNext);
                return;
            }
            MenuAction::MarkdownSource
            | MenuAction::MarkdownSplit
            | MenuAction::MarkdownPreview => {
                if Self::is_markdown(self.editor()) {
                    let mode = match action {
                        MenuAction::MarkdownSplit => MdMode::Split,
                        MenuAction::MarkdownPreview => MdMode::Preview,
                        _ => MdMode::Source,
                    };
                    let id = self.ws.active().id;
                    self.md_modes.insert(id, mode);
                    self.md_auto_source.remove(&id);
                }
                None
            }
            MenuAction::CommandPalette => {
                self.palette.open(crate::palette::Mode::Commands);
                return;
            }
            MenuAction::OpenLanguagesFolder => {
                if let Some(dir) = self.languages_dir() {
                    self.open_settings_folder(&dir, "language-folder-failed");
                }
                return;
            }
            MenuAction::InstallExtensionFolder | MenuAction::InstallExtensionFile => {
                self.choose_extension(action == MenuAction::InstallExtensionFolder);
                return;
            }
            MenuAction::ManageExtensions => {
                self.settings_open = true;
                self.settings_tab = SettingsTab::Extensions;
                self.settings_focus = true;
                return;
            }
            MenuAction::OpenExtensionsFolder => {
                if let Some(dir) = self.extensions_dir() {
                    self.open_settings_folder(&dir, "extensions-folder-failed");
                }
                return;
            }
            MenuAction::PinTab | MenuAction::UnpinTab => {
                // Pin Tab toggles (the menus show it checked when pinned).
                let i = self.ws.active_index();
                let pin = action == MenuAction::PinTab && !self.ws.active().pinned;
                self.ws.set_pinned(i, pin);
                return;
            }
            MenuAction::OpenLog => {
                if let Some(p) = self.native_dialog(|d| d.pick_file()) {
                    self.open_log(&p, ctx);
                }
                return;
            }
            MenuAction::LocalHistory => {
                self.history_open = self.editor().file().is_some();
                return;
            }
            MenuAction::ClearHistory => {
                self.dialog = Some(Dialog::ConfirmPurge);
                return;
            }
            MenuAction::CheckUpdates => {
                if !text3_app::STORE {
                    self.start_update_check(ctx, true);
                }
                return;
            }
            MenuAction::FolderSidebar => {
                let open = !self.settings.sidebar_open;
                self.set_sidebar_open(open);
                return;
            }
            MenuAction::OpenFolder => {
                self.open_folder();
                return;
            }
            MenuAction::RevealInSidebar => {
                self.reveal_in_sidebar();
                return;
            }
            MenuAction::FindInFolder => {
                let dir = self
                    .editor()
                    .file()
                    .and_then(|f| f.path.parent().map(std::path::Path::to_path_buf));
                self.folder.show_panel(dir);
                if self.folder.root.is_none() {
                    self.folder.root = self.choose_folder(None, "");
                }
                return;
            }
            MenuAction::Fold => {
                // The width tabs are drawn at, as the gutter's fold uses.
                let tab = self.tab_width_of(self.ws.active().id);
                self.editor_mut().fold_at_caret(tab);
                None
            }
            MenuAction::Unfold => {
                self.editor_mut().unfold_at_caret();
                None
            }
            MenuAction::UnfoldAll => {
                self.editor_mut().unfold_all();
                None
            }
            MenuAction::ReopenWithEncoding => {
                match self.editor().file().map(|f| f.path.clone()) {
                    Some(_) if self.editor().document().is_dirty() => {
                        self.status = Some((self.t("encoding-save-first", &[]), true));
                    }
                    Some(path) => self.start_reopen(&path),
                    None => {}
                }
                None
            }
            MenuAction::SaveWithEncoding => {
                let current = self.editor().encoding();
                let selected = encoding_choices(false)
                    .iter()
                    .position(|e| *e == current)
                    .unwrap_or(0);
                self.encoding_pick = Some(EncodingPick::Save {
                    selected,
                    error: None,
                });
                None
            }
            MenuAction::StructuredView => {
                if Self::data_kind(self.editor()).is_some() {
                    let id = self.ws.active().id;
                    if !self.structured.remove(&id) {
                        self.structured.insert(id);
                    }
                }
                None
            }
            MenuAction::CompareTabs => {
                // Other document tabs (not viewers).
                let active = self.ws.active().id;
                let others: Vec<TabId> = self
                    .ws
                    .tabs()
                    .iter()
                    .filter(|t| !t.viewer && t.id != active)
                    .map(|t| t.id)
                    .collect();
                match others.as_slice() {
                    [] => self.status = Some((self.t("compare-need-two", &[]), false)),
                    [other] => self.start_compare(Side::Tab(*other)),
                    _ => self.palette.open(crate::palette::Mode::CompareWith),
                }
                None
            }
            MenuAction::JsonValidate
            | MenuAction::JsonFormat
            | MenuAction::JsonMinify
            | MenuAction::SortLines
            | MenuAction::SortLinesDesc
            | MenuAction::SortLinesNatural
            | MenuAction::SortLinesIgnoringCase
            | MenuAction::TitleCase
            | MenuAction::CamelCase
            | MenuAction::PascalCase
            | MenuAction::SnakeCase
            | MenuAction::KebabCase
            | MenuAction::ConstantCase
            | MenuAction::UniqueLines
            | MenuAction::TrimTrailing
            | MenuAction::UpperCase
            | MenuAction::LowerCase
            | MenuAction::ToLf
            | MenuAction::ToCrLf => {
                // The line-ending radio item already checked does nothing.
                let le = self.editor().line_ending();
                let already = match action {
                    MenuAction::ToLf => matches!(le, LineEnding::Lf | LineEnding::None),
                    MenuAction::ToCrLf => le == LineEnding::CrLf,
                    _ => false,
                };
                if !already {
                    self.run_recorded(action, |s| s.run_tool(action));
                }
                None
            }
            MenuAction::Base64Encode
            | MenuAction::Base64Decode
            | MenuAction::UrlEncode
            | MenuAction::UrlDecode
            | MenuAction::TimestampUtc
            | MenuAction::TimestampLocal
            | MenuAction::InsertUuid => {
                self.run_recorded(action, |s| s.run_convert(action));
                None
            }
            MenuAction::Settings => {
                self.settings_open = true;
                self.settings_focus = true;
                return;
            }
            MenuAction::IndentDefault
            | MenuAction::IndentSpaces
            | MenuAction::IndentTabs
            | MenuAction::IndentWidth2
            | MenuAction::IndentWidth4
            | MenuAction::IndentWidth8 => {
                let id = self.ws.active().id;
                if action == MenuAction::IndentDefault {
                    self.indent_override.remove(&id);
                } else {
                    let o = self.indent_override.entry(id).or_default();
                    match action {
                        MenuAction::IndentSpaces => o.tabs = Some(false),
                        MenuAction::IndentTabs => o.tabs = Some(true),
                        MenuAction::IndentWidth2 => o.size = Some(2),
                        MenuAction::IndentWidth4 => o.size = Some(4),
                        _ => o.size = Some(8),
                    }
                }
                return;
            }
            MenuAction::IndentToSpaces | MenuAction::IndentToTabs => {
                let id = self.ws.active().id;
                let (_, width) = self.indent_of(id);
                // Tabs in the text count as wide as they are drawn (#568).
                let tab = self.tab_width_of(id);
                let to_tabs = action == MenuAction::IndentToTabs;
                let step = self.saveable_action(action);
                let before = recipe_save::mark(self.editor().document());
                let result = self.editor_mut().transform(|t| {
                    Ok::<_, std::convert::Infallible>(text3_tools::convert_indentation(
                        t, to_tabs, width, tab,
                    ))
                });
                let changed = matches!(result, Ok(true));
                self.record_action(before, step);
                if changed {
                    // Guess the indentation again from the converted text,
                    // and again when Undo or Redo steps over the conversion.
                    self.tab_indent.remove(&id);
                    if let Some(edit) = self.editor().document().last_edit() {
                        self.indent_converts.insert(id, (edit, true));
                    }
                }
                let msg = self.t(
                    if changed {
                        "tools-done"
                    } else {
                        "tools-no-change"
                    },
                    &[],
                );
                self.status = Some((msg, false));
                return;
            }
            MenuAction::LogFollow => {
                if let Some(l) = self.active_log_mut() {
                    l.follow = !l.follow;
                }
                return;
            }
            MenuAction::CompareIgnoreWhitespace => {
                let id = self.ws.active().id;
                if let Some(c) = self.compares.get_mut(&id) {
                    c.ignore_whitespace = !c.ignore_whitespace;
                    c.revs = (Revision(u64::MAX), Revision(u64::MAX));
                }
                return;
            }
            MenuAction::IndentSettings => {
                self.settings_tab = SettingsTab::Editor;
                self.settings_open = true;
                self.settings_focus = true;
                return;
            }
            MenuAction::CloseOthers => {
                let id = self.ws.active().id;
                self.close_many(Some(id), ctx);
                return;
            }
            MenuAction::CloseAll => {
                self.close_many(None, ctx);
                return;
            }
            MenuAction::CopyPath => {
                let id = self.ws.active().id;
                self.copy_path(id);
                return;
            }
            MenuAction::Reveal => {
                let id = self.ws.active().id;
                self.reveal(id);
                return;
            }
            MenuAction::RenameFile => {
                self.rename_active_file();
                return;
            }
            MenuAction::ExportPdf => {
                self.start_export(ctx);
                return;
            }
            MenuAction::Print => {
                self.start_print(ctx);
                if self.print_keyed {
                    self.goto_moved_notice();
                }
                return;
            }
            MenuAction::OpenRecent => {
                self.palette.open(crate::palette::Mode::Recent);
                return;
            }
            MenuAction::SaveAll => {
                self.save_all();
                return;
            }
            MenuAction::Revert => {
                if self.editor().document().is_dirty() {
                    self.dialog = Some(Dialog::ConfirmRevert);
                } else {
                    self.revert();
                }
                return;
            }
            MenuAction::XmlValidate | MenuAction::YamlValidate => {
                let text = self.editor().document().text();
                let (format, result) = if action == MenuAction::XmlValidate {
                    ("format-xml", text3_tools::markup::xml_tree(&text).map(drop))
                } else {
                    (
                        "format-yaml",
                        text3_tools::markup::yaml_tree(&text).map(drop),
                    )
                };
                let format = self.t(format, &[]);
                match result {
                    Ok(()) => {
                        let msg = self.t("tools-markup-valid", &[("format", format.into())]);
                        self.status = Some((msg, false));
                    }
                    Err(e) => {
                        // Put the caret on the problem (the parser counts
                        // chars; the message counts columns as the status
                        // bar does, #624).
                        self.editor_mut()
                            .go_to(e.line.saturating_sub(1), e.column.saturating_sub(1));
                        let (line, column) = self.caret_line_column();
                        let id = self.ws.active().id;
                        self.active_view(id).reveal();
                        let msg = self.t(
                            "tools-tree-error",
                            &[
                                ("format", format.into()),
                                ("line", ((line + 1) as i64).into()),
                                ("column", ((column + 1) as i64).into()),
                                ("reason", e.message.into()),
                            ],
                        );
                        self.status = Some((msg, true));
                    }
                }
                return;
            }
            MenuAction::XmlFormat => {
                let range = self.editor().tool_range();
                let result = self
                    .editor_mut()
                    .transform(|t| text3_tools::markup::format_xml(t, &tab_indent));
                match result {
                    Ok(changed) => {
                        let id = if changed {
                            "tools-done"
                        } else {
                            "tools-no-change"
                        };
                        self.status = Some((self.t(id, &[]), false));
                    }
                    Err(e) => {
                        // Put the caret on the problem; the position is
                        // relative to the formatted range.
                        let rope = self.editor().document().rope();
                        let first = rope.char_to_line(range.start);
                        let line = first + e.line.saturating_sub(1);
                        let mut column = e.column.saturating_sub(1);
                        if e.line <= 1 {
                            column += range.start - rope.line_to_char(first);
                        }
                        self.editor_mut().go_to(line, column);
                        let (line, column) = self.caret_line_column();
                        let id = self.ws.active().id;
                        self.active_view(id).reveal();
                        let format = self.t("format-xml", &[]);
                        let msg = self.t(
                            "tools-tree-error",
                            &[
                                ("format", format.into()),
                                ("line", ((line + 1) as i64).into()),
                                ("column", ((column + 1) as i64).into()),
                                ("reason", e.message.into()),
                            ],
                        );
                        self.status = Some((msg, true));
                    }
                }
                None
            }
            MenuAction::About => {
                self.about_open = true;
                return;
            }
            MenuAction::Help => {
                self.dialog = Some(Dialog::OpenLink(GUIDE_URL.to_owned()));
                return;
            }
            MenuAction::Support => {
                self.open_support(ctx);
                return;
            }
            MenuAction::ReportProblem => {
                self.dialog = Some(Dialog::OpenLink(REPORT_URL.to_owned()));
                return;
            }
            MenuAction::KeyboardShortcuts => {
                self.settings_tab = SettingsTab::Shortcuts;
                self.settings_open = true;
                self.settings_focus = true;
                return;
            }
            MenuAction::SplitEditor => {
                self.split_pane(Direction::Right);
                return;
            }
            MenuAction::SplitDown => {
                self.split_pane(Direction::Down);
                return;
            }
            MenuAction::ClosePane => {
                self.close_pane();
                return;
            }
            MenuAction::FocusNextPane => {
                self.cycle_pane(true);
                return;
            }
            MenuAction::FocusPrevPane => {
                self.cycle_pane(false);
                return;
            }
            MenuAction::FocusNextRegion => {
                self.cycle_region(true);
                return;
            }
            MenuAction::FocusPrevRegion => {
                self.cycle_region(false);
                return;
            }
            MenuAction::CompareSaved => {
                let Some(path) = self.editor().file().map(|f| f.path.clone()) else {
                    return;
                };
                let enc = self.editor().encoding();
                let text = text3_io::read_file(&path)
                    .map_err(|e| e.to_string())
                    .and_then(|b| text3_io::decode_again(&b, enc).map_err(|e| e.to_string()))
                    .map(|(text, _)| text);
                match text {
                    Ok(text) => {
                        let label = self.t(
                            "compare-saved-label",
                            &[("name", self.display_name().into())],
                        );
                        self.start_compare(Side::Text { label, text });
                    }
                    Err(reason) => {
                        self.status = Some((
                            self.t("compare-saved-failed", &[("reason", reason.into())]),
                            true,
                        ));
                    }
                }
                return;
            }
            MenuAction::CompareCommitted => {
                self.compare_committed();
                return;
            }
            MenuAction::NextChange | MenuAction::PrevChange => {
                self.next_change(action == MenuAction::NextChange);
                return;
            }
            MenuAction::StageChange | MenuAction::DiscardChange => {
                self.change_command(action == MenuAction::StageChange);
                return;
            }
            MenuAction::CompareClipboard => {
                match arboard::Clipboard::new().and_then(|mut c| c.get_text()) {
                    Ok(text) => {
                        let label = self.t("compare-clipboard-label", &[]);
                        self.start_compare(Side::Text { label, text });
                    }
                    Err(_) => self.status = Some((self.t("compare-clipboard-empty", &[]), true)),
                }
                return;
            }
            MenuAction::CompareFile => {
                let Some(path) = self.native_dialog(|d| d.pick_file()) else {
                    return;
                };
                let name = path
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default();
                match text3_io::load(&path) {
                    Ok(loaded) => self.start_compare(Side::Text {
                        label: name,
                        text: loaded.text,
                    }),
                    Err(e) => {
                        self.status = Some((
                            self.t(
                                "compare-file-failed",
                                &[("name", name.into()), ("reason", e.to_string().into())],
                            ),
                            true,
                        ));
                    }
                }
                return;
            }
            MenuAction::RecordMacro => {
                if self.editor().is_recording() {
                    self.macro_cmds = self.editor_mut().stop_recording();
                    let n = self.macro_cmds.len() as i64;
                    self.status = Some((self.t("macro-recorded", &[("count", n.into())]), false));
                } else {
                    self.editor_mut().start_recording();
                    self.status = None;
                }
                return;
            }
            MenuAction::PlayMacro => {
                let cmds = self.macro_cmds.clone();
                self.editor_mut().play(&cmds);
                self.report_refusal();
                let id = self.ws.active().id;
                self.active_view(id).reveal();
                self.focus_active();
                return;
            }
            MenuAction::CheckSpelling => {
                self.toggle_spelling(ctx);
                return;
            }
            MenuAction::NextSpellingError | MenuAction::PrevSpellingError => {
                self.next_spelling_error(ctx, action == MenuAction::NextSpellingError);
                return;
            }
            MenuAction::GoToLine => {
                self.palette.open(crate::palette::Mode::GoToLine);
                return;
            }
            MenuAction::GoToMatchingBracket | MenuAction::SelectInsideBrackets => {
                self.start_bracket_jump(action == MenuAction::SelectInsideBrackets, ctx);
                return;
            }
            MenuAction::OpenLink => {
                self.open_link_at_caret();
                return;
            }
            MenuAction::InsertAtCursors => {
                self.palette.open(crate::palette::Mode::InsertAtCursors);
                return;
            }
            MenuAction::ToggleBookmark => {
                let rope = self.editor().document().rope();
                let line = rope.char_to_line(self.editor().selections().primary().head);
                let tab = self.ws.active_mut();
                let added = tab.marks.toggle(tab.editor.document(), line);
                let n = ("line", (line as i64 + 1).into());
                let msg = if added {
                    self.t("bookmark-added", &[n])
                } else {
                    self.t("bookmark-removed", &[n])
                };
                self.status = Some((msg, false));
                return;
            }
            MenuAction::NextBookmark | MenuAction::PrevBookmark => {
                let forward = action == MenuAction::NextBookmark;
                let rope = self.editor().document().rope();
                let from = rope.char_to_line(self.editor().selections().primary().head);
                let tab = self.ws.active_mut();
                match tab.marks.step(tab.editor.document(), from, forward) {
                    Some((line, wrapped)) => {
                        self.go_to_bookmark(line);
                        self.status = wrapped.then(|| {
                            let id = if forward {
                                "bookmark-wrapped-first"
                            } else {
                                "bookmark-wrapped-last"
                            };
                            (self.t(id, &[]), false)
                        });
                    }
                    None => self.status = Some((self.t("bookmark-none", &[]), false)),
                }
                return;
            }
            MenuAction::GoToBookmark => {
                self.palette.open(crate::palette::Mode::Bookmarks);
                return;
            }
            MenuAction::ChooseLanguage => {
                self.open_language_pick();
                return;
            }
            MenuAction::ClearBookmarks => {
                self.ws.active_mut().marks.clear();
                self.status = Some((self.t("bookmark-cleared", &[]), false));
                return;
            }
            MenuAction::DistractionFree => {
                self.toggle_focus_mode(ctx);
                return;
            }
            MenuAction::PlayMacroTimes => {
                self.palette.open(crate::palette::Mode::MacroTimes);
                return;
            }
            MenuAction::SaveMacro => {
                if self.macro_cmds.is_empty() {
                    self.status = Some((self.t("macro-save-empty", &[]), true));
                } else {
                    self.palette.open(crate::palette::Mode::MacroSave);
                }
                return;
            }
            MenuAction::PlaySavedMacro => {
                self.palette.open(crate::palette::Mode::MacroPlaySaved);
                return;
            }
            MenuAction::DeleteSavedMacro => {
                self.palette.open(crate::palette::Mode::MacroDeleteSaved);
                return;
            }
            MenuAction::RunRecipe => {
                self.palette.open(crate::palette::Mode::Recipes);
                return;
            }
            #[cfg(feature = "extension-code")]
            MenuAction::RunExtensionCommand => {
                self.palette.open(crate::palette::Mode::ExtensionCommands);
                return;
            }
            MenuAction::NewRecipe => {
                self.leave_recipe(Next::New, ctx);
                return;
            }
            MenuAction::EditRecipe => {
                self.leave_recipe(Next::Pick, ctx);
                return;
            }
            MenuAction::CopyExampleRecipe => {
                self.palette.open(crate::palette::Mode::CopyExample);
                return;
            }
            MenuAction::SaveRecipe => {
                self.ask_recipe_name();
                return;
            }
            MenuAction::OpenRecipesFolder => {
                self.open_recipes_folder();
                return;
            }
            MenuAction::GoToHeading => {
                self.palette.open(crate::palette::Mode::Headings);
                return;
            }
            MenuAction::GotoAnything => {
                self.start_goto();
                return;
            }
            MenuAction::Outline => {
                self.outline_open = !self.outline_open;
                self.outline_follow = true;
                return;
            }
            MenuAction::Minimap => {
                self.settings.minimap = !self.settings.minimap;
                self.save_settings();
                return;
            }
            MenuAction::InvisibleCharacters => {
                self.settings.invisibles = !self.settings.invisibles;
                self.save_settings();
                let id = if self.settings.invisibles {
                    "status-invisibles-on"
                } else {
                    "status-invisibles-off"
                };
                self.status = Some((self.t(id, &[]), false));
                return;
            }
            MenuAction::IndentGuides => {
                self.settings.indent_guides = !self.settings.indent_guides;
                self.save_settings();
                let id = if self.settings.indent_guides {
                    "status-indent-guides-on"
                } else {
                    "status-indent-guides-off"
                };
                self.status = Some((self.t(id, &[]), false));
                return;
            }
            MenuAction::ColumnGuide => {
                self.settings.column_guide = !self.settings.column_guide;
                self.save_settings();
                return;
            }
            MenuAction::ExportSettings => {
                self.export_settings();
                return;
            }
            MenuAction::ImportSettings => {
                self.import_settings();
                return;
            }
            MenuAction::VimMode => {
                self.settings.vim_keys = !self.settings.vim_keys;
                self.save_settings();
                return;
            }
            MenuAction::Toolbar => {
                self.settings.toolbar_visible = !self.settings.toolbar_visible;
                self.save_settings();
                return;
            }
            MenuAction::WordWrap => {
                self.settings.word_wrap = !self.settings.word_wrap;
                self.save_settings();
                let id = if self.settings.word_wrap {
                    "status-wrap-on"
                } else {
                    "status-wrap-off"
                };
                self.status = Some((self.t(id, &[]), false));
                return;
            }
            MenuAction::ZoomIn | MenuAction::ZoomOut | MenuAction::ZoomReset => {
                match action {
                    MenuAction::ZoomIn => self.settings.zoom(1.0),
                    MenuAction::ZoomOut => self.settings.zoom(-1.0),
                    _ => self.settings.font_size = FONT_SIZE_DEFAULT,
                }
                self.save_settings();
                return;
            }
            MenuAction::Undo => editor_cmd(Command::Undo),
            MenuAction::Redo => editor_cmd(Command::Redo),
            MenuAction::SelectAll => editor_cmd(Command::SelectAll),
            MenuAction::DuplicateLine => editor_cmd(Command::DuplicateLine),
            MenuAction::JoinLines => {
                let before = self.editor().document().revision();
                self.editor_mut().execute(Command::JoinLines);
                if self.editor().document().revision() == before {
                    self.status = Some((self.t("tools-no-change", &[]), false));
                }
                None
            }
            MenuAction::IndentLines => editor_cmd(Command::IndentLines(tab_indent)),
            MenuAction::OutdentLines => editor_cmd(Command::OutdentLines(indent_width)),
            MenuAction::MdBold
            | MenuAction::MdItalic
            | MenuAction::MdCode
            | MenuAction::MdLink
            | MenuAction::MdHeading
            | MenuAction::MdBullet
            | MenuAction::MdNumbered
            | MenuAction::MdTask
            | MenuAction::MdQuote => {
                use text3_app::editor::MdCmd;
                // Not a Markdown source (or a text field has the keys):
                // the shortcut does nothing.
                if !self.enabled(action) || self.text_field_focused(ctx) {
                    return;
                }
                let md = match action {
                    MenuAction::MdBold => MdCmd::Bold,
                    MenuAction::MdItalic => MdCmd::Italic,
                    MenuAction::MdCode => MdCmd::Code,
                    MenuAction::MdLink => MdCmd::Link,
                    MenuAction::MdHeading => MdCmd::Heading,
                    MenuAction::MdBullet => MdCmd::Bullet,
                    MenuAction::MdNumbered => MdCmd::Numbered,
                    MenuAction::MdTask => MdCmd::Task,
                    _ => MdCmd::Quote,
                };
                let before = (md == MdCmd::Heading).then(|| {
                    text3_core::markdown_edit::next_heading(
                        self.editor().document().rope(),
                        self.editor().selections(),
                    )
                });
                if let Some(level) = before {
                    // Said politely: the level is not visible from the caret.
                    let msg = match level {
                        Some(n) => self.t("md-heading-level", &[("level", i64::from(n).into())]),
                        None => self.t("md-heading-removed", &[]),
                    };
                    self.status = Some((msg, false));
                }
                editor_cmd(Command::Markdown(md))
            }
            MenuAction::ToggleComment => {
                match self
                    .language(self.ws.active().id, self.editor())
                    .and_then(|l| l.line_comment().map(str::to_owned))
                {
                    Some(prefix) => editor_cmd(Command::ToggleComment(prefix)),
                    None => {
                        self.status = Some((self.t("comment-unsupported", &[]), false));
                        None
                    }
                }
            }
            MenuAction::CompleteWord => {
                if !self.text_field_focused(ctx) {
                    self.complete_word();
                }
                None
            }
            MenuAction::SelectNextOccurrence => editor_cmd(Command::SelectNextOccurrence),
            MenuAction::SkipOccurrence => editor_cmd(Command::SkipOccurrence),
            MenuAction::AddCursorAbove => editor_cmd(Command::AddCaretVertical { down: false }),
            MenuAction::AddCursorBelow => editor_cmd(Command::AddCaretVertical { down: true }),
            MenuAction::SelectAllOccurrences => {
                self.every_cursor(Command::SelectAllOccurrences);
                None
            }
            MenuAction::AddCursorsToLineEnds => {
                self.every_cursor(Command::CursorsAtLineEnds);
                None
            }
            MenuAction::DeleteLine => editor_cmd(Command::DeleteLine),
            MenuAction::MoveLineUp => editor_cmd(Command::MoveLineUp),
            MenuAction::MoveLineDown => editor_cmd(Command::MoveLineDown),
            MenuAction::Copy => {
                if let Some(t) = self.editor().copy() {
                    crate::view::mark_line_copy(
                        ctx,
                        self.editor().copy_is_linewise().then_some(&t),
                    );
                    ctx.copy_text(t);
                }
                None
            }
            MenuAction::Cut => {
                let linewise = self.editor().copy_is_linewise();
                if let Some(t) = self.editor_mut().execute(Command::Cut) {
                    crate::view::mark_line_copy(ctx, linewise.then_some(&t));
                    ctx.copy_text(t);
                }
                None
            }
            MenuAction::Paste => arboard::Clipboard::new()
                .and_then(|mut c| c.get_text())
                .ok()
                .filter(|t| !t.is_empty())
                .map(|t| {
                    if crate::view::is_line_paste(ctx, &t) {
                        Command::PasteLines(t)
                    } else {
                        Command::Insert(t)
                    }
                }),
        };
        if let Some(cmd) = cmd {
            self.editor_mut().execute(cmd);
        }
        self.focus_active();
    }
}
