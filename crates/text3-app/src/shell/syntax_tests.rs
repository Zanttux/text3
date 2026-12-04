//! Highlight results belong to the request made last (#509): a result
//! queued for the tab's old language when it changes is dropped, a tab
//! highlighted again at the same revision keeps the frames coming until
//! the new result is in, and the window idles once it is.

use std::sync::Arc;
use std::time::{Duration, Instant};

use super::*;
use text3_language::Lang;

/// Rust and Python colour this differently.
const CODE: &str = "def f():\n    return 1 # c\nfn main() { let y = 2; }\n";
const PASCAL: &str = "name = Pascal\nextensions = pas\nline_comment = //\nkeywords = begin end\n";
/// The same language, other keywords.
const PASCAL_AGAIN: &str =
    "name = Pascal\nextensions = pas\nline_comment = //\nkeywords = begin end var\n";

fn until(what: &str, mut done: impl FnMut() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(10);
    while !done() {
        assert!(Instant::now() < deadline, "waited for {what}");
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn shell(cfg: Option<&Path>) -> Shell {
    Shell::new(
        Workspace::new(None),
        Localizer::new(&["en-US"]).unwrap(),
        Vec::new(),
        0,
        None,
        Settings::default(),
        cfg.map(Path::to_path_buf),
    )
}

/// Runs only the highlighting step; whether it asked for another frame.
fn frame(shell: &mut Shell, ctx: &egui::Context) -> bool {
    let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
        shell.update_syntax(ui.ctx());
    });
    out.textures_delta.clear();
    out.viewport_output
        .values()
        .any(|v| v.repaint_delay != Duration::MAX)
}

/// Frames as the window draws them without input: one, then another
/// only while one is asked for. What they show then stays until the
/// next input.
fn frames_until_idle(shell: &mut Shell, ctx: &egui::Context) {
    let mut again = frame(shell, ctx);
    until("the window to idle", || {
        if again {
            again = frame(shell, ctx);
        }
        !again
    });
}

/// The window is idle: a frame (as after input) asks for no other and
/// changes no colours.
fn assert_idle(shell: &mut Shell, ctx: &egui::Context, id: TabId) {
    let before = spans(shell, id);
    assert!(!frame(shell, ctx), "idle once the latest result is in");
    assert_eq!(spans(shell, id), before);
}

/// The spans of `text` in `lang`, highlighted on their own.
fn reference(lang: impl Into<text3_language::Language>, text: &str) -> Vec<CharSpan> {
    let mut worker = SyntaxWorker::start();
    let seq = worker.submit(1, Revision(1), lang, text.into()).unwrap();
    let mut got = None;
    until("the reference", || {
        got = worker.poll().into_iter().rfind(|h| h.seq == seq);
        got.is_some()
    });
    got.unwrap().spans
}

/// The lines the gutter marks as fold starts.
fn fold_starts(shell: &Shell) -> Vec<usize> {
    let ed = shell.editor();
    (0..ed.document().rope().len_lines())
        .filter(|&l| ed.is_fold_start(l, 4))
        .collect()
}

fn spans(shell: &Shell, id: TabId) -> Vec<CharSpan> {
    shell
        .spans
        .get(&id)
        .map(|(_, s)| s.clone())
        .unwrap_or_default()
}

/// A result for the current text in the old language, already finished
/// when the language changes (the menu, or Save As to another file type),
/// is dropped; the old colours and folds stay until the new language's
/// arrive.
#[test]
fn an_old_language_result_after_a_language_change_is_dropped() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("a.rs");
    std::fs::write(&file, CODE).unwrap();
    let ctx = egui::Context::default();
    let mut shell = shell(None);
    shell.open(&file);
    let id = shell.ws.active().id;
    frames_until_idle(&mut shell, &ctx);
    assert_eq!(spans(&shell, id), reference(Lang::Rust, CODE));
    assert_idle(&mut shell, &ctx, id);

    // An edit; its Rust result is ready before the next frame.
    shell.editor_mut().replace_range(0..0, "\n");
    let text = format!("\n{CODE}");
    assert!(frame(&mut shell, &ctx), "waiting");
    let mut queued = Vec::new();
    until("the Rust result", || {
        queued.extend(shell.syntax.poll());
        !queued.is_empty()
    });
    // The language changes (as the language menu does); the result is
    // read on the next frame.
    shell
        .lang_override
        .insert(id, Some(Language::Builtin(Lang::Python)));
    shell.highlight_again(id);
    let folds = fold_starts(&shell);
    for h in queued {
        shell.take_highlight(h);
    }
    // Still the old colours and folds, not plain, and waiting for more.
    assert_eq!(spans(&shell, id), reference(Lang::Rust, CODE));
    assert_eq!(fold_starts(&shell), folds);
    assert!(shell.request_syntax(id), "waiting for Python");
    frames_until_idle(&mut shell, &ctx);
    let python = reference(Lang::Python, &text);
    assert_ne!(python, reference(Lang::Rust, &text));
    assert_eq!(spans(&shell, id), python);
    assert_idle(&mut shell, &ctx, id);
}

/// A tab that loses its language (saved as `.txt`) and gains one again
/// (saved as `.rs`) at the same revision is highlighted again and the
/// window idles, instead of waiting forever for a request never made.
#[test]
fn a_tab_that_loses_and_regains_its_language_is_highlighted_again() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("a.rs");
    std::fs::write(&file, CODE).unwrap();
    let ctx = egui::Context::default();
    let mut shell = shell(None);
    shell.open(&file);
    let id = shell.ws.active().id;
    frames_until_idle(&mut shell, &ctx);
    let rust = reference(Lang::Rust, CODE);
    assert_eq!(spans(&shell, id), rust);
    assert_idle(&mut shell, &ctx, id);

    let rev = shell.editor().document().revision();
    for (name, want) in [("a.txt", Vec::new()), ("b.rs", rust)] {
        let path = dir.path().join(name);
        let outcome = shell.editor_mut().save_as(&path);
        assert!(matches!(outcome, SaveOutcome::Saved), "{name}");
        frames_until_idle(&mut shell, &ctx);
        assert_eq!(spans(&shell, id), want, "{name}");
        assert_idle(&mut shell, &ctx, id);
    }
    assert_eq!(shell.editor().document().revision(), rev, "no edit");
}

/// Saving a `.language` file reads it again; the tabs in that language
/// take its new colours without a key press or a click, and the window
/// idles once they have.
#[test]
fn a_language_read_again_colours_the_tab_without_input() {
    let cfg = tempfile::tempdir().unwrap();
    let langs = cfg.path().join(text3_app::languages::FOLDER);
    std::fs::create_dir_all(&langs).unwrap();
    let def = langs.join("pascal.language");
    std::fs::write(&def, PASCAL).unwrap();
    let file = cfg.path().join("demo.pas");
    let text = "begin var x end\n";
    std::fs::write(&file, text).unwrap();
    let ctx = egui::Context::default();
    let mut shell = shell(Some(cfg.path()));
    shell.start_user_languages(&ctx);
    until("the user languages", || {
        shell.poll_user_languages();
        !shell.user_langs.list.is_empty()
    });
    shell.open(&file);
    let id = shell.ws.active().id;
    frames_until_idle(&mut shell, &ctx);
    assert_idle(&mut shell, &ctx, id);
    let before = spans(&shell, id);
    assert!(!before.is_empty());

    let old = shell.user_langs.list[0].clone();
    std::fs::write(&def, PASCAL_AGAIN).unwrap();
    shell.refresh_user_languages();
    until("the language read again", || {
        shell.poll_user_languages();
        !Arc::ptr_eq(&shell.user_langs.list[0], &old)
    });
    let new = Language::User(shell.user_langs.list[0].clone());
    // The frame the read asks for sends the tab again; it reads results
    // before it sends, so the new one cannot be in yet, and it waits for
    // it (more frames) instead of idling with the old colours.
    assert!(frame(&mut shell, &ctx));
    assert_eq!(spans(&shell, id), before, "the old colours meanwhile");
    assert!(shell.request_syntax(id), "waiting for the new colours");
    frames_until_idle(&mut shell, &ctx);
    let after = spans(&shell, id);
    assert_eq!(after, reference(new, text));
    assert_ne!(after, before, "`var` is a keyword now");
    assert_idle(&mut shell, &ctx, id);
}
