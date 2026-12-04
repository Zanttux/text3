//! Prints a document through the real system print path into a PDF file,
//! with no panels (docs/adr/0005-printing.md, #535). It needs the main
//! thread (AppKit), so it runs without the test harness. Other platforms
//! cannot print yet and skip it.

#[cfg(target_os = "macos")]
fn main() {
    use text3_app::print::{Ink, PAGE_MARK, PAGES_MARK, Snapshot, Source};
    use text3_platform::print::{Destination, Job, Labels, Outcome, PrintFont, PrintOptions};

    let mut text = String::new();
    for i in 0..300 {
        text.push_str(&format!("\tline {i}: {}\n", "word ".repeat(i % 40)));
    }
    text.push_str("// 日本語のコメント、中文注释，한국어 주석\n");
    let snap = Snapshot {
        rope: ropey::Rope::from_str(&text),
        name: "sample.rs".into(),
        date: text3_platform::print::local_date().expect("a date"),
        page_label: format!("Page {PAGE_MARK} of {PAGES_MARK}"),
        tab: 4,
        selections: std::iter::once(0..20).collect(),
        colors: vec![(1..5, [0x1d, 0x4e, 0x9e])],
        ink: Ink {
            text: [0x1f, 0x1f, 0x1c],
            number: [0x5a, 0x5a, 0x55],
        },
    };
    let dir = tempfile::tempdir().expect("a temporary folder");
    let print = |letter: bool, options: PrintOptions| -> (Outcome, usize) {
        let path = dir
            .path()
            .join(format!("{letter}-{}.pdf", options.line_numbers));
        let job = Job {
            source: Box::new(Source::new(snap.clone())),
            font: PrintFont {
                size: 10.0,
                ..PrintFont::default()
            },
            options,
            has_selection: true,
            labels: Labels::default(),
        };
        let got = std::rc::Rc::new(std::cell::Cell::new(None));
        let set = got.clone();
        let to = Destination::File {
            path: path.clone(),
            letter,
        };
        text3_platform::print::print(job, to, Box::new(move |o| set.set(Some(o))))
            .expect("printing starts");
        let outcome = got.get().expect("a file job finishes at once");
        let pdf = std::fs::read(&path).expect("a PDF");
        assert!(pdf.starts_with(b"%PDF"), "not a PDF");
        let count = |needle: &[u8]| pdf.windows(needle.len()).filter(|w| *w == needle).count();
        (outcome, count(b"/Type /Page") - count(b"/Type /Pages"))
    };
    let all = PrintOptions::default();
    let (a4, a4_pages) = print(false, all);
    assert!(a4.printed);
    assert_eq!(a4.options, all);
    assert_eq!(a4.pages, a4_pages, "pages laid out = pages in the PDF");
    assert!(a4_pages > 3, "{a4_pages} pages");
    // US Letter is shorter: the layout follows the paper.
    let (_, letter_pages) = print(true, all);
    assert!(
        letter_pages > a4_pages,
        "{letter_pages} on Letter, {a4_pages} on A4"
    );
    // Without line numbers, header and footer the same text takes fewer pages.
    let bare = PrintOptions {
        line_numbers: false,
        syntax_colors: false,
        header_footer: false,
    };
    let (_, bare_pages) = print(false, bare);
    assert!(
        bare_pages < a4_pages,
        "{bare_pages} without decor, {a4_pages} with"
    );
    // Menlo 10 pt, 0.5 in side margins: 86 columns on A4 (82 of text next
    // to the line numbers), 88 on Letter (#540).
    assert_eq!((a4_pages, letter_pages, bare_pages), (11, 12, 10));
    println!(
        "print_pdf: A4 {a4_pages} pages, Letter {letter_pages}, without decor {bare_pages}: ok"
    );
}

#[cfg(not(target_os = "macos"))]
fn main() {
    assert!(!text3_platform::print::available());
    println!("print_pdf: this platform cannot print yet; skipped");
}
