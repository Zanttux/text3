//! UI-independent document model.
//!
//! A [`Document`] owns a rope buffer and an undo history. Every mutation goes
//! through a [`Transaction`], which records enough information to be inverted
//! exactly. Positions are expressed in Unicode scalar values (`char`
//! indices); callers convert to bytes or graphemes explicitly.

pub mod address;
pub mod columns;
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
pub mod vim;
pub mod vim_line;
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

/// [`rope_text`] into `buf`, whose memory it reuses when large enough;
/// else it grows to the text's length and 1/64 more, so that a text
/// growing by a key at a time fits again. For a caller that makes a copy
/// of a large text at every keystroke (the syntax worker, #821): the
/// allocator then has no 2 MiB block to free and find again each time.
pub fn rope_text_into(rope: &ropey::Rope, buf: &mut String) {
    let len = rope.len_bytes();
    buf.clear();
    if buf.capacity() < len {
        buf.reserve_exact(len + len / 64);
    }
    for chunk in rope.chunks() {
        buf.push_str(chunk);
    }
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
