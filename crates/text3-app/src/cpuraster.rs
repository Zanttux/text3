//! Draws egui's triangles on the processor (#292), for systems where
//! OpenGL would itself draw in software.
//!
//! The rules are those of the OpenGL renderer: a pixel belongs to a
//! triangle when its centre does (a shared edge draws it once), a texture's
//! color times the vertex color is laid over what is there, premultiplied
//! and in gamma space. Dithering is left out. Most of a text editor's
//! frame is glyphs and plain areas, upright rectangles of one color: those
//! skip the interpolation.

use std::collections::HashMap;

use eframe::egui::{
    ClippedPrimitive, Color32, ImageData, Mesh, TextureFilter, TextureId, TexturesDelta,
    epaint::{ImageDelta, Primitive, Vertex},
};

use crate::damage::{PxRect, clip_px};

/// A texture's texels, premultiplied.
#[derive(Debug)]
struct Texture {
    size: [usize; 2],
    texels: Vec<Color32>,
    nearest: bool,
}

/// The textures egui has handed over.
#[derive(Debug, Default)]
pub struct Raster {
    textures: HashMap<TextureId, Texture>,
}

/// The window's pixels, `0x00RRGGBB`, row by row.
#[derive(Debug)]
pub struct Target<'a> {
    pub size: [u32; 2],
    pub pixels: &'a mut [u32],
}

/// Triangles looked at together: about a third of a line of text.
const GROUP: usize = 64;

/// The smallest rectangle around each [`GROUP`] of a mesh's triangles, so
/// that a part of the window is drawn without going through all of them.
struct Groups(Vec<[f32; 4]>);

impl Groups {
    fn of(p: &ClippedPrimitive) -> Self {
        let Primitive::Mesh(m) = &p.primitive else {
            return Self(Vec::new());
        };
        // `f32::min`, not a comparison: measured seven times as fast on an
        // AMD Opteron X3418 (#1284).
        let around = |tris: &[u32]| {
            let mut r = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
            for v in tris.iter().filter_map(|i| m.vertices.get(*i as usize)) {
                r = [
                    r[0].min(v.pos.x),
                    r[1].min(v.pos.y),
                    r[2].max(v.pos.x),
                    r[3].max(v.pos.y),
                ];
            }
            r
        };
        Self(m.indices.chunks(GROUP * 3).map(around).collect())
    }
}

/// Whole rows of the window, for one thread.
struct Band<'a> {
    width: u32,
    first_row: u32,
    pixels: &'a mut [u32],
}

/// Pixels to draw from which on more threads are worth starting.
const SPLIT: u64 = 150_000;

/// Pixels drawn to the end before the next ones: what is laid over them
/// finds them in the processor's cache. Backgrounds lie on each other, and
/// each pass over a whole large window waits for the memory.
const STRIP: u32 = 1 << 16;

/// Rows of a part `width` pixels wide to draw at a time.
fn strip_rows(width: u32) -> u32 {
    (STRIP / width.max(1)).max(8)
}

/// More threads than this gain little: memory is the limit.
const MAX_THREADS: usize = 4;

impl Raster {
    /// Textures created or changed before a frame.
    pub fn set_textures(&mut self, delta: &TexturesDelta) {
        for (id, deltas) in &delta.set {
            for d in deltas {
                self.set(*id, d);
            }
        }
    }

    /// Textures not needed after a frame.
    pub fn free_textures(&mut self, delta: &TexturesDelta) {
        for id in &delta.free {
            self.textures.remove(id);
        }
    }

    fn set(&mut self, id: TextureId, d: &ImageDelta) {
        let ImageData::Color(image) = &d.image;
        let Some([x, y]) = d.pos else {
            self.textures.insert(
                id,
                Texture {
                    size: image.size,
                    texels: image.pixels.clone(),
                    nearest: d.options.magnification == TextureFilter::Nearest,
                },
            );
            return;
        };
        let Some(t) = self.textures.get_mut(&id) else {
            return;
        };
        let [w, h] = image.size;
        if w == 0 || x + w > t.size[0] || y + h > t.size[1] {
            return;
        }
        for (row, from) in image.pixels.chunks_exact(w).enumerate() {
            let at = (y + row) * t.size[0] + x;
            t.texels[at..at + w].copy_from_slice(from);
        }
    }

    /// Clear and draw `prims` inside each of `rects`.
    pub fn draw(
        &self,
        target: &mut Target<'_>,
        prims: &[ClippedPrimitive],
        ppp: f32,
        clear: Color32,
        rects: &[PxRect],
    ) {
        let [w, h] = target.size;
        if w == 0 || target.pixels.len() != w as usize * h as usize {
            return;
        }
        let rects: Vec<PxRect> = rects
            .iter()
            .map(|r| [r[0].min(w), r[1].min(h), r[2].min(w), r[3].min(h)])
            .filter(|r| r[0] < r[2] && r[1] < r[3])
            .collect();
        let area: u64 = rects
            .iter()
            .map(|r| u64::from(r[2] - r[0]) * u64::from(r[3] - r[1]))
            .sum();
        let (Some(top), Some(low)) = (
            rects.iter().map(|r| r[1]).min(),
            rects.iter().map(|r| r[3]).max(),
        ) else {
            return;
        };
        let threads = if area < SPLIT {
            1
        } else {
            std::thread::available_parallelism().map_or(1, |n| n.get().min(MAX_THREADS))
        };
        let rows = (low - top).div_ceil(threads as u32);
        let row = w as usize;
        let bands = target.pixels[top as usize * row..low as usize * row]
            .chunks_mut(rows as usize * row)
            .enumerate()
            .map(|(i, pixels)| Band {
                width: w,
                first_row: top + i as u32 * rows,
                pixels,
            });
        let groups: Vec<Groups> = prims.iter().map(Groups::of).collect();
        let prims: Vec<_> = prims.iter().zip(&groups).collect();
        let draw = |band: Band<'_>| self.draw_band(band, target.size, &prims, ppp, clear, &rects);
        if threads == 1 {
            bands.for_each(draw);
            return;
        }
        std::thread::scope(|s| {
            let mut bands = bands;
            let own = bands.next();
            for band in bands {
                s.spawn(|| draw(band));
            }
            own.map(draw);
        });
    }

    fn draw_band(
        &self,
        mut band: Band<'_>,
        size: [u32; 2],
        prims: &[(&ClippedPrimitive, &Groups)],
        ppp: f32,
        clear: Color32,
        rects: &[PxRect],
    ) {
        let end = band.first_row + (band.pixels.len() / band.width as usize) as u32;
        for r in rects {
            let (top, low) = (r[1].max(band.first_row), r[3].min(end));
            let rows = strip_rows(r[2] - r[0]);
            for top in (top..low).step_by(rows as usize) {
                let r = [r[0], top, r[2], low.min(top + rows)];
                for y in r[1]..r[3].max(r[1]) {
                    band.span(y, r[0], r[2]).fill(opaque(clear));
                }
                for (p, groups) in prims {
                    let c = clip_px(p.clip_rect, ppp, size);
                    let c = [
                        c[0].max(r[0]),
                        c[1].max(r[1]),
                        c[2].min(r[2]),
                        c[3].min(r[3]),
                    ];
                    if c[0] >= c[2] || c[1] >= c[3] {
                        continue;
                    }
                    if let Primitive::Mesh(m) = &p.primitive
                        && let Some(t) = self.textures.get(&m.texture_id)
                    {
                        mesh(&mut band, m, groups, t, ppp, c);
                    }
                }
            }
        }
    }
}

impl Band<'_> {
    /// Pixels `x0..x1` of row `y`; the caller keeps them in the band.
    fn span(&mut self, y: u32, x0: u32, x1: u32) -> &mut [u32] {
        let row = (y - self.first_row) as usize * self.width as usize;
        &mut self.pixels[row + x0 as usize..row + x1.max(x0) as usize]
    }
}

fn opaque(c: Color32) -> u32 {
    u32::from(c.r()) << 16 | u32::from(c.g()) << 8 | u32::from(c.b())
}

/// `a * b / 255`, rounded.
#[inline]
fn mul(a: u32, b: u32) -> u32 {
    let x = a * b + 128;
    (x + (x >> 8)) >> 8
}

/// Every other byte of a number: two colors side by side, each with room
/// for a product.
const PAIR: u32 = 0x00ff_00ff;

/// [`mul`] on two colors at once.
#[inline]
fn mul2(pair: u32, b: u32) -> u32 {
    let x = pair * b + 0x0080_0080;
    ((x + (x >> 8 & PAIR)) >> 8) & PAIR
}

/// The sum of two pairs, each color at most 255.
#[inline]
fn add2(a: u32, b: u32) -> u32 {
    let s = a + b;
    // A color past 255 has the bit above it set: fill the color then.
    (s | ((s >> 8 & 0x0001_0001) * 255)) & PAIR
}

/// A premultiplied color as red and blue, alpha and green.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Ink {
    rb: u32,
    ag: u32,
}

impl From<[u32; 4]> for Ink {
    #[inline]
    fn from([r, g, b, a]: [u32; 4]) -> Self {
        Self {
            rb: r << 16 | b,
            ag: a << 16 | g,
        }
    }
}

impl Ink {
    /// Lay it over a pixel.
    #[inline]
    fn over(self, dst: &mut u32) {
        let keep = 255 - (self.ag >> 16);
        let rb = add2(self.rb, mul2(*dst & PAIR, keep));
        // Additive colors (alpha 0, color above it) may pass 255.
        let g = add2(self.ag & 255, mul2(*dst >> 8 & 255, keep));
        *dst = rb | g << 8;
    }
}

/// Lay a premultiplied color over a pixel.
#[inline]
fn over(dst: &mut u32, color: [u32; 4]) {
    Ink::from(color).over(dst);
}

/// The four colors of a pixel side by side, each with room for a product.
const FOUR: u64 = 0x00ff_00ff_00ff_00ff;

/// [`mul`] on four colors at once.
#[inline]
fn mul4(four: u64, b: u64) -> u64 {
    let x = four * b + 0x0080_0080_0080_0080;
    ((x + (x >> 8 & FOUR)) >> 8) & FOUR
}

/// Lay a row of texels, each times `color`, over as many pixels: what
/// [`tint`] and [`over`] give, with one product for all four colors where
/// the texel has the same number in each, as glyphs have.
fn lay_row(pixels: &mut [u32], texels: &[Color32], color: [u32; 4]) {
    let [r, g, b, a] = color;
    // A plain color can pass 255 only when it is brighter than its alpha.
    let plain = r.max(g).max(b) <= a;
    let solid = r << 16 | g << 8 | b;
    let ink = u64::from(r << 16 | b) | u64::from(a << 16 | g) << 32;
    for (p, t) in pixels.iter_mut().zip(texels) {
        let bytes = t.to_array();
        let coverage = bytes[3];
        if plain && bytes == [coverage; 4] {
            if coverage == 0 {
                continue;
            }
            if coverage == 255 && a == 255 {
                *p = solid;
                continue;
            }
            let src = mul4(ink, coverage.into());
            let below = u64::from(*p & PAIR) | u64::from(*p >> 8 & 255) << 32;
            let sum = src + mul4(below, 255 - (src >> 48));
            *p = sum as u32 & PAIR | (sum >> 24) as u32 & 0xff00;
        } else if *t != Color32::TRANSPARENT {
            over(p, tint(*t, color));
        }
    }
}

#[inline]
fn tint(t: Color32, c: [u32; 4]) -> [u32; 4] {
    let t = t.to_array().map(u32::from);
    [
        mul(t[0], c[0]),
        mul(t[1], c[1]),
        mul(t[2], c[2]),
        mul(t[3], c[3]),
    ]
}

impl Texture {
    #[inline]
    fn texel(&self, x: i32, y: i32) -> Color32 {
        let x = x.clamp(0, self.size[0] as i32 - 1) as usize;
        let y = y.clamp(0, self.size[1] as i32 - 1) as usize;
        self.texels[y * self.size[0] + x]
    }

    /// The color at a place in texels (centres at .5).
    fn sample(&self, x: f32, y: f32) -> Color32 {
        if self.nearest {
            return self.texel(x.floor() as i32, y.floor() as i32);
        }
        let (x, y) = (x - 0.5, y - 0.5);
        let (x0, y0) = (x.floor(), y.floor());
        let (fx, fy) = (x - x0, y - y0);
        let (x0, y0) = (x0 as i32, y0 as i32);
        // On a texel's centre, as glyphs are.
        if fx < 1.0 / 256.0 && fy < 1.0 / 256.0 {
            return self.texel(x0, y0);
        }
        let c = [
            self.texel(x0, y0),
            self.texel(x0 + 1, y0),
            self.texel(x0, y0 + 1),
            self.texel(x0 + 1, y0 + 1),
        ]
        .map(|c| c.to_array().map(f32::from));
        let out: [u8; 4] = std::array::from_fn(|i| {
            let top = c[0][i] + (c[1][i] - c[0][i]) * fx;
            let low = c[2][i] + (c[3][i] - c[2][i]) * fx;
            (top + (low - top) * fy + 0.5) as u8
        });
        Color32::from_rgba_premultiplied(out[0], out[1], out[2], out[3])
    }
}

fn mesh(target: &mut Band<'_>, m: &Mesh, groups: &Groups, t: &Texture, ppp: f32, clip: PxRect) {
    if t.texels.is_empty() {
        return;
    }
    let (tw, th) = (t.size[0] as f32, t.size[1] as f32);
    let at = |i: u32| {
        m.vertices.get(i as usize).map(|v| Vertex {
            pos: v.pos * ppp,
            uv: eframe::egui::pos2(v.uv.x * tw, v.uv.y * th),
            color: v.color,
        })
    };
    let bounds = clip.map(|v| v as f32);
    for (group, r) in m.indices.chunks(GROUP * 3).zip(&groups.0) {
        let r = r.map(|v| v * ppp);
        if r[0] >= bounds[2] || r[1] >= bounds[3] || r[2] <= bounds[0] || r[3] <= bounds[1] {
            continue;
        }
        let mut tris = group.as_chunks::<3>().0;
        while let Some((first, rest)) = tris.split_first() {
            tris = rest;
            let [Some(a), Some(b), Some(c)] = first.map(at) else {
                return; // not a valid mesh
            };
            if let Some((second, rest)) = tris.split_first()
                && let [Some(d), Some(e), Some(f)] = second.map(at)
                && let Some((min, max)) = upright([a, b, c, d, e, f])
            {
                tris = rest;
                rectangle(target, t, min, max, clip);
                continue;
            }
            triangle(target, t, [a, b, c], clip);
        }
    }
}

/// The top left and bottom right corners of two triangles that make an
/// upright rectangle of one color with an upright piece of texture.
fn upright(v: [Vertex; 6]) -> Option<(Vertex, Vertex)> {
    let key = |v: &Vertex| (v.pos.x + v.pos.y, v.uv.x + v.uv.y);
    let (mut min, mut max) = (v[0], v[0]);
    for p in &v {
        if p.color != v[0].color {
            return None;
        }
        if key(p).0 < key(&min).0 {
            min = *p;
        }
        if key(p).0 > key(&max).0 {
            max = *p;
        }
    }
    // Every vertex on a corner, its texture place on the same one; each
    // triangle has both ends of the diagonal and one other corner.
    let mut corners = [0u8; 2];
    for (i, p) in v.iter().enumerate() {
        let right = p.pos.x == max.pos.x;
        let low = p.pos.y == max.pos.y;
        if !right && p.pos.x != min.pos.x
            || !low && p.pos.y != min.pos.y
            || p.uv.x != if right { max.uv.x } else { min.uv.x }
            || p.uv.y != if low { max.uv.y } else { min.uv.y }
        {
            return None;
        }
        corners[i / 3] |= 1 << (u8::from(right) + 2 * u8::from(low));
    }
    // Corners: 1 top left, 2 top right, 4 low left, 8 low right.
    matches!(
        corners,
        [0b1011, 0b1101] | [0b1101, 0b1011] | [0b0111, 0b1110] | [0b1110, 0b0111]
    )
    .then_some((min, max))
}

/// The first pixel whose centre is at or after `v`.
#[inline]
fn first(v: f32) -> i64 {
    // `ceil` is a call on processors without SSE 4.1.
    let v = v - 0.5;
    let whole = v as i64;
    whole.saturating_add(i64::from(v > whole as f32))
}

/// Pixels with their centre in `from..to`, within `lo..hi`.
#[inline]
fn pixels(from: f32, to: f32, lo: u32, hi: u32) -> (u32, u32) {
    let a = first(from).clamp(i64::from(lo), i64::from(hi)) as u32;
    let b = first(to).clamp(i64::from(lo), i64::from(hi)) as u32;
    (a, b.max(a))
}

fn rectangle(target: &mut Band<'_>, t: &Texture, min: Vertex, max: Vertex, clip: PxRect) {
    let (x0, x1) = pixels(min.pos.x, max.pos.x, clip[0], clip[2]);
    let (y0, y1) = pixels(min.pos.y, max.pos.y, clip[1], clip[3]);
    if x0 == x1 || y0 == y1 {
        return;
    }
    let color = min.color.to_array().map(u32::from);
    if min.uv == max.uv {
        let c = tint(t.sample(min.uv.x, min.uv.y), color);
        if c == [0; 4] {
            return;
        }
        for y in y0..y1 {
            let span = target.span(y, x0, x1);
            if c[3] == 255 {
                span.fill(c[0] << 16 | c[1] << 8 | c[2]);
            } else {
                span.iter_mut().for_each(|p| over(p, c));
            }
        }
        return;
    }
    let dx = (max.uv.x - min.uv.x) / (max.pos.x - min.pos.x);
    let dy = (max.uv.y - min.uv.y) / (max.pos.y - min.pos.y);
    let u0 = min.uv.x + (x0 as f32 + 0.5 - min.pos.x) * dx;
    // A glyph: one texel a pixel, centre on centre.
    let on_texels =
        |v: f32, d: f32| (d - 1.0).abs() < 1e-3 && (v - 0.5 - (v - 0.5).round()).abs() < 1.0 / 64.0;
    let v_of = |y: u32| min.uv.y + (y as f32 + 0.5 - min.pos.y) * dy;
    if on_texels(u0, dx) && on_texels(v_of(y0), dy) && on_texels(v_of(y1 - 1), dy) {
        let (u, v) = ((u0 - 0.5).round(), (v_of(y0) - 0.5).round());
        let (cols, rows) = ((x1 - x0) as usize, (y1 - y0) as usize);
        if u >= 0.0
            && v >= 0.0
            && (u as usize).saturating_add(cols) <= t.size[0]
            && (v as usize).saturating_add(rows) <= t.size[1]
        {
            let texels = t.texels[v as usize * t.size[0] + u as usize..].chunks(t.size[0]);
            for (y, texels) in (y0..y1).zip(texels) {
                lay_row(target.span(y, x0, x1), texels, color);
            }
            return;
        }
    }
    for y in y0..y1 {
        let v = v_of(y);
        let span = target.span(y, x0, x1);
        for (i, p) in span.iter_mut().enumerate() {
            over(p, tint(t.sample(u0 + i as f32 * dx, v), color));
        }
    }
}

/// Texture place and color, as numbers to interpolate.
fn attributes(v: &Vertex) -> [f32; 6] {
    let c = v.color.to_array().map(f32::from);
    [v.uv.x, v.uv.y, c[0], c[1], c[2], c[3]]
}

fn triangle(target: &mut Band<'_>, t: &Texture, mut v: [Vertex; 3], clip: PxRect) {
    // From the top down; a shared edge is walked from the same end in both
    // of its triangles, so they meet without a gap or an overlap.
    v.sort_by(|a, b| {
        (a.pos.y, a.pos.x)
            .partial_cmp(&(b.pos.y, b.pos.x))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let [a, b, c] = v;
    let area =
        (b.pos.x - a.pos.x) * (c.pos.y - a.pos.y) - (c.pos.x - a.pos.x) * (b.pos.y - a.pos.y);
    if area == 0.0 || !area.is_finite() {
        return;
    }
    let (fa, fb, fc) = (attributes(&a), attributes(&b), attributes(&c));
    // Each attribute's change per pixel to the right and down.
    let right: [f32; 6] = std::array::from_fn(|i| {
        ((fb[i] - fa[i]) * (c.pos.y - a.pos.y) - (fc[i] - fa[i]) * (b.pos.y - a.pos.y)) / area
    });
    let down: [f32; 6] = std::array::from_fn(|i| {
        ((fc[i] - fa[i]) * (b.pos.x - a.pos.x) - (fb[i] - fa[i]) * (c.pos.x - a.pos.x)) / area
    });
    let plain = (a.uv == b.uv && b.uv == c.uv).then(|| t.sample(a.uv.x, a.uv.y));
    let flat =
        (a.color == b.color && b.color == c.color).then(|| a.color.to_array().map(u32::from));
    let cross = |p: &Vertex, q: &Vertex, y: f32| {
        p.pos.x + (q.pos.x - p.pos.x) * ((y - p.pos.y) / (q.pos.y - p.pos.y))
    };
    let (y0, y1) = pixels(a.pos.y, c.pos.y, clip[1], clip[3]);
    for y in y0..y1 {
        let cy = y as f32 + 0.5;
        let long = cross(&a, &c, cy);
        let short = if cy < b.pos.y {
            cross(&a, &b, cy)
        } else {
            cross(&b, &c, cy)
        };
        let (x0, x1) = pixels(long.min(short), long.max(short), clip[0], clip[2]);
        if x0 == x1 {
            continue;
        }
        let span = target.span(y, x0, x1);
        if let (Some(texel), Some(color)) = (plain, flat) {
            let c = tint(texel, color);
            span.iter_mut().for_each(|p| over(p, c));
            continue;
        }
        let (sx, sy) = (x0 as f32 + 0.5 - a.pos.x, cy - a.pos.y);
        let start: [f32; 6] = std::array::from_fn(|i| fa[i] + right[i] * sx + down[i] * sy);
        let number =
            |f: &[f32; 6]| [f[2], f[3], f[4], f[5]].map(|c| (c.clamp(0.0, 255.0) + 0.5) as u32);
        // One color along the row, as in a shade from top to bottom.
        if let Some(texel) = plain
            && right[2..]
                .iter()
                .all(|r| (r * span.len() as f32).abs() < 1.0 / 64.0)
        {
            let c = Ink::from(tint(texel, number(&start)));
            if c != Ink::from([0; 4]) {
                span.iter_mut().for_each(|p| c.over(p));
            }
            continue;
        }
        for (i, p) in span.iter_mut().enumerate() {
            let f: [f32; 6] = std::array::from_fn(|k| start[k] + right[k] * i as f32);
            let texel = plain.unwrap_or_else(|| t.sample(f[0], f[1]));
            let color = flat.unwrap_or_else(|| number(&f));
            over(p, tint(texel, color));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{self, Pos2, Rect, pos2, vec2};

    const W: u32 = 64;
    const H: u32 = 48;

    fn white() -> Raster {
        let mut r = Raster::default();
        r.textures.insert(
            TextureId::default(),
            Texture {
                size: [1, 1],
                texels: vec![Color32::WHITE],
                nearest: false,
            },
        );
        r
    }

    fn draw(r: &Raster, m: Mesh) -> Vec<u32> {
        let mut pixels = vec![7; (W * H) as usize];
        let prims = [ClippedPrimitive {
            clip_rect: Rect::from_min_size(Pos2::ZERO, vec2(W as f32, H as f32)),
            primitive: Primitive::Mesh(m),
        }];
        r.draw(
            &mut Target {
                size: [W, H],
                pixels: &mut pixels,
            },
            &prims,
            1.0,
            Color32::BLACK,
            &[[0, 0, W, H]],
        );
        pixels
    }

    fn polygon(points: &[Pos2], color: Color32) -> Mesh {
        let mut m = Mesh::default();
        for p in points {
            m.colored_vertex(*p, color);
        }
        for i in 2..points.len() as u32 {
            m.add_triangle(0, i - 1, i);
        }
        m
    }

    #[test]
    fn a_rectangle_covers_the_pixels_whose_centres_are_in_it() {
        let mut m = Mesh::default();
        m.add_colored_rect(
            Rect::from_min_max(pos2(2.5, 3.0), pos2(5.4, 6.5)),
            Color32::from_rgb(1, 2, 3),
        );
        let px = draw(&white(), m);
        for y in 0..H {
            for x in 0..W {
                let inside = (2..5).contains(&x) && (3..6).contains(&y);
                let want = if inside { 0x01_02_03 } else { 0 };
                assert_eq!(px[(y * W + x) as usize], want, "{x},{y}");
            }
        }
    }

    #[test]
    fn triangles_that_share_edges_draw_every_pixel_once() {
        // Translucent: a pixel drawn twice would be brighter, a gap black.
        let c = Color32::from_rgba_premultiplied(100, 100, 100, 100);
        let fan = [
            pos2(30.3, 1.2),
            pos2(55.7, 13.9),
            pos2(60.1, 40.4),
            pos2(22.8, 46.6),
            pos2(3.4, 20.5),
        ];
        let px = draw(&white(), polygon(&fan, c));
        let drawn = px.iter().filter(|p| **p != 0).count();
        assert!(drawn > 1000, "{drawn}");
        assert!(px.iter().all(|p| *p == 0 || *p == 0x0064_6464));
        // No hole inside a row.
        for row in px.chunks(W as usize) {
            let first = row.iter().position(|p| *p != 0);
            let last = row.iter().rposition(|p| *p != 0);
            if let (Some(a), Some(b)) = (first, last) {
                assert!(row[a..=b].iter().all(|p| *p != 0));
            }
        }
    }

    #[test]
    fn colors_are_laid_over_premultiplied() {
        let mut m = Mesh::default();
        let all = Rect::from_min_size(Pos2::ZERO, vec2(W as f32, H as f32));
        m.add_colored_rect(all, Color32::from_rgb(200, 100, 0));
        m.add_colored_rect(all, Color32::from_rgba_premultiplied(10, 20, 30, 128));
        // 200 * 127/255 + 10 = 109.6, 100 * 127/255 + 20 = 69.8
        assert_eq!(draw(&white(), m)[0], 0x6E_46_1E);
    }

    #[test]
    fn a_glyph_is_copied_texel_by_texel_and_a_scaled_picture_is_smoothed() {
        let mut r = Raster::default();
        let id = TextureId::User(1);
        let texels: Vec<Color32> = (0..16).map(|i| Color32::from_gray(i * 16)).collect();
        r.textures.insert(
            id,
            Texture {
                size: [4, 4],
                texels,
                nearest: false,
            },
        );
        let quad = |size: f32| {
            let mut m = Mesh::with_texture(id);
            m.add_rect_with_uv(
                Rect::from_min_size(pos2(8.0, 8.0), vec2(size, size)),
                Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                Color32::WHITE,
            );
            draw(&r, m)
        };
        let px = quad(4.0);
        for i in 0..16u32 {
            let at = (8 + i / 4) * W + 8 + i % 4;
            assert_eq!(px[at as usize], i * 16 * 0x01_01_01);
        }
        let big = quad(8.0);
        let row: Vec<u32> = (8..16).map(|x| big[(8 * W + x) as usize] & 255).collect();
        assert!(row.is_sorted(), "{row:?}");
        assert_eq!((row[0], row[7]), (0, 48));
        assert!(!row.iter().all(|v| v % 16 == 0), "smoothed: {row:?}");
    }

    #[test]
    fn only_the_given_rectangles_are_touched() {
        let mut pixels = vec![7; (W * H) as usize];
        white().draw(
            &mut Target {
                size: [W, H],
                pixels: &mut pixels,
            },
            &[],
            1.0,
            Color32::WHITE,
            &[[4, 5, 6, 7], [60, 40, 99, 99]],
        );
        let white = pixels.iter().filter(|p| **p == 0xFF_FF_FF).count();
        assert_eq!(white, 4 + 4 * 8);
        assert_eq!(pixels[0], 7);
    }

    /// Four colors at once give what one at a time gives.
    #[test]
    fn a_row_of_texels_is_laid_as_one_by_one() {
        let mut x = 1u32;
        let mut next = || {
            x ^= x << 13;
            x ^= x >> 17;
            x ^= x << 5;
            x
        };
        for round in 0..20_000 {
            let n = next() as usize % 12;
            let mut color = next().to_le_bytes().map(u32::from);
            if round % 3 == 0 {
                color[3] = 255;
            }
            let texels: Vec<Color32> = (0..n)
                .map(|_| {
                    let [r, g, b, a] = next().to_le_bytes();
                    match next() % 4 {
                        0 => Color32::TRANSPARENT,
                        // A glyph, a picture, a picture's opaque part.
                        1 => Color32::from_rgba_premultiplied(a, a, a, a),
                        2 => Color32::from_rgba_premultiplied(r, g, b, a),
                        // A glyph's core.
                        _ if round % 2 == 0 => Color32::WHITE,
                        _ => Color32::from_rgba_premultiplied(r, g, b, 255),
                    }
                })
                .collect();
            let mut pixels: Vec<u32> = (0..n).map(|_| next() & 0x00ff_ffff).collect();
            let mut want = pixels.clone();
            for (p, t) in want.iter_mut().zip(&texels) {
                over(p, tint(*t, color));
            }
            lay_row(&mut pixels, &texels, color);
            assert_eq!(pixels, want, "round {round}: {texels:?} {color:?}");
        }
    }

    #[test]
    fn the_first_pixel_is_the_one_rounding_up_gives() {
        for v in [
            -3.5,
            -1.2,
            -0.5,
            0.0,
            0.3,
            0.5,
            0.51,
            7.5,
            7.500_001,
            1e7,
            1e20,
            -1e20,
            f32::INFINITY,
            f32::NEG_INFINITY,
            f32::NAN,
        ] {
            assert_eq!(super::first(v), (v - 0.5).ceil() as i64, "{v}");
        }
    }

    /// Triangles far apart in one mesh: a part of the window shows what the
    /// whole window has there, whatever lies between.
    #[test]
    fn parts_of_a_long_mesh_are_the_same_as_the_whole() {
        let size = [300u32, 300];
        let mut m = Mesh::default();
        for i in 0..400 {
            let at = pos2((i * 37 % 290) as f32 + 0.3, (i * 53 % 290) as f32 + 0.6);
            let c = Color32::from_rgba_premultiplied(40, (i % 90) as u8, 10, 90);
            m.add_colored_rect(Rect::from_min_size(at, vec2(9.4, 7.7)), c);
            if i % 3 == 0 {
                // An odd triangle moves the pairs along.
                let n = m.vertices.len() as u32;
                m.colored_vertex(at, c);
                m.colored_vertex(at + vec2(12.0, 1.0), Color32::WHITE);
                m.colored_vertex(at + vec2(3.0, 14.0), c);
                m.add_triangle(n, n + 1, n + 2);
            }
        }
        let prims = [ClippedPrimitive {
            clip_rect: Rect::from_min_size(Pos2::ZERO, vec2(300.0, 300.0)),
            primitive: Primitive::Mesh(m),
        }];
        let draw = |r: PxRect| {
            let mut pixels = vec![0; 300 * 300];
            let mut target = Target {
                size,
                pixels: &mut pixels,
            };
            white().draw(&mut target, &prims, 1.0, Color32::BLACK, &[r]);
            pixels
        };
        let whole = draw([0, 0, 300, 300]);
        for r in [[0, 0, 20, 20], [140, 90, 200, 101], [280, 200, 300, 300]] {
            let part = draw(r);
            for y in r[1]..r[3] {
                let row = (y * 300 + r[0]) as usize..(y * 300 + r[2]) as usize;
                assert!(part[row.clone()] == whole[row], "{r:?} row {y}");
            }
        }
    }

    /// On a screen with two pixels a point, a list from top to bottom shows
    /// what the same list twice as large shows with one.
    #[test]
    fn a_part_is_the_same_at_twice_the_scale() {
        let list = |scale: f32| {
            let mut m = Mesh::default();
            for i in 0..140 {
                let c = Color32::from_rgba_premultiplied(40, i, 10, 200);
                let at = pos2(f32::from(i % 7) * 20.0, f32::from(i)) * scale;
                m.add_colored_rect(Rect::from_min_size(at, vec2(9.5, 1.5) * scale), c);
            }
            [ClippedPrimitive {
                clip_rect: Rect::from_min_size(Pos2::ZERO, vec2(150.0, 150.0) * scale),
                primitive: Primitive::Mesh(m),
            }]
        };
        let draw = |scale: f32, ppp: f32, r: PxRect| {
            let mut pixels = vec![0; 300 * 300];
            let mut target = Target {
                size: [300, 300],
                pixels: &mut pixels,
            };
            white().draw(&mut target, &list(scale), ppp, Color32::BLACK, &[r]);
            pixels
        };
        for r in [[0, 0, 300, 20], [0, 130, 300, 150], [0, 200, 300, 260]] {
            let want = draw(2.0, 1.0, r);
            assert!(want.iter().any(|p| *p != 0));
            assert!(draw(1.0, 2.0, r) == want, "{r:?}");
        }
    }

    /// A shade from top to bottom, as where a scrolled text ends.
    #[test]
    fn a_shade_has_one_color_a_row() {
        let mut m = Mesh::default();
        let (top, low) = (
            Color32::from_rgba_premultiplied(200, 100, 50, 255),
            Color32::TRANSPARENT,
        );
        for (x, y, c) in [(0., 0., top), (9., 0., top), (0., 8., low), (9., 8., low)] {
            m.colored_vertex(pos2(x, y), c);
        }
        m.add_triangle(0, 1, 2);
        m.add_triangle(2, 1, 3);
        let px = draw(&white(), m);
        for (y, row) in px.chunks(W as usize).take(8).enumerate() {
            let row = &row[..9];
            assert!(row.iter().all(|p| *p == row[0]), "row {y}: {row:x?}");
            let want = (200.0 * (1.0 - (y as f32 + 0.5) / 8.0)) as i32;
            assert!(((row[0] >> 16) as i32 - want).abs() <= 1, "row {y}");
        }
    }

    /// Two colors at once give what one at a time gives, for every number.
    #[test]
    fn colors_in_pairs_are_the_same_as_one_by_one() {
        for a in 0..256u32 {
            for b in 0..256u32 {
                let other = (a * 7 + b) & 255;
                assert_eq!(
                    mul2(a << 16 | other, b),
                    mul(a, b) << 16 | mul(other, b),
                    "{a} {other} times {b}"
                );
                assert_eq!(
                    add2(a << 16 | other, b << 16 | b),
                    (a + b).min(255) << 16 | (other + b).min(255)
                );
                let color = [a, other, 255 - a, 255 - other];
                let mut pixel = a << 16 | b << 8 | other;
                over(&mut pixel, color);
                let keep = other;
                let want = |c: u32, d: u32| (c + mul(d, keep)).min(255);
                assert_eq!(
                    pixel,
                    want(a, a) << 16 | want(other, b) << 8 | want(255 - a, other)
                );
            }
        }
    }

    /// Several threads draw what one draws, whatever the parts.
    #[test]
    fn a_large_window_is_the_same_in_parts() {
        let size = [700u32, 500];
        let mut m = polygon(
            &[pos2(10.2, 3.3), pos2(690.0, 120.7), pos2(333.3, 490.1)],
            Color32::from_rgba_premultiplied(90, 60, 30, 120),
        );
        m.add_colored_rect(
            Rect::from_min_max(pos2(50.5, 60.5), pos2(600.0, 444.0)),
            Color32::from_rgba_premultiplied(20, 0, 0, 40),
        );
        let prims = [ClippedPrimitive {
            clip_rect: Rect::from_min_size(Pos2::ZERO, vec2(700.0, 500.0)),
            primitive: Primitive::Mesh(m),
        }];
        let draw = |rects: &[PxRect]| {
            let mut pixels = vec![7; 700 * 500];
            white().draw(
                &mut Target {
                    size,
                    pixels: &mut pixels,
                },
                &prims,
                1.0,
                Color32::BLACK,
                rects,
            );
            pixels
        };
        let whole = draw(&[[0, 0, 700, 500]]);
        let parts: Vec<PxRect> = (0..50).map(|i| [0, i * 10, 700, i * 10 + 10]).collect();
        assert!(whole == draw(&parts));
        let mut small = vec![0; 700 * 500];
        for r in &parts {
            let one = draw(&[*r]);
            let rows = r[1] as usize * 700..r[3] as usize * 700;
            small[rows.clone()].copy_from_slice(&one[rows]);
        }
        assert!(whole == small);
    }

    #[test]
    fn a_mesh_with_wrong_indices_is_not_drawn() {
        let mut m = polygon(
            &[pos2(0.0, 0.0), pos2(9.0, 0.0), pos2(0.0, 9.0)],
            Color32::WHITE,
        );
        m.indices[2] = 99;
        assert!(draw(&white(), m).iter().all(|p| *p == 0));
    }

    /// Large parts are drawn a few rows at a time: nothing is drawn twice or
    /// left out where those meet, whatever lies across it.
    #[test]
    fn rows_drawn_at_a_time_meet_without_a_trace() {
        let size = [2000u32, 150];
        assert!(strip_rows(size[0]) * 2 < size[1]);
        let clear = Color32::from_rgb(10, 20, 30);
        let see_through = Color32::from_rgba_premultiplied(40, 20, 10, 90);
        let mut m = Mesh::default();
        m.add_colored_rect(
            Rect::from_min_size(Pos2::ZERO, vec2(2000.0, 150.0)),
            see_through,
        );
        let n = m.vertices.len() as u32;
        m.colored_vertex(pos2(13.0, 2.0), Color32::RED);
        m.colored_vertex(pos2(1990.0, 77.0), see_through);
        m.colored_vertex(pos2(400.0, 149.0), Color32::BLUE);
        m.add_triangle(n, n + 1, n + 2);
        let prims = [ClippedPrimitive {
            clip_rect: Rect::EVERYTHING,
            primitive: Primitive::Mesh(m),
        }];
        let draw = |rects: &[PxRect]| {
            let mut pixels = vec![0; (size[0] * size[1]) as usize];
            let target = &mut Target {
                size,
                pixels: &mut pixels,
            };
            white().draw(target, &prims, 1.0, clear, rects);
            pixels
        };
        // One row each: no two rows are ever drawn together.
        let rows: Vec<PxRect> = (0..size[1]).map(|y| [0, y, size[0], y + 1]).collect();
        let whole = draw(&[[0, 0, size[0], size[1]]]);
        assert!(whole == draw(&rows));
        // Parts that overlap: what lies over them is not laid twice, which
        // would change a color by far more than the one step by which a
        // shade may round when it is begun at another pixel.
        let twice = draw(&[[0, 0, 1500, 150], [700, 0, 2000, 150]]);
        for (a, b) in whole.iter().zip(&twice) {
            let (a, b) = (a.to_be_bytes(), b.to_be_bytes());
            assert!(a.iter().zip(&b).all(|(a, b)| a.abs_diff(*b) <= 1));
        }
    }

    /// What a window full of text costs:
    /// `cargo test --release -p text3-app --lib cpuraster::tests::cost -- --ignored --nocapture`
    #[test]
    #[ignore = "a measurement"]
    fn cost() {
        for [w, h] in [[1280u32, 900], [3840, 2140]] {
            println!("{w} x {h}");
            let ctx = egui::Context::default();
            let size = [w, h];
            let input = || egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(w as f32, h as f32))),
                ..Default::default()
            };
            let mut raster = Raster::default();
            let mut prims = Vec::new();
            for _ in 0..2 {
                let out = ctx.run_ui(input(), |ui| {
                    for i in 0..h / 16 {
                        ui.monospace(format!("{i:4} {}", "fn main() { let x = 1; } ".repeat(6)));
                    }
                });
                raster.set_textures(&out.textures_delta);
                prims = ctx.tessellate(out.shapes, 1.0);
            }
            let mut pixels = vec![0; (size[0] * size[1]) as usize];
            let mut draw = |r: PxRect| {
                let t = std::time::Instant::now();
                let target = &mut Target {
                    size,
                    pixels: &mut pixels,
                };
                raster.draw(target, &prims, 1.0, Color32::BLACK, &[r]);
                t.elapsed().as_secs_f64() * 1e3
            };
            for (name, r) in [
                ("whole window", [0, 0, w, h]),
                ("one line", [0, 320, 1280, 352]),
                ("a corner", [704, 416, 768, 700]),
            ] {
                // One after another, and after a rest, as keys come: the
                // processor is then slow and its caches are empty.
                for (when, rest) in [("busy", 0), ("rested", 100)] {
                    let mut ms: Vec<f64> = (0..40)
                        .map(|_| {
                            std::thread::sleep(std::time::Duration::from_millis(rest));
                            draw(r)
                        })
                        .collect();
                    ms.sort_by(f64::total_cmp);
                    println!(
                        "{name}, {when}: median {:.2} ms, max {:.2} ms",
                        ms[20], ms[39]
                    );
                }
            }
        }
    }
}
