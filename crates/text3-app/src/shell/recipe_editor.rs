//! The recipe editor (#1030): name a recipe, choose its steps from a list,
//! put them in order and save, without writing JSON. A floating window, so
//! the text stays in view. The files are written by `recipe_save`; a
//! package's recipe or an example opens as a copy.

use text3_app::recipe_save::{self, EditError, Original};
use text3_app::recipes;
use text3_tools::Newline;
use text3_tools::case::Style;
use text3_tools::recipe::{MAX_NAME_CHARS, MAX_STEPS, Step};

use super::recipe_preview::Preview;
use super::*;
use crate::itemlist::{self, ItemList, Op, Row, text_width};

/// What happens once the edited recipe is saved or let go.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Next {
    /// The window stays (Save with the keyboard).
    Stay,
    Close,
    /// Start a new recipe.
    New,
    /// Choose another recipe to edit.
    Pick,
    Quit,
}

/// A step as it is offered: the message id of its name, the step, and the
/// menu command it repeats (for its icon).
struct Choice(&'static str, Step, Option<MenuAction>);

const fn command(name: &'static str, step: Step, action: MenuAction) -> Choice {
    Choice(name, step, Some(action))
}

/// Every step, in the order of the Tools menu. Directions are choices of
/// their own, as they are commands there.
const CHOICES: &[Choice] = {
    use MenuAction as A;
    const fn indent(to_tabs: bool) -> Step {
        Step::ConvertIndentation {
            to_tabs,
            indent: 4,
            tab: 4,
        }
    }
    const fn newlines(to: Newline) -> Step {
        Step::ConvertNewlines { to }
    }
    const FORMAT: Step = Step::JsonFormat {
        indent: 2,
        tabs: false,
    };
    const fn sort(descending: bool) -> Step {
        Step::SortLines { descending }
    }
    &[
        command("tools-json-format", FORMAT, A::JsonFormat),
        command("tools-json-minify", Step::JsonMinify, A::JsonMinify),
        command("tools-sort-lines", sort(false), A::SortLines),
        command("tools-sort-lines-desc", sort(true), A::SortLinesDesc),
        command(
            "tools-sort-lines-natural",
            Step::SortLinesNatural,
            A::SortLinesNatural,
        ),
        command(
            "tools-sort-lines-ignoring-case",
            Step::SortLinesIgnoringCase,
            A::SortLinesIgnoringCase,
        ),
        command("tools-unique-lines", Step::UniqueLines, A::UniqueLines),
        Choice("recipe-step-remove-empty", Step::RemoveEmptyLines, None),
        Choice("recipe-step-reverse", Step::ReverseLines, None),
        command("tools-trim-trailing", Step::TrimTrailing, A::TrimTrailing),
        command("tools-upper-case", Step::UpperCase, A::UpperCase),
        command("tools-lower-case", Step::LowerCase, A::LowerCase),
        command("tools-title-case", Step::Case(Style::Title), A::TitleCase),
        command("tools-camel-case", Step::Case(Style::Camel), A::CamelCase),
        command(
            "tools-pascal-case",
            Step::Case(Style::Pascal),
            A::PascalCase,
        ),
        command("tools-snake-case", Step::Case(Style::Snake), A::SnakeCase),
        command("tools-kebab-case", Step::Case(Style::Kebab), A::KebabCase),
        command(
            "tools-constant-case",
            Step::Case(Style::Constant),
            A::ConstantCase,
        ),
        command("tools-base64-encode", Step::Base64Encode, A::Base64Encode),
        command("tools-base64-decode", Step::Base64Decode, A::Base64Decode),
        command("tools-url-encode", Step::UrlEncode, A::UrlEncode),
        command("tools-url-decode", Step::UrlDecode, A::UrlDecode),
        command("tools-timestamp-utc", Step::Timestamp, A::TimestampUtc),
        command("tools-to-lf", newlines(Newline::Lf), A::ToLf),
        command("tools-to-crlf", newlines(Newline::CrLf), A::ToCrLf),
        command("tools-indent-to-spaces", indent(false), A::IndentToSpaces),
        command("tools-indent-to-tabs", indent(true), A::IndentToTabs),
    ]
};

/// The choice `step` was made from, whatever its widths are.
fn choice(step: &Step) -> &'static Choice {
    let same = |c: &&Choice| match (&c.1, step) {
        (Step::JsonFormat { .. }, Step::JsonFormat { .. }) => true,
        (
            Step::ConvertIndentation { to_tabs: a, .. },
            Step::ConvertIndentation { to_tabs: b, .. },
        ) => a == b,
        (a, b) => a == b,
    };
    CHOICES.iter().find(same).unwrap_or(&CHOICES[0])
}

/// The message id of the name of the step with the stable id `id`.
pub(super) fn name_of(id: &str) -> &'static str {
    let found = CHOICES.iter().find(|c| c.1.id() == id);
    found.map_or("recipe-steps", |c| c.0)
}

/// The message ids of every choice.
#[cfg(test)]
pub(super) fn choice_names() -> impl Iterator<Item = &'static str> {
    CHOICES.iter().map(|c| c.0)
}

/// The recipe being edited.
#[derive(Default)]
pub(super) struct RecipeEditor {
    /// Shown; another floating window hides it and keeps what is unsaved.
    open: bool,
    name: String,
    steps: Vec<Step>,
    /// The name and steps as opened or last saved.
    clean: (String, Vec<Step>),
    /// Its file; `None` makes a new one.
    original: Option<Original>,
    list: ItemList,
    /// A name that another recipe has.
    taken: Option<String>,
    focus_name: bool,
    preview: Preview,
    /// The keyboard is the window's: it has the focus or was clicked last.
    /// egui takes the focus from everything when a button is clicked.
    held: bool,
    /// What in the window had the focus last.
    home: Option<egui::Id>,
}

impl RecipeEditor {
    fn new(name: String, steps: Vec<Step>, original: Option<Original>) -> Self {
        let mut list = ItemList::default();
        list.selected = (!steps.is_empty()).then_some(0);
        RecipeEditor {
            open: true,
            clean: (name.clone(), steps.clone()),
            focus_name: true,
            list,
            name,
            steps,
            original,
            taken: None,
            preview: Preview::default(),
            held: false,
            home: None,
        }
    }

    #[cfg(test)]
    pub(super) fn previewed(&self) -> bool {
        self.preview.settled()
    }

    #[cfg(test)]
    pub(super) fn select(&mut self, row: usize) {
        self.list.selected = Some(row);
    }

    fn dirty(&self) -> bool {
        self.name != self.clean.0 || self.steps != self.clean.1
    }

    /// The name it is saved under, empty when nothing is left of it.
    fn clean_name(&self) -> String {
        recipes::clean_label_within(self.name.trim(), MAX_NAME_CHARS)
    }

    /// Whether Save can do anything.
    fn can_save(&self) -> bool {
        let name = self.clean_name();
        !name.is_empty() && !self.steps.is_empty() && self.taken.as_ref() != Some(&name)
    }

    /// Put `step` after the selected one, and select it.
    fn add(&mut self, step: Step) -> usize {
        let len = self.steps.len();
        let at = self.list.selected.map_or(len, |s| (s + 1).min(len));
        self.steps.insert(at, step);
        self.list.selected = Some(at);
        at
    }

    /// Do `op`; returns where a moved step is now.
    fn apply(&mut self, op: Op) -> Option<usize> {
        let len = self.steps.len();
        let (from, to) = match op {
            Op::Move(row, true) => (row, row.checked_sub(1)?),
            Op::Move(row, false) => (row, row + 1),
            Op::MoveTo(from, before) => (from, before - usize::from(before > from)),
            Op::Remove(row) => {
                if row < len {
                    self.steps.remove(row);
                    self.list.selected = (len > 1).then(|| row.min(len - 2));
                    self.list.reveal = true;
                }
                return None;
            }
        };
        if from >= len || to >= len {
            return None;
        }
        let step = self.steps.remove(from);
        self.steps.insert(to, step);
        self.list.selected = Some(to);
        self.list.reveal = true;
        (from != to).then_some(to)
    }
}

/// What the window asks for.
enum Event {
    Add,
    Save,
    Cancel,
}

/// The narrowest the list and its buttons are side by side.
const SIDE_BY_SIDE: f32 = 420.0;

/// A drop-down of whole numbers, named `name` for a screen reader.
fn number(
    ui: &mut egui::Ui,
    id: &str,
    name: String,
    value: &mut u8,
    of: std::ops::RangeInclusive<u8>,
    label: &dyn Fn(u8) -> String,
) {
    let shown = label(*value);
    let r = egui::ComboBox::from_id_salt(id)
        .selected_text(&shown)
        .show_ui(ui, |ui| {
            for n in of {
                ui.selectable_value(value, n, label(n));
            }
        })
        .response;
    super::settings_ui::reveal(&r);
    ui.ctx().accesskit_node_builder(r.id, |n| {
        n.set_label(name);
        n.set_value(shown);
    });
}

impl Shell {
    pub(super) fn recipe_editor_dirty(&self) -> bool {
        self.recipe_editor.as_ref().is_some_and(RecipeEditor::dirty)
    }

    pub(super) fn recipe_editor_open(&self) -> bool {
        self.recipe_editor.as_ref().is_some_and(|e| e.open)
    }

    /// Whether the edited recipe can be saved as it is.
    pub(super) fn recipe_can_be_saved(&self) -> bool {
        self.recipe_editor
            .as_ref()
            .is_some_and(RecipeEditor::can_save)
    }

    /// The name shown for the edited recipe.
    pub(super) fn edited_recipe_name(&self) -> String {
        let name = self
            .recipe_editor
            .as_ref()
            .map(|e| recipes::elide(&e.clean_name()));
        name.filter(|n| !n.is_empty())
            .unwrap_or_else(|| self.t("recipe-editor-title", &[]))
    }

    /// Another floating window takes over: what is unsaved stays.
    pub(super) fn hide_recipe_editor(&mut self) {
        match &mut self.recipe_editor {
            Some(e) if e.dirty() => e.open = false,
            _ => self.recipe_editor = None,
        }
    }

    /// Go on to `next`, asking first about changes.
    pub(super) fn leave_recipe(&mut self, next: Next, ctx: &egui::Context) {
        match &mut self.recipe_editor {
            Some(e) if e.dirty() => {
                e.open = true;
                self.dialog = Some(Dialog::UnsavedRecipe(next));
                ctx.request_repaint();
            }
            _ => self.go_on_from_recipe(next, ctx),
        }
    }

    /// The edited recipe is saved or let go.
    pub(super) fn go_on_from_recipe(&mut self, next: Next, ctx: &egui::Context) {
        if next == Next::Stay {
            return;
        }
        self.recipe_editor = None;
        match next {
            Next::Stay => {}
            Next::Close => self.focus_active(),
            Next::New => {
                self.recipe_editor = Some(RecipeEditor::new(String::new(), Vec::new(), None));
            }
            Next::Pick => self.palette.open(crate::palette::Mode::RecipeEdit),
            Next::Quit => self.request_quit(ctx),
        }
        ctx.request_repaint();
    }

    /// Save, and go on to `next` when it is saved. A file that changed on
    /// disk is asked about unless `overwrite`.
    pub(super) fn save_edited_recipe(&mut self, next: Next, overwrite: bool, ctx: &egui::Context) {
        let (Some(e), Some(config)) = (&mut self.recipe_editor, self.settings_dir.as_deref())
        else {
            return;
        };
        if !e.dirty() && e.original.is_some() {
            self.go_on_from_recipe(next, ctx);
            return;
        }
        let name = e.clean_name();
        if !e.can_save() {
            // What is missing: the name, or a step.
            e.focus_name = name.is_empty() || !e.steps.is_empty();
            e.list.focus_list = !e.focus_name;
            return;
        }
        let saved = recipe_save::save_edited(
            &recipes::user_dir(config),
            &config.join(crate::extensions::FOLDER),
            &name,
            &e.steps,
            e.original.as_ref(),
            overwrite,
        );
        match saved {
            Ok(original) => {
                e.original = Some(original);
                e.name.clone_from(&name);
                e.clean = (name.clone(), e.steps.clone());
                self.recipe_was_saved(&name);
                self.go_on_from_recipe(next, ctx);
            }
            Err(EditError::Taken) => {
                e.taken = Some(name);
                e.focus_name = true;
            }
            Err(EditError::Changed) => self.dialog = Some(Dialog::ChangedRecipe(next)),
            Err(EditError::Save(e)) => self.dialog = Some(Dialog::Error(self.save_error_words(&e))),
        }
        ctx.request_repaint();
    }

    /// Tools › Recipes › Edit Recipe…: the user's recipes, the packages'
    /// and every example.
    pub(super) fn recipe_edit_picker(&mut self, ctx: &egui::Context) {
        self.recipe_entries();
        let mut rows = self.recipe_list.clone().unwrap_or_default();
        rows.retain(|e| !e.example);
        rows.extend(self.all_examples());
        let entries: Vec<Entry<usize>> = rows
            .iter()
            .enumerate()
            .map(|(i, e)| Entry {
                action: i,
                label: self.recipe_shown(e),
                shortcut: String::new(),
                enabled: true,
            })
            .collect();
        let hint = if self.recipe_loading() {
            "recipe-loading"
        } else {
            "recipe-edit-hint"
        };
        let hint = self.t(hint, &[]);
        if let Some(entry) = self
            .palette
            .show(ctx, &entries, &hint)
            .and_then(|i| rows.get(i))
        {
            self.edit_recipe(entry);
        }
    }

    /// Open `entry` in the editor. A file that does not load opens as text,
    /// to be put right.
    fn edit_recipe(&mut self, entry: &recipes::Entry) {
        let own = entry.label.is_none() && !entry.example;
        let opened = match (&entry.recipe, self.settings_dir.as_deref()) {
            // Read again: the list may be older than the file.
            (_, Some(config)) if own => {
                recipe_save::open(&entry.path, &config.join(crate::extensions::FOLDER))
            }
            (recipe, _) => recipe.clone().map(|r| (r, None)),
        };
        match opened {
            Ok((recipe, original)) => {
                let editor = RecipeEditor::new(recipe.name, recipe.steps, original);
                self.recipe_editor = Some(editor);
            }
            Err(e) => {
                if own {
                    self.open(&entry.path);
                }
                self.status = Some((self.recipe_error_words(&e), true));
            }
        }
    }

    /// Add Step…: every step a recipe can have.
    pub(super) fn recipe_step_picker(&mut self, ctx: &egui::Context) {
        let entries: Vec<Entry<usize>> = CHOICES
            .iter()
            .enumerate()
            .map(|(i, c)| Entry {
                action: i,
                label: self.t(c.0, &[]),
                shortcut: String::new(),
                enabled: true,
            })
            .collect();
        let hint = self.t("recipe-steps", &[]);
        let chosen = self.palette.show(ctx, &entries, &hint);
        if self.palette.open && chosen.is_none() {
            return;
        }
        let Some(mut e) = self.recipe_editor.take() else {
            return;
        };
        e.list.focus_list = true;
        e.list.reveal = true;
        if let Some(c) = chosen.and_then(|i| CHOICES.get(i))
            && e.steps.len() < MAX_STEPS
        {
            let at = e.add(c.1.clone());
            self.say_step(&mut e, at);
        }
        self.recipe_editor = Some(e);
    }

    /// Read out where a step is now.
    fn say_step(&self, e: &mut RecipeEditor, at: usize) {
        let text = self.t(
            "settings-toolbar-moved",
            &[
                ("command", self.t(choice(&e.steps[at]).0, &[]).into()),
                ("position", (at as i64 + 1).into()),
                ("count", (e.steps.len() as i64).into()),
            ],
        );
        e.list.moved(text);
    }

    pub(super) fn recipe_editor_window(&mut self, ctx: &egui::Context) {
        if !self.recipe_editor_open() {
            return;
        }
        let Some(mut e) = self.recipe_editor.take() else {
            return;
        };
        self.update_recipe_preview(&mut e.preview, &e.steps);
        let title = self.t("recipe-editor-title", &[]);
        let close = self.t("window-close", &[]);
        let (mut open, mut event) = (true, None);
        // egui takes no focus below a modal, so not before it is gone.
        let free = !self.palette.open && ctx.memory(|m| m.top_modal_layer().is_none());
        let keys = self.dialog.is_none();
        // The room between the title and the buttons.
        let most = (ctx.content_rect().height() - 128.0).max(ROOM_MIN);
        let (_, mut shown) = crate::floating::window(
            ctx,
            "text3-recipe-editor",
            &title,
            crate::floating::INSPECTOR,
            &mut open,
            &close,
            keys,
            |ui| {
                egui::ScrollArea::vertical()
                    .max_height(most)
                    .auto_shrink([false, true])
                    .show(ui, |ui| self.recipe_fields(ui, &mut e, free, &mut event));
                ui.add_space(8.0);
                self.recipe_buttons(ui, &e, &mut event);
            },
        );
        let mut focused = ctx.memory(|m| m.focused());
        // What had it went with the click (a removed step's drop-down).
        if !shown.focused && focused.is_some() && focused == e.home {
            (focused, e.home) = (None, None);
        }
        if shown.focused {
            (e.held, e.home) = (true, focused);
        } else if focused.is_some() {
            e.held = false;
        } else if !egui::Popup::is_any_open(ctx) {
            e.held = shown.pressed.unwrap_or(e.held);
        }
        // The keys stay the window's after a click on a button or beside
        // one: they would go to the document (Save, Undo, Close Tab).
        if e.held && focused.is_none() {
            shown.focused = true;
            if free && !self.menu_open && !egui::Popup::is_any_open(ctx) {
                let home = e.home.unwrap_or_else(itemlist::steps_id);
                ctx.memory_mut(|m| m.request_focus(home));
            }
        }
        self.recipe_editor = Some(e);
        self.note_floating(Floating::RecipeEditor, shown);
        match event {
            _ if !open => self.leave_recipe(Next::Close, ctx),
            Some(Event::Cancel) => self.leave_recipe(Next::Close, ctx),
            Some(Event::Save) => self.save_edited_recipe(Next::Close, false, ctx),
            Some(Event::Add) => self.palette.open(crate::palette::Mode::RecipeStep),
            None => {}
        }
    }

    /// Cancel and Save, at the end of the row in the platform's order.
    fn recipe_buttons(&self, ui: &mut egui::Ui, e: &RecipeEditor, event: &mut Option<Event>) {
        let (save, cancel) = (self.t("button-save", &[]), self.t("button-cancel", &[]));
        let space = ui.spacing();
        let extra = 4.0 * space.button_padding.x + space.item_spacing.x;
        let wide = text_width(ui, &save) + text_width(ui, &cancel) + extra;
        ui.horizontal(|ui| {
            ui.add_space((ui.available_width() - wide).max(0.0));
            let mut save = |ui: &mut egui::Ui| {
                if ui
                    .add_enabled(e.can_save(), egui::Button::new(&save))
                    .clicked()
                {
                    *event = Some(Event::Save);
                }
            };
            if cfg!(windows) {
                save(ui);
            }
            let cancelled = ui.button(&cancel).clicked();
            if !cfg!(windows) {
                save(ui);
            }
            if cancelled {
                *event = Some(Event::Cancel);
            }
        });
    }

    fn recipe_fields(
        &self,
        ui: &mut egui::Ui,
        e: &mut RecipeEditor,
        free: bool,
        event: &mut Option<Event>,
    ) {
        let p = theme::palette(ui.ctx());
        let name = ui.label(self.t("recipe-save-hint", &[]));
        let field = ui
            .add(
                egui::TextEdit::singleline(&mut e.name)
                    .char_limit(MAX_NAME_CHARS)
                    .desired_width(f32::INFINITY),
            )
            .labelled_by(name.id);
        if free && std::mem::take(&mut e.focus_name) {
            field.request_focus();
        }
        if e.taken.is_some() && e.taken == Some(e.clean_name()) {
            let text = self.t("recipe-name-taken", &[]);
            let note = egui::RichText::new(&text).color(p.warning);
            ui.add(egui::Label::new(note).wrap());
            ui.ctx()
                .accesskit_node_builder(field.id, |n| n.set_description(text));
        }
        ui.add_space(8.0);
        let steps = self.t("recipe-steps", &[]);
        ui.strong(&steps);
        ui.add_space(4.0);

        let (n, sel) = (e.steps.len(), e.list.selected);
        let sel = sel.filter(|s| *s < n);
        let buttons = [
            ("settings-toolbar-move-up", sel.is_some_and(|s| s > 0)),
            ("settings-toolbar-move-down", sel.is_some_and(|s| s + 1 < n)),
            ("settings-toolbar-remove", sel.is_some()),
            ("recipe-add-step", n < MAX_STEPS),
        ]
        .map(|(id, on)| (self.t(id, &[]), on));
        let mut op = None;
        let mut press = |k: usize, clicked: bool| match (k, sel) {
            _ if !clicked => {}
            (0, Some(s)) => op = Some(Op::Move(s, true)),
            (1, Some(s)) => op = Some(Op::Move(s, false)),
            (2, Some(s)) => op = Some(Op::Remove(s)),
            (3, _) => *event = Some(Event::Add),
            _ => {}
        };
        let gap = 12.0;
        let avail = ui.available_width();
        let widest = buttons
            .iter()
            .map(|(t, _)| text_width(ui, t))
            .fold(0.0_f32, f32::max);
        let column = (widest + 2.0 * ui.spacing().button_padding.x).ceil();
        let beside = avail >= SIDE_BY_SIDE && column < avail / 2.0;
        let mut listed = None;
        if beside {
            ui.horizontal_top(|ui| {
                listed = self.recipe_steps(ui, e, &steps, avail - column - gap);
                ui.add_space(gap - ui.spacing().item_spacing.x);
                ui.vertical(|ui| {
                    ui.set_width(column);
                    for (k, (text, on)) in buttons.iter().enumerate() {
                        let b = egui::Button::new(text).min_size(egui::vec2(column, 0.0));
                        press(k, ui.add_enabled(*on, b).clicked());
                    }
                });
            });
        } else {
            listed = self.recipe_steps(ui, e, &steps, avail);
            ui.horizontal_wrapped(|ui| {
                for (k, (text, on)) in buttons.iter().enumerate() {
                    let r = ui.add_enabled(*on, egui::Button::new(text));
                    super::settings_ui::reveal(&r);
                    press(k, r.clicked());
                }
            });
        }
        if let Some(s) = sel {
            ui.add_space(8.0);
            self.step_options(ui, &mut e.steps[s]);
        }
        let shown = Some(recipes::elide(&e.clean_name())).filter(|n| !n.is_empty());
        let shown = shown.unwrap_or_else(|| self.t("recipe-editor-title", &[]));
        if !e.steps.is_empty() {
            self.recipe_preview(ui, &mut e.preview, shown);
        }
        if let Some(op) = listed.or(op)
            && let Some(at) = e.apply(op)
        {
            self.say_step(e, at);
        }
    }

    /// The list of steps in its frame, `width` wide with it.
    fn recipe_steps(
        &self,
        ui: &mut egui::Ui,
        e: &mut RecipeEditor,
        name: &str,
        width: f32,
    ) -> Option<Op> {
        let p = theme::palette(ui.ctx());
        let frame = egui::Frame::NONE
            .stroke(egui::Stroke::new(1.0, p.control))
            .corner_radius(4.0)
            .inner_margin(2.0);
        let inner = width - frame.total_margin().sum().x;
        let failed = e.preview.failed();
        let rows: Vec<Row> = e
            .steps
            .iter()
            .enumerate()
            .map(|(i, s)| {
                // The one the preview stopped at.
                let mark = if failed == Some(i) { " ⚠" } else { "" };
                Row {
                    name: format!("{}. {}{mark}", i + 1, self.t(choice(s).0, &[])),
                    muted: false,
                }
            })
            .collect();
        let steps = &e.steps;
        let icon = |painter: &egui::Painter, rect: egui::Rect, k: usize| {
            if let Some(icon) = choice(&steps[k]).2.and_then(crate::icons::themed) {
                let width = crate::icons::stroke_width(p.high_contrast);
                crate::icons::paint(painter, rect, icon, p.text, width);
            }
        };
        let empty = self.t("recipe-no-steps", &[]);
        let list = &mut e.list;
        frame
            .show(ui, |ui| {
                ui.set_width(inner);
                list.show(ui, itemlist::steps_id(), name, inner, &rows, &empty, &icon)
            })
            .inner
    }

    /// What can be set of the selected step.
    fn step_options(&self, ui: &mut egui::Ui, step: &mut Step) {
        let action = self.t(choice(step).0, &[]);
        let tab_width = self.t("settings-tab-width", &[]);
        let spaces = |n: u8| self.t("status-indent-spaces", &[("count", i64::from(n).into())]);
        let digits = |n: u8| n.to_string();
        ui.horizontal_wrapped(|ui| match step {
            Step::JsonFormat { indent, tabs } => {
                // Tabs is one more choice after the widths.
                const TABS: u8 = 9;
                let mut value = if *tabs { TABS } else { *indent };
                let label = |n: u8| match n {
                    TABS => self.t("status-indent-tabs", &[]),
                    n => spaces(n),
                };
                let was = value;
                number(
                    ui,
                    "recipe-json-indent",
                    action,
                    &mut value,
                    1..=TABS,
                    &label,
                );
                if value != was {
                    *tabs = value == TABS;
                    if !*tabs {
                        *indent = value;
                    }
                }
            }
            Step::ConvertIndentation {
                to_tabs,
                indent,
                tab,
            } => {
                if *to_tabs {
                    number(ui, "recipe-indent", action.clone(), indent, 1..=16, &spaces);
                }
                ui.label(&tab_width);
                let name = format!("{action}: {tab_width}");
                number(ui, "recipe-tab", name, tab, 1..=16, &digits);
            }
            _ => {}
        });
    }
}

/// The least height of the part that scrolls.
const ROOM_MIN: f32 = 72.0;
