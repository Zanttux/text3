//! Colour themes applied to egui's visuals. The Text³ themes use the brand
//! tokens (assets/brand/tokens.json) and follow the system light/dark
//! preference; bundled and user themes (see [`themes`]) replace them.

use eframe::egui::{self, Color32, Theme};

/// Syntax colours of a theme (see [`syntax`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Syntax {
    pub keyword: Color32,
    pub string: Color32,
    pub escape: Color32,
    pub comment: Color32,
    pub number: Color32,
    pub function: Color32,
    pub type_: Color32,
    pub tag: Color32,
    pub attribute: Color32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Palette {
    /// Dark background (egui's dark style is used as the base).
    pub dark: bool,
    pub canvas: Color32,
    pub surface: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub accent: Color32,
    /// Separators and panel edges.
    pub border: Color32,
    /// The edge of buttons and fields: at least 3:1 on canvas and surface
    /// (WCAG 1.4.11), unlike `border` (#191).
    pub control: Color32,
    pub error: Color32,
    pub warning: Color32,
    pub syntax: Syntax,
    /// A high-contrast palette: thicker strokes and focus ring, no
    /// shadows, opaque selection.
    pub high_contrast: bool,
}

impl Palette {
    /// The selection fill behind text: the accent, faint; an opaque light
    /// tint in the light high-contrast palette, where any accent tint
    /// would take syntax colours below 7:1 (#246).
    pub fn selection(&self) -> Color32 {
        if self.high_contrast && !self.dark {
            hex(0xD6DFBF)
        } else {
            self.accent.gamma_multiply(0.3)
        }
    }
}

const fn hex(v: u32) -> Color32 {
    Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

/// Text³ dark syntax colours (WCAG AA on the dark canvas, 2026-11-25).
const TEXT3_DARK_SYNTAX: Syntax = Syntax {
    keyword: hex(0xE6A46A),
    string: hex(0x9DCC8F),
    escape: hex(0xE3D08A),
    comment: hex(0x84919B),
    number: hex(0xD9A8D2),
    function: hex(0x8FC6E8),
    type_: hex(0xE3D08A),
    tag: hex(0xE6A46A),
    attribute: hex(0xB9C6CF),
};

/// Text³ light syntax colours (WCAG AA on the light canvas).
const TEXT3_LIGHT_SYNTAX: Syntax = Syntax {
    keyword: hex(0x9A4A0B),
    string: hex(0x2F6F2A),
    escape: hex(0x7A5A00),
    comment: hex(0x5E6B74),
    number: hex(0x8A3D7A),
    function: hex(0x1F5E8C),
    type_: hex(0x7A5A00),
    tag: hex(0x9A4A0B),
    attribute: hex(0x3E4C55),
};

/// Neutral white document, light gray chrome and the brand green as the
/// accent, darkened to stay readable (docs/BRAND.md, #191).
pub const LIGHT: Palette = Palette {
    dark: false,
    canvas: hex(0xFFFFFF),
    surface: hex(0xF4F4F4),
    text: hex(0x1F1F1C),
    muted: hex(0x5A5A55),
    accent: hex(0x5E7040),
    border: hex(0xD4D4D4),
    control: hex(0x8C8C8C),
    error: Color32::from_rgb(0xB4, 0x23, 0x18),
    warning: Color32::from_rgb(0x8A, 0x52, 0x00),
    syntax: TEXT3_LIGHT_SYNTAX,
    high_contrast: false,
};

/// Neutral dark grays with a light brand green (#191).
pub const DARK: Palette = Palette {
    dark: true,
    canvas: hex(0x1A1A1A),
    surface: hex(0x242424),
    text: hex(0xECECEC),
    muted: hex(0xABABAB),
    accent: hex(0xA3B77A),
    border: hex(0x3D3D3D),
    control: hex(0x727272),
    error: Color32::from_rgb(0xFF, 0x91, 0x8A),
    warning: Color32::from_rgb(0xF6, 0xC6, 0x6D),
    syntax: TEXT3_DARK_SYNTAX,
    high_contrast: false,
};

/// High-contrast palette: pure black/white with a yellow accent.
pub const HIGH_CONTRAST: Palette = Palette {
    dark: true,
    canvas: Color32::from_rgb(0x00, 0x00, 0x00),
    surface: Color32::from_rgb(0x0A, 0x0A, 0x0A),
    text: Color32::from_rgb(0xFF, 0xFF, 0xFF),
    muted: Color32::from_rgb(0xD6, 0xD6, 0xD6),
    accent: Color32::from_rgb(0xFF, 0xD6, 0x0A),
    border: Color32::from_rgb(0xFF, 0xFF, 0xFF),
    control: Color32::from_rgb(0xFF, 0xFF, 0xFF),
    error: Color32::from_rgb(0xFF, 0x8A, 0x8A),
    warning: Color32::from_rgb(0xFF, 0xD6, 0x0A),
    syntax: HC_DARK_SYNTAX,
    high_contrast: true,
};

/// The dark syntax colours with a lighter comment, so every colour is
/// 7:1 on the high-contrast black (#246).
const HC_DARK_SYNTAX: Syntax = Syntax {
    comment: hex(0x9AA6AF),
    ..TEXT3_DARK_SYNTAX
};

/// Light high-contrast palette (#246): black on white, black edges, the
/// brand green darkened to 9.6:1, every text and syntax colour at least
/// 7:1 on white.
pub const LIGHT_HIGH_CONTRAST: Palette = Palette {
    dark: false,
    canvas: hex(0xFFFFFF),
    surface: hex(0xFFFFFF),
    text: hex(0x000000),
    muted: hex(0x3D3D3D),
    accent: hex(0x3B4A1F),
    border: hex(0x000000),
    control: hex(0x000000),
    error: hex(0x9B0000),
    warning: hex(0x6B4400),
    syntax: Syntax {
        keyword: hex(0x7A3200),
        string: hex(0x1F5C1A),
        escape: hex(0x5C4300),
        comment: hex(0x3F4A52),
        number: hex(0x6E2A60),
        function: hex(0x0F4A75),
        type_: hex(0x5C4300),
        tag: hex(0x7A3200),
        attribute: hex(0x2D3940),
    },
    high_contrast: true,
};

const fn shadow(y: i8, blur: u8, alpha: u8) -> egui::epaint::Shadow {
    egui::epaint::Shadow {
        offset: [0, y],
        blur,
        spread: 0,
        color: Color32::from_black_alpha(alpha),
    }
}

/// Window and pop-up shadows (#192): offset 4/2 px, blur 16/8 px, black at
/// 18 %/12 % (light) or 45 %/35 % (dark).
const WINDOW_SHADOW_LIGHT: egui::epaint::Shadow = shadow(4, 16, 46);
const WINDOW_SHADOW_DARK: egui::epaint::Shadow = shadow(4, 16, 115);
const POPUP_SHADOW_LIGHT: egui::epaint::Shadow = shadow(2, 8, 31);
const POPUP_SHADOW_DARK: egui::epaint::Shadow = shadow(2, 8, 89);

static HIGH_CONTRAST_ON: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// A bundled or user theme replacing the Text³ themes, if chosen.
static OVERRIDE: std::sync::RwLock<Option<&'static Palette>> = std::sync::RwLock::new(None);

pub fn palette(ctx: &egui::Context) -> &'static Palette {
    if let Some(p) = OVERRIDE.read().ok().and_then(|o| *o) {
        return p;
    }
    match ctx.theme() {
        Theme::Dark if HIGH_CONTRAST_ON.load(std::sync::atomic::Ordering::Relaxed) => {
            &HIGH_CONTRAST
        }
        Theme::Dark => &DARK,
        Theme::Light if HIGH_CONTRAST_ON.load(std::sync::atomic::Ordering::Relaxed) => {
            &LIGHT_HIGH_CONTRAST
        }
        Theme::Light => &LIGHT,
    }
}

/// Switch both themes between their normal and high-contrast palettes.
pub fn set_high_contrast(ctx: &egui::Context, on: bool) {
    HIGH_CONTRAST_ON.store(on, std::sync::atomic::Ordering::Relaxed);
    apply(ctx, Theme::Dark, if on { &HIGH_CONTRAST } else { &DARK });
    apply(
        ctx,
        Theme::Light,
        if on { &LIGHT_HIGH_CONTRAST } else { &LIGHT },
    );
    for theme in [Theme::Dark, Theme::Light] {
        ctx.style_mut_of(theme, |s| {
            let w = &mut s.visuals.widgets;
            let stroke = if on { 1.5 } else { 1.0 };
            for v in [&mut w.inactive, &mut w.hovered, &mut w.active] {
                v.bg_stroke.width = stroke;
            }
            // A clearly visible keyboard focus ring.
            s.visuals.selection.stroke.width = if on { 2.0 } else { 1.0 };
        });
    }
}

/// Use `p` (a bundled or user theme) instead of the Text³ themes, or go
/// back to them with `None`.
pub fn set_override(ctx: &egui::Context, p: Option<&'static Palette>) {
    if let Ok(mut o) = OVERRIDE.write() {
        *o = p;
    }
    match p {
        Some(p) => {
            let t = if p.dark { Theme::Dark } else { Theme::Light };
            apply(ctx, t, p);
            ctx.set_theme(if p.dark {
                egui::ThemePreference::Dark
            } else {
                egui::ThemePreference::Light
            });
        }
        None => install(ctx),
    }
}

pub fn install(ctx: &egui::Context) {
    for (theme, p) in [(Theme::Light, &LIGHT), (Theme::Dark, &DARK)] {
        apply(ctx, theme, p);
    }
}

pub(crate) fn apply(ctx: &egui::Context, theme: Theme, p: &Palette) {
    {
        ctx.style_mut_of(theme, |style| {
            let v = &mut style.visuals;
            v.panel_fill = p.surface;
            v.window_fill = p.surface;
            v.extreme_bg_color = p.canvas;
            v.override_text_color = Some(p.text);
            v.selection.bg_fill = if p.high_contrast {
                p.selection()
            } else {
                p.accent.gamma_multiply(0.35)
            };
            v.selection.stroke.color = p.text;
            v.hyperlink_color = p.accent;
            v.error_fg_color = p.error;
            v.widgets.noninteractive.bg_stroke.color = p.border;
            // Buttons and fields keep a visible edge on the neutral
            // surfaces (#191).
            v.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, p.control);
            v.window_stroke.color = p.border;
            // Subtle shadows lift windows and pop-ups off the chrome
            // (#192); none in high contrast, where the white edge does it.
            let (window, popup) = if p.high_contrast {
                (egui::epaint::Shadow::NONE, egui::epaint::Shadow::NONE)
            } else if p.dark {
                (WINDOW_SHADOW_DARK, POPUP_SHADOW_DARK)
            } else {
                (WINDOW_SHADOW_LIGHT, POPUP_SHADOW_LIGHT)
            };
            v.window_shadow = window;
            v.popup_shadow = popup;
            style.spacing.item_spacing = egui::vec2(8.0, 4.0);
            style.spacing.button_padding = egui::vec2(8.0, 4.0);
            style.animation_time = 0.0;
        });
    }
}

/// Whether the native title bar should be dark (#341): the theme Text³
/// draws, whatever the preference ("Match system" as egui resolves it,
/// high contrast and bundled themes included). Used on Windows only.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn title_bar_dark(ctx: &egui::Context) -> bool {
    ctx.theme() == Theme::Dark
}

/// Where the Windows title bar report goes (#341): only
/// `TEXT3_DEBUG_TITLEBAR=1` turns it on (around ASCII spaces too: cmd's
/// `set TEXT3_DEBUG_TITLEBAR=1 && text3` stores `1 `), and it is always
/// Text³'s own file
/// in the temporary folder, never a path from the environment (which
/// could name a user's file to overwrite).
#[cfg_attr(not(windows), allow(dead_code))]
pub fn title_bar_report_path(value: Option<&str>) -> Option<std::path::PathBuf> {
    (value.map(str::trim_ascii) == Some("1"))
        .then(|| std::env::temp_dir().join("text3-titlebar.txt"))
}

/// Syntax colour for `style` in palette `p`. Variables use the text
/// colour, operators and punctuation the muted colour.
pub fn syntax(p: &Palette, style: text3_language::Style) -> Color32 {
    use text3_language::Style as S;
    let c = &p.syntax;
    match style {
        S::Keyword => c.keyword,
        S::String => c.string,
        S::Escape => c.escape,
        S::Comment => c.comment,
        S::Number | S::Constant => c.number,
        S::Function => c.function,
        S::Type => c.type_,
        S::Tag => c.tag,
        S::Attribute | S::Property => c.attribute,
        S::Variable => p.text,
        S::Operator | S::Punctuation => p.muted,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dialogbuttons::contrast;

    /// #341: the title bar follows the theme Text³ draws: a chosen theme,
    /// the system's under "Match system" (as egui resolves it, so it flips
    /// with the system), and a bundled theme's own darkness.
    #[test]
    fn title_bar_follows_the_resolved_preference() {
        let ctx = egui::Context::default();
        let frame = |system: Option<Theme>| {
            let input = egui::RawInput {
                system_theme: system,
                ..Default::default()
            };
            ctx.run_ui(input, |_| {}).textures_delta.clear();
            title_bar_dark(&ctx)
        };
        for (pref, system, want) in [
            (egui::ThemePreference::Dark, Some(Theme::Light), true),
            (egui::ThemePreference::Light, Some(Theme::Dark), false),
            (egui::ThemePreference::System, Some(Theme::Dark), true),
            (egui::ThemePreference::System, Some(Theme::Light), false),
        ] {
            ctx.set_theme(pref);
            assert_eq!(frame(system), want, "{pref:?} on a {system:?} system");
        }
        // A bundled theme sets the preference from its own darkness.
        ctx.set_theme(egui::ThemePreference::System);
        set_override(&ctx, Some(&LIGHT));
        assert!(!frame(Some(Theme::Dark)));
        set_override(&ctx, Some(&DARK));
        assert!(frame(Some(Theme::Light)));
        set_override(&ctx, None);
    }

    /// #341: the title bar report is on for `1` only (cmd's `set X=1 &&`
    /// leaves `1 `), always in Text³'s own file in the temporary folder.
    #[test]
    fn title_bar_report_only_for_one() {
        let own = std::env::temp_dir().join("text3-titlebar.txt");
        for v in ["1", "1 ", " 1", "\t1\r\n", "  1  "] {
            assert_eq!(title_bar_report_path(Some(v)), Some(own.clone()), "{v:?}");
        }
        for v in [
            None,
            Some(""),
            Some(" "),
            Some("0"),
            Some("1 1"),
            Some("11"),
            Some("true"),
            Some(r"C:\notes.txt"),
            Some(" C:\\1"),
        ] {
            assert_eq!(title_bar_report_path(v), None, "{v:?}");
        }
    }

    /// The high-contrast palettes (#246): text, muted, error, warning and
    /// syntax 7:1 on canvas and surface; edges and accent 3:1; on the
    /// selection, text 7:1 and syntax 4.5:1.
    #[test]
    fn high_contrast_palettes_meet_seven_to_one() {
        for (name, p) in [("dark", &HIGH_CONTRAST), ("light", &LIGHT_HIGH_CONTRAST)] {
            assert!(p.high_contrast);
            let s = &p.syntax;
            let syntax = [
                s.keyword,
                s.string,
                s.escape,
                s.comment,
                s.number,
                s.function,
                s.type_,
                s.tag,
                s.attribute,
            ];
            for bg in [p.canvas, p.surface] {
                for c in [p.text, p.muted, p.error, p.warning]
                    .into_iter()
                    .chain(syntax)
                {
                    assert!(contrast(c, bg) >= 7.0, "{name}: {c:?} on {bg:?}");
                }
                for c in [p.control, p.border, p.accent] {
                    assert!(contrast(c, bg) >= 3.0, "{name}: edge {c:?}");
                }
            }
            if !p.dark {
                let sel = p.selection();
                assert!(contrast(p.text, sel) >= 7.0, "{name}: text on selection");
                for c in syntax {
                    assert!(contrast(c, sel) >= 4.5, "{name}: {c:?} on selection");
                }
            }
        }
    }

    /// WCAG contrast of the Text³ themes (#191): text 4.5:1, control edges
    /// and the accent 3:1, on both the document and the chrome.
    #[test]
    fn text3_themes_meet_contrast() {
        for (name, p) in [
            ("light", &LIGHT),
            ("dark", &DARK),
            ("high contrast", &HIGH_CONTRAST),
            ("high contrast light", &LIGHT_HIGH_CONTRAST),
        ] {
            for (bg_name, bg) in [("canvas", p.canvas), ("surface", p.surface)] {
                let at = |what: &str| format!("{name}: {what} on {bg_name}");
                assert!(contrast(p.text, bg) >= 4.5, "{}", at("text"));
                assert!(contrast(p.muted, bg) >= 4.5, "{}", at("muted"));
                assert!(contrast(p.error, bg) >= 4.5, "{}", at("error"));
                assert!(contrast(p.warning, bg) >= 4.5, "{}", at("warning"));
                assert!(contrast(p.control, bg) >= 3.0, "{}", at("control"));
                assert!(contrast(p.accent, bg) >= 3.0, "{}", at("accent"));
            }
            let s = &p.syntax;
            for c in [
                s.keyword,
                s.string,
                s.escape,
                s.comment,
                s.number,
                s.function,
                s.type_,
                s.tag,
                s.attribute,
            ] {
                assert!(contrast(c, p.canvas) >= 4.5, "{name}: syntax {c:?}");
            }
        }
    }
}
