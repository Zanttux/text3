//! Recipes in the shell (#956): "Recipe: Name" in the palette, Tools ›
//! Recipes, the run off the UI thread with progress and Cancel, the
//! preview for large results and the status notices. The file format and
//! runner are in `text3_tools::recipe`, the folder and job in
//! `text3_app::recipes`.

use super::*;
use text3_app::editor::RecipeInput;
use text3_app::recipes::{self, Done, Entry as RecipeEntry, Failure, Job, Listing};
use text3_tools::recipe::{RecipeError, RunError, StepFailure};

/// What a palette row runs: a menu command or the n-th listed recipe.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum PaletteCmd {
    Menu(MenuAction),
    Recipe(usize),
}

/// A recipe running: which tab and text it started on.
pub(super) struct Running {
    job: Job,
    tab: TabId,
    name: String,
    input: RecipeInput,
}

#[cfg(test)]
impl Running {
    /// A run of `entry` on the active tab, for tests.
    pub(super) fn for_test(s: &mut Shell, entry: &RecipeEntry) -> Running {
        let input = s.editor().recipe_input().unwrap();
        Running {
            job: Job::start(entry.recipe.clone().unwrap(), Vec::new(), None),
            tab: s.ws.active().id,
            name: entry.name.clone(),
            input,
        }
    }
}

/// A finished run waiting in the preview panel for Apply.
pub(super) struct Pending {
    pub input: RecipeInput,
    pub after: Vec<String>,
    pub name: String,
    pub steps: usize,
}

impl Shell {
    /// The user's recipes folder, read when the palette opens.
    fn recipe_sources(&self) -> Vec<recipes::Source> {
        self.settings_dir
            .iter()
            .map(|dir| recipes::Source {
                label: None,
                dir: recipes::user_dir(dir),
            })
            .collect()
    }

    /// The built-in examples (#1028), unless they are turned off.
    pub(super) fn example_entries(&self) -> Vec<RecipeEntry> {
        if !self.settings.show_example_recipes {
            return Vec::new();
        }
        recipes::EXAMPLES
            .iter()
            .map(|x| x.entry(&self.t(x.name_id, &[])))
            .collect()
    }

    /// A list row's name. A long one is cut first, so the mark of an
    /// example always shows whole.
    pub(super) fn recipe_shown(&self, e: &RecipeEntry) -> String {
        if e.example {
            self.t("recipe-example-label", &[("name", e.short().into())])
        } else {
            e.short()
        }
    }

    /// The recipe list, read now if it was not read since the palette
    /// opened. The files are read on a background thread: until it is
    /// ready (the next frames pick it up) the list holds the examples.
    pub(super) fn recipe_entries(&mut self) -> &[RecipeEntry] {
        if self.recipe_list.is_none() {
            let sources = self.recipe_sources();
            // Package recipes are read with their package.
            self.refresh_extensions();
            self.recipe_listing = Some(Listing::start(sources));
            self.recipe_list = Some(self.example_entries());
        }
        if self.recipe_listing.is_some() {
            // Both reads are done before the list is made, so it never
            // misses a package or shows one as it was.
            let packages_read = !self.ext.is_loading();
            if packages_read
                && let Some(mut list) = self.recipe_listing.as_ref().and_then(Listing::poll)
            {
                for p in &self.ext.packages {
                    list.extend(p.recipes.iter().cloned());
                }
                recipes::sort(&mut list);
                // After the user's and the packages' own.
                let examples = self.example_entries();
                self.palette.keep_tail(examples.len());
                list.extend(examples);
                self.recipe_listing = None;
                self.recipe_list = Some(list);
                self.ctx.request_repaint();
            } else {
                self.ctx
                    .request_repaint_after(std::time::Duration::from_millis(20));
            }
        }
        self.recipe_list.as_deref().unwrap_or_default()
    }

    /// The list is still being read.
    fn recipe_loading(&self) -> bool {
        self.recipe_listing.is_some()
    }

    fn recipe_names(&mut self) -> Vec<String> {
        self.recipe_entries();
        let list = self.recipe_list.as_deref().unwrap_or_default();
        list.iter().map(|e| self.recipe_shown(e)).collect()
    }

    /// "Recipe: Name" rows for the command palette.
    pub(super) fn recipe_palette_entries(&mut self) -> Vec<Entry<PaletteCmd>> {
        let can_run = self.enabled(MenuAction::RunRecipe);
        let names = self.recipe_names();
        names
            .into_iter()
            .enumerate()
            .map(|(i, name)| Entry {
                action: PaletteCmd::Recipe(i),
                label: self.t("recipe-palette-entry", &[("name", name.into())]),
                shortcut: String::new(),
                enabled: can_run,
            })
            .collect()
    }

    /// Tools › Recipes › Run Recipe…: the same list on its own.
    pub(super) fn recipe_picker(&mut self, ctx: &egui::Context) {
        let names = self.recipe_names();
        let entries: Vec<Entry<usize>> = names
            .into_iter()
            .enumerate()
            .map(|(i, label)| Entry {
                action: i,
                label,
                shortcut: String::new(),
                enabled: true,
            })
            .collect();
        let hint = self.t(
            if self.recipe_loading() {
                "recipe-loading"
            } else if entries.is_empty() {
                "recipe-pick-none"
            } else {
                "recipe-pick-hint"
            },
            &[],
        );
        if let Some(i) = self.palette.show(ctx, &entries, &hint) {
            self.run_listed_recipe(i);
        }
    }

    /// `index` is a row of the list as it was drawn: it is not read again
    /// here, which could put the files' rows in front of the examples.
    pub(super) fn run_listed_recipe(&mut self, index: usize) {
        let list = self.recipe_list.as_deref().unwrap_or_default();
        let Some(entry) = list.get(index).cloned() else {
            return;
        };
        self.start_recipe(&entry);
    }

    /// Tools › Recipes › Copy Example Recipe…: every example, also when
    /// they are hidden from the other lists.
    pub(super) fn example_picker(&mut self, ctx: &egui::Context) {
        let entries: Vec<Entry<usize>> = recipes::EXAMPLES
            .iter()
            .enumerate()
            .map(|(i, x)| Entry {
                action: i,
                label: recipes::elide(&self.t(x.name_id, &[])),
                shortcut: String::new(),
                enabled: true,
            })
            .collect();
        let hint = self.t("recipe-copy-hint", &[]);
        if let Some(i) = self.palette.show(ctx, &entries, &hint) {
            self.copy_example(i);
        }
    }

    /// Copy the `index`-th example to the user's recipes and open it.
    pub(super) fn copy_example(&mut self, index: usize) {
        let (Some(x), Some(dir)) = (recipes::EXAMPLES.get(index), self.settings_dir.as_deref())
        else {
            return;
        };
        let dir = recipes::user_dir(dir);
        let name = self.t(x.name_id, &[]);
        match x.copy_to(&dir, &name) {
            Ok(path) => {
                // Read again, with the copy.
                self.recipe_list = None;
                self.recipe_listing = None;
                self.open(&path);
                let msg = self.t("recipe-copied", &[("name", name.into())]);
                self.status = Some((msg, false));
            }
            Err(e) => {
                let msg = self.t("recipe-copy-failed", &[("reason", e.to_string().into())]);
                self.status = Some((msg, true));
            }
        }
    }

    /// Tools › Recipes › Open Recipes Folder (made when missing).
    pub(super) fn open_recipes_folder(&mut self) {
        if let Some(dir) = self.settings_dir.as_deref().map(recipes::user_dir) {
            self.open_settings_folder(&dir, "recipe-folder-failed");
        }
    }

    /// Run `entry` on the selections, or the whole document.
    pub(super) fn start_recipe(&mut self, entry: &RecipeEntry) {
        if self.recipe_job.is_some() {
            return;
        }
        let recipe = match &entry.recipe {
            Ok(r) => r.clone(),
            Err(e) => {
                let id = e.code();
                let args: Vec<(&str, FluentValue<'_>)> = match e {
                    RecipeError::UnknownStep { id, .. } => {
                        vec![("id", recipes::clean_label(id).into())]
                    }
                    _ => Vec::new(),
                };
                self.status = Some((self.t(id, &args), true));
                return;
            }
        };
        let Some(input) = self.editor().recipe_input() else {
            return;
        };
        let bytes: usize = input.texts.iter().map(String::len).sum();
        let preview = recipes::needs_preview(input.whole, bytes).then_some(PREVIEW_LINES);
        let job = Job::start(recipe, input.texts.clone(), preview);
        self.recipe_job = Some(Running {
            job,
            tab: self.ws.active().id,
            name: self.recipe_shown(entry),
            input,
        });
        self.ctx.request_repaint();
    }

    /// Each frame while a run exists: progress after 300 ms, then the
    /// result. Nothing runs, and nothing is drawn, when no recipe does.
    pub(super) fn recipe_frame(&mut self, ctx: &egui::Context) {
        let Some(run) = &self.recipe_job else { return };
        if let Some(result) = run.job.poll() {
            let Some(run) = self.recipe_job.take() else {
                return;
            };
            self.finish_recipe(run, result);
            self.focus_active();
            ctx.request_repaint();
            return;
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(50));
        if !run.job.show_progress() {
            // Look again when the 300 ms are over.
            ctx.request_repaint_after(recipes::PROGRESS_AFTER);
            return;
        }
        let title = self.t("recipe-running", &[("name", run.name.clone().into())]);
        let (cancel_l, close_l) = (self.t("button-cancel", &[]), self.t("window-close", &[]));
        let mut open = true;
        let mut cancel = false;
        crate::floating::window(
            ctx,
            "text3-recipe-progress",
            &title,
            crate::floating::INSPECTOR,
            &mut open,
            &close_l,
            true,
            |ui| {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(&title);
                });
                if ui.button(cancel_l).clicked() {
                    cancel = true;
                }
            },
        );
        if cancel || !open {
            run.job.cancel();
        }
    }

    pub(super) fn finish_recipe(&mut self, run: Running, result: Result<Done, Failure>) {
        let steps = run.job.steps;
        let Done { after, lines } = match result {
            Ok(d) => d,
            Err(Failure::Crashed) => {
                self.status = Some((self.t("recipe-error-crashed", &[]), true));
                return;
            }
            Err(Failure::Run(e)) => {
                let (id, args) = self.run_error_words(&e);
                self.status = Some((self.t(id, &args), !matches!(e, RunError::Cancelled)));
                return;
            }
        };
        let fresh = self.ws.active().id == run.tab
            && self.editor().document().revision() == run.input.revision;
        if !fresh {
            self.status = Some((self.t("recipe-stale", &[]), true));
            return;
        }
        if after == run.input.texts {
            self.status = Some((self.t("tools-no-change", &[]), false));
            return;
        }
        let bytes: usize = run.input.texts.iter().map(String::len).sum();
        if recipes::needs_preview(run.input.whole, bytes) {
            self.replace_preview = Some(ReplacePreview {
                tab: run.tab,
                revision: run.input.revision,
                tx: None,
                recipe: Some(Pending {
                    input: run.input,
                    after,
                    name: run.name,
                    steps,
                }),
                count: lines.len(),
                lines,
            });
            return;
        }
        self.apply_recipe_result(&run.input, after, steps);
    }

    /// Put a result in the document (one undo step) and say so.
    pub(super) fn apply_recipe_result(
        &mut self,
        input: &RecipeInput,
        after: Vec<String>,
        steps: usize,
    ) {
        if self.editor().document().revision() == input.revision && after == input.texts {
            self.status = Some((self.t("tools-no-change", &[]), false));
        } else if self.editor_mut().apply_recipe(input, after) {
            let id = self.ws.active().id;
            self.active_view(id).reveal();
            self.status = Some((
                self.t("recipe-done", &[("count", (steps as i64).into())]),
                false,
            ));
        } else {
            self.status = Some((self.t("recipe-stale", &[]), true));
        }
    }

    /// The notice for a failed or cancelled run: key and arguments.
    pub(super) fn run_error_words(
        &self,
        e: &RunError,
    ) -> (&'static str, Vec<(&'static str, FluentValue<'static>)>) {
        match e {
            RunError::Cancelled => (e.code(), Vec::new()),
            RunError::Step { step, id, failure } => (
                e.code(),
                vec![
                    ("n", (*step as i64).into()),
                    ("action", (*id).into()),
                    ("reason", self.failure_reason(failure).into()),
                ],
            ),
            RunError::TooLarge { step, id } => (
                e.code(),
                vec![
                    ("n", (*step as i64).into()),
                    ("action", (*id).into()),
                    ("reason", self.t("recipe-reason-too-large", &[]).into()),
                ],
            ),
        }
    }

    fn failure_reason(&self, f: &StepFailure) -> String {
        use text3_tools::convert::ConvertError as C;
        match f {
            StepFailure::Convert(C::Base64 { position }) => self.t(
                "tools-base64-error",
                &[("position", (*position as i64).into())],
            ),
            StepFailure::Convert(C::NotUtf8) => self.t("tools-base64-not-text", &[]),
            StepFailure::Convert(C::Percent { position }) => self.t(
                "tools-url-error",
                &[("position", (*position as i64).into())],
            ),
            StepFailure::Convert(C::TooLarge) => self.t("recipe-reason-too-large", &[]),
            StepFailure::Convert(C::Timestamp) => self.t("tools-timestamp-error", &[]),
            StepFailure::Json(e) => self.t(&json_reason_id(e.message), &[]),
        }
    }
}
