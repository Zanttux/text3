//! UI-independent document model.
//!
//! A [`Document`] owns a rope buffer and an undo history. Every mutation goes
//! through a [`Transaction`], which records enough information to be inverted
//! exactly. Positions are expressed in Unicode scalar values (`char`
//! indices); callers convert to bytes or graphemes explicitly.

mod document;
pub mod folding;
pub mod grapheme;
pub mod indent;
pub mod lines;
pub mod markdown_edit;
pub mod print;
pub mod search;
pub mod selection;
pub mod stats;
mod transaction;
pub mod words;
pub mod wrap;

pub use document::{
    Document, LineEnding, LineEndingCounter, LineEndingCounts, LineEndingScan, Revision,
};
pub use selection::{Selection, Selections};
pub use transaction::{Change, EditError, Transaction};

/// The text of `rope` as one `String` allocated at its exact size: unlike
/// `rope.to_string()`, which grows a buffer by doubling, no larger
/// buffers are made and freed on the way, and none is kept at up to
/// twice the text (#821: 7 MiB allocated a keystroke in 2 MiB).
pub fn rope_text(rope: &ropey::Rope) -> String {
    let mut text = String::with_capacity(rope.len_bytes());
    for chunk in rope.chunks() {
        text.push_str(chunk);
    }
    text
}

#[cfg(test)]
mod rope_text_tests {
    #[test]
    fn rope_text_is_the_text_at_its_exact_size() {
        for s in ["", "a", "ä\r\nb\n", &"line of text\n".repeat(20_000)] {
            let rope = ropey::Rope::from_str(s);
            let text = super::rope_text(&rope);
            assert_eq!(text, s);
            assert_eq!(text.capacity(), s.len());
        }
    }
}
