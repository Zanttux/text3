//! Save files automatically (#1138).

use super::auto_save::{HISTORY_PAUSE, IDLE_BYTES, PAUSE};
use super::*;
use egui::accesskit::Role;
use std::time::{Duration, Instant};
use text3_io::history::HistoryStore;

struct H {
    shell: Shell,
    ctx: egui::Context,
    frame: eframe::Frame,
    time: f64,
    focused: bool,
    dir: tempfile::TempDir,
}

impl H {
    fn new() -> Self {
        let settings = Settings {
            auto_save: true,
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
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut h = Self {
            shell,
            ctx,
            frame: eframe::Frame::_new_kittest(),
            time: 0.0,
            focused: true,
            dir: tempfile::tempdir().unwrap(),
        };
        h.step(Vec::new());
        h
    }

    fn step(&mut self, events: Vec<egui::Event>) -> egui::FullOutput {
        self.time += 1.0 / 60.0;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1400.0, 700.0),
            )),
            time: Some(self.time),
            events,
            focused: self.focused,
            ..Default::default()
        };
        let (shell, frame) = (&mut self.shell, &mut self.frame);
        let mut out = self
            .ctx
            .run_ui(input, |ui| eframe::App::ui(shell, ui, frame));
        out.textures_delta.clear();
        out
    }

    /// Let `seconds` pass, then draw a few frames.
    fn pass(&mut self, seconds: f64) -> egui::FullOutput {
        self.time += seconds;
        self.step(Vec::new());
        self.step(Vec::new())
    }

    /// Whether the window stops asking for frames: three in a row without
    /// a request. A background thread may still end and ask for one at any
    /// moment (#1330), so a single frame says nothing.
    fn comes_to_rest(&mut self) -> bool {
        let mut quiet = 0;
        for _ in 0..60 {
            let out = self.step(Vec::new());
            let wait = out.viewport_output[&egui::ViewportId::ROOT].repaint_delay;
            quiet = if wait.as_secs_f64() > 0.3 {
                quiet + 1
            } else {
                0
            };
            if quiet == 3 {
                return true;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        false
    }

    fn path(&self, name: &str) -> std::path::PathBuf {
        self.dir.path().join(name)
    }

    fn disk(&self, name: &str) -> String {
        std::fs::read_to_string(self.path(name)).unwrap()
    }

    fn open(&mut self, name: &str, text: &str) -> TabId {
        std::fs::write(self.path(name), text).unwrap();
        self.shell.open(&self.path(name));
        self.shell.focus_active();
        for _ in 0..3 {
            self.step(Vec::new());
        }
        self.shell.ws.active().id
    }

    /// Type at the caret (the start of a file just opened).
    fn type_in(&mut self, text: &str) {
        self.step(vec![egui::Event::Text(text.into())]);
    }

    fn dirty(&self) -> bool {
        self.shell.editor().document().is_dirty()
    }

    /// The nodes' names, values and descriptions with `part` in them.
    fn said(&mut self, part: &str) -> Vec<(Role, String)> {
        let out = self.step(Vec::new());
        let update = out.platform_output.accesskit_update.unwrap();
        let mut found = Vec::new();
        for (_, n) in &update.nodes {
            for t in [n.label(), n.value(), n.description()]
                .into_iter()
                .flatten()
            {
                if t.contains(part) {
                    found.push((n.role(), t.to_owned()));
                }
            }
        }
        found
    }
}

#[test]
fn off_nothing_is_saved() {
    let mut h = H::new();
    h.shell.settings.auto_save = false;
    h.open("a.txt", "a");
    h.type_in("x");
    h.pass(PAUSE + 1.0);
    h.focused = false;
    h.pass(0.0);
    assert_eq!(h.disk("a.txt"), "a");
    assert!(h.dirty());
}

/// After the pause and not before it, counted from the last change; the
/// window is woken once for it and not again after it.
#[test]
fn a_pause_in_typing_saves() {
    let mut h = H::new();
    h.open("a.txt", "a");
    h.type_in("x");
    h.pass(PAUSE - 0.5);
    h.type_in("y");
    let out = h.pass(PAUSE - 0.5);
    assert_eq!(h.disk("a.txt"), "a");
    let wait = out.viewport_output[&egui::ViewportId::ROOT].repaint_delay;
    assert!(wait.as_secs_f64() < 0.6, "{wait:?}");
    h.pass(0.6);
    assert_eq!(h.disk("a.txt"), "xya");
    assert!(!h.dirty());
    assert!(h.shell.status.is_none() && h.shell.dialog.is_none());
    // Typing goes on where it was, and is saved again; Undo takes it back.
    h.type_in("z");
    h.pass(PAUSE + 0.1);
    assert_eq!(h.disk("a.txt"), "xyza");
    while h.shell.editor().document().can_undo() {
        h.shell.editor_mut().execute(Command::Undo);
    }
    h.pass(0.0);
    h.pass(PAUSE + 0.1);
    assert_eq!(h.disk("a.txt"), "a");
}

#[test]
fn leaving_the_tab_or_the_window_saves() {
    let mut h = H::new();
    h.open("a.txt", "a");
    h.open("b.txt", "b");
    h.type_in("x");
    h.shell.ws.activate(0);
    h.step(Vec::new());
    assert_eq!(h.disk("b.txt"), "xb");
    // Every tab, as the window is left.
    for i in [1, 2] {
        if let Some(t) = h.shell.ws.tab_mut(i) {
            t.editor.execute(Command::Insert("w".into()));
        }
    }
    h.focused = false;
    h.step(Vec::new());
    assert_eq!(h.disk("b.txt").matches('w').count(), 1);
}

/// What was unsaved before the setting was turned on, or came back from
/// the last session, is not saved by a pause alone.
#[test]
fn an_older_change_waits_until_it_is_left() {
    let mut h = H::new();
    h.shell.settings.auto_save = false;
    h.open("a.txt", "a");
    h.type_in("x");
    h.shell.settings.auto_save = true;
    h.pass(PAUSE + 1.0);
    h.pass(PAUSE + 1.0);
    assert_eq!(h.disk("a.txt"), "a");
    h.focused = false;
    h.step(Vec::new());
    assert_eq!(h.disk("a.txt"), "xa");
}

#[test]
fn untitled_tabs_stay_as_they_are() {
    let mut h = H::new();
    h.shell.focus_active();
    h.step(Vec::new());
    h.type_in("x");
    assert!(h.dirty());
    h.pass(PAUSE + 1.0);
    h.focused = false;
    h.pass(0.0);
    assert!(h.dirty() && h.shell.dialog.is_none());
    assert!(h.said("Not saved automatically").is_empty());
    // Nothing is left to wake the window for.
    h.pass(5.0);
    assert!(h.comes_to_rest(), "the window keeps waking");
}

/// Left while an input method composes, or under a dialog: saved after it,
/// also what no pause saves.
#[test]
fn a_leave_that_has_to_wait_is_not_forgotten() {
    let mut h = H::new();
    h.shell.settings.auto_save = false;
    h.open("a.txt", "a");
    h.type_in("x");
    h.shell.settings.auto_save = true;
    h.pass(0.0);
    let ime = egui::ImeEvent::Preedit {
        text: "ka".into(),
        active_range_chars: None,
    };
    h.step(vec![egui::Event::Ime(ime)]);
    h.focused = false;
    h.pass(0.0);
    assert_eq!(h.disk("a.txt"), "a");
    h.focused = true;
    h.step(vec![egui::Event::Ime(egui::ImeEvent::Commit("".into()))]);
    h.pass(0.0);
    assert_eq!(h.disk("a.txt"), "xa");
}

/// With the status bar hidden the reason shows as a message.
#[test]
fn distraction_free_mode_tells_why_once() {
    let mut h = H::new();
    h.open("a.txt", "a");
    h.shell.focus_mode = Some(false);
    h.shell.focus_active();
    h.pass(0.0);
    std::fs::write(h.path("a.txt"), "other").unwrap();
    h.type_in("x");
    h.pass(PAUSE + 0.1);
    assert!(h.dirty());
    let told = h.shell.status.take().unwrap();
    assert_eq!(told.0, "Not saved automatically: changed on disk");
    h.type_in("y");
    h.pass(PAUSE + 0.1);
    assert!(h.shell.status.is_none());
}

#[test]
fn not_under_a_dialog_a_window_or_a_composition() {
    let mut h = H::new();
    h.open("a.txt", "a");
    h.type_in("x");
    h.shell.dialog = Some(Dialog::ConfirmRevert);
    h.pass(PAUSE + 1.0);
    h.focused = false;
    h.pass(0.0);
    assert_eq!(h.disk("a.txt"), "a");
    h.focused = true;
    h.shell.dialog = None;
    h.shell.about_open = true;
    h.pass(1.0);
    assert_eq!(h.disk("a.txt"), "a");
    h.shell.about_open = false;
    // Once it is closed, what was due is saved.
    h.pass(0.0);
    assert_eq!(h.disk("a.txt"), "xa");
    h.shell.focus_active();
    h.pass(0.0);
    h.type_in("y");
    let ime = |text: &str| {
        egui::Event::Ime(egui::ImeEvent::Preedit {
            text: text.into(),
            active_range_chars: None,
        })
    };
    h.step(vec![ime("ka")]);
    h.pass(PAUSE + 1.0);
    assert_eq!(h.disk("a.txt"), "xa");
    h.step(vec![egui::Event::Ime(egui::ImeEvent::Commit("か".into()))]);
    h.pass(PAUSE + 0.1);
    assert_eq!(h.disk("a.txt"), "xyかa");
}

/// Never replaced, never made again, no dialog; tried again only once
/// the person has settled it.
#[test]
fn a_changed_or_missing_file_is_left_alone() {
    let mut h = H::new();
    for (name, gone, why) in [
        ("a.txt", false, "changed on disk"),
        ("b.txt", true, "no longer on disk"),
    ] {
        h.open(name, "one");
        if gone {
            std::fs::remove_file(h.path(name)).unwrap();
        } else {
            std::fs::write(h.path(name), "another").unwrap();
        }
        h.type_in("x");
        h.pass(PAUSE + 0.1);
        assert!(h.dirty() && h.shell.dialog.is_none());
        let said = h.said(&format!("Not saved automatically: {why}"));
        // The tab and the status bar.
        assert!(said.iter().any(|(r, _)| *r == Role::Tab), "{said:?}");
        assert!(said.iter().any(|(r, _)| *r == Role::Button), "{said:?}");
        if !gone {
            assert_eq!(h.disk(name), "another");
        }
        h.type_in("y");
        h.pass(PAUSE + 0.1);
        h.focused = false;
        h.pass(0.0);
        h.focused = true;
        h.pass(0.0);
        // The check runs on a thread of its own.
        let end = Instant::now() + Duration::from_secs(20);
        while h.shell.disk.busy() && Instant::now() < end {
            std::thread::sleep(Duration::from_millis(2));
            h.step(Vec::new());
        }
        assert_eq!(h.path(name).exists(), !gone);
        // An ordinary save settles it: seen gone as the window came back,
        // it makes the file again (#1190); a changed one asks as ever.
        assert_eq!(h.shell.save(), gone);
        if !gone {
            assert!(matches!(h.shell.dialog, Some(Dialog::Conflict)));
            h.shell.dialog = None;
            let outcome = h.shell.editor_mut().save_overwrite();
            assert!(h.shell.handle_save(outcome));
        }
        assert!(h.said("Not saved automatically").is_empty());
        h.type_in("z");
        h.pass(PAUSE + 0.1);
        assert_eq!(h.disk(name), "xyzone");
    }
}

/// Another reason is tried again at the next change, not in a loop.
#[test]
fn a_read_only_file_is_tried_again_later() {
    let mut h = H::new();
    h.open("a.txt", "a");
    let set = |h: &H, on: bool| {
        let mut p = std::fs::metadata(h.path("a.txt")).unwrap().permissions();
        #[allow(clippy::permissions_set_readonly_false)]
        p.set_readonly(on);
        std::fs::set_permissions(h.path("a.txt"), p).unwrap();
    };
    set(&h, true);
    h.type_in("x");
    h.pass(PAUSE + 0.1);
    assert!(!h.said("Not saved automatically: read-only").is_empty());
    set(&h, false);
    h.pass(PAUSE + 1.0);
    assert_eq!(h.disk("a.txt"), "a", "not in a loop");
    h.type_in("y");
    h.pass(PAUSE + 0.1);
    assert_eq!(h.disk("a.txt"), "xya");
    assert!(h.said("Not saved automatically").is_empty());
}

#[test]
fn a_character_the_encoding_lacks_is_told() {
    let mut h = H::new();
    std::fs::write(h.path("a.txt"), b"\xE4").unwrap();
    let latin = TextEncoding::Legacy(text3_io::LEGACY[0]);
    h.shell.reopen_as(&h.path("a.txt"), latin).unwrap();
    h.step(Vec::new());
    h.shell.editor_mut().execute(Command::Insert("か".into()));
    h.step(Vec::new());
    h.pass(PAUSE + 0.1);
    let said = h.said("a character is not in");
    assert!(said[0].1.contains(latin.name()), "{said:?}");
    assert_eq!(std::fs::read(h.path("a.txt")).unwrap(), b"\xE4");
}

/// Closing saves and closes; refused, it asks as ever.
#[test]
fn closing_a_changed_tab_saves_it() {
    let mut h = H::new();
    let a = h.open("a.txt", "a");
    h.type_in("x");
    let ctx = h.ctx.clone();
    h.shell.request_close_tab(a, &ctx);
    assert!(h.shell.dialog.is_none() && h.shell.ws.position(a).is_none());
    assert_eq!(h.disk("a.txt"), "xa");
    let b = h.open("b.txt", "b");
    h.type_in("x");
    std::fs::write(h.path("b.txt"), "other").unwrap();
    h.shell.close_many(None, &ctx);
    assert!(h.shell.ws.position(b).is_some());
    h.shell.request_close_tab(b, &ctx);
    assert!(matches!(
        h.shell.dialog,
        Some(Dialog::Unsaved(Then::CloseTab(_)))
    ));
    assert_eq!(h.disk("b.txt"), "other");
}

#[test]
fn quitting_saves_first() {
    let mut h = H::new();
    h.shell.settings.hot_exit = false;
    h.open("a.txt", "a");
    h.type_in("x");
    let ctx = h.ctx.clone();
    h.shell.request_quit(&ctx);
    assert!(h.shell.dialog.is_none());
    assert_eq!(h.disk("a.txt"), "xa");
}

/// A large file is written only as it is left.
#[test]
fn a_large_file_waits_for_leaving() {
    let mut h = H::new();
    let line = "0123456789abcde\n";
    h.open("a.txt", &line.repeat(IDLE_BYTES / line.len() + 1));
    h.type_in("x");
    h.pass(PAUSE + 1.0);
    assert!(h.dirty());
    h.focused = false;
    h.step(Vec::new());
    assert!(!h.dirty());
}

/// How long the window stands still for the largest text a pause saves:
/// `cargo test --release … -- --ignored --nocapture auto_save_time`.
#[test]
#[ignore = "a measurement"]
fn auto_save_time() {
    let mut h = H::new();
    let line = "0123456789abcde\n";
    for mib in [1, 10] {
        h.open("a.txt", &line.repeat(mib * 1024 * 1024 / line.len() - 1));
        let mut times: Vec<_> = (0..15)
            .map(|_| {
                h.type_in("x");
                h.time += PAUSE + 0.1;
                let start = std::time::Instant::now();
                h.step(Vec::new());
                let took = start.elapsed();
                assert!(!h.dirty());
                h.step(Vec::new());
                took
            })
            .collect();
        times.sort();
        println!("{mib} MiB: median {:?}, longest {:?}", times[7], times[14]);
        let (id, ctx) = (h.shell.ws.active().id, h.ctx.clone());
        h.shell.request_close_tab(id, &ctx);
    }
}

/// The text before the first automatic save is kept, then one automatic
/// version in ten minutes; an ordinary save is always kept.
#[test]
fn local_history_is_not_filled() {
    let mut h = H::new();
    let store = HistoryStore::open(h.path("History")).unwrap();
    h.shell.set_history(Some(store.clone()));
    h.open("a.txt", "0");
    let list = |h: &mut H| {
        if let Some(job) = h.shell.history_job.take() {
            job.join().unwrap();
        }
        let versions = store.list(&h.path("a.txt")).unwrap();
        let mut all: Vec<String> = versions
            .iter()
            .map(|v| String::from_utf8(v.read().unwrap()).unwrap())
            .collect();
        all.reverse();
        all
    };
    let type_and_wait = |h: &mut H, t: &str| {
        h.type_in(t);
        h.pass(PAUSE + 0.1);
    };
    type_and_wait(&mut h, "1");
    assert_eq!(list(&mut h), ["0", "10"]);
    type_and_wait(&mut h, "2");
    type_and_wait(&mut h, "3");
    assert_eq!(h.disk("a.txt"), "1230");
    assert_eq!(list(&mut h), ["0", "10"]);
    h.type_in("4");
    assert!(h.shell.save());
    assert_eq!(list(&mut h), ["0", "10", "12340"]);
    type_and_wait(&mut h, "5");
    h.pass(HISTORY_PAUSE);
    type_and_wait(&mut h, "6");
    // The text that was there all that time is kept too.
    let all = ["0", "10", "12340", "123450", "1234560"];
    assert_eq!(list(&mut h), all);
    // Another program's text that an automatic save replaces is kept.
    std::fs::write(h.path("a.txt"), "other").unwrap();
    h.shell.revert();
    h.shell.focus_active();
    h.pass(0.0);
    type_and_wait(&mut h, "7");
    assert_eq!(list(&mut h).last().unwrap(), "other");
}
