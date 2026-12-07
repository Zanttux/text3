//! Property (#749): a document's counts updated by counting only the lines
//! edits changed equal a full count of the edited text, for any sequence
//! of edits (line breaks of every kind, CRLF joined and split, combining
//! marks, emoji, CJK), several between two counts (multiple carets, keys
//! between frames), on short texts and on texts of many rope chunks.

#![allow(clippy::unwrap_used)]

use proptest::prelude::*;
use ropey::Rope;
use text3_core::stats::{changed_lines, document, update};
use text3_core::{LineEnding, LineEndingCounts};

#[derive(Debug, Clone)]
struct Op {
    a: usize,
    b: usize,
    text: String,
}

fn op() -> impl Strategy<Value = Op> {
    (
        any::<usize>(),
        any::<usize>(),
        "[a-z\\r\\n \u{301}é🙂漢\u{2028}\t]{0,6}",
    )
        .prop_map(|(a, b, text)| Op { a, b, text })
}

fn never() -> bool {
    false
}

proptest! {
    #[test]
    fn counting_changed_lines_matches_a_full_count(
        initial in "[a-z\\r\\n \u{301}é🙂漢\u{2028}]{0,60}",
        repeat in 1usize..400,
        ops in prop::collection::vec(op(), 1..20),
        per_count in 1usize..4,
    ) {
        let mut rope = Rope::from_str(&initial.repeat(repeat));
        let mut counts = document(&rope, &never).unwrap();
        for group in ops.chunks(per_count) {
            let mut after = rope.clone();
            let mut edits = Vec::new();
            for o in group {
                let len = after.len_chars();
                let (x, y) = (o.a % (len + 1), o.b % (len + 1));
                let (x, y) = (x.min(y), x.max(y));
                after.remove(x..y);
                after.insert(x, &o.text);
                edits.push((x..y, o.text.chars().count()));
            }
            let full = document(&after, &never).unwrap();
            let ch = changed_lines(&rope, &after, &edits, usize::MAX).unwrap();
            counts = update(counts, &rope, &after, &ch);
            prop_assert_eq!(counts, full);
            rope = after;
        }
    }
}

proptest! {
    /// #752: line-ending counts updated by the changed lines give the
    /// style a full scan gives (and the same counts as counting again).
    #[test]
    fn line_ending_counts_follow_edits(
        initial in "[a\\r\\n]{0,40}",
        repeat in 1usize..300,
        ops in prop::collection::vec(op(), 1..20),
        per_count in 1usize..4,
    ) {
        let mut rope = Rope::from_str(&initial.repeat(repeat));
        let mut counts = LineEndingCounts::of(rope.slice(..));
        prop_assert_eq!(counts.style(), LineEnding::detect_chunks(rope.chunks()));
        for group in ops.chunks(per_count) {
            let mut after = rope.clone();
            let mut edits = Vec::new();
            for o in group {
                let len = after.len_chars();
                let (x, y) = (o.a % (len + 1), o.b % (len + 1));
                let (x, y) = (x.min(y), x.max(y));
                after.remove(x..y);
                after.insert(x, &o.text);
                edits.push((x..y, o.text.chars().count()));
            }
            let ch = changed_lines(&rope, &after, &edits, usize::MAX).unwrap();
            counts = counts.update(&rope, &after, &ch);
            prop_assert_eq!(counts, LineEndingCounts::of(after.slice(..)));
            prop_assert_eq!(counts.style(), LineEnding::detect_chunks(after.chunks()));
            rope = after;
        }
    }
}
