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
    /// When the frame asked for the next one (`Duration::MAX`: not at all).
    repaint: std::time::Duration,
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
        Self::in_repo(name, contents, None, settings)
    }

    /// The same, in a Git work tree whose `HEAD` holds `committed` as
    /// `name` when given (#466).
    fn in_repo(name: &str, contents: &str, committed: Option<&str>, settings: Settings) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(name);
        if let Some(c) = committed {
            super::change_tests::repo_with(dir.path(), name, c.as_bytes());
        }
        std::fs::write(&path, contents).unwrap();
        let mut shell = Shell::new(
            Workspace::new(None),
            Localizer::new(&["en-US"]).unwrap(),
            Vec::new(),
            0,
            None,
            settings,
            None,
        );
        // A frame without input waits for the display on macOS and Windows,
        // which would count as its work (#1286).
        shell.unpaced = true;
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
            repaint: out
                .viewport_output
                .get(&egui::ViewportId::ROOT)
                .map_or(std::time::Duration::MAX, |v| v.repaint_delay),
        }
    }

    /// Frames as the window asks for them (waiting the time it asks to
    /// wait, so background threads such as the word counts can finish)
    /// until it asks for none sooner than 100 ms, at most `limit` of wall
    /// time; the last frame's times.
    fn until_idle(&mut self, mut last: Times, limit: std::time::Duration) -> Times {
        let t0 = Instant::now();
        while last.repaint < std::time::Duration::from_millis(100) && t0.elapsed() < limit {
            std::thread::sleep(last.repaint);
            last = self.frame(Vec::new());
        }
        last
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

/// The harness times work, not the wait for the display (#1286): ten frames
/// without input would wait 83 ms at 120 Hz.
#[test]
fn the_harness_does_not_wait_for_the_display() {
    let mut h = Harness::new(1 << 10);
    h.settle();
    let waited = h.shell.last_frame;
    h.frame(Vec::new());
    assert_eq!(h.shell.last_frame, waited, "a paced frame notes its time");
}

/// Knows every word and counts the words asked.
struct CountedWords(std::sync::Arc<std::sync::atomic::AtomicUsize>);
impl text3_app::spell::Engine for CountedWords {
    fn check(&mut self, _w: &str) -> bool {
        self.0.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        true
    }
    fn suggest(&mut self, _w: &str) -> Vec<String> {
        Vec::new()
    }
}

/// `n` different words of letters, as prose has.
fn word(n: usize) -> String {
    let mut w = String::new();
    let mut k = n + 26 * 26;
    while k > 0 {
        w.push(char::from(b'a' + (k % 26) as u8));
        k /= 26;
    }
    w
}

/// One line of `bytes` of different words and a short last line.
fn one_line(bytes: usize) -> String {
    let mut out = String::with_capacity(bytes + 16);
    for n in 0.. {
        let w = word(n);
        if out.len() + w.len() + 1 > bytes {
            break;
        }
        out.push_str(&w);
        out.push(' ');
    }
    out.push_str("\nlast line\n");
    out
}

/// #493: a spell-checked line far longer than the view is checked only
/// where it is drawn, so its words are done in a frame or two and the
/// window stops asking for frames. Before, every frame read the whole
/// line again: about 70,000 words here (with the 4 ms engine time per
/// frame it never reached the end and the window drew frames for ever).
#[test]
fn a_long_spelled_line_is_checked_where_drawn_and_repaints_stop() {
    for wrap in [false, true] {
        let settings = Settings {
            word_wrap: wrap,
            ..Settings::default()
        };
        let mut h = Harness::with_file("long.txt", &one_line(300_000), settings);
        let checked = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        h.shell
            .set_spell_engine("en_US", Box::new(CountedWords(checked.clone())));
        // No frame runs out of engine time, however busy the machine
        // (#503): what is checked is the number of words read.
        h.shell
            .set_spell_budget(std::time::Duration::from_secs(24 * 3600));
        let first = h.frame(Vec::new());
        let last = h.until_idle(first, std::time::Duration::from_secs(20));
        assert!(
            last.repaint > std::time::Duration::from_millis(100),
            "wrap {wrap}: still repainting ({:?})",
            last.repaint
        );
        let n = checked.load(std::sync::atomic::Ordering::Relaxed);
        assert!((10..3000).contains(&n), "wrap {wrap}: {n} words checked");
        // Nothing more is read while nothing changes.
        let read = h.shell.spell_lines_read();
        h.pointer_move(0);
        h.pointer_move(1);
        assert_eq!(h.shell.spell_lines_read(), read, "wrap {wrap}");
    }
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
    // As read: the page after this one is laid out between the keys.
    let (mut read, mut between) = (Vec::new(), Vec::new());
    for _ in 0..200 {
        read.push(h.key(Key::PageDown).ui);
        between.push(h.frame(Vec::new()).ui);
    }
    report("Page Down ui, a frame between", read);
    report("the frame between", between);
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

/// Headless frame cost while drawing tabs in ordinary indented lines (#1141).
#[test]
#[ignore = "measurement; run with --release --ignored --nocapture"]
fn tab_indented_frame_times() {
    let mut contents = String::new();
    while contents.len() < 1 << 20 {
        contents.push_str("\t\tlet value\t= item + count;\n");
    }
    let settings = Settings {
        tab_width: 8,
        ..Settings::default()
    };
    let mut h = Harness::with_file("indented.rs", &contents, settings);
    report(
        "tab-indented Page Down ui",
        (0..100).map(|_| h.key(Key::PageDown).ui).collect(),
    );
    report(
        "tab-indented pointer move ui",
        (0..100).map(|i| h.pointer_move(i).ui).collect(),
    );
    let settings = Settings {
        tab_width: 8,
        word_wrap: false,
        ..Settings::default()
    };
    let one = "value\t= item + count;\t".repeat((10 << 20) / 21);
    let mut h = Harness::with_file("one-line.log", &one, settings);
    report(
        "10 MB line with tabs, pointer move ui",
        (0..100).map(|i| h.pointer_move(i).ui).collect(),
    );
    report(
        "10 MB line with tabs, typing ui",
        (0..30)
            .map(|_| h.frame(vec![Event::Text("x".into())]).ui)
            .collect(),
    );
    let settings = Settings {
        tab_width: 8,
        word_wrap: false,
        ..Settings::default()
    };
    let line = "value\t= item + count;\t".repeat((1 << 20) / 21) + "\n";
    let mut h = Harness::with_file("lines.log", &line.repeat(200), settings);
    report(
        "200 lines of 1 MB with tabs, Page Down ui",
        (0..5).map(|_| h.key(Key::PageDown).ui).collect(),
    );
    report(
        "200 lines of 1 MB with tabs, pointer move ui",
        (0..100).map(|i| h.pointer_move(i).ui).collect(),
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

/// Knows every word but one.
struct AllBut(&'static str);
impl text3_app::spell::Engine for AllBut {
    fn check(&mut self, w: &str) -> bool {
        w != self.0
    }
    fn suggest(&mut self, _w: &str) -> Vec<String> {
        Vec::new()
    }
}

/// #498 review: a jump to the end of a long line (End, no scroll
/// animation) draws parts the spell check has not read; the window asks
/// for one more frame, which checks and underlines them without further
/// input.
#[test]
fn a_jump_along_a_long_line_is_checked_without_more_input() {
    let mut line = one_line(60_000);
    line.truncate(line.find('\n').unwrap());
    line.push_str("zzbad end\nlast line\n");
    let settings = Settings {
        word_wrap: false,
        ..Settings::default()
    };
    let mut h = Harness::with_file("long.txt", &line, settings);
    h.ctx
        .all_styles_mut(|s| s.scroll_animation = egui::style::ScrollAnimation::none());
    h.shell.set_spell_engine("en_US", Box::new(AllBut("zzbad")));
    h.shell
        .set_spell_budget(std::time::Duration::from_secs(24 * 3600));
    h.settle();
    let at = line.find("zzbad").unwrap();
    let bad = at..at + 5;
    assert!(!h.shell.spell_found().contains(&bad), "not in view yet");
    let t = h.key(Key::End);
    h.until_idle(t, std::time::Duration::from_secs(20));
    assert!(
        h.shell.spell_found().contains(&bad),
        "checked after the jump"
    );
}

/// One spell-checked line of 10 MB and of 100 MB (a .txt), unwrapped and
/// wrapped: 30 pointer moves and 10 Page Downs each (#493; run with
/// `--release --ignored --nocapture`).
#[test]
#[ignore = "measurement; run with --release --ignored --nocapture"]
fn long_spelled_line_frame_times() {
    for mib in [10, 100] {
        let text = one_line(mib << 20);
        for wrap in [false, true] {
            let settings = Settings {
                word_wrap: wrap,
                ..Settings::default()
            };
            let mut h = Harness::with_file("long.txt", &text, settings);
            let name = format!("{mib} MB line, wrap {wrap}");
            // Frames until the window stops asking for more (at most 10 s):
            // the spelling of the words in view done.
            let t0 = Instant::now();
            let mut frames = 0;
            while h.frame(Vec::new()).repaint.is_zero() && t0.elapsed().as_secs() < 10 {
                frames += 1;
            }
            println!(
                "{name}: idle after {frames} frames, {:.0} ms{}",
                t0.elapsed().as_secs_f64() * 1e3,
                if t0.elapsed().as_secs() >= 10 {
                    " (still asking)"
                } else {
                    ""
                }
            );
            report(
                &format!("{name}, pointer move ui"),
                (0..30).map(|i| h.pointer_move(i).ui).collect(),
            );
            report(
                &format!("{name}, Page Down ui"),
                (0..10).map(|_| h.key(Key::PageDown).ui).collect(),
            );
            let idle = h.frame(Vec::new());
            println!("{name}: next frame asked after {:?}", idle.repaint);
        }
    }
}

/// Knows no word: every word is misspelled and kept.
struct NoWords;
impl text3_app::spell::Engine for NoWords {
    fn check(&mut self, _w: &str) -> bool {
        false
    }
    fn suggest(&mut self, _w: &str) -> Vec<String> {
        Vec::new()
    }
}

/// The spelling results kept after moving through a 2.7 MB line of words
/// no dictionary knows, wrapped (#498 review): 4000 rows down one at a
/// time (Down arrow; the view scrolls a row each time once the caret is
/// at the bottom), then 100 Page Downs, each followed by the frames the
/// window asks for. Run with `--release --ignored --nocapture`.
#[test]
#[ignore = "measurement; run with --release --ignored --nocapture"]
fn long_line_spell_cache_after_scrolling() {
    let mut h = Harness::with_file("long.txt", &one_line(2_700_000), Settings::default());
    h.ctx
        .all_styles_mut(|s| s.scroll_animation = egui::style::ScrollAnimation::none());
    h.shell.set_spell_engine("en_US", Box::new(NoWords));
    let mut frames = 0;
    let t0 = Instant::now();
    for (key, n) in [(Key::ArrowDown, 4000), (Key::PageDown, 100)] {
        for _ in 0..n {
            let mut t = h.key(key);
            frames += 1;
            for _ in 0..50 {
                if !t.repaint.is_zero() {
                    break;
                }
                t = h.frame(Vec::new());
                frames += 1;
            }
        }
        let (entries, ranges, bytes) = h.shell.spell_kept();
        println!(
            "after {n} x {key:?} ({frames} frames, {:.0} ms): {entries} results kept, {ranges} misspellings, about {} KiB",
            t0.elapsed().as_secs_f64() * 1e3,
            bytes / 1024
        );
    }
}

/// CPU time of the whole process (every thread) so far, in ms, as `ps`
/// reports it (10 ms steps); NaN where there is no `/bin/ps`.
fn process_cpu_ms() -> f64 {
    let out = std::process::Command::new("/bin/ps")
        .args(["-o", "time=", "-p", &std::process::id().to_string()])
        .output();
    let Ok(out) = out else { return f64::NAN };
    // [[dd-]hh:]mm:ss.ss
    let t = String::from_utf8_lossy(&out.stdout);
    let t = t.trim();
    let (days, t) = t.split_once('-').unwrap_or(("0", t));
    let mut secs = days.parse::<f64>().unwrap_or(f64::NAN) * 86400.0;
    for part in t.split(':') {
        secs = secs * 60.0 + part.parse::<f64>().unwrap_or(f64::NAN);
    }
    secs * 1e3
}

/// Opening a large file with word wrap on (the default), headless (#547):
/// `open` (the file read and the tab made), the first frame showing it
/// (`shown`), `ready`: the frame that takes the wrap thread's rows
/// (frames every 5 ms until then), and the process's CPU time from
/// `open` to 300 ms after that. Lines as `open-100mb` in
/// `scripts/bench/workloads.py` (`TEXT3_OPEN_MIB`, default 100), one row
/// each at this window's width. Run with `--release --ignored
/// --nocapture`.
#[test]
#[ignore = "measurement; run with --release --ignored --nocapture"]
fn open_wrapped_ready_times() {
    let mib: usize = std::env::var("TEXT3_OPEN_MIB")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(100);
    let runs: usize = std::env::var("TEXT3_OPEN_RUNS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(5);
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("open.txt");
    std::fs::write(&path, text(mib << 20)).unwrap();
    for run in 0..runs {
        let mut h = Harness::with_file("empty.txt", "", Settings::default());
        let cpu0 = process_cpu_ms();
        let t0 = Instant::now();
        h.shell.open(&path);
        let open = t0.elapsed();
        let first = h.frame(Vec::new());
        let shown = t0.elapsed();
        let mut frames = 1;
        // A frame every 5 ms until one has taken the wrap thread's rows.
        while h.shell.views.values().any(|v| v.wrap_pending()) && t0.elapsed().as_secs() < 30 {
            std::thread::sleep(std::time::Duration::from_millis(5));
            h.frame(Vec::new());
            frames += 1;
        }
        let ready = t0.elapsed();
        // The process's CPU time once everything has settled.
        std::thread::sleep(std::time::Duration::from_millis(300));
        let cpu = process_cpu_ms() - cpu0;
        println!(
            "{mib} MB run {run}: open {:.1} ms, shown {:.1} ms (first frame ui {:.2} ms), ready {:.1} ms after {frames} frames, CPU {:.1} ms",
            open.as_secs_f64() * 1e3,
            shown.as_secs_f64() * 1e3,
            first.ui,
            ready.as_secs_f64() * 1e3,
            cpu
        );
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

/// The toolbar's cost per frame (#548, G2): pointer moves and typed
/// characters in a 1 MB file with the toolbar hidden (the default) and
/// shown with the default set, ui and tessellation, interleaved runs so
/// both see the same machine state (run with `--release --ignored
/// --nocapture`).
#[test]
#[ignore = "measurement; run with --release --ignored --nocapture"]
fn toolbar_frame_times() {
    let contents = text(1 << 20);
    let mut runs = Vec::new();
    for shown in [false, true] {
        let settings = Settings {
            toolbar_visible: shown,
            ..Settings::default()
        };
        runs.push((
            shown,
            Harness::with_file("toolbar.txt", &contents, settings),
        ));
    }
    let (mut moves, mut typing) = ([Vec::new(), Vec::new()], [Vec::new(), Vec::new()]);
    for round in 0..10 {
        for (k, (_, h)) in runs.iter_mut().enumerate() {
            for i in 0..20 {
                let t = h.pointer_move(round * 20 + i);
                moves[k].push(t.ui + t.tessellate);
            }
            for i in 0..20 {
                let c = char::from(b'a' + (i % 26) as u8);
                let t = h.frame(vec![Event::Text(c.to_string())]);
                typing[k].push(t.ui + t.tessellate);
            }
        }
    }
    for (k, (shown, _)) in runs.iter().enumerate() {
        let name = if *shown { "shown" } else { "hidden" };
        report(
            &format!("toolbar {name}: pointer move ui + tessellate"),
            moves[k].clone(),
        );
        report(
            &format!("toolbar {name}: typing ui + tessellate"),
            typing[k].clone(),
        );
    }
}

/// One Markdown line of about `bytes` of different words, some of them in
/// inline code, links and HTML tags, and a short last line.
fn markdown_line(bytes: usize) -> String {
    let mut out = String::with_capacity(bytes + 64);
    for n in 0.. {
        let w = word(n);
        let piece = match n % 31 {
            7 => format!("`{w}`"),
            17 => format!("[{w}](http://x/{n})"),
            29 => format!("<b>{w}</b>"),
            _ => w,
        };
        if out.len() + piece.len() + 1 > bytes {
            break;
        }
        out.push_str(&piece);
        out.push(' ');
    }
    out.push_str("\nlast line\n");
    out
}

/// #502: one Markdown line of 10 MB, unwrapped and wrapped: 50 typed
/// characters at its start, 10 Page Downs, 50 more typed characters, End
/// and 50 typed there, and 50 typed at the line's true end (#553; run
/// with `--release --ignored --nocapture`). Before #502, every edit made
/// the spell check's Markdown pass copy the whole line twice.
#[test]
#[ignore = "measurement; run with --release --ignored --nocapture"]
fn long_markdown_line_frame_times() {
    let text = markdown_line(10 << 20);
    for wrap in [false, true] {
        let settings = Settings {
            word_wrap: wrap,
            ..Settings::default()
        };
        let mut h = Harness::with_file("long.md", &text, settings);
        h.ctx
            .all_styles_mut(|s| s.scroll_animation = egui::style::ScrollAnimation::none());
        h.shell.set_spell_engine("en_US", Box::new(AllWords));
        let t = h.frame(Vec::new());
        h.until_idle(t, std::time::Duration::from_secs(10));
        let name = format!("10 MB Markdown line, wrap {wrap}");
        let typing = |h: &mut Harness, what: &str| {
            report(
                &format!("{name}, typing {what} ui"),
                (0..50)
                    .map(|i| {
                        let c = char::from(b'a' + (i % 26) as u8);
                        h.frame(vec![Event::Text(c.to_string())]).ui
                    })
                    .collect(),
            );
        };
        typing(&mut h, "at the start");
        report(
            &format!("{name}, Page Down ui"),
            (0..10).map(|_| h.key(Key::PageDown).ui).collect(),
        );
        typing(&mut h, "after Page Downs");
        let t = h.key(Key::End);
        h.until_idle(t, std::time::Duration::from_secs(10));
        typing(&mut h, "after End");
        // The line's true end (End goes to the end of a display row when
        // wrapped), just before its line break (#553).
        h.shell.editor_mut().go_to(0, 1 << 40);
        let t = h.frame(Vec::new());
        h.until_idle(t, std::time::Duration::from_secs(10));
        typing(&mut h, "at the line's end");
    }
}

/// #633: typing near the start of one wrapped line of 10 MB where every
/// edit moves every later row: minified JSON, and one sentence repeated.
/// 50 typed characters (`ui` per frame), then frames until idle (run
/// with `--release --ignored --nocapture`).
#[test]
#[ignore = "measurement; run with --release --ignored --nocapture"]
fn shifting_line_frame_times() {
    let mut json = String::from("[");
    let mut n = 0;
    while json.len() < 10 << 20 {
        json.push_str(&format!(
            "{{\"id\":{n},\"name\":\"item{n}\",\"tags\":[\"a\",\"b\"]}},"
        ));
        n += 1;
    }
    json.push_str("{}]\n");
    let sentence = format!(
        "{}\n",
        "Lorem ipsum dolor sit amet, consectetur adipiscing elit. ".repeat(180_000)
    );
    for (name, file, text) in [
        ("minified JSON", "min.json", json),
        ("repeated sentence", "rep.txt", sentence),
    ] {
        let settings = Settings {
            word_wrap: true,
            ..Settings::default()
        };
        let mut h = Harness::with_file(file, &text, settings);
        h.ctx
            .all_styles_mut(|s| s.scroll_animation = egui::style::ScrollAnimation::none());
        let t = h.frame(Vec::new());
        h.until_idle(t, std::time::Duration::from_secs(10));
        h.shell.editor_mut().go_to(0, 40);
        let t = h.frame(Vec::new());
        h.until_idle(t, std::time::Duration::from_secs(10));
        report(
            &format!("10 MB {name} line, typing ui"),
            (0..50)
                .map(|i| {
                    let c = char::from(b'a' + (i % 26) as u8);
                    h.frame(vec![Event::Text(c.to_string())]).ui
                })
                .collect(),
        );
        // Then frames (each with a pointer move, so frame pacing does
        // not hold them) until the rows left to wrap are wrapped.
        let id = h.shell.ws.active().id;
        let (mut frames, mut total, mut slowest) = (0, 0.0_f64, 0.0_f64);
        while h.shell.views.get(&id).is_some_and(|v| v.rows_waiting()) && frames < 500 {
            let t = h.frame(vec![Event::PointerMoved(egui::pos2(
                300.0,
                300.0 + (frames % 2) as f32,
            ))]);
            frames += 1;
            total += t.ui;
            slowest = slowest.max(t.ui);
        }
        println!(
            "10 MB {name} line: {frames} frames ({total:.1} ms of ui) until its rows are wrapped, slowest {slowest:.2} ms"
        );
    }
}

/// #502: Next Spelling Error on one line of 100 MB (Markdown and .txt),
/// one unknown word 1 MB after the line's start and one near its end:
/// from the start (finds the first), from the first (the next is 99 MB
/// away: the search's 300 ms limit, then pressed again until found), and
/// from near the end (run with
/// `--release --ignored --nocapture`).
#[test]
#[ignore = "measurement; run with --release --ignored --nocapture"]
fn next_spelling_error_long_line_times() {
    let mut text = markdown_line(100 << 20);
    let first = text[1 << 20..].find(' ').unwrap() + (1 << 20) + 1;
    text.insert_str(first, "zz'bad ");
    let near_end = text.len() - 20_000;
    let last = text[near_end..].find(' ').unwrap() + near_end + 1;
    text.insert_str(last, "zz'bad ");
    for name in ["long.md", "long.txt"] {
        let settings = Settings {
            word_wrap: false,
            ..Settings::default()
        };
        let mut h = Harness::with_file(name, &text, settings);
        h.shell
            .set_spell_engine("en_US", Box::new(AllBut("zz'bad")));
        let next = |h: &mut Harness, from: usize, forward: bool, what: &str| {
            h.shell
                .editor_mut()
                .execute(text3_app::Command::PlaceCaret {
                    at: from,
                    extend: false,
                });
            let t0 = Instant::now();
            h.shell.next_spelling_error(&h.ctx, forward);
            let ms = t0.elapsed().as_secs_f64() * 1e3;
            let sel = h.shell.editor().selections().primary().range();
            let found = h.shell.editor().document().rope().slice(sel.clone()) == "zz'bad";
            println!(
                "100 MB line {name}, {what}: {ms:.1} ms, {}",
                if found {
                    format!("found at {}", sel.start)
                } else {
                    "not found".to_owned()
                }
            );
        };
        next(&mut h, 0, true, "next from the start");
        next(&mut h, first + 6, true, "next from the first error");
        // Pressed again until found: each press goes on from where the
        // last stopped.
        let t0 = Instant::now();
        let mut presses = 1;
        while h.shell.editor().selections().primary().range().len() != 6 && presses < 1000 {
            h.shell.next_spelling_error(&h.ctx, true);
            presses += 1;
        }
        let sel = h.shell.editor().selections().primary().range();
        println!(
            "100 MB line {name}, the error 99 MB on: found at {} after {presses} presses, {:.0} ms more",
            sel.start,
            t0.elapsed().as_secs_f64() * 1e3
        );
        next(&mut h, last - 3000, true, "next from near the end");
        next(&mut h, last + 3000, false, "previous from near the end");
    }
}

/// Typing with the word and character count on (#749): the `ui` time of
/// each key's frame in text files of short lines (60 KB, 1 MB) and of
/// long lines (2, 3.8 and 8 KB; the worst case of the count in the key's
/// frame is a line just under its 4 KiB limit), 200 keys each, the
/// window left to settle between keys (background counts, as when typing
/// at a person's pace; a busy thread keeps the clock the same for every
/// key), and the `ui` time of all frames each key brings
/// (the key's and the ones until the window waits 100 ms or more). Run
/// with `--release --ignored --nocapture`.
#[test]
#[ignore = "measurement; run with --release --ignored --nocapture"]
fn typing_with_counts_frame_times() {
    // A thread kept busy throughout, so the cores run at the same clock
    // for every key whether or not a background count just ran.
    let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let spinner = {
        let stop = stop.clone();
        std::thread::spawn(move || {
            while !stop.load(std::sync::atomic::Ordering::Relaxed) {
                std::hint::spin_loop();
            }
        })
    };
    // Short lines (60 KB, 1 MB and 10 MB), and paragraphs of about 2 KB,
    // 3.8 KB (the most the key's frame counts: the typed line stays under
    // 4 KiB) and 8 KB (over it: counted in the background), each about
    // 60 KB. The 10 MB file is over the counts' 8 MiB, so it shows no word
    // count, as in editors.py's type-10mb; its line-ending style is still
    // worked out for the status bar, from the changed lines since #752.
    let short = |lines: usize| -> String {
        (0..lines)
            .map(|i| format!("line {i}: the quick brown fox\n"))
            .collect()
    };
    let paragraphs = |bytes: usize| -> String {
        let words = "lorem ipsum dolor sit amet, consectetur adipiscing elit ";
        let line = format!("{}\n", &words.repeat(bytes / words.len() + 1)[..bytes]);
        line.repeat(60_000 / bytes)
    };
    let cases = [
        ("short lines".to_owned(), short(2_000)),
        ("short lines".to_owned(), short(34_000)),
        ("short lines".to_owned(), short(340_000)),
        ("2 KB lines".to_owned(), paragraphs(2_000)),
        ("3.8 KB lines".to_owned(), paragraphs(3_800)),
        ("8 KB lines".to_owned(), paragraphs(8_000)),
    ];
    for (name, text) in cases {
        // What main's background thread does for every key: a full count.
        let rope = ropey::Rope::from_str(&text);
        let full: Vec<f64> = (0..20)
            .map(|_| {
                let t0 = Instant::now();
                std::hint::black_box(text3_core::stats::document(&rope, &|| false));
                t0.elapsed().as_secs_f64() * 1e3
            })
            .collect();
        let kb = text.len() / 1024;
        report(&format!("full count, {kb} KB, {name}"), full);
        let mut h = Harness::with_file("notes.txt", &text, Settings::default());
        let idle = std::time::Duration::from_millis(500);
        let t = h.frame(Vec::new());
        h.until_idle(t, idle);
        let (mut ui, mut all) = (Vec::new(), Vec::new());
        for i in 0..200 {
            let c = char::from(b'a' + (i % 26) as u8);
            let mut t = h.frame(vec![Event::Text(c.to_string())]);
            ui.push(t.ui);
            // The key's frame and the ones after it until the window
            // asks for none sooner than 100 ms (the counts' frame).
            let mut sum = t.ui;
            let t0 = Instant::now();
            while t.repaint < std::time::Duration::from_millis(100) && t0.elapsed() < idle {
                std::thread::sleep(t.repaint);
                t = h.frame(Vec::new());
                sum += t.ui;
            }
            all.push(sum);
        }
        report(&format!("typing ui, key frame, {kb} KB, {name}"), ui);
        report(
            &format!("typing ui, all frames per key, {kb} KB, {name}"),
            all,
        );
    }
    stop.store(true, std::sync::atomic::Ordering::Relaxed);
    spinner.join().unwrap();
}

/// Without a GPU every redrawn pixel is rasterised on the CPU (#742,
/// #874): with the whole window's real frames, a typed key redraws a small
/// part of it (its line and the status bar), and so do the frames egui
/// draws after it.
#[test]
fn a_typed_key_redraws_a_small_part_of_the_window() {
    use text3_app::damage::{Damage, Frame};
    const SIZE: [u32; 2] = [1000, 700];
    let mut h = Harness::new(100_000);
    let mut damage = Damage::default();
    // The atlas as a renderer got it in the harness's earlier frames.
    let atlas = h.ctx.fonts(|f| f.font_image_size());
    let mut uploaded = vec![(egui::TextureId::default(), None, atlas)];
    // Pixels redrawn by the next frame; the whole window counts for one.
    let mut redrawn = |h: &mut Harness, events: Vec<Event>| -> u32 {
        h.time += 1.0 / 60.0;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(SIZE[0] as f32, SIZE[1] as f32),
            )),
            time: Some(h.time),
            events,
            ..Default::default()
        };
        let (shell, frame) = (&mut h.shell, &mut h.frame);
        let mut out = h.ctx.run_ui(input, |ui| eframe::App::ui(shell, ui, frame));
        for (id, deltas) in &out.textures_delta.set {
            uploaded.extend(deltas.iter().map(|d| (*id, d.pos, d.image.size())));
        }
        out.textures_delta.clear();
        let shapes = std::mem::take(&mut out.shapes);
        let primitives = h.ctx.tessellate(shapes, out.pixels_per_point);
        let rects = damage.frame(&Frame {
            viewport: egui::ViewportId::ROOT,
            size_px: SIZE,
            pixels_per_point: out.pixels_per_point,
            clear_color: [0.0; 4],
            primitives: &primitives,
            texture_updates: &std::mem::take(&mut uploaded),
            writes_elsewhere: 0,
            buffer_age: 1,
        });
        rects.map_or(SIZE[0] * SIZE[1], |r| {
            r.iter().map(|r| (r[2] - r[0]) * (r[3] - r[1])).sum()
        })
    };
    // Settle at this scale.
    for _ in 0..10 {
        redrawn(&mut h, Vec::new());
    }
    let key = |pressed| Event::Key {
        key: Key::M,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    let mut small_keys = 0;
    for _ in 0..4 {
        let frames = [
            redrawn(&mut h, vec![key(true), Event::Text("m".into())]),
            redrawn(&mut h, Vec::new()),
            redrawn(&mut h, vec![key(false)]),
            redrawn(&mut h, Vec::new()),
        ];
        // A tenth of the window. One key may grow the font atlas, which
        // redraws everything once.
        small_keys += u32::from(frames.iter().all(|&px| px < SIZE[0] * SIZE[1] / 10));
        assert!(frames[0] > 0, "the typed character was not drawn");
    }
    assert!(small_keys >= 3, "{small_keys} of 4 keys redrew little");
}

/// Typing in a 10 000-line file tracked by Git, with change marks on and
/// off (#466 G3): 10 bursts of 20 characters, one per frame, each followed
/// by a pause long enough for the marks to be made again and 8 frames
/// 2 ms apart (the file is .txt, so spell checking runs in them too); the
/// typing frames, those frames, the one the new marks arrive in, and the
/// worker's compare
/// (run with `--release --ignored --nocapture`).
#[test]
#[ignore = "measurement; run with --release --ignored --nocapture"]
fn tracked_file_typing_frame_times() {
    let committed: String = (0..10_000).map(line).collect();
    // Some lines already differ from the commit: marks are drawn.
    let mut current = committed.clone();
    current.insert_str(0, "a new first line\n");
    for on in [true, false] {
        let settings = Settings {
            change_marks: on,
            ..Settings::default()
        };
        let mut h = Harness::in_repo("tracked.txt", &current, Some(&committed), settings);
        let mut typing = Vec::new();
        let mut arrivals = Vec::new();
        let mut idle = Vec::new();
        for burst in 0..10 {
            for i in 0..20 {
                let c = char::from(b'a' + ((burst + i) % 26) as u8);
                typing.push(h.frame(vec![Event::Text(c.to_string())]).ui);
            }
            std::thread::sleep(crate::shell::changes::settle_for_bench());
            let rev = h.shell.editor().document().revision();
            let id = h.shell.ws.active().id;
            let mut arrived = !on;
            for _ in 0..8 {
                let t = h.frame(Vec::new());
                idle.push(t.ui);
                if !arrived && h.shell.changes.results.get(&id).is_some_and(|r| r.0 == rev) {
                    arrived = true;
                    arrivals.push(t.ui);
                }
                std::thread::sleep(std::time::Duration::from_millis(2));
            }
            assert!(arrived, "marks arrived within 8 frames");
        }
        let tag = if on { "marks on" } else { "marks off" };
        report(&format!("tracked 10k lines, typing ui, {tag}"), typing);
        report(
            &format!("tracked 10k lines, 8 frames after each pause, {tag}"),
            idle,
        );
        if on {
            report("tracked 10k lines, frame the marks arrive in", arrivals);
        }
        if on {
            let id = h.shell.ws.active().id;
            let n = h.shell.changes.marks(id).map_or(0, |m| m.len());
            println!("marks: {n}");
        }
    }
    let rope = ropey::Rope::from_str(&current);
    let compare: Vec<f64> = (0..20)
        .map(|_| {
            let t0 = Instant::now();
            let text = rope.to_string();
            std::hint::black_box(text3_tools::changes::changes(&committed, &text));
            t0.elapsed().as_secs_f64() * 1e3
        })
        .collect();
    report(
        "tracked 10k lines, worker compare (rope to text + diff)",
        compare,
    );
}
