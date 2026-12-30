//! Printing (docs/adr/0005-printing.md): a document snapshot as the
//! system print path's page source. The pages are laid out by
//! `text3_core::print` and drawn by `text3_platform::print`; this module
//! decides what goes on them (text, colours, line numbers, header and
//! footer). It works only on its own snapshot, so it can draw on the print
//! operation's thread while the editor goes on. Nothing here runs before
//! the user prints.

use std::ops::Range;

use ropey::Rope;
use text3_core::print::{Extent, Layout, cells, paginate};
use text3_platform::print::{Decor, PrintOptions, PrintSource, Run};

/// Placeholders the page label is rendered with, replaced per page.
pub const PAGE_MARK: &str = "\u{E000}";
pub const PAGES_MARK: &str = "\u{E001}";

/// Ink on white paper.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ink {
    /// Text without a syntax colour, and all text with Syntax colors off.
    pub text: [u8; 3],
    /// Line numbers.
    pub number: [u8; 3],
}

/// What a print job prints: taken from the tab when the user prints.
#[derive(Debug, Clone)]
pub struct Snapshot {
    pub rope: Rope,
    /// The file name (never the path), or "Untitled".
    pub name: String,
    /// Today's date (ISO 8601) for the header.
    pub date: String,
    /// "Page {N} of {M}" rendered with [`PAGE_MARK`] and [`PAGES_MARK`].
    pub page_label: String,
    /// Columns per tab stop (the tab's indent width).
    pub tab: usize,
    /// Selected char ranges, for "Selection only".
    pub selections: Vec<Range<usize>>,
    /// Syntax-coloured char ranges of the document, ascending and not
    /// overlapping; other text is `ink.text`.
    pub colors: Vec<(Range<usize>, [u8; 3])>,
    pub ink: Ink,
}

impl Snapshot {
    /// Whether there is a selection to offer "Selection only" for.
    pub fn has_selection(&self) -> bool {
        self.selections.iter().any(|r| r.start < r.end)
    }

    fn color_at(&self, c: usize) -> [u8; 3] {
        let i = self.colors.partition_point(|(r, _)| r.end <= c);
        match self.colors.get(i) {
            Some((r, rgb)) if r.start <= c => *rgb,
            _ => self.ink.text,
        }
    }

    fn page_label(&self, page: usize, pages: usize) -> String {
        self.page_label
            .replace(PAGE_MARK, &page.to_string())
            .replace(PAGES_MARK, &pages.to_string())
    }
}

/// A snapshot laid out for printing.
#[derive(Debug)]
pub struct Source {
    snap: Snapshot,
    layout: Option<Layout>,
}

impl Source {
    pub fn new(snap: Snapshot) -> Self {
        Self { snap, layout: None }
    }

    /// Whether there is a selection to offer "Selection only" for.
    pub fn has_selection(&self) -> bool {
        self.snap.has_selection()
    }

    /// The document's name for the header and the print job.
    pub fn name(&self) -> &str {
        &self.snap.name
    }
}

impl PrintSource for Source {
    fn layout(
        &mut self,
        cols: usize,
        rows: usize,
        options: PrintOptions,
        selection_only: bool,
    ) -> usize {
        let s = &self.snap;
        let extent = if selection_only && s.has_selection() {
            Extent::selection(&s.rope, &s.selections)
        } else {
            Extent::All
        };
        let layout = paginate(&s.rope, extent, cols, rows, s.tab, options.line_numbers);
        let pages = layout.pages();
        self.layout = Some(layout);
        pages
    }

    fn decor(&self, page: usize, pages: usize) -> Decor {
        Decor {
            left: self.snap.name.clone(),
            right: self.snap.date.clone(),
            footer: self.snap.page_label(page + 1, pages),
        }
    }

    fn rows(&self, page: usize, options: PrintOptions) -> Vec<Vec<Run>> {
        let Some(layout) = &self.layout else {
            return Vec::new();
        };
        let s = &self.snap;
        let colors = options.syntax_colors;
        layout
            .page_rows(&s.rope, page)
            .into_iter()
            .map(|row| {
                let mut runs = Vec::new();
                if layout.gutter > 0 && row.first {
                    let n = (row.line + 1).to_string();
                    runs.push(Run {
                        col: layout.gutter.saturating_sub(1 + n.len()),
                        text: n,
                        rgb: s.ink.number,
                    });
                }
                let line_start = s.rope.line_to_char(row.line);
                let chars = s
                    .rope
                    .line(row.line)
                    .chars_at(row.chars.start)
                    .take(row.chars.len());
                let style = |i: usize| {
                    if colors {
                        s.color_at(line_start + i)
                    } else {
                        s.ink.text
                    }
                };
                for c in cells(chars, row.chars.start, layout.gutter, layout.tab, style) {
                    runs.push(Run {
                        col: c.col,
                        text: c.text,
                        rgb: c.style,
                    });
                }
                runs
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Hack, egui's built-in font and the editor's default, prints with
    /// 12 pt rows at 10 pt on every system (#677): its `hhea` line height
    /// is 11.64 pt, as Core Text measures it.
    #[test]
    fn hacks_printed_row() {
        let defs = eframe::egui::FontDefinitions::default();
        let name = defs.families[&eframe::egui::FontFamily::Monospace][0].clone();
        let data = &defs.font_data[&name];
        let row = text3_core::print::row_height((*data.font).as_ref(), data.index, 10.0);
        assert_eq!(row, Some(12.0));
    }

    const INK: Ink = Ink {
        text: [0, 0, 0],
        number: [9, 9, 9],
    };

    fn snap(text: &str) -> Snapshot {
        Snapshot {
            rope: Rope::from_str(text),
            name: "notes.rs".into(),
            date: "2026-12-04".into(),
            page_label: format!("Page {PAGE_MARK} of {PAGES_MARK}"),
            tab: 4,
            selections: Vec::new(),
            colors: Vec::new(),
            ink: INK,
        }
    }

    fn texts(rows: &[Vec<Run>]) -> Vec<Vec<(usize, &str)>> {
        rows.iter()
            .map(|r| r.iter().map(|r| (r.col, r.text.as_str())).collect())
            .collect()
    }

    #[test]
    fn numbers_text_and_footer() {
        let mut src = Source::new(snap("fn a() {}\n\tb();\n"));
        assert_eq!(src.layout(80, 60, PrintOptions::default(), false), 1);
        let rows = src.rows(0, PrintOptions::default());
        assert_eq!(
            texts(&rows),
            vec![
                vec![(0, "1"), (2, "fn a() {}")],
                vec![(0, "2"), (2, "    b();")]
            ]
        );
        assert_eq!(rows[0][0].rgb, INK.number);
        let d = src.decor(0, 3);
        assert_eq!(
            (d.left.as_str(), d.right.as_str()),
            ("notes.rs", "2026-12-04")
        );
        assert_eq!(d.footer, "Page 1 of 3");
    }

    #[test]
    fn printed_tabs_follow_selected_width_after_text() {
        for (tab, blanks) in [(1, 1), (2, 2), (3, 1), (4, 2), (8, 6)] {
            let mut s = snap("ab\tZ\n");
            s.tab = tab;
            let mut src = Source::new(s);
            src.layout(80, 60, PrintOptions::default(), false);
            let rows = src.rows(0, PrintOptions::default());
            let text: String = rows[0].iter().skip(1).map(|r| r.text.as_str()).collect();
            assert_eq!(text, format!("ab{}Z", " ".repeat(blanks)), "tab {tab}");
        }
    }

    /// G1 built check (#540): a wrapped line's next rows start where its
    /// text starts, the number column left blank, with or without numbers.
    #[test]
    fn continuation_rows_start_at_the_text() {
        let line = "word ".repeat(40);
        for line_numbers in [true, false] {
            let options = PrintOptions {
                line_numbers,
                ..PrintOptions::default()
            };
            let mut src = Source::new(snap(&format!("{line}\nx\n")));
            src.layout(30, 60, options, false);
            let rows = src.rows(0, options);
            assert!(rows.len() > 3);
            let text_x = |r: &Vec<Run>| r.iter().find(|r| r.rgb != INK.number).map(|r| r.col);
            let first = text_x(&rows[0]);
            assert_eq!(first, Some(if line_numbers { 2 } else { 0 }));
            for r in &rows[1..rows.len() - 1] {
                assert_eq!(text_x(r), first, "{line_numbers}: {r:?}");
                assert!(
                    r.iter().all(|r| r.rgb != INK.number),
                    "a number on a continuation row"
                );
            }
        }
    }

    #[test]
    fn options_change_numbers_and_colours() {
        let mut s = snap("let x = 1;");
        s.colors = vec![(0..3, [1, 2, 3])];
        let mut src = Source::new(s);
        let off = PrintOptions {
            line_numbers: false,
            syntax_colors: false,
            header_footer: false,
            preview: false,
        };
        src.layout(80, 60, off, false);
        let rows = src.rows(0, off);
        assert_eq!(texts(&rows), vec![vec![(0, "let x = 1;")]]);
        assert_eq!(rows[0][0].rgb, INK.text);
        src.layout(80, 60, PrintOptions::default(), false);
        let rows = src.rows(0, PrintOptions::default());
        assert_eq!(
            texts(&rows),
            vec![vec![(0, "1"), (2, "let"), (5, " x = 1;")]]
        );
        assert_eq!((rows[0][1].rgb, rows[0][2].rgb), ([1, 2, 3], INK.text));
    }

    #[test]
    fn selection_only_prints_the_selection_with_its_numbers() {
        let mut s = snap("zero\none\ntwo\n");
        s.selections = std::iter::once(5..8).collect();
        let mut src = Source::new(s);
        src.layout(80, 60, PrintOptions::default(), true);
        assert_eq!(
            texts(&src.rows(0, PrintOptions::default())),
            vec![vec![(0, "2"), (2, "one")]]
        );
        // Without "Selection only" the whole document prints.
        src.layout(80, 60, PrintOptions::default(), false);
        assert_eq!(src.rows(0, PrintOptions::default()).len(), 3);
    }

    #[test]
    fn no_selection_prints_everything() {
        let mut s = snap("a\nb");
        s.selections = std::iter::once(1..1).collect();
        assert!(!s.has_selection());
        let mut src = Source::new(s);
        src.layout(80, 60, PrintOptions::default(), true);
        assert_eq!(src.rows(0, PrintOptions::default()).len(), 2);
    }
}
