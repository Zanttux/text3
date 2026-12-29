//! Colour themes applied to egui's visuals. The Text³ themes use the brand
//! tokens (assets/brand/tokens.json) and follow the system light/dark
//! preference; bundled and user themes (see [`themes`]) replace them.

use eframe::egui::Galley;
use eframe::egui::cache::{ComputerMut, FrameCache};
use eframe::egui::epaint::text::{Glyph, Row};
use eframe::egui::{self, Color32, Theme};
use std::sync::Arc;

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
    /// Optional colours a theme file may set on top of the base ones
    /// (#934). Unset, everything draws as it did before they existed.
    pub ui: UiKeys,
}

/// Optional UI colours of a theme (#934): a theme file sets them, the
/// bundled themes leave them all unset. Each unset key falls back to what
/// the colour was before the key existed, so an old theme looks the same.
/// 22 keys of 5 bytes: 110 bytes on a palette, read when drawing, never
/// computed per frame.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct UiKeys {
    pub tab_active: Option<Color32>,
    pub tab_inactive: Option<Color32>,
    pub tab_hover: Option<Color32>,
    pub tab_accent: Option<Color32>,
    pub gutter: Option<Color32>,
    pub line_number_active: Option<Color32>,
    pub current_line: Option<Color32>,
    pub selection: Option<Color32>,
    pub find_match: Option<Color32>,
    pub find_match_current: Option<Color32>,
    pub bracket_match: Option<Color32>,
    // Batch B (#935).
    pub sidebar: Option<Color32>,
    pub toolbar: Option<Color32>,
    pub statusbar: Option<Color32>,
    pub minimap: Option<Color32>,
    pub minimap_view: Option<Color32>,
    pub diff_add: Option<Color32>,
    pub diff_remove: Option<Color32>,
    pub git_new: Option<Color32>,
    pub git_modified: Option<Color32>,
    pub git_deleted: Option<Color32>,
    pub focus: Option<Color32>,
    /// Bold, italic and underline per syntax colour (#936).
    pub styles: SyntaxStyles,
}

/// Font styles of a token colour, as bits.
pub mod font {
    pub const BOLD: u8 = 1;
    pub const ITALIC: u8 = 2;
    pub const UNDERLINE: u8 = 4;
}

/// Font style bits ([`font`]) of the nine syntax colours, 9 bytes. All
/// zero (the default, and every bundled theme) draws exactly as before.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SyntaxStyles {
    pub keyword: u8,
    pub string: u8,
    pub escape: u8,
    pub comment: u8,
    pub number: u8,
    pub function: u8,
    pub type_: u8,
    pub tag: u8,
    pub attribute: u8,
}

impl SyntaxStyles {
    pub const NONE: Self = Self {
        keyword: 0,
        string: 0,
        escape: 0,
        comment: 0,
        number: 0,
        function: 0,
        type_: 0,
        tag: 0,
        attribute: 0,
    };

    /// The same styles without bold, for paper.
    pub fn without_bold(mut self) -> Self {
        for bits in [
            &mut self.keyword,
            &mut self.string,
            &mut self.escape,
            &mut self.comment,
            &mut self.number,
            &mut self.function,
            &mut self.type_,
            &mut self.tag,
            &mut self.attribute,
        ] {
            *bits &= !font::BOLD;
        }
        self
    }

    /// Whether any syntax colour is bold, so drawing needs [`emboldened`].
    pub fn has_bold(&self) -> bool {
        [
            self.keyword,
            self.string,
            self.escape,
            self.comment,
            self.number,
            self.function,
            self.type_,
            self.tag,
            self.attribute,
        ]
        .iter()
        .any(|bits| bits & font::BOLD != 0)
    }
}

impl UiKeys {
    /// No key set.
    pub const NONE: Self = Self {
        tab_active: None,
        tab_inactive: None,
        tab_hover: None,
        tab_accent: None,
        gutter: None,
        line_number_active: None,
        current_line: None,
        selection: None,
        find_match: None,
        find_match_current: None,
        bracket_match: None,
        styles: SyntaxStyles::NONE,
        sidebar: None,
        toolbar: None,
        statusbar: None,
        minimap: None,
        minimap_view: None,
        diff_add: None,
        diff_remove: None,
        git_new: None,
        git_modified: None,
        git_deleted: None,
        focus: None,
    };
}

impl Palette {
    /// The active tab's background: `tab-active`, else the canvas.
    pub fn tab_active_bg(&self) -> Color32 {
        self.ui.tab_active.unwrap_or(self.canvas)
    }

    /// An inactive tab's background: `tab-inactive`, else the surface.
    pub fn tab_inactive_bg(&self) -> Color32 {
        self.ui.tab_inactive.unwrap_or(self.surface)
    }

    /// The line on top of the active tab: `tab-accent`, else the accent.
    pub fn tab_accent_colour(&self) -> Color32 {
        self.ui.tab_accent.unwrap_or(self.accent)
    }

    /// The line numbers of caret lines: `line-number-active`, else text.
    pub fn line_number_active_colour(&self) -> Color32 {
        self.ui.line_number_active.unwrap_or(self.text)
    }

    /// Find matches in the text: `match`, else the warning colour, faint.
    pub fn find_match_bg(&self) -> Color32 {
        self.ui
            .find_match
            .unwrap_or_else(|| self.warning.gamma_multiply(0.35))
    }

    /// A 1 px outline for find matches whose fill (the theme's `match`, or
    /// the default) is under 3:1 on the canvas (#952, #965, WCAG 1.4.11):
    /// the warning colour, or the text colour when that is under 3:1 too.
    /// None when the fill already reaches 3:1. Computed once per paint.
    pub fn find_match_outline(&self) -> Option<Color32> {
        use crate::dialogbuttons::contrast;
        let fill = self.find_match_bg();
        if contrast(over(fill, self.canvas), self.canvas) >= 3.0 {
            return None;
        }
        Some(if contrast(self.warning, self.canvas) >= 3.0 {
            self.warning
        } else {
            self.text
        })
    }

    /// The match the find bar is on: `match-current`, else the same as
    /// the other matches.
    pub fn find_match_current_bg(&self) -> Color32 {
        self.ui
            .find_match_current
            .unwrap_or_else(|| self.find_match_bg())
    }

    /// The outline of a bracket pair: `bracket-match`, else muted.
    pub fn bracket_match_colour(&self) -> Color32 {
        self.ui.bracket_match.unwrap_or(self.muted)
    }

    /// The folder sidebar and outline: `sidebar`, else the surface.
    pub fn sidebar_bg(&self) -> Color32 {
        self.ui.sidebar.unwrap_or(self.surface)
    }

    /// The status bar: `statusbar`, else the surface.
    pub fn statusbar_bg(&self) -> Color32 {
        self.ui.statusbar.unwrap_or(self.surface)
    }

    /// The minimap strip: `minimap`, else the surface.
    pub fn minimap_bg(&self) -> Color32 {
        self.ui.minimap.unwrap_or(self.surface)
    }

    /// The diff view's added-line colour: `diff-add`, else the accent.
    pub fn diff_add_colour(&self) -> Color32 {
        self.ui.diff_add.unwrap_or(self.accent)
    }

    /// The diff view's removed-line colour: `diff-remove`, else error.
    pub fn diff_remove_colour(&self) -> Color32 {
        self.ui.diff_remove.unwrap_or(self.error)
    }

    /// The gutter bar of an added line: `git-new`, else the accent.
    pub fn change_added_colour(&self) -> Color32 {
        self.ui.git_new.unwrap_or(self.accent)
    }

    /// The gutter stripe of a changed line: `git-modified`, else the accent.
    pub fn change_modified_colour(&self) -> Color32 {
        self.ui.git_modified.unwrap_or(self.accent)
    }

    /// The gutter mark of deleted lines: `git-deleted`, else error.
    pub fn change_deleted_colour(&self) -> Color32 {
        self.ui.git_deleted.unwrap_or(self.error)
    }

    /// The selection fill behind text: `selection` when the theme sets
    /// it; else the accent, faint; an opaque light
    /// tint in the light high-contrast palette, where any accent tint
    /// would take syntax colours below 7:1 (#246).
    pub fn selection(&self) -> Color32 {
        if let Some(c) = self.ui.selection {
            c
        } else if self.high_contrast && !self.dark {
            hex(0xD6DFBF)
        } else {
            self.accent.gamma_multiply(0.3)
        }
    }

    /// [`Self::selection`] as it looks on the canvas, opaque: selected
    /// text in the editor has one fill behind it, also on a find match
    /// (#991).
    pub fn text_selection(&self) -> Color32 {
        over(self.selection(), self.canvas)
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
    ui: UiKeys::NONE,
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
    ui: UiKeys::NONE,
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
    ui: UiKeys::NONE,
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
    ui: UiKeys::NONE,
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

/// The chosen theme beyond egui's light or dark: high contrast on, and a
/// bundled or user theme replacing the Text³ themes, if chosen.
///
/// Process-wide in the app, which has one window. Several windows in one
/// process would each need their own (kept with their `egui::Context`).
///
/// Per thread in tests (#571): libtest runs each test on its own thread,
/// at the same time as others, and a theme one test chooses must not
/// change the palette another test paints and checks with. With
/// `--test-threads=1` libtest runs the tests one after another on the
/// main thread; they then share it, but never at the same time. Only the
/// storage differs (`with_state`); the functions are the same.
mod chosen {
    use super::Palette;
    use std::sync::RwLock;
    use std::sync::atomic::{AtomicBool, Ordering};

    struct State {
        high_contrast: AtomicBool,
        palette: RwLock<Option<&'static Palette>>,
    }

    impl State {
        const fn new() -> Self {
            Self {
                high_contrast: AtomicBool::new(false),
                palette: RwLock::new(None),
            }
        }
    }

    #[cfg(not(test))]
    fn with_state<R>(f: impl FnOnce(&State) -> R) -> R {
        static STATE: State = State::new();
        f(&STATE)
    }

    #[cfg(test)]
    fn with_state<R>(f: impl FnOnce(&State) -> R) -> R {
        thread_local! {
            static STATE: State = const { State::new() };
        }
        STATE.with(f)
    }

    pub fn high_contrast() -> bool {
        with_state(|s| s.high_contrast.load(Ordering::Relaxed))
    }

    pub fn set_high_contrast(on: bool) {
        with_state(|s| s.high_contrast.store(on, Ordering::Relaxed));
    }

    pub fn palette() -> Option<&'static Palette> {
        with_state(|s| s.palette.read().ok().and_then(|o| *o))
    }

    pub fn set_palette(p: Option<&'static Palette>) {
        with_state(|s| {
            if let Ok(mut o) = s.palette.write() {
                *o = p;
            }
        });
    }
}

pub fn palette(ctx: &egui::Context) -> &'static Palette {
    if let Some(p) = chosen::palette() {
        return p;
    }
    match ctx.theme() {
        Theme::Dark if chosen::high_contrast() => &HIGH_CONTRAST,
        Theme::Dark => &DARK,
        Theme::Light if chosen::high_contrast() => &LIGHT_HIGH_CONTRAST,
        Theme::Light => &LIGHT,
    }
}

/// Switch both themes between their normal and high-contrast palettes.
pub fn set_high_contrast(ctx: &egui::Context, on: bool) {
    chosen::set_high_contrast(on);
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
        });
    }
}

/// Use `p` (a bundled or user theme) instead of the Text³ themes, or go
/// back to them with `None`.
pub fn set_override(ctx: &egui::Context, p: Option<&'static Palette>) {
    chosen::set_palette(p);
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

/// Put Text³'s palettes on egui's light and dark styles. On Windows also
/// leave the title bar to `text3_platform::keep_title_bar_theme` (#341):
/// egui's own window theme sync repaints the caption by sending
/// `WM_NCACTIVATE` through winit, which reports a focus loss and gain to
/// the app on every theme switch, dropping held keys and modifiers (#365).
pub fn install(ctx: &egui::Context) {
    if cfg!(windows) {
        ctx.options_mut(|o| o.sync_window_theme = false);
    }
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
            v.selection.bg_fill = p.selection_fill();
            v.selection.stroke.color = p.text;
            // A focused text field's only outline is the focus ring
            // (#438): egui's focused edge (this stroke) is drawn 0 px.
            // Its colour stays the text of selected buttons and text.
            v.selection.stroke.width = 0.0;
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
            // Jumps (Find, Go to line, Ctrl/Cmd+End, a tab or list row
            // scrolled into view) land at once (#520). Wheel and trackpad
            // scrolling keep egui's smoothing: that is the input's own
            // `smooth_scroll_delta`, not this animation.
            style.scroll_animation = egui::style::ScrollAnimation::none();
            // High contrast (#438): check marks and scroll handles in the
            // text colour, the handle fully opaque (egui's gray at 60 %
            // was #858585 on black); egui's own values otherwise.
            let base = if p.dark {
                egui::Visuals::dark()
            } else {
                egui::Visuals::light()
            };
            let w = &mut v.widgets;
            for (now, was) in [
                (&mut w.inactive, base.widgets.inactive),
                (&mut w.hovered, base.widgets.hovered),
                (&mut w.active, base.widgets.active),
            ] {
                now.fg_stroke.color = if p.high_contrast {
                    p.text
                } else {
                    was.fg_stroke.color
                };
            }
            style.spacing.scroll.active_handle_opacity = if p.high_contrast {
                1.0
            } else {
                egui::style::ScrollStyle::default().active_handle_opacity
            };
        });
    }
}

/// Width of the keyboard focus ring (#438).
pub const FOCUS_RING_WIDTH: f32 = 2.0;
/// The gap between a widget and a ring drawn outside it.
const FOCUS_RING_GAP: f32 = 2.0;

impl Palette {
    /// egui's selection fill (selected buttons, rows and text fields'
    /// text): the accent at 35 %, or [`Self::selection`] in high contrast.
    pub fn selection_fill(&self) -> Color32 {
        if self.high_contrast {
            self.selection()
        } else {
            self.accent.gamma_multiply(0.35)
        }
    }

    /// The keyboard focus ring (#438): 2 px in `focus` or the accent. A theme whose
    /// accent is below 3:1 on its canvas, its surface or a selected row
    /// there rings in its text colour instead, or, should that fall short
    /// too (Solarized Light on a selected row), in black or white.
    pub fn focus_ring(&self) -> egui::Stroke {
        use crate::dialogbuttons::contrast;
        let under = [self.canvas, self.surface]
            .map(|bg| [bg, over(self.selection_fill(), bg)])
            .concat();
        let worst = |c: Color32| {
            under
                .iter()
                .map(|&bg| contrast(c, bg))
                .fold(f32::MAX, f32::min)
        };
        let extreme = if worst(Color32::BLACK) >= worst(Color32::WHITE) {
            Color32::BLACK
        } else {
            Color32::WHITE
        };
        let color = [self.ui.focus.unwrap_or(self.accent), self.accent, self.text]
            .into_iter()
            .find(|&c| under.iter().all(|&bg| contrast(c, bg) >= 3.0))
            .unwrap_or(extreme);
        egui::Stroke::new(FOCUS_RING_WIDTH, color)
    }
}

/// Premultiplied colour `fg` painted over the opaque `bg`.
pub(crate) fn over(fg: Color32, bg: Color32) -> Color32 {
    let keep = 1.0 - f32::from(fg.a()) / 255.0;
    let mix = |c: u8, b: u8| (f32::from(c) + f32::from(b) * keep).round().min(255.0) as u8;
    Color32::from_rgb(
        mix(fg.r(), bg.r()),
        mix(fg.g(), bg.g()),
        mix(fg.b(), bg.b()),
    )
}

/// Where a widget's focus ring goes (#438).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RingAt {
    /// Outside the widget, 2 px away: buttons, check boxes, fields.
    Outside,
    /// Inset 1 px: widgets that fill a strip or a row (tabs, status-bar
    /// items, tool-bar glyphs, list rows).
    Inside,
    /// No ring: the editor (its caret shows focus) and lists that ring
    /// their selected row themselves.
    None,
}

/// This frame's focus-ring state (one per context).
#[derive(Clone, Copy, Default)]
struct RingState {
    /// The pass `keyboard` was last brought up to date in.
    pass: u64,
    /// The last input was a key press, not a pointer press.
    keyboard: bool,
    /// The focused widget's own placement, set by the widget this pass.
    at: Option<(egui::Id, u64, RingAt)>,
}

fn ring_state<R>(ctx: &egui::Context, f: impl FnOnce(&mut RingState) -> R) -> R {
    let id = egui::Id::unique("text3-focus-ring");
    let pass = ctx.cumulative_pass_nr();
    let events = ctx.input(|i| {
        i.raw
            .events
            .iter()
            .filter_map(|e| match e {
                egui::Event::Key { pressed: true, .. } => Some(true),
                egui::Event::PointerButton { pressed: true, .. } => Some(false),
                _ => None,
            })
            .next_back()
    });
    ctx.data_mut(|d| {
        let s = d.get_temp_mut_or_default::<RingState>(id);
        if s.pass != pass {
            s.pass = pass;
            // A key press shows rings, any pointer press hides them; this
            // pass's input is read whole (`raw`, before keys are taken).
            if let Some(k) = events {
                s.keyboard = k;
            }
        }
        f(s)
    })
}

/// Whether focus rings show (focus-visible, #438): after a key press until
/// the next pointer press. Text fields show theirs regardless.
pub fn focus_visible(ctx: &egui::Context) -> bool {
    ring_state(ctx, |s| s.keyboard)
}

/// Widget `id` places its own focus ring (or none) this frame; the
/// frame-wide ring ([`paint_focus_ring`]) follows. Only the focused
/// widget's call counts.
pub fn focus_ring_at(ctx: &egui::Context, id: egui::Id, at: RingAt) {
    if ctx.memory(|m| m.has_focus(id)) {
        ring_state(ctx, |s| s.at = Some((id, s.pass, at)));
    }
}

/// Draw the ring of palette `p` around `rect` (outside, 2 px away) or
/// inset 1 px in it.
pub fn stroke_focus_ring(painter: &egui::Painter, rect: egui::Rect, p: &Palette, at: RingAt) {
    let ring = p.focus_ring();
    match at {
        RingAt::Outside => {
            painter.rect_stroke(
                rect.expand(FOCUS_RING_GAP),
                2.0 + FOCUS_RING_GAP,
                ring,
                egui::StrokeKind::Outside,
            );
        }
        RingAt::Inside => {
            painter.rect_stroke(rect.shrink(1.0), 2.0, ring, egui::StrokeKind::Inside);
        }
        RingAt::None => {}
    }
}

/// A list or area that rings a part of itself (the selected row) while
/// focus is on widget `id`: the ring goes inside `rect`, when rings show,
/// and the frame-wide ring leaves `id` alone.
pub fn own_focus_ring(ui: &egui::Ui, id: egui::Id, rect: egui::Rect) {
    if !ui.memory(|m| m.has_focus(id)) {
        return;
    }
    focus_ring_at(ui.ctx(), id, RingAt::None);
    if focus_visible(ui.ctx()) {
        stroke_focus_ring(ui.painter(), rect, palette(ui.ctx()), RingAt::Inside);
    }
}

/// The one focus ring of the frame (#438), drawn last, around the focused
/// widget's rectangle on its layer: text fields always, other widgets when
/// rings show ([`focus_visible`]). Other widgets in pop-ups and menus (but
/// not dialogs) keep their highlight instead, and widgets that placed their own ring
/// ([`focus_ring_at`]) are left to it.
pub fn paint_focus_ring(ctx: &egui::Context) {
    // Every frame, focus or not, so no key or pointer press is missed.
    let (pass, own, keyboard) = ring_state(ctx, |s| (s.pass, s.at.take(), s.keyboard));
    let Some(id) = ctx.memory(|m| m.focused()) else {
        return;
    };
    let at = match own {
        Some((own, at_pass, at)) if own == id && at_pass == pass => at,
        _ => RingAt::Outside,
    };
    let text = ctx.text_edit_focused();
    if at == RingAt::None || !(keyboard || text) {
        return;
    }
    let Some(w) = ctx.viewport(|v| v.this_pass.widgets.get(id).copied()) else {
        return;
    };
    let layer = w.layer_id;
    let popup = matches!(
        layer.order,
        egui::Order::Foreground | egui::Order::Tooltip | egui::Order::Debug
    ) && ctx.memory(|m| m.top_modal_layer()) != Some(layer);
    if (popup && !text) || !w.visible || !w.rect.is_positive() || !w.interact_rect.is_positive() {
        return;
    }
    // Clipped where the widget is (a scrolled-off edge cuts the ring
    // there); room for the ring on the other sides.
    let (r, c) = (w.rect, w.interact_rect);
    let out = FOCUS_RING_GAP + FOCUS_RING_WIDTH;
    let grow = |cut: f32, full: f32| if cut == full { out } else { 0.0 };
    let clip = egui::Rect::from_min_max(
        egui::pos2(
            c.min.x - grow(c.min.x, r.min.x),
            c.min.y - grow(c.min.y, r.min.y),
        ),
        egui::pos2(
            c.max.x + grow(c.max.x, r.max.x),
            c.max.y + grow(c.max.y, r.max.y),
        ),
    );
    let painter = ctx.layer_painter(layer).with_clip_rect(clip);
    stroke_focus_ring(&painter, r, palette(ctx), at);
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

/// Font style bits ([`font`]) for `style`: 0 unless the theme sets some.
pub fn syntax_font(p: &Palette, style: text3_language::Style) -> u8 {
    use text3_language::Style as S;
    let c = &p.ui.styles;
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
        S::Variable | S::Operator | S::Punctuation => 0,
    }
}

/// Alpha of a bold span's text colour. Theme colours are opaque, so it
/// marks bold without a visible difference, and egui writes it on the
/// vertices of exactly the glyphs of that span, however the text was
/// shaped (right-to-left runs make extra glyphs).
const BOLD_ALPHA: u8 = 254;

/// Whether `color` is a bold span's ([`token_format`]).
pub fn is_bold(color: Color32) -> bool {
    color.a() == BOLD_ALPHA
}

/// The text format of a syntax span in colour `color` with font style
/// bits `bits`: italic is egui's slant, underline a 1 px line in the token
/// colour, and bold only a mark ([`is_bold`]) for [`emboldened`]. With no bits this is the plain format, byte for byte
/// what it was before (#936).
pub fn token_format(font: &egui::FontId, color: Color32, bits: u8) -> egui::text::TextFormat {
    let mut f = egui::text::TextFormat::simple(font.clone(), color);
    if bits != 0 {
        f.italics = bits & self::font::ITALIC != 0;
        if bits & self::font::UNDERLINE != 0 {
            f.underline = egui::Stroke::new(1.0, color);
        }
        if bits & self::font::BOLD != 0 {
            let [r, g, b, _] = color.to_array();
            f.color = Color32::from_rgba_premultiplied(r, g, b, BOLD_ALPHA);
        }
    }
    f
}

/// `row` with each bold glyph drawn twice, the copy `step` physical
/// pixels to the right; `None` when it has none.
///
/// A copy follows its original in the mesh, so whatever recolours a range
/// of glyphs (a label's selection) recolours both. The copy is cut one
/// pixel before the next glyph and the cell's end, so wide letters keep
/// the gap between them. Colour emoji are left alone: drawn twice they would smear.
fn embolden_row(row: &Row, step: f32, ppp: f32) -> Option<Row> {
    let old = &row.visuals.mesh;
    let quad = |glyph: &Glyph| {
        let first = glyph.first_vertex as usize;
        let quad = old.vertices.get(first..first + 4)?;
        (!glyph.is_color && !glyph.uv_rect.is_nothing() && is_bold(quad[0].color))
            .then_some((first, quad))
    };
    let bold = row.glyphs.iter().filter(|g| quad(g).is_some()).count();
    if bold == 0 {
        return None;
    }
    let mut out = row.clone();
    let mut vertices = Vec::with_capacity(old.vertices.len() + 4 * bold);
    // Where in the old vertices each copy went in: after its original.
    let mut ends = Vec::with_capacity(bold);
    let mut done = 0;
    for (i, glyph) in out.glyphs.iter_mut().enumerate() {
        let found = quad(glyph);
        glyph.first_vertex += 4 * ends.len() as u32;
        let Some((first, quad)) = found else {
            continue;
        };
        vertices.extend_from_slice(&old.vertices[done..first + 4]);
        done = first + 4;
        ends.push(done);
        let dx = step / ppp;
        // The pixel before the next glyph, or before the cell's end, is
        // left blank by the copy.
        let cell = (glyph.advance_width > 0.0).then_some(glyph.pos.x + glyph.advance_width);
        let next = row.glyphs[i + 1..]
            .iter()
            // A mark stacked on this glyph has no width and is not the next one.
            .find(|g| !g.uv_rect.is_nothing() && g.advance_width > 0.0)
            .and_then(|g| old.vertices.get(g.first_vertex as usize))
            .map(|v| v.pos.x)
            .filter(|&x| x > quad[0].pos.x);
        let limit = cell.into_iter().chain(next).fold(f32::INFINITY, f32::min) - 1.0 / ppp;
        // Left top, right top, left bottom, right bottom.
        for &pair in quad.as_chunks::<2>().0 {
            let (mut left, mut right) = (pair[0], pair[1]);
            let texels = (right.uv.x - left.uv.x) / (right.pos.x - left.pos.x);
            left.pos.x += dx;
            let shifted = right.pos.x + dx;
            let x = shifted.min(limit).max(left.pos.x);
            right.uv.x -= (shifted - x) * texels;
            right.pos.x = x;
            vertices.extend([left, right]);
        }
    }
    vertices.extend_from_slice(&old.vertices[done..]);
    // An old vertex index, past the copies before it.
    let moved = |i: usize| i + 4 * ends.partition_point(|&end| end <= i);
    let mut indices: Vec<u32> = old
        .indices
        .iter()
        .map(|&i| moved(i as usize) as u32)
        .collect();
    for (k, end) in ends.iter().enumerate() {
        let at = (end + 4 * k) as u32;
        indices.extend([at, at + 1, at + 2, at + 2, at + 1, at + 3]);
    }
    let range = &row.visuals.glyph_vertex_range;
    out.visuals.glyph_vertex_range = moved(range.start)..moved(range.end);
    out.visuals.mesh.vertices = vertices;
    out.visuals.mesh.indices = indices;
    out.visuals.mesh_bounds = out.visuals.mesh.calc_bounds();
    Some(out)
}

/// A laid-out row, the step and the pixels per point it is emboldened for.
#[derive(Clone, Copy)]
struct BoldKey<'a>(&'a Arc<Row>, f32, f32);

impl std::hash::Hash for BoldKey<'_> {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        (Arc::as_ptr(self.0), self.1.to_bits(), self.2.to_bits()).hash(state);
    }
}

/// The source row, held so that its address stays its own while cached,
/// and the row emboldened.
type BoldRow = (Arc<Row>, Option<Arc<Row>>);

#[derive(Default)]
struct Emboldener;

impl<'a> ComputerMut<BoldKey<'a>, BoldRow> for Emboldener {
    fn compute(&mut self, BoldKey(row, step, ppp): BoldKey<'a>) -> BoldRow {
        (row.clone(), embolden_row(row, step, ppp).map(Arc::new))
    }
}

type BoldRows = FrameCache<BoldRow, Emboldener>;

/// How far right the copy goes for text `px` physical pixels tall: 1 px,
/// 1.5 from 27 (13.5 pt on a 2x screen), 2 from 31 and more for large
/// text. One pixel is too light at 28 and two close the inner spaces of
/// `m` and `w` there.
fn bold_step(px: f32) -> f32 {
    if (27.0..31.0).contains(&px) {
        1.5
    } else {
        (px / 18.0).round().max(1.0)
    }
}

/// `galley` with its bold spans drawn bold: synthetic bold (#978). It
/// works with any font, needs no bold face and leaves every glyph, so
/// every column, where it was. Rows are made once and reused while egui
/// keeps theirs; a galley without bold comes back as it is.
pub fn emboldened(ctx: &egui::Context, galley: Arc<Galley>) -> Arc<Galley> {
    let sections = &galley.job.sections;
    if !sections.iter().any(|s| is_bold(s.format.color)) {
        return galley;
    }
    let ppp = galley.pixels_per_point;
    let size = sections.first().map_or(0.0, |s| s.format.font_id.size);
    let step = bold_step(size * ppp);
    let rows: Vec<Option<Arc<Row>>> = ctx.memory_mut(|m| {
        let cache = m.caches.cache::<BoldRows>();
        galley
            .rows
            .iter()
            .map(|placed| {
                let (source, bold) = cache.get(BoldKey(&placed.row, step, ppp));
                // Another row only on a hash collision: draw it plain.
                bold.clone().filter(|_| Arc::ptr_eq(source, &placed.row))
            })
            .collect()
    });
    if rows.iter().all(Option::is_none) {
        return galley;
    }
    let mut out = (*galley).clone();
    for (placed, bold) in out.rows.iter_mut().zip(rows) {
        if let Some(bold) = bold {
            placed.row = bold;
        }
    }
    let meshes = || out.rows.iter().map(|r| &r.row.visuals.mesh);
    (out.num_vertices, out.num_indices) = (
        meshes().map(|m| m.vertices.len()).sum(),
        meshes().map(|m| m.indices.len()).sum(),
    );
    out.mesh_bounds.max.x += step / ppp;
    Arc::new(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dialogbuttons::contrast;

    /// A mark stacked on a letter (Thai vowels and tones) is not the next
    /// letter: the letter's copy keeps its width.
    #[test]
    fn a_stacked_mark_does_not_cut_the_bold_copy() {
        let ctx = egui::Context::default();
        let mut widths = None;
        let mut out = ctx.run_ui(Default::default(), |ui| {
            let mut job = egui::text::LayoutJob::default();
            let color = Color32::from_rgba_unmultiplied(200, 200, 200, BOLD_ALPHA);
            let format = egui::TextFormat::simple(egui::FontId::monospace(14.0), color);
            job.append("na", 0.0, format);
            let galley = ui.fonts_mut(|f| f.layout_job(job));
            let mut row = (*galley.rows[0].row).clone();
            // Make the second glyph such a mark: no width, over the first.
            row.glyphs[1].advance_width = 0.0;
            let (base, mark) = (row.glyphs[0].first_vertex, row.glyphs[1].first_vertex);
            let vertices = &mut row.visuals.mesh.vertices;
            let by = vertices[base as usize].pos.x + 1.0 - vertices[mark as usize].pos.x;
            for v in &mut vertices[mark as usize..mark as usize + 4] {
                v.pos.x += by;
            }
            let bold = embolden_row(&row, 1.0, 1.0).expect("bold glyphs");
            let v = &bold.visuals.mesh.vertices[base as usize..];
            widths = Some((v[1].pos.x - v[0].pos.x, v[5].pos.x - v[4].pos.x));
        });
        out.textures_delta.clear();
        let (letter, copy) = widths.expect("laid out");
        assert!(copy > letter / 2.0, "letter {letter}, copy {copy}");
    }

    /// #365: on Windows egui does not set the window theme itself (its
    /// caption refresh would tell the app it lost and regained focus);
    /// Text³'s title bar hook does. Elsewhere egui keeps it in sync.
    #[test]
    fn window_theme_sync_left_to_the_title_bar_hook_on_windows() {
        let ctx = egui::Context::default();
        install(&ctx);
        assert_eq!(ctx.options(|o| o.sync_window_theme), !cfg!(windows));
    }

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

    /// #571: a theme one test chooses (a bundled theme, high contrast)
    /// does not change the palette of a test running at the same time;
    /// the ring tests compare the ring painted in a frame with the
    /// palette read after it.
    #[test]
    fn a_theme_chosen_in_one_test_stays_out_of_others() {
        let ctx = egui::Context::default();
        install(&ctx);
        ctx.set_theme(egui::ThemePreference::Light);
        std::thread::scope(|s| {
            s.spawn(|| {
                let other = egui::Context::default();
                set_override(&other, Some(&DARK));
                set_high_contrast(&other, true);
                assert_eq!(*palette(&other), DARK);
            });
        });
        assert_eq!(*palette(&ctx), LIGHT);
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

    /// Change marks (#466 G1): the accent bars and the error triangle are
    /// graphics, 3:1 on the editor canvas in every Text³ theme (WCAG
    /// 1.4.11).
    #[test]
    fn change_marks_keep_contrast() {
        for (name, p) in [
            ("light", &LIGHT),
            ("dark", &DARK),
            ("high contrast", &HIGH_CONTRAST),
            ("high contrast light", &LIGHT_HIGH_CONTRAST),
        ] {
            for c in [p.accent, p.error] {
                assert!(
                    contrast(c, p.canvas) >= 3.0,
                    "{name}: {c:?} {} on canvas",
                    contrast(c, p.canvas)
                );
            }
        }
    }

    /// Word completion's selected row (#465 G1 finding 9): the text on the
    /// selection fill over the list's surface, 4.5:1, and 7:1 in high
    /// contrast; the list's edge (the control colour) 3:1 on the editor.
    #[test]
    fn suggestion_list_rows_keep_contrast() {
        for (name, p) in [
            ("light", &LIGHT),
            ("dark", &DARK),
            ("high contrast", &HIGH_CONTRAST),
            ("high contrast light", &LIGHT_HIGH_CONTRAST),
        ] {
            let row = over(p.selection(), p.surface);
            let need = if p.high_contrast { 7.0 } else { 4.5 };
            assert!(
                contrast(p.text, row) >= need,
                "{name}: {} on the selected row",
                contrast(p.text, row)
            );
            assert!(contrast(p.text, p.surface) >= need, "{name}: rows");
            assert!(contrast(p.control, p.canvas) >= 3.0, "{name}: edge");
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

    /// #438: the focus ring is 3:1 on the canvas, the surface and a
    /// selected row (the 35 % accent tint, the selection fill) in the
    /// Text³ palettes and every bundled theme; a theme whose accent is too
    /// faint rings in its text colour instead.
    #[test]
    fn focus_ring_meets_three_to_one() {
        let named = [
            ("light", &LIGHT),
            ("dark", &DARK),
            ("high contrast", &HIGH_CONTRAST),
            ("high contrast light", &LIGHT_HIGH_CONTRAST),
        ];
        let bundled = crate::themes::BUNDLED.map(|(id, _, p)| (id, p));
        for (name, p) in named.into_iter().chain(bundled) {
            let ring = p.focus_ring();
            assert_eq!(ring.width, 2.0, "{name}");
            for bg in [p.canvas, p.surface] {
                let tint = over(p.accent.gamma_multiply(0.35), bg);
                for under in [bg, tint, over(p.selection_fill(), bg)] {
                    let c = contrast(ring.color, under);
                    assert!(c >= 3.0, "{name}: ring {c:.2}:1 on {under:?}");
                }
            }
        }
        // The Text³ palettes ring in their accent.
        for (name, p) in named {
            assert_eq!(p.focus_ring().color, p.accent, "{name}");
        }
        // A user theme with a pale accent falls back to the text colour.
        let pale = Palette {
            accent: hex(0xC8D4B0),
            ..LIGHT
        };
        assert!(contrast(pale.accent, pale.canvas) < 3.0);
        assert_eq!(pale.focus_ring().color, pale.text);
        assert!(contrast(pale.focus_ring().color, pale.canvas) >= 3.0);
    }

    /// Every shape of a frame, groups flattened.
    fn flat(shapes: Vec<egui::epaint::ClippedShape>) -> Vec<egui::Shape> {
        fn add(out: &mut Vec<egui::Shape>, s: egui::Shape) {
            match s {
                egui::Shape::Vec(v) => v.into_iter().for_each(|s| add(out, s)),
                s => out.push(s),
            }
        }
        let mut out = Vec::new();
        for c in shapes {
            add(&mut out, c.shape);
        }
        out
    }

    /// A Settings-like page: a check box, a button and a text field, then
    /// the frame's focus ring.
    struct Page {
        ctx: egui::Context,
        time: f64,
        checked: bool,
        text: String,
        ids: [egui::Id; 3],
        rects: [egui::Rect; 3],
    }

    impl Page {
        fn new(dark: bool) -> Self {
            let ctx = egui::Context::default();
            install(&ctx);
            ctx.set_theme(if dark {
                egui::ThemePreference::Dark
            } else {
                egui::ThemePreference::Light
            });
            let mut page = Self {
                ctx,
                time: 0.0,
                checked: false,
                text: String::new(),
                ids: [egui::Id::NULL; 3],
                rects: [egui::Rect::NOTHING; 3],
            };
            page.frame(Vec::new());
            page
        }

        fn frame(&mut self, events: Vec<egui::Event>) -> Vec<egui::Shape> {
            self.time += 0.05;
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(400.0, 300.0),
                )),
                time: Some(self.time),
                events,
                ..Default::default()
            };
            let (checked, text) = (&mut self.checked, &mut self.text);
            let mut out = [None, None, None];
            let mut full = self.ctx.run_ui(input, |ui| {
                egui::CentralPanel::default().show(ui, |ui| {
                    let r = [
                        crate::barwidgets::check_box(ui, checked, "Restore the last session"),
                        ui.button("Default Apps…"),
                        ui.add(egui::TextEdit::singleline(text)),
                    ];
                    out = r.map(|r| Some((r.id, r.rect)));
                });
                paint_focus_ring(ui.ctx());
            });
            full.textures_delta.clear();
            for (k, o) in out.into_iter().enumerate() {
                let (id, rect) = o.unwrap();
                (self.ids[k], self.rects[k]) = (id, rect);
            }
            flat(full.shapes)
        }

        fn key(&mut self, key: egui::Key) -> Vec<egui::Shape> {
            self.frame(vec![egui::Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }]);
            self.frame(Vec::new());
            self.frame(Vec::new())
        }

        fn click(&mut self, at: egui::Pos2) -> Vec<egui::Shape> {
            let button = |pressed| egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            self.frame(vec![egui::Event::PointerMoved(at)]);
            self.frame(vec![button(true)]);
            self.frame(vec![button(false)]);
            self.frame(Vec::new())
        }

        fn focused(&self) -> Option<egui::Id> {
            self.ctx.memory(|m| m.focused())
        }

        /// The 2 px ring strokes in `shapes`, by their rectangles.
        fn rings(&self, shapes: &[egui::Shape]) -> Vec<egui::Rect> {
            let ring = palette(&self.ctx).focus_ring();
            shapes
                .iter()
                .filter_map(|s| match s {
                    egui::Shape::Rect(r) if r.stroke == ring && r.fill == Color32::TRANSPARENT => {
                        Some(r.rect)
                    }
                    _ => None,
                })
                .collect()
        }
    }

    /// #438: Tab to the check box draws one 2 px accent ring 2 px outside
    /// its whole rectangle (box and label); a pointer press hides it.
    #[test]
    fn tab_rings_the_focused_check_box_and_a_click_does_not() {
        for dark in [false, true] {
            let mut page = Page::new(dark);
            let shapes = page.key(egui::Key::Tab);
            assert_eq!(page.focused(), Some(page.ids[0]), "Tab focuses the box");
            let rings = page.rings(&shapes);
            assert_eq!(
                rings,
                vec![page.rects[0].expand(FOCUS_RING_GAP)],
                "dark {dark}"
            );
            let p = palette(&page.ctx);
            assert_eq!(p.focus_ring().color, p.accent);
            // The label is inside the ring, not only the box.
            assert!(page.rects[0].width() > 100.0);

            // A click on the button: no ring, whatever has focus.
            let shapes = page.click(page.rects[1].center());
            assert!(page.rings(&shapes).is_empty(), "click: no ring");
            // Tab brings it back.
            let shapes = page.key(egui::Key::Tab);
            assert_eq!(page.rings(&shapes).len(), 1, "Tab again");
        }
    }

    /// #438: a text field shows the ring whenever it has focus, a click
    /// included.
    #[test]
    fn a_clicked_text_field_shows_the_ring() {
        let mut page = Page::new(false);
        let shapes = page.click(page.rects[2].center());
        assert_eq!(page.focused(), Some(page.ids[2]));
        assert_eq!(
            page.rings(&shapes),
            vec![page.rects[2].expand(FOCUS_RING_GAP)]
        );
        // A clicked check box (focused or not) has none.
        let shapes = page.click(page.rects[0].center());
        assert!(page.checked);
        assert!(page.rings(&shapes).is_empty());
    }

    /// #438: a widget that places its own ring gets no frame-wide one.
    #[test]
    fn own_rings_replace_the_frame_ring() {
        let ctx = egui::Context::default();
        install(&ctx);
        let id = egui::Id::unique("own-ring-list");
        let frame = |events| {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(400.0, 300.0),
                )),
                events,
                ..Default::default()
            };
            let mut row = egui::Rect::NOTHING;
            let mut out = ctx.run_ui(input, |ui| {
                let area = ui.max_rect();
                ui.interact(area, id, egui::Sense::focusable_noninteractive());
                row = egui::Rect::from_min_size(area.min, egui::vec2(area.width(), 20.0));
                own_focus_ring(ui, id, row);
                paint_focus_ring(ui.ctx());
            });
            out.textures_delta.clear();
            let ring = palette(&ctx).focus_ring();
            let rings: Vec<egui::Rect> = flat(out.shapes)
                .into_iter()
                .filter_map(|s| match s {
                    egui::Shape::Rect(r) if r.stroke == ring => Some(r.rect),
                    _ => None,
                })
                .collect();
            (rings, row)
        };
        frame(Vec::new());
        ctx.memory_mut(|m| m.request_focus(id));
        let key = egui::Event::Key {
            key: egui::Key::A,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        let (rings, row) = frame(vec![key]);
        assert_eq!(ctx.memory(|m| m.focused()), Some(id));
        assert_eq!(rings, vec![row.shrink(1.0)], "inside the row only");
        // Not focused: no ring at all.
        ctx.memory_mut(|m| m.surrender_focus(id));
        assert!(frame(Vec::new()).0.is_empty());
    }

    fn key_event(key: egui::Key) -> egui::Event {
        egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }
    }

    /// #438 review: a pointer press while nothing has focus still hides
    /// rings, so focus given by code afterwards (a dialog's default button)
    /// shows none.
    #[test]
    fn a_click_with_nothing_focused_still_hides_rings() {
        let mut page = Page::new(false);
        let shapes = page.key(egui::Key::Tab);
        assert_eq!(page.rings(&shapes).len(), 1);
        // Escape gives up focus; the click lands on nothing.
        page.key(egui::Key::Escape);
        assert_eq!(page.focused(), None);
        page.click(egui::pos2(390.0, 290.0));
        assert_eq!(page.focused(), None);
        let button = page.ids[1];
        page.ctx.memory_mut(|m| m.request_focus(button));
        page.frame(Vec::new());
        let shapes = page.frame(Vec::new());
        assert_eq!(page.focused(), Some(button));
        assert!(page.rings(&shapes).is_empty());
        // The next key press shows it.
        let shapes = page.key(egui::Key::ArrowRight);
        assert_eq!(page.focused(), Some(button));
        assert_eq!(page.rings(&shapes).len(), 1);
    }

    /// #438: Space on the focused check box toggles it, as egui's does.
    #[test]
    fn space_toggles_the_focused_check_box() {
        let mut page = Page::new(false);
        page.key(egui::Key::Tab);
        assert_eq!(page.focused(), Some(page.ids[0]));
        assert!(!page.checked);
        page.key(egui::Key::Space);
        assert!(page.checked);
        page.key(egui::Key::Space);
        assert!(!page.checked);
    }

    /// One frame with `build`, then the frame's ring; the ring rectangles.
    fn ring_frame(
        ctx: &egui::Context,
        events: Vec<egui::Event>,
        build: &mut dyn FnMut(&mut egui::Ui),
    ) -> Vec<egui::Rect> {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(400.0, 300.0),
            )),
            events,
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| {
            build(ui);
            paint_focus_ring(ui.ctx());
        });
        out.textures_delta.clear();
        let ring = palette(ctx).focus_ring();
        flat(out.shapes)
            .into_iter()
            .filter_map(|s| match s {
                egui::Shape::Rect(r) if r.stroke == ring => Some(r.rect),
                _ => None,
            })
            .collect()
    }

    /// #438: a button in a pop-up keeps its highlight (no ring), a text
    /// field there and a button in a dialog (the top modal) get one.
    #[test]
    fn rings_in_pop_ups_and_dialogs() {
        let cases: [(&str, bool); 3] = [("popup", false), ("popup-field", true), ("modal", true)];
        for (kind, want) in cases {
            let ctx = egui::Context::default();
            install(&ctx);
            let got = std::cell::Cell::new((egui::Rect::NOTHING, egui::Id::NULL));
            let mut text = String::new();
            let mut build = |ui: &mut egui::Ui| {
                let ctx = ui.ctx().clone();
                let add = |ui: &mut egui::Ui, text: &mut String| {
                    if kind == "popup-field" {
                        ui.text_edit_singleline(text)
                    } else {
                        ui.button("Keep")
                    }
                };
                let r = if kind == "modal" {
                    egui::Modal::new(egui::Id::unique("ring-modal"))
                        .show(&ctx, |ui| add(ui, &mut text))
                        .inner
                } else {
                    egui::Area::new(egui::Id::unique("ring-popup"))
                        .order(egui::Order::Foreground)
                        .fixed_pos(egui::pos2(40.0, 40.0))
                        .show(&ctx, |ui| add(ui, &mut text))
                        .inner
                };
                got.set((r.rect, r.id));
            };
            ring_frame(&ctx, Vec::new(), &mut build);
            let (_, id) = got.get();
            ctx.memory_mut(|m| m.request_focus(id));
            ring_frame(&ctx, Vec::new(), &mut build);
            let rings = ring_frame(&ctx, vec![key_event(egui::Key::A)], &mut build);
            let (rect, id) = got.get();
            assert_eq!(ctx.memory(|m| m.focused()), Some(id), "{kind}");
            let expect = if want {
                vec![rect.expand(FOCUS_RING_GAP)]
            } else {
                Vec::new()
            };
            assert_eq!(rings, expect, "{kind}");
        }
    }

    /// #438: a strip widget's ring goes inside it, inset 1 px.
    #[test]
    fn strip_widgets_ring_inside() {
        let ctx = egui::Context::default();
        install(&ctx);
        let got = std::cell::Cell::new((egui::Rect::NOTHING, egui::Id::NULL));
        let mut build = |ui: &mut egui::Ui| {
            let r = ui.button("Tab");
            focus_ring_at(ui.ctx(), r.id, RingAt::Inside);
            got.set((r.rect, r.id));
        };
        ring_frame(&ctx, Vec::new(), &mut build);
        ctx.memory_mut(|m| m.request_focus(got.get().1));
        ring_frame(&ctx, Vec::new(), &mut build);
        let rings = ring_frame(&ctx, vec![key_event(egui::Key::A)], &mut build);
        let (rect, id) = got.get();
        assert_eq!(ctx.memory(|m| m.focused()), Some(id));
        assert_eq!(rings, vec![rect.shrink(1.0)]);
    }

    /// #438: in high contrast, check marks and scroll handles are in the
    /// text colour and the shown handle is opaque; other themes keep
    /// egui's.
    #[test]
    fn high_contrast_scroll_handle_is_the_text_colour() {
        let handle = |dark: bool, hc: bool| {
            // The palettes applied directly, each on its own context.
            let p = match (dark, hc) {
                (true, true) => &HIGH_CONTRAST,
                (false, true) => &LIGHT_HIGH_CONTRAST,
                (true, false) => &DARK,
                (false, false) => &LIGHT,
            };
            let ctx = egui::Context::default();
            let theme = if dark { Theme::Dark } else { Theme::Light };
            apply(&ctx, theme, p);
            ctx.set_theme(theme);
            let mut fills = Vec::new();
            for k in 0..4 {
                let input = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(300.0, 200.0),
                    )),
                    time: Some(f64::from(k) * 0.05),
                    ..Default::default()
                };
                let mut out = ctx.run_ui(input, |ui| {
                    // Shown at its active opacity, as on the settings
                    // pages (#390).
                    let s = &mut ui.spacing_mut().scroll;
                    s.dormant_handle_opacity = s.active_handle_opacity;
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        for i in 0..60 {
                            ui.label(format!("Row {i}"));
                        }
                    });
                });
                out.textures_delta.clear();
                fills = flat(out.shapes)
                    .into_iter()
                    .filter_map(|s| match s {
                        egui::Shape::Rect(r)
                            if r.rect.width() <= 10.0 && r.rect.height() > 20.0 =>
                        {
                            Some(r.fill)
                        }
                        _ => None,
                    })
                    .collect();
            }
            (fills, *p)
        };
        for dark in [true, false] {
            let (fills, p) = handle(dark, true);
            assert!(p.high_contrast);
            assert!(fills.contains(&p.text), "dark {dark}: {fills:?}");
            let (fills, p) = handle(dark, false);
            assert!(!p.high_contrast);
            assert!(!fills.contains(&p.text), "normal dark {dark}: {fills:?}");
        }
        assert_eq!(HIGH_CONTRAST.text, hex(0xFFFFFF));
        assert_eq!(LIGHT_HIGH_CONTRAST.text, hex(0x000000));
    }
}
