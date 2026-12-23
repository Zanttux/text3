//! Text³ patch (#554): names the steps of the glow renderer's start.
//!
//! The application may install a function before `run_native`; eframe then
//! calls it with a step's name each time that step has finished. Without
//! one nothing is called. The steps, in order: `event_loop`, `gl_config`
//! (window made hidden, OpenGL loaded, pixel format chosen), `gl_context`,
//! `gl_surface` (made current, swap interval set), `gl_painter` (functions
//! loaded, shaders compiled), `accesskit`; then for every frame drawn
//! `painted`, `shown` (the window is made visible with its first frame)
//! and `swapped`.

use std::sync::OnceLock;

static NOTE: OnceLock<fn(&'static str)> = OnceLock::new();

/// Call `note` after each step. Only the first call has an effect.
pub fn set(note: fn(&'static str)) {
    let _ = NOTE.set(note);
}

/// A step has finished.
pub(crate) fn done(step: &'static str) {
    if let Some(note) = NOTE.get() {
        note(step);
    }
}
