//! Open documents in one window: tabs, the active tab, recently closed
//! files and each tab's crash-recovery checkpoints. No GUI types.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use text3_core::Revision;
use text3_io::LoadError;
use text3_io::recovery::{Entry, MAX_TEXT, RecoveryStore};

use crate::Editor;
use crate::editor::Restored;
use crate::panes::Panes;
use crate::recovery::{KeepError, Recovery, SentWrite};
use crate::session::{Session, SessionTab};

/// Stable identity of a tab for the lifetime of the process.
pub type TabId = u64;

#[derive(Debug)]
pub struct Tab {
    pub id: TabId,
    pub editor: Editor,
    /// Pinned tabs stay together at the front of the tab bar.
    pub pinned: bool,
    /// A log viewer or comparison (#187): the shell draws it; its editor
    /// stays empty and it is never saved, kept or recovered.
    pub viewer: bool,
    /// Bookmarked lines, following edits.
    pub marks: crate::linemarks::LineMarks,
    recovery: Option<Recovery>,
    /// The snapshot this tab was restored from, now copied under its own
    /// id; a session written before the restart still names it.
    adopted: Option<String>,
}

impl Tab {
    /// The id of this tab's recovery snapshot (`None` without a store).
    pub fn recovery_id(&self) -> Option<&str> {
        self.recovery.as_ref().map(Recovery::id)
    }

    /// Whether `id` names this tab's snapshot, now or before the restart.
    fn has_snapshot(&self, id: &str) -> bool {
        self.recovery_id() == Some(id) || self.adopted.as_deref() == Some(id)
    }
}

/// What [`Workspace::hot_exit`] did with the tabs that have unsaved changes.
#[derive(Debug, Default)]
pub struct HotExit {
    /// Written to the recovery store, at that revision: they come back at
    /// the next start (unless edited after).
    pub kept: Vec<(TabId, Revision)>,
    /// Not written; the user must be asked about these.
    pub failed: Vec<(TabId, KeepError)>,
}

/// Hot exit's writes, sent and not all confirmed yet
/// ([`Workspace::hot_exit_start`], #604).
#[derive(Debug)]
pub struct PendingHotExit {
    deadline: Instant,
    waiting: Vec<(TabId, SentWrite)>,
    out: HotExit,
}

impl PendingHotExit {
    fn done(&mut self, id: TabId, result: Result<Revision, KeepError>) {
        match result {
            Ok(revision) => self.out.kept.push((id, revision)),
            Err(e) => self.out.failed.push((id, e)),
        }
    }

    /// Whether writes are still out.
    pub fn is_waiting(&self) -> bool {
        !self.waiting.is_empty()
    }

    /// What was kept and what was not; final once nothing is waiting.
    pub fn result(self) -> HotExit {
        self.out
    }
}

/// Files named at start-up, loaded on a thread of their own while the
/// window and its renderer are made (#312); [`Workspace::open_preloaded`]
/// adds them as [`Workspace::open`] would have opened them.
#[derive(Debug)]
pub struct Preload {
    paths: Vec<PathBuf>,
    job: Option<std::thread::JoinHandle<Vec<Result<Editor, LoadError>>>>,
}

impl Preload {
    /// Start loading `paths` in order. Without a thread they are loaded
    /// when added. The Mac App Store build (`sandboxed`) loads them there
    /// too: its access to remembered files comes back
    /// (`bookmarks::restore`) only after this, before they are added.
    pub fn start(paths: Vec<PathBuf>, sandboxed: bool) -> Self {
        let job = if !Self::on_thread(&paths, sandboxed) {
            None
        } else {
            let todo = paths.clone();
            std::thread::Builder::new()
                .name("text3-open".into())
                .spawn(move || todo.iter().map(|p| Editor::open(p)).collect())
                .ok()
        };
        Self { paths, job }
    }

    /// Whether `paths` load on a thread of their own.
    fn on_thread(paths: &[PathBuf], sandboxed: bool) -> bool {
        !paths.is_empty() && !sandboxed
    }
}

#[derive(Debug)]
pub struct Workspace {
    tabs: Vec<Tab>,
    active: usize,
    /// Paths of closed tabs, most recent last.
    closed: Vec<PathBuf>,
    store: Option<RecoveryStore>,
    next_id: TabId,
    /// Restored tabs whose file changed or vanished (see [`Restored`]).
    restore_notes: Vec<(TabId, Restored)>,
    /// Other instances running at start-up (sharing the recovery folder).
    others: usize,
    /// Every tab, also one added later, takes no edits (#604).
    read_only: bool,
}

const CLOSED_HISTORY: usize = 20;
/// How long startup waits to copy a restored snapshot under its new id.
const ADOPT_WAIT: Duration = Duration::from_secs(10);

impl Workspace {
    /// An empty workspace with one untitled tab.
    pub fn new(store: Option<RecoveryStore>) -> Self {
        let mut ws = Self {
            tabs: Vec::new(),
            active: 0,
            closed: Vec::new(),
            store,
            next_id: 1,
            restore_notes: Vec::new(),
            others: 0,
            read_only: false,
        };
        ws.push(Editor::new(), None);
        ws
    }

    /// Restore every snapshot as a tab, then open `paths` (skipping files
    /// already restored). Returns load errors for paths that failed and the
    /// number of restored tabs. The initial untitled tab is replaced.
    ///
    /// Snapshots of another running instance (its owner file is fresh) are
    /// left alone. Each restored snapshot is copied under the tab's own new
    /// id, and the old file is removed only if nobody changed it since it
    /// was read, so two editors never write the same snapshot.
    pub fn startup(
        store: Option<RecoveryStore>,
        snapshots: Vec<Entry>,
        paths: &[PathBuf],
    ) -> (Self, Vec<(PathBuf, LoadError)>, usize) {
        let mut ws = Self::new(store);
        let mut restored = 0;
        let live = ws
            .store
            .as_ref()
            .map(RecoveryStore::live_owners)
            .unwrap_or_default();
        let me = ws.store.as_ref().and_then(|s| s.owner().map(str::to_owned));
        ws.others = live.iter().filter(|o| me.as_ref() != Some(*o)).count();
        for entry in snapshots {
            if let Some(o) = &entry.owner
                && live.contains(o)
                && me.as_ref() != Some(o)
            {
                continue;
            }
            let (ed, state) = Editor::restore_checked(&entry.snapshot);
            if ed.document().is_dirty() {
                let i = ws.add(ed, None);
                let t = &mut ws.tabs[i];
                t.adopted = Some(entry.id.clone());
                let copied = t
                    .recovery
                    .as_mut()
                    .is_some_and(|r| r.write_now(&t.editor, MAX_TEXT, ADOPT_WAIT).is_ok());
                if copied && let Some(s) = &ws.store {
                    let _ = s.remove_if_unchanged(&entry);
                }
                if state != Restored::Applied {
                    ws.restore_notes.push((ws.tabs[i].id, state));
                }
                restored += 1;
            } else if let Some(s) = &ws.store {
                // Identical to disk: the checkpoint is stale.
                let _ = s.remove_if_unchanged(&entry);
            }
        }
        let mut errors = Vec::new();
        for p in paths {
            if let Err(e) = ws.open(p) {
                errors.push((p.clone(), e));
            }
        }
        (ws, errors, restored)
    }

    /// Restored tabs whose file changed on disk or is missing, once.
    pub fn take_restore_notes(&mut self) -> Vec<(TabId, Restored)> {
        std::mem::take(&mut self.restore_notes)
    }

    /// Whether unsaved text can be kept in a recovery store at all.
    pub fn has_store(&self) -> bool {
        self.store.is_some()
    }

    /// Backups during a save, when they cannot be next to the file (#1236).
    pub fn save_backups(&self) -> Option<PathBuf> {
        self.store.as_ref().map(|s| s.dir().join("save-backups"))
    }

    fn push(&mut self, mut editor: Editor, recovery_id: Option<String>) -> usize {
        editor.set_read_only(self.read_only);
        editor.set_backups(self.save_backups());
        let recovery = self.store.clone().map(|s| Recovery::start(s, recovery_id));
        let id = self.next_id;
        self.next_id += 1;
        self.tabs.push(Tab {
            id,
            editor,
            pinned: false,
            viewer: false,
            marks: Default::default(),
            recovery,
            adopted: None,
        });
        self.tabs.len() - 1
    }

    /// Add a viewer tab (see [`Tab::viewer`]) right after tab `after`, or
    /// at the end, and make it active. Returns its id. An untouched
    /// untitled tab alone in the window gives way, as for a file.
    pub fn add_viewer(&mut self, after: Option<usize>) -> TabId {
        let mut after = after;
        if self.tabs.len() == 1 && self.is_blank(0) && after != Some(0) {
            self.tabs.clear();
            after = None;
        }
        let id = self.next_id;
        self.next_id += 1;
        let at = after.map_or(self.tabs.len(), |i| (i + 1).min(self.tabs.len()));
        // After the pinned group, which only pinned tabs join.
        let at = at.max(self.pinned_count());
        self.tabs.insert(
            at,
            Tab {
                id,
                editor: Editor::new(),
                pinned: false,
                viewer: true,
                marks: Default::default(),
                recovery: None,
                adopted: None,
            },
        );
        self.active = at;
        id
    }

    /// Add a tab and make it active. An untouched untitled tab in front is
    /// replaced, as there is nothing in it to keep.
    fn add(&mut self, editor: Editor, recovery_id: Option<String>) -> usize {
        if self.tabs.len() == 1 && self.is_blank(0) {
            self.tabs.clear();
        }
        self.active = self.push(editor, recovery_id);
        self.active
    }

    fn is_blank(&self, i: usize) -> bool {
        let ed = &self.tabs[i].editor;
        !self.tabs[i].viewer
            && ed.file().is_none()
            && ed.document().len_chars() == 0
            && !ed.document().can_undo()
    }

    /// Nothing is open but one untitled tab nobody has touched.
    pub fn is_untouched(&self) -> bool {
        self.tabs.len() == 1 && self.is_blank(0)
    }

    /// Open a text that has no file as an unsaved tab (#1131).
    pub fn open_unsaved(&mut self, text: &text3_io::recovery::Snapshot) -> usize {
        self.add(Editor::restore(text), None)
    }

    /// The tab `path` is open in, if it holds unsaved text brought back
    /// from an earlier run.
    pub fn has_restored_work(&self, path: &Path) -> bool {
        self.find(path).is_some_and(|i| {
            let tab = &self.tabs[i];
            tab.adopted.is_some() && tab.editor.has_unkept_text()
        })
    }

    /// The tab `path` is open in.
    pub fn position_of(&self, path: &Path) -> Option<usize> {
        self.find(path)
    }

    pub fn new_tab(&mut self) -> usize {
        self.active = self.push(Editor::new(), None);
        self.active
    }

    /// Add the files of `preload` in order (waiting for them), each as
    /// [`Self::open`] would: a file already open is switched to. Returns
    /// the files that could not be opened.
    pub fn open_preloaded(&mut self, preload: Preload) -> Vec<(PathBuf, LoadError)> {
        let loaded = preload.job.and_then(|job| job.join().ok());
        let mut loaded = loaded.into_iter().flatten();
        let mut errors = Vec::new();
        for path in preload.paths {
            let opened = match (self.find(&path), loaded.next()) {
                (Some(i), _) => {
                    self.active = i;
                    Ok(i)
                }
                (None, Some(editor)) => editor.map(|ed| self.add(ed, None)),
                // No thread, or it failed: load here.
                (None, None) => self.open(&path),
            };
            if let Err(e) = opened {
                errors.push((path, e));
            }
        }
        errors
    }

    /// Open `path` in a tab, or switch to it if it is already open.
    pub fn open(&mut self, path: &Path) -> Result<usize, LoadError> {
        if let Some(i) = self.find(path) {
            self.active = i;
            return Ok(i);
        }
        let ed = Editor::open(path)?;
        Ok(self.add(ed, None))
    }

    /// (Re)open `path` with a chosen encoding. An existing tab for the
    /// file is replaced in place (the caller ensures it has no unsaved
    /// changes); otherwise a new tab is added.
    pub fn open_as(
        &mut self,
        path: &Path,
        encoding: text3_io::TextEncoding,
    ) -> Result<usize, LoadError> {
        let mut ed = Editor::open_as(path, encoding)?;
        ed.set_read_only(self.read_only);
        ed.set_backups(self.save_backups());
        match self.find(path) {
            Some(i) => {
                self.tabs[i].editor = ed;
                self.active = i;
                Ok(i)
            }
            None => Ok(self.add(ed, None)),
        }
    }

    fn find(&self, path: &Path) -> Option<usize> {
        let same = |a: &Path| match (a.canonicalize(), path.canonicalize()) {
            (Ok(x), Ok(y)) => x == y,
            _ => a == path,
        };
        self.tabs
            .iter()
            .position(|t| t.editor.file().is_some_and(|f| same(&f.path)))
    }

    /// The tabs whose file is `old` or under it, each with its path
    /// relative to `old` (empty for the file itself), found before `old`
    /// is renamed, moved or trashed: a tab may name the file through a link
    /// or another spelling, so its real path counts too.
    pub fn tabs_under(&self, old: &Path) -> Vec<(TabId, PathBuf)> {
        let real = old.canonicalize().ok();
        self.tabs
            .iter()
            .filter(|t| !t.viewer)
            .filter_map(|t| {
                let p = &t.editor.file()?.path;
                let rel = p
                    .strip_prefix(old)
                    .ok()
                    .map(Path::to_path_buf)
                    .or_else(|| {
                        let pr = p.canonicalize().ok()?;
                        pr.strip_prefix(real.as_ref()?).ok().map(Path::to_path_buf)
                    })?;
                Some((t.id, rel))
            })
            .collect()
    }

    /// `old` became `new` (a rename or move): point the tabs found by
    /// [`Self::tabs_under`] at their new paths, keeping their text, undo
    /// history and unsaved changes, and write their recovery snapshots
    /// again. Closed tabs that were under `old` follow too, so Reopen
    /// Closed Tab finds them. Returns how many tabs moved.
    pub fn retarget_tabs(&mut self, hit: &[(TabId, PathBuf)], old: &Path, new: &Path) -> usize {
        let mut moved = 0;
        for (id, rel) in hit {
            if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == *id) {
                tab.editor.retarget(crate::fileops::join_rel(new, rel));
                if let Some(r) = &mut tab.recovery {
                    r.path_changed(&tab.editor);
                }
                moved += 1;
            }
        }
        for p in &mut self.closed {
            if let Some(n) = crate::fileops::retarget(p, old, new) {
                *p = n;
            }
        }
        moved
    }

    /// The files of `hit` went to the trash: their tabs stay open with
    /// their text, and saving creates the file again.
    pub fn mark_tabs_missing(&mut self, hit: &[(TabId, PathBuf)]) {
        for (id, _) in hit {
            if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == *id) {
                tab.editor.mark_missing();
            }
        }
    }

    /// Close tab `i` without asking: the caller has already resolved
    /// unsaved changes. Its checkpoint is removed. The window always keeps
    /// at least one tab.
    pub fn close(&mut self, i: usize) {
        if i >= self.tabs.len() {
            return;
        }
        let mut tab = self.tabs.remove(i);
        if let Some(r) = &mut tab.recovery {
            r.discard();
        }
        if let Some(f) = tab.editor.file() {
            self.closed.retain(|p| p != &f.path);
            self.closed.push(f.path.clone());
            if self.closed.len() > CLOSED_HISTORY {
                self.closed.remove(0);
            }
        }
        if self.tabs.is_empty() {
            self.push(Editor::new(), None);
        }
        if self.active > i || self.active >= self.tabs.len() {
            self.active = self.active.saturating_sub(1);
        }
    }

    /// Reopen the most recently closed file that still loads.
    pub fn reopen_closed(&mut self) -> Option<Result<usize, LoadError>> {
        let path = self.closed.pop()?;
        Some(self.open(&path))
    }

    pub fn tabs(&self) -> &[Tab] {
        &self.tabs
    }

    pub fn len(&self) -> usize {
        self.tabs.len()
    }

    pub fn is_empty(&self) -> bool {
        false
    }

    pub fn active_index(&self) -> usize {
        self.active
    }

    pub fn active(&self) -> &Tab {
        &self.tabs[self.active]
    }

    pub fn tab_mut(&mut self, i: usize) -> Option<&mut Tab> {
        self.tabs.get_mut(i)
    }

    pub fn active_mut(&mut self) -> &mut Tab {
        &mut self.tabs[self.active]
    }

    pub fn activate(&mut self, i: usize) {
        if i < self.tabs.len() {
            self.active = i;
        }
    }

    /// Cycle to the next (`forward`) or previous tab.
    pub fn cycle(&mut self, forward: bool) {
        let n = self.tabs.len();
        self.active = if forward {
            (self.active + 1) % n
        } else {
            (self.active + n - 1) % n
        };
    }

    /// Number of pinned tabs (always the first ones).
    pub fn pinned_count(&self) -> usize {
        self.tabs.iter().take_while(|t| t.pinned).count()
    }

    /// Pin or unpin tab `i`, moving it to the end of the pinned group or
    /// the start of the others.
    pub fn set_pinned(&mut self, i: usize, pinned: bool) {
        let Some(tab) = self.tabs.get(i) else { return };
        if tab.pinned == pinned {
            return;
        }
        let others = self
            .tabs
            .iter()
            .enumerate()
            .filter(|(j, t)| *j != i && t.pinned)
            .count();
        let active_id = self.tabs[self.active].id;
        let mut tab = self.tabs.remove(i);
        tab.pinned = pinned;
        self.tabs.insert(others, tab);
        self.active = self.position(active_id).unwrap_or(0);
    }

    /// Move tab `from` to position `to`, keeping the same tab active.
    /// Tabs stay within their group: pinned ones before all others.
    pub fn move_tab(&mut self, from: usize, to: usize) {
        if from >= self.tabs.len() || to >= self.tabs.len() {
            return;
        }
        let pc = self.pinned_count();
        let to = if self.tabs[from].pinned {
            to.min(pc.saturating_sub(1))
        } else {
            to.max(pc)
        };
        if from == to {
            return;
        }
        let active_id = self.tabs[self.active].id;
        let tab = self.tabs.remove(from);
        self.tabs.insert(to, tab);
        self.active = self.position(active_id).unwrap_or(0);
    }

    pub fn position(&self, id: TabId) -> Option<usize> {
        self.tabs.iter().position(|t| t.id == id)
    }

    pub fn first_dirty(&self) -> Option<usize> {
        self.tabs.iter().position(|t| t.editor.has_unkept_text())
    }

    /// Advance every tab's checkpoints. Returns the soonest due time.
    /// The first recovery error, if any, is returned for display.
    pub fn tick(&mut self, now: Instant) -> (Option<Duration>, Option<String>) {
        let mut soonest: Option<Duration> = None;
        let mut error = None;
        for tab in &mut self.tabs {
            if let Some(r) = &mut tab.recovery {
                if let Some(d) = r.tick(&tab.editor, now) {
                    soonest = Some(soonest.map_or(d, |s| s.min(d)));
                }
                error = error.or_else(|| r.take_error());
            }
        }
        (soonest, error)
    }

    /// Queue a checkpoint now for every tab with unsaved changes not yet
    /// queued at its revision, without waiting for the writes: before a
    /// native dialog stops the frames (and [`Self::tick`]) for as long as
    /// it is open (#606). Returns how many were queued.
    pub fn checkpoint_now(&mut self) -> usize {
        let mut queued = 0;
        for tab in &mut self.tabs {
            if let Some(r) = &mut tab.recovery
                && r.checkpoint_now(&tab.editor)
            {
                queued += 1;
            }
        }
        queued
    }

    /// Write every tab with unsaved changes to the recovery store now and
    /// wait for the writes (hot exit), giving up after `limit` in all.
    /// Texts over `max_len` bytes are not written. Nothing is closed or
    /// removed: kept tabs stay as they are until the process exits.
    pub fn hot_exit(&mut self, max_len: usize, limit: Duration) -> HotExit {
        self.hot_exit_by(max_len, Instant::now() + limit)
    }

    /// [`Self::hot_exit`], waiting for nothing past `deadline`. Every tab's
    /// text is sent to its writer first and the writes are waited for
    /// after, so the tabs are written side by side and one that does not
    /// answer cannot use up the others' time (#603).
    pub fn hot_exit_by(&mut self, max_len: usize, deadline: Instant) -> HotExit {
        let mut pending = self.hot_exit_start(max_len, deadline);
        for (id, write) in std::mem::take(&mut pending.waiting) {
            let revision = write.revision();
            let result = match self.tab_by_id_mut(id).and_then(|t| t.recovery.as_mut()) {
                Some(r) => r.confirm(write, deadline),
                None => continue, // closed meanwhile: nothing to keep
            };
            pending.done(id, result.map(|()| revision));
        }
        pending.out
    }

    /// Start hot exit without waiting (#604): every tab with unsaved
    /// changes is sent to its writer; [`Self::hot_exit_poll`] collects
    /// the results until `deadline`.
    pub fn hot_exit_start(&mut self, max_len: usize, deadline: Instant) -> PendingHotExit {
        let mut pending = PendingHotExit {
            deadline,
            waiting: Vec::new(),
            out: HotExit::default(),
        };
        for tab in &mut self.tabs {
            if !tab.editor.has_unkept_text() {
                continue;
            }
            let result = match &mut tab.recovery {
                Some(r) => r.send_now(&tab.editor, max_len),
                None => Err(KeepError::Failed("recovery is off".into())),
            };
            match result {
                Ok(Some(write)) => pending.waiting.push((tab.id, write)),
                Ok(None) => pending
                    .out
                    .kept
                    .push((tab.id, tab.editor.document().revision())),
                Err(e) => pending.out.failed.push((tab.id, e)),
            }
        }
        pending
    }

    /// Collect the hot-exit writes that have finished, without waiting;
    /// those still out at the deadline count as failed. Whether every
    /// write is accounted for ([`PendingHotExit::result`] is final then).
    pub fn hot_exit_poll(&mut self, pending: &mut PendingHotExit, now: Instant) -> bool {
        let late = now >= pending.deadline;
        for (id, write) in std::mem::take(&mut pending.waiting) {
            let Some(r) = self.tab_by_id_mut(id).and_then(|t| t.recovery.as_mut()) else {
                continue; // closed meanwhile: nothing to keep
            };
            match r.poll(&write) {
                Some(result) => pending.done(id, result.map(|()| write.revision())),
                None if late => pending.done(id, Err(KeepError::Failed("timed out".into()))),
                None => pending.waiting.push((id, write)),
            }
        }
        pending.waiting.is_empty()
    }

    fn tab_by_id_mut(&mut self, id: TabId) -> Option<&mut Tab> {
        self.tabs.iter_mut().find(|t| t.id == id)
    }

    /// Tests: hold every tab's recovery writer until the returned senders
    /// send or are dropped (a disk that does not answer). Not in release
    /// builds.
    #[cfg(any(test, debug_assertions))]
    #[doc(hidden)]
    pub fn stall_recovery(&self) -> Vec<std::sync::mpsc::Sender<()>> {
        self.tabs
            .iter()
            .filter_map(|t| t.recovery.as_ref().map(Recovery::stall))
            .collect()
    }

    /// Make every tab read-only, or editable again (#604: while a quit
    /// waits for the texts it keeps). Tabs added meanwhile follow.
    pub fn set_read_only(&mut self, read_only: bool) {
        self.read_only = read_only;
        for tab in &mut self.tabs {
            tab.editor.set_read_only(read_only);
        }
    }

    /// How many other instances were running when this one started (each
    /// shifts the window, #421).
    pub fn other_instances(&self) -> usize {
        self.others
    }

    /// Files open in this window, in tab order, and the split layout (if
    /// any), for session restore. Untitled tabs are left out, as are panes
    /// showing them.
    pub fn session(&self, split: Option<&Panes<TabId>>) -> Session {
        self.session_with(split, &[])
    }

    /// The first tab with unsaved changes that hot exit did not keep at its
    /// current revision (`kept` from [`Self::hot_exit`]): it must be asked
    /// about, or kept again.
    pub fn first_unkept(&self, kept: &[(TabId, Revision)]) -> Option<usize> {
        self.tabs.iter().position(|t| {
            t.editor.has_unkept_text() && !kept.contains(&(t.id, t.editor.document().revision()))
        })
    }

    /// [`Self::session`], plus the tabs in `kept` (written by hot exit) with
    /// their recovery ids, untitled ones included; a tab edited since it
    /// was kept is not recorded as kept.
    pub fn session_with(
        &self,
        split: Option<&Panes<TabId>>,
        kept: &[(TabId, Revision)],
    ) -> Session {
        let mut tabs = Vec::new();
        let mut pinned = Vec::new();
        let mut index = HashMap::new();
        let mut active = 0;
        for (i, t) in self.tabs.iter().enumerate() {
            let recovery = kept
                .contains(&(t.id, t.editor.document().revision()))
                .then(|| t.recovery_id().map(str::to_owned))
                .flatten();
            let path = t.editor.file().map(|f| f.path.clone());
            if path.is_none() && recovery.is_none() {
                continue;
            }
            if i == self.active {
                active = tabs.len();
            }
            if t.pinned {
                pinned.push(tabs.len());
            }
            index.insert(t.id, tabs.len());
            let sel = t.editor.selections().primary();
            tabs.push(SessionTab {
                path,
                recovery,
                caret: Some((sel.anchor, sel.head)).filter(|c| *c != (0, 0)),
                bookmarks: t.marks.current(t.editor.document()),
            });
        }
        let layout = split
            .filter(|s| s.is_split())
            .map(|s| s.layout().filter_map(|id| index.get(&id).copied()))
            .filter(|l| l.len() >= 2);
        Session {
            tabs,
            active,
            pinned,
            layout,
            window: None,
        }
    }

    /// Reopen a saved session. Tabs kept by hot exit are matched to the
    /// tabs restored from their recovery snapshots; with `files`, other
    /// files are opened too (missing ones are skipped silently, open ones
    /// not duplicated). Session tabs are put first, in their saved order,
    /// with their saved selection; other restored tabs follow. Returns the
    /// split layout, without panes whose tab did not come back; its
    /// focused pane's tab becomes the active one.
    pub fn restore_session(&mut self, s: &Session, files: bool) -> Option<Panes<TabId>> {
        let mut active = None;
        let mut pin = Vec::new();
        let mut order = Vec::new();
        let mut ids = vec![None; s.tabs.len()];
        for (i, entry) in s.tabs.iter().enumerate() {
            let kept = entry
                .recovery
                .as_deref()
                .and_then(|rid| self.tabs.iter().position(|t| t.has_snapshot(rid)));
            let idx = match (kept, &entry.path) {
                (Some(idx), _) => Some(idx),
                (None, Some(p)) if files => self.open(p).ok(),
                _ => None,
            };
            let Some(idx) = idx else { continue };
            let id = self.tabs[idx].id;
            if order.contains(&id) {
                continue;
            }
            if let Some((a, h)) = entry.caret {
                self.tabs[idx].editor.set_selection(a, h);
            }
            let tab = &mut self.tabs[idx];
            tab.marks.set_lines(tab.editor.document(), &entry.bookmarks);
            order.push(id);
            ids[i] = Some(id);
            if i == s.active {
                active = Some(id);
            }
            if s.pinned.contains(&i) {
                pin.push(id);
            }
        }
        self.reorder(&order);
        for id in pin {
            if let Some(i) = self.position(id) {
                self.set_pinned(i, true);
            }
        }
        if let Some(a) = active.and_then(|id| self.position(id)) {
            self.active = a;
        }
        let split = s
            .layout
            .clone()
            .map(|l| l.filter_map(|i| ids.get(i).copied().flatten()))
            .and_then(Panes::from_layout)?;
        if let Some(a) = self.position(split.focused().tab) {
            self.active = a;
        }
        Some(split)
    }

    /// Put the tabs `first` at the front in that order; the rest keep
    /// their order after them. The active tab stays active.
    fn reorder(&mut self, first: &[TabId]) {
        let active_id = self.tabs[self.active].id;
        let mut rest = std::mem::take(&mut self.tabs);
        for id in first {
            if let Some(p) = rest.iter().position(|t| t.id == *id) {
                self.tabs.push(rest.remove(p));
            }
        }
        self.tabs.extend(rest);
        self.active = self.position(active_id).unwrap_or(0);
    }

    /// Wait for pending checkpoint I/O; call before exiting.
    pub fn flush(&self) {
        self.flush_by(None);
    }

    /// [`Self::flush`], waiting for nothing past `until` (#603).
    pub fn flush_by(&self, until: Option<Instant>) {
        for tab in &self.tabs {
            if let Some(r) = &tab.recovery {
                r.flush(left(Duration::from_secs(2), until));
            }
        }
    }
}

/// `limit`, or less when `until` comes sooner.
fn left(limit: Duration, until: Option<Instant>) -> Duration {
    until.map_or(limit, |u| {
        limit.min(u.saturating_duration_since(Instant::now()))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Command;
    use crate::panes::{Direction, DividerId};
    use std::fs;

    /// Reopening a tab in another encoding replaces its document; caches
    /// keyed by revision (structured views, highlighting) must not see the
    /// new text as the one they were built from (CSV edit offsets from the
    /// old text corrupted the new one).
    #[test]
    fn reopen_with_encoding_gets_a_new_revision() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("t.csv");
        fs::write(&p, "name,city\n\u{c4}iti,Espoo\nBob,Turku\n").unwrap();
        let mut ws = Workspace::new(None);
        let i = ws
            .open_as(
                &p,
                text3_io::TextEncoding::Legacy(encoding_rs::WINDOWS_1252),
            )
            .unwrap();
        let before = ws.tabs()[i].editor.document().revision();
        let i = ws.open_as(&p, text3_io::TextEncoding::Utf8).unwrap();
        let after = ws.tabs()[i].editor.document().revision();
        assert_ne!(before, after);
        assert!(ws.tabs()[i].editor.document().text().contains("\u{c4}iti"));
    }

    #[test]
    fn open_replaces_blank_tab_and_dedupes() {
        let dir = tempfile::tempdir().unwrap();
        let a = dir.path().join("a.txt");
        let b = dir.path().join("b.txt");
        fs::write(&a, "A").unwrap();
        fs::write(&b, "B").unwrap();
        let mut ws = Workspace::new(None);
        ws.open(&a).unwrap();
        assert_eq!(ws.len(), 1, "blank tab replaced");
        ws.open(&b).unwrap();
        assert_eq!(ws.len(), 2);
        assert_eq!(ws.open(&a).unwrap(), 0, "already open: switch to it");
        assert_eq!(ws.active_index(), 0);
    }

    #[test]
    fn close_keeps_one_tab_and_tracks_history() {
        let dir = tempfile::tempdir().unwrap();
        let a = dir.path().join("a.txt");
        fs::write(&a, "A").unwrap();
        let mut ws = Workspace::new(None);
        ws.open(&a).unwrap();
        ws.new_tab();
        ws.activate(0);
        ws.close(0);
        assert_eq!(ws.len(), 1);
        assert_eq!(ws.active_index(), 0);
        ws.close(0);
        assert_eq!(ws.len(), 1, "never zero tabs");
        let i = ws.reopen_closed().unwrap().unwrap();
        assert_eq!(ws.tabs()[i].editor.document().text(), "A");
        assert!(ws.reopen_closed().is_none());
    }

    #[test]
    fn cycle_move_and_active_tracking() {
        let mut ws = Workspace::new(None);
        ws.active_mut().editor.execute(Command::Insert("0".into()));
        ws.new_tab();
        ws.new_tab();
        assert_eq!(ws.active_index(), 2);
        ws.cycle(true);
        assert_eq!(ws.active_index(), 0);
        ws.cycle(false);
        assert_eq!(ws.active_index(), 2);
        let id = ws.active().id;
        ws.move_tab(2, 0);
        assert_eq!(ws.active().id, id);
        assert_eq!(ws.active_index(), 0);
        assert_eq!(ws.first_dirty(), Some(1));
    }

    #[test]
    fn session_round_trip_skips_missing_and_untitled() {
        let dir = tempfile::tempdir().unwrap();
        let a = dir.path().join("a.txt");
        let b = dir.path().join("b.txt");
        fs::write(&a, "A").unwrap();
        fs::write(&b, "B").unwrap();
        let mut ws = Workspace::new(None);
        ws.open(&a).unwrap();
        ws.new_tab(); // untitled: not recorded
        ws.open(&b).unwrap();
        let s = ws.session(None);
        assert_eq!(s.paths(), vec![a.clone(), b.clone()]);
        assert_eq!(s.tabs.len(), 2);
        assert_eq!(s.active, 1);
        fs::remove_file(&a).unwrap();
        let mut ws2 = Workspace::new(None);
        assert_eq!(ws2.restore_session(&s, true), None);
        assert_eq!(ws2.len(), 1);
        assert_eq!(ws2.active().editor.document().text(), "B");
    }

    #[test]
    fn split_layout_survives_a_session_and_drops_missing_files() {
        let dir = tempfile::tempdir().unwrap();
        let [a, b, c] = ["a.txt", "b.txt", "c.txt"].map(|n| dir.path().join(n));
        for p in [&a, &b, &c] {
            fs::write(p, "x").unwrap();
        }
        let mut ws = Workspace::new(None);
        let ids = [&a, &b, &c].map(|p| {
            let i = ws.open(p).unwrap();
            ws.tabs()[i].id
        });
        let untitled = {
            ws.new_tab();
            ws.active().id
        };
        let mut split = Panes::new(ids[0]);
        split.split(Direction::Right, ids[1]);
        split.set_focus(1);
        split.split(Direction::Down, ids[2]);
        split.move_divider(DividerId::Outer(0), 0.3, 0.1);
        split.set_focus(2);
        let s = ws.session(Some(&split));
        let mut ws2 = Workspace::new(None);
        let back = ws2.restore_session(&s, true).unwrap();
        assert_eq!(back.len(), 3);
        assert_eq!(back.direction(), Direction::Right);
        assert!((back.fractions()[0].x1 - 0.3).abs() < 1e-5);
        let shown: Vec<_> = back.panes().map(|p| ws2.position(p.tab)).collect();
        assert_eq!(shown, [Some(0), Some(1), Some(2)]);
        // The focused pane's tab is the active one.
        assert_eq!(ws2.active().id, back.focused().tab);
        assert_eq!(ws2.active_index(), 2);

        // A file that is gone takes its pane with it.
        fs::remove_file(&b).unwrap();
        let mut ws3 = Workspace::new(None);
        let back = ws3.restore_session(&s, true).unwrap();
        assert_eq!(back.len(), 2);
        assert_eq!(back.direction(), Direction::Right);
        // Only the file in a pane with an untitled tab: no split.
        split.set_tab(1, untitled);
        split.set_tab(2, untitled);
        assert_eq!(ws.session(Some(&split)).layout, None);
    }

    /// Tabs as the user sees them: file, text, encoding, fingerprint and
    /// line ending, and which one is active.
    #[allow(clippy::type_complexity)]
    fn opened_view(
        ws: &Workspace,
    ) -> (
        Vec<(
            Option<PathBuf>,
            String,
            text3_io::TextEncoding,
            Option<text3_io::Fingerprint>,
            text3_core::LineEnding,
        )>,
        usize,
    ) {
        let tabs = ws
            .tabs()
            .iter()
            .map(|t| {
                let ed = &t.editor;
                (
                    ed.file().map(|f| f.path.clone()),
                    ed.document().text(),
                    ed.encoding(),
                    ed.file().map(|f| f.fingerprint().clone()),
                    ed.line_ending(),
                )
            })
            .collect();
        (tabs, ws.active_index())
    }

    fn error_names(e: &[(PathBuf, LoadError)]) -> Vec<(PathBuf, String)> {
        e.iter().map(|(p, e)| (p.clone(), e.to_string())).collect()
    }

    /// Files loaded on their own thread at start-up (#312), or on the UI
    /// thread when there is none (the store build), end up as `startup`
    /// opening them in turn would leave them: the same tabs in the same
    /// order, the last one active, a file named twice opened once, and
    /// the same errors.
    #[test]
    fn preloaded_files_open_like_files_opened_at_startup() {
        let dir = tempfile::tempdir().unwrap();
        let a = dir.path().join("a.txt");
        let b = dir.path().join("b.txt");
        fs::write(&a, "alpha\r\nbeta\r\n").unwrap();
        fs::write(&b, b"\xEF\xBB\xBFbeta\n").unwrap();
        let missing = dir.path().join("missing.txt");
        let bad = dir.path().join("bad.txt");
        fs::write(&bad, b"\xEF\xBB\xBFok \xFF").unwrap();
        let paths = vec![a.clone(), missing, b.clone(), bad, a.clone()];
        let (want, want_errors, _) = Workspace::startup(None, Vec::new(), &paths);
        for sandboxed in [false, true] {
            let preload = Preload::start(paths.clone(), sandboxed);
            assert_eq!(preload.job.is_some(), !sandboxed);
            let (mut ws, errors, _) = Workspace::startup(None, Vec::new(), &[]);
            assert!(errors.is_empty());
            let got_errors = ws.open_preloaded(preload);
            assert_eq!(
                opened_view(&ws),
                opened_view(&want),
                "sandboxed {sandboxed}"
            );
            assert_eq!(ws.active_index(), 0, "the file named last (a) is active");
            assert_eq!(error_names(&got_errors), error_names(&want_errors));
            assert_eq!(got_errors.len(), 2);
        }
        // Nothing named: nothing loaded, the untitled tab stays.
        let (mut empty, _, _) = Workspace::startup(None, Vec::new(), &[]);
        assert!(
            empty
                .open_preloaded(Preload::start(Vec::new(), false))
                .is_empty()
        );
        assert_eq!(empty.len(), 1);
    }

    /// Files named at start-up load on a thread except in the Mac App
    /// Store build (`sandboxed`), which waits for its file access to come
    /// back (bookmarks); the Microsoft Store MSIX preloads too (#687).
    #[test]
    fn preload_thread_only_outside_the_mac_app_store_and_with_files() {
        let some = vec![PathBuf::from("a.txt")];
        assert!(Preload::on_thread(&some, false));
        assert!(!Preload::on_thread(&some, true));
        assert!(!Preload::on_thread(&[], false));
        assert!(!Preload::on_thread(&[], true));
        assert!(Preload::start(Vec::new(), false).job.is_none());
    }

    /// A file with unsaved text in a recovery snapshot, also named on the
    /// command line: one tab, the snapshot's text, active, as without the
    /// preload.
    #[test]
    fn preloaded_file_with_a_recovered_tab_keeps_the_unsaved_text() {
        use text3_io::recovery::Snapshot;
        let dir = tempfile::tempdir().unwrap();
        let a = dir.path().join("a.txt");
        fs::write(&a, "on disk\r\n").unwrap();
        let base = Editor::open(&a)
            .unwrap()
            .file()
            .unwrap()
            .fingerprint()
            .clone();
        let store_dir = dir.path().join("r");
        let snapshots = |store: &RecoveryStore| -> Vec<Entry> {
            store
                .list()
                .unwrap()
                .into_iter()
                .filter_map(Result::ok)
                .collect()
        };
        let write = |store: &RecoveryStore| {
            let s = Snapshot {
                path: Some(a.clone()),
                encoding: text3_io::TextEncoding::Utf8,
                text: "unsaved\r\nedit\r\n".into(),
                base: Some(base.clone()),
            };
            store.write("one", &s).unwrap();
        };
        let store = RecoveryStore::open(&store_dir).unwrap();
        write(&store);
        let (want, _, restored) = Workspace::startup(
            Some(store.clone()),
            snapshots(&store),
            std::slice::from_ref(&a),
        );
        assert_eq!(restored, 1);
        let want_view = opened_view(&want);
        drop(want);
        for sandboxed in [false, true] {
            let store = RecoveryStore::open(&store_dir).unwrap();
            for e in snapshots(&store) {
                let _ = store.remove_if_unchanged(&e);
            }
            write(&store);
            let preload = Preload::start(vec![a.clone()], sandboxed);
            let (mut ws, _, restored) =
                Workspace::startup(Some(store.clone()), snapshots(&store), &[]);
            assert_eq!(restored, 1);
            assert!(ws.open_preloaded(preload).is_empty());
            assert_eq!(ws.len(), 1);
            assert_eq!(ws.tabs()[0].editor.document().text(), "unsaved\r\nedit\r\n");
            assert!(ws.tabs()[0].editor.document().is_dirty());
            assert_eq!(opened_view(&ws), want_view, "sandboxed {sandboxed}");
        }
    }

    /// Before a native dialog (#606): every tab with unsaved changes not
    /// yet written at its revision is queued at once, without waiting for
    /// the interval; clean tabs and tabs already queued are not.
    #[test]
    fn checkpoint_now_queues_only_unwritten_dirty_tabs() {
        let dir = tempfile::tempdir().unwrap();
        let store = RecoveryStore::open(dir.path().join("r")).unwrap();
        let clean = dir.path().join("clean.txt");
        fs::write(&clean, "as is\r\n").unwrap();
        let mut ws = Workspace::new(Some(store.clone()));
        ws.active_mut()
            .editor
            .execute(Command::Insert("typed just now".into()));
        ws.open(&clean).unwrap();
        assert_eq!(ws.checkpoint_now(), 1, "the untitled tab, not the file");
        assert_eq!(ws.checkpoint_now(), 0, "already queued at this revision");
        ws.flush();
        let list: Vec<_> = store.list().unwrap().into_iter().flatten().collect();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].snapshot.text, "typed just now");
        ws.activate(0);
        ws.active_mut().editor.execute(Command::Insert("!".into()));
        assert_eq!(ws.checkpoint_now(), 1, "edited again: queued again");
        ws.activate(1);
        ws.active_mut().editor.execute(Command::Insert("x".into()));
        assert_eq!(ws.checkpoint_now(), 1, "the file tab once edited");
        ws.flush();
        let mut texts: Vec<_> = store
            .list()
            .unwrap()
            .into_iter()
            .flatten()
            .map(|e| e.snapshot.text)
            .collect();
        texts.sort();
        assert_eq!(texts, ["typed just now!", "xas is\r\n"]);
        assert_eq!(fs::read(&clean).unwrap(), b"as is\r\n", "file untouched");
    }

    #[test]
    fn startup_restores_every_snapshot_as_a_tab() {
        use text3_io::TextEncoding;
        use text3_io::recovery::Snapshot;
        let dir = tempfile::tempdir().unwrap();
        let store = RecoveryStore::open(dir.path().join("r")).unwrap();
        for (id, text) in [("one", "first"), ("two", "second")] {
            let s = Snapshot {
                path: None,
                encoding: TextEncoding::Utf8,
                text: text.into(),
                base: None,
            };
            store.write(id, &s).unwrap();
        }
        let entries = store
            .list()
            .unwrap()
            .into_iter()
            .filter_map(Result::ok)
            .collect();
        let (ws, errors, restored) = Workspace::startup(Some(store), entries, &[]);
        assert!(errors.is_empty());
        assert_eq!(restored, 2);
        assert_eq!(ws.len(), 2);
        let mut texts: Vec<_> = ws
            .tabs()
            .iter()
            .map(|t| t.editor.document().text())
            .collect();
        texts.sort();
        assert_eq!(texts, ["first", "second"]);
    }

    #[test]
    fn pinned_tabs_stay_in_front() {
        let mut ws = Workspace::new(None);
        for _ in 0..3 {
            ws.new_tab();
        }
        // Four tabs: ids 0..=3, last one active.
        let base = ws.tabs()[0].id;
        let ids = |ws: &Workspace| ws.tabs().iter().map(|t| t.id - base).collect::<Vec<_>>();
        assert_eq!(ids(&ws), vec![0, 1, 2, 3]);
        ws.set_pinned(2, true);
        assert_eq!(ids(&ws), vec![2, 0, 1, 3]);
        ws.set_pinned(3, true);
        assert_eq!(ids(&ws), vec![2, 3, 0, 1]);
        assert_eq!(ws.pinned_count(), 2);
        assert_eq!(ws.active().id - base, 3, "active tab follows its move");
        ws.move_tab(3, 0);
        assert_eq!(ids(&ws), vec![2, 3, 1, 0], "unpinned stays after pinned");
        ws.move_tab(0, 3);
        assert_eq!(ids(&ws), vec![3, 2, 1, 0], "pinned stays in its group");
        ws.set_pinned(0, false);
        assert_eq!(ids(&ws), vec![2, 3, 1, 0]);
        assert_eq!(ws.pinned_count(), 1);
    }

    fn snapshots(store: &RecoveryStore) -> Vec<Entry> {
        store
            .list()
            .unwrap()
            .into_iter()
            .map(|r| r.unwrap())
            .collect()
    }

    const WAIT: Duration = Duration::from_secs(10);

    /// Two unsaved tabs, each with its own recovery writer.
    fn two_unsaved(store: &RecoveryStore) -> Workspace {
        let mut ws = Workspace::new(Some(store.clone()));
        ws.active_mut()
            .editor
            .execute(Command::Insert("one".into()));
        ws.new_tab();
        ws.active_mut()
            .editor
            .execute(Command::Insert("two".into()));
        ws
    }

    fn stall_all(ws: &Workspace) -> Vec<std::sync::mpsc::Sender<()>> {
        ws.stall_recovery()
    }

    /// Writers that do not answer (a stuck disk) keep hot exit and the
    /// flush no longer than their deadline, for all tabs together (#603).
    /// Eight stuck tabs and a 200 ms deadline: a deadline per tab would
    /// take at least 1.6 s, one for all about 200 ms. The limit is half
    /// way, 800 ms, so 600 ms of runner delay cannot fail it (#701: it
    /// was 390 ms for two tabs, 190 ms of slack).
    #[test]
    fn hot_exit_and_flush_end_by_the_deadline_with_stuck_writers() {
        const TABS: u32 = 8;
        const DEADLINE: Duration = Duration::from_millis(200);
        let limit = DEADLINE * TABS / 2;
        let dir = tempfile::tempdir().unwrap();
        let store = RecoveryStore::open(dir.path().join("r")).unwrap();
        let mut ws = Workspace::new(Some(store.clone()));
        for i in 0..TABS {
            if i > 0 {
                ws.new_tab();
            }
            ws.active_mut()
                .editor
                .execute(Command::Insert(format!("tab {i}")));
        }
        let held = stall_all(&ws);
        assert_eq!(held.len(), TABS as usize, "every tab's writer is stuck");
        let start = Instant::now();
        let r = ws.hot_exit_by(usize::MAX, start + DEADLINE);
        let took = start.elapsed();
        assert!(r.kept.is_empty());
        assert_eq!(r.failed.len(), TABS as usize);
        // One deadline for all: not 200 ms per tab.
        assert!(took < limit, "{took:?}");
        let start = Instant::now();
        ws.flush_by(Some(start + DEADLINE));
        let took = start.elapsed();
        assert!(took < limit, "{took:?}");
    }

    /// Every tab's text is sent before hot exit waits: writers that answer
    /// only after a while are all confirmed within the one wait.
    #[test]
    fn hot_exit_writes_tabs_side_by_side() {
        let dir = tempfile::tempdir().unwrap();
        let store = RecoveryStore::open(dir.path().join("r")).unwrap();
        let mut ws = two_unsaved(&store);
        let held = stall_all(&ws);
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(100));
            drop(held);
        });
        let r = ws.hot_exit(usize::MAX, WAIT);
        assert!(r.failed.is_empty(), "{:?}", r.failed);
        assert_eq!(r.kept.len(), 2);
        let mut texts: Vec<_> = snapshots(&store)
            .into_iter()
            .map(|e| e.snapshot.text)
            .collect();
        texts.sort();
        assert_eq!(texts, ["one", "two"]);
    }

    /// A wait at the end of the session never goes past its end (#603).
    #[test]
    fn waits_end_by_the_deadline() {
        assert_eq!(left(WAIT, None), WAIT);
        let past = Instant::now();
        std::thread::sleep(Duration::from_millis(2));
        assert_eq!(left(WAIT, Some(past)), Duration::ZERO);
        let soon = left(WAIT, Some(Instant::now() + Duration::from_secs(1)));
        assert!(soon <= Duration::from_secs(1) && soon > Duration::ZERO);
    }

    /// Quit with hot exit, then start again: untitled and edited tabs come
    /// back with their text, still unsaved, in order, with the selection,
    /// pins and split; the file keeps its encoding and line endings.
    #[test]
    fn hot_exit_then_restart_restores_every_tab() {
        let dir = tempfile::tempdir().unwrap();
        let store = RecoveryStore::open(dir.path().join("r")).unwrap();
        let utf16 = dir.path().join("wide.txt");
        let mut bytes = vec![0xFF, 0xFE];
        bytes.extend("one\r\ntwo\r\n".encode_utf16().flat_map(u16::to_le_bytes));
        fs::write(&utf16, &bytes).unwrap();
        let clean = dir.path().join("clean.txt");
        fs::write(&clean, "as is\n").unwrap();

        let mut ws = Workspace::new(Some(store.clone()));
        ws.active_mut()
            .editor
            .execute(Command::Insert("scratch\nnote".into()));
        let untitled = ws.active().id;
        ws.active_mut().editor.set_selection(2, 5);
        let i = ws.open(&utf16).unwrap();
        let wide = ws.tabs()[i].id;
        ws.tab_mut(i).unwrap().editor.select(5..5);
        ws.tab_mut(i)
            .unwrap()
            .editor
            .execute(Command::Insert("2½".into()));
        ws.open(&clean).unwrap();
        ws.new_tab(); // empty: nothing to keep, not recorded
        ws.set_pinned(ws.position(wide).unwrap(), true);
        ws.activate(ws.position(untitled).unwrap());
        let mut split = Panes::new(untitled);
        split.split(Direction::Right, wide);

        let kept = ws.hot_exit(usize::MAX, WAIT);
        assert!(kept.failed.is_empty(), "{:?}", kept.failed);
        assert_eq!(kept.kept.len(), 2);
        let session = ws.session_with(Some(&split), &kept.kept);
        drop(ws); // the process ends: nothing is closed or removed

        let session = Session::decode(&session.encode()).unwrap();
        let (mut ws, errors, restored) =
            Workspace::startup(Some(store.clone()), snapshots(&store), &[]);
        assert!(errors.is_empty());
        assert_eq!(restored, 2);
        let back = ws.restore_session(&session, true).unwrap();
        assert_eq!(back.len(), 2);
        let names: Vec<_> = ws.tabs().iter().map(|t| t.editor.file_name()).collect();
        assert_eq!(
            names,
            [Some("wide.txt".into()), None, Some("clean.txt".into())],
            "pinned first, then the saved order"
        );
        let [w, u, c] = [0, 1, 2].map(|i| &ws.tabs()[i]);
        assert!(w.pinned);
        assert_eq!(u.editor.document().text(), "scratch\nnote");
        assert!(u.editor.document().is_dirty());
        assert!(u.editor.file().is_none());
        let sel = u.editor.selections().primary();
        assert_eq!((sel.anchor, sel.head), (2, 5));
        assert_eq!(w.editor.document().text(), "one\r\n2½two\r\n");
        assert!(w.editor.document().is_dirty());
        assert_eq!(w.editor.encoding(), text3_io::TextEncoding::Utf16LeBom);
        assert!(!c.editor.document().is_dirty());
        assert!(
            ws.active().editor.file().is_none(),
            "the focused pane's tab"
        );
        assert!(ws.take_restore_notes().is_empty());

        // Saving writes the restored edit in the file's own encoding.
        let i = ws.position(ws.tabs()[0].id).unwrap();
        assert!(matches!(
            ws.tab_mut(i).unwrap().editor.save(),
            crate::SaveOutcome::Saved
        ));
        let mut want = vec![0xFF, 0xFE];
        want.extend("one\r\n2½two\r\n".encode_utf16().flat_map(u16::to_le_bytes));
        assert_eq!(fs::read(&utf16).unwrap(), want);
    }

    #[test]
    fn without_session_restore_only_kept_tabs_come_back() {
        let dir = tempfile::tempdir().unwrap();
        let store = RecoveryStore::open(dir.path().join("r")).unwrap();
        let clean = dir.path().join("clean.txt");
        fs::write(&clean, "x").unwrap();
        let mut ws = Workspace::new(Some(store.clone()));
        ws.open(&clean).unwrap();
        ws.new_tab();
        ws.active_mut().editor.execute(Command::Insert("b".into()));
        ws.new_tab();
        ws.active_mut().editor.execute(Command::Insert("a".into()));
        ws.move_tab(2, 1); // order: clean, "a", "b"
        let kept = ws.hot_exit(usize::MAX, WAIT).kept;
        let session = ws.session_with(None, &kept);
        drop(ws);
        let (mut ws, _, _) = Workspace::startup(Some(store.clone()), snapshots(&store), &[]);
        ws.restore_session(&session, false);
        let texts: Vec<_> = ws
            .tabs()
            .iter()
            .map(|t| t.editor.document().text())
            .collect();
        assert_eq!(texts, ["a", "b"], "the clean file is not reopened");
    }

    #[test]
    fn many_tabs_are_all_kept_in_order() {
        let dir = tempfile::tempdir().unwrap();
        let store = RecoveryStore::open(dir.path().join("r")).unwrap();
        let mut ws = Workspace::new(Some(store.clone()));
        for n in 0..60 {
            if n > 0 {
                ws.new_tab();
            }
            ws.active_mut()
                .editor
                .execute(Command::Insert(format!("tab {n}")));
        }
        let kept = ws.hot_exit(usize::MAX, WAIT).kept;
        assert_eq!(kept.len(), 60);
        let session = ws.session_with(None, &kept);
        drop(ws);
        let (mut ws, _, restored) = Workspace::startup(Some(store.clone()), snapshots(&store), &[]);
        assert_eq!(restored, 60);
        ws.restore_session(&session, true);
        let texts: Vec<_> = ws
            .tabs()
            .iter()
            .map(|t| t.editor.document().text())
            .collect();
        let want: Vec<_> = (0..60).map(|n| format!("tab {n}")).collect();
        assert_eq!(texts, want);
    }

    /// A tab over the size cap is not written (the others are) and is
    /// left for the prompt; it is not recorded as kept.
    #[test]
    fn a_tab_over_the_cap_is_left_to_the_prompt() {
        let dir = tempfile::tempdir().unwrap();
        let store = RecoveryStore::open(dir.path().join("r")).unwrap();
        let mut ws = Workspace::new(Some(store.clone()));
        ws.active_mut()
            .editor
            .execute(Command::Insert("small".into()));
        ws.new_tab();
        ws.active_mut()
            .editor
            .execute(Command::Insert("x".repeat(100)));
        let big = ws.active().id;
        let r = ws.hot_exit(64, WAIT);
        assert_eq!(r.kept.len(), 1);
        assert_eq!(r.failed, vec![(big, KeepError::TooLarge)]);
        let session = ws.session_with(None, &r.kept);
        assert_eq!(session.tabs.len(), 1);
        let texts: Vec<_> = snapshots(&store)
            .into_iter()
            .map(|e| e.snapshot.text)
            .collect();
        assert_eq!(texts, ["small"]);
    }

    #[test]
    fn without_a_store_every_unsaved_tab_is_left_to_the_prompt() {
        let mut ws = Workspace::new(None);
        assert!(!ws.has_store());
        ws.active_mut().editor.execute(Command::Insert("x".into()));
        ws.new_tab(); // clean: not asked about
        let r = ws.hot_exit(usize::MAX, WAIT);
        assert!(r.kept.is_empty());
        assert_eq!(r.failed.len(), 1);
    }

    /// Another instance's kept tabs are not in this session file (the last
    /// instance to quit writes it) but still come back, after the
    /// session's tabs.
    #[test]
    fn snapshots_missing_from_the_session_still_come_back() {
        let dir = tempfile::tempdir().unwrap();
        let store = RecoveryStore::open(dir.path().join("r")).unwrap();
        let mut first = Workspace::new(Some(store.clone()));
        first
            .active_mut()
            .editor
            .execute(Command::Insert("first".into()));
        let mut second = Workspace::new(Some(store.clone()));
        second
            .active_mut()
            .editor
            .execute(Command::Insert("second".into()));
        let a = first.hot_exit(usize::MAX, WAIT).kept;
        first.session_with(None, &a); // written, then overwritten:
        let b = second.hot_exit(usize::MAX, WAIT).kept;
        let session = second.session_with(None, &b);
        drop((first, second));
        let (mut ws, _, _) = Workspace::startup(Some(store.clone()), snapshots(&store), &[]);
        ws.restore_session(&session, true);
        let texts: Vec<_> = ws
            .tabs()
            .iter()
            .map(|t| t.editor.document().text())
            .collect();
        assert_eq!(texts, ["second", "first"]);
    }

    #[test]
    fn restore_notes_name_changed_and_missing_files() {
        let dir = tempfile::tempdir().unwrap();
        let store = RecoveryStore::open(dir.path().join("r")).unwrap();
        let [changed, gone] = ["changed.txt", "gone.txt"].map(|n| dir.path().join(n));
        fs::write(&changed, "base\n").unwrap();
        fs::write(&gone, "base\n").unwrap();
        let mut ws = Workspace::new(Some(store.clone()));
        for p in [&changed, &gone] {
            let i = ws.open(p).unwrap();
            ws.tab_mut(i)
                .unwrap()
                .editor
                .execute(Command::Insert("mine ".into()));
        }
        let kept = ws.hot_exit(usize::MAX, WAIT).kept;
        let session = ws.session_with(None, &kept);
        drop(ws);
        fs::write(&changed, "theirs\n").unwrap();
        fs::remove_file(&gone).unwrap();
        let (mut ws, _, restored) = Workspace::startup(Some(store.clone()), snapshots(&store), &[]);
        assert_eq!(restored, 2);
        ws.restore_session(&session, true);
        assert_eq!(ws.len(), 2, "the missing file is not dropped or duplicated");
        let mut notes: Vec<_> = ws
            .take_restore_notes()
            .into_iter()
            .map(|(id, state)| {
                let t = &ws.tabs()[ws.position(id).unwrap()];
                (
                    t.editor.file_name().unwrap(),
                    t.editor.document().text(),
                    state,
                )
            })
            .collect();
        notes.sort_by(|a, b| a.0.cmp(&b.0));
        assert_eq!(
            notes,
            [
                (
                    "changed.txt".into(),
                    "mine base\n".into(),
                    Restored::ChangedOnDisk
                ),
                ("gone.txt".into(), "mine base\n".into(), Restored::Missing),
            ]
        );
        assert_eq!(fs::read(&changed).unwrap(), b"theirs\n", "not overwritten");
        assert!(!gone.exists(), "not recreated");
    }

    /// Review repro: a quit attempt that hot-exits and is then abandoned
    /// (cancelled Save As, conflict) must not let a later quit treat the
    /// tab as kept: edits made after the first attempt were lost.
    #[test]
    fn edits_after_an_abandoned_quit_are_kept_by_the_next_one() {
        let dir = tempfile::tempdir().unwrap();
        let store = RecoveryStore::open(dir.path().join("r")).unwrap();
        let mut ws = Workspace::new(Some(store.clone()));
        ws.active_mut().editor.execute(Command::Insert("v1".into()));
        let first = ws.hot_exit(usize::MAX, WAIT).kept;
        assert_eq!(ws.first_unkept(&first), None);
        // The quit was abandoned; the user keeps typing.
        ws.active_mut()
            .editor
            .execute(Command::Insert(" v2".into()));
        ws.tick(Instant::now());
        ws.flush();
        assert_eq!(
            ws.first_unkept(&first),
            Some(0),
            "stale: must not be skipped"
        );
        let s = ws.session_with(None, &first);
        assert!(s.tabs.is_empty(), "not recorded as kept at an old revision");
        // The next attempt writes the new text.
        let second = ws.hot_exit(usize::MAX, WAIT).kept;
        assert_eq!(ws.first_unkept(&second), None);
        drop(ws);
        let texts: Vec<_> = snapshots(&store)
            .into_iter()
            .map(|e| e.snapshot.text)
            .collect();
        assert_eq!(texts, ["v1 v2"]);
    }

    /// Review repro: a second instance adopted the first one's live
    /// checkpoint under the same id, and its later hot exit overwrote the
    /// first instance's newer text ("old" instead of "old newer").
    #[test]
    fn a_running_instance_keeps_its_snapshots() {
        let dir = tempfile::tempdir().unwrap();
        let base = RecoveryStore::open(dir.path().join("r")).unwrap();
        let (lock_a, store_a) = base.claim_owner().unwrap();
        let mut a = Workspace::new(Some(store_a));
        a.active_mut().editor.execute(Command::Insert("old".into()));
        a.hot_exit(usize::MAX, WAIT); // a checkpoint on disk; A keeps running

        let (_lock_b, store_b) = base.claim_owner().unwrap();
        let (mut b, _, restored) = Workspace::startup(Some(store_b.clone()), snapshots(&base), &[]);
        assert_eq!(restored, 0, "A's snapshot is not B's to restore");
        assert_eq!(b.other_instances(), 1, "A runs; B shifts its window");
        b.hot_exit(usize::MAX, WAIT);

        a.active_mut()
            .editor
            .execute(Command::Insert(" newer".into()));
        a.hot_exit(usize::MAX, WAIT);
        drop(b);
        let texts: Vec<_> = snapshots(&base)
            .into_iter()
            .map(|e| e.snapshot.text)
            .collect();
        assert_eq!(texts, ["old newer"]);

        // Once A is gone, its snapshot is restored by the next start.
        drop((a, lock_a));
        let (_lock_c, store_c) = base.claim_owner().unwrap();
        let (c, _, restored) = Workspace::startup(Some(store_c), snapshots(&base), &[]);
        assert_eq!(restored, 1);
        assert_eq!(c.active().editor.document().text(), "old newer");
        assert_eq!(c.other_instances(), 1, "B still runs, A is gone");
    }

    /// A restored snapshot moves to the tab's own id; the old one goes only
    /// if it is unchanged, so a write made meanwhile is never lost.
    #[test]
    fn adopted_snapshots_get_a_new_id_and_a_changed_original_stays() {
        use text3_io::TextEncoding;
        use text3_io::recovery::Snapshot;
        let dir = tempfile::tempdir().unwrap();
        let store = RecoveryStore::open(dir.path().join("r")).unwrap();
        let snap = |t: &str| Snapshot {
            path: None,
            encoding: TextEncoding::Utf8,
            text: t.into(),
            base: None,
        };
        store.write("old-1", &snap("one")).unwrap();
        store.write("old-2", &snap("two")).unwrap();
        let seen = snapshots(&store);
        // Someone writes old-2 again after it was listed.
        store.write("old-2", &snap("two, later")).unwrap();
        let (ws, _, restored) = Workspace::startup(Some(store.clone()), seen, &[]);
        assert_eq!(restored, 2);
        assert!(
            ws.tabs()
                .iter()
                .all(|t| t.recovery_id().is_some_and(|id| !id.starts_with("old")))
        );
        let mut on_disk: Vec<_> = snapshots(&store)
            .into_iter()
            .map(|e| (e.id.starts_with("old"), e.snapshot.text))
            .collect();
        on_disk.sort();
        assert_eq!(
            on_disk,
            [
                (false, "one".into()),
                (false, "two".into()),
                (true, "two, later".into()),
            ]
        );
    }

    /// A rename keeps a tab's unsaved edits and undo, rewrites its recovery
    /// snapshot under the new path, and saving writes the new file only
    /// (#928).
    #[test]
    fn renamed_folder_retargets_clean_and_dirty_tabs_and_snapshots() {
        let dir = tempfile::tempdir().unwrap();
        let store = RecoveryStore::open(dir.path().join("r")).unwrap();
        let old = dir.path().join("kansio ä");
        fs::create_dir_all(old.join("sub")).unwrap();
        let (clean, dirty) = (old.join("clean.txt"), old.join("sub/dirty ö.txt"));
        let other = dir.path().join("other.txt");
        fs::write(&clean, "c\r\n").unwrap();
        fs::write(&dirty, "d\n").unwrap();
        fs::write(&other, "o").unwrap();
        let mut ws = Workspace::new(Some(store.clone()));
        ws.open(&clean).unwrap();
        ws.open(&dirty).unwrap();
        ws.open(&other).unwrap();
        ws.activate(1);
        ws.active_mut()
            .editor
            .execute(Command::Insert("typed ".into()));
        ws.close(0);
        let hit = ws.tabs_under(&old);
        assert_eq!(
            hit.len(),
            1,
            "the closed tab and the other file are not hit"
        );
        let new = dir.path().join("uusi nimi");
        fs::rename(&old, &new).unwrap();
        assert_eq!(ws.retarget_tabs(&hit, &old, &new), 1);
        let ed = &ws.tabs()[0].editor;
        assert_eq!(ed.file().unwrap().path, new.join("sub/dirty ö.txt"));
        assert!(ed.document().is_dirty(), "unsaved edits stay");
        assert_eq!(ws.tabs()[1].editor.file().unwrap().path, other);
        ws.flush();
        let snaps = snapshots(&store);
        assert_eq!(snaps.len(), 1);
        assert_eq!(snaps[0].snapshot.path, Some(new.join("sub/dirty ö.txt")));
        assert_eq!(snaps[0].snapshot.text, "typed d\n");
        ws.activate(0);
        assert!(matches!(
            ws.active_mut().editor.save(),
            crate::SaveOutcome::Saved
        ));
        assert_eq!(fs::read(new.join("sub/dirty ö.txt")).unwrap(), b"typed d\n");
        assert!(!dirty.exists(), "nothing written at the old path");
        // The closed tab follows, so Reopen Closed Tab finds the file.
        let reopened = ws.reopen_closed().unwrap().unwrap();
        assert_eq!(
            ws.tabs()[reopened].editor.file().unwrap().path,
            new.join("clean.txt")
        );
    }

    /// A file moved to the trash leaves its tab open with the text; saving
    /// creates it again but never replaces a file that appeared (#928).
    #[test]
    fn trashed_file_keeps_its_tab_and_save_recreates_it() {
        let dir = tempfile::tempdir().unwrap();
        let f = dir.path().join("gone ä.txt");
        fs::write(&f, "text\n").unwrap();
        let mut ws = Workspace::new(None);
        ws.open(&f).unwrap();
        ws.active_mut()
            .editor
            .execute(Command::Insert("more ".into()));
        let hit = ws.tabs_under(&f);
        assert_eq!(hit, vec![(ws.active().id, PathBuf::new())]);
        fs::remove_file(&f).unwrap();
        ws.mark_tabs_missing(&hit);
        assert!(ws.active().editor.is_missing());
        fs::write(&f, "someone else").unwrap();
        assert!(matches!(
            ws.active_mut().editor.save(),
            crate::SaveOutcome::Conflict
        ));
        assert_eq!(fs::read(&f).unwrap(), b"someone else");
        fs::remove_file(&f).unwrap();
        assert!(matches!(
            ws.active_mut().editor.save(),
            crate::SaveOutcome::Saved
        ));
        assert_eq!(fs::read(&f).unwrap(), b"more text\n");
    }

    /// #1190: a clean tab whose file is gone holds the only copy: hot exit
    /// keeps it and it comes back at the next start.
    #[test]
    fn hot_exit_keeps_a_tab_whose_file_is_gone() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.txt");
        std::fs::write(&path, "only copy\r\n").unwrap();
        let store = RecoveryStore::open(dir.path().join("recovery")).unwrap();
        let mut ws = Workspace::new(Some(store.clone()));
        ws.open(&path).unwrap();
        std::fs::remove_file(&path).unwrap();
        ws.tab_mut(0).unwrap().editor.mark_missing();
        assert_eq!(ws.first_unkept(&[]), Some(0));
        let out = ws.hot_exit(MAX_TEXT, Duration::from_secs(10));
        assert!(out.failed.is_empty() && out.kept.len() == 1);
        assert_eq!(ws.first_unkept(&out.kept), None);
        let snapshots = store
            .list()
            .unwrap()
            .into_iter()
            .filter_map(Result::ok)
            .collect();
        let (ws, ..) = Workspace::startup(Some(store), snapshots, &[]);
        assert_eq!(ws.active().editor.document().text(), "only copy\r\n");
        assert!(ws.active().editor.is_missing());
    }

    /// #1236: a file that may be written in a folder that may not, also
    /// after its encoding was chosen again and under a new name.
    #[cfg(unix)]
    #[test]
    fn a_file_in_a_closed_folder_is_saved() {
        use std::os::unix::fs::PermissionsExt;
        let d = tempfile::tempdir().unwrap();
        let dir = d.path().join("closed");
        std::fs::create_dir(&dir).unwrap();
        let (path, other) = (dir.join("mine.txt"), dir.join("other.txt"));
        std::fs::write(&path, "a").unwrap();
        std::fs::write(&other, "b").unwrap();
        struct Reopen(PathBuf);
        impl Drop for Reopen {
            fn drop(&mut self) {
                let open = std::fs::Permissions::from_mode(0o755);
                let _ = std::fs::set_permissions(&self.0, open);
            }
        }
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o555)).unwrap();
        let _reopen = Reopen(dir.clone());
        if std::fs::write(dir.join("probe"), "").is_ok() {
            eprintln!("skipped: root may write everywhere");
            return;
        }
        let store = RecoveryStore::open(d.path().join("recovery")).unwrap();
        let mut ws = Workspace::new(Some(store));
        ws.open(&path).unwrap();
        let edit = |ws: &mut Workspace| {
            let insert = crate::Command::Insert("x".into());
            ws.active_mut().editor.execute(insert);
        };
        edit(&mut ws);
        assert!(matches!(
            ws.active_mut().editor.save(),
            crate::SaveOutcome::Saved
        ));
        ws.open_as(&path, text3_io::TextEncoding::Utf8).unwrap();
        edit(&mut ws);
        assert!(matches!(
            ws.active_mut().editor.save(),
            crate::SaveOutcome::Saved
        ));
        assert_eq!(std::fs::read_to_string(&path).unwrap().len(), 3);
        assert!(matches!(
            ws.active_mut().editor.save_as(&other),
            crate::SaveOutcome::Saved
        ));
        assert_eq!(std::fs::read_to_string(&other).unwrap().len(), 3);
    }
}
