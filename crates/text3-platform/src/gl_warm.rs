//! Windows: load the OpenGL driver on a helper thread while the main
//! thread is still starting (#554).
//!
//! The first pixel-format call in a process makes `opengl32.dll` load the
//! graphics card's OpenGL driver (its ICD: AMD's `atio6axx.dll`, NVIDIA's
//! `nvoglv64.dll`, Intel's `ig*icd64.dll`, or the OpenGL-on-Direct3D 12
//! mapping layer in a virtual machine). The window library makes that call
//! on the main thread after it has created the event loop and the window,
//! and waits for it. Asking for one pixel format of the screen here, at
//! the start of `main`, loads the driver meanwhile; the library's own call
//! then finds it loaded.
//!
//! No window, context or pixel format is made: describing a format of the
//! screen's device context only reads. Any failure just ends the thread,
//! and the main thread loads the driver itself, as before.

use windows_sys::Win32::Graphics::Gdi::{GetDC, ReleaseDC};
use windows_sys::Win32::Graphics::OpenGL::{DescribePixelFormat, PIXELFORMATDESCRIPTOR};

/// Start loading the OpenGL driver on a helper thread; returns at once.
/// `note("gl_driver")` is called on that thread once the driver is loaded
/// (for the start-up timings).
pub fn warm_opengl(note: fn(&'static str)) {
    let _ = std::thread::Builder::new()
        .name("text3-gl-driver".into())
        .spawn(move || {
            if describe_screen_format() {
                note("gl_driver");
            }
        });
}

/// Describe pixel format 1 of the screen's device context, which loads
/// the display adapter's OpenGL driver. False if there is none.
fn describe_screen_format() -> bool {
    // SAFETY: a null window gives the screen's device context, released
    // below; null on failure, checked.
    #[allow(unsafe_code)]
    let hdc = unsafe { GetDC(std::ptr::null_mut()) };
    if hdc.is_null() {
        return false;
    }
    // SAFETY: plain integers; any bit pattern, zero included, is valid.
    #[allow(unsafe_code)]
    let mut pfd: PIXELFORMATDESCRIPTOR = unsafe { std::mem::zeroed() };
    // SAFETY: `hdc` is the live screen DC; at most `size_of` bytes are
    // written into `pfd`, which lives for the call. 0 means no formats.
    #[allow(unsafe_code)]
    let formats =
        unsafe { DescribePixelFormat(hdc, 1, size_of::<PIXELFORMATDESCRIPTOR>() as u32, &mut pfd) };
    // SAFETY: releases the screen DC got above, once.
    #[allow(unsafe_code)]
    unsafe {
        ReleaseDC(std::ptr::null_mut(), hdc)
    };
    formats > 0
}

#[cfg(test)]
mod tests {
    /// Runs the unsafe calls on Windows CI; whether the runner has an
    /// OpenGL pixel format is not asserted.
    #[test]
    fn describing_the_screen_format_returns() {
        let _ = super::describe_screen_format();
    }
}
