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

#[cfg(test)]
impl Shared {
    pub(crate) fn new_for_test(shell: Shell) -> Self {
        Self(Rc::new(RefCell::new(shell)))
    }
}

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
fn work(shell: Weak<RefCell<Shell>>) -> impl FnMut(bool, &dyn Fn(&str)) + 'static {
    move |close_app, block| {
        let Some(shell) = shell.upgrade() else {
            return;
        };
        match shell.try_borrow_mut() {
            Ok(mut s) => s.end_session(close_app, block),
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

    fn logic(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        self.0.borrow_mut().logic(ctx, frame);
    }

    fn clear_color(&self, visuals: &egui::Visuals) -> [f32; 4] {
        self.0.borrow().clear_color(visuals)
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

    /// A shell with an unsaved tab and the folder's owner file.
    fn shell(store: &RecoveryStore, session: std::path::PathBuf, hot_exit: bool) -> Shell {
        let (lock, store) = store.claim_owner().unwrap();
        let mut shell = Shell::new(
            Workspace::new(Some(store)),
            Localizer::new(&["en-US"]).unwrap(),
            Vec::new(),
            0,
            Some(session),
            Settings {
                hot_exit,
                ..Settings::default()
            },
            None,
        );
        shell.set_owner_lock(Some(lock));
        shell
            .editor_mut()
            .execute(Command::Insert("not saved".into()));
        shell
    }

    fn texts(store: &RecoveryStore) -> Vec<String> {
        let list = store.list().unwrap().into_iter();
        list.map(|e| e.unwrap().snapshot.text).collect()
    }

    /// The session ends with unsaved text: it is in the recovery folder
    /// and the session file, Windows was given the reason to show, and the
    /// owner file is gone so the next start restores it at once.
    #[test]
    fn keeps_unsaved_text_and_gives_the_reason() {
        let dir = tempfile::tempdir().unwrap();
        let store = RecoveryStore::open(dir.path().join("r")).unwrap();
        let session = dir.path().join("session");
        let shared = Rc::new(RefCell::new(shell(&store, session.clone(), true)));
        let reasons = RefCell::new(Vec::new());
        let start = std::time::Instant::now();
        work(Rc::downgrade(&shared))(false, &|r: &str| reasons.borrow_mut().push(r.to_owned()));
        assert!(start.elapsed() < super::super::END_SESSION_WAIT);
        assert_eq!(
            *reasons.borrow(),
            ["Keeping unsaved changes for the next start"]
        );
        assert_eq!(texts(&store), ["not saved"]);
        assert!(session.exists(), "session written");
        let s = shared.borrow();
        assert!(s.owner.is_none(), "owner file removed");
        assert!(!s.allow_close);
    }

    /// An installer closes Text³ (`ENDSESSION_CLOSEAPP`) and the process
    /// goes on: with hot exit on, the text is kept and the window closes
    /// without asking, still owning its texts until it is gone; with hot
    /// exit off, the usual quit asks about it.
    #[test]
    fn installer_close_keeps_the_owner_until_the_window_closes() {
        for hot_exit in [true, false] {
            let dir = tempfile::tempdir().unwrap();
            let store = RecoveryStore::open(dir.path().join("r")).unwrap();
            let session = dir.path().join("session");
            let shared = Rc::new(RefCell::new(shell(&store, session.clone(), hot_exit)));
            let reasons = Cell::new(0);
            work(Rc::downgrade(&shared))(true, &|_: &str| reasons.set(reasons.get() + 1));
            let s = shared.borrow();
            assert!(s.owner.is_some(), "hot exit {hot_exit}: owner file kept");
            assert_eq!(s.allow_close, hot_exit, "closes without asking");
            assert_eq!(reasons.get(), usize::from(hot_exit));
            if hot_exit {
                assert_eq!(texts(&store), ["not saved"]);
                assert!(session.exists());
            } else {
                assert!(texts(&store).is_empty(), "left to the quit prompt");
                assert!(!session.exists());
            }
        }
    }

    /// An installer close whose hot exit could not keep a tab (here: no
    /// recovery folder) does not close without asking: the close request
    /// goes to the usual quit, which asks about that tab.
    #[test]
    fn installer_close_asks_about_a_tab_hot_exit_could_not_keep() {
        let dir = tempfile::tempdir().unwrap();
        let mut s = Shell::new(
            Workspace::new(None),
            Localizer::new(&["en-US"]).unwrap(),
            Vec::new(),
            0,
            Some(dir.path().join("session")),
            Settings::default(),
            None,
        );
        s.editor_mut().execute(Command::Insert("not saved".into()));
        let shared = Rc::new(RefCell::new(s));
        work(Rc::downgrade(&shared))(true, &|_: &str| {});
        let mut s = shared.borrow_mut();
        assert!(!s.allow_close, "not closed without asking");
        assert!(s.ws.first_unkept(&s.hot_exited).is_some());
        // The close request the window then gets starts the usual quit,
        // which stops at the unsaved-changes question for that tab.
        let ctx = s.ctx.clone();
        s.request_quit(&ctx);
        assert!(s.dialog.is_some(), "asked about the unkept tab");
        assert!(!s.allow_close);
    }

    #[test]
    fn what_each_end_does() {
        use super::super::{SessionEnd, session_end};
        assert_eq!(session_end(false, true), SessionEnd::Exit);
        assert_eq!(session_end(false, false), SessionEnd::Exit);
        assert_eq!(session_end(true, true), SessionEnd::KeepThenClose);
        assert_eq!(session_end(true, false), SessionEnd::Close);
    }

    /// Inside a frame (the shell borrowed) or after the app is gone,
    /// nothing runs and nothing panics.
    #[test]
    fn skipped_while_borrowed_or_gone() {
        let dir = tempfile::tempdir().unwrap();
        let store = RecoveryStore::open(dir.path().join("r")).unwrap();
        let shared = Rc::new(RefCell::new(shell(&store, dir.path().join("s"), true)));
        let called = Cell::new(false);
        let mut run = work(Rc::downgrade(&shared));
        {
            let _frame = shared.borrow_mut();
            run(false, &|_: &str| called.set(true));
        }
        drop(shared);
        run(false, &|_: &str| called.set(true));
        assert!(!called.get());
        assert!(texts(&store).is_empty());
    }
}
