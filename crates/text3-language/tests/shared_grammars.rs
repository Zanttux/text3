//! Compiled grammars are shared by every highlighter in the process, and
//! `highlight_loaded` never compiles one on the calling thread (#573). Its
//! own test binary, so no other test has compiled a grammar before.

use std::sync::mpsc;
use std::time::Duration;

use text3_language::{Highlighter, Lang};

/// `highlight_loaded` until it has every grammar, waiting for its
/// `ready` call each time; returns the spans and how many calls it took.
fn until_loaded(lang: Lang, source: &[u8]) -> (Vec<text3_language::Span>, usize) {
    let mut h = Highlighter::new();
    for calls in 1..10 {
        let (tx, rx) = mpsc::channel();
        match h.highlight_loaded(lang, source, move || {
            let _ = tx.send(());
        }) {
            Some(spans) => return (spans, calls),
            None => rx
                .recv_timeout(Duration::from_secs(30))
                .expect("ready was never called"),
        }
    }
    panic!("never highlighted");
}

#[test]
fn grammars_load_in_the_background_once_per_process() {
    let rust = b"fn main() { let x = 1; }\n";
    let (spans, calls) = until_loaded(Lang::Rust, rust);
    assert_eq!(calls, 2, "compiled on the calling thread");
    assert_eq!(
        spans,
        Highlighter::new()
            .highlight(Lang::Rust, rust, None)
            .unwrap()
    );
    // Another highlighter finds Rust compiled.
    let (_, calls) = until_loaded(Lang::Rust, b"struct S;\n");
    assert_eq!(calls, 1);

    // `prepare` compiles a language with the grammars its injections name
    // (HTML: JavaScript and CSS) in the background; then HTML with a
    // script and a style is highlighted at the first call.
    assert!(!text3_language::compiled(Lang::Html));
    text3_language::prepare(&[Lang::Html]);
    let start = std::time::Instant::now();
    while !text3_language::compiled(Lang::Html) {
        assert!(start.elapsed() < Duration::from_secs(30), "never compiled");
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(text3_language::compiled(Lang::JavaScript));
    assert!(text3_language::compiled(Lang::Css));
    let html = b"<p>x</p><script>let a = 1;</script><style>p { color: red }</style>\n";
    let (spans, calls) = until_loaded(Lang::Html, html);
    assert_eq!(calls, 1);
    assert_eq!(
        spans,
        Highlighter::new()
            .highlight(Lang::Html, html, None)
            .unwrap()
    );

    // Markdown injects its inline grammar and the fence's language: each
    // missing one is loaded before the spans come, which are then the
    // same as `highlight`'s.
    let md = b"# Title\n\nSome *text*.\n\n```python\ndef f():\n    return 1\n```\n";
    let (spans, calls) = until_loaded(Lang::Markdown, md);
    assert!(calls >= 2, "{calls} calls");
    assert_eq!(
        spans,
        Highlighter::new()
            .highlight(Lang::Markdown, md, None)
            .unwrap()
    );
    assert!(spans.len() > 3, "{spans:?}");

    // Languages without a grammar never wait.
    let (_, calls) = until_loaded(Lang::Sql, b"SELECT 1;\n");
    assert_eq!(calls, 1);
    assert!(text3_language::compiled(Lang::Sql));
}
