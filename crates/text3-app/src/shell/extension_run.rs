//! Text commands of extension packages in the shell (#1211, ADR 0007):
//! the rows, the run with its progress and Cancel, and what becomes of the
//! result. It goes the way a recipe's does (`recipes_run`): the same input,
//! progress window, preview and single undo step. Loading and running the
//! module is `text3_app::extcode`.

use super::*;
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use text3_app::editor::RecipeInput;
use text3_app::extcode::{self, Done, Failure, Job, Limits, Listed, Request};
use text3_app::recipes::{clean_label, elide, elide_to};
use text3_io::TextEncoding;

/// Characters of a package's name in a row; a command's name has
/// [`text3_app::recipes::NAME_SHOWN`].
const PACKAGE_SHOWN: usize = 30;
/// Limit hits in a row after which a package is turned off.
const STRIKES: u8 = 3;

/// A command as a row lists it.
#[derive(Debug, Clone)]
pub(super) struct ExtCommand {
    /// The package's id and name.
    package: String,
    package_name: String,
    number: u8,
    /// The command's own name.
    command: String,
    /// `Extension “Package”: Command`, the first words Text³'s own.
    pub label: String,
    /// The package's files as the list saw them.
    listed: Listed,
}

impl ExtCommand {
    /// Whether `other` is this command, under the same name of its own. The
    /// label can differ: it has the package's id while another has its name.
    fn same_row(&self, other: &Self) -> bool {
        self.package == other.package
            && self.number == other.number
            && self.command == other.command
    }
}

/// A command running.
pub(super) struct Running {
    job: Job,
    tab: TabId,
    command: ExtCommand,
    /// Its texts are with the job until it ends.
    input: RecipeInput,
    /// The frame's time at the start, for the progress window.
    since: f64,
}

pub(super) struct Code {
    job: Option<Running>,
    /// Limit hits in a row of each package.
    strikes: HashMap<String, u8>,
    /// The widget that had the keyboard after the last frame of a run:
    /// egui takes the focus on Escape before anyone sees the key.
    focused: Option<egui::Id>,
    /// The rows as listed in the palette or picker that is open, and which
    /// opening that is: a later read does not move them under the
    /// highlight.
    rows: Option<(u32, Vec<ExtCommand>)>,
    /// The packages were being read when those rows were made.
    pub(super) waiting: bool,
    /// What one command may use; tests make it smaller.
    pub limits: Limits,
    /// Modules loaded so far.
    pub engines: Arc<AtomicUsize>,
}

impl Default for Code {
    fn default() -> Self {
        Code {
            job: None,
            strikes: HashMap::new(),
            focused: None,
            rows: None,
            waiting: false,
            limits: extcode::limits(),
            engines: Arc::default(),
        }
    }
}

impl Shell {
    /// The commands of the packages that are on, as they were last read.
    /// Nothing is read or loaded here.
    pub(super) fn extension_commands(&self) -> Vec<ExtCommand> {
        let off = &self.settings.extensions_off;
        let mut out = Vec::new();
        for p in &self.ext.packages {
            let Some(listed) = p.code.as_ref().filter(|_| !off.has(&p.id)) else {
                continue;
            };
            let name = clean_label(&p.manifest.name);
            let twins = self.ext.packages.iter();
            let twins = twins.filter(|q| clean_label(&q.manifest.name) == name);
            let mut package = elide_to(&name, PACKAGE_SHOWN);
            if twins.count() > 1 {
                package = format!("{package} ({})", p.id);
            }
            for (number, command) in &p.manifest.commands {
                let label = self.t(
                    "extension-command-entry",
                    &[
                        ("package", package.clone().into()),
                        ("command", elide(&clean_label(command)).into()),
                    ],
                );
                out.push(ExtCommand {
                    package: p.id.clone(),
                    package_name: name.clone(),
                    number: *number,
                    command: clean_label(command),
                    label,
                    listed: listed.clone(),
                });
            }
        }
        out
    }

    /// The rows of the palette or picker being shown. Opening it reads the
    /// packages again if they changed (#1230); what that finds comes after
    /// the rows already there, which stay until it is opened again.
    pub(super) fn extension_rows(&mut self) -> Vec<ExtCommand> {
        let opening = self.palette.opening;
        let shown = self.code.rows.take().filter(|r| r.0 == opening);
        let rows = if let Some((_, mut rows)) = shown {
            if self.code.waiting && !self.ext.is_loading() {
                self.code.waiting = false;
                let before = rows.len();
                for new in self.extension_commands() {
                    match rows.iter_mut().find(|old| old.same_row(&new)) {
                        Some(old) => *old = new,
                        None => rows.push(new),
                    }
                }
                if rows.len() > before {
                    // In the palette they come in above the recipes, which
                    // keep the highlight.
                    let recipes = match self.palette.mode {
                        crate::palette::Mode::Commands => {
                            self.recipe_list.as_ref().map_or(0, Vec::len)
                        }
                        _ => 0,
                    };
                    self.palette.keep_tail(recipes);
                }
            }
            rows
        } else {
            self.refresh_extensions();
            self.code.waiting = self.ext.is_loading();
            self.extension_commands()
        };
        self.code.rows = Some((opening, rows.clone()));
        rows
    }

    /// Whether the package is still installed and on.
    pub(super) fn extension_on(&self, package: &str) -> bool {
        !self.settings.extensions_off.has(package)
            && self.ext.packages.iter().any(|p| p.id == package)
    }

    /// Tools › Extensions › Run Extension Command…: the commands alone.
    pub(super) fn extension_picker(&mut self, ctx: &egui::Context) {
        let commands = self.extension_rows();
        let can_run = self.enabled(MenuAction::RunExtensionCommand);
        let entries: Vec<Entry<usize>> = commands
            .iter()
            .enumerate()
            .map(|(i, c)| Entry {
                action: i,
                label: c.label.clone(),
                shortcut: String::new(),
                enabled: can_run,
            })
            .collect();
        let hint = if commands.is_empty() && !self.ext.is_loading() {
            "extension-command-none"
        } else {
            "extension-command-hint"
        };
        let hint = self.t(hint, &[]);
        if let Some(i) = self.palette.show(ctx, &entries, &hint) {
            self.run_extension_command(&commands[i]);
        }
    }

    pub(super) fn extension_running(&self) -> bool {
        self.code.job.is_some()
    }

    /// Run `command` on the selections, or the whole document.
    pub(super) fn run_extension_command(&mut self, command: &ExtCommand) {
        if !self.enabled(MenuAction::RunExtensionCommand) {
            return;
        }
        // Turned off or removed while the rows were shown.
        if !self.extension_on(&command.package) {
            self.extension_failed(&command.label, "extension-reason-gone", &[]);
            return;
        }
        // A module sees UTF-8, and what it gives back must be savable.
        if !matches!(
            self.editor().encoding(),
            TextEncoding::Utf8 | TextEncoding::Utf8Bom
        ) {
            self.code.strikes.remove(&command.package);
            self.extension_failed(&command.label, "extension-reason-encoding", &[]);
            return;
        }
        let limits = self.code.limits.clone();
        // Too large is said before the text is copied.
        let rope = self.editor().document().rope();
        let selections = self.editor().selections();
        let selected: usize = selections
            .iter()
            .map(|s| rope.slice(s.range()).len_bytes())
            .sum();
        let bytes = match selected {
            0 => rope.len_bytes(),
            n => n,
        };
        // Each selection may hold two bytes that are not the command's.
        if bytes > limits.input_bytes.saturating_add(2 * selections.len()) {
            self.input_too_large(&command.label, limits.input_bytes);
            return;
        }
        let Some(mut input) = self.editor().recipe_input() else {
            return;
        };
        let id = self.ws.active().id;
        let language = self
            .language(id, self.editor())
            .map_or_else(|| "text".to_owned(), |l| l.name().to_lowercase());
        let request = Request {
            listed: command.listed.clone(),
            command: command.number,
            halves: extcode::halves(self.editor().document().rope(), &input.ranges),
            inputs: std::mem::take(&mut input.texts),
            whole: input.whole,
            language,
            ending: match self.editor().line_ending() {
                text3_core::LineEnding::Mixed => None,
                text3_core::LineEnding::CrLf => Some("\r\n"),
                text3_core::LineEnding::Cr => Some("\r"),
                _ => Some("\n"),
            },
            tab_width: self.tab_width_of(id) as u32,
            preview_lines: PREVIEW_LINES,
            limits,
            engines: self.code.engines.clone(),
        };
        self.code.job = Some(Running {
            job: Job::start(request),
            tab: id,
            command: command.clone(),
            input,
            since: self.ctx.input(|i| i.time),
        });
        self.code.focused = self.ctx.memory(|m| m.focused());
        self.ctx.request_repaint();
    }

    /// Escape cancels a run also while the editor has the keyboard. Before
    /// any widget sees the key; a dialog, menu, palette, field or window
    /// that has it keeps it.
    pub(super) fn extension_escape(&mut self, ctx: &egui::Context) {
        let Some(run) = &self.code.job else {
            return;
        };
        if self.dialog.is_some() || self.palette.open || egui::Popup::is_any_open(ctx) {
            return;
        }
        let in_editor = match self.code.focused {
            None => self.open_floating().is_empty(),
            Some(f) => {
                let id = self.ws.active().id;
                let views = self.views.get(&id).into_iter();
                let panes = self.pane_views.iter().filter(|((_, t), _)| *t == id);
                views
                    .chain(panes.map(|(_, v)| v))
                    .any(|v| v.widget_id == Some(f))
                    || f == grid_id(id)
                    || f == tree_id(id)
            }
        };
        if in_editor && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
            run.job.cancel();
        }
    }

    /// Each frame while a command runs: progress after 300 ms, then the
    /// result. Nothing runs, and nothing is drawn, when no command does.
    pub(super) fn extension_frame(&mut self, ctx: &egui::Context) {
        let Some(run) = &self.code.job else {
            return;
        };
        // A revision is of one document only, reloads included.
        let tab = self.ws.active();
        let changed = tab.id != run.tab || tab.editor.document().revision() != run.input.revision;
        if !self.extension_on(&run.command.package) {
            run.job.cancel();
            let name = run.command.label.clone();
            self.code.job = None;
            self.extension_cancelled(&name);
            return;
        }
        if changed {
            run.job.cancel();
            let name = run.command.label.clone();
            self.code.job = None;
            self.extension_stale(&name);
            return;
        }
        if let Some(result) = run.job.poll() {
            let Some(run) = self.code.job.take() else {
                return;
            };
            self.finish_extension(run, result);
            // A dialog keeps the keyboard.
            if self.dialog.is_none() && ctx.memory(|m| m.focused()).is_none() {
                self.focus_active();
            }
            ctx.request_repaint();
            return;
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(50));
        let after = text3_app::recipes::PROGRESS_AFTER;
        if ctx.input(|i| i.time) - run.since >= after.as_secs_f64() {
            let name = run.command.label.clone();
            if self.running_window(ctx, "text3-extension-progress", &name, true)
                && let Some(run) = &self.code.job
            {
                run.job.cancel();
                ctx.request_repaint();
            }
        } else {
            // Look again when the 300 ms are over.
            ctx.request_repaint_after(after);
        }
        self.code.focused = ctx.memory(|m| m.focused());
    }

    fn finish_extension(&mut self, mut run: Running, result: Result<Done, Failure>) {
        let name = run.command.label.clone();
        let done = match result {
            Ok(done) => done,
            Err(failure) => {
                self.extension_failure(&run.command, failure);
                return;
            }
        };
        self.code.strikes.remove(&run.command.package);
        run.input.texts = done.inputs;
        // `extension_frame` has ruled out another tab or text, so what
        // does not fit is a dialog or question that is open.
        if !self.result_fits(run.tab, run.input.revision) {
            let msg = self.t("extension-command-dialog", &[("name", name.into())]);
            self.status = Some((msg, true));
        } else if done.after == run.input.texts {
            self.status = Some((self.t("tools-no-change", &[]), false));
        } else if done.preview {
            self.replace_preview = Some(ReplacePreview {
                tab: run.tab,
                revision: run.input.revision,
                tx: None,
                recipe: Some(recipes_run::Pending {
                    input: run.input,
                    after: done.after,
                    name,
                    steps: 0,
                    command: Some(run.command.package),
                }),
                count: done.lines.len(),
                lines: done.lines,
            });
        } else {
            self.apply_extension_result(&run.input, done.after, &name);
        }
    }

    /// Put a command's result in the document, one undo step, and say so.
    pub(super) fn apply_extension_result(
        &mut self,
        input: &RecipeInput,
        after: Vec<String>,
        name: &str,
    ) {
        if self.editor_mut().apply_unrecorded(input, after) {
            let id = self.ws.active().id;
            self.active_view(id).reveal();
            let msg = self.t(
                "extension-command-done",
                &[("name", name.to_owned().into())],
            );
            self.status = Some((msg, false));
        } else {
            self.extension_stale(name);
        }
    }

    pub(super) fn extension_cancelled(&mut self, name: &str) {
        self.extension_failed(name, "extension-reason-cancelled", &[]);
    }

    pub(super) fn extension_stale(&mut self, name: &str) {
        let msg = self.t(
            "extension-command-stale",
            &[("name", name.to_owned().into())],
        );
        self.status = Some((msg, true));
    }

    fn extension_failed(
        &mut self,
        name: &str,
        reason: &str,
        args: &[(&'static str, FluentValue<'_>)],
    ) {
        let msg = self.t(
            "extension-command-failed",
            &[
                ("name", name.to_owned().into()),
                ("reason", self.t(reason, args).into()),
            ],
        );
        self.status = Some((msg, reason != "extension-reason-cancelled"));
    }

    fn input_too_large(&mut self, name: &str, max: usize) {
        let max = ("max", ((max >> 20) as i64).into());
        self.extension_failed(name, "extension-reason-input", &[max]);
    }

    fn extension_failure(&mut self, command: &ExtCommand, failure: Failure) {
        // Any end but a limit hit ends the row of them; Cancel and a text
        // that is too large say nothing about the package.
        if !matches!(
            failure,
            Failure::Limit | Failure::Result | Failure::Input(_) | Failure::Cancelled
        ) {
            self.code.strikes.remove(&command.package);
        }
        let name = &command.label;
        match failure {
            Failure::Message(message) => {
                let msg = self.t(
                    "extension-command-message",
                    &[("name", name.clone().into()), ("message", message.into())],
                );
                self.status = Some((msg, true));
            }
            Failure::Limit => {
                self.extension_failed(name, "extension-reason-limit", &[]);
                self.extension_strike(command);
            }
            Failure::Result => {
                self.extension_failed(name, "extension-reason-result", &[]);
                self.extension_strike(command);
            }
            Failure::Input(max) => self.input_too_large(name, max),
            Failure::Code => self.extension_failed(name, "extension-reason-code", &[]),
            Failure::Changed => {
                self.extension_failed(name, "extension-reason-changed", &[]);
                self.refresh_extensions();
            }
            Failure::Cancelled => self.extension_cancelled(name),
        }
    }

    /// A package installed again or removed starts from no limit hits.
    pub(super) fn forget_strikes(&mut self, package: &str) {
        self.code.strikes.remove(package);
    }

    /// The third limit hit in a row turns the package off, as its check box
    /// in Settings › Extensions does.
    fn extension_strike(&mut self, command: &ExtCommand) {
        let hits = self
            .code
            .strikes
            .entry(command.package.clone())
            .or_default();
        *hits += 1;
        if *hits < STRIKES {
            return;
        }
        self.code.strikes.remove(&command.package);
        self.settings
            .extensions_off
            .ids
            .insert(command.package.clone());
        self.save_settings();
        self.extensions_changed();
        let name = ("name", command.package_name.clone().into());
        self.status = Some((self.t("extension-turned-off", &[name]), true));
    }
}
