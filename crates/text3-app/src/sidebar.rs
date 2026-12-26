//! The folder sidebar (roadmap: folder sidebar): the project folder's
//! files as a tree at the far left. Hidden by default; nothing is listed
//! until it is shown (G2). One keyboard stop (F6 region) with arrow-key
//! navigation and type-ahead, an AccessKit tree, single-click opening.

use std::path::{Path, PathBuf};

use eframe::egui;
use text3_app::foldertree::{RowKind, Tree};

use crate::barwidgets as bw;
use crate::theme;

/// Show the Loading row only for listings slower than this (seconds).
const LOADING_AFTER: f64 = 0.3;
/// Type-ahead starts over after this long without typing (seconds).
const TYPEAHEAD_RESET: f64 = 1.0;

/// What the user asked for this frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SidebarEvent {
    Open(PathBuf),
    OpenInOtherPane(PathBuf),
    CopyPath(PathBuf),
    Reveal(PathBuf),
    OpenFolder,
    Close,
    /// Escape: back to the editor, the sidebar stays.
    Leave,
    /// Enter in the name field of a rename or move (`input` is a name, or a
    /// path from the project folder). The shell answers with
    /// [`Sidebar::finish`] or [`Sidebar::fail`].
    Rename {
        from: PathBuf,
        input: String,
    },
    /// Enter in the name field of a new file or folder in `dir`.
    Create {
        dir: PathBuf,
        folder: bool,
        input: String,
    },
    /// Move to the system trash (the Delete key or the menu); the shell
    /// asks first for a folder.
    Trash {
        path: PathBuf,
        dir: bool,
    },
}

/// What the name field is for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EditKind {
    /// Rename or move this item.
    Rename(PathBuf),
    /// A new file or folder in `dir`, its row after the row of `after`
    /// (`deeper`: one level in, for a folder; none: at the top).
    New {
        dir: PathBuf,
        folder: bool,
        after: Option<PathBuf>,
        deeper: bool,
    },
}

/// The inline name field (#928): one at a time.
#[derive(Debug)]
pub struct NameEdit {
    pub kind: EditKind,
    pub text: String,
    /// Shown under the field, in the error colour, until the text changes.
    pub error: Option<String>,
    /// Characters to select when the field appears (a file's name without
    /// its extension).
    select: usize,
    fresh: bool,
    focus: bool,
}

/// A name field asked for by a menu entry, opened once the rows are drawn.
enum Begin {
    New(Option<(PathBuf, bool)>, bool),
    Rename(PathBuf, bool),
}

/// `text` as one line of at most `avail` points: when it is wider, the
/// middle is left out ("long na…name.txt"), keeping the start and the
/// extension. A leading folder mark stays whole.
fn fit_middle(
    ui: &egui::Ui,
    text: &str,
    color: egui::Color32,
    avail: f32,
) -> std::sync::Arc<egui::Galley> {
    let font = egui::TextStyle::Body.resolve(ui.style());
    let lay = |t: String| ui.painter().layout_no_wrap(t, font.clone(), color);
    let whole = lay(text.to_owned());
    if whole.size().x <= avail {
        return whole;
    }
    let mark_len = text.len() - text.trim_start_matches(['▾', '▸', ' ']).len();
    let (mark, name) = text.split_at(mark_len);
    let chars: Vec<char> = name.chars().collect();
    let build = |keep: usize| -> String {
        let (head, tail) = (keep - keep / 2, keep / 2);
        let mut t = String::from(mark);
        t.extend(&chars[..head]);
        t.push('…');
        t.extend(&chars[chars.len() - tail..]);
        t
    };
    let (mut lo, mut hi) = (1usize, chars.len().saturating_sub(1));
    while lo < hi {
        let mid = (lo + hi).div_ceil(2);
        if lay(build(mid)).size().x <= avail {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    lay(build(lo.min(chars.len())))
}

/// What the field did this frame.
enum FieldOut {
    Commit,
    Cancel,
}

/// Localized strings for one frame.
pub struct Labels<'a> {
    pub name: String,
    pub open_folder: String,
    pub refresh: String,
    pub close: String,
    pub empty_title: String,
    pub empty_body: String,
    pub loading: String,
    pub more: &'a dyn Fn(usize) -> String,
    pub failed: &'a dyn Fn(&str) -> String,
    pub open: String,
    pub open_other_pane: String,
    pub copy_path: String,
    pub reveal: String,
    pub new_file: String,
    pub new_folder: String,
    pub rename: String,
    pub trash: String,
    /// The name field's accessible name.
    pub name_field: String,
    /// Shown instead of the tree when the folder may not be read (store
    /// build without access).
    pub no_access: Option<String>,
}

/// The tree's own widget id (the region's keyboard stop).
pub fn tree_id() -> egui::Id {
    egui::Id::unique("text3-sidebar-tree")
}

#[derive(Debug, Default)]
pub struct Sidebar {
    pub tree: Tree,
    typeahead: (String, f64),
    /// Scroll the selected row into view on the next frame.
    pub scroll: bool,
    /// Give the tree keyboard focus on the next frame.
    pub focus: bool,
    /// The name field of a rename or a new item, while one is open.
    pub edit: Option<NameEdit>,
}

impl Sidebar {
    /// Turn the row of `path` into a name field (F2, Rename): the name
    /// without its extension is selected.
    pub fn begin_rename(&mut self, path: &Path, dir: bool) {
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let stem = if dir {
            name.chars().count()
        } else {
            match name.rfind('.') {
                Some(i) if i > 0 => name[..i].chars().count(),
                _ => name.chars().count(),
            }
        };
        self.edit = Some(NameEdit {
            kind: EditKind::Rename(path.to_owned()),
            text: name,
            error: None,
            select: stem,
            fresh: true,
            focus: true,
        });
    }

    /// An empty name field for a new file or folder: inside `at` when it
    /// is a folder, beside it when it is a file, at the top of the project
    /// folder for none.
    pub fn begin_new(&mut self, at: Option<(&Path, bool)>, folder: bool) {
        let Some(root) = self.tree.root.clone() else {
            return;
        };
        let (dir, after, deeper) = match at {
            Some((p, true)) => {
                self.tree.expanded.insert(p.to_owned());
                (p.to_owned(), Some(p.to_owned()), true)
            }
            Some((p, false)) => (
                p.parent().map_or(root, Path::to_path_buf),
                Some(p.to_owned()),
                false,
            ),
            None => (root, None, false),
        };
        self.edit = Some(NameEdit {
            kind: EditKind::New {
                dir,
                folder,
                after,
                deeper,
            },
            text: String::new(),
            error: None,
            select: 0,
            fresh: true,
            focus: true,
        });
        self.scroll = true;
    }

    /// The operation behind the field failed: keep the field, say why.
    pub fn fail(&mut self, message: String) {
        if let Some(e) = &mut self.edit {
            e.error = Some(message);
            e.focus = true;
        }
    }

    /// The operation succeeded (or was cancelled): close the field and
    /// give the focus back to the tree.
    pub fn finish(&mut self) {
        self.edit = None;
        self.focus = true;
    }

    /// List what the visible rows need and collect finished listings.
    fn update_listings(&mut self, ctx: &egui::Context) {
        if self.tree.poll() {
            ctx.request_repaint();
        }
        let now = ctx.input(|i| i.time);
        for dir in self.tree.wanted() {
            let wake = ctx.clone();
            self.tree.request(&dir, now, move || wake.request_repaint());
        }
        if self
            .tree
            .dirs
            .values()
            .any(|d| matches!(d, text3_app::foldertree::Dir::Loading { .. }))
        {
            // The Loading row appears after LOADING_AFTER.
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }
    }

    /// Draw the panel's content. `active` is the active tab's file.
    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        labels: &Labels<'_>,
        active: Option<&Path>,
    ) -> Option<SidebarEvent> {
        let p = theme::palette(ui.ctx());
        let mut event = None;
        let folder = self
            .tree
            .root
            .as_ref()
            .and_then(|r| r.file_name())
            .map(|n| n.to_string_lossy().into_owned());
        bw::toolbar(ui, |ui| {
            ui.horizontal(|ui| {
                if let Some(name) = &folder {
                    let full = self
                        .tree
                        .root
                        .as_ref()
                        .map(|r| r.display().to_string())
                        .unwrap_or_default();
                    ui.add(egui::Label::new(egui::RichText::new(name).strong()).truncate())
                        .on_hover_text(full);
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if bw::close_button(ui, &labels.close, None).clicked() {
                        event = Some(SidebarEvent::Close);
                    }
                    if self.tree.root.is_some()
                        && bw::glyph_button(ui, "🔄", &labels.refresh, None).clicked()
                    {
                        self.tree.refresh();
                    }
                    if bw::glyph_button(ui, "📁", &labels.open_folder, None).clicked() {
                        event = Some(SidebarEvent::OpenFolder);
                    }
                });
            });
        });
        let body = egui::Frame::NONE.inner_margin(egui::Margin::same(8));
        if self.tree.root.is_none() || labels.no_access.is_some() {
            body.show(ui, |ui| {
                if let Some(msg) = &labels.no_access {
                    ui.add(egui::Label::new(egui::RichText::new(msg).color(p.muted)).wrap());
                } else {
                    ui.strong(&labels.empty_title);
                    ui.add(
                        egui::Label::new(egui::RichText::new(&labels.empty_body).color(p.muted))
                            .wrap(),
                    );
                }
                ui.add_space(6.0);
                if ui.button(&labels.open_folder).clicked() {
                    event = Some(SidebarEvent::OpenFolder);
                }
            });
            return event;
        }
        self.update_listings(ui.ctx());
        let now = ui.input(|i| i.time);
        let rows = self.tree.rows(now, LOADING_AFTER);
        let id = tree_id();
        let area = ui.available_rect_before_wrap();
        let focus = ui.interact(area, id, egui::Sense::focusable_noninteractive());
        // The selected row carries the focus ring, not the whole list.
        crate::theme::focus_ring_at(ui.ctx(), id, crate::theme::RingAt::None);
        let name = labels.name.clone();
        ui.ctx().accesskit_node_builder(id, |n| {
            n.set_role(egui::accesskit::Role::Tree);
            n.set_label(name);
        });
        if std::mem::take(&mut self.focus) {
            focus.request_focus();
        }
        // The entries, for the keys; the selection is a path.
        let entries: Vec<(usize, usize)> = rows
            .iter()
            .enumerate()
            .filter(|(_, r)| r.entry().is_some())
            .map(|(k, r)| (k, r.level))
            .collect();
        let at = self.tree.selected.as_ref().and_then(|s| {
            entries
                .iter()
                .position(|(k, _)| rows[*k].entry().map(|e| &e.path) == Some(s))
        });
        let mut menu_key = false;
        if focus.has_focus() {
            ui.memory_mut(|m| {
                m.set_focus_lock_filter(
                    id,
                    egui::EventFilter {
                        tab: false,
                        horizontal_arrows: true,
                        vertical_arrows: true,
                        escape: true,
                    },
                );
            });
            if at.is_none() && !entries.is_empty() {
                self.select_row(&rows, entries[0].0);
            }
            event = event.or_else(|| self.keys(ui, &rows, &entries, at, &mut menu_key));
        }
        let selected_now = self.tree.selected.clone();
        let mut selected_node = None;
        let mut field_out = None;
        // Opened by a menu entry or key this frame, applied after the rows.
        let mut begin: Option<Begin> = None;
        ui.scope_builder(egui::UiBuilder::new().accessibility_parent(id), |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink(false)
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    if matches!(
                        self.edit.as_ref().map(|e| &e.kind),
                        Some(EditKind::New { after: None, .. })
                    ) {
                        field_out = self.new_row(ui, labels, 1).or(field_out.take());
                    }
                    for (k, row) in rows.iter().enumerate() {
                        let indent = 4.0 + 14.0 * (row.level - 1) as f32;
                        let row_id = id.with(("row", k));
                        let (text, color, entry) = match &row.kind {
                            RowKind::Entry(e) => {
                                let mark = if e.dir {
                                    if self.tree.expanded.contains(&e.path) {
                                        "▾ "
                                    } else {
                                        "▸ "
                                    }
                                } else {
                                    "   "
                                };
                                (format!("{mark}{}", e.name), p.text, Some(e))
                            }
                            RowKind::Loading => (labels.loading.clone(), p.muted, None),
                            RowKind::More(n) => ((labels.more)(*n), p.muted, None),
                            RowKind::Failed(e) => ((labels.failed)(e), p.error, None),
                        };
                        let h = ui.spacing().interact_size.y;
                        let (rect, _) = ui.allocate_exact_size(
                            egui::vec2(ui.available_width(), h),
                            egui::Sense::hover(),
                        );
                        if let Some(e) = entry
                            && matches!(
                                self.edit.as_ref().map(|e| &e.kind),
                                Some(EditKind::Rename(p)) if *p == e.path
                            )
                        {
                            let o = self.field_in(ui, rect, indent, labels);
                            field_out = o.or(field_out.take());
                            self.error_row(ui, indent);
                            continue;
                        }
                        let is_sel = entry.is_some_and(|e| selected_now.as_ref() == Some(&e.path));
                        let is_active = entry.is_some_and(|e| Some(e.path.as_path()) == active);
                        if is_sel || is_active {
                            ui.painter()
                                .rect_filled(rect, 2.0, p.accent.gamma_multiply(0.25));
                        }
                        if is_sel {
                            crate::theme::own_focus_ring(ui, id, rect);
                        }
                        let galley =
                            fit_middle(ui, &text, color, rect.right() - rect.left() - indent - 4.0);
                        ui.painter().galley(
                            egui::pos2(
                                rect.left() + indent,
                                rect.center().y - galley.size().y / 2.0,
                            ),
                            galley,
                            color,
                        );
                        let resp = ui.interact(
                            rect,
                            row_id,
                            if entry.is_some() {
                                egui::Sense::click()
                            } else {
                                egui::Sense::hover()
                            },
                        );
                        let level = row.level;
                        let expanded = entry
                            .filter(|e| e.dir)
                            .map(|e| self.tree.expanded.contains(&e.path));
                        let label = match &row.kind {
                            RowKind::Entry(e) => e.name.clone(),
                            _ => text.trim().to_owned(),
                        };
                        ui.ctx().accesskit_node_builder(row_id, |n| {
                            n.set_role(if entry.is_some() {
                                egui::accesskit::Role::TreeItem
                            } else {
                                egui::accesskit::Role::Label
                            });
                            n.set_label(label);
                            n.set_level(level);
                            if let Some(open) = expanded {
                                n.set_expanded(open);
                            }
                            if entry.is_some() {
                                n.set_selected(is_sel);
                            }
                        });
                        if matches!(row.kind, RowKind::Loading) {
                            crate::structured::announce(ui, row_id);
                        }
                        if is_sel {
                            selected_node = Some(row_id);
                            if std::mem::take(&mut self.scroll) {
                                ui.scroll_to_rect(rect, None);
                            }
                        }
                        let Some(e) = entry else { continue };
                        if resp.clicked() {
                            self.tree.selected = Some(e.path.clone());
                            ui.memory_mut(|m| m.request_focus(id));
                            if e.dir {
                                self.toggle(&e.path);
                            } else {
                                event = Some(SidebarEvent::Open(e.path.clone()));
                            }
                        }
                        let path = e.path.clone();
                        let is_dir = e.dir;
                        crate::structured::item_menu(&resp, is_sel && menu_key, id, |ui, first| {
                            if !is_dir {
                                if crate::structured::menu_entry(ui, &labels.open, first) {
                                    event = Some(SidebarEvent::Open(path.clone()));
                                    ui.close();
                                }
                                if crate::structured::menu_entry(ui, &labels.open_other_pane, first)
                                {
                                    event = Some(SidebarEvent::OpenInOtherPane(path.clone()));
                                    ui.close();
                                }
                                ui.separator();
                            }
                            if crate::structured::menu_entry(ui, &labels.copy_path, first) {
                                event = Some(SidebarEvent::CopyPath(path.clone()));
                                ui.close();
                            }
                            if crate::structured::menu_entry(ui, &labels.reveal, first) {
                                event = Some(SidebarEvent::Reveal(path.clone()));
                                ui.close();
                            }
                            ui.separator();
                            if crate::structured::menu_entry(ui, &labels.new_file, first) {
                                begin = Some(Begin::New(Some((path.clone(), is_dir)), false));
                                ui.close();
                            }
                            if crate::structured::menu_entry(ui, &labels.new_folder, first) {
                                begin = Some(Begin::New(Some((path.clone(), is_dir)), true));
                                ui.close();
                            }
                            if crate::structured::menu_entry(ui, &labels.rename, first) {
                                begin = Some(Begin::Rename(path.clone(), is_dir));
                                ui.close();
                            }
                            if crate::structured::menu_entry(ui, &labels.trash, first) {
                                event = Some(SidebarEvent::Trash {
                                    path: path.clone(),
                                    dir: is_dir,
                                });
                                ui.close();
                            }
                        });
                        if let Some(EditKind::New {
                            after: Some(a),
                            deeper,
                            ..
                        }) = self.edit.as_ref().map(|e| &e.kind)
                            && *a == e.path
                        {
                            let level = row.level + usize::from(*deeper);
                            field_out = self.new_row(ui, labels, level).or(field_out.take());
                        }
                    }
                    // The empty space under the rows: New File and New
                    // Folder at the top of the project folder.
                    let rest = ui.available_rect_before_wrap();
                    if rest.height() > 4.0 {
                        let resp = ui.interact(rest, id.with("empty"), egui::Sense::click());
                        crate::structured::item_menu(&resp, false, id, |ui, first| {
                            if crate::structured::menu_entry(ui, &labels.new_file, first) {
                                begin = Some(Begin::New(None, false));
                                ui.close();
                            }
                            if crate::structured::menu_entry(ui, &labels.new_folder, first) {
                                begin = Some(Begin::New(None, true));
                                ui.close();
                            }
                        });
                    }
                });
        });
        match begin {
            Some(Begin::New(at, folder)) => {
                self.begin_new(at.as_ref().map(|(p, d)| (p.as_path(), *d)), folder);
            }
            Some(Begin::Rename(path, dir)) => self.begin_rename(&path, dir),
            None => {}
        }
        match field_out {
            Some(FieldOut::Cancel) => self.finish(),
            Some(FieldOut::Commit) => {
                if let Some(e) = &mut self.edit {
                    e.error = None;
                    let input = e.text.clone();
                    match &e.kind {
                        // An empty new name is a cancel.
                        EditKind::New { .. } if input.trim().is_empty() => self.finish(),
                        EditKind::New { dir, folder, .. } => {
                            event = Some(SidebarEvent::Create {
                                dir: dir.clone(),
                                folder: *folder,
                                input,
                            });
                        }
                        EditKind::Rename(from) => {
                            event = Some(SidebarEvent::Rename {
                                from: from.clone(),
                                input,
                            });
                        }
                    }
                }
            }
            None => {}
        }
        if let Some(node) = selected_node
            && ui.ctx().has_accesskit_node(node)
        {
            ui.ctx()
                .accesskit_node_builder(id, |n| n.set_active_descendant(node.accesskit_id()));
        }
        event
    }

    /// The row of a new item's name field, at `level`.
    fn new_row(
        &mut self,
        ui: &mut egui::Ui,
        labels: &Labels<'_>,
        level: usize,
    ) -> Option<FieldOut> {
        let indent = 4.0 + 14.0 * (level - 1) as f32;
        let h = ui.spacing().interact_size.y;
        let (rect, _) =
            ui.allocate_exact_size(egui::vec2(ui.available_width(), h), egui::Sense::hover());
        let out = self.field_in(ui, rect, indent, labels);
        self.error_row(ui, indent);
        out
    }

    /// The name field in `rect`, indented. Enter commits; Escape, Tab or a
    /// click elsewhere cancel (nothing is applied by leaving the field).
    fn field_in(
        &mut self,
        ui: &mut egui::Ui,
        rect: egui::Rect,
        indent: f32,
        labels: &Labels<'_>,
    ) -> Option<FieldOut> {
        let edit = self.edit.as_mut()?;
        let field_id = tree_id().with("name-field");
        if std::mem::take(&mut edit.fresh) {
            let mut state = egui::text_edit::TextEditState::default();
            state
                .cursor
                .set_char_range(Some(egui::text::CCursorRange::two(
                    egui::text::CCursor::new(0),
                    egui::text::CCursor::new(edit.select),
                )));
            state.store(ui.ctx(), field_id);
        }
        let area = egui::Rect::from_min_max(
            egui::pos2(rect.left() + indent, rect.top()),
            egui::pos2(rect.right() - 2.0, rect.bottom()),
        );
        let resp = ui
            .put(
                area,
                egui::TextEdit::singleline(&mut edit.text)
                    .id(field_id)
                    .desired_width(area.width())
                    .margin(egui::Margin::symmetric(3, 0)),
            )
            .accessible_name(labels.name_field.clone());
        crate::theme::focus_ring_at(ui.ctx(), resp.id, crate::theme::RingAt::Inside);
        if resp.changed() {
            edit.error = None;
        }
        if std::mem::take(&mut edit.focus) {
            resp.request_focus();
            return None;
        }
        if resp.lost_focus() {
            let enter = ui.input(|i| i.key_pressed(egui::Key::Enter));
            return Some(if enter {
                FieldOut::Commit
            } else {
                FieldOut::Cancel
            });
        }
        None
    }

    /// Why the field's text was refused, under the field: text and a
    /// mark, in the error colour, read out when it appears.
    fn error_row(&self, ui: &mut egui::Ui, indent: f32) {
        let Some(msg) = self.edit.as_ref().and_then(|e| e.error.as_ref()) else {
            return;
        };
        let p = theme::palette(ui.ctx());
        ui.horizontal_wrapped(|ui| {
            ui.add_space(indent);
            let r = ui.add(
                egui::Label::new(egui::RichText::new(format!("⚠ {msg}")).color(p.error)).wrap(),
            );
            crate::structured::announce(ui, r.id);
        });
    }

    fn toggle(&mut self, dir: &Path) {
        if !self.tree.expanded.remove(dir) {
            self.tree.expanded.insert(dir.to_owned());
        }
    }

    fn select_row(&mut self, rows: &[text3_app::foldertree::Row], k: usize) {
        if let Some(e) = rows.get(k).and_then(|r| r.entry()) {
            self.tree.selected = Some(e.path.clone());
            self.scroll = true;
        }
    }

    /// Keys while the tree has focus. `entries` are (row index, level) of
    /// the entry rows; `at` the selected one among them.
    fn keys(
        &mut self,
        ui: &egui::Ui,
        rows: &[text3_app::foldertree::Row],
        entries: &[(usize, usize)],
        at: Option<usize>,
        menu_key: &mut bool,
    ) -> Option<SidebarEvent> {
        use egui::{Key, Modifiers as M};
        let pressed = |k| ui.input_mut(|i| i.consume_key(M::NONE, k));
        if pressed(Key::Escape) {
            return Some(SidebarEvent::Leave);
        }
        if crate::structured::menu_key_pressed(ui) {
            *menu_key = true;
            return None;
        }
        let at = at?;
        let (row, level) = entries[at];
        let entry = rows[row].entry()?.clone();
        let goto = |s: &mut Self, j: usize| s.select_row(rows, entries[j].0);
        if pressed(Key::ArrowDown) && at + 1 < entries.len() {
            goto(self, at + 1);
        } else if pressed(Key::ArrowUp) && at > 0 {
            goto(self, at - 1);
        } else if pressed(Key::Home) {
            goto(self, 0);
        } else if pressed(Key::End) {
            goto(self, entries.len() - 1);
        } else if pressed(Key::ArrowRight) {
            if entry.dir {
                if !self.tree.expanded.contains(&entry.path) {
                    self.tree.expanded.insert(entry.path.clone());
                } else if entries.get(at + 1).is_some_and(|(_, l)| *l > level) {
                    goto(self, at + 1);
                }
            }
        } else if pressed(Key::ArrowLeft) {
            if entry.dir && self.tree.expanded.contains(&entry.path) {
                self.tree.expanded.remove(&entry.path);
            } else if let Some(j) = (0..at).rev().find(|&j| entries[j].1 < level) {
                goto(self, j);
            }
        } else if pressed(Key::F2) {
            self.begin_rename(&entry.path, entry.dir);
        } else if pressed(Key::Delete)
            || ui.input_mut(|i| i.consume_key(M::COMMAND, Key::Backspace))
        {
            return Some(SidebarEvent::Trash {
                path: entry.path,
                dir: entry.dir,
            });
        } else if pressed(Key::Enter) {
            if entry.dir {
                self.toggle(&entry.path);
            } else {
                return Some(SidebarEvent::Open(entry.path));
            }
        } else {
            self.type_ahead(ui, rows, entries, at);
        }
        None
    }

    /// Letters typed while the tree has focus select the next visible row
    /// starting with them; the prefix starts over after a pause.
    fn type_ahead(
        &mut self,
        ui: &egui::Ui,
        rows: &[text3_app::foldertree::Row],
        entries: &[(usize, usize)],
        at: usize,
    ) {
        let typed: String = ui.input_mut(|i| {
            let mut t = String::new();
            i.events.retain(|e| match e {
                egui::Event::Text(s) => {
                    t.push_str(s);
                    false
                }
                _ => true,
            });
            t
        });
        if typed.is_empty() {
            return;
        }
        let now = ui.input(|i| i.time);
        if now - self.typeahead.1 > TYPEAHEAD_RESET {
            self.typeahead.0.clear();
        }
        self.typeahead.0.push_str(&typed.to_lowercase());
        self.typeahead.1 = now;
        let prefix = self.typeahead.0.clone();
        // A single repeated letter steps through the rows starting with it.
        let start = if prefix.chars().count() == 1 {
            at + 1
        } else {
            at
        };
        let n = entries.len();
        let found = (0..n).map(|d| (start + d) % n).find(|&j| {
            rows[entries[j].0]
                .entry()
                .is_some_and(|e| e.name.to_lowercase().starts_with(&prefix))
        });
        if let Some(j) = found {
            self.select_row(rows, entries[j].0);
        }
    }
}
