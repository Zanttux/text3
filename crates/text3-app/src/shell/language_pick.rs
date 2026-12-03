//! Choosing a tab's syntax language (#479): the rows of the status-bar
//! language menu and of the palette's Choose Syntax Language… list come
//! from [`Shell::language_rows`], so both always offer the same choices in
//! the same order.

use eframe::egui;
use text3_app::Editor;
use text3_app::workspace::TabId;
use text3_language::Language;

use super::{DataKind, Shell};
use crate::palette::{Entry, Mode};

/// A tab's language choice: `None` detects it automatically, `Some(None)`
/// is Plain Text, `Some(Some(l))` is `l`.
pub(super) type LangChoice = Option<Option<Language>>;

impl Shell {
    /// Every choice, in menu order: Detect automatically, Plain Text, then
    /// bundled and user languages by name.
    pub(super) fn language_rows(&self) -> Vec<(String, LangChoice)> {
        let all = self.languages_by_name();
        let mut rows = Vec::with_capacity(all.len() + 2);
        rows.push((self.t("language-auto", &[]), None));
        rows.push((self.t("language-plain", &[]), Some(None)));
        rows.extend(
            all.into_iter()
                .map(|l| (l.name().to_owned(), Some(Some(l)))),
        );
        rows
    }

    /// The tab's current choice.
    pub(super) fn language_choice(&self, id: TabId) -> LangChoice {
        self.lang_override.get(&id).cloned()
    }

    /// The row of `rows` that is the tab's current choice (row 0, Detect
    /// automatically, if it is no longer listed).
    pub(super) fn language_row(&self, id: TabId, rows: &[(String, LangChoice)]) -> usize {
        let current = self.language_choice(id);
        rows.iter().position(|(_, c)| *c == current).unwrap_or(0)
    }

    /// What automatic detection gives for a tab, as the status bar would
    /// show it.
    fn detected_label(&self, ed: &Editor) -> String {
        match self.detected_language(ed) {
            Some(l) => l.name().to_owned(),
            None => match Self::data_kind(ed) {
                Some(DataKind::Csv) => "CSV".to_owned(),
                Some(DataKind::Tsv) => "TSV".to_owned(),
                _ => self.t("language-plain", &[]),
            },
        }
    }

    /// Set the tab's language and highlight it again; nothing happens when
    /// it is already the choice.
    pub(super) fn choose_language(&mut self, id: TabId, choice: LangChoice) {
        if self.language_choice(id) == choice {
            return;
        }
        match choice {
            None => {
                self.lang_override.remove(&id);
            }
            Some(l) => {
                self.lang_override.insert(id, l);
            }
        }
        // Highlight again with the new language (and its keywords).
        self.requested.remove(&id);
        self.words.forget(id);
        self.spans.remove(&id);
        if let Some(t) = self.ws.position(id).and_then(|i| self.ws.tab_mut(i)) {
            t.editor.clear_syntax_folds();
        }
    }

    /// Tools › Choose Syntax Language…: the palette list, on the current
    /// choice. Edited `.language` files are read again, as when the
    /// status-bar menu opens.
    pub(super) fn open_language_pick(&mut self) {
        self.refresh_user_languages();
        let tab = self.ws.active().id;
        let rows = self.language_rows();
        let row = self.language_row(tab, &rows);
        self.lang_pick = Some(LanguagePick {
            tab,
            detected: self.detected_label(self.editor()),
            rows,
            generation: self.user_langs.generation,
        });
        self.palette.open_at(Mode::Language, row);
    }

    /// The palette list of [`Mode::Language`]. The Detect automatically
    /// row shows, muted, what detection gives.
    pub(super) fn language_palette(&mut self, ctx: &egui::Context) {
        // For the tab it was opened on only: another tab closes it.
        let Some(mut pick) = self
            .lang_pick
            .take()
            .filter(|p| p.tab == self.ws.active().id)
        else {
            self.palette.open = false;
            return;
        };
        // The languages were read again meanwhile (the read started on
        // opening): list them as they are now, and while nothing is typed
        // keep the tab's choice selected (a user language may have moved,
        // or gone, which makes the tab automatic again).
        if pick.generation != self.user_langs.generation {
            pick.generation = self.user_langs.generation;
            pick.rows = self.language_rows();
            pick.detected = self.detected_label(self.editor());
            if self.palette.query().is_empty() {
                self.palette.select(self.language_row(pick.tab, &pick.rows));
            }
        }
        let entries: Vec<Entry<usize>> = pick
            .rows
            .iter()
            .enumerate()
            .map(|(i, (label, _))| Entry {
                action: i,
                label: label.clone(),
                shortcut: if i == 0 {
                    pick.detected.clone()
                } else {
                    String::new()
                },
                enabled: true,
            })
            .collect();
        let hint = self.t("language-pick-hint", &[]);
        if let Some(i) = self.palette.show(ctx, &entries, &hint)
            && let Some((_, choice)) = pick.rows.get(i)
        {
            self.choose_language(pick.tab, choice.clone());
        }
        if self.palette.open {
            self.lang_pick = Some(pick);
        }
    }
}

/// The open Choose Syntax Language… list: its tab, and its rows as of the
/// languages read last.
pub(super) struct LanguagePick {
    tab: TabId,
    rows: Vec<(String, LangChoice)>,
    /// What detection gives the tab, shown on the Detect automatically row.
    detected: String,
    /// [`super::user_languages::UserLanguages::generation`] of `rows`.
    generation: u64,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::menu::MenuAction;
    use egui::accesskit::{Node, Role, Toggled};
    use std::path::Path;
    use text3_app::settings::Settings;
    use text3_app::workspace::Workspace;
    use text3_i18n::Localizer;
    use text3_language::Lang;

    const PASCAL: &str = "name = Pascal\nextensions = pas\nkeywords = begin end\n";

    fn shell(cfg: &Path) -> Shell {
        Shell::new(
            Workspace::new(None),
            Localizer::new(&["en-US"]).unwrap(),
            Vec::new(),
            0,
            None,
            Settings::default(),
            Some(cfg.to_path_buf()),
        )
    }

    /// A shell with a user language and `code.py` open.
    fn harness() -> (Harness, tempfile::TempDir) {
        let cfg = tempfile::tempdir().unwrap();
        let dir = cfg.path().join(text3_app::languages::FOLDER);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("pascal.language"), PASCAL).unwrap();
        let file = cfg.path().join("code.py");
        std::fs::write(&file, "def f():\n    pass\n").unwrap();
        let mut h = Harness {
            shell: shell(cfg.path()),
            ctx: egui::Context::default(),
            time: 0.0,
        };
        h.ctx.enable_accesskit();
        h.shell.start_user_languages(&h.ctx);
        h.settle();
        h.shell.open(&file);
        h.frame(Vec::new());
        (h, cfg)
    }

    struct Harness {
        shell: Shell,
        ctx: egui::Context,
        time: f64,
    }

    impl Harness {
        fn settle(&mut self) {
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
            while self.shell.user_langs.is_loading() {
                assert!(std::time::Instant::now() < deadline, "no result");
                std::thread::sleep(std::time::Duration::from_millis(2));
                self.shell.poll_user_languages();
            }
        }

        /// One frame of the status bar and, while open, the palette.
        fn frame(&mut self, events: Vec<egui::Event>) -> Vec<Node> {
            self.time += 0.05;
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1000.0, 700.0),
                )),
                time: Some(self.time),
                events,
                ..Default::default()
            };
            let shell = &mut self.shell;
            let mut out = self.ctx.run_ui(input, |ui| {
                let ctx = ui.ctx().clone();
                egui::Panel::bottom("status").show(ui, |ui| shell.status_bar(ui));
                if shell.palette.open && shell.palette.mode != Mode::Commands {
                    shell.goto_palette(&ctx);
                }
                shell.focus.end_frame(&ctx);
            });
            out.textures_delta.clear();
            out.platform_output
                .accesskit_update
                .map(|u| u.nodes.into_iter().map(|(_, n)| n).collect())
                .unwrap_or_default()
        }

        fn key(&mut self, key: egui::Key) -> Vec<Node> {
            self.frame(vec![egui::Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }])
        }

        fn click(&mut self, id: egui::Id) -> Vec<Node> {
            let at = self.ctx.read_response(id).unwrap().rect.center();
            let button = |pressed| egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            self.frame(vec![egui::Event::PointerMoved(at)]);
            self.frame(vec![button(true)]);
            self.frame(vec![button(false)]);
            self.frame(Vec::new())
        }

        /// Run the command and draw the list's first shown frame.
        fn pick(&mut self) -> Vec<Node> {
            let ctx = self.ctx.clone();
            self.shell.dispatch(MenuAction::ChooseLanguage, &ctx);
            self.settle();
            assert!(self.shell.palette.open);
            // The palette's very first frame is an invisible sizing pass.
            let nodes = self.frame(Vec::new());
            if nodes.iter().any(|n| n.role() == Role::ListBox) {
                nodes
            } else {
                self.frame(Vec::new())
            }
        }

        /// Run the command and draw the list before the languages folder
        /// read it starts is used.
        fn pick_unsettled(&mut self) -> Vec<Node> {
            let ctx = self.ctx.clone();
            self.shell.dispatch(MenuAction::ChooseLanguage, &ctx);
            assert!(self.shell.user_langs.is_loading(), "a read started");
            self.frame(Vec::new());
            self.frame(Vec::new())
        }

        fn status_language(&self) -> String {
            let s = &self.shell;
            let id = s.ws.active().id;
            s.language(id, s.editor())
                .map_or_else(|| s.t("language-plain", &[]), |l| l.name().to_owned())
        }
    }

    fn top(n: &Node) -> f64 {
        n.bounds().map_or(f64::MAX, |b| b.y0)
    }

    /// The list's options, top to bottom.
    fn options(nodes: &[Node]) -> Vec<&Node> {
        let mut o: Vec<&Node> = nodes
            .iter()
            .filter(|n| n.role() == Role::ListBoxOption)
            .collect();
        o.sort_by(|a, b| top(a).total_cmp(&top(b)));
        o
    }

    fn selected(nodes: &[Node]) -> &Node {
        let sel: Vec<&Node> = options(nodes)
            .into_iter()
            .filter(|n| n.is_selected() == Some(true))
            .collect();
        assert_eq!(sel.len(), 1, "one selected option");
        sel[0]
    }

    fn field(nodes: &[Node], hint: &str) -> egui::accesskit::Rect {
        nodes
            .iter()
            .find(|n| n.role() != Role::ListBox && n.label() == Some(hint))
            .and_then(Node::bounds)
            .expect("the filter field")
    }

    /// The command is in Tools after Indentation, found by "syntax" and
    /// by "lang" in the palette, and off for viewer tabs.
    #[test]
    fn the_command_is_in_tools_and_found_by_syntax_and_lang() {
        let cfg = tempfile::tempdir().unwrap();
        let mut s = shell(cfg.path());
        let label = s.t(MenuAction::ChooseLanguage.label_id(), &[]);
        assert_eq!(label, "Choose Syntax Language…");
        let labels: Vec<String> = MenuAction::ALL
            .iter()
            .map(|a| s.t(a.label_id(), &[]).trim_end_matches('…').to_owned())
            .collect();
        let at = MenuAction::ALL
            .iter()
            .position(|a| *a == MenuAction::ChooseLanguage)
            .unwrap();
        for query in ["syntax", "lang"] {
            let ranked = text3_app::fuzzy::rank(query, &labels);
            assert!(ranked.contains(&at), "{query}");
        }
        assert!(
            ranked_first(&labels, "syntax lang") == at,
            "the best match for “syntax lang”"
        );
        assert_eq!(
            MenuAction::ChooseLanguage.shortcut(&s.settings.keymap),
            None,
            "no default shortcut"
        );
        assert!(s.enabled(MenuAction::ChooseLanguage));
        s.ws.active_mut().viewer = true;
        assert!(!s.enabled(MenuAction::ChooseLanguage));
    }

    fn ranked_first(labels: &[String], query: &str) -> usize {
        text3_app::fuzzy::rank(query, labels)[0]
    }

    /// One list for both: the palette's rows are the status-bar menu's,
    /// in its order, with a user language among the bundled ones.
    #[test]
    fn the_palette_and_the_menu_list_the_same_rows() {
        let (mut h, _cfg) = harness();
        let rows: Vec<String> = h.shell.language_rows().into_iter().map(|r| r.0).collect();
        assert_eq!(rows[..2], ["Detect automatically", "Plain Text"]);
        assert_eq!(rows.len(), Lang::BY_NAME.len() + 3);
        assert!(rows.iter().any(|r| r == "Pascal"), "the user language");
        // The palette: the Detect row shows what detection gives.
        let nodes = h.pick();
        let names: Vec<String> = options(&nodes)
            .iter()
            .map(|n| n.label().unwrap_or_default().to_owned())
            .collect();
        let mut expected = rows.clone();
        expected[0] = "Detect automatically  Python".to_owned();
        assert_eq!(names, expected);
        h.key(egui::Key::Escape);
        // The menu, top to bottom above the status bar.
        let lang = h.shell.focus.last.status[2];
        let bar_top = h.ctx.read_response(lang).unwrap().rect.min.y as f64;
        let nodes = h.click(lang);
        let mut items: Vec<&Node> = nodes
            .iter()
            .filter(|n| n.role() == Role::Button && top(n) < bar_top)
            .filter(|n| n.label().is_some_and(|l| rows.iter().any(|r| r == l)))
            .collect();
        items.sort_by(|a, b| top(a).total_cmp(&top(b)));
        let menu: Vec<String> = items
            .iter()
            .filter_map(|n| n.label().map(str::to_owned))
            .collect();
        // Rows scrolled out of the menu's list have no nodes: the shown
        // ones are the first rows, in the same order.
        assert!(menu.len() >= 10, "{menu:?}");
        assert_eq!(menu[..], rows[..menu.len()]);
    }

    /// The full keyboard round: the list opens on the current choice,
    /// Enter without typing and Esc change nothing, typing and Enter
    /// choose, and the status bar follows.
    #[test]
    fn choose_syntax_language_from_the_palette() {
        let (mut h, _cfg) = harness();
        let hint = "Type to filter syntax languages";
        let nodes = h.pick();
        assert!(
            nodes
                .iter()
                .any(|n| n.role() == Role::ListBox && n.label() == Some(hint)),
            "the list box is named by its hint"
        );
        assert_eq!(
            selected(&nodes).label(),
            Some("Detect automatically  Python"),
            "an automatic tab opens on Detect automatically"
        );
        // Enter without typing keeps automatic detection.
        h.key(egui::Key::Enter);
        assert!(!h.shell.palette.open);
        assert_eq!(h.shell.language_choice(h.shell.ws.active().id), None);
        assert!(h.shell.lang_override.is_empty());
        // Type and choose: the tab and the status bar follow.
        h.pick();
        h.frame(vec![egui::Event::Text("pasc".into())]);
        let nodes = h.frame(Vec::new());
        assert_eq!(selected(&nodes).label(), Some("Pascal"));
        h.key(egui::Key::Enter);
        assert!(!h.shell.palette.open);
        assert_eq!(h.status_language(), "Pascal");
        let nodes = h.frame(Vec::new());
        assert!(
            nodes
                .iter()
                .any(|n| n.role() == Role::Button && n.label() == Some("Pascal")),
            "the status bar shows the choice"
        );
        // It opens on Pascal now, scrolled into view below the field.
        let nodes = h.pick();
        let sel = selected(&nodes);
        assert_eq!(sel.label(), Some("Pascal"));
        let f = field(&nodes, hint);
        let b = sel.bounds().unwrap();
        assert!(b.y0 >= f.y1 && b.y1 <= f.y1 + 12.0 * 40.0, "{b:?} {f:?}");
        let first = options(&nodes)[0].bounds().unwrap();
        assert!(
            first.y1 <= f.y1,
            "scrolled: the first row is above the list"
        );
        // Esc changes nothing, closes the list and gives the editor the
        // keyboard focus back.
        h.frame(vec![egui::Event::Text("plain".into())]);
        let tab = h.shell.ws.active().id;
        h.shell.active_view(tab).take_focus_request();
        h.key(egui::Key::Escape);
        assert!(!h.shell.palette.open);
        assert!(
            h.shell.active_view(tab).take_focus_request(),
            "the editor asks for the focus"
        );
        h.frame(Vec::new());
        assert_eq!(h.status_language(), "Pascal");
        // Plain Text, then back to automatic.
        h.pick();
        h.frame(vec![egui::Event::Text("plain".into())]);
        h.key(egui::Key::Enter);
        let id = h.shell.ws.active().id;
        assert_eq!(h.shell.language_choice(id), Some(None));
        assert_eq!(h.status_language(), "Plain Text");
        let nodes = h.pick();
        assert_eq!(selected(&nodes).label(), Some("Plain Text"));
        h.frame(vec![egui::Event::Text("detect".into())]);
        h.key(egui::Key::Enter);
        assert_eq!(h.shell.language_choice(id), None);
        assert_eq!(h.status_language(), "Python");
    }

    /// The folder read that opening starts ends while the list is shown:
    /// a language added before the tab's choice does not move the
    /// selection off it, and Enter keeps the choice.
    #[test]
    fn a_language_read_while_the_list_is_open_keeps_the_selection() {
        let (mut h, cfg) = harness();
        let id = h.shell.ws.active().id;
        h.shell
            .choose_language(id, Some(Some(Language::Builtin(Lang::Python))));
        let dir = cfg.path().join(text3_app::languages::FOLDER);
        std::fs::write(dir.join("ada.language"), "name = Ada\nextensions = adb\n").unwrap();
        let nodes = h.pick_unsettled();
        assert_eq!(selected(&nodes).label(), Some("Python"));
        h.settle();
        let nodes = h.frame(Vec::new());
        assert!(options(&nodes).iter().any(|n| n.label() == Some("Ada")));
        assert_eq!(selected(&nodes).label(), Some("Python"));
        h.key(egui::Key::Enter);
        assert!(!h.shell.palette.open);
        assert_eq!(h.status_language(), "Python");
    }

    /// The tab's user language is removed while the list is open: the tab
    /// is automatic again, and so is the selection.
    #[test]
    fn a_removed_user_language_selects_detect_automatically() {
        let (mut h, cfg) = harness();
        let id = h.shell.ws.active().id;
        let pascal = h.shell.user_langs.list[0].clone();
        h.shell
            .choose_language(id, Some(Some(Language::User(pascal))));
        let dir = cfg.path().join(text3_app::languages::FOLDER);
        std::fs::remove_file(dir.join("pascal.language")).unwrap();
        let nodes = h.pick_unsettled();
        assert_eq!(selected(&nodes).label(), Some("Pascal"));
        h.settle();
        let nodes = h.frame(Vec::new());
        assert!(!options(&nodes).iter().any(|n| n.label() == Some("Pascal")));
        assert_eq!(
            selected(&nodes).label(),
            Some("Detect automatically  Python")
        );
        h.key(egui::Key::Enter);
        assert_eq!(h.shell.language_choice(id), None);
        assert_eq!(h.status_language(), "Python");
    }

    /// The list belongs to the tab it was opened on: switching tabs
    /// closes it, and nothing is chosen for either tab.
    #[test]
    fn another_tab_closes_the_list() {
        let (mut h, cfg) = harness();
        let first = h.shell.ws.active().id;
        h.pick();
        h.frame(vec![egui::Event::Text("rust".into())]);
        let other = cfg.path().join("notes.md");
        std::fs::write(&other, "# Notes\n").unwrap();
        h.shell.open(&other);
        let second = h.shell.ws.active().id;
        assert_ne!(first, second);
        h.key(egui::Key::Enter);
        assert!(!h.shell.palette.open);
        assert!(h.shell.lang_pick.is_none());
        assert!(h.shell.lang_override.is_empty(), "nothing chosen");
    }

    /// #481: the status-bar menu opens with the current language in view,
    /// even far down the list.
    #[test]
    fn the_language_menu_opens_on_the_current_language() {
        let (mut h, _cfg) = harness();
        let id = h.shell.ws.active().id;
        let last = h.shell.languages_by_name().pop().unwrap();
        let name = last.name().to_owned();
        h.shell.choose_language(id, Some(Some(last)));
        h.frame(Vec::new());
        let lang = h.shell.focus.last.status[2];
        let bar_top = h.ctx.read_response(lang).unwrap().rect.min.y as f64;
        let nodes = h.click(lang);
        let in_menu = |label: &str| {
            nodes
                .iter()
                .find(|n| n.role() == Role::Button && n.label() == Some(label) && top(n) < bar_top)
                .and_then(Node::bounds)
                .unwrap_or_else(|| panic!("{label} in the menu"))
        };
        let current = nodes
            .iter()
            .find(|n| {
                n.role() == Role::Button
                    && n.toggled() == Some(Toggled::True)
                    && n.label() == Some(name.as_str())
            })
            .and_then(Node::bounds)
            .expect("the current language is marked");
        // Between the fixed rows above the list and the folder item
        // below it: inside the 320 px list, not scrolled away.
        // The rows shown around it are the list's last rows, in order.
        let rows: Vec<String> = h.shell.language_rows().into_iter().map(|r| r.0).collect();
        let mut shown: Vec<&Node> = nodes
            .iter()
            .filter(|n| n.role() == Role::Button && top(n) < bar_top)
            .filter(|n| n.label().is_some_and(|l| rows[2..].iter().any(|r| r == l)))
            .collect();
        shown.sort_by(|a, b| top(a).total_cmp(&top(b)));
        let shown: Vec<String> = shown
            .iter()
            .filter_map(|n| n.label().map(str::to_owned))
            .collect();
        assert!(shown.len() >= 10, "{shown:?}");
        assert_eq!(shown[..], rows[rows.len() - shown.len()..]);
        let plain = in_menu("Plain Text");
        let folder = in_menu("Open Languages Folder");
        assert!(
            current.y0 > plain.y1 && current.y1 < folder.y0,
            "{current:?} between {plain:?} and {folder:?}"
        );
    }
}
