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
