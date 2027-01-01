//! Saves cut short by a crash (#1245): looked for after the first frame,
//! asked about one at a time.

use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::time::UNIX_EPOCH;

use text3_app::cutsave;
use text3_io::{CutSave, CutState, Fingerprint, cut_saves};

use super::extension_install::Confirmation;
use super::*;

/// The longest old text opened: a longer one could not be kept as unsaved
/// text.
const MAX_OLD: usize = text3_io::recovery::MAX_TEXT;

/// A save that was cut short and not yet answered. Its record stays locked,
/// so no other instance asks about it too.
struct Asked {
    save: CutSave,
    /// Its old text can be opened.
    readable: bool,
}

fn read(save: &CutSave) -> Option<(String, TextEncoding)> {
    let bytes = save.read_old().ok()?;
    cutsave::old_text(&bytes, save.encoding, MAX_OLD)
}

#[derive(Default)]
pub(super) struct CutSaves {
    /// The look has been made, or there is none to make.
    pub(super) started: bool,
    scan: Option<Receiver<Vec<Asked>>>,
    /// Newest first; the front one is the one asked about.
    queue: VecDeque<Asked>,
    /// Restored tabs whose file differs, with the disk state their text is
    /// based on: told of once it is known whether a save was cut short.
    held: Vec<(TabId, Option<Fingerprint>)>,
    /// A restored tab to show the conflict dialog for, after the others.
    conflict: Option<(TabId, Option<Fingerprint>)>,
    /// Those of `held` whose file had a save cut short.
    cut: Vec<(TabId, Option<Fingerprint>)>,
}

#[cfg(test)]
impl CutSaves {
    pub(super) fn scanning(&self) -> bool {
        self.scan.is_some()
    }

    pub(super) fn set_readable(&mut self, readable: bool) {
        if let Some(asked) = self.queue.front_mut() {
            asked.readable = readable;
        }
    }
}

impl Shell {
    /// Where to look. Not for another program's window (#1131), which
    /// leaves earlier runs alone.
    fn cut_folder(&self) -> Option<PathBuf> {
        self.ws.save_backups().filter(|_| !self.terminal.waited_for)
    }

    /// Whether a restored tab's notice waits for the look.
    pub(super) fn hold_for_cut_saves(&mut self, id: TabId) -> bool {
        let hold = !self.cut.started && self.cut_folder().is_some();
        if hold && let Some(i) = self.ws.position(id) {
            let base = self.ws.tabs()[i].editor.recovery_base();
            self.cut.held.push((id, base));
        }
        hold
    }

    /// Whether the file of tab `id` still differs from its restored text
    /// because a save was cut short: not another program's doing.
    pub(super) fn cut_conflict(&self, id: TabId) -> bool {
        self.cut
            .cut
            .iter()
            .any(|entry| self.still_as_restored(entry) && entry.0 == id)
    }

    /// Nothing has saved, reverted or taken the file since the tab was
    /// restored.
    fn still_as_restored(&self, (id, base): &(TabId, Option<Fingerprint>)) -> bool {
        self.ws.position(*id).is_some_and(|i| {
            let editor = &self.ws.tabs()[i].editor;
            editor.has_unkept_text() && editor.recovery_base() == *base
        })
    }

    /// Call every frame: start the look after the first one, take what it
    /// found and ask about it when nothing else is being asked.
    pub(super) fn cut_saves_frame(&mut self, ctx: &egui::Context) {
        if !self.cut.started {
            let folder = self.cut_folder();
            if ctx.cumulative_frame_nr() == 0 {
                // An idle window may never draw a second frame by itself.
                if folder.is_some() {
                    ctx.request_repaint();
                }
                return;
            }
            self.cut.started = true;
            if let Some(folder) = folder {
                self.start_cut_scan(folder, ctx);
            }
        }
        if let Some(scan) = &self.cut.scan {
            match scan.try_recv() {
                Ok(found) => {
                    self.cut.queue = found.into();
                    self.cut.scan = None;
                    self.tell_held();
                }
                Err(TryRecvError::Disconnected) => {
                    self.cut.scan = None;
                    self.tell_held();
                }
                Err(TryRecvError::Empty) => {}
            }
        }
        let busy = self.dialog.is_some()
            || self.encoding_pick.is_some()
            || self.palette.open
            || self.quit_wait.is_some()
            || self.quit_recorded;
        if busy {
            return;
        }
        if !self.cut.queue.is_empty() {
            self.dialog = Some(Dialog::CutSave);
            ctx.request_repaint();
        } else if let Some(entry) = self.cut.conflict.take()
            && self.still_as_restored(&entry)
            && let Some(i) = self.ws.position(entry.0)
        {
            self.ws.activate(i);
            self.dialog = Some(Dialog::Conflict);
            ctx.request_repaint();
        }
    }

    fn start_cut_scan(&mut self, folder: PathBuf, ctx: &egui::Context) {
        let (tx, rx) = channel();
        let wake = ctx.clone();
        let notes = !self.cut.held.is_empty();
        let spawned = std::thread::Builder::new()
            .name("text3-cut-saves".into())
            .spawn(move || {
                let found: Vec<Asked> = cut_saves(&folder)
                    .into_iter()
                    .map(|save| Asked {
                        readable: read(&save).is_some(),
                        save,
                    })
                    .collect();
                let wake_up = notes || !found.is_empty();
                if tx.send(found).is_ok() && wake_up {
                    wake.request_repaint();
                }
            });
        match spawned {
            Ok(_) => self.cut.scan = Some(rx),
            Err(e) => {
                eprintln!("text3: saves cut short were not looked for: {e}");
                self.tell_held();
            }
        }
    }

    /// The notices held back, now that the cut saves are known.
    fn tell_held(&mut self) {
        let held = std::mem::take(&mut self.cut.held);
        let mut messages = Vec::new();
        for entry in held {
            let Some(i) = self.ws.position(entry.0) else {
                continue;
            };
            let cut = self
                .cut
                .queue
                .iter()
                .any(|a| self.ws.position_of(&a.save.path) == Some(i));
            if cut {
                messages.push(self.t("save-cut-conflict-body", &[]));
                self.cut.cut.push(entry.clone());
            } else {
                let name = self.name_of(&self.ws.tabs()[i].editor);
                messages.push(self.t("status-restored-changed", &[("name", name.into())]));
            }
            if self.cut.conflict.is_none() {
                self.cut.conflict = Some(entry);
            }
        }
        if !messages.is_empty() {
            // After what is already said of other restored tabs.
            if let Some((said, true)) = &self.status {
                messages.insert(0, said.clone());
            }
            self.status = Some((messages.join(" "), true));
        }
    }

    /// The dialog about the front one. `button` is the main one.
    pub(super) fn cut_dialog(&self) -> Option<(Confirmation, bool)> {
        let asked = self.cut.queue.front()?;
        let save = &asked.save;
        let name = file_label(&save.path);
        let state = match save.state {
            CutState::Incomplete => "save-cut-incomplete",
            CutState::Missing => "save-cut-missing",
            CutState::Unreadable => "save-cut-unchecked",
        };
        let mut lines = vec![(self.t(state, &[]), false)];
        if asked.readable {
            let secs = save
                .saved
                .duration_since(UNIX_EPOCH)
                .map_or(0, |d| d.as_secs() as i64);
            let local = secs + i64::from(text3_platform::local_utc_offset(secs));
            let date = cutsave::date_time(&self.l10n.locale(), local);
            lines.push((self.t("save-cut-kept", &[("date", date.into())]), false));
        } else {
            lines.push((self.t("save-cut-bad-copy", &[]), false));
            lines.push((save.backup().display().to_string(), true));
        }
        if self.ws.has_restored_work(&save.path) {
            lines.push((self.t("save-cut-newer", &[]), false));
        }
        lines.push((save.path.display().to_string(), true));
        lines.push((self.t("save-cut-stays", &[]), false));
        let confirmation = Confirmation {
            title: self.t("save-cut-title", &[("name", name.into())]),
            lines,
            button: self.t("save-cut-open", &[]),
        };
        Some((confirmation, asked.readable))
    }

    /// Open Old Text: a new unsaved tab without a path. The file and the
    /// copy stay as they are.
    pub(super) fn cut_open(&mut self) {
        let Some(asked) = self.cut.queue.front_mut() else {
            return;
        };
        let Some((text, encoding)) = read(&asked.save) else {
            // Gone since it was looked at: ask again, saying so.
            asked.readable = false;
            return;
        };
        let name = file_label(&asked.save.path);
        self.cut.queue.pop_front();
        let name = cutsave::old_name(&name, |stem| {
            // No bidi isolation marks in a file name.
            self.t("save-cut-tab", &[("name", stem.to_owned().into())])
                .replace(['\u{2068}', '\u{2069}'], "")
        });
        let i = self.ws.open_unsaved(&text3_io::recovery::Snapshot {
            path: None,
            encoding,
            text,
            base: None,
        });
        if let Some(tab) = self.ws.tab_mut(i) {
            tab.editor.set_untitled_name(name);
        }
        self.focus_active();
    }

    /// Delete Old Text: the only thing that removes the copy.
    pub(super) fn cut_delete(&mut self) {
        let Some(asked) = self.cut.queue.pop_front() else {
            return;
        };
        let backup = asked.save.backup().display().to_string();
        if let Err(e) = asked.save.delete() {
            // The record may be gone already: say where the copy is.
            let reason = format!("{e}\n{backup}");
            let msg = self.t("save-cut-delete-failed", &[("reason", reason.into())]);
            self.dialog = Some(Dialog::Error(msg));
        }
    }

    /// Later: nothing changes, and the next start asks again.
    pub(super) fn cut_later(&mut self) {
        self.cut.queue.pop_front();
    }

    /// Quitting counts as Later for every one.
    pub(super) fn cut_quit(&mut self) {
        if matches!(self.dialog, Some(Dialog::CutSave)) {
            self.dialog = None;
            self.cut.queue.clear();
        }
    }
}
