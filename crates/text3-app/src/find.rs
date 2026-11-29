//! Find and replace bar.

use eframe::egui::{self, Key, KeyboardShortcut, Modifiers};
use text3_app::Editor;
use text3_app::workspace::TabId;
use text3_core::Revision;
use text3_core::search::{Matcher, Matches, Query};

use crate::barwidgets as bw;
use crate::theme;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, channel};

/// Documents with more chars than this are searched on a background thread.
const BACKGROUND_SEARCH: usize = 1_000_000;

/// Localized lookup with up to two integer arguments.
pub type Tr<'a> = &'a dyn Fn(&str, Option<(&str, i64)>, Option<(&str, i64)>) -> String;

/// What the bar asks the shell to do this frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FindEvent {
    Next,
    Prev,
    Replace,
    ReplaceAll,
    Close,
}

#[derive(Default)]
pub struct FindBar {
    pub open: bool,
    pub replace_open: bool,
    pub query: Query,
    pub replacement: String,
    matcher: Option<Matcher>,
    pub matches: Matches,
    pub error: Option<String>,
    /// What `matches` was computed for (or is being computed for).
    key: Option<(TabId, Revision, Query)>,
    /// A background search for a large document: its cancel flag and
    /// result channel.
    pending: Option<(Arc<AtomicBool>, Receiver<Option<Matches>>)>,
    focus_query: bool,
    /// Reads the result count out to screen readers (#189).
    announcer: crate::barwidgets::Announcer,
}

impl FindBar {
    pub fn open(&mut self, replace: bool, seed: Option<String>) {
        self.open = true;
        self.replace_open |= replace;
        if let Some(s) = seed.filter(|s| !s.contains('\n') && !s.is_empty()) {
            self.query.pattern = s;
        }
        self.focus_query = true;
    }

    fn cancel(&mut self) {
        if let Some((flag, _)) = self.pending.take() {
            flag.store(true, Ordering::Relaxed);
        }
    }

    /// Whether a background search is still running.
    pub fn searching(&self) -> bool {
        self.pending.is_some()
    }

    pub fn matcher(&self) -> Option<&Matcher> {
        self.matcher.as_ref()
    }

    /// Recompute matches if the document, tab or query changed.
    pub fn refresh(&mut self, tab: TabId, editor: &Editor, ctx: &egui::Context) {
        if !self.open {
            self.cancel();
            self.matches = Matches::default();
            self.key = None;
            return;
        }
        if let Some((_, rx)) = &self.pending
            && let Ok(result) = rx.try_recv()
        {
            if let Some(m) = result {
                self.matches = m;
            }
            self.pending = None;
        }
        let key = (tab, editor.document().revision(), self.query.clone());
        if self.key.as_ref() == Some(&key) {
            return;
        }
        self.key = Some(key);
        self.cancel();
        match self.query.compile() {
            Ok(m) => {
                self.error = None;
                let rope = editor.document().rope();
                match &m {
                    Some(matcher) if rope.len_chars() > BACKGROUND_SEARCH => {
                        // Large document: search a snapshot off the UI
                        // thread; the previous matches stay until done.
                        let (tx, rx) = channel();
                        let cancel = Arc::new(AtomicBool::new(false));
                        let (rope, matcher, flag, ctx) =
                            (rope.clone(), matcher.clone(), cancel.clone(), ctx.clone());
                        let spawned = std::thread::Builder::new().name("text3-find".into()).spawn(
                            move || {
                                let _ = tx.send(matcher.find_all_cancellable(&rope, &flag));
                                ctx.request_repaint();
                            },
                        );
                        if spawned.is_ok() {
                            self.pending = Some((cancel, rx));
                        }
                    }
                    Some(matcher) => self.matches = matcher.find_all(rope),
                    None => self.matches = Matches::default(),
                }
                self.matcher = m;
            }
            Err(e) => {
                self.error = Some(e.to_string());
                self.matcher = None;
                self.matches = Matches::default();
            }
        }
    }

    /// Draw the bar. `t` resolves localized strings; `current` is the index
    /// of the match the primary selection is on, if any.
    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        t: Tr<'_>,
        current: Option<usize>,
    ) -> Option<FindEvent> {
        let p = theme::palette(ui.ctx());
        let mut event = None;
        let enter = |r: &egui::Response, ui: &egui::Ui| {
            r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter))
        };
        let field_w = bw::field_width(ui);
        ui.horizontal(|ui| {
            let field = egui::TextEdit::singleline(&mut self.query.pattern)
                .id_salt("text3-find-query")
                .hint_text(t("find-placeholder", None, None))
                .desired_width(field_w);
            let r = ui.add(field);
            bw::name_field(ui, &r, &t("find-placeholder", None, None));
            if std::mem::take(&mut self.focus_query) {
                r.request_focus();
            }
            if enter(&r, ui) {
                let back = ui.input(|i| i.modifiers.shift);
                event = Some(if back {
                    FindEvent::Prev
                } else {
                    FindEvent::Next
                });
                r.request_focus();
            }
            // egui's text field gives up focus on Escape before we see it,
            // so accept either state.
            if (r.has_focus() || r.lost_focus()) && ui.input(|i| i.key_pressed(Key::Escape)) {
                event = Some(FindEvent::Close);
            }
            for (on, label, tip) in [
                (&mut self.query.case_sensitive, "Aa", "find-match-case"),
                (&mut self.query.whole_word, "W", "find-whole-word"),
                (&mut self.query.regex, ".*", "find-regex"),
            ] {
                bw::toggle(ui, on, label, &t(tip, None, None));
            }
            let status = if let Some(err) = &self.error {
                egui::RichText::new(err.lines().last().unwrap_or(err)).color(p.error)
            } else if self.query.pattern.is_empty() {
                egui::RichText::new("")
            } else if self.searching() {
                egui::RichText::new(t("find-searching", None, None)).color(p.muted)
            } else if self.matches.ranges.is_empty() {
                egui::RichText::new(t("find-no-results", None, None)).color(p.muted)
            } else {
                let total = self.matches.ranges.len() as i64;
                let text = match current {
                    Some(i) => t(
                        "find-count-current",
                        Some(("current", i as i64 + 1)),
                        Some(("total", total)),
                    ),
                    None => t("find-count", Some(("total", total)), None),
                };
                let text = if self.matches.truncated {
                    format!("{text}+")
                } else {
                    text
                };
                egui::RichText::new(text).color(p.muted)
            };
            let prev = KeyboardShortcut::new(Modifiers::SHIFT, Key::Enter);
            let next = KeyboardShortcut::new(Modifiers::NONE, Key::Enter);
            let esc = KeyboardShortcut::new(Modifiers::NONE, Key::Escape);
            if bw::glyph_button(ui, "↑", &t("find-prev", None, None), Some(prev)).clicked() {
                event = Some(FindEvent::Prev);
            }
            if bw::glyph_button(ui, "↓", &t("find-next", None, None), Some(next)).clicked() {
                event = Some(FindEvent::Next);
            }
            // Read out only settled results, never "Searching…".
            let spoken = if self.searching() {
                String::new()
            } else {
                status.text().to_owned()
            };
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if bw::close_button(ui, &t("find-close", None, None), Some(esc)).clicked() {
                    event = Some(FindEvent::Close);
                }
                // The status elides rather than wrapping the bar.
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    ui.add(egui::Label::new(status).truncate());
                });
            });
            if matches!(event, Some(FindEvent::Prev | FindEvent::Next)) {
                self.announcer.now();
            }
            self.announcer
                .show(ui, egui::Id::unique("text3-find-status"), &spoken);
        });
        if self.replace_open {
            ui.horizontal(|ui| {
                let field = egui::TextEdit::singleline(&mut self.replacement)
                    .id_salt("text3-find-replace")
                    .hint_text(t("replace-placeholder", None, None))
                    .desired_width(field_w);
                let r = ui.add(field);
                bw::name_field(ui, &r, &t("replace-placeholder", None, None));
                if enter(&r, ui) {
                    event = Some(FindEvent::Replace);
                    r.request_focus();
                }
                let has = !self.matches.ranges.is_empty();
                if ui
                    .add_enabled(has, egui::Button::new(t("replace-one", None, None)))
                    .clicked()
                {
                    event = Some(FindEvent::Replace);
                }
                if ui
                    .add_enabled(has, egui::Button::new(t("replace-all", None, None)))
                    .clicked()
                {
                    event = Some(FindEvent::ReplaceAll);
                }
            });
        }
        event
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::accesskit::{Node, Role, Toggled};

    fn tr(key: &str, _: Option<(&str, i64)>, _: Option<(&str, i64)>) -> String {
        match key {
            "find-placeholder" => "Find",
            "replace-placeholder" => "Replace with",
            "find-match-case" => "Match case",
            "find-whole-word" => "Whole word",
            "find-regex" => "Regular expression",
            "find-prev" => "Previous match",
            "find-next" => "Next match",
            "find-close" => "Close",
            other => other,
        }
        .to_owned()
    }

    fn nodes(bar: &mut FindBar) -> Vec<Node> {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut last = Vec::new();
        for _ in 0..2 {
            let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
                bar.show(ui, &tr, None);
            });
            out.textures_delta.clear();
            last = out
                .platform_output
                .accesskit_update
                .unwrap()
                .nodes
                .into_iter()
                .map(|(_, n)| n)
                .collect();
        }
        last
    }

    fn named<'a>(nodes: &'a [Node], name: &str) -> &'a Node {
        nodes
            .iter()
            .find(|n| n.label() == Some(name))
            .unwrap_or_else(|| panic!("no node named {name:?}"))
    }

    /// Screen readers hear names, not glyphs, and the toggles' state
    /// (#189).
    #[test]
    fn controls_have_names_states_and_shortcuts() {
        let mut bar = FindBar {
            replace_open: true,
            ..Default::default()
        };
        bar.query.whole_word = true;
        bar.query.pattern = "typed".into();
        let n = nodes(&mut bar);
        for (name, on) in [
            ("Match case", false),
            ("Whole word", true),
            ("Regular expression", false),
        ] {
            let node = named(&n, name);
            assert_eq!(node.role(), Role::Button, "{name}");
            assert_eq!(node.toggled(), Some(Toggled::from(on)), "{name}");
        }
        for name in ["Previous match", "Next match", "Close"] {
            let node = named(&n, name);
            assert_eq!(node.role(), Role::Button);
            assert!(node.keyboard_shortcut().is_some(), "{name} shortcut");
        }
        for name in ["Find", "Replace with"] {
            assert_eq!(named(&n, name).role(), Role::TextInput, "{name}");
        }
        for glyph in ["Aa", "W", ".*", "↑", "↓", "×"] {
            assert!(
                n.iter().all(|x| x.label() != Some(glyph)),
                "{glyph} announced as a glyph"
            );
        }
    }
}
