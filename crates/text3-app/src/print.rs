//! Printing (ADR 0005, spike): the document's text laid out on pages by
//! `text3_core::print` and drawn by the system print API through
//! `text3_platform::print`. Nothing here runs before the user prints.

use text3_core::print::{Pages, cells, paginate};
use text3_platform::print::{PrintSource, Run};

/// Ink colours on white paper.
const TEXT: [u8; 3] = [0x1a, 0x1a, 0x1a];
const NUMBER: [u8; 3] = [0x8a, 0x8a, 0x8a];
const COMMENT: [u8; 3] = [0x3a, 0x7a, 0x2e];

/// A document to print: its lines (tabs expanded) and header.
#[derive(Debug)]
pub struct Document {
    pub name: String,
    pub lines: Vec<String>,
    pub line_numbers: bool,
    /// "Page {n} of {m}" with the numbers filled in (localized later).
    pub page_label: fn(usize, usize) -> String,
    pages: Option<Pages>,
}

impl Document {
    pub fn new(name: &str, text: &str, line_numbers: bool) -> Self {
        let lines = text
            .split('\n')
            .map(|l| l.strip_suffix('\r').unwrap_or(l).replace('\t', "    "))
            .collect();
        Self {
            name: name.to_owned(),
            lines,
            line_numbers,
            page_label: |n, m| format!("Page {n} of {m}"),
            pages: None,
        }
    }
}

impl PrintSource for Document {
    fn layout(&mut self, cols: usize, rows: usize) -> usize {
        let pages = paginate(
            self.lines.iter().map(String::as_str),
            cols,
            rows,
            self.line_numbers,
        );
        let n = pages.count();
        self.pages = Some(pages);
        n
    }

    fn header(&self, page: usize, pages: usize) -> (String, String) {
        (self.name.clone(), (self.page_label)(page + 1, pages))
    }

    fn rows(&self, page: usize) -> Vec<Vec<Run>> {
        let Some(p) = &self.pages else {
            return Vec::new();
        };
        p.page(page)
            .iter()
            .map(|row| {
                let mut runs = Vec::new();
                let line = &self.lines[row.line];
                if p.gutter > 0 && row.first {
                    let n = (row.line + 1).to_string();
                    runs.push(Run {
                        col: p.gutter - 1 - n.len(),
                        text: n,
                        rgb: NUMBER,
                    });
                }
                // Spike stand-in for syntax colours: whole-line comments.
                let rgb = if line.trim_start().starts_with("//") {
                    COMMENT
                } else {
                    TEXT
                };
                let text: String = line
                    .chars()
                    .skip(row.chars.start)
                    .take(row.chars.len())
                    .collect();
                for (col, bytes) in cells(&text, p.gutter) {
                    runs.push(Run {
                        col,
                        text: text[bytes].to_owned(),
                        rgb,
                    });
                }
                runs
            })
            .collect()
    }
}
