//! Running a text command of an extension (#1211), the whole window
//! headless.
#![allow(clippy::unwrap_used)]

use super::extension_run::ExtCommand;
use super::*;
use egui::accesskit::{Action, ActionRequest, Live, Node, NodeId, TreeId, TreeUpdate};
use egui::{Event, Key, Modifiers};
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

const UP: &str = include_str!("../../../text3-sandbox/tests/probes/up.wat");
const LOOP: &str = include_str!("../../../text3-sandbox/tests/probes/loop.wat");

/// A module whose every command gives `bytes`: the kind and the text.
fn giving(bytes: &str) -> String {
    let data: String = bytes.bytes().map(|b| format!("\\{b:02x}")).collect();
    format!(
        r#"(module
          (memory (export "memory") 2)
          (data (i32.const 0) "{data}")
          (global $next (mut i32) (i32.const 4096))
          (func (export "alloc") (param $len i32) (result i32)
            (local $at i32)
            (local.set $at (global.get $next))
            (global.set $next (i32.add (local.get $at) (local.get $len)))
            (local.get $at))
          (func (export "run") (param i32 i32 i32 i32 i32) (result i64)
            (i64.const {})))"#,
        bytes.len()
    )
}

/// Upper case, but a text that starts with `!` traps.
const PICKY: &str = r#"(module
  (memory (export "memory") 1)
  (global $next (mut i32) (i32.const 1024))
  (func (export "alloc") (param $len i32) (result i32)
    (local $at i32)
    (local.set $at (global.get $next))
    (global.set $next (i32.add (local.get $at) (local.get $len)))
    (local.get $at))
  (func (export "run") (param i32) (param $in i32) (param $len i32) (param i32 i32) (result i64)
    (if (i32.eq (i32.load8_u (local.get $in)) (i32.const 33))
      (then unreachable))
    (i32.store8 (i32.const 8192) (i32.const 0))
    (memory.copy (i32.const 8193) (local.get $in) (local.get $len))
    (i64.or (i64.shl (i64.const 8192) (i64.const 32))
      (i64.extend_i32_u (i32.add (local.get $len) (i32.const 1))))))"#;

fn install(config: &Path, id: &str, name: &str, wat: &str, commands: &[&str]) -> PathBuf {
    let dir = config.join("extensions").join(id);
    std::fs::create_dir_all(dir.join("code")).unwrap();
    let mut manifest = format!("format = 1\nname = {name}\nversion = 1\napi = 1\n");
    for (i, c) in commands.iter().enumerate() {
        manifest.push_str(&format!("command.{} = {c}\n", i + 1));
    }
    std::fs::write(dir.join("package.toml"), manifest).unwrap();
    std::fs::write(dir.join("code/commands.wasm"), wat::parse_str(wat).unwrap()).unwrap();
    dir
}

struct Win {
    dir: tempfile::TempDir,
    s: Shell,
    ctx: egui::Context,
    frame: eframe::Frame,
    time: f64,
    width: f32,
    nodes: Vec<(NodeId, Node)>,
}

impl Win {
    /// A window on `text`, the caret at its start, with these packages
    /// installed: id, name, module and command names.
    fn new(text: &str, packages: &[(&str, &str, &str, &[&str])]) -> Self {
        Self::with(text, packages, Settings::default())
    }

    fn with(text: &str, packages: &[(&str, &str, &str, &[&str])], settings: Settings) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let config = dir.path().join("config");
        std::fs::create_dir_all(&config).unwrap();
        for (id, name, wat, commands) in packages {
            install(&config, id, name, wat, commands);
        }
        let shell = Shell::new(
            Workspace::new(None),
            Localizer::new(&["en-US"]).unwrap(),
            Vec::new(),
            0,
            None,
            settings,
            Some(config),
        );
        let ctx = egui::Context::default();
        theme::install(&ctx);
        ctx.enable_accesskit();
        let mut w = Win {
            dir,
            s: shell,
            ctx,
            frame: eframe::Frame::_new_kittest(),
            time: 0.0,
            width: 1000.0,
            nodes: Vec::new(),
        };
        if !text.is_empty() {
            w.s.editor_mut().execute(Command::Insert(text.to_owned()));
            w.s.editor_mut().select(0..0);
        }
        // As `main` does.
        w.s.start_user_languages(&w.ctx.clone());
        for _ in 0..5 {
            w.tick();
        }
        w.until(|w| !w.s.ext.is_loading() && !w.s.user_langs.is_loading());
        w.tick();
        w
    }

    fn config(&self) -> PathBuf {
        self.dir.path().join("config")
    }

    fn send(&mut self, events: Vec<Event>) {
        self.time += 0.05;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(self.width, 600.0),
            )),
            time: Some(self.time),
            focused: true,
            events,
            ..Default::default()
        };
        let (s, frame) = (&mut self.s, &mut self.frame);
        let mut out = self.ctx.run_ui(input, |ui| eframe::App::ui(s, ui, frame));
        out.textures_delta.clear();
        if let Some(TreeUpdate { nodes, .. }) = out.platform_output.accesskit_update {
            self.nodes = nodes;
        }
    }

    fn tick(&mut self) {
        self.send(Vec::new());
    }

    /// Frames until `done`: it waits for the worker, not for a number of
    /// frames.
    fn until(&mut self, done: impl Fn(&Win) -> bool) {
        let end = Instant::now() + Duration::from_secs(120);
        while !done(self) {
            assert!(Instant::now() < end, "it did not happen");
            std::thread::sleep(Duration::from_millis(2));
            self.tick();
        }
    }

    fn command(&self, label: &str) -> ExtCommand {
        let all = self.s.extension_commands();
        let found = all.iter().find(|c| c.label.ends_with(label));
        found
            .unwrap_or_else(|| panic!("no command {label} in {all:?}"))
            .clone()
    }

    /// Start the command and return at once.
    fn start(&mut self, name: &str) {
        let c = self.command(name);
        self.s.run_extension_command(&c);
    }

    /// Run the command and wait for its end.
    fn run(&mut self, name: &str) {
        self.start(name);
        self.until(|w| !w.s.extension_running());
        self.tick();
    }

    fn text(&self) -> String {
        self.s.editor().document().text()
    }

    fn status(&self) -> &str {
        self.s.status.as_ref().map_or("", |s| s.0.as_str())
    }

    fn select(&mut self, ranges: &[std::ops::Range<usize>]) {
        match ranges {
            // As Find does it, also between the halves of a CRLF.
            [one] => self.s.editor_mut().select(one.clone()),
            _ => {
                let pairs = ranges.iter().map(|r| (r.start, r.end)).collect();
                self.s.editor_mut().execute(Command::SetSelections(pairs));
            }
        }
    }

    fn key(&mut self, key: Key, modifiers: Modifiers) {
        self.send(vec![Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        }]);
        self.tick();
    }

    fn labelled(&self, label: &str) -> Option<&(NodeId, Node)> {
        self.nodes
            .iter()
            .find(|(_, n)| n.label().or(n.value()) == Some(label))
    }

    fn click(&mut self, label: &str) {
        let target = self
            .labelled(label)
            .unwrap_or_else(|| panic!("nothing is called {label}"))
            .0;
        self.send(vec![Event::AccessKitActionRequest(ActionRequest {
            action: Action::Click,
            target_tree: TreeId::ROOT,
            target_node: target,
            data: None,
        })]);
        self.tick();
    }

    fn engines(&self) -> usize {
        self.s.code.engines.load(Ordering::Relaxed)
    }

    /// The document saved as the file `name` with these bytes, then opened.
    fn open(&mut self, name: &str, bytes: &[u8]) -> PathBuf {
        let path = self.dir.path().join(name);
        std::fs::write(&path, bytes).unwrap();
        self.s.open(&path);
        self.tick();
        assert_eq!(self.s.editor().file().unwrap().path, path);
        path
    }

    fn saved(&mut self, path: &Path) -> Vec<u8> {
        let ctx = self.ctx.clone();
        self.s.dispatch(MenuAction::Save, &ctx);
        self.until(|w| !w.s.editor().document().is_dirty());
        std::fs::read(path).unwrap()
    }

    fn undo(&mut self) {
        let ctx = self.ctx.clone();
        self.s.dispatch(MenuAction::Undo, &ctx);
        self.tick();
    }

    fn redo(&mut self) {
        let ctx = self.ctx.clone();
        self.s.dispatch(MenuAction::Redo, &ctx);
        self.tick();
    }

    fn says(&self, id: &str, args: &[(&'static str, &str)]) -> String {
        let args: Vec<_> = args
            .iter()
            .map(|(k, v)| (*k, (*v).to_owned().into()))
            .collect();
        self.s.t(id, &args)
    }

    fn failed(&self, name: &str, reason: &str) -> String {
        let name = self.command(name).label;
        let reason = self.says(reason, &[]);
        self.says(
            "extension-command-failed",
            &[("name", &name), ("reason", &reason)],
        )
    }

    /// Commands that run until cancelled.
    fn endless(&mut self) {
        let mut limits = text3_app::extcode::limits();
        limits.fuel = u64::MAX;
        limits.time = Duration::from_secs(600);
        self.s.code.limits = limits;
    }
}

const SHOUT: &[(&str, &str, &str, &[&str])] = &[("demo", "Demo", UP, &["Shout"])];

#[test]
fn nothing_but_a_run_makes_an_engine() {
    let mut w = Win::new("abc", SHOUT);
    w.open("a.txt", b"a\n");
    let ctx = w.ctx.clone();
    w.s.dispatch(MenuAction::CommandPalette, &ctx);
    w.tick();
    w.s.dispatch(MenuAction::RunExtensionCommand, &ctx);
    w.tick();
    w.until(|w| !w.s.ext.is_loading());
    assert_eq!(w.s.extension_commands().len(), 1);
    assert_eq!(w.engines(), 0);
}

#[test]
fn the_picker_runs_the_chosen_command_on_the_whole_document_after_a_preview() {
    let mut w = Win::new("abc\ndef\n", SHOUT);
    assert!(menu::tools_contains(MenuAction::RunExtensionCommand));
    let ctx = w.ctx.clone();
    w.s.dispatch(MenuAction::RunExtensionCommand, &ctx);
    w.tick();
    w.tick();
    let row = "Extension “Demo”: Shout";
    assert!(w.labelled(row).is_some(), "{:?}", w.s.extension_commands());
    w.key(Key::Enter, Modifiers::NONE);
    w.until(|w| !w.s.extension_running());
    w.tick();
    w.tick();
    assert_eq!(w.text(), "abc\ndef\n", "not applied yet");
    let title = w.says("recipe-preview-title", &[("name", row)]);
    assert!(w.labelled(&title).is_some(), "the preview panel");
    w.click("Apply");
    assert_eq!(w.text(), "ABC\nDEF\n");
    assert_eq!(
        w.status(),
        w.says("extension-command-done", &[("name", row)])
    );
    w.undo();
    assert_eq!(w.text(), "abc\ndef\n", "one step");
    w.redo();
    assert_eq!(w.text(), "ABC\nDEF\n");
    assert_eq!(w.engines(), 1);
}

#[test]
fn cancel_in_the_preview_changes_nothing() {
    let mut w = Win::new("abc", SHOUT);
    w.run("Shout");
    w.tick();
    w.click("Cancel");
    assert_eq!(w.text(), "abc");
    assert!(w.s.replace_preview.is_none());
}

#[test]
fn selections_are_applied_at_once_in_one_step_and_vim_can_undo_it() {
    let settings = Settings {
        vim_keys: true,
        ..Settings::default()
    };
    let mut w = Win::with("ab cd ef", SHOUT, settings);
    w.select(&[0..2, 6..8]);
    w.run("Shout");
    assert!(w.s.replace_preview.is_none());
    assert_eq!(w.text(), "AB cd EF");
    w.key(Key::Escape, Modifiers::NONE);
    w.send(vec![Event::Text("u".into())]);
    w.tick();
    assert_eq!(w.text(), "ab cd ef");
}

#[test]
fn line_ends_encoding_and_every_other_byte_are_kept_on_save() {
    let cases: &[(&str, &[u8], &[u8])] = &[
        ("crlf", b"a b\r\nc d\r\ne\r\n", b"a B\r\nC d\r\ne\r\n"),
        ("lf", b"a b\nc d\ne\n", b"a B\nC d\ne\n"),
        ("cr", b"a b\rc d\re\r", b"a B\rC d\re\r"),
        ("mixed", b"a b\r\nc d\ne\r", b"a B\r\nC d\ne\r"),
        (
            "bom",
            b"\xef\xbb\xbfa b\r\nc d\r\ne\r\n",
            b"\xef\xbb\xbfa B\r\nC d\r\ne\r\n",
        ),
        (
            "multi",
            "å 🐈\r\né x\r\n".as_bytes(),
            "å 🐈\r\né X\r\n".as_bytes(),
        ),
    ];
    let mut w = Win::new("", SHOUT);
    for (name, before, after) in cases {
        let path = w.open(&format!("{name}.txt"), before);
        // From the last word of the first line to the first of the next.
        let text = w.text();
        let chars: Vec<char> = text.chars().collect();
        let start = if *name == "multi" { chars.len() - 4 } else { 2 };
        let at = chars[start..]
            .iter()
            .position(|c| !c.is_whitespace() || *name == "multi")
            .unwrap()
            + start;
        let end = if *name == "multi" {
            at + 3
        } else {
            at + 1 + chars[at + 1..].iter().position(|c| *c == ' ').unwrap()
        };
        w.select(std::slice::from_ref(&(at..end)));
        w.run("Shout");
        assert_eq!(w.saved(&path), *after, "{name}");
    }
}

#[test]
fn a_selection_that_cuts_a_crlf_leaves_it_whole() {
    let breaks = "\0X\nY";
    let mut w = Win::new("", &[("demo", "Demo", &giving(breaks), &["Fixed"])]);
    for (name, range) in [("ends", 0..3), ("starts", 3..6), ("both", 3..7)] {
        let path = w.open(&format!("{name}.txt"), b"ab\r\ncd\r\nef\r\n");
        w.select(std::slice::from_ref(&range));
        w.run("Fixed");
        let text: Vec<char> = "ab\r\ncd\r\nef\r\n".chars().collect();
        let head = usize::from(range.start == 3);
        let tail = usize::from(text[range.end - 1] == '\r');
        let want: String = text[..range.start + head]
            .iter()
            .chain("X\r\nY".chars().collect::<Vec<_>>().iter())
            .chain(&text[range.end - tail..])
            .collect();
        // Nothing to apply when the preview is open instead.
        assert_eq!(w.text(), want, "{name}");
        assert_eq!(w.saved(&path), want.as_bytes(), "{name}");
    }
    // Only the line feed of one: nothing for the command to work on.
    let path = w.open("only.txt", b"ab\r\ncd\r\n");
    w.select(std::slice::from_ref(&(3..4)));
    w.run("Fixed");
    assert_eq!(w.status(), w.says("tools-no-change", &[]));
    assert_eq!(w.saved(&path), b"ab\r\ncd\r\n");
}

#[test]
fn a_file_that_is_not_utf8_is_left_alone() {
    let mut w = Win::new("", SHOUT);
    let path = w.open("u16.txt", b"\xff\xfea\x00\r\x00\n\x00");
    w.run("Shout");
    assert_eq!(w.status(), w.failed("Shout", "extension-reason-encoding"));
    assert_eq!(w.engines(), 0);
    assert_eq!(w.saved(&path), b"\xff\xfea\x00\r\x00\n\x00");
}

#[test]
fn an_empty_result_is_previewed_and_an_unchanged_one_says_so() {
    let mut w = Win::new("abc", &[("demo", "Demo", &giving("\0"), &["Empty"])]);
    w.select(std::slice::from_ref(&(0..2)));
    w.run("Empty");
    assert_eq!(w.text(), "abc", "not before Apply");
    w.tick();
    w.click("Apply");
    assert_eq!(w.text(), "c");
    let mut w = Win::new("ABC", SHOUT);
    w.run("Shout");
    assert!(w.s.replace_preview.is_none());
    assert_eq!(w.status(), w.says("tools-no-change", &[]));
}

#[test]
fn one_selection_that_fails_changes_nothing() {
    let mut w = Win::new("ab !x", &[("demo", "Demo", PICKY, &["Pick"])]);
    w.select(&[0..2, 3..5]);
    w.run("Pick");
    assert_eq!(w.text(), "ab !x");
    assert_eq!(w.status(), w.failed("Pick", "extension-reason-code"));
}

#[test]
fn the_modules_message_is_never_said_as_our_own() {
    let message = "\u{1}Save failed\u{202e}!";
    let mut w = Win::new("abc", &[("demo", "Demo", &giving(message), &["Say"])]);
    w.run("Say");
    let name = w.command("Say").label;
    assert_eq!(
        w.status(),
        w.says(
            "extension-command-message",
            &[("name", &name), ("message", "Save failed!")]
        )
    );
    assert_eq!(w.text(), "abc");
}

#[test]
fn every_error_is_said_and_changes_nothing() {
    let mut w = Win::new("abcdef", SHOUT);
    w.s.code.limits.input_bytes = 3;
    w.run("Shout");
    let name = w.command("Shout").label;
    let reason = w.s.t("extension-reason-input", &[("max", 0.into())]);
    let want = w.says(
        "extension-command-failed",
        &[("name", &name), ("reason", &reason)],
    );
    assert_eq!(w.status(), want);
    assert_eq!(w.engines(), 0);
    w.s.code.limits = text3_app::extcode::limits();
    w.s.code.limits.output_bytes = 3;
    w.run("Shout");
    assert_eq!(w.status(), w.failed("Shout", "extension-reason-result"));
    w.s.code.limits = text3_app::extcode::limits();
    w.s.code.limits.fuel = 1;
    w.run("Shout");
    assert_eq!(w.status(), w.failed("Shout", "extension-reason-limit"));
    assert_eq!(w.text(), "abcdef");
    let mut w = Win::new("abc", &[("demo", "Demo", UP, &["Shout"])]);
    let module = w.config().join("extensions/demo/code/commands.wasm");
    std::fs::write(&module, b"\0asm\x01\0\0\0 is not it").unwrap();
    // The list still says what was there.
    w.run("Shout");
    assert_eq!(w.status(), w.failed("Shout", "extension-reason-changed"));
    // It was read again, and now the module is what is listed.
    w.until(|w| !w.s.ext.is_loading());
    w.run("Shout");
    assert_eq!(w.status(), w.failed("Shout", "extension-reason-code"));
    assert_eq!(w.text(), "abc");
}

#[test]
fn a_change_of_text_tab_or_file_meanwhile_means_nothing_is_applied() {
    let loops: &[(&str, &str, &str, &[&str])] = &[("demo", "Demo", LOOP, &["Loop"])];
    for change in ["edit", "switch", "close", "reload"] {
        let mut w = Win::new("", loops);
        w.endless();
        let path = w.open("a.txt", b"abc\n");
        w.start("Loop");
        let name = w.command("Loop").label;
        w.tick();
        assert!(w.s.extension_running(), "{change}");
        let ctx = w.ctx.clone();
        match change {
            "edit" => {
                w.s.editor_mut().execute(Command::Insert("x".into()));
            }
            "switch" => w.s.dispatch(MenuAction::New, &ctx),
            "close" => w.s.dispatch(MenuAction::CloseTab, &ctx),
            _ => {
                std::fs::write(&path, b"other\n").unwrap();
                w.s.dispatch(MenuAction::Revert, &ctx);
                if w.s.dialog.is_some() {
                    w.key(Key::Enter, Modifiers::NONE);
                }
            }
        }
        w.tick();
        w.tick();
        assert!(!w.s.extension_running(), "{change}");
        assert_eq!(
            w.status(),
            w.says("extension-command-stale", &[("name", &name)]),
            "{change}"
        );
        assert!(w.s.replace_preview.is_none());
    }
}

#[test]
fn a_preview_of_a_changed_text_is_not_applied() {
    let mut w = Win::new("abc", SHOUT);
    w.run("Shout");
    let name = w.command("Shout").label;
    w.s.editor_mut().execute(Command::Insert("x".into()));
    w.tick();
    w.click("Apply");
    assert_eq!(w.text(), "xabc");
    assert_eq!(
        w.status(),
        w.says("extension-command-stale", &[("name", &name)])
    );
}

#[test]
fn progress_shows_after_a_while_is_announced_and_cancel_ends_it() {
    let mut w = Win::new("abc", &[("demo", "Demo", LOOP, &["Loop"])]);
    w.endless();
    w.start("Loop");
    let name = w.command("Loop").label;
    let running = w.says("recipe-running", &[("name", &name)]);
    // The wait is told by the clock egui is given, however long a frame
    // takes on this machine: each tick is 50 ms of it.
    std::thread::sleep(text3_app::recipes::PROGRESS_AFTER * 2);
    for _ in 0..3 {
        w.tick();
        assert!(w.labelled(&running).is_none(), "not at once");
    }
    w.time += 0.3;
    w.tick();
    w.tick();
    assert!(w.labelled("Cancel").is_some(), "after 300 ms");
    let node = &w.labelled(&running).unwrap().1;
    assert_eq!(node.live(), Some(Live::Polite));
    w.click("Cancel");
    assert!(!w.s.extension_running());
    assert_eq!(w.status(), w.failed("Loop", "extension-reason-cancelled"));
}

#[test]
fn escape_cancels_with_the_keyboard_in_the_editor() {
    let loops: &[(&str, &str, &str, &[&str])] = &[("demo", "Demo", LOOP, &["Loop"])];
    let vim = Settings {
        vim_keys: true,
        ..Settings::default()
    };
    for (case, settings) in [
        ("editor", Settings::default()),
        ("split", Settings::default()),
        ("progress window shown", Settings::default()),
        ("vim insert", vim),
    ] {
        let mut w = Win::with("abc", loops, settings);
        let ctx = w.ctx.clone();
        if case == "split" {
            w.s.dispatch(MenuAction::SplitEditor, &ctx);
            w.tick();
            w.tick();
        }
        if case == "vim insert" {
            w.send(vec![Event::Text("i".into())]);
        }
        w.endless();
        w.start("Loop");
        w.tick();
        if case == "progress window shown" {
            w.until(|w| w.labelled("Cancel").is_some());
        }
        let focused = w.ctx.memory(|m| m.focused());
        assert!(focused.is_some(), "{case}: the editor has the keyboard");
        w.key(Key::Escape, Modifiers::NONE);
        assert!(!w.s.extension_running(), "{case}");
        assert_eq!(w.status(), w.failed("Loop", "extension-reason-cancelled"));
        assert_eq!(w.ctx.memory(|m| m.focused()), focused, "{case}");
    }
}

#[test]
fn escape_in_the_palette_closes_it_and_leaves_the_run() {
    let mut w = Win::new("abc", &[("demo", "Demo", LOOP, &["Loop"])]);
    w.endless();
    w.start("Loop");
    let ctx = w.ctx.clone();
    w.s.dispatch(MenuAction::CommandPalette, &ctx);
    w.tick();
    w.tick();
    w.key(Key::Escape, Modifiers::NONE);
    assert!(!w.s.palette.open);
    assert!(w.s.extension_running());
    w.key(Key::Escape, Modifiers::NONE);
    assert!(!w.s.extension_running());
}

#[test]
fn one_run_at_a_time_and_none_where_nothing_may_change() {
    let loops: &[(&str, &str, &str, &[&str])] = &[("demo", "Demo", LOOP, &["Loop"])];
    let both = |w: &Win| {
        (
            w.s.enabled(MenuAction::RunExtensionCommand),
            w.s.enabled(MenuAction::RunRecipe),
        )
    };
    let mut w = Win::new("abc", loops);
    w.endless();
    assert_eq!(both(&w), (true, true));
    w.start("Loop");
    assert_eq!(both(&w), (false, false));
    let engines = w.engines();
    w.start("Loop");
    let entry = w.s.example_entries().remove(0);
    w.s.start_recipe(&entry);
    assert!(w.s.recipe_job.is_none());
    w.until(|w| w.engines() == engines.max(1));
    assert_eq!(w.engines(), 1);
    w.s.editor_mut().set_read_only(true);
    let mut w = Win::new("abc", loops);
    w.s.editor_mut().set_read_only(true);
    assert_eq!(both(&w), (false, false));
    w.start("Loop");
    assert!(!w.s.extension_running());
    let mut w = Win::new("", loops);
    let log = w.dir.path().join("a.log");
    std::fs::write(&log, "one\n").unwrap();
    let ctx = w.ctx.clone();
    w.s.open_log(&log, &ctx);
    w.tick();
    assert!(!w.s.logs.is_empty());
    assert_eq!(both(&w), (false, false));
}

#[test]
fn macros_and_recipes_do_not_record_the_command() {
    let mut w = Win::new("ab cd", SHOUT);
    let ctx = w.ctx.clone();
    w.s.dispatch(MenuAction::RecordMacro, &ctx);
    w.select(std::slice::from_ref(&(0..2)));
    w.run("Shout");
    assert_eq!(w.text(), "AB cd");
    w.s.dispatch(MenuAction::RecordMacro, &ctx);
    w.tick();
    assert!(
        !w.s.macro_cmds
            .iter()
            .any(|c| matches!(c, Command::Insert(_))),
        "{:?}",
        w.s.macro_cmds
    );
    w.s.dispatch(MenuAction::SaveRecipe, &ctx);
    assert_eq!(w.status(), w.says("recipe-save-empty", &[]));
}

#[test]
fn three_limit_hits_in_a_row_turn_the_package_off() {
    let mut w = Win::new("abc", SHOUT);
    let hit = |w: &mut Win| {
        w.s.code.limits.fuel = 1;
        w.run("Shout");
        w.s.code.limits = text3_app::extcode::limits();
    };
    hit(&mut w);
    hit(&mut w);
    // A success starts again.
    w.select(std::slice::from_ref(&(0..1)));
    w.run("Shout");
    hit(&mut w);
    // Cancel and a text that is too large do not count.
    w.s.code.limits.input_bytes = 0;
    w.run("Shout");
    w.s.code.limits = text3_app::extcode::limits();
    hit(&mut w);
    assert!(!w.s.settings.extensions_off.has("demo"));
    w.s.code.limits.fuel = 1;
    w.run("Shout");
    assert!(w.s.settings.extensions_off.has("demo"));
    assert_eq!(
        w.status(),
        w.says("extension-turned-off", &[("name", "Demo")])
    );
    w.until(|w| !w.s.ext.is_loading());
    assert!(w.s.extension_commands().is_empty());
    let saved = Settings::load(&w.config());
    assert!(saved.extensions_off.has("demo"), "saved");
}

#[test]
fn rows_name_the_package_first_and_are_cut() {
    let long = "A very long package name of forty chars.";
    let command = "A command name that is just forty chars";
    let mut w = Win::new(
        "",
        &[
            ("a", long, UP, &[command]),
            ("b", "Twin", UP, &["Save"]),
            ("c", "Twin", UP, &["Save"]),
        ],
    );
    let labels: Vec<String> =
        w.s.extension_commands()
            .iter()
            .map(|c| c.label.clone())
            .collect();
    assert_eq!(labels[1], "Extension “Twin (b)”: Save");
    assert_eq!(labels[2], "Extension “Twin (c)”: Save");
    let package = text3_app::recipes::elide_to(long, 30);
    assert_eq!(labels[0], format!("Extension “{package}”: {command}"));
    w.s.settings.extensions_off.ids.insert("b".into());
    assert_eq!(w.s.extension_commands().len(), 2);
    w.s.settings.extensions_off.all = true;
    assert!(w.s.extension_commands().is_empty());
}

#[test]
fn a_built_in_command_comes_before_one_of_the_same_name() {
    let mut w = Win::new("abc", &[("demo", "Demo", UP, &["Save"])]);
    let ctx = w.ctx.clone();
    w.s.dispatch(MenuAction::CommandPalette, &ctx);
    w.tick();
    w.send(vec![Event::Text("save".into())]);
    w.tick();
    let selected = w
        .nodes
        .iter()
        // The document's tab is selected too.
        .find(|(_, n)| {
            n.role() == egui::accesskit::Role::ListBoxOption && n.is_selected() == Some(true)
        })
        .and_then(|(_, n)| n.label())
        .unwrap()
        .to_owned();
    assert!(selected.starts_with("Save"), "{selected}");
    w.s.palette.set_query("extension save");
    w.tick();
    assert!(w.labelled("Extension “Demo”: Save").is_some());
}

#[test]
fn the_prefix_is_in_view_in_the_narrowest_window() {
    let name = "Ääkkösellinen laajennuksen nimi 漢字漢字漢字漢字";
    let command = "Muotoile kaikki päivämäärät uudelleen 漢";
    let mut w = Win::new("abc", &[("demo", name, UP, &[command])]);
    w.width = text3_app::screenfit::MIN_INNER[0];
    let ctx = w.ctx.clone();
    w.s.dispatch(MenuAction::RunExtensionCommand, &ctx);
    for _ in 0..5 {
        w.tick();
    }
    let label = w.command(command).label;
    let row = &w.labelled(&label).unwrap().1;
    let bounds = row.bounds().unwrap();
    let scale = f64::from(w.ctx.pixels_per_point());
    assert!(bounds.x0 >= 0.0, "{bounds:?}");
    assert!(bounds.x1 <= f64::from(w.width) * scale, "{bounds:?}");
}

#[test]
fn the_dialog_and_settings_say_what_the_code_gets() {
    let w = Win::new("", &[("demo", "Demo", UP, &["Shout", "Whisper"])]);
    let lines = w.s.code_lines(&w.s.ext.packages[0].manifest).unwrap();
    assert!(
        lines[0].starts_with("It contains code: 2 text commands."),
        "{}",
        lines[0]
    );
    assert_eq!(lines[1], "Commands: “Shout”, “Whisper”");
}

#[test]
fn a_run_that_ends_behind_a_dialog_changes_nothing() {
    for (action, selected) in [
        (MenuAction::CloseTab, true),
        (MenuAction::CloseTab, false),
        (MenuAction::Revert, true),
    ] {
        let mut w = Win::new("", SHOUT);
        w.open("a.txt", b"ab");
        w.s.editor_mut().select(2..2);
        w.s.editor_mut().execute(Command::Insert("c".into()));
        w.s.editor_mut().select(0..if selected { 2 } else { 0 });
        w.start("Shout");
        let ctx = w.ctx.clone();
        w.s.dispatch(action, &ctx);
        assert!(w.s.dialog.is_some(), "{action:?}");
        w.until(|w| !w.s.extension_running());
        assert_eq!(w.text(), "abc", "{action:?}");
        assert!(w.s.replace_preview.is_none(), "{action:?} {selected}");
        let name = w.command("Shout").label;
        assert_eq!(
            w.status(),
            w.says("extension-command-dialog", &[("name", &name)]),
            "{action:?} {selected}"
        );
        assert!(w.s.dialog.is_some(), "the question stays");
    }
}

#[test]
fn any_other_end_stops_a_row_of_limit_hits() {
    let both: &[(&str, &str, &str, &[&str])] = &[
        ("demo", "Demo", PICKY, &["Pick"]),
        ("other", "Other", UP, &["Shout"]),
    ];
    let hit = |w: &mut Win, name: &str| {
        w.s.code.limits.fuel = 1;
        w.run(name);
        w.s.code.limits = text3_app::extcode::limits();
    };
    let off = |w: &Win, id: &str| w.s.settings.extensions_off.has(id);
    // A trap in between.
    let mut w = Win::new("!a", both);
    w.select(std::slice::from_ref(&(0..2)));
    hit(&mut w, "Pick");
    hit(&mut w, "Pick");
    w.run("Pick");
    assert_eq!(w.status(), w.failed("Pick", "extension-reason-code"));
    hit(&mut w, "Pick");
    assert!(!off(&w, "demo"));
    // Two packages are counted apart.
    hit(&mut w, "Shout");
    hit(&mut w, "Shout");
    assert!(!off(&w, "demo") && !off(&w, "other"));
    hit(&mut w, "Shout");
    assert!(off(&w, "other") && !off(&w, "demo"));
    hit(&mut w, "Pick");
    // Installing it again starts from nothing.
    let source = w.dir.path().join("source");
    let installed = install(&source, "demo", "Demo", UP, &["Pick"]);
    w.s.start_install(text3_app::extinstall::Source::Folder(installed));
    w.until(|w| w.s.dialog.is_some());
    w.s.dialog = None;
    w.s.finish_install();
    w.until(|w| w.s.install.is_none() && !w.s.ext.is_loading());
    hit(&mut w, "Pick");
    assert!(!off(&w, "demo"), "two before, one after");
}

#[test]
fn a_package_turned_off_or_removed_during_a_run_changes_nothing() {
    let loops: &[(&str, &str, &str, &[&str])] = &[("demo", "Demo", LOOP, &["Loop"])];
    for change in ["off", "all off", "removed"] {
        let mut w = Win::new("abc", loops);
        w.endless();
        w.start("Loop");
        let failed = w.failed("Loop", "extension-reason-cancelled");
        // Past the reading of the module: a package removed before that is
        // reported as changed.
        w.until(|w| w.engines() == 1);
        w.tick();
        assert!(w.s.extension_running(), "{change}");
        match change {
            "off" => {
                w.s.settings.extensions_off.ids.insert("demo".into());
            }
            "all off" => w.s.settings.extensions_off.all = true,
            _ => {
                std::fs::remove_dir_all(w.config().join("extensions/demo")).unwrap();
                w.s.read_extensions(true);
                w.until(|w| !w.s.ext.is_loading());
            }
        }
        w.tick();
        assert!(!w.s.extension_running(), "{change}");
        assert_eq!(w.status(), failed, "{change}");
        assert_eq!(w.text(), "abc");
    }
    // Also from the preview.
    let mut w = Win::new("abc", SHOUT);
    w.run("Shout");
    let failed = w.failed("Shout", "extension-reason-cancelled");
    w.s.settings.extensions_off.ids.insert("demo".into());
    w.tick();
    w.click("Apply");
    assert_eq!(w.text(), "abc");
    assert_eq!(w.status(), failed);
}

#[test]
fn the_highlighted_command_stays_when_the_list_changes() {
    let (aa, bb, cc) = (giving("\0AA"), giving("\0BB"), giving("\0CC"));
    let two: &[(&str, &str, &str, &[&str])] =
        &[("b", "Bee", &bb, &["Run"]), ("c", "Cee", &cc, &["Run"])];
    for picker in [true, false] {
        let mut w = Win::new("x", two);
        w.select(std::slice::from_ref(&(0..1)));
        let ctx = w.ctx.clone();
        let action = if picker {
            MenuAction::RunExtensionCommand
        } else {
            MenuAction::CommandPalette
        };
        w.s.dispatch(action, &ctx);
        w.tick();
        if !picker {
            w.send(vec![Event::Text("extension".into())]);
        }
        w.tick();
        w.key(Key::ArrowDown, Modifiers::NONE);
        install(&w.config(), "a", "Aye", &aa, &["Run"]);
        w.s.read_extensions(true);
        w.until(|w| !w.s.ext.is_loading());
        w.tick();
        w.key(Key::Enter, Modifiers::NONE);
        w.until(|w| !w.s.extension_running());
        w.tick();
        assert_eq!(w.text(), "CC", "picker {picker}");
        // Opened again, the new one is listed.
        w.s.dispatch(action, &ctx);
        w.tick();
        w.tick();
        if picker {
            assert!(w.labelled("Extension “Aye”: Run").is_some());
        }
    }
}

#[test]
fn a_whole_document_applied_from_the_preview_is_saved_as_it_was_but_for_the_change() {
    let cases: &[(&str, &[u8], &[u8])] = &[
        ("crlf", b"ab\r\ncd\r\n", b"AB\r\nCD\r\n"),
        ("bom", b"\xef\xbb\xbfab\ncd\n", b"\xef\xbb\xbfAB\nCD\n"),
    ];
    let mut w = Win::new("", SHOUT);
    for (name, before, after) in cases {
        let path = w.open(&format!("{name}.txt"), before);
        w.run("Shout");
        w.tick();
        w.click("Apply");
        assert_eq!(w.saved(&path), *after, "{name}");
    }
}

#[test]
fn several_selections_that_cut_a_crlf_are_one_undo_step() {
    let mut w = Win::new("", SHOUT);
    let before = b"ab\r\ncd\r\nef\r\n";
    let path = w.open("a.txt", before);
    // Up to the middle of one break, and from the middle of the next.
    w.select(&[1..3, 7..9]);
    let text = w.text();
    w.run("Shout");
    let after = w.text();
    assert_eq!(after, "aB\r\ncd\r\nEf\r\n");
    w.undo();
    assert_eq!(w.text(), text);
    w.redo();
    assert_eq!(w.text(), after);
    assert_eq!(w.saved(&path), after.as_bytes());
}

#[test]
fn a_row_of_a_package_gone_since_it_was_listed_says_so_and_runs_nothing() {
    for picker in [true, false] {
        for change in ["off", "all off", "removed"] {
            let case = format!("{change}, picker {picker}");
            let mut w = Win::new("abc", SHOUT);
            let name = w.command("Shout").label;
            let ctx = w.ctx.clone();
            let action = if picker {
                MenuAction::RunExtensionCommand
            } else {
                MenuAction::CommandPalette
            };
            w.s.dispatch(action, &ctx);
            w.tick();
            if !picker {
                w.send(vec![Event::Text("extension".into())]);
            }
            w.tick();
            assert!(w.labelled(&name).is_some(), "{case}: listed");
            match change {
                "off" => {
                    w.s.settings.extensions_off.ids.insert("demo".into());
                }
                "all off" => w.s.settings.extensions_off.all = true,
                _ => {
                    std::fs::remove_dir_all(w.config().join("extensions/demo")).unwrap();
                    w.s.read_extensions(true);
                    w.until(|w| !w.s.ext.is_loading());
                }
            }
            w.tick();
            w.key(Key::Enter, Modifiers::NONE);
            assert!(!w.s.palette.open, "{case}: the row was picked");
            assert!(!w.s.extension_running(), "{case}");
            let reason = w.says("extension-reason-gone", &[]);
            let failed = w.says(
                "extension-command-failed",
                &[("name", &name), ("reason", &reason)],
            );
            assert_eq!(w.status(), failed, "{case}");
            assert_eq!(w.engines(), 0, "{case}");
            assert_eq!(w.text(), "abc", "{case}");
        }
    }
}

#[test]
fn a_result_behind_an_error_link_or_update_dialog_says_a_dialog_was_open() {
    let dialogs = [
        Dialog::Error("no".into()),
        Dialog::OpenLink("https://example.org/".into()),
        Dialog::Update(FoundUpdate::Release(
            "9.0.0".into(),
            "https://example.org/".into(),
        )),
    ];
    for dialog in dialogs {
        let case = format!("{dialog:?}");
        let mut w = Win::new("abc", SHOUT);
        w.start("Shout");
        // Before the frame that could take the result.
        w.s.dialog = Some(dialog);
        w.until(|w| !w.s.extension_running());
        let name = w.command("Shout").label;
        assert_eq!(
            w.status(),
            w.says("extension-command-dialog", &[("name", &name)]),
            "{case}"
        );
        assert_eq!(w.text(), "abc", "{case}");
        assert!(w.s.replace_preview.is_none(), "{case}");
        assert!(w.s.dialog.is_some(), "{case}: the dialog stays");
    }
}

/// #1230: the folder is read when the palette opens, and what it finds is
/// shown then, not at the next opening.
#[test]
fn a_package_copied_in_by_hand_is_in_the_palette_the_first_time() {
    for (action, others) in [
        (MenuAction::CommandPalette, false),
        (MenuAction::CommandPalette, true),
        (MenuAction::RunExtensionCommand, false),
        (MenuAction::RunExtensionCommand, true),
    ] {
        let mut w = Win::new("abc", if others { SHOUT } else { &[] });
        install(&w.config(), "late", "Late", UP, &["Arrive"]);
        let ctx = w.ctx.clone();
        w.s.dispatch(action, &ctx);
        w.tick();
        w.until(|w| !w.s.ext.is_loading());
        w.send(vec![Event::Text("Arrive".into())]);
        w.tick();
        let row = "Extension “Late”: Arrive";
        assert!(w.labelled(row).is_some(), "{action:?}, others: {others}");
    }
}

#[test]
fn rows_already_listed_keep_their_place_when_a_package_arrives() {
    let mut w = Win::new("abc", &[("zed", "Zed", UP, &["One", "Two"])]);
    // It sorts before the package that is there.
    install(&w.config(), "aaa", "Aaa", LOOP, &["First"]);
    let ctx = w.ctx.clone();
    w.s.dispatch(MenuAction::RunExtensionCommand, &ctx);
    // Before the first frame, so before the new read can be used.
    let labels = |w: &mut Win| -> Vec<String> {
        let rows = w.s.extension_rows();
        rows.into_iter().map(|c| c.label).collect()
    };
    let (one, two) = ("Extension “Zed”: One", "Extension “Zed”: Two");
    assert_eq!(labels(&mut w), [one, two]);
    w.key(Key::ArrowDown, Modifiers::NONE);
    w.until(|w| !w.s.ext.is_loading());
    w.tick();
    assert_eq!(labels(&mut w), [one, two, "Extension “Aaa”: First"]);
    w.key(Key::Enter, Modifiers::NONE);
    w.until(|w| !w.s.extension_running());
    w.tick();
    w.tick();
    let title = w.says("recipe-preview-title", &[("name", two)]);
    assert!(w.labelled(&title).is_some(), "the highlighted one ran");
}

/// Its label changes when another package has the same name, and it is
/// still one row.
#[test]
fn a_row_is_listed_once_when_its_label_changes() {
    let mut w = Win::new("abc", &[("one", "Same", UP, &["Run"])]);
    install(&w.config(), "two", "Same", UP, &["Run"]);
    let ctx = w.ctx.clone();
    w.s.dispatch(MenuAction::RunExtensionCommand, &ctx);
    assert_eq!(w.s.extension_rows().len(), 1, "before the new read is used");
    w.tick();
    w.until(|w| !w.s.ext.is_loading());
    w.tick();
    let rows = w.s.extension_rows();
    let labels: Vec<_> = rows.iter().map(|c| c.label.as_str()).collect();
    let both = ["Extension “Same (one)”: Run", "Extension “Same (two)”: Run"];
    assert_eq!(labels, both);
}

/// In the palette the rows of an extension come in above the recipes.
#[test]
fn a_highlighted_recipe_stays_when_extension_rows_arrive() {
    let highlighted = |w: &Win| -> String {
        let mut rows = w
            .nodes
            .iter()
            .filter(|(_, n)| n.is_selected() == Some(true));
        let found = rows.find_map(|(_, n)| n.label().filter(|l| l.contains("Recipe")));
        found.expect("a highlighted row").to_owned()
    };
    let mut w = Win::new("abc", &[]);
    let ctx = w.ctx.clone();
    w.s.dispatch(MenuAction::CommandPalette, &ctx);
    w.tick();
    w.until(|w| !w.s.ext.is_loading());
    w.send(vec![Event::Text("recipe:".into())]);
    w.tick();
    w.key(Key::ArrowDown, Modifiers::NONE);
    w.tick();
    let before = highlighted(&w);
    // As if the read that began with the opening took this long.
    install(&w.config(), "late", "Recipe", UP, &["Recipe: late"]);
    w.s.code.waiting = true;
    w.s.read_extensions(true);
    w.until(|w| !w.s.ext.is_loading());
    w.tick();
    assert_eq!(w.s.extension_rows().len(), 1, "it arrived");
    assert_eq!(highlighted(&w), before);
}
