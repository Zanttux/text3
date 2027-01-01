//! Whether an X server lets OpenGL draw on the GPU (#874), asked only
//! where the computer has a DRM render node.
//!
//! A render node is not enough: a virtual display (Xvfb), a remote desktop
//! server or a virtual machine's 2D display may not share it, and Mesa then
//! draws in software (llvmpipe) on a computer with a GPU. Drivers are
//! reached through an extension of the X server; without any of them the
//! window is made through EGL, which tells the back buffer's age
//! (damage-limited frames, [`crate::damage`]).

/// The extensions through which a driver draws on the GPU: Mesa's (DRI3,
/// and DRI2 with older servers) and NVIDIA's own.
const DRIVERS: [&[u8]; 3] = [b"DRI3", b"DRI2", b"NV-GLX"];

/// Whether an X server with these extensions shares a GPU.
#[cfg_attr(not(all(unix, not(target_vendor = "apple"))), allow(dead_code))]
fn shares_gpu<'a>(mut extensions: impl Iterator<Item = &'a [u8]>) -> bool {
    extensions.any(|e| DRIVERS.contains(&e))
}

/// Whether the X server of `DISPLAY` shares a GPU; `true` (draw as on any
/// computer with one) when it cannot be asked.
#[cfg(all(unix, not(target_vendor = "apple")))]
pub fn x_server_shares_gpu() -> bool {
    use x11rb::protocol::xproto::ConnectionExt as _;
    let Ok((conn, _)) = x11rb::connect(None) else {
        return true;
    };
    let Ok(Ok(list)) = conn.list_extensions().map(|c| c.reply()) else {
        return true;
    };
    shares_gpu(list.names.iter().map(|s| s.name.as_slice()))
}

#[cfg(test)]
mod tests {
    use super::shares_gpu;

    fn with(names: &[&str]) -> bool {
        shares_gpu(names.iter().map(|n| n.as_bytes()))
    }

    /// Lists as `xdpyinfo` shows them (shortened).
    #[test]
    fn an_x_server_without_a_driver_extension_draws_in_software() {
        // Xvfb 21.1.22 on a computer with an AMD GPU and a render node.
        assert!(!with(&["BIG-REQUESTS", "GLX", "Present", "RANDR"]));
        assert!(!with(&[]));
        // TigerVNC 1.15 on the same computer: radeonsi.
        assert!(with(&["GLX", "DRI3", "Present"]));
        assert!(with(&["GLX", "DRI2"]));
        assert!(with(&["GLX", "NV-GLX"]));
    }
}
