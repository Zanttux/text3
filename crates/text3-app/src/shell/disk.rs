//! A file that another program changed while it was open (#1190): checked
//! when the window comes back and when a tab is activated, on a thread of
//! its own. A tab without unsaved changes takes the new text as one undo
//! step; one with them keeps them and is told.

use std::collections::HashSet;
use std::sync::mpsc;

use super::*;
use text3_app::diskcheck::{self, Done, Found, Job, Reload};
use text3_io::Fingerprint;

/// What the status bar says about the active tab's file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum DiskNotice {
    /// Other bytes than the tab's, which was not reloaded.
    Changed,
    Unreadable,
    Gone,
}

impl DiskNotice {
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Changed => "disk-changed",
            Self::Unreadable => "disk-unreadable",
            Self::Gone => "disk-gone",
        }
    }
}

struct Mark {
    notice: DiskNotice,
    /// The file as the tab knew it: a save, a reload or another name ends
    /// the notice.
    file: (std::path::PathBuf, Fingerprint),
    /// What was on disk, for [`DiskNotice::Changed`].
    found: Option<Fingerprint>,
}

#[derive(Default)]
pub(super) struct DiskState {
    marks: HashMap<TabId, Mark>,
    /// The version on disk the person kept their own over.
    kept: HashMap<TabId, Fingerprint>,
    wanted: HashSet<TabId>,
    out: HashSet<TabId>,
    channel: Option<(mpsc::Sender<Done>, mpsc::Receiver<Done>)>,
    /// The active tab and the window's focus last frame; `None` before the
    /// first, which checks nothing.
    seen: Option<(TabId, bool)>,
}

impl DiskState {
    /// A check is waiting or out.
    #[cfg(test)]
    pub(super) fn busy(&self) -> bool {
        !self.wanted.is_empty() || !self.out.is_empty()
    }
}

impl Shell {
    /// Once a frame, before the editor: take the answers, note what needs
    /// checking and send it.
    pub(super) fn poll_disk(&mut self, ctx: &egui::Context) {
        let active = self.ws.active().id;
        let focused = ctx.input(|i| i.focused);
        if let Some((tab, had_focus)) = self.disk.seen.replace((active, focused)) {
            if tab != active {
                self.disk.wanted.insert(active);
            }
            if focused && !had_focus {
                match &self.split {
                    Some(s) => self.disk.wanted.extend(s.panes().map(|p| p.tab)),
                    None => _ = self.disk.wanted.insert(active),
                }
            }
        }
        if self.disk.wanted.is_empty() && self.disk.out.is_empty() {
            return;
        }
        // Nothing is replaced under a dialog or a composition; what waits
        // is checked after it.
        let blocked = self.dialog.is_some()
            || self.quit_wait.is_some()
            || !self.open_floating().is_empty()
            || self.active_view(active).composing();
        while let Some(done) = self.disk.channel.as_ref().and_then(|c| c.1.try_recv().ok()) {
            self.disk.out.remove(&done.job.tab);
            if blocked {
                self.disk.wanted.insert(done.job.tab);
            } else {
                self.disk_answer(done);
            }
        }
        if !blocked {
            self.send_disk_checks();
        }
    }

    fn send_disk_checks(&mut self) {
        let out = &self.disk.out;
        let due: Vec<TabId> = self
            .disk
            .wanted
            .iter()
            .filter(|id| !out.contains(id))
            .copied()
            .collect();
        let mut jobs = Vec::new();
        for id in due {
            self.disk.wanted.remove(&id);
            // Tabs without a file: nothing to check, nor for a viewer.
            let Some(i) = self.ws.position(id) else {
                continue;
            };
            let tab = &self.ws.tabs()[i];
            let Some(file) = tab.editor.file().filter(|_| !tab.viewer) else {
                continue;
            };
            let doc = tab.editor.document();
            jobs.push(Job {
                tab: id,
                path: file.path.clone(),
                encoding: file.encoding,
                fingerprint: file.fingerprint().clone(),
                revision: doc.revision(),
                text: (!doc.is_dirty()).then(|| doc.rope().clone()),
                missing: tab.editor.is_missing(),
            });
        }
        if jobs.is_empty() {
            return;
        }
        let ids: Vec<TabId> = jobs.iter().map(|j| j.tab).collect();
        let channel = self.disk.channel.get_or_insert_with(mpsc::channel);
        let ctx = self.ctx.clone();
        if diskcheck::start(jobs, channel.0.clone(), move || ctx.request_repaint()) {
            self.disk.out.extend(ids);
        }
    }

    fn disk_answer(&mut self, Done { job, found }: Done) {
        let id = job.tab;
        let Some(i) = self.ws.position(id) else {
            return;
        };
        let Some(tab) = self.ws.tab_mut(i) else {
            return;
        };
        let same_file = tab
            .editor
            .file()
            .is_some_and(|f| f.path == job.path && *f.fingerprint() == job.fingerprint);
        if !same_file {
            // Saved or renamed meanwhile: look again.
            self.disk.wanted.insert(id);
            return;
        }
        let was_missing = tab.editor.is_missing();
        let dirty = tab.editor.document().is_dirty();
        match found {
            Found::Unsettled => return,
            Found::Same => {
                tab.editor.found(job.fingerprint);
                self.clear_disk_mark(id);
            }
            Found::Touched(fingerprint) => {
                tab.editor.found(fingerprint);
                self.clear_disk_mark(id);
            }
            Found::Reload(reload) => {
                tab.editor.found_changed();
                if dirty || tab.editor.document().revision() != job.revision {
                    self.disk.wanted.insert(id);
                } else {
                    self.disk.marks.remove(&id);
                    if self.apply_reload(i, reload) {
                        let name = self.name_of(&self.ws.tabs()[i].editor);
                        let msg = self.t("disk-reloaded", &[("name", name.into())]);
                        self.status = Some((msg, false));
                        // It may have been a checkout.
                        self.changes.refresh();
                    }
                }
            }
            Found::Differs(_) if !dirty => {
                tab.editor.found_changed();
                self.disk.wanted.insert(id);
            }
            Found::Differs(fingerprint) | Found::TooLarge(fingerprint) => {
                tab.editor.found_not_taken();
                if self
                    .disk
                    .kept
                    .get(&id)
                    .is_none_or(|k| !k.same_content(&fingerprint))
                {
                    self.set_disk_mark(id, DiskNotice::Changed, Some(fingerprint));
                } else {
                    self.disk.marks.remove(&id);
                }
            }
            Found::Unreadable => {
                tab.editor.found_not_taken();
                self.set_disk_mark(id, DiskNotice::Unreadable, None);
            }
            Found::Gone => {
                tab.editor.mark_missing();
                self.disk.marks.remove(&id);
                if !was_missing {
                    self.say_disk_notice(id, DiskNotice::Gone);
                }
            }
        }
        let back = was_missing
            && self
                .ws
                .position(id)
                .is_some_and(|i| !self.ws.tabs()[i].editor.is_missing());
        if back {
            self.auto_save.retry(id);
        }
    }

    fn clear_disk_mark(&mut self, id: TabId) {
        self.disk.marks.remove(&id);
        self.disk.kept.remove(&id);
    }

    fn set_disk_mark(&mut self, id: TabId, notice: DiskNotice, found: Option<Fingerprint>) {
        let Some(i) = self.ws.position(id) else {
            return;
        };
        let Some(file) = self.ws.tabs()[i].editor.file() else {
            return;
        };
        let file = (file.path.clone(), file.fingerprint().clone());
        let new = self.disk.marks.get(&id).is_none_or(|m| {
            m.notice != notice
                || m.file != file
                || m.found.as_ref().map(Fingerprint::content_hash)
                    != found.as_ref().map(Fingerprint::content_hash)
        });
        self.disk.marks.insert(
            id,
            Mark {
                notice,
                file,
                found,
            },
        );
        if new {
            self.say_disk_notice(id, notice);
        }
    }

    /// Without the status bar (distraction-free mode) a new state is told
    /// once; with it, the segment announces itself.
    fn say_disk_notice(&mut self, id: TabId, notice: DiskNotice) {
        if self.focus_mode.is_some() && self.ws.active().id == id {
            self.status = Some((self.t(notice.label(), &[]), true));
        }
    }

    pub(super) fn disk_notice(&self, id: TabId) -> Option<DiskNotice> {
        let tab = &self.ws.tabs()[self.ws.position(id)?];
        if tab.editor.is_missing() {
            return Some(DiskNotice::Gone);
        }
        let mark = self.disk.marks.get(&id)?;
        let file = tab.editor.file()?;
        (mark.file.0 == file.path && mark.file.1 == *file.fingerprint()).then_some(mark.notice)
    }

    /// Say nothing more about this version on disk. Saving still asks.
    pub(super) fn keep_my_version(&mut self, id: TabId) {
        if let Some(found) = self.disk.marks.remove(&id).and_then(|m| m.found) {
            self.disk.kept.insert(id, found);
        }
    }

    /// Put the file's text into tab `i`; false when nothing changed.
    pub(super) fn apply_reload(&mut self, i: usize, reload: Reload) -> bool {
        let Some(tab) = self.ws.tab_mut(i) else {
            return false;
        };
        let id = tab.id;
        let marked = tab.marks.lines(tab.editor.document());
        let done = tab.editor.reload(reload);
        let changed = match &done {
            Some(Some(moved)) => {
                tab.marks
                    .set_lines(tab.editor.document(), &moved.apply(&marked));
                true
            }
            _ => false,
        };
        if done.is_some() {
            self.clear_disk_mark(id);
            self.auto_save.retry(id);
        }
        if changed {
            // Its indentation is guessed again.
            self.tab_indent.remove(&id);
            self.indent_converts.remove(&id);
        }
        done.is_some()
    }
}
