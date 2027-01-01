//! The "Support Text³" window: a floating, non-blocking window like the
//! Set Up window. A link asks before it leaves the app, like the About
//! window's.
//!
//! - The one-time note after an update (#917), outside store builds: shown
//!   at most once per new version, never on a first install, and only
//!   until "Don't show this again" is ticked. It reads and sends nothing.
//! - With a store to buy from (#1262), the same window holds the optional
//!   support purchase, opened from Help or About. The store is connected
//!   after the first frame and asked for prices only when the window
//!   opens. The states are `text3_app::purchase`.

use std::sync::Arc;
use std::sync::mpsc::{Receiver, channel};

use text3_app::purchase::{Purchase, Status};
use text3_platform::NativeWindow;
use text3_platform::store::{self, Event, Events, Product, Store};

use super::{Dialog, Floating, Shell, egui};
use crate::barwidgets::Announcer;
use crate::dialogbuttons::{contrast, on_accent};

const REPO: &str = "https://github.com/Zanttux/text3";
const SPONSORS: &str = "https://github.com/sponsors/Zanttux";

/// How a store is connected; a test puts its stand-in here.
pub(super) type Connector = Box<dyn FnMut(NativeWindow, Events) -> Option<Box<dyn Store>>>;

/// The window's purchases. Without a store nothing is ever made.
#[derive(Default)]
pub(super) struct Shop {
    state: Purchase,
    connector: Option<Connector>,
    /// The connection at start has been made.
    started: bool,
    store: Option<Box<dyn Store>>,
    events: Option<Receiver<Event>>,
    /// The status line for screen readers.
    line: Announcer,
    /// The window is to take the keyboard.
    land: bool,
    /// The button that holds the keyboard until the amounts are there:
    /// the first one takes it only if the person has not moved.
    parked: Option<egui::Id>,
    /// The button with the keyboard that may go away (an amount or Try
    /// again): Done takes over from it.
    held: Option<egui::Id>,
}

impl Shell {
    /// At start, after the first-start questions and the session restore:
    /// open the note when this build is newer than the one that last had
    /// its turn. Records the version either way, so a note skipped for
    /// another window waits for the next update... except when another
    /// floating window is open: then it waits for the next launch.
    pub fn offer_support_note(&mut self) {
        // Store builds have no note after an update (#1262).
        if text3_app::STORE {
            return;
        }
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

    /// Help › Support Text³… and About's link (#1262).
    pub(super) fn open_support(&mut self, ctx: &egui::Context) {
        if !crate::menu::purchases() {
            return;
        }
        self.shop.land = true;
        if self.support_open {
            return;
        }
        self.support_open = true;
        self.support_off = false;
        self.shop.state.open();
        self.shop.line = Announcer::default();
        self.ask_prices(ctx);
    }

    /// Connect once the first frame is on screen, so that a purchase
    /// approved since the last run is reported and finished. Nothing
    /// happens in a build without a store.
    pub(super) fn connect_store_after_first_frame(&mut self, ctx: &egui::Context) {
        if self.shop.started || !crate::menu::purchases() {
            return;
        }
        if ctx.cumulative_frame_nr() == 0 {
            // An idle window might never draw a second frame.
            ctx.request_repaint();
            return;
        }
        self.shop.started = true;
        self.connect_store(ctx);
    }

    /// Connect to the store once. What it reports, at any time and from any
    /// thread, waits in a queue and wakes the window.
    fn connect_store(&mut self, ctx: &egui::Context) {
        if self.shop.store.is_some() {
            return;
        }
        let (send, receive) = channel();
        let ctx = ctx.clone();
        let events: Events = Arc::new(move |event| {
            if send.send(event).is_ok() {
                ctx.request_repaint();
            }
        });
        let window = self.native_window.unwrap_or_default();
        self.shop.store = match &mut self.shop.connector {
            Some(connect) => connect(window, events),
            None => store::connect(window, events),
        };
        self.shop.events = Some(receive);
    }

    /// Also connects again when the last try gave no store.
    fn ask_prices(&mut self, ctx: &egui::Context) {
        self.connect_store(ctx);
        match &mut self.shop.store {
            Some(store) => store.ask_prices(),
            None => self.shop.state.event(Event::Unreachable),
        }
    }

    #[cfg(test)]
    pub(super) fn set_connector(&mut self, connector: Connector) {
        self.shop.connector = Some(connector);
    }

    #[cfg(test)]
    pub(super) fn disconnect_store(&mut self) {
        self.shop.store = None;
        self.shop.events = None;
    }

    #[cfg(test)]
    pub(super) fn support_announced(&self) -> &str {
        self.shop.line.spoken()
    }

    pub(super) fn support_window(&mut self, ctx: &egui::Context) {
        // Also with the window closed: an approval may come much later.
        if let Some(events) = &self.shop.events {
            for event in events.try_iter() {
                self.shop.state.event(event);
            }
        }
        if !self.support_open {
            return;
        }
        let p = crate::theme::palette(ctx);
        let buy = crate::menu::purchases();
        // No sponsor link in store builds, as ever.
        let store = text3_app::STORE || buy;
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
        let status = self.shop.state.status().filter(|_| buy);
        let line = status.map_or_else(String::new, |s| self.t(s.message_id(), &[]));
        let once = self.t("support-once", &[]);
        let retry_l = self.t("support-retry", &[]);
        let amounts: Vec<(Product, String, bool)> = self
            .shop
            .state
            .prices()
            .filter(|_| buy)
            .map(|(small, large)| {
                [(Product::Small, small), (Product::Large, large)]
                    .map(|(p, price)| {
                        let label = self.t("support-buy", &[("price", price.into())]);
                        (p, label, self.shop.state.can_buy(p))
                    })
                    .into()
            })
            .unwrap_or_default();
        let mut chosen = None;
        let mut retry = false;
        let mut first = None;
        let mut removable = Vec::new();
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
                    if buy {
                        ui.add(
                            egui::Label::new(egui::RichText::new(once.as_str()).color(p.muted))
                                .wrap(),
                        );
                        ui.add_space(10.0);
                        let id = egui::Id::unique("text3-support-status");
                        if line.is_empty() {
                            self.shop.line.clear();
                        }
                        self.shop.line.show(ui, id, &line);
                        if !line.is_empty() {
                            ui.add(egui::Label::new(line.as_str()).wrap());
                            ui.add_space(6.0);
                        }
                        if status == Some(Status::Unreachable) {
                            let r =
                                fixed(ui, "retry", |ui| plain_button(ui, retry_l.as_str().into()));
                            removable.push(r.id);
                            retry = r.clicked();
                            ui.add_space(6.0);
                        }
                        // Equal in every way, none preselected.
                        for &(product, ref label, can_buy) in &amounts {
                            let mut text = egui::RichText::new(label.as_str());
                            if !can_buy {
                                text = text.color(p.muted);
                            }
                            let r = fixed(ui, product, |ui| plain_button(ui, text.into()));
                            let d = once.clone();
                            ui.ctx().accesskit_node_builder(r.id, |n| {
                                n.set_description(d);
                                // Not disabled in egui: that would drop the
                                // keyboard while the store works.
                                if !can_buy {
                                    n.set_disabled();
                                }
                            });
                            first.get_or_insert(r.id);
                            removable.push(r.id);
                            if r.clicked() {
                                chosen = Some(product);
                            }
                            ui.add_space(6.0);
                        }
                    }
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
                    let r = fixed(ui, "star", |ui| ui.link(&star_l));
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
                // Store builds have no note to turn off.
                if !store {
                    crate::barwidgets::check_box(ui, &mut off, &off_l);
                    ui.add_space(8.0);
                }
                fixed(ui, "done", |ui| {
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
                            // Not while egui only measures the window: focus
                            // asked for then is lost.
                            if buy && !ui.is_sizing_pass() {
                                let at = ui.memory(|m| m.focused());
                                let gone = self.shop.held.is_some_and(|held| {
                                    !removable.contains(&held) && at.is_none_or(|f| f == held)
                                });
                                if std::mem::take(&mut self.shop.land) {
                                    r.request_focus();
                                    self.shop.parked = Some(r.id);
                                } else if gone {
                                    r.request_focus();
                                } else if let Some(parked) = self.shop.parked {
                                    if at.is_some_and(|f| f != parked) {
                                        self.shop.parked = None;
                                    } else if let Some(first) = first {
                                        ui.memory_mut(|m| m.request_focus(first));
                                        self.shop.parked = None;
                                    }
                                }
                                let at = ui.memory(|m| m.focused());
                                self.shop.held = at.filter(|f| removable.contains(f));
                            }
                        },
                    );
                });
            },
        );
        self.support_off = off;
        if let Some(product) = chosen
            && self.shop.state.buy(product)
            && let Some(store) = &mut self.shop.store
        {
            store.buy(product);
            ctx.request_repaint();
        }
        if retry && self.shop.state.retry() {
            self.shop.land = true;
            self.ask_prices(ctx);
            ctx.request_repaint();
        }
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
        self.shop.state.close();
        self.shop.land = false;
        self.shop.parked = None;
        self.shop.held = None;
        // The note only opens while the setting is on, so the box can only
        // have been ticked: never overwrite a change made in Settings.
        if self.support_off && !self.settings.support_note_off {
            self.settings.support_note_off = true;
            self.save_settings();
        }
    }
}

/// A button drawn the same focused or not: egui would show the focused one
/// as pressed, as if preselected. The focus ring still shows.
fn plain_button(ui: &mut egui::Ui, text: egui::WidgetText) -> egui::Response {
    let fill = ui.visuals().widgets.inactive.weak_bg_fill;
    let width = ui.available_width().min(260.0);
    ui.add(
        egui::Button::new(text)
            .fill(fill)
            .wrap()
            .min_size(egui::vec2(width, ui.spacing().interact_size.y)),
    )
}

/// A part of the window whose widgets keep their ids, and so the keyboard,
/// when amounts or the status line appear above them.
fn fixed<R>(
    ui: &mut egui::Ui,
    part: impl std::hash::Hash + std::fmt::Debug,
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    let id = egui::Id::unique(("text3-support", part));
    ui.scope_builder(egui::UiBuilder::new().scope_id(id), add)
        .inner
}
