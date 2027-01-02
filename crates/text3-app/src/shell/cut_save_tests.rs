//! The dialog about a save cut short by a crash (#1245).

use std::path::PathBuf;
use std::time::{Duration, Instant};

use egui::accesskit;
use egui::{Event, Key, Modifiers};
use text3_io::recovery::{RecoveryStore, Snapshot};
use text3_io::{Fingerprint, TextEncoding};

use super::dialog_tests::{assert_whole_buttons, locales};
use super::*;

const OLD: &[u8] = b"the old text\r\nas it was\r\n";
/// What a save cut short left of the file.
const HALF: &[u8] = b"the ne";
const NEW: &[u8] = b"the new text\r\n";

fn hex_path(path: &Path) -> String {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        let bytes = path.as_os_str().as_bytes();
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        let units = path.as_os_str().encode_wide();
        units.map(|u| format!("{u:04x}")).collect()
    }
}

/// FNV-1a, as `text3-io` writes it in a record.
fn sum(bytes: &[u8]) -> String {
    let hash = bytes.iter().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
        (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3)
    });
    format!("{} {hash:x}", bytes.len())
}

/// A folder with documents and a recovery folder.
struct Place {
    _dir: tempfile::TempDir,
    root: PathBuf,
    store: RecoveryStore,
}

/// A save cut short, as it is left on disk.
struct Left {
    file: PathBuf,
    backup: PathBuf,
    record: PathBuf,
}

impl Place {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        let store = RecoveryStore::open(root.join("recovery")).unwrap();
        std::fs::create_dir_all(store.dir().join("save-backups")).unwrap();
        Self {
            _dir: dir,
            root,
            store,
        }
    }

    /// A record as a save from [`OLD`] to [`NEW`] leaves it, `n`th in time,
    /// with the file as `holds` says.
    fn cut(&self, name: &str, n: u64, holds: Option<&[u8]>) -> Left {
        let file = self.root.join(name);
        if let Some(bytes) = holds {
            std::fs::write(&file, bytes).unwrap();
        }
        let backups = self.store.dir().join("save-backups");
        let token = format!("{n:032x}");
        let backup = backups.join(format!(".{name}.text3-backup-{token}"));
        std::fs::write(&backup, OLD).unwrap();
        let record = backups.join(format!("{token}.text3-save"));
        // 2027-01-05, `n` seconds in.
        let time = (1_799_158_020 + n) * 1_000_000_000;
        let text = format!(
            "text3-save 1\ntime={time}\nencoding=utf-8\nold={}\nnew={}\nbackup=folder {token}\npath={}\nend\n",
            sum(OLD),
            sum(NEW),
            hex_path(&file),
        );
        std::fs::write(&record, text).unwrap();
        Left {
            file,
            backup,
            record,
        }
    }

    fn shell(&self) -> H {
        H::new(Workspace::new(Some(self.store.clone())))
    }
}

impl Left {
    /// Neither the file, the copy nor the record has changed.
    fn untouched(&self, holds: &[u8]) {
        assert_eq!(std::fs::read(&self.file).unwrap(), holds);
        assert_eq!(std::fs::read(&self.backup).unwrap(), OLD);
        assert!(self.record.exists());
    }

    fn locked(&self) -> bool {
        let file = std::fs::OpenOptions::new()
            .write(true)
            .open(&self.record)
            .unwrap();
        file.try_lock().is_err()
    }
}

struct H {
    shell: Shell,
    ctx: egui::Context,
    frame: eframe::Frame,
    time: f64,
    size: egui::Vec2,
}

impl H {
    fn new(ws: Workspace) -> Self {
        let shell = Shell::new(
            ws,
            Localizer::new(&["en-US"]).unwrap(),
            Vec::new(),
            0,
            None,
            Settings::default(),
            None,
        );
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        Self {
            shell,
            ctx,
            frame: eframe::Frame::_new_kittest(),
            time: 0.0,
            size: egui::vec2(1000.0, 700.0),
        }
    }

    fn step(&mut self, events: Vec<Event>) -> accesskit::TreeUpdate {
        self.time += 0.05;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, self.size)),
            time: Some(self.time),
            events,
            focused: true,
            ..Default::default()
        };
        let (shell, frame) = (&mut self.shell, &mut self.frame);
        let mut out = self
            .ctx
            .run_ui(input, |ui| eframe::App::ui(shell, ui, frame));
        out.textures_delta.clear();
        out.platform_output.accesskit_update.unwrap()
    }

    /// Frames until the look is over, then enough for a dialog to show.
    fn settle(&mut self) -> accesskit::TreeUpdate {
        let end = Instant::now() + Duration::from_secs(20);
        self.step(Vec::new());
        self.step(Vec::new());
        while self.shell.cut.scanning() && Instant::now() < end {
            std::thread::sleep(Duration::from_millis(2));
            self.step(Vec::new());
        }
        for _ in 0..3 {
            self.step(Vec::new());
        }
        self.step(Vec::new())
    }

    fn press(&mut self, key: Key, modifiers: Modifiers) {
        self.step(vec![Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        }]);
        for _ in 0..3 {
            self.step(Vec::new());
        }
    }

    fn click(&mut self, label: &str) {
        let at = self.at(label);
        self.click_at(at);
        for _ in 0..3 {
            self.step(Vec::new());
        }
    }

    /// `seconds` pass without a key or a click.
    fn wait(&mut self, seconds: f64) {
        for _ in 0..(seconds / 0.1).round() as usize {
            self.time += 0.05;
            self.step(Vec::new());
        }
    }

    /// Where the button `label` is.
    fn at(&mut self, label: &str) -> egui::Pos2 {
        let update = self.step(Vec::new());
        let node = update
            .nodes
            .iter()
            .find(|(_, n)| n.role() == accesskit::Role::Button && n.label() == Some(label))
            .unwrap_or_else(|| panic!("no button {label}"));
        let b = node.1.bounds().unwrap();
        egui::pos2(((b.x0 + b.x1) / 2.0) as f32, ((b.y0 + b.y1) / 2.0) as f32)
    }

    fn click_at(&mut self, at: egui::Pos2) {
        self.step(vec![Event::PointerMoved(at)]);
        for pressed in [true, false] {
            self.step(vec![Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            }]);
        }
    }

    /// How soon the next frame was asked for.
    fn next_frame_in(&mut self) -> Duration {
        self.time += 0.05;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, self.size)),
            time: Some(self.time),
            focused: true,
            ..Default::default()
        };
        let (shell, frame) = (&mut self.shell, &mut self.frame);
        let mut out = self
            .ctx
            .run_ui(input, |ui| eframe::App::ui(shell, ui, frame));
        out.textures_delta.clear();
        out.viewport_output[&egui::ViewportId::ROOT].repaint_delay
    }

    fn texts(&mut self) -> Vec<String> {
        texts(&self.step(Vec::new()))
    }

    fn cut_open(&self) -> bool {
        matches!(self.shell.dialog, Some(Dialog::CutSave))
    }
}

fn texts(update: &accesskit::TreeUpdate) -> Vec<String> {
    update
        .nodes
        .iter()
        .filter_map(|(_, n)| n.label().or(n.value()).map(str::to_owned))
        .collect()
}

/// A label holding `part`, isolation marks aside.
fn says(texts: &[String], part: &str) -> bool {
    texts
        .iter()
        .any(|t| t.replace(['\u{2068}', '\u{2069}'], "").contains(part))
}

/// #1311: what a crash left half written goes at the next start, both of a
/// backup and of a recovery snapshot.
#[test]
fn old_temporary_files_go_after_the_start() {
    let place = Place::new();
    let old = std::time::SystemTime::now() - Duration::from_secs(3 * 24 * 60 * 60);
    let make = |path: PathBuf, old| {
        let file = std::fs::File::create(&path).unwrap();
        file.set_modified(old).unwrap();
        path
    };
    let store = place.store.dir();
    let gone = [
        make(store.join("save-backups/.text3-save-1-7-25401e18.tmp"), old),
        make(store.join(".text3-save-1-9-25401e18.tmp"), old),
    ];
    let stays = make(
        store.join("save-backups/.text3-save-2-7-25401e18.tmp"),
        std::time::SystemTime::now(),
    );
    let mut h = place.shell();
    let until = std::time::Instant::now() + Duration::from_secs(20);
    while gone.iter().any(|p| p.exists()) {
        assert!(std::time::Instant::now() < until, "still there: {gone:?}");
        h.step(Vec::new());
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(stays.exists());
}

#[test]
fn nothing_is_looked_for_before_the_first_frame_is_over() {
    let place = Place::new();
    let left = place.cut("a.txt", 1, Some(HALF));
    let mut h = place.shell();
    h.shell.show_restore_notes();
    assert!(!h.shell.cut.started && !left.locked());
    h.step(Vec::new());
    assert!(!h.shell.cut.started && !left.locked());
    h.settle();
    assert!(h.cut_open());
    assert!(left.locked(), "no other instance asks meanwhile");
}

/// With nothing to report, the one thing that asks for the second frame,
/// which starts the look, is the look itself.
#[test]
fn an_idle_window_still_looks() {
    let place = Place::new();
    let mut h = place.shell();
    // The causes of a frame are told during the next one.
    h.step(Vec::new());
    h.step(Vec::new());
    let ours = |c: &egui::RepaintCause| c.file.ends_with("cut_saves.rs");
    assert!(h.ctx.repaint_causes().iter().any(ours));
    assert!(h.shell.cut.started);
}

#[test]
fn the_dialog_names_the_file_its_state_and_its_path() {
    for (holds, state) in [
        (Some(HALF), "The file may be incomplete."),
        (None, "The file is no longer on disk."),
    ] {
        let place = Place::new();
        let left = place.cut("a.txt", 1, holds);
        let mut h = place.shell();
        let update = h.settle();
        let dialog = update
            .nodes
            .iter()
            .find(|(_, n)| n.role() == accesskit::Role::Dialog)
            .expect("a dialog");
        let title = dialog.1.label().unwrap();
        assert!(says(&[title.to_owned()], "Saving a.txt did not finish"));
        assert!(dialog.1.description().unwrap().contains(state));
        let texts = texts(&update);
        assert!(says(&texts, state), "{texts:?}");
        assert!(says(&texts, "before that save, made 1/"), "{texts:?}");
        assert!(says(&texts, &left.file.display().to_string()), "{texts:?}");
        assert!(says(&texts, "The copy stays until you delete it."));
        assert!(!says(&texts, "newer unsaved text"));
        for button in ["Open Old Text", "Later", "Delete Old Text"] {
            assert!(texts.iter().any(|t| t == button), "{button}");
        }
        // The default button has the focus.
        let focus = update.nodes.iter().find(|(id, _)| *id == update.focus);
        assert_eq!(focus.unwrap().1.label(), Some("Open Old Text"));
    }
}

#[test]
fn an_unreadable_file_is_said_to_be_so() {
    let place = Place::new();
    let left = place.cut("a.txt", 1, None);
    std::fs::create_dir(&left.file).unwrap();
    let mut h = place.shell();
    h.settle();
    assert!(says(&h.texts(), "cannot read the file now"));
}

#[test]
fn healthy_files_show_nothing() {
    let place = Place::new();
    let old = place.cut("a.txt", 1, Some(OLD));
    let new = place.cut("b.txt", 2, Some(NEW));
    let mut h = place.shell();
    h.settle();
    assert!(h.shell.dialog.is_none() && h.shell.status.is_none());
    assert!(!old.record.exists() && !new.record.exists());
}

#[test]
fn a_record_in_use_is_left_alone() {
    let place = Place::new();
    let left = place.cut("a.txt", 1, Some(HALF));
    let held = std::fs::OpenOptions::new()
        .write(true)
        .open(&left.record)
        .unwrap();
    held.lock().unwrap();
    let mut h = place.shell();
    h.settle();
    assert!(h.shell.dialog.is_none());
    drop(held);
    left.untouched(HALF);
}

#[test]
fn a_waited_for_window_does_not_look() {
    let place = Place::new();
    let left = place.cut("a.txt", 1, Some(HALF));
    let mut h = place.shell();
    h.shell.set_waited_for();
    h.settle();
    assert!(h.shell.dialog.is_none() && !left.locked());
}

#[test]
fn opening_the_old_text_gives_an_unsaved_tab_and_changes_nothing_on_disk() {
    let place = Place::new();
    let left = place.cut("a.txt", 1, Some(HALF));
    let mut h = place.shell();
    h.settle();
    // Return picks the default, never Delete.
    h.press(Key::Enter, Modifiers::NONE);
    assert!(h.shell.dialog.is_none());
    let editor = h.shell.editor_mut();
    assert!(editor.file().is_none());
    assert!(editor.has_unkept_text());
    assert_eq!(editor.document().text().as_bytes(), OLD);
    assert_eq!(editor.encoding(), TextEncoding::Utf8);
    let name = editor.file_name().unwrap();
    assert_eq!(name, "a (old text).txt");
    // Saving asks for a place.
    assert!(matches!(editor.save(), SaveOutcome::NeedsPath));
    let copy = place.root.join("copy.txt");
    assert!(matches!(editor.save_as(&copy), SaveOutcome::Saved));
    assert_eq!(std::fs::read(copy).unwrap(), OLD);
    assert_eq!(h.shell.editor().file_name().unwrap(), "copy.txt");
    left.untouched(HALF);
}

#[test]
fn later_and_escape_change_nothing_and_the_next_start_asks_again() {
    let place = Place::new();
    let left = place.cut("a.txt", 1, Some(HALF));
    let close = MenuAction::CloseTab
        .shortcut(&Settings::default().keymap)
        .unwrap();
    for way in 0..4 {
        let mut h = place.shell();
        h.settle();
        assert!(h.cut_open(), "{way}");
        let tabs = h.shell.ws.tabs().len();
        match way {
            0 => h.press(Key::Escape, Modifiers::NONE),
            1 => h.click("Later"),
            2 => {
                // With a native menu the shortcut comes as a command.
                if h.shell.has_native_menu() {
                    h.shell.dispatch(MenuAction::CloseTab, &h.ctx.clone());
                } else {
                    h.press(close.logical_key, close.modifiers);
                }
            }
            _ => {
                h.shell.dispatch(MenuAction::Quit, &h.ctx.clone());
            }
        }
        h.step(Vec::new());
        assert!(h.shell.dialog.is_none(), "{way}");
        assert_eq!(h.shell.ws.tabs().len(), tabs, "{way}");
        left.untouched(HALF);
        assert!(!left.locked(), "{way}");
    }
}

#[test]
fn closing_the_window_counts_as_later() {
    let place = Place::new();
    let left = place.cut("a.txt", 1, Some(HALF));
    let mut h = place.shell();
    h.settle();
    let mut input = egui::RawInput::default();
    input
        .viewports
        .entry(egui::ViewportId::ROOT)
        .or_default()
        .events
        .push(egui::ViewportEvent::Close);
    let (shell, frame) = (&mut h.shell, &mut h.frame);
    let mut out = h.ctx.run_ui(input, |ui| eframe::App::ui(shell, ui, frame));
    out.textures_delta.clear();
    assert!(h.shell.dialog.is_none());
    assert!(h.shell.quit_recorded, "the quit goes on");
    left.untouched(HALF);
}

#[test]
fn only_delete_removes_the_copy() {
    let place = Place::new();
    let left = place.cut("a.txt", 1, Some(HALF));
    let mut h = place.shell();
    h.settle();
    h.wait(1.0);
    h.click("Delete Old Text");
    assert!(h.shell.dialog.is_none());
    assert!(!left.backup.exists() && !left.record.exists());
    assert_eq!(std::fs::read(&left.file).unwrap(), HALF);
}

#[cfg(unix)]
#[test]
fn a_failed_delete_says_where_the_copy_is() {
    use std::os::unix::fs::PermissionsExt;
    let place = Place::new();
    let left = place.cut("a.txt", 1, Some(HALF));
    let mut h = place.shell();
    h.settle();
    let folder = left.backup.parent().unwrap();
    let mode = |m| std::fs::set_permissions(folder, std::fs::Permissions::from_mode(m)).unwrap();
    mode(0o500);
    h.wait(1.0);
    h.click("Delete Old Text");
    mode(0o700);
    let Some(Dialog::Error(msg)) = &h.shell.dialog else {
        panic!("{:?}", h.shell.dialog);
    };
    assert!(msg.contains("Could not delete the old text"), "{msg}");
    assert!(msg.contains(&left.backup.display().to_string()), "{msg}");
    assert!(left.backup.exists());
}

#[test]
fn a_copy_that_cannot_be_read_has_no_open_button() {
    let place = Place::new();
    let left = place.cut("a.txt", 1, Some(HALF));
    std::fs::write(&left.backup, b"something else").unwrap();
    let mut h = place.shell();
    h.settle();
    let texts = h.texts();
    assert!(says(&texts, "cannot read the copy of the earlier text"));
    assert!(says(&texts, &left.backup.display().to_string()));
    assert!(!texts.iter().any(|t| t == "Open Old Text"));
    // Return is Later.
    h.press(Key::Enter, Modifiers::NONE);
    assert!(h.shell.dialog.is_none());
    assert!(left.record.exists() && left.backup.exists());
    assert!(h.shell.editor().file_name().is_none());
}

#[test]
fn a_copy_gone_bad_after_the_look_is_not_opened() {
    let place = Place::new();
    let left = place.cut("a.txt", 1, Some(HALF));
    let mut h = place.shell();
    h.settle();
    std::fs::write(&left.backup, b"something else").unwrap();
    h.click("Open Old Text");
    assert!(h.cut_open());
    assert!(says(&h.texts(), "cannot read the copy of the earlier text"));
    assert!(h.shell.editor().file_name().is_none());
}

#[test]
fn one_dialog_at_a_time_newest_first_after_other_dialogs() {
    let place = Place::new();
    let older = place.cut("older.txt", 1, Some(HALF));
    let newer = place.cut("newer.txt", 2, Some(HALF));
    let mut h = place.shell();
    h.shell.dialog = Some(Dialog::Error("something".into()));
    h.settle();
    assert!(matches!(h.shell.dialog, Some(Dialog::Error(_))));
    h.press(Key::Escape, Modifiers::NONE);
    assert!(says(&h.texts(), "Saving newer.txt did not finish"));
    assert!(older.locked() && newer.locked());
    h.press(Key::Escape, Modifiers::NONE);
    assert!(says(&h.texts(), "Saving older.txt did not finish"));
    h.press(Key::Escape, Modifiers::NONE);
    assert!(h.shell.dialog.is_none());
}

/// A workspace that restored unsaved text for `file`, whose disk state is
/// not the one the text was based on.
fn restored(place: &Place, file: &Path) -> H {
    restored_on(place, file, Fingerprint::from_parts(1, None, 2))
}

/// As [`restored`], the text being based on `base`.
fn restored_on(place: &Place, file: &Path, base: Fingerprint) -> H {
    let snapshot = Snapshot {
        path: Some(file.to_owned()),
        encoding: TextEncoding::Utf8,
        text: "my newer text\n".into(),
        base: Some(base),
    };
    place.store.write("earlier", &snapshot).unwrap();
    let snapshots = place
        .store
        .list()
        .unwrap()
        .into_iter()
        .filter_map(Result::ok)
        .collect();
    let (ws, _, count) = Workspace::startup(Some(place.store.clone()), snapshots, &[]);
    assert_eq!(count, 1);
    let mut h = H::new(ws);
    h.shell.show_restore_notes();
    h
}

#[test]
fn restored_work_stays_and_is_not_blamed_on_another_program() {
    let place = Place::new();
    let left = place.cut("a.txt", 1, Some(HALF));
    let mut h = restored(&place, &left.file);
    assert!(h.shell.dialog.is_none(), "waits for the look");
    let update = h.settle();
    let all = texts(&update);
    assert!(says(&all, "newer unsaved text is also restored"), "{all:?}");
    assert!(!says(&all, "Another program"), "{all:?}");
    assert!(!says(&all, "changed on disk after"), "{all:?}");
    h.press(Key::Escape, Modifiers::NONE);
    // Then the conflict, in the words of a save cut short.
    assert!(matches!(h.shell.dialog, Some(Dialog::Conflict)));
    let all = h.texts();
    assert!(says(&all, "The last save of this file did not finish."));
    assert!(!says(&all, "Another program"), "{all:?}");
    let status = h.shell.status.clone().unwrap().0;
    assert!(status.contains("did not finish"), "{status}");
    h.press(Key::Escape, Modifiers::NONE);
    assert!(h.shell.dialog.is_none());
    assert_eq!(h.shell.editor().document().text(), "my newer text\n");
    // No save goes over the file without asking.
    assert!(matches!(h.shell.editor_mut().save(), SaveOutcome::Conflict));
    left.untouched(HALF);
    // Once overwritten, a later change is another program's again.
    assert!(matches!(
        h.shell.editor_mut().save_overwrite(),
        SaveOutcome::Saved
    ));
    std::fs::write(&left.file, "by someone else, longer\n").unwrap();
    h.shell.editor_mut().execute(Command::Insert("x".into()));
    h.shell.save();
    h.step(Vec::new());
    assert!(says(&h.texts(), "Another program"));
}

#[test]
fn a_changed_file_without_a_cut_save_is_told_of_as_before() {
    let place = Place::new();
    let file = place.root.join("a.txt");
    std::fs::write(&file, "changed\n").unwrap();
    let mut h = restored(&place, &file);
    h.settle();
    assert!(matches!(h.shell.dialog, Some(Dialog::Conflict)));
    assert!(says(&h.texts(), "Another program"));
    let status = h.shell.status.clone().unwrap().0;
    assert!(status.contains("changed on disk"), "{status}");
}

/// Delete Old Text takes nothing until the dialog has been left alone for a
/// moment: not a double click aimed at the dialog before it, nor keys typed
/// while it appears.
#[test]
fn a_double_click_does_not_delete_the_next_copy() {
    let place = Place::new();
    let older = place.cut("a.txt", 1, Some(HALF));
    let newer = place.cut("b.txt", 2, Some(HALF));
    let mut h = place.shell();
    h.settle();
    h.wait(1.0);
    let at = h.at("Delete Old Text");
    h.click_at(at);
    h.click_at(at);
    for _ in 0..3 {
        h.step(Vec::new());
    }
    assert!(!newer.backup.exists());
    assert!(h.cut_open());
    older.untouched(HALF);
    // Left alone, it works.
    h.wait(1.0);
    h.click("Delete Old Text");
    assert!(!older.backup.exists());
}

#[test]
fn keys_typed_while_the_dialog_appears_do_not_delete() {
    let tab = (Key::Tab, Modifiers::NONE);
    let space = (Key::Space, Modifiers::NONE);
    for keys in [
        &[(Key::Tab, Modifiers::SHIFT), space][..],
        &[tab, tab, space],
        &[tab, space],
        &[space],
    ] {
        let place = Place::new();
        let left = place.cut("a.txt", 1, Some(HALF));
        let mut h = place.shell();
        h.settle();
        for (key, modifiers) in keys {
            h.press(*key, *modifiers);
        }
        assert!(left.backup.exists(), "{keys:?}");
    }
}

#[test]
fn a_press_starts_the_wait_again() {
    let place = Place::new();
    let left = place.cut("a.txt", 1, Some(HALF));
    let mut h = place.shell();
    h.settle();
    for _ in 0..4 {
        h.wait(0.4);
        h.press(Key::ArrowDown, Modifiers::NONE);
    }
    h.click("Delete Old Text");
    h.wait(0.4);
    h.click("Delete Old Text");
    assert!(left.backup.exists());
    // Once it works it keeps working.
    h.wait(1.0);
    h.press(Key::ArrowDown, Modifiers::NONE);
    h.click("Delete Old Text");
    assert!(!left.backup.exists());
}

#[test]
fn a_screen_reader_cannot_delete_during_the_wait_either() {
    let place = Place::new();
    let left = place.cut("a.txt", 1, Some(HALF));
    let mut h = place.shell();
    h.settle();
    let delete = |h: &mut H| {
        let update = h.step(Vec::new());
        let node = update
            .nodes
            .iter()
            .find(|(_, n)| n.label() == Some("Delete Old Text"))
            .unwrap();
        let (id, disabled) = (node.0, node.1.is_disabled());
        h.step(vec![Event::AccessKitActionRequest(
            accesskit::ActionRequest {
                action: accesskit::Action::Click,
                target_tree: accesskit::TreeId::ROOT,
                target_node: id,
                data: None,
            },
        )]);
        h.step(Vec::new());
        disabled
    };
    assert!(delete(&mut h), "said to be unavailable");
    assert!(left.backup.exists());
    h.wait(1.0);
    assert!(!delete(&mut h));
    assert!(!left.backup.exists());
}

#[test]
fn the_wait_ends_with_one_repaint_and_no_idle_loop() {
    let place = Place::new();
    place.cut("a.txt", 1, Some(HALF));
    let mut h = place.shell();
    h.settle();
    assert!(h.next_frame_in() <= Duration::from_millis(700));
    h.wait(2.0);
    assert!(h.next_frame_in() > Duration::from_secs(1));
}

/// Later, then another program writes the file: that is another program's
/// change, not the save cut short.
#[test]
fn a_file_rewritten_since_the_look_is_told_of_as_before() {
    let place = Place::new();
    let left = place.cut("a.txt", 1, Some(HALF));
    let mut h = restored(&place, &left.file);
    h.settle();
    h.press(Key::Escape, Modifiers::NONE);
    h.press(Key::Escape, Modifiers::NONE);
    assert!(h.shell.dialog.is_none());
    std::fs::write(&left.file, "by someone else, longer\n").unwrap();
    h.shell.save();
    h.step(Vec::new());
    assert!(matches!(h.shell.dialog, Some(Dialog::Conflict)));
    assert!(says(&h.texts(), "Another program"));
    let status = h.shell.status.clone().unwrap().0;
    assert!(!status.contains("did not finish"), "{status}");
    assert!(status.contains("changed on disk"), "{status}");
}

/// The two dialogs of a restored tab answered with Later: the report was
/// shown, and the tab holds the newer text.
fn shown_and_put_off(h: &mut H) {
    h.settle();
    assert!(h.cut_open());
    h.press(Key::Escape, Modifiers::NONE);
    h.press(Key::Escape, Modifiers::NONE);
    assert!(h.shell.dialog.is_none());
}

/// Save the active tab over whatever its file holds.
fn overwrite(h: &mut H) {
    let outcome = h.shell.editor_mut().save_overwrite();
    assert!(h.shell.handle_save(outcome));
}

#[test]
fn the_restored_tabs_overwrite_ends_the_report() {
    let place = Place::new();
    let left = place.cut("a.txt", 1, Some(HALF));
    let mut h = restored(&place, &left.file);
    h.settle();
    h.press(Key::Escape, Modifiers::NONE);
    assert!(matches!(h.shell.dialog, Some(Dialog::Conflict)));
    assert!(left.record.exists());
    h.wait(1.0);
    h.click("Overwrite");
    assert_eq!(std::fs::read(&left.file).unwrap(), b"my newer text\n");
    assert!(!left.record.exists());
    assert_eq!(std::fs::read(&left.backup).unwrap(), OLD);
}

#[test]
fn the_restored_tab_making_a_missing_file_anew_ends_the_report() {
    let place = Place::new();
    let left = place.cut("a.txt", 1, None);
    let mut h = restored(&place, &left.file);
    h.settle();
    h.press(Key::Escape, Modifiers::NONE);
    assert!(h.shell.dialog.is_none());
    assert!(h.shell.save());
    assert!(!left.record.exists());
    assert_eq!(std::fs::read(&left.backup).unwrap(), OLD);
}

#[test]
fn a_save_before_the_dialog_was_shown_keeps_the_report() {
    let place = Place::new();
    let left = place.cut("a.txt", 1, Some(HALF));
    let mut h = restored(&place, &left.file);
    h.shell.dialog = Some(Dialog::Error("something".into()));
    h.settle();
    overwrite(&mut h);
    assert!(left.record.exists());
    h.shell.dialog = None;
    h.step(Vec::new());
    h.step(Vec::new());
    assert!(h.cut_open(), "still asked about");
}

#[test]
fn another_tab_saved_under_the_name_keeps_the_report() {
    let place = Place::new();
    let left = place.cut("a.txt", 1, Some(HALF));
    let mut h = restored(&place, &left.file);
    shown_and_put_off(&mut h);
    h.shell.ws.new_tab();
    h.shell
        .editor_mut()
        .execute(Command::Insert("unrelated".into()));
    assert!(h.shell.save_as_path(&left.file));
    assert!(left.record.exists());
}

#[test]
fn a_tab_opened_from_the_damaged_file_keeps_the_report() {
    let place = Place::new();
    let left = place.cut("a.txt", 1, Some(HALF));
    let mut h = place.shell();
    h.settle();
    h.press(Key::Escape, Modifiers::NONE);
    h.shell.open(&left.file);
    h.shell.editor_mut().execute(Command::Insert("x".into()));
    assert!(h.shell.save());
    assert!(left.record.exists());
    overwrite(&mut h);
    assert!(left.record.exists());
}

/// The same tab after a quit and a new start: its text is based on the
/// damaged file, not on the one before the crash.
#[test]
fn unsaved_edits_of_the_damaged_file_brought_back_keep_the_report() {
    let place = Place::new();
    let left = place.cut("a.txt", 1, Some(HALF));
    let base = text3_app::Editor::open(&left.file).unwrap().recovery_base();
    let mut h = restored_on(&place, &left.file, base.unwrap());
    h.settle();
    h.press(Key::Escape, Modifiers::NONE);
    assert!(h.shell.save());
    assert!(left.record.exists());
}

/// Revert, or undoing the restored text away, leaves the tab with the damaged
/// file's text.
#[test]
fn a_restored_tab_given_the_files_text_keeps_the_report() {
    for undo in [false, true] {
        let place = Place::new();
        let left = place.cut("a.txt", 1, Some(HALF));
        let mut h = restored(&place, &left.file);
        shown_and_put_off(&mut h);
        if undo {
            h.shell.editor_mut().execute(Command::Undo);
        } else {
            h.shell.revert();
        }
        assert_eq!(h.shell.editor().document().text().as_bytes(), HALF);
        h.shell.editor_mut().execute(Command::Insert("x".into()));
        overwrite(&mut h);
        assert!(left.record.exists(), "undo {undo}");
    }
}

/// The conflict dialog that comes up by itself may meet typing meant for the
/// document: Overwrite waits as Delete does.
#[test]
fn typing_does_not_overwrite_in_a_conflict_dialog_that_came_by_itself() {
    let space = (Key::Space, Modifiers::NONE);
    for cut in [true, false] {
        let place = Place::new();
        let file = if cut {
            place.cut("a.txt", 1, Some(HALF)).file
        } else {
            let file = place.root.join("a.txt");
            std::fs::write(&file, HALF).unwrap();
            file
        };
        let mut h = restored(&place, &file);
        h.settle();
        if cut {
            h.press(Key::Escape, Modifiers::NONE);
        }
        assert!(matches!(h.shell.dialog, Some(Dialog::Conflict)));
        h.press(Key::Tab, Modifiers::SHIFT);
        h.press(space.0, space.1);
        assert_eq!(std::fs::read(&file).unwrap(), HALF, "cut {cut}");
    }
}

#[test]
fn overwrite_works_at_once_in_the_dialog_of_the_users_own_save() {
    let place = Place::new();
    let left = place.cut("a.txt", 1, Some(HALF));
    let mut h = restored(&place, &left.file);
    shown_and_put_off(&mut h);
    h.shell.save();
    h.step(Vec::new());
    h.step(Vec::new());
    h.click("Overwrite");
    assert_eq!(std::fs::read(&left.file).unwrap(), b"my newer text\n");
}

/// A look that never ends, or dies, does not swallow the notice about a
/// restored tab's changed file.
#[test]
fn a_look_that_does_not_answer_leaves_the_usual_notice() {
    fn hangs(_: &Path) -> Vec<text3_io::CutSave> {
        loop {
            std::thread::park();
        }
    }
    fn dies(_: &Path) -> Vec<text3_io::CutSave> {
        std::panic::resume_unwind(Box::new("test"))
    }
    for (look, wait) in [(hangs as super::cut_saves::Look, 5.5), (dies, 0.5)] {
        let place = Place::new();
        let file = place.root.join("a.txt");
        std::fs::write(&file, "changed\n").unwrap();
        let mut h = restored(&place, &file);
        h.shell.cut.look = Some(look);
        h.step(Vec::new());
        h.step(Vec::new());
        if wait > 1.0 {
            h.wait(3.0);
            assert!(h.shell.dialog.is_none(), "still waiting");
            assert!(h.next_frame_in() <= Duration::from_secs(5), "woken");
            h.wait(wait - 3.0);
        } else {
            // Until the dead thread's channel is found closed.
            let end = Instant::now() + Duration::from_secs(60);
            while h.shell.cut.scanning() && Instant::now() < end {
                std::thread::sleep(Duration::from_millis(2));
                h.step(Vec::new());
            }
            assert!(!h.shell.cut.scanning());
            h.wait(wait);
        }
        h.step(Vec::new());
        assert!(matches!(h.shell.dialog, Some(Dialog::Conflict)));
        assert!(says(&h.texts(), "Another program"));
        let status = h.shell.status.clone().unwrap().0;
        assert!(status.contains("changed on disk"), "{status}");
    }
}

/// With the macOS menu, Cmd+W and Cmd+Q reach the dialog only through
/// enabled menu items.
#[test]
fn close_and_quit_stay_enabled_for_the_dialog() {
    let place = Place::new();
    place.cut("a.txt", 1, Some(HALF));
    let mut h = place.shell();
    h.settle();
    assert!(h.shell.enabled(MenuAction::CloseTab));
    assert!(h.shell.enabled(MenuAction::Quit));
    assert!(!h.shell.enabled(MenuAction::Save));
    h.shell.dialog = Some(Dialog::Error("another".into()));
    assert!(!h.shell.enabled(MenuAction::CloseTab));
    assert!(!h.shell.enabled(MenuAction::Quit));
}

#[test]
fn buttons_and_text_fit_the_smallest_window_in_every_language() {
    let place = Place::new();
    let long = "a-very-long-file-name-that-has-to-wrap-somewhere-on-the-way.txt";
    place.cut(long, 1, Some(HALF));
    let mut h = place.shell();
    h.size = text3_app::screenfit::MIN_INNER.into();
    h.settle();
    let width = f64::from(h.size.x);
    for locale in &locales() {
        for readable in [true, false] {
            h.shell.l10n = Localizer::new(&[locale]).unwrap();
            h.shell.cut.set_readable(readable);
            for _ in 0..3 {
                h.step(Vec::new());
            }
            // The dialog's buttons only: the window behind it is cut to
            // this size too.
            let mut update = h.step(Vec::new());
            let ours: Vec<String> = ["save-cut-open", "save-cut-later", "save-cut-delete"]
                .into_iter()
                .map(|id| h.shell.l10n.get(id))
                .collect();
            let path = update.nodes.iter().find(|(_, n)| {
                n.value()
                    .or(n.label())
                    .is_some_and(|t| t.ends_with(long) && t.starts_with(['/', '\\', 'C']))
            });
            let b = path
                .unwrap_or_else(|| panic!("{locale}"))
                .1
                .bounds()
                .unwrap();
            assert!(b.x0 >= 0.0 && b.x1 <= width, "{locale}: {b:?}");
            update
                .nodes
                .retain(|(_, n)| n.label().is_some_and(|l| ours.iter().any(|o| o == l)));
            assert_eq!(update.nodes.len(), if readable { 3 } else { 2 }, "{locale}");
            assert_whole_buttons(&update, locale);
        }
    }
}

/// Headless pictures of the dialog for the G1 review. Not a check:
/// `TEXT3_SHOTS=<dir> cargo test -p text3-app --bin text3
/// cut_save_pictures -- --ignored`.
#[test]
#[ignore = "writes pictures for review"]
fn cut_save_pictures() {
    let Some(dir) = std::env::var_os("TEXT3_SHOTS") else {
        return;
    };
    let dir = PathBuf::from(dir);
    std::fs::create_dir_all(&dir).unwrap();
    let small = egui::Vec2::from(text3_app::screenfit::MIN_INNER);
    for (name, locale, size) in [
        ("cut-en", "en-US", egui::vec2(700.0, 460.0)),
        ("cut-fi-small", "fi-FI", small),
        ("cut-de-small", "de-DE", small),
    ] {
        let place = Place::new();
        place.cut("notes.txt", 1, Some(HALF));
        let mut h = place.shell();
        h.size = size;
        let mut textures = test_render::Textures::default();
        theme::install(&h.ctx);
        theme::set_override(&h.ctx, Some(&theme::LIGHT));
        h.ctx.set_pixels_per_point(2.0);
        h.shell.l10n = Localizer::new(&[locale]).unwrap();
        let mut last = None;
        let mut after = 0;
        while after < 5 {
            h.time += 0.05;
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
                time: Some(h.time),
                ..Default::default()
            };
            let (shell, frame) = (&mut h.shell, &mut h.frame);
            let mut out = h.ctx.run_ui(input, |ui| eframe::App::ui(shell, ui, frame));
            textures.apply(&mut out.textures_delta);
            last = Some(out);
            after += u32::from(h.cut_open());
            std::thread::sleep(Duration::from_millis(2));
        }
        let path = dir.join(format!("{name}.png"));
        let bg = theme::LIGHT.canvas;
        test_render::save(&h.ctx, last.unwrap(), size, bg, &textures, &path);
        theme::set_override(&h.ctx, None);
    }
}
