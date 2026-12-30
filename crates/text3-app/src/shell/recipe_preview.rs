//! What the edited recipe makes of the text (#1030), shown in the Recipe
//! Editor. Only a small text is run, on the recipes' background thread,
//! a moment after the last change; nothing is put in the document.

use std::time::{Duration, Instant};

use text3_app::recipes::{Done, Failure, Job};
use text3_core::Revision;
use text3_tools::recipe::{Recipe, RunError, Step};

use super::*;
use crate::barwidgets::Announcer;

/// Longest text the preview runs on, in bytes. It is never cut to this:
/// part of a text would sort or decode to something else.
const MAX_INPUT: usize = 64 * 1024;
/// Lines shown of the result, and characters of a line.
const LINES: usize = 20;
const CHARS: usize = 160;
/// Lines in view; the rest scrolls.
const ROWS: f32 = 6.0;
/// How long after the last change it runs.
const AFTER: Duration = Duration::from_millis(200);

/// What a preview is of: a change to any of it makes a new one.
#[derive(Clone, PartialEq)]
struct Of {
    steps: Vec<Step>,
    tab: TabId,
    revision: Revision,
    selected: Option<std::ops::Range<usize>>,
}

#[derive(Default)]
pub(super) enum Shown {
    /// No result yet, no steps or no text.
    #[default]
    Nothing,
    /// The first lines, and whether there are more.
    Lines(Vec<String>, bool),
    Unchanged,
    TooLarge,
    /// The step (0-based) that failed, if one did, and why.
    Failed(Option<usize>, String),
}

#[derive(Default)]
pub(super) struct Preview {
    of: Option<Of>,
    /// Run it then.
    due: Option<Instant>,
    job: Option<Job>,
    pub shown: Shown,
    announcer: Announcer,
}

impl Drop for Preview {
    fn drop(&mut self) {
        if let Some(job) = &self.job {
            job.cancel();
        }
    }
}

impl Preview {
    /// The result is of the recipe and text of the last frame.
    #[cfg(test)]
    pub fn settled(&self) -> bool {
        self.of.is_some() && self.due.is_none() && self.job.is_none()
    }

    /// The step that failed.
    pub fn failed(&self) -> Option<usize> {
        match self.shown {
            Shown::Failed(step, _) => step,
            _ => None,
        }
    }
}

/// The first lines of `text`, each cut.
fn first_lines(text: &str) -> Shown {
    let mut lines = text.lines();
    let shown = lines
        .by_ref()
        .take(LINES)
        .map(|l| match l.char_indices().nth(CHARS) {
            Some((end, _)) => format!("{}…", &l[..end]),
            None => l.to_owned(),
        })
        .collect();
    Shown::Lines(shown, lines.next().is_some())
}

impl Shell {
    /// Each frame the editor is shown: start, or collect, the run for the
    /// recipe and text as they are now.
    pub(super) fn update_recipe_preview(&self, p: &mut Preview, steps: &[Step]) {
        let tab = self.ws.active();
        let (revision, selected) = (
            tab.editor.document().revision(),
            tab.editor.first_selected(),
        );
        let same = p.of.as_ref().is_some_and(|of| {
            of.steps == steps
                && of.tab == tab.id
                && of.revision == revision
                && of.selected == selected
        });
        if !same {
            if let Some(job) = p.job.take() {
                job.cancel();
            }
            // The first one at once; then when the changes pause.
            let wait = if p.of.is_some() {
                AFTER
            } else {
                Duration::ZERO
            };
            p.due = (!steps.is_empty()).then(|| Instant::now() + wait);
            p.of = Some(Of {
                steps: steps.to_vec(),
                tab: tab.id,
                revision,
                selected: selected.clone(),
            });
            // A failure names a step that may have moved.
            if steps.is_empty() || p.failed().is_some() {
                p.shown = Shown::Nothing;
            }
        }
        if let Some(due) = p.due {
            let left = due.saturating_duration_since(Instant::now());
            if !left.is_zero() {
                self.ctx.request_repaint_after(left);
                return;
            }
            p.due = None;
            match tab.editor.preview_input(selected, MAX_INPUT) {
                None => p.shown = Shown::TooLarge,
                // Nothing runs on it, so there is nothing to say.
                Some((text, _)) if text.is_empty() => p.shown = Shown::Nothing,
                Some((text, lines)) => {
                    let recipe = Recipe {
                        name: String::new(),
                        steps: steps.to_vec(),
                    };
                    // The changed lines tell whether anything changed.
                    p.job = Some(Job::start(recipe, vec![text], lines, Some(1)));
                }
            }
        }
        let Some(job) = &p.job else {
            return;
        };
        let Some(result) = job.poll() else {
            self.ctx.request_repaint_after(Duration::from_millis(20));
            return;
        };
        p.job = None;
        p.shown = match result {
            Ok(Done { lines, .. }) if lines.is_empty() => Shown::Unchanged,
            Ok(Done { after, .. }) => first_lines(after.first().map_or("", String::as_str)),
            Err(Failure::Crashed) => Shown::Failed(None, self.t("recipe-error-crashed", &[])),
            Err(Failure::Run(e)) => {
                let step = match &e {
                    RunError::Step { step, .. } | RunError::TooLarge { step, .. } => Some(step - 1),
                    RunError::Cancelled => None,
                };
                let (id, args) = self.run_error_words(&e);
                Shown::Failed(step, self.t(id, &args))
            }
        };
    }

    /// The result under the steps, headed with the recipe's name.
    pub(super) fn recipe_preview(&self, ui: &mut egui::Ui, p: &mut Preview, name: String) {
        let palette = theme::palette(ui.ctx());
        // Read out when it settles; a result is not, only what went wrong.
        let said = match &p.shown {
            Shown::Failed(_, why) => why.as_str(),
            _ => "",
        };
        let id = egui::Id::unique("text3-recipe-preview-said");
        p.announcer.show(ui, id, said);
        ui.add_space(8.0);
        ui.strong(self.t("recipe-preview-title", &[("name", name.into())]));
        ui.add_space(4.0);
        let font = egui::FontId::monospace(self.settings.font_size * 0.9);
        // As tall whatever there is to show, so nothing moves with it.
        let height = ROWS * ui.fonts_mut(|f| f.row_height(&font));
        let note = |ui: &mut egui::Ui, text: String, color| {
            ui.add(egui::Label::new(egui::RichText::new(text).color(color)).wrap());
        };
        egui::Frame::NONE
            .fill(palette.canvas)
            .stroke(egui::Stroke::new(1.0, palette.border))
            .inner_margin(egui::Margin::same(8))
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("recipe-preview")
                    .max_height(height)
                    .min_scrolled_height(height)
                    .auto_shrink(false)
                    .show(ui, |ui| match &p.shown {
                        Shown::Nothing => {}
                        Shown::Unchanged => note(ui, self.t("tools-no-change", &[]), palette.muted),
                        Shown::TooLarge => {
                            note(ui, self.t("preview-too-large", &[]), palette.muted);
                        }
                        Shown::Failed(_, why) => note(ui, format!("⚠ {why}"), palette.warning),
                        Shown::Lines(lines, more) => {
                            ui.spacing_mut().item_spacing.y = 0.0;
                            let more = more.then_some("…");
                            for line in lines.iter().map(String::as_str).chain(more) {
                                let text = egui::RichText::new(line).font(font.clone());
                                ui.add(egui::Label::new(text).truncate());
                            }
                        }
                    });
            });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_first_lines_are_kept_each_cut_at_a_character() {
        let text = format!("{}\nb\r\n{}", "ä".repeat(CHARS + 1), "c\n".repeat(LINES));
        let Shown::Lines(lines, more) = first_lines(&text) else {
            panic!("no lines");
        };
        assert_eq!(lines[0], format!("{}…", "ä".repeat(CHARS)));
        assert_eq!((lines[1].as_str(), lines.len(), more), ("b", LINES, true));
        let Shown::Lines(lines, more) = first_lines("a\n") else {
            panic!("no lines");
        };
        assert_eq!((lines, more), (vec!["a".to_owned()], false));
    }
}
