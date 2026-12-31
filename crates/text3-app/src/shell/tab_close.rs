//! Closing tabs, and the path of a tab's file: copy it, show it in the
//! file manager (part of #772).

use super::*;

impl Shell {
    /// Close a tab, asking first if it has unsaved changes.
    pub(super) fn request_close_tab(&mut self, id: TabId, ctx: &egui::Context) {
        // Not while a quit waits for what it keeps (#604).
        if self.quit_wait.is_some() {
            return;
        }
        let Some(i) = self.ws.position(id) else {
            return;
        };
        // Also when the file is gone or holds something else (#1190).
        if self.ws.tabs()[i].editor.has_unkept_text() && !self.saved_unasked(i) {
            self.ws.activate(i);
            self.dialog = Some(Dialog::Unsaved(Then::CloseTab(id)));
        } else {
            self.proceed(Then::CloseTab(id), ctx);
        }
    }

    /// Whether tab `i` could be saved without a question. A file that is
    /// gone is never made again by itself, nor one replaced that holds
    /// something else than this unchanged tab.
    fn saved_unasked(&mut self, i: usize) -> bool {
        let ed = &self.ws.tabs()[i].editor;
        !ed.is_missing() && ed.document().is_dirty() && self.auto_save_tab(i)
    }

    /// Close every tab except `keep` (or all), leaving pinned tabs and tabs
    /// with unsaved changes open; the status bar says how many stayed.
    pub(super) fn close_many(&mut self, keep: Option<TabId>, ctx: &egui::Context) {
        if self.quit_wait.is_some() {
            return;
        }
        let ids: Vec<(TabId, bool)> = self
            .ws
            .tabs()
            .iter()
            .filter(|t| Some(t.id) != keep && !t.pinned)
            .map(|t| (t.id, t.editor.has_unkept_text()))
            .collect();
        let mut kept = 0i64;
        for (id, dirty) in ids {
            let saved = |s: &mut Self| {
                let i = s.ws.position(id);
                i.is_some_and(|i| s.saved_unasked(i))
            };
            if dirty && !saved(self) {
                kept += 1;
            } else {
                self.proceed(Then::CloseTab(id), ctx);
            }
        }
        if let Some(i) = keep.and_then(|id| self.ws.position(id)) {
            self.ws.activate(i);
        }
        self.status = (kept > 0).then(|| {
            (
                self.t("tabs-kept-unsaved", &[("count", kept.into())]),
                false,
            )
        });
        self.focus_active();
    }

    /// Put a tab's file path on the clipboard.
    /// The file a tab shows: its document's, or a log tab's log.
    pub(super) fn tab_path(&self, id: TabId) -> Option<std::path::PathBuf> {
        if let Some(log) = self.logs.get(&id) {
            return Some(log.path.clone());
        }
        self.ws
            .position(id)
            .and_then(|i| self.ws.tabs()[i].editor.file().map(|f| f.path.clone()))
    }

    pub(super) fn copy_path(&mut self, id: TabId) {
        if let Some(path) = self.tab_path(id) {
            self.copy_path_of(&path);
        }
    }

    pub(super) fn copy_path_of(&mut self, path: &Path) {
        let text = path.to_string_lossy().into_owned();
        crate::view::mark_line_copy(&self.ctx, None);
        if arboard::Clipboard::new()
            .and_then(|mut c| c.set_text(text))
            .is_ok()
        {
            self.status = Some((self.t("status-path-copied", &[]), false));
        }
    }

    /// Show a tab's file in the system file manager.
    pub(super) fn reveal(&mut self, id: TabId) {
        if let Some(path) = self.tab_path(id) {
            self.reveal_path(&path);
        }
    }

    pub(super) fn reveal_path(&mut self, path: &Path) {
        let path = path.to_owned();
        // System programs by full path: a bare name is looked up in the
        // folder of text3.exe first on Windows (planted explorer.exe).
        use text3_platform::{SystemDir, system_program};
        let missing = || std::io::Error::other("the system folder was not found");
        // macOS: ask Finder through NSWorkspace (also inside the App Store
        // sandbox, which cannot start programs); `open -R` as a fallback.
        if cfg!(target_os = "macos") && text3_platform::reveal_in_finder(&path) {
            return;
        }
        let spawned = if cfg!(target_os = "macos") {
            system_program("open", SystemDir::System)
                .ok_or_else(missing)
                .and_then(|open| {
                    std::process::Command::new(open)
                        .arg("-R")
                        .arg(&path)
                        .spawn()
                })
        } else if cfg!(windows) {
            let mut arg = std::ffi::OsString::from("/select,");
            arg.push(&path);
            system_program("explorer.exe", SystemDir::Windows)
                .ok_or_else(missing)
                .and_then(|explorer| std::process::Command::new(explorer).arg(arg).spawn())
        } else {
            let dir = path.parent().unwrap_or(&path).to_owned();
            std::process::Command::new("xdg-open").arg(dir).spawn()
        };
        if let Err(e) = spawned {
            self.status = Some((e.to_string(), true));
        }
    }

    /// Continue after the active tab was saved or its changes declined.
    pub(super) fn proceed(&mut self, then: Then, ctx: &egui::Context) {
        match then {
            Then::CloseTab(id) => {
                if let Some(i) = self.ws.position(id) {
                    self.ws.close(i);
                    self.views.remove(&id);
                    self.pane_views.retain(|(_, t), _| *t != id);
                    self.spans.remove(&id);
                    self.span_ids.remove(&id);
                    self.requested.remove(&id);
                    if let Some(w) = &self.syntax {
                        w.forget(id);
                    }
                    self.words.forget(id);
                    if let Some(c) = &mut self.counts {
                        c.forget(id);
                    }
                    self.spell_forget(id);
                    if let Some(model) = self.md_cache.remove(&id)
                        && let Some(parser) = &self.md_parser
                    {
                        parser.retire(model);
                    }
                    self.md_requested.retain(|(t, _), _| *t != id);
                    self.md_modes.remove(&id);
                    self.md_auto_source.remove(&id);
                    self.md_synced.retain(|(t, _), _| *t != id);
                    self.md_layout.retain(|(t, _), _| *t != id);
                    self.md_anchor.remove(&id);
                    self.structured.remove(&id);
                    self.structured_cache.remove(&id);
                    self.csv_delimiter.remove(&id);
                    self.csv_grids.remove(&id);
                    self.trees.remove(&id);
                    self.logs.remove(&id);
                    self.compares.remove(&id);
                    self.indent_override.remove(&id);
                    self.indent_converts.remove(&id);
                    self.action_runs.remove(&id);
                    // Comparisons of this tab close with it (#187).
                    let gone: Vec<TabId> = self
                        .compares
                        .iter()
                        .filter(|(_, c)| c.left == id || matches!(c.right, Side::Tab(r) if r == id))
                        .map(|(&t, _)| t)
                        .collect();
                    for t in gone {
                        self.proceed(Then::CloseTab(t), ctx);
                    }
                }
            }
            Then::Quit => {
                let id = self.ws.active().id;
                let i = self.ws.active_index();
                self.ws.close(i);
                self.views.remove(&id);
                self.request_quit(ctx);
                return;
            }
        }
        self.status = None;
        self.focus_active();
    }
}
