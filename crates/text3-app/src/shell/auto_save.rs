//! Save files automatically (#1138): a named file is saved when its tab or
//! the window is left and after a short pause in typing. Only over the
//! version the tab was read from or saved as: what changed or went on the
//! disk is left alone, without a dialog. The tab's mark and the status bar
//! then say why, and an ordinary Save asks as ever.

use super::*;
use std::hash::{Hash as _, Hasher as _};
use text3_core::Revision;
use text3_io::{Fingerprint, SaveError};

/// The pause in typing after which a changed file is saved, in seconds.
pub(super) const PAUSE: f64 = 2.0;
/// Larger texts are saved only when their tab or the window is left: the
/// window stands still while they are written.
pub(super) const IDLE_BYTES: usize = 10 * 1024 * 1024;
/// At most one automatic version of a file in local history in this time.
pub(super) const HISTORY_PAUSE: f64 = 600.0;

/// Why a file was not saved.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Reason {
    Changed,
    Missing,
    ReadOnly,
    DiskFull,
    Permission,
    Encoding(TextEncoding),
    Other(String),
}

impl Reason {
    fn of(e: &SaveError, encoding: TextEncoding) -> Self {
        use std::io::ErrorKind as K;
        match e {
            SaveError::ExternalChange { .. } => Self::Changed,
            SaveError::ReadOnly { .. } => Self::ReadOnly,
            SaveError::Unencodable { .. } => Self::Encoding(encoding),
            SaveError::Io { source, .. } => match source.kind() {
                K::StorageFull | K::QuotaExceeded => Self::DiskFull,
                K::PermissionDenied => Self::Permission,
                K::ReadOnlyFilesystem => Self::ReadOnly,
                _ => Self::Other(source.to_string()),
            },
        }
    }

    /// Only the person can settle it: not tried again until they have.
    fn stays(&self) -> bool {
        matches!(self, Self::Changed | Self::Missing)
    }
}

struct Refusal {
    why: Reason,
    /// The file as the tab knew it: an ordinary save, a reload or another
    /// name changes it.
    file: (std::path::PathBuf, Fingerprint),
}

struct Watch {
    seen: Revision,
    /// When its pause is over.
    due: Option<f64>,
    refused: Option<Refusal>,
}

/// The last automatic save of a file.
struct Written {
    /// Its bytes, hashed.
    text: u64,
    at: f64,
    /// When local history last kept an automatic version.
    kept: f64,
}

#[derive(Default)]
pub(super) struct AutoSave {
    tabs: HashMap<TabId, Watch>,
    active: Option<TabId>,
    focused: bool,
    written: HashMap<std::path::PathBuf, Written>,
}

fn hash(bytes: &[u8]) -> u64 {
    let mut h = std::hash::DefaultHasher::new();
    bytes.hash(&mut h);
    h.finish()
}

impl AutoSave {
    /// Try tab `id` again: what refused it is over.
    pub(super) fn retry(&mut self, id: TabId) {
        if let Some(w) = self.tabs.get_mut(&id) {
            w.refused = None;
        }
    }

    /// What local history keeps of a save of `path`: of automatic saves
    /// only one in [`HISTORY_PAUSE`], and also the last one of a row of
    /// them, once it has stayed on the disk that long. Any other text that
    /// was replaced always is.
    pub(super) fn thin_history(
        &mut self,
        path: &Path,
        saved: &mut text3_app::editor::SavedBytes,
        automatic: bool,
        now: f64,
    ) {
        let last = self.written.get(path);
        if !automatic && last.is_none() {
            return;
        }
        if let (Some(last), Some(before)) = (last, &saved.before)
            && now - last.at < HISTORY_PAUSE
            && last.text == hash(before)
        {
            saved.before = None;
        }
        if !automatic {
            return;
        }
        let Some(text) = saved.after.as_deref().map(hash) else {
            return;
        };
        let recent = last.map(|w| w.kept).filter(|at| now - at < HISTORY_PAUSE);
        if recent.is_some() {
            saved.after = None;
        }
        let kept = recent.unwrap_or(now);
        self.written.insert(
            path.to_owned(),
            Written {
                text,
                at: now,
                kept,
            },
        );
    }
}

impl Shell {
    /// Once a frame, after the editor: save what was left, or whose pause
    /// is over. The window is woken once, for the pause that ends next.
    pub(super) fn poll_auto_save(&mut self, ctx: &egui::Context) {
        if !self.settings.auto_save {
            if self.auto_save.active.take().is_some() {
                self.auto_save.tabs.clear();
            }
            return;
        }
        let (now, focused) = ctx.input(|i| (i.time, i.focused));
        let tabs = self.ws.tabs();
        let state = &mut self.auto_save;
        state.tabs.retain(|id, _| tabs.iter().any(|t| t.id == *id));
        for t in tabs {
            let doc = t.editor.document();
            let seen = doc.revision();
            // A tab first seen: its changes, if any, are older.
            let w = state.tabs.entry(t.id).or_insert(Watch {
                seen,
                due: None,
                refused: None,
            });
            if w.seen != seen {
                w.seen = seen;
                if doc.rope().len_bytes() <= IDLE_BYTES {
                    w.due = Some(now + PAUSE);
                }
            }
            if !doc.is_dirty() {
                w.due = None;
                w.refused = None;
            }
        }
        let active = self.ws.active().id;
        let left_tab = state.active.replace(active).filter(|&t| t != active);
        let left_window = std::mem::replace(&mut state.focused, focused) && !focused;
        for (&id, w) in &mut state.tabs {
            if left_window || left_tab == Some(id) {
                w.due = Some(now);
            }
        }
        if self.dialog.is_some()
            || self.quit_wait.is_some()
            || !self.open_floating().is_empty()
            || self.active_view(active).composing()
        {
            // What is due is saved after it.
            return;
        }
        let ids: Vec<TabId> = self.ws.tabs().iter().map(|t| t.id).collect();
        for id in ids {
            // Tried or not (a tab without a file): not due in every frame.
            let due = self
                .auto_save
                .tabs
                .get_mut(&id)
                .is_some_and(|w| w.due.take_if(|at| *at <= now).is_some());
            if due
                && let Some(i) = self.ws.position(id)
                && self.ws.tabs()[i].editor.document().is_dirty()
            {
                self.auto_save_tab(i);
                // The tab's mark was drawn before this.
                ctx.request_repaint();
            }
        }
        let next = self.auto_save.tabs.values().filter_map(|w| w.due);
        if let Some(at) = next.min_by(f64::total_cmp) {
            let wait = std::time::Duration::from_secs_f64((at - now).max(0.0));
            ctx.request_repaint_after(wait);
        }
    }

    /// The window is being closed: save every changed file that can be.
    pub(super) fn auto_save_all(&mut self) {
        for i in 0..self.ws.tabs().len() {
            self.auto_save_tab(i);
        }
    }

    /// Save the changed file of tab `i` if that needs no question. False:
    /// it is unsaved still.
    pub(super) fn auto_save_tab(&mut self, i: usize) -> bool {
        let Some(tab) = self.ws.tab_mut(i) else {
            return false;
        };
        let (id, ed) = (tab.id, &mut tab.editor);
        if !ed.document().is_dirty() {
            return true;
        }
        let Some(file) = ed.file().map(|f| (f.path.clone(), f.fingerprint().clone())) else {
            return false;
        };
        if !self.settings.auto_save || tab.viewer || ed.document().is_read_only() {
            return false;
        }
        let watch = self.auto_save.tabs.entry(id).or_insert(Watch {
            seen: ed.document().revision(),
            due: None,
            refused: None,
        });
        watch.due = None;
        if let Some(r) = &watch.refused
            && r.why.stays()
            && r.file == file
        {
            return false;
        }
        let why = if ed.is_missing() {
            Reason::Missing
        } else if ed.reload_undone() {
            // Over the other program's version only on an explicit Save.
            Reason::Changed
        } else {
            match ed.save() {
                SaveOutcome::Saved => {
                    watch.refused = None;
                    self.record_history(i, true);
                    self.cut_saved(i);
                    self.changes.refresh();
                    self.user_language_saved(&file.0, false);
                    self.theme_file_saved(&file.0, false);
                    return true;
                }
                SaveOutcome::NeedsPath => return false,
                SaveOutcome::Conflict => match std::fs::metadata(&file.0) {
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => Reason::Missing,
                    _ => Reason::Changed,
                },
                SaveOutcome::ReadOnly => Reason::ReadOnly,
                SaveOutcome::Failed(e) => Reason::of(&e, ed.encoding()),
            }
        };
        let new = watch.refused.as_ref().is_none_or(|r| r.why != why);
        watch.refused = Some(Refusal { why, file });
        // Without the status bar it is told once.
        if new && self.focus_mode.is_some() && self.ws.active().id == id {
            self.status = self.auto_save_refused(id).map(|why| (why, true));
        }
        false
    }

    /// Why tab `id`, with unsaved changes, was not saved automatically.
    pub(super) fn auto_save_refused(&self, id: TabId) -> Option<String> {
        let r = self.auto_save.tabs.get(&id)?.refused.as_ref()?;
        let editor = &self.ws.tabs()[self.ws.position(id)?].editor;
        if !editor.document().is_dirty() {
            return None;
        }
        let reason = match &r.why {
            Reason::Changed => self.t("auto-save-changed", &[]),
            Reason::Missing => self.t("auto-save-missing", &[]),
            Reason::ReadOnly => self.t("auto-save-read-only", &[]),
            Reason::DiskFull => self.t("auto-save-disk-full", &[]),
            Reason::Permission => self.t("auto-save-permission", &[]),
            Reason::Encoding(e) => self.t("auto-save-encoding", &[("encoding", e.name().into())]),
            Reason::Other(why) => why.clone(),
        };
        Some(self.t("auto-save-refused", &[("reason", reason.into())]))
    }
}
