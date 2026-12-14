use std::time::{Duration, Instant};

use super::*;
use text3_app::completion::candidates;

const PASCAL: &str = "name = Pascal\nextensions = pas\nline_comment = //\nkeywords = begin end\n";
/// Rust to the eye, but untitled: no language until it is saved.
const CODE: &str = "fn main() {\n    let begin = 1; // continue\n}\n";

fn until(what: &str, mut done: impl FnMut() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(10);
    while !done() {
        assert!(Instant::now() < deadline, "waited for {what}");
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// The spans of tab `id`'s current text, highlighting it as the
/// frames would.
fn spans(shell: &mut Shell, ctx: &egui::Context, id: TabId) -> Vec<CharSpan> {
    until("highlighting", || {
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            shell.update_syntax(ui.ctx())
        });
        out.textures_delta.clear();
        !shell.request_syntax(ctx, id)
    });
    shell
        .spans
        .get(&id)
        .map(|(_, s)| s.clone())
        .unwrap_or_default()
}

/// Whether tab `id`'s keywords hold `word` (a list never offers the
/// whole word typed, so ask for all but its last letter).
fn keyword(shell: &Shell, id: TabId, word: &str) -> bool {
    let prefix = &word[..word.len() - 1];
    shell
        .words
        .keywords_of(id)
        .is_some_and(|k| candidates(&[k], prefix, false).iter().any(|c| c == word))
}

/// Save As to another language highlights the tab and takes its
/// keywords again at once, without an edit; to the same language it
/// does nothing (#505).
#[test]
fn save_as_to_another_language_highlights_and_completes_it_at_once() {
    let dir = tempfile::tempdir().unwrap();
    let langs = dir.path().join(text3_app::languages::FOLDER);
    std::fs::create_dir_all(&langs).unwrap();
    std::fs::write(langs.join("pascal.language"), PASCAL).unwrap();
    let ctx = egui::Context::default();
    let mut shell = Shell::new(
        Workspace::new(None),
        Localizer::new(&["en-US"]).unwrap(),
        Vec::new(),
        0,
        None,
        Settings::default(),
        Some(dir.path().to_path_buf()),
    );
    shell.start_user_languages(&ctx);
    until("the user languages", || {
        shell.poll_user_languages();
        !shell.user_langs.list.is_empty()
    });
    // The same text as Rust and as Pascal, highlighted on their own.
    let mut reference = |name: &str| {
        let path = dir.path().join(name);
        std::fs::write(&path, CODE).unwrap();
        shell.open(&path);
        let id = shell.ws.active().id;
        spans(&mut shell, &ctx, id)
    };
    let rust = reference("ref.rs");
    let pascal = reference("ref.pas");
    assert_ne!(rust, pascal);

    // Untitled, indexed by Complete Word's way: no keywords yet.
    let i = shell.ws.new_tab();
    shell.ws.activate(i);
    let id = shell.ws.active().id;
    shell.editor_mut().replace_range(0..0, CODE);
    assert!(spans(&mut shell, &ctx, id).is_empty(), "plain");
    shell.index_words_now();
    until("the index", || {
        shell.update_words();
        shell.words_ready()
    });
    assert!(!keyword(&shell, id, "continue"));
    let rev = shell.editor().document().revision();

    let rs = dir.path().join("a.rs");
    assert!(shell.save_as_path(&rs));
    assert_eq!(spans(&mut shell, &ctx, id), rust, "Rust");
    until("Rust's keywords", || {
        shell.update_words();
        keyword(&shell, id, "continue")
    });

    let pas = dir.path().join("a.pas");
    assert!(shell.save_as_path(&pas));
    assert_eq!(spans(&mut shell, &ctx, id), pascal, "Pascal");
    until("Pascal's keywords", || {
        shell.update_words();
        !keyword(&shell, id, "continue") && keyword(&shell, id, "begin")
    });
    assert_eq!(shell.editor().document().revision(), rev, "no edit");

    // The same language under another name: nothing to do again.
    let again = dir.path().join("b.pas");
    assert!(shell.save_as_path(&again));
    assert!(shell.requested.contains_key(&id));
    assert!(shell.spans.contains_key(&id));
    assert!(shell.words.sent(id));
}
