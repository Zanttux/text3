//! The frame after a Page Down, headless (#311): the whole window's `ui`
//! (both passes when egui runs one again) and the tessellation of its
//! shapes, without a window or a GPU, on the same generated log lines as
//! `scripts/bench/workloads.py`'s `pagedown-10mb`.
//!
//! `cargo test -p text3-app --release --bin text3 pagedown_frame_times --
//! --ignored --nocapture` prints per-frame times (docs/BENCHMARKS.md);
//! the regression test below runs in every `cargo test`.

use std::time::Instant;

use eframe::egui::{self, Event, Key, Modifiers};
use text3_app::settings::Settings;
use text3_app::workspace::Workspace;
use text3_i18n::Localizer;

use super::Shell;

/// Line `n` of the generated files, as in `scripts/bench/workloads.py`.
fn line(n: usize) -> String {
    let level = if n.is_multiple_of(53) {
        "ERROR"
    } else if n.is_multiple_of(7) {
        "WARN "
    } else {
        "INFO "
    };
    let msg = if n.is_multiple_of(41) {
        format!("upstream timeout after {} ms", n % 5000)
    } else {
        format!(
            "request id={:06} took {} ms ok",
            n * 7919 % 100_003,
            n % 977
        )
    };
    let s = n % 86400;
    format!(
        "{n:09} 2026-01-01T{:02}:{:02}:{:02} {level} worker-{:02} {msg}\n",
        s / 3600,
        s / 60 % 60,
        s % 60,
        n % 16
    )
}

/// Whole generated lines, at most `size` bytes.
fn text(size: usize) -> String {
    let mut out = String::with_capacity(size);
    for n in 0.. {
        let l = line(n);
        if out.len() + l.len() > size {
            break;
        }
        out.push_str(&l);
    }
    out
}

struct Harness {
    shell: Shell,
    ctx: egui::Context,
    frame: eframe::Frame,
    time: f64,
    _dir: tempfile::TempDir,
}

/// One frame's times in ms.
#[derive(Debug, Clone, Copy)]
struct Times {
    ui: f64,
    tessellate: f64,
    passes: usize,
    /// From the start of `ui` to the start of egui's second pass (the
    /// first pass and egui's switch between passes), when it ran one.
    first_pass: f64,
}

impl Harness {
    /// A 1000 × 700 pt window at 2 px per point (Retina) with `bytes` of
    /// generated log lines open in an editor tab (a .txt file, so spelling
    /// is checked), caret at the start. `TEXT3_FRAME_ACCESSKIT=1` also
    /// builds the accessibility tree each frame, as when a screen reader
    /// (or the editor comparison's window lookup) is active.
    fn new(bytes: usize) -> Self {
        Self::with_file("pagedown.txt", &text(bytes), Settings::default())
    }

    /// The same with `contents` in a file called `name`.
    fn with_file(name: &str, contents: &str, settings: Settings) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(name);
        std::fs::write(&path, contents).unwrap();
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
            _dir: dir,
        };
        h.frame(Vec::new());
        h.shell.open(&path);
        assert!(h.shell.active_log().is_none(), "opened in the log viewer");
        h.shell
            .editor_mut()
            .execute(text3_app::Command::PlaceCaret {
                at: 0,
                extend: false,
            });
        h.shell.focus_active();
        h.settle();
        h
    }

    fn settle(&mut self) {
        for _ in 0..5 {
            self.frame(Vec::new());
        }
    }

    fn frame(&mut self, events: Vec<Event>) -> Times {
        self.time += 1.0 / 60.0;
        let mut input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1000.0, 700.0),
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
        let mut passes = 0;
        let mut second = None;
        let t0 = Instant::now();
        let mut out = self.ctx.run_ui(input, |ui| {
            passes += 1;
            if passes == 2 {
                second = Some(Instant::now());
            }
            eframe::App::ui(shell, ui, frame);
        });
        let t1 = Instant::now();
        let shapes = std::mem::take(&mut out.shapes);
        let prims = self.ctx.tessellate(shapes, out.pixels_per_point);
        // Texture updates (the font atlas) are a renderer's job.
        out.textures_delta.clear();
        let t2 = Instant::now();
        std::hint::black_box(prims);
        Times {
            ui: (t1 - t0).as_secs_f64() * 1e3,
            tessellate: (t2 - t1).as_secs_f64() * 1e3,
            passes,
            first_pass: (second.unwrap_or(t1) - t0).as_secs_f64() * 1e3,
        }
    }

    fn key(&mut self, key: Key) -> Times {
        self.frame(vec![Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }])
    }

    fn pointer_move(&mut self, i: usize) -> Times {
        let p = egui::pos2(500.0, 300.0 + (i % 2) as f32);
        self.frame(vec![Event::PointerMoved(p)])
    }

    fn caret_line(&self) -> usize {
        let ed = self.shell.editor();
        ed.document()
            .rope()
            .char_to_line(ed.selections().primary().head)
    }
}

/// Knows every word, so nothing is underlined.
struct AllWords;
impl text3_app::spell::Engine for AllWords {
    fn check(&mut self, _w: &str) -> bool {
        true
    }
    fn suggest(&mut self, _w: &str) -> Vec<String> {
        Vec::new()
    }
}

/// A Page Down checks the spelling of the lines that came into view only,
/// and a frame that moves nothing (egui's frame after the key, a pointer
/// move) reads no lines at all: before #311 every frame read and checked
/// every visible line again (a third of a Page Down frame's time and
/// most of an idle frame's).
#[test]
fn frames_after_page_down_read_only_new_lines() {
    let mut h = Harness::new(1 << 20);
    h.shell.set_spell_engine("en_US", Box::new(AllWords));
    h.settle();
    let first = h.shell.spell_lines_read();
    assert!(first > 30, "lines in view checked: {first}");
    let line0 = h.caret_line();
    let t = h.key(Key::PageDown);
    assert_eq!(t.passes, 2, "the new page is drawn in the same frame");
    let page = h.caret_line() - line0;
    assert!(page > 20, "Page Down moved {page} lines");
    // The lines that came into view are checked by the frame egui runs
    // after the key's (spell_view reads the lines drawn the pass before).
    h.frame(Vec::new());
    let read = h.shell.spell_lines_read() - first;
    assert!(
        read <= page + 1,
        "{read} lines read for a page of {page} lines"
    );
    let before = h.shell.spell_lines_read();
    h.pointer_move(0);
    h.pointer_move(1);
    assert_eq!(h.shell.spell_lines_read(), before, "nothing new in view");
}

fn percentile(sorted: &[f64], p: f64) -> f64 {
    sorted[((sorted.len() - 1) as f64 * p).round() as usize]
}

fn report(name: &str, mut v: Vec<f64>) {
    v.sort_by(f64::total_cmp);
    println!(
        "{name}: min {:.3}  p25 {:.3}  p50 {:.3}  p95 {:.3}  max {:.3} ms",
        v[0],
        percentile(&v, 0.25),
        percentile(&v, 0.5),
        percentile(&v, 0.95),
        v[v.len() - 1]
    );
}

/// Per-frame times in the 10 MB file: 200 Page Downs, 200 pointer moves
/// and 200 typed characters (run with `--release --ignored --nocapture`).
#[test]
#[ignore = "measurement; run with --release --ignored --nocapture"]
fn pagedown_frame_times() {
    let mut h = Harness::new(10 << 20);
    let line0 = h.caret_line();
    let (mut ui, mut tess, mut total) = (Vec::new(), Vec::new(), Vec::new());
    let mut first = Vec::new();
    for _ in 0..200 {
        let t = h.key(Key::PageDown);
        assert_eq!(t.passes, 2);
        ui.push(t.ui);
        first.push(t.first_pass);
        tess.push(t.tessellate);
        total.push(t.ui + t.tessellate);
    }
    println!("Page Down moved {} lines", h.caret_line() - line0);
    report("Page Down ui", ui);
    report("Page Down ui, first pass incl. pass switch", first);
    report("Page Down tessellate", tess);
    report("Page Down ui + tessellate", total);
    report(
        "pointer move ui",
        (0..200).map(|i| h.pointer_move(i).ui).collect(),
    );
    report(
        "typing ui",
        (0..200)
            .map(|i| {
                let c = char::from(b'a' + (i % 26) as u8);
                h.frame(vec![Event::Text(c.to_string())]).ui
            })
            .collect(),
    );
}

/// One very long line, unwrapped: every frame draws only the columns in
/// view (`LONG_LINE` clipping), so a frame must not cost time in the
/// line's length (#311 review). 10 MB and 100 MB, 200 pointer moves and
/// 50 Page Downs each (run with `--release --ignored --nocapture`). A
/// .log file, as minified or log data usually is: no spell check, which
/// reads a whole line again on every frame until it has checked every
/// word of it.
#[test]
#[ignore = "measurement; run with --release --ignored --nocapture"]
fn long_line_frame_times() {
    for mib in [10, 100] {
        let mut one = String::with_capacity((mib << 20) + 64);
        for n in 0.. {
            let l = line(n);
            if one.len() + l.len() > mib << 20 {
                break;
            }
            one.push_str(l.trim_end_matches('\n'));
            one.push(' ');
        }
        one.push_str("\nlast line\n");
        let settings = Settings {
            word_wrap: false,
            ..Settings::default()
        };
        let mut h = Harness::with_file("one-line.log", &one, settings);
        assert_eq!(h.shell.editor().document().rope().len_lines(), 3);
        report(
            &format!("{mib} MB line, pointer move ui"),
            (0..200).map(|i| h.pointer_move(i).ui).collect(),
        );
        report(
            &format!("{mib} MB line, Page Down ui"),
            (0..50).map(|_| h.key(Key::PageDown).ui).collect(),
        );
    }
}

/// Block `n` of the generated Rust file, as `rust_block` in
/// `scripts/bench/workloads.py` (type-4mb-rs).
fn rust_block(n: usize) -> String {
    format!(
        "/// Handles request {n}.\n\
         pub fn handle_request_{n}(config: &Config, value_{v}: u32) -> Result<(), Error> {{\n\
         \x20   let timeout_{t} = config.timeout_ms * {m};\n\
         \x20   request_handler.process(value_{v}, timeout_{t})?;\n\
         \x20   Ok(())\n}}\n\n",
        v = n % 5000,
        t = n % 3000,
        m = n % 977
    )
}

/// What type-4mb-rs types.
const RUST_TEXT: &str = "request_handler.process(value_42, timeout_17)?;\n    let config = ";

/// Typing words into 4 MB of Rust in the middle (#465 G2): per-frame `ui`
/// with word completion on (its index built first, the list opening and
/// narrowing) and off (`suggest_words=false`). Run with `--release
/// --ignored --nocapture`.
#[test]
#[ignore = "measurement; run with --release --ignored --nocapture"]
fn typing_with_word_list_frame_times() {
    let mut code = String::new();
    for n in 0.. {
        let b = rust_block(n);
        if code.len() + b.len() > 4 << 20 {
            break;
        }
        code.push_str(&b);
    }
    for on in [true, false] {
        let settings = Settings {
            suggest_words: on,
            ..Settings::default()
        };
        let mut h = Harness::with_file("big.rs", &code, settings);
        let mid = h.shell.editor().document().len_chars() / 2;
        h.shell
            .editor_mut()
            .execute(text3_app::Command::PlaceCaret {
                at: mid,
                extend: false,
            });
        h.shell.focus_active();
        if on {
            h.shell.index_words_now();
            let t0 = Instant::now();
            while !h.shell.words_ready() {
                std::thread::sleep(std::time::Duration::from_millis(5));
                h.frame(Vec::new());
            }
            println!("index ready after {:?}", t0.elapsed());
        }
        h.settle();
        let mut open = 0;
        let ui: Vec<f64> = RUST_TEXT
            .chars()
            .cycle()
            .take(200)
            .map(|c| {
                let t = h.frame(vec![Event::Text(c.to_string())]).ui;
                open += usize::from(h.shell.words_list_open(&h.ctx));
                t
            })
            .collect();
        println!("suggest_words={on}: list open in {open} of 200 frames");
        report(&format!("typing words ui (suggest_words={on})"), ui);
    }
}

/// Pages down and up for 12 s, for a sampling profiler (`sample` on
/// macOS, `perf` on Linux; build with `--profile profiling`).
#[test]
#[ignore = "profiling loop"]
fn pagedown_profile_loop() {
    let mut h = Harness::new(10 << 20);
    let end = Instant::now() + std::time::Duration::from_secs(12);
    let mut down = true;
    while Instant::now() < end {
        for _ in 0..100 {
            h.key(if down { Key::PageDown } else { Key::PageUp });
        }
        down = !down;
    }
}
