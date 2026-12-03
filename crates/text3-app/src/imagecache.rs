//! Textures for preview images, decoded on background threads.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::SystemTime;

use eframe::egui;
use text3_app::images::{self, ImageError, Rgba};

/// What the preview should show for an image reference.
#[derive(Clone)]
pub enum ImageView {
    /// The texture and the image's natural size in pixels, which can be
    /// larger than the texture when it was scaled to the texture limit.
    Ready(egui::TextureHandle, egui::Vec2),
    Loading,
    /// Localization ID of a short explanation shown instead of the image.
    Note(&'static str),
    /// Outside the document's folder: ask before showing images from
    /// this folder.
    Ask(PathBuf),
}

type Key = (PathBuf, Option<SystemTime>);

pub struct ImageCache {
    map: HashMap<Key, ImageView>,
    tx: Sender<(Key, Result<Rgba, ImageError>)>,
    rx: Receiver<(Key, Result<Rgba, ImageError>)>,
}

impl Default for ImageCache {
    fn default() -> Self {
        let (tx, rx) = channel();
        Self {
            map: HashMap::new(),
            tx,
            rx,
        }
    }
}

impl ImageCache {
    /// Turn finished decodes into textures.
    pub fn poll(&mut self, ctx: &egui::Context) {
        while let Ok((key, result)) = self.rx.try_recv() {
            self.finish(ctx, key, result);
        }
    }

    /// Wait for the next decode to finish (tests).
    #[cfg(test)]
    pub fn wait(&mut self, ctx: &egui::Context) {
        if let Ok((key, result)) = self.rx.recv_timeout(std::time::Duration::from_secs(10)) {
            self.finish(ctx, key, result);
        }
    }

    fn finish(&mut self, ctx: &egui::Context, key: Key, result: Result<Rgba, ImageError>) {
        let view = match result {
            Ok(img) => {
                let size = [img.width as usize, img.height as usize];
                let color = egui::ColorImage::from_rgba_unmultiplied(size, &img.pixels);
                let name = key.0.to_string_lossy().into_owned();
                let tex = ctx.load_texture(name, color, egui::TextureOptions::LINEAR);
                let [w, h] = img.natural;
                ImageView::Ready(tex, egui::vec2(w as f32, h as f32))
            }
            Err(e) => ImageView::Note(e.message_id()),
        };
        self.map.insert(key, view);
    }

    /// The view for a local file, starting a decode if needed. The cache is
    /// keyed by modification time so an edited image reloads.
    pub fn get(&mut self, ctx: &egui::Context, path: &Path) -> ImageView {
        let mtime = std::fs::metadata(path).and_then(|m| m.modified()).ok();
        let key = (path.to_owned(), mtime);
        if let Some(v) = self.map.get(&key) {
            return v.clone();
        }
        self.map.insert(key.clone(), ImageView::Loading);
        let tx = self.tx.clone();
        // The window's texture limit (the font atlas cap, #324).
        let max_side = ctx.input(|i| i.max_texture_side);
        let max_side = u32::try_from(max_side).unwrap_or(u32::MAX);
        let ctx = ctx.clone();
        let spawned = std::thread::Builder::new()
            .name("text3-image".into())
            .spawn(move || {
                let result = images::load(&key.0).map(|img| images::fit(img, max_side));
                let _ = tx.send((key, result));
                ctx.request_repaint();
            });
        if spawned.is_err() {
            return ImageView::Note("image-unreadable");
        }
        ImageView::Loading
    }
}
