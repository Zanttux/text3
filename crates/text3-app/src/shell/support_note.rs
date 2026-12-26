//! The one-time "Support Text³" note after an update (#917): a floating,
//! non-blocking window like the Set Up window. Shown at most once per new
//! version, never on a first install, and only until "Don't show this
//! again" is ticked. It reads nothing and sends nothing; a link asks
//! before it leaves the app, like the About window's.

use super::{Dialog, Floating, Shell, egui};
use crate::dialogbuttons::{contrast, on_accent};

const REPO: &str = "https://github.com/Zanttux/text3";
const SPONSORS: &str = "https://github.com/sponsors/Zanttux";

impl Shell {
    /// At start, after the first-start questions and the session restore:
    /// open the note when this build is newer than the one that last had
    /// its turn. Records the version either way, so a note skipped for
    /// another window waits for the next update... except when another
    /// floating window is open: then it waits for the next launch.
    pub fn offer_support_note(&mut self) {
        let current = env!("CARGO_PKG_VERSION");
        let first_run = self.default_apps.is_some();
        let prev = self.settings.support_note_seen_version.clone();
        let show = text3_app::support::should_show_support(
            prev.as_deref(),
            current,
            self.settings.support_note_off,
            first_run,
            self.settings.default_apps_asked || self.settings.updates_asked,
        );
        let busy = !self.open_floating().is_empty();
        if show && busy {
            return;
        }
        // Record the first install (or the first start after this
        // setting appeared) and each upgrade; never a downgrade.
        let record = prev.as_deref().is_none_or(|p| {
            text3_app::update::Version::parse(current)
                .zip(text3_app::update::Version::parse(p))
                .is_none_or(|(now, was)| now.is_newer_than(&was))
        });
        if record && prev.as_deref() != Some(current) {
            self.settings.support_note_seen_version = Some(current.to_owned());
            self.save_settings();
        }
        if show {
            self.support_open = true;
            self.support_off = false;
        }
    }

    pub(super) fn support_window(&mut self, ctx: &egui::Context) {
        if !self.support_open {
            return;
        }
        let p = crate::theme::palette(ctx);
        let store = text3_app::STORE;
        let title = self.t("support-title", &[]);
        let body = self.t(
            if store {
                "about-support-store"
            } else {
                "about-support"
            },
            &[],
        );
        let (sponsor_l, star_l, thanks, done_l, off_l, hint, close_l) = (
            self.t("support-sponsor", &[]),
            self.t("support-star", &[]),
            self.t("support-thanks", &[]),
            self.t("support-done", &[]),
            self.t("support-dont-show", &[]),
            self.t("support-link-hint", &[]),
            self.t("window-close", &[]),
        );
        let mut off = self.support_off;
        let mut open = true;
        let mut done = false;
        let mut link: Option<&'static str> = None;
        let (_, shown) = crate::floating::window(
            ctx,
            "text3-support",
            &title,
            crate::floating::ABOUT,
            &mut open,
            &close_l,
            true,
            |ui| {
                ui.vertical_centered(|ui| {
                    ui.add_space(4.0);
                    ui.add(egui::Label::new(egui::RichText::new(body).color(p.muted)).wrap());
                    ui.add_space(12.0);
                    if !store {
                        // Filled green when the label reads at 4.5:1 on it,
                        // else an outline in the text colour.
                        let fill_ok = contrast(on_accent(p), p.accent) >= 4.5;
                        let label = egui::RichText::new(sponsor_l.as_str());
                        let button = if fill_ok {
                            egui::Button::new(label.color(on_accent(p))).fill(p.accent)
                        } else {
                            egui::Button::new(label.color(p.text))
                                .fill(egui::Color32::TRANSPARENT)
                                .stroke(egui::Stroke::new(
                                    if p.high_contrast { 2.0 } else { 1.5 },
                                    p.accent,
                                ))
                        };
                        let r = ui.add(button);
                        let d = hint.clone();
                        ui.ctx()
                            .accesskit_node_builder(r.id, |n| n.set_description(d));
                        if r.clicked() {
                            link = Some(SPONSORS);
                        }
                        ui.add_space(6.0);
                    }
                    let r = ui.link(&star_l);
                    let d = hint.clone();
                    ui.ctx()
                        .accesskit_node_builder(r.id, |n| n.set_description(d));
                    if r.clicked() {
                        link = Some(REPO);
                    }
                    ui.add_space(10.0);
                    if !store {
                        ui.label(egui::RichText::new(thanks.as_str()).color(p.muted));
                        ui.add_space(8.0);
                    }
                });
                crate::barwidgets::check_box(ui, &mut off, &off_l);
                ui.add_space(8.0);
                let row = egui::vec2(ui.available_width(), ui.spacing().interact_size.y);
                ui.allocate_ui_with_layout(
                    row,
                    egui::Layout::right_to_left(egui::Align::Center),
                    |ui| {
                        // egui draws a focused button like a pressed one
                        // (heavy grey); keep the normal fill, the focus
                        // ring still shows.
                        let fill = ui.visuals().widgets.inactive.weak_bg_fill;
                        let r = ui.add(egui::Button::new(&done_l).fill(fill));
                        if r.clicked() {
                            done = true;
                        }
                    },
                );
            },
        );
        self.support_off = off;
        self.note_floating(Floating::Support, shown);
        if done || !open {
            self.support_answered();
            self.focus_active();
        }
        if let Some(url) = link {
            self.dialog = Some(Dialog::OpenLink(url.to_owned()));
        }
    }

    /// The note closed (Done, Esc or ×): a ticked check box is saved.
    pub(super) fn support_answered(&mut self) {
        self.support_open = false;
        // The note only opens while the setting is on, so the box can only
        // have been ticked: never overwrite a change made in Settings.
        if self.support_off && !self.settings.support_note_off {
            self.settings.support_note_off = true;
            self.save_settings();
        }
    }
}
