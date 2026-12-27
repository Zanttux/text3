//! Sidebar and outline panels (part of #772).

use super::*;

impl Shell {
    /// Markdown headings (level, title, 1-based line) of the active tab,
    /// parsed once per revision. They come from the preview's model when
    /// the tab has one. With `stale_ok`, a document of
    /// [`BACKGROUND_FROM`](crate::mdparse::BACKGROUND_FROM) bytes or more
    /// keeps its last headings while its new text is parsed off the UI
    /// thread (#435): the model's, or without one only the headings, so
    /// no blocks are kept for a document nobody previews.
    pub(super) fn outline(&mut self, stale_ok: bool) -> Vec<(u8, String, usize)> {
        let id = self.ws.active().id;
        let mut key = (id, self.editor().document().revision());
        let len = self.editor().document().rope().len_bytes();
        let model = (len <= preview::MAX_PREVIEW_BYTES && self.md_cache.contains_key(&id))
            .then(|| self.md_model(id, stale_ok, false))
            .flatten();
        if let Some((rev, blocks, _)) = model {
            key.1 = rev;
            if self.headings.as_ref().map(|(k, _)| *k) != Some(key) {
                self.headings = Some((key, text3_markdown::outline(&blocks)));
            }
        } else if self.headings.as_ref().map(|(k, _)| *k) != Some(key)
            && !(stale_ok && len >= crate::mdparse::BACKGROUND_FROM && self.outline_later(key))
        {
            let text = self.editor().document().text();
            let outline = text3_markdown::outline(&text3_markdown::parse(&text));
            self.headings = Some((key, outline));
        }
        self.headings
            .as_ref()
            .map(|(_, o)| o.clone())
            .unwrap_or_default()
    }

    /// The Markdown outline side panel (View › Outline).
    /// Keep the project folder in the settings (sidebar, Find in Folder and
    /// Go to Anything share it); saved when it changes.
    pub(super) fn sync_project_folder(&mut self) {
        if self.folder.root.is_some() && self.folder.root != self.settings.project_folder {
            self.settings.project_folder = self.folder.root.clone();
            self.save_settings();
        }
    }

    pub(super) fn set_sidebar_open(&mut self, open: bool) {
        if self.settings.sidebar_open != open {
            self.settings.sidebar_open = open;
            self.save_settings();
        }
        if open {
            self.sidebar.focus = true;
        } else {
            self.focus_active();
        }
    }

    /// File › Open Folder…: choose the project folder and show it.
    pub(super) fn open_folder(&mut self) {
        if let Some(dir) = self.choose_folder(None, "") {
            self.folder.root = Some(dir);
            self.sync_project_folder();
            self.set_sidebar_open(true);
        }
    }

    /// The folder sidebar at the far left (roadmap: folder sidebar); nothing
    /// is listed while it is hidden.
    pub(super) fn sidebar_panel(&mut self, ui: &mut egui::Ui) {
        self.sync_project_folder();
        if !self.settings.sidebar_open {
            return;
        }
        let root = self.folder.root.clone().filter(|r| r.is_dir());
        self.sidebar.tree.set_root(root.clone());
        let no_access = root
            .as_ref()
            .filter(|r| (self.folder_access.denied)(r))
            .map(|r| {
                self.t(
                    "goto-anything-no-access",
                    &[("folder", folder_name(r).into())],
                )
            });
        let folder = root.as_ref().map(|r| folder_name(r)).unwrap_or_default();
        let l10n = &self.l10n;
        let more = move |n: usize| tr(l10n, "sidebar-more", &[("count", (n as i64).into())]);
        let failed = move |e: &str| tr(l10n, "sidebar-failed", &[("reason", e.to_owned().into())]);
        let labels = crate::sidebar::Labels {
            name: if root.is_some() {
                self.t("sidebar-name", &[("folder", folder.into())])
            } else {
                self.t("sidebar-name-empty", &[])
            },
            open_folder: self.t("file-open-folder", &[]),
            refresh: self.t("sidebar-refresh", &[]),
            close: self.t("sidebar-close", &[]),
            empty_title: self.t("sidebar-empty-title", &[]),
            empty_body: self.t("sidebar-empty-body", &[]),
            loading: self.t("sidebar-loading", &[]),
            more: &more,
            failed: &failed,
            open: self.t("sidebar-open", &[]),
            open_other_pane: self.t("sidebar-open-other-pane", &[]),
            copy_path: self.t("file-copy-path", &[]),
            reveal: self.t(crate::menu::REVEAL_LABEL, &[]),
            new_file: self.t("sidebar-new-file", &[]),
            new_folder: self.t("sidebar-new-folder", &[]),
            rename: self.t("sidebar-rename", &[]),
            trash: self.t("sidebar-trash", &[]),
            name_field: self.t("sidebar-name-field", &[]),
            no_access,
        };
        let active = self.editor().file().map(|f| f.path.clone());
        let p = theme::palette(ui.ctx());
        let mut event = None;
        let focus = &mut self.focus;
        let sidebar = &mut self.sidebar;
        let r = egui::Panel::left("folder-sidebar")
            .resizable(true)
            .default_size(240.0)
            .frame(egui::Frame::NONE.fill(p.sidebar_bg()))
            .show(ui, |ui| {
                focus.edge(ui, Region::Sidebar, Edge::Head);
                event = sidebar.show(ui, &labels, active.as_deref());
                focus.edge(ui, Region::Sidebar, Edge::Tail);
            });
        self.focus.now.layout.sidebar = true;
        self.focus
            .now
            .rects
            .push((Region::Sidebar, r.response.rect));
        use crate::sidebar::SidebarEvent as E;
        match event {
            Some(E::Open(path)) => {
                self.open(&path);
                self.focus_active();
            }
            Some(E::OpenInOtherPane(path)) => {
                if self.split.is_none() {
                    self.split_pane(Direction::Right);
                }
                if let Some(split) = &mut self.split {
                    split.focus_next();
                }
                self.activate_focused_pane();
                self.open(&path);
                self.focus_active();
            }
            Some(E::CopyPath(path)) => self.copy_path_of(&path),
            Some(E::Reveal(path)) => self.reveal_path(&path),
            Some(E::Rename { from, input }) => self.sidebar_rename(from, input),
            Some(E::Create { dir, folder, input }) => self.sidebar_create(dir, folder, input),
            Some(E::Trash { path, dir }) => self.sidebar_trash_request(path, dir),
            Some(E::OpenFolder) => self.open_folder(),
            Some(E::Close) => self.set_sidebar_open(false),
            Some(E::Leave) => {
                ui.ctx()
                    .memory_mut(|m| m.surrender_focus(crate::sidebar::tree_id()));
                self.focus_active();
            }
            None => {}
        }
    }

    /// View › Reveal Active File in Sidebar: show the sidebar with the
    /// active file selected (the project folder becomes the file's folder
    /// when the file is outside it).
    pub(super) fn reveal_in_sidebar(&mut self) {
        let Some(path) = self.editor().file().map(|f| f.path.clone()) else {
            return;
        };
        let inside = self
            .folder
            .root
            .as_ref()
            .is_some_and(|r| path.starts_with(r));
        if !inside {
            self.folder.root = path.parent().map(Path::to_path_buf);
            self.sync_project_folder();
        }
        self.set_sidebar_open(true);
        self.sidebar.tree.set_root(self.folder.root.clone());
        self.sidebar.tree.reveal(&path);
        self.sidebar.scroll = true;
    }

    pub(super) fn outline_panel(&mut self, ui: &mut egui::Ui) {
        if !self.outline_open || !Self::is_markdown(self.editor()) || self.ws.active().viewer {
            return;
        }
        let outline = self.outline(true);
        let rope = self.editor().document().rope();
        let caret = self
            .editor()
            .selections()
            .primary()
            .head
            .min(rope.len_chars());
        let caret_line = rope.char_to_line(caret) + 1;
        // The section the caret is in: the last heading at or above it.
        let current = outline.iter().rposition(|(_, _, line)| *line <= caret_line);
        let title = self.t("view-outline", &[]);
        let empty = self.t("outline-empty", &[]);
        let close_label = self.t("outline-close", &[]);
        let p = theme::palette(ui.ctx());
        let mut jump = None;
        let mut close = false;
        let mut leave = false;
        let focus = &mut self.focus;
        let r = egui::Panel::left("outline")
            .resizable(true)
            .default_size(220.0)
            .frame(egui::Frame::NONE.fill(p.sidebar_bg()))
            .show(ui, |ui| {
                focus.edge(ui, Region::Outline, Edge::Head);
                let panel = ui.max_rect();
                // The title and × in the shared tool bar (#193).
                crate::barwidgets::toolbar(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.strong(title.trim_end_matches('…'));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if crate::barwidgets::close_button(ui, &close_label, None).clicked() {
                                close = true;
                            }
                        });
                    });
                });
                // Escape in the outline goes back to the document; the
                // outline stays open.
                let focused_here = ui
                    .memory(|m| m.focused())
                    .and_then(|f| ui.ctx().read_response(f))
                    .is_some_and(|r| panel.contains_rect(r.rect));
                if focused_here && ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                    leave = true;
                }
                egui::Frame::NONE
                    .inner_margin(egui::Margin::same(8))
                    .show(ui, |ui| {
                        if outline.is_empty() {
                            ui.colored_label(p.muted, empty);
                        }
                        egui::ScrollArea::vertical().show(ui, |ui| {
                            for (i, (level, text, line)) in outline.iter().enumerate() {
                                ui.horizontal(|ui| {
                                    ui.add_space(f32::from(level.saturating_sub(1)) * 12.0);
                                    let r = ui.selectable_label(Some(i) == current, text);
                                    // A list row: the ring goes inside.
                                    theme::focus_ring_at(ui.ctx(), r.id, theme::RingAt::Inside);
                                    if Some(i) == current && self.outline_follow {
                                        r.scroll_to_me(None);
                                    }
                                    if r.clicked() {
                                        jump = Some(*line);
                                    }
                                });
                            }
                        });
                    });
                focus.edge(ui, Region::Outline, Edge::Tail);
            });
        self.focus.now.layout.outline = true;
        self.focus
            .now
            .rects
            .push((Region::Outline, r.response.rect));
        self.outline_follow = false;
        if close {
            self.outline_open = false;
            self.focus_active();
        }
        if leave {
            self.focus_active();
        }
        if let Some(line) = jump {
            self.editor_mut().go_to(line.saturating_sub(1), 0);
            let id = self.ws.active().id;
            self.active_view(id).reveal();
            self.focus_active();
        }
    }
}
