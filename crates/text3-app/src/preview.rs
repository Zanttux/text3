//! Read-only Markdown preview rendered from `text3_markdown` blocks.
//!
//! Nothing here touches the network or runs document content. Clicking a
//! link only reports it; the shell decides what is allowed (confirmation
//! for web links, never for blocked schemes). Images show their alt text.

use crate::surface::Surface;
use std::collections::HashMap;
use std::ops::Range;
use std::sync::Arc;

use eframe::egui::{
    self, Color32, CursorIcon, FontFamily, FontId, RichText, Sense, Stroke, text::LayoutJob,
    text::TextFormat,
};
use text3_i18n::FluentValue;
use text3_markdown::{Align, Block, BlockKind, Inline, MAX_DEPTH};

use crate::theme::Palette;

/// Documents larger than this are not previewed (bounded UI-thread work).
pub const MAX_PREVIEW_BYTES: usize = 2 * 1024 * 1024;

#[derive(Clone, Copy)]
pub struct Style<'a> {
    pub p: &'a Palette,
    pub size: f32,
    pub untranslated: &'a dyn Fn(&str) -> String,
    /// Localize a message with arguments (accessibility text).
    pub format: crate::structured::Tr<'a>,
    /// Resolve and load an image by its Markdown URL.
    pub image: &'a dyn Fn(&str) -> crate::imagecache::ImageView,
    /// Changes when something else that sizes blocks changes: the
    /// interface language (the image notes) and the installed fonts.
    pub generation: u64,
    /// Laid out for paper (#532), not for the screen.
    pub print: Option<Print>,
}

/// How the preview differs on paper (G1 on #532): code blocks wrap,
/// links print their address after the text, tables fit the width, notes
/// about images are boxed, and nothing scrolls or reacts to the pointer.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Print {
    /// Code blocks in syntax colours (else the text colour).
    pub syntax: bool,
    /// The page's text height: no image is drawn taller (also in a list
    /// or a quote, which may break across pages around it).
    pub max_height: f32,
}

thread_local! {
    /// While printing: the link targets of each text drawn, by its galley,
    /// so the page can make them clickable.
    static PRINT_LINKS: std::cell::RefCell<PrintLinks> =
        const { std::cell::RefCell::new(Vec::new()) };
    /// While printing: the galleys of code blocks (#702 review: marked
    /// where they are made, not guessed from their fonts).
    static PRINT_CODE: std::cell::RefCell<Vec<Arc<egui::Galley>>> =
        const { std::cell::RefCell::new(Vec::new()) };
    /// While printing: the vertical span of each row of the last table
    /// drawn, the header first, so pages break between rows (#532).
    static TABLE_ROWS: std::cell::RefCell<Vec<egui::Rangef>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

/// The link targets recorded while printing since the last call.
pub fn take_print_links() -> PrintLinks {
    PRINT_LINKS.with(|l| std::mem::take(&mut *l.borrow_mut()))
}

/// The rows of the last table drawn for paper, header first.
pub fn take_table_rows() -> Vec<egui::Rangef> {
    TABLE_ROWS.with(|r| std::mem::take(&mut *r.borrow_mut()))
}

/// The galleys of code blocks drawn for paper since the last call (their
/// wrapped lines hang, #670).
pub fn take_print_code() -> Vec<Arc<egui::Galley>> {
    PRINT_CODE.with(|c| std::mem::take(&mut *c.borrow_mut()))
}

fn record_links(galley: &Arc<egui::Galley>, links: Links) {
    if !links.is_empty() {
        PRINT_LINKS.with(|l| l.borrow_mut().push((galley.clone(), links)));
    }
}

/// What the user did in the preview this frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    LinkClicked(String),
    /// Allow images from this folder (for this session).
    AllowImages(std::path::PathBuf),
}

/// Byte ranges in a layout job's text that belong to a link target.
pub type Links = Vec<(Range<usize>, String)>;

/// The link targets of each text drawn for paper, by its galley.
pub type PrintLinks = Vec<(Arc<egui::Galley>, Links)>;

/// Time a frame with input may spend measuring blocks below the view, so
/// the scroll bar settles soon after opening without a long frame (#387).
const MEASURE_BUDGET: std::time::Duration = std::time::Duration::from_millis(3);

/// The same for a frame without input (#766), for about a 120 Hz refresh:
/// after a 2 MiB document opens, the measuring then takes a third of the
/// frames, each drawn and presented for nothing but the scroll bar, and
/// the window is idle sooner. Such a frame stops as soon as input waits
/// ([`INPUT_CHECK`]), so a key is not held up by it; where the system
/// cannot tell (Linux), frames keep to [`MEASURE_BUDGET`].
const IDLE_MEASURE_BUDGET: std::time::Duration = std::time::Duration::from_millis(8);

/// How often a frame measuring for [`IDLE_MEASURE_BUDGET`] looks whether
/// input waits (`text3_platform::input_since`, about 40 µs a look on
/// macOS): a key arriving meanwhile is held up by at most about this.
const INPUT_CHECK: std::time::Duration = std::time::Duration::from_micros(750);

/// Whether input has arrived since `since` (see
/// `text3_platform::input_since`); in tests, as [`tests::INPUT_AFTER_LOOKS`] says
/// when a test sets it.
fn input_waiting(since: std::time::Instant) -> Option<bool> {
    #[cfg(test)]
    if let Some(after) = tests::INPUT_AFTER_LOOKS.with(std::cell::Cell::get) {
        let looks = tests::LOOKS.with(|l| {
            l.set(l.get() + 1);
            l.get()
        });
        return Some(looks > after);
    }
    text3_platform::input_since(since)
}

/// Heights of a preview's top-level blocks as last laid out, so a frame
/// lays out only the blocks in view (#387): laying out every block took
/// 165 ms per frame at 2 MiB. Heights are kept by block content, so an
/// edit measures again only the blocks it changed; a new width, text size
/// or font measures them all again.
#[derive(Default)]
pub struct Layout {
    /// What heights depend on besides the block (see `layout_key`).
    key: u64,
    /// The blocks `hashes` and `known` describe (weak: an old parse is
    /// not kept alive by a pane that no longer shows it).
    blocks: std::sync::Weak<Vec<Block>>,
    /// Hashes of the blocks, and which show images (measured again when
    /// their folder is allowed) or have links (the nearest one above and
    /// below the view is drawn out of view, so Tab and Shift+Tab reach
    /// it).
    digest: Arc<Digest>,
    /// Height of a block by content hash, laid out at `key`.
    heights: HashMap<u64, f32>,
    /// Heights laid out at an earlier key: estimates until measured again.
    stale: HashMap<u64, f32>,
    /// Height of each block at `key`, once laid out.
    known: Vec<Option<f32>>,
    /// Blocks whose height is known but whose images are still loading.
    unsettled: Vec<usize>,
    /// Top of each block from the content's top, and the content's height
    /// last (from `known`, else an estimate).
    tops: Vec<f32>,
    /// `tops` needs recomputing.
    dirty: bool,
    /// `tops` is still the previous blocks' and valid but for this edit
    /// (old blocks replaced, new ones added): moved, not rebuilt (#812).
    splice: Option<(Range<usize>, usize)>,
    /// Height changes of measured blocks not yet applied to the tops
    /// after them: applied in one pass before `tops` is read (#812).
    pending: std::collections::BTreeMap<usize, f32>,
    /// Shifts applied to `tops` since it was built: float error grows
    /// with them, so it is built exactly again once measured.
    drift: u32,
    /// The gap between blocks `tops` was made with.
    stride: f32,
    /// Every block before this one has a known height.
    next: usize,
    /// The focused widget and the block holding it: drawn even out of
    /// view, so a focused link keeps focus while the preview scrolls.
    focus: Option<(egui::Id, usize)>,
    /// The scroll offset the next pass starts at.
    scroll_to: Option<f32>,
    /// By how much the view moves for the next pass, so it keeps showing
    /// what it showed while heights above it changed: the offset this
    /// pass was drawn at, the move, and the largest offset. Made a
    /// `scroll_to` once the pass ends (`scrolled`), keeping a wheel, key
    /// or scroll bar move of the same pass.
    move_by: Option<(f32, f32, f32)>,
    /// What `scroll_to` could not move by: the view moves by whole pixels
    /// (the scroll area draws its content on the pixel grid), so the rest
    /// of the move is drawn this much higher, and the text stays exactly
    /// where it was instead of wobbling by half a pixel.
    carry: f32,
    /// The block the next pass keeps in place (instead of the first in
    /// view): a link's, just scrolled to where it was drawn out of view.
    pin: Option<usize>,
    /// The view's height when it showed the end last frame, and the
    /// offset that pass was drawn at: a window made shorter (egui keeps
    /// the offset, so the view now ends above the content's end) still
    /// shows the end (#523). Dropped when the user moved the view in that
    /// pass (`scrolled`).
    end_height: Option<(f32, std::ops::RangeInclusive<f32>)>,
    /// The user scrolled up from the end, maybe by less than the point
    /// that counts as at the end: not re-pinned there until the view is
    /// at the end again (#910).
    left_end: bool,
    /// A link focused by Tab out of view, until it is scrolled into view
    /// at its exact place.
    reveal: Option<egui::Id>,
    /// The widget focused last frame, to tell when focus moved.
    last_focused: Option<egui::Id>,
    /// Where the last frame drew the preview.
    pub surface: Option<Surface>,
    /// The pointer's height in a zoom step (#1193), for the next pass.
    pub zoom_at: Option<f32>,
    /// Blocks laid out (drawn or measured) last frame.
    pub laid_out: usize,
    /// Plain text of the blocks, for the screen reader text of blocks out
    /// of view; made when accessibility is on (with the digest, else
    /// here).
    texts: Option<Arc<Spoken>>,
    /// Accessibility was on when the preview was last shown.
    speaks: bool,
    /// The frame (egui's count) and the time spent measuring in it: egui
    /// may run a frame's pass twice (a new model's first frame does), and
    /// the budget is per frame (#573).
    spent: (u64, std::time::Duration),
}

/// At most this many blocks, and this many bytes of text, are one screen
/// reader node out of view: a whole section of a long document as one
/// paragraph would be too coarse to move through (#443).
const RUN_BLOCKS: usize = 32;
const RUN_BYTES: usize = 4096;

/// The plain text of every top-level block for a screen reader, in one
/// string where a run of blocks is one slice (#443).
#[derive(Debug, Default)]
pub struct Spoken {
    /// The blocks' texts, those with text separated by a line break.
    text: String,
    /// Each block's heading level and its text's byte range in `text`
    /// (empty for a block without text).
    blocks: Vec<(Option<u8>, Range<usize>)>,
}

impl Spoken {
    fn new(blocks: &[Block]) -> Self {
        let mut s = Self::default();
        s.blocks.reserve_exact(blocks.len());
        for b in blocks {
            let (level, text) = block_text(b);
            if !text.is_empty() && !s.text.is_empty() {
                s.text.push('\n');
            }
            let start = s.text.len();
            s.text.push_str(&text);
            s.blocks.push((level, start..s.text.len()));
        }
        s
    }

    /// One screen reader node from block `i`, before `end` (and the last
    /// block): a heading alone, else the blocks up to the next heading,
    /// at most [`RUN_BLOCKS`] of them and [`RUN_BYTES`] of text unless one
    /// block is longer. Its blocks, heading level and text (empty when its
    /// blocks have none).
    fn run(&self, i: usize, end: usize) -> (Range<usize>, Option<u8>, &str) {
        let end = end.min(self.blocks.len());
        let (level, span) = &self.blocks[i];
        if level.is_some() {
            return (i..i + 1, *level, &self.text[span.clone()]);
        }
        // Where the text starts, once a block has some.
        let mut from = (!span.is_empty()).then_some(span.start);
        let mut to = span.end;
        let mut j = i + 1;
        while j < end && j - i < RUN_BLOCKS {
            let (level, span) = &self.blocks[j];
            if level.is_some() {
                break;
            }
            if !span.is_empty() {
                if from.is_some_and(|f| span.end - f > RUN_BYTES) {
                    break;
                }
                from.get_or_insert(span.start);
                to = span.end;
            }
            j += 1;
        }
        let text = from.map_or("", |f| &self.text[f..to]);
        (i..j, None, text)
    }
}

/// What the layout needs of each top-level block, made with the parse:
/// for large documents off the UI thread (#435), where it is most of what
/// a new model costs the layout.
#[derive(Debug, Default)]
pub struct Digest {
    /// Content hash of each block.
    hashes: Vec<u64>,
    /// The same hashes as a set.
    present: std::collections::HashSet<u64>,
    /// Blocks that show images.
    images: Vec<usize>,
    /// Blocks with links.
    links: Vec<usize>,
    /// The blocks' screen reader text, when asked for.
    spoken: Option<Arc<Spoken>>,
    /// The edit this digest was made from another by (#765).
    edit: Option<Edit>,
}

/// How a digest's blocks differ from those of the digest it was made
/// from: the layout that describes those keeps the heights of the blocks
/// around the edit as they are instead of looking each up (#765).
#[derive(Debug)]
struct Edit {
    base: std::sync::Weak<Digest>,
    /// The base's blocks that were replaced, and by how many.
    range: Range<usize>,
    added: usize,
}

impl Digest {
    /// The blocks' screen reader text came with the digest (tests).
    #[cfg(test)]
    pub fn spoken(&self) -> Option<&str> {
        self.spoken.as_deref().map(|s| s.text.as_str())
    }

    /// Whether `other` describes the same blocks (tests).
    #[cfg(test)]
    pub fn same_as(&self, other: &Digest) -> bool {
        self.hashes == other.hashes
            && self.present == other.present
            && self.images == other.images
            && self.links == other.links
            && self.spoken() == other.spoken()
    }
}

/// The [`Digest`] of `blocks`, with their screen reader text when
/// `spoken` (accessibility is on; it takes milliseconds at 1–2 MiB).
pub fn digest(blocks: &[Block], spoken: bool) -> Digest {
    let hashes: Vec<u64> = blocks.iter().map(block_hash).collect();
    Digest {
        spoken: spoken.then(|| Arc::new(Spoken::new(blocks))),
        present: hashes.iter().copied().collect(),
        hashes,
        edit: None,
        images: (0..blocks.len())
            .filter(|&i| shows_image(&blocks[i]))
            .collect(),
        links: (0..blocks.len())
            .filter(|&i| any_block(&blocks[i], &has_link))
            .collect(),
    }
}

/// The [`Digest`] of `blocks`, which are `splice` applied to the blocks
/// `old` describes: the blocks before and after the splice keep their
/// hashes, so only the spliced ones are hashed (#765).
pub fn digest_after(
    old: &Arc<Digest>,
    splice: &text3_markdown::Splice,
    blocks: &[Block],
    spoken: bool,
) -> Digest {
    let r = &splice.range;
    let added = r.start..r.start + splice.blocks.len();
    debug_assert_eq!(
        blocks.len(),
        old.hashes.len() - r.len() + splice.blocks.len()
    );
    let mut hashes = Vec::with_capacity(blocks.len());
    hashes.extend_from_slice(&old.hashes[..r.start]);
    hashes.extend(splice.blocks.iter().map(block_hash));
    hashes.extend_from_slice(&old.hashes[r.end..]);
    // The old indexes before and after the splice, those after moved.
    let respliced = |list: &[usize], has: &dyn Fn(&Block) -> bool| -> Vec<usize> {
        let (before, rest) = list.split_at(list.partition_point(|&i| i < r.start));
        let after = &rest[rest.partition_point(|&i| i < r.end)..];
        let mut out = before.to_vec();
        out.extend(added.clone().filter(|&i| has(&blocks[i])));
        out.extend(after.iter().map(|&i| i - r.end + added.end));
        out
    };
    Digest {
        spoken: spoken.then(|| Arc::new(Spoken::new(blocks))),
        present: hashes.iter().copied().collect(),
        hashes,
        images: respliced(&old.images, &shows_image),
        links: respliced(&old.links, &|b| any_block(b, &has_link)),
        edit: Some(Edit {
            base: Arc::downgrade(old),
            range: r.clone(),
            added: splice.blocks.len(),
        }),
    }
}

/// Whether `b` or a block in it is a paragraph of images.
fn shows_image(b: &Block) -> bool {
    any_block(
        b,
        &|b| matches!(&*b.kind, BlockKind::Paragraph(inl) if is_image_paragraph(inl)),
    )
}

/// The languages of the code blocks in `blocks` that get syntax colours,
/// each once, in the order they first appear.
pub fn code_langs(blocks: &[Block]) -> Vec<text3_language::Lang> {
    let langs = std::cell::RefCell::new(Vec::new());
    for b in blocks {
        any_block(b, &|b| {
            if let BlockKind::Code { lang, text } = &*b.kind
                && text.len() <= HIGHLIGHT_MAX
                && let Some(l) = text3_language::Lang::from_fence(lang)
                && !langs.borrow().contains(&l)
            {
                langs.borrow_mut().push(l);
            }
            false
        });
    }
    langs.into_inner()
}

impl Layout {
    /// Follow a new block list (with its digest) or a new `key`.
    /// Returns whether `key` changed.
    fn prepare(&mut self, blocks: &Arc<Vec<Block>>, digest: &Arc<Digest>, key: u64) -> bool {
        let changed = key != self.key;
        if changed {
            self.key = key;
            let old = std::mem::take(&mut self.heights);
            self.stale.extend(old);
            self.known.iter_mut().for_each(|h| *h = None);
            self.unsettled.clear();
            self.next = 0;
            self.dirty = true;
        }
        self.flush();
        if std::sync::Weak::ptr_eq(&self.blocks, &Arc::downgrade(blocks)) {
            return changed;
        }
        debug_assert_eq!(digest.hashes.len(), blocks.len());
        // Made by an edit from the blocks described: those around the
        // edit keep their heights (#765).
        // `tops` follows the edit when nothing else changed since it was made.
        let keep_tops = !changed
            && !self.dirty
            && self.splice.is_none()
            && self.unsettled.is_empty()
            && self.tops.len() == self.digest.hashes.len() + 1;
        let edit = digest.edit.as_ref().filter(|e| {
            std::ptr::eq(e.base.as_ptr(), Arc::as_ptr(&self.digest))
                && self.known.len() == self.digest.hashes.len()
        });
        let present = &digest.present;
        if let Some(e) = edit {
            // Unsettled heights are measured again, as they would be
            // looked up: only settled ones are kept by hash.
            for &u in &self.unsettled {
                self.known[u] = None;
                // Measured again, even above the edit.
                self.next = self.next.min(u);
            }
            let heights = &self.heights;
            let added = e.range.start..e.range.start + e.added;
            self.known.splice(
                e.range.clone(),
                added.map(|i| heights.get(&digest.hashes[i]).copied()),
            );
            self.next = self.next.min(e.range.start);
            if keep_tops {
                self.splice = Some((e.range.clone(), e.added));
            }
            // The heights of blocks the edits replaced, now and then.
            if self.heights.len() > 2 * blocks.len() + 1024 {
                self.heights.retain(|h, _| present.contains(h));
                self.stale.retain(|h, _| present.contains(h));
            }
        } else {
            self.heights.retain(|h, _| present.contains(h));
            self.stale.retain(|h, _| present.contains(h));
            self.known = digest
                .hashes
                .iter()
                .map(|h| self.heights.get(h).copied())
                .collect();
            self.next = 0;
        }
        self.digest = digest.clone();
        self.unsettled.clear();
        self.texts = digest.spoken.clone();
        self.focus = None;
        self.blocks = Arc::downgrade(blocks);
        if self.splice.is_none() {
            self.dirty = true;
        }
        changed
    }

    /// Record block `i`'s laid-out height.
    fn record(&mut self, i: usize, h: f32, settled: bool) {
        if self.known[i].is_none_or(|k| (k - h).abs() > 0.01) {
            self.known[i] = Some(h);
            self.moved(i, h);
        }
        if settled {
            self.heights.insert(self.digest.hashes[i], h);
            self.unsettled.retain(|&u| u != i);
        } else if !self.unsettled.contains(&i) {
            self.unsettled.push(i);
        }
    }

    /// Block `i` is `h` high now: the tops after it move by the change
    /// (or are made again when they are not current).
    fn moved(&mut self, i: usize, h: f32) {
        if self.dirty || self.splice.is_some() || self.tops.len() != self.known.len() + 1 {
            self.dirty = true;
            self.pending.clear();
            return;
        }
        // Earlier pending changes move both of the block's tops alike,
        // its own is not applied yet.
        let was = self.tops[i + 1] - self.tops[i] - self.stride
            + self.pending.get(&i).copied().unwrap_or(0.0);
        let by = h - was;
        if by != 0.0 {
            *self.pending.entry(i).or_insert(0.0) += by;
        }
    }

    /// Apply the pending height changes to `tops`: one pass however many.
    fn flush(&mut self) {
        if self.pending.is_empty() {
            return;
        }
        let pending = std::mem::take(&mut self.pending);
        if self.dirty || self.tops.len() != self.known.len() + 1 {
            return;
        }
        // Between two changed blocks the tops move by the sum so far: a
        // plain add over each stretch.
        let at: Vec<(usize, f32)> = pending.into_iter().collect();
        let mut sum = 0.0;
        for (n, &(k, d)) in at.iter().enumerate() {
            sum += d;
            let end = at.get(n + 1).map_or(self.tops.len(), |&(next, _)| next + 1);
            for t in &mut self.tops[k + 1..end] {
                *t += sum;
            }
        }
        self.drift += 1;
    }

    /// The known height of block `i`, also from an equal block's.
    fn known(&mut self, i: usize) -> Option<f32> {
        if self.known[i].is_none()
            && let Some(&h) = self.heights.get(&self.digest.hashes[i])
        {
            self.known[i] = Some(h);
            self.moved(i, h);
        }
        self.known[i]
    }

    /// Measure the blocks with images again (their folder was allowed),
    /// keeping their height as the estimate until then.
    pub fn forget_images(&mut self) {
        for &i in &self.digest.images {
            if let Some(h) = self.known[i].take() {
                self.stale.insert(self.digest.hashes[i], h);
            }
            self.heights.remove(&self.digest.hashes[i]);
            self.next = self.next.min(i);
            self.dirty = true;
        }
    }

    /// Block `i`'s height, measuring it out of sight if it is not known.
    fn ensure(&mut self, ui: &mut egui::Ui, blocks: &[Block], st: &Style<'_>, i: usize) -> f32 {
        if let Some(h) = self.known(i) {
            return h;
        }
        let (h, settled) = measure(ui, i, &blocks[i], st);
        self.laid_out += 1;
        self.record(i, h, settled);
        h
    }

    /// The scroll offset the preview's next pass starts at, if it moved.
    pub fn take_scroll(&mut self) -> Option<f32> {
        if let Some((drawn, by, max)) = self.move_by.take() {
            return Some((drawn + by).min(max).max(0.0));
        }
        self.scroll_to.take()
    }

    /// The scroll offset a pass of the preview ended at: when the user
    /// moved the view in it, the next pass starts from there. Never past
    /// the end: egui would spring back from there over seconds.
    pub fn scrolled(&mut self, offset: f32) {
        // Scrolled away from the end in the pass that showed it (egui
        // may have clamped the offset it was drawn at, which is no move;
        // more than its rounding of the offset is one).
        if let Some((_, drawn)) = &self.end_height {
            let up = offset < drawn.start() - 0.1;
            if up || offset > drawn.end() + 0.5 {
                self.left_end |= up;
                self.end_height = None;
            }
        }
        if let Some((drawn, by, max)) = self.move_by.take() {
            let moved = (offset - drawn.clamp(0.0, max.max(0.0))).abs() > 0.1;
            let from = if moved { offset } else { drawn };
            self.scroll_to = Some((from + by).min(max).max(0.0));
        }
    }

    /// Accessibility was on when the preview was last shown: the blocks'
    /// screen reader text is wanted with the next parse.
    pub fn speaks(&self) -> bool {
        self.speaks
    }

    /// The blocks' screen reader text, if made (tests).
    #[cfg(test)]
    pub fn spoken(&self) -> Option<&str> {
        self.texts.as_deref().map(|s| s.text.as_str())
    }

    /// The time spent measuring in the last frame, and that frame (tests).
    #[cfg(test)]
    pub fn spent(&self) -> (u64, std::time::Duration) {
        self.spent
    }

    /// Every block has been measured (tests).
    #[cfg(test)]
    pub fn measured(&self) -> bool {
        self.next == self.known.len()
    }

    /// Block `i`'s height as last laid out (tests).
    #[cfg(test)]
    pub fn height(&self, i: usize) -> Option<f32> {
        self.known.get(i).copied().flatten()
    }

    fn retop(&mut self, blocks: &[Block], size: f32, stride: f32) {
        self.stride = stride;
        self.flush();
        if let Some((r, added)) = self.splice.take()
            && !self.dirty
            && self.tops.len() + added == blocks.len() + 1 + r.len()
        {
            self.retop_splice(blocks, size, stride, r, added);
            // Heights found now move the tops after them.
            self.settle(blocks.len());
            self.flush();
            return;
        }
        self.splice = None;
        self.settle(blocks.len());
        // Many shifts since `tops` was made exactly: make it again, once
        // everything is measured (not each frame of typing).
        if self.next == blocks.len() && self.drift > 1000 {
            self.dirty = true;
        }
        if !self.dirty && self.tops.len() == blocks.len() + 1 {
            self.flush();
            return;
        }
        self.pending.clear();
        self.drift = 0;
        self.tops.clear();
        let mut y = 0.0;
        for i in 0..blocks.len() {
            self.tops.push(y);
            y += self.estimate(blocks, i, size) + stride;
        }
        self.tops.push(y);
        self.dirty = false;
    }

    /// Step `next` over the blocks with known heights.
    fn settle(&mut self, n: usize) {
        while self.next < n && self.known(self.next).is_some() {
            self.next += 1;
        }
        if self.next == n {
            self.stale.clear();
        }
    }

    /// Block `i`'s height: known, an earlier one, or from its source lines.
    fn estimate(&self, blocks: &[Block], i: usize, size: f32) -> f32 {
        self.known[i]
            .or_else(|| self.stale.get(&self.digest.hashes[i]).copied())
            .unwrap_or_else(|| {
                // Source lines up to the next block, blank ones too.
                let lines = blocks
                    .get(i + 1)
                    .map_or(1, |n| n.line.saturating_sub(blocks[i].line));
                lines.max(1) as f32 * size * 1.3
            })
    }

    /// `tops` after replacing blocks `r` by `added` new ones: the tops
    /// around the edit are made again, those after it moved (#812).
    fn retop_splice(
        &mut self,
        blocks: &[Block],
        size: f32,
        stride: f32,
        r: Range<usize>,
        added: usize,
    ) {
        // The block before the edit may be an estimate from the next's line.
        let from = r.start.saturating_sub(1);
        let end = r.start + added;
        let old_end = self.tops[r.end];
        let mut y = self.tops[from];
        let mut mid = Vec::with_capacity(end - from + 1);
        for i in from..end {
            mid.push(y);
            y += self.estimate(blocks, i, size) + stride;
        }
        mid.push(y);
        let delta = y - old_end;
        self.tops.splice(from..=r.end, mid);
        if delta != 0.0 {
            for t in &mut self.tops[end + 1..] {
                *t += delta;
            }
        }
    }
}

/// Block `a` of `old`, inside the range an edit replaced, in `new`: an
/// equal block among those the edit added, if any.
fn kept_in_edit(old: &[u64], new: &[u64], e: &Edit, a: usize) -> Option<usize> {
    let added = e.range.start..e.range.start + e.added;
    new.get(added.clone())?
        .iter()
        .position(|h| Some(h) == old.get(a))
        .map(|p| added.start + p)
}

/// Block `a` of `old` in `new` (both lists of block hashes), when the edit
/// between them left it alone: before the first block that differs, or
/// after the last one (shifted by the number of blocks added or removed).
fn same_block(old: &[u64], new: &[u64], a: usize) -> Option<usize> {
    let before = old.iter().zip(new).take_while(|(o, n)| o == n).count();
    if a < before {
        return Some(a);
    }
    // (The suffix may overlap the prefix where equal blocks repeat: block
    // `a` is then equal to the one it maps to all the same.)
    let after = old
        .iter()
        .rev()
        .zip(new.iter().rev())
        .take_while(|(o, n)| o == n)
        .count();
    (a < old.len() && a >= old.len() - after).then(|| a + new.len() - old.len())
}

fn block_hash(b: &Block) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::hash::DefaultHasher::new();
    b.kind.hash(&mut h);
    h.finish()
}

/// What block heights depend on besides the block: the width, text size,
/// pixel density, spacing, text styles, interface language and fonts
/// (`Style::generation`). Colours do not change heights.
fn layout_key(ui: &egui::Ui, st: &Style<'_>, width: f32) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::hash::DefaultHasher::new();
    width.to_bits().hash(&mut h);
    st.size.to_bits().hash(&mut h);
    ui.ctx().pixels_per_point().to_bits().hash(&mut h);
    let style = ui.style();
    for v in [
        style.spacing.item_spacing,
        style.spacing.interact_size,
        style.spacing.button_padding,
    ] {
        (v.x.to_bits(), v.y.to_bits()).hash(&mut h);
    }
    style.text_styles.hash(&mut h);
    st.generation.hash(&mut h);
    h.finish()
}

/// Lay out block `i` out of sight and return its height and whether its
/// images are all loaded.
fn measure(ui: &mut egui::Ui, i: usize, b: &Block, st: &Style<'_>) -> (f32, bool) {
    watching_images(st, |st| measure_with(ui, i, b, st))
}

/// Run `f` with `st`, and say whether every image it asked for was in.
fn watching_images<R>(st: &Style<'_>, f: impl FnOnce(&Style<'_>) -> R) -> (R, bool) {
    let loading = std::cell::Cell::new(false);
    let image = |url: &str| {
        let v = (st.image)(url);
        if matches!(v, crate::imagecache::ImageView::Loading) {
            loading.set(true);
        }
        v
    };
    let r = f(&Style {
        image: &image,
        ..*st
    });
    (r, !loading.get())
}

fn measure_with(ui: &mut egui::Ui, i: usize, b: &Block, st: &Style<'_>) -> f32 {
    let x = ui.available_rect_before_wrap().x_range();
    let top = ui.max_rect().top();
    let rect = egui::Rect::from_x_y_ranges(x, top..=f32::INFINITY);
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .scope_id(ui.scope_id().with(("md-measure", i)))
            .max_rect(rect)
            .layout(*ui.layout())
            .invisible(),
    );
    block(&mut child, b, st, 0, &mut None);
    if any_block(b, &|b| matches!(*b.kind, BlockKind::Table { .. })) {
        // A grid seen for the first time lays out a narrower sizing pass;
        // the second layout uses the column widths it stored.
        child = ui.new_child(
            egui::UiBuilder::new()
                .scope_id(ui.scope_id().with(("md-measure", i)))
                .max_rect(rect)
                .layout(*ui.layout())
                .invisible(),
        );
        block(&mut child, b, st, 0, &mut None);
    }
    child.min_rect().height()
}

/// Whether a block's own text has a link (nested blocks are `any_block`'s).
fn has_link(b: &Block) -> bool {
    fn inl(v: &[Inline]) -> bool {
        v.iter().any(|i| match i {
            Inline::Link { .. } => true,
            Inline::Strong(c) | Inline::Emph(c) | Inline::Strike(c) => inl(c),
            _ => false,
        })
    }
    match &*b.kind {
        BlockKind::Heading { inlines, .. } | BlockKind::Paragraph(inlines) => inl(inlines),
        BlockKind::Table { header, rows, .. } => {
            header.iter().any(|c| inl(c)) || rows.iter().flatten().any(|c| inl(c))
        }
        _ => false,
    }
}

/// Whether `b` or a block nested in it matches `f`.
fn any_block(b: &Block, f: &dyn Fn(&Block) -> bool) -> bool {
    f(b) || match &*b.kind {
        BlockKind::Quote(children) => children.iter().any(|c| any_block(c, f)),
        BlockKind::List { items, .. } => items
            .iter()
            .any(|item| item.blocks.iter().any(|c| any_block(c, f))),
        _ => false,
    }
}

/// A block's heading level and plain text, for a screen reader.
fn block_text(b: &Block) -> (Option<u8>, String) {
    fn push(out: &mut String, s: &str) {
        let s = s.trim();
        if !s.is_empty() {
            if !out.is_empty() {
                out.push(' ');
            }
            out.push_str(s);
        }
    }
    fn walk(b: &Block, out: &mut String, depth: usize) {
        if depth > MAX_DEPTH {
            return;
        }
        match &*b.kind {
            BlockKind::Heading { inlines, .. } | BlockKind::Paragraph(inlines) => {
                push(out, &text3_markdown::inline_text(inlines));
            }
            BlockKind::Code { text, .. } | BlockKind::Html(text) | BlockKind::FrontMatter(text) => {
                push(out, text);
            }
            BlockKind::Quote(children) => children.iter().for_each(|c| walk(c, out, depth + 1)),
            BlockKind::List { items, .. } => items
                .iter()
                .flat_map(|item| &item.blocks)
                .for_each(|c| walk(c, out, depth + 1)),
            BlockKind::Table { header, rows, .. } => std::iter::once(header)
                .chain(rows)
                .flatten()
                .for_each(|cell| push(out, &text3_markdown::inline_text(cell))),
            BlockKind::Rule => {}
        }
    }
    let level = match &*b.kind {
        BlockKind::Heading { level, .. } => Some(*level),
        _ => None,
    };
    let mut text = String::new();
    walk(b, &mut text, 0);
    (level, text)
}

/// Screen reader nodes (plain text, no layout) for `range`, blocks that
/// are not drawn, so the whole preview stays readable although only the
/// blocks in view are laid out (#387). A heading is a node of its own, so
/// a screen reader still moves by heading; the blocks between two
/// headings are one paragraph node (up to [`RUN_BLOCKS`] blocks and
/// [`RUN_BYTES`] of text), which keeps the tree small (#443: a node per
/// block was 55,000 nodes and over 11 ms a frame at 2 MiB). Does nothing
/// when accessibility is off.
///
/// The nodes are not egui widgets (#474): a widget each (its rect, hit
/// test and response) was over half the cost of a frame at 2 MiB, and
/// more on typing frames, when the background threads woken by the edit
/// run alongside. They go in one container node, which screen readers
/// do not show, in the place of the range; a screen reader moving to one
/// still scrolls the preview to it.
fn text_nodes(
    ui: &mut egui::Ui,
    layout: &mut Layout,
    blocks: &[Block],
    range: Range<usize>,
    (origin, width, stride): (egui::Pos2, f32, f32),
) {
    use egui::accesskit::{Action, NodeId, Rect as AkRect, Role};
    let rect_of = |layout: &Layout, run: &Range<usize>| {
        let top = layout.tops[run.start];
        let h = (layout.tops[run.end] - top - stride).max(0.0);
        egui::Rect::from_min_size(origin + egui::vec2(0.0, top), egui::vec2(width, h))
    };
    if range.is_empty() {
        return;
    }
    // The container, a widget in the range's place in the tree; it also
    // tells whether accessibility is on (the texts are made only then).
    let ctx = ui.ctx().clone();
    let group = block_id(ui, range.start).with("texts");
    ui.interact(rect_of(layout, &range), group, Sense::hover());
    layout.speaks = ctx
        .accesskit_node_builder(group, |n| n.set_role(Role::GenericContainer))
        .is_some();
    if !layout.speaks {
        return;
    }
    let spoken = layout
        .texts
        .get_or_insert_with(|| Arc::new(Spoken::new(blocks)))
        .clone();
    // Nodes a screen reader asked to see (it moved to them).
    let wanted: Vec<NodeId> = ui.input(|i| {
        i.events
            .iter()
            .filter_map(|e| match e {
                egui::Event::AccessKitActionRequest(r) if r.action == Action::ScrollIntoView => {
                    Some(r.target_node)
                }
                _ => None,
            })
            .collect()
    });
    // A node that is not a widget has no parent in egui: it is made a
    // child of the root, from where it moves into the container.
    let root = egui::accesskit_root_id();
    let Some(before) = ctx.accesskit_node_builder(root, |n| n.children().len()) else {
        return;
    };
    let mut made = Vec::new();
    let mut i = range.start;
    while i < range.end {
        let (run, level, text) = spoken.run(i, range.end);
        i = run.end;
        if text.is_empty() {
            continue;
        }
        let id = block_id(ui, run.start).with("text");
        let rect = rect_of(layout, &run);
        ctx.accesskit_node_builder(id, |n| {
            match level {
                Some(l) => {
                    n.set_role(Role::Heading);
                    n.set_level(usize::from(l));
                }
                None => n.set_role(Role::Paragraph),
            }
            n.set_label(text);
            // Screen readers can ask to see it (handled below).
            n.add_action(Action::ScrollIntoView);
            n.set_bounds(AkRect {
                x0: rect.min.x.into(),
                y0: rect.min.y.into(),
                x1: rect.max.x.into(),
                y1: rect.max.y.into(),
            });
        });
        made.push(id.accesskit_id());
        if wanted.contains(&id.accesskit_id()) {
            // As egui scrolls to a widget a screen reader moved to.
            let now = egui::style::ScrollAnimation::none();
            ui.scroll_to_rect_animation(rect, Some(egui::Align::Center), now);
        }
    }
    if made.is_empty() {
        return;
    }
    let moved = ctx.accesskit_node_builder(root, |n| {
        let children = n.children();
        // Only what was added here, which should be the nodes made.
        let added = children.get(before..).unwrap_or_default();
        debug_assert_eq!(added, made.as_slice(), "egui placed the nodes elsewhere");
        let moved = added == made.as_slice();
        if moved {
            let kept = children[..before].to_vec();
            n.set_children(kept);
        }
        moved
    });
    if moved == Some(true) {
        ctx.accesskit_node_builder(group, |n| n.set_children(made));
    } else {
        // The nodes stay where egui put them (an egui change, #474).
        static WARNED: std::sync::Once = std::sync::Once::new();
        WARNED.call_once(|| {
            eprintln!("text3: preview screen reader text not placed in its container");
        });
    }
}

fn block_id(ui: &egui::Ui, i: usize) -> egui::Id {
    ui.scope_id().with(("md-block", i))
}

/// Render `blocks` in a scroll area's `viewport` (`ScrollArea::
/// show_viewport`), laying out only the blocks in view. `sync_line`
/// (1-based source line) scrolls the block at or before that line to the
/// top when `scroll` is true. `anchor` scrolls to the heading with that
/// slug.
///
/// No frame measures more than the view and [`MEASURE_BUDGET`] (#387), or
/// [`IDLE_MEASURE_BUDGET`] in a frame without input that draws the same
/// model as the frame before (#766): a
/// scroll target, a link reached by Tab and the end are placed by the
/// heights known so far (estimates for blocks not measured yet), and what
/// the view shows then stays in place on screen while the blocks above it
/// are measured.
#[allow(clippy::too_many_arguments)]
pub fn show(
    ui: &mut egui::Ui,
    blocks: &Arc<Vec<Block>>,
    digest: &Arc<Digest>,
    layout: &mut Layout,
    viewport: egui::Rect,
    st: &Style<'_>,
    sync_line: usize,
    scroll: bool,
    anchor: Option<&str>,
) -> Option<Event> {
    use egui::emath::GuiRounding as _;
    let n = blocks.len();
    let width = ui.available_width();
    let gap = (st.size * 0.6).round_ui();
    let stride = ui.spacing().item_spacing.y + gap;
    let origin = ui.cursor().min;

    // What was drawn last frame: the content's height, and the first
    // block in view with its top, which stays where it is on screen while
    // heights above it change (a new width, measuring in the background).
    let same = std::sync::Weak::ptr_eq(&layout.blocks, &Arc::downgrade(blocks))
        && layout.tops.len() == n + 1;
    // The blocks last drawn, if they were laid out (a new model's are not
    // the same blocks, but most of them are equal).
    let drawn_n = layout.tops.len().saturating_sub(1);
    // `tops` is only ever made for the digest's blocks.
    debug_assert!(drawn_n == 0 || layout.digest.hashes.len() == drawn_n);
    let had = drawn_n > 0 && layout.digest.hashes.len() == drawn_n;
    let carry = if same || had { layout.carry } else { 0.0 };
    // The content's height egui was given last frame: its scroll offsets
    // (a wheel's, the largest one) are measured against it.
    let total_before = layout.tops.last().copied().unwrap_or(0.0);
    // The kept block is the first that starts in view (else the last one
    // starting above it), so the block above it may grow upwards; with
    // where it was drawn. After an edit, the same block of the new model
    // (an edit above the view changes heights there, not what the view
    // shows), unless the edit changed that block.
    let pin = layout.pin.take().filter(|&e| e < n);
    let kept = if same && n > 0 {
        let a = pin.unwrap_or_else(|| {
            layout.tops[..n]
                .partition_point(|&top| top - carry < viewport.min.y)
                .min(n - 1)
        });
        Some((a, layout.tops[a] - carry))
    } else if had && n > 0 {
        let a = layout.tops[..drawn_n]
            .partition_point(|&top| top - carry < viewport.min.y)
            .min(drawn_n - 1);
        let b = match digest.edit.as_ref().filter(|e| {
            std::ptr::eq(e.base.as_ptr(), Arc::as_ptr(&layout.digest))
                && layout.digest.hashes.len() == drawn_n
        }) {
            // Made by an edit from these blocks: the ones around it moved.
            Some(e) if a < e.range.start => Some(a),
            Some(e) if a >= e.range.end => Some(a - e.range.end + e.range.start + e.added),
            Some(e) => kept_in_edit(&layout.digest.hashes, &digest.hashes, e, a),
            None => same_block(&layout.digest.hashes, &digest.hashes, a),
        };
        b.map(|b| (b, layout.tops[a] - carry))
    } else {
        None
    };
    layout.carry = carry;
    // A zoom at the pointer (#1193): the block there and how far down
    // it, as last drawn.
    let zoom = layout.zoom_at.take().filter(|_| same && n > 0).map(|y| {
        let y = y - origin.y;
        let a = layout.tops[..n]
            .partition_point(|&top| top - carry <= y)
            .saturating_sub(1);
        let height = (layout.tops[a + 1] - layout.tops[a]).max(1.0);
        (a, (y - layout.tops[a] + carry) / height, y)
    });
    // While the width keeps changing (a window or divider drag), blocks
    // are measured once it stops, not again each frame.
    let resizing = layout.prepare(blocks, digest, layout_key(ui, st, width)) && same;
    layout.laid_out = 0;
    layout.move_by = None;
    layout.retop(blocks, st.size, stride);
    let target = match anchor {
        Some(a) => blocks.iter().rposition(|b| match &*b.kind {
            BlockKind::Heading { inlines, .. } => slug(&text3_markdown::inline_text(inlines)) == a,
            _ => false,
        }),
        None if scroll => blocks.iter().rposition(|b| b.line <= sync_line),
        None => None,
    };
    // The view shows the end of what was drawn last frame (not on the
    // first frame, when nothing was); also when the text changed, so the
    // end stays in view while typing there. A view at the end whose
    // height changed stays there (below).
    let resized = layout
        .end_height
        .take()
        .is_some_and(|(h, _)| h != viewport.height());
    // Until back at the very end.
    let below = total_before - viewport.max.y;
    layout.left_end &= below > 0.1;
    let at_end = total_before > 0.0
        && !layout.left_end
        && viewport.min.y > 0.0
        && (resized || viewport.max.y >= total_before - 1.0);

    // A link reached by Tab out of view is scrolled to where it is drawn
    // out of view (below).
    let focused = ui.ctx().memory(|m| m.focused());
    layout.focus = layout.focus.filter(|(id, _)| Some(*id) == focused);
    layout.reveal = layout.reveal.filter(|id| Some(*id) == focused);
    let revealing = layout
        .reveal
        .and_then(|r| layout.focus.filter(|(id, _)| *id == r))
        .map(|(_, e)| e);
    // A link being scrolled to is first drawn where the heights known so
    // far put it, the view moved there, and then kept in place (`pin`).
    let placing = revealing.is_some() && pin.is_none();
    // A zoom keeps the pointer's place, also at the end.
    let at_end = at_end && zoom.is_none();
    let kept = match zoom {
        Some((a, down, y)) => {
            layout.ensure(ui, blocks, st, a);
            layout.retop(blocks, st.size, stride);
            Some((a, y - down * (layout.tops[a + 1] - layout.tops[a])))
        }
        None => kept,
    };
    let free = target.is_none() && !placing && !at_end;
    // At the end, it stays the end: the blocks that fill the view from
    // the end up are measured, and drawn so the end is where it was.
    let end = target.is_none() && !placing && at_end;
    if end {
        let mut room = viewport.height();
        let mut i = n;
        while room > 0.0 && i > 0 {
            i -= 1;
            room -= layout.ensure(ui, blocks, st, i) + stride;
        }
        layout.retop(blocks, st.size, stride);
    }
    // Where the end is drawn: at the bottom of the view as it is on
    // screen (at the top's distance when it all fits), whatever the
    // offset and the heights measured so far (#819). The scroll area
    // draws its content from a whole pixel (`origin`), so the offset's
    // fraction would otherwise move the end by a pixel now and then;
    // the view's top on screen does not move. A wheel's bounce past the
    // end (egui's rubber band) still shows.
    let view_top = {
        let top = ui.clip_rect().min.y - origin.y;
        // (Unless something clips the view's top: then by the offset.)
        if (top - viewport.min.y).abs() <= 1.0 {
            top
        } else {
            viewport.min.y
        }
    };
    let past = viewport.min.y - (total_before - viewport.height()).max(0.0);
    // (Not a taller view: that shows the end at its bottom.)
    let past = if past > 1.0 && !resized { past } else { 0.0 };
    // On the pixel grid, as the scroll area draws its content.
    let ppp = ui.ctx().pixels_per_point();
    let pixels = |y: f32| (y * ppp).round() / ppp;
    let end_at = pixels(view_top + viewport.height().min(layout.tops[n]) - past);
    // The blocks between the top of the view and the kept block are
    // measured, so they are drawn upwards from it exactly.
    if free && let Some((a, top)) = kept {
        let mut room = top - viewport.min.y;
        let mut i = a;
        while room > 0.0 && i > 0 {
            i -= 1;
            room -= layout.ensure(ui, blocks, st, i) + stride;
        }
        layout.retop(blocks, st.size, stride);
    }
    // Drawn this frame at `tops - shift`: the kept block, or the end,
    // where it was.
    let mut shift = match kept {
        Some((a, top)) if free => layout.tops[a] - top,
        _ if end => layout.tops[n] - end_at,
        _ => 0.0,
    };

    let mut first = layout.tops[1..].partition_point(|&end| end <= viewport.min.y + shift);
    if layout.tops[first.min(n)] < shift {
        // Near the top the kept block cannot stay put: no shift this time.
        shift = 0.0;
        first = layout.tops[1..].partition_point(|&end| end <= viewport.min.y);
    }
    let mut event = None;
    // Blocks drawn out of view, in document order: the focused link's
    // (so it keeps focus) and the nearest blocks with links above and
    // below the view (so Tab and Shift+Tab reach them).
    let before = layout.digest.links.partition_point(|&l| l < first);
    let mut above: Vec<usize> = before
        .checked_sub(1)
        .map(|p| layout.digest.links[p])
        .into_iter()
        .collect();
    above.extend(layout.focus.map(|(_, f)| f).filter(|&f| f < first));
    above.sort_unstable();
    above.dedup();
    let mut extra = Vec::new();
    let mut cur = 0;
    for &e in &above {
        text_nodes(ui, layout, blocks, cur..e, (origin, width, stride));
        extra.push((
            e,
            out_of_view(
                ui,
                blocks,
                st,
                e,
                origin,
                layout.tops[e] - shift,
                width,
                &mut event,
            ),
        ));
        cur = e + 1;
    }
    text_nodes(
        ui,
        layout,
        blocks,
        cur..first.min(n),
        (origin, width, stride),
    );

    // The blocks in view, one after another as before.
    let drawn_top = (layout.tops[first.min(n)] - shift).max(0.0);
    ui.add_space(drawn_top);
    // Where the kept block is drawn, to keep it there next frame.
    let still = kept.map_or(first, |(a, _)| a).min(n);
    let still_top = layout.tops[still] - shift;
    let mut drawn = first..first;
    let mut rects = Vec::new();
    for (i, b) in blocks.iter().enumerate().skip(first) {
        if ui.cursor().min.y - origin.y >= viewport.max.y {
            break;
        }
        let (r, settled) = watching_images(st, |shown| {
            ui.scope_builder(egui::UiBuilder::new().scope_id(block_id(ui, i)), |ui| {
                block(ui, b, shown, 0, &mut event)
            })
            .response
        });
        layout.laid_out += 1;
        layout.record(i, r.rect.height(), settled);
        rects.push((i, r.rect));
        ui.add_space(gap);
        drawn.end = i + 1;
    }

    // Images that were loading when their block was measured out of view.
    let pending: Vec<usize> = layout.unsettled.clone();
    for i in pending.into_iter().filter(|i| !drawn.contains(i)) {
        let (h, settled) = measure(ui, i, &blocks[i], st);
        layout.laid_out += 1;
        layout.record(i, h, settled);
    }
    // Then the other blocks, for the scroll bar, a few at a time: within
    // what is left of this frame's budget.
    let frame = ui.ctx().cumulative_frame_nr();
    if layout.spent.0 != frame {
        layout.spent = (frame, std::time::Duration::ZERO);
    }
    // Not the frame that first draws a model: it lays out the view too.
    // Input that came just before this frame (not in it, as it has none)
    // counts as waiting.
    let start = std::time::Instant::now();
    let since = start
        .checked_sub(std::time::Duration::from_millis(2))
        .unwrap_or(start);
    // (A test can fix the blocks a frame measures instead, so a slow or
    // busy machine does not change the frames it takes: #816.)
    #[cfg(test)]
    let per_frame = tests::MEASURE_PER_FRAME.with(std::cell::Cell::get);
    #[cfg(not(test))]
    let per_frame: Option<usize> = None;
    let quiet = same
        && per_frame.is_none()
        && ui
            .ctx()
            .input(|i| i.events.is_empty() && !i.pointer.any_down())
        && input_waiting(since) == Some(false);
    let budget = if quiet {
        IDLE_MEASURE_BUDGET
    } else {
        MEASURE_BUDGET
    }
    .saturating_sub(layout.spent.1);
    let mut checked = start;
    let mut measured = 0;
    let mut i = layout.next;
    while !resizing
        && !placing
        && i < n
        && per_frame.map_or_else(|| start.elapsed() < budget, |k| measured < k)
    {
        // A long measuring frame gives way to input at once (#766).
        if quiet && checked.elapsed() >= INPUT_CHECK {
            if input_waiting(since) != Some(false) {
                break;
            }
            checked = std::time::Instant::now();
        }
        if drawn.contains(&i) {
            i = drawn.end;
            continue;
        }
        // Known heights are passed without looking at the clock: after
        // an edit near the top nearly every block below is known (#765).
        if layout.known(i).is_some() {
            i += 1;
            while i < n && !drawn.contains(&i) && layout.known(i).is_some() {
                i += 1;
            }
            continue;
        }
        layout.ensure(ui, blocks, st, i);
        measured += 1;
        i += 1;
    }
    layout.spent.1 += start.elapsed();
    layout.retop(blocks, st.size, stride);
    if layout.next < n {
        ui.ctx().request_repaint();
    }

    let below_from = drawn.end.max(first.min(n));
    let after = layout.digest.links.partition_point(|&l| l < below_from);
    let mut below: Vec<usize> = layout
        .digest
        .links
        .get(after)
        .copied()
        .into_iter()
        .collect();
    below.extend(
        layout
            .focus
            .map(|(_, f)| f)
            .filter(|&f| f >= below_from && f < n),
    );
    below.sort_unstable();
    below.dedup();
    let mut cur = below_from;
    for &e in &below {
        text_nodes(ui, layout, blocks, cur..e, (origin, width, stride));
        extra.push((
            e,
            out_of_view(
                ui,
                blocks,
                st,
                e,
                origin,
                layout.tops[e] - shift,
                width,
                &mut event,
            ),
        ));
        cur = e + 1;
    }
    text_nodes(ui, layout, blocks, cur..n, (origin, width, stride));

    // The largest offset with the content's height as drawn this frame
    // (an offset past it would make egui spring back for seconds).
    let max = (layout.tops[n] - viewport.height()).max(0.0);
    // Which block holds the focused widget, for the next frame. A link
    // reached by Tab out of view is scrolled into view.
    let mut revealed = false;
    let shown = |r: egui::Rect| {
        let clip = ui.clip_rect();
        clip.y_range().contains(r.top()) || (r.top() <= clip.top() && r.bottom() >= clip.top())
    };
    if let Some(f) = focused
        && layout.focus.is_none()
        && let Some(r) = ui.ctx().read_response(f)
        && r.layer_id == ui.layer_id()
    {
        let gained = layout.last_focused != Some(f);
        if let Some(&(i, _)) = rects
            .iter()
            .find(|(_, b)| shown(r.rect) && b.contains_rect(r.rect))
        {
            layout.focus = Some((f, i));
        } else if let Some(&(i, _)) = extra
            .iter()
            .find(|(_, b)| gained && b.contains_rect(r.rect))
        {
            // Scrolled to next frame, where it is drawn out of view then.
            layout.focus = Some((f, i));
            layout.reveal = Some(f);
            ui.ctx().request_repaint();
        }
    } else if let Some(f) = layout.reveal
        && revealing.is_some()
        && let Some(r) = ui.ctx().read_response(f)
    {
        if shown(r.rect) {
            layout.reveal = None;
        } else {
            // Where it is drawn now: the next pass starts there (an
            // offset, not an animation that might head elsewhere), and
            // keeps its block in place while the blocks above it in view
            // are measured.
            let clip = ui.clip_rect();
            let spacing = ui.spacing().item_spacing.y;
            let by = if r.rect.top() < clip.top() {
                r.rect.top() - clip.top() - spacing
            } else {
                (r.rect.bottom() - clip.bottom() + spacing).min(r.rect.top() - clip.top())
            };
            layout.move_by = Some((viewport.min.y, by, max));
            layout.pin = revealing;
            revealed = true;
            ui.ctx().request_repaint();
        }
    }
    layout.last_focused = focused;
    // (Offsets for the next pass rather than scroll deltas or animations,
    // so a pass egui runs again does not lose or repeat them, and heights
    // corrected meanwhile do not send the view elsewhere.)
    layout.carry = 0.0;
    if let Some(t) = target {
        // The target block at the top of the view, where its height
        // estimates put it; it stays there while they are corrected.
        let spacing = ui.spacing().item_spacing.y;
        layout.scroll_to = Some(pixels(layout.tops[t] - spacing).clamp(0.0, max));
        ui.ctx().request_repaint();
    } else if !revealed && ((free && drawn.start < drawn.end) || end) {
        // Keep the first block drawn where it is if heights above it
        // changed this frame; at the end, stay at the end.
        let (moved, by) = if end {
            // The offset follows the end as heights change (a resized
            // view moves to it), keeping the view as far from the end as
            // it was: the end is drawn at the view's bottom regardless,
            // so the offset need not land on a pixel.
            let to = if resized {
                viewport.max.y
            } else {
                total_before
            };
            let by = layout.tops[n] - to;
            let by = if by.abs() <= 1e-3 { 0.0 } else { by };
            (layout.tops[n] - end_at, by)
        } else {
            let moved = layout.tops[still] - still_top;
            // Half a pixel or less stays in the carry: rounding it would
            // move the view a pixel one frame and back the next, forever.
            let by = if (moved * ppp).abs() <= 0.5 {
                0.0
            } else {
                pixels(moved)
            };
            (moved, by)
        };
        // What was drawn this frame is drawn as far from `tops` next
        // frame once the view moved by `by`.
        layout.carry = moved - by;
        if by != 0.0 {
            layout.move_by = Some((viewport.min.y, by, max));
            ui.ctx().request_repaint();
        }
    }
    let clamped = viewport.min.y.clamp(0.0, max);
    let drawn_at = clamped.min(viewport.min.y)..=clamped.max(viewport.min.y);
    layout.end_height = end.then(|| (viewport.height(), drawn_at));
    // The content's height, as laying out every block would make it.
    ui.expand_to_include_rect(egui::Rect::from_min_size(
        origin,
        egui::vec2(0.0, layout.tops[n]),
    ));
    event
}

/// Draw block `i` with its top at `top` (from the content's top), out of
/// view; returns its rectangle.
#[allow(clippy::too_many_arguments)]
fn out_of_view(
    ui: &mut egui::Ui,
    blocks: &[Block],
    st: &Style<'_>,
    i: usize,
    origin: egui::Pos2,
    top: f32,
    width: f32,
    event: &mut Option<Event>,
) -> egui::Rect {
    let rect = egui::Rect::from_min_size(
        origin + egui::vec2(0.0, top),
        egui::vec2(width, f32::INFINITY),
    );
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .scope_id(block_id(ui, i))
            .max_rect(rect)
            .layout(*ui.layout()),
    );
    block(&mut child, &blocks[i], st, 0, event);
    child.min_rect()
}

/// GitHub-style heading anchor: lowercase, spaces to '-', punctuation
/// removed.
pub fn slug(text: &str) -> String {
    text.trim()
        .to_lowercase()
        .chars()
        .filter_map(|c| match c {
            ' ' => Some('-'),
            c if c.is_alphanumeric() || c == '-' || c == '_' => Some(c),
            _ => None,
        })
        .collect()
}

/// One top-level block as the preview draws it (printing, #532).
pub fn print_block(ui: &mut egui::Ui, b: &Block, st: &Style<'_>) {
    block(ui, b, st, 0, &mut None);
}

/// Show block `b`. Returns the screen span of its first line of text when
/// it starts with one (a paragraph or heading), for a task box to centre
/// on (#460).
fn block(
    ui: &mut egui::Ui,
    b: &Block,
    st: &Style<'_>,
    depth: usize,
    ev: &mut Option<Event>,
) -> Option<egui::Rangef> {
    if depth > MAX_DEPTH {
        return None;
    }
    let p = st.p;
    let mut first = None;
    match &*b.kind {
        BlockKind::Heading { level, inlines } => {
            let scale = match level {
                1 => 1.8,
                2 => 1.45,
                3 => 1.2,
                _ => 1.05,
            };
            ui.add_space(st.size * 0.4);
            first = Some(text(ui, inlines, st, st.size * scale, p.text, true, ev));
            if *level <= 2 {
                ui.add(egui::Separator::default().spacing(4.0));
            }
        }
        BlockKind::Paragraph(inlines) if is_image_paragraph(inlines) => {
            for i in inlines {
                if let Inline::Image { url, alt } = i {
                    image(ui, url, alt, st, ev);
                }
            }
        }
        BlockKind::Paragraph(inlines) => {
            first = Some(text(ui, inlines, st, st.size, body(p), false, ev));
        }
        BlockKind::Code { lang, text: code } if lang.eq_ignore_ascii_case("mermaid") => {
            mermaid(ui, code, st);
        }
        BlockKind::Code { lang, text: code } => {
            code_frame_lang(ui, code.trim_end_matches('\n'), lang, st);
        }
        BlockKind::Quote(children) => {
            let r = egui::Frame::NONE
                .inner_margin(egui::Margin {
                    left: 14,
                    right: 0,
                    top: 2,
                    bottom: 2,
                })
                .show(ui, |ui| {
                    for c in children {
                        block(ui, c, st, depth + 1, ev);
                    }
                })
                .response;
            let x = r.rect.left() + 3.0;
            ui.painter()
                .vline(x, r.rect.y_range(), Stroke::new(3.0, p.border));
        }
        BlockKind::List { start, items } => {
            // Bullets, numbers and task boxes share one column.
            let column = egui::vec2(st.size * 1.6, st.size * 1.3);
            // Measured once per list (#460).
            let tasks = items
                .iter()
                .any(|i| i.task.is_some())
                .then(|| TaskBox::new(ui, st));
            for (n, item) in items.iter().enumerate() {
                ui.horizontal_top(|ui| {
                    let (task, marker) = match (item.task.zip(tasks), start) {
                        (Some((on, t)), _) => {
                            let (id, rect) = ui.allocate_space(column);
                            t.announce(ui, id, rect, on, item, st);
                            (Some((t, id, rect, on)), None)
                        }
                        (None, Some(s)) => (None, Some(format!("{}.", s + n))),
                        (None, None) => (None, Some("•".to_owned())),
                    };
                    if let Some(marker) = marker {
                        ui.add_sized(
                            column,
                            egui::Label::new(RichText::new(marker).size(st.size).color(p.muted)),
                        );
                    }
                    let line = ui.vertical(|ui| {
                        let mut line = None;
                        for (i, c) in item.blocks.iter().enumerate() {
                            let first = block(ui, c, st, depth + 1, ev);
                            if i == 0 {
                                line = first;
                            }
                        }
                        line
                    });
                    if let Some((t, id, rect, on)) = task {
                        t.paint(ui, id, rect, on, line.inner);
                    }
                });
            }
        }
        BlockKind::Table {
            aligns,
            header,
            rows,
        } if st.print.is_some() => print_table(ui, aligns, header, rows, st),
        BlockKind::Table {
            aligns,
            header,
            rows,
        } => {
            egui::ScrollArea::horizontal()
                .id_salt(("md-table", b.line))
                .show(ui, |ui| {
                    egui::Grid::new(("md-grid", b.line))
                        .striped(true)
                        .spacing([st.size, st.size * 0.4])
                        .show(ui, |ui| {
                            let mut cell =
                                |ui: &mut egui::Ui, inl: &[Inline], col: usize, strong: bool| {
                                    let layout = match aligns.get(col) {
                                        Some(Align::Right) => {
                                            egui::Layout::right_to_left(egui::Align::Center)
                                        }
                                        Some(Align::Center) => {
                                            egui::Layout::top_down(egui::Align::Center)
                                        }
                                        _ => egui::Layout::left_to_right(egui::Align::Center),
                                    };
                                    ui.with_layout(layout, |ui| {
                                        text(ui, inl, st, st.size, body(p), strong, ev);
                                    });
                                };
                            for (c, h) in header.iter().enumerate() {
                                cell(ui, h, c, true);
                            }
                            ui.end_row();
                            for row in rows {
                                for (c, v) in row.iter().enumerate() {
                                    cell(ui, v, c, false);
                                }
                                ui.end_row();
                            }
                        });
                });
        }
        BlockKind::Rule => {
            ui.separator();
        }
        BlockKind::Html(raw) => code_frame(ui, raw.trim_end(), st),
        BlockKind::FrontMatter(fm) => code_frame(ui, fm, st),
    }
    first
}

/// A list's task boxes (#453), drawn as the settings check box is, sized
/// from the preview text, centred in the marker column and on their
/// item's first line. Read-only: the resting look, no hover or pointer,
/// and a check box node named by the item's text that is not focusable
/// and has no click action. Measured once per list (#460).
#[derive(Clone, Copy)]
struct TaskBox {
    side: f32,
    /// A body text line's height: where the box sits when its item does
    /// not start with text (a code block, an image, nothing).
    line: f32,
}

impl TaskBox {
    fn new(ui: &egui::Ui, st: &Style<'_>) -> Self {
        #[cfg(test)]
        tests::TASK_BOX_MEASURES.with(|n| n.set(n.get() + 1));
        let ppp = ui.ctx().pixels_per_point();
        Self {
            side: task_box_side(ui.spacing().icon_width, st.size, ppp),
            line: ui
                .ctx()
                .fonts_mut(|f| f.row_height(&FontId::proportional(st.size))),
        }
    }

    /// The box in `column`, centred on the span `line` (the item's first
    /// line) or else on a body line at the column's top, in whole pixels
    /// so its edge stays sharp.
    fn rect(self, ui: &egui::Ui, column: egui::Rect, line: Option<egui::Rangef>) -> egui::Rect {
        use egui::emath::GuiRounding as _;
        let y = line.map_or(column.top() + self.line / 2.0, |l| l.center());
        let boxed = egui::Rect::from_center_size(
            egui::pos2(column.center().x, y),
            egui::Vec2::splat(self.side),
        );
        boxed.translate(boxed.min.round_to_pixels(ui.ctx().pixels_per_point()) - boxed.min)
    }

    /// The box's check box node, made before the item's text so screen
    /// readers meet it first; placed on a body line until [`Self::paint`]
    /// knows the item's first line.
    fn announce(
        self,
        ui: &mut egui::Ui,
        id: egui::Id,
        column: egui::Rect,
        on: bool,
        item: &text3_markdown::Item,
        st: &Style<'_>,
    ) {
        let r = ui.interact(self.rect(ui, column, None), id, Sense::hover());
        // Named only when a screen reader asks (AccessKit on).
        r.widget_info(|| {
            let mut name = item_text(item);
            if name.is_empty() {
                name = (st.untranslated)("a11y-task-empty");
            }
            egui::WidgetInfo::selected(egui::accesskit::Role::CheckBox, true, on, name)
        });
        ui.ctx().accesskit_node_builder(id, |n| n.set_read_only());
    }

    /// Draw the box centred on the item's first `line` and move its node
    /// there.
    fn paint(
        self,
        ui: &egui::Ui,
        id: egui::Id,
        column: egui::Rect,
        on: bool,
        line: Option<egui::Rangef>,
    ) {
        let rect = self.rect(ui, column, line);
        ui.ctx().accesskit_node_builder(id, |n| {
            n.set_bounds(egui::accesskit::Rect {
                x0: rect.min.x.into(),
                y0: rect.min.y.into(),
                x1: rect.max.x.into(),
                y1: rect.max.y.into(),
            });
        });
        if ui.is_rect_visible(rect) {
            let v = &ui.style().visuals.widgets.inactive;
            crate::barwidgets::paint_check_box(
                ui.painter(),
                rect.center(),
                self.side,
                on,
                v,
                ui.spacing(),
            );
        }
    }
}

/// A task box's side (#453): the settings check box at the default
/// preview text size, larger or smaller with it, in whole pixels.
fn task_box_side(icon_width: f32, size: f32, ppp: f32) -> f32 {
    let side = icon_width * size / (text3_app::settings::FONT_SIZE_DEFAULT + 1.0);
    (side * ppp).round().max(1.0) / ppp
}

/// A list item's own plain text (as `block_text` reads it, nested lists
/// left out), naming its task box for a screen reader.
fn item_text(item: &text3_markdown::Item) -> String {
    #[cfg(test)]
    tests::ITEM_NAMES.with(|n| n.set(n.get() + 1));
    let mut out = String::new();
    for b in &item.blocks {
        if matches!(*b.kind, BlockKind::List { .. }) {
            continue;
        }
        let (_, text) = block_text(b);
        if !text.is_empty() {
            if !out.is_empty() {
                out.push(' ');
            }
            out.push_str(&text);
        }
    }
    out
}

/// A wrapped text block whose link spans are clickable. Returns the
/// screen span of its first line (#460).
fn text(
    ui: &mut egui::Ui,
    inlines: &[Inline],
    st: &Style<'_>,
    size: f32,
    color: Color32,
    strong: bool,
    ev: &mut Option<Event>,
) -> egui::Rangef {
    let (job, links) = job(inlines, st, size, color, strong);
    let first_line = |top: f32, galley: &egui::Galley| {
        let row = galley.rows[0].rect();
        egui::Rangef::new(top + row.top(), top + row.bottom())
    };
    if links.is_empty() {
        // Laid out as `Label` does here (a block or a table cell), so the
        // galley and its first line are known. `Label` lays out text in a
        // wrapping row differently; the preview has none around text.
        debug_assert!(!ui.layout().main_wrap(), "text in a wrapping row");
        let mut job = job;
        job.halign = ui.layout().horizontal_placement();
        job.justify = ui.layout().horizontal_justify();
        let galley = egui::WidgetText::from(job).into_galley(
            ui,
            None,
            ui.available_width(),
            egui::FontSelection::Default,
        );
        let top = ui.add(egui::Label::new(galley.clone())).rect.top();
        return first_line(top, &galley);
    }
    let label = egui::Label::new(job).sense(Sense::click());
    let (pos, galley, response) = label.layout_in_ui(ui);
    ui.painter().galley(pos, galley.clone(), color);
    let line = first_line(pos.y, &galley);
    if st.print.is_some() {
        record_links(&galley, links);
        return line;
    }
    let Some(pointer) = response.hover_pos() else {
        return line;
    };
    let cursor = galley.cursor_from_pos(pointer - pos);
    // Galley cursors count chars; links are byte ranges in the job text.
    let byte = galley
        .job
        .text
        .char_indices()
        .nth(cursor.index.0)
        .map_or(galley.job.text.len(), |(b, _)| b);
    let hit = links.iter().find(|(r, _)| r.contains(&byte));
    if let Some((_, url)) = hit {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        let response = response.on_hover_text(url);
        if response.clicked() {
            *ev = Some(Event::LinkClicked(url.clone()));
        }
    }
    line
}

/// A paragraph holding only images (and line breaks) shows them as images;
/// images inside running text stay as their alt text.
fn is_image_paragraph(inlines: &[Inline]) -> bool {
    let mut any = false;
    for i in inlines {
        match i {
            Inline::Image { .. } => any = true,
            Inline::SoftBreak | Inline::LineBreak => {}
            Inline::Text(t) if t.trim().is_empty() => {}
            _ => return false,
        }
    }
    any
}

/// Shown size in points of an image with `natural` size in pixels: its
/// natural size, narrowed to `available` width keeping the aspect ratio.
/// Uses the file's size, not the texture's, which may be scaled down to the
/// texture limit (#331).
fn image_size(natural: egui::Vec2, pixels_per_point: f32, available: f32) -> egui::Vec2 {
    let natural = natural / pixels_per_point;
    let width = natural.x.min(available);
    egui::vec2(width, natural.y * width / natural.x.max(1.0))
}

fn image(ui: &mut egui::Ui, url: &str, alt: &str, st: &Style<'_>, ev: &mut Option<Event>) {
    use crate::imagecache::ImageView;
    match (st.image)(url) {
        ImageView::Ready(tex, natural) => {
            let mut size = image_size(natural, ui.ctx().pixels_per_point(), ui.available_width());
            if let Some(p) = st.print
                && size.y > p.max_height
            {
                size *= p.max_height / size.y;
            }
            let mut img = egui::Image::new((tex.id(), size));
            if !alt.is_empty() {
                img = img.alt_text(alt);
            }
            ui.add(img).on_hover_text(alt);
        }
        ImageView::Loading => {
            ui.spinner();
        }
        view @ (ImageView::Ask(_) | ImageView::Note(_)) if st.print.is_some() => {
            // On paper: the note in a box where the image would be.
            let id = match view {
                ImageView::Note(id) => id,
                _ => "image-outside",
            };
            let label = if alt.is_empty() { url } else { alt };
            egui::Frame::NONE
                .stroke(Stroke::new(1.0, st.p.border))
                .inner_margin(egui::Margin::same(8))
                .show(ui, |ui| {
                    ui.label(
                        RichText::new(format!("[{label}] {}", (st.untranslated)(id)))
                            .color(st.p.muted)
                            .italics(),
                    );
                });
        }
        ImageView::Ask(folder) => {
            let label = if alt.is_empty() { url } else { alt };
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new(format!("[{label}] {}", (st.untranslated)("image-outside")))
                        .color(st.p.muted)
                        .italics(),
                );
                let button = (st.untranslated)("image-allow");
                if ui
                    .button(button)
                    .on_hover_text(folder.display().to_string())
                    .clicked()
                {
                    *ev = Some(Event::AllowImages(folder));
                }
            });
        }
        ImageView::Note(id) => {
            let label = if alt.is_empty() { url } else { alt };
            ui.label(
                RichText::new(format!("[{label}] {}", (st.untranslated)(id)))
                    .color(st.p.muted)
                    .italics(),
            );
        }
    }
}

/// Code blocks up to this size get syntax colours.
const HIGHLIGHT_MAX: usize = 64 * 1024;

/// Highlight spans per (language, code hash).
type SpanCache =
    std::collections::HashMap<(text3_language::Lang, u64), std::rc::Rc<Vec<text3_language::Span>>>;

thread_local! {
    static HIGHLIGHTER: std::cell::RefCell<text3_language::Highlighter> =
        std::cell::RefCell::new(text3_language::Highlighter::new());
    /// Spans per (language, code hash), so a block is parsed once, not per
    /// frame. Cleared when it grows past a few hundred blocks.
    static SPANS: std::cell::RefCell<SpanCache> =
        std::cell::RefCell::new(std::collections::HashMap::new());
}

/// `code`'s syntax colours, once its language's grammar is compiled: that
/// takes 10 to 60 ms, so it is done on the grammar thread (#573), and
/// `ctx` repaints once it is. Until then the block is drawn in the text
/// colour, the same size.
fn spans_for(
    ctx: &egui::Context,
    lang: text3_language::Lang,
    code: &str,
    keep: bool,
) -> Option<std::rc::Rc<Vec<text3_language::Span>>> {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    code.hash(&mut h);
    let key = (lang, h.finish());
    if let Some(s) = SPANS.with(|c| c.borrow().get(&key).cloned()) {
        return Some(s);
    }
    let ctx = ctx.clone();
    let spans = std::rc::Rc::new(HIGHLIGHTER.with(|hl| {
        hl.borrow_mut()
            .highlight_loaded(lang, code.as_bytes(), move || ctx.request_repaint())
    })?);
    // Printing does not keep its spans: on the UI thread (the print
    // panel's preview) they would push the preview's own out.
    if !keep {
        return Some(spans);
    }
    SPANS.with(|c| {
        let mut c = c.borrow_mut();
        if c.len() > 512 {
            c.clear();
        }
        c.insert(key, spans.clone());
    });
    Some(spans)
}

/// Colour `code` as `lang`: plain text between spans, palette colours on them.
pub fn highlighted_job(
    code: &str,
    spans: &[text3_language::Span],
    font: FontId,
    p: &Palette,
) -> LayoutJob {
    let mut job = LayoutJob::default();
    let fmt = |color| TextFormat {
        font_id: font.clone(),
        color,
        ..Default::default()
    };
    let mut at = 0;
    for s in spans {
        let (start, end) = (s.range.start.min(code.len()), s.range.end.min(code.len()));
        if start < at || !code.is_char_boundary(start) || !code.is_char_boundary(end) {
            continue;
        }
        if start > at {
            job.append(&code[at..start], 0.0, fmt(p.text));
        }
        let color = crate::theme::syntax(p, s.style);
        let bits = crate::theme::syntax_font(p, s.style);
        let f = if bits == 0 {
            fmt(color)
        } else {
            crate::theme::token_format(&font, color, bits)
        };
        job.append(&code[start..end], 0.0, f);
        at = end;
    }
    if at < code.len() {
        job.append(&code[at..], 0.0, fmt(p.text));
    }
    job
}

/// A code block, coloured when the fence names a known language.
fn code_frame_lang(ui: &mut egui::Ui, code: &str, lang: &str, st: &Style<'_>) {
    let Some(l) = text3_language::Lang::from_fence(lang).filter(|_| code.len() <= HIGHLIGHT_MAX)
    else {
        return code_frame(ui, code, st);
    };
    if st.print.is_some_and(|p| !p.syntax) {
        return code_frame(ui, code, st);
    }
    let spans = spans_for(ui.ctx(), l, code, st.print.is_none());
    let spans = spans.as_deref().map_or(&[][..], Vec::as_slice);
    let mut p = *st.p;
    if st.print.is_some() {
        // Bold is not drawn on paper; italic and underline are.
        p.ui.styles = p.ui.styles.without_bold();
    }
    let job = highlighted_job(code, spans, FontId::monospace(code_size(st)), &p);
    code_box(ui, code.len(), |ui| code_label(ui, job.into(), st), st);
}

/// A code block's text: on paper laid out here, so its galley is known
/// to the page (#670).
fn code_label(ui: &mut egui::Ui, text: egui::WidgetText, st: &Style<'_>) {
    if st.print.is_none() {
        // Bold tokens are drawn into the galley the label shows and
        // selects (#978). Off screen it is only laid out.
        let text = match text {
            egui::WidgetText::LayoutJob(job) if st.p.ui.styles.has_bold() => {
                let mut galley = ui.painter().layout_job(Arc::unwrap_or_clone(job));
                if ui.is_rect_visible(egui::Rect::from_min_size(ui.cursor().min, galley.size())) {
                    galley = crate::theme::emboldened(ui.ctx(), galley);
                }
                galley.into()
            }
            text => text,
        };
        ui.add(egui::Label::new(text).wrap_mode(code_wrap(st)));
        return;
    }
    let label = egui::Label::new(text).wrap_mode(code_wrap(st));
    let (pos, galley, _) = label.layout_in_ui(ui);
    ui.painter().galley(pos, galley.clone(), st.p.text);
    PRINT_CODE.with(|c| c.borrow_mut().push(galley));
}

/// How far a wrapped code line continues indented on paper, in the code's
/// em (G1 on #666, #670): about two characters.
pub const CODE_HANG_EM: f32 = 1.2;

/// Code text size: a little smaller than the text, 9.5 pt next to 11 pt
/// on paper (G1 on #532).
fn code_size(st: &Style<'_>) -> f32 {
    if st.print.is_some() {
        st.size * 9.5 / 11.0
    } else {
        st.size * 0.92
    }
}

/// Code scrolls sideways on screen and wraps on paper (G1 on #532).
fn code_wrap(st: &Style<'_>) -> egui::TextWrapMode {
    if st.print.is_some() {
        egui::TextWrapMode::Wrap
    } else {
        egui::TextWrapMode::Extend
    }
}

fn code_box(ui: &mut egui::Ui, salt: usize, add: impl FnOnce(&mut egui::Ui), st: &Style<'_>) {
    egui::Frame::NONE
        .fill(st.p.surface)
        .stroke(Stroke::new(1.0, st.p.border))
        .corner_radius(4.0)
        .inner_margin(egui::Margin::same(8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            if st.print.is_some() {
                // Narrower by the hanging indent its wrapped lines continue
                // at (the page moves those rows right, #670).
                let width = ui.available_width();
                let hang = CODE_HANG_EM * code_size(st);
                ui.scope(|ui| {
                    ui.set_max_width((width - hang).max(width / 2.0));
                    add(ui);
                });
            } else {
                egui::ScrollArea::horizontal().id_salt(salt).show(ui, add);
            }
        });
}

fn code_frame(ui: &mut egui::Ui, code: &str, st: &Style<'_>) {
    let text = RichText::new(code)
        .font(FontId::monospace(code_size(st)))
        .color(st.p.text);
    code_box(ui, code.len(), |ui| code_label(ui, text.into(), st), st);
}

/// A laid-out diagram.
enum Laid {
    Flow(
        text3_markdown::mermaid::Flowchart,
        text3_markdown::mermaid::Layout,
    ),
    Seq(
        text3_markdown::mermaid::sequence::Sequence,
        text3_markdown::mermaid::sequence::SeqLayout,
    ),
    State(
        text3_markdown::mermaid::state::StateDiagram,
        text3_markdown::mermaid::Layout,
    ),
    Class(
        text3_markdown::mermaid::class::ClassDiagram,
        text3_markdown::mermaid::class::ClassLayout,
    ),
    Pie(text3_markdown::mermaid::pie::Pie),
    Journey(text3_markdown::mermaid::journey::Journey),
    Er(
        text3_markdown::mermaid::er::ErDiagram,
        text3_markdown::mermaid::class::ClassLayout,
    ),
    Gantt(text3_markdown::mermaid::gantt::Gantt),
    Timeline(text3_markdown::mermaid::timeline::Timeline),
    Mindmap(
        text3_markdown::mermaid::mindmap::Mindmap,
        text3_markdown::mermaid::mindmap::MindLayout,
    ),
    Quadrant(text3_markdown::mermaid::quadrant::Quadrant),
}

/// A laid-out diagram, or why the source is shown instead.
type Diagram = Result<Laid, text3_markdown::mermaid::Error>;

thread_local! {
    /// Diagrams per (code hash, font size), so a block is parsed and laid
    /// out once, not per frame.
    static DIAGRAMS: std::cell::RefCell<std::collections::HashMap<(u64, u32), std::rc::Rc<Diagram>>> =
        std::cell::RefCell::new(std::collections::HashMap::new());
}

/// Font for diagram labels at `size` points.
fn diagram_font(size: f32) -> FontId {
    FontId::proportional(size)
}

fn diagram_for(ui: &egui::Ui, code: &str, size: f32) -> std::rc::Rc<Diagram> {
    use std::hash::{Hash, Hasher};
    use text3_markdown::mermaid::{self, Diagram as D};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    code.hash(&mut h);
    let key = (h.finish(), size.to_bits());
    if let Some(d) = DIAGRAMS.with(|c| c.borrow().get(&key).cloned()) {
        return d;
    }
    let painter = ui.painter();
    let mut measure = |text: &str| {
        let g = painter.layout_no_wrap(text.to_owned(), diagram_font(size), Color32::WHITE);
        (g.size().x, g.size().y)
    };
    let sp = mermaid::Spacing::for_font(size);
    let d = std::rc::Rc::new(mermaid::parse_diagram(code).and_then(|d| match d {
        D::Flowchart(fc) => {
            let l = mermaid::layout(&fc, sp, &mut measure)?;
            Ok(Laid::Flow(fc, l))
        }
        D::Sequence(sq) => {
            let l = mermaid::sequence::layout(&sq, sp, &mut measure);
            Ok(Laid::Seq(sq, l))
        }
        D::State(sd) => {
            let l = mermaid::state::layout(&sd, sp, &mut measure)?;
            Ok(Laid::State(sd, l))
        }
        D::Class(cd) => {
            let l = mermaid::class::layout(&cd, sp, &mut measure)?;
            Ok(Laid::Class(cd, l))
        }
        D::Pie(pie) => Ok(Laid::Pie(pie)),
        D::Journey(j) => Ok(Laid::Journey(j)),
        D::Er(er) => {
            let l = mermaid::class::layout(&er.cd, sp, &mut measure)?;
            Ok(Laid::Er(er, l))
        }
        D::Gantt(g) => Ok(Laid::Gantt(g)),
        D::Timeline(t) => Ok(Laid::Timeline(t)),
        D::Mindmap(m) => {
            let l = mind_layout(&m, size, &mut measure);
            Ok(Laid::Mindmap(m, l))
        }
        D::Quadrant(q) => Ok(Laid::Quadrant(q)),
    }));
    DIAGRAMS.with(|c| {
        let mut c = c.borrow_mut();
        if c.len() > 128 {
            c.clear();
        }
        c.insert(key, d.clone());
    });
    d
}

/// A ```` ```mermaid ```` block: a native drawing of the supported subset,
/// otherwise a short note and the source. Nothing is fetched or run, and
/// `click` links are ignored by the parser.
fn mermaid(ui: &mut egui::Ui, code: &str, st: &Style<'_>) {
    use text3_markdown::mermaid::Error;
    let size = (st.size * 0.9).round();
    match &*diagram_for(ui, code, size) {
        Ok(laid) => {
            let drawn = ui.scope(|ui| {
                match laid {
                    Laid::Flow(fc, l) => draw_diagram(ui, fc, l, None, size, st),
                    Laid::Seq(sq, l) => draw_sequence(ui, sq, l, size, st),
                    Laid::State(sd, l) => {
                        draw_diagram(ui, &sd.graph, l, Some((&sd.kinds, &sd.regions)), size, st);
                    }
                    Laid::Class(cd, l) => draw_class(ui, cd, l, size, st),
                    Laid::Pie(pie) => draw_pie(ui, pie, size, st),
                    Laid::Journey(j) => draw_journey(ui, j, size, st),
                    Laid::Er(er, l) => draw_er(ui, er, l, size, st),
                    Laid::Gantt(g) => draw_gantt(ui, g, size, st),
                    Laid::Timeline(t) => draw_timeline(ui, t, size, st),
                    Laid::Mindmap(m, l) => draw_mindmap(ui, m, l, size, st),
                    Laid::Quadrant(q) => draw_quadrant(ui, q, size, st),
                }
                ui.unique_id()
            });
            // The drawing is paint only: screen readers get an image named
            // by a short summary, with the source as its description.
            let summary = if let Some((id, args)) = chart_args(laid) {
                (st.format)(id, &args)
            } else if let Laid::Pie(pie) = laid {
                pie_summary(pie, st)
            } else if let Laid::Gantt(g) = laid {
                use text3_markdown::mermaid::gantt::iso;
                let (s0, e0) = g.span();
                let mut args = vec![
                    (
                        "sections",
                        FluentValue::from(g.sections.len().max(1) as i64),
                    ),
                    ("tasks", FluentValue::from(g.tasks.len() as i64)),
                    ("start", iso(s0).into()),
                    ("end", iso((e0 - 1).max(s0)).into()),
                ];
                match &g.title {
                    Some(t) => {
                        args.push(("title", t.clone().into()));
                        (st.format)("a11y-mermaid-gantt", &args)
                    }
                    None => (st.format)("a11y-mermaid-gantt-untitled", &args),
                }
            } else if let Laid::Journey(j) = laid {
                let counts = [
                    ("sections", FluentValue::from(j.sections.len() as i64)),
                    ("tasks", FluentValue::from(j.tasks() as i64)),
                ];
                match &j.title {
                    Some(t) => {
                        let mut args = counts.to_vec();
                        args.push(("title", t.clone().into()));
                        (st.format)("a11y-mermaid-journey", &args)
                    }
                    None => (st.format)("a11y-mermaid-journey-untitled", &counts),
                }
            } else {
                let (id, counts) = diagram_summary(laid);
                let args = counts.map(|(k, n)| (k, FluentValue::from(n as i64)));
                (st.format)(id, &args)
            };
            let rect = drawn.response.rect;
            ui.ctx().accesskit_node_builder(drawn.inner, |n| {
                n.set_role(egui::accesskit::Role::Image);
                n.set_label(summary);
                n.set_description(code.trim_end());
                n.set_bounds(egui::accesskit::Rect {
                    x0: rect.min.x.into(),
                    y0: rect.min.y.into(),
                    x1: rect.max.x.into(),
                    y1: rect.max.y.into(),
                });
            });
        }
        Err(e) => {
            let id = match e {
                Error::UnsupportedType => "preview-mermaid-unsupported-type",
                Error::Unsupported { .. } => "preview-mermaid-unsupported-syntax",
                Error::TooLarge => "preview-mermaid-too-large",
            };
            ui.label(
                RichText::new((st.untranslated)(id))
                    .color(st.p.muted)
                    .italics(),
            );
            code_frame(ui, code.trim_end_matches('\n'), st);
        }
    }
}

/// What a screen reader hears for a drawn diagram: the message id of its
/// kind and the two counts the message names.
fn diagram_summary(d: &Laid) -> (&'static str, [(&'static str, usize); 2]) {
    use text3_markdown::mermaid::{sequence::Item, state::Kind};
    match d {
        Laid::Flow(fc, _) => (
            "a11y-mermaid-flowchart",
            [("nodes", fc.nodes.len()), ("links", fc.edges.len())],
        ),
        Laid::Seq(sq, _) => {
            let messages = sq
                .items
                .iter()
                .filter(|i| matches!(i, Item::Message { .. }))
                .count();
            (
                "a11y-mermaid-sequence",
                [
                    ("participants", sq.participants.len()),
                    ("messages", messages),
                ],
            )
        }
        Laid::State(sd, _) => {
            let kind = |n: usize| sd.kinds.get(n).copied();
            // Named states, simple or composite; not the start and end
            // dots, choices, forks, joins or notes.
            let simple = (0..sd.graph.nodes.len())
                .filter(|&n| kind(n) == Some(Kind::State))
                .count();
            let composite = sd.regions.iter().filter(|r| !**r).count();
            let transitions = sd
                .graph
                .edges
                .iter()
                .filter(|e| kind(e.from) != Some(Kind::Note) && kind(e.to) != Some(Kind::Note))
                .count();
            (
                "a11y-mermaid-state",
                [("states", simple + composite), ("transitions", transitions)],
            )
        }
        Laid::Pie(_) => ("a11y-mermaid-pie", [("", 0), ("", 0)]),
        Laid::Journey(_) => ("a11y-mermaid-journey", [("", 0), ("", 0)]),
        Laid::Gantt(_) => ("a11y-mermaid-gantt", [("", 0), ("", 0)]),
        // Spoken through `chart_args`.
        Laid::Timeline(_) => ("a11y-mermaid-timeline", [("", 0), ("", 0)]),
        Laid::Mindmap(..) => ("a11y-mermaid-mindmap", [("", 0), ("", 0)]),
        Laid::Quadrant(_) => ("a11y-mermaid-quadrant", [("", 0), ("", 0)]),
        Laid::Er(er, _) => (
            "a11y-mermaid-er",
            [
                ("entities", er.cd.classes.len()),
                ("relations", er.cd.relations.len()),
            ],
        ),
        Laid::Class(cd, _) => (
            "a11y-mermaid-class",
            [
                ("classes", cd.classes.len()),
                ("relations", cd.relations.len()),
            ],
        ),
    }
}

/// Canvas for a diagram `w` x `h` layout units: scaled down (never up) to
/// the preview width and centred. Returns the painter, the mapping from
/// layout units to screen and the scale, or `None` when off screen.
fn diagram_canvas(
    ui: &mut egui::Ui,
    w: f32,
    h: f32,
    margin: f32,
    p: &Palette,
) -> Option<(egui::Painter, egui::Pos2, f32)> {
    let avail = ui.available_width().max(1.0);
    let scale = ((avail - 2.0 * margin) / w.max(1.0)).clamp(0.05, 1.0);
    let desired = egui::vec2(avail, h * scale + 2.0 * margin);
    let (rect, _) = ui.allocate_exact_size(desired, Sense::hover());
    if !ui.is_rect_visible(rect) {
        return None;
    }
    let painter = ui.painter_at(rect);
    painter.rect(
        rect,
        4.0,
        p.canvas,
        Stroke::new(1.0, p.border),
        egui::StrokeKind::Inside,
    );
    let origin = egui::pos2(
        rect.left() + (rect.width() - w * scale) / 2.0,
        rect.top() + margin,
    );
    Some((painter, origin, scale))
}

/// Draw `text` anchored at `at` (`align` picks the anchor point).
fn diagram_text(
    painter: &egui::Painter,
    text: &str,
    font: &FontId,
    at: egui::Pos2,
    align: egui::Align2,
    color: Color32,
    bg: Option<Color32>,
) -> egui::Rect {
    let mut job = LayoutJob::simple(text.to_owned(), font.clone(), color, f32::INFINITY);
    job.halign = align.x();
    let g = painter.layout_job(job);
    let r = align.anchor_size(at, g.rect.size());
    if let Some(bg) = bg {
        painter.rect_filled(r.expand(2.0), 2.0, bg);
    }
    painter.galley(r.min - g.rect.min.to_vec2(), g, color);
    r
}

/// Flowchart link end: arrow, circle or cross at `tip`, coming from `from`.
fn link_head(
    painter: &egui::Painter,
    head: text3_markdown::mermaid::Head,
    tip: egui::Pos2,
    from: egui::Pos2,
    color: Color32,
    scale: f32,
    width: f32,
) {
    use text3_markdown::mermaid::Head;
    let dir = (tip - from).normalized();
    let len = 8.0 * scale.max(0.5) + width;
    match head {
        Head::None => {}
        Head::Arrow => {
            let base = tip - dir * len;
            let side = dir.rot90() * len * 0.45;
            painter.add(egui::Shape::convex_polygon(
                vec![tip, base + side, base - side],
                color,
                Stroke::NONE,
            ));
        }
        Head::Circle => {
            let r = len * 0.4;
            painter.circle_filled(tip - dir * r, r, color);
        }
        Head::Cross => {
            let r = len * 0.4;
            let c = tip - dir * r;
            let (a, b) = (
                (dir + dir.rot90()) * r * 0.75,
                (dir - dir.rot90()) * r * 0.75,
            );
            let s = Stroke::new(width.max(1.2), color);
            painter.line_segment([c - a, c + a], s);
            painter.line_segment([c - b, c + b], s);
        }
    }
}

/// Subgraph, composite-state or namespace frames, outer first (parents
/// come before children). `dashed` frames (concurrent regions) have no
/// fill and no title.
#[allow(clippy::too_many_arguments)]
fn draw_frames(
    painter: &egui::Painter,
    fc: &text3_markdown::mermaid::Flowchart,
    l: &text3_markdown::mermaid::Layout,
    dashed: &dyn Fn(usize) -> bool,
    at: &dyn Fn(f32, f32) -> egui::Pos2,
    scale: f32,
    font: &FontId,
    pad: f32,
    p: &Palette,
) {
    use egui::{Align2, StrokeKind, pos2, vec2};
    for (k, (sg, f)) in fc.subgraphs.iter().zip(&l.frames).enumerate() {
        let r = egui::Rect::from_center_size(at(f.x, f.y), vec2(f.w, f.h) * scale);
        let line = Stroke::new(1.0 * scale.max(0.6), p.border.lerp_to_gamma(p.muted, 0.4));
        if dashed(k) {
            let dash = 4.0 * scale.max(0.5);
            let pts = [
                r.left_top(),
                r.right_top(),
                r.right_bottom(),
                r.left_bottom(),
                r.left_top(),
            ];
            painter.extend(egui::Shape::dashed_line(&pts, line, dash, dash));
            continue;
        }
        let fill = p.canvas.lerp_to_gamma(p.surface, 0.45);
        painter.rect(r, 6.0 * scale, fill, line, StrokeKind::Inside);
        let band = l.title_band.get(k).copied().unwrap_or(0.0) * scale;
        let clip = painter.with_clip_rect(r.intersect(painter.clip_rect()));
        diagram_text(
            &clip,
            &sg.title,
            font,
            pos2(r.left() + pad, r.top() + pad * 0.5 + band / 2.0),
            Align2::LEFT_CENTER,
            body(p),
            None,
        );
    }
}

/// Note colours shared by sequence, state and class diagrams.
fn note_style(p: &Palette, scale: f32) -> (Color32, Stroke) {
    (
        p.surface.lerp_to_gamma(p.warning, 0.18),
        Stroke::new(1.0 * scale.max(0.6), p.warning.lerp_to_gamma(p.border, 0.5)),
    )
}

/// A flowchart, or a state diagram when `state` gives the node kinds and
/// which frames are concurrent regions.
fn draw_diagram(
    ui: &mut egui::Ui,
    fc: &text3_markdown::mermaid::Flowchart,
    l: &text3_markdown::mermaid::Layout,
    state: Option<(&[text3_markdown::mermaid::state::Kind], &[bool])>,
    size: f32,
    st: &Style<'_>,
) {
    use egui::{Align2, Pos2, Shape as S, StrokeKind, pos2, vec2};
    use text3_markdown::mermaid::{Shape, Stroke as Line};
    let p = st.p;
    let Some((painter, origin, scale)) = diagram_canvas(ui, l.width, l.height, size, p) else {
        return;
    };
    let at = |x: f32, y: f32| pos2(origin.x + x * scale, origin.y + y * scale);
    let font = diagram_font((size * scale).max(4.0));
    let label = |text: &str, centre: Pos2, color: Color32, bg: Option<Color32>| {
        diagram_text(
            &painter,
            text,
            &font,
            centre,
            Align2::CENTER_CENTER,
            color,
            bg,
        );
    };
    use text3_markdown::mermaid::state::Kind;
    let pad = text3_markdown::mermaid::Spacing::for_font(size).pad * scale;
    let regions = state.map_or(&[][..], |s| s.1);
    let dashed = |k: usize| regions.get(k).copied().unwrap_or(false);
    draw_frames(&painter, fc, l, &dashed, &at, scale, &font, pad, p);
    let edge_color = p.text.lerp_to_gamma(p.muted, 0.5);
    // Edges under nodes.
    for (e, path) in fc.edges.iter().zip(&l.edges) {
        if e.stroke == Line::Invisible || path.points.len() < 2 {
            continue;
        }
        let pts: Vec<Pos2> = path.points.iter().map(|&(x, y)| at(x, y)).collect();
        let width = if e.stroke == Line::Thick { 2.6 } else { 1.3 };
        let stroke = Stroke::new(width * scale.max(0.6), edge_color);
        if e.stroke == Line::Dotted {
            let dash = 4.0 * scale.max(0.5);
            painter.extend(S::dashed_line(&pts, stroke, dash, dash));
        } else {
            painter.add(S::line(pts.clone(), stroke));
        }
        let k = pts.len() - 1;
        link_head(
            &painter,
            e.head,
            pts[k],
            pts[k - 1],
            edge_color,
            scale,
            width,
        );
        link_head(&painter, e.tail, pts[0], pts[1], edge_color, scale, width);
    }
    let (note_fill, note_stroke) = note_style(p, scale);
    for (i, (node, b)) in fc.nodes.iter().zip(&l.nodes).enumerate() {
        let c = at(b.x, b.y);
        let half = vec2(b.w, b.h) * scale / 2.0;
        let r = egui::Rect::from_center_size(c, half * 2.0);
        let stroke = Stroke::new(1.3 * scale.max(0.6), p.accent);
        let kind = state.and_then(|s| s.0.get(i).copied());
        match kind {
            Some(Kind::Start) => {
                painter.circle_filled(c, half.x.min(half.y), p.text);
                continue;
            }
            Some(Kind::End) => {
                let outer = half.x.min(half.y);
                painter.circle_stroke(c, outer, Stroke::new(1.4 * scale.max(0.6), p.text));
                painter.circle_filled(c, outer * 0.6, p.text);
                continue;
            }
            Some(Kind::Fork | Kind::Join) => {
                painter.rect_filled(r, 1.5 * scale, p.text);
                continue;
            }
            Some(Kind::Note) => {
                painter.rect(r, 2.0, note_fill, note_stroke, StrokeKind::Inside);
                label(&node.label, c, p.text, None);
                continue;
            }
            _ => {}
        }
        let poly = |pts: Vec<Pos2>| {
            painter.add(S::convex_polygon(pts, p.surface, stroke));
        };
        // Slant inset for hexagons, parallelograms and trapezoids.
        let i = r.height() / 2.0;
        let (lt, rt, lb, rb) = (
            r.left_top(),
            r.right_top(),
            r.left_bottom(),
            r.right_bottom(),
        );
        let dx = vec2(i, 0.0);
        match node.shape {
            Shape::Rect => {
                painter.rect(r, 2.0, p.surface, stroke, StrokeKind::Inside);
            }
            Shape::Round => {
                painter.rect(r, 7.0 * scale, p.surface, stroke, StrokeKind::Inside);
            }
            Shape::Stadium => {
                painter.rect(r, r.height() / 2.0, p.surface, stroke, StrokeKind::Inside);
            }
            Shape::Circle => {
                painter.circle(c, half.x.min(half.y), p.surface, stroke);
            }
            Shape::DoubleCircle => {
                let outer = half.x.min(half.y);
                painter.circle(c, outer, p.surface, stroke);
                painter.circle_stroke(c, outer - 3.5 * scale.max(0.5), stroke);
            }
            Shape::Diamond => poly(vec![
                c - vec2(0.0, half.y),
                c + vec2(half.x, 0.0),
                c + vec2(0.0, half.y),
                c - vec2(half.x, 0.0),
            ]),
            Shape::Hexagon => poly(vec![
                lt + dx,
                rt - dx,
                pos2(r.right(), c.y),
                rb - dx,
                lb + dx,
                pos2(r.left(), c.y),
            ]),
            Shape::Parallelogram => poly(vec![lt + dx, rt, rb - dx, lb]),
            Shape::ParallelogramAlt => poly(vec![lt, rt - dx, rb, lb + dx]),
            Shape::Trapezoid => poly(vec![lt + dx, rt - dx, rb, lb]),
            Shape::TrapezoidAlt => poly(vec![lt, rt, rb - dx, lb + dx]),
            Shape::Cylinder => {
                // Body with elliptical lids h/6 high (the layout adds h/2).
                let ry = r.height() / 6.0;
                let rx = r.width() / 2.0;
                let ellipse = |cy: f32, from: f32, to: f32| -> Vec<Pos2> {
                    (0..=16)
                        .map(|k| {
                            let t = from + (to - from) * k as f32 / 16.0;
                            pos2(c.x + rx * t.cos(), cy + ry * t.sin())
                        })
                        .collect()
                };
                let pi = std::f32::consts::PI;
                let (top, bottom) = (r.top() + ry, r.bottom() - ry);
                // Left side down, front of the bottom lid, right side up,
                // back of the top lid.
                let mut pts = vec![pos2(r.left(), top)];
                pts.extend(ellipse(bottom, pi, 0.0));
                pts.extend(ellipse(top, 0.0, -pi).into_iter().skip(1));
                pts.pop();
                poly(pts);
                painter.add(S::line(ellipse(top, 0.0, pi), stroke));
            }
        }
        label(&node.label, c, p.text, None);
    }
    // Edge labels on top, on the canvas colour so lines do not cross text.
    for (e, path) in fc.edges.iter().zip(&l.edges) {
        if let (Some(text), Some((x, y))) = (&e.label, path.label_at)
            && e.stroke != Line::Invisible
        {
            label(text, at(x, y), body(p), Some(p.canvas));
        }
    }
}

/// Class relationship end at `tip`, coming from `from`: open arrow,
/// hollow triangle, or filled or hollow diamond.
fn class_end(
    painter: &egui::Painter,
    end: text3_markdown::mermaid::class::End,
    tip: egui::Pos2,
    from: egui::Pos2,
    color: Color32,
    hollow: Color32,
    scale: f32,
) {
    use text3_markdown::mermaid::class::End;
    let dir = (tip - from).normalized();
    let len = 11.0 * scale.max(0.5);
    let side = dir.rot90() * len * 0.45;
    let stroke = Stroke::new(1.3 * scale.max(0.6), color);
    match end {
        End::None => {}
        End::Arrow => {
            let base = tip - dir * len * 0.8;
            painter.add(egui::Shape::line(
                vec![base + side, tip, base - side],
                stroke,
            ));
        }
        End::Triangle => {
            let base = tip - dir * len;
            painter.add(egui::Shape::convex_polygon(
                vec![tip, base + side, base - side],
                hollow,
                stroke,
            ));
        }
        End::Diamond | End::DiamondOpen => {
            let mid = tip - dir * len * 0.65;
            let side = side * 0.85;
            let fill = if end == End::Diamond { color } else { hollow };
            painter.add(egui::Shape::convex_polygon(
                vec![tip, mid + side, tip - dir * len * 1.3, mid - side],
                fill,
                stroke,
            ));
        }
    }
}

/// The legend text of each slice: "Label 42%" or with `showData`
/// "Label 42% (1,234)"; integer values get the locale's digit grouping.
fn pie_rows(pie: &text3_markdown::mermaid::pie::Pie, st: &Style<'_>) -> Vec<String> {
    let thousand = (st.untranslated)("number-thousand");
    let sep = thousand
        .strip_prefix('1')
        .and_then(|t| t.strip_suffix("000"))
        .unwrap_or(",")
        .to_owned();
    let value = |written: &str| match written.parse::<u64>() {
        Ok(n) => text3_i18n::group_digits(n, &sep),
        Err(_) => written.to_owned(),
    };
    text3_markdown::mermaid::pie::percents(pie)
        .into_iter()
        .zip(&pie.slices)
        .map(|(p, (label, _, written))| {
            let pct = p.map_or_else(|| "<1%".to_owned(), |p| format!("{p}%"));
            if pie.show_data {
                format!("{label} {pct} ({})", value(written))
            } else {
                format!("{label} {pct}")
            }
        })
        .collect()
}

fn pie_summary(pie: &text3_markdown::mermaid::pie::Pie, st: &Style<'_>) -> String {
    let list = pie_rows(pie, st).join(", ");
    match &pie.title {
        Some(t) => (st.format)(
            "a11y-mermaid-pie",
            &[("title", t.clone().into()), ("list", list.into())],
        ),
        None => (st.format)("a11y-mermaid-pie-untitled", &[("list", list.into())]),
    }
}

/// Slice colours: the theme's syntax colours that reach 3:1 on the canvas,
/// each once, in a fixed order (colour is never the only cue: the legend
/// follows the slices clockwise from 12 o'clock).
fn pie_colours(p: &Palette) -> Vec<Color32> {
    let s = &p.syntax;
    let mut out: Vec<Color32> = Vec::new();
    for c in [
        s.keyword,
        s.string,
        s.function,
        s.number,
        s.type_,
        s.attribute,
        s.escape,
        s.comment,
        s.tag,
    ] {
        if crate::dialogbuttons::contrast(c, p.canvas) >= 3.0 && !out.contains(&c) {
            out.push(c);
        }
    }
    if out.is_empty() {
        out.push(p.text);
    }
    out.truncate(8);
    out
}

/// A Mermaid pie chart: title, pie and legend (beside it, or below when
/// the preview is narrow), and a note when slices were left out.
fn draw_pie(ui: &mut egui::Ui, pie: &text3_markdown::mermaid::pie::Pie, size: f32, st: &Style<'_>) {
    use egui::{Align2, pos2, vec2};
    let p = st.p;
    let font = FontId::proportional(size);
    let rows = pie_rows(pie, st);
    let colours = pie_colours(p);
    let margin = 12.0;
    let swatch = 12.0;
    let row_h = size * 1.5;
    let legend_w = rows
        .iter()
        .map(|r| {
            ui.fonts_mut(|f| {
                f.layout_no_wrap(r.clone(), font.clone(), p.text)
                    .rect
                    .width()
            })
        })
        .fold(0.0_f32, f32::max)
        + swatch
        + 8.0;
    let legend_h = rows.len() as f32 * row_h;
    let title_h = if pie.title.is_some() { size * 1.8 } else { 0.0 };
    let note = pie
        .ignored
        .then(|| (st.untranslated)("preview-mermaid-pie-ignored"));
    let note_h = if note.is_some() { size * 1.6 } else { 0.0 };
    let avail = ui.available_width().max(1.0);
    let beside = avail - legend_w - 3.0 * margin >= 160.0;
    let diameter = if beside {
        (avail - legend_w - 3.0 * margin).min(360.0)
    } else {
        (avail - 2.0 * margin).clamp(40.0, 360.0)
    };
    let body_h = if beside {
        diameter.max(legend_h)
    } else {
        diameter + margin + legend_h
    };
    let h = title_h + body_h + note_h + 2.0 * margin;
    let (rect, _) = ui.allocate_exact_size(vec2(avail, h), Sense::hover());
    if !ui.is_rect_visible(rect) {
        return;
    }
    let painter = ui.painter_at(rect);
    painter.rect(
        rect,
        4.0,
        p.canvas,
        Stroke::new(1.0, p.border),
        egui::StrokeKind::Inside,
    );
    let mut y = rect.top() + margin;
    if let Some(t) = &pie.title {
        let strong = FontId::new(size * 1.05, egui::FontFamily::Proportional);
        diagram_text(
            &painter,
            t,
            &strong,
            pos2(rect.center().x, y),
            Align2::CENTER_TOP,
            p.text,
            None,
        );
        y += title_h;
    }
    let total: f64 = pie.total();
    let content_w = if beside {
        diameter + margin + legend_w
    } else {
        diameter
    };
    let left = rect.left() + (rect.width() - content_w).max(0.0) / 2.0;
    let r = diameter / 2.0;
    let centre = pos2(left + r, y + r);
    let n = pie.slices.len();
    let mut angle = -std::f32::consts::FRAC_PI_2;
    let mut edges = Vec::with_capacity(n);
    for (k, (_, v, _)) in pie.slices.iter().enumerate() {
        let sweep = (*v / total) as f32 * std::f32::consts::TAU;
        let steps = ((sweep / std::f32::consts::TAU) * 96.0).ceil().max(2.0) as usize;
        let mut pts = vec![centre];
        for i in 0..=steps {
            let a = angle + sweep * i as f32 / steps as f32;
            pts.push(centre + vec2(a.cos(), a.sin()) * r);
        }
        let c = colours[k % colours.len()];
        // A fan of triangles: convex for any slice up to half the pie,
        // drawn as a mesh so larger slices fill correctly too.
        let mut mesh = egui::Mesh::default();
        for pt in &pts {
            mesh.colored_vertex(*pt, c);
        }
        for i in 1..pts.len() - 1 {
            mesh.add_triangle(0, i as u32, i as u32 + 1);
        }
        painter.add(egui::Shape::mesh(mesh));
        edges.push(angle);
        angle += sweep;
    }
    if n > 1 {
        let w = if n > colours.len() { 2.0 } else { 1.0 };
        for a in edges {
            painter.line_segment(
                [centre, centre + vec2(a.cos(), a.sin()) * r],
                Stroke::new(w, p.canvas),
            );
        }
    }
    let (lx, ly) = if beside {
        (
            left + diameter + margin,
            y + (diameter - legend_h).max(0.0) / 2.0,
        )
    } else {
        (
            rect.left() + (rect.width() - legend_w).max(0.0) / 2.0,
            y + diameter + margin,
        )
    };
    for (k, row) in rows.iter().enumerate() {
        let ry = ly + k as f32 * row_h;
        let sw =
            egui::Rect::from_min_size(pos2(lx, ry + (row_h - swatch) / 2.0), vec2(swatch, swatch));
        painter.rect_filled(sw, 2.0, colours[k % colours.len()]);
        diagram_text(
            &painter,
            row,
            &font,
            pos2(lx + swatch + 8.0, ry + row_h / 2.0),
            Align2::LEFT_CENTER,
            p.text,
            None,
        );
    }
    if let Some(note) = note {
        diagram_text(
            &painter,
            &note,
            &font,
            pos2(rect.center().x, rect.bottom() - margin),
            Align2::CENTER_BOTTOM,
            p.muted,
            None,
        );
    }
}

/// A Mermaid user journey: a 1–5 score scale with the journey line above
/// task cards grouped by section (a thin coloured band per section).
fn draw_journey(
    ui: &mut egui::Ui,
    j: &text3_markdown::mermaid::journey::Journey,
    size: f32,
    st: &Style<'_>,
) {
    use egui::{Align2, vec2};
    let p = st.p;
    let colours = pie_colours(p);
    let font = FontId::proportional(size);
    let small = FontId::proportional((size * 0.85).round());
    // Layout units (scaled down to fit, never up).
    let card_w = size * 6.5;
    let card_h = size * 5.2;
    let gap = size * 0.8;
    let label_w = size * 2.0;
    let title_h = if j.title.is_some() { size * 2.0 } else { 0.0 };
    let scale_h = size * 6.0;
    let band_h = size * 2.2;
    let n = j.tasks().max(1) as f32;
    let w = label_w + n * (card_w + gap);
    let h = title_h + scale_h + band_h + card_h + size;
    let margin = 12.0;
    let Some((painter, origin, scale)) = diagram_canvas(ui, w, h, margin, p) else {
        return;
    };
    let at = |x: f32, y: f32| origin + vec2(x, y) * scale;
    let fs = |f: &FontId| FontId::new((f.size * scale).max(6.0), f.family.clone());
    let mut y = 0.0;
    if let Some(t) = &j.title {
        diagram_text(
            &painter,
            t,
            &fs(&font),
            at(w / 2.0, 0.0),
            Align2::CENTER_TOP,
            p.text,
            None,
        );
        y += title_h;
    }
    // Scale: five gridlines, 5 at the top.
    let level_y = |score: u8| y + scale_h * (5 - score) as f32 / 4.0 * 0.85 + size * 0.4;
    for s in 1..=5u8 {
        let gy = level_y(s);
        painter.line_segment(
            [at(label_w, gy), at(w, gy)],
            Stroke::new(1.0, p.muted.gamma_multiply(0.4)),
        );
        diagram_text(
            &painter,
            &s.to_string(),
            &fs(&small),
            at(label_w - size * 0.4, gy),
            Align2::RIGHT_CENTER,
            p.muted,
            None,
        );
    }
    let cards_y = y + scale_h + band_h;
    let mut points = Vec::new();
    let mut k = 0usize;
    for (si, sec) in j.sections.iter().enumerate() {
        let x0 = label_w + k as f32 * (card_w + gap);
        let x1 = x0 + sec.tasks.len() as f32 * (card_w + gap) - gap;
        let band = egui::Rect::from_min_max(
            at(x0, y + scale_h),
            at(x1, y + scale_h + 4.0 / scale.max(0.01)),
        );
        painter.rect_filled(band, 0.0, colours[si % colours.len()]);
        if !sec.name.is_empty() {
            diagram_text(
                &painter,
                &sec.name,
                &fs(&font),
                at(x0, y + scale_h + size * 0.5),
                Align2::LEFT_TOP,
                p.text,
                None,
            );
        }
        for t in &sec.tasks {
            let cx = label_w + k as f32 * (card_w + gap);
            let r = egui::Rect::from_min_size(at(cx, cards_y), vec2(card_w, card_h) * scale);
            painter.rect(
                r,
                4.0 * scale,
                p.surface,
                Stroke::new(1.0, p.border),
                egui::StrokeKind::Inside,
            );
            let mut job =
                LayoutJob::simple(t.name.clone(), fs(&font), p.text, (card_w - size) * scale);
            job.wrap.max_rows = 2;
            let g = painter.layout_job(job);
            let text_at = at(cx + size * 0.5, cards_y + size * 0.4);
            painter.galley(text_at, g, p.text);
            let score = (st.format)(
                "preview-mermaid-journey-score",
                &[("score", i64::from(t.score).into())],
            );
            diagram_text(
                &painter,
                &score,
                &fs(&small),
                at(cx + size * 0.5, cards_y + size * 3.0),
                Align2::LEFT_TOP,
                p.text,
                None,
            );
            if !t.actors.is_empty() {
                let mut actors = t.actors.join(", ");
                if actors.chars().count() > 24 {
                    actors = format!("{}…", actors.chars().take(23).collect::<String>());
                }
                diagram_text(
                    &painter,
                    &actors,
                    &fs(&small),
                    at(cx + size * 0.5, cards_y + size * 4.1),
                    Align2::LEFT_TOP,
                    p.muted,
                    None,
                );
            }
            points.push(at(cx + card_w / 2.0, level_y(t.score)));
            k += 1;
        }
    }
    if points.len() > 1 {
        painter.add(egui::Shape::line(
            points.clone(),
            Stroke::new(1.3 * scale.max(0.6) * 1.5, p.accent),
        ));
    }
    for pt in points {
        painter.circle(
            pt,
            4.5 * scale.max(0.6),
            p.accent,
            Stroke::new(1.5, p.canvas),
        );
    }
}

/// What a screen reader hears for a timeline, mind map or quadrant chart:
/// message id and arguments (`None` for other diagrams).
fn chart_args(d: &Laid) -> Option<(&'static str, Vec<(&'static str, FluentValue<'static>)>)> {
    let n = |k: usize| FluentValue::from(k as i64);
    Some(match d {
        Laid::Timeline(t) => {
            let mut args = vec![("periods", n(t.periods())), ("events", n(t.events()))];
            match &t.title {
                Some(title) => {
                    args.push(("title", title.clone().into()));
                    ("a11y-mermaid-timeline", args)
                }
                None => ("a11y-mermaid-timeline-untitled", args),
            }
        }
        Laid::Mindmap(m, _) => (
            "a11y-mermaid-mindmap",
            vec![
                ("root", m.nodes[0].text.clone().into()),
                ("ideas", n(m.nodes.len() - 1)),
            ],
        ),
        Laid::Quadrant(q) => {
            let list = if q.points.is_empty() {
                "0".to_owned()
            } else {
                q.points
                    .iter()
                    .map(|pt| format!("{} ({}, {})", pt.name, pt.x, pt.y))
                    .collect::<Vec<_>>()
                    .join(", ")
            };
            let mut args = vec![("list", list.into())];
            match &q.title {
                Some(title) => {
                    args.push(("title", title.clone().into()));
                    ("a11y-mermaid-quadrant", args)
                }
                None => ("a11y-mermaid-quadrant-untitled", args),
            }
        }
        _ => return None,
    })
}

/// A mind map label as drawn: at most 40 characters.
fn mind_label(s: &str) -> String {
    if s.chars().count() <= 40 {
        s.to_owned()
    } else {
        format!("{}…", s.chars().take(39).collect::<String>().trim_end())
    }
}

/// Node sizes from the label (circles are as wide as they are tall).
fn mind_layout(
    m: &text3_markdown::mermaid::mindmap::Mindmap,
    size: f32,
    measure: &mut dyn FnMut(&str) -> (f32, f32),
) -> text3_markdown::mermaid::mindmap::MindLayout {
    use text3_markdown::mermaid::mindmap::{self, Shape};
    let mut node_size = |nd: &mindmap::Node| {
        let (w, h) = measure(&mind_label(&nd.text));
        match nd.shape {
            Shape::Circle => {
                let d = (w + size).max(h + size);
                (d, d)
            }
            Shape::Hexagon => (w + size * 2.4, h + size * 0.9),
            _ => (w + size * 1.6, h + size * 0.9),
        }
    };
    mindmap::layout(m, &mut node_size, size * 2.5, size * 0.7)
}

/// Point colour in a quadrant chart: the accent where it reaches 3:1 on
/// both quadrant fills, else the text colour.
fn quadrant_point(p: &Palette) -> Color32 {
    let ok = |c| {
        crate::dialogbuttons::contrast(c, p.canvas) >= 3.0
            && crate::dialogbuttons::contrast(c, p.surface) >= 3.0
    };
    if ok(p.accent) { p.accent } else { p.text }
}

/// Quadrant label colour on `bg`: muted where it reaches 4.5:1 (small
/// text), else the text colour.
fn quadrant_label(p: &Palette, bg: Color32) -> Color32 {
    if crate::dialogbuttons::contrast(p.muted, bg) >= 4.5 {
        p.muted
    } else {
        p.text
    }
}

/// A Mermaid timeline: periods as chips on one axis, their events as
/// cards below, sections as a coloured band with their name above.
fn draw_timeline(
    ui: &mut egui::Ui,
    t: &text3_markdown::mermaid::timeline::Timeline,
    size: f32,
    st: &Style<'_>,
) {
    use egui::{Align2, vec2};
    let p = st.p;
    let colours = pie_colours(p);
    let font = FontId::proportional(size);
    let card_w = size * 7.5;
    let gap = size * 0.8;
    let chip_h = size * 2.0;
    let event_h = size * 3.0;
    let event_gap = size * 0.5;
    let title_h = if t.title.is_some() { size * 2.0 } else { 0.0 };
    let band_h = if t.has_sections() { size * 2.2 } else { 0.0 };
    let most = t
        .sections
        .iter()
        .flat_map(|s| &s.periods)
        .map(|p| p.events.len())
        .max()
        .unwrap_or(0) as f32;
    let n = t.periods().max(1) as f32;
    let w = n * (card_w + gap) - gap;
    let h = title_h + band_h + chip_h + size + most * (event_h + event_gap);
    let margin = 12.0;
    let Some((painter, origin, scale)) = diagram_canvas(ui, w, h, margin, p) else {
        return;
    };
    let at = |x: f32, y: f32| origin + vec2(x, y) * scale;
    let fs = |f: &FontId| FontId::new((f.size * scale).max(6.0), f.family.clone());
    if let Some(title) = &t.title {
        diagram_text(
            &painter,
            title,
            &fs(&font),
            at(w / 2.0, 0.0),
            Align2::CENTER_TOP,
            p.text,
            None,
        );
    }
    let chips_y = title_h + band_h;
    // The axis behind the chips.
    painter.line_segment(
        [
            at(0.0, chips_y + chip_h / 2.0),
            at(w, chips_y + chip_h / 2.0),
        ],
        Stroke::new(1.5 * scale.max(0.6), p.border),
    );
    let wrapped = |text: &str, width: f32, rows: usize| {
        let mut job = LayoutJob::simple(text.to_owned(), fs(&font), p.text, width * scale);
        job.wrap.max_rows = rows;
        // A single long word is cut too (it ends in "…").
        job.wrap.break_anywhere = rows == 1;
        painter.layout_job(job)
    };
    // Cut text shows its full wording on hover (like Gantt task names).
    let mut hovers = 0usize;
    let mut hover = |ui: &egui::Ui, rect: egui::Rect, text: &str| {
        let id = ui.scope_id().with(("timeline-cut", hovers));
        hovers += 1;
        ui.interact(rect, id, Sense::hover()).on_hover_text(text);
    };
    let stroke = Stroke::new(1.5 * scale.max(0.6), p.border);
    let mut k = 0usize;
    for (si, sec) in t.sections.iter().enumerate() {
        let colour = colours[si % colours.len()];
        let x0 = k as f32 * (card_w + gap);
        if !sec.name.is_empty() {
            let x1 = x0 + sec.periods.len() as f32 * (card_w + gap) - gap;
            let band =
                egui::Rect::from_min_max(at(x0, title_h), at(x1, title_h + 4.0 / scale.max(0.01)));
            painter.rect_filled(band, 0.0, colour);
            // One row over the section's periods, ending in "…".
            let g = wrapped(&sec.name, x1 - x0, 1);
            let rect = egui::Rect::from_min_size(at(x0, title_h + size * 0.5), g.rect.size());
            let cut = g.elided;
            painter.galley(rect.min - g.rect.min.to_vec2(), g, p.text);
            if cut {
                hover(ui, rect, &sec.name);
            }
        }
        for period in &sec.periods {
            let cx = k as f32 * (card_w + gap);
            let chip = egui::Rect::from_min_size(at(cx, chips_y), vec2(card_w, chip_h) * scale);
            painter.rect(
                chip,
                chip_h / 2.0 * scale,
                p.surface,
                Stroke::new(1.5 * scale.max(0.6), colour),
                egui::StrokeKind::Inside,
            );
            let g = wrapped(&period.name, card_w - size, 1);
            let cut = g.elided;
            painter.galley(
                chip.center() - g.rect.size() / 2.0 - g.rect.min.to_vec2(),
                g,
                p.text,
            );
            if cut {
                hover(ui, chip, &period.name);
            }
            let mut y = chips_y + chip_h + size;
            if !period.events.is_empty() {
                let last = y + (period.events.len() as f32 - 1.0) * (event_h + event_gap);
                painter.line_segment(
                    [
                        at(cx + card_w / 2.0, chips_y + chip_h),
                        at(cx + card_w / 2.0, last),
                    ],
                    stroke,
                );
            }
            for ev in &period.events {
                let r = egui::Rect::from_min_size(at(cx, y), vec2(card_w, event_h) * scale);
                painter.rect(r, 4.0 * scale, p.surface, stroke, egui::StrokeKind::Inside);
                // One or two rows, centred vertically in the card.
                let g = wrapped(ev, card_w - size, 2);
                let cut = g.elided;
                let top = r.center().y - g.rect.height() / 2.0;
                painter.galley(
                    egui::pos2(at(cx + size * 0.5, y).x, top) - g.rect.min.to_vec2(),
                    g,
                    p.text,
                );
                if cut {
                    hover(ui, r, ev);
                }
                y += event_h + event_gap;
            }
            k += 1;
        }
    }
}

/// A Mermaid mind map: the root in the middle, each first-level branch in
/// a colour of its own (lines and borders; the labels carry the meaning).
/// With more branches than the theme has accent colours (up to 8) the
/// colours repeat: they are decoration only. Labels cut to 40 characters
/// show the full text on hover.
fn draw_mindmap(
    ui: &mut egui::Ui,
    m: &text3_markdown::mermaid::mindmap::Mindmap,
    l: &text3_markdown::mermaid::mindmap::MindLayout,
    size: f32,
    st: &Style<'_>,
) {
    use egui::{Align2, pos2, vec2};
    use text3_markdown::mermaid::mindmap::Shape;
    let p = st.p;
    let colours = pie_colours(p);
    let margin = 12.0;
    let Some((painter, origin, scale)) = diagram_canvas(ui, l.width, l.height, margin, p) else {
        return;
    };
    let at = |x: f32, y: f32| origin + vec2(x, y) * scale;
    let font = FontId::proportional((size * scale).max(6.0));
    let first: Vec<usize> = m.children(0).collect();
    let colour_of = |n: usize| match m.branch(n) {
        Some(b) => colours[first.iter().position(|&f| f == b).unwrap_or(0) % colours.len()],
        None => p.accent,
    };
    // Links first, under the nodes: from the parent's side to the child's.
    for (i, nd) in m.nodes.iter().enumerate() {
        let Some(par) = nd.parent else { continue };
        let (px, py, pw, _) = l.boxes[par];
        let (cx, cy, cw, _) = l.boxes[i];
        let dir = if cx >= px { 1.0 } else { -1.0 };
        let a = at(px + dir * pw / 2.0, py);
        let b = at(cx - dir * cw / 2.0, cy);
        let mid = (b.x - a.x) / 2.0;
        painter.add(egui::epaint::CubicBezierShape::from_points_stroke(
            [a, pos2(a.x + mid, a.y), pos2(b.x - mid, b.y), b],
            false,
            Color32::TRANSPARENT,
            Stroke::new(2.0 * scale.max(0.6), colour_of(i)),
        ));
    }
    for (i, nd) in m.nodes.iter().enumerate() {
        let (x, y, w, h) = l.boxes[i];
        let r = egui::Rect::from_center_size(at(x, y), vec2(w, h) * scale);
        let width = if i == 0 { 2.5 } else { 1.5 } * scale.max(0.6);
        let stroke = Stroke::new(width, colour_of(i));
        match nd.shape {
            Shape::Circle => {
                painter.circle(r.center(), r.width() / 2.0, p.surface, stroke);
            }
            Shape::Hexagon => {
                let k = (h / 2.0 * scale).min(r.width() / 4.0);
                let pts = vec![
                    pos2(r.left() + k, r.top()),
                    pos2(r.right() - k, r.top()),
                    pos2(r.right(), r.center().y),
                    pos2(r.right() - k, r.bottom()),
                    pos2(r.left() + k, r.bottom()),
                    pos2(r.left(), r.center().y),
                ];
                painter.add(egui::Shape::convex_polygon(pts, p.surface, stroke));
            }
            Shape::Square => {
                painter.rect(r, 0.0, p.surface, stroke, egui::StrokeKind::Inside);
            }
            Shape::Rounded | Shape::Default => {
                painter.rect(
                    r,
                    (h / 2.0 * scale).min(8.0 * scale.max(0.6)),
                    p.surface,
                    stroke,
                    egui::StrokeKind::Inside,
                );
            }
        }
        let label = mind_label(&nd.text);
        diagram_text(
            &painter,
            &label,
            &font,
            r.center(),
            Align2::CENTER_CENTER,
            p.text,
            None,
        );
        if label != nd.text {
            let id = ui.scope_id().with(("mindmap-cut", i));
            ui.interact(r, id, Sense::hover()).on_hover_text(&nd.text);
        }
    }
}

/// A Mermaid quadrant chart: a square plot, quadrant labels in each
/// quarter, axis labels along the bottom and left edges, labelled points.
fn draw_quadrant(
    ui: &mut egui::Ui,
    q: &text3_markdown::mermaid::quadrant::Quadrant,
    size: f32,
    st: &Style<'_>,
) {
    use egui::{Align2, vec2};
    let p = st.p;
    let font = FontId::proportional(size);
    let small = FontId::proportional((size * 0.85).round());
    let side = size * 22.0;
    let axis = size * 2.0;
    let title_h = if q.title.is_some() { size * 2.0 } else { 0.0 };
    let w = axis + side;
    let h = title_h + side + axis;
    let margin = 12.0;
    let Some((painter, origin, scale)) = diagram_canvas(ui, w, h, margin, p) else {
        return;
    };
    let at = |x: f32, y: f32| origin + vec2(x, y) * scale;
    let fs = |f: &FontId| FontId::new((f.size * scale).max(6.0), f.family.clone());
    if let Some(title) = &q.title {
        diagram_text(
            &painter,
            title,
            &fs(&font),
            at(w / 2.0, 0.0),
            Align2::CENTER_TOP,
            p.text,
            None,
        );
    }
    let (x0, y0) = (axis, title_h);
    let half = side / 2.0;
    // Mermaid's numbering: 1 top right, 2 top left, 3 bottom left,
    // 4 bottom right. 1 and 3 on the surface colour, 2 and 4 on the canvas.
    let quads = [
        (x0 + half, y0, p.surface),
        (x0, y0, p.canvas),
        (x0, y0 + half, p.surface),
        (x0 + half, y0 + half, p.canvas),
    ];
    for (k, &(qx, qy, fill)) in quads.iter().enumerate() {
        let r = egui::Rect::from_min_size(at(qx, qy), vec2(half, half) * scale);
        painter.rect_filled(r, 0.0, fill);
        if !q.quadrants[k].is_empty() {
            let colour = quadrant_label(p, fill);
            let mut job = LayoutJob::simple(
                q.quadrants[k].clone(),
                fs(&small),
                colour,
                (half - size) * scale,
            );
            job.wrap.max_rows = 2;
            let g = painter.layout_job(job);
            let top = at(qx + half / 2.0, qy + size * 0.6);
            painter.galley(top - vec2(g.rect.width() / 2.0, 0.0), g, colour);
        }
    }
    let plot = egui::Rect::from_min_size(at(x0, y0), vec2(side, side) * scale);
    let line = Stroke::new(1.0, p.border);
    painter.rect_stroke(plot, 0.0, line, egui::StrokeKind::Inside);
    painter.line_segment([at(x0 + half, y0), at(x0 + half, y0 + side)], line);
    painter.line_segment([at(x0, y0 + half), at(x0 + side, y0 + half)], line);
    // Axis labels: the low end at the start, the high end at the end.
    let below = y0 + side + size * 0.5;
    for (text, x) in [
        (&q.x_axis.0, x0 + half / 2.0),
        (&q.x_axis.1, x0 + half * 1.5),
    ] {
        if !text.is_empty() {
            diagram_text(
                &painter,
                text,
                &fs(&small),
                at(x, below),
                Align2::CENTER_TOP,
                p.text,
                None,
            );
        }
    }
    for (text, y) in [
        (&q.y_axis.0, y0 + half * 1.5),
        (&q.y_axis.1, y0 + half / 2.0),
    ] {
        if text.is_empty() {
            continue;
        }
        // Read bottom to top, centred on its half of the left edge.
        let g = painter.layout_no_wrap(text.clone(), fs(&small), p.text);
        let centre = at(axis / 2.0, y);
        let start = centre + vec2(-g.rect.height() / 2.0, g.rect.width() / 2.0);
        painter.add(
            egui::epaint::TextShape::new(start, g, p.text).with_angle(-std::f32::consts::FRAC_PI_2),
        );
    }
    let dot = quadrant_point(p);
    let r = 5.0 * scale.max(0.6);
    let centres: Vec<egui::Pos2> = q
        .points
        .iter()
        .map(|pt| at(x0 + pt.x * side, y0 + (1.0 - pt.y) * side))
        .collect();
    for &c in &centres {
        painter.circle(c, r, dot, Stroke::new(1.5, p.canvas));
    }
    // Labels: right of the point, else left, above or below, whichever
    // first stays clear of the labels and points placed so far.
    let mut taken: Vec<egui::Rect> = centres
        .iter()
        .map(|&c| egui::Rect::from_center_size(c, vec2(2.0 * r, 2.0 * r)))
        .collect();
    for (pt, &c) in q.points.iter().zip(&centres) {
        let size = painter
            .layout_no_wrap(pt.name.clone(), fs(&small), p.text)
            .rect
            .size()
            + vec2(4.0, 4.0);
        let gap = r + 4.0;
        let spots = [
            (c + vec2(gap, 0.0), Align2::LEFT_CENTER),
            (c - vec2(gap, 0.0), Align2::RIGHT_CENTER),
            (c - vec2(0.0, gap), Align2::CENTER_BOTTOM),
            (c + vec2(0.0, gap), Align2::CENTER_TOP),
        ];
        let rect_of = |(pos, align): (egui::Pos2, Align2)| align.anchor_size(pos, size);
        // `taken` includes this point's own dot, which no spot touches.
        let clear = |s: (egui::Pos2, Align2)| {
            let rect = rect_of(s);
            plot.contains_rect(rect) && !taken.iter().any(|t| t.intersects(rect))
        };
        // No clear spot: the first one inside the plot, else the right.
        let spot = spots
            .into_iter()
            .find(|&s| clear(s))
            .or_else(|| spots.into_iter().find(|&s| plot.contains_rect(rect_of(s))))
            .unwrap_or(spots[0]);
        taken.push(rect_of(spot));
        // The background of the point's own quadrant (1 and 3 surface).
        let bg = if (pt.x >= 0.5) == (pt.y >= 0.5) {
            p.surface
        } else {
            p.canvas
        };
        diagram_text(
            &painter,
            &pt.name,
            &fs(&small),
            spot.0,
            spot.1,
            p.text,
            Some(bg),
        );
    }
}

/// One end of an entity relationship at `tip` (the box edge), the line
/// coming from `from`: the most (bar for one, crow's foot for many) next to
/// the box, the least (circle for zero, bar for one) outside it.
fn er_end(
    painter: &egui::Painter,
    card: text3_markdown::mermaid::er::Card,
    tip: egui::Pos2,
    from: egui::Pos2,
    color: Color32,
    canvas: Color32,
    scale: f32,
) {
    let s = scale.max(0.5);
    let dir = (tip - from).normalized();
    let side = dir.rot90();
    let stroke = Stroke::new(1.5 * s, color);
    if card.many() {
        let root = tip - dir * 10.0 * s;
        for k in [-1.0, 0.0, 1.0] {
            painter.line_segment([root, tip + side * k * 5.0 * s], stroke);
        }
    } else {
        let c = tip - dir * 6.0 * s;
        painter.line_segment([c - side * 5.0 * s, c + side * 5.0 * s], stroke);
    }
    let c = tip - dir * 16.0 * s;
    if card.optional() {
        painter.circle(c, 3.5 * s, canvas, stroke);
    } else {
        painter.line_segment([c - side * 5.0 * s, c + side * 5.0 * s], stroke);
    }
}

/// A Mermaid entity relationship diagram: entity boxes with a type /
/// name / keys table, crow's-foot ends, labels on the canvas colour.
fn draw_er(
    ui: &mut egui::Ui,
    er: &text3_markdown::mermaid::er::ErDiagram,
    l: &text3_markdown::mermaid::class::ClassLayout,
    size: f32,
    st: &Style<'_>,
) {
    use egui::{Align2, Pos2, Shape as S, StrokeKind, pos2, vec2};
    let p = st.p;
    let base = &l.base;
    let Some((painter, origin, scale)) = diagram_canvas(ui, base.width, base.height, size, p)
    else {
        return;
    };
    let at = |x: f32, y: f32| pos2(origin.x + x * scale, origin.y + y * scale);
    let font = diagram_font((size * scale).max(4.0));
    let pad = text3_markdown::mermaid::Spacing::for_font(size).pad * scale;
    let edge_color = p.text.lerp_to_gamma(p.muted, 0.5);
    let dash = 4.0 * scale.max(0.5);
    let thin = Stroke::new(1.3 * scale.max(0.6), edge_color);
    for (r, path) in er.cd.relations.iter().zip(&base.edges) {
        if path.points.len() < 2 {
            continue;
        }
        let pts: Vec<Pos2> = path.points.iter().map(|&(x, y)| at(x, y)).collect();
        if r.dashed {
            painter.extend(S::dashed_line(&pts, thin, dash, dash));
        } else {
            painter.add(S::line(pts.clone(), thin));
        }
    }
    let stroke = Stroke::new(1.3 * scale.max(0.6), p.accent);
    for (((c, b), bx), attrs) in er
        .cd
        .classes
        .iter()
        .zip(&base.nodes)
        .zip(&l.boxes)
        .zip(&er.attributes)
    {
        let r = egui::Rect::from_center_size(at(b.x, b.y), vec2(b.w, b.h) * scale);
        painter.rect(r, 2.0, p.surface, stroke, StrokeKind::Inside);
        let y = r.top() + bx.header * scale;
        painter.line_segment([pos2(r.left(), y), pos2(r.right(), y)], stroke);
        let mut rows = bx.rows.iter().map(|y| r.top() + y * scale);
        if let Some(y) = rows.next() {
            diagram_text(
                &painter,
                &c.name,
                &font,
                pos2(r.center().x, y),
                Align2::CENTER_CENTER,
                p.text,
                None,
            );
        }
        // Three columns: type, name, keys (muted).
        let width = |t: &str| {
            painter
                .layout_no_wrap(t.to_owned(), font.clone(), p.text)
                .rect
                .width()
        };
        let ty_w = attrs.iter().map(|a| width(&a.ty)).fold(0.0, f32::max);
        let name_w = attrs.iter().map(|a| width(&a.name)).fold(0.0, f32::max);
        let gap = pad * 1.5;
        for a in attrs {
            let Some(y) = rows.next() else { break };
            let x = r.left() + pad;
            diagram_text(
                &painter,
                &a.ty,
                &font,
                pos2(x, y),
                Align2::LEFT_CENTER,
                body(p),
                None,
            );
            diagram_text(
                &painter,
                &a.name,
                &font,
                pos2(x + ty_w + gap, y),
                Align2::LEFT_CENTER,
                p.text,
                None,
            );
            if !a.keys.is_empty() {
                diagram_text(
                    &painter,
                    &a.keys,
                    &font,
                    pos2(x + ty_w + name_w + 2.0 * gap, y),
                    Align2::LEFT_CENTER,
                    p.muted,
                    None,
                );
            }
        }
    }
    // Ends over the boxes' edges, then labels on top.
    for ((path, (from_card, to_card)), _) in base.edges.iter().zip(&er.cards).zip(&er.cd.relations)
    {
        if path.points.len() < 2 {
            continue;
        }
        let pts: Vec<Pos2> = path.points.iter().map(|&(x, y)| at(x, y)).collect();
        let k = pts.len() - 1;
        er_end(
            &painter,
            *to_card,
            pts[k],
            pts[k - 1],
            edge_color,
            p.canvas,
            scale,
        );
        er_end(
            &painter, *from_card, pts[0], pts[1], edge_color, p.canvas, scale,
        );
    }
    for (r, path) in er.cd.relations.iter().zip(&base.edges) {
        if let (Some(t), Some((x, y))) = (&r.label, path.label_at) {
            diagram_text(
                &painter,
                t,
                &font,
                at(x, y),
                Align2::CENTER_CENTER,
                body(p),
                Some(p.canvas),
            );
        }
    }
}

/// The bar colours of a Gantt chart: (normal fill, normal outline, active
/// fill, done outline/hatch), all opaque; outlines reach 3:1 on the canvas.
fn gantt_colours(p: &Palette) -> (Color32, Color32, Color32, Color32) {
    let tint = p.accent.lerp_to_gamma(p.canvas, 0.6);
    (tint, p.text.lerp_to_gamma(p.muted, 0.5), p.accent, p.muted)
}

/// A Mermaid Gantt chart: a date axis with gridlines, task names grouped
/// by section, and bars. Progress is the fill (tinted, solid when active,
/// hatched when done); a critical task adds a dashed error border;
/// milestones are diamonds.
fn draw_gantt(
    ui: &mut egui::Ui,
    g: &text3_markdown::mermaid::gantt::Gantt,
    size: f32,
    st: &Style<'_>,
) {
    use egui::{Align2, Pos2, Sense as Se, Shape as S, StrokeKind, pos2, vec2};
    use text3_markdown::mermaid::gantt::{civil_from_days, days_from_civil, iso};
    let p = st.p;
    let font = FontId::proportional(size);
    let strong = FontId::proportional((size * 1.05).round());
    let row_h = size * 1.8;
    let margin = 12.0;
    let avail = ui.available_width().max(200.0);
    // Rows: section headers (named sections only) and tasks.
    enum Row<'a> {
        Section(&'a str, usize),
        Task(&'a text3_markdown::mermaid::gantt::Task),
    }
    let mut rows: Vec<Row<'_>> = Vec::new();
    let mut last = usize::MAX;
    for t in &g.tasks {
        if t.section != last {
            last = t.section;
            if let Some(name) = g.sections.get(t.section).filter(|n| !n.is_empty()) {
                rows.push(Row::Section(name, t.section));
            }
        }
        rows.push(Row::Task(t));
    }
    let ctx = ui.ctx().clone();
    let width = |t: &str, f: &FontId| {
        ctx.fonts_mut(|fs| {
            fs.layout_no_wrap(t.to_owned(), f.clone(), p.text)
                .rect
                .width()
        })
    };
    let longest = rows
        .iter()
        .map(|r| match r {
            Row::Section(n, _) => width(n, &strong),
            Row::Task(t) => width(&t.name, &font),
        })
        .fold(0.0_f32, f32::max);
    let name_w = (longest + 2.0 * margin).min(avail * 0.35);
    let title_h = if g.title.is_some() { size * 2.0 } else { 0.0 };
    let axis_h = size * 1.8;
    let note = g
        .excludes_ignored
        .then(|| (st.untranslated)("preview-mermaid-gantt-excludes"));
    let note_h = if note.is_some() { size * 1.6 } else { 0.0 };
    let h = title_h + axis_h + rows.len() as f32 * row_h + note_h + 2.0 * margin;
    let (rect, _) = ui.allocate_exact_size(vec2(avail, h), Se::hover());
    if !ui.is_rect_visible(rect) {
        return;
    }
    let painter = ui.painter_at(rect);
    painter.rect(
        rect,
        4.0,
        p.canvas,
        Stroke::new(1.0, p.border),
        StrokeKind::Inside,
    );
    let mut y = rect.top() + margin;
    if let Some(t) = &g.title {
        diagram_text(
            &painter,
            t,
            &strong,
            pos2(rect.center().x, y),
            Align2::CENTER_TOP,
            p.text,
            None,
        );
        y += title_h;
    }
    let (s0, mut e0) = g.span();
    if e0 <= s0 {
        e0 = s0 + 1;
    }
    let x0 = rect.left() + name_w;
    let x1 = rect.right() - margin;
    let per_day = (x1 - x0) / (e0 - s0) as f32;
    let xd = |d: i64| x0 + (d - s0) as f32 * per_day;
    // Ticks: the finest step whose labels do not overlap.
    let label_w = width("0000-00-00", &font) + size;
    let span = e0 - s0;
    let month_ticks = |step: u32| {
        let (y, m, _) = civil_from_days(s0);
        let mut out = Vec::new();
        let (mut yy, mut mm) = (y, m);
        loop {
            let d = days_from_civil(yy, mm, 1);
            if d > e0 {
                break;
            }
            if d >= s0 {
                out.push(d);
            }
            mm += step;
            while mm > 12 {
                mm -= 12;
                yy += 1;
            }
        }
        out
    };
    let mut ticks: Vec<(i64, String)> = Vec::new();
    for step in [1i64, 2, 7, 14] {
        if step as f32 * per_day >= label_w && span / step <= 60 {
            ticks = (0..=span / step)
                .map(|k| s0 + k * step)
                .map(|d| (d, iso(d)))
                .collect();
            break;
        }
    }
    if ticks.is_empty() {
        let month_w = width("0000-00", &font) + size;
        for step in [1u32, 3, 6] {
            if 30.0 * step as f32 * per_day >= month_w {
                ticks = month_ticks(step)
                    .into_iter()
                    .map(|d| (d, iso(d)[..7].to_owned()))
                    .collect();
                break;
            }
        }
    }
    if ticks.is_empty() {
        let year_w = width("0000", &font) + size;
        let step = ((year_w / (365.0 * per_day)).ceil() as u32).max(1);
        ticks = month_ticks(12 * step)
            .into_iter()
            .filter(|d| civil_from_days(*d).1 == 1)
            .map(|d| (d, iso(d)[..4].to_owned()))
            .collect();
    }
    let body_top = y + axis_h;
    let body_bottom = body_top + rows.len() as f32 * row_h;
    // Section bands, then gridlines, below the bars.
    let mut band_start = None;
    let mut band = 0usize;
    for (k, r) in rows.iter().enumerate() {
        let ry = body_top + k as f32 * row_h;
        if let Row::Section(_, si) = r {
            if k > 0 {
                painter.hline(rect.left()..=rect.right(), ry, Stroke::new(1.0, p.border));
            }
            band_start = Some(ry);
            band = *si;
        }
        if band % 2 == 1 && band_start.is_some() {
            painter.rect_filled(
                egui::Rect::from_min_max(
                    pos2(rect.left() + 1.0, ry),
                    pos2(rect.right() - 1.0, ry + row_h),
                ),
                0.0,
                p.surface,
            );
        }
    }
    for (d, label) in &ticks {
        let x = xd(*d);
        painter.vline(x, body_top..=body_bottom, Stroke::new(1.0, p.border));
        diagram_text(
            &painter,
            label,
            &font,
            pos2(x, y + axis_h / 2.0),
            Align2::CENTER_CENTER,
            p.muted,
            None,
        );
    }
    let (tint, outline, active, done) = gantt_colours(p);
    let hc = p.high_contrast;
    for (k, r) in rows.iter().enumerate() {
        let ry = body_top + k as f32 * row_h;
        let mid = ry + row_h / 2.0;
        match r {
            Row::Section(name, _) => {
                diagram_text(
                    &painter,
                    name,
                    &strong,
                    pos2(rect.left() + margin, mid),
                    Align2::LEFT_CENTER,
                    p.text,
                    None,
                );
            }
            Row::Task(t) => {
                // The name, cut to the column; the full name on hover.
                let mut job = LayoutJob::simple_singleline(t.name.clone(), font.clone(), p.text);
                job.wrap.max_width = name_w - 2.0 * margin;
                job.wrap.max_rows = 1;
                job.wrap.break_anywhere = true;
                let gal = painter.layout_job(job);
                let nr = Align2::LEFT_CENTER
                    .anchor_size(pos2(rect.left() + margin * 1.5, mid), gal.rect.size());
                let cut = gal.elided;
                painter.galley(nr.min, gal, p.text);
                if cut {
                    let id = ui.scope_id().with(("gantt-name", k, &t.name));
                    let resp = ui.interact(nr, id, Se::hover());
                    resp.on_hover_text(&t.name);
                }
                if t.milestone {
                    let c = pos2(xd(t.start), mid);
                    let r6 = row_h * 0.3;
                    let pts = vec![
                        c + vec2(0.0, -r6),
                        c + vec2(r6, 0.0),
                        c + vec2(0.0, r6),
                        c + vec2(-r6, 0.0),
                    ];
                    painter.add(S::convex_polygon(
                        pts.clone(),
                        if t.done { done } else { active },
                        Stroke::new(1.0, outline),
                    ));
                    if t.crit {
                        let mut closed = pts.clone();
                        closed.push(pts[0]);
                        painter.extend(S::dashed_line(
                            &closed,
                            Stroke::new(2.5, p.error),
                            4.0,
                            3.0,
                        ));
                    }
                    continue;
                }
                let bar = egui::Rect::from_min_max(
                    pos2(xd(t.start), ry + row_h * 0.22),
                    pos2(xd(t.end).max(xd(t.start) + 2.0), ry + row_h * 0.78),
                );
                let stroke_w = if hc { 2.0 } else { 1.0 };
                if t.done {
                    painter.rect_filled(bar, 3.0, p.canvas);
                    let hatch = painter.with_clip_rect(bar.intersect(rect));
                    let mut x = bar.left() - bar.height();
                    while x < bar.right() {
                        hatch.line_segment(
                            [pos2(x, bar.bottom()), pos2(x + bar.height(), bar.top())],
                            Stroke::new(1.0, done),
                        );
                        x += 6.0;
                    }
                    painter.rect_stroke(bar, 3.0, Stroke::new(stroke_w, done), StrokeKind::Inside);
                } else if t.active {
                    painter.rect(
                        bar,
                        3.0,
                        active,
                        Stroke::new(stroke_w, outline),
                        StrokeKind::Inside,
                    );
                } else {
                    painter.rect(
                        bar,
                        3.0,
                        tint,
                        Stroke::new(stroke_w, outline),
                        StrokeKind::Inside,
                    );
                }
                if t.crit {
                    let b = bar.expand(1.5);
                    let pts: Vec<Pos2> = vec![
                        b.left_top(),
                        b.right_top(),
                        b.right_bottom(),
                        b.left_bottom(),
                        b.left_top(),
                    ];
                    painter.extend(S::dashed_line(&pts, Stroke::new(2.5, p.error), 5.0, 3.0));
                }
            }
        }
    }
    if let Some(note) = note {
        diagram_text(
            &painter,
            &note,
            &font,
            pos2(rect.center().x, rect.bottom() - margin),
            Align2::CENTER_BOTTOM,
            p.muted,
            None,
        );
    }
}

fn draw_class(
    ui: &mut egui::Ui,
    cd: &text3_markdown::mermaid::class::ClassDiagram,
    l: &text3_markdown::mermaid::class::ClassLayout,
    size: f32,
    st: &Style<'_>,
) {
    use egui::{Align2, Pos2, Shape as S, StrokeKind, pos2, vec2};
    use text3_markdown::mermaid::class::{Classifier, annotation_text};
    let p = st.p;
    let base = &l.base;
    let Some((painter, origin, scale)) = diagram_canvas(ui, base.width, base.height, size, p)
    else {
        return;
    };
    let at = |x: f32, y: f32| pos2(origin.x + x * scale, origin.y + y * scale);
    let font = diagram_font((size * scale).max(4.0));
    let pad = text3_markdown::mermaid::Spacing::for_font(size).pad * scale;
    draw_frames(
        &painter,
        &cd.graph,
        base,
        &|_| false,
        &at,
        scale,
        &font,
        pad,
        p,
    );
    let edge_color = p.text.lerp_to_gamma(p.muted, 0.5);
    let dash = 4.0 * scale.max(0.5);
    let thin = Stroke::new(1.3 * scale.max(0.6), edge_color);
    let line = |pts: &[Pos2], dashed: bool| {
        if dashed {
            painter.extend(S::dashed_line(pts, thin, dash, dash));
        } else {
            painter.add(S::line(pts.to_vec(), thin));
        }
    };
    // Relations, then note links (dotted, no ends).
    for (i, path) in base.edges.iter().enumerate() {
        if path.points.len() < 2 {
            continue;
        }
        let pts: Vec<Pos2> = path.points.iter().map(|&(x, y)| at(x, y)).collect();
        match cd.relations.get(i) {
            Some(r) => line(&pts, r.dashed),
            None => line(&pts, true),
        }
    }
    // Ends above the lines, so hollow ends hide the line under them.
    for (r, path) in cd.relations.iter().zip(&base.edges) {
        if path.points.len() < 2 {
            continue;
        }
        let pts: Vec<Pos2> = path.points.iter().map(|&(x, y)| at(x, y)).collect();
        let k = pts.len() - 1;
        class_end(
            &painter,
            r.to_end,
            pts[k],
            pts[k - 1],
            edge_color,
            p.canvas,
            scale,
        );
        class_end(
            &painter, r.from_end, pts[0], pts[1], edge_color, p.canvas, scale,
        );
    }
    let stroke = Stroke::new(1.3 * scale.max(0.6), p.accent);
    for ((c, b), bx) in cd.classes.iter().zip(&base.nodes).zip(&l.boxes) {
        let r = egui::Rect::from_center_size(at(b.x, b.y), vec2(b.w, b.h) * scale);
        painter.rect(r, 2.0, p.surface, stroke, StrokeKind::Inside);
        for y in [bx.header, bx.attributes] {
            let y = r.top() + y * scale;
            painter.line_segment([pos2(r.left(), y), pos2(r.right(), y)], stroke);
        }
        let mut rows = bx.rows.iter().map(|y| r.top() + y * scale);
        let mut centred = |t: &str, color: Color32| {
            if let Some(y) = rows.next() {
                diagram_text(
                    &painter,
                    t,
                    &font,
                    pos2(r.center().x, y),
                    Align2::CENTER_CENTER,
                    color,
                    None,
                );
            }
        };
        if let Some(a) = &c.annotation {
            centred(&annotation_text(a), body(p));
        }
        centred(&c.name, p.text);
        for m in c.attributes.iter().chain(&c.methods) {
            let Some(y) = rows.next() else { break };
            let mut job = LayoutJob::default();
            job.append(
                &m.text,
                0.0,
                TextFormat {
                    font_id: font.clone(),
                    color: p.text,
                    italics: m.classifier == Classifier::Abstract,
                    underline: if m.classifier == Classifier::Static {
                        Stroke::new(1.0, p.text)
                    } else {
                        Stroke::NONE
                    },
                    ..Default::default()
                },
            );
            let g = painter.layout_job(job);
            let tr = Align2::LEFT_CENTER.anchor_size(pos2(r.left() + pad, y), g.rect.size());
            painter.galley(tr.min - g.rect.min.to_vec2(), g, p.text);
        }
    }
    let (note_fill, note_stroke) = note_style(p, scale);
    for (text, b) in cd.notes.iter().zip(&base.nodes[cd.classes.len()..]) {
        let r = egui::Rect::from_center_size(at(b.x, b.y), vec2(b.w, b.h) * scale);
        painter.rect(r, 2.0, note_fill, note_stroke, StrokeKind::Inside);
        diagram_text(
            &painter,
            text,
            &font,
            r.center(),
            Align2::CENTER_CENTER,
            p.text,
            None,
        );
    }
    // Labels and cardinalities on top, on the canvas colour.
    let label = |t: &str, (x, y): (f32, f32)| {
        diagram_text(
            &painter,
            t,
            &font,
            at(x, y),
            Align2::CENTER_CENTER,
            body(p),
            Some(p.canvas),
        );
    };
    for ((r, path), cards) in cd.relations.iter().zip(&base.edges).zip(&l.cards) {
        if let (Some(t), Some(pt)) = (&r.label, path.label_at) {
            label(t, pt);
        }
        if let (Some(t), Some(pt)) = (&r.from_card, cards[0]) {
            label(t, pt);
        }
        if let (Some(t), Some(pt)) = (&r.to_card, cards[1]) {
            label(t, pt);
        }
    }
}

fn draw_sequence(
    ui: &mut egui::Ui,
    sq: &text3_markdown::mermaid::sequence::Sequence,
    l: &text3_markdown::mermaid::sequence::SeqLayout,
    size: f32,
    st: &Style<'_>,
) {
    use egui::{Align2, Pos2, Shape as S, StrokeKind, pos2, vec2};
    use text3_markdown::mermaid::sequence::{Item, Line, Rect, Tip, bracketed};
    let p = st.p;
    let Some((painter, origin, scale)) = diagram_canvas(ui, l.width, l.height, size, p) else {
        return;
    };
    let at = |x: f32, y: f32| pos2(origin.x + x * scale, origin.y + y * scale);
    let rect = |r: &Rect| egui::Rect::from_min_size(at(r.x, r.y), vec2(r.w, r.h) * scale);
    let font = diagram_font((size * scale).max(4.0));
    let small = diagram_font((size * 0.8 * scale).max(4.0));
    let text = |t: &str, pos: Pos2, align: Align2, color: Color32| {
        diagram_text(&painter, t, &font, pos, align, color, None);
    };
    let pad = text3_markdown::mermaid::Spacing::for_font(size).pad * scale;
    let line_color = p.text.lerp_to_gamma(p.muted, 0.5);
    let thin = Stroke::new(1.2 * scale.max(0.6), line_color);
    let box_stroke = Stroke::new(1.3 * scale.max(0.6), p.accent);
    let dash = 4.0 * scale.max(0.5);
    // Lifelines.
    for i in 0..l.heads.len() {
        let x = origin.x + l.center(i) * scale;
        let (y0, y1) = (at(0.0, l.lifeline.0).y, at(0.0, l.lifeline.1).y);
        painter.extend(S::dashed_line(
            &[pos2(x, y0), pos2(x, y1)],
            Stroke::new(1.0 * scale.max(0.6), p.border.lerp_to_gamma(p.muted, 0.3)),
            dash,
            dash,
        ));
    }
    for b in &l.activations {
        painter.rect(rect(b), 0.0, p.surface, box_stroke, StrokeKind::Inside);
    }
    // Block frames: outlines and section lines here, labels on top later.
    let frame_stroke = Stroke::new(1.0 * scale.max(0.6), p.muted);
    for f in &l.frames {
        let r = rect(&f.rect);
        painter.rect_stroke(r, 3.0 * scale, frame_stroke, StrokeKind::Inside);
        for (y, _) in &f.branches {
            let y = at(0.0, *y).y;
            painter.extend(S::dashed_line(
                &[pos2(r.left(), y), pos2(r.right(), y)],
                frame_stroke,
                dash,
                dash,
            ));
        }
    }
    // Messages.
    let tip = |end: Pos2, dir: egui::Vec2, kind: Tip| {
        let len = 8.0 * scale.max(0.5);
        let base = end - dir * len;
        let side = dir.rot90() * len * 0.45;
        match kind {
            Tip::None => {}
            Tip::Arrow => {
                painter.add(S::convex_polygon(
                    vec![end, base + side, base - side],
                    line_color,
                    Stroke::NONE,
                ));
            }
            Tip::Open => {
                painter.add(S::line(vec![base + side, end, base - side], thin));
            }
            Tip::Cross => {
                let c = end - dir * len * 0.5;
                let (a, b) = (
                    (dir + dir.rot90()) * len * 0.35,
                    (dir - dir.rot90()) * len * 0.35,
                );
                let s = Stroke::new(1.6 * scale.max(0.6), line_color);
                painter.line_segment([c - a, c + a], s);
                painter.line_segment([c - b, c + b], s);
            }
        }
    };
    for m in &l.messages {
        let Some(Item::Message {
            text: label,
            line,
            tip: kind,
            number,
            ..
        }) = sq.items.get(m.item)
        else {
            continue;
        };
        let pts: Vec<Pos2> = match m.loop_size {
            Some((w, h)) => vec![
                at(m.x1, m.y),
                at(m.x1 + w, m.y),
                at(m.x1 + w, m.y + h),
                at(m.x1, m.y + h),
            ],
            None => vec![at(m.x1, m.y), at(m.x2, m.y)],
        };
        if *line == Line::Dotted {
            painter.extend(S::dashed_line(&pts, thin, dash, dash));
        } else {
            painter.add(S::line(pts.clone(), thin));
        }
        let k = pts.len() - 1;
        let dir = (pts[k] - pts[k - 1]).normalized();
        tip(pts[k], dir, *kind);
        text(
            label,
            at(m.text_at.0, m.text_at.1),
            Align2::CENTER_CENTER,
            body(p),
        );
        if let (Some(n), Some((x, y))) = (number, m.number_at) {
            let c = at(x, y);
            painter.circle_filled(c, size * 0.6 * scale, p.accent);
            diagram_text(
                &painter,
                &n.to_string(),
                &small,
                c,
                Align2::CENTER_CENTER,
                p.canvas,
                None,
            );
        }
    }
    // Notes.
    let (note_fill, note_stroke) = note_style(p, scale);
    for nb in &l.notes {
        let Some(Item::Note { text: t, .. }) = sq.items.get(nb.item) else {
            continue;
        };
        let r = rect(&nb.rect);
        painter.rect(r, 2.0, note_fill, note_stroke, StrokeKind::Inside);
        text(t, r.center(), Align2::CENTER_CENTER, p.text);
    }
    // Frame labels above bars and lines.
    let labelled = |t: &str, pos: Pos2, align: Align2| {
        diagram_text(&painter, t, &font, pos, align, body(p), Some(p.canvas));
    };
    for f in &l.frames {
        let r = rect(&f.rect);
        let tab = rect(&f.tab);
        painter.rect(tab, 0.0, p.surface, frame_stroke, StrokeKind::Inside);
        text(
            f.kind.keyword(),
            tab.center(),
            Align2::CENTER_CENTER,
            p.text,
        );
        if !f.label.is_empty() {
            labelled(
                &bracketed(&f.label),
                pos2(tab.right() + pad * 0.5, tab.center().y),
                Align2::LEFT_CENTER,
            );
        }
        for (y, label) in &f.branches {
            if !label.is_empty() {
                let y = at(0.0, *y).y;
                labelled(
                    &bracketed(label),
                    pos2(r.center().x, y + pad * 0.4),
                    Align2::CENTER_TOP,
                );
            }
        }
    }
    // Participant boxes, top and bottom.
    for (i, part) in sq.participants.iter().enumerate() {
        for b in [&l.heads[i], &l.feet[i]] {
            let r = rect(b);
            if part.actor {
                let lr = diagram_text(
                    &painter,
                    &part.label,
                    &font,
                    pos2(r.center().x, r.bottom()),
                    Align2::CENTER_BOTTOM,
                    p.text,
                    None,
                );
                // Stick figure above the label.
                let fig =
                    egui::Rect::from_min_max(r.left_top(), pos2(r.right(), lr.top() - pad * 0.25));
                let fh = fig.height();
                let cx = fig.center().x;
                let s = Stroke::new(1.4 * scale.max(0.6), p.accent);
                let head_r = fh * 0.16;
                let neck = fig.top() + head_r * 2.0;
                painter.circle(pos2(cx, fig.top() + head_r), head_r, p.surface, s);
                let hip = fig.top() + fh * 0.66;
                painter.line_segment([pos2(cx, neck), pos2(cx, hip)], s);
                let arm_y = neck + fh * 0.12;
                painter.line_segment(
                    [pos2(cx - fh * 0.28, arm_y), pos2(cx + fh * 0.28, arm_y)],
                    s,
                );
                painter.line_segment([pos2(cx, hip), pos2(cx - fh * 0.22, fig.bottom())], s);
                painter.line_segment([pos2(cx, hip), pos2(cx + fh * 0.22, fig.bottom())], s);
            } else {
                painter.rect(r, 3.0 * scale, p.surface, box_stroke, StrokeKind::Inside);
                text(&part.label, r.center(), Align2::CENTER_CENTER, p.text);
            }
        }
    }
}

/// Lay out inline content as one wrapped text job, collecting link spans.
fn job(
    inlines: &[Inline],
    st: &Style<'_>,
    size: f32,
    color: Color32,
    strong: bool,
) -> (LayoutJob, Links) {
    let mut j = LayoutJob::default();
    let mut links = Vec::new();
    let base = TextFormat {
        font_id: FontId::new(size, FontFamily::Proportional),
        color,
        ..Default::default()
    };
    append(&mut j, &mut links, None, inlines, st, &base, strong, 0);
    (j, links)
}

#[allow(clippy::too_many_arguments)]
fn append(
    j: &mut LayoutJob,
    links: &mut Links,
    link: Option<&str>,
    inlines: &[Inline],
    st: &Style<'_>,
    fmt: &TextFormat,
    strong: bool,
    depth: usize,
) {
    if depth > MAX_DEPTH {
        return;
    }
    let p = st.p;
    let push = |j: &mut LayoutJob, links: &mut Links, s: &str, f: TextFormat| {
        let start = j.text.len();
        j.append(s, 0.0, f);
        if let Some(url) = link {
            links.push((start..j.text.len(), url.to_owned()));
        }
    };
    for i in inlines {
        match i {
            Inline::Text(t) => {
                let mut f = fmt.clone();
                // egui ships no bold face: body text uses a softer colour so
                // strong text (full contrast) stands out.
                if strong && link.is_none() {
                    f.color = p.text;
                }
                push(j, links, t, f);
            }
            Inline::Code(t) => {
                let mut f = fmt.clone();
                f.font_id = FontId::monospace(fmt.font_id.size * 0.92);
                f.background = p.surface;
                push(j, links, t, f);
            }
            Inline::Strong(c) => append(j, links, link, c, st, fmt, true, depth + 1),
            Inline::Emph(c) => {
                let mut f = fmt.clone();
                f.italics = true;
                append(j, links, link, c, st, &f, strong, depth + 1);
            }
            Inline::Strike(c) => {
                let mut f = fmt.clone();
                f.strikethrough = Stroke::new(1.0, fmt.color);
                append(j, links, link, c, st, &f, strong, depth + 1);
            }
            Inline::Link { url, children } if st.print.is_some() => {
                // On paper: underlined in the text's ink, and an address
                // that is not the text follows it (G1 on #532).
                let mut f = fmt.clone();
                f.underline = Stroke::new(0.75, fmt.color);
                append(j, links, Some(url), children, st, &f, strong, depth + 1);
                if let Some(shown) = printed_url(url, children) {
                    let mut f = fmt.clone();
                    f.color = p.muted;
                    f.font_id.size = fmt.font_id.size * 0.85;
                    push(j, links, &format!(" ({shown})"), f);
                }
            }
            Inline::Link { url, children } => {
                let mut f = fmt.clone();
                f.color = p.accent;
                f.underline = Stroke::new(1.0, p.accent);
                append(j, links, Some(url), children, st, &f, strong, depth + 1);
            }
            Inline::Image { alt, .. } => {
                let mut f = fmt.clone();
                f.color = p.muted;
                f.italics = true;
                let label = if alt.is_empty() {
                    "image".to_owned()
                } else {
                    alt.clone()
                };
                push(j, links, &format!("[{label}]"), f);
            }
            Inline::Html(h) => {
                let mut f = fmt.clone();
                f.font_id = FontId::monospace(fmt.font_id.size * 0.92);
                f.color = p.muted;
                push(j, links, h, f);
            }
            Inline::SoftBreak => push(j, links, " ", fmt.clone()),
            Inline::LineBreak => push(j, links, "\n", fmt.clone()),
        }
    }
}

fn body(p: &Palette) -> Color32 {
    p.text.lerp_to_gamma(p.muted, 0.3)
}

/// The address a printed link shows after its text: an absolute web or
/// mail address that the text does not already say (G1 on #532).
fn printed_url(url: &str, children: &[Inline]) -> Option<String> {
    let lower = url.to_ascii_lowercase();
    let shown = if lower.starts_with("http://") || lower.starts_with("https://") {
        url
    } else if lower.starts_with("mailto:") {
        &url[7..]
    } else {
        return None;
    };
    let text = text3_markdown::inline_text(children);
    let bare = |s: &str| {
        s.trim()
            .trim_start_matches("https://")
            .trim_start_matches("http://")
            .trim_start_matches("mailto:")
            .trim_end_matches('/')
            .to_owned()
    };
    (bare(&text) != bare(shown)).then(|| shown.to_owned())
}

/// A table on paper (G1 on #532): cell text wraps and the columns share
/// the width by their content; a table still too wide is drawn smaller,
/// down to 60 %, and beyond that its right-most columns are left out and
/// each row ends in "…". The header row has a light fill and each row a
/// rule below it. Each row's span is recorded for page breaks.
fn print_table(
    ui: &mut egui::Ui,
    aligns: &[Align],
    header: &[Vec<Inline>],
    rows: &[Vec<Vec<Inline>>],
    st: &Style<'_>,
) {
    let p = st.p;
    let n = rows
        .iter()
        .map(Vec::len)
        .chain([header.len()])
        .max()
        .unwrap_or(0);
    if n == 0 {
        return;
    }
    let size = st.size;
    let gap = size * 0.8;
    let avail = ui.available_width().max(1.0);
    let cells = || std::iter::once((header, true)).chain(rows.iter().map(|r| (&r[..], false)));
    // Natural width (one line) and narrowest width (the longest word) of
    // each column, at full size.
    let mut natural = vec![0.0_f32; n];
    let mut narrow = vec![0.0_f32; n];
    for (row, strong) in cells() {
        for (c, inl) in row.iter().enumerate() {
            let (job, _) = job(inl, st, size, body(p), strong);
            let words = job.text.clone();
            let g = ui.painter().layout_job(job);
            natural[c] = natural[c].max(g.size().x);
            for w in words.split_whitespace() {
                let font = FontId::proportional(size);
                let gw = ui.painter().layout_no_wrap(w.to_owned(), font, p.text);
                narrow[c] = narrow[c].max(gw.size().x);
            }
        }
    }
    let narrow: Vec<f32> = narrow
        .iter()
        .zip(&natural)
        .map(|(a, b)| a.min(*b))
        .collect();
    let space = |k: usize| avail - gap * k.saturating_sub(1) as f32;
    let (sum_nat, sum_min) = (natural.iter().sum::<f32>(), narrow.iter().sum::<f32>());
    let ellipsis = ui
        .painter()
        .layout_no_wrap("…".to_owned(), FontId::proportional(size), p.muted)
        .size()
        .x;
    // Columns shown, the scale they are drawn at, and their widths.
    let (shown, scale, widths) = if sum_nat <= space(n) {
        (n, 1.0, natural.clone())
    } else if sum_min <= space(n) {
        let extra = space(n) - sum_min;
        let want = (sum_nat - sum_min).max(f32::EPSILON);
        let w = narrow
            .iter()
            .zip(&natural)
            .map(|(a, b)| a + extra * (b - a) / want)
            .collect();
        (n, 1.0, w)
    } else if sum_min * 0.6 <= space(n) {
        let scale = space(n) / sum_min;
        (n, scale, narrow.iter().map(|w| w * scale).collect())
    } else {
        // Scaled to 60 %, as many columns as fit beside the "…".
        let scale = 0.6;
        let room = avail - (gap + ellipsis) * scale;
        let mut used = 0.0;
        let mut k = 0;
        while k < n && used + (narrow[k] + if k > 0 { gap } else { 0.0 }) * scale <= room {
            used += (narrow[k] + if k > 0 { gap } else { 0.0 }) * scale;
            k += 1;
        }
        let k = k.max(1);
        let mut w: Vec<f32> = narrow[..k].iter().map(|w| w * scale).collect();
        // One column wider than the page even so: it is the page's width
        // (its longest word breaks).
        if let Some(first) = w.first_mut() {
            *first = first.min(if k < n { room } else { avail }).max(1.0);
        }
        (k, scale, w)
    };
    let size = size * scale;
    let gap = gap * scale;
    let pad = (size * 0.3).round();
    // A hair of room, so a word measured at full size never wraps when
    // drawn smaller.
    let widths: Vec<f32> = widths.iter().map(|w| w + 0.5).collect();
    let total = widths.iter().sum::<f32>() + gap * (shown - 1) as f32;
    let cut = shown < n;
    let total = if cut {
        total + gap + ellipsis * scale
    } else {
        total
    };
    let mut spans = Vec::new();
    for (row, strong) in cells() {
        let mut galleys = Vec::new();
        for (c, width) in widths.iter().enumerate() {
            let Some(inl) = row.get(c) else {
                galleys.push(None);
                continue;
            };
            let colour = if strong { p.text } else { body(p) };
            let (mut job, links) = job(inl, st, size, colour, strong);
            job.wrap.max_width = *width;
            let g = ui.painter().layout_job(job);
            galleys.push(Some((g, links)));
        }
        let text_h = galleys
            .iter()
            .flatten()
            .map(|(g, _)| g.size().y)
            .fold(size, f32::max);
        let (rect, _) =
            ui.allocate_exact_size(egui::vec2(total, text_h + 2.0 * pad), Sense::hover());
        let painter = ui.painter();
        if strong {
            painter.rect_filled(rect, 0.0, p.surface);
        }
        painter.hline(
            rect.x_range(),
            rect.bottom() - 0.5,
            Stroke::new(1.0, p.border),
        );
        let mut x = rect.left();
        for (c, cell) in galleys.into_iter().enumerate() {
            if let Some((g, links)) = cell {
                let free = widths[c] - g.size().x;
                let dx = match aligns.get(c) {
                    Some(Align::Right) => free,
                    Some(Align::Center) => free / 2.0,
                    _ => 0.0,
                };
                let pos = egui::pos2(x + dx.max(0.0), rect.top() + pad);
                painter.galley(pos, g.clone(), p.text);
                record_links(&g, links);
            }
            x += widths[c] + gap;
        }
        if cut {
            let font = FontId::proportional(size);
            painter.text(
                egui::pos2(x, rect.top() + pad),
                egui::Align2::LEFT_TOP,
                "…",
                font,
                p.muted,
            );
        }
        spans.push(rect.y_range());
    }
    TABLE_ROWS.with(|r| *r.borrow_mut() = spans);
}

#[cfg(test)]
pub(crate) mod tests {
    use eframe::egui;

    /// A digest made from an edit's splice equals the digest of the
    /// edited blocks, images, links and screen reader text too (#765).
    #[test]
    fn digest_after_an_edit_equals_a_new_digest() {
        let text: String = (0..40)
            .map(|i| match i % 4 {
                0 => format!("# H{i}\n\n"),
                1 => format!("![pic](p{i}.png)\n\n"),
                2 => format!("- [link](https://x.org/{i})\n\n"),
                _ => format!("> text {i}\n\n"),
            })
            .collect();
        let old = text3_markdown::parse(&text);
        let old_digest = std::sync::Arc::new(super::digest(&old, true));
        for (from, to) in [
            ("# H8\n", "# H8\n\n![a](b.png)\n\n[c](https://d)\n"),
            ("![pic](p9.png)\n", ""),
            ("> text 11", "> text"),
            ("- [link](https://x.org/30)", "```\n"),
        ] {
            let edited = text.replacen(from, to, 1);
            let splice = text3_markdown::reparse(&text, &old, &edited).unwrap();
            let new = splice.apply(&old);
            assert_eq!(new, text3_markdown::parse(&edited));
            let after = super::digest_after(&old_digest, &splice, &new, true);
            assert!(after.same_as(&super::digest(&new, true)), "{from:?}");
        }
    }

    /// Chained random edits, each reparsed from the last model as the
    /// worker does: blocks and digest stay those of a whole parse (#765).
    #[test]
    fn chained_edits_keep_blocks_and_digest_whole() {
        let pieces = [
            "# H\n",
            "text [l](x.md)\n",
            "![p](p.png)\n",
            "\n",
            "- item\n",
            "> quote\n",
            "```\n",
            "| a | b |\n",
            "|---|---|\n",
            "  - deep\n",
            "- > q\n",
            "=== \n",
        ];
        let mut r = 0x765_0002u64;
        let mut next = move |n: usize| {
            r ^= r << 13;
            r ^= r >> 7;
            r ^= r << 17;
            (r % n as u64) as usize
        };
        let mut text: String = (0..300).map(|_| pieces[next(pieces.len())]).collect();
        let mut blocks = text3_markdown::parse(&text);
        let mut dig = std::sync::Arc::new(super::digest(&blocks, true));
        let mut spliced = 0;
        for _ in 0..1500 {
            let old = text.clone();
            let at = next(text.len() + 1);
            match next(3) {
                0 => text.insert_str(at, pieces[next(pieces.len())]),
                1 => text.replace_range(at..(at + next(8)).min(text.len()), ""),
                _ => text.insert(at, '\n'),
            }
            let Some(splice) = text3_markdown::reparse(&old, &blocks, &text) else {
                blocks = text3_markdown::parse(&text);
                dig = std::sync::Arc::new(super::digest(&blocks, true));
                continue;
            };
            spliced += 1;
            let new = splice.apply(&blocks);
            assert_eq!(new, text3_markdown::parse(&text), "{old:?} -> {text:?}");
            let after = super::digest_after(&dig, &splice, &new, true);
            assert!(
                after.same_as(&super::digest(&new, true)),
                "{old:?} -> {text:?}"
            );
            (blocks, dig) = (new, std::sync::Arc::new(after));
        }
        assert!(spliced > 1000, "{spliced}");
    }

    /// `tops` moved by an edit equals `tops` built again over chained
    /// random edits, with heights measured between them (#812).
    #[test]
    fn spliced_tops_equal_rebuilt_tops() {
        let pieces = [
            "# H\n",
            "text [l](x.md)\n",
            "![p](p.png)\n",
            "\n",
            "- item\n",
            "> quote\n",
            "```\n",
            "=== \n",
            "para\n\n",
        ];
        let mut r = 0x812_0001u64;
        let mut next = move |n: usize| {
            r ^= r << 13;
            r ^= r >> 7;
            r ^= r << 17;
            (r % n as u64) as usize
        };
        let mut text: String = (0..200).map(|_| pieces[next(pieces.len())]).collect();
        let mut blocks = std::sync::Arc::new(text3_markdown::parse(&text));
        let mut dig = std::sync::Arc::new(super::digest(&blocks, true));
        let mut layout = super::Layout::default();
        let mut key = 1;
        layout.prepare(&blocks, &dig, key);
        layout.retop(&blocks, 16.0, 4.0);
        let mut moved = 0;
        for _ in 0..800 {
            let old = text.clone();
            let at = next(text.len() + 1);
            match next(3) {
                0 => text.insert_str(at, pieces[next(pieces.len())]),
                1 => text.replace_range(at..(at + next(8)).min(text.len()), ""),
                _ => text.insert(at, '\n'),
            }
            match text3_markdown::reparse(&old, &blocks, &text) {
                Some(splice) => {
                    let new = std::sync::Arc::new(splice.apply(&blocks));
                    dig = std::sync::Arc::new(super::digest_after(&dig, &splice, &new, true));
                    blocks = new;
                }
                None => {
                    blocks = std::sync::Arc::new(text3_markdown::parse(&text));
                    dig = std::sync::Arc::new(super::digest(&blocks, true));
                }
            }
            // Now and then the width changes or images are allowed.
            match next(40) {
                0 => key += 1,
                1 => layout.forget_images(),
                _ => {}
            }
            layout.prepare(&blocks, &dig, key);
            moved += usize::from(layout.splice.is_some());
            layout.retop(&blocks, 16.0, 4.0);
            let mut whole = super::Layout::default();
            let fresh = std::sync::Arc::new(super::digest(&blocks, true));
            whole.prepare(&blocks, &fresh, key);
            whole.known.clone_from(&layout.known);
            whole.stale.clone_from(&layout.stale);
            whole.retop(&blocks, 16.0, 4.0);
            assert_eq!(layout.tops.len(), whole.tops.len());
            for (a, b) in layout.tops.iter().zip(&whole.tops) {
                assert!((a - b).abs() < 0.05, "{a} {b}");
            }
            // Some blocks are measured: later splices keep their heights.
            // Several in a frame, some still loading images: applied once.
            for _ in 0..next(6) {
                let i = next(blocks.len());
                layout.record(i, 10.0 + next(60) as f32, next(4) != 0);
            }
            layout.retop(&blocks, 16.0, 4.0);
            whole.known.clone_from(&layout.known);
            whole.stale.clone_from(&layout.stale);
            whole.dirty = true;
            whole.retop(&blocks, 16.0, 4.0);
            for (a, b) in layout.tops.iter().zip(&whole.tops) {
                assert!((a - b).abs() < 0.05, "{a} {b}");
            }
        }
        assert!(moved > 300, "{moved}");
    }

    /// A block the edit replaced but left as it was is found again among
    /// the blocks it added; one it changed is not.
    #[test]
    fn kept_block_inside_an_edit() {
        let e = super::Edit {
            base: std::sync::Weak::new(),
            range: 2..5,
            added: 2,
        };
        let old = [1, 2, 3, 4, 5, 6];
        let new = [1, 2, 9, 4, 6];
        assert_eq!(super::kept_in_edit(&old, &new, &e, 3), Some(3));
        assert_eq!(super::kept_in_edit(&old, &new, &e, 2), None);
        assert_eq!(super::kept_in_edit(&old, &new, &e, 4), None);
    }

    /// An image block above an edit that is still loading its images is
    /// measured again: the layout is not measured until it is (#765).
    #[test]
    fn unsettled_block_above_an_edit_is_measured_again() {
        let text = "![pic](p.png)\n\nfirst\n\nsecond\n\nthird\n";
        let old = std::sync::Arc::new(text3_markdown::parse(text));
        let dig = std::sync::Arc::new(super::digest(&old, true));
        let mut layout = super::Layout::default();
        layout.prepare(&old, &dig, 1);
        for i in 0..old.len() {
            layout.record(i, 20.0, i != 0);
        }
        layout.next = old.len();
        assert!(layout.measured());
        let edited = text.replace("third", "third!");
        let splice = text3_markdown::reparse(text, &old, &edited).unwrap();
        let new = std::sync::Arc::new(splice.apply(&old));
        let after = std::sync::Arc::new(super::digest_after(&dig, &splice, &new, true));
        assert!(after.edit.is_some());
        layout.prepare(&new, &after, 1);
        assert!(!layout.measured());
        assert_eq!(layout.next, 0);
    }

    /// Lay out `md` as the preview does at text `size` in a pane `width`
    /// wide (accessibility on) and return the frame's output.
    fn preview_frame(md: &str, size: f32, width: f32) -> egui::FullOutput {
        preview_frame_with(md, size, width, None, true)
    }

    /// [`preview_frame`] with other fonts, or accessibility off.
    fn preview_frame_with(
        md: &str,
        size: f32,
        width: f32,
        fonts: Option<egui::FontDefinitions>,
        accesskit: bool,
    ) -> egui::FullOutput {
        let blocks = text3_markdown::parse(md);
        let untranslated = |s: &str| s.to_owned();
        let format = |id: &str, _: &[(&str, text3_i18n::FluentValue<'_>)]| id.to_owned();
        let image = |_: &str| crate::imagecache::ImageView::Note("image-remote");
        let st = super::Style {
            p: &crate::theme::LIGHT,
            size,
            untranslated: &untranslated,
            format: &format,
            image: &image,
            generation: 0,
            print: None,
        };
        let ctx = egui::Context::default();
        if accesskit {
            ctx.enable_accesskit();
        }
        if let Some(fonts) = fonts {
            ctx.set_fonts(fonts);
        }
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                ui.allocate_ui(egui::vec2(width, 4000.0), |ui| {
                    ui.set_max_width(width);
                    for b in &blocks {
                        super::block(ui, b, &st, 0, &mut None);
                    }
                });
            });
        });
        out.textures_delta.clear();
        out
    }

    /// Text shapes: position, text and first row's height.
    fn text_shapes(out: &egui::FullOutput) -> Vec<(egui::Pos2, String, f32, usize)> {
        out.shapes
            .iter()
            .filter_map(|s| match &s.shape {
                egui::Shape::Text(t) => Some((
                    t.pos,
                    t.galley.job.text.clone(),
                    t.galley.rows[0].rect().center().y,
                    t.galley.rows.len(),
                )),
                _ => None,
            })
            .collect()
    }

    /// One frame of a code block with a bold keyword, in `clip`.
    fn bold_code_frame(
        ctx: &egui::Context,
        events: Vec<egui::Event>,
        visible: bool,
    ) -> egui::FullOutput {
        let mut p = crate::theme::LIGHT;
        p.ui.styles.keyword = crate::theme::font::BOLD;
        let code = "let a = 1;\nlet b = 2;";
        let st = super::Style {
            p: &p,
            size: 14.0,
            untranslated: &|s: &str| s.to_owned(),
            format: &|id: &str, _: &[(&str, text3_i18n::FluentValue<'_>)]| id.to_owned(),
            image: &|_: &str| crate::imagecache::ImageView::Note("image-remote"),
            generation: 0,
            print: None,
        };
        let spans = [0..3, 11..14].map(|range| text3_language::Span {
            range,
            style: text3_language::Style::Keyword,
        });
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(400.0, 300.0),
            )),
            events,
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| {
            if !visible {
                ui.set_clip_rect(egui::Rect::from_min_size(
                    egui::pos2(0.0, 200.0),
                    egui::vec2(400.0, 100.0),
                ));
            }
            let job = super::highlighted_job(code, &spans, egui::FontId::monospace(14.0), &p);
            super::code_label(ui, job.into(), &st);
        });
        out.textures_delta.clear();
        out
    }

    fn text_galleys(out: &egui::FullOutput) -> Vec<std::sync::Arc<egui::Galley>> {
        out.shapes
            .iter()
            .filter_map(|s| match &s.shape {
                egui::Shape::Text(t) => Some(t.galley.clone()),
                _ => None,
            })
            .collect()
    }

    /// Colours of every glyph vertex drawn.
    fn glyph_colours(out: &egui::FullOutput) -> Vec<egui::Color32> {
        text_galleys(out)
            .iter()
            .flat_map(|g| g.rows.clone())
            .flat_map(|r| {
                r.row.visuals.mesh.vertices[r.row.visuals.glyph_vertex_range.clone()].to_vec()
            })
            .map(|v| v.color)
            .collect()
    }

    /// Selected bold text is one colour: the second pass follows the
    /// selection (#1093 review).
    #[test]
    fn selected_bold_code_is_one_colour() {
        let ctx = egui::Context::default();
        let button = |pos, pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        };
        let (from, to) = (egui::pos2(0.5, 2.0), egui::pos2(390.0, 290.0));
        bold_code_frame(&ctx, vec![], true);
        bold_code_frame(
            &ctx,
            vec![egui::Event::PointerMoved(from), button(from, true)],
            true,
        );
        bold_code_frame(&ctx, vec![egui::Event::PointerMoved(to)], true);
        bold_code_frame(&ctx, vec![button(to, false)], true);
        let out = bold_code_frame(&ctx, vec![], true);
        let colours = glyph_colours(&out);
        assert!(!colours.is_empty());
        let selected = ctx.global_style().visuals.selection.stroke.color;
        assert!(
            colours.iter().all(|c| *c == selected),
            "{colours:?} are not all {selected:?}"
        );
    }

    /// Off screen nothing is added, and an unchanged block reuses the rows
    /// made for the frame before (#1093 review).
    #[test]
    fn bold_work_is_cached_and_skipped_off_screen() {
        let ctx = egui::Context::default();
        let count = |out: &egui::FullOutput| glyph_colours(out).len();
        assert_eq!(count(&bold_code_frame(&ctx, vec![], false)), 0);
        // "leta=1;letb=2;" plus the two bold "let".
        let first = bold_code_frame(&ctx, vec![], true);
        assert_eq!(count(&first), 20 * 4);
        let second = bold_code_frame(&ctx, vec![], true);
        let rows = |out: &egui::FullOutput| -> Vec<std::sync::Arc<egui::epaint::text::Row>> {
            text_galleys(out)
                .iter()
                .flat_map(|g| g.rows.iter().map(|r| r.row.clone()))
                .collect()
        };
        let (a, b) = (rows(&first), rows(&second));
        assert_eq!(a.len(), b.len());
        assert!(a.iter().zip(&b).all(|(a, b)| std::sync::Arc::ptr_eq(a, b)));
    }

    /// Task boxes drawn, top to bottom (a nested item's box is drawn
    /// with its parent's text, before the parent's box).
    fn task_boxes(out: &egui::FullOutput) -> Vec<egui::Rect> {
        let mut boxes: Vec<egui::Rect> = out
            .shapes
            .iter()
            .filter_map(|s| match &s.shape {
                egui::Shape::Rect(r) if r.rect.width() < 100.0 => Some(r.rect),
                _ => None,
            })
            .collect();
        boxes.sort_by(|a, b| a.top().total_cmp(&b.top()));
        boxes
    }

    const TASKS: &str = "- [x] Release notes written\n\
        - [ ] Translations checked in every language before the release is tagged and published\n\
        \x20 - [x] Finnish\n";

    /// #453: task boxes are the settings check box's shapes, no glyphs;
    /// checked and unchecked are the same size, which follows the preview
    /// text size; each sits centred in the marker column and on its item's
    /// first line, also for a wrapped and a nested item; item text stays
    /// where a bullet item's text is.
    #[test]
    fn task_boxes_follow_the_text_size_and_first_line() {
        let sp = egui::Style::default().spacing;
        assert_eq!(
            super::task_box_side(sp.icon_width, 15.0, 1.0),
            sp.icon_width
        );
        for size in [15.0, 24.0] {
            let side = super::task_box_side(sp.icon_width, size, 1.0);
            assert_eq!(side, (sp.icon_width * size / 15.0).round());
            let out = preview_frame(TASKS, size, 260.0);
            let boxes = task_boxes(&out);
            assert_eq!(boxes.len(), 3, "{boxes:?}");
            for b in &boxes {
                assert_eq!(b.size(), egui::Vec2::splat(side), "{size}");
            }
            // Two check marks, no task glyphs.
            let marks = out
                .shapes
                .iter()
                .filter(|s| matches!(&s.shape, egui::Shape::Path(_)))
                .count();
            assert_eq!(marks, 2);
            let texts = text_shapes(&out);
            assert!(
                texts
                    .iter()
                    .all(|(_, t, ..)| !t.contains('☐') && !t.contains('☑')),
                "{texts:?}"
            );
            for (b, label) in boxes.iter().zip(["Release", "Translations", "Finnish"]) {
                let (pos, _, first, rows) = texts
                    .iter()
                    .find(|(_, t, ..)| t.starts_with(label))
                    .unwrap();
                if label == "Translations" {
                    assert!(*rows > 1, "the item wraps");
                }
                let line = pos.y + first;
                assert!(
                    (b.center().y - line).abs() <= 0.5,
                    "{label} at {size}: box {} line {line}",
                    b.center().y
                );
                let column = pos.x - sp.item_spacing.x - size * 0.8;
                assert!(
                    (b.center().x - column).abs() <= 0.5,
                    "{label} at {size}: box {} column {column}",
                    b.center().x
                );
            }
            // The nested item is indented by one column.
            assert!(boxes[2].left() > boxes[1].left() + size);
            // Item text starts where a bullet item's text starts.
            let bullet = preview_frame("- Release notes written\n", size, 260.0);
            let x = |out: &egui::FullOutput| {
                text_shapes(out)
                    .into_iter()
                    .find(|(_, t, ..)| t.starts_with("Release"))
                    .unwrap()
                    .0
            };
            assert_eq!(x(&out), x(&bullet));
        }
    }

    thread_local! {
        /// Input "arrives" after this many looks (#766), counted in
        /// [`LOOKS`]; `None`: the system says.
        pub(crate) static INPUT_AFTER_LOOKS: std::cell::Cell<Option<usize>> =
            const { std::cell::Cell::new(None) };
        /// A frame measures this many blocks below the view, whatever the
        /// time (#816); `None`: [`MEASURE_BUDGET`] and the idle one.
        pub(crate) static MEASURE_PER_FRAME: std::cell::Cell<Option<usize>> =
            const { std::cell::Cell::new(None) };
        /// Looks for input made while [`INPUT_AFTER_LOOKS`] is set.
        pub(crate) static LOOKS: std::cell::Cell<usize> =
            const { std::cell::Cell::new(0) };
        /// How many lists measured their task boxes (#460).
        pub(super) static TASK_BOX_MEASURES: std::cell::Cell<usize> =
            const { std::cell::Cell::new(0) };
        /// How many task box names were built (#460).
        pub(super) static ITEM_NAMES: std::cell::Cell<usize> =
            const { std::cell::Cell::new(0) };
    }

    /// #460: an item whose first line is taller than body text (here
    /// inline code in a code font with tall lines, as a system font or
    /// fallback can be; in plain text, a link or on the second line only)
    /// has its box centred on that first line, not above it. (A task item
    /// cannot start with a heading: `- [ ] # x` is text.)
    #[test]
    fn task_boxes_centre_on_a_taller_first_line() {
        let mut fonts = egui::FontDefinitions::default();
        let code = fonts.families[&egui::FontFamily::Monospace][0].clone();
        let tall = (*fonts.font_data[&code]).clone().tweak(egui::FontTweak {
            scale: 1.6,
            ..Default::default()
        });
        fonts.font_data.insert(code, std::sync::Arc::new(tall));
        let body = {
            let ctx = egui::Context::default();
            ctx.set_fonts(fonts.clone());
            let mut h = 0.0;
            let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
                h = ui.fonts_mut(|f| f.row_height(&egui::FontId::proportional(24.0)));
            });
            out.textures_delta.clear();
            h
        };
        let mut taller = 0;
        for (md, label) in [
            ("- [ ] `cargo test` passes\n", "cargo"),
            ("- [x] [`docs`](https://example.org) linked\n", "docs"),
            ("- [ ] Plain first line  \n`code` on the second\n", "Plain"),
        ] {
            let out = preview_frame_with(md, 24.0, 400.0, Some(fonts.clone()), true);
            let boxes = task_boxes(&out);
            assert_eq!(boxes.len(), 1, "{md}: {boxes:?}");
            let (pos, _, first, _) = text_shapes(&out)
                .into_iter()
                .find(|(_, t, ..)| t.starts_with(label))
                .unwrap_or_else(|| panic!("{md}: {:?}", text_shapes(&out)));
            let row = out
                .shapes
                .iter()
                .find_map(|s| match &s.shape {
                    egui::Shape::Text(t) if t.galley.job.text.starts_with(label) => {
                        Some(t.galley.rows[0].rect().height())
                    }
                    _ => None,
                })
                .unwrap();
            if row > body + 2.0 {
                taller += 1;
            }
            let line = pos.y + first;
            let b = boxes[0].center().y;
            assert!((b - line).abs() <= 0.5, "{md}: box {b} line {line}");
            // Its node is where it is drawn.
            let update = out.platform_output.accesskit_update.unwrap();
            let node = update
                .nodes
                .iter()
                .map(|(_, n)| n)
                .find(|n| n.role() == egui::accesskit::Role::CheckBox)
                .unwrap();
            let r = node.bounds().unwrap();
            let drawn = boxes[0];
            assert_eq!(
                [r.x0, r.y0, r.x1, r.y1],
                [drawn.min.x, drawn.min.y, drawn.max.x, drawn.max.y].map(f64::from),
                "{md}"
            );
        }
        assert_eq!(taller, 2, "taller first lines tested");
    }

    /// #460: a list measures its task boxes once, however many items it
    /// has; a list without task items does not measure them; their names
    /// are built only for a screen reader (AccessKit on).
    #[test]
    fn task_boxes_are_measured_once_per_list() {
        let count = |md: &str| {
            TASK_BOX_MEASURES.with(|n| n.set(0));
            preview_frame(md, 15.0, 260.0);
            TASK_BOX_MEASURES.with(|n| n.get())
        };
        assert_eq!(count(TASKS), 2, "the list and its nested list");
        assert_eq!(count("- [ ] a\n- [x] b\n- [ ] c\n- [x] d\n"), 1);
        assert_eq!(count("- a\n- b\n\n1. c\n2. d\n"), 0);
        let names = |accesskit: bool| {
            ITEM_NAMES.with(|n| n.set(0));
            preview_frame_with(TASKS, 15.0, 260.0, None, accesskit);
            ITEM_NAMES.with(|n| n.get())
        };
        assert_eq!(names(false), 0);
        assert!(names(true) >= 3);
    }

    /// #460: a task item without text still has a named check box node,
    /// in every locale.
    #[test]
    fn an_empty_task_item_has_a_named_box() {
        use egui::accesskit::Role;
        let out = preview_frame("- [ ] \n- [x] Done\n", 15.0, 260.0);
        assert_eq!(task_boxes(&out).len(), 2);
        let update = out.platform_output.accesskit_update.unwrap();
        let mut names: Vec<_> = update
            .nodes
            .iter()
            .map(|(_, n)| n)
            .filter(|n| n.role() == Role::CheckBox)
            .map(|n| n.label().unwrap_or_default().to_owned())
            .collect();
        names.sort();
        assert_eq!(names, ["Done", "a11y-task-empty"]);
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../locales");
        let mut seen = 0;
        for entry in std::fs::read_dir(dir).expect("locales") {
            let path = entry.expect("entry").path().join("main.ftl");
            let ftl = std::fs::read_to_string(&path).expect("main.ftl");
            assert!(ftl.contains("\na11y-task-empty = "), "{path:?}");
            seen += 1;
        }
        assert_eq!(seen, 26);
    }

    /// #453: one read-only check box node per task item, named by the
    /// item's text, with its state; not focusable, no click action, and no
    /// glyph label nodes.
    #[test]
    fn task_boxes_are_read_only_check_box_nodes() {
        use egui::accesskit::{Action, Role, Toggled};
        let out = preview_frame(TASKS, 15.0, 260.0);
        let update = out.platform_output.accesskit_update.unwrap();
        let boxes: Vec<_> = update
            .nodes
            .iter()
            .map(|(_, n)| n)
            .filter(|n| n.role() == Role::CheckBox)
            .collect();
        assert_eq!(boxes.len(), 3);
        for (name, on) in [
            ("Release notes written", true),
            (
                "Translations checked in every language before the release is tagged and published",
                false,
            ),
            ("Finnish", true),
        ] {
            let n = boxes.iter().find(|n| n.label() == Some(name)).unwrap();
            let state = if on { Toggled::True } else { Toggled::False };
            assert_eq!(n.toggled(), Some(state), "{name}");
            assert!(n.is_read_only(), "{name}");
            assert!(!n.supports_action(Action::Focus), "{name}");
            assert!(!n.supports_action(Action::Click), "{name}");
        }
        assert!(update.nodes.iter().all(|(_, n)| {
            let v = n.value().unwrap_or_default();
            !v.contains('☐') && !v.contains('☑')
        }));
    }

    /// #453: a task box's check mark is 3:1 on the box in the Text³
    /// palettes (both high-contrast ones too) and every bundled theme, in
    /// the text colour in high contrast; its edge is 3:1 on the preview in
    /// the Text³ palettes. Bundled themes edge every control in their
    /// border colour, below 3:1 (#191 covered the Text³ palettes only):
    /// the box keeps that edge, as their buttons and settings boxes do
    /// (#457).
    #[test]
    fn task_boxes_are_readable_in_every_theme() {
        use crate::dialogbuttons::contrast;
        let named = [
            ("light", &crate::theme::LIGHT),
            ("dark", &crate::theme::DARK),
            ("high contrast", &crate::theme::HIGH_CONTRAST),
            ("high contrast light", &crate::theme::LIGHT_HIGH_CONTRAST),
        ];
        let bundled = crate::themes::BUNDLED.map(|(id, _, p)| (id, p));
        for (n, (name, p)) in named.into_iter().chain(bundled).enumerate() {
            let ctx = egui::Context::default();
            let theme = if p.dark {
                egui::Theme::Dark
            } else {
                egui::Theme::Light
            };
            crate::theme::apply(&ctx, theme, p);
            let v = ctx.style_of(theme).visuals.widgets.inactive;
            assert_eq!(v.bg_stroke.color, p.control, "{name}: the control edge");
            if n < named.len() {
                let edge = contrast(v.bg_stroke.color, p.canvas);
                assert!(edge >= 3.0, "{name}: edge {edge:.2}:1 on {:?}", p.canvas);
            }
            let mark = contrast(v.fg_stroke.color, v.bg_fill);
            assert!(mark >= 3.0, "{name}: mark {mark:.2}:1 on {:?}", v.bg_fill);
            if p.high_contrast {
                assert_eq!(v.fg_stroke.color, p.text, "{name}");
            }
        }
    }

    /// #443: out of view, a heading is a screen reader node of its own
    /// and the blocks up to the next heading are one, their texts in
    /// order; a run stops at the end of the range asked for.
    #[test]
    fn spoken_runs_are_headings_and_the_blocks_between() {
        let blocks = text3_markdown::parse(
            "# One\n\nFirst paragraph.\n\n---\n\n- item a\n- item b\n\n\
             ## Two\n\n---\n\n## Three\n\n```\ncode\n```\n\n> quoted\n",
        );
        let spoken = super::Spoken::new(&blocks);
        let n = blocks.len();
        let mut runs = Vec::new();
        let mut i = 0;
        while i < n {
            let (run, level, text) = spoken.run(i, n);
            i = run.end;
            runs.push((run, level, text.to_owned()));
        }
        assert_eq!(
            runs,
            [
                (0..1, Some(1), "One".to_owned()),
                (1..4, None, "First paragraph.\nitem a item b".to_owned()),
                (4..5, Some(2), "Two".to_owned()),
                (5..6, None, String::new()),
                (6..7, Some(2), "Three".to_owned()),
                (7..9, None, "code\nquoted".to_owned()),
            ]
        );
        // Up to the end of the range only.
        assert_eq!(spoken.run(1, 3), (1..3, None, "First paragraph."));
        assert_eq!(spoken.run(2, 4), (2..4, None, "item a item b"));
    }

    /// #443: a run out of view is at most `RUN_BLOCKS` blocks and
    /// `RUN_BYTES` of text, split between blocks; a longer block is a run
    /// of its own, whole.
    #[test]
    fn spoken_runs_are_capped() {
        use super::{RUN_BLOCKS, RUN_BYTES};
        let runs = |md: &str| {
            let blocks = text3_markdown::parse(md);
            let spoken = super::Spoken::new(&blocks);
            let mut out = Vec::new();
            let mut i = 0;
            while i < blocks.len() {
                let (run, _, text) = spoken.run(i, blocks.len());
                i = run.end;
                out.push((run.len(), text.len()));
            }
            out
        };
        let short: String = (0..RUN_BLOCKS + 8)
            .map(|k| format!("p{k:02}\n\n"))
            .collect();
        assert_eq!(
            runs(&short),
            [(RUN_BLOCKS, RUN_BLOCKS * 4 - 1), (8, 8 * 4 - 1)]
        );
        // 1000-byte paragraphs: four fit in 4096 bytes with their breaks.
        let para = "a".repeat(999);
        let long: String = (0..6).map(|_| format!("{para}\n\n")).collect();
        assert_eq!(runs(&long), [(4, 4 * 1000 - 1), (2, 2 * 1000 - 1)]);
        let huge = format!("short\n\n{}\n\nafter\n", "b".repeat(RUN_BYTES * 2));
        assert_eq!(runs(&huge), [(1, 5), (1, RUN_BYTES * 2), (1, 5)]);
    }

    /// #331: a tall narrow image keeps its natural width even though its
    /// texture is scaled to the 4096 px limit; wide images still narrow.
    #[test]
    fn images_lay_out_at_their_natural_size() {
        use eframe::egui::vec2;
        let tall = super::image_size(vec2(100.0, 8000.0), 2.0, 600.0);
        assert_eq!(tall, vec2(50.0, 4000.0));
        let wide = super::image_size(vec2(2000.0, 1000.0), 1.0, 500.0);
        assert_eq!(wide, vec2(500.0, 250.0));
    }

    /// Gantt bar edges reach 3:1 on the canvas in every theme (fills are
    /// never the only cue: hatching, dashed borders).
    #[test]
    fn gantt_colours_are_readable_in_every_theme() {
        use crate::theme::Palette;
        let mut palettes: Vec<&Palette> = vec![
            &crate::theme::LIGHT,
            &crate::theme::DARK,
            &crate::theme::HIGH_CONTRAST,
            &crate::theme::LIGHT_HIGH_CONTRAST,
        ];
        let (bundled, _) = crate::themes::all(None);
        palettes.extend(bundled.iter().map(|t| t.palette));
        for p in palettes {
            let (_, outline, active, done) = super::gantt_colours(p);
            for c in [outline, active, done] {
                assert!(
                    crate::dialogbuttons::contrast(c, p.canvas) >= 3.0,
                    "{c:?} on {:?}",
                    p.canvas
                );
            }
        }
    }

    /// Pie slice colours reach 3:1 on the canvas in every theme, and
    /// neighbours differ (Mermaid pie, roadmap).
    #[test]
    fn pie_colours_are_readable_in_every_theme() {
        use crate::theme::Palette;
        let mut palettes: Vec<&Palette> = vec![
            &crate::theme::LIGHT,
            &crate::theme::DARK,
            &crate::theme::HIGH_CONTRAST,
        ];
        let (bundled, _) = crate::themes::all(None);
        palettes.extend(bundled.iter().map(|t| t.palette));
        for p in palettes {
            let cs = super::pie_colours(p);
            assert!(!cs.is_empty());
            for c in &cs {
                assert!(crate::dialogbuttons::contrast(*c, p.canvas) >= 3.0);
            }
            for w in cs.windows(2) {
                assert_ne!(w[0], w[1]);
            }
        }
    }

    /// Timeline, mind map and quadrant chart accents reach 3:1 where they
    /// are drawn, in every theme including both high-contrast ones: section
    /// and branch colours on the canvas, quadrant points on both fills.
    #[test]
    fn timeline_mindmap_and_quadrant_colours_are_readable_in_every_theme() {
        use crate::dialogbuttons::contrast;
        use crate::theme::Palette;
        let mut palettes: Vec<&Palette> = vec![
            &crate::theme::LIGHT,
            &crate::theme::DARK,
            &crate::theme::HIGH_CONTRAST,
            &crate::theme::LIGHT_HIGH_CONTRAST,
        ];
        let (bundled, _) = crate::themes::all(None);
        palettes.extend(bundled.iter().map(|t| t.palette));
        for p in palettes {
            for c in super::pie_colours(p) {
                assert!(contrast(c, p.canvas) >= 3.0, "{c:?} on {:?}", p.canvas);
            }
            let dot = super::quadrant_point(p);
            assert!(contrast(dot, p.canvas) >= 3.0, "{dot:?} on canvas");
            assert!(contrast(dot, p.surface) >= 3.0, "{dot:?} on surface");
            // Quadrant labels are small text: 4.5:1 on both fills.
            for bg in [p.canvas, p.surface] {
                let c = super::quadrant_label(p, bg);
                assert!(contrast(c, bg) >= 4.5, "label {c:?} on {bg:?}");
            }
            // Labels and node text: text and muted on canvas and surface.
            for (bg, min) in [(p.canvas, 4.5), (p.surface, 4.5)] {
                assert!(
                    contrast(p.text, bg) >= min,
                    "text {:?} on {bg:?}: {:.2}",
                    p.text,
                    contrast(p.text, bg)
                );
                assert!(
                    contrast(p.muted, bg) >= 3.0,
                    "muted {:?} on {bg:?}: {:.2}",
                    p.muted,
                    contrast(p.muted, bg)
                );
            }
        }
    }

    /// Screen readers hear the kind, the title or root and the counts.
    #[test]
    fn timeline_mindmap_and_quadrant_summaries_are_spoken() {
        let say = |tag: &str, code: &str| {
            let l = text3_i18n::Localizer::new(&[tag]).expect("locale");
            let (id, args) = super::chart_args(&laid(code)).expect("chart");
            let mut fa = text3_i18n::FluentArgs::new();
            for (k, v) in args {
                fa.set(k, v);
            }
            l.format(id, Some(&fa))
                .replace(['\u{2068}', '\u{2069}'], "")
        };
        let tl = "timeline\ntitle Releases\n2024 : Alpha : Beta\n2025 : 1.0\n";
        assert_eq!(
            say("en-US", tl),
            "Timeline, Releases. Periods: 2, events: 3."
        );
        assert_eq!(
            say("fi-FI", tl),
            "Aikajana, Releases. Jaksoja: 2, tapahtumia: 3."
        );
        assert_eq!(
            say("en-US", "timeline\n2024 : a\n"),
            "Timeline. Periods: 1, events: 1."
        );
        assert_eq!(
            say("en-US", "mindmap\n  root((Plan))\n    A\n    B\n      C\n"),
            "Mind map, Plan. Ideas: 3."
        );
        assert_eq!(
            say(
                "en-US",
                "quadrantChart\ntitle Effort\nQuick win: [0.2, 0.8]\nBig bet: [0.9, 0.7]\n"
            ),
            "Quadrant chart, Effort. Points: Quick win (0.2, 0.8), Big bet (0.9, 0.7)."
        );
        assert_eq!(
            say("en-US", "quadrantChart\nquadrant-1 Do\n"),
            "Quadrant chart. Points: 0."
        );
        // Other diagrams keep their own summaries.
        assert!(super::chart_args(&laid("pie\n\"a\": 1\n")).is_none());
    }

    /// The mind map layout stays inside its canvas, with every node box
    /// of positive size, at the app's sizes.
    #[test]
    fn mindmap_layout_fits_its_canvas() {
        let super::Laid::Mindmap(m, l) = laid(
            "mindmap\n  root((Text³))\n    Editing\n      Multiple cursors\n      Column editor\n    Files\n      Sessions\n    Markdown\n      id{{Mermaid}}\n",
        ) else {
            panic!("mind map");
        };
        assert_eq!(l.boxes.len(), m.nodes.len());
        for b in &l.boxes {
            assert!(b.2 > 0.0 && b.3 > 0.0);
            assert!(b.0 - b.2 / 2.0 >= -0.01 && b.0 + b.2 / 2.0 <= l.width + 0.01);
        }
        // The circle root is as wide as it is tall.
        assert_eq!(l.boxes[0].2, l.boxes[0].3);
    }

    fn laid(code: &str) -> super::Laid {
        use text3_markdown::mermaid::{self, Diagram as D};
        let sp = mermaid::Spacing::for_font(14.0);
        let mut measure = |t: &str| (t.chars().count() as f32 * 7.0, 14.0);
        match mermaid::parse_diagram(code).expect("parses") {
            D::Flowchart(fc) => {
                let l = mermaid::layout(&fc, sp, &mut measure).expect("layout");
                super::Laid::Flow(fc, l)
            }
            D::Sequence(sq) => {
                let l = mermaid::sequence::layout(&sq, sp, &mut measure);
                super::Laid::Seq(sq, l)
            }
            D::State(sd) => {
                let l = mermaid::state::layout(&sd, sp, &mut measure).expect("layout");
                super::Laid::State(sd, l)
            }
            D::Class(cd) => {
                let l = mermaid::class::layout(&cd, sp, &mut measure).expect("layout");
                super::Laid::Class(cd, l)
            }
            D::Pie(pie) => super::Laid::Pie(pie),
            D::Journey(j) => super::Laid::Journey(j),
            D::Gantt(g) => super::Laid::Gantt(g),
            D::Timeline(t) => super::Laid::Timeline(t),
            D::Mindmap(m) => {
                let l = super::mind_layout(&m, 14.0, &mut measure);
                super::Laid::Mindmap(m, l)
            }
            D::Quadrant(q) => super::Laid::Quadrant(q),
            D::Er(er) => {
                let l = mermaid::class::layout(&er.cd, sp, &mut measure).expect("layout");
                super::Laid::Er(er, l)
            }
        }
    }

    fn spoken(tag: &str, code: &str) -> String {
        let l = text3_i18n::Localizer::new(&[tag]).expect("locale");
        let (id, counts) = super::diagram_summary(&laid(code));
        let mut args = text3_i18n::FluentArgs::new();
        for (k, n) in counts {
            args.set(k, n as i64);
        }
        l.format(id, Some(&args))
            .replace(['\u{2068}', '\u{2069}'], "")
    }

    #[test]
    fn diagrams_are_summarised_for_screen_readers() {
        let flow = "flowchart TD\n  A[Start] --> B{Ok?}\n  B -->|yes| C[Done]\n  B -- no --> A\n";
        assert_eq!(spoken("en-US", flow), "Flowchart. Nodes: 3, links: 3.");
        assert_eq!(
            spoken("fi-FI", flow),
            "Vuokaavio. Solmuja: 3, yhteyksiä: 3."
        );
        let seq =
            "sequenceDiagram\n  Alice->>Bob: Hi\n  Note over Bob: thinks\n  Bob-->>Alice: Hello\n";
        assert_eq!(
            spoken("en-US", seq),
            "Sequence diagram. Participants: 2, messages: 2."
        );
        let state = "stateDiagram-v2\n  [*] --> Idle\n  Idle --> Busy\n  state Busy {\n    [*] --> Work\n  }\n  Busy --> [*]\n  note right of Idle: waits\n";
        assert_eq!(
            spoken("en-US", state),
            "State diagram. States: 3, transitions: 4."
        );
        let class = "classDiagram\n  Animal <|-- Duck\n  Animal <|-- Fish\n  class Zoo\n";
        assert_eq!(
            spoken("en-US", class),
            "Class diagram. Classes: 4, relationships: 2."
        );
    }

    #[test]
    fn code_block_colours() {
        let p = crate::theme::DARK;
        let code = "fn main() { let s = \"ä\"; }";
        let ctx = egui::Context::default();
        // The grammar is compiled in the background (#573).
        let start = std::time::Instant::now();
        let spans = loop {
            if let Some(s) = super::spans_for(&ctx, text3_language::Lang::Rust, code, true) {
                break s;
            }
            assert!(start.elapsed().as_secs() < 30, "never coloured");
            std::thread::sleep(std::time::Duration::from_millis(2));
        };
        assert!(!spans.is_empty());
        let font = super::FontId::monospace(12.0);
        let job = super::highlighted_job(code, &spans, font.clone(), &p);
        assert_eq!(job.text, code, "text unchanged");
        let colours: std::collections::HashSet<_> =
            job.sections.iter().map(|s| s.format.color).collect();
        assert!(colours.len() >= 3, "keyword, string and plain text differ");
        // Drawn before its colours are in, the block has the same size:
        // nothing moves when they arrive (#573).
        let code = "fn main() {\n    let s = \"ä\"; // note\n    s.len()\n}";
        let spans = loop {
            if let Some(s) = super::spans_for(&ctx, text3_language::Lang::Rust, code, true) {
                break s;
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
        };
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            let painter = ui.painter();
            let plain = painter.layout_job(super::highlighted_job(code, &[], font.clone(), &p));
            let coloured =
                painter.layout_job(super::highlighted_job(code, &spans, font.clone(), &p));
            assert_eq!(plain.size(), coloured.size());
            assert_eq!(plain.rows.len(), coloured.rows.len());
        });
        out.textures_delta.clear();
    }
    #[test]
    fn mermaid_notes_exist_in_every_locale() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../locales");
        let mut seen = 0;
        for entry in std::fs::read_dir(dir).expect("locales") {
            let path = entry.expect("entry").path().join("main.ftl");
            let ftl = std::fs::read_to_string(&path).expect("main.ftl");
            for id in [
                "preview-mermaid-unsupported-type",
                "preview-mermaid-unsupported-syntax",
                "preview-mermaid-too-large",
            ] {
                assert!(ftl.contains(&format!("\n{id} = ")), "{id} in {path:?}");
            }
            seen += 1;
        }
        assert_eq!(seen, 26);
    }

    /// A block an edit left alone is found in the new model; an edited
    /// one is not (#387).
    #[test]
    fn same_block_across_an_edit() {
        use super::same_block;
        let old = [1, 2, 3, 4, 5];
        // Block 1 edited: blocks before stay, blocks after stay.
        let edited = [1, 9, 3, 4, 5];
        assert_eq!(same_block(&old, &edited, 0), Some(0));
        assert_eq!(same_block(&old, &edited, 1), None);
        assert_eq!(same_block(&old, &edited, 3), Some(3));
        // Two blocks inserted above, one removed.
        let grown = [1, 7, 8, 2, 3, 4, 5];
        assert_eq!(same_block(&old, &grown, 3), Some(5));
        assert_eq!(same_block(&old, &grown, 0), Some(0));
        let shrunk = [1, 3, 4, 5];
        assert_eq!(same_block(&old, &shrunk, 4), Some(3));
        assert_eq!(same_block(&old, &shrunk, 1), None);
        // Unchanged, emptied, and equal neighbours.
        assert_eq!(same_block(&old, &old, 4), Some(4));
        assert_eq!(same_block(&old, &[], 2), None);
        assert_eq!(same_block(&[6, 6, 6], &[6, 6, 6, 6], 2), Some(2));
        assert_eq!(same_block(&[6, 6, 6, 6], &[6, 6, 6], 3), Some(2));
        assert_eq!(same_block(&[6, 6, 6, 6], &[6, 6, 7], 3), None);
    }

    #[test]
    fn heading_slugs() {
        assert_eq!(super::slug("Getting Started!"), "getting-started");
        assert_eq!(super::slug("  Ääkköset & more "), "ääkköset--more");
    }
}
