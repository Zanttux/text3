//! Headless pictures for UI review (G1, #550): egui's shapes tessellated
//! and drawn by a small software rasterizer, without a window or a GPU.
//! Test-only; not a pixel-exact match of the GPU renderers (no texture
//! filtering, blending in gamma space as egui's own renderers do).

use std::collections::HashMap;
use std::path::Path;

use eframe::egui;
use egui::epaint::{ImageData, Primitive};

/// The textures egui has sent so far. Start one with the context, before
/// its first frame: the font atlas comes whole only once.
#[derive(Default)]
pub struct Textures(HashMap<egui::TextureId, egui::ColorImage>);

impl Textures {
    /// Take a frame's texture changes (and clear them, as a renderer would).
    pub fn apply(&mut self, delta: &mut egui::TexturesDelta) {
        for (id, deltas) in &delta.set {
            for delta in deltas {
                let ImageData::Color(img) = &delta.image;
                match delta.pos {
                    None => {
                        self.0.insert(*id, (**img).clone());
                    }
                    Some([x0, y0]) => {
                        let Some(t) = self.0.get_mut(id) else {
                            continue;
                        };
                        for y in 0..img.size[1] {
                            for x in 0..img.size[0] {
                                t[(x0 + x, y0 + y)] = img[(x, y)];
                            }
                        }
                    }
                }
            }
        }
        delta.clear();
    }
}

/// Draw a frame's `shapes` over `bg` into a PNG at `path`; `size` is in
/// points, the picture `size × pixels_per_point` pixels.
pub fn save(
    ctx: &egui::Context,
    out: egui::FullOutput,
    size: egui::Vec2,
    bg: egui::Color32,
    textures: &Textures,
    path: &Path,
) {
    let cross = |a: egui::Vec2, b: egui::Vec2| a.x * b.y - a.y * b.x;
    let ppp = out.pixels_per_point;
    let (w, h) = ((size.x * ppp) as usize, (size.y * ppp) as usize);
    let mut px = vec![bg.to_array().map(|c| c as f32 / 255.0); w * h];
    for clipped in ctx.tessellate(out.shapes, ppp) {
        let Primitive::Mesh(mesh) = clipped.primitive else {
            continue;
        };
        let clip = clipped.clip_rect * ppp;
        let tex = textures.0.get(&mesh.texture_id);
        for tri in mesh.indices.chunks(3) {
            let v = [tri[0], tri[1], tri[2]].map(|i| mesh.vertices[i as usize]);
            let pos = v.map(|v| v.pos * ppp);
            let area = cross(pos[1] - pos[0], pos[2] - pos[0]);
            if area.abs() < 1e-6 {
                continue;
            }
            let min = pos[0].min(pos[1]).min(pos[2]).max(clip.min);
            let max = pos[0].max(pos[1]).max(pos[2]).min(clip.max);
            let (x0, x1) = (
                min.x.floor().max(0.0) as usize,
                (max.x.ceil() as usize).min(w),
            );
            let (y0, y1) = (
                min.y.floor().max(0.0) as usize,
                (max.y.ceil() as usize).min(h),
            );
            for y in y0..y1 {
                for x in x0..x1 {
                    let c = egui::pos2(x as f32 + 0.5, y as f32 + 0.5);
                    let b1 = cross(c - pos[0], pos[2] - pos[0]) / area;
                    let b2 = cross(pos[1] - pos[0], c - pos[0]) / area;
                    let b0 = 1.0 - b1 - b2;
                    if b0 < -1e-4 || b1 < -1e-4 || b2 < -1e-4 || !clip.contains(c) {
                        continue;
                    }
                    let b = [b0, b1, b2];
                    let mut src = [0f32; 4];
                    for (k, s) in src.iter_mut().enumerate() {
                        *s = (0..3)
                            .map(|i| b[i] * v[i].color.to_array()[k] as f32)
                            .sum::<f32>()
                            / 255.0;
                    }
                    if let Some(t) = tex {
                        let uv = v[0].uv.to_vec2() * b0
                            + v[1].uv.to_vec2() * b1
                            + v[2].uv.to_vec2() * b2;
                        let tx = ((uv.x * t.size[0] as f32) as usize).min(t.size[0] - 1);
                        let ty = ((uv.y * t.size[1] as f32) as usize).min(t.size[1] - 1);
                        let tc = t[(tx, ty)].to_array();
                        for (s, t) in src.iter_mut().zip(tc) {
                            *s *= t as f32 / 255.0;
                        }
                    }
                    let d = &mut px[y * w + x];
                    for k in 0..4 {
                        d[k] = src[k] + d[k] * (1.0 - src[3]);
                    }
                }
            }
        }
    }
    let mut img = image::RgbaImage::new(w as u32, h as u32);
    for (i, p) in px.iter().enumerate() {
        let c = p.map(|c| (c.clamp(0.0, 1.0) * 255.0).round() as u8);
        img.put_pixel(
            (i % w) as u32,
            (i / w) as u32,
            image::Rgba([c[0], c[1], c[2], 255]),
        );
    }
    img.save(path).unwrap();
}
