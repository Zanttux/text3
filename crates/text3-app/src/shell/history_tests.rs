use super::*;
use text3_io::history::HistoryStore;

fn shell_with(store: &HistoryStore) -> Shell {
    let mut shell = Shell::new(
        Workspace::new(None),
        Localizer::new(&["en-US"]).unwrap(),
        Vec::new(),
        0,
        None,
        Settings::default(),
        None,
    );
    shell.set_history(Some(store.clone()));
    shell
}

/// Wait for the history threads started so far.
fn settle(shell: &mut Shell) {
    if let Some(job) = shell.history_job.take() {
        job.join().unwrap();
    }
    if let Some(job) = shell.purge_job.take() {
        job.join().unwrap().unwrap();
    }
}

fn contents(store: &HistoryStore, path: &Path) -> Vec<Vec<u8>> {
    let list = store.list(path).unwrap();
    list.iter().map(|v| v.read().unwrap()).collect()
}

/// Saving an opened file keeps the version it had when opened and the
/// saved one; a second save adds one more (#367).
#[test]
fn save_then_history_lists_original_and_saved() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("notes.txt");
    let original = b"\xEF\xBB\xBFone\r\ntwo \xC3\xA4\r\n"; // BOM, CRLF
    std::fs::write(&path, original).unwrap();
    let store = HistoryStore::open(dir.path().join("History")).unwrap();
    let mut shell = shell_with(&store);
    shell.open(&path);
    assert!(
        store.list(&path).unwrap().is_empty(),
        "opening records nothing"
    );
    shell.editor_mut().execute(Command::Insert("A".into()));
    assert!(shell.save());
    let first = std::fs::read(&path).unwrap();
    shell.editor_mut().execute(Command::Insert("B".into()));
    // Saved again before the first record finished: order is kept.
    assert!(shell.save());
    settle(&mut shell);
    let second = std::fs::read(&path).unwrap();
    assert_eq!(
        contents(&store, &path),
        [second, first, original.to_vec()],
        "newest first, byte-exact"
    );
}

/// Overwriting after an external change keeps the external version.
#[test]
fn overwrite_keeps_external_change() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("notes.txt");
    std::fs::write(&path, "mine\n").unwrap();
    let store = HistoryStore::open(dir.path().join("History")).unwrap();
    let mut shell = shell_with(&store);
    shell.open(&path);
    shell.editor_mut().execute(Command::Insert("edit ".into()));
    std::fs::write(&path, "theirs, longer\n").unwrap();
    let outcome = shell.editor_mut().save();
    assert!(matches!(outcome, SaveOutcome::Conflict));
    let outcome = shell.editor_mut().save_overwrite();
    assert!(shell.handle_save(outcome));
    settle(&mut shell);
    assert_eq!(
        contents(&store, &path),
        [b"edit mine\n".to_vec(), b"theirs, longer\n".to_vec()]
    );
}

/// Save As over another existing file keeps that file's old contents
/// in its own history.
#[test]
fn save_as_over_existing_file_keeps_it() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("a.txt");
    let other = dir.path().join("b.txt");
    std::fs::write(&path, "a\n").unwrap();
    std::fs::write(&other, "old b\n").unwrap();
    let store = HistoryStore::open(dir.path().join("History")).unwrap();
    let mut shell = shell_with(&store);
    shell.open(&path);
    let outcome = shell.editor_mut().save_as(&other);
    assert!(shell.handle_save(outcome));
    settle(&mut shell);
    assert_eq!(
        contents(&store, &other),
        [b"a\n".to_vec(), b"old b\n".to_vec()]
    );
    assert!(store.list(&path).unwrap().is_empty(), "a.txt was not saved");
}

/// A history thread that runs until `release` is dropped or sent to,
/// standing in for a slow earlier record the next one queues behind.
fn block_history(shell: &mut Shell) -> std::sync::mpsc::Sender<()> {
    let (release, wait) = std::sync::mpsc::channel::<()>();
    shell.history_job = Some(std::thread::spawn(move || {
        let _ = wait.recv();
    }));
    release
}

/// The record is filed under the file as it was when saved, also when the
/// file is away while the thread runs: on Windows the next save's replace
/// does that for a moment, and the version was filed where nobody looks
/// (#1072).
#[test]
fn record_is_filed_right_while_the_file_is_away() {
    let dir = tempfile::tempdir().unwrap();
    // Never the canonical spelling, as every plain path on Windows.
    std::fs::create_dir(dir.path().join("sub")).unwrap();
    let path = dir.path().join("sub").join("..").join("notes.txt");
    let away = dir.path().join("away.txt");
    std::fs::write(&path, "before\n").unwrap();
    let store = HistoryStore::open(dir.path().join("History")).unwrap();
    let mut shell = shell_with(&store);
    shell.open(&path);
    let release = block_history(&mut shell);
    shell.editor_mut().execute(Command::Insert("after ".into()));
    assert!(shell.save());
    std::fs::rename(&path, &away).unwrap();
    drop(release);
    settle(&mut shell);
    std::fs::rename(&away, &path).unwrap();
    assert_eq!(
        contents(&store, &path),
        [b"after before\n".to_vec(), b"before\n".to_vec()]
    );
}

/// Saving and quitting at once still keeps the save in history: exit
/// waits for the queued record (#384).
#[test]
fn exit_waits_for_queued_record() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("notes.txt");
    std::fs::write(&path, "before\n").unwrap();
    let store = HistoryStore::open(dir.path().join("History")).unwrap();
    let mut shell = shell_with(&store);
    shell.open(&path);
    let release = block_history(&mut shell);
    shell.editor_mut().execute(Command::Insert("after ".into()));
    assert!(shell.save());
    // The earlier record ends while quitting; exit waits for the
    // queued one behind it, whenever that is. The bound is far off so
    // a slow disk cannot end the wait first (#596); that it is bounded
    // is `exit_wait_for_history_is_bounded`.
    std::thread::spawn(move || release.send(()));
    let far = std::time::Duration::from_secs(120);
    assert!(shell.exit_by(far, None), "exit saw the records written");
    assert_eq!(
        contents(&store, &path),
        [b"after before\n".to_vec(), b"before\n".to_vec()]
    );
}

/// A clear cut off when the app last ended is finished at start, in
/// the background, without a save.
#[test]
fn cut_off_clear_is_finished_at_start() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("notes.txt");
    let root = dir.path().join("History");
    let store = HistoryStore::open(&root).unwrap();
    store
        .record(&path, b"old", text3_io::history::Retention::default())
        .unwrap();
    let folders = || {
        std::fs::read_dir(&root)
            .unwrap()
            .filter(|e| e.as_ref().unwrap().file_name() != "clearing")
            .count()
    };
    assert_eq!(folders(), 1);
    std::thread::sleep(std::time::Duration::from_millis(50));
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    std::fs::create_dir_all(root.join("clearing")).unwrap();
    std::fs::write(root.join("clearing").join(format!("1-{now}")), b"").unwrap();
    let store = HistoryStore::open(&root).unwrap();
    let mut shell = shell_with(&store);
    settle(&mut shell);
    assert!(!store.purge_pending());
    assert_eq!(folders(), 0, "old version and marker deleted");
}

/// Waiting returns only once the history thread has ended.
#[test]
fn wait_for_history_waits_for_the_job_to_end() {
    use std::sync::atomic::{AtomicBool, Ordering};
    let dir = tempfile::tempdir().unwrap();
    let store = HistoryStore::open(dir.path().join("History")).unwrap();
    let mut shell = shell_with(&store);
    let (release, wait) = std::sync::mpsc::channel::<()>();
    let ended = std::sync::Arc::new(AtomicBool::new(false));
    let flag = ended.clone();
    shell.history_job = Some(std::thread::spawn(move || {
        let _ = wait.recv();
        flag.store(true, Ordering::SeqCst);
    }));
    std::thread::spawn(move || release.send(()));
    let far = std::time::Instant::now() + std::time::Duration::from_secs(30);
    assert!(shell.wait_for_history(far));
    assert!(ended.load(Ordering::SeqCst));
    assert!(shell.history_job.is_none());
}

/// The wait at exit is bounded: a stuck history thread does not keep
/// the app from quitting.
#[test]
fn exit_wait_for_history_is_bounded() {
    let dir = tempfile::tempdir().unwrap();
    let store = HistoryStore::open(dir.path().join("History")).unwrap();
    let mut shell = shell_with(&store);
    let _release = block_history(&mut shell);
    let start = std::time::Instant::now();
    let done = shell.wait_for_history(start + std::time::Duration::from_millis(50));
    assert!(!done, "still running");
    assert!(start.elapsed() < std::time::Duration::from_secs(1));
    // Quitting too: the stuck thread is left behind, the app ends.
    let start = std::time::Instant::now();
    assert!(!shell.exit_by(std::time::Duration::from_millis(50), None));
    assert!(start.elapsed() < std::time::Duration::from_secs(1));
}

/// History gets the whole exit wait counted from the start of the
/// exit, and at least 2 s more after a slow hot exit (#596).
#[test]
fn exit_deadline_keeps_a_minimum_after_hot_exit() {
    let start = std::time::Instant::now();
    let s = std::time::Duration::from_secs;
    let wait = HISTORY_EXIT_WAIT;
    assert_eq!(history_exit_deadline(start, start, wait), start + wait);
    assert_eq!(
        history_exit_deadline(start, start + s(1), wait),
        start + wait,
        "a quick hot exit: the deadline is unchanged"
    );
    assert_eq!(
        history_exit_deadline(start, start + s(30), wait),
        start + s(32),
        "hot exit took longer than the whole wait"
    );
    let short = std::time::Duration::from_millis(50);
    assert_eq!(
        history_exit_deadline(start, start + s(1), short),
        start + s(1) + short,
        "a shorter wait is not lengthened"
    );
}

/// Without a thread the record is written on the calling thread,
/// after the earlier record it queues behind (#596).
#[test]
fn record_without_a_thread_is_written_in_order() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("notes.txt");
    std::fs::write(&path, "before\n").unwrap();
    let store = HistoryStore::open(dir.path().join("History")).unwrap();
    let mut shell = shell_with(&store);
    shell.open(&path);
    let release = block_history(&mut shell);
    std::thread::spawn(move || release.send(()));
    NO_HISTORY_THREADS.with(|f| f.set(true));
    shell.editor_mut().execute(Command::Insert("after ".into()));
    let saved = shell.save();
    NO_HISTORY_THREADS.with(|f| f.set(false));
    assert!(saved);
    assert!(shell.history_job.is_none(), "earlier record joined");
    assert_eq!(
        contents(&store, &path),
        [b"after before\n".to_vec(), b"before\n".to_vec()]
    );
}

/// The end of a Windows session waits no longer than its bound for a
/// stuck history thread either (#603).
#[test]
fn end_session_wait_is_bounded() {
    let dir = tempfile::tempdir().unwrap();
    let store = HistoryStore::open(dir.path().join("History")).unwrap();
    let mut shell = shell_with(&store);
    let _release = block_history(&mut shell);
    let start = std::time::Instant::now();
    let until = start + std::time::Duration::from_millis(50);
    assert!(!shell.exit_by(END_SESSION_WAIT, Some(until)));
    assert!(start.elapsed() < std::time::Duration::from_secs(1));
}

/// Records still queued when history is cleared do not come back
/// after it, and saves made after clearing are kept (#384).
#[test]
fn purge_drops_queued_records_and_keeps_later_ones() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("notes.txt");
    std::fs::write(&path, "one\n").unwrap();
    let store = HistoryStore::open(dir.path().join("History")).unwrap();
    let mut shell = shell_with(&store);
    shell.open(&path);
    shell.editor_mut().execute(Command::Insert("a".into()));
    assert!(shell.save());
    settle(&mut shell);
    assert_eq!(contents(&store, &path).len(), 2);
    let release = block_history(&mut shell);
    shell.editor_mut().execute(Command::Insert("b".into()));
    assert!(shell.save());
    shell.purge_history();
    drop(release);
    settle(&mut shell);
    assert!(contents(&store, &path).is_empty(), "queued record dropped");
    shell.editor_mut().execute(Command::Insert("c".into()));
    assert!(shell.save());
    settle(&mut shell);
    assert_eq!(
        contents(&store, &path),
        [b"abcone\n".to_vec(), b"abone\n".to_vec()]
    );
}
