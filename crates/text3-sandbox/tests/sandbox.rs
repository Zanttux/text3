//! The limits of the sandbox, one probe module and test each (#1207).
#![allow(clippy::unwrap_used)]

use std::thread;
use std::time::{Duration, Instant};

use text3_sandbox::{Cancel, Context, Error, Limits, LineEnding, Outcome, Sandbox};

const UP: &str = include_str!("probes/up.wat");
const CONTEXT: &str = include_str!("probes/context.wat");
const LOOP: &str = include_str!("probes/loop.wat");
const ALLOC_LOOP: &str = include_str!("probes/alloc_loop.wat");
const FILL: &str = include_str!("probes/fill.wat");
const GROW: &str = include_str!("probes/grow.wat");
const RECURSION: &str = include_str!("probes/recursion.wat");
const IMPORT: &str = include_str!("probes/import.wat");
const START: &str = include_str!("probes/start.wat");
const MESSAGE: &str = include_str!("probes/message.wat");
const COUNTER: &str = include_str!("probes/counter.wat");

/// Small enough that a test ends at once on a slow machine; the wall clock
/// is long, so that only the test of it ends there.
fn small() -> Limits {
    Limits {
        memory_bytes: 4 << 20,
        input_bytes: 1 << 16,
        output_bytes: 1 << 17,
        fuel: 2_000_000,
        time: Duration::from_secs(60),
        ..Limits::default()
    }
}

fn wasm(text: &str) -> Vec<u8> {
    wat::parse_str(text).unwrap()
}

fn load(text: &str, limits: Limits) -> Result<Sandbox, Error> {
    Sandbox::load(&wasm(text), limits)
}

fn context() -> Context<'static> {
    Context {
        language: "rust",
        line_ending: LineEnding::CrLf,
        tab_width: 4,
    }
}

fn call(sandbox: &Sandbox, input: &str) -> Result<Outcome, Error> {
    sandbox.run(1, input, &context(), &Cancel::new())
}

fn run(text: &str, limits: Limits) -> Result<Outcome, Error> {
    call(&load(text, limits)?, "abc")
}

/// A module whose `run` is `body`, with `items` beside it.
fn with_run(items: &str, body: &str) -> String {
    format!(
        r#"(module
          (memory (export "memory") 1)
          (global $next (mut i32) (i32.const 1024))
          (func (export "alloc") (param $len i32) (result i32)
            (local $at i32)
            (local.set $at (global.get $next))
            (global.set $next (i32.add (local.get $at) (local.get $len)))
            (local.get $at))
          {items}
          (func (export "run") (param i32 i32 i32 i32 i32) (result i64) {body}))"#
    )
}

/// `run` returns this address and length, after `body`.
fn returning(items: &str, address: u32, len: u32) -> String {
    let packed = (u64::from(address) << 32 | u64::from(len)) as i64;
    with_run(items, &format!("(i64.const {packed})"))
}

#[test]
fn a_command_gives_the_new_text_and_keeps_other_bytes() {
    let sandbox = load(UP, small()).unwrap();
    assert_eq!(
        call(&sandbox, "abc é\r\nx\t🐈"),
        Ok(Outcome::Text("ABC é\r\nX\t🐈".into()))
    );
    assert_eq!(call(&sandbox, ""), Ok(Outcome::Text(String::new())));
}

#[test]
fn the_module_gets_the_command_and_the_context() {
    let sandbox = load(CONTEXT, small()).unwrap();
    let outcome = sandbox.run(7, "abc", &context(), &Cancel::new());
    assert_eq!(
        outcome,
        Ok(Outcome::Text(
            "7language=rust\nline_ending=crlf\ntab_width=4\n".into()
        ))
    );
}

#[test]
fn a_language_name_cannot_add_a_context_line() {
    let sandbox = load(CONTEXT, small()).unwrap();
    let context = Context {
        language: "a\ntab_width=99",
        line_ending: LineEnding::Lf,
        tab_width: 2,
    };
    assert_eq!(
        sandbox.run(0, "", &context, &Cancel::new()),
        Ok(Outcome::Text(
            "0language=atab_width=99\nline_ending=lf\ntab_width=2\n".into()
        ))
    );
}

#[test]
fn every_call_gets_a_fresh_instance() {
    let sandbox = load(COUNTER, small()).unwrap();
    for _ in 0..3 {
        assert_eq!(call(&sandbox, "x"), Ok(Outcome::Text("1".into())));
    }
}

#[test]
fn an_error_message_loses_control_and_bidirectional_characters() {
    assert_eq!(
        run(MESSAGE, small()),
        Ok(Outcome::Message("bad input [31m evil!".into()))
    );
}

#[test]
fn an_error_message_is_capped() {
    let limits = Limits {
        message_chars: 5,
        ..small()
    };
    assert_eq!(run(MESSAGE, limits), Ok(Outcome::Message("bad i".into())));
    // Cut inside a character of the module's bytes: still a message.
    let long = with_run(
        r#"(data (i32.const 0) "\01a\c3\a9\c3\a9\c3\a9\c3\a9\c3\a9\c3\a9\c3\a9")"#,
        "(i64.const 16)",
    );
    let limits = Limits {
        message_chars: 2,
        ..small()
    };
    assert_eq!(run(&long, limits), Ok(Outcome::Message("aé".into())));
}

#[test]
fn an_endless_loop_runs_out_of_fuel() {
    assert_eq!(run(LOOP, small()), Err(Error::OutOfFuel));
    assert_eq!(run(ALLOC_LOOP, small()), Err(Error::OutOfFuel));
}

/// The least fuel a call needs whose `alloc` (called twice) and `run` count
/// down from these numbers.
fn least_fuel(alloc: u32, run_count: u32) -> u64 {
    let count = |n: u32| {
        format!(
            "(local $n i32) (local.set $n (i32.const {n}))
             (block $end (loop $again (br_if $end (i32.eqz (local.get $n)))
               (local.set $n (i32.sub (local.get $n) (i32.const 1))) (br $again)))"
        )
    };
    let module = wasm(&format!(
        r#"(module (memory (export "memory") 1) (global $at (mut i32) (i32.const 64))
        (func (export "alloc") (param i32) (result i32) {}
          (global.set $at (i32.add (global.get $at) (i32.const 1024))) (global.get $at))
        (func (export "run") (param i32 i32 i32 i32 i32) (result i64) {} (i64.const 1)))"#,
        count(alloc),
        count(run_count)
    ));
    let enough = |fuel| {
        let limits = Limits { fuel, ..small() };
        match call(&Sandbox::load(&module, limits).unwrap(), "abc") {
            Ok(_) => true,
            Err(Error::OutOfFuel) => false,
            other => panic!("{other:?}"),
        }
    };
    let (mut low, mut high) = (0, 1 << 24);
    assert!(enough(high));
    while high - low > 1 {
        let middle = (low + high) / 2;
        if enough(middle) {
            high = middle;
        } else {
            low = middle;
        }
    }
    high
}

#[test]
fn alloc_and_run_share_one_budget() {
    let (n, none) = (20_000, 0);
    let alone = least_fuel(n, none) + least_fuel(none, n);
    // Fuel is given in slices: a few are lost at the end of each call.
    assert!(least_fuel(n, n) + 8 * 1024 > alone);
    assert!(least_fuel(none, n) > 16 * 1024);
}

#[test]
fn an_endless_loop_ends_at_the_wall_clock() {
    let limits = Limits {
        fuel: u64::MAX,
        time: Duration::from_millis(50),
        ..small()
    };
    for probe in [LOOP, ALLOC_LOOP, FILL] {
        assert_eq!(run(probe, limits.clone()), Err(Error::Timeout));
    }
}

#[test]
fn another_thread_cancels_a_running_call() {
    let limits = Limits {
        fuel: u64::MAX,
        time: Duration::from_secs(60),
        memory_bytes: 16 << 20,
        ..small()
    };
    // FILL: one instruction with much work must not put Cancel off.
    for probe in [LOOP, ALLOC_LOOP, FILL] {
        let sandbox = load(probe, limits.clone()).unwrap();
        let cancel = Cancel::new();
        let other = cancel.clone();
        let asked = thread::spawn(move || {
            thread::sleep(Duration::from_millis(30));
            other.cancel();
            Instant::now()
        });
        let outcome = sandbox.run(0, "abc", &context(), &cancel);
        let ended = Instant::now();
        assert_eq!(outcome, Err(Error::Cancelled));
        // Far more than it takes, far less than the wall clock limit.
        assert!(ended - asked.join().unwrap() < Duration::from_secs(20));
    }
}

#[test]
fn a_cancelled_token_stops_a_call_before_it_starts() {
    let cancel = Cancel::new();
    cancel.cancel();
    let sandbox = load(UP, small()).unwrap();
    assert_eq!(
        sandbox.run(0, "abc", &context(), &cancel),
        Err(Error::Cancelled)
    );
}

#[test]
fn memory_growth_stops_at_the_ceiling() {
    let limits = Limits {
        memory_bytes: 3 << 20,
        ..small()
    };
    // 1 page, then 16 at a time, at most 48 pages: 33, so "2".
    assert_eq!(run(GROW, limits), Ok(Outcome::Text("2".into())));
}

#[test]
fn memory_declared_above_the_ceiling_is_refused_at_load() {
    let module = r#"(module (memory (export "memory") 65536)
        (func (export "alloc") (param i32) (result i32) (i32.const 0))
        (func (export "run") (param i32 i32 i32 i32 i32) (result i64) (i64.const 0)))"#;
    assert_eq!(
        load(module, small()).unwrap_err(),
        Error::TooComplex("memory")
    );
}

#[test]
fn tables_cannot_take_memory_at_load() {
    let big = with_run("(table 100001 funcref)", "(i64.const 0)");
    assert_eq!(load(&big, small()).unwrap_err(), Error::TooComplex("table"));
    let many = with_run("(table 1 funcref) (table 1 funcref)", "(i64.const 0)");
    assert_eq!(
        load(&many, small()).unwrap_err(),
        Error::TooComplex("tables")
    );
}

#[test]
fn a_table_cannot_grow_past_the_limit() {
    let module = with_run(
        "(table $t 1 funcref)",
        r#"(i32.store8 (i32.const 0) (i32.const 0))
           (i32.store8 (i32.const 1)
             (select (i32.const 110) (i32.const 121)
               (i32.eq (table.grow $t (ref.null func) (i32.const 100)) (i32.const -1))))
           (i64.const 2)"#,
    );
    let limits = Limits {
        table_elements: 50,
        ..small()
    };
    assert_eq!(run(&module, limits), Ok(Outcome::Text("n".into())));
}

#[test]
fn endless_recursion_ends() {
    assert_eq!(run(RECURSION, small()), Err(Error::StackOverflow));
    // Frames with many locals fill the value stack before the call depth.
    let locals = "i64 ".repeat(4000);
    let wide = with_run(
        &format!("(func $down (local {locals}) (call $down))"),
        "(call $down) (i64.const 0)",
    );
    assert_eq!(run(&wide, small()), Err(Error::StackOverflow));
}

#[test]
fn input_over_the_limit_is_not_run() {
    let limits = Limits {
        input_bytes: 2,
        ..small()
    };
    assert_eq!(run(UP, limits), Err(Error::InputTooLarge));
}

#[test]
fn output_over_the_limit_is_refused() {
    let limits = Limits {
        output_bytes: 2,
        ..small()
    };
    assert_eq!(run(UP, limits), Err(Error::OutputTooLarge));
    // Relative to the input: 3 bytes in, at most 3 * 2 + 10 out.
    let limits = Limits {
        output_per_input: 2,
        output_extra: 10,
        ..small()
    };
    let at = returning("", 0, 17);
    assert!(run(&at, limits.clone()).is_ok());
    let over = returning("", 0, 18);
    assert_eq!(run(&over, limits), Err(Error::OutputTooLarge));
}

#[test]
fn a_module_over_the_size_limit_is_refused() {
    let limits = Limits {
        module_bytes: 10,
        ..small()
    };
    assert_eq!(load(UP, limits).unwrap_err(), Error::ModuleTooLarge);
}

#[test]
fn alloc_outside_memory_is_refused() {
    for address in ["-1", "65536", "65534", "0x7fffffff"] {
        let module = format!(
            r#"(module (memory (export "memory") 1)
              (func (export "alloc") (param i32) (result i32) (i32.const {address}))
              (func (export "run") (param i32 i32 i32 i32 i32) (result i64) (i64.const 0)))"#
        );
        assert_eq!(run(&module, small()), Err(Error::BadAddress), "{address}");
    }
}

#[test]
fn one_address_for_the_text_and_the_context_is_refused() {
    let module = r#"(module (memory (export "memory") 1)
        (func (export "alloc") (param i32) (result i32) (i32.const 16))
        (func (export "run") (param i32 i32 i32 i32 i32) (result i64) (i64.const 0)))"#;
    assert_eq!(run(module, small()), Err(Error::BadAddress));
}

#[test]
fn a_result_outside_memory_is_refused() {
    for (address, len) in [
        (65536, 1),
        (65535, 2),
        (0, 65537),
        (u32::MAX, u32::MAX),
        (u32::MAX, 2),
    ] {
        let limits = Limits {
            output_bytes: usize::MAX,
            output_extra: usize::MAX,
            ..small()
        };
        let module = returning("", address, len);
        assert_eq!(
            run(&module, limits),
            Err(Error::BadAddress),
            "{address} {len}"
        );
    }
    // The last byte of memory is inside it.
    let last = returning("", 65535, 1);
    assert_eq!(run(&last, small()), Ok(Outcome::Text(String::new())));
}

#[test]
fn an_empty_result_and_an_unknown_first_byte_are_refused() {
    let empty = returning("", 0, 0);
    assert_eq!(run(&empty, small()), Err(Error::BadOutput));
    let unknown = returning(r#"(data (i32.const 0) "\02x")"#, 0, 2);
    assert_eq!(run(&unknown, small()), Err(Error::BadOutput));
}

#[test]
fn text_and_messages_that_are_not_utf8_are_refused() {
    for first in [r"\00", r"\01"] {
        let data = format!(r#"(data (i32.const 0) "{first}a\ffz")"#);
        let module = returning(&data, 0, 4);
        assert_eq!(run(&module, small()), Err(Error::InvalidUtf8));
    }
}

#[test]
fn a_trap_is_an_error() {
    for body in [
        "unreachable",
        "(drop (i32.div_u (i32.const 1) (i32.const 0))) (i64.const 0)",
        "(i32.store (i32.const 65535) (i32.const 0)) (i64.const 0)",
    ] {
        let outcome = run(&with_run("", body), small());
        assert!(matches!(outcome, Err(Error::Trap(_))), "{outcome:?}");
    }
}

#[test]
fn missing_exports_are_refused_at_load() {
    let memory = r#"(memory (export "memory") 1)"#;
    let alloc = r#"(func (export "alloc") (param i32) (result i32) (i32.const 0))"#;
    let run = r#"(func (export "run") (param i32 i32 i32 i32 i32) (result i64) (i64.const 0))"#;
    for (module, name) in [
        (format!("(module {alloc} {run})"), "memory"),
        (format!("(module {memory} {run})"), "alloc"),
        (format!("(module {memory} {alloc})"), "run"),
    ] {
        assert_eq!(
            load(&module, small()).unwrap_err(),
            Error::MissingExport(name)
        );
    }
}

#[test]
fn mistyped_exports_are_refused_at_load() {
    let memory = r#"(memory (export "memory") 1)"#;
    let alloc = r#"(func (export "alloc") (param i32) (result i32) (i32.const 0))"#;
    let run = r#"(func (export "run") (param i32 i32 i32 i32 i32) (result i64) (i64.const 0))"#;
    for (module, name) in [
        (
            format!(r#"(module (func (export "memory")) {alloc} {run})"#),
            "memory",
        ),
        (
            format!(
                r#"(module {memory} (func (export "alloc") (param i64) (result i32) (i32.const 0)) {run})"#
            ),
            "alloc",
        ),
        (
            format!(
                r#"(module {memory} {alloc} (func (export "run") (param i32 i32) (result i32) (i32.const 0)))"#
            ),
            "run",
        ),
        (
            format!(r#"(module {memory} {alloc} (global (export "run") i32 (i32.const 0)))"#),
            "run",
        ),
    ] {
        assert_eq!(
            load(&module, small()).unwrap_err(),
            Error::WrongExport(name)
        );
    }
}

#[test]
fn a_start_function_is_refused() {
    assert_eq!(load(START, small()).unwrap_err(), Error::StartFunction);
}

#[test]
fn any_import_is_refused() {
    assert_eq!(
        load(IMPORT, small()).unwrap_err(),
        Error::Import("wasi_snapshot_preview1.fd_write".into())
    );
    for import in [
        r#"(import "env" "memory" (memory 1))"#,
        r#"(import "env" "g" (global i32))"#,
        r#"(import "env" "t" (table 1 funcref))"#,
    ] {
        let module = format!("(module {import})");
        assert!(matches!(load(&module, small()), Err(Error::Import(_))));
    }
    // The name in the error is the module's own text: cleaned.
    let odd = r#"(module (import "a\e2\80\aeb" "c\n" (func)))"#;
    assert_eq!(
        load(odd, small()).unwrap_err(),
        Error::Import("ab.c ".into())
    );
}

#[test]
fn features_beyond_the_supported_set_are_refused() {
    for module in [
        "(module (memory i64 1))",
        "(module (memory 1) (memory 1))",
        "(module (type (array i8)))",
        "(module (tag))",
        "(module (func $f (return_call $f)))",
        "(module (memory 1 1 shared))",
        "(component)",
    ] {
        let outcome = load(module, small());
        assert!(matches!(outcome, Err(Error::Invalid(_))), "{module}");
    }
}

#[test]
fn too_much_of_anything_is_refused_at_load() {
    let limits = Limits {
        items: 3,
        functions: 4,
        locals: 8,
        nesting: 5,
        branch_targets: 4,
        params: 6,
        results: 2,
        operands: 9,
        ..small()
    };
    let what = |items: &str, body: &str| load(&with_run(items, body), limits.clone()).err();
    let ok = "(i64.const 0)";
    assert_eq!(what("", ok), None);
    let too = |name| Some(Error::TooComplex(name));
    assert_eq!(what(&"(func)".repeat(3), ok), too("functions"));
    assert_eq!(
        what(
            "(type (func)) (type (func (param f32))) (type (func (param f64)))",
            ok
        ),
        too("types")
    );
    assert_eq!(
        what(&"(global i32 (i32.const 0))".repeat(3), ok),
        too("globals")
    );
    assert_eq!(
        what(r#"(data "a") (data "b") (data "c") (data "d")"#, ok),
        too("data segments")
    );
    assert_eq!(what(&"(elem func)".repeat(4), ok), too("element segments"));
    assert_eq!(
        what(
            r#"(global $g (export "g") i32 (i32.const 0)) (export "h" (global $g))"#,
            ok
        ),
        too("exports")
    );
    assert_eq!(
        what("(func (local i32 i32 i32 i32 i32 i32 i32 i32 i32))", ok),
        too("locals")
    );
    let nested = format!("{}{} (i64.const 0)", "block ".repeat(6), "end ".repeat(6));
    assert_eq!(what("", &nested), too("nesting"));
    assert_eq!(
        what(
            "",
            "(block (br_table 0 0 0 0 0 0 (i32.const 0))) (i64.const 0)"
        ),
        too("branch table")
    );
    let pile = format!(
        "{}{} (i64.const 0)",
        "(i32.const 0) ".repeat(10),
        "drop ".repeat(10)
    );
    assert_eq!(what("", &pile), too("operands"));
    assert_eq!(
        what("(func (param i32 i32 i32 i32 i32 i32 i32))", ok),
        too("parameters")
    );
    assert_eq!(
        what(
            "(func (result i32 i32 i32) (i32.const 0) (i32.const 0) (i32.const 0))",
            ok
        ),
        too("results")
    );
}

#[test]
fn a_locals_count_of_billions_is_refused() {
    // (module (func (local i32 × 0xffff_ffff))): a few bytes, no text form.
    let bytes = [
        0, 0x61, 0x73, 0x6d, 1, 0, 0, 0, // header
        1, 4, 1, 0x60, 0, 0, // type () -> ()
        3, 2, 1, 0, // one function
        10, 10, 1, 8, 1, 0xff, 0xff, 0xff, 0xff, 0x0f, 0x7f, 0x0b, // code
    ];
    assert_eq!(
        Sandbox::load(&bytes, small()).unwrap_err(),
        Error::TooComplex("locals")
    );
}

/// Parsing, checking, instantiating and running use a fixed amount of the
/// native stack, whatever the module nests or recurses: a stack overflow
/// would end the whole process.
#[test]
fn a_small_native_stack_is_enough() {
    let done = thread::Builder::new()
        .stack_size(512 << 10)
        .spawn(|| {
            let deep = format!(
                "{}{} (i64.const 0)",
                "block ".repeat(100_000),
                "end ".repeat(100_000)
            );
            let limits = Limits {
                nesting: usize::MAX,
                ..small()
            };
            assert!(load(&with_run("", &deep), limits).is_ok());
            let limits = Limits {
                call_depth: 100_000,
                ..small()
            };
            assert_eq!(run(RECURSION, limits), Err(Error::StackOverflow));
        })
        .unwrap()
        .join();
    assert!(done.is_ok());
}

#[test]
fn a_loaded_module_can_move_to_a_worker_thread() {
    fn check<T: Send + Sync>() {}
    check::<Sandbox>();
    check::<Cancel>();
    check::<Error>();
}

#[test]
fn a_call_can_be_given_what_is_left_of_a_shared_budget() {
    let sandbox = load(UP, small()).unwrap();
    let text = "a".repeat(2_000);
    let run = |limits: &Limits| sandbox.run_within(1, &text, &context(), &Cancel::new(), limits);
    let (outcome, used) = run(&small()).unwrap();
    assert_eq!(outcome, Outcome::Text("A".repeat(2_000)));
    assert!(used > 0 && used < small().fuel, "{used}");
    // What one call used is enough for it again, and half is not.
    let fuel = |fuel| Limits { fuel, ..small() };
    assert!(run(&fuel(used)).is_ok());
    assert_eq!(run(&fuel(used / 2)).unwrap_err(), Error::OutOfFuel);
    let limits = Limits {
        output_bytes: 100,
        ..small()
    };
    assert_eq!(run(&limits).unwrap_err(), Error::OutputTooLarge);
    let limits = Limits {
        time: Duration::ZERO,
        ..small()
    };
    assert_eq!(run(&limits).unwrap_err(), Error::Timeout);
}
