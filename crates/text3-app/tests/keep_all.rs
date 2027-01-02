//! `keep_all` reaches every recovery of the process (#1305). A test binary
//! of its own: in the library's it would take other tests' texts too.

use std::time::{Duration, Instant};

use text3_app::recovery::{Kept, Recovery, keep_all};
use text3_app::{Command, Editor};
use text3_io::recovery::RecoveryStore;

#[test]
fn keep_all_writes_every_recovery_and_says_when_there_is_none() {
    let limit = Duration::from_secs(10);
    assert_eq!(keep_all(limit), Kept::Off);

    let dir = tempfile::tempdir().unwrap();
    let store = RecoveryStore::open(dir.path()).unwrap();
    let mut recovery = Recovery::start(store.clone(), None);
    let mut editor = Editor::new();
    editor.execute(Command::Insert("typed just now".into()));
    recovery.tick(&editor, Instant::now());
    assert_eq!(keep_all(limit), Kept::But(0));
    let texts: Vec<_> = store
        .list()
        .unwrap()
        .into_iter()
        .map(|e| e.unwrap().snapshot.text)
        .collect();
    assert_eq!(texts, ["typed just now"]);

    // After the app's own exit it is not said that recovery is off.
    drop(recovery);
    assert_eq!(keep_all(limit), Kept::Ended);
}
