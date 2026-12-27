//! Textures for preview images, decoded on background threads: a few at a
//! time and within a memory budget (#1021), so a document with hundreds of
//! large images cannot use up the memory.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::SystemTime;

use eframe::egui;
use text3_app::images::{self, ImageError, Rgba};

/// Decodes at a time; each can need the per-image limit for a moment.
const MAX_DECODES: usize = 3;
/// Decoded pixels kept at full size. Past this, a new image is kept at
/// most [`SMALL_SIDE`] pixels wide or high; it is still shown at its size.
const FULL_BYTES: usize = 256 * 1024 * 1024;
const SMALL_SIDE: u32 = 1_600;
/// Decoded pixels kept at all. Past this the images not shown for longest
/// are dropped, and decoded again when they come back into view.
const MAX_BYTES: usize = 768 * 1024 * 1024;
/// Asked for within this many polls: on screen now. More than one, since
/// every preview pane polls once a frame.
const IN_VIEW: u64 = 8;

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

struct Slot {
    view: ImageView,
    /// Size of the texture's pixels in memory.
    bytes: usize,
    /// The poll it was last asked for in.
    used: u64,
    /// A note only because the budget was full: tried again when the
    /// image comes back into view.
    no_room: bool,
}

/// An image waiting for its turn, with the window's texture limit.
struct Waiting {
    key: Key,
    max_side: u32,
}

pub struct ImageCache {
    map: HashMap<Key, Slot>,
    waiting: Vec<Waiting>,
    decoding: usize,
    /// Sum of the slots' `bytes`.
    bytes: usize,
    polls: u64,
    full_bytes: usize,
    max_bytes: usize,
    tx: Sender<(Key, Result<Rgba, ImageError>)>,
    rx: Receiver<(Key, Result<Rgba, ImageError>)>,
}

impl Default for ImageCache {
    fn default() -> Self {
        let (tx, rx) = channel();
        Self {
            map: HashMap::new(),
            waiting: Vec::new(),
            decoding: 0,
            bytes: 0,
            polls: 0,
            full_bytes: FULL_BYTES,
            max_bytes: MAX_BYTES,
            tx,
            rx,
        }
    }
}

impl ImageCache {
    /// Turn finished decodes into textures.
    pub fn poll(&mut self, ctx: &egui::Context) {
        self.polls += 1;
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
        self.decoding = self.decoding.saturating_sub(1);
        let mut no_room = false;
        let (view, bytes) = match result {
            Ok(img) => {
                let img = if self.bytes + img.pixels.len() > self.full_bytes {
                    images::fit(img, SMALL_SIDE)
                } else {
                    img
                };
                let bytes = img.pixels.len();
                if self.make_room(bytes) {
                    let size = [img.width as usize, img.height as usize];
                    let color = egui::ColorImage::from_rgba_unmultiplied(size, &img.pixels);
                    let name = key.0.to_string_lossy().into_owned();
                    let tex = ctx.load_texture(name, color, egui::TextureOptions::LINEAR);
                    let [w, h] = img.natural;
                    (ImageView::Ready(tex, egui::vec2(w as f32, h as f32)), bytes)
                } else {
                    // Everything kept is on screen.
                    no_room = true;
                    (ImageView::Note(ImageError::TooLarge.message_id()), 0)
                }
            }
            Err(e) => (ImageView::Note(e.message_id()), 0),
        };
        let used = self.map.get(&key).map_or(self.polls, |s| s.used);
        self.bytes += bytes;
        let slot = Slot {
            view,
            bytes,
            used,
            no_room,
        };
        self.map.insert(key, slot);
        self.start_next(ctx);
    }

    /// Drop images out of view, the longest unseen first, until `bytes`
    /// more fit in the budget. False when they do not.
    fn make_room(&mut self, bytes: usize) -> bool {
        while self.bytes + bytes > self.max_bytes {
            let oldest = self
                .map
                .iter()
                .filter(|(_, s)| s.bytes > 0 && s.used + IN_VIEW < self.polls)
                .min_by_key(|(_, s)| s.used)
                .map(|(k, _)| k.clone());
            let Some(slot) = oldest.and_then(|k| self.map.remove(&k)) else {
                return false;
            };
            self.bytes -= slot.bytes;
        }
        true
    }

    /// Start waiting decodes while there is a free place, the image asked
    /// for last first: what is on screen is asked for in every frame.
    fn start_next(&mut self, ctx: &egui::Context) {
        while self.decoding < MAX_DECODES {
            let used = |w: &Waiting| self.map.get(&w.key).map_or(0, |s| s.used);
            // The first of equals, so images come in document order.
            let Some(next) = (0..self.waiting.len())
                .rev()
                .max_by_key(|&i| used(&self.waiting[i]))
            else {
                return;
            };
            let Waiting { key, max_side } = self.waiting.remove(next);
            let tx = self.tx.clone();
            let repaint = ctx.clone();
            let job = key.clone();
            let spawned = std::thread::Builder::new()
                .name("text3-image".into())
                .spawn(move || {
                    let result = images::load(&job.0).map(|img| images::fit(img, max_side));
                    let _ = tx.send((job, result));
                    repaint.request_repaint();
                });
            if spawned.is_ok() {
                self.decoding += 1;
            } else if let Some(slot) = self.map.get_mut(&key) {
                slot.view = ImageView::Note("image-unreadable");
            }
        }
    }

    /// The view for a local file, starting a decode if needed. The cache is
    /// keyed by modification time so an edited image reloads.
    pub fn get(&mut self, ctx: &egui::Context, path: &Path) -> ImageView {
        let mtime = std::fs::metadata(path).and_then(|m| m.modified()).ok();
        let key = (path.to_owned(), mtime);
        if let Some(slot) = self.map.get_mut(&key)
            && !(slot.no_room && slot.used + IN_VIEW < self.polls)
        {
            slot.used = self.polls;
            return slot.view.clone();
        }
        let slot = Slot {
            view: ImageView::Loading,
            bytes: 0,
            used: self.polls,
            no_room: false,
        };
        self.map.insert(key.clone(), slot);
        // The window's texture limit (the font atlas cap, #324).
        let max_side = ctx.input(|i| i.max_texture_side);
        let max_side = u32::try_from(max_side).unwrap_or(u32::MAX);
        self.waiting.push(Waiting {
            key: key.clone(),
            max_side,
        });
        self.start_next(ctx);
        self.map
            .get(&key)
            .map_or(ImageView::Loading, |s| s.view.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `n` images of 100 by 100 pixels, 40 000 bytes each when decoded.
    fn images(n: usize) -> (tempfile::TempDir, Vec<PathBuf>) {
        let dir = tempfile::tempdir().unwrap();
        let paths = (0..n)
            .map(|i| {
                let p = dir.path().join(format!("{i}.png"));
                image::RgbaImage::from_pixel(100, 100, image::Rgba([i as u8, 0, 0, 255]))
                    .save(&p)
                    .unwrap();
                p
            })
            .collect();
        (dir, paths)
    }

    fn settle(c: &mut ImageCache, ctx: &egui::Context) {
        while c.decoding > 0 {
            assert!(c.decoding <= MAX_DECODES);
            c.wait(ctx);
        }
        assert!(c.waiting.is_empty());
    }

    fn ready(c: &mut ImageCache, ctx: &egui::Context, p: &Path) -> bool {
        matches!(c.get(ctx, p), ImageView::Ready(..))
    }

    #[test]
    fn a_few_at_a_time_and_all_come_in() {
        let ctx = egui::Context::default();
        let (_d, paths) = images(20);
        let mut c = ImageCache::default();
        for p in &paths {
            assert!(matches!(c.get(&ctx, p), ImageView::Loading));
        }
        assert_eq!((c.decoding, c.waiting.len()), (MAX_DECODES, 17));
        settle(&mut c, &ctx);
        assert!(paths.iter().all(|p| ready(&mut c, &ctx, p)));
        assert_eq!(c.bytes, 20 * 40_000);
    }

    #[test]
    fn what_is_on_screen_is_decoded_before_what_was_asked_for_earlier() {
        let ctx = egui::Context::default();
        let (_d, paths) = images(10);
        let mut c = ImageCache::default();
        for p in &paths {
            c.get(&ctx, p);
        }
        c.polls += 1;
        c.get(&ctx, &paths[9]);
        c.wait(&ctx);
        assert!(!c.waiting.iter().any(|w| w.key.0 == paths[9]));
        assert!(c.waiting.iter().any(|w| w.key.0 == paths[4]));
    }

    #[test]
    fn past_the_budget_the_longest_unseen_go_and_come_back() {
        let ctx = egui::Context::default();
        let (_d, paths) = images(6);
        let mut c = ImageCache {
            max_bytes: 4 * 40_000,
            ..ImageCache::default()
        };
        for p in &paths[..4] {
            c.get(&ctx, p);
        }
        settle(&mut c, &ctx);
        // On screen together: nothing is dropped, the fifth gets a note.
        c.get(&ctx, &paths[4]);
        settle(&mut c, &ctx);
        assert!(matches!(c.get(&ctx, &paths[4]), ImageView::Note(_)));
        assert!(paths[..4].iter().all(|p| ready(&mut c, &ctx, p)));
        // Scrolled on: only 1 to 3 are still shown when the sixth comes.
        for _ in 0..=IN_VIEW {
            c.poll(&ctx);
            for p in &paths[1..4] {
                c.get(&ctx, p);
            }
        }
        c.get(&ctx, &paths[5]);
        settle(&mut c, &ctx);
        assert!(paths[1..4].iter().all(|p| ready(&mut c, &ctx, p)));
        assert!(ready(&mut c, &ctx, &paths[5]));
        assert_eq!(c.bytes, 4 * 40_000);
        assert!(matches!(c.get(&ctx, &paths[0]), ImageView::Loading));
        settle(&mut c, &ctx);
        // The one that had no room is tried again.
        for _ in 0..=IN_VIEW {
            c.poll(&ctx);
        }
        assert!(matches!(c.get(&ctx, &paths[4]), ImageView::Loading));
        settle(&mut c, &ctx);
        assert!(ready(&mut c, &ctx, &paths[4]));
    }

    #[test]
    fn past_the_full_size_share_images_are_kept_smaller_but_shown_as_large() {
        let ctx = egui::Context::default();
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("wide.png");
        image::RgbaImage::new(3_200, 10).save(&p).unwrap();
        let mut c = ImageCache {
            full_bytes: 1_000,
            ..ImageCache::default()
        };
        c.get(&ctx, &p);
        settle(&mut c, &ctx);
        let ImageView::Ready(tex, size) = c.get(&ctx, &p) else {
            panic!("not ready");
        };
        assert_eq!(tex.size(), [SMALL_SIDE as usize, 5]);
        assert_eq!(size, egui::vec2(3_200.0, 10.0));
    }
}
