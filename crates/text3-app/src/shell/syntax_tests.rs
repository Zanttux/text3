//! Highlight results belong to the request made last (#509): a result
//! queued for the tab's old language when it changes is dropped, a tab
//! highlighted again at the same revision gets the new result without
//! input, and the window idles once it is in.
//!
//! The worker wakes the window with each result instead of the window
//! polling while it waits (#512): a failing or stopped highlighter leaves
//! the window idle, and a settled result shows without input.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use super::*;
use text3_language::{HighlightError, Highlighter, Lang, Syntax};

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

/// A window without a screen: its frames run on `ctx`, and `woke` is set
/// when a frame is asked for from outside one (the worker's wake).
struct Window {
    ctx: egui::Context,
    woke: Arc<AtomicBool>,
}

impl Window {
    fn new() -> Self {
        let ctx = egui::Context::default();
        let woke = Arc::new(AtomicBool::new(false));
        let w = woke.clone();
        ctx.set_request_repaint_callback(move |_| w.store(true, Ordering::SeqCst));
        Self { ctx, woke }
    }

    /// A worker with `analyze` in place of the highlighter, waking this
    /// window like the shell's own.
    fn worker(&self, analyze: text3_app::syntax::Analyze) -> SyntaxWorker {
        let ctx = self.ctx.clone();
        SyntaxWorker::start_with(move || ctx.request_repaint(), analyze)
    }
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

/// Whether a tab waits for the result of its latest request.
fn waiting(shell: &Shell) -> bool {
    shell
        .requested
        .iter()
        .any(|(id, a)| shell.spans.get(id).map(|(s, _)| *s) != Some(a.seq))
}

/// Frames as the window draws them without input: one, then another
/// whenever one is asked for, by a frame or by a wake from outside.
/// Returns once none is asked for, no tab waits for a result and no wake
/// has followed for a moment (a wake comes just after its result). The
/// frames drawn are counted.
fn frames_until_idle(shell: &mut Shell, win: &Window) -> usize {
    win.woke.store(false, Ordering::SeqCst);
    let mut again = frame(shell, &win.ctx);
    let mut frames = 1;
    let mut quiet: Option<Instant> = None;
    until("the window to idle", || {
        if win.woke.swap(false, Ordering::SeqCst) | again {
            again = frame(shell, &win.ctx);
            frames += 1;
            quiet = None;
            return false;
        }
        if waiting(shell) {
            return false;
        }
        quiet.get_or_insert_with(Instant::now).elapsed() > Duration::from_millis(50)
    });
    frames
}

/// The window is idle: a frame (as after input) asks for no other and
/// changes no colours, and nothing wakes the window afterwards.
fn assert_idle(shell: &mut Shell, win: &Window, id: TabId) {
    let before = spans(shell, id);
    assert!(!frame(shell, &win.ctx), "idle once the latest result is in");
    assert_eq!(spans(shell, id), before);
    win.woke.store(false, Ordering::SeqCst);
    std::thread::sleep(Duration::from_millis(20));
    assert!(!win.woke.load(Ordering::SeqCst), "woken while idle");
}

/// The spans of `text` in `lang`, highlighted on their own.
fn reference(lang: impl Into<text3_language::Language>, text: &str) -> Vec<CharSpan> {
    let mut worker = SyntaxWorker::start(|| {});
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
    let win = Window::new();
    let mut shell = shell(None);
    shell.open(&file);
    let id = shell.ws.active().id;
    frames_until_idle(&mut shell, &win);
    assert_eq!(spans(&shell, id), reference(Lang::Rust, CODE));
    assert_idle(&mut shell, &win, id);

    // An edit; its Rust result is ready before the next frame.
    shell.editor_mut().replace_range(0..0, "\n");
    let text = format!("\n{CODE}");
    frame(&mut shell, &win.ctx);
    assert!(shell.request_syntax(&win.ctx, id), "waiting");
    let mut queued = Vec::new();
    until("the Rust result", || {
        queued.extend(shell.syntax.as_mut().unwrap().poll());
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
    assert!(shell.request_syntax(&win.ctx, id), "waiting for Python");
    frames_until_idle(&mut shell, &win);
    let python = reference(Lang::Python, &text);
    assert_ne!(python, reference(Lang::Rust, &text));
    assert_eq!(spans(&shell, id), python);
    assert_idle(&mut shell, &win, id);
}

/// A tab that loses its language (saved as `.txt`) and gains one again
/// (saved as `.rs`) at the same revision is highlighted again and the
/// window idles, instead of waiting forever for a request never made.
#[test]
fn a_tab_that_loses_and_regains_its_language_is_highlighted_again() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("a.rs");
    std::fs::write(&file, CODE).unwrap();
    let win = Window::new();
    let mut shell = shell(None);
    shell.open(&file);
    let id = shell.ws.active().id;
    frames_until_idle(&mut shell, &win);
    let rust = reference(Lang::Rust, CODE);
    assert_eq!(spans(&shell, id), rust);
    assert_idle(&mut shell, &win, id);

    let rev = shell.editor().document().revision();
    for (name, want) in [("a.txt", Vec::new()), ("b.rs", rust)] {
        let path = dir.path().join(name);
        let outcome = shell.editor_mut().save_as(&path);
        assert!(matches!(outcome, SaveOutcome::Saved), "{name}");
        frames_until_idle(&mut shell, &win);
        assert_eq!(spans(&shell, id), want, "{name}");
        assert_idle(&mut shell, &win, id);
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
    let win = Window::new();
    let mut shell = shell(Some(cfg.path()));
    shell.start_user_languages(&win.ctx);
    until("the user languages", || {
        shell.poll_user_languages();
        !shell.user_langs.list.is_empty()
    });
    shell.open(&file);
    let id = shell.ws.active().id;
    frames_until_idle(&mut shell, &win);
    assert_idle(&mut shell, &win, id);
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
    // it (the worker wakes the window) instead of idling with the old
    // colours.
    frame(&mut shell, &win.ctx);
    assert_eq!(spans(&shell, id), before, "the old colours meanwhile");
    assert!(
        shell.request_syntax(&win.ctx, id),
        "waiting for the new colours"
    );
    frames_until_idle(&mut shell, &win);
    let after = spans(&shell, id);
    assert_eq!(after, reference(new, text));
    assert_ne!(after, before, "`var` is a keyword now");
    assert_idle(&mut shell, &win, id);
}

/// A Rust file in a fresh shell, its tab, and the window.
fn rust_file(dir: &Path, text: &str) -> (Shell, TabId) {
    let file = dir.join("a.rs");
    std::fs::write(&file, text).unwrap();
    let mut shell = shell(None);
    shell.open(&file);
    let id = shell.ws.active().id;
    (shell, id)
}

/// A highlighter that fails answers with no colours: the tab shows plain
/// text and the window idles instead of drawing frames for a result that
/// never comes (#512).
#[test]
fn a_failing_highlighter_lets_the_window_idle() {
    let dir = tempfile::tempdir().unwrap();
    let (mut shell, id) = rust_file(dir.path(), CODE);
    let win = Window::new();
    shell.syntax = Some(win.worker(|_, _, _, _, _| Err(HighlightError::Failed("test".into()))));
    for edit in [false, true] {
        if edit {
            shell.editor_mut().replace_range(0..0, "\n");
        }
        // A few frames: egui's first frames ask for two more, and each
        // wake gives two (egui repeats a repaint once); not one every
        // 16 ms.
        let frames = frames_until_idle(&mut shell, &win);
        assert!(frames <= 8, "{frames} frames");
        assert!(shell.spans.get(&id).is_some_and(|(_, s)| s.is_empty()));
        assert_idle(&mut shell, &win, id);
    }
}

/// A worker that panics wakes the window as it ends; the tab goes plain
/// and the window idles, also after further edits (#512).
#[test]
fn a_panicking_worker_lets_the_window_idle() {
    let dir = tempfile::tempdir().unwrap();
    let (mut shell, id) = rust_file(dir.path(), CODE);
    let win = Window::new();
    shell.syntax = Some(win.worker(|_, _, _, _, _| panic!("test: highlighter panics")));
    frames_until_idle(&mut shell, &win);
    assert!(shell.syntax.as_ref().is_some_and(SyntaxWorker::stopped));
    assert!(!shell.spans.contains_key(&id) && !shell.requested.contains_key(&id));
    assert_idle(&mut shell, &win, id);
    shell.editor_mut().replace_range(0..0, "\n");
    assert!(frames_until_idle(&mut shell, &win) <= 2);
    assert!(!shell.requested.contains_key(&id));
    assert_idle(&mut shell, &win, id);
}

/// Colours updates as Python and a fresh analysis of the Python result
/// as Rust: the settled result always differs from the incremental one.
fn settles_differently(
    h: &mut Highlighter,
    lang: Language,
    text: String,
    prev: Option<&mut Syntax>,
    cancel: &AtomicUsize,
) -> Result<Syntax, HighlightError> {
    let python = Language::Builtin(Lang::Python);
    if prev.is_none() && lang == python {
        h.analyze(Lang::Rust, text, None, Some(cancel))
    } else {
        h.analyze_from(python, text, prev, Some(cancel))
    }
}

/// A settled result, sent once typing has paused and the frames have
/// stopped, shows without a key press or a click (#512).
#[test]
fn a_settled_result_shows_without_input() {
    let dir = tempfile::tempdir().unwrap();
    let (mut shell, id) = rust_file(dir.path(), CODE);
    let win = Window::new();
    shell.syntax = Some(win.worker(settles_differently));
    frames_until_idle(&mut shell, &win);
    assert_eq!(spans(&shell, id), reference(Lang::Python, CODE));
    assert_idle(&mut shell, &win, id);

    shell.editor_mut().replace_range(0..0, "\n");
    let text = format!("\n{CODE}");
    let rust = reference(Lang::Rust, &text);
    assert_ne!(rust, reference(Lang::Python, &text));
    frames_until_idle(&mut shell, &win);
    // The incremental colours (unless the settled ones are in already on
    // a slow machine); the settled ones follow by themselves.
    let deadline = Instant::now() + Duration::from_secs(10);
    while spans(&shell, id) != rust {
        assert!(
            Instant::now() < deadline,
            "the settled colours did not show"
        );
        if win.woke.load(Ordering::SeqCst) {
            frames_until_idle(&mut shell, &win);
        } else {
            std::thread::sleep(Duration::from_millis(5));
        }
    }
    assert_idle(&mut shell, &win, id);
}
