//! Text³ patch (#742): damage-limited frames for the glow renderer.
//!
//! Without a hook every frame clears and draws the whole window, as in
//! upstream eframe. With one, eframe asks it before drawing which parts
//! of the window changed since the frame still in the back buffer (its
//! age, `EGL_EXT_buffer_age` / `GLX_EXT_buffer_age`), and clears and draws
//! only inside the rectangles it returns; the rest of the back buffer is
//! kept. The whole buffer is still presented, so a window uncovered by
//! another one is repaired from it.
//!
//! Immediate viewports are drawn whole.

use std::cell::{Cell, RefCell};

/// What eframe is about to draw into one viewport's back buffer.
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

    /// The frame, as it will be drawn.
    pub primitives: &'a [egui::ClippedPrimitive],

    /// Textures written before this frame is drawn: id, where (`None`:
    /// the whole texture, created or replaced) and the size written.
    pub texture_updates: &'a [(egui::TextureId, Option<[usize; 2]>, [usize; 2])],

    /// Counts texture writes made outside these frames (immediate
    /// viewports draw whole and write textures shared with this one): when
    /// it changed since the back buffer's frame, draw everything.
    pub writes_elsewhere: u64,

    /// How many frames ago the back buffer was drawn: 1 holds the previous
    /// frame, 0 means its content is unknown.
    pub buffer_age: u32,
}

/// Rectangles to draw, in pixels: `[x0, y0, x1, y1]` with the origin at
/// the window's top left and `x1`, `y1` exclusive. `None` draws the whole
/// frame; an empty list draws nothing (the back buffer already holds it).
pub type Damage = Option<Vec<[u32; 4]>>;

/// Decides what to draw of each frame. Called on the thread that runs the
/// event loop.
pub type Hook = Box<dyn FnMut(&Frame<'_>) -> Damage>;

thread_local! {
    static HOOK: RefCell<Option<Hook>> = const { RefCell::new(None) };
    static EGL_FOR_SOFTWARE: Cell<Option<fn() -> bool>> = const { Cell::new(None) };
    static WRITES_ELSEWHERE: Cell<u64> = const { Cell::new(0) };
}

/// Linux and the BSDs under X11 where Mesa can only draw in software: make
/// the window through EGL, which reports the back buffer's age (Mesa's
/// software GLX does not), and through GLX if that fails. That is so
/// without a DRM render node (`/dev/dri/renderD*`), and with one when
/// `shares_gpu` says the X server does not share it (#874); it is asked
/// only then. Call before [`crate::run_native`], on its thread. `None`, the
/// default: GLX, as upstream.
pub fn set_egl_for_software(shares_gpu: Option<fn() -> bool>) {
    EGL_FOR_SOFTWARE.with(|c| c.set(shares_gpu));
}

/// Whether to make an X11 window through EGL first.
pub(crate) fn egl_for_software() -> bool {
    EGL_FOR_SOFTWARE
        .with(Cell::get)
        .is_some_and(|shares_gpu| !render_node() || !shares_gpu())
}

/// Whether a DRM render node exists (`/dev/dri/renderD*`).
fn render_node() -> bool {
    std::fs::read_dir("/dev/dri").is_ok_and(|d| {
        d.flatten()
            .any(|e| e.file_name().to_string_lossy().starts_with("renderD"))
    })
}

pub(crate) fn note_writes_elsewhere() {
    WRITES_ELSEWHERE.with(|c| c.set(c.get() + 1));
}

pub(crate) fn writes_elsewhere() -> u64 {
    WRITES_ELSEWHERE.with(Cell::get)
}

/// The OpenGL renderer's name (`GL_RENDERER`).
pub fn renderer(gl: &glow::Context) -> String {
    use glow::HasContext as _;
    // SAFETY: a string query on a current context.
    #[expect(unsafe_code)]
    unsafe {
        gl.get_parameter_string(glow::RENDERER)
    }
}

/// Whether `renderer` ([`renderer`]) rasterises on the CPU: Mesa's
/// llvmpipe, softpipe and the classic swrast.
pub fn is_software(renderer: &str) -> bool {
    let r = renderer.to_ascii_lowercase();
    ["llvmpipe", "softpipe", "swrast", "software rasterizer"]
        .iter()
        .any(|s| r.contains(s))
}

/// Install (or with `None` remove) the hook, on the thread that will run
/// the event loop, before [`crate::run_native`].
pub fn set_hook(hook: Option<Hook>) {
    HOOK.with_borrow_mut(|h| *h = hook);
}

/// Whether a hook is installed.
pub(crate) fn is_set() -> bool {
    HOOK.with_borrow(Option::is_some)
}

/// The hook's answer for `frame`; `None` without a hook.
pub(crate) fn damage(frame: &Frame<'_>) -> Damage {
    HOOK.with_borrow_mut(|h| h.as_mut().and_then(|f| f(frame)))
}
