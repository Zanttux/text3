#![allow(clippy::unwrap_used)]
use super::*;
use std::time::{Duration, Instant};

const UP: &str = include_str!("../../text3-sandbox/tests/probes/up.wat");
const LOOP: &str = include_str!("../../text3-sandbox/tests/probes/loop.wat");
const RECURSION: &str = include_str!("../../text3-sandbox/tests/probes/recursion.wat");
const CONTEXT: &str = include_str!("../../text3-sandbox/tests/probes/context.wat");

/// A module whose every command gives `bytes`: the kind and the text.
fn giving(bytes: &str) -> String {
    let data: String = bytes.bytes().map(|b| format!("\\{b:02x}")).collect();
    format!(
        r#"(module
          (memory (export "memory") 2)
          (data (i32.const 0) "{data}")
          (global $next (mut i32) (i32.const 4096))
          (func (export "alloc") (param $len i32) (result i32)
            (local $at i32)
            (local.set $at (global.get $next))
            (global.set $next (i32.add (local.get $at) (local.get $len)))
            (local.get $at))
          (func (export "run") (param i32 i32 i32 i32 i32) (result i64)
            (i64.const {})))"#,
        bytes.len()
    )
}

struct Fixture {
    dir: tempfile::TempDir,
    engines: Arc<AtomicUsize>,
}

impl Fixture {
    fn new(wat: &str) -> Self {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join("code")).unwrap();
        std::fs::write(dir.path().join(MANIFEST), "format = 1\n").unwrap();
        std::fs::write(dir.path().join(MODULE), wat::parse_str(wat).unwrap()).unwrap();
        Fixture {
            dir,
            engines: Arc::default(),
        }
    }

    fn request(&self, inputs: &[&str]) -> Request {
        Request {
            listed: Listed::look(self.dir.path()).unwrap(),
            command: 3,
            inputs: inputs.iter().map(|s| (*s).to_owned()).collect(),
            halves: vec![(false, false); inputs.len()],
            whole: false,
            language: "rust".to_owned(),
            ending: Some("\n"),
            tab_width: 4,
            preview_lines: 10,
            limits: limits(),
            engines: self.engines.clone(),
        }
    }
}

fn ran(request: Request) -> Result<Done, Failure> {
    let job = Job::start(request);
    let end = Instant::now() + Duration::from_secs(120);
    loop {
        if let Some(r) = job.poll() {
            return r;
        }
        assert!(Instant::now() < end, "no result");
        std::thread::sleep(Duration::from_millis(1));
    }
}

fn after(request: Request) -> Vec<String> {
    ran(request).unwrap().after
}

#[test]
fn each_selection_is_a_call_and_empty_ones_stay() {
    let f = Fixture::new(UP);
    assert_eq!(after(f.request(&["abc", "", "é x"])), ["ABC", "", "é X"]);
    assert_eq!(f.engines.load(Ordering::Relaxed), 1, "one load for all");
}

#[test]
fn the_module_is_told_the_command_and_three_facts() {
    let f = Fixture::new(CONTEXT);
    let mut r = f.request(&["a"]);
    r.ending = Some("\r\n");
    assert_eq!(
        after(r),
        ["3language=rust\r\nline_ending=crlf\r\ntab_width=4\r\n"]
    );
    // A mixed document: nothing is converted, and `lf` is what is said.
    let mut r = f.request(&["a"]);
    r.ending = None;
    assert_eq!(after(r), ["3language=rust\nline_ending=lf\ntab_width=4\n"]);
}

#[test]
fn line_breaks_become_the_documents_one_and_a_mix_is_left() {
    let f = Fixture::new(&giving("\0a\nb\r\nc\rd"));
    for (ending, want) in [
        (Some("\n"), "a\nb\nc\nd"),
        (Some("\r\n"), "a\r\nb\r\nc\r\nd"),
        (Some("\r"), "a\rb\rc\rd"),
        (None, "a\nb\r\nc\rd"),
    ] {
        let mut r = f.request(&["x"]);
        r.ending = ending;
        assert_eq!(after(r), [want], "{ending:?}");
    }
}

#[test]
fn half_a_crlf_at_the_edge_of_a_selection_is_not_the_commands() {
    let f = Fixture::new(UP);
    let mut r = f.request(&["\nab\r", "\n", "cd\r"]);
    r.halves = vec![(true, true), (true, false), (false, true)];
    r.ending = Some("\r\n");
    assert_eq!(after(r), ["\nAB\r", "\n", "CD\r"]);
    // The command never sees them.
    let f = Fixture::new(&giving("\0"));
    let mut r = f.request(&["\nab\r"]);
    r.halves = vec![(true, true)];
    assert_eq!(after(r), ["\n\r"]);
}

#[test]
fn halves_are_found_where_a_range_cuts_a_crlf() {
    let rope = ropey::Rope::from_str("a\r\nb\r\n");
    let at = |r: std::ops::Range<usize>| halves(&rope, &[r])[0];
    assert_eq!(at(0..2), (false, true));
    assert_eq!(at(2..3), (true, false));
    assert_eq!(at(2..5), (true, true));
    assert_eq!(at(0..3), (false, false));
    assert_eq!(at(2..2), (false, false));
    assert_eq!(at(0..6), (false, false));
}

#[test]
fn an_empty_result_is_marked_and_previewed() {
    let f = Fixture::new(&giving("\0"));
    let done = ran(f.request(&["abc"])).unwrap();
    assert!(done.preview);
    assert_eq!(done.after, [""]);
    assert_eq!(done.lines, [(0, "abc".to_owned(), String::new())]);
    // A small result is applied without one; the whole document is not.
    let f = Fixture::new(UP);
    assert!(!ran(f.request(&["abc"])).unwrap().preview);
    let mut r = f.request(&["a\rb"]);
    r.whole = true;
    r.ending = Some("\r");
    let done = ran(r).unwrap();
    assert!(done.preview);
    assert_eq!(
        done.lines.len(),
        2,
        "CR alone breaks lines: {:?}",
        done.lines
    );
    let big = "a".repeat(recipes::PREVIEW_BYTES + 1);
    assert!(ran(f.request(&[&big])).unwrap().preview);
}

#[test]
fn the_modules_message_is_cleaned_and_capped() {
    let f = Fixture::new(&giving(&format!("\u{1}no\u{202e}pe {}", "x".repeat(300))));
    let Err(Failure::Message(m)) = ran(f.request(&["a"])) else {
        panic!("no message");
    };
    assert!(m.starts_with("nope x"), "{m}");
    assert_eq!(m.chars().count(), MESSAGE_CHARS);
}

#[test]
fn one_selection_that_fails_fails_them_all() {
    let picky = r#"(module
      (memory (export "memory") 1)
      (global $next (mut i32) (i32.const 1024))
      (func (export "alloc") (param $len i32) (result i32)
        (local $at i32)
        (local.set $at (global.get $next))
        (global.set $next (i32.add (local.get $at) (local.get $len)))
        (local.get $at))
      (func (export "run") (param i32) (param $in i32) (param $len i32) (param i32 i32) (result i64)
        (if (i32.eq (i32.load8_u (local.get $in)) (i32.const 33))
          (then unreachable))
        (i32.store8 (i32.const 8192) (i32.const 0))
        (memory.copy (i32.const 8193) (local.get $in) (local.get $len))
        (i64.or (i64.shl (i64.const 8192) (i64.const 32))
          (i64.extend_i32_u (i32.add (local.get $len) (i32.const 1))))))"#;
    let f = Fixture::new(picky);
    assert_eq!(after(f.request(&["a", "b"])), ["a", "b"]);
    assert_eq!(ran(f.request(&["a", "!"])), Err(Failure::Code));
}

#[test]
fn one_budget_of_input_result_fuel_and_time_for_all_selections() {
    let f = Fixture::new(UP);
    let two = ["a".repeat(100), "b".repeat(100)];
    let two = [two[0].as_str(), two[1].as_str()];
    let run = |limits: Limits, inputs: &[&str]| {
        let mut r = f.request(inputs);
        r.limits = limits;
        ran(r)
    };
    let input = Limits {
        input_bytes: 150,
        ..limits()
    };
    assert!(run(input.clone(), &two[..1]).is_ok());
    let before = f.engines.load(Ordering::Relaxed);
    assert_eq!(run(input, &two), Err(Failure::Input(150)));
    assert_eq!(f.engines.load(Ordering::Relaxed), before, "not even loaded");
    let result = Limits {
        output_bytes: 150,
        ..limits()
    };
    assert!(run(result.clone(), &two[..1]).is_ok());
    assert_eq!(run(result, &two), Err(Failure::Result));
    // Fuel for one and a half of what one takes.
    let long = ["a".repeat(10_000), "b".repeat(10_000)];
    let context = Context {
        language: "rust",
        line_ending: LineEnding::Lf,
        tab_width: 4,
    };
    let up = Sandbox::load(&wat::parse_str(UP).unwrap(), limits()).unwrap();
    let (_, used) = up
        .run_within(3, &long[0], &context, &Cancel::new(), &limits())
        .unwrap();
    let fuel = Limits {
        fuel: used + used / 2,
        ..limits()
    };
    assert!(run(fuel.clone(), &[&long[0]]).is_ok());
    assert_eq!(
        run(fuel, &[&long[0], &long[1]]).map(|_| ()),
        Err(Failure::Limit)
    );
    let time = Limits {
        time: Duration::ZERO,
        ..limits()
    };
    assert_eq!(run(time, &two), Err(Failure::Limit));
}

#[test]
fn a_result_made_longer_by_crlf_counts_as_that_long() {
    let f = Fixture::new(&giving("\0\n\n\n\n"));
    let mut r = f.request(&["a"]);
    r.ending = Some("\r\n");
    r.limits.output_bytes = 6;
    assert_eq!(ran(r), Err(Failure::Result));
}

#[test]
fn a_module_that_cannot_run_is_said_and_endless_recursion_is_a_limit() {
    let f = Fixture::new(UP);
    std::fs::write(f.dir.path().join(MODULE), b"\0asm\x01\0\0\0junk").unwrap();
    assert_eq!(ran(f.request(&["a"])), Err(Failure::Code));
    let f = Fixture::new(RECURSION);
    assert_eq!(ran(f.request(&["a"])), Err(Failure::Limit));
}

#[test]
fn a_module_or_manifest_changed_since_the_listing_is_refused() {
    for file in [MODULE, MANIFEST] {
        let f = Fixture::new(UP);
        let request = f.request(&["a"]);
        let path = f.dir.path().join(file);
        let mut bytes = std::fs::read(&path).unwrap();
        bytes.push(b'\n');
        std::fs::write(&path, bytes).unwrap();
        assert_eq!(ran(request), Err(Failure::Changed), "{file}");
        assert_eq!(f.engines.load(Ordering::Relaxed), 0, "{file}");
    }
    let f = Fixture::new(UP);
    let request = f.request(&["a"]);
    std::fs::remove_file(f.dir.path().join(MODULE)).unwrap();
    assert_eq!(ran(request), Err(Failure::Changed));
}

#[cfg(unix)]
#[test]
fn a_module_swapped_for_a_link_is_not_followed() {
    let f = Fixture::new(UP);
    let request = f.request(&["a"]);
    let path = f.dir.path().join(MODULE);
    let kept = f.dir.path().join("kept.wasm");
    std::fs::rename(&path, &kept).unwrap();
    std::os::unix::fs::symlink(&kept, &path).unwrap();
    assert_eq!(ran(request), Err(Failure::Changed));
}

#[test]
fn a_cancelled_run_answers_at_once_and_drops_the_late_result() {
    let f = Fixture::new(LOOP);
    let mut r = f.request(&["a"]);
    r.limits.fuel = u64::MAX;
    r.limits.time = Duration::from_secs(600);
    let job = Job::start(r);
    job.cancel();
    assert_eq!(job.poll(), Some(Err(Failure::Cancelled)));
    // Also while the worker cannot look at Cancel, as when it loads.
    let (go, wait) = std::sync::mpsc::channel::<()>();
    let job = Job::on_thread(move |_| {
        let _ = wait.recv();
        Ok(Done::default())
    });
    assert_eq!(job.poll(), None);
    job.cancel();
    assert_eq!(job.poll(), Some(Err(Failure::Cancelled)));
    drop(go);
}

#[test]
fn a_panic_ends_the_run_not_the_program() {
    let job = Job::on_thread(|_| panic!("engine"));
    let end = Instant::now() + Duration::from_secs(60);
    let result = loop {
        if let Some(r) = job.poll() {
            break r;
        }
        assert!(Instant::now() < end);
        std::thread::sleep(Duration::from_millis(1));
    };
    assert_eq!(result, Err(Failure::Code));
}

/// The counter above tells the whole story only while this module is the
/// one place that loads a module.
#[test]
fn nothing_else_loads_a_module() {
    fn scan(dir: &Path, found: &mut Vec<String>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                scan(&path, found);
                continue;
            }
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            let code = std::fs::read_to_string(&path).unwrap_or_default();
            if !name.ends_with("_tests.rs") && code.contains("Sandbox::load") {
                found.push(name);
            }
        }
    }
    let mut found = Vec::new();
    scan(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut found,
    );
    assert_eq!(found, ["extcode.rs"]);
}

/// Up to 16 MB of text is not copied again to hand it back.
#[test]
fn the_texts_given_come_back_without_a_copy() {
    let f = Fixture::new(UP);
    let request = f.request(&["abc"]);
    let at = request.inputs[0].as_ptr();
    let done = ran(request).unwrap();
    assert_eq!(done.inputs, ["abc"]);
    assert_eq!(done.inputs[0].as_ptr(), at);
}
