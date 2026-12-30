//! Colour themes: the bundled ones and user themes from
//! `<config>/themes/*.theme`.
//!
//! Bundled themes re-create the published colour palettes of popular
//! terminal and editor schemes (all MIT licensed, credited in
//! docs/THEMES.md); a few colours are adjusted so text reaches WCAG AA
//! (4.5:1) and syntax colours at least 3:1 on the background, which the
//! tests check. "Classic" is Text³'s own light scheme in the style of
//! Notepad++'s default colours (no Notepad++ files are used).
//!
//! User theme format, one `key = value` per line (`#` starts a comment):
//! `name`, `dark` (true/false), and colours as `#RRGGBB` for the keys
//! [`slot`] accepts. Missing colours come from the Text³ light or dark
//! theme. The wiki page docs/wiki/Make-your-own-theme.md documents the
//! format; tests check its key table and example against this parser.

use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use eframe::egui::Color32;

use crate::dialogbuttons::{contrast_of, luminance};
use crate::theme::{DARK, LIGHT, Palette, Syntax, UiKeys};

/// A selectable theme.
#[derive(Debug, Clone)]
pub struct ThemeEntry {
    /// Stable identifier saved in the settings (`user:<file stem>` for
    /// user themes).
    pub id: String,
    pub name: String,
    pub palette: &'static Palette,
    /// The weakest colour pair of a user theme that is hard to read
    /// (#966); `None` for a readable or a bundled theme, and until the
    /// themes folder is read.
    pub low_contrast: Option<LowContrast>,
}

/// A colour of a theme with too little contrast against the canvas.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LowContrast {
    /// The colour's key in the theme file.
    pub key: &'static str,
    /// WCAG contrast ratio against `canvas`.
    pub ratio: f32,
    /// The ratio it should have.
    pub needed: f32,
}

impl LowContrast {
    /// The ratio with one decimal, rounded down: a ratio that is too low
    /// never reads as the one needed.
    pub fn ratio_text(&self) -> String {
        format!("{:.1}", (self.ratio * 10.0).floor() / 10.0)
    }
}

/// The weakest pair of `p` under its limit, by how much of the needed
/// contrast it has: text 4.5:1, line numbers, controls and code colours
/// 3:1, all on the canvas.
pub fn low_contrast(p: &Palette) -> Option<LowContrast> {
    let s = &p.syntax;
    [
        ("text", p.text, 4.5),
        ("muted", p.muted, 3.0),
        ("line-number-active", p.line_number_active_colour(), 3.0),
        ("control", p.control, 3.0),
        ("keyword", s.keyword, 3.0),
        ("string", s.string, 3.0),
        ("escape", s.escape, 3.0),
        ("comment", s.comment, 3.0),
        ("number", s.number, 3.0),
        ("function", s.function, 3.0),
        ("type", s.type_, 3.0),
        ("tag", s.tag, 3.0),
        ("attribute", s.attribute, 3.0),
    ]
    .into_iter()
    .map(|(key, c, needed)| LowContrast {
        key,
        ratio: crate::dialogbuttons::contrast(c, p.canvas),
        needed,
    })
    .filter(|l| l.ratio < l.needed)
    .min_by(|a, b| (a.ratio / a.needed).total_cmp(&(b.ratio / b.needed)))
}

/// The colour for a warning drawn on `ground` in the theme it is about:
/// `warning`, or `text`, or black or white, whichever is readable first.
pub fn readable_warning(p: &Palette, ground: Color32) -> Color32 {
    let contrast = crate::dialogbuttons::contrast;
    let plain = if contrast(Color32::BLACK, ground) > contrast(Color32::WHITE, ground) {
        Color32::BLACK
    } else {
        Color32::WHITE
    };
    [p.warning, p.text]
        .into_iter()
        .find(|c| contrast(*c, ground) >= 4.5)
        .unwrap_or(plain)
}

const fn hex(v: u32) -> Color32 {
    Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

/// The palette with its find match colour set (`match`).
const fn with_find_match(p: Palette, c: u32) -> Palette {
    Palette {
        ui: UiKeys {
            find_match: Some(hex(c)),
            ..UiKeys::NONE
        },
        ..p
    }
}

/// The palette with its selection colour set (`selection`).
const fn with_selection(p: Palette, c: u32) -> Palette {
    Palette {
        ui: UiKeys {
            selection: Some(hex(c)),
            ..p.ui
        },
        ..p
    }
}

#[allow(clippy::too_many_arguments)]
const fn theme(
    dark: bool,
    canvas: u32,
    surface: u32,
    text: u32,
    muted: u32,
    accent: u32,
    border: u32,
    control: u32,
    error: u32,
    warning: u32,
    syn: [u32; 9],
) -> Palette {
    Palette {
        dark,
        canvas: hex(canvas),
        surface: hex(surface),
        text: hex(text),
        muted: hex(muted),
        accent: hex(accent),
        border: hex(border),
        control: hex(control),
        high_contrast: false,
        ui: UiKeys::NONE,
        error: hex(error),
        warning: hex(warning),
        syntax: Syntax {
            keyword: hex(syn[0]),
            string: hex(syn[1]),
            escape: hex(syn[2]),
            comment: hex(syn[3]),
            number: hex(syn[4]),
            function: hex(syn[5]),
            type_: hex(syn[6]),
            tag: hex(syn[7]),
            attribute: hex(syn[8]),
        },
    }
}

// After border: control, the button, field and check box edges, at least
// 3.1:1 on canvas and surface: the border mixed toward the text by the
// smallest step that gets there, as [`derive_control`] does for user
// themes: six match it exactly, One Dark is 3 levels and Gruvbox (its own
// gray #928374) 4 levels away (#457).
// syn: keyword, string, escape, comment, number, function, type, tag, attribute
static SOLARIZED_DARK: Palette = with_selection(
    with_find_match(
        theme(
            true,
            0x002b36,
            0x073642,
            0x93a1a1,
            0x839496,
            0x268bd2,
            0x0d4b5c,
            0x638288,
            0xdc322f,
            0xb58900,
            [
                0x859900, 0x2aa198, 0xcb4b16, 0x6c8791, 0xd33682, 0x268bd2, 0xb58900, 0x268bd2,
                0x6c71c4,
            ],
        ),
        0x1d3a2d,
    ),
    // #991: the accent tint made selected text 3.7:1; this keeps 4.5:1.
    0x023a54,
);
static SOLARIZED_LIGHT: Palette = with_selection(
    with_find_match(
        theme(
            false,
            0xfdf6e3,
            0xeee8d5,
            // Solarized base01 (#586e75) darkened a step: 4.39:1 on the surface
            // fell short of 4.5:1 for body text.
            0x556a71,
            0x6f8187,
            0x1f6fb0,
            0xd9d2c0,
            0x778586,
            0xc42a24,
            0x8a6800,
            [
                0x6b7a00, 0x1f7a73, 0xb0410f, 0x76878d, 0xc42a72, 0x1f6fb0, 0x8a6800, 0x1f6fb0,
                0x5a5fb0,
            ],
        ),
        0xf2e8cc,
    ),
    // #991: 3.5:1 with the accent tint.
    0xcfeafc,
);
static DRACULA: Palette = theme(
    true,
    0x282a36,
    0x21222c,
    0xf8f8f2,
    0x7a88b8,
    0xbd93f9,
    0x44475a,
    0x737582,
    0xff5555,
    0xf1fa8c,
    [
        0xff79c6, 0xf1fa8c, 0xff79c6, 0x7a88b8, 0xbd93f9, 0x50fa7b, 0x8be9fd, 0xff79c6, 0x50fa7b,
    ],
);
static NORD: Palette = with_find_match(
    theme(
        true,
        0x2e3440,
        0x3b4252,
        0xd8dee9,
        0x8a96ae,
        0x88c0d0,
        0x4c566a,
        0x8890a1,
        0xbf616a,
        0xebcb8b,
        [
            0x81a1c1, 0xa3be8c, 0xebcb8b, 0x8a96ae, 0xb48ead, 0x88c0d0, 0x8fbcbb, 0x81a1c1,
            0x8fbcbb,
        ],
    ),
    0x656056,
);
static GRUVBOX_DARK: Palette = theme(
    true,
    0x282828,
    0x3c3836,
    0xebdbb2,
    0xa89984,
    0xfe8019,
    0x504945,
    0x928374,
    0xfb4934,
    0xfabd2f,
    [
        0xfb4934, 0xb8bb26, 0xfe8019, 0x928374, 0xd3869b, 0x8ec07c, 0xfabd2f, 0x83a598, 0x8ec07c,
    ],
);
static ONE_DARK: Palette = with_selection(
    with_find_match(
        theme(
            true,
            0x282c34,
            0x21252b,
            0xabb2bf,
            0x848b98,
            0x61afef,
            0x3e4451,
            0x737984,
            0xe06c75,
            0xe5c07b,
            [
                0xc678dd, 0x98c379, 0x56b6c2, 0x848b98, 0xd19a66, 0x61afef, 0xe5c07b, 0xe06c75,
                0xd19a66,
            ],
        ),
        // #952: the warning tint made text 2.9:1; this keeps 4.6:1.
        0x4a4326,
    ),
    // #991: 3.8:1 with the accent tint.
    0x2f455c,
);
static TOMORROW_NIGHT: Palette = with_find_match(
    theme(
        true,
        0x1d1f21,
        0x282a2e,
        0xc5c8c6,
        0x969896,
        0x81a2be,
        0x373b41,
        0x737679,
        0xcc6666,
        0xf0c674,
        [
            0xb294bb, 0xb5bd68, 0xde935f, 0x969896, 0xde935f, 0x81a2be, 0xf0c674, 0xcc6666,
            0x8abeb7,
        ],
    ),
    0x5c513a,
);
static CLASSIC: Palette = theme(
    false,
    0xffffff,
    0xf0f0f0,
    0x000000,
    0x767676,
    0x0078d7,
    0xc8c8c8,
    0x888888,
    0xc00000,
    0x8a5200,
    [
        0x0000ff, 0x767676, 0xb05000, 0x008000, 0xb05000, 0x000080, 0x8000ff, 0x0000ff, 0xd00000,
    ],
);

/// Bundled themes (id, display name, palette); names are proper names
/// and not translated.
pub const BUNDLED: [(&str, &str, &Palette); 8] = [
    ("classic", "Classic (Notepad++ style)", &CLASSIC),
    ("solarized-light", "Solarized Light", &SOLARIZED_LIGHT),
    ("solarized-dark", "Solarized Dark", &SOLARIZED_DARK),
    ("dracula", "Dracula", &DRACULA),
    ("nord", "Nord", &NORD),
    ("gruvbox-dark", "Gruvbox Dark", &GRUVBOX_DARK),
    ("one-dark", "One Dark", &ONE_DARK),
    ("tomorrow-night", "Tomorrow Night", &TOMORROW_NIGHT),
];

/// Every colour key [`slot`] accepts, in the order the wiki lists them
/// (the tests check this list against the parser and the wiki page).
pub(crate) const COLOUR_KEY_ORDER: [&str; 40] = [
    "canvas",
    "surface",
    "text",
    "muted",
    "accent",
    "border",
    "control",
    "error",
    "warning",
    "keyword",
    "string",
    "escape",
    "comment",
    "number",
    "function",
    "type",
    "tag",
    "attribute",
    "tab-active",
    "tab-inactive",
    "tab-hover",
    "tab-accent",
    "gutter",
    "line-number-active",
    "current-line",
    "selection",
    "match",
    "match-current",
    "bracket-match",
    "sidebar",
    "toolbar",
    "statusbar",
    "minimap",
    "minimap-view",
    "diff-add",
    "diff-remove",
    "git-new",
    "git-modified",
    "git-deleted",
    "focus",
];

/// The palette colour a key sets.
fn slot<'a>(p: &'a mut Palette, key: &str) -> Option<&'a mut Color32> {
    Some(match key {
        "canvas" => &mut p.canvas,
        "surface" => &mut p.surface,
        "text" => &mut p.text,
        "muted" => &mut p.muted,
        "accent" => &mut p.accent,
        "border" => &mut p.border,
        "control" => &mut p.control,
        "error" => &mut p.error,
        "warning" => &mut p.warning,
        "keyword" => &mut p.syntax.keyword,
        "string" => &mut p.syntax.string,
        "escape" => &mut p.syntax.escape,
        "comment" => &mut p.syntax.comment,
        "number" => &mut p.syntax.number,
        "function" => &mut p.syntax.function,
        "type" => &mut p.syntax.type_,
        "tag" => &mut p.syntax.tag,
        "attribute" => &mut p.syntax.attribute,
        // Optional keys (#934): setting one fills its slot.
        "tab-active" => p.ui.tab_active.insert(Color32::BLACK),
        "tab-inactive" => p.ui.tab_inactive.insert(Color32::BLACK),
        "tab-hover" => p.ui.tab_hover.insert(Color32::BLACK),
        "tab-accent" => p.ui.tab_accent.insert(Color32::BLACK),
        "gutter" => p.ui.gutter.insert(Color32::BLACK),
        "line-number-active" => p.ui.line_number_active.insert(Color32::BLACK),
        "current-line" => p.ui.current_line.insert(Color32::BLACK),
        "selection" => p.ui.selection.insert(Color32::BLACK),
        "match" => p.ui.find_match.insert(Color32::BLACK),
        "match-current" => p.ui.find_match_current.insert(Color32::BLACK),
        "bracket-match" => p.ui.bracket_match.insert(Color32::BLACK),
        // Batch B (#935).
        "sidebar" => p.ui.sidebar.insert(Color32::BLACK),
        "toolbar" => p.ui.toolbar.insert(Color32::BLACK),
        "statusbar" => p.ui.statusbar.insert(Color32::BLACK),
        "minimap" => p.ui.minimap.insert(Color32::BLACK),
        "minimap-view" => p.ui.minimap_view.insert(Color32::BLACK),
        "diff-add" => p.ui.diff_add.insert(Color32::BLACK),
        "diff-remove" => p.ui.diff_remove.insert(Color32::BLACK),
        "git-new" => p.ui.git_new.insert(Color32::BLACK),
        "git-modified" => p.ui.git_modified.insert(Color32::BLACK),
        "git-deleted" => p.ui.git_deleted.insert(Color32::BLACK),
        "focus" => p.ui.focus.insert(Color32::BLACK),
        _ => return None,
    })
}

/// Whether `key` sets a colour.
fn is_colour_key(key: &str) -> bool {
    let mut p = DARK;
    slot(&mut p, key).is_some()
}

fn parse_hex(v: &str) -> Option<Color32> {
    let v = v.strip_prefix('#')?;
    (v.len() == 6 && v.is_ascii())
        .then(|| u32::from_str_radix(v, 16).ok())
        .flatten()
        .map(hex)
}

/// The font style bits a syntax colour key sets (#936).
fn style_slot<'a>(s: &'a mut crate::theme::SyntaxStyles, key: &str) -> Option<&'a mut u8> {
    Some(match key {
        "keyword" => &mut s.keyword,
        "string" => &mut s.string,
        "escape" => &mut s.escape,
        "comment" => &mut s.comment,
        "number" => &mut s.number,
        "function" => &mut s.function,
        "type" => &mut s.type_,
        "tag" => &mut s.tag,
        "attribute" => &mut s.attribute,
        _ => return None,
    })
}

/// Split a colour value: an optional `#RRGGBB`, then (syntax colours
/// only) any of `bold`, `italic`, `underline`. `Err(true)` is a bad style
/// word, `Err(false)` a bad colour. An empty value is a bad colour.
fn split_value(key: &str, v: &str) -> Result<(Option<Color32>, u8), bool> {
    let mut words = v.split_whitespace().peekable();
    let colour = match words.peek() {
        Some(w) if w.starts_with('#') => {
            let c = parse_hex(w).ok_or(false)?;
            words.next();
            Some(c)
        }
        Some(_) | None => None,
    };
    let mut bits = 0;
    let styled = style_slot(&mut Default::default(), key).is_some();
    for w in words {
        bits |= match w {
            "bold" if styled => crate::theme::font::BOLD,
            "italic" if styled => crate::theme::font::ITALIC,
            "underline" if styled => crate::theme::font::UNDERLINE,
            _ if colour.is_none() && !styled => return Err(false),
            _ => return Err(colour.is_some() || styled),
        };
    }
    if colour.is_none() && bits == 0 {
        return Err(false);
    }
    Ok((colour, bits))
}

/// Why a user theme did not parse. Lines count from 1. The shell words
/// these in the user's language (`theme-error-*`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    /// A line that is not `key = value`.
    Format { line: usize },
    /// A key that is not `name`, `dark` or a colour key.
    UnknownKey { line: usize, key: String },
    /// A colour key whose value is not `#RRGGBB`.
    Color { line: usize, key: String },
    /// A syntax colour key followed by something other than `bold`,
    /// `italic` or `underline` (#936).
    Style { line: usize, key: String },
    /// No `name`, or an empty one.
    Name,
}

/// A user theme file that was not loaded, and why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ThemeError {
    Parse {
        file: String,
        error: ParseError,
    },
    /// Larger than [`MAX_KB`] KB.
    TooLarge {
        file: String,
    },
    /// Not UTF-8 text.
    Encoding {
        file: String,
    },
    Read {
        file: String,
        reason: String,
    },
    /// Past the first [`MAX_FILES`] files.
    TooMany {
        file: String,
    },
}

impl ThemeError {
    /// The file the error is about.
    pub fn file(&self) -> &str {
        match self {
            Self::Parse { file, .. }
            | Self::TooLarge { file }
            | Self::Encoding { file }
            | Self::Read { file, .. }
            | Self::TooMany { file } => file,
        }
    }
}

/// User theme files read, in file name order.
pub const MAX_FILES: usize = 100;
/// Larger theme files are skipped and reported.
pub const MAX_KB: u64 = 64;

/// Parse a user theme. Errors name the first bad line.
pub fn parse(text: &str) -> Result<(String, Palette), ParseError> {
    let mut name = None;
    let mut dark = None;
    let mut colours: Vec<(String, Color32)> = Vec::new();
    let mut styles: Vec<(String, u8)> = Vec::new();
    for (n, raw) in text.lines().enumerate() {
        let line = n + 1;
        // `#` starts a comment at the start of a line or after a space;
        // colour values (`#RRGGBB`) follow `=` directly or after spaces.
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let Some((k, v)) = trimmed.split_once('=') else {
            return Err(ParseError::Format { line });
        };
        let (k, v) = (k.trim(), v.trim());
        let v = v.split(" #").next().unwrap_or(v).trim();
        match k {
            "name" if v.is_empty() => return Err(ParseError::Name),
            "name" => name = Some(v.chars().take(60).collect::<String>()),
            "dark" => dark = Some(v == "true"),
            _ if !is_colour_key(k) => {
                return Err(ParseError::UnknownKey {
                    line,
                    key: k.to_owned(),
                });
            }
            _ => {
                let (colour, bits) = split_value(k, v).map_err(|style| {
                    if style {
                        ParseError::Style {
                            line,
                            key: k.to_owned(),
                        }
                    } else {
                        ParseError::Color {
                            line,
                            key: k.to_owned(),
                        }
                    }
                })?;
                if let Some(c) = colour {
                    colours.push((k.to_owned(), c));
                }
                if bits != 0 {
                    styles.push((k.to_owned(), bits));
                }
            }
        }
    }
    let name = name.ok_or(ParseError::Name)?;
    let dark = dark.unwrap_or(true);
    let mut p = if dark { DARK } else { LIGHT };
    let has = |key: &str| colours.iter().any(|(k, _)| k == key);
    // Without its own control colour the edges come from the border,
    // made readable on the theme's canvas and surface (#457). A theme
    // that changes none of those colours keeps the base theme's edges.
    let derive = !has("control")
        && ["border", "text", "canvas", "surface"]
            .iter()
            .any(|k| has(k));
    for (k, c) in &colours {
        if let Some(slot) = slot(&mut p, k) {
            *slot = *c;
        }
    }
    for (k, bits) in &styles {
        if let Some(b) = style_slot(&mut p.ui.styles, k) {
            *b = *bits;
        }
    }
    if derive {
        p.control = derive_control(&p);
    }
    p.dark = dark;
    Ok((name, p))
}

/// Mixing steps from border (0) to text ([`CONTROL_STEPS`]).
const CONTROL_STEPS: u16 = 100;

/// The border mixed toward the text by `i` of [`CONTROL_STEPS`] steps,
/// rounded to the nearest level (step 0 is the border, the last the text).
fn control_mix(p: &Palette, i: u16) -> Color32 {
    let n = u32::from(CONTROL_STEPS);
    let i = u32::from(i.min(CONTROL_STEPS));
    let mix = |a: u8, b: u8| ((u32::from(a) * (n - i) + u32::from(b) * i + n / 2) / n) as u8;
    let (b, t) = (p.border, p.text);
    Color32::from_rgb(mix(b.r(), t.r()), mix(b.g(), t.g()), mix(b.b(), t.b()))
}

/// Whether an edge colour reaches 3.1:1 on both the canvas and the
/// surface (0.1 over WCAG's 3:1 for rounding), given their luminances.
fn control_reads(c: Color32, canvas: f32, surface: f32) -> bool {
    let l = luminance(c);
    contrast_of(l, canvas) >= 3.1 && contrast_of(l, surface) >= 3.1
}

/// The smallest mixing step whose colour reads on canvas and surface.
fn control_step(p: &Palette) -> Option<u16> {
    let (canvas, surface) = (luminance(p.canvas), luminance(p.surface));
    (0..=CONTROL_STEPS).find(|&i| control_reads(control_mix(p, i), canvas, surface))
}

/// Edge colour for buttons, fields and check boxes: the border mixed
/// toward the text by the smallest step that reaches 3.1:1 on both the
/// canvas and the surface, or the text colour when no mix gets there
/// (#457).
fn derive_control(p: &Palette) -> Color32 {
    control_step(p).map_or(p.text, |i| control_mix(p, i))
}

/// User palettes leaked so far. Reloads of the themes folder reuse an
/// equal one, so only a new or edited theme allocates (#420).
static LEAKED: Mutex<Vec<&'static Palette>> = Mutex::new(Vec::new());

/// A `'static` copy of `p`: the one leaked before if equal, else a new one.
fn intern(p: Palette) -> &'static Palette {
    let mut leaked = LEAKED.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(old) = leaked.iter().find(|old| ***old == p) {
        return old;
    }
    let new: &'static Palette = Box::leak(Box::new(p));
    leaked.push(new);
    new
}

/// How many leaked palettes equal `p` (test hook for #420).
#[cfg(test)]
fn leaked_equal_to(p: &Palette) -> usize {
    let leaked = LEAKED.lock().unwrap_or_else(PoisonError::into_inner);
    leaked.iter().filter(|old| ***old == *p).count()
}

/// Open `path` for reading and give it back only if it is a regular
/// file, with its length, checked on the open handle: nothing can swap
/// the file between the check and the read. On Unix the open does not
/// wait for a writer, so a FIFO (or a link to one) never blocks.
pub(crate) fn open_regular(path: &Path) -> std::io::Result<Option<(std::fs::File, u64)>> {
    let mut options = std::fs::OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NONBLOCK);
    }
    let f = options.open(path)?;
    let meta = f.metadata()?;
    Ok(meta.is_file().then_some((f, meta.len())))
}

/// At most [`MAX_KB`] KB of `f` (one byte more tells that it is larger),
/// however large the file has become since it was listed.
fn read_bounded(f: std::fs::File) -> std::io::Result<Vec<u8>> {
    read_bounded_kb(f, MAX_KB)
}

/// [`read_bounded`] for a limit of `kb` KB.
pub(crate) fn read_bounded_kb(f: std::fs::File, kb: u64) -> std::io::Result<Vec<u8>> {
    use std::io::Read;
    let mut buf = Vec::new();
    f.take(kb * 1024 + 1).read_to_end(&mut buf)?;
    Ok(buf)
}

/// Read and parse one user theme file.
fn load(path: &Path, file: String) -> Result<(String, Palette), ThemeError> {
    let read_error = |reason: String| ThemeError::Read {
        file: file.clone(),
        reason,
    };
    match open_regular(path) {
        Ok(Some((f, _))) => load_from(f, file),
        Ok(None) => Err(read_error("not a regular file".into())),
        Err(e) => Err(read_error(e.to_string())),
    }
}

/// Read and parse an open theme file.
pub(crate) fn load_from(f: std::fs::File, file: String) -> Result<(String, Palette), ThemeError> {
    let bytes = read_bounded(f).map_err(|e| ThemeError::Read {
        file: file.clone(),
        reason: e.to_string(),
    })?;
    if bytes.len() as u64 > MAX_KB * 1024 {
        return Err(ThemeError::TooLarge { file });
    }
    let Ok(text) = String::from_utf8(bytes) else {
        return Err(ThemeError::Encoding { file });
    };
    parse(&text).map_err(|error| ThemeError::Parse { file, error })
}

/// The bundled themes.
fn bundled() -> Vec<ThemeEntry> {
    BUNDLED
        .iter()
        .map(|(id, name, p)| ThemeEntry {
            id: (*id).to_owned(),
            name: (*name).to_owned(),
            palette: p,
            low_contrast: None,
        })
        .collect()
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// A user theme entry with the id `user:<stem>`.
/// An entry for a theme of an extension package (#942): the id names the
/// package and the file stem, the name shows the package id (checked
/// text, never the manifest's free text) in brackets.
pub(crate) fn package_entry(package: &str, stem: &str, (name, p): (String, Palette)) -> ThemeEntry {
    ThemeEntry {
        id: format!("ext:{package}/{stem}"),
        name: format!("{name} ({package})"),
        palette: intern(p),
        low_contrast: None,
    }
}

fn user_entry(stem: &str, (name, p): (String, Palette)) -> ThemeEntry {
    ThemeEntry {
        id: format!("user:{stem}"),
        name,
        palette: intern(p),
        low_contrast: None,
    }
}

/// Only a regular file is read: a folder is skipped, and a pipe would
/// block the read.
fn is_file(path: &Path) -> bool {
    std::fs::metadata(path).is_ok_and(|m| m.is_file())
}

#[cfg(test)]
thread_local! {
    /// Listings of a themes folder made on this thread (#501 tests).
    static FOLDER_READS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// How many times this thread listed a themes folder (#501 tests).
#[cfg(test)]
pub fn folder_reads() -> usize {
    FOLDER_READS.with(std::cell::Cell::get)
}

pub(crate) use text3_app::extinstall::is_device_name;

/// `a` and `b` are the same file (on a case-insensitive file system two
/// spellings of one name are).
fn same_file(a: &Path, b: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        match (std::fs::metadata(a), std::fs::metadata(b)) {
            (Ok(x), Ok(y)) => x.dev() == y.dev() && x.ino() == y.ino(),
            _ => false,
        }
    }
    #[cfg(not(unix))]
    {
        match (std::fs::canonicalize(a), std::fs::canonicalize(b)) {
            (Ok(x), Ok(y)) => x == y,
            _ => false,
        }
    }
}

/// What the first frame needs (#501): the bundled themes and, when `id`
/// names a user theme (`user:<stem>`), that one file from
/// `config_dir/themes`, without listing the folder. A missing file, or
/// one that is not a regular, non-empty file (no device such as Windows
/// `COM1`, no FIFO), gives the bundled themes alone, so the plain theme
/// is shown.
pub fn chosen(config_dir: Option<&Path>, id: Option<&str>) -> (Vec<ThemeEntry>, Vec<ThemeError>) {
    let mut out = bundled();
    let mut errors = Vec::new();
    if let Some((path, stem)) = chosen_path(config_dir, id)
        && let Ok(Some((f, len))) = open_regular(&path)
        && len > 0
    {
        match load_from(f, file_name(&path)) {
            Ok(theme) => out.push(user_entry(&stem, theme)),
            Err(e) => errors.push(e),
        }
    }
    (out, errors)
}

/// The file of the chosen user theme `id` (`user:<stem>`) and its stem:
/// a plain file name in `config_dir/themes`, never a path out of the
/// folder, nor a Windows device. `None` for a bundled theme (#933).
pub fn chosen_path(config_dir: Option<&Path>, id: Option<&str>) -> Option<(PathBuf, String)> {
    let stem = id?.strip_prefix("user:")?;
    let plain = !stem.is_empty()
        && !is_device_name(stem)
        && Path::new(stem)
            .file_name()
            .is_some_and(|n| n == std::ffi::OsStr::new(stem));
    if !plain {
        return None;
    }
    let path = config_dir?.join("themes").join(format!("{stem}.theme"));
    Some((path, stem.to_owned()))
}

/// `saved` is the file of the chosen user theme `id` (a save in a tab,
/// #933). Looks at the disk only for a `.theme` file.
pub fn is_chosen_file(config_dir: Option<&Path>, id: Option<&str>, saved: &Path) -> bool {
    saved.extension().is_some_and(|e| e == "theme")
        && chosen_path(config_dir, id).is_some_and(|(own, _)| same_file(&own, saved))
}

/// All themes: bundled, then user themes from `config_dir/themes`, and
/// the user theme files that did not load. Lists the folder: the shell
/// calls it on a background thread only (#501).
pub fn all(config_dir: Option<&Path>) -> (Vec<ThemeEntry>, Vec<ThemeError>) {
    let mut out = bundled();
    let mut errors = Vec::new();
    let Some(dir) = config_dir.map(|d| d.join("themes")) else {
        return (out, errors);
    };
    #[cfg(test)]
    FOLDER_READS.with(|n| n.set(n.get() + 1));
    let Ok(entries) = std::fs::read_dir(&dir) else {
        return (out, errors);
    };
    let mut files: Vec<_> = entries
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "theme"))
        .filter(|p| is_file(p))
        .collect();
    files.sort();
    let rest = files.split_off(files.len().min(MAX_FILES));
    for path in files {
        let stem = path
            .file_stem()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        match load(&path, file_name(&path)) {
            Ok(theme) => out.push(user_entry(&stem, theme)),
            Err(e) => errors.push(e),
        }
    }
    errors.extend(
        rest.iter()
            .map(|p| ThemeError::TooMany { file: file_name(p) }),
    );
    (out, errors)
}

/// [`all_with_chosen`], each user theme checked for contrast (#966). Runs
/// on the themes thread, never before the first frame.
pub fn all_keeping(
    config_dir: Option<&Path>,
    keep: Option<&str>,
) -> (Vec<ThemeEntry>, Vec<ThemeError>) {
    let (mut out, errors) = all_with_chosen(config_dir, keep);
    for t in out.iter_mut().filter(|t| t.id.starts_with("user:")) {
        t.low_contrast = low_contrast(t.palette);
    }
    (out, errors)
}

/// [`all`], keeping the chosen user theme `keep` (#501): the first
/// frame drew it from its own file ([`chosen`]), and it stays when the
/// folder listing misses it: past the first [`MAX_FILES`] files, or its
/// file name differs in case only (a case-insensitive file system).
fn all_with_chosen(
    config_dir: Option<&Path>,
    keep: Option<&str>,
) -> (Vec<ThemeEntry>, Vec<ThemeError>) {
    let (mut out, mut errors) = all(config_dir);
    let Some(id) = keep.filter(|id| id.starts_with("user:")) else {
        return (out, errors);
    };
    if out.iter().any(|t| t.id == id) {
        return (out, errors);
    }
    let (mut own, _) = chosen(config_dir, Some(id));
    if own.len() > BUNDLED.len()
        && let Some(entry) = own.pop()
    {
        // The same file listed under another spelling (a case-insensitive
        // file system), or reported as past the limit.
        let Some(dir) = config_dir.map(|d| d.join("themes")) else {
            return (out, errors);
        };
        let own_path = dir.join(format!("{}.theme", &id["user:".len()..]));
        let same = |file: &str| same_file(&dir.join(file), &own_path);
        out.retain(|t| {
            t.id.strip_prefix("user:")
                .is_none_or(|stem| !same(&format!("{stem}.theme")))
        });
        errors.retain(|e| !same(e.file()));
        out.push(entry);
    }
    (out, errors)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lum(c: Color32) -> f64 {
        let f = |v: u8| {
            let c = f64::from(v) / 255.0;
            if c <= 0.03928 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * f(c.r()) + 0.7152 * f(c.g()) + 0.0722 * f(c.b())
    }

    fn contrast(a: Color32, b: Color32) -> f64 {
        let (x, y) = (lum(a), lum(b));
        (x.max(y) + 0.05) / (x.min(y) + 0.05)
    }

    /// Slice 2 of the theme keys (#934): no bundled theme sets one, and
    /// every fallback is what the colour was before the keys existed, so
    /// bundled themes and old files draw as they did.
    #[test]
    fn unset_ui_keys_draw_as_before() {
        // The default tint puts their text under 4.5:1 on a match.
        const OWN_MATCH: [&str; 5] = [
            "one-dark",
            "solarized-dark",
            "solarized-light",
            "nord",
            "tomorrow-night",
        ];
        // And under 4.5:1 on the selection (#991).
        const OWN_SELECTION: [&str; 3] = ["one-dark", "solarized-dark", "solarized-light"];
        for (id, _, p) in BUNDLED {
            if OWN_MATCH.contains(&id) {
                // #952, #965, #991: only readable tints behind text.
                let own = UiKeys {
                    find_match: p.ui.find_match,
                    selection: p.ui.selection,
                    ..UiKeys::NONE
                };
                assert_eq!(p.ui, own, "{id}: sets only `match` and `selection`");
                assert_eq!(
                    p.ui.selection.is_some(),
                    OWN_SELECTION.contains(&id),
                    "{id}"
                );
                assert!(p.ui.find_match.is_some());
            } else {
                assert_eq!(p.ui, UiKeys::NONE, "{id}: sets no UI key");
            }
            assert_eq!(p.tab_active_bg(), p.canvas, "{id}");
            assert_eq!(p.tab_inactive_bg(), p.surface, "{id}");
            assert_eq!(p.tab_accent_colour(), p.accent, "{id}");
            assert_eq!(p.line_number_active_colour(), p.text, "{id}");
            if !OWN_MATCH.contains(&id) {
                assert_eq!(p.find_match_bg(), p.warning.gamma_multiply(0.35), "{id}");
            }
            assert_eq!(p.find_match_current_bg(), p.find_match_bg(), "{id}");
            assert_eq!(p.bracket_match_colour(), p.muted, "{id}");
            // Batch B (#935).
            assert_eq!(p.sidebar_bg(), p.surface, "{id}");
            assert_eq!(p.statusbar_bg(), p.surface, "{id}");
            assert_eq!(p.minimap_bg(), p.surface, "{id}");
            assert_eq!(p.diff_add_colour(), p.accent, "{id}");
            assert_eq!(p.diff_remove_colour(), p.error, "{id}");
            assert_eq!(p.change_added_colour(), p.accent, "{id}");
            assert_eq!(p.change_modified_colour(), p.accent, "{id}");
            assert_eq!(p.change_deleted_colour(), p.error, "{id}");
            assert!(
                p.ui.toolbar.is_none() && p.ui.minimap_view.is_none(),
                "{id}"
            );
            let old_selection = if p.high_contrast && !p.dark {
                hex(0xD6DFBF)
            } else {
                p.accent.gamma_multiply(0.3)
            };
            if !OWN_SELECTION.contains(&id) {
                assert_eq!(p.selection(), old_selection, "{id}");
            }
        }
        // A file with only the old keys leaves the new ones unset.
        let (_, p) = parse("name = Old\ncanvas = #101010\naccent = #88AA66\n").unwrap();
        assert_eq!(p.ui, UiKeys::NONE);
        assert_eq!(p.selection(), p.accent.gamma_multiply(0.3));
    }

    /// Each new key sets only its own colour and is used by its accessor.
    #[test]
    fn ui_keys_set_their_colours() {
        let (_, p) = parse(
            "name = N\ntab-active = #010203\ntab-inactive = #040506\ntab-hover = #070809\n\
             tab-accent = #0A0B0C\ngutter = #0D0E0F\nline-number-active = #101112\n\
             current-line = #131415\nselection = #161718\nmatch = #191A1B\n\
             match-current = #1C1D1E\nbracket-match = #1F2021\n",
        )
        .unwrap();
        assert_eq!(p.tab_active_bg(), hex(0x010203));
        assert_eq!(p.tab_inactive_bg(), hex(0x040506));
        assert_eq!(p.ui.tab_hover, Some(hex(0x070809)));
        assert_eq!(p.tab_accent_colour(), hex(0x0A0B0C));
        assert_eq!(p.ui.gutter, Some(hex(0x0D0E0F)));
        assert_eq!(p.line_number_active_colour(), hex(0x101112));
        assert_eq!(p.ui.current_line, Some(hex(0x131415)));
        assert_eq!(p.selection(), hex(0x161718));
        assert_eq!(p.find_match_bg(), hex(0x191A1B));
        assert_eq!(p.find_match_current_bg(), hex(0x1C1D1E));
        assert_eq!(p.bracket_match_colour(), hex(0x1F2021));
        let (_, b) = parse(
            "name = B\nsidebar = #010101\ntoolbar = #020202\nstatusbar = #030303\n\
             minimap = #040404\nminimap-view = #050505\ndiff-add = #060606\n\
             diff-remove = #070707\ngit-new = #080808\ngit-modified = #090909\n\
             git-deleted = #0A0A0A\nfocus = #FFFFFF\n",
        )
        .unwrap();
        assert_eq!(b.sidebar_bg(), hex(0x010101));
        assert_eq!(b.ui.toolbar, Some(hex(0x020202)));
        assert_eq!(b.statusbar_bg(), hex(0x030303));
        assert_eq!(b.minimap_bg(), hex(0x040404));
        assert_eq!(b.ui.minimap_view, Some(hex(0x050505)));
        assert_eq!(b.diff_add_colour(), hex(0x060606));
        assert_eq!(b.diff_remove_colour(), hex(0x070707));
        assert_eq!(b.change_added_colour(), hex(0x080808));
        assert_eq!(b.change_modified_colour(), hex(0x090909));
        assert_eq!(b.change_deleted_colour(), hex(0x0A0A0A));
        // A focus colour that meets 3:1 everywhere is the ring; one that
        // does not leaves the accent's ring.
        assert_eq!(b.focus_ring().color, hex(0xFFFFFF));
        let (_, weak) = parse("name = W\nfocus = #1E1E1E\n").unwrap();
        assert_eq!(
            weak.focus_ring(),
            parse("name = W\n").unwrap().1.focus_ring()
        );
        // The base colours stay those of the dark base.
        assert_eq!((p.canvas, p.accent), (DARK.canvas, DARK.accent));
        // Without match-current the current match looks like the others.
        let (_, q) = parse("name = N\nmatch = #191A1B\n").unwrap();
        assert_eq!(q.find_match_current_bg(), hex(0x191A1B));
    }

    /// #966: the weakest pair is named; bundled themes have none.
    #[test]
    fn low_contrast_names_the_weakest_pair() {
        for (id, _, p) in BUNDLED {
            assert_eq!(low_contrast(p), None, "{id}");
        }
        for p in [
            &crate::theme::LIGHT,
            &crate::theme::DARK,
            &crate::theme::HIGH_CONTRAST,
            &crate::theme::LIGHT_HIGH_CONTRAST,
        ] {
            assert_eq!(low_contrast(p), None);
        }
        let low = |t: &str| low_contrast(&parse(&format!("name = N\n{t}")).unwrap().1);
        assert_eq!(low("canvas = #000000\ntext = #FFFFFF\n"), None);
        // 2.9 of 3 is nearer its limit than text at 3.0 of 4.5.
        let l = low("canvas = #000000\ncomment = #595959\ntext = #5D5D5D\n").unwrap();
        assert_eq!((l.key, l.needed), ("text", 4.5));
        let l = low("canvas = #000000\ncomment = #595959\n").unwrap();
        assert_eq!((l.key, l.needed), ("comment", 3.0));
        assert!(l.ratio < 3.0 && l.ratio > 2.9, "{}", l.ratio);
        assert_eq!(l.ratio_text(), "2.9");
        let near = LowContrast { ratio: 2.99, ..l };
        assert_eq!(near.ratio_text(), "2.9", "never rounded up to 3.0");
    }

    /// Every theme of the website's gallery (#1015) loads in the app as it
    /// is, is readable, and has a name of its own in the theme list.
    #[test]
    fn gallery_themes_load() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../themes");
        let mut names: Vec<String> = BUNDLED.iter().map(|t| t.1.to_lowercase()).collect();
        names.extend(["system", "light", "dark", "high contrast"].map(str::to_owned));
        let mut count = 0;
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().is_none_or(|x| x != "theme") {
                continue;
            }
            let (name, p) = parse(&std::fs::read_to_string(&path).unwrap())
                .unwrap_or_else(|e| panic!("{path:?}: {e:?}"));
            assert_eq!(low_contrast(&p), None, "{path:?}");
            let name = name.to_lowercase();
            assert!(!names.contains(&name), "{path:?}: the name is taken");
            names.push(name);
            count += 1;
        }
        assert!(count >= 3);
    }

    /// The warning is readable in the theme it warns about.
    #[test]
    fn the_contrast_warning_itself_is_readable() {
        let c = |a, b| crate::dialogbuttons::contrast(a, b);
        for (canvas, text) in [("#101010", "#181818"), ("#F0F0F0", "#E8E8E8")] {
            let (_, p) = parse(&format!(
                "name = N\ncanvas = {canvas}\nsurface = {canvas}\ntext = {text}\nwarning = {text}\n"
            ))
            .unwrap();
            assert!(c(readable_warning(&p, p.surface), p.surface) >= 4.5);
        }
        let p = crate::theme::DARK;
        assert_eq!(readable_warning(&p, p.surface), p.warning);
    }

    /// Only the read of the folder checks: the chosen file read before the
    /// first frame does not.
    #[test]
    fn contrast_is_checked_when_the_folder_is_read() {
        let d = tempfile::tempdir().unwrap();
        std::fs::create_dir(d.path().join("themes")).unwrap();
        let file = d.path().join("themes/faint.theme");
        std::fs::write(file, "name = Faint\ncanvas = #101010\ntext = #333333\n").unwrap();
        let id = Some("user:faint");
        let low = |list: Vec<ThemeEntry>| list.last().unwrap().low_contrast;
        assert_eq!(low(chosen(Some(d.path()), id).0), None);
        let l = low(all_keeping(Some(d.path()), id).0).unwrap();
        assert_eq!(l.key, "text");
    }

    #[test]
    fn bundled_themes_are_readable() {
        for (id, _, p) in BUNDLED {
            assert!(contrast(p.text, p.canvas) >= 4.5, "{id}: text");
            // Panels, toolbars and diagram cards put body text on the surface.
            assert!(contrast(p.text, p.surface) >= 4.5, "{id}: text on surface");
            assert!(contrast(p.muted, p.canvas) >= 3.0, "{id}: muted");
            // Button, field and check box edges, and the accent (#457).
            for (k, c) in [("control", p.control), ("accent", p.accent)] {
                for (on, bg) in [("canvas", p.canvas), ("surface", p.surface)] {
                    let r = contrast(c, bg);
                    println!("{id}: {k} on {on} {r:.2}");
                    assert!(r >= 3.0, "{id}: {k} on {on} {r:.2}");
                }
            }
            let s = p.syntax;
            for (k, c) in [
                ("keyword", s.keyword),
                ("string", s.string),
                ("escape", s.escape),
                ("comment", s.comment),
                ("number", s.number),
                ("function", s.function),
                ("type", s.type_),
                ("tag", s.tag),
                ("attribute", s.attribute),
            ] {
                assert!(contrast(c, p.canvas) >= 3.0, "{id}: {k}");
            }
            assert_eq!(p.dark, lum(p.canvas) < 0.2, "{id}: dark flag");
            // The new UI keys' pairs (#934): tab and line number text, the
            // find match under text, the bracket outline and the scroll
            // bar's handle on the canvas.
            for (k, fg, bg) in [
                ("active tab text", p.text, p.tab_active_bg()),
                ("inactive tab text", p.muted, p.tab_inactive_bg()),
                (
                    "active line number",
                    p.line_number_active_colour(),
                    p.canvas,
                ),
                ("bracket match", p.bracket_match_colour(), p.canvas),
                ("text on sidebar", p.text, p.sidebar_bg()),
                ("muted on sidebar", p.muted, p.sidebar_bg()),
                ("text on status bar", p.text, p.statusbar_bg()),
                ("muted on status bar", p.muted, p.statusbar_bg()),
                (
                    "text on find match",
                    p.text,
                    crate::theme::over(p.find_match_bg(), p.canvas),
                ),
            ] {
                // Muted tab labels meet the same 3:1 as muted on canvas.
                // Body text stays readable on a find match (#952, #965).
                let floor = if matches!(k, "active tab text" | "text on find match") {
                    4.5
                } else {
                    3.0
                };
                let r = contrast(fg, bg);
                println!("{id}: {k} {r:.2}");
                assert!(r >= floor, "{id}: {k} {r:.2}");
            }
        }
    }

    /// Find matches stay findable (#952, #965, WCAG 1.4.11): in Text³'s own
    /// and every bundled theme the match cue (the fill, else its outline)
    /// is 3:1 on the canvas, and body text on the fill is 4.5:1.
    #[test]
    fn find_match_cue_is_visible() {
        let own = [
            ("light", &LIGHT),
            ("dark", &DARK),
            ("high-contrast", &crate::theme::HIGH_CONTRAST),
            ("light-high-contrast", &crate::theme::LIGHT_HIGH_CONTRAST),
        ];
        for (id, p) in BUNDLED.into_iter().map(|(id, _, p)| (id, p)).chain(own) {
            let fill = crate::theme::over(p.find_match_bg(), p.canvas);
            let r = contrast(fill, p.canvas);
            let cue = match p.find_match_outline() {
                Some(o) => contrast(o, p.canvas),
                None => r,
            };
            let text = contrast(p.text, fill);
            // Selected text, on a match or not, has the opaque selection
            // behind it; the outline on top stays visible there (#991).
            let sel = p.text_selection();
            let selected = contrast(p.text, sel);
            let sel_cue = p.find_match_outline().map_or(3.0, |o| contrast(o, sel));
            println!(
                "{id}: fill {r:.2} cue {cue:.2} text {text:.2} selected {selected:.2} cue {sel_cue:.2}"
            );
            assert!(cue >= 3.0, "{id}: match cue {cue:.2}");
            assert!(text >= 4.5, "{id}: text on match {text:.2}");
            assert!(sel.is_opaque(), "{id}");
            assert!(selected >= 4.5, "{id}: selected text {selected:.2}");
            assert!(
                sel_cue >= 3.0,
                "{id}: outline on the selection {sel_cue:.2}"
            );
        }
    }

    /// A match fill that is clear on its own gets no outline.
    #[test]
    fn a_strong_match_fill_has_no_outline() {
        let (_, p) = parse("name = N\ndark = true\ncanvas = #000000\nmatch = #808080\n").unwrap();
        assert!(p.find_match_outline().is_none());
    }

    #[test]
    fn user_themes() {
        let (name, p) = parse(
            "# my theme\nname = Ocean\ndark = true\ncanvas = #001122 # deep\nkeyword=#ffcc00\n",
        )
        .unwrap();
        assert_eq!(name, "Ocean");
        assert!(p.dark);
        assert_eq!(p.canvas, Color32::from_rgb(0x00, 0x11, 0x22));
        assert_eq!(p.syntax.keyword, Color32::from_rgb(0xff, 0xcc, 0x00));
        assert_eq!(p.text, DARK.text, "missing colours from the base");
        assert_eq!(
            parse("name = X\ncanvas = red\n").unwrap_err(),
            ParseError::Color {
                line: 2,
                key: "canvas".into()
            }
        );
        assert!(parse("canvas = #000000\n").is_err(), "name required");
        assert!(parse("name = X\nbogus = #000000\n").is_err());

        let d = tempfile::tempdir().unwrap();
        std::fs::create_dir(d.path().join("themes")).unwrap();
        std::fs::write(d.path().join("themes/ocean.theme"), "name = Ocean\n").unwrap();
        std::fs::write(d.path().join("themes/bad.theme"), "nonsense\n").unwrap();
        let (list, errors) = all(Some(d.path()));
        assert_eq!(list.len(), BUNDLED.len() + 1);
        assert_eq!(list.last().unwrap().id, "user:ocean");
        assert_eq!(errors.len(), 1);
        assert_eq!(errors[0].file(), "bad.theme");
    }

    /// Before the first frame only the chosen user theme's file is read,
    /// not the folder (#501); a missing, broken or out-of-folder choice
    /// gives the bundled themes (and the error).
    #[test]
    fn chosen_reads_only_the_chosen_file() {
        let d = tempfile::tempdir().unwrap();
        std::fs::create_dir(d.path().join("themes")).unwrap();
        std::fs::write(d.path().join("themes/ocean.theme"), "name = Ocean\n").unwrap();
        std::fs::write(d.path().join("themes/other.theme"), "name = Other\n").unwrap();
        std::fs::write(d.path().join("themes/bad.theme"), "nonsense\n").unwrap();
        std::fs::write(d.path().join("outside.theme"), "name = Outside\n").unwrap();
        std::fs::write(d.path().join("themes/empty.theme"), "").unwrap();
        let reads = folder_reads();
        let dir = Some(d.path());

        let (list, errors) = chosen(dir, Some("user:ocean"));
        assert_eq!(list.len(), BUNDLED.len() + 1);
        assert_eq!(list.last().unwrap().id, "user:ocean");
        assert_eq!(list.last().unwrap().name, "Ocean");
        assert!(errors.is_empty());

        let (list, errors) = chosen(dir, Some("user:bad"));
        assert_eq!(list.len(), BUNDLED.len());
        assert_eq!(errors[0].file(), "bad.theme");

        for id in [
            None,
            Some("nord"),
            Some("user:gone"),
            Some("user:"),
            Some("user:../outside"),
            Some("user:.."),
            Some("user:empty"),
            Some("user:/abs/path"),
            Some("user:sub/ocean"),
            Some("user:."),
        ] {
            let (list, errors) = chosen(dir, id);
            assert_eq!(list.len(), BUNDLED.len(), "{id:?}");
            assert!(errors.is_empty(), "{id:?}");
        }
        assert_eq!(chosen(None, Some("user:ocean")).0.len(), BUNDLED.len());
        assert_eq!(folder_reads(), reads, "the folder is never listed");
    }

    /// Windows device names are never opened as the chosen theme.
    #[test]
    fn device_names_are_rejected() {
        for s in [
            "CON",
            "con",
            "Prn",
            "aux",
            "NUL",
            "nul.txt",
            "COM0",
            "com1",
            "COM9",
            "LPT1",
            "lpt9",
            "COM¹",
            "lpt²",
            "LPT³",
            "NUL ",
            "con.foo.bar",
        ] {
            assert!(is_device_name(s), "{s}");
        }
        for s in [
            "console",
            "COM",
            "COM10",
            "LPT",
            "nul1",
            "auxiliary",
            "ocean",
            "COM1x",
        ] {
            assert!(!is_device_name(s), "{s}");
        }
        let d = tempfile::tempdir().unwrap();
        std::fs::create_dir(d.path().join("themes")).unwrap();
        // A regular file of that name elsewhere is skipped too.
        std::fs::write(d.path().join("themes/nul.x.theme"), "name = X\n").unwrap();
        let (list, _) = chosen(Some(d.path()), Some("user:nul.x"));
        assert_eq!(list.len(), BUNDLED.len());
    }

    /// The other-case entry is dropped only when it is the same file: on a
    /// case-sensitive system `Ocean.theme` and `ocean.theme` both stay.
    #[test]
    fn all_keeping_drops_only_the_same_file() {
        let d = tempfile::tempdir().unwrap();
        let t = d.path().join("themes");
        std::fs::create_dir(&t).unwrap();
        std::fs::write(t.join("Ocean.theme"), "name = Big\n").unwrap();
        let sensitive = !t.join("ocean.theme").exists();
        if sensitive {
            std::fs::write(t.join("ocean.theme"), "name = Small\n").unwrap();
        }
        let (list, _) = all_keeping(Some(d.path()), Some("user:ocean"));
        let users: Vec<&str> = list
            .iter()
            .filter(|t| t.id.starts_with("user:"))
            .map(|t| t.id.as_str())
            .collect();
        if sensitive {
            assert_eq!(users, ["user:Ocean", "user:ocean"]);
        } else {
            assert_eq!(users, ["user:ocean"]);
        }
    }

    /// The chosen file is opened without waiting for a writer and read
    /// only if the open handle is a regular file: a link to a FIFO gives
    /// the plain theme at once instead of hanging start-up.
    #[cfg(unix)]
    #[test]
    fn chosen_skips_a_link_to_a_fifo() {
        let d = tempfile::tempdir().unwrap();
        std::fs::create_dir(d.path().join("themes")).unwrap();
        let fifo = d.path().join("pipe");
        let made = std::process::Command::new("/usr/bin/mkfifo")
            .arg(&fifo)
            .status()
            .unwrap();
        assert!(made.success());
        std::os::unix::fs::symlink(&fifo, d.path().join("themes/pipe.theme")).unwrap();
        let (list, errors) = chosen(Some(d.path()), Some("user:pipe"));
        assert_eq!(list.len(), BUNDLED.len());
        assert!(errors.is_empty());
    }

    /// The bundled edge colours are the ones the user-theme rule gives,
    /// within a few levels (rounding; Gruvbox snaps to its own gray).
    #[test]
    fn bundled_control_follows_the_derivation_rule() {
        for (id, _, p) in BUNDLED {
            let d = derive_control(p);
            let near = |a: u8, b: u8| a.abs_diff(b) <= 4;
            let c = p.control;
            assert!(
                near(c.r(), d.r()) && near(c.g(), d.g()) && near(c.b(), d.b()),
                "{id}: {c:?} vs derived {d:?}"
            );
        }
    }

    /// A user theme without `control` gets edges of at least 3:1 on its
    /// canvas and surface, derived from its border (#457).
    #[test]
    fn user_theme_control_is_derived_to_three_to_one() {
        // At least 3:1 on canvas and surface, and the smallest such step:
        // one step less toward the text falls short on one of them.
        let derived_and_smallest = |p: &Palette, what: &str| {
            let (c, s) = (
                contrast(p.control, p.canvas),
                contrast(p.control, p.surface),
            );
            assert!(c >= 3.0 && s >= 3.0, "{what}: {c:.2} / {s:.2}");
            let step = control_step(p).expect("a step reaches 3.1:1");
            assert_eq!(p.control, control_mix(p, step), "{what}");
            assert!(step > 0, "{what}: the border alone would have read");
            let (lc, ls) = (luminance(p.canvas), luminance(p.surface));
            assert!(
                !control_reads(control_mix(p, step - 1), lc, ls),
                "{what}: one step less would also read"
            );
        };
        // A soft border only, as most hand-made themes have.
        let (_, p) = parse("name = Soft\ndark = false\nborder = #e0e0e0\n").unwrap();
        assert_eq!(p.border, hex(0xe0e0e0), "border kept");
        derived_and_smallest(&p, "border only");
        // Only the canvas changes: the base border and control no longer
        // reach 3:1 on it.
        let (_, p) = parse("name = Grey\ndark = false\ncanvas = #b0b0b0\n").unwrap();
        derived_and_smallest(&p, "canvas only");
        // Even the text falls short: the text colour is used.
        let (_, p) = parse("name = Dim\ndark = true\ntext = #505050\nborder = #303030\n").unwrap();
        assert_eq!(control_step(&p), None);
        assert_eq!(p.control, p.text, "falls back to the text colour");
        // An explicit control is used as written, even a faint one.
        let (_, p) =
            parse("name = Own\ndark = false\nborder = #e0e0e0\ncontrol = #eeeeee\n").unwrap();
        assert_eq!(p.control, hex(0xeeeeee), "explicit control kept");
        // A theme that changes none of the colours the edges sit on keeps
        // the base theme's edges.
        let (_, p) = parse("name = Plain\ndark = true\nkeyword = #ffcc00\n").unwrap();
        assert_eq!(p.control, DARK.control);
        // The mix ends exactly on the border and the text, rounding the
        // same way for light and dark themes.
        for q in [LIGHT, DARK] {
            assert_eq!(control_mix(&q, 0), q.border);
            assert_eq!(control_mix(&q, CONTROL_STEPS), q.text);
        }
    }

    /// Reloading an unchanged themes folder reuses the palettes already
    /// leaked instead of leaking new ones (#420).
    #[test]
    fn reloading_unchanged_themes_leaks_nothing_new() {
        let d = tempfile::tempdir().unwrap();
        std::fs::create_dir(d.path().join("themes")).unwrap();
        // Colours no other test uses, so parallel tests cannot share them.
        std::fs::write(
            d.path().join("themes/leak.theme"),
            "name = Leak\ncanvas = #420420\nkeyword = #042042\n",
        )
        .unwrap();
        let load = || *all(Some(d.path())).0.last().unwrap().palette;
        let first = all(Some(d.path())).0.last().unwrap().palette;
        for _ in 0..50 {
            let (list, _) = all(Some(d.path()));
            assert!(std::ptr::eq(list.last().unwrap().palette, first));
        }
        assert_eq!(leaked_equal_to(&load()), 1, "one leaked copy");
        // An edited file is a new palette.
        std::fs::write(
            d.path().join("themes/leak.theme"),
            "name = Leak\ncanvas = #420421\nkeyword = #042042\n",
        )
        .unwrap();
        let edited = all(Some(d.path())).0.last().unwrap().palette;
        assert!(!std::ptr::eq(edited, first));
        assert_eq!(edited.canvas, hex(0x420421));
        assert_eq!(leaked_equal_to(edited), 1);
    }

    /// Each mistake in a theme file is reported by kind, with the line
    /// where there is one (#479). Unknown keys name their line too.
    #[test]
    fn parse_errors_are_typed_with_their_line() {
        assert_eq!(
            parse("name = X\n\n# c\nnonsense\n").unwrap_err(),
            ParseError::Format { line: 4 }
        );
        assert_eq!(
            parse("name = X\ncanvas = #000000\ncolour = #ffffff\n").unwrap_err(),
            ParseError::UnknownKey {
                line: 3,
                key: "colour".into()
            }
        );
        // An unknown key is reported as such, whatever its value.
        assert_eq!(
            parse("name = X\nbogus = red\n").unwrap_err(),
            ParseError::UnknownKey {
                line: 2,
                key: "bogus".into()
            }
        );
        assert_eq!(
            parse("name = X\naccent = #12345\n").unwrap_err(),
            ParseError::Color {
                line: 2,
                key: "accent".into()
            }
        );
        assert_eq!(
            parse("dark = true\n").unwrap_err(),
            ParseError::Name,
            "missing name"
        );
        // An empty name is a missing name, not a bad colour.
        assert_eq!(
            parse("name =\ndark = true\n").unwrap_err(),
            ParseError::Name
        );
    }

    /// Files that cannot be used are reported by kind (#479): too large,
    /// not UTF-8, unreadable, and past the first [`MAX_FILES`].
    #[test]
    fn file_errors_are_typed() {
        let d = tempfile::tempdir().unwrap();
        let dir = d.path().join("themes");
        std::fs::create_dir(&dir).unwrap();
        std::fs::write(dir.join("a-big.theme"), "#".repeat(64 * 1024 + 1)).unwrap();
        std::fs::write(dir.join("b-latin1.theme"), b"name = Caf\xe9\n").unwrap();
        // A folder with the extension is not a theme file: skipped.
        std::fs::create_dir(dir.join("c-folder.theme")).unwrap();
        std::fs::write(dir.join("d-ok.theme"), "name = Fine\n").unwrap();
        let (list, errors) = all(Some(d.path()));
        assert_eq!(list.last().unwrap().name, "Fine");
        assert_eq!(errors.len(), 2, "{errors:?}");
        assert_eq!(
            errors[0],
            ThemeError::TooLarge {
                file: "a-big.theme".into()
            }
        );
        assert_eq!(
            errors[1],
            ThemeError::Encoding {
                file: "b-latin1.theme".into()
            }
        );
        // Exactly 64 KB still loads.
        std::fs::write(
            dir.join("a-big.theme"),
            format!("name = Big\n{}", "#".repeat(64 * 1024 - 11)),
        )
        .unwrap();
        let (list, errors) = all(Some(d.path()));
        assert!(list.iter().any(|t| t.name == "Big"));
        assert_eq!(errors.len(), 1, "{errors:?}");
    }

    /// A theme file that cannot be opened is reported with the system's
    /// reason.
    #[cfg(unix)]
    #[test]
    fn unreadable_theme_files_are_reported() {
        use std::os::unix::fs::PermissionsExt;
        let d = tempfile::tempdir().unwrap();
        let dir = d.path().join("themes");
        std::fs::create_dir(&dir).unwrap();
        let file = dir.join("locked.theme");
        std::fs::write(&file, "name = Locked\n").unwrap();
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o000)).unwrap();
        if std::fs::read(&file).is_ok() {
            return; // Run as root: permissions are not enforced.
        }
        let (_, errors) = all(Some(d.path()));
        assert!(
            matches!(&errors[..], [ThemeError::Read { file, reason }]
                if file == "locked.theme" && !reason.is_empty()),
            "{errors:?}"
        );
    }

    /// A named pipe with the extension is skipped, never read (a read
    /// would wait for a writer).
    #[cfg(unix)]
    #[test]
    fn pipes_in_the_themes_folder_are_skipped() {
        let d = tempfile::tempdir().unwrap();
        let dir = d.path().join("themes");
        std::fs::create_dir(&dir).unwrap();
        let fifo = dir.join("pipe.theme");
        let made = std::process::Command::new("/usr/bin/mkfifo")
            .arg(&fifo)
            .status()
            .unwrap();
        assert!(made.success());
        std::fs::write(dir.join("ok.theme"), "name = Fine\n").unwrap();
        let (list, errors) = all(Some(d.path()));
        assert_eq!(list.last().unwrap().name, "Fine");
        assert!(errors.is_empty(), "{errors:?}");
    }

    #[test]
    fn theme_files_past_the_limit_are_reported() {
        let d = tempfile::tempdir().unwrap();
        let dir = d.path().join("themes");
        std::fs::create_dir(&dir).unwrap();
        for i in 0..MAX_FILES + 2 {
            std::fs::write(dir.join(format!("t{i:03}.theme")), "name = T\n").unwrap();
        }
        let (list, errors) = all(Some(d.path()));
        assert_eq!(list.len(), BUNDLED.len() + MAX_FILES);
        let over: Vec<&str> = errors.iter().map(ThemeError::file).collect();
        assert_eq!(over, ["t100.theme", "t101.theme"]);
        assert!(matches!(errors[0], ThemeError::TooMany { .. }));
    }

    /// The wiki's theme page (docs/wiki/Make-your-own-theme.md, #358).
    const WIKI_PAGE: &str = include_str!("../../../docs/wiki/Make-your-own-theme.md");
    /// Its complete example, also shown on the page.
    const WIKI_EXAMPLE: &str = include_str!("../../../docs/wiki/examples/harbour-night.theme");

    #[test]
    fn colour_keys_all_set_a_colour() {
        for k in COLOUR_KEY_ORDER {
            let mut p = DARK;
            assert!(slot(&mut p, k).is_some(), "{k}");
            let (_, p) = parse(&format!("name = X\n{k} = #123456\n")).unwrap();
            let (_, base) = parse("name = X\n").unwrap();
            assert_ne!(p, base, "{k} changes the palette");
        }
        assert_eq!(
            parse("name = X\nbogus = #000000\n").unwrap_err(),
            ParseError::UnknownKey {
                line: 2,
                key: "bogus".into()
            }
        );
    }

    /// The other direction (#396): every key [`slot`] accepts is in
    /// [`COLOUR_KEY_ORDER`]. The keys are read from the match in this file, so
    /// a second name for an existing colour is found too.
    #[test]
    fn slot_accepts_only_colour_keys() {
        let (_, rest) = include_str!("themes.rs")
            .split_once("fn slot<'a>(")
            .expect("slot() in this file");
        let (arms, _) = rest
            .split_once("_ => return None")
            .expect("slot() ends with a catch-all arm");
        // Every second piece between quotes is a string literal.
        let mut accepted: Vec<&str> = arms.split('"').skip(1).step_by(2).collect();
        let mut keys = COLOUR_KEY_ORDER.to_vec();
        accepted.sort_unstable();
        keys.sort_unstable();
        assert_eq!(accepted, keys, "keys in slot() and in COLOUR_KEY_ORDER");
    }

    /// The example on the wiki loads with the real parser, sets every
    /// colour itself and meets the contrast rules the page asks for.
    #[test]
    fn wiki_example_theme_loads_and_is_readable() {
        let (name, p) = parse(WIKI_EXAMPLE).expect("the wiki example parses");
        assert_eq!(name, "Harbour Night");
        assert!(p.dark);
        let set: Vec<&str> = WIKI_EXAMPLE
            .lines()
            .filter_map(|l| l.split_once('='))
            .map(|(k, _)| k.trim())
            .collect();
        for k in COLOUR_KEY_ORDER {
            assert!(set.contains(&k), "example does not set {k}");
        }
        assert!(contrast(p.text, p.canvas) >= 4.5, "text");
        assert!(contrast(p.text, p.surface) >= 4.5, "text on surface");
        assert!(contrast(p.muted, p.canvas) >= 3.0, "muted");
        assert!(contrast(p.control, p.canvas) >= 3.0, "control");
        assert!(contrast(p.control, p.surface) >= 3.0, "control on surface");
        let s = p.syntax;
        for (k, c) in [
            ("keyword", s.keyword),
            ("string", s.string),
            ("escape", s.escape),
            ("comment", s.comment),
            ("number", s.number),
            ("function", s.function),
            ("type", s.type_),
            ("tag", s.tag),
            ("attribute", s.attribute),
        ] {
            assert!(contrast(c, p.canvas) >= 3.0, "{k}");
        }
        assert_eq!(p.dark, lum(p.canvas) < 0.2, "dark flag");
        // It loads from a themes folder like a user's file.
        let d = tempfile::tempdir().unwrap();
        std::fs::create_dir(d.path().join("themes")).unwrap();
        std::fs::write(d.path().join("themes/harbour-night.theme"), WIKI_EXAMPLE).unwrap();
        let (list, errors) = all(Some(d.path()));
        assert!(errors.is_empty(), "{errors:?}");
        let last = list.last().unwrap();
        assert_eq!(
            (last.id.as_str(), last.name.as_str()),
            ("user:harbour-night", "Harbour Night")
        );
    }

    /// Font styles after a syntax colour (#936): any order, colour
    /// optional, bad words and non-syntax keys are errors with the line.
    #[test]
    fn font_styles_parse_and_old_files_have_none() {
        use crate::theme::font::{BOLD, ITALIC, UNDERLINE};
        let (_, p) = parse(
            "name = X\nkeyword = #569cd6 bold italic\ncomment = italic\ntag = underline bold\n",
        )
        .unwrap();
        let (_, base) = parse("name = X\n").unwrap();
        assert_eq!(p.syntax.keyword, hex(0x569cd6));
        assert_eq!(p.ui.styles.keyword, BOLD | ITALIC);
        assert_eq!(p.syntax.comment, base.syntax.comment, "colour kept");
        assert_eq!(p.ui.styles.comment, ITALIC);
        assert_eq!(p.ui.styles.tag, BOLD | UNDERLINE);
        assert_eq!(base.ui.styles, crate::theme::SyntaxStyles::NONE);
        // Old files and every bundled theme set no style.
        let (_, old) = parse("name = X\nkeyword = #569cd6\n").unwrap();
        assert_eq!(old.ui.styles, crate::theme::SyntaxStyles::NONE);
        for (_, _, b) in BUNDLED {
            assert_eq!(b.ui.styles, crate::theme::SyntaxStyles::NONE);
        }
        let style = |key: &str| ParseError::Style {
            line: 2,
            key: key.into(),
        };
        assert_eq!(
            parse("name = X\nkeyword = #569cd6 bald\n").unwrap_err(),
            style("keyword")
        );
        assert_eq!(
            parse("name = X\nkeyword = bold 12\n").unwrap_err(),
            style("keyword")
        );
        assert_eq!(
            parse("name = X\ntext = #569cd6 bold\n").unwrap_err(),
            style("text")
        );
        let color = |key: &str| ParseError::Color {
            line: 2,
            key: key.into(),
        };
        assert_eq!(
            parse("name = X\nkeyword =\n").unwrap_err(),
            color("keyword")
        );
        assert_eq!(
            parse("name = X\nkeyword = #12\n").unwrap_err(),
            color("keyword")
        );
        assert_eq!(parse("name = X\ntext = bold\n").unwrap_err(), color("text"));
    }

    /// The page shows the example file unchanged, lists exactly the keys
    /// the parser knows, and every theme snippet on it parses.
    #[test]
    fn wiki_theme_page_matches_the_parser() {
        let normalized = WIKI_PAGE.replace("\r\n", "\n");
        assert!(
            normalized.contains(&WIKI_EXAMPLE.replace("\r\n", "\n")),
            "the page must show docs/wiki/examples/harbour-night.theme unchanged"
        );
        let table = normalized
            .split_once("### Colour keys")
            .and_then(|(_, rest)| rest.split("\n## ").next())
            .expect("a Colour keys section");
        let listed: Vec<&str> = table
            .lines()
            .filter_map(|l| l.strip_prefix("| `"))
            .filter_map(|l| l.split_once('`'))
            .map(|(k, _)| k)
            .filter(|k| *k != "name" && *k != "dark")
            .collect();
        assert_eq!(
            listed, COLOUR_KEY_ORDER,
            "colour key table on the wiki page"
        );
        let mut blocks = 0;
        let mut lines = normalized.lines();
        while let Some(l) = lines.next() {
            if l.trim() == "```ini" {
                let block: Vec<&str> = lines.by_ref().take_while(|l| l.trim() != "```").collect();
                let text = block.join("\n");
                parse(&text).unwrap_or_else(|e| panic!("snippet does not parse ({e:?}):\n{text}"));
                blocks += 1;
            }
        }
        assert!(blocks >= 2, "theme snippets on the page: {blocks}");
    }
}
