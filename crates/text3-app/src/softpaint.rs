//! Text³'s windows under X11, drawn on the processor (#292): only the
//! parts that changed ([`crate::damage`]) are drawn ([`crate::cpuraster`])
//! and sent to the X server.
//!
//! The window keeps no copy of itself: when the server uncovers a part, it
//! is sent again from here. This has its own connection to the server, as
//! winit does not say which part was uncovered.

use std::{
    collections::HashMap,
    os::{
        fd::{AsFd as _, OwnedFd},
        unix::net::UnixStream,
    },
};

use eframe::{
    egui::{Color32, ColorImage, ViewportId},
    soft,
};
use raw_window_handle::RawWindowHandle;
use text3_platform::shared_pixels::SharedPixels;
use x11rb::{
    connection::{Connection as _, RequestConnection as _},
    protocol::{
        Event,
        shm::{self, ConnectionExt as _},
        xproto::{
            ChangeWindowAttributesAux, ConnectionExt as _, CreateGCAux, EventMask, ImageFormat,
            ImageOrder,
        },
    },
    rust_connection::RustConnection,
};

use crate::{
    cpuraster::{Raster, Target},
    damage::{self, Damage, PxRect},
};

/// A part of a window to send.
fn whole([w, h]: [u32; 2]) -> PxRect {
    [0, 0, w, h]
}

/// Where a window's pixels are kept.
#[derive(Debug)]
enum Pixels {
    /// Memory the X server reads too.
    Shared(SharedPixels, shm::Seg),
    /// The server is on another computer or does not share memory: every
    /// part is sent to it.
    Own(Vec<u32>),
}

impl Pixels {
    fn get(&mut self) -> &mut [u32] {
        match self {
            Self::Shared(p, _) => p.pixels(),
            Self::Own(p) => p,
        }
    }
}

#[derive(Debug)]
struct View {
    size: [u32; 2],
    pixels: Pixels,
    /// Drawn and not yet sent.
    unsent: Vec<PxRect>,
    window: Option<Shown>,
}

impl Default for View {
    fn default() -> Self {
        Self {
            size: [0; 2],
            pixels: Pixels::Own(Vec::new()),
            unsent: Vec::new(),
            window: None,
        }
    }
}

/// The X window a viewport is shown in.
#[derive(Debug)]
struct Shown {
    id: u32,
    depth: u8,
    gc: u32,
}

/// Draws and shows the windows.
#[derive(Debug)]
pub struct SoftPaint {
    conn: RustConnection,
    /// Whether the server makes memory to share (MIT-SHM 1.2).
    shares: bool,
    /// An error of the server has been written out.
    told: bool,
    raster: Raster,
    damage: Damage,
    views: HashMap<ViewportId, View>,
}

impl SoftPaint {
    /// `None` when this X server cannot be drawn to like this: OpenGL then.
    pub fn new() -> Option<Self> {
        let (conn, screen) = x11rb::connect(None).ok()?;
        let setup = conn.setup();
        let root = &setup.roots[screen];
        let visual = root
            .allowed_depths
            .iter()
            .flat_map(|d| &d.visuals)
            .find(|v| v.visual_id == root.root_visual)?;
        let fits = setup.image_byte_order == ImageOrder::LSB_FIRST
            && root.root_depth == 24
            && (visual.red_mask, visual.green_mask, visual.blue_mask)
                == (0xFF_00_00, 0xFF_00, 0xFF)
            && setup
                .pixmap_formats
                .iter()
                .any(|f| f.depth == 24 && f.bits_per_pixel == 32);
        if !fits {
            return None;
        }
        // A server on another computer, or reached through ssh, cannot be
        // given memory: over TCP, sending it would end the connection.
        let here = conn
            .stream()
            .as_fd()
            .try_clone_to_owned()
            .is_ok_and(is_local_socket);
        let shares = here
            && conn
                .shm_query_version()
                .ok()
                .and_then(|c| c.reply().ok())
                .is_some_and(|v| (v.major_version, v.minor_version) >= (1, 2));
        Some(Self {
            conn,
            shares,
            told: false,
            raster: Raster::default(),
            damage: Damage::default(),
            views: HashMap::new(),
        })
    }

    /// Room for `len` pixels, shared with the server if it can be.
    fn room(&self, len: usize) -> Pixels {
        let shared = || {
            let (pixels, fd) = SharedPixels::new(len).ok()?;
            let seg = self.conn.generate_id().ok()?;
            let attached = self.conn.shm_attach_fd(seg, fd, true).ok()?;
            attached.check().ok()?;
            Some(Pixels::Shared(pixels, seg))
        };
        (self.shares && len > 0)
            .then(shared)
            .flatten()
            .unwrap_or_else(|| Pixels::Own(vec![0; len]))
    }

    /// Give back what `pixels` holds in the server.
    fn free(&self, pixels: &Pixels) {
        if let Pixels::Shared(_, seg) = pixels {
            let _ = self.conn.shm_detach(*seg);
        }
    }

    /// Send what is drawn and not yet sent.
    fn send(&mut self, viewport: ViewportId) -> Result<(), String> {
        let Some(view) = self.views.get_mut(&viewport) else {
            return Ok(());
        };
        let Some(shown) = &view.window else {
            return Ok(());
        };
        let max = self.conn.maximum_request_bytes().saturating_sub(64);
        for r in to_send(&std::mem::take(&mut view.unsent), view.size) {
            let w = r[2] - r[0];
            let pixels = match &view.pixels {
                Pixels::Own(p) => p,
                Pixels::Shared(_, seg) => {
                    self.conn
                        .shm_put_image(
                            shown.id,
                            shown.gc,
                            view.size[0] as u16,
                            view.size[1] as u16,
                            r[0] as u16,
                            r[1] as u16,
                            w as u16,
                            (r[3] - r[1]) as u16,
                            r[0] as i16,
                            r[1] as i16,
                            shown.depth,
                            ImageFormat::Z_PIXMAP.into(),
                            false,
                            *seg,
                            0,
                        )
                        .map_err(text)?;
                    continue;
                }
            };
            let rows = ((max / (w as usize * 4)).max(1) as u32).min(r[3] - r[1]);
            let mut y = r[1];
            while y < r[3] {
                let part = [r[0], y, r[2], (y + rows).min(r[3])];
                self.conn
                    .put_image(
                        ImageFormat::Z_PIXMAP,
                        shown.id,
                        shown.gc,
                        w as u16,
                        (part[3] - y) as u16,
                        r[0] as i16,
                        y as i16,
                        0,
                        shown.depth,
                        &bytes(pixels, view.size[0], part),
                    )
                    .map_err(text)?;
                y = part[3];
            }
        }
        self.conn.flush().map_err(text)
    }

    /// Wait until the server has read what was sent, and note the parts of
    /// the windows it has uncovered since last asked.
    fn settle(&mut self) -> Result<(), String> {
        // What winit has been told of has reached this connection too once
        // the server answers; it also bounds what is on its way.
        self.conn
            .get_input_focus()
            .map_err(text)?
            .reply()
            .map_err(text)?;
        while let Some(event) = self.conn.poll_for_event().map_err(text)? {
            match event {
                Event::Expose(e) => {
                    let (x, y) = (u32::from(e.x), u32::from(e.y));
                    let part = [x, y, x + u32::from(e.width), y + u32::from(e.height)];
                    uncovered(&mut self.views, e.window, part);
                }
                // Not worth ending an editor for; once is enough to tell.
                Event::Error(e) if !self.told => {
                    self.told = true;
                    eprintln!("text3: the X server refused to draw: {e:?}");
                }
                _ => {}
            }
        }
        Ok(())
    }
}

/// Part of a window lost its picture: send it again with the window's next
/// frame, which winit asks for too.
fn uncovered(views: &mut HashMap<ViewportId, View>, window: u32, part: PxRect) {
    let shown_there = |v: &&mut View| v.window.as_ref().is_some_and(|w| w.id == window);
    if let Some(view) = views.values_mut().find(shown_there) {
        view.unsent.push(part);
    }
}

/// Whether the socket is one between programs of this computer.
fn is_local_socket(socket: OwnedFd) -> bool {
    UnixStream::from(socket).local_addr().is_ok()
}

fn text(e: impl std::fmt::Display) -> String {
    e.to_string()
}

/// The pixels of `r`, as the server takes them.
fn bytes(pixels: &[u32], width: u32, r: PxRect) -> Vec<u8> {
    let mut out = Vec::with_capacity(((r[2] - r[0]) * (r[3] - r[1]) * 4) as usize);
    for y in r[1]..r[3] {
        let row = (y * width) as usize;
        for p in &pixels[row + r[0] as usize..row + r[2] as usize] {
            out.extend_from_slice(&p.to_le_bytes());
        }
    }
    out
}

/// `rects` within the window, those inside another one left out.
fn to_send(rects: &[PxRect], [w, h]: [u32; 2]) -> Vec<PxRect> {
    let mut out: Vec<PxRect> = Vec::new();
    for r in rects {
        let r = [r[0], r[1], r[2].min(w), r[3].min(h)];
        let inside =
            |a: &PxRect, b: &PxRect| a[0] >= b[0] && a[1] >= b[1] && a[2] <= b[2] && a[3] <= b[3];
        if r[0] >= r[2] || r[1] >= r[3] || out.iter().any(|o| inside(&r, o)) {
            continue;
        }
        out.retain(|o| !inside(o, &r));
        out.push(r);
    }
    out
}

impl soft::Painter for SoftPaint {
    fn max_texture_side(&self) -> usize {
        // Mesa's software OpenGL has the same.
        16384
    }

    fn paint(&mut self, f: &soft::Frame<'_>) {
        let writes: Vec<damage::TextureWrite> = f
            .textures
            .set
            .iter()
            .flat_map(|(id, deltas)| deltas.iter().map(|d| (*id, d.pos, d.image.size())))
            .collect();
        self.raster.set_textures(f.textures);
        let fresh = self
            .views
            .get(&f.viewport_id)
            .is_none_or(|v| v.size != f.size_px);
        if fresh {
            let room = self.room(f.size_px[0] as usize * f.size_px[1] as usize);
            let view = self.views.entry(f.viewport_id).or_default();
            let old = std::mem::replace(&mut view.pixels, room);
            view.size = f.size_px;
            view.unsent.clear();
            self.free(&old);
        }
        let view = self.views.entry(f.viewport_id).or_default();
        let rects = self
            .damage
            .frame(&damage::Frame {
                viewport: f.viewport_id,
                size_px: f.size_px,
                pixels_per_point: f.pixels_per_point,
                clear_color: f.clear_color,
                primitives: f.primitives,
                texture_updates: &writes,
                writes_elsewhere: 0,
                // The pixels kept are always the last frame's.
                buffer_age: 1,
            })
            // Nothing is drawn yet in pixels just made.
            .filter(|_| !fresh)
            .unwrap_or_else(|| vec![whole(f.size_px)]);
        let [r, g, b, _] = f
            .clear_color
            .map(|c| (c.clamp(0.0, 1.0) * 255.0).round() as u8);
        self.raster.draw(
            &mut Target {
                size: view.size,
                pixels: view.pixels.get(),
            },
            f.primitives,
            f.pixels_per_point,
            Color32::from_rgb(r, g, b),
            &rects,
        );
        view.unsent.extend(rects);
        self.raster.free_textures(f.textures);
    }

    fn present(&mut self, viewport: ViewportId, window: RawWindowHandle) -> Result<(), String> {
        let id = match window {
            RawWindowHandle::Xlib(h) => h.window as u32,
            RawWindowHandle::Xcb(h) => h.window.get(),
            _ => return Err("not an X11 window".into()),
        };
        let Some(view) = self.views.get_mut(&viewport) else {
            return Ok(());
        };
        if view.window.as_ref().is_none_or(|w| w.id != id) {
            let depth = self
                .conn
                .get_geometry(id)
                .map_err(text)?
                .reply()
                .map_err(text)?
                .depth;
            let gc = self.conn.generate_id().map_err(text)?;
            self.conn
                .create_gc(gc, id, &CreateGCAux::new().graphics_exposures(0))
                .map_err(text)?;
            self.conn
                .change_window_attributes(
                    id,
                    &ChangeWindowAttributesAux::new().event_mask(EventMask::EXPOSURE),
                )
                .map_err(text)?;
            if let Some(old) = view.window.replace(Shown { id, depth, gc }) {
                let _ = self.conn.free_gc(old.gc);
            }
            view.unsent = vec![whole(view.size)];
        }
        self.send(viewport)?;
        // After the frame is on its way, not before: asking waits for the
        // server. What it uncovered is sent again, and read too before the
        // next frame is drawn over it.
        self.settle()?;
        while self
            .views
            .get(&viewport)
            .is_some_and(|v| !v.unsent.is_empty())
        {
            self.send(viewport)?;
            self.settle()?;
        }
        Ok(())
    }

    fn retain(&mut self, open: &dyn Fn(ViewportId) -> bool) {
        let gone: Vec<ViewportId> = self.views.keys().copied().filter(|id| !open(*id)).collect();
        for id in gone {
            let Some(view) = self.views.remove(&id) else {
                continue;
            };
            self.free(&view.pixels);
            if let Some(w) = view.window {
                let _ = self.conn.free_gc(w.gc);
            }
        }
    }

    fn screenshot(&mut self, viewport: ViewportId) -> ColorImage {
        let Some(v) = self.views.get_mut(&viewport) else {
            return ColorImage::default();
        };
        let pixels = v
            .pixels
            .get()
            .iter()
            .map(|p| Color32::from_rgb((p >> 16) as u8, (p >> 8) as u8, *p as u8))
            .collect();
        ColorImage::new(v.size.map(|s| s as usize), pixels)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_part_is_sent_as_its_rows_in_blue_green_red_order() {
        let pixels: Vec<u32> = (0..12).map(|i| 0x0A_0B_00 + i).collect();
        let sent = bytes(&pixels, 4, [1, 1, 3, 3]);
        let blue: Vec<u8> = sent.iter().step_by(4).copied().collect();
        assert_eq!(blue, [5, 6, 9, 10]);
        assert_eq!(sent[..4], [5, 0x0B, 0x0A, 0]);
    }

    #[test]
    fn memory_is_shared_only_through_a_local_socket() {
        let (local, _other) = UnixStream::pair().unwrap();
        assert!(is_local_socket(local.into()));
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let tcp = std::net::TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        assert!(!is_local_socket(tcp.into()));
    }

    #[test]
    fn an_animation_keeps_to_the_monitor_and_input_does_not_wait() {
        use std::time::{Duration, Instant};
        let pace = soft::Pace::default();
        let (root, other) = (ViewportId::ROOT, ViewportId::from_hash_of("other"));
        let t = Instant::now();
        let ms = Duration::from_millis;
        assert_eq!(pace.at(root, t), t, "no frame yet");
        pace.begun(root, t, Some(100_000));
        assert_eq!(pace.at(root, t), t + ms(10));
        assert_eq!(pace.at(root, t + ms(3)), t + ms(10));
        assert_eq!(pace.at(root, t + ms(30)), t + ms(30), "later is later");
        assert_eq!(pace.at(other, t), t, "each window on its own");
        // Unknown, or nonsense from a virtual display: 60 Hz.
        for rate in [None, Some(0), Some(1_000), Some(u32::MAX)] {
            pace.begun(root, t, rate);
            let wait = pace.at(root, t) - t;
            assert!(wait > ms(16) && wait < ms(17), "{rate:?}: {wait:?}");
        }
        pace.retain(&|id| id != root);
        assert_eq!(pace.at(root, t), t);
    }

    #[test]
    fn an_uncovered_part_waits_for_its_own_window() {
        let other = ViewportId::from_hash_of("other");
        let mut views = HashMap::new();
        for (viewport, id) in [(ViewportId::ROOT, 7), (other, 8)] {
            let view = View {
                window: Some(Shown {
                    id,
                    depth: 24,
                    gc: 0,
                }),
                ..View::default()
            };
            views.insert(viewport, view);
        }
        uncovered(&mut views, 8, [1, 2, 3, 4]);
        uncovered(&mut views, 9, [5, 5, 6, 6]);
        assert_eq!(views[&other].unsent, [[1, 2, 3, 4]]);
        assert!(views[&ViewportId::ROOT].unsent.is_empty());
    }

    #[test]
    fn parts_outside_the_window_or_inside_another_are_not_sent() {
        let r = to_send(
            &[
                [2, 2, 4, 4],
                [0, 0, 8, 8],
                [1, 1, 3, 3],
                [90, 0, 99, 9],
                [5, 5, 99, 99],
            ],
            [50, 50],
        );
        assert_eq!(r, [[0, 0, 8, 8], [5, 5, 50, 50]]);
    }
}
