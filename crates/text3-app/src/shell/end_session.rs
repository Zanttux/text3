//! The end of a Windows session (log-off, shutdown, restart; #603).
//!
//! winit 0.30 does not handle `WM_QUERYENDSESSION` or `WM_ENDSESSION`, so
//! Windows ended Text³ without `on_exit`: unsaved changes since the last
//! checkpoint, the session and a local-history record still being written
//! were lost. The title bar's window procedure (text3-platform) now runs
//! the work registered here when the session ends, before it returns.
//!
//! That procedure runs on the UI thread between frames, while eframe owns
//! the app, so the window gets the shell through an `Rc<RefCell<_>>`
//! ([`Shared`]) instead of `Box<Shell>`. When the shell is borrowed (a
//! message delivered inside a frame, as while a native file dialog is
//! open), the work is skipped: what the periodic checkpoints wrote stays.

use std::cell::RefCell;
use std::rc::{Rc, Weak};

use eframe::egui;

use super::Shell;

/// The shell, shared between eframe and the end-of-session work.
pub(crate) struct Shared(Rc<RefCell<Shell>>);

/// The app eframe runs: on Windows the shell is also reachable at the end
/// of the session; elsewhere it is the shell itself.
pub(crate) fn app(shell: Shell) -> Box<dyn eframe::App> {
    #[cfg(windows)]
    {
        let shared = Rc::new(RefCell::new(shell));
        text3_platform::on_end_session(work(Rc::downgrade(&shared)));
        Box::new(Shared(shared))
    }
    #[cfg(not(windows))]
    Box::new(shell)
}

/// What the window procedure runs when the session ends: the shell's
/// [`Shell::end_session`], if the shell is still there and not borrowed.
#[cfg_attr(not(windows), allow(dead_code))]
fn work(shell: Weak<RefCell<Shell>>) -> impl FnMut(&dyn Fn(&str)) + 'static {
    move |block| {
        let Some(shell) = shell.upgrade() else {
            return;
        };
        match shell.try_borrow_mut() {
            Ok(mut s) => s.end_session(block),
            Err(_) => eprintln!(
                "text3: the session ended during a frame; unsaved changes since the last checkpoint were not kept"
            ),
        };
    }
}

// Every `eframe::App` method `Shell` implements is passed on; one added
// there must be added here too.
#[cfg_attr(not(windows), allow(dead_code))]
impl eframe::App for Shared {
    #[cfg(target_os = "macos")]
    fn on_exit(&mut self) {
        self.0.borrow_mut().on_exit();
    }

    #[cfg(not(target_os = "macos"))]
    fn on_exit(&mut self, gl: Option<&eframe::glow::Context>) {
        self.0.borrow_mut().on_exit(gl);
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        self.0.borrow_mut().ui(ui, frame);
    }

    fn raw_input_hook(&mut self, ctx: &egui::Context, raw_input: &mut egui::RawInput) {
        self.0.borrow_mut().raw_input_hook(ctx, raw_input);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use text3_app::Command;
    use text3_app::settings::Settings;
    use text3_app::workspace::Workspace;
    use text3_i18n::Localizer;
    use text3_io::recovery::RecoveryStore;

    fn shell(store: &RecoveryStore, session: std::path::PathBuf) -> Shell {
        Shell::new(
            Workspace::new(Some(store.clone())),
            Localizer::new(&["en-US"]).unwrap(),
            Vec::new(),
            0,
            Some(session),
            Settings::default(),
            None,
        )
    }

    /// The session ends with unsaved text: it is in the recovery folder
    /// and the session file, and Windows was given the reason to show.
    #[test]
    fn keeps_unsaved_text_and_gives_the_reason() {
        let dir = tempfile::tempdir().unwrap();
        let store = RecoveryStore::open(dir.path().join("r")).unwrap();
        let session = dir.path().join("session");
        let shared = Rc::new(RefCell::new(shell(&store, session.clone())));
        shared
            .borrow_mut()
            .editor_mut()
            .execute(Command::Insert("not saved".into()));
        let reasons = RefCell::new(Vec::new());
        let start = std::time::Instant::now();
        work(Rc::downgrade(&shared))(&|r: &str| reasons.borrow_mut().push(r.to_owned()));
        assert!(start.elapsed() < super::super::END_SESSION_WAIT);
        assert_eq!(
            *reasons.borrow(),
            ["Keeping unsaved changes for the next start…"]
        );
        let kept: Vec<_> = store
            .list()
            .unwrap()
            .into_iter()
            .map(|e| e.unwrap().snapshot.text)
            .collect();
        assert_eq!(kept, ["not saved"]);
        assert!(session.exists(), "session written");
    }

    /// Inside a frame (the shell borrowed) or after the app is gone,
    /// nothing runs and nothing panics.
    #[test]
    fn skipped_while_borrowed_or_gone() {
        let dir = tempfile::tempdir().unwrap();
        let store = RecoveryStore::open(dir.path().join("r")).unwrap();
        let shared = Rc::new(RefCell::new(shell(&store, dir.path().join("s"))));
        let called = Cell::new(false);
        let mut run = work(Rc::downgrade(&shared));
        {
            let _frame = shared.borrow_mut();
            run(&|_: &str| called.set(true));
        }
        drop(shared);
        run(&|_: &str| called.set(true));
        assert!(!called.get());
        assert!(store.list().unwrap().is_empty());
    }
}
