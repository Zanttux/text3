//! Prints a document through the real system print path into PDF files,
//! with no panels (docs/adr/0005-printing.md, #535, #540): straight, and
//! as the dialog does (a sheet whose job runs on the print operation's own
//! thread, twice in a row). It needs the main thread (AppKit), so it runs
//! without the test harness. On Windows the same Direct2D pages as the
//! print dialog's go to the "Microsoft Print to PDF" printer (#536); where
//! that printer is missing the test says so and skips. Platforms that
//! cannot print yet skip it.

#[cfg(target_os = "macos")]
fn main() {
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    use text3_app::print::{Ink, PAGE_MARK, PAGES_MARK, Snapshot, Source};
    use text3_platform::print::{Destination, Job, Labels, Outcome, PrintFont, PrintOptions};

    let mut text = String::new();
    for i in 0..300 {
        text.push_str(&format!("\tline {i}: {}\n", "word ".repeat(i % 40)));
    }
    text.push_str("// 日本語のコメント、中文注释，한국어 주석\n");
    // Emoji sequences take two columns each (#620).
    text.push_str("// \u{2764}\u{fe0f} a 👍🏽 b 👨\u{200d}👩\u{200d}👧 c 1\u{fe0f}\u{20e3} d\n");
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
    let font = PrintFont {
        size: 10.0,
        ..PrintFont::default()
    };
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut n = 0;
    let mut print = |letter: bool, scale: f64, sheet: bool, options: PrintOptions| {
        n += 1;
        let path = dir.path().join(format!("{n}.pdf"));
        let mut source = Source::new(snap.clone());
        // As the shell does: laid out off the main thread first.
        let prelaid = text3_platform::print::lay_out_for_default_paper(&mut source, &font, options);
        assert!(prelaid.is_some());
        let job = Job {
            source: Box::new(source),
            font: font.clone(),
            options,
            has_selection: true,
            labels: Labels::default(),
            prelaid,
            window: None,
        };
        let got: Arc<Mutex<Option<Outcome>>> = Arc::default();
        let set = got.clone();
        let to = Destination::File {
            path: path.clone(),
            letter,
            scale,
            sheet,
        };
        let done = Box::new(move |o| *set.lock().expect("not poisoned") = Some(o));
        text3_platform::print::print(job, to, done).expect("printing starts");
        if sheet {
            assert!(
                text3_platform::print::wait(Duration::from_secs(30)),
                "the sheet's job ended"
            );
        }
        assert!(!text3_platform::print::busy(), "the guard is released");
        let outcome = got.lock().expect("not poisoned").take().expect("done ran");
        let pdf = std::fs::read(&path).expect("a PDF");
        assert!(pdf.starts_with(b"%PDF"), "not a PDF");
        let count = |needle: &[u8]| pdf.windows(needle.len()).filter(|w| *w == needle).count();
        let pages = count(b"/Type /Page") - count(b"/Type /Pages");
        assert!(outcome.printed());
        assert_eq!(outcome.options, options);
        assert_eq!(outcome.pages, pages, "pages laid out = pages in the PDF");
        (pages, path)
    };
    let all = PrintOptions::default();
    // The emoji line as drawn: each sequence a cell of its own, the text
    // after it two columns on (#620).
    {
        use text3_platform::print::PrintSource;
        let mut source = Source::new(snap.clone());
        let pages = source.layout(86, 60, all, false);
        let row = (0..pages)
            .flat_map(|p| source.rows(p, all))
            .find(|r| r.iter().any(|run| run.text.contains('\u{2764}')))
            .expect("the emoji line");
        let cells: Vec<(usize, &str)> = row
            .iter()
            .skip(1) // the line number
            .map(|r| (r.col, r.text.as_str()))
            .collect();
        let at = cells[0].0;
        assert_eq!(
            cells,
            [
                (at, "// "),
                (at + 3, "\u{2764}\u{fe0f}"),
                (at + 5, " a "),
                (at + 8, "👍🏽"),
                (at + 10, " b "),
                (at + 13, "👨\u{200d}👩\u{200d}👧"),
                (at + 15, " c "),
                (at + 18, "1\u{fe0f}\u{20e3}"),
                (at + 20, " d"),
            ]
        );
    }
    let bare = PrintOptions {
        line_numbers: false,
        syntax_colors: false,
        header_footer: false,
    };
    // Menlo 10 pt, 0.5 in margins (AppKit sets the paper's own margins when
    // the paper is set; Text³ keeps at least 0.5 in): A4 86 columns (82 of
    // text next to the line numbers) × 60 rows, Letter 89 × 56 (#540).
    let (a4, a4_pdf) = print(false, 1.0, false, all);
    let (letter, _) = print(true, 1.0, false, all);
    let (without, _) = print(false, 1.0, false, bare);
    assert_eq!((a4, letter, without), (10, 10, 9));
    // Scale: at 50 % a page holds twice the text in each direction, at
    // 200 % half; the glyphs are half or twice as tall, and the text stays
    // inside every page and reaches across it (#540: AppKit does not scale
    // a view that paginates itself).
    let (half, half_pdf) = print(false, 0.5, false, all);
    let (double, double_pdf) = print(false, 2.0, false, all);
    assert!(
        half < a4 && double > a4,
        "50 %: {half}, 100 %: {a4}, 200 %: {double}"
    );
    let text_box =
        |p: &std::path::Path| text3_platform::print::pdf_text_box(p).expect("PDFKit reads the PDF");
    let normal = text_box(&a4_pdf);
    for (name, pdf, ratio) in [
        ("100 %", &a4_pdf, 1.0),
        ("50 %", &half_pdf, 0.5),
        ("200 %", &double_pdf, 2.0),
    ] {
        let b = text_box(pdf);
        assert!(b.inside, "{name}: text outside the page: {b:?}");
        assert!(
            b.right > 0.8 * b.width,
            "{name}: text does not reach across the page: {b:?}"
        );
        let r = b.glyph_height / normal.glyph_height;
        assert!(
            (r - ratio).abs() < 0.15 * ratio,
            "{name}: glyphs {r:.2}× as tall: {b:?}"
        );
        println!(
            "print_pdf: {name}: text to x {:.0} of {:.0}, glyphs {:.1} pt",
            b.right, b.width, b.glyph_height
        );
    }
    // The dialog's path, twice: the job runs on the operation's thread,
    // the end comes back to the main thread and frees the guard (#540).
    let (first, _) = print(false, 1.0, true, all);
    let (second, _) = print(false, 1.0, true, all);
    assert_eq!((first, second), (a4, a4));
    println!(
        "print_pdf: A4 {a4}, Letter {letter}, without decor {without}, 50 % {half}, 200 % {double}, sheet {first} and {second} pages: ok"
    );
}

#[cfg(windows)]
fn main() {
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, Instant};

    use text3_app::print::{Ink, PAGE_MARK, PAGES_MARK, Snapshot, Source};
    use text3_platform::print::{
        Destination, Job, Labels, Outcome, PrintError, PrintFont, PrintOptions,
    };

    assert!(text3_platform::print::available());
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
        selections: Vec::new(),
        colors: vec![(1..5, [0x1d, 0x4e, 0x9e])],
        ink: Ink {
            text: [0x1f, 0x1f, 0x1c],
            number: [0x5a, 0x5a, 0x55],
        },
    };
    let font = PrintFont {
        size: 10.0,
        ..PrintFont::default()
    };
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut n = 0;
    // Pages laid out, and pages in the PDF once the spooler has written it;
    // `None` when there is no "Microsoft Print to PDF" printer.
    let mut print = |letter: bool, options: PrintOptions| -> Option<(usize, usize)> {
        n += 1;
        let path = dir.path().join(format!("{n}.pdf"));
        let mut source = Source::new(snap.clone());
        let prelaid = text3_platform::print::lay_out_for_default_paper(&mut source, &font, options);
        assert!(prelaid.is_some());
        let job = Job {
            source: Box::new(source),
            font: font.clone(),
            options,
            has_selection: false,
            labels: Labels {
                job: "sample.rs".into(),
                ..Labels::default()
            },
            prelaid,
            window: None,
        };
        let got: Arc<Mutex<Option<Outcome>>> = Arc::default();
        let set = got.clone();
        let to = Destination::File {
            path: path.clone(),
            letter,
            scale: 1.0,
            sheet: false,
        };
        let done = Box::new(move |o| *set.lock().expect("not poisoned") = Some(o));
        match text3_platform::print::print(job, to, done) {
            Ok(()) => {}
            // Only a missing printer skips; any other error fails the test.
            Err(PrintError::NoPdfPrinter) => return None,
            Err(e) => panic!("printing did not start: {e:?}"),
        }
        assert!(!text3_platform::print::busy(), "the guard is released");
        let outcome = got.lock().expect("not poisoned").take().expect("done ran");
        assert!(outcome.printed());
        assert_eq!(outcome.options, options);
        // The spooler writes the file after the job is handed over.
        let start = Instant::now();
        let pdf = loop {
            let pdf = std::fs::read(&path).unwrap_or_default();
            let tail = &pdf[pdf.len().saturating_sub(64)..];
            if tail.windows(5).any(|w| w == b"%%EOF") {
                break pdf;
            }
            assert!(
                start.elapsed() < Duration::from_secs(60),
                "no PDF from the spooler"
            );
            std::thread::sleep(Duration::from_millis(200));
        };
        assert!(pdf.starts_with(b"%PDF"), "not a PDF");
        let count = |needle: &[u8]| pdf.windows(needle.len()).filter(|w| *w == needle).count();
        let pages = count(b"/Type /Page") + count(b"/Type/Page")
            - count(b"/Type /Pages")
            - count(b"/Type/Pages");
        Some((outcome.pages, pages))
    };
    let all = PrintOptions::default();
    let bare = PrintOptions {
        line_numbers: false,
        syntax_colors: false,
        header_footer: false,
    };
    let Some((a4, a4_pdf)) = print(false, all) else {
        println!("print_pdf: no \"Microsoft Print to PDF\" printer here; skipped");
        return;
    };
    let (letter, letter_pdf) = print(true, all).expect("printed");
    let (without, without_pdf) = print(false, bare).expect("printed");
    assert_eq!((a4, letter, without), (a4_pdf, letter_pdf, without_pdf));
    assert!(without < a4, "no header, footer or numbers: fewer pages");
    println!("print_pdf: A4 {a4}, Letter {letter}, without decor {without} pages: ok");
}

#[cfg(not(any(target_os = "macos", windows)))]
fn main() {
    assert!(!text3_platform::print::available());
    println!("print_pdf: this platform cannot print yet; skipped");
}
