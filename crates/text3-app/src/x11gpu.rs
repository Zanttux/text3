//! Whether OpenGL can only draw in software on this X11 system (#742,
//! #874); the window is then made through EGL, which tells the back
//! buffer's age (damage-limited frames, [`crate::damage`]).
//!
//! Without a DRM render node there is no GPU to draw with. With one it
//! depends on the X server: a virtual display (Xvfb), a remote desktop
//! server or a virtual machine's 2D display may not share it, and Mesa then
//! draws in software (llvmpipe) on a computer with a GPU. Drivers are
//! reached through an extension of the X server.

/// The extensions through which a driver draws on the GPU: Mesa's (DRI3,
/// and DRI2 with older servers) and NVIDIA's own.
const DRIVERS: [&[u8]; 3] = [b"DRI3", b"DRI2", b"NV-GLX"];

/// Whether to expect software drawing. `preload` is `LD_PRELOAD`;
/// `extensions` asks the X server for its list (`None`: no answer), only
/// when the answer matters.
#[cfg_attr(not(all(unix, not(target_vendor = "apple"))), allow(dead_code))]
fn software(
    render_node: bool,
    preload: &str,
    extensions: impl FnOnce() -> Option<Vec<Vec<u8>>>,
) -> bool {
    // VirtualGL (`vglrun`) takes GLX to the GPU past an X server without a
    // driver; EGL might miss it.
    if preloads_virtual_gl(preload) {
        return false;
    }
    if !render_node {
        return true;
    }
    extensions().is_some_and(|e| !e.iter().any(|e| DRIVERS.contains(&e.as_slice())))
}

/// Whether the program was started with VirtualGL, to draw on a GPU.
#[cfg(all(unix, not(target_vendor = "apple")))]
pub fn virtual_gl() -> bool {
    std::env::var_os("LD_PRELOAD").is_some_and(|p| preloads_virtual_gl(&p.to_string_lossy()))
}

#[cfg_attr(not(all(unix, not(target_vendor = "apple"))), allow(dead_code))]
fn preloads_virtual_gl(preload: &str) -> bool {
    preload.contains("vglfaker")
}

/// Whether Mesa can only draw in software with the X server of `DISPLAY`.
/// When the X server cannot be asked: no, as on any computer with a GPU.
#[cfg(all(unix, not(target_vendor = "apple")))]
pub fn draws_in_software() -> bool {
    let render_node = std::fs::read_dir("/dev/dri").is_ok_and(|d| {
        d.flatten()
            .any(|e| e.file_name().to_string_lossy().starts_with("renderD"))
    });
    let preload = std::env::var_os("LD_PRELOAD").unwrap_or_default();
    software(render_node, &preload.to_string_lossy(), || {
        use x11rb::protocol::xproto::ConnectionExt as _;
        let (conn, _) = x11rb::connect(None).ok()?;
        let list = conn.list_extensions().ok()?.reply().ok()?;
        Some(list.names.into_iter().map(|s| s.name).collect())
    })
}

#[cfg(test)]
mod tests {
    use super::{preloads_virtual_gl, software};

    fn with(names: &[&str]) -> bool {
        let names = names.iter().map(|n| n.as_bytes().to_vec()).collect();
        software(true, "", || Some(names))
    }

    /// Lists as `xdpyinfo` shows them (shortened).
    #[test]
    fn with_a_render_node_the_x_servers_extensions_decide() {
        // Xvfb 21.1.22 on a computer with an AMD GPU and a render node.
        assert!(with(&["BIG-REQUESTS", "GLX", "Present", "RANDR"]));
        // TigerVNC 1.15 on the same computer: radeonsi.
        assert!(!with(&["GLX", "DRI3", "Present"]));
        assert!(!with(&["GLX", "DRI2"]));
        assert!(!with(&["GLX", "NV-GLX"]));
        assert!(!software(true, "", || None), "no answer: as with a GPU");
    }

    #[test]
    fn the_x_server_is_asked_only_when_it_decides() {
        assert!(software(false, "", || unreachable!()), "no GPU at all");
        let vgl = "libdlfaker.so:libvglfaker.so";
        assert!(preloads_virtual_gl(vgl) && !preloads_virtual_gl("libjemalloc.so"));
        assert!(!software(true, vgl, || unreachable!()), "VirtualGL");
        assert!(!software(false, vgl, || unreachable!()), "VirtualGL");
    }
}
