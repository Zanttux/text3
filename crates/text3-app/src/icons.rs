//! The chrome's icons: the toolbar's (#548) and the tab strip's +, pin and
//! padlock (#567), Text³'s own work under MPL-2.0: drawn on
//! a 16 px grid from lines and cubic Béziers with the egui painter, 1.5 px
//! strokes (2 px in high contrast), no fills, in the palette's colours.
//! No icon font, image or SVG renderer: nothing is loaded, and the paths
//! stay sharp at every scale.

use eframe::egui::{self, Color32, Pos2, Rect, Stroke};
use eframe::emath::GuiRounding as _;

use crate::menu::MenuAction;

/// A point on the 16 × 16 grid.
type P = (f32, f32);

/// One stroke of an icon.
pub enum Seg {
    /// A polyline.
    Line(&'static [P]),
    /// A closed polygon.
    Closed(&'static [P]),
    /// A cubic Bézier: start, two control points, end.
    Curve([P; 4]),
    /// A circle (centre, radius), drawn as four Béziers.
    Circle(P, f32),
}

use Seg::{Circle, Closed, Curve, Line};

/// The grid's size in points.
pub const GRID: f32 = 16.0;

const PAGE: Seg = Closed(&[
    (3.5, 1.5),
    (9.5, 1.5),
    (12.5, 4.5),
    (12.5, 14.5),
    (3.5, 14.5),
]);
const FRAME: Seg = Closed(&[(1.5, 2.5), (14.5, 2.5), (14.5, 13.5), (1.5, 13.5)]);

const NEW: &[Seg] = &[
    PAGE,
    Line(&[(9.5, 1.5), (9.5, 4.5), (12.5, 4.5)]),
    Line(&[(8.0, 7.5), (8.0, 12.0)]),
    Line(&[(5.75, 9.75), (10.25, 9.75)]),
];
const OPEN: &[Seg] = &[
    Closed(&[
        (1.5, 3.0),
        (6.0, 3.0),
        (7.5, 4.5),
        (14.5, 4.5),
        (14.5, 13.5),
        (1.5, 13.5),
    ]),
    Line(&[(1.5, 7.0), (14.5, 7.0)]),
];
const SAVE: &[Seg] = &[
    Closed(&[
        (2.5, 2.5),
        (11.5, 2.5),
        (13.5, 4.5),
        (13.5, 13.5),
        (2.5, 13.5),
    ]),
    Line(&[(5.5, 2.5), (5.5, 5.5), (10.0, 5.5), (10.0, 2.5)]),
    Line(&[(4.5, 13.5), (4.5, 9.5), (11.5, 9.5), (11.5, 13.5)]),
];
const SAVE_ALL: &[Seg] = &[
    Line(&[(4.5, 1.5), (12.5, 1.5), (14.5, 3.5), (14.5, 11.5)]),
    Closed(&[
        (1.5, 4.5),
        (9.5, 4.5),
        (11.5, 6.5),
        (11.5, 14.5),
        (1.5, 14.5),
    ]),
    Line(&[(4.0, 4.5), (4.0, 7.0), (8.5, 7.0), (8.5, 4.5)]),
];
const UNDO: &[Seg] = &[
    Line(&[(6.5, 3.5), (3.0, 7.0), (6.5, 10.5)]),
    Line(&[(3.0, 7.0), (9.5, 7.0)]),
    Curve([(9.5, 7.0), (15.0, 7.0), (15.0, 13.5), (9.5, 13.5)]),
    Line(&[(9.5, 13.5), (6.0, 13.5)]),
];
const REDO: &[Seg] = &[
    Line(&[(9.5, 3.5), (13.0, 7.0), (9.5, 10.5)]),
    Line(&[(13.0, 7.0), (6.5, 7.0)]),
    Curve([(6.5, 7.0), (1.0, 7.0), (1.0, 13.5), (6.5, 13.5)]),
    Line(&[(6.5, 13.5), (10.0, 13.5)]),
];
const FIND: &[Seg] = &[Circle((7.0, 7.0), 4.5), Line(&[(10.3, 10.3), (14.0, 14.0)])];
const REPLACE: &[Seg] = &[
    Line(&[(2.5, 5.0), (12.0, 5.0)]),
    Line(&[(9.5, 2.5), (12.0, 5.0), (9.5, 7.5)]),
    Line(&[(13.5, 11.0), (4.0, 11.0)]),
    Line(&[(6.5, 8.5), (4.0, 11.0), (6.5, 13.5)]),
];
const FIND_IN_FOLDER: &[Seg] = &[
    Line(&[
        (7.0, 13.5),
        (1.5, 13.5),
        (1.5, 2.5),
        (5.5, 2.5),
        (7.0, 4.0),
        (13.5, 4.0),
        (13.5, 6.5),
    ]),
    Circle((10.5, 10.0), 2.5),
    Line(&[(12.3, 11.8), (14.5, 14.0)]),
];
const GOTO_ANYTHING: &[Seg] = &[
    FRAME,
    Line(&[(4.5, 8.0), (11.0, 8.0)]),
    Line(&[(8.5, 5.5), (11.0, 8.0), (8.5, 10.5)]),
];
const COMMAND_PALETTE: &[Seg] = &[
    FRAME,
    Line(&[(4.0, 5.5), (6.5, 8.0), (4.0, 10.5)]),
    Line(&[(8.0, 10.5), (11.5, 10.5)]),
];
const WORD_WRAP: &[Seg] = &[
    Line(&[(2.0, 3.5), (14.0, 3.5)]),
    Line(&[(2.0, 8.0), (11.5, 8.0)]),
    Curve([(11.5, 8.0), (15.0, 8.0), (15.0, 12.5), (11.5, 12.5)]),
    Line(&[(11.5, 12.5), (9.0, 12.5)]),
    Line(&[(10.5, 11.0), (9.0, 12.5), (10.5, 14.0)]),
    Line(&[(2.0, 12.5), (6.0, 12.5)]),
];
const MARKDOWN_SOURCE: &[Seg] = &[
    Closed(&[(1.5, 3.5), (14.5, 3.5), (14.5, 12.5), (1.5, 12.5)]),
    Line(&[(4.0, 10.0), (4.0, 6.0), (6.0, 8.0), (8.0, 6.0), (8.0, 10.0)]),
    Line(&[(11.5, 6.0), (11.5, 10.0)]),
    Line(&[(10.0, 8.5), (11.5, 10.0), (13.0, 8.5)]),
];
const MARKDOWN_SPLIT: &[Seg] = &[
    FRAME,
    Line(&[(8.0, 2.5), (8.0, 13.5)]),
    Line(&[(3.5, 5.5), (6.0, 5.5)]),
    Line(&[(3.5, 8.0), (6.0, 8.0)]),
    Line(&[(3.5, 10.5), (5.0, 10.5)]),
    Curve([(9.5, 8.0), (10.5, 6.0), (11.5, 6.0), (12.5, 8.0)]),
    Curve([(9.5, 8.0), (10.5, 10.0), (11.5, 10.0), (12.5, 8.0)]),
];
const MARKDOWN_PREVIEW: &[Seg] = &[
    Curve([(1.5, 8.0), (4.0, 3.0), (12.0, 3.0), (14.5, 8.0)]),
    Curve([(1.5, 8.0), (4.0, 13.0), (12.0, 13.0), (14.5, 8.0)]),
    Circle((8.0, 8.0), 2.0),
];
const SPLIT_RIGHT: &[Seg] = &[FRAME, Line(&[(8.0, 2.5), (8.0, 13.5)])];
const SPLIT_DOWN: &[Seg] = &[FRAME, Line(&[(1.5, 8.0), (14.5, 8.0)])];
const FOLDER_SIDEBAR: &[Seg] = &[
    FRAME,
    Line(&[(6.0, 2.5), (6.0, 13.5)]),
    Line(&[(3.25, 5.5), (4.25, 5.5)]),
    Line(&[(3.25, 8.0), (4.25, 8.0)]),
];
const OUTLINE: &[Seg] = &[
    Line(&[(2.0, 3.5), (3.0, 3.5)]),
    Line(&[(5.5, 3.5), (14.0, 3.5)]),
    Line(&[(4.0, 8.0), (5.0, 8.0)]),
    Line(&[(7.5, 8.0), (14.0, 8.0)]),
    Line(&[(4.0, 12.5), (5.0, 12.5)]),
    Line(&[(7.5, 12.5), (14.0, 12.5)]),
];
const MINIMAP: &[Seg] = &[
    FRAME,
    Line(&[(10.5, 2.5), (10.5, 13.5)]),
    Line(&[(3.5, 5.5), (8.5, 5.5)]),
    Line(&[(3.5, 8.5), (7.5, 8.5)]),
    Line(&[(12.0, 5.0), (13.0, 5.0)]),
    Line(&[(12.0, 7.0), (13.0, 7.0)]),
    Line(&[(12.0, 9.0), (13.0, 9.0)]),
];
const CUT: &[Seg] = &[
    Circle((4.5, 11.5), 2.0),
    Circle((11.5, 11.5), 2.0),
    Line(&[(5.9, 10.1), (11.5, 2.0)]),
    Line(&[(10.1, 10.1), (4.5, 2.0)]),
];
const COPY: &[Seg] = &[
    Closed(&[(5.5, 5.5), (14.5, 5.5), (14.5, 14.5), (5.5, 14.5)]),
    Line(&[
        (10.5, 5.5),
        (10.5, 1.5),
        (1.5, 1.5),
        (1.5, 10.5),
        (5.5, 10.5),
    ]),
];
const PASTE: &[Seg] = &[
    Line(&[
        (5.0, 3.0),
        (2.5, 3.0),
        (2.5, 14.5),
        (13.5, 14.5),
        (13.5, 3.0),
        (11.0, 3.0),
    ]),
    Closed(&[(5.5, 1.5), (10.5, 1.5), (10.5, 4.5), (5.5, 4.5)]),
];
const ZOOM_IN: &[Seg] = &[
    Circle((7.0, 7.0), 5.0),
    Line(&[(10.6, 10.6), (14.5, 14.5)]),
    Line(&[(4.75, 7.0), (9.25, 7.0)]),
    Line(&[(7.0, 4.75), (7.0, 9.25)]),
];
const ZOOM_OUT: &[Seg] = &[
    Circle((7.0, 7.0), 5.0),
    Line(&[(10.6, 10.6), (14.5, 14.5)]),
    Line(&[(4.75, 7.0), (9.25, 7.0)]),
];
const TOGGLE_COMMENT: &[Seg] = &[
    Line(&[(3.5, 13.5), (7.5, 2.5)]),
    Line(&[(8.5, 13.5), (12.5, 2.5)]),
];
const BOOKMARK: &[Seg] = &[Closed(&[
    (4.0, 1.5),
    (12.0, 1.5),
    (12.0, 14.5),
    (8.0, 11.0),
    (4.0, 14.5),
])];
const COMPARE: &[Seg] = &[
    Closed(&[(1.5, 2.5), (6.5, 2.5), (6.5, 13.5), (1.5, 13.5)]),
    Closed(&[(9.5, 2.5), (14.5, 2.5), (14.5, 13.5), (9.5, 13.5)]),
    Line(&[(3.0, 6.0), (5.0, 6.0)]),
    Line(&[(11.0, 6.0), (13.0, 6.0)]),
    Line(&[(3.0, 9.0), (5.0, 9.0)]),
    Line(&[(11.0, 10.0), (13.0, 10.0)]),
];
const RECORD_MACRO: &[Seg] = &[Circle((8.0, 8.0), 6.0), Circle((8.0, 8.0), 2.5)];
const SETTINGS: &[Seg] = &[
    Circle((8.0, 8.0), 4.5),
    Circle((8.0, 8.0), 1.75),
    Line(&[(8.0, 3.5), (8.0, 1.5)]),
    Line(&[(8.0, 12.5), (8.0, 14.5)]),
    Line(&[(3.5, 8.0), (1.5, 8.0)]),
    Line(&[(12.5, 8.0), (14.5, 8.0)]),
    Line(&[(11.18, 4.82), (12.6, 3.4)]),
    Line(&[(4.82, 4.82), (3.4, 3.4)]),
    Line(&[(11.18, 11.18), (12.6, 12.6)]),
    Line(&[(4.82, 11.18), (3.4, 12.6)]),
];
const PRINT: &[Seg] = &[
    Line(&[(4.5, 5.5), (4.5, 1.5), (11.5, 1.5), (11.5, 5.5)]),
    Line(&[
        (4.5, 11.5),
        (1.5, 11.5),
        (1.5, 5.5),
        (14.5, 5.5),
        (14.5, 11.5),
        (11.5, 11.5),
    ]),
    Closed(&[(4.5, 9.0), (11.5, 9.0), (11.5, 14.5), (4.5, 14.5)]),
];
/// The toolbar's More button (⋯).
pub const MORE: &[Seg] = &[
    Circle((3.5, 8.0), 0.6),
    Circle((8.0, 8.0), 0.6),
    Circle((12.5, 8.0), 0.6),
];

/// The tab strip's New Tab button (+).
pub const PLUS: &[Seg] = &[
    Line(&[(3.0, 8.0), (13.0, 8.0)]),
    Line(&[(8.0, 3.0), (8.0, 13.0)]),
];
/// A pinned tab's pin: a round head on a needle.
pub const PIN: &[Seg] = &[Circle((8.0, 5.0), 2.75), Line(&[(8.0, 7.75), (8.0, 14.0)])];
/// A read-only (log viewer) tab's padlock: a shackle over a body.
pub const PADLOCK: &[Seg] = &[
    Line(&[
        (5.5, 6.5),
        (5.5, 3.5),
        (7.0, 2.0),
        (9.0, 2.0),
        (10.5, 3.5),
        (10.5, 6.5),
    ]),
    Closed(&[(3.5, 6.5), (12.5, 6.5), (12.5, 13.5), (3.5, 13.5)]),
];

/// The icon of `action`, if it has one; others show their label.
pub fn of(action: MenuAction) -> Option<&'static [Seg]> {
    use MenuAction as A;
    Some(match action {
        A::New => NEW,
        A::Open => OPEN,
        A::Save => SAVE,
        A::SaveAll => SAVE_ALL,
        A::Undo => UNDO,
        A::Redo => REDO,
        A::Find => FIND,
        A::Replace => REPLACE,
        A::FindInFolder => FIND_IN_FOLDER,
        A::GotoAnything => GOTO_ANYTHING,
        A::CommandPalette => COMMAND_PALETTE,
        A::WordWrap => WORD_WRAP,
        A::MarkdownSource => MARKDOWN_SOURCE,
        A::MarkdownSplit => MARKDOWN_SPLIT,
        A::MarkdownPreview => MARKDOWN_PREVIEW,
        A::SplitEditor => SPLIT_RIGHT,
        A::SplitDown => SPLIT_DOWN,
        A::FolderSidebar => FOLDER_SIDEBAR,
        A::Outline => OUTLINE,
        A::Minimap => MINIMAP,
        A::Cut => CUT,
        A::Copy => COPY,
        A::Paste => PASTE,
        A::ZoomIn => ZOOM_IN,
        A::ZoomOut => ZOOM_OUT,
        A::ToggleComment => TOGGLE_COMMENT,
        A::ToggleBookmark => BOOKMARK,
        A::CompareTabs => COMPARE,
        A::RecordMacro => RECORD_MACRO,
        A::Settings => SETTINGS,
        A::Print => PRINT,
        _ => return None,
    })
}

/// The stroke width of icons: 1.5 px, 2 px in high contrast.
pub fn stroke_width(high_contrast: bool) -> f32 {
    if high_contrast { 2.0 } else { 1.5 }
}

/// Draw `icon` in a 16 × 16 square centred in `rect`.
pub fn paint(painter: &egui::Painter, rect: Rect, icon: &[Seg], color: Color32, width: f32) {
    // On whole physical pixels, so the strokes land the same in every
    // button and stay sharp.
    let o = (rect.center() - egui::vec2(GRID / 2.0, GRID / 2.0))
        .round_to_pixels(painter.pixels_per_point());
    let at = |(x, y): P| Pos2::new(o.x + x, o.y + y);
    let stroke = Stroke::new(width, color);
    for seg in icon {
        match seg {
            Line(pts) => {
                painter.add(egui::Shape::line(
                    pts.iter().map(|p| at(*p)).collect(),
                    stroke,
                ));
            }
            Closed(pts) => {
                painter.add(egui::Shape::closed_line(
                    pts.iter().map(|p| at(*p)).collect(),
                    stroke,
                ));
            }
            Curve(pts) => {
                painter.add(cubic(pts.map(at), stroke));
            }
            Circle((cx, cy), r) => {
                // Four quarter arcs; 0.5523 puts each within 0.03 % of a circle.
                let k = 0.552_284_8 * r;
                let (cx, cy, r) = (*cx, *cy, *r);
                for [a, b, c, d] in [
                    [
                        (cx + r, cy),
                        (cx + r, cy + k),
                        (cx + k, cy + r),
                        (cx, cy + r),
                    ],
                    [
                        (cx, cy + r),
                        (cx - k, cy + r),
                        (cx - r, cy + k),
                        (cx - r, cy),
                    ],
                    [
                        (cx - r, cy),
                        (cx - r, cy - k),
                        (cx - k, cy - r),
                        (cx, cy - r),
                    ],
                    [
                        (cx, cy - r),
                        (cx + k, cy - r),
                        (cx + r, cy - k),
                        (cx + r, cy),
                    ],
                ] {
                    painter.add(cubic([at(a), at(b), at(c), at(d)], stroke));
                }
            }
        }
    }
}

fn cubic(points: [Pos2; 4], stroke: Stroke) -> egui::Shape {
    egui::epaint::CubicBezierShape::from_points_stroke(points, false, Color32::TRANSPARENT, stroke)
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every point, control point and circle of every icon lies on the
    /// 16 px grid with room for the stroke (1 px in from each edge).
    #[test]
    fn icons_stay_inside_the_grid() {
        let inside = |(x, y): P| (1.0..=15.0).contains(&x) && (1.0..=15.0).contains(&y);
        let mut icons: Vec<(String, &[Seg])> = MenuAction::ALL
            .iter()
            .filter_map(|a| of(*a).map(|i| (format!("{a:?}"), i)))
            .collect();
        icons.push(("More".into(), MORE));
        assert!(icons.len() >= 28, "{} icons", icons.len());
        for (name, icon) in icons {
            assert!(!icon.is_empty(), "{name}");
            for seg in icon {
                let ok = match seg {
                    Line(p) | Closed(p) => p.len() >= 2 && p.iter().all(|p| inside(*p)),
                    Curve(p) => p.iter().all(|p| inside(*p)),
                    Circle((x, y), r) => {
                        *r > 0.0 && inside((x - r, y - r)) && inside((x + r, y + r))
                    }
                };
                assert!(ok, "{name} leaves the grid");
            }
        }
    }

    /// Every command of the default toolbar has an icon.
    #[test]
    fn the_default_set_has_icons() {
        for id in text3_app::toolbar::default_items(true) {
            if id == text3_app::toolbar::SEPARATOR {
                continue;
            }
            let a = MenuAction::from_id(&id).unwrap();
            assert!(of(a).is_some(), "{id}");
        }
    }

    /// Drawn as strokes only, in the given colour and width; nothing is
    /// filled.
    #[test]
    fn icons_are_strokes_in_the_given_colour() {
        let ctx = egui::Context::default();
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            let rect = Rect::from_min_size(Pos2::ZERO, egui::vec2(28.0, 24.0));
            paint(ui.painter(), rect, SETTINGS, Color32::RED, 2.0);
        });
        out.textures_delta.clear();
        assert!(!out.shapes.is_empty());
        for s in &out.shapes {
            match &s.shape {
                egui::Shape::Path(p) => {
                    assert_eq!(p.fill, Color32::TRANSPARENT);
                    let egui::epaint::PathStroke { width, .. } = p.stroke;
                    assert_eq!(width, 2.0);
                }
                egui::Shape::CubicBezier(c) => {
                    assert_eq!(c.fill, Color32::TRANSPARENT);
                    assert_eq!(c.stroke.width, 2.0);
                }
                other => panic!("unexpected shape {other:?}"),
            }
        }
    }
}
