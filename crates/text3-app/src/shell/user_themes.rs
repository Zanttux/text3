//! Colour themes in the shell (#501): before the first frame only the
//! chosen user theme's file is read (none for a bundled theme); the
//! themes folder is listed on a `text3-themes` thread when Settings ›
//! Appearance is shown, and again when the window regains focus while it
//! is shown. The result is used on a later frame.

use std::sync::mpsc::{Receiver, TryRecvError};

use crate::themes::{self, ThemeEntry, ThemeError};

use super::Shell;

type List = (Vec<ThemeEntry>, Vec<ThemeError>);

#[derive(Default)]
pub(super) struct UserThemes {
    /// Bundled and user colour themes: until the folder is read, the
    /// bundled ones and the chosen user theme.
    pub list: Vec<ThemeEntry>,
    /// User theme files that failed.
    pub errors: Vec<ThemeError>,
    /// The read of the folder in progress: its result arrives here.
    loading: Option<Receiver<List>>,
    /// Read again once the current read is done.
    again: bool,
    /// Settings › Appearance was shown last frame.
    shown: bool,
    /// Reads used (tests).
    #[cfg(test)]
    used: usize,
}

impl UserThemes {
    /// A read of the folder is running (tests).
    #[cfg(test)]
    pub(super) fn is_loading(&self) -> bool {
        self.loading.is_some()
    }
}

impl Shell {
    /// The first frame's themes: the bundled ones and the chosen user
    /// theme's file, without listing the folder.
    pub(super) fn load_chosen_theme(&mut self) {
        let (list, errors) = themes::chosen(
            self.settings_dir.as_deref(),
            self.settings.color_theme.as_deref(),
        );
        self.themes.list = list;
        self.themes.errors = errors;
        // A chosen user theme not found by its file name (missing for now,
        // or a name the settings cannot spell): look for it in the folder,
        // in the background.
        let user = self
            .settings
            .color_theme
            .as_deref()
            .is_some_and(|id| id.starts_with("user:"));
        if user && self.chosen_palette().is_none() && self.themes.errors.is_empty() {
            self.read_themes();
        }
    }

    /// List and read the themes folder on a background thread. One read at
    /// a time: one asked for meanwhile follows the current one.
    pub(super) fn read_themes(&mut self) {
        if self.themes.loading.is_some() {
            self.themes.again = true;
            return;
        }
        let dir = self.settings_dir.clone();
        let keep = self.settings.color_theme.clone();
        let ctx = self.ctx.clone();
        let (tx, rx) = std::sync::mpsc::channel();
        let spawned = std::thread::Builder::new()
            .name("text3-themes".into())
            .spawn(move || {
                // Sent before the repaint, so that frame finds it.
                let _ = tx.send(themes::all_keeping(dir.as_deref(), keep.as_deref()));
                ctx.request_repaint();
            });
        match spawned {
            Ok(_) => self.themes.loading = Some(rx),
            // No thread: read here rather than show no user themes.
            Err(_) => self.use_themes(themes::all_keeping(
                self.settings_dir.as_deref(),
                self.settings.color_theme.as_deref(),
            )),
        }
    }

    /// Use a finished read, if any. Nothing is polled while it runs: the
    /// thread asks for a repaint when it is done.
    pub(super) fn poll_themes(&mut self) {
        let Some(rx) = &self.themes.loading else {
            return;
        };
        let list = match rx.try_recv() {
            Ok(list) => Some(list),
            Err(TryRecvError::Empty) => return,
            // The thread ended without a result (it panicked).
            Err(TryRecvError::Disconnected) => None,
        };
        self.themes.loading = None;
        if let Some(list) = list {
            self.use_themes(list);
        }
        if std::mem::take(&mut self.themes.again) {
            self.read_themes();
        }
    }

    /// Settings › Appearance is shown this frame (or not): read the folder
    /// when it is shown anew.
    pub(super) fn appearance_shown(&mut self, shown: bool) {
        if shown && !self.themes.shown {
            self.read_themes();
        }
        self.themes.shown = shown;
    }

    /// The window regained focus or the system theme changed: read the
    /// folder again while Settings › Appearance is shown, for themes
    /// edited meanwhile.
    pub(super) fn themes_maybe_edited(&mut self) {
        if self.themes.shown {
            self.read_themes();
        }
    }

    /// Use a fresh read of the folder, and apply the chosen theme again
    /// when its colours changed (#394): `apply_theme` only notices a
    /// different choice, not an edited file.
    fn use_themes(&mut self, (list, errors): List) {
        let before = self.chosen_palette().copied();
        self.themes.list = list;
        self.themes.errors = errors;
        if before != self.chosen_palette().copied() {
            self.applied_theme = None;
        }
        #[cfg(test)]
        {
            self.themes.used += 1;
        }
        self.ctx.request_repaint();
    }

    /// Read the folder and wait for it (tests).
    #[cfg(test)]
    pub(super) fn reload_themes(&mut self) {
        self.read_themes();
        while self.themes.is_loading() {
            std::thread::sleep(std::time::Duration::from_millis(1));
            self.poll_themes();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::*;
    use crate::themes::{self, BUNDLED, folder_reads};

    fn shell_in(dir: &std::path::Path, chosen: Option<&str>) -> Shell {
        let settings = Settings {
            color_theme: chosen.map(str::to_owned),
            ..Settings::default()
        };
        Shell::new(
            Workspace::new(None),
            Localizer::new(&["en-US"]).unwrap(),
            Vec::new(),
            0,
            None,
            settings,
            Some(dir.to_path_buf()),
        )
    }

    fn themes_dir() -> tempfile::TempDir {
        let d = tempfile::tempdir().unwrap();
        let t = d.path().join("themes");
        std::fs::create_dir(&t).unwrap();
        std::fs::write(t.join("ocean.theme"), "name = Ocean\ncanvas = #001122\n").unwrap();
        std::fs::write(t.join("sand.theme"), "name = Sand\ndark = false\n").unwrap();
        std::fs::write(t.join("broken.theme"), "name = Broken\ncanvas = blue\n").unwrap();
        d
    }

    /// One frame of the whole window.
    fn run(ctx: &egui::Context, shell: &mut Shell) {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(900.0, 700.0),
            )),
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| {
            let ctx = ui.ctx().clone();
            // In `update`'s order.
            shell.poll_themes();
            shell.settings_window(&ctx);
            // The palette override is per test thread in tests (#571).
            shell.apply_theme(&ctx);
        });
        out.textures_delta.clear();
    }

    /// The canvas of the theme applied, checked against the palette the
    /// window draws with (`None`: a Text³ theme is drawn).
    fn drawn(ctx: &egui::Context, s: &Shell) -> Option<egui::Color32> {
        let applied = s.applied_theme.as_ref()?;
        assert_eq!(applied.1, s.settings.color_theme, "the choice is applied");
        let canvas = s.chosen_palette().map(|p| p.canvas);
        let painted = *crate::theme::palette(ctx);
        match canvas {
            Some(c) => assert_eq!(painted.canvas, c, "the palette drawn"),
            None => assert!(
                [
                    crate::theme::LIGHT,
                    crate::theme::DARK,
                    crate::theme::HIGH_CONTRAST,
                    crate::theme::LIGHT_HIGH_CONTRAST,
                ]
                .contains(&painted),
                "a Text³ theme is drawn"
            ),
        }
        canvas
    }

    /// Frames until the folder's read is used (it runs on its own
    /// thread).
    fn run_until_read(ctx: &egui::Context, shell: &mut Shell) {
        for _ in 0..500 {
            run(ctx, shell);
            if !shell.themes.is_loading() {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        panic!("the themes folder was not read");
    }

    /// The chosen user theme is applied on the first frame, from its own
    /// file: the folder is not listed on the UI thread at start (#501).
    #[test]
    fn chosen_user_theme_is_applied_on_the_first_frame_without_the_folder() {
        let d = themes_dir();
        let ctx = egui::Context::default();
        let mut s = shell_in(d.path(), Some("user:ocean"));
        let reads = folder_reads();
        run(&ctx, &mut s);
        assert_eq!(folder_reads(), reads, "no listing of the folder here");
        assert!(!s.themes.is_loading(), "nor in the background at start");
        assert_eq!(s.themes.list.len(), BUNDLED.len() + 1);
        assert_eq!(
            drawn(&ctx, &s),
            Some(egui::Color32::from_rgb(0x00, 0x11, 0x22)),
            "Ocean is drawn"
        );
        // Later frames read nothing either while Settings is closed.
        run(&ctx, &mut s);
        assert!(!s.themes.is_loading());
        assert_eq!(folder_reads(), reads);
    }

    /// A bundled theme or none: nothing is read at start.
    #[test]
    fn bundled_choice_reads_no_file_at_start() {
        let d = themes_dir();
        let ctx = egui::Context::default();
        let mut s = shell_in(d.path(), Some("nord"));
        let reads = folder_reads();
        run(&ctx, &mut s);
        assert_eq!(s.themes.list.len(), BUNDLED.len());
        assert!(s.themes.errors.is_empty());
        assert!(!s.themes.is_loading());
        assert_eq!(folder_reads(), reads);
    }

    /// Settings › Appearance lists every theme once the background read
    /// is done, with the broken file's error, and the folder is still not
    /// listed on the UI thread.
    #[test]
    fn the_list_loads_in_the_background_when_appearance_is_shown() {
        let d = themes_dir();
        let ctx = egui::Context::default();
        let mut s = shell_in(d.path(), Some("user:ocean"));
        let reads = folder_reads();
        run(&ctx, &mut s);
        s.settings_open = true;
        s.settings_tab = SettingsTab::Appearance;
        run(&ctx, &mut s);
        assert!(
            s.themes.is_loading() || s.themes.list.len() == BUNDLED.len() + 2,
            "the read started"
        );
        run_until_read(&ctx, &mut s);
        let ids: Vec<&str> = s.themes.list.iter().map(|t| t.id.as_str()).collect();
        assert!(ids.contains(&"user:ocean") && ids.contains(&"user:sand"));
        assert_eq!(s.themes.list.len(), BUNDLED.len() + 2);
        assert_eq!(s.themes.errors.len(), 1);
        assert_eq!(s.themes.errors[0].file(), "broken.theme");
        assert_eq!(folder_reads(), reads, "read on its own thread");
        assert_eq!(
            drawn(&ctx, &s),
            Some(egui::Color32::from_rgb(0x00, 0x11, 0x22)),
            "Ocean stays"
        );

        // Shown on: not read again every frame.
        run(&ctx, &mut s);
        assert!(!s.themes.is_loading());
        // Shown again after closing: read again, for files edited
        // meanwhile.
        s.settings_open = false;
        run(&ctx, &mut s);
        std::fs::write(
            d.path().join("themes/ocean.theme"),
            "name = Ocean\ncanvas = #334455\n",
        )
        .unwrap();
        s.settings_open = true;
        run(&ctx, &mut s);
        run_until_read(&ctx, &mut s);
        assert_eq!(
            drawn(&ctx, &s),
            Some(egui::Color32::from_rgb(0x33, 0x44, 0x55)),
            "the edited theme is applied again"
        );
    }

    /// A chosen theme that is broken falls back to the plain theme at
    /// start, and its error is shown once Appearance reads the folder.
    #[test]
    fn a_broken_chosen_theme_is_reported() {
        let d = themes_dir();
        let ctx = egui::Context::default();
        let mut s = shell_in(d.path(), Some("user:broken"));
        run(&ctx, &mut s);
        assert_eq!(s.themes.list.len(), BUNDLED.len());
        assert_eq!(s.themes.errors[0].file(), "broken.theme");
        s.settings_open = true;
        s.settings_tab = SettingsTab::Appearance;
        run(&ctx, &mut s);
        run_until_read(&ctx, &mut s);
        assert_eq!(s.themes.errors.len(), 1);
        let shown = s.theme_error(&s.themes.errors[0]);
        assert!(shown.contains("broken.theme"), "{shown}");
    }

    /// A read asked for while one runs follows it (the window regained
    /// focus with Appearance shown): the later edit is not lost.
    #[test]
    fn a_read_asked_for_meanwhile_follows() {
        let d = themes_dir();
        let ctx = egui::Context::default();
        let mut s = shell_in(d.path(), None);
        run(&ctx, &mut s);
        s.settings_open = true;
        s.settings_tab = SettingsTab::Appearance;
        run(&ctx, &mut s);
        // Started this frame, used no earlier than the next one.
        assert!(s.themes.is_loading());
        std::fs::write(d.path().join("themes/new.theme"), "name = New\n").unwrap();
        s.themes_maybe_edited();
        assert!(s.themes.again, "a second read is queued");
        run_until_read(&ctx, &mut s);
        assert_eq!(s.themes.used, 2);
        assert!(!s.themes.again);
        assert!(s.themes.list.iter().any(|t| t.id == "user:new"));
    }

    /// A chosen user theme whose file is not there at start is looked for
    /// in the folder in the background, and drawn once it is found.
    #[test]
    fn a_chosen_theme_not_found_at_start_is_looked_for() {
        let d = themes_dir();
        let ctx = egui::Context::default();
        let mut s = shell_in(d.path(), Some("user:later"));
        let reads = folder_reads();
        run(&ctx, &mut s);
        assert_eq!(drawn(&ctx, &s), None, "the plain theme meanwhile");
        assert!(
            s.themes.is_loading(),
            "the folder is read in the background"
        );
        run_until_read(&ctx, &mut s);
        assert_eq!(folder_reads(), reads, "not on this thread");
        assert_eq!(drawn(&ctx, &s), None, "still missing");

        std::fs::write(
            d.path().join("themes/later.theme"),
            "name = Later\ncanvas = #102030\n",
        )
        .unwrap();
        s.reload_themes();
        assert_eq!(s.applied_theme, None, "applied again once found");
        run(&ctx, &mut s);
        assert_eq!(
            drawn(&ctx, &s),
            Some(egui::Color32::from_rgb(0x10, 0x20, 0x30))
        );
    }

    /// Linux: a file name that is not UTF-8 cannot be opened by its id
    /// (the id holds replacement characters); the background read finds
    /// it and draws it.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_theme_with_a_non_utf8_file_name_is_drawn_after_the_read() {
        use std::os::unix::ffi::OsStrExt;
        let d = themes_dir();
        let name = std::ffi::OsStr::from_bytes(b"caf\xe9.theme");
        std::fs::write(
            d.path().join("themes").join(name),
            "name = Cafe\ncanvas = #405060\n",
        )
        .unwrap();
        let id = format!("user:{}", String::from_utf8_lossy(b"caf\xe9"));
        let ctx = egui::Context::default();
        let mut s = shell_in(d.path(), Some(&id));
        run(&ctx, &mut s);
        assert!(s.themes.is_loading());
        run_until_read(&ctx, &mut s);
        assert_eq!(
            drawn(&ctx, &s),
            Some(egui::Color32::from_rgb(0x40, 0x50, 0x60))
        );
    }

    /// The chosen theme stays drawn when the folder is read although its
    /// file is past the first 100, which are all that is listed.
    #[test]
    fn a_chosen_theme_past_the_file_limit_stays_drawn() {
        let d = tempfile::tempdir().unwrap();
        let t = d.path().join("themes");
        std::fs::create_dir(&t).unwrap();
        for i in 0..themes::MAX_FILES + 2 {
            std::fs::write(t.join(format!("t{i:03}.theme")), format!("name = T{i}\n")).unwrap();
        }
        let last = format!("t{:03}", themes::MAX_FILES + 1);
        std::fs::write(
            t.join(format!("{last}.theme")),
            "name = Last\ncanvas = #123456\n",
        )
        .unwrap();
        let ctx = egui::Context::default();
        let mut s = shell_in(d.path(), Some(&format!("user:{last}")));
        run(&ctx, &mut s);
        let canvas = Some(egui::Color32::from_rgb(0x12, 0x34, 0x56));
        assert_eq!(drawn(&ctx, &s), canvas);
        s.settings_open = true;
        s.settings_tab = SettingsTab::Appearance;
        run(&ctx, &mut s);
        run_until_read(&ctx, &mut s);
        assert_eq!(drawn(&ctx, &s), canvas, "kept after the read");
        let files: Vec<&str> = s.themes.errors.iter().map(|e| e.file()).collect();
        assert_eq!(files, [format!("t{:03}.theme", themes::MAX_FILES)]);
    }

    /// A case-insensitive file system (macOS, Windows): the chosen
    /// `user:ocean` opens `Ocean.theme` at start and stays drawn, listed
    /// once, when the folder is read.
    #[test]
    fn a_chosen_theme_differing_in_case_stays_drawn() {
        let d = tempfile::tempdir().unwrap();
        let t = d.path().join("themes");
        std::fs::create_dir(&t).unwrap();
        std::fs::write(t.join("Ocean.theme"), "name = Ocean\ncanvas = #001122\n").unwrap();
        if !t.join("ocean.theme").exists() {
            return; // A case-sensitive file system: nothing to keep.
        }
        let ctx = egui::Context::default();
        let mut s = shell_in(d.path(), Some("user:ocean"));
        run(&ctx, &mut s);
        let canvas = Some(egui::Color32::from_rgb(0x00, 0x11, 0x22));
        assert_eq!(drawn(&ctx, &s), canvas);
        s.settings_open = true;
        s.settings_tab = SettingsTab::Appearance;
        run(&ctx, &mut s);
        run_until_read(&ctx, &mut s);
        assert_eq!(drawn(&ctx, &s), canvas, "kept after the read");
        let users: Vec<&str> = s
            .themes
            .list
            .iter()
            .filter(|t| t.id.starts_with("user:"))
            .map(|t| t.id.as_str())
            .collect();
        assert_eq!(users, ["user:ocean"], "listed once");
    }
}
