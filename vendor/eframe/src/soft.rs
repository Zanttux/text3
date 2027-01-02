//! Text³ patch (#292): windows drawn by the application on the processor.
//!
//! Where OpenGL can only draw in software, an application that draws its
//! own pixels starts sooner, loads no graphics driver and can limit itself
//! to what changed. With a painter set, [`crate::Renderer::Glow`] asks for
//! it under X11 before it makes an OpenGL context; without one, or when it
//! answers `None`, OpenGL is used as before.

use std::cell::Cell;

// Text³ patch (#1305): winit's word that the X server is gone, for the
// application, which does not depend on winit itself.
#[cfg(all(
    feature = "x11",
    unix,
    not(target_vendor = "apple"),
    not(target_os = "android")
))]
pub use winit::platform::x11::{connection_lost, set_connection_lost_hook};

/// What to draw into one window.
#[derive(Debug)]
pub struct Frame<'a> {
    /// The viewport drawn.
    pub viewport_id: egui::ViewportId,

    /// The window's inner size in pixels.
    pub size_px: [u32; 2],

    /// Pixels per point of the frame.
    pub pixels_per_point: f32,

    /// The color the frame is cleared with.
    pub clear_color: [f32; 4],

    /// The frame.
    pub primitives: &'a [egui::ClippedPrimitive],

    /// Textures to write before and to free after this frame.
    pub textures: &'a egui::TexturesDelta,
}

/// Draws the windows.
pub trait Painter {
    /// The widest and highest texture egui may make.
    fn max_texture_side(&self) -> usize;

    /// Draw `frame`; the window may still be hidden.
    fn paint(&mut self, frame: &Frame<'_>);

    /// Show the viewport's last frame in `window`.
    ///
    /// # Errors
    /// The window cannot be drawn to.
    fn present(
        &mut self,
        viewport_id: egui::ViewportId,
        window: raw_window_handle::RawWindowHandle,
    ) -> Result<(), String>;

    /// Forget the windows of viewports that `open` says no to.
    fn retain(&mut self, open: &dyn Fn(egui::ViewportId) -> bool);

    /// The viewport's last frame.
    fn screenshot(&mut self, viewport_id: egui::ViewportId) -> egui::ColorImage;
}

/// Makes the painter, or answers that OpenGL is the better choice.
pub type Make = fn() -> Option<Box<dyn Painter>>;

thread_local! {
    static MAKE: Cell<Option<Make>> = const { Cell::new(None) };
}

/// Set how to make the painter, before [`crate::run_native`] on its thread.
pub fn set_painter(make: Option<Make>) {
    MAKE.with(|m| m.set(make));
}

/// The application's painter for an X11 event loop.
#[cfg(all(
    feature = "glow",
    feature = "x11",
    unix,
    not(target_vendor = "apple"),
    not(target_os = "android")
))]
pub(crate) fn painter<T>(
    event_loop: &winit::event_loop::EventLoop<T>,
) -> Option<Box<dyn Painter>> {
    use winit::platform::x11::EventLoopExtX11 as _;
    event_loop.is_x11().then(|| MAKE.with(Cell::get)?()).flatten()
}
