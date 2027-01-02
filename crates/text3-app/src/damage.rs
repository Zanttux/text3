//! Which parts of the window a frame changes (#742), for the OpenGL
//! renderer's damage-limited frames (`eframe::glow_damage`, patched
//! eframe in `vendor/`).
//!
//! Without a GPU (Mesa llvmpipe) every frame used to be rasterised whole
//! on the CPU: about 9 ms for a typed key in a 1000 × 700 window, four
//! frames a key. Here each frame's triangles are hashed, in drawing order,
//! into 32 px tiles; with a back buffer of known age only the tiles whose
//! hash differs from the frame that buffer holds are cleared and drawn
//! again. A typed key then redraws its line and the status bar's caret
//! position, and the frames egui draws after a key, which change nothing,
//! draw nothing.
//!
//! A tile's hash covers every triangle that can touch it (its bounding
//! box within its clip rectangle) with its vertices, texture and clip
//! rectangle, so a tile is kept only when it would be drawn the same.
//! A texture written in place (a new glyph in egui's font atlas, on most
//! Page Downs) marks the triangles that sample the written texels.
//! Everything is drawn when that cannot be known: an unknown buffer age,
//! a new size, scale or clear color, a texture created or replaced, a
//! texture written since the frame in the back buffer was drawn and
//! before this one, or a paint callback (draws outside meshes).

use std::collections::{HashMap, VecDeque};

use eframe::egui::{ClippedPrimitive, Rect, TextureId, ViewportId, epaint::Primitive};

/// Tile side in pixels.
pub const TILE: u32 = 32;

/// Frames remembered per viewport: buffer ages up to this.
const KEEP: usize = 4;

/// Above this share of the window changed, everything is drawn (one pass
/// instead of several).
const FULL_SHARE: f64 = 0.9;

/// At most this many rectangles a frame (each is a pass over the frame's
/// meshes); more are merged, first those that take in the least besides.
const MAX_RECTS: usize = 8;

/// Unchanged tiles between two changed ones from which they are apart: a
/// large window's text and its scroll bar (#1299).
const GAP: usize = 8;

/// Tiles a rectangle may take in besides what changed when a tile row joins
/// it: lines differ in length, and only much shorter ones are left apart.
const SPARE: u32 = 32;

/// A rectangle in pixels: x0, y0, x1, y1 (exclusive), origin top left.
pub type PxRect = [u32; 4];

/// A texture written before a frame: id, where (`None`: all of it,
/// created or replaced) and the size written, in texels.
pub type TextureWrite = (TextureId, Option<[usize; 2]>, [usize; 2]);

/// What is about to be drawn into one viewport's back buffer.
#[derive(Debug)]
pub struct Frame<'a> {
    pub viewport: ViewportId,
    pub size_px: [u32; 2],
    pub pixels_per_point: f32,
    pub clear_color: [f32; 4],
    pub primitives: &'a [ClippedPrimitive],
    /// Textures written before this frame.
    pub texture_updates: &'a [TextureWrite],
    /// Counts texture writes made outside these frames (immediate
    /// viewports); a change since the back buffer's frame draws all.
    pub writes_elsewhere: u64,
    /// Frames since the back buffer was drawn; 0: unknown.
    pub buffer_age: u32,
}

/// Tile hashes of the last frames of each viewport.
#[derive(Debug, Default)]
pub struct Damage {
    views: HashMap<ViewportId, View>,
    /// Each texture's size, from its last whole upload.
    sizes: HashMap<TextureId, [usize; 2]>,
    /// Frames (of any viewport) that wrote textures so far. Textures are
    /// shared: a write in one viewport's frame changes what another
    /// viewport's older back buffer shows.
    writes: u64,
}

/// What a frame was drawn after: [`Damage::writes`] and the writes made
/// elsewhere, both counted after its own texture writes.
type Writes = (u64, u64);

#[derive(Debug, Default)]
struct View {
    /// Size, scale and clear color the history was drawn with.
    key: Option<([u32; 2], u32, [u32; 4])>,
    /// Tile hashes and the texture writes they were drawn after, newest
    /// first.
    history: VecDeque<(Vec<u64>, Writes)>,
}

/// Texels written this frame: texture, x0, y0, x1, y1 (normalized).
type Written = (TextureId, [f32; 4]);

impl Damage {
    /// The rectangles to draw of `f`: `None` for all of it, empty when
    /// the back buffer already holds it.
    pub fn frame(&mut self, f: &Frame<'_>) -> Option<Vec<PxRect>> {
        let mut whole = false;
        let mut written: Vec<Written> = Vec::new();
        for &(id, pos, [w, h]) in f.texture_updates {
            match (pos, self.sizes.get(&id)) {
                (None, _) => {
                    self.sizes.insert(id, [w, h]);
                    whole = true;
                }
                (Some([x, y]), Some(&[tw, th])) if tw > 0 && th > 0 => {
                    // A texel's margin: bilinear filtering reads up to a
                    // texel beyond a triangle's texture coordinates.
                    let (tw, th) = (tw as f32, th as f32);
                    written.push((
                        id,
                        [
                            (x as f32 - 1.0) / tw,
                            (y as f32 - 1.0) / th,
                            (x + w + 1) as f32 / tw,
                            (y + h + 1) as f32 / th,
                        ],
                    ));
                }
                _ => whole = true,
            }
        }
        // Writes before this frame's own (those mark what samples them).
        let before = (self.writes, f.writes_elsewhere);
        if whole || !written.is_empty() {
            self.writes += 1;
        }
        let drawn_after = (self.writes, f.writes_elsewhere);
        let view = self.views.entry(f.viewport).or_default();
        let key = (
            f.size_px,
            f.pixels_per_point.to_bits(),
            f.clear_color.map(f32::to_bits),
        );
        // Without a known age the history can never be used: skip the work
        // (OpenGL on Windows, GLX without the extension).
        if f.buffer_age == 0 || view.key != Some(key) {
            view.history.clear();
            view.key = Some(key);
            if f.buffer_age == 0 {
                return None;
            }
        }
        let tiles = tiles(f.primitives, f.pixels_per_point, f.size_px, &written);
        let out = match (tiles.as_ref(), view.history.get(f.buffer_age as usize - 1)) {
            // A texture written after the back buffer's frame and before
            // this one (here or in another viewport): triangles drawn the
            // same may now look different.
            (Some((now, marked)), Some((then, writes))) if !whole && *writes == before => {
                rects(now, then, marked, f.size_px)
                    .filter(|r| area(r) < share(f.size_px, FULL_SHARE))
            }
            _ => None,
        };
        match tiles {
            Some((t, _)) => {
                view.history.push_front((t, drawn_after));
                view.history.truncate(KEEP);
            }
            None => view.history.clear(),
        }
        out
    }
}

fn area(rects: &[PxRect]) -> u64 {
    rects
        .iter()
        .map(|r| u64::from(r[2] - r[0]) * u64::from(r[3] - r[1]))
        .sum()
}

fn share([w, h]: [u32; 2], s: f64) -> u64 {
    (f64::from(w) * f64::from(h) * s) as u64
}

#[inline]
fn mix(h: u64, x: u64) -> u64 {
    (h.rotate_left(5) ^ x).wrapping_mul(0x517c_c1b7_2722_0a95)
}

fn pair(a: f32, b: f32) -> u64 {
    u64::from(a.to_bits()) | (u64::from(b.to_bits()) << 32)
}

/// The clip rectangle in pixels as egui_glow rounds it for its scissor.
pub(crate) fn clip_px(r: Rect, ppp: f32, [w, h]: [u32; 2]) -> PxRect {
    let px = |v: f32, max: u32| ((ppp * v).round().max(0.0) as u32).min(max);
    let (x0, y0) = (px(r.min.x, w), px(r.min.y, h));
    [x0, y0, px(r.max.x, w).max(x0), px(r.max.y, h).max(y0)]
}

/// Each tile's hash of the triangles that may touch it, in drawing order,
/// and whether one of them samples `written` texels; `None` for a frame
/// with a paint callback.
fn tiles(
    prims: &[ClippedPrimitive],
    ppp: f32,
    size: [u32; 2],
    written: &[Written],
) -> Option<(Vec<u64>, Vec<bool>)> {
    let cols = size[0].div_ceil(TILE) as usize;
    let rows = size[1].div_ceil(TILE) as usize;
    let mut tiles = vec![0xcbf2_9ce4_8422_2325_u64; cols * rows];
    let mut marked = vec![false; cols * rows];
    for p in prims {
        let clip = clip_px(p.clip_rect, ppp, size);
        if clip[0] >= clip[2] || clip[1] >= clip[3] {
            continue; // egui_glow draws nothing there
        }
        let mesh = match &p.primitive {
            Primitive::Mesh(m) => m,
            Primitive::Callback(_) => return None,
        };
        let texture = match mesh.texture_id {
            TextureId::Managed(n) => n,
            TextureId::User(n) => n ^ (1 << 63),
        };
        let base = mix(
            mix(texture, u64::from(clip[0]) | (u64::from(clip[1]) << 32)),
            u64::from(clip[2]) | (u64::from(clip[3]) << 32),
        );
        let written: Vec<[f32; 4]> = written
            .iter()
            .filter(|(id, _)| *id == mesh.texture_id)
            .map(|(_, r)| *r)
            .collect();
        for tri in mesh.indices.as_chunks::<3>().0 {
            let mut h = base;
            let (mut x0, mut y0) = (f32::INFINITY, f32::INFINITY);
            let (mut x1, mut y1) = (f32::NEG_INFINITY, f32::NEG_INFINITY);
            let (mut u0, mut v0) = (f32::INFINITY, f32::INFINITY);
            let (mut u1, mut v1) = (f32::NEG_INFINITY, f32::NEG_INFINITY);
            for &i in tri {
                let Some(v) = mesh.vertices.get(i as usize) else {
                    return None; // not a valid mesh: draw it all
                };
                x0 = x0.min(v.pos.x);
                x1 = x1.max(v.pos.x);
                y0 = y0.min(v.pos.y);
                y1 = y1.max(v.pos.y);
                u0 = u0.min(v.uv.x);
                u1 = u1.max(v.uv.x);
                v0 = v0.min(v.uv.y);
                v1 = v1.max(v.uv.y);
                h = mix(h, pair(v.pos.x, v.pos.y));
                h = mix(h, pair(v.uv.x, v.uv.y));
                h = mix(h, u64::from(u32::from_le_bytes(v.color.to_array())));
            }
            let samples_written = written
                .iter()
                .any(|r| u0 < r[2] && r[0] < u1 && v0 < r[3] && r[1] < v1);
            // Pixels the triangle can cover, within its clip rectangle.
            let x0 = (x0 * ppp).floor().max(clip[0] as f32);
            let y0 = (y0 * ppp).floor().max(clip[1] as f32);
            let x1 = (x1 * ppp).ceil().min(clip[2] as f32);
            let y1 = (y1 * ppp).ceil().min(clip[3] as f32);
            if !(x0 < x1 && y0 < y1) {
                continue; // also NaN
            }
            let (tx0, ty0) = (x0 as u32 / TILE, y0 as u32 / TILE);
            let (tx1, ty1) = ((x1 as u32 - 1) / TILE, (y1 as u32 - 1) / TILE);
            for ty in ty0..=ty1 {
                let row = ty as usize * cols;
                for tx in tx0..=tx1 {
                    let k = row + tx as usize;
                    tiles[k] = mix(tiles[k], h);
                    marked[k] |= samples_written;
                }
            }
        }
    }
    Some((tiles, marked))
}

/// The tiles that differ between `now` and `then` or are `marked`: per tile
/// row the spans with less than [`GAP`] unchanged tiles between changed ones,
/// joined with the row above while that takes in at most [`SPARE`] others;
/// then merged to at most [`MAX_RECTS`], which may overlap.
fn rects(now: &[u64], then: &[u64], marked: &[bool], [w, h]: [u32; 2]) -> Option<Vec<PxRect>> {
    if now.len() != then.len() || now.len() != marked.len() {
        return None;
    }
    let cols = w.div_ceil(TILE) as usize;
    let mut out: Vec<PxRect> = Vec::new();
    for (ty, ((a, b), m)) in now
        .chunks(cols)
        .zip(then.chunks(cols))
        .zip(marked.chunks(cols))
        .enumerate()
    {
        let mut spans: Vec<(usize, usize)> = Vec::new();
        for i in (0..a.len()).filter(|&i| a[i] != b[i] || m[i]) {
            match spans.last_mut() {
                Some((_, end)) if i - *end < GAP => *end = i + 1,
                _ => spans.push((i, i + 1)),
            }
        }
        for (first, end) in spans {
            let r = [
                first as u32 * TILE,
                ty as u32 * TILE,
                (end as u32 * TILE).min(w),
                ((ty as u32 + 1) * TILE).min(h),
            ];
            let above = out.iter_mut().find(|p| {
                p[3] == r[1]
                    && p[0] < r[2]
                    && r[0] < p[2]
                    && spare(p, &r) <= u64::from(SPARE * TILE * TILE)
            });
            match above {
                Some(p) => *p = around(p, &r),
                None => out.push(r),
            }
        }
    }
    // Looking for the best pairs of very many would take longer than drawing.
    if out.len() > MAX_RECTS * 8 {
        out = vec![out.iter().skip(1).fold(out[0], |a, r| around(&a, r))];
    }
    while out.len() > MAX_RECTS {
        let (mut least, mut pair) = (u64::MAX, (0, 1));
        for (j, b) in out.iter().enumerate() {
            for (i, a) in out[..j].iter().enumerate() {
                let s = spare(a, b);
                if s < least {
                    (least, pair) = (s, (i, j));
                }
            }
        }
        let b = out.swap_remove(pair.1);
        out[pair.0] = around(&out[pair.0], &b);
    }
    Some(out)
}

fn around(a: &PxRect, b: &PxRect) -> PxRect {
    [
        a[0].min(b[0]),
        a[1].min(b[1]),
        a[2].max(b[2]),
        a[3].max(b[3]),
    ]
}

/// Pixels in the rectangle around both beyond the sum of theirs.
fn spare(a: &PxRect, b: &PxRect) -> u64 {
    area(&[around(a, b)]).saturating_sub(area(&[*a, *b]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Color32, Mesh, Pos2, pos2, vec2};

    const SIZE: [u32; 2] = [320, 240];

    /// One mesh of filled rectangles (points; scale 1).
    fn mesh(rects: &[(Rect, Color32)]) -> ClippedPrimitive {
        let mut m = Mesh::default();
        for &(r, c) in rects {
            m.add_colored_rect(r, c);
        }
        ClippedPrimitive {
            clip_rect: Rect::from_min_size(Pos2::ZERO, vec2(1000.0, 1000.0)),
            primitive: Primitive::Mesh(m),
        }
    }

    fn r(x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect::from_min_size(pos2(x, y), vec2(w, h))
    }

    /// A window: a background and two "glyphs".
    fn window(glyph: Color32) -> Vec<ClippedPrimitive> {
        vec![mesh(&[
            (r(0.0, 0.0, 320.0, 240.0), Color32::WHITE),
            (r(40.0, 40.0, 8.0, 12.0), glyph),
            (r(200.0, 200.0, 8.0, 12.0), Color32::BLACK),
        ])]
    }

    fn frame<'a>(prims: &'a [ClippedPrimitive], age: u32) -> Frame<'a> {
        Frame {
            viewport: ViewportId::ROOT,
            size_px: SIZE,
            pixels_per_point: 1.0,
            clear_color: [0.0; 4],
            primitives: prims,
            texture_updates: &[],
            writes_elsewhere: 0,
            buffer_age: age,
        }
    }

    fn sized(prims: &[ClippedPrimitive], size_px: [u32; 2], ppp: f32) -> Frame<'_> {
        Frame {
            size_px,
            pixels_per_point: ppp,
            ..frame(prims, 1)
        }
    }

    #[test]
    fn an_unchanged_frame_draws_nothing_and_a_change_only_its_tiles() {
        let mut d = Damage::default();
        let a = window(Color32::BLACK);
        assert_eq!(d.frame(&frame(&a, 1)), None, "no history yet");
        assert_eq!(d.frame(&frame(&a, 1)), Some(vec![]), "the same frame");
        let b = window(Color32::RED);
        // The glyph at 40..48 × 40..52 lies in tile (1, 1).
        assert_eq!(d.frame(&frame(&b, 1)), Some(vec![[32, 32, 64, 64]]));
        assert_eq!(d.frame(&frame(&b, 1)), Some(vec![]));
    }

    /// With two back buffers (age 2) the change is drawn into both.
    #[test]
    fn the_damage_is_against_the_frame_the_back_buffer_holds() {
        let mut d = Damage::default();
        let a = window(Color32::BLACK);
        let b = window(Color32::RED);
        d.frame(&frame(&a, 1));
        d.frame(&frame(&a, 1));
        assert_eq!(d.frame(&frame(&b, 2)), Some(vec![[32, 32, 64, 64]]));
        // The other buffer still holds `a`.
        assert_eq!(d.frame(&frame(&b, 2)), Some(vec![[32, 32, 64, 64]]));
        assert_eq!(d.frame(&frame(&b, 2)), Some(vec![]));
        assert_eq!(d.frame(&frame(&b, 5)), None, "older than remembered");
    }

    #[test]
    fn everything_is_drawn_when_the_buffer_or_the_frame_is_unknown() {
        let a = window(Color32::BLACK);
        let mut d = Damage::default();
        d.frame(&frame(&a, 1));
        assert_eq!(d.frame(&frame(&a, 0)), None, "age unknown");
        assert_eq!(d.frame(&frame(&a, 1)), None, "history dropped with it");
        assert_eq!(d.frame(&frame(&a, 1)), Some(vec![]));
        let replaced = [(TextureId::Managed(0), None, [64, 64])];
        let mut f = frame(&a, 1);
        f.texture_updates = &replaced;
        assert_eq!(d.frame(&f), None, "a texture replaced");
        assert_eq!(d.frame(&frame(&a, 1)), Some(vec![]));
        let mut f = frame(&a, 1);
        f.size_px = [320, 241];
        assert_eq!(d.frame(&f), None, "resized");
        let mut d = Damage::default();
        d.frame(&frame(&a, 1));
        let mut f = frame(&a, 1);
        f.pixels_per_point = 2.0;
        assert_eq!(d.frame(&f), None, "another scale");
        let mut d = Damage::default();
        d.frame(&frame(&a, 1));
        let mut f = frame(&a, 1);
        f.clear_color = [1.0; 4];
        assert_eq!(d.frame(&f), None, "another clear color");
    }

    /// A new glyph written into the font atlas redraws the triangles that
    /// sample those texels, not the whole window; a write the back buffer
    /// has not seen (older buffer) draws everything.
    #[test]
    fn texture_writes_redraw_what_samples_them() {
        let atlas = TextureId::Managed(0);
        let glyphs = || {
            let mut m = Mesh::default();
            m.add_colored_rect(r(0.0, 0.0, 320.0, 240.0), Color32::WHITE);
            let uv =
                |x: f32| Rect::from_min_size(pos2(x / 64.0, 0.0), vec2(8.0 / 64.0, 8.0 / 64.0));
            m.add_rect_with_uv(r(40.0, 40.0, 8.0, 8.0), uv(16.0), Color32::BLACK);
            m.add_rect_with_uv(r(200.0, 200.0, 8.0, 8.0), uv(32.0), Color32::BLACK);
            vec![ClippedPrimitive {
                clip_rect: r(0.0, 0.0, 1000.0, 1000.0),
                primitive: Primitive::Mesh(m),
            }]
        };
        let g = glyphs();
        let mut d = Damage::default();
        let mut f = |u: &[TextureWrite], age| {
            d.frame(&Frame {
                texture_updates: u,
                ..frame(&g, age)
            })
        };
        assert_eq!(f(&[(atlas, None, [64, 64])], 1), None, "created");
        assert_eq!(f(&[], 1), Some(vec![]));
        // The second glyph's texels (32..40 × 0..8) are written again.
        assert_eq!(
            f(&[(atlas, Some([32, 0]), [8, 8])], 1),
            Some(vec![[192, 192, 224, 224]])
        );
        assert_eq!(f(&[], 1), Some(vec![]));
        // Texels nothing samples.
        assert_eq!(f(&[(atlas, Some([48, 48]), [8, 8])], 1), Some(vec![]));
        // Two back buffers: the other one was drawn before that write.
        assert_eq!(f(&[], 2), None);
        // A texture whose size is not known (never uploaded whole here).
        assert_eq!(f(&[(TextureId::Managed(7), Some([0, 0]), [4, 4])], 1), None);
    }

    /// Textures are shared between viewports: a write in one viewport's
    /// frame, or in an immediate viewport drawn outside these frames,
    /// draws the next frame of another viewport whole.
    #[test]
    fn texture_writes_elsewhere_draw_the_other_viewports_whole() {
        let atlas = TextureId::Managed(0);
        let a = window(Color32::BLACK);
        let other = ViewportId::from_hash_of("other");
        let at = |viewport, u, elsewhere| Frame {
            viewport,
            texture_updates: u,
            writes_elsewhere: elsewhere,
            ..frame(&a, 1)
        };
        let created = [(atlas, None, [64, 64])];
        let glyph = [(atlas, Some([32, 32]), [8, 8])];
        let mut d = Damage::default();
        d.frame(&at(ViewportId::ROOT, &created, 0));
        d.frame(&at(other, &[], 0));
        assert_eq!(d.frame(&at(ViewportId::ROOT, &[], 0)), Some(vec![]));
        assert_eq!(d.frame(&at(other, &[], 0)), Some(vec![]));
        assert_eq!(d.frame(&at(ViewportId::ROOT, &glyph, 0)), Some(vec![]));
        assert_eq!(
            d.frame(&at(other, &[], 0)),
            None,
            "written in the root's frame"
        );
        assert_eq!(d.frame(&at(other, &[], 0)), Some(vec![]));
        assert_eq!(
            d.frame(&at(ViewportId::ROOT, &[], 1)),
            None,
            "written elsewhere"
        );
        assert_eq!(d.frame(&at(ViewportId::ROOT, &[], 1)), Some(vec![]));
    }

    #[test]
    fn a_paint_callback_draws_everything() {
        let mut a = window(Color32::BLACK);
        let mut d = Damage::default();
        d.frame(&frame(&a, 1));
        a.push(ClippedPrimitive {
            clip_rect: r(0.0, 0.0, 10.0, 10.0),
            primitive: Primitive::Callback(eframe::egui::PaintCallback {
                rect: r(0.0, 0.0, 10.0, 10.0),
                callback: std::sync::Arc::new(()),
            }),
        });
        assert_eq!(d.frame(&frame(&a, 1)), None);
        assert_eq!(d.frame(&frame(&a, 1)), None, "every frame with one");
    }

    /// Order matters: the same triangles drawn in another order cover
    /// each other differently.
    #[test]
    fn drawing_order_and_clip_rectangles_count() {
        let x = (r(10.0, 10.0, 10.0, 10.0), Color32::RED);
        let y = (r(12.0, 12.0, 10.0, 10.0), Color32::BLUE);
        let mut d = Damage::default();
        d.frame(&frame(&[mesh(&[x, y])], 1));
        assert_eq!(
            d.frame(&frame(&[mesh(&[y, x])], 1)),
            Some(vec![[0, 0, 32, 32]])
        );
        // The same mesh, clipped smaller.
        let mut clipped = mesh(&[y, x]);
        clipped.clip_rect = r(0.0, 0.0, 15.0, 15.0);
        assert_eq!(d.frame(&frame(&[clipped], 1)), Some(vec![[0, 0, 32, 32]]));
        // A triangle outside its clip rectangle changes nothing.
        let hidden = |c| {
            let mut m = mesh(&[x, (r(100.0, 100.0, 5.0, 5.0), c)]);
            m.clip_rect = r(0.0, 0.0, 50.0, 50.0);
            m
        };
        d.frame(&frame(&[hidden(Color32::RED)], 1));
        assert_eq!(d.frame(&frame(&[hidden(Color32::GREEN)], 1)), Some(vec![]));
    }

    /// A key typed at the top and the caret position in the status bar:
    /// two rectangles, not one from the top to the bottom.
    #[test]
    fn far_apart_changes_are_separate_rectangles_and_large_ones_draw_all() {
        let text = |c| {
            vec![mesh(&[
                (r(0.0, 0.0, 320.0, 240.0), Color32::WHITE),
                (r(4.0, 4.0, 8.0, 12.0), c),
                (r(290.0, 228.0, 8.0, 10.0), c),
            ])]
        };
        let mut d = Damage::default();
        d.frame(&frame(&text(Color32::BLACK), 1));
        assert_eq!(
            d.frame(&frame(&text(Color32::RED), 1)),
            Some(vec![[0, 0, 32, 32], [288, 224, 320, 240]])
        );
        // A new page: most of the window, drawn in one pass.
        let page = |c| vec![mesh(&[(r(0.0, 0.0, 320.0, 230.0), c)])];
        d.frame(&frame(&page(Color32::BLACK), 1));
        assert_eq!(d.frame(&frame(&page(Color32::RED), 1)), None);
    }

    /// Scrolling a large window changes the text at the left and the scroll
    /// bar at the right; the empty middle stays (#1299).
    #[test]
    fn text_and_scroll_bar_are_apart_and_the_middle_stays() {
        let size = [3840, 2112];
        let window = |step: f32, line: f32| {
            let mut shapes = vec![(r(0.0, 0.0, 3840.0, 2112.0), Color32::WHITE)];
            shapes.extend((0..60).map(|i| {
                let w = 500.0 + step + f32::from(i as u8 % 7) * 40.0;
                (
                    r(40.0, 64.0 + f32::from(i as u8) * 32.0, w, 20.0),
                    Color32::BLACK,
                )
            }));
            shapes.push((r(3830.0, 100.0 + step * 9.0, 8.0, 60.0), Color32::GRAY));
            shapes.push((r(0.0, line, 3800.0, 20.0), Color32::GRAY));
            let mut m = mesh(&shapes);
            m.clip_rect = r(0.0, 0.0, 3840.0, 2112.0);
            vec![m]
        };
        let mut d = Damage::default();
        d.frame(&sized(&window(0.0, 640.0), size, 1.0));
        let got = d.frame(&sized(&window(1.0, 1280.0), size, 1.0)).unwrap();
        assert!(got.len() <= MAX_RECTS, "{got:?}");
        assert!(area(&got) < share(size, 0.3), "{got:?}");
        for (x, y) in [
            (40, 64),
            (500, 1970),
            (3835, 105),
            (2000, 650),
            (2000, 1290),
        ] {
            let inside = |r: &PxRect| r[0] <= x && x < r[2] && r[1] <= y && y < r[3];
            assert!(got.iter().any(inside), "{x}, {y} not in {got:?}");
        }
    }

    /// Whatever changed is drawn, in at most [`MAX_RECTS`] parts.
    #[test]
    fn every_changed_tile_is_in_a_rectangle() {
        let mut seed = 7u64;
        let mut next = |n: u64| {
            seed = mix(seed, 0x9e37) ^ (seed >> 29);
            seed % n
        };
        for round in 0..2000 {
            let (cols, rows) = (1 + next(120) as u32, 1 + next(70) as u32);
            let size = [cols * TILE - next(31) as u32, rows * TILE - next(31) as u32];
            let n = (cols * rows) as usize;
            let (then, mut now) = (vec![0; n], vec![0; n]);
            let mut marked = vec![false; n];
            for _ in 0..next(1 + round % 90) {
                let k = next(n as u64) as usize;
                if next(4) == 0 {
                    marked[k] = true;
                } else {
                    now[k] = 1;
                }
            }
            let got = rects(&now, &then, &marked, size).unwrap();
            assert!(got.len() <= MAX_RECTS);
            for k in (0..n).filter(|&k| now[k] == 1 || marked[k]) {
                let (x, y) = (k as u32 % cols * TILE, k as u32 / cols * TILE);
                let (x1, y1) = ((x + TILE).min(size[0]), (y + TILE).min(size[1]));
                let around = |r: &PxRect| r[0] <= x && x1 <= r[2] && r[1] <= y && y1 <= r[3];
                assert!(
                    got.iter().any(around),
                    "tile {k} of {cols} x {rows}: {got:?}"
                );
            }
            assert!(
                got.iter()
                    .all(|r| r[0] < r[2] && r[2] <= size[0] && r[1] < r[3] && r[3] <= size[1])
            );
        }
    }

    /// Changes in many rows that do not touch are merged into their
    /// bounding box: each rectangle is a pass over the frame's meshes.
    #[test]
    fn many_rectangles_merge_to_a_few_around_them_all() {
        let rows = |c| {
            let mut v = vec![(r(0.0, 0.0, 320.0, 320.0), Color32::WHITE)];
            for i in 0..10 {
                let x = if i % 2 == 0 { 40.0 } else { 240.0 };
                v.push((r(x, 32.0 * i as f32 + 2.0, 4.0, 4.0), c));
            }
            vec![mesh(&v)]
        };
        let (a, b) = (rows(Color32::BLACK), rows(Color32::RED));
        let mut d = Damage::default();
        d.frame(&sized(&a, [320, 320], 1.0));
        let got = d.frame(&sized(&b, [320, 320], 1.0)).unwrap();
        assert_eq!(got.len(), MAX_RECTS);
        for i in 0..10 {
            let tile = [if i % 2 == 0 { 32 } else { 224 }, 32 * i];
            let inside = |r: &PxRect| {
                r[0] <= tile[0] && tile[0] + 32 <= r[2] && r[1] <= tile[1] && tile[1] + 32 <= r[3]
            };
            assert!(got.iter().any(inside), "{tile:?} not in {got:?}");
        }
    }

    /// Fractional scales: the clip rectangle and the tiles are in pixels,
    /// rounded as egui_glow rounds its scissor.
    #[test]
    fn tiles_are_in_pixels_at_any_scale() {
        let a = window(Color32::BLACK);
        let b = window(Color32::RED);
        let mut d = Damage::default();
        d.frame(&sized(&a, [480, 360], 1.5));
        // 40..48 × 40..52 points → 60..72 × 60..78 pixels: tiles 1..2.
        assert_eq!(
            d.frame(&sized(&b, [480, 360], 1.5)),
            Some(vec![[32, 32, 96, 96]])
        );
    }
}
