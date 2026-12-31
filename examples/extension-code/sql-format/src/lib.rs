//! Lays out an SQL query readably. Only white space changes.
//!
//! The rules are our own and are written down in this crate's README; the
//! quoting and comment syntax of the dialects comes from their public
//! manuals.

#![deny(unsafe_code)]

pub mod glue;
#[forbid(unsafe_code)]
mod layout;
#[forbid(unsafe_code)]
mod lex;

/// The line ending written between the lines of the result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineEnding {
    Lf,
    CrLf,
    Cr,
}

#[derive(Debug, Clone, Copy)]
pub struct Options {
    /// Spaces of one level of indent, taken as 1 to 16.
    pub tab_width: u32,
    pub line_ending: LineEnding,
}

/// `text` laid out, or why it cannot be.
pub fn format(text: &str, options: Options) -> Result<String, String> {
    // The `mysql` client's DELIMITER makes the text a script of lines.
    let delimiter = |line: &str| {
        line.get(..10)
            .is_some_and(|start| start.eq_ignore_ascii_case("delimiter "))
    };
    if text.split(['\n', '\r']).any(delimiter) {
        return Ok(text.to_string());
    }
    layout::lay_out(text, &lex::tokens(text)?, options)
}
