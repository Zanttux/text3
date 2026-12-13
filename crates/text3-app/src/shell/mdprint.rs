//! Printing a Markdown document's preview (#532; G1 design on the issue).
//!
//! The pages show what the preview shows, laid out for paper: the
//! preview's own drawing code (`preview::print_block`, in its print mode)
//! draws each block into an egui context that never reaches a screen, at
//! the text area's width and in the Light theme, and the shapes it paints
//! become the platform's page items. The text is measured by egui with the
//! fonts the editor uses, and the platform draws it with the same font
//! data, at the positions egui chose. Then blocks go onto pages: a heading
//! never ends a page, code, lists and paragraphs break between lines with
//! at least two lines on each side, images and diagrams never break (one
//! taller than a page is drawn smaller), and a table breaks between rows
//! with its header row repeated.
//!
//! Nothing here runs before the user prints; it runs on the print job's
//! threads (never two at once), from its own copy of the document.

use std::collections::HashMap;
use std::sync::Arc;

use eframe::egui;
use text3_markdown::{Block, BlockKind, Inline};
use text3_platform::print::{Area, Bitmap, Item, PrintFont, Rgba, TextRun};

use crate::imagecache::ImageView;
use crate::preview;

/// Body text size on paper, in points (G1).
pub(super) const BODY: f32 = 11.0;

/// Space between top-level blocks, as in the preview at [`BODY`] (its
/// gap and egui's item spacing).
const GAP: f32 = 10.0;

/// Points per pixel the blocks are laid out at: positions are kept to
/// half a point, and an image's pixel is half a point (as on a Retina
/// screen).
const PIXELS_PER_POINT: f32 = 2.0;

/// Blocks laid out in one egui pass, at most (and about this many bytes of
/// source), so coordinates stay small.
const CHUNK_BLOCKS: usize = 64;
const CHUNK_BYTES: usize = 64 * 1024;

/// Space left between blocks in a pass, so each shape belongs to one.
const PASS_GAP: f32 = 40.0;

/// Messages the preview shows on the page, translated when the job is
/// taken (the localizer stays on the UI thread).
pub(super) const SHOWN_MESSAGES: &[&str] = &[
    "image-remote",
    "image-blocked",
    "image-outside",
    "image-unreadable",
    "image-unsupported",
    "image-too-large",
    "preview-mermaid-unsupported-type",
    "preview-mermaid-unsupported-syntax",
    "preview-mermaid-too-large",
    "preview-mermaid-pie-ignored",
    "preview-mermaid-gantt-excludes",
    "number-thousand",
];

/// What is needed to print a Markdown document's preview, taken from its
/// tab when the user prints.
pub(super) struct MdTaken {
    /// The preview's blocks when they are of the text printed; otherwise
    /// the text is parsed on the job's thread.
    pub blocks: Option<Arc<Vec<Block>>>,
    /// The fonts the editor draws with (egui's definitions).
    pub fonts: egui::FontDefinitions,
    /// No CJK font among them: one is added for a document with CJK text.
    pub add_cjk: bool,
    /// The document's folder, and the folders the user allowed images
    /// from this session (the preview's rules, `images::resolve`).
    pub doc_dir: Option<std::path::PathBuf>,
    pub allowed: Vec<std::path::PathBuf>,
    pub messages: HashMap<String, String>,
    /// The interface language, for the few messages with numbers in them.
    pub locale: String,
}

/// An image as loaded for printing.
#[derive(Clone)]
enum Loaded {
    Ready(egui::TextureHandle, egui::Vec2),
    Note(&'static str),
}

/// Decoded pixels kept for one job at most; images past it print as the
/// preview's "too large" note (#666 review).
const IMAGE_BYTES: usize = 256 * 1024 * 1024;

/// The job's images: by Markdown URL (resolved once), by file (decoded
/// once, whatever URLs name it), and the pixels the pages draw.
#[derive(Default)]
struct Images {
    by_url: HashMap<String, Loaded>,
    by_path: HashMap<std::path::PathBuf, Loaded>,
    bitmaps: HashMap<egui::TextureId, Arc<Bitmap>>,
    bytes: usize,
}

/// What a part of a unit is, vertically: text, an image or a mark that is
/// never split (`Atom`), or a frame or rule drawn behind or beside other
/// items, which a page break splits (`Frame`).
#[derive(Debug, Clone, Copy, PartialEq)]
enum Span {
    Atom(f32, f32),
    Frame(f32, f32),
}

/// One block (or a table's row) as laid out, in its own coordinates: y = 0
/// is its top.
#[derive(Debug, Clone, Default)]
pub(super) struct Unit {
    /// In paint order.
    items: Vec<(Item, Span)>,
    /// The atoms' indices in `items`, by the middle of their span, so a
    /// page finds its part of a long unit without going through all of it.
    by_mid: Vec<u32>,
    /// The frames' indices in `items`.
    frames: Vec<u32>,
    height: f32,
    /// Lines (and other parts never split), top to bottom, overlapping
    /// ones merged: a page may break between two of them.
    bands: Vec<(f32, f32)>,
    /// Never broken: images, diagrams, headings, rules, table rows.
    atomic: bool,
    /// Drawn smaller when taller than a page (images, diagrams).
    scalable: bool,
    /// Never last on a page: headings and table header rows.
    keep_with_next: bool,
    /// A table row: the unit of its header row, repeated at the top of a
    /// page the table continues on.
    header: Option<usize>,
    /// Space above it, unless it starts a page.
    gap: f32,
}

/// Part of a unit placed on a page: its `from..to` drawn at `at`, at
/// `scale`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Placed {
    unit: usize,
    from: f32,
    to: f32,
    at: f32,
    scale: f32,
}

/// The Markdown preview of a document as pages.
pub(super) struct MdPrint {
    taken: MdTaken,
    rope: ropey::Rope,
    ctx: Option<egui::Context>,
    images: Images,
    /// Units laid out for (width, syntax colours).
    units: Option<((u32, bool), Vec<Unit>)>,
    pages: Vec<Vec<Placed>>,
}

impl std::fmt::Debug for MdPrint {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MdPrint")
            .field("pages", &self.pages.len())
            .finish_non_exhaustive()
    }
}

impl MdPrint {
    /// `rope` is parsed when the job is laid out if `taken` has no blocks.
    pub(super) fn new(taken: MdTaken, rope: ropey::Rope) -> Self {
        Self {
            taken,
            rope,
            ctx: None,
            images: Images::default(),
            units: None,
            pages: Vec::new(),
        }
    }

    /// The fonts page items name: 0 the text's, 1 the code's (egui's first
    /// face of each family, which measured them), from [`CJK_FONT`] on the
    /// CJK faces egui measured CJK text with, in [`CJK_FACES`]' order
    /// (#669, #703).
    pub(super) fn fonts(&self) -> Vec<PrintFont> {
        let fonts = &self.taken.fonts;
        let font = |name: Option<&String>| PrintFont {
            // Shared with egui's fonts, not copied (#702 review).
            data: name
                .and_then(|name| fonts.font_data.get(name))
                .map(|d| (d.font.clone(), d.index)),
            family: None,
            size: f64::from(BODY),
        };
        let first = |family| fonts.families.get(&family).and_then(|names| names.first());
        // The CJK faces whenever the layout had them (`Marks::cjk` asks
        // the same fonts): added for a document with CJK text, or the
        // editor's own with a CJK interface. Their bytes are shared.
        let mut out = vec![
            font(first(egui::FontFamily::Proportional)),
            font(first(egui::FontFamily::Monospace)),
        ];
        for name in CJK_FACES {
            out.push(font(Some(&name.to_owned())));
        }
        out
    }

    /// CJK faces for a document with CJK text when the editor's fonts
    /// have none (once): its main language's, a Korean one for Hangul
    /// beside kana or Chinese characters, and a Chinese one for Chinese
    /// characters a Japanese face lacks (#703).
    fn add_cjk(&mut self) {
        if self.taken.add_cjk {
            // The editor shows CJK only with a CJK interface; on paper it
            // is measured with the system's CJK fonts whatever the language.
            let (lang, hangul, han) = cjk_language(&self.rope);
            if let Some(lang) = lang
                && let Some(face) = text3_app::fonts::cjk_face(lang)
            {
                let measured =
                    super::install_cjk(&mut self.taken.fonts, CJK_FACE, &face, None, None);
                let first = text3_app::fonts::cjk_file(lang).map(|(path, _)| path);
                let darkness = text3_app::fonts::darkness(&face);
                let other = |l| text3_app::fonts::other_cjk_face(l, first.as_deref(), darkness);
                if hangul
                    && lang != "ko"
                    && let Some((ko, own)) = other("ko")
                {
                    super::install_cjk(
                        &mut self.taken.fonts,
                        "text3-cjk-ko",
                        &ko,
                        measured.as_ref(),
                        own,
                    );
                }
                if han
                    && lang != "zh-CN"
                    && let Some((zh, own)) = other("zh-CN")
                {
                    super::install_cjk(
                        &mut self.taken.fonts,
                        "text3-cjk-zh",
                        &zh,
                        measured.as_ref(),
                        own,
                    );
                }
            }
            self.taken.add_cjk = false;
        }
    }

    /// Lays the preview out on pages with a text area of `width` ×
    /// `height` points; returns the number of pages.
    pub(super) fn lay_out(&mut self, width: f32, height: f32, syntax: bool) -> usize {
        let key = (width.to_bits(), syntax);
        if self.units.as_ref().is_none_or(|(k, _)| *k != key) {
            let units = self.units_for(width, height, syntax);
            self.units = Some((key, units));
        }
        let units = self.units.as_ref().map_or(&[][..], |(_, u)| u);
        self.pages = paginate(units, height);
        self.pages.len().max(1)
    }

    /// What page `page` shows, in the text area's coordinates.
    pub(super) fn items(&self, page: usize) -> Vec<Item> {
        let (Some(placed), Some((_, units))) = (self.pages.get(page), &self.units) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for p in placed {
            if let Some(u) = units.get(p.unit) {
                place_items(u, p, &mut out);
            }
        }
        out
    }

    fn context(&mut self) -> egui::Context {
        if self.ctx.is_none() {
            self.add_cjk();
        }
        let taken = &self.taken.fonts;
        self.ctx
            .get_or_insert_with(|| {
                let mut fonts = taken.clone();
                // Each CJK face alone, to ask which one has a character
                // (#703).
                for name in CJK_FACES {
                    if fonts.font_data.contains_key(name) {
                        fonts
                            .families
                            .insert(egui::FontFamily::Name(name.into()), vec![name.into()]);
                    }
                }
                let ctx = egui::Context::default();
                ctx.set_fonts(fonts);
                crate::theme::apply(&ctx, egui::Theme::Light, &crate::theme::LIGHT);
                ctx.set_theme(egui::ThemePreference::Light);
                ctx.options_mut(|o| o.warn_on_id_clash = false);
                ctx
            })
            .clone()
    }

    /// Every block drawn at `width`, as units.
    fn units_for(&mut self, width: f32, height: f32, syntax: bool) -> Vec<Unit> {
        let blocks = match &self.taken.blocks {
            Some(b) => b.clone(),
            None => {
                let b = Arc::new(text3_markdown::parse(&self.rope.to_string()));
                self.taken.blocks = Some(b.clone());
                b
            }
        };
        if syntax {
            warm_grammars(&blocks);
        }
        let ctx = self.context();
        let l10n = text3_i18n::Localizer::new(&[self.taken.locale.as_str()]).ok();
        let messages = &self.taken.messages;
        let untranslated = |id: &str| messages.get(id).cloned().unwrap_or_else(|| id.to_owned());
        let format = |id: &str, args: &[(&str, text3_i18n::FluentValue<'_>)]| match &l10n {
            Some(l) => {
                let mut fa = text3_i18n::FluentArgs::new();
                for (k, v) in args {
                    fa.set(*k, v.clone());
                }
                l.format(id, Some(&fa))
            }
            None => id.to_owned(),
        };
        let mut units = Vec::new();
        let mut start = 0;
        while start < blocks.len() {
            let mut end = start;
            let mut bytes = 0;
            while end < blocks.len() && end - start < CHUNK_BLOCKS && bytes < CHUNK_BYTES {
                bytes += block_bytes(&blocks[end]);
                end += 1;
            }
            let chunk = &blocks[start..end];
            let laid = {
                let images = std::cell::RefCell::new(&mut self.images);
                let image = |url: &str| -> ImageView {
                    let mut images = images.borrow_mut();
                    let found = match images.by_url.get(url) {
                        Some(l) => l.clone(),
                        None => {
                            let l = load_image(&ctx, &self.taken, url, &mut images);
                            images.by_url.insert(url.to_owned(), l.clone());
                            l
                        }
                    };
                    match found {
                        Loaded::Ready(t, n) => ImageView::Ready(t, n),
                        Loaded::Note(id) => ImageView::Note(id),
                    }
                };
                let st = preview::Style {
                    p: &crate::theme::LIGHT,
                    size: BODY,
                    untranslated: &untranslated,
                    format: &format,
                    image: &image,
                    generation: 0,
                    print: Some(preview::Print {
                        syntax,
                        max_height: height.max(BODY),
                    }),
                };
                draw_chunk(&ctx, chunk, width, &st)
            };
            // Each shape belongs to the block its middle is in (blocks are
            // PASS_GAP apart in the pass).
            let mut mine: Vec<Vec<&egui::Shape>> = vec![Vec::new(); laid.blocks.len()];
            for shape in &laid.shapes {
                let r = shape.visual_bounding_rect();
                if !r.is_finite() {
                    continue;
                }
                let y = r.center().y;
                let k = laid
                    .blocks
                    .partition_point(|b| b.rect.bottom() + PASS_GAP / 2.0 < y);
                if let Some(v) = mine.get_mut(k) {
                    v.push(shape);
                }
            }
            let bitmaps = &self.images.bitmaps;
            let marks = Marks {
                links: &laid.links,
                code: &laid.code,
                cjk: CjkFaces::new(&ctx, &self.taken.fonts),
            };
            for ((b, drawn), shapes) in chunk.iter().zip(laid.blocks).zip(mine) {
                to_units(b, drawn, &shapes, &marks, bitmaps, &mut units);
            }
            start = end;
        }
        units
    }
}

/// Compiles the grammars of the document's code blocks on this thread, so
/// the preview's highlighting (which never waits for one) colours them.
fn warm_grammars(blocks: &[Block]) {
    fn walk(b: &Block, hl: &mut text3_language::Highlighter, depth: usize) {
        if depth > text3_markdown::MAX_DEPTH {
            return;
        }
        match &*b.kind {
            // Highlighting a block compiles its language's grammar and the
            // grammars injected into it.
            BlockKind::Code { lang, text } if text.len() <= 64 * 1024 => {
                if let Some(l) = text3_language::Lang::from_fence(lang) {
                    let _ = hl.highlight(l, text.as_bytes(), None);
                }
            }
            BlockKind::Quote(children) => children.iter().for_each(|c| walk(c, hl, depth + 1)),
            BlockKind::List { items, .. } => items
                .iter()
                .flat_map(|i| &i.blocks)
                .for_each(|c| walk(c, hl, depth + 1)),
            _ => {}
        }
    }
    let mut hl = text3_language::Highlighter::new();
    for b in blocks {
        walk(b, &mut hl, 0);
    }
}

/// The CJK language whose font draws most of `rope`'s CJK text: Japanese
/// with kana, else Korean with Hangul, else Chinese with Chinese
/// characters; `None` without CJK text. And whether there are Hangul and
/// Chinese characters.
fn cjk_language(rope: &ropey::Rope) -> (Option<&'static str>, bool, bool) {
    let (mut kana, mut han, mut hangul) = (false, false, false);
    for c in rope.chars() {
        match c as u32 {
            0x3040..=0x30FF => kana = true,
            0xAC00..=0xD7FF | 0x1100..=0x11FF | 0x3130..=0x318F => hangul = true,
            0x4E00..=0x9FFF | 0x3400..=0x4DBF => han = true,
            _ => {}
        }
        if kana && hangul && han {
            break;
        }
    }
    // Hangul beside Chinese characters is Korean with Hanja (#707
    // review): the Korean face, with its forms of the punctuation.
    let lang = if kana {
        Some("ja")
    } else if hangul {
        Some("ko")
    } else if han {
        Some("zh-CN")
    } else {
        None
    };
    (lang, hangul, han)
}

/// The name of the first CJK face in egui's fonts, the shell's and the
/// job's.
const CJK_FACE: &str = "text3-cjk";

/// The CJK faces, in the order they are tried (see `shell::CJK_MORE`).
const CJK_FACES: [&str; 5] = [
    CJK_FACE,
    "text3-cjk-ja",
    "text3-cjk-ko",
    "text3-cjk-zh",
    super::CJK_KANA,
];

/// The font index of runs in the first CJK face (see [`MdPrint::fonts`]).
const CJK_FONT: usize = 2;

/// Which of the job's CJK faces egui took a character from: the first one,
/// in the fonts' order, that has it (#703: Korean beside kana draws with
/// the Korean face, not the Japanese one).
struct CjkFaces {
    ctx: egui::Context,
    /// The faces there are: indexes into [`CJK_FACES`].
    present: Vec<usize>,
    /// Each face's egui scale and downward offset (a fraction of the
    /// size), by [`CJK_FACES`] index, in the proportional and the
    /// monospaced family (each has its own copy of the face, lowered onto
    /// its first face, #711): a fallback face is sized to the first one
    /// (#708), and the page draws it so.
    tweaks: [[(f32, f32); CJK_FACES.len()]; 2],
    found: std::cell::RefCell<HashMap<char, Option<usize>>>,
}

impl CjkFaces {
    fn new(ctx: &egui::Context, fonts: &egui::FontDefinitions) -> Option<Self> {
        // In egui's order: the kana face comes before the others (#720).
        let kana = CJK_FACES.len() - 1;
        let present: Vec<usize> = std::iter::once(kana)
            .chain(0..kana)
            .filter(|&i| fonts.font_data.contains_key(CJK_FACES[i]))
            .collect();
        let tweak = |name: &str| {
            fonts
                .font_data
                .get(name)
                .map(|d| (d.tweak.scale, d.tweak.y_offset_factor))
        };
        let proportional = CJK_FACES.map(|name| tweak(name).unwrap_or((1.0, 0.0)));
        let mut mono = proportional;
        for (t, name) in mono.iter_mut().zip(CJK_FACES) {
            if let Some(m) = tweak(&super::mono_name(name)) {
                *t = m;
            }
        }
        let tweaks = [proportional, mono];
        (!present.is_empty()).then(|| Self {
            ctx: ctx.clone(),
            present,
            tweaks,
            found: std::cell::RefCell::default(),
        })
    }

    /// The scale and downward offset of the face with font index `font`,
    /// in the monospaced family or the proportional one.
    fn tweak(&self, font: usize, mono: bool) -> (f32, f32) {
        self.tweaks[usize::from(mono)]
            .get(font.wrapping_sub(CJK_FONT))
            .copied()
            .unwrap_or((1.0, 0.0))
    }

    /// The font index of the face egui took `c` from.
    fn font(&self, c: char) -> Option<usize> {
        *self.found.borrow_mut().entry(c).or_insert_with(|| {
            self.present.iter().copied().find_map(|i| {
                let id = egui::FontId::new(BODY, egui::FontFamily::Name(CJK_FACES[i].into()));
                self.ctx
                    .fonts_mut(|f| f.has_glyph(&id, c))
                    .then_some(CJK_FONT + i)
            })
        })
    }
}

/// Bytes of source a block holds, about (for chunking).
fn block_bytes(b: &Block) -> usize {
    match &*b.kind {
        BlockKind::Code { text, .. } | BlockKind::Html(text) | BlockKind::FrontMatter(text) => {
            text.len()
        }
        BlockKind::Paragraph(i) | BlockKind::Heading { inlines: i, .. } => inline_bytes(i),
        _ => 256,
    }
}

fn inline_bytes(inlines: &[Inline]) -> usize {
    inlines
        .iter()
        .map(|i| match i {
            Inline::Text(t) | Inline::Code(t) | Inline::Html(t) => t.len(),
            Inline::Strong(c) | Inline::Emph(c) | Inline::Strike(c) => inline_bytes(c),
            Inline::Link { url, children } => url.len() + inline_bytes(children),
            Inline::Image { url, alt } => url.len() + alt.len(),
            Inline::SoftBreak | Inline::LineBreak => 1,
        })
        .sum()
}

/// Loads an image for printing as the preview shows it (its folder rules
/// and limits); remote images are never fetched.
fn load_image(ctx: &egui::Context, taken: &MdTaken, url: &str, images: &mut Images) -> Loaded {
    use text3_app::images::ImageSource;
    let path = match text3_app::images::resolve(url, taken.doc_dir.as_deref()) {
        ImageSource::Local(path) => path,
        ImageSource::Outside(path) if taken.allowed.iter().any(|d| path.starts_with(d)) => path,
        ImageSource::Outside(_) => return Loaded::Note("image-outside"),
        ImageSource::Remote => return Loaded::Note("image-remote"),
        ImageSource::Blocked => return Loaded::Note("image-blocked"),
    };
    if let Some(l) = images.by_path.get(&path) {
        return l.clone();
    }
    // Large enough for the text width at 300 dpi.
    let loaded = match text3_app::images::load(&path).map(|img| text3_app::images::fit(img, 2_500))
    {
        Ok(img) if images.bytes + img.pixels.len() > IMAGE_BYTES => Loaded::Note("image-too-large"),
        Ok(img) => {
            images.bytes += img.pixels.len();
            let size = [img.width as usize, img.height as usize];
            let colour = egui::ColorImage::from_rgba_unmultiplied(size, &img.pixels);
            let tex = ctx.load_texture(url, colour, egui::TextureOptions::LINEAR);
            images.bitmaps.insert(
                tex.id(),
                Arc::new(Bitmap {
                    width: img.width,
                    height: img.height,
                    rgba: img.pixels,
                }),
            );
            let [w, h] = img.natural;
            Loaded::Ready(tex, egui::vec2(w as f32, h as f32))
        }
        Err(e) => Loaded::Note(e.message_id()),
    };
    images.by_path.insert(path, loaded.clone());
    loaded
}

/// One pass of blocks: what each block covers and the shapes drawn.
struct Chunk {
    blocks: Vec<DrawnBlock>,
    shapes: Vec<egui::Shape>,
    links: preview::PrintLinks,
    code: Vec<Arc<egui::Galley>>,
}

struct DrawnBlock {
    rect: egui::Rect,
    /// A table's rows, header first.
    rows: Vec<egui::Rangef>,
}

fn draw_chunk(ctx: &egui::Context, blocks: &[Block], width: f32, st: &preview::Style<'_>) -> Chunk {
    let mut input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(width, 1.0e6),
        )),
        ..Default::default()
    };
    input
        .viewports
        .entry(egui::ViewportId::ROOT)
        .or_default()
        .native_pixels_per_point = Some(PIXELS_PER_POINT);
    let mut drawn = Vec::new();
    let mut links = Vec::new();
    let mut code = Vec::new();
    let mut out = ctx.run_ui(input, |ui| {
        // A pass may run twice (a widget asking for a sizing pass): only
        // the last one counts.
        drawn.clear();
        let _ = preview::take_print_links();
        let _ = preview::take_print_code();
        // Nothing is left out for being outside a screen.
        ui.set_clip_rect(egui::Rect::EVERYTHING);
        ui.set_max_width(width);
        for (i, b) in blocks.iter().enumerate() {
            let _ = preview::take_table_rows();
            let r = ui
                .scope_builder(egui::UiBuilder::new().id_salt(("md-print", i)), |ui| {
                    ui.set_max_width(width);
                    preview::print_block(ui, b, st);
                })
                .response;
            drawn.push(DrawnBlock {
                rect: r.rect,
                rows: if matches!(*b.kind, BlockKind::Table { .. }) {
                    preview::take_table_rows()
                } else {
                    Vec::new()
                },
            });
            ui.add_space(PASS_GAP);
        }
        links = preview::take_print_links();
        code = preview::take_print_code();
    });
    out.textures_delta.clear();
    let mut shapes = Vec::new();
    for c in out.shapes {
        flatten(c.shape, &mut shapes);
    }
    Chunk {
        blocks: drawn,
        shapes,
        links,
        code,
    }
}

fn flatten(shape: egui::Shape, out: &mut Vec<egui::Shape>) {
    match shape {
        egui::Shape::Vec(v) => v.into_iter().for_each(|s| flatten(s, out)),
        egui::Shape::Noop => {}
        s => out.push(s),
    }
}

/// What a pass knows about its galleys beyond their shapes.
struct Marks<'a> {
    links: &'a [(Arc<egui::Galley>, preview::Links)],
    /// Code blocks' galleys (their wrapped lines hang).
    code: &'a [Arc<egui::Galley>],
    /// The job's CJK faces, if any (see [`MdPrint::fonts`]).
    cjk: Option<CjkFaces>,
}

/// Turns a drawn block into units: one, or a table's header and rows.
fn to_units(
    b: &Block,
    drawn: DrawnBlock,
    shapes: &[&egui::Shape],
    marks: &Marks<'_>,
    bitmaps: &HashMap<egui::TextureId, Arc<Bitmap>>,
    units: &mut Vec<Unit>,
) {
    let rect = drawn.rect;
    let image_paragraph = matches!(&*b.kind, BlockKind::Paragraph(i) if i.iter().any(|i| matches!(i, Inline::Image { .. })) && i.iter().all(|i| matches!(i, Inline::Image { .. } | Inline::SoftBreak | Inline::LineBreak) || matches!(i, Inline::Text(t) if t.trim().is_empty())));
    let mermaid =
        matches!(&*b.kind, BlockKind::Code { lang, .. } if lang.eq_ignore_ascii_case("mermaid"));
    let heading = matches!(*b.kind, BlockKind::Heading { .. });
    let bold = !mermaid;
    let mut items = Vec::new();
    for s in shapes {
        convert(s, marks, bitmaps, bold, &mut items);
    }
    if !drawn.rows.is_empty() {
        // A table: a unit per row, the header first; each row's shapes
        // are those whose middle lies in it. Rows and shapes go top to
        // bottom together (#666 review: one pass, not rows × shapes).
        let header = units.len();
        let mid = |sp: &Span| {
            let (a, z) = span_range(*sp);
            (a + z) / 2.0
        };
        items.sort_by(|a, b| mid(&a.1).total_cmp(&mid(&b.1)));
        let mut rest = items.into_iter().peekable();
        for (k, row) in drawn.rows.iter().enumerate() {
            let mut in_row = Vec::new();
            while let Some((_, sp)) = rest.peek() {
                let m = mid(sp);
                // Shapes above this row (between rows) go with it.
                if m > row.max + 0.5 && k + 1 < drawn.rows.len() {
                    break;
                }
                in_row.extend(rest.next());
            }
            units.push(unit(
                in_row,
                row.min,
                row.max,
                Unit {
                    atomic: true,
                    keep_with_next: k == 0,
                    header: (k > 0).then_some(header),
                    gap: if k == 0 { GAP } else { 0.0 },
                    ..Unit::default()
                },
            ));
        }
        return;
    }
    let atomic = image_paragraph || mermaid || heading || matches!(*b.kind, BlockKind::Rule);
    units.push(unit(
        items,
        rect.top(),
        rect.bottom(),
        Unit {
            atomic,
            scalable: image_paragraph || mermaid,
            keep_with_next: heading,
            gap: GAP,
            ..Unit::default()
        },
    ));
}

/// A unit of `items` (in pass coordinates) spanning `top..bottom`.
fn unit(items: Vec<(Item, Span)>, top: f32, bottom: f32, base: Unit) -> Unit {
    let items: Vec<(Item, Span)> = items
        .into_iter()
        .map(|(i, s)| (moved(&i, 0.0, -top, 1.0), shift(s, -top)))
        .collect();
    let mut atoms: Vec<(f32, f32)> = items
        .iter()
        .filter_map(|(_, s)| match s {
            Span::Atom(a, z) if z > a => Some((*a, *z)),
            _ => None,
        })
        .collect();
    atoms.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut bands: Vec<(f32, f32)> = Vec::new();
    for (a, z) in atoms {
        match bands.last_mut() {
            Some(last) if a < last.1 - 0.25 => last.1 = last.1.max(z),
            _ => bands.push((a, z)),
        }
    }
    let mut by_mid = Vec::new();
    let mut frames = Vec::new();
    for (k, (_, sp)) in items.iter().enumerate() {
        match sp {
            Span::Atom(..) => by_mid.push(k as u32),
            Span::Frame(..) => frames.push(k as u32),
        }
    }
    by_mid.sort_by(|a, b| mid_of(&items[*a as usize].1).total_cmp(&mid_of(&items[*b as usize].1)));
    Unit {
        items,
        by_mid,
        frames,
        height: (bottom - top).max(0.0),
        bands,
        ..base
    }
}

fn mid_of(s: &Span) -> f32 {
    let (a, z) = span_range(*s);
    (a + z) / 2.0
}

fn span_range(s: Span) -> (f32, f32) {
    match s {
        Span::Atom(a, z) | Span::Frame(a, z) => (a, z),
    }
}

fn shift(s: Span, dy: f32) -> Span {
    match s {
        Span::Atom(a, z) => Span::Atom(a + dy, z + dy),
        Span::Frame(a, z) => Span::Frame(a + dy, z + dy),
    }
}

fn rgba(c: egui::Color32) -> Option<Rgba> {
    let [r, g, b, a] = c.to_srgba_unmultiplied();
    (a > 0).then_some([r, g, b, a])
}

fn area(r: egui::Rect) -> Area {
    [r.min.x, r.min.y, r.max.x, r.max.y]
}

/// Rectangles this tall or taller are frames (code blocks, diagrams'
/// canvases), which a page break may split; smaller ones are marks.
const FRAME_MIN: f32 = 2.5 * BODY;

/// Converts one egui shape to page items with their vertical spans.
fn convert(
    shape: &egui::Shape,
    marks: &Marks<'_>,
    bitmaps: &HashMap<egui::TextureId, Arc<Bitmap>>,
    bold: bool,
    out: &mut Vec<(Item, Span)>,
) {
    use egui::Shape as S;
    let stroke = |s: egui::Stroke| {
        (s.width > 0.0)
            .then(|| rgba(s.color).map(|c| (s.width, c)))
            .flatten()
    };
    match shape {
        S::Rect(r) if r.brush.is_some() => {
            // An image: a rectangle filled with its texture.
            if let Some(bitmap) = r
                .brush
                .as_ref()
                .and_then(|b| bitmaps.get(&b.fill_texture_id))
            {
                out.push((
                    Item::Image {
                        rect: area(r.rect),
                        image: bitmap.clone(),
                    },
                    Span::Atom(r.rect.top(), r.rect.bottom()),
                ));
            }
        }
        S::Rect(r) => {
            let w = r.stroke.width;
            let rect = match r.stroke_kind {
                egui::StrokeKind::Inside => r.rect.shrink(w / 2.0),
                egui::StrokeKind::Outside => r.rect.expand(w / 2.0),
                egui::StrokeKind::Middle => r.rect,
            };
            let (fill, stroke) = (rgba(r.fill), stroke(r.stroke));
            if fill.is_none() && stroke.is_none() {
                return;
            }
            let radius = r.corner_radius.average();
            let span = if rect.height() >= FRAME_MIN {
                Span::Frame(rect.top(), rect.bottom())
            } else {
                Span::Atom(rect.top(), rect.bottom())
            };
            let item = Item::Rect {
                rect: area(rect),
                radius,
                fill,
                stroke,
            };
            out.push((item, span));
        }
        S::LineSegment { points, stroke: s } => {
            let Some(stroke) = stroke(*s) else { return };
            let (a, z) = (points[0].y.min(points[1].y), points[0].y.max(points[1].y));
            // A long vertical rule (a quote's bar) runs on across a page
            // break; other lines are marks.
            let vertical = (points[0].x - points[1].x).abs() < 0.5;
            let span = if vertical && z - a >= FRAME_MIN {
                Span::Frame(a, z)
            } else {
                Span::Atom(a - stroke.0 / 2.0, z + stroke.0 / 2.0)
            };
            out.push((
                Item::Path {
                    points: points.iter().map(|p| [p.x, p.y]).collect(),
                    closed: false,
                    fill: None,
                    stroke: Some(stroke),
                },
                span,
            ));
        }
        S::Path(p) => {
            let stroke = match &p.stroke.color {
                egui::epaint::ColorMode::Solid(c) if p.stroke.width > 0.0 => {
                    rgba(*c).map(|c| (p.stroke.width, c))
                }
                _ => None,
            };
            path(&p.points, p.closed, rgba(p.fill), stroke, out);
        }
        S::Circle(c) => {
            let r = egui::Rect::from_center_size(c.center, egui::Vec2::splat(c.radius * 2.0));
            let item = Item::Rect {
                rect: area(r),
                radius: c.radius,
                fill: rgba(c.fill),
                stroke: stroke(c.stroke),
            };
            out.push((item, Span::Atom(r.top(), r.bottom())));
        }
        S::Ellipse(e) => {
            let n = 48;
            let (s, c) = e.angle.sin_cos();
            let points: Vec<egui::Pos2> = (0..n)
                .map(|k| {
                    let t = k as f32 / n as f32 * std::f32::consts::TAU;
                    let (x, y) = (e.radius.x * t.cos(), e.radius.y * t.sin());
                    e.center + egui::vec2(x * c - y * s, x * s + y * c)
                })
                .collect();
            path(&points, true, rgba(e.fill), stroke(e.stroke), out);
        }
        S::QuadraticBezier(q) => {
            let stroke = match &q.stroke.color {
                egui::epaint::ColorMode::Solid(c) => rgba(*c).map(|c| (q.stroke.width, c)),
                _ => None,
            };
            path(&q.flatten(Some(0.1)), q.closed, rgba(q.fill), stroke, out);
        }
        S::CubicBezier(q) => {
            let stroke = match &q.stroke.color {
                egui::epaint::ColorMode::Solid(c) => rgba(*c).map(|c| (q.stroke.width, c)),
                _ => None,
            };
            path(&q.flatten(Some(0.1)), q.closed, rgba(q.fill), stroke, out);
        }
        S::Mesh(m) => {
            if let Some(bitmap) = bitmaps.get(&m.texture_id) {
                let r = m.calc_bounds();
                out.push((
                    Item::Image {
                        rect: area(r),
                        image: bitmap.clone(),
                    },
                    Span::Atom(r.top(), r.bottom()),
                ));
                return;
            }
            // Filled shapes egui made as triangles (pie slices).
            for t in m.indices.as_chunks::<3>().0 {
                let v: Vec<&egui::epaint::Vertex> = t
                    .iter()
                    .filter_map(|i| m.vertices.get(*i as usize))
                    .collect();
                if v.len() == 3 {
                    let points: Vec<egui::Pos2> = v.iter().map(|v| v.pos).collect();
                    path(&points, true, rgba(v[0].color), None, out);
                }
            }
        }
        S::Text(t) => text(t, marks, bold, out),
        S::Noop | S::Vec(_) | S::Band(_) | S::Callback(_) => {}
    }
}

fn path(
    points: &[egui::Pos2],
    closed: bool,
    fill: Option<Rgba>,
    stroke: Option<(f32, Rgba)>,
    out: &mut Vec<(Item, Span)>,
) {
    if points.len() < 2 || (fill.is_none() && stroke.is_none()) {
        return;
    }
    let (a, z) = points
        .iter()
        .fold((f32::INFINITY, f32::NEG_INFINITY), |(a, z), p| {
            (a.min(p.y), z.max(p.y))
        });
    let w = stroke.map_or(0.0, |s| s.0 / 2.0);
    out.push((
        Item::Path {
            points: points.iter().map(|p| [p.x, p.y]).collect(),
            closed,
            fill: if closed { fill } else { None },
            stroke,
        },
        Span::Atom(a - w, z + w),
    ));
}

/// Whether a character is drawn on its own (the platform's fallback font
/// for it need not keep egui's advance): a wide one that is not CJK (an
/// emoji).
fn alone(c: char) -> bool {
    let mut buf = [0; 4];
    !cjk(c)
        && text3_core::print::char_advances(c.encode_utf8(&mut buf))
            .first()
            .is_some_and(|w| *w > 1)
}

/// Whether a character is Chinese, Japanese or Korean (letters, their
/// punctuation and full-width forms): drawn with the CJK face that egui
/// measured it with, in runs, so it keeps its natural width (#669).
fn cjk(c: char) -> bool {
    matches!(c as u32,
        0x1100..=0x11FF
            | 0x2E80..=0x2FDF
            | 0x3001..=0x303F
            | 0x3040..=0x31FF
            | 0x3200..=0x33FF
            | 0x3400..=0x4DBF
            | 0x4E00..=0x9FFF
            | 0xA960..=0xA97F
            | 0xAC00..=0xD7FF
            | 0xF900..=0xFAFF
            | 0xFE30..=0xFE4F
            | 0xFF01..=0xFFEF
            | 0x1B000..=0x1B16F
            | 0x20000..=0x2FA1F
            | 0x30000..=0x323AF)
}

/// Whether a glyph adds nothing to the line's width on its own (a variation
/// selector, a combining mark, a joiner, a second glyph of a cluster egui
/// gives the cluster's first character, `byte` `None`): it belongs to the
/// run before it.
fn joins(g: &egui::epaint::text::Glyph, byte: Option<usize>) -> bool {
    byte.is_none() || g.advance_width == 0.0 || no_width(g.chr)
}

/// A combining mark, a joiner or a variation selector.
fn no_width(c: char) -> bool {
    matches!(c,
        '\u{0300}'..='\u{036F}' | '\u{200D}' | '\u{FE00}'..='\u{FE0F}' | '\u{E0100}'..='\u{E01EF}')
}

/// A galley's text as runs: one per word (or per wide character), placed
/// where egui placed it, plus underlines, inline backgrounds and links.
fn text(
    t: &egui::epaint::TextShape,
    marks: &Marks<'_>,
    bold_ok: bool,
    out: &mut Vec<(Item, Span)>,
) {
    let g = &t.galley;
    let job = &g.job;
    let my_links = marks
        .links
        .iter()
        .find(|(lg, _)| Arc::ptr_eq(lg, g))
        .map(|(_, l)| l.as_slice())
        .unwrap_or(&[]);
    let (sin, cos) = t.angle.sin_cos();
    let rotate = |v: egui::Vec2| egui::vec2(v.x * cos - v.y * sin, v.x * sin + v.y * cos);
    let at = |v: egui::Vec2| t.pos + rotate(v);
    let section_at = |byte: usize| {
        job.sections
            .iter()
            .position(|s| s.byte_range.start.0 <= byte && byte < s.byte_range.end.0)
            .unwrap_or(job.sections.len().saturating_sub(1))
    };
    let colour_of = |f: &egui::TextFormat| {
        let c = if let Some(c) = t.override_text_color {
            c
        } else if f.color == egui::Color32::PLACEHOLDER {
            t.fallback_color
        } else {
            f.color
        };
        c.gamma_multiply(t.opacity_factor)
    };
    let mut chars = job.text.char_indices().peekable();
    // Code breaks between its lines, never inside a wrapped one (G1 on
    // #532): a wrapped line's rows make one span.
    let code = !job.sections.is_empty()
        && job
            .sections
            .iter()
            .all(|s| s.format.font_id.family == egui::FontFamily::Monospace);
    // A code block's wrapped lines continue a little indented (G1 on #666,
    // #670); the preview lays them out that much narrower on paper and
    // marks their galleys.
    let hang = if marks.code.iter().any(|c| Arc::ptr_eq(c, g)) {
        job.sections
            .first()
            .map_or(0.0, |s| preview::CODE_HANG_EM * s.format.font_id.size)
    } else {
        0.0
    };
    let mut line_top = None;
    for placed in &g.rows {
        let row_top = placed.pos.y;
        let row_bottom = placed.pos.y + placed.row.size.y;
        let x = placed.pos.x + if line_top.is_some() { hang } else { 0.0 };
        let top = if code {
            *line_top.get_or_insert(row_top)
        } else {
            row_top
        };
        line_top = if placed.ends_with_newline {
            None
        } else {
            Some(top)
        };
        let span_of = |a: egui::Vec2, z: egui::Vec2| {
            let (pa, pz) = (at(a), at(z));
            Span::Atom(pa.y.min(pz.y), pa.y.max(pz.y))
        };
        let row_span = span_of(egui::vec2(x, top), egui::vec2(x, row_bottom));
        // Each glyph with its byte offset in the job's text.
        let mut glyphs = Vec::with_capacity(placed.row.glyphs.len());
        for glyph in &placed.row.glyphs {
            let byte = loop {
                match chars.peek() {
                    Some((b, c)) if *c == glyph.chr => {
                        let b = *b;
                        chars.next();
                        break Some(b);
                    }
                    // Characters egui laid out without a glyph of their own
                    // (a selector shaped into the glyph before it).
                    Some((_, c)) if c.is_whitespace() || c.is_control() || no_width(*c) => {
                        chars.next();
                    }
                    _ => break None,
                }
            };
            glyphs.push((
                glyph,
                byte.map_or(job.sections.len().saturating_sub(1), section_at),
                byte,
            ));
        }
        // Where the row's text ends in the job's.
        let row_end = chars.peek().map_or(job.text.len(), |(b, _)| *b);
        if placed.ends_with_newline
            && let Some((_, '\n')) = chars.peek()
        {
            chars.next();
        }
        // Backgrounds and underlines, per section, under the text.
        let mut k = 0;
        while k < glyphs.len() {
            let sec = glyphs[k].1;
            let mut e = k;
            while e < glyphs.len() && glyphs[e].1 == sec {
                e += 1;
            }
            if let Some(s) = job.sections.get(sec) {
                let f = &s.format;
                let x0 = x + glyphs[k].0.pos.x;
                let last = glyphs[e - 1].0;
                let x1 = x + last.pos.x + last.advance_width;
                let base = row_top + glyphs[k].0.pos.y;
                if let Some(c) = rgba(f.background) {
                    rect_item(at, x0, row_top, x1, row_bottom, Some(c), row_span, out);
                }
                let size = f.font_id.size;
                let mut lines = Vec::new();
                if f.underline.width > 0.0 {
                    lines.push((base + size * 0.12, f.underline));
                }
                if t.underline.width > 0.0 {
                    lines.push((base + size * 0.12, t.underline));
                }
                if f.strikethrough.width > 0.0 {
                    lines.push((base - size * 0.3, f.strikethrough));
                }
                for (y, s) in lines {
                    let w = s.width.max(0.5);
                    let c = rgba(colour_of(&egui::TextFormat {
                        color: s.color,
                        ..f.clone()
                    }));
                    rect_item(at, x0, y - w / 2.0, x1, y + w / 2.0, c, row_span, out);
                }
            }
            k = e;
        }
        // The runs.
        let mut k = 0;
        while k < glyphs.len() {
            let (glyph, sec, _) = glyphs[k];
            if glyph.chr.is_whitespace() {
                k += 1;
                continue;
            }
            let mut e = k + 1;
            // In the CJK face: CJK that egui measured with a fallback face
            // (the job's CJK face) (#702 review: not when the main face has
            // the glyph, nor without a CJK face).
            let in_cjk = |g: &egui::epaint::text::Glyph| {
                let fallback =
                    g.font_face_ascent != g.font_ascent || g.font_face_height != g.font_height;
                marks
                    .cjk
                    .as_ref()
                    .filter(|_| cjk(g.chr) && fallback)
                    .and_then(|f| f.font(g.chr))
            };
            let wide = in_cjk(glyph);
            if !alone(glyph.chr) {
                while e < glyphs.len()
                    && glyphs[e].1 == sec
                    && !glyphs[e].0.chr.is_whitespace()
                    && !alone(glyphs[e].0.chr)
                    && (in_cjk(glyphs[e].0) == wide || joins(glyphs[e].0, glyphs[e].2))
                {
                    e += 1;
                }
            }
            // What adds no width of its own stays with the run (a variation
            // selector after an emoji).
            while e < glyphs.len() && glyphs[e].1 == sec && joins(glyphs[e].0, glyphs[e].2) {
                e += 1;
            }
            let Some(s) = job.sections.get(sec) else {
                k = e;
                continue;
            };
            let f = &s.format;
            let colour = colour_of(f);
            let Some(c) = rgba(colour) else {
                k = e;
                continue;
            };
            let mono = f.font_id.family == egui::FontFamily::Monospace;
            // egui draws its CJK faces' glyphs scaled and lowered onto the
            // shared baseline (their `FontTweak`, not in their position):
            // so does the page.
            let (scale, offset) = match (wide, &marks.cjk) {
                (Some(font), Some(c)) => c.tweak(font, mono),
                _ => (1.0, 0.0),
            };
            let lower = offset * f.font_id.size * scale;
            let p = at(egui::vec2(x + glyph.pos.x, row_top + glyph.pos.y + lower));
            let last = glyphs[e - 1].0;
            let run = TextRun {
                x: p.x,
                y: p.y,
                // The source text from the first glyph to the next run's,
                // so a cluster drawn with more glyphs (an emoji and its
                // variation selector) keeps its characters, once.
                text: match glyphs[k].2 {
                    Some(from) => {
                        let to = glyphs[e..].iter().find_map(|g| g.2).unwrap_or(row_end);
                        job.text
                            .get(from..to.max(from))
                            .unwrap_or_default()
                            .trim_end()
                            .to_owned()
                    }
                    None => glyphs[k..e].iter().map(|(g, ..)| g.chr).collect(),
                },
                width: last.pos.x + last.advance_width - glyph.pos.x,
                font: wide.unwrap_or(usize::from(mono)),
                size: f.font_id.size * scale,
                rgba: c,
                // egui has no bold face: strong text is the full text
                // colour (the preview's body is softer); on paper it is
                // also heavier.
                bold: bold_ok && !mono && colour == crate::theme::LIGHT.text,
                italic: f.italics,
                angle: t.angle,
            };
            out.push((Item::Text(run), row_span));
            k = e;
        }
        // Links: one rectangle per link on this row.
        // Only web and mail addresses become links in the PDF (G6): never
        // javascript:, file:, network paths, relative files or anchors.
        for (range, url) in my_links
            .iter()
            .filter(|(_, u)| text3_markdown::classify_link(u) == text3_markdown::LinkKind::External)
        {
            let hit: Vec<&(&egui::epaint::text::Glyph, usize, Option<usize>)> = glyphs
                .iter()
                .filter(|(_, _, b)| b.is_some_and(|b| range.contains(&b)))
                .collect();
            if let (Some(first), Some(last)) = (hit.first(), hit.last()) {
                let x0 = x + first.0.pos.x;
                let x1 = x + last.0.pos.x + last.0.advance_width;
                let (a, z) = (at(egui::vec2(x0, row_top)), at(egui::vec2(x1, row_bottom)));
                out.push((
                    Item::Link {
                        rect: [a.x.min(z.x), a.y.min(z.y), a.x.max(z.x), a.y.max(z.y)],
                        url: url.clone(),
                    },
                    row_span,
                ));
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn rect_item(
    at: impl Fn(egui::Vec2) -> egui::Pos2,
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    fill: Option<Rgba>,
    span: Span,
    out: &mut Vec<(Item, Span)>,
) {
    let Some(fill) = fill else { return };
    let (a, z) = (at(egui::vec2(x0, y0)), at(egui::vec2(x1, y1)));
    out.push((
        Item::Rect {
            rect: [a.x.min(z.x), a.y.min(z.y), a.x.max(z.x), a.y.max(z.y)],
            radius: 0.0,
            fill: Some(fill),
            stroke: None,
        },
        span,
    ));
}

/// `item` moved by (`dx`, `dy`) after scaling by `scale` about the origin.
fn moved(item: &Item, dx: f32, dy: f32, scale: f32) -> Item {
    let a = |r: &Area| {
        [
            r[0] * scale + dx,
            r[1] * scale + dy,
            r[2] * scale + dx,
            r[3] * scale + dy,
        ]
    };
    match item {
        Item::Text(t) => Item::Text(TextRun {
            x: t.x * scale + dx,
            y: t.y * scale + dy,
            size: t.size * scale,
            width: t.width * scale,
            ..t.clone()
        }),
        Item::Rect {
            rect,
            radius,
            fill,
            stroke,
        } => Item::Rect {
            rect: a(rect),
            radius: radius * scale,
            fill: *fill,
            stroke: stroke.map(|(w, c)| (w * scale, c)),
        },
        Item::Path {
            points,
            closed,
            fill,
            stroke,
        } => Item::Path {
            points: points
                .iter()
                .map(|p| [p[0] * scale + dx, p[1] * scale + dy])
                .collect(),
            closed: *closed,
            fill: *fill,
            stroke: stroke.map(|(w, c)| (w * scale, c)),
        },
        Item::Image { rect, image } => Item::Image {
            rect: a(rect),
            image: image.clone(),
        },
        Item::Link { rect, url } => Item::Link {
            rect: a(rect),
            url: url.clone(),
        },
    }
}

/// `item` cut to `from..to` (a frame running across a page break).
fn clipped(item: &Item, from: f32, to: f32) -> Option<Item> {
    match item {
        Item::Rect {
            rect,
            radius,
            fill,
            stroke,
        } => {
            let (a, z) = (rect[1].max(from), rect[3].min(to));
            (z > a).then(|| Item::Rect {
                rect: [rect[0], a, rect[2], z],
                radius: *radius,
                fill: *fill,
                stroke: *stroke,
            })
        }
        Item::Path {
            points,
            closed: false,
            fill,
            stroke,
        } if points.len() == 2 => {
            let ys = (points[0][1].max(from), points[1][1].min(to));
            let (a, z) = if points[0][1] <= points[1][1] {
                ys
            } else {
                (points[1][1].max(from), points[0][1].min(to))
            };
            (z > a).then(|| Item::Path {
                points: vec![[points[0][0], a], [points[1][0], z]],
                closed: false,
                fill: *fill,
                stroke: *stroke,
            })
        }
        other => Some(other.clone()),
    }
}

/// Adds the items of `p`'s part of `u` to `out`, in page coordinates: the
/// frames it crosses (cut to it) and the atoms whose middle is in it (the
/// first part also takes what reaches above the unit, the last what
/// reaches below it), in paint order.
fn place_items(u: &Unit, p: &Placed, out: &mut Vec<Item>) {
    const EPS: f32 = 0.25;
    let first = p.from <= EPS;
    let last = p.to >= u.height - EPS;
    let mid = |k: &u32| mid_of(&u.items[*k as usize].1);
    let a = if first {
        0
    } else {
        u.by_mid.partition_point(|k| mid(k) < p.from)
    };
    let z = if last {
        u.by_mid.len()
    } else {
        u.by_mid.partition_point(|k| mid(k) < p.to)
    };
    let mut picked: Vec<u32> = u.by_mid[a..z.max(a)].to_vec();
    for k in &u.frames {
        let (fa, fz) = span_range(u.items[*k as usize].1);
        if fz > p.from && fa < p.to {
            picked.push(*k);
        }
    }
    picked.sort_unstable();
    for k in picked {
        let (item, span) = &u.items[k as usize];
        let it = match span {
            Span::Atom(..) => item.clone(),
            Span::Frame(..) => match clipped(item, p.from, p.to) {
                Some(i) => i,
                None => continue,
            },
        };
        out.push(moved(&it, 0.0, p.at - p.from * p.scale, p.scale));
    }
}

/// Where a page may break inside `u`, after `from`: between two bands,
/// with at least two bands on each side (between `from` and the break, and
/// after it), at the middle of the space between them.
fn breaks(u: &Unit, from: f32) -> impl Iterator<Item = f32> + '_ {
    let first = u.bands.partition_point(|b| b.0 < from - 0.25);
    let n = u.bands.len();
    (first + 2..n.saturating_sub(1)).filter_map(move |k| {
        let (above, below) = (u.bands[k - 1].1, u.bands[k].0);
        (below >= above).then_some((above + below) / 2.0)
    })
}

/// The height of the start of `u` that must go on a page with what comes
/// before it: two lines of a text, or all of an unbreakable unit.
fn lead(u: &Unit) -> f32 {
    if u.atomic || u.bands.len() < 4 {
        u.height
    } else {
        u.bands[1].1
    }
}

/// The height that must start on one page with unit `i`: it, and while
/// it is kept with the next unit (a heading, a table's header row), that
/// one's start too.
fn kept_with(units: &[Unit], i: usize) -> f32 {
    let mut need = 0.0;
    let mut k = i;
    // A few in a row at most (headings straight after each other).
    for _ in 0..8 {
        let Some(u) = units.get(k) else { break };
        match units.get(k + 1) {
            Some(next) if u.keep_with_next => {
                need += u.height + next.gap;
                k += 1;
            }
            _ => return need + lead(u),
        }
    }
    need + units.get(k).map_or(0.0, lead)
}

/// Puts `units` on pages with a text area `height` points tall.
pub(super) fn paginate(units: &[Unit], height: f32) -> Vec<Vec<Placed>> {
    let mut pages = Pages {
        height: height.max(BODY),
        done: Vec::new(),
        page: Vec::new(),
        y: 0.0,
    };
    for (i, u) in units.iter().enumerate() {
        // A heading (or a table's header row) never ends a page: it goes
        // on with the start of what follows it.
        if u.keep_with_next && pages.y > 0.0 {
            let need = kept_with(units, i);
            if pages.y + u.gap + need > pages.height && need <= pages.height {
                pages.turn();
            }
        }
        let mut from = 0.0_f32;
        // A part per page at most; more means something did not move on.
        let mut parts = 0_usize;
        loop {
            parts += 1;
            // A table row starting a page has its header above it, when
            // the two fit (#666 review: a row taller than the page less
            // its header goes alone, else the header would come back on
            // every new page).
            if pages.y == 0.0
                && let Some(h) = u.header
                && let Some(hu) = units.get(h)
                && hu.height + (u.height - from) <= pages.height
                && !pages.page.iter().any(|pl| pl.unit == h)
            {
                pages.put(h, 0.0, hu.height, 0.0, 1.0);
            }
            let gap = if pages.y > 0.0 && from == 0.0 {
                u.gap
            } else {
                0.0
            };
            let room = pages.height - pages.y - gap;
            let rest = u.height - from;
            if rest <= room + 0.01 {
                pages.put(i, from, u.height, gap, 1.0);
                break;
            }
            if !u.atomic
                && let Some(cut) = breaks(u, from).take_while(|c| c - from <= room).last()
            {
                pages.put(i, from, cut, gap, 1.0);
                pages.turn();
                from = cut;
                continue;
            }
            if pages.y > 0.0 && parts < 3 {
                pages.turn();
                continue;
            }
            // Alone on a page and still too tall.
            if u.scalable {
                pages.put(i, from, u.height, gap, (room / rest).min(1.0));
                break;
            }
            // Cut where a band ends within the page, else at its foot.
            let limit = from + room.max(BODY);
            let cut = u
                .bands
                .iter()
                .map(|b| b.1)
                .rfind(|z| *z > from + 0.5 && *z <= limit)
                .unwrap_or(limit);
            pages.put(i, from, cut, gap, 1.0);
            pages.turn();
            from = cut;
        }
    }
    pages.finish()
}

/// Pages being filled.
struct Pages {
    height: f32,
    done: Vec<Vec<Placed>>,
    page: Vec<Placed>,
    /// Where the next part goes on `page`.
    y: f32,
}

impl Pages {
    /// Puts `from..to` of unit `unit` on the page, `gap` below what is
    /// there, at `scale`.
    fn put(&mut self, unit: usize, from: f32, to: f32, gap: f32, scale: f32) {
        let at = self.y + gap;
        self.page.push(Placed {
            unit,
            from,
            to,
            at,
            scale,
        });
        self.y = at + (to - from) * scale;
    }

    /// Starts a new page (unless this one is still empty).
    fn turn(&mut self) {
        if !self.page.is_empty() {
            self.done.push(std::mem::take(&mut self.page));
        }
        self.y = 0.0;
    }

    fn finish(mut self) -> Vec<Vec<Placed>> {
        self.turn();
        if self.done.is_empty() {
            self.done.push(Vec::new());
        }
        self.done
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text_unit(lines: usize, line: f32, base: Unit) -> Unit {
        let items = (0..lines)
            .map(|k| {
                let top = k as f32 * line;
                (
                    Item::Rect {
                        rect: [0.0, top, 10.0, top + line - 2.0],
                        radius: 0.0,
                        fill: Some([0, 0, 0, 255]),
                        stroke: None,
                    },
                    Span::Atom(top, top + line - 2.0),
                )
            })
            .collect();
        unit(items, 0.0, lines as f32 * line, base)
    }

    fn para(lines: usize) -> Unit {
        text_unit(
            lines,
            14.0,
            Unit {
                gap: GAP,
                ..Unit::default()
            },
        )
    }

    fn heading() -> Unit {
        text_unit(
            1,
            20.0,
            Unit {
                atomic: true,
                keep_with_next: true,
                gap: GAP,
                ..Unit::default()
            },
        )
    }

    fn units_on(pages: &[Vec<Placed>]) -> Vec<Vec<usize>> {
        pages
            .iter()
            .map(|p| p.iter().map(|pl| pl.unit).collect())
            .collect()
    }

    #[test]
    fn a_heading_never_ends_a_page() {
        // 100 pt pages: a 5-line paragraph (70 pt), then a heading that
        // would fit (20 pt) but not with two lines after it.
        let units = vec![para(5), heading(), para(6)];
        let pages = paginate(&units, 100.0);
        let on = units_on(&pages);
        assert_eq!(on[0], vec![0], "{pages:?}");
        assert_eq!(on[1][0], 1, "the heading starts the next page");
        assert_eq!(on[1][1], 2);
    }

    #[test]
    fn text_breaks_between_lines_with_two_on_each_side() {
        // 20 lines of 14 pt on 100 pt pages: 7 lines fit per page (98 pt).
        let units = vec![para(20)];
        let pages = paginate(&units, 100.0);
        assert!(pages.len() >= 3, "{pages:?}");
        for p in &pages {
            for pl in p {
                let lines = units[0]
                    .bands
                    .iter()
                    .filter(|b| b.0 >= pl.from - 0.3 && b.1 <= pl.to + 0.3)
                    .count();
                assert!(lines >= 2, "{pl:?}: {lines} lines");
                assert!(pl.to - pl.from <= 100.0, "{pl:?}");
            }
        }
        // Every line is on exactly one page.
        let mut seen = 0;
        for p in &pages {
            let mut items = Vec::new();
            for pl in p {
                place_items(&units[0], pl, &mut items);
            }
            seen += items.len();
            for i in &items {
                if let Item::Rect { rect, .. } = i {
                    assert!(rect[3] <= 100.0 + 0.01, "{rect:?} below the page");
                }
            }
        }
        assert_eq!(seen, 20);
    }

    #[test]
    fn a_three_line_paragraph_moves_whole() {
        // Room for two lines only: no break leaves two on each side.
        let units = vec![para(5), para(3)];
        let pages = paginate(&units, 100.0);
        assert_eq!(units_on(&pages), vec![vec![0], vec![1]]);
    }

    #[test]
    fn a_tall_image_is_drawn_smaller_and_never_split() {
        let img = text_unit(
            1,
            300.0,
            Unit {
                atomic: true,
                scalable: true,
                gap: GAP,
                ..Unit::default()
            },
        );
        let units = vec![para(2), img];
        let pages = paginate(&units, 100.0);
        assert_eq!(units_on(&pages), vec![vec![0], vec![1]]);
        let pl = pages[1][0];
        assert!((pl.scale - 100.0 / 300.0).abs() < 0.01, "{pl:?}");
        let mut items = Vec::new();
        place_items(&units[1], &pl, &mut items);
        let Item::Rect { rect, .. } = &items[0] else {
            panic!("{items:?}")
        };
        assert!(rect[3] <= 100.0 + 0.01, "{rect:?}");
    }

    #[test]
    fn table_rows_repeat_the_header_on_each_page() {
        let row = |header: Option<usize>, keep: bool| {
            text_unit(
                1,
                20.0,
                Unit {
                    atomic: true,
                    keep_with_next: keep,
                    header,
                    gap: if keep { GAP } else { 0.0 },
                    ..Unit::default()
                },
            )
        };
        let mut units = vec![para(2), row(None, true)];
        for _ in 0..10 {
            units.push(row(Some(1), false));
        }
        let pages = paginate(&units, 100.0);
        assert!(pages.len() >= 3, "{pages:?}");
        for p in &pages[1..] {
            assert_eq!(p[0].unit, 1, "the header first: {p:?}");
            assert_eq!(p[0].at, 0.0);
            assert!(p[1].at >= 20.0, "{p:?}");
        }
        // Every row printed once.
        let rows: usize = pages
            .iter()
            .map(|p| p.iter().filter(|pl| pl.unit >= 2).count())
            .sum();
        assert_eq!(rows, 10);
    }

    /// Runs `f` on a thread and fails if it takes longer than `secs`
    /// (#666 review: paginating once looped for ever).
    fn within<T: Send + 'static>(secs: u64, f: impl FnOnce() -> T + Send + 'static) -> T {
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(f());
        });
        rx.recv_timeout(std::time::Duration::from_secs(secs))
            .expect("finished in time")
    }

    /// #666 review: a table row that does not fit below its repeated
    /// header goes alone (cut at a line end), and pagination ends.
    #[test]
    fn a_row_taller_than_the_page_less_its_header_ends() {
        let pages = within(10, || {
            let header = text_unit(
                1,
                20.0,
                Unit {
                    atomic: true,
                    keep_with_next: true,
                    gap: GAP,
                    ..Unit::default()
                },
            );
            let row = text_unit(
                6,
                15.0,
                Unit {
                    atomic: true,
                    header: Some(0),
                    ..Unit::default()
                },
            );
            assert_eq!(row.height, 90.0);
            paginate(&[header, row.clone(), row], 100.0)
        });
        assert!(pages.len() <= 4, "{pages:?}");
        // Every row is printed whole once (90 pt fits a 100 pt page).
        let rows: Vec<&Placed> = pages.iter().flatten().filter(|p| p.unit > 0).collect();
        assert_eq!(rows.len(), 2, "{pages:?}");
        for p in pages.iter().flatten() {
            assert!(p.at + (p.to - p.from) * p.scale <= 100.0 + 0.01, "{p:?}");
        }
    }

    /// #666 review: a table cell longer than a page breaks at its line ends
    /// across pages, in bounded time.
    #[test]
    fn a_table_cell_longer_than_a_page_breaks() {
        let (pages, words) = within(120, || {
            let dir = tempfile::tempdir().expect("a folder");
            let mut md = sample_source(dir.path());
            md.rope = ropey::Rope::from_str(&format!(
                "| a | b |\n|---|---|\n| {} | y |\n",
                "word ".repeat(3000)
            ));
            let pages = md.lay_out(AREA.0, AREA.1, true);
            let words: usize = (0..pages)
                .map(|p| {
                    md.items(p)
                        .iter()
                        .filter(|i| matches!(i, Item::Text(t) if t.text == "word"))
                        .count()
                })
                .sum();
            (pages, words)
        });
        assert!(pages >= 2, "{pages} pages");
        assert_eq!(words, 3000, "every word printed once");
    }

    /// #666 review: a table of thousands of rows is laid out in one pass
    /// over its shapes, not rows × shapes.
    #[test]
    fn a_long_table_lays_out_in_time() {
        let pages = within(120, || {
            let dir = tempfile::tempdir().expect("a folder");
            let mut md = sample_source(dir.path());
            let mut t = String::from("| name | value |\n|---|---|\n");
            for r in 0..4000 {
                t.push_str(&format!("| row {r} | {r} |\n"));
            }
            md.rope = ropey::Rope::from_str(&t);
            let n = md.lay_out(AREA.0, AREA.1, true);
            let last = texts(&md.items(n - 1));
            assert!(last.contains("row 3999"), "{last}");
            assert!(last.starts_with("name value"), "the header repeats");
            n
        });
        assert!(pages > 50, "{pages}");
    }

    /// G6 (#666 review): only web and mail addresses become PDF links.
    #[test]
    fn only_web_and_mail_links_are_clickable() {
        let dir = tempfile::tempdir().expect("a folder");
        let mut md = sample_source(dir.path());
        md.rope = ropey::Rope::from_str(
            "[a](javascript:alert(1)) [b](file:///etc/passwd) [c](smb://host/share) \
             [d](notes.md) [e](#top) [f](https://example.org/) [g](mailto:x@example.org)\n",
        );
        md.lay_out(AREA.0, AREA.1, true);
        let urls: Vec<String> = md
            .items(0)
            .into_iter()
            .filter_map(|i| match i {
                Item::Link { url, .. } => Some(url),
                _ => None,
            })
            .collect();
        assert_eq!(urls, ["https://example.org/", "mailto:x@example.org"]);
    }

    fn runs(md: &MdPrint) -> Vec<TextRun> {
        md.items(0)
            .into_iter()
            .filter_map(|i| match i {
                Item::Text(t) => Some(t),
                _ => None,
            })
            .collect()
    }

    /// CJK text, in code too, is drawn with the CJK face in runs (#669):
    /// inline code `代码` stays one run, and the job names that face.
    #[test]
    fn cjk_is_drawn_with_the_cjk_face_in_runs() {
        if text3_app::fonts::cjk_face("zh-CN").is_none() {
            return; // No CJK system font here (CI's Linux runner).
        }
        let dir = tempfile::tempdir().expect("a folder");
        let mut md = sample_source(dir.path());
        md.rope = ropey::Rope::from_str(
            "正文 `代码` text `mixed 中文 code`\n\n```rust\nlet 名称 = \"你好\"; // 注释\n```\n\nEmoji 🙂 here.\n",
        );
        md.lay_out(AREA.0, AREA.1, true);
        let runs = runs(&md);
        let font_of = |text: &str| {
            runs.iter()
                .find(|r| r.text == text)
                .map(|r| r.font)
                .unwrap_or_else(|| {
                    panic!(
                        "no run {text:?} in {:?}",
                        runs.iter().map(|r| &r.text).collect::<Vec<_>>()
                    )
                })
        };
        for cjk in ["正文", "代码", "中文", "名称", "你好", "注释"] {
            assert_eq!(font_of(cjk), CJK_FONT, "{cjk}");
        }
        assert_eq!(font_of("mixed"), 1);
        assert_eq!(font_of("text"), 0);
        // An emoji is still drawn on its own, in the text's face.
        assert_eq!(font_of("🙂"), 0);
        assert_eq!(md.fonts().len(), CJK_FONT + CJK_FACES.len());
        assert!(
            md.fonts()[CJK_FONT].data.is_some(),
            "a CJK face for CJK text"
        );
    }

    /// Body text after inline code stays on the line's baseline (#703):
    /// every body run of a line, CJK or Latin, before or after inline code,
    /// at one height, and the code with it.
    #[test]
    fn text_after_inline_code_keeps_the_baseline() {
        let dir = tempfile::tempdir().expect("a folder");
        let mut fonts = egui::FontDefinitions::default();
        if let Some((data, index)) = text3_app::fonts::ui_face() {
            fonts.font_data.insert(
                "text3-ui".into(),
                Arc::new(egui::FontData::from_blob(data, index)),
            );
            if let Some(list) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
                list.insert(0, "text3-ui".into());
            }
        }
        let mut md = sample_source_with(dir.path(), fonts);
        md.rope = ropey::Rope::from_str(
            "正文里的行内代码 `代码` 和 `打印预览` 应保持完整宽度，也一样。\n\n\
             Latin before `code` after text.\n",
        );
        md.lay_out(AREA.0, AREA.1, true);
        let found = runs(&md);
        let y = |t: &str| found.iter().find(|r| r.text == t).map(|r| r.y).unwrap();
        for t in ["和", "应保持完整宽度，也一样。"] {
            assert_eq!(y(t), y("正文里的行内代码"), "{t}");
        }
        for t in ["before", "code", "after", "text."] {
            assert_eq!(y(t), y("Latin"), "{t}");
        }
    }

    /// Korean beside kana draws with the Korean face, kana and kanji with
    /// the Japanese one (#703): each run with the face egui took its
    /// characters from.
    #[test]
    fn korean_beside_kana_uses_the_korean_face() {
        let dir = tempfile::tempdir().expect("a folder");
        let mut md = sample_source(dir.path());
        md.rope = ropey::Rope::from_str("日本語のテキスト `コード` 한국어 `코드` 텍스트\n");
        md.lay_out(AREA.0, AREA.1, true);
        let fonts = md.fonts();
        let ko = CJK_FONT + 2;
        if fonts[ko].data.is_none() {
            return; // No Korean system font here.
        }
        let found = runs(&md);
        let font = |t: &str| found.iter().find(|r| r.text == t).map(|r| r.font).unwrap();
        assert_eq!(font("日本語のテキスト"), CJK_FONT);
        assert_eq!(font("コード"), CJK_FONT);
        for t in ["한국어", "코드", "텍스트"] {
            assert_eq!(font(t), ko, "{t}");
        }
        // Drawn at the size egui measured the Korean face with: scaled to
        // the Japanese face's ideographs (#708). The job's Korean face,
        // which may be a lighter weight than the system's regular (#718).
        let size = |t: &str| found.iter().find(|r| r.text == t).map(|r| r.size).unwrap();
        // Measured as `other_cjk_face` measures it (#719 review: a lighter
        // file without 日 by its regular face's 日).
        let ja_face = text3_app::fonts::cjk_face("ja").expect("the Japanese face");
        let ja = text3_app::fonts::cjk_metrics(&ja_face).expect("an ideograph");
        let file = text3_app::fonts::cjk_file("ja").map(|(p, _)| p);
        let (_, k) = text3_app::fonts::other_cjk_face(
            "ko",
            file.as_deref(),
            text3_app::fonts::darkness(&ja_face),
        )
        .expect("the Korean face the job has");
        let k = k.expect("a measure for its size");
        let (scale, _) = text3_app::fonts::cjk_fallback_tweak(&ja, &k, super::super::CJK_Y_OFFSET)
            .expect("a tweak");
        assert!((size("한국어") / size("日本語のテキスト") - scale).abs() < 1e-3);
    }

    /// Korean with Hanja in an English interface prints with the Korean
    /// face first (#707 review): not a Chinese one with its forms of the
    /// Hanja and of 、。「」.
    #[test]
    fn korean_with_hanja_uses_the_korean_face() {
        assert_eq!(
            cjk_language(&ropey::Rope::from_str("한국어 漢字")),
            (Some("ko"), true, true)
        );
        assert_eq!(
            cjk_language(&ropey::Rope::from_str("日本語の漢字 한국어")).0,
            Some("ja"),
            "kana still means Japanese"
        );
        assert_eq!(
            cjk_language(&ropey::Rope::from_str("中文")).0,
            Some("zh-CN")
        );
        let Some(ko) = text3_app::fonts::cjk_face("ko") else {
            return; // No Korean system font here.
        };
        let dir = tempfile::tempdir().expect("a folder");
        let mut md = sample_source(dir.path());
        md.rope = ropey::Rope::from_str("한국어 漢字 문서、「인용」。\n");
        md.lay_out(AREA.0, AREA.1, true);
        let fonts = md.fonts();
        let (data, index) = fonts[CJK_FONT].bytes().expect("a CJK face");
        assert_eq!(
            (data.len(), index),
            ((*ko.0).as_ref().len(), ko.1),
            "the Korean face"
        );
        let found = runs(&md);
        let font = |t: &str| found.iter().find(|r| r.text.contains(t)).map(|r| r.font);
        assert_eq!(font("한국어"), Some(CJK_FONT));
        assert_eq!(font("「인용」"), Some(CJK_FONT), "{found:?}");
    }

    /// The CJK face only for CJK that egui measured with a fallback face
    /// (#702 review): a code font with CJK glyphs draws its own, and
    /// full-width forms in a document without CJK stay in the text face,
    /// not lowered.
    #[test]
    fn the_cjk_face_only_where_egui_fell_back_to_it() {
        let dir = tempfile::tempdir().expect("a folder");
        // (a) A code font that has CJK glyphs: the CJK face itself first.
        let Some(face) = text3_app::fonts::cjk_face("zh-CN") else {
            return;
        };
        let mut fonts = egui::FontDefinitions::default();
        fonts.font_data.insert(
            "cjk-code".into(),
            Arc::new(egui::FontData::from_blob(face.0, face.1)),
        );
        if let Some(list) = fonts.families.get_mut(&egui::FontFamily::Monospace) {
            list.insert(0, "cjk-code".into());
        }
        let mut md = sample_source_with(dir.path(), fonts);
        md.rope = ropey::Rope::from_str("正文\n\n```text\nlet 名称 = 1;\n```\n");
        md.lay_out(AREA.0, AREA.1, true);
        let found = runs(&md);
        let run = |t: &str| found.iter().find(|r| r.text == t).cloned().unwrap();
        assert_eq!(run("名称").font, 1, "drawn in the code font that has it");
        assert_eq!(run("名称").y, run("let").y, "and not lowered");
        assert_eq!(run("正文").font, CJK_FONT);
        // (b) No CJK in the document: no CJK face, full-width forms in
        // the text face, on the line.
        let mut md = sample_source(dir.path());
        md.rope = ropey::Rope::from_str("Price ５０％ off\n");
        md.lay_out(AREA.0, AREA.1, true);
        let found = runs(&md);
        let run = |t: &str| found.iter().find(|r| r.text == t).cloned().unwrap();
        assert!(md.fonts()[CJK_FONT].data.is_none(), "no CJK face loaded");
        assert_eq!(run("５０％").font, 0);
        assert_eq!(run("５０％").y, run("Price").y);
        // (c) The editor's CJK face (a CJK interface) and only full-width
        // forms and CJK brackets: what egui measured with it is drawn with
        // it, so the job has its bytes (#702 re-review).
        let mut fonts = egui::FontDefinitions::default();
        let Some(face) = text3_app::fonts::cjk_face("zh-CN") else {
            return;
        };
        super::super::install_cjk(&mut fonts, CJK_FACE, &face, None, None);
        let mut md = sample_source_with(dir.path(), fonts);
        md.taken.add_cjk = false;
        md.rope = ropey::Rope::from_str("Price ５０％ off 〈x〉 ＡＢ\n");
        md.lay_out(AREA.0, AREA.1, true);
        let found = runs(&md);
        let fonts = md.fonts();
        for r in found.iter().filter(|r| r.font == CJK_FONT) {
            assert!(
                fonts[CJK_FONT].data.is_some(),
                "{:?} needs the CJK face",
                r.text
            );
        }
        assert!(found.iter().any(|r| r.font == CJK_FONT), "{found:?}");
    }

    /// Only code blocks hang (#702 review): inline HTML (monospace, no
    /// background) alone in a table cell wraps as it is laid out.
    #[test]
    fn inline_html_in_a_table_cell_does_not_hang() {
        let dir = tempfile::tempdir().expect("a folder");
        let mut md = sample_source(dir.path());
        let words = (0..40)
            .map(|i| format!("w{i}"))
            .collect::<Vec<_>>()
            .join(" ");
        md.rope = ropey::Rope::from_str(&format!(
            "| a | b |\n|---|---|\n| x | <span title=\"{words}\"> |\n"
        ));
        md.lay_out(AREA.0, AREA.1, true);
        let found = runs(&md);
        let html: Vec<&TextRun> = found
            .iter()
            .filter(|r| {
                r.text.starts_with('w')
                    || r.text.starts_with("<span")
                    || r.text.starts_with("title")
            })
            .collect();
        let mut rows: Vec<(f32, f32)> = Vec::new();
        for r in &html {
            match rows.iter_mut().find(|(y, _)| (*y - r.y).abs() < 0.5) {
                Some((_, x)) => *x = x.min(r.x),
                None => rows.push((r.y, r.x)),
            }
        }
        assert!(rows.len() >= 2, "it wraps: {rows:?}");
        let left = rows.iter().map(|(_, x)| *x).fold(f32::INFINITY, f32::min);
        assert!(rows.iter().all(|(_, x)| (x - left).abs() < 0.5), "{rows:?}");
    }

    /// Glyphs that add no width (a variation selector, an ideographic
    /// variation selector) stay with the run before them (#702 review).
    #[test]
    fn zero_width_glyphs_join_the_run_before() {
        let dir = tempfile::tempdir().expect("a folder");
        let mut md = sample_source(dir.path());
        md.rope = ropey::Rope::from_str("A ❤\u{FE0F} B 葛\u{E0100}城 e\u{0301}x\n");
        md.lay_out(AREA.0, AREA.1, true);
        let found = runs(&md);
        let texts: Vec<&str> = found.iter().map(|r| r.text.as_str()).collect();
        // Each once, with its selector (egui gives the selector's glyph the
        // heart as its character).
        for want in ["❤\u{FE0F}", "葛\u{E0100}城", "e\u{0301}x"] {
            assert!(texts.contains(&want), "{want:?} in {texts:?}");
        }
    }

    /// A code block's wrapped line continues a hanging indent further
    /// right (#670); its first row and the next line start at the left.
    #[test]
    fn wrapped_code_lines_hang() {
        let dir = tempfile::tempdir().expect("a folder");
        let mut md = sample_source(dir.path());
        let long = "word ".repeat(60);
        md.rope = ropey::Rope::from_str(&format!("```text\nfirst {long}\nnext line\n```\n"));
        md.lay_out(AREA.0, AREA.1, true);
        let runs = runs(&md);
        let x_of = |text: &str| runs.iter().find(|r| r.text == text).map(|r| r.x).unwrap();
        let left = x_of("first");
        assert_eq!(x_of("next"), left);
        // Rows of the long line after the first: each starts with "word".
        let mut rows: Vec<(f32, f32)> = runs
            .iter()
            .filter(|r| r.text == "word")
            .map(|r| (r.y, r.x))
            .collect();
        rows.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
        rows.dedup_by(|a, b| a.0 == b.0);
        assert!(rows.len() >= 3, "{rows:?}");
        let hang = preview::CODE_HANG_EM * runs.iter().find(|r| r.text == "first").unwrap().size;
        for (_, x) in &rows[1..] {
            assert!(
                (x - (left + hang)).abs() < 0.5,
                "{x} against {left} + {hang}"
            );
        }
        // Still inside the text area.
        assert!(runs.iter().all(|r| r.x + r.width <= AREA.0 + 0.5));
    }

    /// The G1 sample: headings, a long code block, a wide table, a long
    /// table, an image, a Mermaid diagram, links and a task list.
    pub(crate) fn sample() -> String {
        let mut md = String::from(
            "---\ntitle: Sample\n---\n\n# Printing the preview\n\n\
             Text with **strong** and *emphasis*, `inline code`, a link to \
             [Text³](https://zanttux.github.io/text3/) and one that says its own \
             address: <https://example.org/>.\n\n\
             - [x] Release notes written\n- [ ] Translations checked\n\n\
             > A quote that is long enough to wrap onto a second line on paper, \
             as quotes in real documents do.\n\n![Lockup](lockup.png)\n\n\
             ![Remote](https://example.org/x.png)\n\n",
        );
        md.push_str("## Code\n\n```rust\n");
        for i in 0..120 {
            md.push_str(&format!(
                "let value_{i} = compute({i}); // a comment that makes this line long enough to wrap on paper {i}\n"
            ));
        }
        md.push_str("```\n\n## A wide table\n\n|");
        for c in 0..14 {
            md.push_str(&format!(" Column{c} |"));
        }
        md.push_str("\n|");
        md.push_str(&"---|".repeat(14));
        md.push_str("\n|");
        for c in 0..14 {
            md.push_str(&format!(" value{c}withalongword |"));
        }
        md.push_str("\n\n## A long table\n\n| Name | Value |\n|---|---:|\n");
        for r in 0..80 {
            md.push_str(&format!("| row {r} | {} |\n", r * 7));
        }
        md.push_str("\n## Diagram\n\n```mermaid\nflowchart LR\n  A[Start] --> B{Choice}\n  B --> C[End]\n```\n\n");
        md.push_str("Last paragraph. 日本語のテキストと中文。\n");
        md
    }

    pub(crate) fn sample_source(dir: &std::path::Path) -> MdPrint {
        sample_source_with(dir, egui::FontDefinitions::default())
    }

    pub(crate) fn sample_source_with(
        dir: &std::path::Path,
        fonts: egui::FontDefinitions,
    ) -> MdPrint {
        std::fs::copy(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../assets/brand/about-lockup.png"),
            dir.join("lockup.png"),
        )
        .expect("the test image");
        let taken = MdTaken {
            blocks: None,
            fonts,
            add_cjk: true,
            doc_dir: Some(dir.to_owned()),
            allowed: Vec::new(),
            messages: HashMap::new(),
            locale: "en-US".into(),
        };
        MdPrint::new(taken, ropey::Rope::from_str(&sample()))
    }

    fn texts(items: &[Item]) -> String {
        items
            .iter()
            .filter_map(|i| match i {
                Item::Text(t) => Some(t.text.as_str()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// A4 at 100 % with the header and footer: the text area Text³'s print
    /// path gives (523 × 698 pt less the header and footer rows).
    const AREA: (f32, f32) = (523.0, 650.0);

    /// G1 golden pages (#532): the sample laid out on A4 breaks where the
    /// design says.
    #[test]
    fn the_sample_breaks_where_the_design_says() {
        let dir = tempfile::tempdir().expect("a folder");
        let mut md = sample_source(dir.path());
        let pages = md.lay_out(AREA.0, AREA.1, true);
        assert!(pages >= 4, "{pages} pages");
        let units = &md.units.as_ref().expect("laid out").1;
        let mut code_parts = 0;
        let mut long_rows = Vec::new();
        for (n, page) in md.pages.iter().enumerate() {
            // Nothing below the text area.
            for p in page {
                let u = &units[p.unit];
                assert!(
                    p.at + (p.to - p.from) * p.scale <= AREA.1 + 0.5,
                    "page {n}: {p:?} runs off the page"
                );
                if !u.atomic && p.to - p.from < u.height - 0.5 {
                    // A broken text: at least two lines on each side.
                    let lines = u
                        .bands
                        .iter()
                        .filter(|b| b.0 >= p.from - 0.3 && b.1 <= p.to + 0.3)
                        .count();
                    assert!(lines >= 2, "page {n}: {lines} lines of a broken block");
                    code_parts += 1;
                }
            }
            // A heading never ends a page.
            if n + 1 < md.pages.len()
                && let Some(last) = page.last()
            {
                assert!(
                    !units[last.unit].keep_with_next,
                    "page {n} ends with a heading or a table header"
                );
            }
            let text = texts(&md.items(n));
            if text.contains("row 79") || text.contains("row 40") {
                long_rows.push(n);
            }
        }
        assert!(code_parts >= 2, "the long code block breaks across pages");
        // The long table goes on over a page break, its header on top.
        let text = |n: usize| texts(&md.items(n));
        let continued = (0..md.pages.len())
            .find(|n| text(*n).contains("row 79"))
            .expect("the last row");
        assert!(
            text(continued).starts_with("Name Value"),
            "the header repeats: {}",
            &text(continued)[..60.min(text(continued).len())]
        );
        let all: Vec<Item> = (0..md.pages.len()).flat_map(|n| md.items(n)).collect();
        let words = texts(&all);
        // Links: the address after the text, unless the text is the address.
        assert!(
            words.contains("Text³ (https://zanttux.github.io/text3/)"),
            "{words}"
        );
        assert!(!words.contains("(https://example.org/)"), "{words}");
        assert!(all.iter().any(
            |i| matches!(i, Item::Link { url, .. } if url == "https://zanttux.github.io/text3/")
        ));
        // The image, whole; the remote one as its note.
        let images: Vec<&Item> = all
            .iter()
            .filter(|i| matches!(i, Item::Image { .. }))
            .collect();
        assert_eq!(images.len(), 1, "one image");
        if let Item::Image { rect, .. } = images[0] {
            assert!(
                rect[2] - rect[0] <= AREA.0 + 0.5 && rect[3] - rect[1] > 50.0,
                "{rect:?}"
            );
        }
        assert!(words.contains("[Remote] image-remote"), "{words}");
        // Code wraps: its long lines go on, nothing is cut at the edge.
        let right = all
            .iter()
            .filter_map(|i| match i {
                Item::Text(t) => Some(t.x),
                _ => None,
            })
            .fold(0.0_f32, f32::max);
        assert!(right < AREA.0, "text starts beyond the text area: {right}");
        // The wide table is drawn smaller, then cut with "…".
        let col13 = all
            .iter()
            .any(|i| matches!(i, Item::Text(t) if t.text == "Column13"));
        let small = all.iter().any(
            |i| matches!(i, Item::Text(t) if t.text.starts_with("Column") && t.size < BODY - 0.5),
        );
        assert!(small, "the wide table is scaled");
        assert!(!col13 || words.contains("…") || small, "{words}");
        // The diagram's labels and the task list's text are there.
        assert!(
            words.contains("Start") && words.contains("Choice"),
            "{words}"
        );
        assert!(words.contains("Release"), "{words}");
    }

    /// Syntax colours off prints code in the text colour; on, in colours.
    #[test]
    fn syntax_colours_follow_the_option() {
        let dir = tempfile::tempdir().expect("a folder");
        let mut md = sample_source(dir.path());
        let code_colours = |md: &MdPrint| {
            let mut set = std::collections::HashSet::new();
            for n in 0..md.pages.len() {
                for i in md.items(n) {
                    if let Item::Text(t) = i
                        && t.font == 1
                        && t.text.starts_with("compute")
                    {
                        set.insert(t.rgba);
                    }
                }
            }
            set
        };
        md.lay_out(AREA.0, AREA.1, false);
        let plain = code_colours(&md);
        md.lay_out(AREA.0, AREA.1, true);
        let coloured = code_colours(&md);
        assert_eq!(plain.len(), 1, "{plain:?}");
        assert!(!coloured.is_empty() && coloured != plain, "{coloured:?}");
    }

    /// TEXT3_MD_PDF=<folder>: writes the sample's pages as PDFs (A4) through
    /// the platform's drawing (macOS, Linux), for looking at; with
    /// TEXT3_MD_FILE=<file.md> that file's instead (beside its images).
    #[test]
    fn sample_pdf() {
        let Some(out) = std::env::var_os("TEXT3_MD_PDF") else {
            return;
        };
        let file = std::env::var_os("TEXT3_MD_FILE").map(std::path::PathBuf::from);
        let dir = tempfile::tempdir().expect("a folder");
        let doc_dir = file
            .as_ref()
            .and_then(|f| f.parent().map(std::path::Path::to_path_buf))
            .unwrap_or_else(|| dir.path().to_owned());
        let text = match &file {
            Some(f) => std::fs::read_to_string(f).expect("the Markdown file"),
            None => sample(),
        };
        let stem = file
            .as_ref()
            .and_then(|f| f.file_stem().map(|s| s.to_string_lossy().into_owned()))
            .unwrap_or_else(|| "preview".into());
        for (name, options) in [
            (
                "preview.pdf",
                text3_platform::print::PrintOptions {
                    preview: true,
                    ..Default::default()
                },
            ),
            (
                "preview-plain.pdf",
                text3_platform::print::PrintOptions {
                    preview: true,
                    syntax_colors: false,
                    header_footer: false,
                    ..Default::default()
                },
            ),
        ] {
            // The interface font first, as the editor installs it.
            let mut fonts = egui::FontDefinitions::default();
            if let Some((data, index)) = text3_app::fonts::ui_face() {
                fonts.font_data.insert(
                    "text3-ui".into(),
                    Arc::new(egui::FontData::from_blob(data, index)),
                );
                if let Some(list) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
                    list.insert(0, "text3-ui".into());
                }
            }
            let mut md = sample_source_with(dir.path(), fonts);
            md.rope = ropey::Rope::from_str(&text);
            md.taken.doc_dir = Some(doc_dir.clone());
            let snap = text3_app::print::Snapshot {
                rope: ropey::Rope::from_str(&text),
                name: format!("{stem}.md"),
                date: "2026-12-06".into(),
                page_label: format!(
                    "Page {} of {}",
                    text3_app::print::PAGE_MARK,
                    text3_app::print::PAGES_MARK
                ),
                tab: 4,
                selections: Vec::new(),
                colors: Vec::new(),
                ink: super::super::print::ink(),
            };
            let source = super::super::print::JobSource::new(snap, Some(md));
            let font = PrintFont {
                size: 10.0,
                ..PrintFont::default()
            };
            let path = std::path::Path::new(&out).join(name.replace("preview", &stem));
            let started = std::time::Instant::now();
            let pages = text3_platform::print::write_pdf(Box::new(source), &font, options, &path);
            println!("{name}: {pages:?} pages in {:?}", started.elapsed());
        }
    }

    /// G2 (#532): how long a 1 MiB Markdown document (the benchmark's
    /// `1mb.md`) takes to lay out on A4 pages, and to draw into a PDF
    /// (macOS). `cargo test -p text3-app --release --bin text3
    /// print_layout_time -- --ignored --nocapture`
    #[test]
    #[ignore = "a measurement"]
    fn print_layout_time() {
        let text = super::super::preview_bench::markdown(1 << 20, false);
        let mut fonts = egui::FontDefinitions::default();
        if let Some((data, index)) = text3_app::fonts::ui_face() {
            fonts.font_data.insert(
                "text3-ui".into(),
                Arc::new(egui::FontData::from_blob(data, index)),
            );
            if let Some(list) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
                list.insert(0, "text3-ui".into());
            }
        }
        let taken = || MdTaken {
            blocks: None,
            fonts: fonts.clone(),
            add_cjk: false,
            doc_dir: None,
            allowed: Vec::new(),
            messages: HashMap::new(),
            locale: "en-US".into(),
        };
        for run in 0..2 {
            let mut md = MdPrint::new(taken(), ropey::Rope::from_str(&text));
            let t = std::time::Instant::now();
            let pages = md.lay_out(AREA.0, AREA.1, true);
            let laid = t.elapsed();
            let t = std::time::Instant::now();
            let items: usize = (0..pages).map(|p| md.items(p).len()).sum();
            println!(
                "run {run}: 1 MiB: {pages} pages laid out in {laid:?}; {items} items made in {:?}",
                t.elapsed()
            );
            // What the panel does on the UI thread when the drawn blocks are
            // there: Preview chosen, header and footer toggled (#666 review).
            let t = std::time::Instant::now();
            md.lay_out(AREA.0, AREA.1 + 40.0, true);
            println!(
                "run {run}: pages again for another height in {:?}",
                t.elapsed()
            );
            let t = std::time::Instant::now();
            md.lay_out(AREA.0 * 0.9, AREA.1, true);
            println!(
                "run {run}: laid out again for other paper in {:?}",
                t.elapsed()
            );
        }
        if let Some(out) = std::env::var_os("TEXT3_MD_PDF") {
            let md = MdPrint::new(taken(), ropey::Rope::from_str(&text));
            let snap = text3_app::print::Snapshot {
                rope: ropey::Rope::from_str(&text),
                name: "1mb.md".into(),
                date: "2026-12-06".into(),
                page_label: format!(
                    "Page {} of {}",
                    text3_app::print::PAGE_MARK,
                    text3_app::print::PAGES_MARK
                ),
                tab: 4,
                selections: Vec::new(),
                colors: Vec::new(),
                ink: super::super::print::ink(),
            };
            let source = super::super::print::JobSource::new(snap, Some(md));
            let font = PrintFont {
                size: 10.0,
                ..PrintFont::default()
            };
            let options = text3_platform::print::PrintOptions {
                preview: true,
                ..Default::default()
            };
            let t = std::time::Instant::now();
            let pages = text3_platform::print::write_pdf(
                Box::new(source),
                &font,
                options,
                &std::path::Path::new(&out).join("1mb.pdf"),
            );
            println!(
                "1 MiB: {pages:?} pages laid out and drawn into a PDF in {:?}",
                t.elapsed()
            );
        }
    }
}
