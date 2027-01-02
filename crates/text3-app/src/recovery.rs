//! Crash-recovery checkpoints for the open document.
//!
//! While the document has unsaved changes, a snapshot is written at most
//! [`INTERVAL`] after the first unsaved edit, then again after later edits.
//! Writes run on a background thread so the UI never waits on disk. When the
//! document becomes clean (saved, or changes discarded) the snapshot is
//! removed.
//!
//! Hot exit ([`Recovery::write_now`]) writes the current text through the
//! same thread and waits for the result, so it lands after any checkpoint
//! still queued and the caller knows whether it reached disk.
//!
//! Text not yet queued is held beside the writer, so [`keep_all`] can write
//! it when the process has to end without the app's exit work (#1305).

use std::path::Path;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};
use std::thread;
use std::time::{Duration, Instant};

use text3_core::Revision;
use text3_io::recovery::{Entry, RecoveryStore, Snapshot};

use crate::Editor;

pub const INTERVAL: Duration = Duration::from_secs(2);

enum Job {
    /// The text travels as a rope snapshot (an O(1) clone) and becomes a
    /// string on the writer thread, so a checkpoint of a large document
    /// does not stall the UI.
    Write(String, PendingSnapshot),
    /// Write and report the result (hot exit).
    WriteNow(String, PendingSnapshot, Sender<std::io::Result<()>>),
    Remove(String),
    Flush(Sender<()>),
    /// The process ends: write the held text, if any, and otherwise try
    /// again what the last write could not; report whether nothing is left
    /// unwritten.
    Keep(Option<(String, PendingSnapshot)>, Sender<bool>),
    /// The process ends: remove the owner file, so the next start restores
    /// the snapshots at once.
    Release(Sender<()>),
    /// Tests: hold the writer until the sender is dropped or sends (not
    /// in release builds).
    #[cfg(any(test, debug_assertions))]
    Stall(Receiver<()>),
}

#[derive(Debug)]
struct PendingSnapshot {
    path: Option<std::path::PathBuf>,
    encoding: text3_io::TextEncoding,
    base: Option<text3_io::Fingerprint>,
    rope: ropey::Rope,
}

impl PendingSnapshot {
    fn of(editor: &Editor) -> Self {
        Self {
            path: editor.file().map(|f| f.path.clone()),
            encoding: editor.encoding(),
            base: editor.recovery_base(),
            rope: editor.document().rope().clone(),
        }
    }

    fn snapshot(&self) -> Snapshot {
        Snapshot {
            path: self.path.clone(),
            encoding: self.encoding,
            text: self.rope.to_string(),
            base: self.base.clone(),
        }
    }
}

/// The part of a [`Recovery`] that [`keep_all`] reaches.
#[derive(Debug)]
struct Live {
    jobs: Sender<Job>,
    /// The id and text of unsaved changes no write has been queued for.
    held: Mutex<Option<(String, PendingSnapshot)>>,
}

impl Live {
    fn held(&self) -> MutexGuard<'_, Option<(String, PendingSnapshot)>> {
        self.held.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Every [`Recovery`] of this process.
static LIVE: Mutex<Vec<Weak<Live>>> = Mutex::new(Vec::new());

/// What [`keep_all`] did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kept {
    /// This many tabs could not be written; 0 when every one was.
    But(usize),
    /// Recovery was never started, so nothing is kept.
    Off,
    /// Every tab has ended: the app's exit work has kept what it could.
    Ended,
}

/// Write every unsaved text that is not on disk, wait (at most `limit`)
/// for all writes and give up the owner file: for an end without the app's
/// exit work, as when the X server is gone (#1305). The texts are those of
/// the last frame. Callable from any thread.
pub fn keep_all(limit: Duration) -> Kept {
    let all = LIVE.lock().unwrap_or_else(PoisonError::into_inner);
    // One that has ended stays in the list, at least until the next starts.
    if all.is_empty() {
        return Kept::Off;
    }
    let live: Vec<_> = all.iter().filter_map(Weak::upgrade).collect();
    drop(all);
    if live.is_empty() {
        return Kept::Ended;
    }
    Kept::But(keep(&live, limit))
}

fn keep(live: &[Arc<Live>], limit: Duration) -> usize {
    let deadline = Instant::now() + limit;
    let left = || deadline.saturating_duration_since(Instant::now());
    let mut failed = 0;
    let mut writes = Vec::new();
    for l in live {
        let (tx, rx) = channel();
        // The guard lives across the send on purpose: a second caller that
        // finds nothing held must send after this one, so that it waits
        // for this write too.
        let mut held = l.held();
        match l.jobs.send(Job::Keep(held.take(), tx)) {
            Ok(()) => writes.push(rx),
            Err(_) => failed += 1,
        }
        drop(held);
    }
    for done in writes {
        if done.recv_timeout(left()) != Ok(true) {
            failed += 1;
        }
    }
    let releases: Vec<_> = live
        .iter()
        .filter_map(|l| {
            let (tx, rx) = channel();
            l.jobs.send(Job::Release(tx)).ok().map(|()| rx)
        })
        .collect();
    for done in releases {
        let _ = done.recv_timeout(left());
    }
    failed
}

/// Write `pending`; it stays in `unwritten` while it has not reached disk.
fn write(
    store: &RecoveryStore,
    pending: (String, PendingSnapshot),
    unwritten: &mut Option<(String, PendingSnapshot)>,
) -> std::io::Result<()> {
    let result = store.write(&pending.0, &pending.1.snapshot());
    *unwritten = result.is_err().then_some(pending);
    result
}

/// Why [`Recovery::write_now`] could not keep a buffer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeepError {
    /// Larger than a snapshot may be.
    TooLarge,
    /// The write failed (read-only or full disk, …) or did not finish in
    /// time; the reason is for display.
    Failed(String),
}

/// A hot-exit write sent by [`Recovery::send_now`], not yet confirmed.
#[derive(Debug)]
pub struct SentWrite {
    revision: Revision,
    done: Receiver<std::io::Result<()>>,
}

impl SentWrite {
    /// The revision of the text sent.
    pub fn revision(&self) -> Revision {
        self.revision
    }
}

#[derive(Debug)]
pub struct Recovery {
    id: String,
    /// Revision of the last snapshot sent to the writer.
    written: Option<Revision>,
    /// Revision [`Self::write_now`] last confirmed on disk.
    confirmed: Option<Revision>,
    due: Option<Instant>,
    /// A write was sent since the last removal: there may be a snapshot, or
    /// the writer may hold one it could not write.
    sent: bool,
    live: Arc<Live>,
    errors: Receiver<String>,
}

impl std::fmt::Debug for Job {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Job::Write(id, _) => write!(f, "Write({id})"),
            Job::WriteNow(id, ..) => write!(f, "WriteNow({id})"),
            Job::Remove(id) => write!(f, "Remove({id})"),
            Job::Flush(_) => write!(f, "Flush"),
            Job::Keep(..) => write!(f, "Keep"),
            Job::Release(_) => write!(f, "Release"),
            #[cfg(any(test, debug_assertions))]
            Job::Stall(_) => write!(f, "Stall"),
        }
    }
}

impl Recovery {
    /// Start the writer thread for `store`. `id` continues an existing
    /// snapshot (after restoring it) or starts a new one.
    pub fn start(store: RecoveryStore, id: Option<String>) -> Self {
        let (jobs, rx) = channel::<Job>();
        let (err_tx, errors) = channel();
        thread::Builder::new()
            .name("text3-recovery".into())
            .spawn(move || {
                // The last write, while it has not reached disk.
                let mut unwritten = None;
                for job in rx {
                    let result = match job {
                        Job::Write(id, p) => write(&store, (id, p), &mut unwritten),
                        Job::WriteNow(id, p, done) => {
                            let _ = done.send(write(&store, (id, p), &mut unwritten));
                            Ok(())
                        }
                        Job::Remove(id) => {
                            unwritten.take_if(|(u, _)| *u == id);
                            store.remove(&id)
                        }
                        Job::Keep(held, done) => {
                            let kept = held.or_else(|| unwritten.take()).is_none_or(|p| {
                                // Too large would only build the string to
                                // refuse it.
                                p.1.rope.len_bytes() <= text3_io::recovery::MAX_TEXT
                                    && write(&store, p, &mut unwritten).is_ok()
                            });
                            let _ = done.send(kept);
                            Ok(())
                        }
                        Job::Flush(done) => {
                            let _ = done.send(());
                            Ok(())
                        }
                        Job::Release(done) => {
                            store.release_owner();
                            let _ = done.send(());
                            Ok(())
                        }
                        #[cfg(any(test, debug_assertions))]
                        Job::Stall(release) => {
                            let _ = release.recv();
                            Ok(())
                        }
                    };
                    if let Err(e) = result {
                        let _ = err_tx.send(e.to_string());
                    }
                }
            })
            .map_err(|e| eprintln!("text3: recovery disabled: {e}"))
            .ok();
        let live = Arc::new(Live {
            jobs,
            held: Mutex::new(None),
        });
        let mut all = LIVE.lock().unwrap_or_else(PoisonError::into_inner);
        all.retain(|l| l.strong_count() > 0);
        all.push(Arc::downgrade(&live));
        drop(all);
        Self {
            id: id.unwrap_or_else(RecoveryStore::new_id),
            written: None,
            confirmed: None,
            due: None,
            sent: false,
            live,
            errors,
        }
    }

    /// Call every frame. Returns how long until the next checkpoint is due,
    /// so the UI can schedule a repaint.
    pub fn tick(&mut self, editor: &Editor, now: Instant) -> Option<Duration> {
        let doc = editor.document();
        if !editor.has_unkept_text() {
            self.due = None;
            self.confirmed = None;
            *self.live.held() = None;
            self.written = None;
            if std::mem::take(&mut self.sent) {
                let _ = self.live.jobs.send(Job::Remove(self.id.clone()));
            }
            return None;
        }
        if self.written == Some(doc.revision()) {
            *self.live.held() = None;
            return None;
        }
        let due = *self.due.get_or_insert(now + INTERVAL);
        if now < due {
            // O(1) for the text, and only until the checkpoint.
            *self.live.held() = Some((self.id.clone(), PendingSnapshot::of(editor)));
            return Some(due - now);
        }
        self.queue(editor);
        None
    }

    /// Queue a checkpoint of unsaved changes now, without waiting for the
    /// interval or for the write: before a native dialog, whose modal
    /// loop stops [`Self::tick`] for as long as it is open (#606).
    /// Returns whether one was queued (not when clean or already queued
    /// at this revision).
    pub fn checkpoint_now(&mut self, editor: &Editor) -> bool {
        let doc = editor.document();
        if !editor.has_unkept_text() || self.written == Some(doc.revision()) {
            return false;
        }
        self.queue(editor);
        true
    }

    /// The editor's file moved (renamed in the folder sidebar, #928): write
    /// the snapshot again now, so a crash before the next checkpoint
    /// restores the text under the new path, not the old one.
    pub fn path_changed(&mut self, editor: &Editor) {
        if editor.has_unkept_text() {
            self.queue(editor);
        }
    }

    fn queue(&mut self, editor: &Editor) {
        let snapshot = PendingSnapshot::of(editor);
        *self.live.held() = None;
        let _ = self.live.jobs.send(Job::Write(self.id.clone(), snapshot));
        self.written = Some(editor.document().revision());
        self.sent = true;
        self.due = None;
    }

    /// Drop the snapshot (changes were discarded) and start a fresh one for
    /// the next document.
    pub fn discard(&mut self) {
        *self.live.held() = None;
        let _ = self.live.jobs.send(Job::Remove(self.id.clone()));
        self.id = RecoveryStore::new_id();
        self.written = None;
        self.confirmed = None;
        self.due = None;
        self.sent = false;
    }

    /// Wait until queued writes and removals reach disk, at most `limit`.
    /// Call before the process exits.
    pub fn flush(&self, limit: Duration) {
        let (tx, rx) = channel();
        if self.live.jobs.send(Job::Flush(tx)).is_ok() {
            let _ = rx.recv_timeout(limit);
        }
    }

    /// Write the editor's current text now and wait (at most `limit`) until
    /// it is on disk, for hot exit. Texts longer than `max_len` bytes are
    /// not written. Earlier queued checkpoints land first, so they cannot
    /// replace this one.
    pub fn write_now(
        &mut self,
        editor: &Editor,
        max_len: usize,
        limit: Duration,
    ) -> Result<(), KeepError> {
        match self.send_now(editor, max_len)? {
            Some(sent) => self.confirm(sent, Instant::now() + limit),
            None => Ok(()),
        }
    }

    /// The first half of [`Self::write_now`]: send the editor's current
    /// text to the writer without waiting. `None` when that text is
    /// already confirmed on disk. Hot exit sends every tab's text first and
    /// then waits for all of them against one deadline (#603).
    pub fn send_now(
        &mut self,
        editor: &Editor,
        max_len: usize,
    ) -> Result<Option<SentWrite>, KeepError> {
        let doc = editor.document();
        if self.confirmed == Some(doc.revision()) {
            return Ok(None); // already on disk, nothing queued after it
        }
        // UTF-8 length without building the string.
        if doc.rope().len_bytes() > max_len {
            return Err(KeepError::TooLarge);
        }
        let (tx, rx) = channel();
        let job = Job::WriteNow(self.id.clone(), PendingSnapshot::of(editor), tx);
        // Older than this write; it must not replace it.
        *self.live.held() = None;
        self.sent = true;
        if self.live.jobs.send(job).is_err() {
            return Err(KeepError::Failed("recovery is not running".into()));
        }
        Ok(Some(SentWrite {
            revision: doc.revision(),
            done: rx,
        }))
    }

    /// The second half of [`Self::write_now`]: wait until `deadline` for
    /// the write [`Self::send_now`] sent.
    pub fn confirm(&mut self, sent: SentWrite, deadline: Instant) -> Result<(), KeepError> {
        match sent
            .done
            .recv_timeout(deadline.saturating_duration_since(Instant::now()))
        {
            Ok(result) => self.confirmed_as(&sent, result),
            Err(_) => Err(KeepError::Failed("timed out".into())),
        }
    }

    /// [`Self::confirm`] without waiting: `None` while the write is still
    /// out (a quit that keeps drawing frames asks each frame, #604).
    pub fn poll(&mut self, sent: &SentWrite) -> Option<Result<(), KeepError>> {
        match sent.done.try_recv() {
            Ok(result) => Some(self.confirmed_as(sent, result)),
            Err(std::sync::mpsc::TryRecvError::Empty) => None,
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                Some(Err(KeepError::Failed("recovery is not running".into())))
            }
        }
    }

    fn confirmed_as(
        &mut self,
        sent: &SentWrite,
        result: std::io::Result<()>,
    ) -> Result<(), KeepError> {
        match result {
            Ok(()) => {
                self.written = Some(sent.revision);
                self.confirmed = self.written;
                self.due = None;
                Ok(())
            }
            Err(e) => Err(KeepError::Failed(e.to_string())),
        }
    }

    /// Tests: hold the writer thread until the returned sender sends or is
    /// dropped (a disk that does not answer). Not in release builds.
    #[cfg(any(test, debug_assertions))]
    #[doc(hidden)]
    pub fn stall(&self) -> Sender<()> {
        let (release, wait) = channel();
        let _ = self.live.jobs.send(Job::Stall(wait));
        release
    }

    /// The snapshot's identifier in the store.
    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn take_error(&self) -> Option<String> {
        self.errors.try_iter().last()
    }
}

/// Choose the snapshot to restore at startup: the newest one for `path`
/// if a path was given, otherwise the newest overall. Damaged snapshots
/// are skipped (and left on disk).
pub fn pick(entries: Vec<Entry>, path: Option<&Path>) -> Option<Entry> {
    entries.into_iter().find(|e| match path {
        Some(p) => e.snapshot.path.as_deref() == Some(p),
        None => true,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Command;

    /// [`keep_all`] for these only: other tests' recoveries are live too.
    fn keep_recoveries(recoveries: &[&Recovery], limit: Duration) -> usize {
        let live: Vec<_> = recoveries.iter().map(|r| r.live.clone()).collect();
        keep(&live, limit)
    }

    fn wait_for(store: &RecoveryStore, n: usize) -> Vec<Entry> {
        for _ in 0..200 {
            let list: Vec<_> = store
                .list()
                .unwrap()
                .into_iter()
                .filter_map(Result::ok)
                .collect();
            if list.len() == n {
                return list;
            }
            thread::sleep(Duration::from_millis(10));
        }
        panic!("expected {n} snapshots");
    }

    #[test]
    fn checkpoint_after_interval_then_removed_when_clean() {
        let dir = tempfile::tempdir().unwrap();
        let store = RecoveryStore::open(dir.path()).unwrap();
        let mut rec = Recovery::start(store.clone(), None);
        let mut ed = Editor::new();
        let t0 = Instant::now();
        assert_eq!(rec.tick(&ed, t0), None, "clean: nothing to do");

        ed.execute(Command::Insert("draft".into()));
        assert_eq!(rec.tick(&ed, t0), Some(INTERVAL));
        // Further typing does not postpone the deadline.
        ed.execute(Command::Insert("!".into()));
        assert_eq!(
            rec.tick(&ed, t0 + Duration::from_secs(1)),
            Some(Duration::from_secs(1))
        );
        assert_eq!(rec.tick(&ed, t0 + INTERVAL), None);
        let list = wait_for(&store, 1);
        assert_eq!(list[0].snapshot.text, "draft!");

        let path = dir.path().join("saved.txt");
        assert!(matches!(ed.save_as(&path), crate::SaveOutcome::Saved));
        rec.tick(&ed, t0 + INTERVAL * 2);
        wait_for(&store, 0);
    }

    #[test]
    fn discard_removes_snapshot() {
        let dir = tempfile::tempdir().unwrap();
        let store = RecoveryStore::open(dir.path()).unwrap();
        let mut rec = Recovery::start(store.clone(), None);
        let mut ed = Editor::new();
        ed.execute(Command::Insert("x".into()));
        let t0 = Instant::now();
        rec.tick(&ed, t0);
        rec.tick(&ed, t0 + INTERVAL);
        wait_for(&store, 1);
        rec.discard();
        rec.flush(Duration::from_secs(5));
        assert_eq!(store.list().unwrap().len(), 0, "flush waits for removal");
    }

    #[test]
    fn restore_reopens_file_with_recovered_text_as_undoable_edit() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("doc.txt");
        std::fs::write(&path, "on disk\r\n").unwrap();
        let snap = Snapshot {
            path: Some(path.clone()),
            encoding: text3_io::TextEncoding::Utf8,
            text: "recovered\r\n".into(),
            base: None,
        };
        let mut ed = Editor::restore(&snap);
        assert_eq!(ed.document().text(), "recovered\r\n");
        assert!(ed.document().is_dirty());
        assert_eq!(ed.file_name().as_deref(), Some("doc.txt"));
        ed.execute(Command::Undo);
        assert_eq!(ed.document().text(), "on disk\r\n");
        assert!(!ed.document().is_dirty());
    }

    #[test]
    fn restore_of_a_deleted_file_keeps_its_path_and_save_recreates_it() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("gone.txt");
        let snap = Snapshot {
            path: Some(path.clone()),
            encoding: text3_io::TextEncoding::Utf8Bom,
            text: "keep me".into(),
            base: Some(text3_io::Fingerprint::from_parts(3, None, 1)),
        };
        let (mut ed, state) = Editor::restore_checked(&snap);
        assert_eq!(state, crate::editor::Restored::Missing);
        assert_eq!(ed.document().text(), "keep me");
        assert!(ed.document().is_dirty());
        assert!(ed.is_missing());
        assert_eq!(ed.file().map(|f| f.path.clone()), Some(path.clone()));
        assert_eq!(ed.encoding(), text3_io::TextEncoding::Utf8Bom);
        assert!(!path.exists(), "restoring writes nothing");

        // A file that appeared there meanwhile is not replaced silently.
        std::fs::write(&path, "someone else").unwrap();
        assert!(matches!(ed.save(), crate::SaveOutcome::Conflict));
        assert_eq!(std::fs::read(&path).unwrap(), b"someone else");
        std::fs::remove_file(&path).unwrap();
        assert!(matches!(ed.save(), crate::SaveOutcome::Saved));
        assert_eq!(std::fs::read(&path).unwrap(), b"\xEF\xBB\xBFkeep me");
        assert!(!ed.is_missing());
    }

    /// The disk state at load time, as a snapshot records it.
    fn base_of(path: &Path) -> text3_io::Fingerprint {
        Editor::open(path)
            .unwrap()
            .file()
            .unwrap()
            .fingerprint()
            .clone()
    }

    #[test]
    fn restore_after_an_external_change_keeps_both_and_save_asks() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("doc.txt");
        std::fs::write(&path, "original\n").unwrap();
        let snap = Snapshot {
            path: Some(path.clone()),
            encoding: text3_io::TextEncoding::Utf8,
            text: "original\nmy edit\n".into(),
            base: Some(base_of(&path)),
        };
        std::fs::write(&path, "their edit\n").unwrap();
        let (mut ed, state) = Editor::restore_checked(&snap);
        assert_eq!(state, crate::editor::Restored::ChangedOnDisk);
        assert_eq!(ed.document().text(), "original\nmy edit\n");
        assert!(ed.document().is_dirty());
        assert!(matches!(ed.save(), crate::SaveOutcome::Conflict));
        assert_eq!(std::fs::read(&path).unwrap(), b"their edit\n");
        // Undo shows what is on disk now.
        ed.execute(Command::Undo);
        assert_eq!(ed.document().text(), "their edit\n");
    }

    #[test]
    fn restore_on_an_unchanged_or_only_touched_file_applies_the_edits() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("doc.txt");
        std::fs::write(&path, "same\n").unwrap();
        let snap = Snapshot {
            path: Some(path.clone()),
            encoding: text3_io::TextEncoding::Utf8,
            text: "same\nmore\n".into(),
            base: Some(base_of(&path)),
        };
        // Same bytes, new modification time.
        thread::sleep(Duration::from_millis(20));
        std::fs::write(&path, "same\n").unwrap();
        let (mut ed, state) = Editor::restore_checked(&snap);
        assert_eq!(state, crate::editor::Restored::Applied);
        assert!(matches!(ed.save(), crate::SaveOutcome::Saved));
        assert_eq!(std::fs::read(&path).unwrap(), b"same\nmore\n");
    }

    #[test]
    fn restore_keeps_a_legacy_encoding_and_crlf_byte_exact() {
        let latin1 = text3_io::TextEncoding::Legacy(encoding_rs::WINDOWS_1252);
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("vanha.txt");
        std::fs::write(&path, b"p\xe4iv\xe4\r\n").unwrap();
        let base = Editor::open_as(&path, latin1)
            .unwrap()
            .file()
            .unwrap()
            .fingerprint()
            .clone();
        let snap = Snapshot {
            path: Some(path.clone()),
            encoding: latin1,
            text: "p\u{e4}iv\u{e4}\r\nyö\r\n".into(),
            base: Some(base),
        };
        let (mut ed, state) = Editor::restore_checked(&snap);
        assert_eq!(state, crate::editor::Restored::Applied);
        assert_eq!(ed.encoding(), latin1);
        assert_eq!(ed.line_ending(), text3_core::LineEnding::CrLf);
        assert!(matches!(ed.save(), crate::SaveOutcome::Saved));
        assert_eq!(std::fs::read(&path).unwrap(), b"p\xe4iv\xe4\r\ny\xf6\r\n");
    }

    #[test]
    fn write_now_is_on_disk_when_it_returns() {
        let dir = tempfile::tempdir().unwrap();
        let store = RecoveryStore::open(dir.path()).unwrap();
        let mut rec = Recovery::start(store.clone(), None);
        let mut ed = Editor::new();
        ed.execute(Command::Insert("first".into()));
        let t0 = Instant::now();
        rec.tick(&ed, t0);
        rec.tick(&ed, t0 + INTERVAL); // a checkpoint is queued
        ed.execute(Command::Insert(" second".into()));
        rec.write_now(&ed, usize::MAX, Duration::from_secs(10))
            .unwrap();
        let list: Vec<_> = store
            .list()
            .unwrap()
            .into_iter()
            .map(|r| r.unwrap())
            .collect();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].id, rec.id());
        assert_eq!(list[0].snapshot.text, "first second", "not the queued one");
        // Nothing more to write for this revision.
        assert_eq!(rec.tick(&ed, t0 + INTERVAL * 3), None);
    }

    #[test]
    fn write_now_refuses_a_text_over_the_limit() {
        let dir = tempfile::tempdir().unwrap();
        let store = RecoveryStore::open(dir.path()).unwrap();
        let mut rec = Recovery::start(store.clone(), None);
        let mut ed = Editor::new();
        ed.execute(Command::Insert("ääää".into())); // 8 bytes
        assert_eq!(
            rec.write_now(&ed, 7, Duration::from_secs(10)),
            Err(KeepError::TooLarge)
        );
        rec.write_now(&ed, 8, Duration::from_secs(10)).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn write_now_reports_a_read_only_store() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let rdir = dir.path().join("r");
        let store = RecoveryStore::open(&rdir).unwrap();
        std::fs::set_permissions(&rdir, std::fs::Permissions::from_mode(0o500)).unwrap();
        if std::fs::write(rdir.join("probe"), b"x").is_ok() {
            return; // running as root: permissions are not enforced
        }
        let mut rec = Recovery::start(store, None);
        let mut ed = Editor::new();
        ed.execute(Command::Insert("x".into()));
        let r = rec.write_now(&ed, usize::MAX, Duration::from_secs(10));
        std::fs::set_permissions(&rdir, std::fs::Permissions::from_mode(0o700)).unwrap();
        assert!(matches!(r, Err(KeepError::Failed(_))), "{r:?}");
    }

    fn texts(store: &RecoveryStore) -> Vec<String> {
        let mut texts: Vec<_> = store
            .list()
            .unwrap()
            .into_iter()
            .map(|e| e.unwrap().snapshot.text)
            .collect();
        texts.sort();
        texts
    }

    /// The X server is gone (#1305): what was typed since the last
    /// checkpoint, or before the first one, is written.
    #[test]
    fn keep_all_writes_what_no_checkpoint_has_taken_yet() {
        let dir = tempfile::tempdir().unwrap();
        let store = RecoveryStore::open(dir.path()).unwrap();
        let (lock, owned) = store.claim_owner().unwrap();
        let owner_file = dir.path().join(format!("{}.owner", lock.id()));
        let t0 = Instant::now();

        let mut first = Recovery::start(owned.clone(), None);
        let mut never_written = Editor::new();
        never_written.execute(Command::Insert("typed just now".into()));
        first.tick(&never_written, t0);

        let mut second = Recovery::start(owned, None);
        let mut after_checkpoint = Editor::new();
        after_checkpoint.execute(Command::Insert("one".into()));
        second.tick(&after_checkpoint, t0);
        second.tick(&after_checkpoint, t0 + INTERVAL);
        after_checkpoint.execute(Command::Insert(" two".into()));
        second.tick(&after_checkpoint, t0 + INTERVAL);

        assert_eq!(
            keep_recoveries(&[&first, &second], LIMIT),
            0,
            "nothing failed"
        );
        assert_eq!(texts(&store), ["one two", "typed just now"]);
        // The next start restores them at once, not when the owner goes stale.
        assert!(!owner_file.exists());
        drop(lock);
    }

    /// Nothing is brought back: not a discarded text, not one that was
    /// saved, and a later write is not replaced by an older held one.
    #[test]
    fn keep_all_brings_nothing_old_back() {
        let dir = tempfile::tempdir().unwrap();
        let store = RecoveryStore::open(dir.path().join("r")).unwrap();
        let t0 = Instant::now();

        let mut discarded = Recovery::start(store.clone(), None);
        let mut ed = Editor::new();
        ed.execute(Command::Insert("discarded".into()));
        discarded.tick(&ed, t0);
        discarded.discard();

        let mut saved = Recovery::start(store.clone(), None);
        let mut ed = Editor::new();
        ed.execute(Command::Insert("saved".into()));
        saved.tick(&ed, t0);
        assert!(matches!(
            ed.save_as(&dir.path().join("f.txt")),
            crate::SaveOutcome::Saved
        ));
        saved.tick(&ed, t0);

        let mut newer = Recovery::start(store.clone(), None);
        let mut ed = Editor::new();
        ed.execute(Command::Insert("old".into()));
        newer.tick(&ed, t0);
        ed.execute(Command::Insert(" and new".into()));
        newer.write_now(&ed, usize::MAX, LIMIT).unwrap();

        assert_eq!(keep_recoveries(&[&discarded, &saved, &newer], LIMIT), 0);
        assert_eq!(texts(&store), ["old and new"]);
    }

    #[cfg(unix)]
    #[test]
    fn keep_all_counts_what_it_could_not_write() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let rdir = dir.path().join("r");
        let store = RecoveryStore::open(&rdir).unwrap();
        let mut rec = Recovery::start(store, None);
        let mut ed = Editor::new();
        ed.execute(Command::Insert("x".into()));
        rec.tick(&ed, Instant::now());
        std::fs::set_permissions(&rdir, std::fs::Permissions::from_mode(0o500)).unwrap();
        let enforced = std::fs::write(rdir.join("probe"), b"x").is_err(); // not root
        let failed = keep_recoveries(&[&rec], LIMIT);
        std::fs::set_permissions(&rdir, std::fs::Permissions::from_mode(0o700)).unwrap();
        assert!(!enforced || failed == 1, "{failed}");
    }

    /// A checkpoint the disk refused is not called kept, and is written
    /// once it can be.
    #[cfg(unix)]
    #[test]
    fn keep_all_counts_a_checkpoint_that_failed_and_tries_it_again() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let rdir = dir.path().join("r");
        let store = RecoveryStore::open(&rdir).unwrap();
        let mode = |m| std::fs::set_permissions(&rdir, std::fs::Permissions::from_mode(m)).unwrap();
        mode(0o500);
        if std::fs::write(rdir.join("probe"), b"x").is_ok() {
            return; // running as root: permissions are not enforced
        }
        let mut rec = Recovery::start(store.clone(), None);
        let mut ed = Editor::new();
        ed.execute(Command::Insert("refused".into()));
        let t0 = Instant::now();
        rec.tick(&ed, t0);
        rec.tick(&ed, t0 + INTERVAL);
        rec.flush(LIMIT);
        let failed = keep_recoveries(&[&rec], LIMIT);
        mode(0o700);
        assert_eq!(failed, 1, "the failed checkpoint is not kept");
        assert_eq!(keep_recoveries(&[&rec], LIMIT), 0);
        assert_eq!(texts(&store), ["refused"]);
    }

    /// A write that failed does not bring back a text saved since.
    #[cfg(unix)]
    #[test]
    fn keep_all_forgets_a_failed_write_of_a_saved_text() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let rdir = dir.path().join("r");
        let store = RecoveryStore::open(&rdir).unwrap();
        let mode = |m| std::fs::set_permissions(&rdir, std::fs::Permissions::from_mode(m)).unwrap();
        let mut rec = Recovery::start(store.clone(), None);
        let mut ed = Editor::new();
        ed.execute(Command::Insert("saved since".into()));
        mode(0o500);
        if std::fs::write(rdir.join("probe"), b"x").is_ok() {
            return; // running as root: permissions are not enforced
        }
        let _ = rec.write_now(&ed, usize::MAX, LIMIT);
        mode(0o700);
        assert!(matches!(
            ed.save_as(&dir.path().join("f.txt")),
            crate::SaveOutcome::Saved
        ));
        rec.tick(&ed, Instant::now());
        assert_eq!(keep_recoveries(&[&rec], LIMIT), 0);
        assert_eq!(texts(&store), Vec::<String>::new());
    }

    const LIMIT: Duration = Duration::from_secs(10);
}
