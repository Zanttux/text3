//! Editor font jobs (part of #772).

use super::*;

impl Shell {
    /// Start a background job whose result arrives as a [`FontMsg`].
    pub(super) fn font_job(&mut self, job: impl FnOnce() -> FontMsg + Send + 'static) {
        let (tx, rx) = std::sync::mpsc::channel();
        let ctx = self.ctx.clone();
        let _ = std::thread::Builder::new()
            .name("text3-fonts".into())
            .spawn(move || {
                let _ = tx.send(job());
                ctx.request_repaint();
            });
        self.font_rx = Some(rx);
    }

    /// At startup: load the saved editor font in the background.
    pub fn start_editor_font(&mut self, ctx: &egui::Context) {
        self.ctx = ctx.clone();
        // Before the first frame: the files are only mapped (#185).
        let locale = self.l10n.locale();
        let cjk_locale = cjk_locale(&locale);
        let cjk = text3_app::fonts::cjk_face(cjk_locale);
        let cjk_more = cjk_more(cjk_locale, cjk.as_ref());
        self.ui_fonts = UiFonts {
            ui: text3_app::fonts::ui_face(),
            cjk,
            cjk_more,
        };
        apply_editor_font(ctx, None, &self.ui_fonts);
        if self.settings.editor_font.is_some() {
            self.request_editor_font();
        }
    }

    /// Load (or reset) the editor font from the settings.
    pub(super) fn request_editor_font(&mut self) {
        self.font_wanted = self.settings.editor_font.clone();
        match self.settings.editor_font.clone() {
            Some(family) => self.font_job(move || {
                let face = text3_app::fonts::load_family(&family);
                FontMsg::Loaded(family, face)
            }),
            None => apply_editor_font(&self.ctx, None, &self.ui_fonts),
        }
    }

    pub(super) fn poll_fonts(&mut self, ctx: &egui::Context) {
        let Some(rx) = &self.font_rx else { return };
        let Ok(msg) = rx.try_recv() else { return };
        self.font_rx = None;
        match msg {
            FontMsg::Families(f) => self.font_families = Some(f),
            FontMsg::Loaded(family, face) => {
                if self.font_wanted.as_deref() != Some(family.as_str()) {
                    return;
                }
                if face.is_none() {
                    let msg = self.t("settings-font-missing", &[("font", family.into())]);
                    self.status = Some((msg, true));
                }
                apply_editor_font(ctx, face, &self.ui_fonts);
            }
        }
    }
}
