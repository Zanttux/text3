//! Settings › Extensions (#945, ADR 0007): the installed packages, on or
//! off, and Remove. The folder is read and hashed on the background thread
//! of `extension_packages` when the page opens. A package that is off
//! keeps its files; nothing in it is used but its manifest.

use text3_app::settings::ExtensionsOff;

use super::extension_install::{grouped, package_text};
use super::settings_ui::{detail_text_at, reveal, setting_check};
use super::*;

/// Folders that are no package, and errors of one package, shown at most.
const MAX_BROKEN: usize = 32;
const MAX_ERRORS: usize = 8;

/// One row, ready to draw.
struct Row {
    id: String,
    name: String,
    /// `false`: a folder that is no package, without a check box.
    package: bool,
    lines: Vec<String>,
    errors: Vec<String>,
    /// The Remove button's name for a screen reader, when it has one.
    remove: Option<String>,
}

pub(super) struct View {
    rows: Vec<Row>,
    /// Folders left out of `rows`.
    more: Option<String>,
    /// Read, and nothing is there.
    empty: bool,
    /// An install is running: Install and Remove wait.
    busy: bool,
    /// There is a settings folder to install to.
    folder: bool,
}

pub(super) enum Event {
    /// Choose a folder (or a file) to install.
    Install(bool),
    OpenFolder,
    /// Ask before the package with this id and name is removed.
    Remove(String, String),
}

/// Draw the page. The switches change `off`; the rest is returned.
pub(super) fn show(
    ui: &mut egui::Ui,
    view: &View,
    off: &mut ExtensionsOff,
    focus: &mut Option<Option<String>>,
    l: &dyn Fn(&str) -> String,
) -> Option<Event> {
    let mut event = None;
    let p = theme::palette(ui.ctx());
    let indent = ui.spacing().icon_width + ui.spacing().icon_spacing;
    // egui takes no focus below a modal, so not before the dialog is gone.
    let target = if ui.memory(|m| m.top_modal_layer().is_none()) {
        focus.take()
    } else {
        None
    };
    ui.spacing_mut().item_spacing.y = 6.0;
    if view.rows.iter().any(|r| r.package) {
        let mut on = !off.all;
        setting_check(ui, &mut on, l("extensions-use"));
        off.all = !on;
    }
    ui.horizontal_wrapped(|ui| {
        for (k, id) in [
            "extensions-install-folder",
            "extensions-install-file",
            "extensions-open-folder",
        ]
        .into_iter()
        .enumerate()
        {
            let on = view.folder && (k == 2 || !view.busy);
            let r = ui.add_enabled(on, egui::Button::new(l(id)));
            reveal(&r);
            if k == 0 && target == Some(None) {
                r.request_focus();
            }
            if r.clicked() {
                event = Some(match k {
                    0 => Event::Install(true),
                    1 => Event::Install(false),
                    _ => Event::OpenFolder,
                });
            }
        }
    });
    if view.empty {
        detail_text_at(ui, &l("extensions-none"), p.muted, 0.0);
    }
    for row in &view.rows {
        ui.separator();
        // Ids of the row's own: a removed row above does not change them.
        let own = egui::UiBuilder::new().scope_id(egui::Id::unique(("text3-extension", &row.id)));
        ui.scope_builder(own, |ui| {
            let here = target
                .as_ref()
                .is_some_and(|t| t.as_deref() == Some(&*row.id));
            let mut focused = false;
            let check = if row.package {
                let was = !off.ids.contains(&row.id);
                let mut on = was;
                let r = ui
                    .add_enabled_ui(!off.all, |ui| setting_check(ui, &mut on, row.name.clone()))
                    .inner;
                if on && !was {
                    off.ids.remove(&row.id);
                } else if was && !on {
                    // Ids of packages long gone do not pile up.
                    off.ids.retain(|id| view.rows.iter().any(|r| r.id == *id));
                    off.ids.insert(row.id.clone());
                }
                if here && !off.all {
                    r.request_focus();
                    focused = true;
                }
                Some(r)
            } else {
                detail_text_at(ui, &row.name, ui.visuals().text_color(), 0.0);
                None
            };
            let indent = if row.package { indent } else { 0.0 };
            for line in &row.lines {
                detail_text_at(ui, line, p.muted, indent);
            }
            for line in &row.errors {
                detail_text_at(ui, line, p.warning, indent);
            }
            let about = [&row.lines[..], &row.errors[..]].concat().join("\n");
            if let Some(r) = check {
                ui.ctx()
                    .accesskit_node_builder(r.id, |n| n.set_description(about.clone()));
            }
            if let Some(name) = &row.remove {
                ui.horizontal(|ui| {
                    ui.add_space(indent);
                    let button = egui::Button::new(l("extension-remove"));
                    let r = ui.add_enabled(!view.busy, button);
                    reveal(&r);
                    ui.ctx().accesskit_node_builder(r.id, |n| {
                        n.set_label(name.clone());
                        if !row.package {
                            n.set_description(about.clone());
                        }
                    });
                    if here && !focused {
                        r.request_focus();
                    }
                    if r.clicked() {
                        event = Some(Event::Remove(row.id.clone(), row.name.clone()));
                    }
                });
            }
        });
    }
    if let Some(more) = &view.more {
        detail_text_at(ui, more, p.warning, 0.0);
    }
    event
}

impl Shell {
    /// The page is shown this frame (or not): read the folder, with the
    /// hashes, when it is shown anew.
    pub(super) fn extension_page_shown(&mut self, shown: bool) {
        let anew = shown && !self.ext.page;
        self.ext.page = shown;
        if anew {
            self.ext.focus = None;
            if self
                .settings_dir
                .as_deref()
                .is_some_and(crate::extensions::exists)
            {
                self.read_extensions(true);
            } else {
                self.refresh_extensions();
            }
        }
    }

    /// Packages were installed, removed or turned on or off: languages,
    /// themes and the recipe list.
    pub(super) fn extensions_changed(&mut self) {
        self.read_extensions(true);
        self.recipe_list = None;
        self.recipe_listing = None;
        self.ctx.request_repaint();
    }

    pub(super) fn extension_view(&self) -> View {
        let ext = &self.ext;
        let more = |n: usize| self.t("extension-error-more", &[("count", (n as i64).into())]);
        let errors = |id: &str| {
            let all = || ext.errors.iter().chain(&ext.clashes);
            let of = || all().filter(|e| e.package == id);
            let mut lines: Vec<String> = of()
                .take(MAX_ERRORS)
                .map(|e| self.extension_reason(&e.reason))
                .collect();
            let rest = of().count().saturating_sub(MAX_ERRORS);
            if rest > 0 {
                lines.push(more(rest));
            }
            lines
        };
        let remove =
            |name: &str| self.t("extension-remove-name", &[("name", name.to_owned().into())]);
        let names: Vec<String> = ext
            .packages
            .iter()
            .map(|p| package_text(&p.manifest.name))
            .collect();
        let mut rows = Vec::new();
        for (p, name) in ext.packages.iter().zip(&names) {
            // Two of one name are told apart by the folder's.
            let twice = names.iter().filter(|n| *n == name).count() > 1;
            let name = if twice {
                format!("{name} ({})", p.id)
            } else {
                name.clone()
            };
            let version = package_text(&p.manifest.version);
            let mut first = self.t("extension-install-version", &[("version", version.into())]);
            let author = package_text(&p.manifest.author);
            if !author.is_empty() {
                first.push_str(" · ");
                first.push_str(&self.t("extension-install-author", &[("author", author.into())]));
            }
            let mut lines = vec![first];
            let [languages, themes, recipes] = p.counts.map(|n| (n as i64).into());
            lines.push(self.t(
                "extension-install-contents",
                &[
                    ("languages", languages),
                    ("themes", themes),
                    ("recipes", recipes),
                ],
            ));
            lines.extend(self.code_lines(&p.manifest).into_iter().flatten());
            if let Some(hash) = &p.hash {
                let label = self.t("extension-install-hash", &[]);
                lines.push(match hash {
                    Some(hash) => format!("{label} {}", grouped(hash)),
                    None => format!("{label}: {}", self.t("extension-error-read", &[])),
                });
            }
            rows.push(Row {
                id: p.id.clone(),
                package: true,
                lines,
                errors: errors(&p.id),
                remove: Some(remove(&name)),
                name,
            });
        }
        for b in ext.broken.iter().take(MAX_BROKEN) {
            let name = package_text(&b.package);
            rows.push(Row {
                id: b.package.clone(),
                package: false,
                lines: Vec::new(),
                errors: errors(&b.package)
                    .into_iter()
                    .map(|reason| self.t("extension-not-loaded", &[("reason", reason.into())]))
                    .collect(),
                remove: b.removable.then(|| remove(&name)),
                name,
            });
        }
        let left = ext.broken.len().saturating_sub(MAX_BROKEN);
        View {
            empty: rows.is_empty() && !ext.is_loading(),
            more: (left > 0).then(|| more(left)),
            rows,
            busy: self.install.is_some(),
            folder: self.settings_dir.is_some(),
        }
    }

    pub(super) fn extension_page_event(&mut self, event: Event) {
        match event {
            Event::Install(folder) => self.choose_extension(folder),
            Event::OpenFolder => {
                if let Some(dir) = self.extensions_dir() {
                    self.open_settings_folder(&dir, "extensions-folder-failed");
                }
            }
            Event::Remove(id, name) => {
                let count = self
                    .extensions_dir()
                    .and_then(|d| text3_app::extinstall::folder_of(&d, &id))
                    .map_or(0, |p| text3_app::fileops::count_items(&p, 100_000));
                self.dialog = Some(Dialog::RemoveExtension { id, name, count });
                self.ctx.request_repaint();
            }
        }
    }

    /// Move to Trash was chosen for the package `id`.
    pub(super) fn remove_extension(&mut self, id: &str, name: &str) {
        let Some(config) = self.settings_dir.clone() else {
            return;
        };
        let bin = self.bin_name();
        match text3_app::extinstall::remove(&config, id, self.trash) {
            Ok(()) => {
                // Rows with something that takes the keyboard.
                let broken = self.ext.broken.iter().take(MAX_BROKEN);
                let ids: Vec<&String> = self
                    .ext
                    .packages
                    .iter()
                    .map(|p| &p.id)
                    .chain(broken.filter(|b| b.removable).map(|b| &b.package))
                    .collect();
                // The row after it, else the one before, else Install.
                let at = ids.iter().position(|i| *i == id);
                let next = at.and_then(|k| ids.get(k + 1).or_else(|| ids.get(k.checked_sub(1)?)));
                self.ext.focus = Some(next.map(|i| (*i).clone()));
                self.ext.packages.retain(|p| p.id != id);
                #[cfg(feature = "extension-code")]
                self.forget_strikes(id);
                self.ext.broken.retain(|b| b.package != id);
                if self.settings.extensions_off.ids.remove(id) {
                    self.save_settings();
                }
                let line = self.t(
                    "sidebar-trashed",
                    &[("name", name.to_owned().into()), ("bin", bin.into())],
                );
                self.status = Some((line, false));
            }
            Err(e) => {
                use text3_app::extinstall::RemoveError as E;
                let reason = match e {
                    E::NotPackage => self.t("extension-error-changed", &[]),
                    E::Locked => self.t("extension-error-write", &[]),
                    E::Trash(e) => e.to_string(),
                };
                let line = self.t(
                    "sidebar-err-trash",
                    &[
                        ("name", name.to_owned().into()),
                        ("bin", bin.into()),
                        ("reason", reason.into()),
                    ],
                );
                self.dialog = Some(Dialog::Error(line));
            }
        }
        self.extensions_changed();
    }
}

#[cfg(test)]
#[path = "extension_page_tests.rs"]
mod tests;
