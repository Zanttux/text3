//! Invisible characters shown in the text (#1130): spaces, tabs, line ends
//! and characters without a width. The marks are drawn over the rows that
//! are in view and change neither the text nor its layout.

use eframe::egui::{self, Align2, Color32, FontId, Painter, Pos2, Rect, Shape, Stroke, pos2, vec2};

/// How a character is shown. The shapes differ, not only the colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mark {
    /// A dot in the middle of an ordinary space.
    Space,
    /// An arrow to the tab stop.
    Tab,
    /// A ring: a space that does not break the line.
    NoBreak,
    /// A hollow square: a space of another width.
    OtherSpace,
    /// A tick with a triangle on top: no width, or it turns the direction
    /// of the text.
    ZeroWidth,
}

/// The mark of `c`; `None` for a character that shows itself.
pub fn mark_of(c: char) -> Option<Mark> {
    Some(match c {
        ' ' => Mark::Space,
        '\t' => Mark::Tab,
        '\u{A0}' | '\u{2007}' | '\u{202F}' => Mark::NoBreak,
        '\u{1680}' | '\u{2000}'..='\u{200A}' | '\u{205F}' | '\u{3000}' => Mark::OtherSpace,
        '\u{AD}'
        | '\u{200B}'..='\u{200F}'
        | '\u{202A}'..='\u{202E}'
        | '\u{2060}'
        | '\u{2066}'..='\u{2069}'
        | '\u{FEFF}' => Mark::ZeroWidth,
        _ => return None,
    })
}

/// The name of a line break, or "" for a last line without one.
pub fn line_end(line_break: &str) -> &'static str {
    match line_break {
        "\n" => "LF",
        "\r" => "CR",
        "\r\n" => "CRLF",
        "\u{0B}" => "VT",
        "\u{0C}" => "FF",
        "\u{85}" => "NEL",
        "\u{2028}" => "LS",
        "\u{2029}" => "PS",
        _ => "",
    }
}

/// Draws the marks of one frame, row by row.
pub struct Marks<'a> {
    painter: &'a Painter,
    color: Color32,
    /// The text's size.
    size: f32,
    row_h: f32,
    stroke: Stroke,
    /// The dots of the row, in one mesh: there may be thousands on screen.
    dots: egui::Mesh,
}

impl<'a> Marks<'a> {
    pub fn new(painter: &'a Painter, color: Color32, size: f32, row_h: f32) -> Self {
        Self {
            painter,
            color,
            size,
            row_h,
            stroke: Stroke::new((size / 14.0).max(1.0), color),
            dots: egui::Mesh::default(),
        }
    }

    /// `mark` for a character drawn from `x0` to `x1` on the row at `y`.
    pub fn character(&mut self, mark: Mark, x0: f32, x1: f32, y: f32) {
        let mid = pos2((x0 + x1) / 2.0, y + self.row_h / 2.0);
        let r = self.size * 0.17;
        match mark {
            Mark::Space => {
                let ppp = self.painter.pixels_per_point();
                let px = |v: f32| (v * ppp).round() / ppp;
                let d = px((self.size * 0.13).max(1.5));
                let min = pos2(px(mid.x - d / 2.0), px(mid.y - d / 2.0));
                let dot = Rect::from_min_size(min, vec2(d, d));
                self.dots.add_colored_rect(dot, self.color);
            }
            Mark::Tab => {
                let (from, to) = (pos2(x0 + 1.5, mid.y), pos2(x1 - 1.5, mid.y));
                let head = r.min(((to.x - from.x) / 2.0).max(1.0));
                let tip = |dy: f32| [to, pos2(to.x - head, to.y + dy)];
                self.painter.line_segment([from, to], self.stroke);
                self.painter.line_segment(tip(-head), self.stroke);
                self.painter.line_segment(tip(head), self.stroke);
            }
            Mark::NoBreak => {
                self.painter.circle_stroke(mid, r, self.stroke);
            }
            Mark::OtherSpace => {
                let square = Rect::from_center_size(mid, vec2(2.0 * r, 2.0 * r));
                let kind = egui::StrokeKind::Middle;
                self.painter.rect_stroke(square, 0.0, self.stroke, kind);
            }
            Mark::ZeroWidth => {
                let (top, bottom) = (y + 1.0, y + self.row_h - 1.0);
                let line = [pos2(mid.x, top), pos2(mid.x, bottom)];
                self.painter.line_segment(line, self.stroke);
                let corners = vec![
                    pos2(mid.x - r, top),
                    pos2(mid.x + r, top),
                    pos2(mid.x, top + 1.5 * r),
                ];
                let flag = Shape::convex_polygon(corners, self.color, Stroke::NONE);
                self.painter.add(flag);
            }
        }
    }

    /// The name of a line's break after its text, which ends at `x`.
    pub fn line_end(&self, name: &str, x: f32, y: f32) {
        if name.is_empty() {
            return;
        }
        let at: Pos2 = pos2(x + self.size * 0.3, y + self.row_h / 2.0);
        let font = FontId::monospace(self.size * 0.7);
        self.painter
            .text(at, Align2::LEFT_CENTER, name, font, self.color);
    }

    /// Draw the dots of a row, before what covers it (composed text).
    pub fn end_row(&mut self) {
        if !self.dots.is_empty() {
            self.painter
                .add(Shape::mesh(std::mem::take(&mut self.dots)));
        }
    }
}

/// Whether a joiner (U+200D) before `next` in the same cluster shows in
/// the picture it makes. Before a mark or another joiner it does nothing.
pub fn joins(next: char) -> bool {
    !matches!(next, '\u{200D}' | '\u{300}'..='\u{36F}' | '\u{20D0}'..='\u{20FF}'
        | '\u{FE00}'..='\u{FE0F}')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_kind_has_its_mark_and_visible_text_none() {
        for (chars, mark) in [
            (" ", Mark::Space),
            ("\t", Mark::Tab),
            ("\u{A0}\u{2007}\u{202F}", Mark::NoBreak),
            ("\u{1680}\u{2003}\u{200A}\u{205F}\u{3000}", Mark::OtherSpace),
            (
                "\u{AD}\u{200B}\u{200D}\u{200F}\u{202E}\u{2060}\u{2069}\u{FEFF}",
                Mark::ZeroWidth,
            ),
        ] {
            for c in chars.chars() {
                assert_eq!(mark_of(c), Some(mark), "{c:?}");
            }
        }
        for c in "aä·→日\u{301}\u{FE0F}\n".chars() {
            assert_eq!(mark_of(c), None, "{c:?}");
        }
    }

    #[test]
    fn every_break_has_a_name() {
        let names = [
            "\n", "\r", "\r\n", "\u{0B}", "\u{0C}", "\u{85}", "\u{2028}", "\u{2029}", "",
        ];
        let names = names.map(line_end);
        assert_eq!(
            names,
            ["LF", "CR", "CRLF", "VT", "FF", "NEL", "LS", "PS", ""]
        );
    }
}
