//! Headless large-selection undo benchmark. Run with `cargo run --release
//! -p text3-core --example undo_large -- 1000000`.
use std::time::Instant;
use text3_core::{Document, Selection, Selections, lines};

fn main() {
    let lines: usize = std::env::args()
        .nth(1)
        .expect("line count")
        .parse()
        .expect("integer line count");
    let original = "x\n".repeat(lines);
    let mut doc = Document::from_saved_text(&original);
    let before = doc.revision();
    let selection = Selections::single(Selection::new(0, doc.len_chars()));
    let (tx, _) = lines::indent_lines(doc.rope(), &selection, "    ");
    let start = Instant::now();
    doc.apply(&tx).expect("valid indent transaction");
    let apply = start.elapsed();
    let positions: Vec<_> = (0..1000).map(|i| i * lines * 2 / 1000).collect();
    let start = Instant::now();
    let expected: Vec<_> = positions.iter().map(|&p| tx.map_pos(p)).collect();
    let individual_map = start.elapsed();
    let mut mapped = positions;
    let start = Instant::now();
    assert!(doc.map_since(before, &mut mapped));
    let bulk_map = start.elapsed();
    assert_eq!(mapped, expected);
    let start = Instant::now();
    let carets = doc.undo_carets().expect("undo entry");
    let undo = start.elapsed();
    assert_eq!(doc.text(), original);
    assert_eq!(carets.len(), lines);
    println!(
        "lines={lines} apply_ms={:.3} undo_ms={:.3} individual_map_ms={:.3} bulk_map_ms={:.3}",
        apply.as_secs_f64() * 1_000.0,
        undo.as_secs_f64() * 1_000.0,
        individual_map.as_secs_f64() * 1_000.0,
        bulk_map.as_secs_f64() * 1_000.0
    );
}
