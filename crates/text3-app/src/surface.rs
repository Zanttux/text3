//! Where a view that zooms was drawn (#1193): the editor, the log viewer
//! and the Markdown preview note it each frame, for the wheel and pinch
//! input of the next one.

use eframe::egui;

#[derive(Debug, Clone, Copy)]
pub struct Surface {
    pub rect: egui::Rect,
    layer: egui::LayerId,
    frame: u64,
}

impl Surface {
    pub fn new(ui: &egui::Ui, rect: egui::Rect) -> Self {
        Self {
            rect,
            layer: ui.layer_id(),
            frame: ui.ctx().cumulative_frame_nr(),
        }
    }

    /// Whether `pos` is on this view as the last frame drew it, with
    /// nothing (a floating window, a list, a menu) over it.
    pub fn under(&self, ctx: &egui::Context, pos: egui::Pos2) -> bool {
        self.frame + 1 == ctx.cumulative_frame_nr()
            && self.rect.contains(pos)
            && ctx.layer_id_at(pos).is_none_or(|l| l == self.layer)
    }
}
