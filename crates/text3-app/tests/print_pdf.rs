//! Prints a document through the real system print path into PDF files,
//! with no panels (docs/adr/0005-printing.md, #535, #540): straight, and
//! as the dialog does (a sheet whose job runs on the print operation's own
//! thread, twice in a row). It needs the main thread (AppKit), so it runs
//! without the test harness. On Windows the same Direct2D pages as the
//! print dialog's go to the "Microsoft Print to PDF" printer (#536); where
//! that printer is missing the test says so and skips. Platforms that
//! cannot print yet skip it.

/// The fonts that ship with Text³, for prints that match across
/// platforms (#636): the name the PDF embeds, the font as the shell passes
/// it, and the pages the sample takes in it on A4 with every option, as
/// macOS and Linux print them. Hack is egui's built-in font (the editor's
/// default, no family name); the others are the bundled files.
#[cfg(unix)]
fn shipped_fonts() -> Vec<(&'static str, text3_platform::print::PrintFont, usize)> {
    use text3_platform::print::PrintFont;
    let hack = {
        let defs = eframe::egui::FontDefinitions::default();
        let name = defs.families[&eframe::egui::FontFamily::Monospace][0].clone();
        let data = &defs.font_data[&name];
        (data.font.clone(), data.index)
    };
    let mut fonts = vec![(
        "Hack",
        PrintFont {
            data: Some(hack),
            family: None,
            size: 10.0,
        },
        10,
    )];
    let bundled = [
        ("JetBrainsMono", "JetBrains Mono", 11),
        ("FiraCode", "Fira Code", 11),
        ("CascadiaCode", "Cascadia Code", 9),
        ("SourceCodePro", "Source Code Pro", 10),
        ("IBMPlexMono", "IBM Plex Mono", 10),
        ("Inconsolata", "Inconsolata", 8),
    ];
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/fonts");
    for (file, family, pages) in bundled {
        let data = std::fs::read(dir.join(format!("{file}-Regular.ttf"))).expect("a bundled font");
        let font = PrintFont {
            data: Some((
                std::sync::Arc::new(data) as text3_platform::print::FontBytes,
                0,
            )),
            family: Some(family.into()),
            size: 10.0,
        };
        fonts.push((file, font, pages));
    }
    fonts
}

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
            markdown: false,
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
        preview: false,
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

    // Export as PDF (#537): the job goes into a partial file as a sheet
    // with the progress panel, and the finished file replaces the target
    // whole; "Selection only" exports the selection's lines.
    let export = |selection_only: bool| -> (usize, String) {
        let target = dir
            .path()
            .join(if selection_only { "sel.pdf" } else { "all.pdf" });
        std::fs::write(&target, b"old").expect("an old target");
        let temp = dir.path().join(".export.text3-partial.pdf");
        let mut source = Source::new(snap.clone());
        let prelaid = text3_platform::print::lay_out_for_default_paper(&mut source, &font, all);
        let job = Job {
            source: Box::new(source),
            font: font.clone(),
            options: all,
            has_selection: true,
            markdown: false,
            labels: Labels {
                job: "sample.rs".into(),
                ..Labels::default()
            },
            prelaid,
            window: None,
        };
        let got: Arc<Mutex<Option<Outcome>>> = Arc::default();
        let set = got.clone();
        let done = Box::new(move |o| *set.lock().expect("not poisoned") = Some(o));
        let to = Destination::Export {
            path: temp.clone(),
            selection_only,
        };
        text3_platform::print::print(job, to, done).expect("the export starts");
        assert!(
            text3_platform::print::wait(Duration::from_secs(60)),
            "the export ended"
        );
        let outcome = got.lock().expect("not poisoned").take().expect("done ran");
        assert!(outcome.printed());
        text3_io::replace_with(&temp, &target).expect("the target is replaced");
        assert!(!temp.exists());
        assert_eq!(
            text3_platform::print::pdf_title(&target).as_deref(),
            Some("sample.rs"),
            "the PDF's title is the document's name"
        );
        let pdf = std::fs::read(&target).expect("a PDF");
        assert!(pdf.starts_with(b"%PDF"), "not a PDF");
        let count = |needle: &[u8]| pdf.windows(needle.len()).filter(|w| *w == needle).count();
        let pages = count(b"/Type /Page") - count(b"/Type /Pages");
        assert_eq!(outcome.pages, pages);
        let text = text3_platform::print::pdf_text(&target).expect("PDFKit reads the text");
        (pages, text)
    };
    let (pages, text) = export(false);
    assert!(pages >= 9, "{pages} pages");
    assert!(text.contains("line 299:"), "the last line is there");
    assert!(text.contains("sample.rs"), "the header is there");
    let (sel_pages, sel_text) = export(true);
    assert_eq!(sel_pages, 1);
    // Characters 0..20 cover lines 1 and 2 (0-based 0 and 1), which keep
    // their numbers.
    assert!(
        sel_text.contains("line 0:")
            && sel_text.contains("line 1:")
            && !sel_text.contains("line 2:"),
        "{sel_text:?}"
    );
    println!("print_pdf: export {pages} pages, selection {sel_pages}: ok");

    // The fonts that ship with Text³ take the same pages as on Linux
    // (#636).
    for (name, font, want) in shipped_fonts() {
        let path = dir.path().join(format!("{name}.pdf"));
        let mut source = Source::new(snap.clone());
        let prelaid = text3_platform::print::lay_out_for_default_paper(&mut source, &font, all);
        let job = Job {
            source: Box::new(source),
            font,
            options: all,
            has_selection: false,
            markdown: false,
            labels: Labels::default(),
            prelaid,
            window: None,
        };
        let got: Arc<Mutex<Option<Outcome>>> = Arc::default();
        let set = got.clone();
        let to = Destination::File {
            path: path.clone(),
            letter: false,
            scale: 1.0,
            sheet: false,
        };
        let done = Box::new(move |o| *set.lock().expect("not poisoned") = Some(o));
        text3_platform::print::print(job, to, done).expect("printing starts");
        let outcome = got.lock().expect("not poisoned").take().expect("done ran");
        assert!(outcome.printed());
        let pdf = std::fs::read(&path).expect("a PDF");
        assert!(
            pdf.windows(name.len()).any(|w| w == name.as_bytes()),
            "{name} is embedded"
        );
        assert_eq!(outcome.pages, want, "{name}: pages");
        println!("print_pdf: {name}: {want} pages: ok");
    }
    drawn_export();
    big_export_probe();
}

/// Drawn pages (the Markdown preview, #532) through the real export path:
/// a source whose Preview choice lays out items; its text, a link and an
/// image reach the PDF, and its pages are those laid out. On Linux the
/// PDF is read with poppler's tools (pdfinfo, pdftotext), where installed.
#[cfg(any(unix, windows))]
fn drawn_export() {
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    use text3_platform::print::{
        Bitmap, Decor, Destination, Item, Job, Labels, Outcome, PrintFont, PrintOptions,
        PrintSource, Run, TextRun,
    };

    /// 120 lines of text, 40 to a page, each line a run; an image and a
    /// link on the first page.
    #[derive(Debug)]
    struct Drawn {
        per_page: usize,
        /// Shown on the first two pages: one image in the PDF.
        image: Arc<Bitmap>,
    }
    impl PrintSource for Drawn {
        fn layout(&mut self, _: usize, _: usize, _: PrintOptions, _: bool) -> usize {
            1
        }
        fn decor(&self, page: usize, pages: usize) -> Decor {
            Decor {
                left: "drawn.md".into(),
                right: String::new(),
                footer: format!("{} / {pages}", page + 1),
            }
        }
        fn rows(&self, _: usize, _: PrintOptions) -> Vec<Vec<Run>> {
            vec![vec![Run {
                col: 0,
                text: "source".into(),
                rgb: [0, 0, 0],
            }]]
        }
        fn lay_out_drawn(&mut self, _: f64, height: f64, o: PrintOptions) -> Option<usize> {
            o.preview.then(|| {
                self.per_page = ((height / 14.0) as usize).clamp(1, 40);
                120_usize.div_ceil(self.per_page)
            })
        }
        fn items(&self, page: usize) -> Vec<Item> {
            let mut items = Vec::new();
            for k in 0..self.per_page {
                let line = page * self.per_page + k;
                if line >= 120 {
                    break;
                }
                items.push(Item::Text(TextRun {
                    x: 0.0,
                    y: 12.0 + k as f32 * 14.0,
                    text: format!("Drawn line {line}"),
                    width: 200.0,
                    font: 0,
                    size: 11.0,
                    rgba: [0x1f, 0x1f, 0x1c, 255],
                    bold: line == 0,
                    italic: line == 1,
                    angle: 0.0,
                }));
            }
            if page == 0 {
                // CJK in the job's CJK face, a shared collection (#702).
                // A bold heading with a colour emoji: its letters are
                // stroked, the rocket is not (#714 review).
                items.push(Item::Text(TextRun {
                    x: 0.0,
                    y: 640.0,
                    text: "Launch 🚀".into(),
                    width: 70.0,
                    font: 0,
                    size: 16.0,
                    rgba: [0x1f, 0x1f, 0x1c, 255],
                    bold: true,
                    italic: false,
                    angle: 0.0,
                }));
                items.push(Item::Text(TextRun {
                    x: 0.0,
                    y: 600.0,
                    text: "中文打印".into(),
                    width: 44.0,
                    font: 2,
                    size: 11.0,
                    rgba: [0x1f, 0x1f, 0x1c, 255],
                    bold: false,
                    italic: false,
                    angle: 0.0,
                }));
                items.push(Item::Rect {
                    rect: [300.0, 0.0, 400.0, 50.0],
                    radius: 4.0,
                    fill: Some([0xf4, 0xf4, 0xf4, 255]),
                    stroke: Some((1.0, [0xd4, 0xd4, 0xd4, 255])),
                });
                items.push(Item::Link {
                    rect: [0.0, 0.0, 120.0, 14.0],
                    url: "https://example.org/".into(),
                });
            }
            if page < 2 {
                items.push(Item::Image {
                    rect: [300.0, 60.0, 340.0, 100.0],
                    image: self.image.clone(),
                });
            }
            // The same image twice on the first page (#714 review).
            if page == 0 {
                items.push(Item::Image {
                    rect: [350.0, 60.0, 390.0, 100.0],
                    image: self.image.clone(),
                });
            }
            items
        }
        fn fonts(&self) -> Vec<PrintFont> {
            let plain = PrintFont {
                size: 11.0,
                ..PrintFont::default()
            };
            let cjk = PrintFont {
                data: text3_app::fonts::cjk_face("zh-CN"),
                ..plain.clone()
            };
            vec![plain.clone(), plain, cjk]
        }
    }

    let dir = tempfile::tempdir().expect("a temporary folder");
    let path = dir.path().join("drawn.pdf");
    let options = PrintOptions {
        preview: true,
        ..PrintOptions::default()
    };
    let font = PrintFont {
        size: 10.0,
        ..PrintFont::default()
    };
    let mut source = Drawn {
        per_page: 1,
        image: Arc::new(Bitmap {
            width: 2,
            height: 2,
            rgba: [255, 0, 0, 255].repeat(4),
        }),
    };
    let prelaid = text3_platform::print::lay_out_for_default_paper(&mut source, &font, options);
    let job = Job {
        source: Box::new(source),
        font: font.clone(),
        options,
        has_selection: false,
        markdown: true,
        labels: Labels {
            job: "drawn.md".into(),
            ..Labels::default()
        },
        prelaid,
        window: None,
    };
    let got: Arc<Mutex<Option<Outcome>>> = Arc::default();
    let set = got.clone();
    let done = Box::new(move |o| *set.lock().expect("not poisoned") = Some(o));
    let to = Destination::Export {
        path: path.clone(),
        selection_only: false,
    };
    text3_platform::print::print(job, to, done).expect("the export starts");
    #[cfg(target_os = "macos")]
    assert!(
        text3_platform::print::wait(Duration::from_secs(60)),
        "the export ended"
    );
    let start = std::time::Instant::now();
    let outcome = loop {
        if let Some(o) = got.lock().expect("not poisoned").take() {
            break o;
        }
        assert!(start.elapsed() < Duration::from_secs(120), "done ran");
        std::thread::sleep(Duration::from_millis(10));
    };
    assert!(outcome.printed());
    assert!(outcome.options.preview, "the choice comes back");
    assert!(outcome.pages >= 3, "{} pages", outcome.pages);
    // Windows: the export (GDI) and the print dialog's route (Direct2D)
    // make the pages laid out; their text is compressed, and Windows has no
    // reader for it here.
    #[cfg(windows)]
    {
        let count =
            |pdf: &[u8], needle: &[u8]| pdf.windows(needle.len()).filter(|w| *w == needle).count();
        let pages_of = |pdf: &[u8]| {
            count(pdf, b"/Type /Page") + count(pdf, b"/Type/Page")
                - count(pdf, b"/Type /Pages")
                - count(pdf, b"/Type/Pages")
        };
        let pdf = std::fs::read(&path).expect("a PDF");
        assert_eq!(
            outcome.pages,
            pages_of(&pdf),
            "pages laid out = pages in the PDF"
        );
        let d2d = dir.path().join("drawn-d2d.pdf");
        let mut source = Drawn {
            per_page: 1,
            image: Arc::new(Bitmap {
                width: 2,
                height: 2,
                rgba: [255, 0, 0, 255].repeat(4),
            }),
        };
        let prelaid = text3_platform::print::lay_out_for_default_paper(&mut source, &font, options);
        let job = Job {
            source: Box::new(source),
            font: font.clone(),
            options,
            has_selection: false,
            markdown: true,
            labels: Labels {
                job: "drawn.md".into(),
                ..Labels::default()
            },
            prelaid,
            window: None,
        };
        let got: Arc<Mutex<Option<Outcome>>> = Arc::default();
        let set = got.clone();
        let done = Box::new(move |o| *set.lock().expect("not poisoned") = Some(o));
        let to = Destination::File {
            path: d2d.clone(),
            letter: false,
            scale: 1.0,
            sheet: false,
        };
        text3_platform::print::print(job, to, done).expect("the print starts");
        let drawn = got.lock().expect("not poisoned").take().expect("done ran");
        assert!(drawn.printed() && drawn.options.preview, "{drawn:?}");
        let pdf = std::fs::read(&d2d).expect("a PDF");
        assert_eq!(drawn.pages, pages_of(&pdf), "Direct2D: pages in the PDF");
        if let Some(keep) = std::env::var_os("TEXT3_PRINT_KEEP") {
            let _ = std::fs::copy(&path, std::path::Path::new(&keep).join("drawn-gdi.pdf"));
            let _ = std::fs::copy(&d2d, std::path::Path::new(&keep).join("drawn-d2d.pdf"));
        }
        // The image shown on two pages is in each PDF once, and the text is
        // text (#714 review), read with Python's zlib where there is one.
        for (route, pdf) in [("GDI", &path), ("Direct2D", &d2d)] {
            match pdf_objects(pdf) {
                Some((_, images, shown, sizes)) => {
                    // The 2 × 2 test image, shown three times on two
                    // pages: GDI's PDF holds it once; Direct2D's print
                    // control writes a page's resources with the page, so
                    // once a page, however often the page shows it (one
                    // bitmap a document). Its PDF may also hold the rocket
                    // as a picture, with a soft mask.
                    let ours = sizes.iter().filter(|s| *s == "2 2 colour").count();
                    let want = if route == "GDI" { 1 } else { 2 };
                    assert_eq!(
                        ours,
                        want,
                        "{route}: the image once a {}: {sizes:?}",
                        if want == 1 { "document" } else { "page" }
                    );
                    assert!(shown > 0, "{route}: text in the PDF");
                    println!(
                        "print_pdf: drawn {route}: the image {ours} times ({images} images: {sizes:?}), {shown} text operators: ok"
                    );
                }
                None => println!("print_pdf: drawn {route}: no Python, objects not read"),
            }
        }
        println!(
            "print_pdf: drawn export {} pages, Direct2D {} pages: ok",
            outcome.pages, drawn.pages
        );
    }
    #[cfg(unix)]
    drawn_text(&outcome, &path);
}

/// The drawn export's text, link and image checks (macOS: PDFKit; Linux:
/// poppler and Python's zlib).
#[cfg(unix)]
fn drawn_text(outcome: &text3_platform::print::Outcome, path: &std::path::Path) {
    let path = path.to_owned();
    #[cfg(target_os = "macos")]
    let text = {
        let pdf = std::fs::read(&path).expect("a PDF");
        let count = |needle: &[u8]| pdf.windows(needle.len()).filter(|w| *w == needle).count();
        let pages = count(b"/Type /Page") - count(b"/Type /Pages");
        assert_eq!(outcome.pages, pages, "pages laid out = pages in the PDF");
        assert!(count(b"/URI") >= 1, "the link is in the PDF");
        assert!(
            count(b"(https://example.org/)") >= 1,
            "the link keeps its https address"
        );
        text3_platform::print::pdf_text(&path).expect("PDFKit reads the text")
    };
    // Cairo keeps objects in compressed streams: poppler reads them.
    #[cfg(not(target_os = "macos"))]
    let text = {
        let poppler = |args: &[&str]| {
            std::process::Command::new(args[0])
                .args(&args[1..])
                .arg(&path)
                .args(args[0].eq("pdftotext").then_some("-"))
                .output()
                .ok()
                .filter(|o| o.status.success())
                .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        };
        let Some(info) = poppler(&["pdfinfo"]) else {
            println!(
                "print_pdf: drawn export {} pages (no poppler): ok",
                outcome.pages
            );
            return;
        };
        let pages: usize = info
            .lines()
            .find_map(|l| l.strip_prefix("Pages:"))
            .and_then(|n| n.trim().parse().ok())
            .expect("pdfinfo counts the pages");
        assert_eq!(outcome.pages, pages, "pages laid out = pages in the PDF");
        // Links: Cairo 1.16 and later (pdfinfo -url: poppler 21.10).
        if let Some(urls) = poppler(&["pdfinfo", "-url"]) {
            assert!(urls.contains("https://example.org/"), "the link: {urls}");
            // The link's rectangle lies over its text (#712 review: it was
            // the margin's width off), and the image shown on two pages is
            // in the PDF once. The PDF's objects are read with Python's
            // zlib (Cairo compresses them), where there is one.
            let height: f64 = info
                .lines()
                .find_map(|l| l.strip_prefix("Page size:"))
                .and_then(|v| v.split_whitespace().nth(2)?.parse().ok())
                .expect("the page height");
            if let Some((rects, images, _, _)) = pdf_objects(&path) {
                assert_eq!(images, 1, "the image once");
                let bbox = poppler(&["pdftotext", "-bbox"]).expect("words and boxes");
                let word = bbox
                    .lines()
                    .find(|l| l.contains(">Drawn</word>"))
                    .expect("the first line's first word");
                let at = |k: &str| -> f64 {
                    let from = word.find(&format!("{k}=\"")).expect(k) + k.len() + 2;
                    word[from..]
                        .split('"')
                        .next()
                        .and_then(|v| v.parse().ok())
                        .expect("a number")
                };
                let (x0, y0, x1, y1) = (at("xMin"), at("yMin"), at("xMax"), at("yMax"));
                let over = rects.iter().any(|r| {
                    // PDF rectangles count up from the page's bottom.
                    let (top, bottom) = (height - r[3].max(r[1]), height - r[3].min(r[1]));
                    r[0].min(r[2]) < x1 && r[0].max(r[2]) > x0 && top < y1 && bottom > y0
                });
                assert!(over, "a link over {word}: {rects:?}");
            }
        }
        poppler(&["pdftotext"]).expect("pdftotext reads the text")
    };
    for want in [
        "Drawn line 0",
        "Drawn line 1",
        "Drawn line 119",
        "drawn.md",
        "中文打印",
    ] {
        // Linux: only where a Chinese font is installed (fontconfig).
        let cjk_font = cfg!(target_os = "macos")
            || std::process::Command::new("fc-list")
                .arg(":lang=zh-cn")
                .output()
                .is_ok_and(|o| !o.stdout.is_empty());
        if want.is_ascii() || cjk_font {
            assert!(text.contains(want), "{want:?} in {text:?}");
        }
    }
    assert!(!text.contains("source"), "the rows were not drawn");
    println!(
        "print_pdf: drawn export {} pages, text, link: ok",
        outcome.pages
    );
}

/// Link rectangles, images, text-showing operators and each image's
/// "width height colour|mask" in a PDF ([`pdf_objects`]).
#[cfg(not(target_os = "macos"))]
type PdfObjects = (Vec<[f64; 4]>, usize, usize, Vec<String>);

/// The link rectangles, the number of images and the number of text-showing
/// operators in the PDF at `path`, from its objects as Python's zlib reads
/// them (`None` without Python).
#[cfg(not(target_os = "macos"))]
fn pdf_objects(path: &std::path::Path) -> Option<PdfObjects> {
    const SCRIPT: &str = r#"
import re, sys, zlib
d = open(sys.argv[1], 'rb').read()
parts = [d]
for m in re.finditer(rb'stream\r?\n', d):
    e = d.find(b'endstream', m.end())
    try:
        parts.append(zlib.decompress(d[m.end():e]))
    except Exception:
        pass
t = b'\n'.join(parts)
for m in re.finditer(rb'/Rect\s*\[([^\]]*)\]', t):
    if b'/Link' in t[max(0, m.start() - 300):m.end() + 300]:
        print('rect', m.group(1).decode())
print('images', len(re.findall(rb'/Subtype\s*/Image', t)))
print('text', len(re.findall(rb'\bT[Jj]\b', t)))
for m in re.finditer(rb'/Subtype\s*/Image', t):
    a = t.rfind(b'obj', 0, m.start())
    e = t.find(b'stream', m.end())
    d = t[a if a >= 0 else max(0, m.start() - 400):e if e >= 0 else m.end() + 400]
    w = re.search(rb'/Width\s+(\d+)', d)
    h = re.search(rb'/Height\s+(\d+)', d)
    gray = re.search(rb'/ColorSpace\s*/DeviceGray', d) is not None
    print('image', w.group(1).decode() if w else '?', h.group(1).decode() if h else '?', 'mask' if gray else 'colour')
"#;
    // Windows installs Python as `python`.
    let out = ["python3", "python"].iter().find_map(|python| {
        std::process::Command::new(python)
            .args(["-I", "-c", SCRIPT])
            .arg(path)
            .output()
            .ok()
            .filter(|o| o.status.success())
    })?;
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    let mut rects = Vec::new();
    let (mut images, mut shown, mut sizes) = (0, 0, Vec::new());
    for line in text.lines() {
        if let Some(r) = line.strip_prefix("rect ") {
            let v: Vec<f64> = r
                .split_whitespace()
                .filter_map(|n| n.parse().ok())
                .collect();
            if let [a, b, c, d] = v[..] {
                rects.push([a, b, c, d]);
            }
        } else if let Some(n) = line.strip_prefix("images ") {
            images = n.trim().parse().ok()?;
        } else if let Some(n) = line.strip_prefix("text ") {
            shown = n.trim().parse().ok()?;
        } else if let Some(wh) = line.strip_prefix("image ") {
            sizes.push(wh.trim().to_owned());
        }
    }
    Some((rects, images, shown, sizes))
}

#[cfg(any(target_os = "macos", windows))]
/// TEXT3_PRINT_BIG_MB=100: times an export of that many MB of log lines
/// (a measurement, not a check; #537 review).
fn big_export_probe() {
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, Instant};

    use text3_app::print::{Ink, PAGE_MARK, PAGES_MARK, Snapshot, Source};
    use text3_platform::print::{Destination, Job, Labels, Outcome, PrintFont, PrintOptions};

    let Some(mb) = std::env::var("TEXT3_PRINT_BIG_MB")
        .ok()
        .and_then(|v| v.parse::<f64>().ok())
    else {
        return;
    };
    // TEXT3_PRINT_BIG_EMOJI: emoji on every line (#668).
    let emoji = if std::env::var_os("TEXT3_PRINT_BIG_EMOJI").is_some() {
        " ✅ 👍🏽 👨\u{200d}👩\u{200d}👧 😀"
    } else {
        ""
    };
    let bytes = (mb * 1048576.0) as usize;
    let mut text = String::with_capacity(bytes);
    let mut i = 0usize;
    while text.len() < bytes {
        text.push_str(&format!(
            "2026-12-04T10:00:00Z INFO request {i} served in 12 ms from cache shard 7{emoji}\n"
        ));
        i += 1;
    }
    let snap = Snapshot {
        rope: ropey::Rope::from_str(&text),
        name: "big.log".into(),
        date: "2026-12-04".into(),
        page_label: format!("Page {PAGE_MARK} of {PAGES_MARK}"),
        tab: 4,
        selections: Vec::new(),
        colors: Vec::new(),
        ink: Ink {
            text: [0x1f, 0x1f, 0x1c],
            number: [0x5a, 0x5a, 0x55],
        },
    };
    drop(text);
    let font = PrintFont {
        size: 10.0,
        ..PrintFont::default()
    };
    let dir = tempfile::tempdir().expect("a temporary folder");
    let temp = dir.path().join("big.pdf");
    let start = Instant::now();
    let mut source = Source::new(snap);
    let options = PrintOptions::default();
    let prelaid = text3_platform::print::lay_out_for_default_paper(&mut source, &font, options);
    let laid_out = start.elapsed();
    let job = Job {
        source: Box::new(source),
        font,
        options,
        has_selection: false,
        markdown: false,
        labels: Labels {
            job: "big.log".into(),
            ..Labels::default()
        },
        prelaid,
        window: None,
    };
    let got: Arc<Mutex<Option<Outcome>>> = Arc::default();
    let set = got.clone();
    let done = Box::new(move |o| *set.lock().expect("not poisoned") = Some(o));
    let to = Destination::Export {
        path: temp.clone(),
        selection_only: false,
    };
    text3_platform::print::print(job, to, done).expect("the export starts");
    let outcome = loop {
        let _ = text3_platform::print::wait(Duration::from_millis(200));
        if let Some(o) = got.lock().expect("not poisoned").take() {
            break o;
        }
        assert!(
            start.elapsed() < Duration::from_secs(3600),
            "the big export ended"
        );
    };
    let total = start.elapsed();
    let size = std::fs::metadata(&temp).map_or(0, |m| m.len());
    // As the shell ends it (#660): the flush off the UI thread, then the
    // swap over an existing PDF and the folder's flush on it.
    let flush = Instant::now();
    text3_platform::print::flush_file(&temp).expect("the PDF is flushed");
    let flush = flush.elapsed();
    let target = dir.path().join("old.pdf");
    std::fs::write(&target, b"old").expect("an old PDF");
    let swap = Instant::now();
    let swapped = text3_platform::print::replace_file(&temp, &target, true);
    let swap = swap.elapsed();
    assert!(matches!(swapped, Some(Ok(()))), "{swapped:?}");
    println!(
        "print_pdf: {mb} MB export: {:?}, {} pages, laid out in {:.2} s, total {:.1} s, PDF {:.1} MB, flush {:.1} ms (worker), swap {:.1} ms (UI)",
        outcome.end,
        outcome.pages,
        laid_out.as_secs_f64(),
        total.as_secs_f64(),
        size as f64 / 1048576.0,
        flush.as_secs_f64() * 1000.0,
        swap.as_secs_f64() * 1000.0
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
            markdown: false,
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
        preview: false,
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

    // Export as PDF (#537): on a thread of its own; `done` comes once the
    // spooler has written the whole file, which then replaces the target.
    let target = dir.path().join("export.pdf");
    std::fs::write(&target, b"old").expect("an old target");
    let temp = dir.path().join(".export.pdf.text3-partial.pdf");
    let mut source = Source::new(snap.clone());
    let prelaid = text3_platform::print::lay_out_for_default_paper(&mut source, &font, all);
    let job = Job {
        source: Box::new(source),
        font: font.clone(),
        options: all,
        has_selection: false,
        markdown: false,
        labels: Labels {
            job: "export.pdf".into(),
            ..Labels::default()
        },
        prelaid,
        window: None,
    };
    let got: Arc<Mutex<Option<Outcome>>> = Arc::default();
    let set = got.clone();
    let done = Box::new(move |o| *set.lock().expect("not poisoned") = Some(o));
    let to = Destination::Export {
        path: temp.clone(),
        selection_only: false,
    };
    text3_platform::print::print(job, to, done).expect("the export starts");
    let start = Instant::now();
    let outcome = loop {
        if let Some(o) = got.lock().expect("not poisoned").take() {
            break o;
        }
        assert!(
            start.elapsed() < Duration::from_secs(120),
            "the export ended"
        );
        std::thread::sleep(Duration::from_millis(100));
    };
    assert!(outcome.printed());
    text3_io::replace_with(&temp, &target).expect("the target is replaced");
    let pdf = std::fs::read(&target).expect("a PDF");
    assert!(pdf.starts_with(b"%PDF"), "not a PDF");
    assert!(
        pdf[pdf.len().saturating_sub(64)..]
            .windows(5)
            .any(|w| w == b"%%EOF")
    );
    let count = |needle: &[u8]| pdf.windows(needle.len()).filter(|w| *w == needle).count();
    let pages = count(b"/Type /Page") + count(b"/Type/Page")
        - count(b"/Type /Pages")
        - count(b"/Type/Pages");
    assert_eq!(outcome.pages, pages);
    println!("print_pdf: export {pages} pages: ok");

    // #612 review: Export as PDF (GDI into the file) lays a document out
    // exactly as the print path (Direct2D) does, for the editor's default
    // font (Hack, from its data) and installed ones, CJK line included.
    let letter = text3_platform::print::default_paper_is_letter();
    let hack = {
        let defs = eframe::egui::FontDefinitions::default();
        let name = defs.families[&eframe::egui::FontFamily::Monospace][0].clone();
        let data = &defs.font_data[&name];
        Some((data.font.clone(), data.index))
    };
    // Combining marks, emoji sequences and a CJK page label too (#619
    // review, #620): they take the columns the layout counts.
    let mut parity = snap.clone();
    let mut text = parity.rope.to_string();
    text.push_str(
        "caf\u{65}\u{301} na\u{ef}ve \u{2764}\u{fe0f} 👍🏽 👨\u{200d}👩\u{200d}👧 ok 😀 ✅ 👍 1\u{fe0f}\u{20e3} end\n",
    );
    parity.rope = ropey::Rope::from_str(&text);
    // GDI places each character by `char_advances`: across a row they add
    // up to where the next cell starts, an emoji sequence two columns.
    {
        use text3_platform::print::PrintSource;
        let mut source = Source::new(parity.clone());
        let pages = source.layout(86, 60, all, false);
        let row = (0..pages)
            .flat_map(|p| source.rows(p, all))
            .find(|r| r.iter().any(|run| run.text.contains('\u{2764}')))
            .expect("the emoji line");
        for (a, b) in row.iter().skip(1).zip(row.iter().skip(2)) {
            let advance: usize = text3_core::print::char_advances(&a.text).iter().sum();
            assert_eq!(a.col + advance, b.col, "{:?}", a.text);
        }
        let heart = row
            .iter()
            .find(|r| r.text.contains('\u{2764}'))
            .expect("the heart");
        assert_eq!(text3_core::print::char_advances(&heart.text), [2, 0]);
    }
    parity.page_label = format!("第 {PAGE_MARK} 页，共 {PAGES_MARK} 页");
    // A font case: its name, embedded font bytes with a face index, or a
    // system family.
    type FontCase = (
        &'static str,
        Option<(text3_platform::print::FontBytes, u32)>,
        Option<String>,
    );
    let bundled = |file: &str| -> Option<(text3_platform::print::FontBytes, u32)> {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/fonts");
        let bytes = std::fs::read(dir.join(file)).expect("a bundled font");
        Some((Arc::new(bytes), 0))
    };
    let fonts: [FontCase; 4] = [
        ("Hack", hack, None),
        ("Consolas", None, Some("Consolas".into())),
        ("Cascadia Mono", None, Some("Cascadia Mono".into())),
        // A variable font, from its data (#668).
        (
            "Inconsolata",
            bundled("Inconsolata-Regular.ttf"),
            Some("Inconsolata".into()),
        ),
    ];
    for (name, data, family) in fonts {
        let font = PrintFont {
            data,
            family,
            size: 10.0,
        };
        let run = |to: Destination| -> (Outcome, std::path::PathBuf) {
            let path = match &to {
                Destination::File { path, .. } | Destination::Export { path, .. } => path.clone(),
                Destination::Dialog => unreachable!(),
            };
            let mut source = Source::new(parity.clone());
            let prelaid = text3_platform::print::lay_out_for_default_paper(&mut source, &font, all);
            let job = Job {
                source: Box::new(source),
                font: font.clone(),
                options: all,
                has_selection: false,
                markdown: false,
                labels: Labels {
                    job: "sample.rs".into(),
                    ..Labels::default()
                },
                prelaid,
                window: None,
            };
            let got: Arc<Mutex<Option<Outcome>>> = Arc::default();
            let set = got.clone();
            let done = Box::new(move |o| *set.lock().expect("not poisoned") = Some(o));
            text3_platform::print::print(job, to, done).expect("printing starts");
            let start = Instant::now();
            loop {
                if let Some(o) = got.lock().expect("not poisoned").take() {
                    return (o, path);
                }
                assert!(
                    start.elapsed() < Duration::from_secs(120),
                    "{name}: it ended"
                );
                std::thread::sleep(Duration::from_millis(100));
            }
        };
        let file = dir.path().join(format!("{name}-d2d.pdf"));
        let (d2d, _) = run(Destination::File {
            path: file,
            letter,
            scale: 1.0,
            sheet: false,
        });
        let gdi_path = dir.path().join(format!("{name}-gdi.pdf"));
        let (gdi, gdi_path) = run(Destination::Export {
            path: gdi_path,
            selection_only: false,
        });
        assert!(d2d.printed() && gdi.printed(), "{name}");
        assert_eq!(gdi.pages, d2d.pages, "{name}: the same pages either way");
        let pdf = std::fs::read(&gdi_path).expect("a PDF");
        let count = |needle: &[u8]| pdf.windows(needle.len()).filter(|w| *w == needle).count();
        let pages = count(b"/Type /Page") + count(b"/Type/Page")
            - count(b"/Type /Pages")
            - count(b"/Type/Pages");
        assert_eq!(pages, gdi.pages, "{name}: pages in the exported PDF");
        // TEXT3_PRINT_KEEP=<folder>: keep both PDFs to compare by eye.
        if let Some(keep) = std::env::var_os("TEXT3_PRINT_KEEP") {
            let keep = std::path::PathBuf::from(keep);
            let _ = std::fs::copy(
                dir.path().join(format!("{name}-d2d.pdf")),
                keep.join(format!("{name}-d2d.pdf")),
            );
            let _ = std::fs::copy(&gdi_path, keep.join(format!("{name}-gdi.pdf")));
        }
        println!(
            "print_pdf: {name}: {} pages through Direct2D and through GDI: ok",
            d2d.pages
        );
    }

    // The fonts that ship with Text³ print in their own face on A4 with
    // every option (#636, #668): Inconsolata, a variable font, in its
    // default one (its first named instance, UltraCondensed ExtraLight,
    // took 5 pages). The pages on macOS and Linux are second: Fira Code,
    // IBM Plex Mono and Inconsolata differ by one, as DirectWrite's row
    // height (the font's line height rounded up to whole DIPs) fits a few
    // rows more or fewer on a page.
    let dir_fonts = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/fonts");
    let shipped = [
        ("JetBrainsMono", "JetBrains Mono", 11, 11),
        ("FiraCode", "Fira Code", 10, 11),
        ("CascadiaCode", "Cascadia Code", 9, 9),
        ("SourceCodePro", "Source Code Pro", 10, 10),
        ("IBMPlexMono", "IBM Plex Mono", 11, 10),
        ("Inconsolata", "Inconsolata", 7, 8),
    ];
    for (file, family, want, macos) in shipped {
        let data: text3_platform::print::FontBytes =
            Arc::new(std::fs::read(dir_fonts.join(format!("{file}-Regular.ttf"))).expect("a font"));
        let path = dir.path().join(format!("{file}-a4.pdf"));
        let job = Job {
            source: Box::new(Source::new(snap.clone())),
            font: PrintFont {
                data: Some((data, 0)),
                family: Some(family.into()),
                size: 10.0,
            },
            options: all,
            has_selection: false,
            labels: Labels {
                job: "sample.rs".into(),
                ..Labels::default()
            },
            prelaid: None,
            window: None,
            markdown: false,
        };
        let got: Arc<Mutex<Option<Outcome>>> = Arc::default();
        let set = got.clone();
        let done = Box::new(move |o| *set.lock().expect("not poisoned") = Some(o));
        let to = Destination::File {
            path: path.clone(),
            letter: false,
            scale: 1.0,
            sheet: false,
        };
        text3_platform::print::print(job, to, done).expect("printing starts");
        let start = Instant::now();
        let outcome = loop {
            if let Some(o) = got.lock().expect("not poisoned").take() {
                break o;
            }
            assert!(
                start.elapsed() < Duration::from_secs(120),
                "{file}: it ended"
            );
            std::thread::sleep(Duration::from_millis(100));
        };
        assert!(outcome.printed(), "{file}");
        if let Some(keep) = std::env::var_os("TEXT3_PRINT_KEEP") {
            let _ = std::fs::copy(
                &path,
                std::path::Path::new(&keep).join(format!("{file}-a4.pdf")),
            );
        }
        assert_eq!(outcome.pages, want, "{file}: pages on A4");
        println!("print_pdf: {file}: {want} pages on A4 (macOS {macos}): ok");
    }
    drawn_export();
    big_export_probe();
}

/// Linux (#538): GtkPrintOperation's export, under a display (Xvfb in
/// CI); skipped where GTK 3 is not installed or cannot start.
#[cfg(all(unix, not(target_os = "macos")))]
fn main() {
    use std::sync::mpsc::channel;
    use std::time::Duration;

    use text3_app::print::{Ink, PAGE_MARK, PAGES_MARK, Snapshot, Source};
    use text3_platform::print::{
        Destination, Job, Labels, Outcome, PrintError, PrintFont, PrintOptions,
    };

    if let Some(which) = std::env::var_os("TEXT3_DIALOG_SHOT") {
        dialog_for_pictures(&which.to_string_lossy());
        return;
    }
    // CI sets TEXT3_REQUIRE_GTK=1: there a missing GTK or display fails.
    let required = std::env::var_os("TEXT3_REQUIRE_GTK").is_some_and(|v| v == "1");
    if !text3_platform::print::available() {
        assert!(!required, "GTK 3 is required (TEXT3_REQUIRE_GTK=1)");
        println!("print_pdf: GTK 3 is not installed; skipped");
        return;
    }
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
    // Pages laid out and pages in the PDF; `None` when GTK cannot start
    // (no display).
    let mut print = |to: Destination, options: PrintOptions| -> Option<(Outcome, Vec<u8>)> {
        n += 1;
        let path = match &to {
            Destination::File { path, .. } | Destination::Export { path, .. } => path.clone(),
            Destination::Dialog => unreachable!(),
        };
        let job = Job {
            source: Box::new(Source::new(snap.clone())),
            font: font.clone(),
            options,
            has_selection: false,
            markdown: false,
            labels: Labels {
                job: "sample.rs".into(),
                ..Labels::default()
            },
            prelaid: None,
            window: None,
        };
        let (tx, rx) = channel();
        let done = Box::new(move |o| {
            let _ = tx.send(o);
        });
        match text3_platform::print::print(job, to, done) {
            Ok(()) => {}
            Err(PrintError::Unavailable) => return None,
            Err(e) => panic!("printing did not start: {e:?}"),
        }
        let outcome = rx
            .recv_timeout(Duration::from_secs(120))
            .expect("the job ended");
        assert!(!text3_platform::print::busy(), "the guard is released");
        let pdf = std::fs::read(&path).expect("a PDF");
        let _ = n;
        Some((outcome, pdf))
    };
    // Cairo keeps page objects in compressed object streams: the pages
    // are counted by poppler's pdfinfo (poppler-utils), where installed.
    let pages_in = |pdf: &[u8]| -> Option<usize> {
        let path = dir.path().join("count.pdf");
        std::fs::write(&path, pdf).ok()?;
        let out = std::process::Command::new("pdfinfo")
            .arg(&path)
            .output()
            .ok()?;
        String::from_utf8_lossy(&out.stdout)
            .lines()
            .find_map(|l| l.strip_prefix("Pages:"))
            .and_then(|n| n.trim().parse().ok())
    };
    let file = |name: &str, letter: bool| Destination::File {
        path: dir.path().join(name),
        letter,
        scale: 1.0,
        sheet: false,
    };
    let all = PrintOptions::default();
    let bare = PrintOptions {
        line_numbers: false,
        syntax_colors: false,
        header_footer: false,
        preview: false,
    };
    let Some((a4, a4_pdf)) = print(file("a4.pdf", false), all) else {
        assert!(!required, "GTK could not start (TEXT3_REQUIRE_GTK=1)");
        println!("print_pdf: GTK could not start (no display); skipped");
        return;
    };
    assert!(a4.printed(), "{a4:?}");
    assert!(a4_pdf.starts_with(b"%PDF"), "not a PDF");
    let (letter, letter_pdf) = print(file("letter.pdf", true), all).expect("printed");
    let (without, without_pdf) = print(file("bare.pdf", false), bare).expect("printed");
    // The paper chosen: A4 is 595 pt wide, US Letter 612.
    let width = |pdf: &[u8]| -> Option<f64> {
        let path = dir.path().join("size.pdf");
        std::fs::write(&path, pdf).ok()?;
        let out = std::process::Command::new("pdfinfo")
            .arg(&path)
            .output()
            .ok()?;
        String::from_utf8_lossy(&out.stdout)
            .lines()
            .find_map(|l| l.strip_prefix("Page size:"))
            .and_then(|v| v.split_whitespace().next()?.parse().ok())
    };
    if let (Some(a), Some(l)) = (width(&a4_pdf), width(&letter_pdf)) {
        assert!(
            (a - 595.3).abs() < 1.0 && (l - 612.0).abs() < 1.0,
            "{a} {l}"
        );
    }
    if let (Some(a), Some(l), Some(w)) = (
        pages_in(&a4_pdf),
        pages_in(&letter_pdf),
        pages_in(&without_pdf),
    ) {
        assert_eq!((a4.pages, letter.pages, without.pages), (a, l, w));
    }
    assert!(
        without.pages < a4.pages,
        "no header, footer or numbers: fewer pages"
    );
    println!(
        "print_pdf: A4 {}, Letter {}, without decor {} pages: ok",
        a4.pages, letter.pages, without.pages
    );
    drawn_export();
    // Export as PDF: the text comes back out (poppler's pdftotext, where
    // installed), the line after the CJK comment's wrap included.
    let export = dir.path().join("export.pdf");
    let to = Destination::Export {
        path: export.clone(),
        selection_only: false,
    };
    let (outcome, pdf) = print(to, all).expect("exported");
    assert!(outcome.printed());
    if let Some(p) = pages_in(&pdf) {
        assert_eq!(outcome.pages, p);
    }
    if let Ok(out) = std::process::Command::new("pdftotext")
        .arg(&export)
        .arg("-")
        .output()
    {
        let text = String::from_utf8_lossy(&out.stdout);
        assert!(text.contains("line 299:"), "the last line is in the PDF");
        assert!(text.contains("sample.rs"), "the header names the file");
        // The Title is the document's name (Cairo 1.16 and later).
        let info = std::process::Command::new("pdfinfo").arg(&export).output();
        if let Ok(info) = info {
            let info = String::from_utf8_lossy(&info.stdout);
            assert!(
                info.lines()
                    .any(|l| l.starts_with("Title:") && l.ends_with("sample.rs")),
                "{info}"
            );
        }
        // Each wide character is placed at its column on its own, so the
        // extracted text may have spaces between them.
        // Only where a Japanese font is installed (fontconfig).
        let cjk_font = std::process::Command::new("fc-list")
            .arg(":lang=ja")
            .output()
            .is_ok_and(|o| !o.stdout.is_empty());
        if cjk_font {
            let packed: String = text.chars().filter(|c| !c.is_whitespace()).collect();
            assert!(
                packed.contains("日本語"),
                "CJK from a fallback font: {text}"
            );
        }
        println!(
            "print_pdf: export {} pages, text checked: ok",
            outcome.pages
        );
    } else {
        println!(
            "print_pdf: export {} pages (no pdftotext): ok",
            outcome.pages
        );
    }

    // The fonts that ship with Text³ print in that font, not the
    // system's monospaced one, and take the same pages as on macOS
    // (#636). poppler's pdffonts names the embedded fonts, where
    // installed.
    for (name, shipped, want) in shipped_fonts() {
        let job = Job {
            source: Box::new(Source::new(snap.clone())),
            font: shipped,
            options: all,
            has_selection: false,
            markdown: false,
            labels: Labels {
                job: "sample.rs".into(),
                ..Labels::default()
            },
            prelaid: None,
            window: None,
        };
        let path = dir.path().join(format!("{name}.pdf"));
        let to = Destination::File {
            path: path.clone(),
            letter: false,
            scale: 1.0,
            sheet: false,
        };
        let (tx, rx) = channel();
        let done = Box::new(move |o| {
            let _ = tx.send(o);
        });
        text3_platform::print::print(job, to, done).expect("printing starts");
        let outcome = rx
            .recv_timeout(Duration::from_secs(120))
            .expect("the job ended");
        assert!(outcome.printed(), "{name}: {outcome:?}");
        match std::process::Command::new("pdffonts").arg(&path).output() {
            Ok(out) => {
                let fonts = String::from_utf8_lossy(&out.stdout);
                assert!(fonts.contains(name), "{name} is embedded: {fonts}");
            }
            // CI (TEXT3_REQUIRE_GTK=1) has poppler-utils: the font check
            // must run there.
            Err(e) => assert!(!required, "pdffonts (poppler-utils) is required: {e}"),
        }
        if let Some(p) = pages_in(&std::fs::read(&path).expect("a PDF")) {
            assert_eq!(outcome.pages, p, "{name}: pages in the PDF");
        }
        assert_eq!(outcome.pages, want, "{name}: pages as on macOS");
        println!("print_pdf: {name}: {want} pages: ok");
    }

    // A long export: making() is true while its pages are made, and
    // cancel() stops it (Esc in the app).
    let mut long = String::new();
    for i in 0..60_000 {
        long.push_str(&format!("line {i}: {}\n", "word ".repeat(i % 30)));
    }
    let job = Job {
        source: Box::new(Source::new(Snapshot {
            rope: ropey::Rope::from_str(&long),
            ..snap.clone()
        })),
        font: font.clone(),
        options: all,
        has_selection: false,
        markdown: false,
        labels: Labels {
            job: "long.txt".into(),
            ..Labels::default()
        },
        prelaid: None,
        window: None,
    };
    let (tx, rx) = channel();
    let to = Destination::Export {
        path: dir.path().join("long.pdf"),
        selection_only: false,
    };
    text3_platform::print::print(
        job,
        to,
        Box::new(move |o| {
            let _ = tx.send(o);
        }),
    )
    .expect("the export starts");
    let start = std::time::Instant::now();
    while !text3_platform::print::making() {
        assert!(
            start.elapsed() < Duration::from_secs(60),
            "never making pages"
        );
        std::thread::sleep(Duration::from_millis(5));
    }
    text3_platform::print::cancel();
    let outcome = rx
        .recv_timeout(Duration::from_secs(120))
        .expect("the cancelled export ended");
    assert_eq!(
        outcome.end,
        text3_platform::print::End::Cancelled,
        "{outcome:?}"
    );
    assert!(!text3_platform::print::making(), "flag cleared");
    assert!(!text3_platform::print::busy(), "guard released");
    println!("print_pdf: making() during an export, cancel(): ok");
}

/// TEXT3_DIALOG_SHOT=print|export: opens the print dialog or the Export
/// as PDF dialog for a Markdown document with English labels and leaves
/// it open for 60 s, for pictures of the Markdown choice (#532; G1).
#[cfg(all(unix, not(target_os = "macos")))]
fn dialog_for_pictures(which: &str) {
    use text3_app::print::{Ink, Snapshot, Source};
    use text3_platform::print::{Destination, Job, Labels, PrintFont, PrintOptions, SaveDialog};
    let words = |a: &[&str]| a.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    let options: [String; 3] = words(&["Line numbers", "Syntax colors", "Header and footer"])
        .try_into()
        .expect("three");
    let markdown: [String; 4] = words(&["Markdown:", "Markdown", "Source", "Preview"])
        .try_into()
        .expect("four");
    let preview = PrintOptions {
        preview: true,
        ..PrintOptions::default()
    };
    if which == "export" {
        let d = SaveDialog {
            title: "Export as PDF".into(),
            button: "Export".into(),
            cancel: "Cancel".into(),
            file_name: "notes.pdf".into(),
            labels: options,
            options: preview,
            markdown: Some(markdown),
            ..SaveDialog::default()
        };
        text3_platform::print::save_dialog_then(&d, Box::new(|_| {}));
    } else {
        let snap = Snapshot {
            rope: ropey::Rope::from_str("# Notes\n"),
            name: "notes.md".into(),
            date: "2026-12-06".into(),
            page_label: "Page 1".into(),
            tab: 4,
            selections: Vec::new(),
            colors: Vec::new(),
            ink: Ink {
                text: [0x1f, 0x1f, 0x1c],
                number: [0x5a, 0x5a, 0x55],
            },
        };
        let job = Job {
            source: Box::new(Source::new(snap)),
            font: PrintFont {
                size: 10.0,
                ..PrintFont::default()
            },
            options: preview,
            has_selection: false,
            markdown: true,
            labels: Labels {
                job: "notes.md".into(),
                options,
                summary: "Text³".into(),
                markdown,
                ..Labels::default()
            },
            prelaid: None,
            window: None,
        };
        let to = Destination::Dialog;
        text3_platform::print::print(job, to, Box::new(|_| {})).expect("the dialog opens");
    }
    std::thread::sleep(std::time::Duration::from_secs(60));
}

#[cfg(not(any(unix, windows)))]
fn main() {
    assert!(!text3_platform::print::available());
    println!("print_pdf: this platform cannot print yet; skipped");
}
