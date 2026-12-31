//! Tab characters in laid-out rows (#1141, #1167). egui draws every tab
//! four spaces wide; here a finished row is moved so that each tab reaches
//! the next stop. A row is moved once and kept while it is in view, so a
//! frame costs no more than without tabs.

use eframe::egui::{Context, Galley, epaint::text::Row};
use std::{collections::HashMap, sync::Arc};
use text3_core::columns::columns_after;

/// How tabs are drawn in a row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Stops {
    /// Columns from one stop to the next.
    pub tab: usize,
    /// The column the row starts at; not 0 in a clipped line.
    pub col: usize,
}

/// The moved rows that were in view in the last pass.
#[derive(Debug, Default)]
pub struct Moved {
    pass: u64,
    /// By the address of egui's own row, which is kept with it so that the
    /// address stays its own.
    rows: HashMap<(usize, Stops), Entry>,
}

#[derive(Debug)]
struct Entry {
    pass: u64,
    _of: Arc<Galley>,
    moved: Arc<Galley>,
}

impl Moved {
    /// `galley`, one row of text, with its tabs at `stops`. `space` is the
    /// width of a column.
    pub fn row(
        &mut self,
        ctx: &Context,
        galley: Arc<Galley>,
        stops: Stops,
        space: f32,
    ) -> Arc<Galley> {
        if !galley.text().contains('\t') {
            return galley;
        }
        let pass = ctx.cumulative_pass_nr();
        if pass != self.pass {
            let last = std::mem::replace(&mut self.pass, pass);
            self.rows.retain(|_, e| e.pass == last);
        }
        let entry = self
            .rows
            .entry((Arc::as_ptr(&galley) as usize, stops))
            .or_insert_with(|| Entry {
                pass,
                moved: at_stops(&galley, stops, space),
                _of: galley,
            });
        entry.pass = pass;
        entry.moved.clone()
    }
}

/// A copy of `galley` with its tabs at `stops`.
pub fn at_stops(galley: &Galley, stops: Stops, space: f32) -> Arc<Galley> {
    let mut galley = galley.clone();
    let text = galley.job.text.clone();
    let ppp = galley.pixels_per_point;
    if let [placed] = &mut galley.rows[..] {
        move_row(Arc::make_mut(&mut placed.row), &text, stops, space, ppp);
        galley.rect.max.x = galley.rect.min.x + placed.row.size.x;
        galley.mesh_bounds = placed
            .row
            .visuals
            .mesh_bounds
            .translate(placed.pos.to_vec2());
    }
    Arc::new(galley)
}

fn move_row(row: &mut Row, text: &str, stops: Stops, space: f32, ppp: f32) {
    let tab = stops.tab.max(1);
    let round = |x: f32| (x * ppp).round() / ppp;
    // From where the ink goes how far: from inside each tab, as lines are
    // drawn a little wider than the glyphs they belong to.
    let mut moves: Vec<(f32, f32)> = Vec::new();
    let (mut col, mut shift) = (stops.col, 0.0);
    let mut pieces = text.split('\t');
    col = columns_after(pieces.next().unwrap_or_default(), col, tab);
    let mesh = &mut row.visuals.mesh;
    for glyph in &mut row.glyphs {
        let old = glyph.pos.x;
        glyph.pos.x += shift;
        if glyph.chr == '\t' {
            let end = old + glyph.advance_width;
            col += tab - col % tab;
            // The stop as the columns count, also after letters whose
            // glyphs are not whole columns wide.
            let stop = (col - stops.col) as f32 * space;
            glyph.advance_width = (stop - glyph.pos.x).max(space / 4.0);
            shift = glyph.max_x() - end;
            moves.push(((old + end) / 2.0, shift));
            col = columns_after(pieces.next().unwrap_or_default(), col, tab);
        } else if !glyph.uv_rect.is_nothing() && shift != 0.0 {
            // As egui places it: at a whole pixel.
            let left = old + glyph.uv_rect.offset.x;
            let by = round(left + shift) - round(left);
            let first = glyph.first_vertex as usize;
            for v in &mut mesh.vertices[first..first + 4] {
                v.pos.x += by;
            }
        }
    }
    // Underlines and backgrounds reach from glyph to glyph.
    let glyphs = row.visuals.glyph_vertex_range.clone();
    for (i, v) in mesh.vertices.iter_mut().enumerate() {
        if !glyphs.contains(&i) {
            let at = moves.partition_point(|(from, _)| *from <= v.pos.x);
            v.pos.x += at.checked_sub(1).map_or(0.0, |i| moves[i].1);
        }
    }
    row.size.x += shift;
    row.visuals.mesh_bounds = mesh.calc_bounds();
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{self, FontId, RawInput, Stroke, text::CCursor, text::TextFormat};

    fn with_ui(f: impl Fn(&egui::Ui, &FontId, f32)) {
        let mut out = Context::default().run_ui(RawInput::default(), |ui| {
            let font = FontId::monospace(16.0);
            let space = ui.fonts_mut(|x| x.glyph_width(&font, ' '));
            f(ui, &font, space);
        });
        out.textures_delta.clear();
    }

    fn row(ui: &egui::Ui, text: &str, font: &FontId, line: f32) -> Arc<Galley> {
        let mut format = TextFormat::simple(font.clone(), egui::Color32::WHITE);
        format.underline = Stroke::new(line, egui::Color32::WHITE);
        let job = egui::text::LayoutJob::single_section(text.into(), format);
        ui.fonts_mut(|x| x.layout_job(job))
    }

    fn x(g: &Galley, at: usize) -> f32 {
        g.pos_from_cursor(CCursor::new(at)).min.x
    }

    #[test]
    fn a_tab_reaches_the_next_stop() {
        with_ui(|ui, font, space| {
            for (tab, first, second) in [(1, 3, 5), (2, 4, 6), (3, 3, 6), (4, 4, 8), (8, 8, 16)] {
                let g = at_stops(
                    &row(ui, "ab\tc\tz", font, 0.0),
                    Stops { tab, col: 0 },
                    space,
                );
                for (at, cells) in [(2, 2), (3, first), (4, first + 1), (5, second)] {
                    let want = cells as f32 * space;
                    assert!(
                        (x(&g, at) - want).abs() < 0.6,
                        "tab {tab}, {at}: {}",
                        x(&g, at)
                    );
                }
                assert!((g.size().x - (second + 1) as f32 * space).abs() < 0.6);
            }
            // A clipped line goes on from its column.
            let g = at_stops(&row(ui, "\tz", font, 0.0), Stops { tab: 8, col: 13 }, space);
            assert!((x(&g, 1) - 3.0 * space).abs() < 0.6);
            // Wide letters count two columns, whatever their glyphs take.
            let g = at_stops(
                &row(ui, "漢\tz", font, 0.0),
                Stops { tab: 4, col: 0 },
                space,
            );
            assert!((x(&g, 2) - 4.0 * space).abs() < 0.6);
        });
    }

    /// The letters, not only the carets, stand where the same letters stand
    /// after spaces.
    #[test]
    fn the_letters_move_with_the_carets() {
        with_ui(|ui, font, space| {
            let g = at_stops(
                &row(ui, "\tab\tz", font, 1.0),
                Stops { tab: 3, col: 0 },
                space,
            );
            let like = row(ui, "   ab z", font, 1.0);
            let ink = |g: &Galley| {
                let v = &g.rows[0].visuals;
                let xs = |r: std::ops::Range<usize>| -> Vec<f32> {
                    v.mesh.vertices[r].iter().map(|v| v.pos.x).collect()
                };
                let all = v.mesh.vertices.len();
                (
                    xs(v.glyph_vertex_range.clone()),
                    xs(v.glyph_vertex_range.end..all),
                )
            };
            let (letters, line) = ink(&g);
            let (want, _) = ink(&like);
            assert_eq!(letters.len(), 12);
            for (a, b) in letters.iter().zip(&want) {
                assert!((a - b).abs() < 1.01, "{letters:?} {want:?}");
            }
            let right = line.iter().fold(0.0f32, |a, b| a.max(*b));
            assert!((right - 7.0 * space).abs() < 1.5, "the underline: {line:?}");
            assert!((g.mesh_bounds.right() - like.mesh_bounds.right()).abs() < 1.5);
        });
    }

    /// An underline starts and ends with its letters, at every scale.
    #[test]
    fn an_underline_after_a_tab_moves_with_its_letters() {
        for scale in [1.0, 1.25, 1.5, 2.0, 3.0] {
            for size in [9.0, 13.0, 16.0, 21.5] {
                let ctx = Context::default();
                ctx.set_pixels_per_point(scale);
                let check = |ui: &egui::Ui| {
                    let font = FontId::monospace(size);
                    let space = ui.fonts_mut(|x| x.glyph_width(&font, ' '));
                    let plain = TextFormat::simple(font, egui::Color32::WHITE);
                    let mut line = plain.clone();
                    line.underline = Stroke::new(1.0, egui::Color32::WHITE);
                    let mut job = egui::text::LayoutJob::default();
                    job.append("a\t", 0.0, plain.clone());
                    job.append("link", 0.0, line);
                    job.append("\tb", 0.0, plain);
                    let g = ui.fonts_mut(|x| x.layout_job(job));
                    let g = at_stops(&g, Stops { tab: 8, col: 0 }, space);
                    let v = &g.rows[0].visuals;
                    let ink = &v.mesh.vertices[v.glyph_vertex_range.end..];
                    assert!(!ink.is_empty());
                    let xs = || ink.iter().map(|v| v.pos.x);
                    let (from, to) = (xs().fold(f32::MAX, f32::min), xs().fold(0.0, f32::max));
                    let near = |a: f32, b: f32| (a - b).abs() < 2.5 / scale + 0.01;
                    assert!(near(from, x(&g, 2)), "{scale} {size}: {from}, {}", x(&g, 2));
                    assert!(near(to, x(&g, 6)), "{scale} {size}: {to}, {}", x(&g, 6));
                };
                for _ in 0..2 {
                    let mut out = ctx.run_ui(RawInput::default(), |ui| check(ui));
                    out.textures_delta.clear();
                }
            }
        }
    }

    #[test]
    fn a_row_is_moved_once_and_forgotten_when_out_of_view() {
        let ctx = Context::default();
        let mut moved = Moved::default();
        let mut seen = Vec::new();
        for text in ["\ta", "\ta", "b", "\tc", "\tc"] {
            let mut out = ctx.run_ui(RawInput::default(), |ui| {
                let g = row(ui, text, &FontId::monospace(16.0), 0.0);
                let stops = Stops { tab: 8, col: 0 };
                seen.push(moved.row(ui.ctx(), g, stops, 8.0));
            });
            out.textures_delta.clear();
        }
        assert!(Arc::ptr_eq(&seen[0], &seen[1]));
        assert!(Arc::ptr_eq(&seen[3], &seen[4]));
        assert_eq!(moved.rows.len(), 1);
    }
}
