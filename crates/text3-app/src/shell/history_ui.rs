//! Local history recording and window (part of #772).

use super::*;

impl Shell {
    /// Copy the just-saved file into local history on a background
    /// thread, after the bytes the save replaced: the first save of a file
    /// keeps the version it had when opened, later saves add one version
    /// each. Each thread waits for the previous one, so versions are
    /// stored in save order. `automatic` is the time of an automatic save
    /// of tab `i` (#1138): few of those are kept.
    pub(super) fn record_history(&mut self, i: usize, automatic: Option<f64>) {
        // Always taken, so the bytes are not kept in memory.
        let saved = self.ws.tab_mut(i).and_then(|t| t.editor.take_saved_bytes());
        let file = self.ws.tabs()[i].editor.file();
        // Open files follow a changed `.editorconfig` (#1136).
        let name = file.and_then(|f| f.path.file_name());
        if name.is_some_and(|n| n == ".editorconfig") {
            self.tab_indent.clear();
        }
        let path = file.map(|f| f.path.clone());
        let (Some(store), true, Some(mut saved)) =
            (self.history.clone(), self.settings.local_history, saved)
        else {
            return;
        };
        let Some(path) = path else {
            return;
        };
        // The real path names the history folder. Asked now, while the file
        // is there: when the thread runs, the next save may be replacing it,
        // and on Windows it cannot be asked for then (#1072).
        let path = path.canonicalize().unwrap_or(path);
        self.auto_save.thin_history(
            &path,
            &mut saved,
            automatic.is_some(),
            automatic.unwrap_or_default(),
        );
        if saved.before.is_none() && saved.after.is_none() {
            return;
        }
        // Taken now: if history is cleared before the copy runs, it is
        // dropped instead of landing after the clear.
        let generation = store.generation();
        self.history_name = Some(self.name_of(&self.ws.tabs()[i].editor));
        let previous = self.history_job.take();
        // Without a thread it is written here, after the earlier ones.
        self.history_job = history_thread("text3-history", move || {
            if let Some(previous) = previous {
                let _ = previous.join();
            }
            if let Err(e) = store.record_save(
                generation,
                &path,
                saved.before.as_deref(),
                saved.after.as_deref(),
                text3_io::history::Retention::default(),
            ) {
                eprintln!("text3: local history not recorded: {e}");
            }
        });
    }

    /// Wait until `deadline` for the local-history threads (queued
    /// records and a clear) and return whether they finished. A thread
    /// still running then is cut off when the process ends: versions are
    /// written atomically, so a record is missing at worst, never
    /// half-written.
    pub(super) fn wait_for_history(&mut self, deadline: std::time::Instant) -> bool {
        let running = |s: &Self| {
            s.history_job.as_ref().is_some_and(|j| !j.is_finished())
                || s.purge_job.as_ref().is_some_and(|j| !j.is_finished())
        };
        while running(self) {
            if std::time::Instant::now() >= deadline {
                return false;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        if let Some(job) = self.history_job.take() {
            let _ = job.join();
        }
        true
    }

    /// Clear all local history. The UI thread only marks it cleared (so
    /// records still queued are dropped and the list is empty at once);
    /// the files are deleted in the background, which may wait for a
    /// record being written.
    pub(super) fn purge_history(&mut self) {
        let Some(store) = self.history.clone() else {
            return;
        };
        self.history_open = false;
        store.begin_purge();
        let ctx = self.ctx.clone();
        let previous = self.purge_job.take();
        let worker = store.clone();
        let job = std::thread::Builder::new()
            .name("text3-history-purge".into())
            .spawn(move || {
                // An earlier clear's error is not dropped: it is shown.
                let earlier = previous.map_or(Ok(()), |p| {
                    p.join()
                        .unwrap_or_else(|_| Err(std::io::ErrorKind::Other.into()))
                });
                let result = worker.finish_purge();
                ctx.request_repaint();
                earlier.and(result)
            });
        match job {
            Ok(job) => self.purge_job = Some(job),
            // No thread: delete here rather than leave it pending.
            Err(_) => self.purge_done(store.finish_purge()),
        }
    }

    pub(super) fn poll_purge(&mut self) {
        if self.purge_job.as_ref().is_some_and(|j| j.is_finished())
            && let Some(job) = self.purge_job.take()
        {
            let result = job
                .join()
                .unwrap_or_else(|_| Err(std::io::ErrorKind::Other.into()));
            self.purge_done(result);
        }
    }

    pub(super) fn purge_done(&mut self, result: std::io::Result<()>) {
        self.status = Some(match result {
            Ok(()) => (self.t("history-purged", &[]), false),
            Err(e) => (e.to_string(), true),
        });
    }

    pub(super) fn history_window(&mut self, ctx: &egui::Context) {
        if !self.history_open {
            return;
        }
        let Some(path) = self.editor().file().map(|f| f.path.clone()) else {
            self.history_open = false;
            return;
        };
        let versions = self
            .history
            .as_ref()
            .and_then(|h| h.list(&path).ok())
            .unwrap_or_default();
        let now = std::time::SystemTime::now();
        let ago = |t: std::time::SystemTime| -> String {
            let s = now.duration_since(t).map_or(0, |d| d.as_secs()) as i64;
            let (id, n) = match s {
                s if s < 60 => ("history-just-now", 0),
                s if s < 3600 => ("history-minutes-ago", s / 60),
                s if s < 86_400 => ("history-hours-ago", s / 3600),
                s => ("history-days-ago", s / 86_400),
            };
            self.t(id, &[("count", n.into())])
        };
        let rows: Vec<(String, u64, usize)> = versions
            .iter()
            .enumerate()
            .map(|(i, v)| (ago(v.saved), v.size, i))
            .collect();
        let title = self.t("history-title", &[("name", self.display_name().into())]);
        let (open_l, restore_l, empty_l) = (
            self.t("history-open", &[]),
            self.t("history-restore", &[]),
            self.t("history-empty", &[]),
        );
        let mut open = true;
        let mut action: Option<(usize, bool)> = None;
        let close_l = self.t("window-close", &[]);
        let (_, shown) = crate::floating::window(
            ctx,
            "text3-history",
            &title,
            crate::floating::INSPECTOR,
            &mut open,
            &close_l,
            true,
            |ui| {
                if rows.is_empty() {
                    ui.weak(empty_l);
                }
                egui::ScrollArea::vertical()
                    .max_height(320.0)
                    .show(ui, |ui| {
                        egui::Grid::new("history-grid")
                            .num_columns(3)
                            .striped(true)
                            .show(ui, |ui| {
                                for (when, size, i) in &rows {
                                    ui.label(when);
                                    ui.weak(format!("{size} B"));
                                    ui.horizontal(|ui| {
                                        if ui.small_button(&open_l).clicked() {
                                            action = Some((*i, false));
                                        }
                                        if ui.small_button(&restore_l).clicked() {
                                            action = Some((*i, true));
                                        }
                                    });
                                    ui.end_row();
                                }
                            });
                    });
            },
        );
        self.note_floating(Floating::History, shown);
        if !open {
            self.history_open = false;
            self.focus_active();
        }
        let Some((i, restore)) = action else { return };
        let Some(bytes) = versions.get(i).and_then(|v| v.read().ok()) else {
            return;
        };
        let enc = self.editor().encoding();
        let text =
            text3_io::decode_as(&bytes, enc).or_else(|_| text3_io::decode(&bytes).map(|(t, _)| t));
        let Ok(text) = text else {
            self.status = Some((self.t("history-unreadable", &[]), true));
            return;
        };
        if restore {
            // One undoable edit; the user decides whether to save.
            let len = self.editor().document().len_chars();
            self.editor_mut().replace_range(0..len, &text);
            self.editor_mut().select(0..0);
        } else {
            self.ws.new_tab();
            self.editor_mut().execute(Command::Insert(text));
            self.editor_mut().select(0..0);
        }
        self.history_open = false;
        self.focus_active();
    }
}
