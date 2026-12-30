//! Indent guides (#1157): where the thin lines that show the depth of
//! indentation stand. Only the lines in view are read, and up to
//! [`NEAR`] more beside a run of blank lines.

use ropey::{Rope, RopeSlice};

/// How far a blank line looks for the lines it stands between.
const NEAR: usize = 100;
/// Indentation is read this far into a line.
const DEEP: usize = 256;
/// Cells a tab takes as drawn, whatever the tab width is (#1141).
const DRAWN_TAB: f32 = 4.0;

/// The guides of the lines in view. Places are cells from the left edge of
/// the text as drawn, one for each level, from the outermost.
#[derive(Debug, Default)]
pub struct Guides {
    lines: Vec<usize>,
    /// The places of all lines, one line after the other.
    places: Vec<f32>,
    /// Where each line's places end in `places`.
    ends: Vec<usize>,
    /// The caret's block: its level, and its lines as indices in `lines`.
    block: Option<(usize, std::ops::Range<usize>)>,
}

impl Guides {
    /// For `lines` (ascending), with the caret on line `caret`. A level is
    /// `step` columns, a tab goes to the next multiple of `tab`.
    pub fn new(rope: &Rope, lines: Vec<usize>, tab: usize, step: usize, caret: usize) -> Self {
        let (tab, step) = (tab.max(1), step.max(1));
        let read = |line: usize, into: &mut Vec<f32>| levels(rope.line(line), tab, step, into);
        let mut g = Self::default();
        // The nearest lines with text above and below the line at hand.
        let (mut above, mut below) = (Vec::new(), Vec::new());
        let first = lines.first().copied().unwrap_or(0);
        let mut above_at = (first.saturating_sub(NEAR)..first)
            .rev()
            .find(|&l| read(l, &mut above));
        // Lines before `below_until` were looked at; it has text if it was
        // found.
        let (mut below_found, mut below_until) = (false, 0);
        let mut own = Vec::new();
        for &line in &lines {
            if read(line, &mut own) {
                g.places.extend(&own);
                std::mem::swap(&mut above, &mut own);
                above_at = Some(line);
            } else {
                if !below_found || below_until <= line {
                    let last = (line + 1 + NEAR).min(rope.len_lines());
                    let from = below_until.max(line + 1);
                    let found = (from..last).find(|&l| read(l, &mut below));
                    below_found = found.is_some();
                    below_until = found.unwrap_or(last);
                }
                let (less, more) = if above.len() < below.len() {
                    (above.len(), &below)
                } else {
                    (below.len(), &above)
                };
                // None before the first text or after the last.
                if below_found && above_at.is_some_and(|at| line - at <= NEAR) {
                    g.places.extend(more.iter().take(less + 1));
                }
            }
            g.ends.push(g.places.len());
        }
        g.lines = lines;
        if let Ok(at) = g.lines.binary_search(&caret) {
            g.block = g.block_at(at, read(caret, &mut own));
        }
        g
    }

    /// The innermost block of the line at index `at`; for a line with text
    /// that is followed by a deeper one, the block it opens.
    fn block_at(&self, at: usize, has_text: bool) -> Option<(usize, std::ops::Range<usize>)> {
        let depth = self.places_of(at).len();
        let deeper = |i: usize, than: usize| i < self.ends.len() && self.places_of(i).len() > than;
        let (level, from) = if has_text && deeper(at + 1, depth) {
            (depth, at + 1)
        } else {
            (depth.checked_sub(1)?, at)
        };
        let start = (0..from).rev().take_while(|&i| deeper(i, level)).last();
        let end = (from..self.ends.len()).find(|&i| !deeper(i, level));
        Some((level, start.unwrap_or(from)..end.unwrap_or(self.ends.len())))
    }

    fn places_of(&self, at: usize) -> &[f32] {
        let from = at.checked_sub(1).map_or(0, |i| self.ends[i]);
        &self.places[from..self.ends[at]]
    }

    /// The places of the guides on `line`, and whether each is the caret's
    /// block.
    pub fn of(&self, line: usize) -> impl Iterator<Item = (f32, bool)> + '_ {
        let at = self.lines.binary_search(&line).ok();
        let level = at.and_then(|at| {
            let (level, block) = self.block.as_ref()?;
            block.contains(&at).then_some(*level)
        });
        let places = at.map_or(&[][..], |at| self.places_of(at));
        let own = move |(i, &x): (usize, &f32)| (x, level == Some(i));
        places.iter().enumerate().map(own)
    }
}

/// Puts the places of the levels left of the text of `line` in `into`, and
/// says whether the line has text.
fn levels(line: RopeSlice, tab: usize, step: usize, into: &mut Vec<f32>) -> bool {
    into.clear();
    let (mut col, mut drawn) = (0, 0.0);
    for c in line.chars().take(DEEP) {
        let (cols, cells) = match c {
            ' ' => (1, 1.0),
            '\t' => (tab - col % tab, DRAWN_TAB),
            '\n' | '\r' => return false,
            _ => return true,
        };
        while into.len() * step < col + cols {
            let part = (into.len() * step - col) as f32 / cols as f32;
            into.push(drawn + part * cells);
        }
        col += cols;
        drawn += cells;
    }
    line.len_chars() > DEEP
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each line's guides, the caret's block marked with `*`.
    fn drawn(text: &str, tab: usize, step: usize, caret: usize) -> Vec<String> {
        let rope = Rope::from_str(text);
        let lines: Vec<usize> = (0..rope.len_lines()).collect();
        let g = Guides::new(&rope, lines.clone(), tab, step, caret);
        let show = |(x, own): (f32, bool)| format!("{x}{}", if own { "*" } else { "" });
        let line = |l| g.of(l).map(show).collect::<Vec<_>>().join(" ");
        lines.into_iter().map(line).collect()
    }

    const NONE: usize = usize::MAX;

    #[test]
    fn a_guide_stands_at_each_level_left_of_the_text() {
        let text = "a\n    b\n        c\n      d\n";
        assert_eq!(drawn(text, 4, 4, NONE), ["", "0", "0 4", "0 4", ""]);
        assert_eq!(drawn("  b\n    c", 4, 2, NONE), ["0", "0 2"]);
    }

    #[test]
    fn tabs_count_by_their_width_and_stand_where_they_are_drawn() {
        // Drawn four cells wide whatever the tab width is.
        assert_eq!(drawn("\t\tx", 4, 4, NONE), ["0 4"]);
        assert_eq!(drawn("\t\tx", 8, 8, NONE), ["0 4"]);
        assert_eq!(drawn("\t\tx", 2, 2, NONE), ["0 4"]);
        // Two levels in one tab, and spaces before a tab.
        assert_eq!(drawn("\tx", 8, 4, NONE), ["0 2"]);
        assert_eq!(drawn("  \t  x", 4, 4, NONE), ["0 6"]);
    }

    #[test]
    fn blank_lines_go_on_with_the_lines_around_them() {
        assert_eq!(drawn("    a\n\n  \n    b", 4, 4, NONE), ["0"; 4]);
        // One level more than the shallower side at most.
        let text = "a\n\n            b\n\nc";
        assert_eq!(drawn(text, 4, 4, NONE), ["", "0", "0 4 8", "0", ""]);
        // Nothing past the ends of the text.
        assert_eq!(drawn("  \n    a\n    \n", 4, 4, NONE), ["", "0", "", ""]);
        assert_eq!(drawn("\n\n", 4, 4, NONE), ["", "", ""]);
        assert_eq!(drawn("\r\n    a\r\n\r\n    b", 4, 4, NONE)[2], "0");
    }

    #[test]
    fn blank_lines_at_the_edge_of_the_view_look_past_it() {
        let rope = Rope::from_str("        a\n\n\n\n        b\n");
        let g = Guides::new(&rope, vec![2], 4, 4, NONE);
        assert_eq!(g.of(2).count(), 2);
        assert_eq!(g.of(1).count(), 0, "not in view");
        // Not without end.
        let far = format!("    a\n{}    b\n", "\n".repeat(1000));
        let g = Guides::new(&Rope::from_str(&far), vec![500], 4, 4, NONE);
        assert_eq!(g.of(500).count(), 0);
    }

    #[test]
    fn a_long_blank_run_looks_the_same_from_every_place() {
        // Lines 1 to 150 are blank, and near enough to both ends or not.
        let rope = Rope::from_str(&format!("    a\n{}    b\n", "\n".repeat(150)));
        for from in [0, 20, 30, 60, 90] {
            let g = Guides::new(&rope, (from..from + 60).collect(), 4, 4, NONE);
            for line in from.max(1)..from + 60 {
                let near = (51..=100).contains(&line);
                assert_eq!(g.of(line).count(), usize::from(near), "{line} from {from}");
            }
        }
    }

    #[test]
    fn the_block_of_the_caret_is_its_innermost_level() {
        let text = "a {\n    b {\n        c\n\n        d\n    }\n    e\n}\n    f\n";
        let own = |caret| drawn(text, 4, 4, caret);
        let inner = ["", "0", "0 4*", "0 4*", "0 4*", "0", "0", "", "0", ""];
        assert_eq!(own(2), inner);
        assert_eq!(own(3), inner, "a blank line");
        assert_eq!(own(1), inner, "the line that opens it");
        let outer = ["", "0*", "0* 4", "0* 4", "0* 4", "0*", "0*", "", "0", ""];
        assert_eq!(own(6), outer);
        assert_eq!(own(0), outer);
        assert_eq!(own(9), own(NONE), "no block");
    }

    #[test]
    fn a_folded_block_leaves_no_guide_after_it() {
        // Lines 1 and 2 are folded away under line 0.
        let rope = Rope::from_str("def a:\n    b\n    c\n\nd\n");
        let g = Guides::new(&rope, vec![0, 3, 4], 4, 4, 0);
        assert_eq!(g.of(3).count(), 0);
    }

    #[test]
    fn very_deep_lines_are_read_in_part() {
        let text = format!("{}x", " ".repeat(100_000));
        assert_eq!(drawn(&text, 4, 4, NONE)[0].split(' ').count(), DEEP / 4);
    }

    #[test]
    #[ignore = "a measurement"]
    fn cost_of_a_frame() {
        let text = "fn a() {\n    if b {\n        c();\n\n        d();\n    }\n}\n".repeat(20_000);
        let blank = format!("a\n{}    b\n", "\n".repeat(100_000));
        for (name, text) in [("code", &text), ("blank lines", &blank)] {
            let rope = Rope::from_str(text);
            let t = std::time::Instant::now();
            for i in 0..1000 {
                let from = 40 + i * 50;
                std::hint::black_box(Guides::new(
                    &rope,
                    (from..from + 60).collect(),
                    4,
                    4,
                    from + 9,
                ));
            }
            println!("{name}: {:?} a frame of 60 lines", t.elapsed() / 1000);
        }
    }
}
