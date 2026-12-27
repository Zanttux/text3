//! Convert a TextMate `.tmTheme` (property-list XML) or a VS Code colour
//! theme (JSON with `colors` and `tokenColors`, comments and trailing
//! commas allowed) into the text of a Text³ `.theme` file (#938).
//!
//! Written from the public descriptions of both formats. It runs once, on
//! the Import theme button, and never at start-up: nothing is kept and the
//! result is an ordinary file the user may edit. The input is capped at
//! 1 MiB, a DOCTYPE with an internal subset or entities is refused, only
//! the predefined XML entities and character references are read, and
//! nesting is capped at [`MAX_DEPTH`] in both formats.
//!
//! What maps: the editor and UI colours that have a key in docs/THEMES.md
//! and the token scopes of the syntax keys. Everything else (fonts and
//! styles, semantic tokens, icon themes, `include`, scopes without a key,
//! other UI colours) is counted in [`Imported::dropped`]. A colour with
//! alpha is flattened onto the canvas.

use eframe::egui::Color32;
use quick_xml::events::Event;
use text3_tools::json::{self, Node};

/// Largest file accepted.
pub const MAX_BYTES: usize = 1024 * 1024;
/// Deepest nesting of XML elements or JSON containers accepted.
pub const MAX_DEPTH: usize = 32;

/// Why a file was not converted. The shell words these in the user's
/// language.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportError {
    TooLarge,
    /// Not a readable `.tmTheme` or VS Code theme.
    Invalid,
    /// Valid, but no colour could be mapped.
    NoColours,
}

/// A converted theme.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Imported {
    /// The theme name, one line, at most 60 characters.
    pub name: String,
    /// The text of the `.theme` file.
    pub text: String,
    /// Colour keys written.
    pub colours: usize,
    /// Source settings that were not used.
    pub dropped: usize,
}

/// One token rule: its scopes and foreground, as written.
struct Rule {
    scopes: Vec<String>,
    foreground: Option<String>,
    /// `fontStyle`: any of bold, italic and underline.
    style: Option<String>,
    /// Settings in the rule other than the foreground (counted as dropped).
    extra: usize,
}

#[derive(Default)]
struct Source {
    name: Option<String>,
    /// `Some(true)` for a dark theme, from the VS Code `type`.
    dark: Option<bool>,
    /// VS Code workbench colours (`editor.background` and so on).
    colors: Vec<(String, String)>,
    rules: Vec<Rule>,
    /// Source entries with no mapping at all.
    ignored: usize,
}

/// Convert `bytes`; `fallback_name` names a theme that has no name of its
/// own (the file name without its extension).
///
/// # Errors
///
/// [`ImportError`] when the file is too large, not a theme, or has no
/// usable colour.
pub fn convert(bytes: &[u8], fallback_name: &str) -> Result<Imported, ImportError> {
    if bytes.len() > MAX_BYTES {
        return Err(ImportError::TooLarge);
    }
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    let text = std::str::from_utf8(bytes).map_err(|_| ImportError::Invalid)?;
    let first = text.trim_start().chars().next();
    let source = match first {
        Some('<') => read_plist(text)?,
        Some('{') => read_vscode(text)?,
        _ => return Err(ImportError::Invalid),
    };
    build(source, fallback_name)
}

// ---------------------------------------------------------------- colours

fn parse_colour(v: &str) -> Option<(u8, u8, u8, u8)> {
    let h = v.trim().strip_prefix('#')?;
    if !h.is_ascii() || !h.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let p = |s: &str| u8::from_str_radix(s, 16).ok();
    let d = |c: &str| p(&format!("{c}{c}"));
    match h.len() {
        3 | 4 => {
            let a = if h.len() == 4 { d(&h[3..4])? } else { 255 };
            Some((d(&h[0..1])?, d(&h[1..2])?, d(&h[2..3])?, a))
        }
        6 | 8 => {
            let a = if h.len() == 8 { p(&h[6..8])? } else { 255 };
            Some((p(&h[0..2])?, p(&h[2..4])?, p(&h[4..6])?, a))
        }
        _ => None,
    }
}

/// The colour with its alpha applied over `under`.
fn flatten((r, g, b, a): (u8, u8, u8, u8), under: Color32) -> Color32 {
    let mix = |top: u8, bottom: u8| {
        let t = f32::from(a) / 255.0;
        (f32::from(top) * t + f32::from(bottom) * (1.0 - t)).round() as u8
    };
    Color32::from_rgb(mix(r, under.r()), mix(g, under.g()), mix(b, under.b()))
}

fn blend(a: Color32, b: Color32, t: f32) -> Color32 {
    let m = |x: u8, y: u8| (f32::from(x) * (1.0 - t) + f32::from(y) * t).round() as u8;
    Color32::from_rgb(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()))
}

fn luma(c: Color32) -> f32 {
    0.2126 * f32::from(c.r()) + 0.7152 * f32::from(c.g()) + 0.0722 * f32::from(c.b())
}

fn hex(c: Color32) -> String {
    format!("#{:02X}{:02X}{:02X}", c.r(), c.g(), c.b())
}

// ------------------------------------------------------------------ build

/// Workbench colours per key, best first.
const UI_KEYS: [(&str, &[&str]); 8] = [
    ("canvas", &["editor.background"]),
    ("text", &["editor.foreground", "foreground"]),
    (
        "surface",
        &[
            "sideBar.background",
            "editorWidget.background",
            "activityBar.background",
            "panel.background",
        ],
    ),
    (
        "muted",
        &["editorLineNumber.foreground", "descriptionForeground"],
    ),
    (
        "accent",
        &[
            "textLink.foreground",
            "focusBorder",
            "editorCursor.foreground",
            "editor.selectionBackground",
        ],
    ),
    (
        "border",
        &[
            "editorGroup.border",
            "panel.border",
            "sideBar.border",
            "contrastBorder",
            "editorWidget.border",
        ],
    ),
    (
        "control",
        &["input.border", "dropdown.border", "button.border"],
    ),
    ("error", &["editorError.foreground", "errorForeground"]),
];

/// `surface` in [`UI_KEYS`].
const SURFACE: usize = 2;

/// The optional keys of #934, from VS Code workbench colours.
const EXTRA_KEYS: [(&str, &[&str]); 9] = [
    ("tab-active", &["tab.activeBackground"]),
    ("tab-inactive", &["tab.inactiveBackground"]),
    ("tab-hover", &["tab.hoverBackground"]),
    ("tab-accent", &["tab.activeBorderTop"]),
    ("gutter", &["editorGutter.background"]),
    ("line-number-active", &["editorLineNumber.activeForeground"]),
    ("current-line", &["editor.lineHighlightBackground"]),
    ("selection", &["editor.selectionBackground"]),
    ("match", &["editor.findMatchHighlightBackground"]),
];

/// The keys of #935 (#969), as [`EXTRA_KEYS`].
const AREA_KEYS: [(&str, &[&str]); 5] = [
    ("minimap", &["minimap.background"]),
    ("git-new", &["editorGutter.addedBackground"]),
    ("git-modified", &["editorGutter.modifiedBackground"]),
    ("git-deleted", &["editorGutter.deletedBackground"]),
    ("focus", &["focusBorder"]),
];

/// The comparison colours. Text³ draws them as a tint itself, so the
/// colour is taken without its alpha: blended over the canvas first, a
/// see-through tint would be invisible.
const DIFF_KEYS: [(&str, &[&str]); 2] = [
    (
        "diff-add",
        &[
            "diffEditor.insertedTextBackground",
            "diffEditor.insertedLineBackground",
        ],
    ),
    (
        "diff-remove",
        &[
            "diffEditor.removedTextBackground",
            "diffEditor.removedLineBackground",
        ],
    ),
];

/// Token scopes that give change colours when there is no workbench
/// colour, as in every `.tmTheme`.
const CHANGE_SCOPES: [(&str, &str); 5] = [
    ("diff-add", "markup.inserted"),
    ("git-new", "markup.inserted"),
    ("git-modified", "markup.changed"),
    ("diff-remove", "markup.deleted"),
    ("git-deleted", "markup.deleted"),
];

const MATCH_CURRENT: &[&str] = &["editor.findMatchBackground"];
const BRACKET_MATCH: &[&str] = &["editorBracketMatch.border"];

const WARNING_KEYS: &[&str] = &["editorWarning.foreground", "list.warningForeground"];

/// Token scope prefixes per syntax key, best first.
const SYNTAX_KEYS: [(&str, &[&str]); 9] = [
    ("keyword", &["keyword", "storage"]),
    ("string", &["string.quoted", "string"]),
    ("escape", &["constant.character.escape"]),
    ("comment", &["comment"]),
    ("number", &["constant.numeric"]),
    (
        "function",
        &[
            "entity.name.function",
            "support.function",
            "meta.function-call",
        ],
    ),
    (
        "type",
        &[
            "entity.name.type",
            "entity.name.class",
            "support.type",
            "support.class",
        ],
    ),
    ("tag", &["entity.name.tag"]),
    ("attribute", &["entity.other.attribute-name"]),
];

fn scope_matches(scope: &str, prefix: &str) -> bool {
    scope == prefix
        || scope
            .strip_prefix(prefix)
            .is_some_and(|rest| rest.starts_with('.'))
}

fn build(source: Source, fallback_name: &str) -> Result<Imported, ImportError> {
    let mut colour_used = vec![false; source.colors.len()];
    let mut rule_used = vec![false; source.rules.len()];
    type Raw = (u8, u8, u8, u8);
    // The first of `names` that `fits`; one that does not stays unused.
    let find_if = |names: &[&str], used: &mut [bool], fits: &dyn Fn(Raw) -> bool| {
        for n in names {
            if let Some(i) = source.colors.iter().position(|(k, _)| k == n)
                && let Some(c) = parse_colour(&source.colors[i].1)
                && fits(c)
            {
                used[i] = true;
                return Some(c);
            }
        }
        None
    };
    let find = |names: &[&str], used: &mut [bool]| find_if(names, used, &|_| true);

    // Canvas first: alpha elsewhere flattens onto it, and it decides
    // light or dark when the theme does not say.
    let canvas_raw = find(UI_KEYS[0].1, &mut colour_used);
    let canvas_rgb = canvas_raw.map(|(r, g, b, _)| Color32::from_rgb(r, g, b));
    let dark = source
        .dark
        .or_else(|| canvas_rgb.map(|c| luma(c) < 128.0))
        .unwrap_or(true);
    let base = if dark {
        crate::theme::DARK
    } else {
        crate::theme::LIGHT
    };
    let under = canvas_rgb.unwrap_or(base.canvas);

    let mut out: Vec<(&'static str, Color32)> = Vec::new();
    if let Some(c) = canvas_rgb {
        out.push(("canvas", c));
    }
    // The surface comes after the text colours, which must be readable on it.
    for (key, names) in UI_KEYS[1..].iter().filter(|(k, _)| *k != "surface") {
        if let Some(c) = find(names, &mut colour_used) {
            out.push((key, flatten(c, under)));
        }
    }
    if let Some(c) = find(WARNING_KEYS, &mut colour_used) {
        out.push(("warning", flatten(c, under)));
    }
    for (key, names) in EXTRA_KEYS.iter().chain(&AREA_KEYS).chain(
        [
            ("match-current", MATCH_CURRENT),
            ("bracket-match", BRACKET_MATCH),
        ]
        .iter(),
    ) {
        if let Some(c) = find(names, &mut colour_used) {
            out.push((key, flatten(c, under)));
        }
    }
    for (key, names) in &DIFF_KEYS {
        // A fully transparent colour means "not shown".
        if let Some((r, g, b, _)) = find_if(names, &mut colour_used, &|c| c.3 > 0) {
            out.push((key, Color32::from_rgb(r, g, b)));
        }
    }
    let has = |out: &[(&str, Color32)], k: &str| out.iter().any(|(n, _)| *n == k);

    // Token rules: the first matching prefix wins, a later rule over an
    // earlier one. A rule without scope sets the defaults.
    for (key, prefixes) in &SYNTAX_KEYS {
        'key: for prefix in *prefixes {
            for (i, rule) in source.rules.iter().enumerate().rev() {
                let Some(fg) = rule.foreground.as_deref().and_then(parse_colour) else {
                    continue;
                };
                if rule.scopes.iter().any(|s| scope_matches(s, prefix)) {
                    rule_used[i] = true;
                    out.push((key, flatten(fg, under)));
                    break 'key;
                }
            }
        }
    }
    for (key, scope) in CHANGE_SCOPES {
        if has(&out, key) {
            continue;
        }
        for (i, rule) in source.rules.iter().enumerate().rev() {
            if let Some(fg) = rule.foreground.as_deref().and_then(parse_colour)
                && rule.scopes.iter().any(|s| scope_matches(s, scope))
            {
                rule_used[i] = true;
                out.push((key, flatten(fg, under)));
                break;
            }
        }
    }
    // Font styles (#936) are looked up on their own: a rule may set only
    // a colour or only a style.
    let mut styles: Vec<(&'static str, &'static str)> = Vec::new();
    let mut style_used = vec![false; source.rules.len()];
    for (key, prefixes) in &SYNTAX_KEYS {
        let found = prefixes.iter().find_map(|prefix| {
            source.rules.iter().enumerate().rev().find(|(_, rule)| {
                rule.style.is_some() && rule.scopes.iter().any(|s| scope_matches(s, prefix))
            })
        });
        let Some((i, rule)) = found else { continue };
        style_used[i] = true;
        let words: Vec<&str> = rule
            .style
            .iter()
            .flat_map(|s| s.split_whitespace())
            .collect();
        for style in ["bold", "italic", "underline"] {
            if words.iter().any(|w| w.eq_ignore_ascii_case(style)) {
                styles.push((key, style));
            }
        }
    }
    // A rule without scope is the theme's default text colour.
    if !has(&out, "text") {
        for (i, rule) in source.rules.iter().enumerate().rev() {
            if rule.scopes.is_empty()
                && let Some(fg) = rule.foreground.as_deref().and_then(parse_colour)
            {
                rule_used[i] = true;
                out.push(("text", flatten(fg, under)));
                break;
            }
        }
    }

    // Surface and muted text follow from the canvas and text colours when
    // the source has none, so the editor chrome matches the page.
    let colour = |out: &[(&str, Color32)], key: &str, or: Color32| {
        out.iter().find(|(k, _)| *k == key).map_or(or, |(_, c)| *c)
    };
    let canvas = colour(&out, "canvas", base.canvas);
    let text = colour(&out, "text", base.text);
    let own = has(&out, "canvas") || has(&out, "text");
    if own && !has(&out, "muted") {
        out.push(("muted", blend(canvas, text, 0.6)));
    }
    if own && !has(&out, "border") {
        out.push(("border", blend(canvas, text, 0.2)));
    }
    let muted = colour(&out, "muted", base.muted);

    // Text³ writes `text` and `muted` on these; VS Code has text colours of
    // its own for them (white on a blue status bar). A colour they would be
    // hard to read on is left out. Those that are faint on the canvas
    // already need not be clearer here.
    let contrast = crate::dialogbuttons::contrast;
    let needs = |c, limit: f32| (contrast(c, canvas) * 0.9).min(limit);
    let (text_needs, muted_needs) = (needs(text, 4.5), needs(muted, 3.0));
    let readable = |c: Raw| {
        let c = flatten(c, under);
        contrast(text, c) >= text_needs && contrast(muted, c) >= muted_needs
    };
    for (key, names) in [
        UI_KEYS[SURFACE],
        ("sidebar", &["sideBar.background"]),
        ("statusbar", &["statusBar.background"]),
    ] {
        if let Some(c) = find_if(names, &mut colour_used, &readable) {
            out.push((key, flatten(c, under)));
        }
    }
    if own && !has(&out, "surface") {
        out.push(("surface", blend(canvas, text, 0.06)));
    }

    if out.is_empty() {
        return Err(ImportError::NoColours);
    }

    let colours = out.len();
    let dropped = source.ignored
        + colour_used.iter().filter(|u| !**u).count()
        + source
            .rules
            .iter()
            .zip(rule_used.iter().zip(&style_used))
            .map(|(r, (used, styled))| {
                usize::from(!used && r.foreground.is_some())
                    + usize::from(!styled && r.style.is_some())
                    + r.extra
            })
            .sum::<usize>();

    let name = clean_name(
        source.name.as_deref().unwrap_or(fallback_name),
        fallback_name,
    );
    let mut text_out = format!(
        "# Imported by Text³; edit freely.
name = {name}
dark = {dark}
"
    );
    // File order: the documented order of the keys.
    for key in crate::themes::COLOUR_KEY_ORDER {
        let colour = out.iter().find(|(k, _)| *k == key).map(|(_, c)| hex(*c));
        let words: Vec<&str> = colour
            .as_deref()
            .into_iter()
            .chain(styles.iter().filter(|(k, _)| *k == key).map(|(_, s)| *s))
            .collect();
        if !words.is_empty() {
            text_out.push_str(&format!("{key} = {}\n", words.join(" ")));
        }
    }
    debug_assert!(crate::themes::parse(&text_out).is_ok());
    Ok(Imported {
        name,
        text: text_out,
        colours,
        dropped,
    })
}

/// One line, no control characters, no ` #` (it would start a comment in
/// the file), at most 60 characters.
fn clean_name(name: &str, fallback: &str) -> String {
    let one: String = name
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect::<String>()
        .replace(" #", " ");
    let one = one.split_whitespace().collect::<Vec<_>>().join(" ");
    let one: String = one.chars().take(60).collect();
    if one.is_empty() {
        let f: String = fallback.chars().take(60).collect();
        if f.trim().is_empty() {
            "Imported theme".to_owned()
        } else {
            f.replace(" #", " ")
        }
    } else {
        one
    }
}

/// A file name stem for a theme name: letters, digits, `-` and `_`.
#[must_use]
pub fn file_stem(name: &str) -> String {
    let mut s = String::new();
    for c in name.chars() {
        if c.is_alphanumeric() {
            s.extend(c.to_lowercase());
        } else if !s.ends_with('-') && !s.is_empty() {
            s.push('-');
        }
        if s.chars().count() >= 40 {
            break;
        }
    }
    let s = s.trim_end_matches('-').to_owned();
    if s.is_empty() || crate::themes::is_device_name(&s) {
        "imported-theme".to_owned()
    } else {
        s
    }
}

/// Write the theme into `dir` (made if missing) under a free name: an
/// existing file is never touched, `name-2.theme`, `name-3.theme` and so on
/// are tried. Returns the file name written.
///
/// # Errors
///
/// The I/O error, or `AlreadyExists` when 99 names are taken.
pub fn write_new(dir: &std::path::Path, imported: &Imported) -> std::io::Result<String> {
    use std::io::Write;
    std::fs::create_dir_all(dir)?;
    let stem = file_stem(&imported.name);
    for n in 1..=99 {
        let file = if n == 1 {
            format!("{stem}.theme")
        } else {
            format!("{stem}-{n}.theme")
        };
        match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(dir.join(&file))
        {
            Ok(mut f) => {
                f.write_all(imported.text.as_bytes())?;
                return Ok(file);
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e),
        }
    }
    Err(std::io::ErrorKind::AlreadyExists.into())
}

// ------------------------------------------------------------------ plist

enum P {
    Dict(Vec<(String, P)>),
    Arr(Vec<P>),
    Str(String),
    Other,
}

enum Frame {
    Plist,
    Dict(Vec<(String, P)>, Option<String>),
    Arr(Vec<P>),
    Key(String),
    Str(String),
    Leaf,
}

fn parse_plist(text: &str) -> Result<P, ImportError> {
    let bad = |_| ImportError::Invalid;
    let mut reader = quick_xml::Reader::from_str(text);
    reader.config_mut().check_end_names = true;
    let mut stack: Vec<Frame> = Vec::new();
    let mut root: Option<P> = None;
    let mut seen_root = false;
    loop {
        let event = reader.read_event().map_err(bad)?;
        let (name, empty) = match &event {
            Event::Start(e) => (e.name().as_ref().to_owned(), false),
            Event::Empty(e) => (e.name().as_ref().to_owned(), true),
            Event::DocType(d) => {
                // A doctype naming the property-list DTD is normal; an
                // internal subset or any entity is not read.
                let t = d.to_ascii_uppercase();
                if t.contains('[') || t.contains("ENTITY") {
                    return Err(ImportError::Invalid);
                }
                continue;
            }
            Event::Text(t) => {
                push_text(&mut stack, t);
                continue;
            }
            Event::CData(t) => {
                push_text(&mut stack, t);
                continue;
            }
            Event::GeneralRef(r) => {
                if let Some(c) = r.resolve_char_ref().map_err(bad)? {
                    push_text(&mut stack, c.encode_utf8(&mut [0; 4]));
                } else {
                    let c = match &**r {
                        "lt" => '<',
                        "gt" => '>',
                        "amp" => '&',
                        "apos" => '\'',
                        "quot" => '"',
                        _ => return Err(ImportError::Invalid),
                    };
                    push_text(&mut stack, c.encode_utf8(&mut [0; 4]));
                }
                continue;
            }
            Event::End(_) => {
                close(&mut stack, &mut root)?;
                continue;
            }
            Event::Eof => break,
            _ => continue,
        };
        if stack.is_empty() {
            if seen_root || name != "plist" {
                return Err(ImportError::Invalid);
            }
            seen_root = true;
        }
        if stack.len() >= MAX_DEPTH {
            return Err(ImportError::Invalid);
        }
        stack.push(match name.as_str() {
            "plist" => Frame::Plist,
            "dict" => Frame::Dict(Vec::new(), None),
            "array" => Frame::Arr(Vec::new()),
            "key" => Frame::Key(String::new()),
            "string" => Frame::Str(String::new()),
            _ => Frame::Leaf,
        });
        if empty {
            close(&mut stack, &mut root)?;
        }
    }
    if !stack.is_empty() {
        return Err(ImportError::Invalid);
    }
    root.ok_or(ImportError::Invalid)
}

fn push_text(stack: &mut [Frame], s: &str) {
    if let Some(Frame::Key(k) | Frame::Str(k)) = stack.last_mut() {
        k.push_str(s);
    }
}

fn close(stack: &mut Vec<Frame>, root: &mut Option<P>) -> Result<(), ImportError> {
    let frame = stack.pop().ok_or(ImportError::Invalid)?;
    let value = match frame {
        Frame::Key(k) => {
            // A key names the next value of the dict that holds it.
            if let Some(Frame::Dict(_, pending)) = stack.last_mut() {
                *pending = Some(k.trim().to_owned());
            }
            return Ok(());
        }
        Frame::Plist => return Ok(()),
        Frame::Dict(m, _) => P::Dict(m),
        Frame::Arr(a) => P::Arr(a),
        Frame::Str(s) => P::Str(s.trim().to_owned()),
        Frame::Leaf => P::Other,
    };
    match stack.last_mut() {
        Some(Frame::Dict(m, pending)) => {
            if let Some(k) = pending.take() {
                m.push((k, value));
            }
        }
        Some(Frame::Arr(a)) => a.push(value),
        Some(Frame::Plist) => *root = Some(value),
        _ => {}
    }
    Ok(())
}

fn dict_get<'a>(d: &'a [(String, P)], key: &str) -> Option<&'a P> {
    d.iter().rev().find(|(k, _)| *k == key).map(|(_, v)| v)
}

fn dict_str<'a>(d: &'a [(String, P)], key: &str) -> Option<&'a str> {
    match dict_get(d, key) {
        Some(P::Str(s)) => Some(s),
        _ => None,
    }
}

/// Scope selectors of a TextMate rule: comma separated, each a path of
/// scopes of which the last names the token; exclusions are ignored.
fn selectors(scope: &str) -> Vec<String> {
    scope
        .split(',')
        .filter_map(|part| {
            let part = part.split(" - ").next().unwrap_or(part);
            let last = part.split_whitespace().last()?;
            (!last.starts_with('-')).then(|| last.to_owned())
        })
        .collect()
}

fn read_plist(text: &str) -> Result<Source, ImportError> {
    let P::Dict(root) = parse_plist(text)? else {
        return Err(ImportError::Invalid);
    };
    let Some(P::Arr(items)) = dict_get(&root, "settings") else {
        return Err(ImportError::Invalid);
    };
    let mut src = Source {
        name: dict_str(&root, "name")
            .filter(|n| !n.is_empty())
            .map(str::to_owned),
        ..Source::default()
    };
    // Other top-level entries (uuid, author, comment, ...).
    src.ignored += root
        .iter()
        .filter(|(k, _)| !matches!(k.as_str(), "name" | "settings"))
        .count();
    for item in items {
        let P::Dict(item) = item else {
            src.ignored += 1;
            continue;
        };
        let Some(P::Dict(settings)) = dict_get(item, "settings") else {
            src.ignored += 1;
            continue;
        };
        let scope = dict_str(item, "scope").filter(|s| !s.trim().is_empty());
        if let Some(scope) = scope {
            let fg = dict_str(settings, "foreground").map(str::to_owned);
            let extra = settings
                .iter()
                .filter(|(k, _)| !matches!(k.as_str(), "foreground" | "fontStyle"))
                .count();
            src.rules.push(Rule {
                scopes: selectors(scope),
                foreground: fg,
                style: dict_str(settings, "fontStyle").map(str::to_owned),
                extra,
            });
        } else {
            // The global settings: the editor colours.
            for (k, v) in settings {
                let P::Str(v) = v else {
                    src.ignored += 1;
                    continue;
                };
                let key = match k.as_str() {
                    "background" => "editor.background",
                    "foreground" => "editor.foreground",
                    "caret" => "editorCursor.foreground",
                    "selection" => "editor.selectionBackground",
                    "lineHighlight" => "editor.lineHighlightBackground",
                    "findHighlight" => "editor.findMatchHighlightBackground",
                    "gutter" => "editorGutter.background",
                    "gutterForeground" => "editorLineNumber.foreground",
                    _ => {
                        src.ignored += 1;
                        continue;
                    }
                };
                src.colors.push((key.to_owned(), v.clone()));
            }
        }
    }
    Ok(src)
}

// ------------------------------------------------------------------- JSON

/// Remove comments and trailing commas (VS Code reads JSON with both) and
/// check the nesting depth. The result is strict JSON.
fn strip_jsonc(src: &str) -> Result<String, ImportError> {
    let mut out = String::with_capacity(src.len());
    let mut chars = src.chars().peekable();
    let (mut in_str, mut esc) = (false, false);
    let mut depth = 0usize;
    // Position in `out` of a comma that may turn out to be trailing.
    let mut comma: Option<usize> = None;
    while let Some(c) = chars.next() {
        if in_str {
            out.push(c);
            if esc {
                esc = false;
            } else if c == '\\' {
                esc = true;
            } else if c == '"' {
                in_str = false;
            }
            continue;
        }
        match c {
            '/' if chars.peek() == Some(&'/') => {
                for n in chars.by_ref() {
                    if n == '\n' {
                        out.push('\n');
                        break;
                    }
                }
                continue;
            }
            '/' if chars.peek() == Some(&'*') => {
                chars.next();
                let mut prev = ' ';
                for n in chars.by_ref() {
                    if prev == '*' && n == '/' {
                        break;
                    }
                    prev = n;
                }
                continue;
            }
            c if c.is_whitespace() => {
                out.push(c);
                continue;
            }
            '}' | ']' => {
                if let Some(i) = comma.take() {
                    out.remove(i);
                }
                depth = depth.saturating_sub(1);
            }
            '{' | '[' => {
                depth += 1;
                if depth > MAX_DEPTH {
                    return Err(ImportError::Invalid);
                }
            }
            _ => {}
        }
        comma = None;
        if c == ',' {
            comma = Some(out.len());
        }
        if c == '"' {
            in_str = true;
        }
        out.push(c);
    }
    Ok(out)
}

fn unquote(lexeme: &str) -> Option<String> {
    let inner = lexeme.strip_prefix('"')?.strip_suffix('"')?;
    let mut out = String::with_capacity(inner.len());
    let mut it = inner.chars();
    while let Some(c) = it.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match it.next()? {
            'n' | 't' | 'r' | 'b' | 'f' => out.push(' '),
            'u' => {
                let hex: String = it.by_ref().take(4).collect();
                out.push(
                    u32::from_str_radix(&hex, 16)
                        .ok()
                        .and_then(char::from_u32)
                        .unwrap_or('\u{FFFD}'),
                );
            }
            other => out.push(other),
        }
    }
    Some(out)
}

fn member<'a>(members: &'a [(String, Node)], key: &str) -> Option<&'a Node> {
    members
        .iter()
        .rev()
        .find(|(k, _)| unquote(k).as_deref() == Some(key))
        .map(|(_, v)| v)
}

fn string_of(n: &Node) -> Option<String> {
    match n {
        Node::Scalar(s) => unquote(s),
        _ => None,
    }
}

fn read_vscode(text: &str) -> Result<Source, ImportError> {
    let clean = strip_jsonc(text)?;
    let tree = json::tree(&clean).map_err(|_| ImportError::Invalid)?;
    let Node::Object(root) = &tree else {
        return Err(ImportError::Invalid);
    };
    let mut src = Source {
        name: member(root, "name")
            .and_then(string_of)
            .filter(|n| !n.trim().is_empty()),
        dark: member(root, "type")
            .and_then(string_of)
            .map(|t| !t.eq_ignore_ascii_case("light") && !t.eq_ignore_ascii_case("hc-light")),
        ..Source::default()
    };
    let colors = member(root, "colors");
    let tokens = member(root, "tokenColors").or_else(|| member(root, "settings"));
    if colors.is_none() && tokens.is_none() {
        return Err(ImportError::Invalid);
    }
    src.ignored += root
        .iter()
        .filter(|(k, _)| {
            !matches!(
                unquote(k).as_deref(),
                Some("name" | "type" | "colors" | "tokenColors" | "settings" | "$schema")
            )
        })
        .count();
    if let Some(Node::Object(c)) = colors {
        for (k, v) in c {
            match (unquote(k), string_of(v)) {
                (Some(k), Some(v)) => src.colors.push((k, v)),
                _ => src.ignored += 1,
            }
        }
    }
    match tokens {
        Some(Node::Array(rules)) => {
            for rule in rules {
                let Node::Object(rule) = rule else {
                    src.ignored += 1;
                    continue;
                };
                let scopes = match member(rule, "scope") {
                    Some(Node::Array(a)) => a
                        .iter()
                        .filter_map(string_of)
                        .flat_map(|s| selectors(&s))
                        .collect(),
                    Some(n) => string_of(n).map(|s| selectors(&s)).unwrap_or_default(),
                    None => Vec::new(),
                };
                let (fg, style, extra) = match member(rule, "settings") {
                    Some(Node::Object(s)) => (
                        member(s, "foreground").and_then(string_of),
                        member(s, "fontStyle").and_then(string_of),
                        s.iter()
                            .filter(|(k, _)| {
                                !matches!(unquote(k).as_deref(), Some("foreground" | "fontStyle"))
                            })
                            .count(),
                    ),
                    _ => (None, None, 0),
                };
                src.rules.push(Rule {
                    scopes,
                    foreground: fg,
                    style,
                    extra,
                });
            }
        }
        // A path to another theme file (not followed).
        Some(_) => src.ignored += 1,
        None => {}
    }
    Ok(src)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::themes;

    const TM: &str = r##"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>name</key><string>Sample &amp; Co</string>
  <key>uuid</key><string>0000</string>
  <key>settings</key>
  <array>
    <dict>
      <key>settings</key>
      <dict>
        <key>background</key><string>#1B1D26</string>
        <key>foreground</key><string>#D8DAE6</string>
        <key>caret</key><string>#66CCFF</string>
        <key>lineHighlight</key><string>#FFFFFF10</string>
        <key>selection</key><string>#3A5FCD80</string>
        <key>gutter</key><string>#161821</string>
        <key>gutterForeground</key><string>#6B7089</string>
        <key>invisibles</key><string>#333333</string>
      </dict>
    </dict>
    <dict>
      <key>name</key><string>Comment</string>
      <key>scope</key><string>comment, punctuation.definition.comment</string>
      <key>settings</key><dict><key>foreground</key><string>#707590</string>
        <key>fontStyle</key><string>italic</string></dict>
    </dict>
    <dict>
      <key>scope</key><string>source.x string.quoted</string>
      <key>settings</key><dict><key>foreground</key><string>#E6B450</string></dict>
    </dict>
    <dict>
      <key>scope</key><string>keyword.control</string>
      <key>settings</key><dict><key>foreground</key><string>#FF7A93</string></dict>
    </dict>
    <dict>
      <key>scope</key><string>markup.inserted</string>
      <key>settings</key><dict><key>foreground</key><string>#7FC98A</string></dict>
    </dict>
    <dict>
      <key>scope</key><string>markup.heading</string>
      <key>settings</key><dict><key>fontStyle</key><string>bold</string></dict>
    </dict>
  </array>
</dict>
</plist>"##;

    const VS: &str = r##"{
  // sample, written for the tests
  "name": "Sample Light",
  "type": "light",
  "include": "./other.json",
  "colors": {
    "editor.background": "#FAF8F2",
    "editor.foreground": "#2B2B2B",
    "sideBar.background": "#EFEBE0",
    "editorLineNumber.foreground": "#8A8678",
    "editor.selectionBackground": "#3366FF40",
    "editorError.foreground": "#C0392B",
    "editorGroup.border": "#D8D2C0",
    "tab.activeBackground": "#FFFFFF",
    "tab.inactiveBackground": "#E6E2D6",
    "tab.hoverBackground": "#F2EFE6",
    "tab.activeBorderTop": "#7A3E9D",
    "editorGutter.background": "#F4F1E8",
    "editorLineNumber.activeForeground": "#2B2B2B",
    "editor.lineHighlightBackground": "#00000010",
    "editor.findMatchHighlightBackground": "#EA5C0055",
    "editor.findMatchBackground": "#A8AC94",
    "editorBracketMatch.border": "#888888",
    "statusBar.background": "#0066B8",
    "minimap.background": "#F6F3EA",
    "editorGutter.addedBackground": "#2EA04380",
    "editorGutter.modifiedBackground": "#0969DA",
    "editorGutter.deletedBackground": "#CF222E",
    "diffEditor.insertedTextBackground": "#2EA04333",
    "diffEditor.removedTextBackground": "#CF222E33",
    "focusBorder": "#0969DA",
  },
  "tokenColors": [
    { "scope": ["keyword", "storage.type"], "settings": { "foreground": "#7A3E9D", "fontStyle": "bold" } },
    { "scope": "string", "settings": { "foreground": "#1F7A3A" } },
    { "scope": "constant.numeric", "settings": { "foreground": "#B05000" } },
    { "scope": "entity.name.function", "settings": { "foreground": "#005CC5" } },
    { "scope": "markup.bold", "settings": { "fontStyle": "bold" } },
  ]
}"##;

    #[test]
    fn tmtheme_converts_and_loads() {
        let r = convert(TM.as_bytes(), "file").unwrap();
        assert_eq!(r.name, "Sample & Co");
        let (name, p) = themes::parse(&r.text).unwrap();
        assert_eq!(name, "Sample & Co");
        assert!(p.dark);
        assert_eq!(p.canvas, Color32::from_rgb(0x1B, 0x1D, 0x26));
        assert_eq!(p.text, Color32::from_rgb(0xD8, 0xDA, 0xE6));
        assert_eq!(p.syntax.comment, Color32::from_rgb(0x70, 0x75, 0x90));
        assert_eq!(p.syntax.string, Color32::from_rgb(0xE6, 0xB4, 0x50));
        assert_eq!(p.syntax.keyword, Color32::from_rgb(0xFF, 0x7A, 0x93));
        // Dropped: uuid, invisibles and the heading rule.
        assert_eq!(r.dropped, 3);
        // fontStyle and the change scopes (#969).
        assert_eq!(p.ui.styles.comment, crate::theme::font::ITALIC);
        assert_eq!(p.ui.styles.keyword, 0);
        let green = Some(Color32::from_rgb(0x7F, 0xC9, 0x8A));
        assert_eq!((p.ui.diff_add, p.ui.git_new), (green, green));
        assert!(p.ui.diff_remove.is_none() && p.ui.sidebar.is_none());
        let line = |k: &str| {
            r.text
                .lines()
                .find_map(|l| l.strip_prefix(&format!("{k} = ")))
                .map(str::to_owned)
        };
        assert_eq!(line("gutter").as_deref(), Some("#161821"));
        assert_eq!(line("muted").as_deref(), Some("#6B7089"));
        // #FFFFFF10 over #1B1D26 is a faint lift, not white.
        let cl = line("current-line").unwrap();
        assert_ne!(cl, "#FFFFFF");
        assert!(cl.as_str() > "#1B1D26");
        // #3A5FCD80 over the canvas lies between both.
        assert_eq!(p.ui.selection, Some(Color32::from_rgb(0x2B, 0x3E, 0x7A)));
    }

    #[test]
    fn vscode_converts_with_comments_and_trailing_commas() {
        let r = convert(VS.as_bytes(), "file").unwrap();
        let (name, p) = themes::parse(&r.text).unwrap();
        assert_eq!(name, "Sample Light");
        assert!(!p.dark);
        assert_eq!(p.canvas, Color32::from_rgb(0xFA, 0xF8, 0xF2));
        assert_eq!(p.surface, Color32::from_rgb(0xEF, 0xEB, 0xE0));
        assert_eq!(p.error, Color32::from_rgb(0xC0, 0x39, 0x2B));
        assert_eq!(p.syntax.keyword, Color32::from_rgb(0x7A, 0x3E, 0x9D));
        assert_eq!(p.syntax.number, Color32::from_rgb(0xB0, 0x50, 0x00));
        // The selection colour has alpha: flattened onto the canvas, so
        // the accent is opaque and not the raw blue.
        assert_ne!(p.accent, Color32::from_rgb(0x33, 0x66, 0xFF));
        assert_eq!(p.ui.tab_active, Some(Color32::WHITE));
        assert_eq!(p.ui.tab_inactive, Some(Color32::from_rgb(0xE6, 0xE2, 0xD6)));
        assert_eq!(p.ui.tab_accent, Some(Color32::from_rgb(0x7A, 0x3E, 0x9D)));
        assert_eq!(p.ui.gutter, Some(Color32::from_rgb(0xF4, 0xF1, 0xE8)));
        assert_eq!(
            p.ui.find_match_current,
            Some(Color32::from_rgb(0xA8, 0xAC, 0x94))
        );
        assert_eq!(
            p.ui.bracket_match,
            Some(Color32::from_rgb(0x88, 0x88, 0x88))
        );
        assert!(p.ui.tab_hover.is_some() && p.ui.line_number_active.is_some());
        // 6% black over the canvas: a little darker, same hue.
        assert_eq!(p.ui.current_line, Some(Color32::from_rgb(0xEA, 0xE8, 0xE3)));
        // The translucent orange is blended, not dropped or kept raw.
        assert_ne!(p.ui.find_match, Some(Color32::from_rgb(0xEA, 0x5C, 0x00)));
        assert!(p.ui.find_match.is_some());
        // The keys of #969.
        let c = Color32::from_rgb;
        assert_eq!(p.ui.sidebar, Some(c(0xEF, 0xEB, 0xE0)));
        assert_eq!(p.ui.minimap, Some(c(0xF6, 0xF3, 0xEA)));
        // Half see-through green over the canvas.
        assert_eq!(p.ui.git_new, Some(c(0x94, 0xCC, 0x9A)));
        assert_eq!(p.ui.git_modified, Some(c(0x09, 0x69, 0xDA)));
        assert_eq!(p.ui.git_deleted, Some(c(0xCF, 0x22, 0x2E)));
        // Tints are drawn by the comparison: the plain colour.
        assert_eq!(p.ui.diff_add, Some(c(0x2E, 0xA0, 0x43)));
        assert_eq!(p.ui.diff_remove, Some(c(0xCF, 0x22, 0x2E)));
        assert_eq!(p.ui.focus, Some(c(0x09, 0x69, 0xDA)));
        // Dark text would be unreadable on the blue status bar.
        assert_eq!(p.ui.statusbar, None);
        assert!(p.ui.toolbar.is_none() && p.ui.minimap_view.is_none());
        assert_eq!(p.ui.styles.keyword, crate::theme::font::BOLD);
        assert_eq!(p.ui.styles.string, 0);
        // include, the bold rule and the status bar are not used.
        assert_eq!(r.dropped, 3);
    }

    #[test]
    fn a_style_without_a_colour_and_a_readable_status_bar_are_kept() {
        let r = convert(
            br##"{"colors":{"editor.background":"#101010","editor.foreground":"#EEEEEE",
                "statusBar.background":"#202020","diffEditor.insertedTextBackground":"#00FF0000"},
              "tokenColors":[{"scope":"comment","settings":{"fontStyle":"Italic underline"}},
                {"scope":"keyword","settings":{"foreground":"#FF0000","fontStyle":""}}]}"##,
            "f",
        )
        .unwrap();
        assert!(
            r.text.contains("\ncomment = italic underline\n"),
            "{}",
            r.text
        );
        assert!(r.text.contains("\nkeyword = #FF0000\n"), "{}", r.text);
        let (_, p) = themes::parse(&r.text).unwrap();
        assert_eq!(p.ui.statusbar, Some(Color32::from_rgb(0x20, 0x20, 0x20)));
        assert_eq!(p.ui.diff_add, None, "fully transparent");
        assert!(p.ui.git_new.is_none() && p.ui.focus.is_none());
        assert_eq!(r.dropped, 1, "the transparent colour");
    }

    /// `text` and `muted` are drawn on the surface, side bar and status
    /// bar: a colour either is hard to read on is not used for any of them.
    #[test]
    fn unreadable_areas_are_left_out() {
        assert_eq!(UI_KEYS[SURFACE].0, "surface");
        let theme = |side: &str, more: &str| {
            let src = format!(
                r##"{{"colors":{{"editor.background":"#1E1E1E","editor.foreground":"#FFFFFF",
                "editorLineNumber.foreground":"#858585","statusBar.background":"#007ACC",
                "sideBar.background":"{side}"{more}}}}}"##
            );
            let r = convert(src.as_bytes(), "f").unwrap();
            (themes::parse(&r.text).unwrap().1, r.dropped)
        };
        let c = |v: u8| Color32::from_rgb(v, v, v);
        // White is 4.5:1 on the blue, the line number grey is not 3:1.
        let (p, dropped) = theme("#252526", "");
        assert_eq!(p.ui.statusbar, None);
        assert_eq!(p.ui.sidebar, Some(Color32::from_rgb(0x25, 0x25, 0x26)));
        assert_eq!((p.surface, dropped), (p.ui.sidebar.unwrap(), 1));
        // A light side bar next to a dark editor: not the surface either.
        let (p, dropped) = theme("#F3F3F3", "");
        assert_eq!((p.ui.sidebar, dropped), (None, 2));
        assert_eq!(p.surface, blend(p.canvas, p.text, 0.06));
        // The next surface colour of the theme is used first.
        let (p, _) = theme("#F3F3F3", r##","panel.background":"#202020""##);
        assert_eq!((p.ui.sidebar, p.surface), (None, c(0x20)));
        assert!(crate::dialogbuttons::contrast(p.text, p.sidebar_bg()) >= 4.5);
    }

    #[test]
    fn rejects_entities_and_internal_subsets() {
        let evil = TM.replace("<plist", "<!DOCTYPE x [<!ENTITY a \"b\">]>\n<plist");
        assert_eq!(convert(evil.as_bytes(), "x"), Err(ImportError::Invalid));
        let ent = TM.replace("&amp;", "&xxe;");
        assert_eq!(convert(ent.as_bytes(), "x"), Err(ImportError::Invalid));
    }

    #[test]
    fn rejects_deep_nesting_and_large_files() {
        let deep = format!("{}1{}", "[".repeat(500), "]".repeat(500));
        let json = format!("{{\"colors\": {deep}}}");
        assert_eq!(convert(json.as_bytes(), "x"), Err(ImportError::Invalid));
        let xml = format!(
            "<plist>{}{}</plist>",
            "<array>".repeat(500),
            "</array>".repeat(500)
        );
        assert_eq!(convert(xml.as_bytes(), "x"), Err(ImportError::Invalid));
        let big = vec![b' '; MAX_BYTES + 1];
        assert_eq!(convert(&big, "x"), Err(ImportError::TooLarge));
    }

    #[test]
    fn not_a_theme_is_invalid_or_empty() {
        assert_eq!(convert(b"hello", "x"), Err(ImportError::Invalid));
        assert_eq!(convert(b"{\"a\": 1}", "x"), Err(ImportError::Invalid));
        assert_eq!(convert(b"\xFF\xFE", "x"), Err(ImportError::Invalid));
        assert_eq!(
            convert(br##"{"colors": {"tab.border": "#fff"}}"##, "x"),
            Err(ImportError::NoColours)
        );
        assert_eq!(convert(b"<plist><dict>", "x"), Err(ImportError::Invalid));
    }

    #[test]
    fn short_hex_alpha_and_bad_values() {
        assert_eq!(parse_colour("#fff"), Some((255, 255, 255, 255)));
        assert_eq!(parse_colour("#0000"), Some((0, 0, 0, 0)));
        assert_eq!(parse_colour("#11223380"), Some((0x11, 0x22, 0x33, 0x80)));
        assert_eq!(parse_colour("red"), None);
        assert_eq!(parse_colour("#12345"), None);
        assert_eq!(parse_colour("#é23456"), None);
    }

    #[test]
    fn names_are_one_clean_line() {
        assert_eq!(clean_name("A\nB  #c", "f"), "A B c");
        assert_eq!(clean_name("  ", "fallback"), "fallback");
        assert_eq!(
            clean_name("x".repeat(100).as_str(), "f").chars().count(),
            60
        );
        let r = convert(
            br##"{"name":"A #b","colors":{"editor.background":"#101010"}}"##,
            "f",
        );
        assert!(themes::parse(&r.unwrap().text).is_ok());
    }

    #[test]
    fn writing_never_overwrites() {
        let dir = std::env::temp_dir().join(format!("t3-import-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let r = convert(VS.as_bytes(), "f").unwrap();
        assert_eq!(write_new(&dir, &r).unwrap(), "sample-light.theme");
        assert_eq!(write_new(&dir, &r).unwrap(), "sample-light-2.theme");
        std::fs::write(dir.join("sample-light.theme"), "mine").unwrap();
        assert_eq!(write_new(&dir, &r).unwrap(), "sample-light-3.theme");
        assert_eq!(
            std::fs::read_to_string(dir.join("sample-light.theme")).unwrap(),
            "mine"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn file_stems_are_safe() {
        assert_eq!(file_stem("Sample & Co"), "sample-co");
        assert_eq!(file_stem("../../etc/passwd"), "etc-passwd");
        assert_eq!(file_stem("NUL"), "imported-theme");
        assert_eq!(file_stem("###"), "imported-theme");
        assert!(file_stem(&"a".repeat(200)).chars().count() <= 40);
    }
}
