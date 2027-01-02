//! Saves cut short by a crash (#1245): looked for after the first frame,
//! asked about one at a time.

use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use text3_app::cutsave;
use text3_io::{CutReport, CutSave, CutState, Fingerprint, cut_saves};

use super::extension_install::Confirmation;
use super::*;

/// The longest old text opened: a longer one could not be kept as unsaved
/// text.
const MAX_OLD: usize = text3_io::recovery::MAX_TEXT;

/// How long a dialog that came up by itself must be left alone, in seconds,
/// before its button that loses something works: a double click or typing
/// aimed elsewhere does not reach it.
const GUARD_FOR: f64 = 0.7;

/// How long the notice about a restored tab's changed file waits for the
/// look, in seconds.
const HOLD_AT_MOST: f64 = 5.0;

/// What looks for the saves cut short.
pub(super) type Look = fn(&Path) -> Vec<CutSave>;

/// A file's length and modification time; `None` when it is not there.
type Stamp = Option<(u64, Option<SystemTime>)>;

fn stamp(path: &Path) -> Stamp {
    let meta = std::fs::metadata(path).ok()?;
    Some((meta.len(), meta.modified().ok()))
}

/// A save that was cut short and not yet answered. Its record stays locked,
/// so no other instance asks about it too.
struct Asked {
    save: CutSave,
    /// Its old text can be opened.
    readable: bool,
    /// The file as it was found.
    found: Stamp,
}

/// A restored tab whose file differs from what its text was based on.
#[derive(Clone)]
struct Differs {
    tab: TabId,
    /// The disk state its text is based on.
    base: Option<Fingerprint>,
}

/// One whose file had a save cut short.
struct Cut {
    differs: Differs,
    path: PathBuf,
    found: Stamp,
}

/// A reported save and a tab holding the newer text for its file, whose save
/// ends the report.
struct Heir {
    tab: TabId,
    path: PathBuf,
    report: CutReport,
    /// The dialog about it has been shown.
    shown: bool,
}

/// Whether both name the same file.
fn same_file(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => a == b,
    }
}

/// Since when the dialog has been left alone, until its button works.
struct Wait {
    since: f64,
    over: bool,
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
    /// Restored tabs whose file differs: told of once it is known whether a
    /// save was cut short.
    held: Vec<Differs>,
    /// When to tell of them without knowing.
    give_up: Option<f64>,
    /// A restored tab to show the conflict dialog for, after the others.
    conflict: Option<Differs>,
    /// Those of `held` whose file had a save cut short.
    cut: Vec<Cut>,
    /// For the dialog shown now.
    wait: Option<Wait>,
    /// The conflict dialog came up by itself, not from a save.
    late: bool,
    heirs: Vec<Heir>,
    #[cfg(test)]
    pub(super) look: Option<Look>,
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

    /// The dialog is over.
    pub(super) fn cut_closed(&mut self) {
        self.cut.late = false;
    }

    /// The user's own save raised the conflict dialog.
    pub(super) fn cut_own_conflict(&mut self) {
        self.cut.late = false;
        self.cut_wording_check();
    }

    /// Whether a restored tab's notice waits for the look.
    pub(super) fn hold_for_cut_saves(&mut self, id: TabId) -> bool {
        let hold = !self.cut.started && self.cut_folder().is_some();
        if hold && let Some(i) = self.ws.position(id) {
            let base = self.ws.tabs()[i].editor.recovery_base();
            self.cut.held.push(Differs { tab: id, base });
        }
        hold
    }

    /// Whether the file of tab `id` still differs from its restored text
    /// because a save was cut short: not another program's doing.
    pub(super) fn cut_conflict(&self, id: TabId) -> bool {
        self.cut.cut.iter().any(|cut| {
            cut.differs.tab == id
                && self.still_as_restored(&cut.differs)
                && stamp(&cut.path) == cut.found
        })
    }

    /// Before the conflict dialog for the active tab: a file written since the
    /// look is another program's again, in the status text too.
    pub(super) fn cut_wording_check(&mut self) {
        let id = self.ws.active().id;
        if self.cut_conflict(id) || !self.cut.cut.iter().any(|c| c.differs.tab == id) {
            return;
        }
        self.cut.cut.retain(|c| c.differs.tab != id);
        let name = self.display_name();
        let cut = self.t("save-cut-conflict-body", &[]);
        let usual = self.t("status-restored-changed", &[("name", name.into())]);
        if let Some((said, true)) = &mut self.status {
            *said = said.replace(&cut, &usual);
        }
    }

    /// Nothing has saved, reverted or taken the file since the tab was
    /// restored.
    fn still_as_restored(&self, differs: &Differs) -> bool {
        self.ws.position(differs.tab).is_some_and(|i| {
            let editor = &self.ws.tabs()[i].editor;
            editor.has_unkept_text() && editor.recovery_base() == differs.base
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
                    self.find_heirs();
                    self.tell_held();
                }
                Err(TryRecvError::Disconnected) => {
                    self.cut.scan = None;
                    self.tell_held();
                }
                Err(TryRecvError::Empty) => self.wait_for_look(ctx),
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
            self.start_afresh(ctx);
            ctx.request_repaint();
        } else if let Some(differs) = self.cut.conflict.take()
            && self.still_as_restored(&differs)
            && let Some(i) = self.ws.position(differs.tab)
        {
            self.ws.activate(i);
            self.cut_wording_check();
            self.dialog = Some(Dialog::Conflict);
            self.cut.late = true;
            self.start_afresh(ctx);
            ctx.request_repaint();
        }
    }

    /// A dialog that came up by itself: its default button focused, the
    /// guarded one waiting.
    fn start_afresh(&mut self, ctx: &egui::Context) {
        self.cut.wait = None;
        ctx.data_mut(|d| d.remove::<bool>(super::dialogs::focus_key()));
    }

    /// For each reported save, the tabs brought back with newer text for its
    /// file.
    fn find_heirs(&mut self) {
        for asked in &self.cut.queue {
            let path = &asked.save.path;
            let tabs = self.ws.tabs().iter().filter(|t| {
                t.editor.holds_recovered_text()
                    && t.editor.file().is_some_and(|f| same_file(&f.path, path))
            });
            self.cut.heirs.extend(tabs.map(|t| Heir {
                tab: t.id,
                path: path.clone(),
                report: asked.save.report(),
                shown: false,
            }));
        }
    }

    /// Tab `i` was saved: if it holds the newer text for a file whose save cut
    /// short has been asked about, and that file is where it went, the report
    /// is over. The copy stays.
    pub(super) fn cut_saved(&mut self, i: usize) {
        let tab = &self.ws.tabs()[i];
        let Some(file) = tab.editor.file() else {
            return;
        };
        if !tab.editor.holds_recovered_text() {
            return;
        }
        let over: Vec<CutReport> = self
            .cut
            .heirs
            .iter()
            .filter(|h| h.tab == tab.id && h.shown && same_file(&h.path, &file.path))
            .map(|h| h.report.clone())
            .collect();
        for report in over {
            // Not asked again, and its lock let go.
            self.cut.queue.retain(|a| a.save.report() != report);
            self.cut.heirs.retain(|h| h.report != report);
            if let Err(e) = report.end() {
                // Another instance asks about it: it is told of again.
                eprintln!("text3: a save cut short is still recorded: {e}");
            }
        }
    }

    /// A look that takes too long, on a dead network share, does not keep the
    /// notices back.
    fn wait_for_look(&mut self, ctx: &egui::Context) {
        let Some(until) = self.cut.give_up else {
            return;
        };
        let left = until - ctx.input(|i| i.time);
        if left > 0.0 {
            ctx.request_repaint_after(Duration::from_secs_f64(left));
        } else {
            self.cut.give_up = None;
            self.tell_held();
        }
    }

    fn start_cut_scan(&mut self, folder: PathBuf, ctx: &egui::Context) {
        /// Wakes the window when dropped, also by a panic.
        struct Wake(egui::Context, bool);
        impl Drop for Wake {
            fn drop(&mut self) {
                if self.1 {
                    self.0.request_repaint();
                }
            }
        }
        let (tx, rx) = channel();
        let wake = Wake(ctx.clone(), !self.cut.held.is_empty());
        let look: Look = cut_saves;
        #[cfg(test)]
        let look = self.cut.look.unwrap_or(look);
        let spawned = std::thread::Builder::new()
            .name("text3-cut-saves".into())
            .spawn(move || {
                // Dropped in reverse order: the channel closes, then the
                // window wakes.
                let mut wake = wake;
                let tx = tx;
                let found: Vec<Asked> = look(&folder)
                    .into_iter()
                    .map(|save| Asked {
                        readable: read(&save).is_some(),
                        found: stamp(&save.path),
                        save,
                    })
                    .collect();
                wake.1 |= !found.is_empty();
                let _ = tx.send(found);
                drop(tx);
                drop(wake);
                // Nobody waits for this: what a crash left half written, of
                // backups and, in the folder above, of snapshots (#1311).
                for folder in folder.ancestors().take(2) {
                    text3_io::remove_old_temporaries(folder);
                }
            });
        match spawned {
            Ok(_) => {
                self.cut.scan = Some(rx);
                if !self.cut.held.is_empty() {
                    self.cut.give_up = Some(ctx.input(|i| i.time) + HOLD_AT_MOST);
                    self.wait_for_look(ctx);
                }
            }
            Err(e) => {
                eprintln!("text3: saves cut short were not looked for: {e}");
                self.tell_held();
            }
        }
    }

    /// The notices held back, now that the cut saves are known or will not be
    /// waited for.
    fn tell_held(&mut self) {
        let held = std::mem::take(&mut self.cut.held);
        let mut messages = Vec::new();
        for differs in held {
            let Some(i) = self.ws.position(differs.tab) else {
                continue;
            };
            let cut = self.cut.queue.iter().find(|a| {
                self.ws.position_of(&a.save.path) == Some(i) && stamp(&a.save.path) == a.found
            });
            if let Some(asked) = cut {
                let cut = Cut {
                    differs: differs.clone(),
                    path: asked.save.path.clone(),
                    found: asked.found,
                };
                messages.push(self.t("save-cut-conflict-body", &[]));
                self.cut.cut.push(cut);
            } else {
                let name = self.name_of(&self.ws.tabs()[i].editor);
                messages.push(self.t("status-restored-changed", &[("name", name.into())]));
            }
            if self.cut.conflict.is_none() {
                self.cut.conflict = Some(differs);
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

    /// Call every frame the dialog about a cut save is shown.
    pub(super) fn cut_shown(&mut self) {
        let Some(report) = self.cut.queue.front().map(|a| a.save.report()) else {
            return;
        };
        for heir in &mut self.cut.heirs {
            heir.shown |= heir.report == report;
        }
    }

    /// Whether the guarded button of the dialog shown works: at once in one
    /// the user's own save raised. Call every frame it is shown. A key or a
    /// click before then starts the wait again.
    pub(super) fn cut_guard_over(&mut self, ctx: &egui::Context, dialog: &Dialog) -> bool {
        use egui::Event;
        match dialog {
            Dialog::CutSave => {}
            Dialog::Conflict if self.cut.late => {}
            _ => return true,
        }
        // As they came in: shortcuts and buttons consume the others.
        let (now, pressed) = ctx.input(|i| {
            let press = |e: &Event| {
                matches!(
                    e,
                    Event::Key { pressed: true, .. }
                        | Event::PointerButton { pressed: true, .. }
                        | Event::Text(_)
                        | Event::Copy
                        | Event::Cut
                        | Event::Paste(_)
                )
            };
            (i.time, i.raw.events.iter().any(press))
        });
        let wait = self.cut.wait.get_or_insert(Wait {
            since: now,
            over: false,
        });
        if !wait.over {
            if pressed {
                wait.since = now;
            }
            let left = GUARD_FOR - (now - wait.since);
            if left > 0.0 {
                ctx.request_repaint_after(Duration::from_secs_f64(left));
            } else {
                wait.over = true;
            }
        }
        wait.over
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
