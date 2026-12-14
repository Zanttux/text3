use super::*;
use std::cell::RefCell;
use std::path::PathBuf;
use text3_app::session::Session;
use text3_io::recovery::RecoveryStore;

thread_local! {
    /// The session file the stand-in folder panel looks at, and the
    /// files the session named when the panel opened.
    static SESSION: RefCell<Option<PathBuf>> = const { RefCell::new(None) };
    static SEEN: RefCell<Option<Vec<Option<PathBuf>>>> = const { RefCell::new(None) };
}

fn panel(_: Option<&Path>, _: &str) -> Option<PathBuf> {
    let named = SESSION
        .with(|s| s.borrow().clone())
        .and_then(|f| Session::load(&f))
        .map(|s| s.tabs.into_iter().map(|t| t.path).collect());
    SEEN.with(|s| *s.borrow_mut() = named);
    None // cancelled
}

/// A native dialog's modal loop draws no frames, so checkpoints would
/// wait until it closes (#606). Just before it opens, an untitled tab
/// typed in a moment ago is queued for the recovery folder without
/// waiting for the interval, a clean file tab is not, and the session
/// is on disk; within a quit attempt its session is left as recorded.
#[test]
fn unsaved_text_is_checkpointed_before_a_native_dialog_opens() {
    let dir = tempfile::tempdir().unwrap();
    let store = RecoveryStore::open(dir.path().join("recovery")).unwrap();
    let session_file = dir.path().join("session");
    let file = dir.path().join("clean.txt");
    std::fs::write(&file, "as is\r\n").unwrap();
    let mut ws = Workspace::new(Some(store.clone()));
    ws.active_mut()
        .editor
        .execute(text3_app::Command::Insert("typed just now".into()));
    ws.open(&file).unwrap();
    let mut shell = Shell::new(
        ws,
        Localizer::new(&["en-US"]).unwrap(),
        Vec::new(),
        0,
        Some(session_file.clone()),
        Settings::default(),
        None,
    );
    shell.folder_access = FolderAccess {
        denied: |_| false,
        choose: Some(panel),
    };
    SESSION.with(|s| *s.borrow_mut() = Some(session_file.clone()));

    assert!(shell.choose_folder(None, "").is_none());
    assert_eq!(
        SEEN.with(|s| s.borrow_mut().take()),
        Some(vec![Some(file.clone())]),
        "the session was on disk when the panel opened"
    );
    shell.ws.flush();
    let texts: Vec<String> = store
        .list()
        .unwrap()
        .into_iter()
        .flatten()
        .map(|e| e.snapshot.text)
        .collect();
    assert_eq!(texts, ["typed just now"], "only the unsaved tab");
    assert_eq!(std::fs::read(&file).unwrap(), b"as is\r\n");

    // During a quit attempt the session recorded at its start stays.
    std::fs::remove_file(&session_file).unwrap();
    shell.quit_recorded = true;
    shell.choose_folder(None, "");
    assert_eq!(SEEN.with(|s| s.borrow_mut().take()), None);
    assert!(!session_file.exists());
}

/// Every native file dialog is made in `Shell::native_dialog`, so none
/// opens without the checkpoint first (#606).
#[test]
fn file_dialogs_are_made_only_in_native_dialog() {
    // The shell is `shell.rs` plus every module under `shell/`, except
    // this file, which holds the needle and the assertion text.
    let src_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = vec![src_dir.join("shell.rs")];
    for e in std::fs::read_dir(src_dir.join("shell")).expect("src/shell") {
        let p = e.unwrap().path();
        if p.extension().is_some_and(|x| x == "rs")
            && p.file_name().is_some_and(|n| n != "native_dialog_tests.rs")
        {
            files.push(p);
        }
    }
    let needle = ["rfd", "::"].concat();
    let mut helper_files = 0;
    for file in files {
        // A Windows checkout may have CRLF line endings.
        let src = std::fs::read_to_string(&file)
            .unwrap()
            .replace("\r\n", "\n");
        let src = src.as_str();
        let range = src.find("    fn native_dialog<T>(").map(|start| {
            helper_files += 1;
            let end = start + src[start..].find("\n    }\n").expect("its end");
            assert_eq!(src[start..end].matches(&needle).count(), 2);
            start..end
        });
        let outside: Vec<usize> = src
            .match_indices(&needle)
            .map(|(i, _)| i)
            .filter(|i| !range.as_ref().is_some_and(|r| r.contains(i)))
            .map(|i| src[..i].lines().count())
            .collect();
        assert!(
            outside.is_empty(),
            "file dialog made outside native_dialog in {}: lines {outside:?}",
            file.display()
        );
    }
    assert_eq!(helper_files, 1, "native_dialog is defined in one file");
}
