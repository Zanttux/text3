//! Change marks, Next/Previous Change and Compare with Committed Version
//! in the shell (#466). The repository is written byte by byte (loose
//! objects with made-up ids), never by running `git`.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use text3_tools::changes::MarkKind;

use super::*;

/// A work tree whose `HEAD` holds `a.txt` with `committed`.
fn repo(dir: &Path, committed: &[u8]) -> PathBuf {
    repo_with(dir, "a.txt", committed)
}

/// A work tree in `dir` whose `HEAD` holds `name` with `committed`; the
/// path of that file (not written).
pub(super) fn repo_with(dir: &Path, name: &str, committed: &[u8]) -> PathBuf {
    let git = dir.join(".git");
    std::fs::create_dir_all(git.join("refs/heads")).unwrap();
    std::fs::write(git.join("HEAD"), "ref: refs/heads/main\n").unwrap();
    let mut n = 0u8;
    let salt = committed.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, &b| {
        (h ^ b as u64).wrapping_mul(0x100_0000_01b3)
    });
    let mut put = |kind: &str, body: &[u8]| -> Vec<u8> {
        n += 1;
        let mut id = vec![0x11u8; 20];
        id[0] = n;
        // Another commit of other text gets other ids.
        id[1..9].copy_from_slice(&salt.to_be_bytes());
        let hex: String = id.iter().map(|b| format!("{b:02x}")).collect();
        let mut raw = format!("{kind} {}\0", body.len()).into_bytes();
        raw.extend_from_slice(body);
        let d = git.join("objects").join(&hex[..2]);
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(
            d.join(&hex[2..]),
            miniz_oxide::deflate::compress_to_vec_zlib(&raw, 6),
        )
        .unwrap();
        id
    };
    let blob = put("blob", committed);
    let mut tree = format!("100644 {name}\0").into_bytes();
    tree.extend_from_slice(&blob);
    let tree = put("tree", &tree);
    let hex = |id: &[u8]| -> String { id.iter().map(|b| format!("{b:02x}")).collect() };
    let commit = put(
        "commit",
        format!(
            "tree {}\nauthor A <a@example.invalid> 0 +0000\n\nm\n",
            hex(&tree)
        )
        .as_bytes(),
    );
    std::fs::write(git.join("refs/heads/main"), format!("{}\n", hex(&commit))).unwrap();
    dir.join(name)
}

struct H {
    shell: Shell,
    ctx: egui::Context,
    frame: eframe::Frame,
    time: f64,
    dir: tempfile::TempDir,
}

impl H {
    fn new(change_marks: bool) -> Self {
        let settings = Settings {
            change_marks,
            ..Settings::default()
        };
        let shell = Shell::new(
            Workspace::new(None),
            Localizer::new(&["en-US"]).unwrap(),
            Vec::new(),
            0,
            None,
            settings,
            None,
        );
        Self {
            shell,
            ctx: egui::Context::default(),
            frame: eframe::Frame::_new_kittest(),
            time: 0.0,
            dir: tempfile::tempdir().unwrap(),
        }
    }

    fn frame(&mut self) {
        self.time += 1.0 / 60.0;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1000.0, 700.0),
            )),
            time: Some(self.time),
            focused: true,
            ..Default::default()
        };
        let (shell, frame) = (&mut self.shell, &mut self.frame);
        let mut out = self
            .ctx
            .run_ui(input, |ui| eframe::App::ui(shell, ui, frame));
        out.textures_delta.clear();
    }

    /// Frames until `done` (the marks are made on their own thread).
    fn until(&mut self, what: &str, done: impl Fn(&Self) -> bool) {
        let deadline = Instant::now() + Duration::from_secs(10);
        while !done(self) {
            assert!(Instant::now() < deadline, "waited for {what}");
            std::thread::sleep(Duration::from_millis(20));
            self.frame();
        }
    }

    fn marks(&self) -> Vec<(std::ops::Range<usize>, MarkKind)> {
        self.shell
            .changes
            .marks(self.shell.ws.active().id)
            .map(|m| m.iter().map(|c| (c.lines.clone(), c.kind)).collect())
            .unwrap_or_default()
    }

    fn result(&self) -> Option<&(Revision, text3_app::gitmarks::Outcome)> {
        self.shell.changes.results.get(&self.shell.ws.active().id)
    }

    fn status(&self) -> String {
        self.shell.status.clone().map(|s| s.0).unwrap_or_default()
    }

    fn line(&self) -> usize {
        let ed = self.shell.editor();
        ed.document()
            .rope()
            .char_to_line(ed.selections().primary().head)
    }
}

/// A CR LF checkout of an LF commit shows no marks; an edit marks its
/// line only; Next/Previous Change go there and say where they went.
#[test]
fn crlf_checkout_marks_only_the_edited_line() {
    let mut h = H::new(true);
    let path = repo(h.dir.path(), b"one\ntwo\nthree\nfour\n");
    std::fs::write(&path, "one\r\ntwo\r\nthree\r\nfour\r\n").unwrap();
    h.shell.open(&path);
    h.frame();
    assert!(
        h.shell.changes.worker.is_none(),
        "nothing on the first frame"
    );
    h.until("the first marks", |h| h.result().is_some());
    assert_eq!(h.marks(), [], "line ends alone are no change");
    h.shell.dispatch(MenuAction::NextChange, &h.ctx.clone());
    assert_eq!(h.status(), "No changes since the last commit.");

    // Change "three", add a line after "four".
    h.shell.editor_mut().go_to(2, 0);
    h.shell
        .editor_mut()
        .execute(text3_app::Command::Insert("3".into()));
    let end = h.shell.editor().document().len_chars();
    h.shell.editor_mut().replace_range(end..end, "five\r\n");
    let rev = h.shell.editor().document().revision();
    h.until("marks for the edit", |h| {
        h.result().is_some_and(|r| r.0 == rev)
    });
    assert_eq!(
        h.marks(),
        [(2..3, MarkKind::Changed), (4..5, MarkKind::Added)]
    );
    h.shell.editor_mut().go_to(0, 0);
    let ctx = h.ctx.clone();
    h.shell.dispatch(MenuAction::NextChange, &ctx);
    assert_eq!(h.line(), 2);
    assert_eq!(h.status(), "Change 1 of 2, line 3, changed");
    h.shell.dispatch(MenuAction::NextChange, &ctx);
    assert_eq!(h.line(), 4);
    assert_eq!(h.status(), "Change 2 of 2, line 5, added");
    h.shell.dispatch(MenuAction::NextChange, &ctx);
    assert_eq!(h.line(), 2, "wraps to the first");
    h.shell.dispatch(MenuAction::PrevChange, &ctx);
    assert_eq!(h.line(), 4, "wraps to the last");

    // Compare: the committed text with the document's line ends, read on
    // the worker; the tab opens when it arrives.
    h.shell.dispatch(MenuAction::CompareCommitted, &ctx);
    h.until("the comparison", |h| !h.shell.compares.is_empty());
    let right = h
        .shell
        .compares
        .values()
        .find_map(|c| match &c.right {
            Side::Text { label, text } => Some((label.clone(), text.clone())),
            _ => None,
        })
        .expect("a comparison tab");
    assert_eq!(right.0, "Committed version");
    assert_eq!(right.1, "one\r\ntwo\r\nthree\r\nfour\r\n");
}

/// Outside a repository: no marks, no message while editing, and the
/// commands say there is no committed version.
#[test]
fn outside_a_repository_is_silent() {
    let mut h = H::new(true);
    let path = h.dir.path().join("plain.txt");
    std::fs::write(&path, "a\nb\n").unwrap();
    h.shell.open(&path);
    h.frame();
    h.until("a result", |h| h.result().is_some());
    assert_eq!(h.marks(), []);
    assert!(h.shell.status.is_none(), "silent");
    assert!(!h.shell.enabled(MenuAction::CompareCommitted));
    assert!(!h.shell.enabled(MenuAction::NextChange));
}

/// With the setting off no reader starts while editing; Next Change
/// still works, made when asked.
#[test]
fn setting_off_starts_no_reader_until_asked() {
    let mut h = H::new(false);
    let path = repo(h.dir.path(), b"a\nb\n");
    std::fs::write(&path, "a\nB\n").unwrap();
    h.shell.open(&path);
    for _ in 0..5 {
        h.frame();
    }
    std::thread::sleep(gitmarks_settle());
    h.frame();
    assert!(
        h.shell.changes.worker.is_none(),
        "no reader with the setting off"
    );
    let ctx = h.ctx.clone();
    h.shell.dispatch(MenuAction::NextChange, &ctx);
    h.until("the asked-for marks", |h| {
        h.status() == "Change 1 of 1, line 2, changed"
    });
    assert_eq!(h.line(), 1);
    // Never drawn while off.
    let id = h.shell.ws.active().id;
    assert!(h.shell.changes.marks(id).is_some());
}

/// Over the size limit: no marks, and the commands say why.
#[test]
fn large_files_get_no_marks() {
    let mut h = H::new(true);
    let big = "x\n".repeat(text3_app::gitmarks::MAX_LINES + 1);
    let path = repo(h.dir.path(), big.as_bytes());
    std::fs::write(&path, &big).unwrap();
    h.shell.open(&path);
    h.frame();
    h.until("a result", |h| h.result().is_some());
    assert_eq!(h.marks(), []);
    let ctx = h.ctx.clone();
    h.shell.dispatch(MenuAction::NextChange, &ctx);
    assert_eq!(h.status(), "File too large for change marks.");
    h.shell.status = None;
    h.shell.dispatch(MenuAction::CompareCommitted, &ctx);
    assert_eq!(h.status(), "File too large for change marks.");
}

/// After a save, a tab in the background is compared with the new
/// `HEAD` when it is shown again, not with the commit it last saw.
#[test]
fn background_tabs_follow_a_moved_head() {
    let mut h = H::new(true);
    let a = repo(h.dir.path(), b"one\n");
    std::fs::write(&a, "one\n").unwrap();
    let b = h.dir.path().join("b.txt");
    std::fs::write(&b, "x\n").unwrap();
    h.shell.open(&a);
    h.frame();
    h.until("a's marks", |h| h.result().is_some());
    assert_eq!(h.marks(), []);
    // a goes to the background; HEAD moves (a commit made elsewhere).
    h.shell.open(&b);
    h.frame();
    repo(h.dir.path(), b"zero\n");
    // A save in b: HEAD may have moved.
    h.shell.editor_mut().replace_range(0..0, "y");
    let ctx = h.ctx.clone();
    h.shell.dispatch(MenuAction::Save, &ctx);
    h.frame();
    // a again: compared with the new commit.
    let i = h
        .shell
        .ws
        .tabs()
        .iter()
        .position(|t| t.editor.file().is_some_and(|f| f.path == a))
        .unwrap();
    h.shell.ws.activate(i);
    h.until("a's marks against the new HEAD", |h| {
        h.marks() == [(0..1, MarkKind::Changed)]
    });
}

fn gitmarks_settle() -> Duration {
    text3_app::gitmarks::SETTLE_AFTER + Duration::from_millis(50)
}

/// #898: when the reader thread could not start, Compare with Committed
/// Version says so instead of doing nothing.
#[test]
fn compare_without_a_reader_shows_a_status() {
    let mut h = H::new(false);
    let path = repo(h.dir.path(), b"a\nb\n");
    std::fs::write(&path, "a\nB\n").unwrap();
    h.shell.open(&path);
    h.frame();
    h.shell.changes.worker = Some(text3_app::gitmarks::Worker::unavailable());
    h.shell.compare_committed();
    assert_eq!(h.status(), "Could not start reading the committed version.");
    assert!(h.shell.changes.compare_pending.is_none());
}

// Stage and Discard Change (#929). These run the real `git` program on a
// temporary repository and are skipped where it is missing.

fn git(dir: &Path, args: &[&str]) -> String {
    let out = std::process::Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
        .args(["-c", "commit.gpgsign=false", "-c", "core.autocrlf=false"])
        .args(args)
        .output()
        .expect("run git");
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// A real repository with `a.txt` committed as `bytes`, or none without
/// `git`.
fn real_repo(dir: &Path, bytes: &[u8]) -> Option<PathBuf> {
    if !text3_io::gitindex::available() {
        eprintln!("SKIPPED: git not found, the Stage Change tests did not run");
        return None;
    }
    git(dir, &["init", "-q"]);
    let file = dir.join("a.txt");
    std::fs::write(&file, bytes).unwrap();
    git(dir, &["add", "a.txt"]);
    git(dir, &["commit", "-q", "-m", "one"]);
    Some(file)
}

const TEN: &str = "l1\nl2\nl3\nl4\nl5\nl6\nl7\nl8\nl9\nl10\n";

/// Not in the Mac App Store build, which has no Stage Change.
#[test]
#[cfg(not(all(feature = "store", target_os = "macos")))]
fn stage_one_of_two_changes() {
    let mut h = H::new(true);
    let Some(path) = real_repo(h.dir.path(), TEN.as_bytes()) else {
        return;
    };
    let edited = TEN.replace("l2\n", "L2\n").replace("l9\n", "L9\n");
    std::fs::write(&path, &edited).unwrap();
    h.shell.open(&path);
    h.frame();
    h.until("the marks", |h| h.marks().len() == 2);
    let ctx = h.ctx.clone();
    h.shell.editor_mut().go_to(1, 0);
    assert!(h.shell.enabled(MenuAction::StageChange));
    h.shell.dispatch(MenuAction::StageChange, &ctx);
    h.until("staged", |h| h.status() == "Staged change 1 of 2.");
    let dir = h.dir.path().to_path_buf();
    assert_eq!(
        git(&dir, &["show", ":a.txt"]),
        TEN.replace("l2\n", "L2\n"),
        "only the first change is in the index"
    );
    assert_eq!(std::fs::read(&path).unwrap(), edited.as_bytes());
    // Again: already staged.
    h.shell.dispatch(MenuAction::StageChange, &ctx);
    h.until("already", |h| h.status() == "Change 1 is already staged.");
    // The second one.
    h.shell.editor_mut().go_to(8, 0);
    h.shell.dispatch(MenuAction::StageChange, &ctx);
    h.until("second", |h| h.status() == "Staged change 2 of 2.");
    assert_eq!(git(&dir, &["show", ":a.txt"]), edited);
    // No change at the caret: disabled and a message.
    h.shell.editor_mut().go_to(4, 0);
    assert!(!h.shell.enabled(MenuAction::StageChange));
    h.shell.dispatch(MenuAction::StageChange, &ctx);
    h.until("none here", |h| {
        h.status() == "There is no change at the caret."
    });
}

/// The Mac App Store build cannot run `git`: Stage Change stays off and
/// the index is untouched, even when the command is sent.
#[test]
#[cfg(all(feature = "store", target_os = "macos"))]
fn stage_is_off_in_the_mac_store_build() {
    let mut h = H::new(true);
    let Some(path) = real_repo(h.dir.path(), TEN.as_bytes()) else {
        return;
    };
    std::fs::write(&path, TEN.replace("l2\n", "L2\n")).unwrap();
    h.shell.open(&path);
    h.frame();
    h.until("the marks", |h| h.marks().len() == 1);
    h.shell.editor_mut().go_to(1, 0);
    assert!(!h.shell.enabled(MenuAction::StageChange));
    assert!(h.shell.enabled(MenuAction::DiscardChange));
    let ctx = h.ctx.clone();
    h.shell.dispatch(MenuAction::StageChange, &ctx);
    let end = Instant::now() + Duration::from_millis(300);
    while Instant::now() < end {
        std::thread::sleep(Duration::from_millis(20));
        h.frame();
    }
    assert_eq!(h.status(), "", "nothing was staged or refused");
    assert_eq!(git(h.dir.path(), &["show", ":a.txt"]), TEN);
}

/// Not in the Mac App Store build, which has no Stage Change.
#[test]
#[cfg(not(all(feature = "store", target_os = "macos")))]
fn stage_keeps_crlf() {
    let mut h = H::new(true);
    let crlf = TEN.replace('\n', "\r\n");
    let Some(path) = real_repo(h.dir.path(), crlf.as_bytes()) else {
        return;
    };
    let edited = crlf.replace("l3\r\n", "L3\r\n");
    std::fs::write(&path, &edited).unwrap();
    h.shell.open(&path);
    h.frame();
    h.until("the marks", |h| h.marks().len() == 1);
    h.shell.editor_mut().go_to(2, 0);
    let ctx = h.ctx.clone();
    h.shell.dispatch(MenuAction::StageChange, &ctx);
    h.until("staged", |h| h.status() == "Staged change 1 of 1.");
    let dir = h.dir.path().to_path_buf();
    assert_eq!(git(&dir, &["show", ":a.txt"]), edited);
}

#[test]
fn stage_refuses_a_file_that_is_not_utf8() {
    let mut h = H::new(true);
    let mut bytes = vec![0xff, 0xfe];
    for u in "one\ntwo\n".encode_utf16() {
        bytes.extend_from_slice(&u.to_le_bytes());
    }
    let Some(path) = real_repo(h.dir.path(), &bytes) else {
        return;
    };
    let mut edited = vec![0xff, 0xfe];
    for u in "one\nTWO\n".encode_utf16() {
        edited.extend_from_slice(&u.to_le_bytes());
    }
    std::fs::write(&path, &edited).unwrap();
    h.shell.open(&path);
    h.frame();
    h.until("the marks", |h| h.marks().len() == 1);
    h.shell.editor_mut().go_to(1, 0);
    let ctx = h.ctx.clone();
    h.shell.dispatch(MenuAction::StageChange, &ctx);
    assert_eq!(
        h.status(),
        "Only UTF-8 files can be staged. Nothing was changed."
    );
    let dir = h.dir.path().to_path_buf();
    assert_eq!(
        git(&dir, &["diff", "--cached", "--name-only"]),
        "",
        "nothing staged"
    );
}

#[test]
fn discard_is_one_undoable_edit() {
    let mut h = H::new(true);
    let Some(path) = real_repo(h.dir.path(), TEN.as_bytes()) else {
        return;
    };
    let edited = TEN.replace("l2\n", "L2\nextra\n").replace("l9\n", "");
    std::fs::write(&path, &edited).unwrap();
    h.shell.open(&path);
    h.frame();
    h.until("the marks", |h| h.marks().len() == 2);
    let ctx = h.ctx.clone();
    h.shell.editor_mut().go_to(1, 0);
    h.shell.dispatch(MenuAction::DiscardChange, &ctx);
    h.until("discarded", |h| h.status() == "Discarded change 1 of 2.");
    let text = |h: &H| h.shell.editor().document().rope().to_string();
    assert_eq!(text(&h), TEN.replace("l9\n", ""));
    assert_eq!(
        std::fs::read(&path).unwrap(),
        edited.as_bytes(),
        "no disk write"
    );
    h.shell.editor_mut().execute(text3_app::Command::Undo);
    assert_eq!(text(&h), edited, "one Undo restores it");
}
