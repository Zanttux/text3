//! "Find in Folder" panel: query, folder, streamed results.

use std::path::PathBuf;

use eframe::egui::{self, RichText, text::LayoutJob, text::TextFormat};
use text3_app::filesearch::{Event, Hit, Search, Stats};
use text3_core::search::{Matcher, Query};

use crate::barwidgets as bw;
use crate::find::Tr;
use crate::theme;

#[derive(Default)]
pub struct FolderPanel {
    pub open: bool,
    pub root: Option<PathBuf>,
    pub query: Query,
    /// Also search ignored files and build folders (#1137); the shell sets
    /// it from the settings.
    pub search_ignored: bool,
    /// Replacement text for Replace in Files.
    pub replace: String,
    search: Option<Search>,
    hits: Vec<Hit>,
    /// The matcher that produced `hits`; Replace in Files uses it, not
    /// the query as edited since.
    hits_matcher: Option<Matcher>,
    stats: Option<Stats>,
    error: Option<String>,
    focus: bool,
    /// Reads the summary out to screen readers (#189).
    announcer: crate::barwidgets::Announcer,
}

/// What the panel asks the shell to do.
pub enum PanelEvent {
    ChooseFolder,
    /// Search or Enter: the shell checks access (store build), then
    /// calls [`FolderPanel::start`].
    Search,
    OpenHit(Hit),
    /// Replace the matches in the files of the current results.
    ReplaceInFiles,
    /// The "Search ignored files" check box changed; the results are gone.
    SearchIgnored(bool),
    Close,
    /// Escape inside the panel: back to the editor, results kept (#193).
    Leave,
}

impl FolderPanel {
    pub fn show_panel(&mut self, root: Option<PathBuf>) {
        self.open = true;
        if self.root.is_none() {
            self.root = root;
        }
        self.focus = true;
    }

    pub fn running(&self) -> bool {
        self.search.is_some()
    }

    /// Files in the current results, in order, each once.
    pub fn hit_files(&self) -> Vec<PathBuf> {
        let mut files: Vec<PathBuf> = Vec::new();
        for h in &self.hits {
            if files.last() != Some(&h.path) {
                files.push(h.path.clone());
            }
        }
        files
    }

    pub fn hits_matcher(&self) -> Option<Matcher> {
        self.hits_matcher.clone()
    }

    /// A search was made with this panel, also one without results.
    pub fn searched(&self) -> bool {
        self.hits_matcher.is_some()
    }

    /// Drop the results, which are no longer those of the options shown.
    fn forget(&mut self) {
        self.search = None;
        self.hits.clear();
        self.stats = None;
        self.error = None;
    }

    pub fn hit_count(&self) -> usize {
        self.hits.len()
    }

    /// Whether the last search stopped at a limit (results incomplete).
    fn truncated(&self) -> bool {
        self.stats.is_some_and(|s| s.truncated)
    }

    pub fn start(&mut self, ctx: &egui::Context) {
        self.hits.clear();
        self.stats = None;
        self.error = None;
        let Some(root) = self.root.clone() else {
            return;
        };
        match self.query.compile() {
            Ok(Some(m)) => {
                self.hits_matcher = Some(m.clone());
                let ctx = ctx.clone();
                self.search = Some(Search::start(root, m, self.search_ignored, move || {
                    ctx.request_repaint()
                }));
            }
            Ok(None) => {}
            Err(e) => self.error = Some(e.to_string()),
        }
    }

    /// Show why the search did not start (no access to the folder).
    pub fn refuse(&mut self, message: String) {
        self.hits.clear();
        self.stats = None;
        self.error = Some(message);
    }

    /// The message shown instead of results, if any.
    #[cfg(test)]
    pub fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }

    fn poll(&mut self) {
        let Some(s) = &self.search else { return };
        let mut done = None;
        for e in s.events.try_iter() {
            match e {
                Event::Hits(h) => self.hits.extend(h),
                Event::Done(st) => done = Some(st),
            }
        }
        if done.is_some() {
            self.stats = done;
            self.search = None;
        }
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, t: Tr<'_>) -> Option<PanelEvent> {
        self.poll();
        let p = theme::palette(ui.ctx());
        let mut event = None;
        let panel = ui.max_rect();
        let esc = ui.input(|i| i.key_pressed(egui::Key::Escape));
        // egui's fields give up focus on Escape before we see it.
        let mut field_esc = false;
        let field_w = bw::field_width(ui);
        // Named only when something was left out.
        let ignored = self.stats.filter(|s| s.ignored > 0).map(|s| {
            t(
                "folder-search-ignored-count",
                Some(("count", s.ignored as i64)),
                None,
            )
        });
        bw::toolbar(ui, |ui| {
            ui.horizontal(|ui| {
                let r = ui.add(
                    egui::TextEdit::singleline(&mut self.query.pattern)
                        .id_salt("text3-folder-query")
                        .hint_text(t("folder-search-placeholder", None, None))
                        .desired_width(field_w),
                );
                field_esc |= r.has_focus() || r.lost_focus();
                bw::name_field(ui, &r, &t("folder-search-placeholder", None, None));
                if std::mem::take(&mut self.focus) {
                    r.request_focus();
                }
                let enter = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                for (on, label, tip) in [
                    (&mut self.query.case_sensitive, "Aa", "find-match-case"),
                    (&mut self.query.whole_word, "W", "find-whole-word"),
                    (&mut self.query.regex, ".*", "find-regex"),
                ] {
                    bw::toggle(ui, on, label, &t(tip, None, None));
                }
                if self.running() {
                    if ui.button(t("folder-search-stop", None, None)).clicked()
                        && let Some(s) = &self.search
                    {
                        s.cancel();
                    }
                    ui.spinner();
                } else if (ui.button(t("folder-search-run", None, None)).clicked() || enter)
                    && self.root.is_some()
                {
                    event = Some(PanelEvent::Search);
                }
                let folder = self.root.as_ref().and_then(|r| r.file_name()).map_or_else(
                    || t("folder-search-no-folder", None, None),
                    |n| n.to_string_lossy().into_owned(),
                );
                if ui
                    .button(folder)
                    .on_hover_text(
                        self.root
                            .as_ref()
                            .map(|r| r.display().to_string())
                            .unwrap_or_default(),
                    )
                    .clicked()
                {
                    event = Some(PanelEvent::ChooseFolder);
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if bw::close_button(ui, &t("folder-close", None, None), None).clicked() {
                        event = Some(PanelEvent::Close);
                    }
                    let files = {
                        let mut f: Vec<&PathBuf> = self.hits.iter().map(|h| &h.path).collect();
                        f.dedup();
                        f.len() as i64
                    };
                    let status = match (&self.error, self.stats) {
                        (Some(e), _) => RichText::new(e).color(p.error),
                        (None, Some(st)) => {
                            let mut s = t(
                                "folder-search-summary",
                                Some(("count", self.hits.len() as i64)),
                                Some(("files", files)),
                            );
                            if st.truncated {
                                s.push_str(" +");
                            }
                            RichText::new(s).color(p.muted)
                        }
                        (None, None) if self.running() => RichText::new(t(
                            "folder-search-summary",
                            Some(("count", self.hits.len() as i64)),
                            Some(("files", files)),
                        ))
                        .color(p.muted),
                        _ => RichText::new(""),
                    };
                    // Read out the summary once the search is done, and errors;
                    // never the running count.
                    let spoken = if self.running() {
                        String::new()
                    } else {
                        let all = [status.text(), ignored.as_deref().unwrap_or("")];
                        all.join(" ").trim().to_owned()
                    };
                    ui.add(egui::Label::new(status).truncate());
                    self.announcer
                        .show(ui, egui::Id::unique("text3-folder-status"), &spoken);
                });
            });
            ui.horizontal(|ui| {
                let r = ui.add(
                    egui::TextEdit::singleline(&mut self.replace)
                        .id_salt("text3-folder-replace")
                        .hint_text(t("folder-replace-placeholder", None, None))
                        .desired_width(field_w),
                );
                field_esc |= r.has_focus() || r.lost_focus();
                bw::name_field(ui, &r, &t("folder-replace-name", None, None));
                // Incomplete results (a limit was hit) would leave matches behind.
                let ready = !self.running()
                    && !self.hits.is_empty()
                    && self.error.is_none()
                    && !self.truncated();
                if ui
                    .add_enabled(
                        ready,
                        egui::Button::new(t("folder-replace-run", None, None)),
                    )
                    .clicked()
                {
                    event = Some(PanelEvent::ReplaceInFiles);
                }
                let detail = t("folder-search-ignored-detail", None, None);
                let mut on = self.search_ignored;
                let r = bw::check_box(ui, &mut on, t("folder-search-ignored", None, None));
                let node = r.id;
                ui.ctx()
                    .accesskit_node_builder(node, |n| n.set_description(detail.clone()));
                if r.on_hover_text(detail).changed() {
                    self.search_ignored = on;
                    self.forget();
                    event = Some(PanelEvent::SearchIgnored(on));
                }
                if let Some(text) = &ignored {
                    let text = RichText::new(text).color(p.muted);
                    ui.add(egui::Label::new(text).truncate());
                }
            });
        });
        let root = self.root.clone();
        egui::Frame::NONE
            .inner_margin(egui::Margin::same(8))
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink(false)
                    .show(ui, |ui| {
                        if let (true, Some(text)) = (self.hits.is_empty(), &ignored) {
                            ui.label(RichText::new(text).color(p.muted));
                        }
                        let mut last: Option<&PathBuf> = None;
                        for hit in &self.hits {
                            if last != Some(&hit.path) {
                                let rel = root
                                    .as_ref()
                                    .and_then(|r| hit.path.strip_prefix(r).ok())
                                    .unwrap_or(&hit.path);
                                ui.add_space(2.0);
                                ui.label(
                                    RichText::new(rel.display().to_string())
                                        .strong()
                                        .color(p.text),
                                );
                                last = Some(&hit.path);
                            }
                            let mut job = LayoutJob::default();
                            let mono = egui::FontId::monospace(12.0);
                            let fmt = |color| TextFormat::simple(mono.clone(), color);
                            job.append(&format!("{:>6}  ", hit.line + 1), 0.0, fmt(p.muted));
                            let chars: Vec<char> = hit.preview.chars().collect();
                            let r = hit.preview_match.start.min(chars.len())
                                ..hit.preview_match.end.min(chars.len());
                            let s: String = chars[..r.start].iter().collect();
                            let m: String = chars[r.clone()].iter().collect();
                            let e: String = chars[r.end..].iter().collect();
                            job.append(&s, 0.0, fmt(p.text));
                            let mut hl = fmt(p.text);
                            hl.background = p.warning.gamma_multiply(0.35);
                            job.append(&m, 0.0, hl);
                            job.append(&e, 0.0, fmt(p.text));
                            if ui
                                .add(egui::Label::new(job).sense(egui::Sense::click()).truncate())
                                .on_hover_cursor(egui::CursorIcon::PointingHand)
                                .clicked()
                            {
                                event = Some(PanelEvent::OpenHit(hit.clone()));
                            }
                        }
                    });
            });
        let focused_here = ui
            .memory(|m| m.focused())
            .and_then(|f| ui.ctx().read_response(f))
            .is_some_and(|r| panel.contains_rect(r.rect));
        if esc && event.is_none() && (field_esc || focused_here) {
            event = Some(PanelEvent::Leave);
        }
        event
    }
}

#[cfg(test)]
mod bar_tests {
    use super::*;

    /// Escape in the search field goes back to the editor and keeps the
    /// panel open (#193).
    #[test]
    fn escape_leaves_the_panel_open() {
        let ctx = egui::Context::default();
        let mut panel = FolderPanel {
            open: true,
            focus: true,
            ..Default::default()
        };
        let t = |id: &str, _: Option<(&str, i64)>, _: Option<(&str, i64)>| id.to_owned();
        let mut events = Vec::new();
        for keys in [false, false, true] {
            let input = egui::RawInput {
                events: if keys {
                    vec![egui::Event::Key {
                        key: egui::Key::Escape,
                        physical_key: None,
                        pressed: true,
                        repeat: false,
                        modifiers: egui::Modifiers::NONE,
                    }]
                } else {
                    Vec::new()
                },
                ..Default::default()
            };
            let mut out = ctx.run_ui(input, |ui| {
                if let Some(e) = panel.ui(ui, &t) {
                    events.push(e);
                }
            });
            out.textures_delta.clear();
        }
        assert!(
            matches!(events.as_slice(), [PanelEvent::Leave]),
            "{}",
            events.len()
        );
        assert!(panel.open);
    }

    /// The check box drops results made without it, and a search tells how
    /// many ignored items it left out (#1137).
    #[test]
    fn ignored_files_are_counted_and_searched_when_asked() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join("target")).unwrap();
        for f in [".gitignore", "a", "b", "target/c"] {
            std::fs::write(dir.path().join(f), "b\n").unwrap();
        }
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut panel = FolderPanel {
            open: true,
            root: Some(dir.path().to_path_buf()),
            ..Default::default()
        };
        panel.query.pattern = "b".into();
        let t = |id: &str, a: Option<(&str, i64)>, _: Option<(&str, i64)>| match a {
            Some((_, n)) => format!("{id} {n}"),
            None => id.to_owned(),
        };
        let frame = |panel: &mut FolderPanel, events: Vec<egui::Event>| {
            let mut event = None;
            let input = egui::RawInput {
                events,
                ..Default::default()
            };
            let mut out = ctx.run_ui(input, |ui| event = panel.ui(ui, &t).or(event.take()));
            out.textures_delta.clear();
            (event, out.platform_output.accesskit_update.unwrap())
        };
        let search = |panel: &mut FolderPanel| {
            panel.start(&egui::Context::default());
            let start = std::time::Instant::now();
            while panel.running() {
                assert!(start.elapsed().as_secs() < 20);
                frame(panel, Vec::new());
            }
            frame(panel, Vec::new()).1
        };
        let update = search(&mut panel);
        assert_eq!(panel.hit_count(), 1, "a");
        let node = |label: &str| {
            let found = update
                .nodes
                .iter()
                .find(|(_, n)| n.label() == Some(label) || n.value() == Some(label));
            found.map(|(_, n)| n.clone())
        };
        assert!(node("folder-search-ignored-count 2").is_some());
        let check = node("folder-search-ignored").unwrap();
        assert_eq!(check.role(), egui::accesskit::Role::CheckBox);
        assert_eq!(check.description(), Some("folder-search-ignored-detail"));
        let b = check.bounds().unwrap();
        let pos = egui::pos2((b.x0 + 5.0) as f32, ((b.y0 + b.y1) / 2.0) as f32);
        let button = |pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        frame(&mut panel, vec![egui::Event::PointerMoved(pos)]);
        let mut events = Vec::new();
        for e in [button(true), button(false)] {
            events.extend(frame(&mut panel, vec![e]).0);
        }
        assert!(matches!(events[..], [PanelEvent::SearchIgnored(true)]));
        assert!(panel.hit_files().is_empty() && panel.searched());
        search(&mut panel);
        assert_eq!(panel.hit_count(), 3, "a, b and target/c");
    }
}
