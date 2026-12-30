//! Fonts for the editor font setting: the installed monospaced families
//! plus the fonts that ship with Text³, and the bytes of a family's
//! regular face. Fonts are only read, never installed or changed. The scan
//! memory-maps each font file just long enough to read its names, so only
//! those pages are touched; only the chosen face's file is read in full.
//!
//! Bundled fonts (#176) are separate files in a `fonts` folder next to the
//! program, not part of the executable, so they cost nothing at start-up
//! or in memory until chosen: JetBrains Mono, Fira Code, Cascadia Code,
//! Source Code Pro, IBM Plex Mono and Inconsolata (SIL OFL 1.1, licences
//! beside them in assets/fonts). Hack is egui's built-in monospace font.

use std::path::{Path, PathBuf};

pub mod subset;

/// The most liked coding fonts among Notepad++, Sublime Text and other
/// editor users, best known first (survey in docs/FONTS.md). Shown at the
/// top of the list when available. Six of them ship with Text³; the
/// others come with the operating system or are commonly installed.
pub const RECOMMENDED: &[&str] = &[
    "JetBrains Mono",
    "Fira Code",
    "Cascadia Code",
    "Consolas",
    "Source Code Pro",
    "Menlo",
    "SF Mono",
    "Monaco",
    "Inconsolata",
    "IBM Plex Mono",
    "Cascadia Mono",
    "DejaVu Sans Mono",
    "Ubuntu Mono",
    "Hack",
    "Courier New",
    "Lucida Console",
];

/// The families that ship with Text³ (files in the `fonts` folder).
pub const BUNDLED: &[&str] = &[
    "JetBrains Mono",
    "Fira Code",
    "Cascadia Code",
    "Source Code Pro",
    "IBM Plex Mono",
    "Inconsolata",
];

/// The fonts available to choose, recommended ones first.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FontList {
    /// Available families from [`RECOMMENDED`], in that order.
    pub recommended: Vec<String>,
    /// Every other monospaced family, sorted.
    pub others: Vec<String>,
}

/// Where the bundled fonts are for the executable `exe`: `fonts` next to
/// it (Windows, portable archives), `Contents/Resources/fonts` in
/// Text³.app, `/usr/share/text3/fonts` for `/usr/bin/text3` (deb).
pub fn bundled_dir_for(exe: &Path) -> Option<PathBuf> {
    let dir = exe.parent()?;
    let mut candidates = vec![
        dir.join("fonts"),
        dir.join("../Resources/fonts"),
        dir.join("../share/text3/fonts"),
    ];
    // Development builds run from target/: use the repository's copies.
    if cfg!(debug_assertions) {
        candidates.push(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/fonts"));
    }
    candidates.into_iter().find(|d| d.is_dir())
}

fn database() -> fontdb::Database {
    let mut db = fontdb::Database::new();
    db.load_system_fonts();
    if let Some(dir) = std::env::current_exe()
        .ok()
        .and_then(|e| e.canonicalize().ok())
        .and_then(|e| bundled_dir_for(&e))
    {
        db.load_fonts_dir(dir);
    }
    db
}

/// Sort `families` into recommended and other monospaced fonts.
/// `families` are (name, is monospaced) pairs; recommended fonts count
/// even when the font does not mark itself fixed-pitch.
pub fn arrange(families: impl IntoIterator<Item = (String, bool)>) -> FontList {
    let mut all: Vec<(String, bool)> = families
        .into_iter()
        .filter(|(n, _)| !n.starts_with('.'))
        .collect();
    all.sort_by_key(|(n, _)| n.to_lowercase());
    let recommended: Vec<String> = RECOMMENDED
        .iter()
        .filter_map(|r| {
            all.iter()
                .find(|(n, _)| n.eq_ignore_ascii_case(r))
                .map(|(n, _)| n.clone())
        })
        .collect();
    let mut others: Vec<String> = all
        .into_iter()
        .filter(|(n, mono)| *mono && !recommended.iter().any(|r| r.eq_ignore_ascii_case(n)))
        .map(|(n, _)| n)
        .collect();
    others.dedup();
    FontList {
        recommended,
        others,
    }
}

/// Installed and bundled fonts to choose from. Scans the system font
/// folders, so call it off the UI thread.
pub fn monospace_families() -> FontList {
    let db = database();
    arrange(
        db.faces()
            .filter_map(|f| f.families.first().map(|(n, _)| (n.clone(), f.monospaced))),
    )
}

/// The regular face of `family`: (file bytes, face index in the file).
pub fn load_family(family: &str) -> Option<(Vec<u8>, u32)> {
    let db = database();
    let query = fontdb::Query {
        families: &[fontdb::Family::Name(family)],
        ..Default::default()
    };
    let id = db.query(&query)?;
    let face = db.face(id)?;
    let bytes = match &face.source {
        fontdb::Source::File(path) => std::fs::read(path).ok()?,
        fontdb::Source::Binary(data) | fontdb::Source::SharedFile(_, data) => {
            data.as_ref().as_ref().to_vec()
        }
    };
    Some((bytes, face.index))
}

/// Font bytes shared with egui (memory-mapped) and the face index.
pub type Face = (std::sync::Arc<dyn AsRef<[u8]> + Send + Sync>, u32);

/// Where the system interface font lives (#185), first match wins: SF Pro
/// on macOS, Segoe UI on Windows, Noto Sans or Cantarell on Linux.
fn ui_font_candidates() -> Vec<(PathBuf, u32)> {
    if cfg!(target_os = "macos") {
        vec![("/System/Library/Fonts/SFNS.ttf".into(), 0)]
    } else if cfg!(windows) {
        let fonts = windows_fonts();
        vec![(fonts.join("segoeui.ttf"), 0)]
    } else {
        [
            "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf",
            "/usr/share/fonts/noto/NotoSans-Regular.ttf",
            "/usr/share/fonts/google-noto/NotoSans-Regular.ttf",
            "/usr/share/fonts/google-noto-vf/NotoSans[wght].ttf",
            "/usr/share/fonts/opentype/cantarell/Cantarell-VF.otf",
            "/usr/share/fonts/cantarell/Cantarell-VF.otf",
        ]
        .iter()
        .flat_map(|p| with_host(p))
        .map(|p| (p, 0))
        .collect()
    }
}

/// A system font's path and where Flatpak shows the system's fonts (#782).
fn with_host(path: &str) -> [PathBuf; 2] {
    let host = path.replacen("/usr/share/fonts", "/run/host/fonts", 1);
    [path.into(), host.into()]
}

/// The CJK font for an interface language (ja, ko, zh-CN, zh-TW), so the
/// interface is drawn with that language's glyph forms from the first
/// frame. Other languages, and paths not found, are left to the system
/// font fallback.
fn cjk_font_candidates(locale: &str) -> Vec<(PathBuf, u32)> {
    let lang = locale.to_ascii_lowercase();
    let kind = if lang.starts_with("ja") {
        0
    } else if lang.starts_with("ko") {
        1
    } else if lang == "zh-tw" || lang == "zh-hk" || lang.starts_with("zh-hant") {
        3
    } else if lang.starts_with("zh") {
        2
    } else {
        return Vec::new();
    };
    if cfg!(target_os = "macos") {
        let f = "/System/Library/Fonts/";
        match kind {
            0 => vec![(format!("{f}ヒラギノ角ゴシック W3.ttc").into(), 0)],
            1 => vec![(format!("{f}AppleSDGothicNeo.ttc").into(), 0)],
            2 => vec![(format!("{f}Hiragino Sans GB.ttc").into(), 0)],
            _ => Vec::new(),
        }
    } else if cfg!(windows) {
        let f = windows_fonts();
        let names: &[&str] = match kind {
            0 => &["YuGothR.ttc", "meiryo.ttc", "msgothic.ttc"],
            1 => &["malgun.ttf"],
            2 => &["msyh.ttc", "simsun.ttc"],
            _ => &["msjh.ttc", "mingliu.ttc"],
        };
        names.iter().map(|n| (f.join(n), 0)).collect()
    } else {
        // Noto Sans CJK collections: faces JP, KR, SC, TC in that order.
        [
            "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
            "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
        ]
        .iter()
        .flat_map(|p| with_host(p))
        .map(|p| (p, kind))
        .collect()
    }
}

#[cfg(windows)]
fn windows_fonts() -> PathBuf {
    std::env::var_os("WINDIR")
        .map_or_else(|| PathBuf::from(r"C:\Windows"), PathBuf::from)
        .join("Fonts")
}

#[cfg(not(windows))]
fn windows_fonts() -> PathBuf {
    PathBuf::new()
}

fn first_mapped(candidates: Vec<(PathBuf, u32)>) -> Option<Face> {
    candidates
        .into_iter()
        .find_map(|(path, index)| text3_platform::map_file(&path).ok().map(|m| (m, index)))
}

/// The system interface font, memory-mapped, if found.
pub fn ui_face() -> Option<Face> {
    first_mapped(ui_font_candidates())
}

/// The CJK font for `locale`'s interface, memory-mapped, if any.
pub fn cjk_face(locale: &str) -> Option<Face> {
    first_mapped(cjk_font_candidates(locale))
}

/// The ideograph a CJK face is sized by: in Japanese, Chinese and Korean
/// faces alike.
const IDEOGRAPH: char = '日';

/// A CJK face's vertical metrics and an ideograph's ink, in ems: ascent,
/// row height (ascent − descent + line gap, as egui lays out rows), and
/// the ink's bottom and top above the baseline. Measured once for the
/// first face, then compared with each fallback ([`cjk_fallback_tweak`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CjkMetrics(f32, f32, f32, f32);

/// See [`CjkMetrics`]; `None` for a face without an ideograph.
pub fn cjk_metrics(face: &Face) -> Option<CjkMetrics> {
    em_metrics(face, IDEOGRAPH)
}

/// What a lighter file without 日 (Malgun Gothic Semilight has no Chinese
/// characters) is measured on instead, scaled by its regular face's ratio
/// of 日 to it.
const HANGUL: char = '한';

/// A face's vertical metrics, as [`CjkMetrics`], with the ink of `ch`.
fn em_metrics(face: &Face, ch: char) -> Option<CjkMetrics> {
    use skrifa::MetadataProvider;
    use skrifa::instance::{LocationRef, Size};
    /// The lowest and highest point of an outline (its control points
    /// included: close enough for an ideograph's straight strokes).
    struct Ink(f32, f32);
    impl Ink {
        fn y(&mut self, y: f32) {
            self.0 = self.0.min(y);
            self.1 = self.1.max(y);
        }
    }
    impl skrifa::outline::OutlinePen for Ink {
        fn move_to(&mut self, _: f32, y: f32) {
            self.y(y);
        }
        fn line_to(&mut self, _: f32, y: f32) {
            self.y(y);
        }
        fn quad_to(&mut self, _: f32, cy: f32, _: f32, y: f32) {
            self.y(cy);
            self.y(y);
        }
        fn curve_to(&mut self, _: f32, cy0: f32, _: f32, cy1: f32, _: f32, y: f32) {
            self.y(cy0);
            self.y(cy1);
            self.y(y);
        }
        fn close(&mut self) {}
    }
    let font = skrifa::FontRef::from_index((*face.0).as_ref(), face.1).ok()?;
    let m = font.metrics(Size::unscaled(), LocationRef::default());
    let em = f32::from(m.units_per_em);
    let glyph = font.outline_glyphs().get(font.charmap().map(ch)?)?;
    let mut ink = Ink(f32::INFINITY, f32::NEG_INFINITY);
    glyph
        .draw(
            skrifa::outline::DrawSettings::unhinted(Size::unscaled(), LocationRef::default()),
            &mut ink,
        )
        .ok()?;
    (em > 0.0 && ink.1 > ink.0).then(|| {
        CjkMetrics(
            m.ascent / em,
            (m.ascent - m.descent + m.leading) / em,
            ink.0 / em,
            ink.1 / em,
        )
    })
}

/// Where the first CJK face's ideographs sit beside Latin text (#711): the
/// centre of 日's ink this far below the centre of H's ink, in font sizes
/// (negative: above): where Hiragino Sans after SF Pro sits with the 0.2
/// offset they were tuned with in the status bar (0.2 to 1e-4).
const IDEOGRAPH_CENTRE: f32 = -0.054_635;

/// egui's downward offset (as `FontTweak`'s `y_offset_factor`) for the
/// first CJK face, whose measure is `cjk`, in a family whose first face is
/// `latin`: its ideographs centred on the Latin capitals as on macOS
/// ([`IDEOGRAPH_CENTRE`]), whatever the faces' ascents and line heights
/// (Noto Sans CJK sat low with a fixed offset). egui puts a fallback
/// face's baseline at its ascent plus half the difference between the
/// family's first face's row height and its own. `None` without an H or
/// when the result would be far off.
pub fn cjk_first_offset(latin: &Face, cjk: &CjkMetrics) -> Option<f32> {
    let CjkMetrics(al, hl, _, cap) = em_metrics(latin, 'H')?;
    let CjkMetrics(ac, hc, low, top) = *cjk;
    let offset = IDEOGRAPH_CENTRE - ac + al - 0.5 * (hl - hc) + 0.5 * (low + top) - 0.5 * cap;
    (-0.5..=0.8).contains(&offset).then_some(offset)
}

/// egui's scale and downward offset (a fraction of the font size, as
/// `FontTweak`'s `scale` and `y_offset_factor`) for a CJK face that only
/// fills in after the face `first` measures (whose own offset is
/// `first_offset`), so its
/// ideographs come out as tall as `first`'s and on the same line (#708).
/// egui puts a face's baseline at its ascent plus half the difference
/// between the row heights of the family's first face and this face, and
/// draws a glyph lowered by the offset; both scale with `scale`. `None`
/// when either face has no ideograph, or the match would be far off (a
/// face that is not CJK).
pub fn cjk_fallback_tweak(
    first: &CjkMetrics,
    fallback: &CjkMetrics,
    first_offset: f32,
) -> Option<(f32, f32)> {
    let CjkMetrics(ap, hp, lowp, topp) = *first;
    let CjkMetrics(ag, hg, lowg, topg) = *fallback;
    let scale = (topp - lowp) / (topg - lowg);
    // The ink tops level: first's top below the row's top (in font sizes)
    // = this one's, solved for this one's offset.
    let offset = (ap - 0.5 * hp + first_offset - topp) / scale - (ag - 0.5 * hg - topg);
    ((0.75..=1.33).contains(&scale) && (-0.5..=0.8).contains(&offset)).then_some((scale, offset))
}

/// The file (and face index) [`cjk_face`] maps for `locale`: the first
/// candidate that is there.
pub fn cjk_file(locale: &str) -> Option<(PathBuf, u32)> {
    cjk_font_candidates(locale)
        .into_iter()
        .find(|(path, _)| path.is_file())
}

/// `locale`'s CJK face for after another CJK face whose file is
/// `first_file` and whose [`darkness`] is `first_darkness`; `None` when it
/// is in that same file (#707 review: each face of Linux's Noto Sans CJK
/// collection covers every script, so another face of it adds only
/// memory) or not there. Where the font has other weights in files of
/// its own (Windows), the one, of those and the regular, whose ideographs
/// are as heavy as the first face's (#718: Malgun Gothic and Microsoft
/// YaHei beside Yu Gothic looked bold; #724: Yu Gothic beside them looked
/// light), and the regular when none can be measured. With the face, its measure
/// for sizing it to the first one (#708): a lighter file without 日
/// (Malgun Gothic Semilight) has its regular face's ideograph, the same
/// design, with its own line metrics.
pub fn other_cjk_face(
    locale: &str,
    first_file: Option<&Path>,
    first_darkness: Option<f32>,
) -> Option<(Face, Option<CjkMetrics>)> {
    let (path, index) = cjk_file(locale)?;
    if Some(path.as_path()) == first_file {
        return None;
    }
    let regular = text3_platform::map_file(&path).ok().map(|m| (m, index))?;
    let regular_measure = cjk_metrics(&regular);
    let (Some(target), Some(own)) = (first_darkness, darkness(&regular)) else {
        return Some((regular, regular_measure));
    };
    // A file without 日 is measured on 한, as heavy relative to 日 as in
    // the regular face (#719 review: candidates compared on one glyph).
    let ratio = stroke_of(&regular, HANGUL).map(|h| own / h);
    let measured = |f: &Face| darkness(f).or_else(|| Some(stroke_of(f, HANGUL)? * ratio?));
    let others = weight_variants(locale)
        .into_iter()
        .filter(|(p, _)| *p != path && p.is_file())
        .filter_map(|(p, i)| text3_platform::map_file(&p).ok().map(|m| (m, i)))
        .map(|f| (measured(&f), f));
    let chosen = closest_weight(target, (own, regular), others);
    let measure = cjk_metrics(&chosen).or_else(|| {
        let CjkMetrics(_, _, low, top) = regular_measure?;
        let CjkMetrics(ascent, height, ..) = em_metrics(&chosen, HANGUL)?;
        Some(CjkMetrics(ascent, height, low, top))
    });
    Some((chosen, measure))
}

/// Of the regular face (`own` heavy) and `others` (how heavy, where
/// measured), the one closest to `target`; the regular when no other is
/// measured.
fn closest_weight<T>(
    target: f32,
    (own, regular): (f32, T),
    others: impl IntoIterator<Item = (Option<f32>, T)>,
) -> T {
    others
        .into_iter()
        .filter_map(|(d, f)| d.map(|d| (d, f)))
        .chain(std::iter::once((own, regular)))
        .min_by(|a, b| (a.0 - target).abs().total_cmp(&(b.0 - target).abs()))
        .map(|(_, f)| f)
        .expect("the regular face is always there")
}

/// `locale`'s CJK font in its other text weights, where the system has
/// them as files of their own: Windows' Yu Gothic Light and Medium, Malgun
/// Gothic Semilight, Microsoft YaHei and JhengHei Light (bold faces are
/// for bold, never matched; PM decision on #718: heavier weights too).
fn weight_variants(locale: &str) -> Vec<(PathBuf, u32)> {
    if !cfg!(windows) {
        return Vec::new();
    }
    let lang = locale.to_ascii_lowercase();
    let names: &[&str] = if lang.starts_with("ja") {
        &["YuGothL.ttc", "YuGothM.ttc"]
    } else if lang.starts_with("ko") {
        &["malgunsl.ttf"]
    } else if lang == "zh-tw" || lang == "zh-hk" || lang.starts_with("zh-hant") {
        &["msjhl.ttc"]
    } else if lang.starts_with("zh") {
        &["msyhl.ttc"]
    } else {
        &[]
    };
    let f = windows_fonts();
    names.iter().map(|n| (f.join(n), 0)).collect()
}

/// How heavy a face's ideographs are: the mean stroke width of 日 (twice
/// its ink area over its outline's length) over its ink height, so faces
/// drawn at the same ideograph height (#708) compare stroke for stroke,
/// however wide their 日 is.
pub fn darkness(face: &Face) -> Option<f32> {
    stroke_of(face, IDEOGRAPH)
}

/// [`darkness`] measured on `ch`.
fn stroke_of(face: &Face, ch: char) -> Option<f32> {
    use skrifa::MetadataProvider;
    use skrifa::instance::{LocationRef, Size};
    /// The outline's signed area (shoelace) and length, curves as short
    /// lines, and its lowest and highest point.
    #[derive(Default)]
    struct Area {
        start: (f32, f32),
        at: (f32, f32),
        sum: f32,
        length: f32,
        low: f32,
        top: f32,
    }
    impl Area {
        fn to(&mut self, x: f32, y: f32) {
            self.sum += self.at.0 * y - x * self.at.1;
            self.length += (x - self.at.0).hypot(y - self.at.1);
            self.at = (x, y);
            self.low = self.low.min(y);
            self.top = self.top.max(y);
        }
    }
    impl skrifa::outline::OutlinePen for Area {
        fn move_to(&mut self, x: f32, y: f32) {
            self.start = (x, y);
            self.at = (x, y);
            self.low = self.low.min(y);
            self.top = self.top.max(y);
        }
        fn line_to(&mut self, x: f32, y: f32) {
            self.to(x, y);
        }
        fn quad_to(&mut self, cx: f32, cy: f32, x: f32, y: f32) {
            let (x0, y0) = self.at;
            for k in 1..=8 {
                let t = k as f32 / 8.0;
                let u = 1.0 - t;
                self.to(
                    u * u * x0 + 2.0 * u * t * cx + t * t * x,
                    u * u * y0 + 2.0 * u * t * cy + t * t * y,
                );
            }
        }
        fn curve_to(&mut self, cx0: f32, cy0: f32, cx1: f32, cy1: f32, x: f32, y: f32) {
            let (x0, y0) = self.at;
            for k in 1..=8 {
                let t = k as f32 / 8.0;
                let u = 1.0 - t;
                let (a, b, c, d) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
                self.to(
                    a * x0 + b * cx0 + c * cx1 + d * x,
                    a * y0 + b * cy0 + c * cy1 + d * y,
                );
            }
        }
        fn close(&mut self) {
            let (x, y) = self.start;
            self.to(x, y);
        }
    }
    let font = skrifa::FontRef::from_index((*face.0).as_ref(), face.1).ok()?;
    let glyph = font.outline_glyphs().get(font.charmap().map(ch)?)?;
    let mut area = Area {
        low: f32::INFINITY,
        top: f32::NEG_INFINITY,
        ..Area::default()
    };
    glyph
        .draw(
            skrifa::outline::DrawSettings::unhinted(Size::unscaled(), LocationRef::default()),
            &mut area,
        )
        .ok()?;
    let height = area.top - area.low;
    (height > 0.0 && area.length > 0.0).then(|| (area.sum / 2.0).abs() * 2.0 / area.length / height)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The weight chosen is the closest to the first face's, lighter or
    /// heavier (#724), and the regular when nothing else is measured (#719
    /// review); a face with neither 日 nor 한 measures nothing.
    #[test]
    fn weights_closest_and_never_heavier() {
        assert_eq!(closest_weight(0.05, (0.08, "R"), [(Some(0.053), "L")]), "L");
        assert_eq!(closest_weight(0.09, (0.08, "R"), [(Some(0.053), "L")]), "R");
        assert_eq!(
            closest_weight(0.12, (0.08, "R"), [(Some(0.11), "M")]),
            "M",
            "heavier too"
        );
        assert_eq!(
            closest_weight(0.05, (0.08, "R"), [(None, "L")]),
            "R",
            "unmeasured"
        );
        let latin = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../assets/fonts/JetBrainsMono-Regular.ttf");
        let latin: Face = (
            std::sync::Arc::new(std::fs::read(latin).expect("a bundled font")),
            0,
        );
        assert_eq!(darkness(&latin), None);
        assert_eq!(stroke_of(&latin, HANGUL), None);
    }

    /// Darker faces measure darker (#718): a CJK face is darker than
    /// nothing, and where Windows has Yu Gothic in several weights, the
    /// heavier ones measure darker, and the face chosen after Yu Gothic
    /// Regular is the lighter Malgun Gothic and YaHei.
    #[test]
    fn darkness_follows_weight() {
        let Some(first) = cjk_face("ja") else {
            return;
        };
        let d = darkness(&first).expect("an ideograph");
        println!("ja: {d}");
        assert!(d > 0.02 && d < 0.3, "{d}");
        let path = |n: &str| windows_fonts().join(n);
        let weights: Vec<f32> = ["YuGothL.ttc", "YuGothR.ttc", "YuGothM.ttc", "YuGothB.ttc"]
            .iter()
            .filter_map(|n| text3_platform::map_file(&path(n)).ok())
            .filter_map(|m| darkness(&(m, 0)))
            .collect();
        println!("Yu Gothic L R M B: {weights:?}");
        assert!(weights.windows(2).all(|w| w[0] < w[1]), "{weights:?}");
        let (file, _) = cjk_file("ja").expect("its file");
        for (l, light) in [("ko", "malgunsl.ttf"), ("zh-CN", "msyhl.ttc")] {
            let Some((f, measure)) = other_cjk_face(l, Some(&file), darkness(&first)) else {
                continue;
            };
            assert!(measure.is_some(), "{l}: measured for its size");
            let light_d = text3_platform::map_file(&path(light))
                .ok()
                .and_then(|m| darkness(&(m, 0)));
            let regular = cjk_face(l).as_ref().and_then(darkness);
            println!(
                "{l}: chosen {:?}, light {light_d:?}, regular {regular:?}",
                darkness(&f)
            );
            if path(light).is_file() {
                let light = text3_platform::map_file(&path(light)).expect("mapped");
                let len = |f: &Face| (*f.0).as_ref().len();
                assert_eq!(len(&f), len(&(light, 0)), "{l}: the lighter file");
            }
        }
        // After Malgun Gothic Regular (a Korean interface), Yu Gothic
        // Medium: heavier than Yu Gothic's regular (#724).
        if let (Some(ko), true) = (cjk_face("ko"), path("YuGothM.ttc").is_file()) {
            let (ko_file, _) = cjk_file("ko").expect("its file");
            let (ja, _) = other_cjk_face("ja", Some(&ko_file), darkness(&ko)).expect("Yu Gothic");
            let medium = text3_platform::map_file(&path("YuGothM.ttc")).expect("mapped");
            let len = |f: &Face| (*f.0).as_ref().len();
            assert_eq!(
                len(&ja),
                len(&(medium, 0)),
                "Yu Gothic Medium after Malgun Gothic"
            );
        }
    }

    /// The first CJK face's offset centres its ideographs on the Latin
    /// capitals (#711): on macOS, Hiragino Sans after SF Pro keeps the 0.2
    /// it was tuned with; every face found gets an offset in range.
    #[test]
    fn first_cjk_offsets() {
        let Some(latin) = ui_face() else {
            return; // No interface font file here.
        };
        for lang in ["ja", "ko", "zh-CN"] {
            let Some(m) = cjk_face(lang).as_ref().and_then(cjk_metrics) else {
                continue;
            };
            let offset = cjk_first_offset(&latin, &m);
            println!("{lang}: {offset:?}");
            assert!(offset.is_some(), "{lang}");
            if cfg!(target_os = "macos") && lang == "ja" {
                assert!((offset.unwrap_or(0.0) - 0.2).abs() < 1e-3, "{offset:?}");
            }
        }
    }

    /// A fallback CJK face is sized and lowered to match the first one
    /// (#708): the same face against itself changes nothing, and the
    /// system's Japanese, Korean and Chinese faces get a scale and an
    /// offset in range.
    #[test]
    fn cjk_fallback_tweaks() {
        let Some(ja) = cjk_face("ja") else {
            return;
        };
        let m = cjk_metrics(&ja).expect("an ideograph");
        let (scale, offset) = cjk_fallback_tweak(&m, &m, 0.2).unwrap();
        assert!(
            (scale - 1.0).abs() < 1e-4 && (offset - 0.2).abs() < 1e-4,
            "{scale} {offset}"
        );
        for (a, b) in [
            ("ja", "ko"),
            ("ko", "ja"),
            ("ko", "zh-CN"),
            ("zh-CN", "ko"),
            ("zh-CN", "ja"),
        ] {
            let (Some(first), Some(fallback)) =
                (cjk_face(a).as_ref().and_then(cjk_metrics), cjk_face(b))
            else {
                continue;
            };
            let t = cjk_metrics(&fallback).and_then(|f| cjk_fallback_tweak(&first, &f, 0.2));
            println!("{b} after {a}: {t:?}");
            assert!(t.is_some(), "{b} after {a}");
        }
    }

    #[test]
    fn unknown_family_is_none() {
        assert!(load_family("No Such Font Family 1234").is_none());
    }

    /// Every bundled family is in assets/fonts with its licence, is found
    /// by name, and is recommended.
    #[test]
    fn bundled_fonts_load_by_name() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/fonts");
        let mut db = fontdb::Database::new();
        db.load_fonts_dir(&dir);
        for family in BUNDLED {
            assert!(RECOMMENDED.contains(family), "{family}");
            let query = fontdb::Query {
                families: &[fontdb::Family::Name(family)],
                ..Default::default()
            };
            let id = db
                .query(&query)
                .unwrap_or_else(|| panic!("{family} not found"));
            let face = db.face(id).unwrap();
            assert_eq!(face.weight, fontdb::Weight::NORMAL, "{family} regular");
            assert_eq!(face.style, fontdb::Style::Normal, "{family}");
            let fontdb::Source::File(path) = &face.source else {
                panic!("{family}: not a file")
            };
            let stem = path.file_stem().unwrap().to_string_lossy();
            let base = stem.trim_end_matches("-Regular");
            assert!(
                dir.join(format!("{base}-OFL.txt")).is_file(),
                "{family}: licence next to {}",
                path.display()
            );
        }
        // The real scan (debug build: the repository copies) finds them.
        let list = monospace_families();
        for family in BUNDLED {
            assert!(
                list.recommended.iter().any(|f| f == family),
                "{family}: {list:?}"
            );
        }
    }

    #[test]
    fn arrange_puts_recommended_first() {
        let list = arrange([
            ("Zed Mono".to_owned(), true),
            ("consolas".to_owned(), true),
            ("Arial".to_owned(), false),
            ("Fira Code".to_owned(), false),
            ("JetBrains Mono".to_owned(), true),
            ("JetBrains Mono".to_owned(), true),
            (".Hidden".to_owned(), true),
            ("Andale Mono".to_owned(), true),
        ]);
        assert_eq!(
            list.recommended,
            ["JetBrains Mono", "Fira Code", "consolas"]
        );
        assert_eq!(list.others, ["Andale Mono", "Zed Mono"]);
    }

    #[test]
    fn bundled_dir_layouts() {
        let d = tempfile::tempdir().unwrap();
        let app = d.path().join("Text³.app/Contents");
        std::fs::create_dir_all(app.join("MacOS")).unwrap();
        std::fs::create_dir_all(app.join("Resources/fonts")).unwrap();
        let found = bundled_dir_for(&app.join("MacOS/text3")).unwrap();
        assert!(found.ends_with("Resources/fonts"));
        let usr = d.path().join("usr");
        std::fs::create_dir_all(usr.join("bin")).unwrap();
        std::fs::create_dir_all(usr.join("share/text3/fonts")).unwrap();
        assert!(
            bundled_dir_for(&usr.join("bin/text3"))
                .unwrap()
                .ends_with("share/text3/fonts")
        );
        let win = d.path().join("Text3");
        std::fs::create_dir_all(win.join("fonts")).unwrap();
        assert_eq!(
            bundled_dir_for(&win.join("text3.exe")),
            Some(win.join("fonts"))
        );
    }
}
