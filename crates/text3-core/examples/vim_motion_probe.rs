//! Repeatable headless G2 probe for Vim motions on a long ASCII line.
//! For a main comparison, copy this file into the same path of a clean
//! `main` archive and build both with `cargo build --release -p text3-core
//! --example vim_motion_probe --locked`. Run the two executables in
//! alternating order on the same machine without concurrent builds.
//! The printed samples are nanoseconds per complete key sequence.

use ropey::Rope;
use std::hint::black_box;
use std::time::Instant;
use text3_core::vim::{Key, Vim};

fn run(name: &str, rope: &Rope, caret: usize, digits: &str, motion: char, iterations: usize) {
    let mut samples = Vec::new();
    for _ in 0..5 {
        let start = Instant::now();
        for _ in 0..iterations {
            let mut vim = Vim::new();
            for digit in digits.chars() {
                black_box(vim.feed(Key::ch(digit), rope, caret, "\n"));
            }
            black_box(vim.feed(Key::ch(motion), rope, caret, "\n"));
        }
        samples.push(start.elapsed().as_nanos() as f64 / iterations as f64);
    }
    samples.sort_by(|a, b| a.total_cmp(b));
    println!(
        "{name}: {:.0} ns/op; samples {:?}",
        samples[2],
        samples.iter().map(|n| n.round() as u64).collect::<Vec<_>>()
    );
}

fn main() {
    let line = "a".repeat(4096);
    let text = format!("{line}\n{line}\n{line}");
    let rope = Rope::from_str(&text);
    run("counted_right", &rope, 1024, "1000", 'l', 200);
    run("counted_left", &rope, 3072, "1000", 'h', 200);
    run("vertical_at_column", &rope, 1024, "", 'j', 200);
    run("vertical_counted", &rope, 1024, "2", 'j', 200);
}
