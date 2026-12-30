//! SIGTERM with unsaved text in the real app (#656): the process ends by
//! itself with status 0, and the text comes back at the next start. And
//! `text3 --wait FILE:LINE` as Git's editor (#1131).
//!
//! Needs an X server and `xdotool` to type. Without `TEXT3_REQUIRE_X11`
//! the test prints "skipped" and passes; CI sets it under Xvfb.

#![cfg(target_os = "linux")]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::Path;
use std::process::{Child, Command, ExitStatus};
use std::time::{Duration, Instant};

const UNTITLED: &str = "unsaved words";
const EDIT: &str = "added ";

/// The tests share one display and its keyboard: one at a time.
static KEYBOARD: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// The app, ended when a failing test drops it.
struct App(Child);

impl Drop for App {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn start(home: &Path, file: Option<&Path>) -> App {
    App(command(home).args(file).spawn().expect("start text3"))
}

fn command(home: &Path) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_text3"));
    cmd.env("TEXT3_CONFIG_DIR", home.join("config"))
        .env("TEXT3_RECOVERY_DIR", home.join("state/recovery"))
        .env("TEXT3_LOCALE", "en-US")
        .env_remove("WAYLAND_DISPLAY");
    cmd
}

fn xdotool(args: &[&str]) -> Option<String> {
    let out = Command::new("xdotool")
        .args(args)
        .output()
        .expect("xdotool");
    let text = String::from_utf8_lossy(&out.stdout).trim().to_owned();
    (out.status.success() && !text.is_empty()).then_some(text)
}

fn wait_until<T>(what: &str, mut f: impl FnMut() -> Option<T>) -> T {
    let end = Instant::now() + Duration::from_secs(30);
    loop {
        if let Some(v) = f() {
            return v;
        }
        assert!(Instant::now() < end, "timed out: {what}");
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// Wait for a window whose title holds `title` and give it the keyboard.
fn focus(app: &App, title: &str) {
    let pid = app.0.id().to_string();
    let id = wait_until(title, || {
        xdotool(&[
            "search",
            "--onlyvisible",
            "--all",
            "--pid",
            &pid,
            "--name",
            title,
        ])
    });
    let id = id.lines().last().unwrap().to_owned();
    xdotool(&["windowfocus", "--sync", &id]);
    std::thread::sleep(Duration::from_millis(500));
}

fn terminate(mut app: App) -> ExitStatus {
    let pid = app.0.id().to_string();
    assert!(
        Command::new("kill")
            .args(["-TERM", &pid])
            .status()
            .unwrap()
            .success()
    );
    wait_until("the app ends after SIGTERM", || app.0.try_wait().unwrap())
}

/// The text of every file below `dir`, joined.
fn all_text(dir: &Path) -> String {
    let mut out = String::new();
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() {
            out += &all_text(&path);
        } else {
            out += &String::from_utf8_lossy(&std::fs::read(path).unwrap());
        }
    }
    out
}

#[test]
fn sigterm_keeps_unsaved_text_and_the_session() {
    if std::env::var_os("TEXT3_REQUIRE_X11").is_none() {
        eprintln!("skipped: TEXT3_REQUIRE_X11 is not set");
        return;
    }
    let _keyboard = KEYBOARD.lock().unwrap_or_else(|e| e.into_inner());
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path();
    let file = home.join("saved.txt");
    std::fs::write(&file, "on disk\n").unwrap();

    let app = start(home, Some(&file));
    focus(&app, "saved.txt");
    xdotool(&["type", "--delay", "30", EDIT]);
    xdotool(&["key", "ctrl+n"]);
    std::thread::sleep(Duration::from_millis(500));
    xdotool(&["type", "--delay", "30", UNTITLED]);
    // At once, before the timed recovery snapshot can have run.
    std::thread::sleep(Duration::from_millis(300));
    let status = terminate(app);
    assert_eq!(status.code(), Some(0), "{status}");

    assert_eq!(std::fs::read_to_string(&file).unwrap(), "on disk\n");
    let kept = all_text(&home.join("state/recovery"));
    assert!(kept.contains(UNTITLED), "untitled text not kept: {kept:?}");
    assert!(kept.contains("added on disk"), "edit not kept: {kept:?}");
    let session = std::fs::read_to_string(home.join("state/session")).expect("session");
    assert!(session.contains("saved.txt"), "{session}");

    // The next start brings both back, and another SIGTERM keeps them.
    let app = start(home, None);
    focus(&app, "Text"); // ASCII: xdotool may run in the C locale
    std::thread::sleep(Duration::from_secs(1));
    let status = terminate(app);
    assert_eq!(status.code(), Some(0), "{status}");
    let kept = all_text(&home.join("state/recovery"));
    assert!(
        kept.contains(UNTITLED),
        "lost at the second start: {kept:?}"
    );
    assert!(
        kept.contains("added on disk"),
        "lost at the second start: {kept:?}"
    );
}

/// The process a waiting program started ends by itself when the file is
/// closed, and leaves the usual window's session and unsaved text alone.
#[test]
fn waited_for_process_ends_when_the_file_is_closed() {
    if std::env::var_os("TEXT3_REQUIRE_X11").is_none() {
        eprintln!("skipped: TEXT3_REQUIRE_X11 is not set");
        return;
    }
    let _keyboard = KEYBOARD.lock().unwrap_or_else(|e| e.into_inner());
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path();
    let file = home.join("message.txt");
    std::fs::write(&file, "one\ntwo\n").unwrap();
    std::fs::create_dir_all(home.join("state")).unwrap();
    std::fs::write(home.join("state/session"), "untouched").unwrap();

    let place = format!("{}:2:2", file.display());
    let child = command(home).args(["--wait", &place]).spawn();
    let mut app = App(child.expect("start text3"));
    focus(&app, "message.txt");
    xdotool(&["type", "--delay", "30", "X"]);
    xdotool(&["key", "ctrl+s"]);
    wait_until("the file is saved", || {
        (std::fs::read_to_string(&file).unwrap() == "one\ntXwo\n").then_some(())
    });
    assert!(app.0.try_wait().unwrap().is_none(), "still open");
    xdotool(&["key", "ctrl+w"]);
    let status = wait_until("the app ends with its file", || app.0.try_wait().unwrap());
    assert_eq!(status.code(), Some(0), "{status}");
    let session = std::fs::read_to_string(home.join("state/session")).unwrap();
    assert_eq!(session, "untouched");
}
