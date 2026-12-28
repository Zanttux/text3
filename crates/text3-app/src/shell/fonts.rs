//! Interface and editor fonts: CJK faces, installing them (part of #772).

use super::*;

/// Background font work for the editor font setting.
pub(super) enum FontMsg {
    Families(text3_app::fonts::FontList),
    /// (family, regular face bytes and index); `None` if not found.
    Loaded(String, Option<(Vec<u8>, u32)>),
}

/// The system interface font and the interface language's CJK font
/// (#185), found once at start.
#[derive(Default, Clone)]
pub(super) struct UiFonts {
    pub(super) ui: Option<text3_app::fonts::Face>,
    pub(super) cjk: Option<text3_app::fonts::Face>,
    /// The other CJK languages' faces, after the interface language's:
    /// Korean in a Japanese or Chinese interface draws with a Korean face,
    /// kana in a Korean or Chinese one with a Japanese face, simplified
    /// Chinese characters a Japanese face lacks with a Chinese one (#703).
    /// With each face its measure, where it has one (see
    /// [`text3_app::fonts::other_cjk_face`]).
    pub(super) cjk_more: Vec<CjkMore>,
}

/// On macOS, fontique can choose a different Han face depending on whether
/// kana was shaped first (IME preedit) or Han was shaped first (opened file).
/// Install one CJK chain for non-CJK interfaces so both paths use the same
/// faces. Japanese goes first: shared Han in Japanese text must not be
/// taken from the Simplified Chinese fallback. Elsewhere the system
/// provider remains the fallback.
pub(super) fn cjk_locale(locale: &str) -> &str {
    if cfg!(target_os = "macos")
        && !["ja", "ko", "zh"]
            .iter()
            .any(|p| locale.to_ascii_lowercase().starts_with(p))
    {
        "ja"
    } else {
        locale
    }
}

/// Names of the faces for CJK text after the first one (`text3-cjk`), by
/// the language whose face they are (#703).
pub(super) const CJK_MORE: [(&str, &str); 3] = [
    ("text3-cjk-ja", "ja"),
    ("text3-cjk-ko", "ko"),
    ("text3-cjk-zh", "zh-CN"),
];

/// The faces of the CJK languages other than `locale`'s, for a CJK
/// interface that has its own CJK face (none otherwise): Japanese, Korean
/// and Simplified Chinese, as found, never another face of the first
/// one's file (#707 review).
/// A CJK face after the first: its name, face and measure.
pub(super) type CjkMore = (
    &'static str,
    text3_app::fonts::Face,
    Option<text3_app::fonts::CjkMetrics>,
);

/// `first` is the interface's own CJK face (`cjk_face(locale)`), measured
/// once here for all the others (#719 review).
pub(super) fn cjk_more(locale: &str, first: Option<&text3_app::fonts::Face>) -> Vec<CjkMore> {
    let (Some((file, _)), Some(face)) = (text3_app::fonts::cjk_file(locale), first) else {
        return Vec::new();
    };
    let darkness = text3_app::fonts::darkness(face);
    let mut more: Vec<CjkMore> = cjk_more_languages(locale)
        .into_iter()
        .filter_map(|(name, l)| {
            text3_app::fonts::other_cjk_face(l, Some(&file), darkness)
                .map(|(f, measure)| (name, f, measure))
        })
        .collect();
    // Kana from the Japanese face, before the interface's own (#720).
    if let Some(kana) = more
        .iter()
        .find(|(name, ..)| *name == "text3-cjk-ja")
        .and_then(|(_, ja, measure)| kana_face(ja).map(|k| (CJK_KANA, k, *measure)))
    {
        more.push(kana);
    }
    more
}

/// The name of the kana-only face (see [`kana_face`]).
pub(super) const CJK_KANA: &str = "text3-cjk-kana";

/// Kana (hiragana, katakana, their marks and half-width forms; not the
/// middle dots ・ and ･, which are punctuation, #724 review) of the
/// Japanese face `ja`, as a font of their own, for a Korean or Chinese
/// interface (#720): its own face has kana too, which egui would take
/// first, and Malgun Gothic's are small and widely spaced. Put before the
/// interface's face, it changes kana and nothing else; Hanja, punctuation
/// and symbols stay the interface's. `None` for a face that cannot be cut
/// (CFF outlines: the macOS faces, whose kana match).
pub(super) fn kana_face(ja: &text3_app::fonts::Face) -> Option<text3_app::fonts::Face> {
    let kana = |c: u32| matches!(c, 0x3041..=0x3096 | 0x3099..=0x30fa | 0x30fc..=0x30ff | 0x31f0..=0x31ff | 0xff66..=0xff9f);
    let cut = text3_app::fonts::subset::subset((*ja.0).as_ref(), ja.1, kana)?;
    Some((std::sync::Arc::new(cut), 0))
}

/// Which of [`CJK_MORE`] follow `locale`'s own CJK face: the other
/// languages' (Simplified Chinese also after Traditional, whose fonts may
/// lack some of its characters); none for an interface in another
/// language.
pub(super) fn cjk_more_languages(locale: &str) -> Vec<(&'static str, &'static str)> {
    let lang = locale.to_ascii_lowercase();
    if !["ja", "ko", "zh"].iter().any(|p| lang.starts_with(p)) {
        return Vec::new();
    }
    // The full tag for Chinese: zh-TW is not zh-CN.
    let own = |l: &str| {
        if l.starts_with("zh") {
            ["zh-cn", "zh-sg", "zh-hans"]
                .iter()
                .any(|p| lang.starts_with(p))
                || lang == "zh"
        } else {
            lang.starts_with(&l[..2])
        }
    };
    CJK_MORE.iter().copied().filter(|(_, l)| !own(l)).collect()
}

/// The name of CJK face `name`'s copy for the monospaced family: each
/// family gets its own, lowered onto that family's first face (#711).
pub(super) fn mono_name(name: &str) -> String {
    format!("{name}-mono")
}

/// Adds a CJK face as `name` (and as [`mono_name`] for the monospaced
/// family) after the first face of each family and the CJK faces before
/// it, lowered onto the shared baseline: the first CJK face so that its
/// ideographs centre on that family's first face's capitals (#711; 0.2
/// when either cannot be measured, as tuned on Hiragino and SF Pro), a
/// later face, whose first face's measure is `first`, sized and lowered
/// to match the first (#708). The bytes are shared, not copied. Returns
/// the face's measure (once per face, #717 review), for the faces after it.
pub(super) fn install_cjk(
    fonts: &mut egui::FontDefinitions,
    name: &str,
    face: &text3_app::fonts::Face,
    first: Option<&text3_app::fonts::CjkMetrics>,
    own: Option<text3_app::fonts::CjkMetrics>,
) -> Option<text3_app::fonts::CjkMetrics> {
    // The face's own measure, unless given (a lighter weight without 日,
    // #718).
    let measured = own.or_else(|| text3_app::fonts::cjk_metrics(face));
    for (family, key) in [
        (egui::FontFamily::Proportional, name.to_owned()),
        (egui::FontFamily::Monospace, mono_name(name)),
    ] {
        let latin = fonts
            .families
            .get(&family)
            .and_then(|l| l.first())
            .and_then(|n| fonts.font_data.get(n))
            .map(|d| (d.font.clone(), d.index));
        let first_key = if family == egui::FontFamily::Proportional {
            "text3-cjk".to_owned()
        } else {
            mono_name("text3-cjk")
        };
        let first_offset = match first {
            // The first face, installed before this one.
            Some(_) => fonts
                .font_data
                .get(&first_key)
                .map_or(CJK_Y_OFFSET, |d| d.tweak.y_offset_factor),
            None => latin
                .as_ref()
                .zip(measured.as_ref())
                .and_then(|(l, m)| text3_app::fonts::cjk_first_offset(l, m))
                .unwrap_or(CJK_Y_OFFSET),
        };
        let mut data = egui::FontData::from_blob(face.0.clone(), face.1);
        data.tweak.y_offset_factor = first_offset;
        if let Some((scale, offset)) = first
            .zip(measured.as_ref())
            .and_then(|(f, m)| text3_app::fonts::cjk_fallback_tweak(f, m, first_offset))
        {
            data.tweak.scale = scale;
            data.tweak.y_offset_factor = offset;
        }
        fonts
            .font_data
            .insert(key.clone(), std::sync::Arc::new(data));
        if let Some(list) = fonts.families.get_mut(&family) {
            // After the main face and the CJK faces already in, before the
            // built-in fallbacks.
            let at = if name == CJK_KANA {
                // Before the first CJK face, which has kana too (#720).
                1
            } else {
                1 + list
                    .iter()
                    .skip(1)
                    .take_while(|n| n.starts_with("text3-cjk"))
                    .count()
            };
            list.insert(at.min(list.len()), key);
        }
    }
    measured
}

/// See [`apply_editor_font`].
pub(super) const CJK_Y_OFFSET: f32 = 0.2;

/// How many times fonts were installed in `ctx`, so cached text sizes
/// know they changed. Counted per context, as fonts are a context's: an
/// install in another one (another test's, run in parallel) leaves this
/// one's sizes as they are (#816).
pub(super) fn fonts_generation(ctx: &egui::Context) -> u64 {
    ctx.data(|d| d.get_temp(fonts_generation_id())).unwrap_or(0)
}

pub(super) fn fonts_generation_id() -> egui::Id {
    egui::Id::unique("text3-fonts-generation")
}

/// Install the fonts: the system interface font first for proportional
/// text, `face` first for monospace (`None`: the built-in one), the CJK
/// font after each, and egui's built-in fonts as fallbacks.
pub(super) fn apply_editor_font(ctx: &egui::Context, face: Option<(Vec<u8>, u32)>, ui: &UiFonts) {
    let mut fonts = egui::FontDefinitions::default();
    let blob = |(data, index): &text3_app::fonts::Face| {
        std::sync::Arc::new(egui::FontData::from_blob(data.clone(), *index))
    };
    if let Some(f) = &ui.ui {
        fonts.font_data.insert("text3-ui".into(), blob(f));
        if let Some(prop) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
            prop.insert(0, "text3-ui".into());
        }
    }
    // The editor's face first: the CJK faces are lowered onto it (#711).
    if let Some((bytes, index)) = face {
        let mut data = egui::FontData::from_owned(bytes);
        data.index = index;
        fonts
            .font_data
            .insert("text3-editor".into(), std::sync::Arc::new(data));
        if let Some(mono) = fonts.families.get_mut(&egui::FontFamily::Monospace) {
            mono.insert(0, "text3-editor".into());
        }
    }
    if let Some(f) = &ui.cjk {
        // The first face measured once for all the others (#709 review).
        let measured = install_cjk(&mut fonts, "text3-cjk", f, None, None);
        for (name, more, own) in &ui.cjk_more {
            install_cjk(&mut fonts, name, more, measured.as_ref(), *own);
        }
    }
    ctx.set_fonts(fonts);
    ctx.data_mut(|d| *d.get_temp_mut_or_default::<u64>(fonts_generation_id()) += 1);
}
