//! Markdown preview pane and its model cache (part of #772).

use super::*;

impl Shell {
    /// The Markdown preview of a pane's tab, following that tab's caret.
    pub(super) fn preview_area(&mut self, ui: &mut egui::Ui, id: TabId, pane: usize) {
        let Some(i) = self.ws.position(id) else {
            return;
        };
        let tab = &self.ws.tabs()[i];
        let rev = tab.editor.document().revision();
        let doc = tab.editor.document();
        let p = theme::palette(ui.ctx());
        if doc.rope().len_bytes() > preview::MAX_PREVIEW_BYTES {
            ui.colored_label(p.muted, self.t("preview-too-large", &[]));
            return;
        }
        // The first preview of a tab waits one frame, so the text it opens
        // with is on screen without the parse and layout (#364).
        if !self.md_cache.contains_key(&id) {
            let first = preview_focus_id(id, pane).with("deferred");
            if ui.ctx().data_mut(|d| d.get_temp::<()>(first).is_none()) {
                ui.ctx().data_mut(|d| d.insert_temp(first, ()));
                self.preview_waiting(ui, id, pane);
                ui.ctx().request_repaint();
                return;
            }
        }
        let Some((model, blocks, digest)) = self.md_model(id, true, true) else {
            // A large document's first parse is under way (#387).
            self.preview_waiting(ui, id, pane);
            return;
        };
        // A model the outline parsed has no digest yet.
        let digest = digest.unwrap_or_else(|| {
            let d = std::sync::Arc::new(preview::digest(&blocks, false));
            if let Some(m) = self.md_cache.get_mut(&id)
                && std::sync::Arc::ptr_eq(&m.1, &blocks)
            {
                m.2 = Some(d.clone());
            }
            d
        });
        let ed = &self.ws.tabs()[i].editor;
        let head = ed.selections().primary().head;
        let caret_line = text3_core::selection::line_col(ed.document().rope(), head).0 + 1;
        // The caret's block when its line changed; while an older text's
        // model is shown, once the current one is in (its blocks' lines
        // are the caret's).
        let current = model == rev;
        let scroll = current && self.md_synced.get(&(id, pane)) != Some(&caret_line);
        // An anchor click scrolls once, on the next frame, in the focused
        // pane (the one clicked).
        let focused = self.split.as_ref().is_none_or(|s| s.focused().slot == pane);
        let anchor = if focused {
            self.md_anchor.remove(&id)
        } else {
            None
        };
        let mut event = None;
        if current {
            self.md_synced.insert((id, pane), caret_line);
        }
        let l10n = &self.l10n;
        let untranslated = |key: &str| tr(l10n, key, &[]);
        let doc_dir = ed
            .file()
            .and_then(|f| f.path.parent().map(std::path::Path::to_path_buf));
        let ctx = ui.ctx().clone();
        self.ctx = ctx.clone();
        let images = &self.images;
        let allowed = &self.allowed_image_dirs;
        let image = |url: &str| {
            use crate::imagecache::ImageView;
            use text3_app::images::ImageSource;
            match text3_app::images::resolve(url, doc_dir.as_deref()) {
                ImageSource::Local(path) => images.borrow_mut().get(&ctx, &path),
                ImageSource::Outside(path) if allowed.iter().any(|d| path.starts_with(d)) => {
                    images.borrow_mut().get(&ctx, &path)
                }
                ImageSource::Outside(path) => {
                    ImageView::Ask(path.parent().map(Path::to_path_buf).unwrap_or(path))
                }
                ImageSource::Remote => ImageView::Note("image-remote"),
                ImageSource::Blocked => ImageView::Note("image-blocked"),
            }
        };
        self.images.borrow_mut().poll(&ctx);
        let format = |id: &str, args: &[(&str, FluentValue<'_>)]| tr(l10n, id, args);
        let style = preview::Style {
            p,
            size: self.settings.font_size + 1.0,
            untranslated: &untranslated,
            format: &format,
            image: &image,
            generation: self.md_generation(&ctx),
            print: None,
        };
        // Focusable as a whole (Tab, F6), so a preview-only pane has a
        // keyboard stop; links inside follow it.
        let region = egui::UiBuilder::new()
            .scope_id(preview_focus_id(id, pane))
            .sense(egui::Sense::focusable_noninteractive())
            .accessibility_role(egui::accesskit::Role::Document)
            .accessibility_label(tr(l10n, "view-markdown-preview", &[]));
        let shown = ui.scope_builder(region, |ui| {
            egui::Frame::NONE
                .fill(p.canvas)
                .inner_margin(egui::Margin::symmetric(24, 16))
                .show(ui, |ui| {
                    let layout = self.md_layout.entry((id, pane)).or_default();
                    // Not animated: a page key moves the view in the pass
                    // that takes it, so the offset the preview keeps its
                    // blocks in place with (`take_scroll`) includes it.
                    let mut area = egui::ScrollArea::vertical()
                        .id_salt(("md-preview", id))
                        .auto_shrink(false)
                        .animated(false);
                    if let Some(y) = layout.take_scroll() {
                        area = area.vertical_scroll_offset(y);
                    }
                    let scrolled = area.show_viewport(ui, |ui, viewport| {
                        ui.set_max_width(760.0_f32.min(ui.available_width()));
                        // Page keys with the preview or a link in it
                        // focused (#216), judged by last frame's
                        // content rectangle. The caret does not move,
                        // so the caret sync leaves the new position.
                        let content_id = preview_focus_id(id, pane).with("content");
                        let content: Option<egui::Rect> = ui.ctx().data(|d| d.get_temp(content_id));
                        let layer = ui.layer_id();
                        let focus_in = ui.ctx().memory(|m| m.focused()).is_some_and(|f| {
                            f == preview_focus_id(id, pane)
                                || ui.ctx().read_response(f).is_some_and(|r| {
                                    r.layer_id == layer
                                        && content.is_some_and(|c| c.contains(r.rect.center()))
                                })
                        });
                        if focus_in
                            && let Some(n) = crate::pagekeys::take_where(ui, |n| {
                                use crate::pagekeys::Nav;
                                matches!(n, Nav::PageUp | Nav::PageDown)
                                    || n.document_edge().is_some()
                            })
                        {
                            let line_h = ui.text_style_height(&egui::TextStyle::Body);
                            crate::pagekeys::scroll(ui, n, line_h);
                        }
                        event = preview::show(
                            ui,
                            &blocks,
                            &digest,
                            layout,
                            viewport,
                            &style,
                            caret_line,
                            scroll,
                            anchor.as_deref(),
                        );
                        let rect = ui.min_rect();
                        ui.ctx().data_mut(|d| d.insert_temp(content_id, rect));
                    });
                    layout.scrolled(scrolled.state.clamped_offset().y);
                    #[cfg(test)]
                    ui.ctx().data_mut(|d| {
                        let key = preview_focus_id(id, pane).with("offset");
                        d.insert_temp(key, scrolled.state.clamped_offset().y);
                    });
                });
        });
        let surface = crate::surface::Surface::new(ui, shown.response.rect);
        if let Some(layout) = self.md_layout.get_mut(&(id, pane)) {
            layout.surface = Some(surface);
        }
        self.md_speaks = self
            .md_layout
            .get(&(id, pane))
            .is_some_and(preview::Layout::speaks);
        // The whole preview is one stop: its ring goes inside the pane.
        theme::own_focus_ring(ui, preview_focus_id(id, pane), shown.response.rect);
        if event.is_some() {
            // Links resolve against the active tab: the clicked pane's.
            self.focus_pane(pane);
        }
        match event {
            Some(preview::Event::LinkClicked(url)) => self.follow_link(&url),
            Some(preview::Event::AllowImages(dir)) => self.allow_images(dir),
            None => {}
        }
    }

    /// The preview pane before its first model is in: empty, but the same
    /// focusable document region, so keyboard focus given to the preview
    /// (Tab, F6, a preview-only tab) stays there until it is drawn.
    pub(super) fn preview_waiting(&self, ui: &mut egui::Ui, id: TabId, pane: usize) {
        let p = theme::palette(ui.ctx());
        let region = egui::UiBuilder::new()
            .scope_id(preview_focus_id(id, pane))
            .sense(egui::Sense::focusable_noninteractive())
            .accessibility_role(egui::accesskit::Role::Document)
            .accessibility_label(self.t("view-markdown-preview", &[]));
        let shown = ui.scope_builder(region, |ui| {
            let rect = ui.available_rect_before_wrap();
            ui.painter().rect_filled(rect, 0.0, p.canvas);
            ui.allocate_rect(rect, egui::Sense::hover());
        });
        theme::own_focus_ring(ui, preview_focus_id(id, pane), shown.response.rect);
    }

    /// The parsed Markdown of tab `id` and the revision it was parsed at:
    /// the current text's, parsed here if need be (with the layout's
    /// digest when `digest`). With `stale_ok`, a document of
    /// [`BACKGROUND_FROM`](crate::mdparse::BACKGROUND_FROM) bytes or more
    /// that has a model keeps it while its new text is parsed off the UI
    /// thread (#435); the worker asks for a frame when it is done, and the
    /// newer model replaces it here. Such a document without a model has
    /// none (`None`) until its first parse comes in the same way (#387).
    pub(super) fn md_model(&mut self, id: TabId, stale_ok: bool, digest: bool) -> Option<MdModel> {
        match self.md_parser.as_ref().map(|p| p.poll()) {
            Some(Some(parsed)) => self.take_parsed(parsed),
            Some(None) => self.lose_md_parser(),
            None => {}
        }
        let doc = self.ws.tabs()[self.ws.position(id)?].editor.document();
        let rev = doc.revision();
        let mut lost = false;
        let model = self.md_cache.get(&id);
        if let Some(model) = model
            && model.0 == rev
        {
            return Some(model.clone());
        }
        // A large document's first model is parsed off the UI thread too
        // (50 ms at 2 MiB, #387): until it is in, there is none.
        if stale_ok
            && model.is_none_or(|m| m.0 < rev)
            && doc.rope().len_bytes() >= crate::mdparse::BACKGROUND_FROM
        {
            if self.md_parser.is_none() && !self.md_parser_lost {
                let ctx = self.ctx.clone();
                self.md_parser = crate::mdparse::MdParser::start(move || ctx.request_repaint());
            }
            if let Some(parser) = &self.md_parser {
                parser.speak(self.md_speaks);
                if self.md_requested.get(&(id, false)) == Some(&rev)
                    || parser.submit(id, rev, doc.rope().clone(), false)
                {
                    self.md_requested.insert((id, false), rev);
                    return model.cloned();
                }
                lost = true;
            }
        }
        if lost {
            self.lose_md_parser();
        }
        let doc = self.ws.tabs()[self.ws.position(id)?].editor.document();
        let blocks = text3_markdown::parse(&doc.text());
        let digest = digest.then(|| std::sync::Arc::new(preview::digest(&blocks, false)));
        let model = (rev, std::sync::Arc::new(blocks), digest);
        self.keep_model(id, model.clone());
        Some(model)
    }

    /// Have the active tab's headings at `key` made off the UI thread while
    /// its older ones stay. Whether that is under way: false when there
    /// are no older headings of the tab or no worker.
    pub(super) fn outline_later(&mut self, key: (TabId, Revision)) -> bool {
        let (id, rev) = key;
        if let Some(parsed) = self.md_parser.as_ref().map(|p| p.poll()) {
            match parsed {
                Some(parsed) => self.take_parsed(parsed),
                None => self.lose_md_parser(),
            }
        }
        if self.headings.as_ref().is_some_and(|(k, _)| *k == key) {
            return true;
        }
        let older = self
            .headings
            .as_ref()
            .is_some_and(|((t, r), _)| *t == id && *r < rev);
        if !older {
            return false;
        }
        if self.md_parser.is_none() && !self.md_parser_lost {
            let ctx = self.ctx.clone();
            self.md_parser = crate::mdparse::MdParser::start(move || ctx.request_repaint());
        }
        let Some(parser) = &self.md_parser else {
            return false;
        };
        let rope = self.editor().document().rope().clone();
        if self.md_requested.get(&(id, true)) == Some(&rev) || parser.submit(id, rev, rope, true) {
            self.md_requested.insert((id, true), rev);
            return true;
        }
        self.lose_md_parser();
        false
    }

    /// The worker died (a parser panic): parse in place from now on.
    pub(super) fn lose_md_parser(&mut self) {
        eprintln!("text3: background Markdown parsing stopped; parsing in place");
        self.md_parser = None;
        self.md_parser_lost = true;
        self.md_requested.clear();
    }

    /// Keep the worker's results that are newer than what their tab has:
    /// never an older model over a newer one (a parse in place may have
    /// overtaken the worker), and nothing for closed tabs.
    pub(super) fn take_parsed(&mut self, parsed: Vec<crate::mdparse::Parsed>) {
        use crate::mdparse::Content;
        for r in parsed {
            if self.ws.position(r.tab).is_none() {
                continue;
            }
            match r.content {
                Content::Model { blocks, digest } => {
                    let newer = self
                        .md_cache
                        .get(&r.tab)
                        .is_none_or(|(rev, ..)| *rev < r.revision);
                    if newer {
                        self.keep_model(r.tab, (r.revision, blocks, Some(digest)));
                    }
                }
                // Headings for the outline alone: kept when they are the
                // active tab's and newer than its headings.
                Content::Outline(outline) => {
                    if self
                        .headings
                        .as_ref()
                        .is_some_and(|((t, rev), _)| *t == r.tab && *rev < r.revision)
                    {
                        self.headings = Some(((r.tab, r.revision), outline));
                    }
                }
            }
        }
    }

    /// Make `model` tab `id`'s; the model it replaces is freed on the
    /// worker thread when there is one.
    pub(super) fn keep_model(&mut self, id: TabId, model: MdModel) {
        let old = self.md_cache.insert(id, model);
        if let (Some(old), Some(parser)) = (old, &self.md_parser) {
            parser.retire(old);
        }
    }

    /// What else sizes preview blocks: the interface language and the
    /// installed fonts (#387).
    pub(super) fn md_generation(&self, ctx: &egui::Context) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut h = std::hash::DefaultHasher::new();
        self.l10n.locale().hash(&mut h);
        fonts_generation(ctx).hash(&mut h);
        h.finish()
    }

    /// Show the preview's images from `dir` (for this session).
    pub(super) fn allow_images(&mut self, dir: std::path::PathBuf) {
        self.allowed_image_dirs.push(dir);
        self.md_layout
            .values_mut()
            .for_each(preview::Layout::forget_images);
    }

    /// Ask about the address at the primary caret of the text (#1194).
    pub(super) fn open_link_at_caret(&mut self) {
        let id = self.ws.active().id;
        self.active_view(id).end_column_mode();
        let editor = self.editor();
        let head = editor.selections().primary().head;
        match text3_core::address::address_at(editor.document().rope(), head, true) {
            Some(url) => self.follow_link(&url),
            None => self.status = Some((self.t("open-link-none", &[]), false)),
        }
    }

    /// Act on a link clicked in the preview. Web links need confirmation;
    /// local files open in a tab; anchors scroll; everything else is refused.
    pub(super) fn follow_link(&mut self, url: &str) {
        use text3_markdown::LinkKind;
        match text3_markdown::classify_link(url) {
            // The question holds the address as parsed, never as written.
            LinkKind::External => match text3_markdown::external_address(url) {
                Some(link) => self.dialog = Some(Dialog::OpenLink(link.address)),
                None => self.status = Some((self.t("link-blocked", &[]), true)),
            },
            LinkKind::Anchor => {
                let id = self.ws.active().id;
                self.md_anchor
                    .insert(id, url.trim().trim_start_matches('#').to_owned());
            }
            LinkKind::Relative => {
                let target = url
                    .split(['#', '?'])
                    .next()
                    .unwrap_or("")
                    .replace("%20", " ");
                let base = self
                    .editor()
                    .file()
                    .and_then(|f| f.path.parent().map(std::path::Path::to_path_buf));
                match base.map(|b| b.join(&target)).filter(|p| p.is_file()) {
                    Some(path) => self.open(&path),
                    None => {
                        let msg = self.t("link-not-found", &[("target", target.into())]);
                        self.status = Some((msg, true));
                    }
                }
            }
            LinkKind::Blocked => self.status = Some((self.t("link-blocked", &[]), true)),
        }
    }
}
