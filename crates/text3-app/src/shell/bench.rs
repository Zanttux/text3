//! The workload driver (#206): runs one `TEXT3_BENCH` scenario
//! ([`text3_app::benchprobe`]) through the window's own code paths and
//! writes its numbers.
//!
//! Each frame goes: [`Shell::bench_input`] (eframe's raw input hook,
//! before egui sees the frame's input: typed text and keys are added
//! here, so they reach the editor exactly as keyboard input does), then
//! [`Shell::bench_frame_start`] at the start of `ui` (the previous frame
//! is on screen; the next step is taken), then [`Shell::bench_frame_end`]
//! when `ui` returns (the frame is painted and presented after that).
//!
//! Times: `ui_ms` is from the input hook to the end of `ui` (the app's own
//! work for the frame, before painting); `frame_ms` is from one input
//! hook to the next, which includes painting and presenting the frame,
//! i.e. how long one keystroke or step took to appear on screen.
//! `ui_cpu_ms` is the CPU time the UI thread used in the same span as
//! `ui_ms` (#524, report only): a `ui_ms` much longer than its
//! `ui_cpu_ms` was spent waiting or preempted, not working. Its clock
//! ([`ThreadCpuClock`]) is set up when the stepped frames start, so no
//! other run and no other phase reads it.

use std::time::Instant;

use eframe::egui;
use text3_app::Command;
use text3_app::benchprobe::{self, Config, Line, Scenario, ms};
use text3_core::search::Query;
use text3_platform::ThreadCpuClock;

use super::Shell;
use crate::menu::MenuAction;

/// Lines moved per scroll step: about one screen of the default
/// 960×680 pt window at the default font size.
const SCROLL_LINES: usize = 40;
/// Frames to let the view settle before typing or scrolling.
const SETTLE_FRAMES: u32 = 5;

enum Phase {
    /// Until the first frame is on screen.
    Start,
    /// The file was opened at `t0`; waiting for a frame showing it.
    Shown {
        t0: Instant,
        drawn: bool,
    },
    /// The log viewer is indexing (since `t0`).
    Indexing {
        t0: Instant,
    },
    /// A log filter (`regex` or plain) started at `t0`.
    Filter {
        t0: Instant,
        regex: bool,
    },
    /// The find bar was opened at `t0`; `left` more frames before the
    /// first search, so opening it is not part of `find_ms` (#371).
    FindBar {
        t0: Instant,
        left: u32,
    },
    /// The find bar is counting matches since `t0`; `last` is the start
    /// of the latest frame and `longest` the longest frame so far (ms).
    Find {
        t0: Instant,
        regex: bool,
        frames: u32,
        last: Instant,
        longest: f64,
    },
    /// Waiting `left` more frames before stepping.
    Settle {
        left: u32,
    },
    /// Typing or scrolling: `done` steps taken.
    Steps {
        done: usize,
    },
    Finished,
}

pub(super) struct Driver {
    cfg: &'static Config,
    started: Instant,
    phase: Phase,
    line: Line,
    /// This frame's input hook.
    frame_t0: Option<Instant>,
    /// The UI thread's CPU clock, from the first stepped frame (#524).
    cpu: Option<ThreadCpuClock>,
    /// Its reading at this frame's input hook.
    frame_cpu0: Option<u64>,
    /// Events were added to this frame's input.
    injected: bool,
    /// The previous frame had injected events (its `frame_ms` ends now).
    prev_injected: Option<Instant>,
    ui_ms: Vec<f64>,
    ui_cpu_ms: Vec<f64>,
    frame_ms: Vec<f64>,
    frames: u64,
    /// Typed frames that ended with word completion's list open (#465).
    list_open: u64,
    /// Document length and caret line before stepping.
    before: (usize, usize),
    /// When the file was opened (for `highlighted_ms`, #600: open until
    /// typing can start, so settle frames and the word index are included).
    opened: Option<Instant>,
}

impl Driver {
    pub(super) fn new(cfg: &'static Config) -> Self {
        let bytes = std::fs::metadata(&cfg.file).map_or(0, |m| m.len());
        Self {
            cfg,
            started: Instant::now(),
            phase: Phase::Start,
            line: Line::new(cfg.scenario)
                .text("file", &cfg.file.display().to_string())
                .text("renderer", benchprobe::renderer().unwrap_or("?"))
                .int("bytes", bytes),
            frame_t0: None,
            cpu: None,
            frame_cpu0: None,
            injected: false,
            prev_injected: None,
            ui_ms: Vec::new(),
            ui_cpu_ms: Vec::new(),
            frame_ms: Vec::new(),
            frames: 0,
            list_open: 0,
            before: (0, 0),
            opened: None,
        }
    }

    fn take_line(&mut self) -> Line {
        std::mem::take(&mut self.line)
    }

    fn input(&mut self, raw: &mut egui::RawInput) {
        let now = Instant::now();
        if let Some(t) = self.prev_injected.take() {
            self.frame_ms.push(ms(now - t));
        }
        self.frame_t0 = Some(now);
        self.frame_cpu0 = self.cpu.and_then(|c| c.now());
        self.injected = false;
        // A window that never got focus (Xvfb without a window manager, CI
        // runners, a session started over ssh) still takes the scenario's
        // keys: without this the typed text and Page Down never reached
        // the editor there, and those runs measured idle frames.
        raw.focused = true;
        let Phase::Steps { done } = self.phase else {
            return;
        };
        if done >= self.cfg.steps {
            return;
        }
        match self.cfg.scenario {
            Scenario::Type => {
                let c = match self.cfg.text.chars().count() {
                    0 => char::from(b'a' + (done % 26) as u8),
                    n => self.cfg.text.chars().nth(done % n).unwrap_or('a'),
                };
                raw.events.push(egui::Event::Text(c.to_string()));
            }
            Scenario::Scroll => {
                for pressed in std::iter::repeat_n([true, false], SCROLL_LINES).flatten() {
                    raw.events.push(egui::Event::Key {
                        key: egui::Key::ArrowDown,
                        physical_key: None,
                        pressed,
                        repeat: false,
                        modifiers: egui::Modifiers::NONE,
                    });
                }
            }
            Scenario::PageDown => {
                for pressed in [true, false] {
                    raw.events.push(egui::Event::Key {
                        key: egui::Key::PageDown,
                        physical_key: None,
                        pressed,
                        repeat: false,
                        modifiers: egui::Modifiers::NONE,
                    });
                }
            }
            _ => return,
        }
        self.injected = true;
    }
}

impl Shell {
    /// eframe's raw input hook: note the frame's start and add the
    /// scenario's input.
    pub(super) fn bench_input(&mut self, raw: &mut egui::RawInput) {
        if let Some(d) = &mut self.bench {
            d.input(raw);
        }
    }

    /// Start of `ui`: the previous frame is on screen. Takes the next step.
    pub(super) fn bench_frame_start(&mut self, ctx: &egui::Context) {
        let Some(mut d) = self.bench.take() else {
            return;
        };
        if d.started.elapsed() > d.cfg.timeout {
            let line = d.take_line().text("error", "timeout");
            finish(d.cfg, line, 1);
        }
        self.bench_step(&mut d, ctx);
        self.bench = Some(d);
    }

    /// End of `ui`; `shown` says whether the frame drew the file.
    pub(super) fn bench_frame_end(&mut self, ctx: &egui::Context) {
        let shown =
            self.active_log().is_some() || self.ws.active().editor.document().len_chars() > 0;
        let list_open = self.bench.is_some() && self.words_list_open(ctx);
        let Some(d) = &mut self.bench else {
            return;
        };
        // A pass egui runs again at once (a scroll, `request_discard`) is
        // part of the same frame: count the frame at the end of its last pass.
        if ctx.will_discard() {
            return;
        }
        d.frames += 1;
        if let Phase::Shown { drawn, .. } = &mut d.phase {
            *drawn = shown;
        }
        if d.injected {
            // The CPU clock is read after the wall clock at the input
            // hook and before it here, so its span sits inside `ui_ms`.
            if let Some((c, c0)) = d.cpu.zip(d.frame_cpu0)
                && let Some(c1) = c.now()
            {
                d.ui_cpu_ms.push(c.ms_between(c0, c1));
            }
            if let Some(t0) = d.frame_t0 {
                d.ui_ms.push(ms(t0.elapsed()));
                d.prev_injected = Some(t0);
            }
            if let Phase::Steps { done } = &mut d.phase {
                *done += 1;
                d.list_open += u64::from(list_open);
            }
        }
        ctx.request_repaint();
    }

    fn bench_step(&mut self, d: &mut Driver, ctx: &egui::Context) {
        let cfg = d.cfg;
        match d.phase {
            Phase::Start => {
                // The first frame is on screen once the second starts.
                if d.frames < 1 {
                    return;
                }
                let t0 = Instant::now();
                d.opened = Some(t0);
                if cfg.scenario == Scenario::Log {
                    // File › Open Log…
                    self.open_log(&cfg.file, ctx);
                } else {
                    // File › Open… (large files go to the log viewer).
                    self.open(&cfg.file);
                }
                let open_ms = ms(t0.elapsed());
                let viewer = if self.active_log().is_some() {
                    "log"
                } else {
                    "editor"
                };
                let opened = self.active_log().is_some() || self.editor().file().is_some();
                d.line = d
                    .take_line()
                    .text("viewer", viewer)
                    .num("open_call_ms", open_ms);
                if !opened {
                    finish(cfg, d.take_line().text("error", "could not open"), 2);
                }
                let needs_editor = matches!(
                    cfg.scenario,
                    Scenario::Find | Scenario::Type | Scenario::Scroll | Scenario::PageDown
                );
                if needs_editor && self.active_log().is_some() {
                    let line = d.take_line().text("error", "opened in the log viewer");
                    finish(cfg, line, 2);
                }
                d.phase = Phase::Shown { t0, drawn: false };
            }
            Phase::Shown { t0, drawn } => {
                if !drawn {
                    return;
                }
                d.line = d.take_line().num("shown_ms", ms(t0.elapsed()));
                if self.active_log().is_some() {
                    d.phase = Phase::Indexing { t0 };
                    return self.bench_step(d, ctx);
                }
                let len = self.editor().document().len_chars();
                d.line = d
                    .take_line()
                    .int("chars", len as u64)
                    .int("lines", self.editor().document().rope().len_lines() as u64);
                match cfg.scenario {
                    Scenario::Open => d.phase = Phase::Finished,
                    Scenario::Find => {
                        self.dispatch(MenuAction::Find, ctx);
                        d.phase = Phase::FindBar {
                            t0: Instant::now(),
                            left: SETTLE_FRAMES,
                        };
                    }
                    Scenario::Type | Scenario::Scroll | Scenario::PageDown => {
                        let at = if cfg.scenario == Scenario::Type {
                            len / 2
                        } else {
                            0
                        };
                        self.editor_mut()
                            .execute(Command::PlaceCaret { at, extend: false });
                        let id = self.ws.active().id;
                        self.active_view(id).reveal();
                        self.focus_active();
                        // Typing words: index them first, as a pause
                        // in typing would (#465).
                        if cfg.scenario == Scenario::Type && !cfg.text.is_empty() {
                            self.index_words_now();
                        }
                        d.phase = Phase::Settle {
                            left: SETTLE_FRAMES,
                        };
                    }
                    Scenario::Log => d.phase = Phase::Finished,
                }
            }
            Phase::Indexing { t0 } => {
                let Some(log) = self.active_log() else {
                    return;
                };
                if !log.indexed() {
                    return;
                }
                d.line = d
                    .take_line()
                    .num("indexed_ms", ms(t0.elapsed()))
                    .int("lines", log.line_count() as u64);
                if cfg.scenario == Scenario::Log {
                    self.bench_filter(d, false);
                } else {
                    d.phase = Phase::Finished;
                }
            }
            Phase::Filter { t0, regex } => {
                let Some(log) = self.active_log() else {
                    return;
                };
                if log.bad_pattern {
                    finish(cfg, d.take_line().text("error", "bad pattern"), 2);
                }
                if !log.filter_finished() {
                    return;
                }
                let key = if regex { "regex" } else { "filter" };
                let n = log.matches().map_or(0, |(n, _)| n);
                d.line = d
                    .take_line()
                    .num(&format!("{key}_ms"), ms(t0.elapsed()))
                    .int(&format!("{key}_matches"), n as u64);
                if !regex && !cfg.regex.is_empty() {
                    self.bench_filter(d, true);
                } else {
                    d.phase = Phase::Finished;
                }
            }
            Phase::FindBar { t0, left } => {
                // A user opens the bar before typing: its first frames
                // (layout, the focused text field) are timed on their
                // own. Measured from the same open bar, find_ms and
                // find_regex_ms compare the searches alone (#371).
                if left > 0 {
                    d.phase = Phase::FindBar { t0, left: left - 1 };
                    return;
                }
                d.line = d.take_line().num("find_bar_ms", ms(t0.elapsed()));
                self.bench_find(d, false);
            }
            Phase::Find {
                t0,
                regex,
                frames,
                last,
                longest,
            } => {
                // The search starts in the frame that sets the query and
                // its result is taken in by a later frame. The longest
                // frame in between tells a stalled frame (a runner's
                // window server, #371) from a slow search.
                let now = Instant::now();
                let longest = longest.max(ms(now - last));
                if frames == 0 || self.find.searching() {
                    d.phase = Phase::Find {
                        t0,
                        regex,
                        frames: frames + 1,
                        last: now,
                        longest,
                    };
                    return;
                }
                if let Some(e) = &self.find.error {
                    let line = d.take_line().text("error", e);
                    finish(cfg, line, 2);
                }
                let key = if regex { "find_regex" } else { "find" };
                d.line = d
                    .take_line()
                    .num(&format!("{key}_ms"), ms(t0.elapsed()))
                    .int(
                        &format!("{key}_matches"),
                        self.find.matches.ranges.len() as u64,
                    )
                    .flag(&format!("{key}_truncated"), self.find.matches.truncated)
                    .int(&format!("{key}_frames"), u64::from(frames))
                    .num(&format!("{key}_frame_max_ms"), longest);
                if !regex && !cfg.regex.is_empty() {
                    self.bench_find(d, true);
                } else {
                    d.phase = Phase::Finished;
                }
            }
            Phase::Settle { left } => {
                if left > 0 {
                    d.phase = Phase::Settle { left: left - 1 };
                    return;
                }
                if cfg.scenario == Scenario::Type && !cfg.text.is_empty() && !self.words_ready() {
                    ctx.request_repaint();
                    return;
                }
                // Typing after a pause, with the syntax tree built (#600).
                if cfg.scenario == Scenario::Type && cfg.highlighted {
                    if !self.highlighted(self.ws.active().id) {
                        ctx.request_repaint();
                        return;
                    }
                    if let Some(t0) = d.opened.take() {
                        d.line = d.take_line().num("highlighted_ms", ms(t0.elapsed()));
                    }
                }
                let ed = self.editor();
                let head = ed.selections().primary().head;
                d.before = (
                    ed.document().len_chars(),
                    ed.document().rope().char_to_line(head),
                );
                // On Windows this measures the cycle rate (about 25 ms),
                // in a frame that is not timed.
                d.cpu = ThreadCpuClock::for_this_thread();
                d.phase = Phase::Steps { done: 0 };
            }
            Phase::Steps { done } => {
                // The last stepped frame is on screen once its frame_ms
                // has been noted.
                if done < cfg.steps || d.frame_ms.len() < d.ui_ms.len() {
                    return;
                }
                let ed = self.editor();
                let head = ed.selections().primary().head;
                let (len0, line0) = d.before;
                let line = step_times(
                    d.take_line().int("steps", done as u64),
                    &d.ui_ms,
                    d.cpu.map(|c| (c, d.ui_cpu_ms.as_slice())),
                    &d.frame_ms,
                );
                d.line = if cfg.scenario == Scenario::Type {
                    line.int(
                        "inserted",
                        ed.document().len_chars().saturating_sub(len0) as u64,
                    )
                    .int("list_open_steps", d.list_open)
                } else {
                    let now = ed.document().rope().char_to_line(head);
                    line.int("lines_per_step", SCROLL_LINES as u64)
                        .int("lines_moved", now.saturating_sub(line0) as u64)
                };
                d.phase = Phase::Finished;
            }
            Phase::Finished => {}
        }
        if matches!(d.phase, Phase::Finished) {
            let line = d.take_line().num("total_ms", ms(d.started.elapsed()));
            finish(cfg, line, 0);
        }
    }

    /// Type the query into the log viewer's filter field.
    fn bench_filter(&mut self, d: &mut Driver, regex: bool) {
        let Some(log) = self.active_log_mut() else {
            return;
        };
        log.query = if regex {
            d.cfg.regex.clone()
        } else {
            d.cfg.query.clone()
        };
        log.regex = regex;
        let t0 = Instant::now();
        log.set_query();
        d.phase = Phase::Filter { t0, regex };
    }

    /// Type the query into the find bar.
    fn bench_find(&mut self, d: &mut Driver, regex: bool) {
        self.find.query = Query {
            pattern: if regex {
                d.cfg.regex.clone()
            } else {
                d.cfg.query.clone()
            },
            regex,
            case_sensitive: false,
            whole_word: false,
        };
        let now = Instant::now();
        d.phase = Phase::Find {
            t0: now,
            regex,
            frames: 0,
            last: now,
            longest: 0.0,
        };
    }
}

/// The stepped frames' times: `ui_ms`, then `ui_cpu_ms` and the CPU
/// clock's rate when the UI thread's CPU clock was read, then `frame_ms`.
fn step_times(
    line: Line,
    ui_ms: &[f64],
    cpu: Option<(ThreadCpuClock, &[f64])>,
    frame_ms: &[f64],
) -> Line {
    let mut line = line.stats("ui_ms", ui_ms);
    if let Some((clock, ui_cpu_ms)) = cpu {
        // Ticks per µs: 1000 for a nanosecond clock, the measured cycle
        // rate in MHz on Windows.
        line = line
            .stats("ui_cpu_ms", ui_cpu_ms)
            .num("ui_cpu_clock_mhz", clock.ticks_per_ms() / 1000.0);
    }
    line.stats("frame_ms", frame_ms)
}

/// Write the results and exit with `code`.
fn finish(cfg: &Config, line: Line, code: i32) -> ! {
    let line = line.finish();
    if let Err(e) = benchprobe::append(&cfg.out, &line) {
        eprintln!("text3: could not write {}: {e}", cfg.out.display());
        std::process::exit(3);
    }
    std::process::exit(code);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The number after `"key":` in a results line, if the key is there.
    fn field(json: &str, key: &str) -> Option<f64> {
        let rest = &json[json.find(&format!("\"{key}\":"))? + key.len() + 3..];
        let end = rest.find([',', '}']).unwrap_or(rest.len());
        rest[..end].parse().ok()
    }

    #[test]
    fn step_times_carry_ui_cpu_time() {
        let clock = ThreadCpuClock::for_this_thread().expect("a thread CPU clock");
        let json = step_times(
            Line::new(Scenario::Scroll),
            &[2.0, 3.0, 12.0],
            Some((clock, &[1.5, 2.5, 2.8])),
            &[16.0, 17.0, 18.0],
        )
        .finish();
        assert_eq!(field(&json, "ui_ms_p95"), Some(12.0), "{json}");
        assert_eq!(field(&json, "ui_cpu_ms_p50"), Some(2.5), "{json}");
        assert_eq!(field(&json, "ui_cpu_ms_p95"), Some(2.8), "{json}");
        assert_eq!(field(&json, "ui_cpu_ms_max"), Some(2.8), "{json}");
        assert_eq!(field(&json, "frame_ms_p50"), Some(17.0), "{json}");
        let mhz = field(&json, "ui_cpu_clock_mhz").expect("a rate");
        assert!(mhz > 0.0, "{json}");
        // Nanoseconds: 1000 ticks per µs.
        #[cfg(not(windows))]
        assert_eq!(mhz, 1000.0);
    }

    #[test]
    fn step_times_without_a_cpu_clock_leave_it_out() {
        let json = step_times(Line::new(Scenario::Type), &[2.0], None, &[16.0]).finish();
        assert_eq!(field(&json, "ui_ms_p50"), Some(2.0), "{json}");
        assert_eq!(field(&json, "frame_ms_p50"), Some(16.0), "{json}");
        assert!(!json.contains("ui_cpu"), "{json}");
    }
}
