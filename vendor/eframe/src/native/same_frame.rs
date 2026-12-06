//! Text³ patch (#650): a frame that would look exactly like the one last
//! presented is not painted again.
//!
//! egui runs a few frames after each input (the input frame, a follow-up,
//! the key-up frame and its follow-up); most of them draw the same
//! picture. Painting one again costs a drawable, GPU work and a present
//! for nothing: on an Apple M5 a Page Down presented 5.0 frames, 1.8 of
//! them different (#492).
//!
//! The check is conservative. A frame is painted whenever:
//! - its shapes differ from the last painted frame's (a callback shape
//!   never counts as equal), or textures are added or freed;
//! - the window's size, the scale or the clear colour changed;
//! - a screenshot or a paint while hidden was asked for;
//! - the last paint did not reach the screen (a surface error);
//! - any window event other than input arrived since (resize, move,
//!   scale or theme change, occlusion, focus, …), or the window was
//!   hidden.
//!
//! Only on macOS, where a `CAMetalLayer` keeps its last presented contents
//! until the next present. Elsewhere eframe paints every frame as before:
//! an X11 window without a compositor, for one, must be painted again
//! after being uncovered with the same picture.

use std::sync::Arc;

use egui::epaint::{ClippedShape, Shape, TextShape};

/// Whether unchanged frames are skipped on this platform.
pub(crate) const ENABLED: bool = cfg!(target_os = "macos");

/// What a viewport presented last.
pub(crate) struct PaintedFrame {
    shapes: Vec<ClippedShape>,
    pixels_per_point: f32,
    size: [u32; 2],
    clear_color: [f32; 4],
}

impl PaintedFrame {
    pub(crate) fn new(
        shapes: &[ClippedShape],
        pixels_per_point: f32,
        size: [u32; 2],
        clear_color: [f32; 4],
    ) -> Self {
        Self {
            shapes: shapes.to_vec(),
            pixels_per_point,
            size,
            clear_color,
        }
    }

    /// Whether a frame with these shapes and this geometry would look
    /// exactly like this one.
    pub(crate) fn matches(
        &self,
        shapes: &[ClippedShape],
        pixels_per_point: f32,
        size: [u32; 2],
        clear_color: [f32; 4],
    ) -> bool {
        self.pixels_per_point == pixels_per_point
            && self.size == size
            && self.clear_color == clear_color
            && same_shapes(&self.shapes, shapes)
    }
}

/// Whether two shape lists draw the same picture. Galleys and meshes are
/// shared between frames, so the same `Arc` is taken as equal without
/// comparing its contents.
pub(crate) fn same_shapes(a: &[ClippedShape], b: &[ClippedShape]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(a, b)| same_clipped(a, b))
}

fn same_clipped(a: &ClippedShape, b: &ClippedShape) -> bool {
    // Every field by name: a field added upstream fails to compile here.
    let ClippedShape {
        clip_rect,
        shape,
        transform_after_tessellation,
    } = a;
    *clip_rect == b.clip_rect
        && *transform_after_tessellation == b.transform_after_tessellation
        && same_shape(shape, &b.shape)
}

fn same_shape(a: &Shape, b: &Shape) -> bool {
    match (a, b) {
        (Shape::Vec(a), Shape::Vec(b)) => {
            a.len() == b.len() && a.iter().zip(b).all(|(a, b)| same_shape(a, b))
        }
        (Shape::Text(a), Shape::Text(b)) => same_text(a, b),
        (Shape::Mesh(a), Shape::Mesh(b)) => Arc::ptr_eq(a, b) || a == b,
        // What a callback draws is not in the shape.
        (Shape::Callback(_), _) | (_, Shape::Callback(_)) => false,
        _ => a == b,
    }
}

fn same_text(a: &TextShape, b: &TextShape) -> bool {
    // Every field by name: a field added upstream fails to compile here.
    let TextShape {
        pos,
        galley,
        underline,
        fallback_color,
        override_text_color,
        opacity_factor,
        angle,
    } = a;
    *pos == b.pos
        && *underline == b.underline
        && *fallback_color == b.fallback_color
        && *override_text_color == b.override_text_color
        && *opacity_factor == b.opacity_factor
        && *angle == b.angle
        && (Arc::ptr_eq(galley, &b.galley) || **galley == *b.galley)
}

/// Whether the window can still show the last presented frame after
/// `event`: true for input, which only changes what egui draws next.
/// Anything else (resize, move, scale or theme change, occlusion, focus,
/// files, …) has the next frame painted whatever its shapes.
pub(crate) fn keeps_frame(event: &winit::event::WindowEvent) -> bool {
    use winit::event::WindowEvent as E;
    matches!(
        event,
        E::KeyboardInput { .. }
            | E::ModifiersChanged(_)
            | E::Ime(_)
            | E::CursorMoved { .. }
            | E::CursorEntered { .. }
            | E::CursorLeft { .. }
            | E::MouseWheel { .. }
            | E::MouseInput { .. }
            | E::PinchGesture { .. }
            | E::PanGesture { .. }
            | E::DoubleTapGesture { .. }
            | E::RotationGesture { .. }
            | E::TouchpadPressure { .. }
            | E::AxisMotion { .. }
            | E::Touch(_)
            | E::RedrawRequested
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{
        Color32, FontId, Pos2, Rect, Stroke, StrokeKind,
        emath::TSTransform,
        epaint::{CornerRadius, Mesh, PaintCallback, RectShape},
        pos2, vec2,
    };

    fn clip() -> Rect {
        Rect::from_min_size(Pos2::ZERO, vec2(800.0, 600.0))
    }

    fn clipped(shape: Shape) -> ClippedShape {
        ClippedShape {
            clip_rect: clip(),
            shape,
            transform_after_tessellation: TSTransform::IDENTITY,
        }
    }

    fn rect(color: Color32) -> Shape {
        Shape::Rect(RectShape::new(
            Rect::from_min_size(pos2(10.0, 10.0), vec2(100.0, 20.0)),
            CornerRadius::same(2),
            color,
            Stroke::NONE,
            StrokeKind::Inside,
        ))
    }

    fn text(ctx: &egui::Context, s: &str) -> Shape {
        let mut shape = None;
        let mut output = ctx.run_ui(Default::default(), |ui| {
            let galley = ui.fonts_mut(|f| {
                f.layout_no_wrap(s.to_owned(), FontId::monospace(13.0), Color32::WHITE)
            });
            shape = Some(Shape::galley(pos2(4.0, 4.0), galley, Color32::WHITE));
        });
        output.textures_delta.clear();
        shape.expect("ran")
    }

    #[test]
    fn equal_frames_match_and_any_difference_paints() {
        let ctx = egui::Context::default();
        let a = vec![clipped(rect(Color32::RED)), clipped(text(&ctx, "line 1"))];
        let frame = PaintedFrame::new(&a, 2.0, [1600, 1200], [0.0; 4]);
        assert!(frame.matches(&a.clone(), 2.0, [1600, 1200], [0.0; 4]));

        // Same text laid out again: another Arc, same contents.
        let again = vec![clipped(rect(Color32::RED)), clipped(text(&ctx, "line 1"))];
        assert!(frame.matches(&again, 2.0, [1600, 1200], [0.0; 4]));

        let other_text = vec![clipped(rect(Color32::RED)), clipped(text(&ctx, "line 2"))];
        assert!(!frame.matches(&other_text, 2.0, [1600, 1200], [0.0; 4]));
        let other_colour = vec![clipped(rect(Color32::BLUE)), clipped(text(&ctx, "line 1"))];
        assert!(!frame.matches(&other_colour, 2.0, [1600, 1200], [0.0; 4]));
        assert!(!frame.matches(&a[..1], 2.0, [1600, 1200], [0.0; 4]));

        assert!(!frame.matches(&a, 1.0, [1600, 1200], [0.0; 4]), "scale");
        assert!(!frame.matches(&a, 2.0, [1602, 1200], [0.0; 4]), "size");
        assert!(!frame.matches(&a, 2.0, [1600, 1200], [1.0; 4]), "clear");

        let mut moved = a.clone();
        moved[0].clip_rect = clip().shrink(1.0);
        assert!(!frame.matches(&moved, 2.0, [1600, 1200], [0.0; 4]), "clip");
        let mut scaled = a.clone();
        scaled[1].transform_after_tessellation = TSTransform::from_scaling(0.9);
        assert!(
            !frame.matches(&scaled, 2.0, [1600, 1200], [0.0; 4]),
            "transform"
        );
    }

    #[test]
    fn nested_shapes_and_meshes_compare_by_contents() {
        let mesh = Arc::new(Mesh::default());
        let a = vec![clipped(Shape::Vec(vec![
            rect(Color32::RED),
            Shape::Mesh(Arc::clone(&mesh)),
        ]))];
        let b = vec![clipped(Shape::Vec(vec![
            rect(Color32::RED),
            Shape::Mesh(Arc::new(Mesh::default())),
        ]))];
        assert!(same_shapes(&a, &b));
        let c = vec![clipped(Shape::Vec(vec![rect(Color32::RED)]))];
        assert!(!same_shapes(&a, &c));
    }

    #[test]
    fn callbacks_are_never_equal() {
        let cb = Shape::Callback(PaintCallback {
            rect: clip(),
            callback: Arc::new(()),
        });
        let a = vec![clipped(cb)];
        assert!(!same_shapes(&a, &a.clone()));
    }

    #[test]
    fn only_input_keeps_the_last_frame() {
        use winit::event::WindowEvent as E;
        assert!(keeps_frame(&E::RedrawRequested));
        assert!(keeps_frame(&E::CursorLeft {
            device_id: winit::event::DeviceId::dummy(),
        }));
        assert!(!keeps_frame(&E::Occluded(false)));
        assert!(!keeps_frame(&E::Occluded(true)));
        assert!(!keeps_frame(&E::Resized(winit::dpi::PhysicalSize::new(
            800, 600
        ))));
        assert!(!keeps_frame(&E::Moved(winit::dpi::PhysicalPosition::new(
            1, 2
        ))));
        assert!(!keeps_frame(&E::ThemeChanged(winit::window::Theme::Dark)));
        assert!(!keeps_frame(&E::Focused(true)));
        assert!(!keeps_frame(&E::CloseRequested));
    }
}
