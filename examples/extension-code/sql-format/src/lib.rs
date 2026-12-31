//! Lays out an SQL query readably. Only white space changes.
//!
//! The rules are our own and are written down in this crate's README; the
//! quoting and comment syntax of the dialects comes from their public
//! manuals.

#![deny(unsafe_code)]

#[forbid(unsafe_code)]
mod client;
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

/// The largest text taken, so that the worst one fits in the module's memory.
pub const MAX_INPUT: usize = 1 << 20;

/// `text` laid out, or why it cannot be.
pub fn format(text: &str, options: Options) -> Result<String, String> {
    format_after(String::new(), text, options)
}

/// `out` with `text` laid out after it.
fn format_after(mut out: String, text: &str, options: Options) -> Result<String, String> {
    if text.len() > MAX_INPUT {
        return Err("The text is over 1 MiB: format a smaller part.".to_string());
    }
    // The `mysql` client's DELIMITER makes the text a script of lines.
    let delimiter = |line: &str| {
        line.get(..10)
            .is_some_and(|start| start.eq_ignore_ascii_case("delimiter "))
    };
    if text.split(['\n', '\r']).any(delimiter) {
        out.push_str(text);
        return Ok(out);
    }
    if let Some(line) = client::open_quote(text) {
        return Err(format!(
            "Line {line} may be a command of a client program and leaves a quotation \
             mark open on it: format a smaller part."
        ));
    }
    let prefix = out.len();
    let out = layout::lay_out(out, text, &lex::lex(text)?, options)?;
    // Splitting a line after a string that ends on it can leave such a line.
    if client::open_quote(&out[prefix..]).is_some() {
        return Err(
            "The result would leave a quotation mark open on a line that a \
                    client program may read as its command: format a smaller part."
                .to_string(),
        );
    }
    Ok(out)
}
