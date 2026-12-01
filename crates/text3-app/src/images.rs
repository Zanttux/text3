//! Loading local images for the Markdown preview, with hard limits so a
//! hostile file cannot exhaust memory (decompression bombs).

use std::path::{Path, PathBuf};

pub const MAX_FILE_BYTES: u64 = 20 * 1024 * 1024;
pub const MAX_DIMENSION: u32 = 8_192;
const MAX_ALLOC: u64 = 256 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rgba {
    pub width: u32,
    pub height: u32,
    /// Unpremultiplied RGBA8 pixels.
    pub pixels: Vec<u8>,
    /// Size of the image file in pixels, kept when `fit` scales the
    /// pixels down so the preview still lays it out at full size (#331).
    pub natural: [u32; 2],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImageError {
    /// Message ID for the UI.
    Unsupported,
    TooLarge,
    Unreadable,
}

impl ImageError {
    pub fn message_id(&self) -> &'static str {
        match self {
            ImageError::Unsupported => "image-unsupported",
            ImageError::TooLarge => "image-too-large",
            ImageError::Unreadable => "image-unreadable",
        }
    }
}

/// Where an image reference points, decided before any file is read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImageSource {
    Local(PathBuf),
    /// An existing file outside the document's folder (canonical path):
    /// shown only after the user allows its folder.
    Outside(PathBuf),
    /// Remote images are never fetched.
    Remote,
    /// Outside the document's folder, or an unsupported scheme.
    Blocked,
}

/// Resolve an image URL from a document in `doc_dir`. Only files inside
/// that folder (or below it) are allowed.
pub fn resolve(url: &str, doc_dir: Option<&Path>) -> ImageSource {
    let u = url.trim();
    let lower = u.to_ascii_lowercase();
    if lower.starts_with("http://") || lower.starts_with("https://") || lower.starts_with("//") {
        return ImageSource::Remote;
    }
    if lower.contains(':') && !(lower.len() > 2 && lower.as_bytes()[1] == b':') {
        return ImageSource::Blocked; // data:, file:, javascript:, …
    }
    if text3_markdown::is_network_path(u) {
        // `\\host\share\x.png`: even resolving it would send the user's
        // Windows credentials to that host, before anything is shown.
        return ImageSource::Blocked;
    }
    let Some(dir) = doc_dir else {
        return ImageSource::Blocked;
    };
    let rel = u.split(['#', '?']).next().unwrap_or("").replace("%20", " ");
    let candidate = dir.join(rel);
    match (candidate.canonicalize(), dir.canonicalize()) {
        (Ok(file), Ok(root)) if file.starts_with(&root) && file.is_file() => {
            ImageSource::Local(file)
        }
        (Ok(file), Ok(_)) if file.is_file() => ImageSource::Outside(file),
        (Ok(_), Ok(_)) => ImageSource::Blocked,
        _ => ImageSource::Local(candidate), // missing: reported as unreadable
    }
}

/// Read and decode an image within the limits.
pub fn load(path: &Path) -> Result<Rgba, ImageError> {
    let meta = std::fs::metadata(path).map_err(|_| ImageError::Unreadable)?;
    if meta.len() > MAX_FILE_BYTES {
        return Err(ImageError::TooLarge);
    }
    let bytes = std::fs::read(path).map_err(|_| ImageError::Unreadable)?;
    decode(&bytes)
}

pub fn decode(bytes: &[u8]) -> Result<Rgba, ImageError> {
    let mut reader = image::ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|_| ImageError::Unreadable)?;
    if reader.format().is_none() {
        return Err(ImageError::Unsupported);
    }
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(MAX_DIMENSION);
    limits.max_image_height = Some(MAX_DIMENSION);
    limits.max_alloc = Some(MAX_ALLOC);
    reader.limits(limits);
    let img = reader.decode().map_err(|e| match e {
        image::ImageError::Limits(_) => ImageError::TooLarge,
        image::ImageError::Unsupported(_) => ImageError::Unsupported,
        _ => ImageError::Unreadable,
    })?;
    let rgba = img.to_rgba8();
    Ok(Rgba {
        width: rgba.width(),
        height: rgba.height(),
        natural: [rgba.width(), rgba.height()],
        pixels: rgba.into_raw(),
    })
}

/// `img` scaled down to at most `max_side` pixels on each side (the
/// largest texture the window accepts), keeping its aspect ratio. The
/// natural size stays, so only the sharpness drops, not the shown size.
pub fn fit(img: Rgba, max_side: u32) -> Rgba {
    let max_side = max_side.max(1);
    let fits = img.width <= max_side && img.height <= max_side;
    let whole = img.pixels.len() as u64 == u64::from(img.width) * u64::from(img.height) * 4;
    if fits || !whole {
        return img;
    }
    let scale = f64::from(max_side) / f64::from(img.width.max(img.height));
    let w = ((f64::from(img.width) * scale).round() as u32).clamp(1, max_side);
    let h = ((f64::from(img.height) * scale).round() as u32).clamp(1, max_side);
    let Some(src) = image::RgbaImage::from_raw(img.width, img.height, img.pixels) else {
        unreachable!("pixel count checked above");
    };
    let out = image::imageops::resize(&src, w, h, image::imageops::FilterType::Triangle);
    Rgba {
        width: w,
        height: h,
        pixels: out.into_raw(),
        natural: img.natural,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png(w: u32, h: u32) -> Vec<u8> {
        let img = image::RgbaImage::from_pixel(w, h, image::Rgba([10, 20, 30, 255]));
        let mut out = std::io::Cursor::new(Vec::new());
        img.write_to(&mut out, image::ImageFormat::Png).unwrap();
        out.into_inner()
    }

    #[test]
    fn large_images_are_scaled_to_the_texture_limit() {
        let big = decode(&png(5000, 2500)).unwrap();
        let r = fit(big, 4096);
        assert_eq!((r.width, r.height), (4096, 2048));
        assert_eq!(r.pixels.len(), 4096 * 2048 * 4);
        assert_eq!(&r.pixels[..4], &[10, 20, 30, 255]);
        assert_eq!(r.natural, [5000, 2500]);
        let small = decode(&png(3, 2)).unwrap();
        assert_eq!(fit(small.clone(), 4096), small);
    }

    #[test]
    fn tall_narrow_images_keep_their_natural_size() {
        // #331: a 100×8000 image is stored as 51×4096 but laid out as
        // 100×8000, not at half width.
        let r = fit(decode(&png(100, 8000)).unwrap(), 4096);
        assert_eq!((r.width, r.height), (51, 4096));
        assert_eq!(r.natural, [100, 8000]);
    }

    #[test]
    fn decodes_png() {
        let r = decode(&png(3, 2)).unwrap();
        assert_eq!((r.width, r.height, r.pixels.len()), (3, 2, 24));
        assert_eq!(&r.pixels[..4], &[10, 20, 30, 255]);
    }

    #[test]
    fn refuses_huge_dimensions_and_garbage() {
        assert_eq!(
            decode(&png(MAX_DIMENSION + 1, 1)),
            Err(ImageError::TooLarge)
        );
        assert_eq!(decode(b"not an image"), Err(ImageError::Unsupported));
        assert_eq!(decode(&png(4, 4)[..20]), Err(ImageError::Unreadable));
    }

    #[test]
    fn resolve_stays_inside_the_document_folder() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join("img")).unwrap();
        std::fs::write(dir.path().join("img/a.png"), png(1, 1)).unwrap();
        let outside = tempfile::tempdir().unwrap();
        std::fs::write(outside.path().join("x.png"), png(1, 1)).unwrap();
        let d = Some(dir.path());
        assert!(matches!(resolve("img/a.png", d), ImageSource::Local(_)));
        assert!(
            matches!(resolve("img/a%20b.png", d), ImageSource::Local(_)),
            "missing → unreadable later"
        );
        assert_eq!(resolve("https://x.org/a.png", d), ImageSource::Remote);
        assert_eq!(
            resolve("data:image/png;base64,AAAA", d),
            ImageSource::Blocked
        );
        assert_eq!(resolve("file:///etc/passwd", d), ImageSource::Blocked);
        let escape = format!(
            "../{}/x.png",
            outside.path().file_name().unwrap().to_string_lossy()
        );
        assert_eq!(
            resolve(&escape, d),
            ImageSource::Outside(outside.path().join("x.png").canonicalize().unwrap())
        );
        assert_eq!(resolve("a.png", None), ImageSource::Blocked);
        for unc in [
            r"\\attacker\share\x.png",
            r"\\?\UNC\attacker\share\x.png",
            r"/\attacker\share\x.png",
        ] {
            assert_eq!(resolve(unc, d), ImageSource::Blocked, "{unc}");
        }
    }
}
