//! Frames of a Markdown tab with source and preview side by side,
//! headless (#387): the whole window's `ui` and the tessellation of its
//! shapes, without a window or a GPU, on the same generated Markdown as
//! `scripts/measure-startup.py`'s `1mb.md`.
//!
//! `cargo test -p text3-app --release --bin text3 preview_frame_times --
//! --ignored --nocapture` prints per-frame times at 64 KiB, 128 KiB, 256 KiB, 1 MiB
//! and 2 MiB (docs/BENCHMARKS.md). `TEXT3_PREVIEW_HEADINGS=few` uses a
//! document with a heading every 100 sections instead of every section.

use std::time::Instant;

use eframe::egui::{self, Event};
use text3_app::settings::Settings;
use text3_app::workspace::Workspace;
use text3_i18n::Localizer;

use super::{MdMode, Shell};

/// Generated Markdown of `size` bytes, as `scripts/measure-startup.py`
/// writes `1mb.md`; with `few_headings` only every 100th section has a
/// heading (the others a paragraph instead).
pub(super) fn markdown(size: usize, few_headings: bool) -> String {
    let mut text = String::from("# Benchmark document\n\n");
    let mut n = 0;
    while text.len() < size {
        let head = if few_headings && n % 100 != 0 {
            format!("Part {n}.")
        } else {
            format!("## Section {n}")
        };
        text.push_str(&format!(
            "{head}\n\nSome *emphasis*, **strong** text, `code` and a \
             [link](https://example.org/{n}).\n\n- item one\n- item two\n  \
             - nested {n}\n\n```rust\nfn f{n}() -> u32 {{ {n} }}\n```\n\n\
             | a | b |\n|---|---|\n| {n} | x |\n\n> quoted {n}\n\n"
        ));
        n += 1;
    }
    text.truncate(size);
    text
}

/// Generated Rust of `size` bytes.
fn rust(size: usize) -> String {
    let mut text = String::from("//! Benchmark source.\nuse std::collections::HashMap;\n\n");
    let mut n = 0;
    while text.len() < size {
        text.push_str(&format!(
            "/// Item {n}.\n#[derive(Debug, Clone)]\npub struct Item{n} {{\n    name: String,\n    \
             count: u32,\n}}\n\nimpl Item{n} {{\n    pub fn new(name: &str) -> Self {{\n        \
             let mut m: HashMap<&str, u32> = HashMap::new();\n        m.insert(\"k{n}\", {n});\n        \
             Self {{ name: format!(\"{{name}}-{n}\"), count: m.len() as u32 }}\n    }}\n}}\n\n"
        ));
        n += 1;
    }
    text.truncate(size);
    text
}

struct Harness {
    shell: Shell,
    ctx: egui::Context,
    frame: eframe::Frame,
    time: f64,
    /// Window width in points.
    width: f32,
    /// The 0-based line of the document's last heading.
    last_heading: usize,
    _dir: tempfile::TempDir,
}

/// One frame's times in ms.
#[derive(Debug, Clone, Copy)]
struct Times {
    ui: f64,
    tessellate: f64,
    /// The UI thread's CPU time for `ui` and tessellation, without frame
    /// pacing's sleep (#766); 0 where there is no thread clock.
    cpu: f64,
    /// egui asked for another frame right away.
    again: bool,
}

impl Harness {
    /// A 1200 × 800 pt window at 2 px per point with `bytes` of generated
    /// Markdown in Split (picked, so sizes above the default limit show
    /// the preview too), caret at the start. `TEXT3_FRAME_ACCESSKIT=1`
    /// also builds the accessibility tree each frame, as when a screen
    /// reader is active.
    fn new(bytes: usize) -> Self {
        Self::with_settings(bytes, Settings::default())
    }

    /// The same with `settings`.
    fn with_settings(bytes: usize, settings: Settings) -> Self {
        Self::with_settings_ext(bytes, settings, "md")
    }

    /// The same, the file named `bench.<ext>`.
    fn with_settings_ext(bytes: usize, settings: Settings, ext: &str) -> Self {
        let few = std::env::var("TEXT3_PREVIEW_HEADINGS").as_deref() == Ok("few");
        let text = if ext == "rs" {
            rust(bytes)
        } else {
            markdown(bytes, few)
        };
        Self::with_text_ext(text, settings, ext)
    }

    /// A Markdown file of `text`.
    fn with_text(text: String, settings: Settings) -> Self {
        Self::with_text_ext(text, settings, "md")
    }

    /// The file `bench.<ext>` of `text`.
    fn with_text_ext(text: String, settings: Settings, ext: &str) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(format!("bench.{ext}"));
        let last_heading = text
            .lines()
            .enumerate()
            .filter(|(_, l)| l.starts_with('#'))
            .last()
            .unwrap()
            .0;
        std::fs::write(&path, text).unwrap();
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
        if std::env::var_os("TEXT3_FRAME_ACCESSKIT").is_some() {
            ctx.enable_accesskit();
        }
        let mut h = Self {
            shell,
            ctx,
            frame: eframe::Frame::_new_kittest(),
            time: 0.0,
            width: 1200.0,
            last_heading,
            _dir: dir,
        };
        h.frame(Vec::new());
        h.shell.open(&path);
        let id = h.shell.ws.active().id;
        h.shell.md_modes.insert(id, MdMode::Split);
        h.shell.focus_active();
        h
    }

    /// Frames until egui stops asking for the next one right away: their
    /// number and total time.
    fn settle(&mut self) -> (usize, f64) {
        let mut total = 0.0;
        for n in 1..=5000 {
            let t = self.frame(Vec::new());
            total += t.ui + t.tessellate;
            if !t.again {
                return (n, total);
            }
        }
        (5000, total)
    }

    /// The preview shows the current text.
    fn preview_current(&self) -> bool {
        let tab = self.shell.ws.active();
        let rev = tab.editor.document().revision();
        self.shell
            .md_cache
            .get(&tab.id)
            .is_some_and(|(r, ..)| *r == rev)
    }

    /// How far the preview is scrolled down.
    fn offset(&self) -> f32 {
        let id = self.shell.ws.active().id;
        let key = super::preview_focus_id(id, 0).with("offset");
        self.ctx
            .data(|d| d.get_temp::<f32>(key))
            .unwrap_or_default()
    }

    fn frame(&mut self, events: Vec<Event>) -> Times {
        self.time += 1.0 / 60.0;
        let mut input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(self.width, 800.0),
            )),
            time: Some(self.time),
            events,
            ..Default::default()
        };
        input
            .viewports
            .entry(egui::ViewportId::ROOT)
            .or_default()
            .native_pixels_per_point = Some(2.0);
        let shell = &mut self.shell;
        let frame = &mut self.frame;
        let clock = text3_platform::ThreadCpuClock::for_this_thread();
        let c0 = clock.and_then(|c| c.now());
        let t0 = Instant::now();
        let mut out = self.ctx.run_ui(input, |ui| {
            eframe::App::ui(shell, ui, frame);
        });
        let t1 = Instant::now();
        let shapes = std::mem::take(&mut out.shapes);
        let prims = self.ctx.tessellate(shapes, out.pixels_per_point);
        out.textures_delta.clear();
        let t2 = Instant::now();
        let c1 = clock.and_then(|c| c.now());
        std::hint::black_box(prims);
        Times {
            ui: (t1 - t0).as_secs_f64() * 1e3,
            tessellate: (t2 - t1).as_secs_f64() * 1e3,
            cpu: match (clock, c0, c1) {
                (Some(c), Some(a), Some(b)) => c.ms_between(a, b),
                _ => 0.0,
            },
            again: out
                .viewport_output
                .values()
                .any(|v| v.repaint_delay.is_zero()),
        }
    }

    /// The pointer over the preview (the right half of the window).
    fn pointer(&mut self, i: usize) -> Times {
        let p = egui::pos2(900.0, 400.0 + (i % 2) as f32);
        self.frame(vec![Event::PointerMoved(p)])
    }

    /// The pointer over the source (the left half of the window): an
    /// event, so frame pacing does not hold the frame.
    fn pointer_over_source(&mut self, i: usize) -> Times {
        self.frame(vec![Event::PointerMoved(egui::pos2(
            300.0,
            400.0 + (i % 2) as f32,
        ))])
    }

    /// The caret to 0-based `line`, as an outline jump puts it, and the
    /// frame that scrolls the preview there.
    fn jump(&mut self, line: usize) -> Times {
        self.shell.editor_mut().go_to(line, 0);
        self.pointer_over_source(line)
    }

    /// A wheel step down over the preview.
    fn wheel(&mut self) -> Times {
        self.wheel_by(120.0)
    }

    fn wheel_by(&mut self, points: f32) -> Times {
        self.frame(vec![
            Event::PointerMoved(egui::pos2(900.0, 400.0)),
            Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: egui::vec2(0.0, -points),
                phase: egui::TouchPhase::Move,
                modifiers: egui::Modifiers::NONE,
                source: egui::MouseWheelSource::Wheel,
            },
        ])
    }
}

fn percentile(sorted: &[f64], p: f64) -> f64 {
    sorted[((sorted.len() - 1) as f64 * p).round() as usize]
}

fn report(name: &str, mut v: Vec<f64>) {
    v.sort_by(f64::total_cmp);
    println!(
        "{name}: p50 {:.2}  p95 {:.2}  max {:.2} ms",
        percentile(&v, 0.5),
        percentile(&v, 0.95),
        v[v.len() - 1]
    );
}

/// Per-frame times (ui + tessellation) of a Markdown tab in Split at
/// 64 KiB, 256 KiB, 1 MiB and 2 MiB: opening until the preview is shown,
/// a jump to the last heading right after it, pointer moves over the
/// preview, wheel scrolls in it, resizing a third of the way down and at
/// the end, jumps after a width change and typing in the source (run
/// with `--release --ignored --nocapture`).
#[test]
#[ignore = "measurement; run with --release --ignored --nocapture"]
fn preview_frame_times() {
    const N: usize = 60;
    let sizes = [
        ("64 KiB", 64 << 10),
        ("128 KiB", 128 << 10),
        ("256 KiB", 256 << 10),
        ("1 MiB", 1 << 20),
        ("2 MiB", (2 << 20) - 4096),
    ];
    // `TEXT3_PREVIEW_BENCH=64` runs only the sizes whose name starts so.
    let only = std::env::var("TEXT3_PREVIEW_BENCH").unwrap_or_default();
    for (name, bytes) in sizes {
        if !name.starts_with(only.as_str()) {
            continue;
        }
        let mut h = Harness::new(bytes);
        let sum = |t: Times| t.ui + t.tessellate;
        // The opening frame (the preview waits), then frames until the
        // preview is shown: the slowest of them, and the wall time from
        // the opening frame's start until it is shown.
        let t0 = Instant::now();
        let opening = sum(h.frame(Vec::new()));
        let mut first = 0.0_f64;
        let mut waited = 0;
        while !h.preview_current() {
            assert!(t0.elapsed().as_secs() < 10, "the preview never came");
            if waited > 0 {
                std::thread::sleep(std::time::Duration::from_micros(500));
            }
            first = first.max(sum(h.pointer_over_source(waited)));
            waited += 1;
        }
        // The frame that draws it.
        first = first.max(sum(h.pointer_over_source(waited)));
        let shown = t0.elapsed().as_secs_f64() * 1e3;
        // Right away, as an outline jump does: the caret to the last
        // heading, before the blocks above it are measured.
        let jump = sum(h.jump(h.last_heading));
        let (frames, total) = h.settle();
        // Back to the top, where the frames below are measured.
        h.shell.editor_mut().go_to(0, 0);
        h.settle();
        println!(
            "{name}: opening frame {opening:.1} ms, slowest frame until the preview \
             is shown {first:.1} ms ({waited} frames, shown after {shown:.1} ms), \
             jump to the last heading {jump:.1} ms, then {frames} frames ({total:.0} ms) until idle"
        );
        report(
            &format!("{name} pointer move"),
            (0..N).map(|i| sum(h.pointer(i))).collect(),
        );
        report(
            &format!("{name} wheel scroll"),
            (0..N).map(|_| sum(h.wheel())).collect(),
        );
        println!("{name}: preview scrolled to {:.0} pt", h.offset());
        // Resizing the window a point at a time, a third of the way down.
        for _ in 0..10 {
            h.wheel_by(bytes as f32 / 120.0);
        }
        h.settle();
        let deep = h.offset();
        report(
            &format!("{name} resize at {deep:.0} pt"),
            (0..N)
                .map(|i| {
                    h.width = 1200.0 - (i % 20) as f32;
                    // An event, so frame pacing does not hold the frame
                    // (its sleep would be counted as the frame's time).
                    sum(h.frame(vec![Event::PointerMoved(egui::pos2(300.0, 400.0))]))
                })
                .collect(),
        );
        // The same at the end of the document (a window resized with the
        // view at the end): 20 frames.
        h.width = 1200.0;
        h.wheel_by(f32::MAX / 4.0);
        h.settle();
        report(
            &format!("{name} resize at the end"),
            (0..20)
                .map(|i| {
                    h.width = 1200.0 - (i % 20) as f32;
                    sum(h.frame(vec![Event::PointerMoved(egui::pos2(300.0, 400.0))]))
                })
                .collect(),
        );
        // A new width, then a jump: the blocks above the target have only
        // estimates of their height at the new width.
        report(
            &format!("{name} jump after a width change"),
            (0..10)
                .map(|i| {
                    h.width = 1100.0 + i as f32;
                    h.frame(vec![Event::PointerMoved(egui::pos2(300.0, 400.0))]);
                    let to = if i % 2 == 0 {
                        h.last_heading
                    } else {
                        h.last_heading / 2
                    };
                    sum(h.jump(to))
                })
                .collect(),
        );
        h.width = 1200.0;
        h.settle();
        h.shell.editor_mut().go_to(0, 0);
        h.settle();
        report(
            &format!("{name} typing"),
            (0..N)
                .map(|i| {
                    let c = char::from(b'a' + (i % 26) as u8);
                    sum(h.frame(vec![Event::Text(c.to_string())]))
                })
                .collect(),
        );
        // A character typed, then frames until the preview shows it: the
        // wall time from the keystroke frame's start to the end of the
        // frame that shows the new text (#435), and that frame's cost.
        // The frames in between carry a pointer move over the source, so
        // frame pacing does not hold them (it would add up to 8.3 ms).
        // First the preview catches up with the typing above, so the first
        // keystroke does not wait for the worker's last parse.
        while !h.preview_current() {
            std::thread::sleep(std::time::Duration::from_millis(1));
            h.pointer_over_source(0);
        }
        h.settle();
        let mut until = Vec::new();
        let mut shown = Vec::new();
        for i in 0..10 {
            let c = char::from(b'a' + (i % 26) as u8);
            let t0 = Instant::now();
            let mut last = sum(h.frame(vec![Event::Text(c.to_string())]));
            while !h.preview_current() {
                assert!(t0.elapsed().as_secs() < 10, "the preview never updated");
                std::thread::sleep(std::time::Duration::from_micros(500));
                last = sum(h.frame(vec![Event::PointerMoved(egui::pos2(
                    300.0,
                    400.0 + (i % 2) as f32,
                ))]));
            }
            until.push(t0.elapsed().as_secs_f64() * 1e3);
            shown.push(last);
            h.settle();
        }
        report(
            &format!("{name} keystroke until the preview shows it"),
            until,
        );
        report(&format!("{name} frame that shows it"), shown);
    }
}

/// Generated Markdown of `size` bytes whose sections hold code blocks in
/// JavaScript, TypeScript, Python, Bash and C# in turn (#573).
fn markdown_with_languages(size: usize) -> String {
    let langs = [
        (
            "javascript",
            "function f{n}(a) {{ return a.map(x => x * {n}); }}",
        ),
        (
            "typescript",
            "export function f{n}(a: number[]): number {{ return a.length + {n}; }}",
        ),
        ("python", "def f{n}(a):\n    return [x * {n} for x in a]"),
        ("bash", "for f in *.txt; do echo \"$f {n}\"; done"),
        (
            "csharp",
            "public static int F{n}(int[] a) {{ return a.Length + {n}; }}",
        ),
    ];
    let mut text = String::from("# Languages\n\n");
    let mut n = 0;
    while text.len() < size {
        let (lang, code) = langs[n % langs.len()];
        let code = code
            .replace("{n}", &n.to_string())
            .replace("{{", "{")
            .replace("}}", "}");
        text.push_str(&format!(
            "## Section {n}\n\nSome *text* and `code`.\n\n```{lang}\n{code}\n```\n\n"
        ));
        n += 1;
    }
    text.truncate(size);
    text
}

/// Opening a 100 KiB Markdown file with code blocks in five languages, in
/// a fresh process (no grammar compiled yet): the slowest frame until the
/// preview is shown, the wall time until it is shown and until every
/// language's grammar is compiled (#573). One run per process: run with
/// `--release --ignored --nocapture --exact shell::preview_bench::preview_languages`.
#[test]
#[ignore = "measurement; run with --release --ignored --nocapture"]
fn preview_languages() {
    let mut h = Harness::with_text(markdown_with_languages(100 << 10), Settings::default());
    let sum = |t: Times| t.ui + t.tessellate;
    let t0 = Instant::now();
    let opening = sum(h.frame(Vec::new()));
    let mut slowest = 0.0_f64;
    let mut i = 0;
    while !h.preview_current() {
        assert!(t0.elapsed().as_secs() < 10, "the preview never came");
        if i > 0 {
            std::thread::sleep(std::time::Duration::from_micros(500));
        }
        slowest = slowest.max(sum(h.pointer_over_source(i)));
        i += 1;
    }
    slowest = slowest.max(sum(h.pointer_over_source(i)));
    let shown = t0.elapsed().as_secs_f64() * 1e3;
    // COLOURED-BEGIN (not on builds before #573)
    use text3_language::Lang;
    let langs = [
        Lang::JavaScript,
        Lang::TypeScript,
        Lang::Python,
        Lang::Bash,
        Lang::CSharp,
    ];
    let mut after = 0.0_f64;
    while !langs.iter().all(|&l| text3_language::compiled(l)) {
        assert!(t0.elapsed().as_secs() < 10, "never compiled");
        std::thread::sleep(std::time::Duration::from_micros(500));
        i += 1;
        after = after.max(sum(h.pointer_over_source(i)));
    }
    let coloured = t0.elapsed().as_secs_f64() * 1e3;
    println!(
        "100 KiB, 5 languages: all grammars compiled after {coloured:.1} ms (slowest frame meanwhile {after:.1} ms)"
    );
    // COLOURED-END
    println!(
        "100 KiB, 5 languages: opening frame {opening:.1} ms, slowest frame until the preview \
         is shown {slowest:.1} ms, shown after {shown:.1} ms"
    );
}

/// Resident memory of this process in KiB (`ps`).
fn rss_kib() -> u64 {
    let out = std::process::Command::new("/bin/ps")
        .args(["-o", "rss=", "-p", &std::process::id().to_string()])
        .output()
        .unwrap();
    String::from_utf8_lossy(&out.stdout).trim().parse().unwrap()
}

/// Bytes in use in this process's malloc zones in KiB (macOS `heap`):
/// unlike RSS and the physical footprint, the same whether or not the
/// system compressed or swapped pages out under memory pressure, and
/// without freed pages malloc has not returned yet (#570). `None`
/// elsewhere.
fn heap_kib() -> Option<u64> {
    let out = std::process::Command::new("/usr/bin/heap")
        .arg(std::process::id().to_string())
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&out.stdout);
    // "All zones: 3332725 nodes (352012704 bytes)"
    let line = text
        .lines()
        .rfind(|l| l.starts_with("All zones:") && l.ends_with("bytes)"))?;
    let bytes = line.rsplit('(').next()?.split_whitespace().next()?;
    Some(bytes.parse::<u64>().ok()? / 1024)
}

/// Idle frames until the active tab's highlighting is in, then 2.5 s more
/// for the worker's check against a fresh analysis after edits (about
/// 1 s at 2 MiB of Markdown).
fn idle(h: &mut Harness) {
    let id = h.shell.ws.active().id;
    for _ in 0..600 {
        h.settle();
        let ctx = h.ctx.clone();
        if !h.shell.request_syntax(&ctx, id) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    for _ in 0..50 {
        h.settle();
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
}

/// Resident memory with a 2 MiB Markdown tab as source only and the
/// outline panel open (`TEXT3_OUTLINE_BENCH=0` without the panel), after
/// opening and after typing (#435). One case per process: run with
/// `--release --ignored --nocapture --exact shell::preview_bench::outline_memory`.
#[test]
#[ignore = "measurement; run with --release --ignored --nocapture"]
fn outline_memory() {
    let outline = std::env::var("TEXT3_OUTLINE_BENCH").as_deref() != Ok("0");
    let mut h = Harness::new((2 << 20) - 4096);
    let id = h.shell.ws.active().id;
    h.shell.md_modes.insert(id, MdMode::Source);
    h.shell.outline_open = outline;
    idle(&mut h);
    let opened = rss_kib();
    let opened_heap = heap_kib().unwrap_or_default();
    for i in 0..20 {
        let c = char::from(b'a' + (i % 26) as u8);
        h.frame(vec![Event::Text(c.to_string())]);
        std::thread::sleep(std::time::Duration::from_millis(150));
        h.frame(vec![Event::PointerMoved(egui::pos2(300.0, 400.0))]);
    }
    idle(&mut h);
    let typed = rss_kib();
    let typed_heap = heap_kib().unwrap_or_default();
    // Once the worker has settled the last edit too (up to 10 s after it
    // for large files, #577).
    for _ in 0..24 {
        h.settle();
        std::thread::sleep(std::time::Duration::from_millis(500));
    }
    let settled = rss_kib();
    println!(
        "outline {}: RSS after opening {:.1} MiB, after typing 20 characters {:.1} MiB (heap {:.1} → {:.1} MiB), 12 s later {:.1} MiB",
        if outline { "open" } else { "closed" },
        opened as f64 / 1024.0,
        typed as f64 / 1024.0,
        opened_heap as f64 / 1024.0,
        typed_heap as f64 / 1024.0,
        settled as f64 / 1024.0
    );
}

/// Resident memory with a Markdown tab of `TEXT3_SPLIT_BENCH` KiB
/// (default 2044) in Split, or as source only with
/// `TEXT3_SPLIT_MODE=source`, once idle with every block measured: what
/// raising the split-view default (#436) costs. One case per process: run
/// with `--release --ignored --nocapture --exact shell::preview_bench::split_memory`.
#[test]
#[ignore = "measurement; run with --release --ignored --nocapture"]
fn split_memory() {
    let kib: usize = std::env::var("TEXT3_SPLIT_BENCH")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(2044);
    let source = std::env::var("TEXT3_SPLIT_MODE").as_deref() == Ok("source");
    let mut h = Harness::new(kib << 10);
    if source {
        let id = h.shell.ws.active().id;
        h.shell.md_modes.insert(id, MdMode::Source);
    }
    for _ in 0..20 {
        h.settle();
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    h.settle();
    println!(
        "{kib} KiB {}: RSS {:.1} MiB",
        if source { "source" } else { "split" },
        rss_kib() as f64 / 1024.0
    );
}

/// A frame with only a pointer move over the source (the left half of the
/// window): an event, so frame pacing does not hold it (its sleep would
/// be counted as the frame's time).
fn over_source(h: &mut Harness, i: usize) -> Times {
    h.frame(vec![Event::PointerMoved(egui::pos2(
        300.0,
        400.0 + (i % 2) as f32,
    ))])
}

fn ctrl_end() -> Event {
    Event::Key {
        key: egui::Key::End,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::COMMAND,
    }
}

/// The frames after a far jump in a Markdown tab in Split (#519), at
/// 1 MiB and 10 MiB, wrapped and unwrapped: Cmd/Ctrl+End from the start
/// and Go to line back to the middle, ten of each: the jump's frame, the
/// slowest of the 30 frames after it and all of them. The first Cmd+End
/// of each case is the first time the view is far down. Then typing at
/// the end. Every frame carries an event (a pointer move over the
/// source), so frame pacing does not hold it. Run with `--release
/// --ignored --nocapture`; `TEXT3_JUMP_BENCH=1` (or `10`) runs one size.
#[test]
#[ignore = "measurement; run with --release --ignored --nocapture"]
fn jump_frame_times() {
    let only = std::env::var("TEXT3_JUMP_BENCH").unwrap_or_default();
    for mib in [1usize, 10] {
        if !only.is_empty() && only != mib.to_string() {
            continue;
        }
        for wrap in [true, false] {
            let settings = Settings {
                word_wrap: wrap,
                ..Settings::default()
            };
            let mut h = Harness::with_settings(mib << 20, settings);
            let id = h.shell.ws.active().id;
            h.settle();
            let sum = |t: Times| t.ui + t.tessellate;
            // The 30 frames after a jump: the slowest, and all of them.
            let after = |h: &mut Harness, worst: &mut Vec<f64>, all: &mut Vec<f64>| {
                let mut most = 0.0_f64;
                for i in 0..30 {
                    let t = sum(over_source(h, i));
                    most = most.max(t);
                    all.push(t);
                }
                worst.push(most);
                h.settle();
            };
            let (mut end, mut end_worst, mut end_all) = (Vec::new(), Vec::new(), Vec::new());
            let (mut go, mut go_worst, mut go_all) = (Vec::new(), Vec::new(), Vec::new());
            for _ in 0..10 {
                h.shell
                    .editor_mut()
                    .execute(text3_app::Command::PlaceCaret {
                        at: 0,
                        extend: false,
                    });
                h.shell.active_view(id).reveal();
                over_source(&mut h, 0);
                h.settle();
                end.push(sum(h.frame(vec![ctrl_end()])));
                after(&mut h, &mut end_worst, &mut end_all);
                let mid = h.shell.editor().document().rope().len_lines() / 2;
                h.shell.editor_mut().go_to(mid, 0);
                h.shell.active_view(id).reveal();
                go.push(sum(over_source(&mut h, 1)));
                after(&mut h, &mut go_worst, &mut go_all);
            }
            let case = format!("{mib} MiB wrap={wrap}");
            println!(
                "{case} first Cmd+End: slowest frame after {:.2} ms",
                end_worst[0]
            );
            report(&format!("{case} Cmd+End frame"), end);
            report(&format!("{case} Cmd+End slowest frame after"), end_worst);
            report(&format!("{case} Cmd+End frames after"), end_all);
            report(&format!("{case} Go to line frame"), go);
            report(&format!("{case} Go to line slowest frame after"), go_worst);
            report(&format!("{case} Go to line frames after"), go_all);
            h.frame(vec![ctrl_end()]);
            h.settle();
            report(
                &format!("{case} typing at the end"),
                (0..30)
                    .map(|i| {
                        let c = char::from(b'a' + (i % 26) as u8);
                        sum(h.frame(vec![Event::Text(c.to_string())]))
                    })
                    .collect(),
            );
        }
    }
}

/// Cmd/Ctrl+End in a freshly opened 10 MiB Markdown tab in Split, again
/// and again for 20 s, for a sampling profiler (`sample` on macOS, `perf`
/// on Linux; build with `--profile profiling`).
#[test]
#[ignore = "profiling loop"]
fn jump_profile_loop() {
    let end = Instant::now() + std::time::Duration::from_secs(20);
    while Instant::now() < end {
        let mut h = Harness::new(10 << 20);
        h.settle();
        h.frame(vec![ctrl_end()]);
        for i in 0..30 {
            over_source(&mut h, i);
        }
    }
}

/// Resident memory with one tab of `TEXT3_MEM_KIB` KiB (default 2044) as
/// source only, once idle (#570): `TEXT3_MEM_EXT=txt` opens the same text
/// as plain text (`rs`: generated Rust), `TEXT3_MEM_TABS=<n>` opens it
/// in `n` tabs, `TEXT3_MEM_OFF` turns features off (a comma list of
/// `wrap`, `counts`, `spell`, `suggest`; `minimap` turns the minimap on).
/// `TEXT3_MEM_HOLD=<s>` keeps the process alive that long afterwards for a
/// heap profiler (`heap <pid>`, `vmmap --summary <pid>`). One case per
/// process: run with `--release --ignored --nocapture --exact
/// shell::preview_bench::source_memory`.
#[test]
#[ignore = "measurement; run with --release --ignored --nocapture"]
fn source_memory() {
    let kib: usize = std::env::var("TEXT3_MEM_KIB")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(2044);
    let ext = std::env::var("TEXT3_MEM_EXT").unwrap_or_else(|_| "md".into());
    let off = std::env::var("TEXT3_MEM_OFF").unwrap_or_default();
    let has = |k: &str| off.split(',').any(|x| x == k);
    let settings = Settings {
        word_wrap: !has("wrap"),
        show_counts: !has("counts"),
        suggest_words: !has("suggest"),
        minimap: has("minimap"),
        invisibles: has("invisibles"),
        column_guide: has("guide"),
        indent_guides: !has("indent-guides"),
        color_swatches: !has("swatches"),
        ..Settings::default()
    };
    let tabs: usize = std::env::var("TEXT3_MEM_TABS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(1);
    let before = rss_kib();
    let mut h = Harness::with_settings_ext(kib << 10, settings, &ext);
    // More tabs of the same text, each highlighted before the next opens;
    // the last one opened is active.
    for t in 1..tabs {
        let id = h.shell.ws.active().id;
        h.shell.md_modes.insert(id, MdMode::Source);
        idle(&mut h);
        let first = h._dir.path().join(format!("bench.{ext}"));
        let path = h._dir.path().join(format!("bench{t}.{ext}"));
        std::fs::copy(&first, &path).unwrap();
        h.shell.open(&path);
    }
    let id = h.shell.ws.active().id;
    h.shell.md_modes.insert(id, MdMode::Source);
    if has("spell") {
        h.shell.spell.on.insert(id, false);
    }
    idle(&mut h);
    println!(
        "{kib} KiB .{ext} x{tabs} source off=[{off}]: RSS before {:.1} MiB, idle {:.1} MiB, heap {:.1} MiB",
        before as f64 / 1024.0,
        rss_kib() as f64 / 1024.0,
        heap_kib().unwrap_or_default() as f64 / 1024.0
    );
    if let Some(s) = std::env::var("TEXT3_MEM_HOLD")
        .ok()
        .and_then(|s| s.parse::<u64>().ok())
    {
        println!("pid {}", std::process::id());
        std::thread::sleep(std::time::Duration::from_secs(s));
    }
}

/// Opening a Markdown file in Split (#766): the opening frame, the frames
/// until the preview is shown, and the frames after it until the window
/// asks for no more (the preview measuring its blocks for the scroll
/// bar): their number and `ui` + tessellation time. 64 KiB, 256 KiB,
/// 1 MiB and 2 MiB, each in a fresh harness, the first one also paying
/// the process's one-off costs (run with `--release --ignored
/// --nocapture --exact shell::preview_bench::preview_open_times`).
#[test]
#[ignore = "measurement; run with --release --ignored --nocapture"]
fn preview_open_times() {
    let sizes = [
        ("64 KiB", 64 << 10),
        ("256 KiB", 256 << 10),
        ("1 MiB", 1 << 20),
        ("2 MiB", (2 << 20) - 4096),
        ("2 MiB again", (2 << 20) - 4096),
    ];
    let only = std::env::var("TEXT3_PREVIEW_BENCH").unwrap_or_default();
    for (name, bytes) in sizes {
        if !name.starts_with(only.as_str()) {
            continue;
        }
        let mut h = Harness::new(bytes);
        let t0 = Instant::now();
        let opening = h.frame(Vec::new()).cpu;
        let (mut slowest, mut frames, mut cpu) = (0.0_f64, 0, 0.0);
        while !h.preview_current() {
            assert!(t0.elapsed().as_secs() < 20, "the preview never came");
            std::thread::sleep(std::time::Duration::from_micros(500));
            let t = h.frame(Vec::new()).cpu;
            slowest = slowest.max(t);
            frames += 1;
            cpu += t;
        }
        let drawn = h.frame(Vec::new()).cpu;
        let shown = t0.elapsed().as_secs_f64() * 1e3;
        // Until the window asks for no frame right away; frames are paced
        // as in the app (no input: at most one per 8.3 ms).
        let t1 = Instant::now();
        let (mut after, mut after_cpu, mut longest) = (0, 0.0, 0.0_f64);
        loop {
            let t = h.frame(Vec::new());
            after += 1;
            after_cpu += t.cpu;
            longest = longest.max(t.cpu);
            if !t.again || after >= 5000 {
                break;
            }
        }
        let idle = t1.elapsed().as_secs_f64() * 1e3;
        println!(
            "{name}: opening frame {opening:.1} ms CPU; {frames} frames waiting ({cpu:.1} ms, slowest {slowest:.1}); \
             frame that draws it {drawn:.1} ms, shown after {shown:.0} ms; then {after} frames \
             ({after_cpu:.0} ms CPU, longest {longest:.1} ms) until idle after {idle:.0} ms"
        );
    }
}

/// #766: a frame without input measures blocks below the view for up to
/// 8 ms but looks whether input waits as it goes, and stops at the first
/// look that says so; a frame with events keeps to the 3 ms budget and
/// never looks.
///
/// Covered, deterministically: input is injected by look count, not by
/// time, so the stop happens at exactly the first look after it arrives
/// and a frame with events makes no look. Also checked, by wall clock but
/// only from below (an idle frame spends at least 6 ms, which load can
/// only lengthen): the long budget is used when nothing waits. Not
/// covered: the 750 us look interval, the 3 ms and 8 ms values
/// themselves, and the real system call (`input_since`).
#[test]
fn a_long_measuring_frame_gives_way_to_input() {
    use crate::preview::tests::{INPUT_AFTER_LOOKS, LOOKS};
    // Short paragraphs, each quick to measure even in a debug build, so
    // a frame's measuring ends close to where it is told to.
    let text: String = (0..20_000)
        .map(|i| format!("Paragraph {i} with a few words in it.\n\n"))
        .collect();
    let mut h = Harness::with_text(format!("# Title\n\n{text}"), Settings::default());
    let t0 = Instant::now();
    while !h.preview_current() {
        assert!(t0.elapsed().as_secs() < 60, "the preview never came");
        std::thread::sleep(std::time::Duration::from_millis(1));
        h.frame(Vec::new());
    }
    h.frame(Vec::new());
    let id = h.shell.ws.active().id;
    let spent = |h: &Harness| h.shell.md_layout[&(id, 0)].spent().1;
    let measured = |h: &Harness| h.shell.md_layout[&(id, 0)].measured();
    // Nothing waits (input arrives after a million looks): the frame
    // measures for the long budget.
    INPUT_AFTER_LOOKS.with(|t| t.set(Some(1_000_000)));
    h.frame(Vec::new());
    assert!(!measured(&h), "measured all already: use a larger document");
    assert!(
        spent(&h) >= std::time::Duration::from_millis(6),
        "{:?}",
        spent(&h)
    );
    // Input arrives after the second look (the first decides the frame is
    // quiet): the third look stops it.
    LOOKS.with(|l| l.set(0));
    INPUT_AFTER_LOOKS.with(|t| t.set(Some(2)));
    h.frame(Vec::new());
    let looks = LOOKS.with(std::cell::Cell::get);
    assert!(!measured(&h));
    // Stops at the first look after input. Fewer looks only when a
    // scheduler stall used up the whole 8 ms budget before it.
    assert!(
        looks == 3 || (looks < 3 && spent(&h) >= std::time::Duration::from_millis(8)),
        "looks {looks}, spent {:?}",
        spent(&h)
    );
    // A frame with events uses the short budget and never looks.
    LOOKS.with(|l| l.set(0));
    h.frame(vec![Event::PointerMoved(egui::pos2(300.0, 400.0))]);
    let looks = LOOKS.with(std::cell::Cell::get);
    INPUT_AFTER_LOOKS.with(|t| t.set(None));
    assert!(!measured(&h));
    assert_eq!(looks, 0);
}
