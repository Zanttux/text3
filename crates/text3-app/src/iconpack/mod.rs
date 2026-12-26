//! Icon packs (#937): one text file, `icons/<pack>/pack.icons` in the
//! settings folder, with the same stroke primitives the built-in icons
//! use (lines, closed polygons, cubic Béziers and circles on the 16 px
//! grid, see `icons.rs`). No SVG or image renderer. Strokes take the
//! palette's colour and width, so a pack follows dark, light and high
//! contrast. Only the chosen pack is read, once, before the first frame;
//! an icon the pack lacks or gets wrong is drawn by the built-in one.
//!
//! ```text
//! name = My icons
//! author = Me
//! [file.save]                 # an icon id, see the wiki page
//! closed 2.5 2.5 13.5 2.5 13.5 13.5 2.5 13.5
//! line 5 8 11 8
//! curve 3 3  6 0  10 0  13 3
//! circle 8 8 3
//! ```
//!
//! A pack owns its icons (`Arc`), so replacing or dropping it frees them.

use std::collections::HashMap;
use std::path::Path;
use std::sync::RwLock;

use std::sync::Arc;

use crate::icons::{Icon, OwnedSeg, Seg};
use crate::themes;

/// The largest pack file.
pub const MAX_KB: u64 = 64;
/// Icons read from one file; the rest are skipped.
pub const MAX_ICONS: usize = 200;
/// Segments in one icon; an icon with more is skipped.
pub const MAX_SEGMENTS: usize = 64;
/// Points in one line or polygon.
pub const MAX_POINTS: usize = 32;
/// Packs listed from the `icons` folder.
pub const MAX_PACKS: usize = 100;
/// Coordinates may lie this far outside the 16 px grid (-2 to 18).
pub const MARGIN: f32 = 2.0;
/// The file inside each pack folder.
pub const FILE: &str = "pack.icons";

/// Why an icon was left out of a pack.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Why {
    /// A line the format does not know, or numbers that do not parse.
    Syntax,
    /// A coordinate or radius outside the allowed range.
    Range,
    /// More than [`MAX_SEGMENTS`] segments, or [`MAX_POINTS`] points.
    TooBig,
    /// The same id twice (the first is kept).
    Duplicate,
    /// Past the first [`MAX_ICONS`] icons.
    TooMany,
}

/// An icon that was left out, and where in the file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Skipped {
    pub id: String,
    pub line: usize,
    pub why: Why,
}

/// A file that could not be used at all.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PackError {
    /// Larger than [`MAX_KB`] KB.
    TooLarge,
    /// Not UTF-8 text.
    Encoding,
    /// Missing, not a regular file or unreadable.
    Read(String),
}

/// A parsed pack.
#[derive(Debug, Default)]
pub struct Pack {
    pub name: Option<String>,
    pub author: Option<String>,
    icons: HashMap<String, Arc<[OwnedSeg]>>,
    pub skipped: Vec<Skipped>,
}

impl Pack {
    /// The pack's drawing of `id`, if it has a valid one.
    pub fn get(&self, id: &str) -> Option<Icon> {
        self.icons.get(id).map(|i| Icon::Pack(i.clone()))
    }

    /// The strokes of `id` (tests).
    #[cfg(test)]
    pub fn segs(&self, id: &str) -> Option<&Arc<[OwnedSeg]>> {
        self.icons.get(id)
    }

    /// Icons in the pack (tests).
    #[cfg(test)]
    pub fn len(&self) -> usize {
        self.icons.len()
    }

    #[cfg(test)]
    pub fn is_empty(&self) -> bool {
        self.icons.is_empty()
    }
}

fn in_range(v: f32) -> bool {
    v.is_finite() && (-MARGIN..=crate::icons::GRID + MARGIN).contains(&v)
}

/// One segment line: `line|closed|curve|circle` and its numbers.
fn segment(text: &str) -> Result<OwnedSeg, Why> {
    let mut words = text.split_whitespace();
    let kind = words.next().ok_or(Why::Syntax)?;
    let nums: Vec<f32> = words
        .map(|w| w.parse::<f32>().map_err(|_| Why::Syntax))
        .collect::<Result<_, _>>()?;
    let points = |n: &[f32]| -> Result<Vec<(f32, f32)>, Why> {
        if !n.len().is_multiple_of(2) {
            return Err(Why::Syntax);
        }
        if n.len() / 2 > MAX_POINTS {
            return Err(Why::TooBig);
        }
        if !n.iter().all(|v| in_range(*v)) {
            return Err(Why::Range);
        }
        Ok(n.chunks(2).map(|c| (c[0], c[1])).collect())
    };
    match kind {
        "line" | "closed" => {
            let p = points(&nums)?;
            let min = if kind == "line" { 2 } else { 3 };
            if p.len() < min {
                return Err(Why::Syntax);
            }
            let p = p.into_boxed_slice();
            Ok(if kind == "line" {
                OwnedSeg::Line(p)
            } else {
                OwnedSeg::Closed(p)
            })
        }
        "curve" => {
            let p = points(&nums)?;
            <[(f32, f32); 4]>::try_from(p)
                .map(OwnedSeg::Curve)
                .map_err(|_| Why::Syntax)
        }
        "circle" => {
            let [x, y, r] = nums[..] else {
                return Err(Why::Syntax);
            };
            if !(in_range(x) && in_range(y) && r.is_finite() && (0.1..=10.0).contains(&r)) {
                return Err(Why::Range);
            }
            Ok(OwnedSeg::Circle((x, y), r))
        }
        _ => Err(Why::Syntax),
    }
}

fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'.')
}

/// Parse a pack. Never fails: what cannot be used is listed in
/// [`Pack::skipped`], and those icons are drawn by the built-in set.
pub fn parse(text: &str) -> Pack {
    struct Block {
        id: String,
        line: usize,
        segs: Vec<OwnedSeg>,
        bad: Option<(usize, Why)>,
    }
    let mut pack = Pack::default();
    let mut block: Option<Block> = None;
    let mut blocks = 0usize;
    let finish = |pack: &mut Pack, b: Option<Block>| {
        let Some(b) = b else { return };
        if let Some((line, why)) = b.bad {
            pack.skipped.push(Skipped {
                id: b.id,
                line,
                why,
            });
        } else if b.segs.is_empty() {
            pack.skipped.push(Skipped {
                id: b.id,
                line: b.line,
                why: Why::Syntax,
            });
        } else {
            // A repeated id keeps the first drawing.
            match pack.icons.entry(b.id.clone()) {
                std::collections::hash_map::Entry::Occupied(_) => pack.skipped.push(Skipped {
                    id: b.id,
                    line: b.line,
                    why: Why::Duplicate,
                }),
                std::collections::hash_map::Entry::Vacant(v) => {
                    v.insert(b.segs.into());
                }
            }
        }
    };
    for (n, raw) in text.lines().enumerate() {
        let n = n + 1;
        let line = raw.split('#').next().unwrap_or_default().trim();
        if line.is_empty() {
            continue;
        }
        if let Some(id) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            finish(&mut pack, block.take());
            blocks += 1;
            let id = id.trim().to_owned();
            if blocks > MAX_ICONS {
                pack.skipped.push(Skipped {
                    id,
                    line: n,
                    why: Why::TooMany,
                });
                break;
            }
            let bad = (!valid_id(&id)).then_some((n, Why::Syntax));
            block = Some(Block {
                id,
                line: n,
                segs: Vec::new(),
                bad,
            });
            continue;
        }
        let Some(b) = block.as_mut() else {
            // Before the first icon: name and author, anything else is
            // ignored so that later versions can add keys.
            if let Some((k, v)) = line.split_once('=') {
                let v = v.trim();
                let v = v.chars().take(100).collect::<String>();
                match k.trim() {
                    "name" if !v.is_empty() => pack.name = Some(v),
                    "author" if !v.is_empty() => pack.author = Some(v),
                    _ => {}
                }
            }
            continue;
        };
        if b.bad.is_some() {
            continue;
        }
        if b.segs.len() >= MAX_SEGMENTS {
            b.bad = Some((n, Why::TooBig));
            continue;
        }
        match segment(line) {
            Ok(s) => b.segs.push(s),
            Err(why) => b.bad = Some((n, why)),
        }
    }
    finish(&mut pack, block.take());
    pack
}

/// Parse the bytes of a pack file: size and encoding are checked first.
pub fn parse_bytes(bytes: &[u8]) -> Result<Pack, PackError> {
    if bytes.len() as u64 > MAX_KB * 1024 {
        return Err(PackError::TooLarge);
    }
    let text = std::str::from_utf8(bytes).map_err(|_| PackError::Encoding)?;
    Ok(parse(text.strip_prefix('\u{feff}').unwrap_or(text)))
}

/// A plain folder name: never a path out of the icons folder, nor a
/// Windows device.
fn plain_name(name: &str) -> bool {
    !name.is_empty()
        && !themes::is_device_name(name)
        && Path::new(name)
            .file_name()
            .is_some_and(|n| n == std::ffi::OsStr::new(name))
}

/// Read the chosen pack, `config_dir/icons/<name>/pack.icons`: one
/// bounded read of one regular file.
pub fn load(config_dir: &Path, name: &str) -> Result<Pack, PackError> {
    if !plain_name(name) {
        return Err(PackError::Read("not a folder name".into()));
    }
    let path = config_dir.join("icons").join(name).join(FILE);
    let read = |e: std::io::Error| PackError::Read(e.to_string());
    let (f, _) = themes::open_regular(&path)
        .map_err(read)?
        .ok_or_else(|| PackError::Read("not a regular file".into()))?;
    let bytes = themes::read_bounded_kb(f, MAX_KB).map_err(read)?;
    parse_bytes(&bytes)
}

/// The pack folders in `config_dir/icons` (those with a pack file), by
/// name, at most [`MAX_PACKS`]. Lists a folder: the shell calls it on a
/// background thread only.
pub fn list(config_dir: &Path) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(config_dir.join("icons")) else {
        return Vec::new();
    };
    let mut names: Vec<String> = entries
        .filter_map(Result::ok)
        .filter(|e| e.path().join(FILE).is_file())
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|n| plain_name(n))
        .collect();
    names.sort();
    names.truncate(MAX_PACKS);
    names
}

static ACTIVE: RwLock<Option<Arc<Pack>>> = RwLock::new(None);

/// Make `pack` (or none) the one the chrome draws with; the one it
/// replaces is freed once nothing draws with it.
pub fn set_active(pack: Option<Pack>) {
    *ACTIVE
        .write()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = pack.map(Arc::new);
}

/// `id`'s drawing: the active pack's if it has one, else `builtin`.
pub fn themed(id: &str, builtin: &'static [Seg]) -> Icon {
    let active = ACTIVE
        .read()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    pick(active.as_deref(), id, builtin)
}

/// [`themed`] for a given pack.
pub fn pick(pack: Option<&Pack>, id: &str, builtin: &'static [Seg]) -> Icon {
    pack.and_then(|p| p.get(id))
        .unwrap_or(Icon::Builtin(builtin))
}

/// Ids besides the commands' own (`MenuAction::command_id`); the code
/// uses them as literals, the wiki lists them (tests tie the two).
#[cfg(test)]
pub const EXTRA_IDS: [&str; 4] = ["tab.new", "tab.pin", "tab.read-only", "toolbar.more"];

#[cfg(test)]
mod tests;
