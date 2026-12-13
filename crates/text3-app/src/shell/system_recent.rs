//! Files the user opened or saved go to the system's recent documents
//! too, so the app icon's menu lists them (#722: the macOS Dock,
//! the Windows Jump List, Linux's recently-used.xbel).
//!
//! Open Recent's own list (`recent.rs`) stays the single source inside
//! Text³; the system only gets each file as it is opened or saved, never
//! the whole list, so the system's Clear Menu and its number of recent
//! items are honoured. Files named on the command line (`text3 FILE`)
//! are sent; tabs restored at start-up are not sent again (they were
//! sent when first opened), nor are `--diff` sides and large files shown
//! in the log viewer (not in Open Recent either). Portable mode,
//! benchmarks, runs with their own configuration folder
//! (`TEXT3_CONFIG_DIR`: scripts, test machines) and headless tests send
//! nothing, leaving no trace in the user's lists (main.rs).
//!
//! The files wait in a queue that is handed over at the start of the
//! next frame, never the first one (G2): the frame that opens or saves a
//! file does not wait for the system (about 3 ms for the first file,
//! when AppKit sets up its document controller; 0.05 ms after that).

use std::path::PathBuf;

use super::Shell;

/// How long an exit waits for the last files to reach the system (the
/// Windows shell writes a shortcut per file; usually milliseconds).
pub(super) const EXIT_WAIT: std::time::Duration = std::time::Duration::from_millis(500);

/// What is left of a deadline `until` at `now`, at most [`EXIT_WAIT`].
fn recent_wait(until: std::time::Instant, now: std::time::Instant) -> std::time::Duration {
    until.saturating_duration_since(now).min(EXIT_WAIT)
}

impl Shell {
    /// Send files the user opens or saves to the system's recent
    /// documents from now on (off by default), starting with the files
    /// `named` on the command line that exist.
    pub fn share_recent_with_system(&mut self, named: &[PathBuf]) {
        self.system_recent.get_or_insert_with(Vec::new);
        for path in named.iter().filter(|p| p.is_file()) {
            let path = path.canonicalize().unwrap_or_else(|_| path.clone());
            self.queue_system_recent(path);
        }
    }

    /// Queue `path` (canonical, as Open Recent keeps it) for the system's
    /// recent documents, when shared.
    pub(super) fn queue_system_recent(&mut self, path: PathBuf) {
        if let Some(queue) = &mut self.system_recent {
            queue.retain(|p| *p != path);
            queue.push(path);
            // Hand it over without waiting for input.
            self.ctx.request_repaint();
        }
    }

    /// At exit: hand over what is still queued (a file saved in the last
    /// frame), whatever the frame. Does not wait: unsaved text is kept
    /// first, then [`Self::wait_system_recent`].
    pub(super) fn hand_over_system_recent(&mut self) {
        self.flush_system_recent_now(text3_platform::note_recent_documents);
    }

    /// At exit, after the unsaved text is kept: wait until `until` (at
    /// most [`EXIT_WAIT`]) for the files handed over to reach the system.
    pub(super) fn wait_system_recent(until: std::time::Instant) {
        let wait = recent_wait(until, std::time::Instant::now());
        if !wait.is_zero() {
            text3_platform::finish_recent_documents(wait);
        }
    }

    /// Hand all queued files to `send` now.
    fn flush_system_recent_now(&mut self, send: impl FnOnce(&[PathBuf])) {
        if let Some(queue) = self.system_recent.as_mut().filter(|q| !q.is_empty()) {
            send(&std::mem::take(queue));
        }
    }

    /// At the start of a frame: hand the files queued in earlier frames
    /// to `send`, oldest first, except in the first frame (`frame_nr`
    /// counts from 0).
    pub(super) fn flush_system_recent(&mut self, frame_nr: u64, send: impl FnOnce(&[PathBuf])) {
        if frame_nr == 0 {
            // Files queued before the window existed wait for the next
            // frame, which this asks for.
            if self.system_recent.as_ref().is_some_and(|q| !q.is_empty()) {
                self.ctx.request_repaint();
            }
            return;
        }
        self.flush_system_recent_now(send);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::menu::MenuAction;
    use std::path::Path;
    use text3_app::settings::Settings;
    use text3_app::workspace::Workspace;
    use text3_i18n::Localizer;

    fn shell(dir: &Path) -> Shell {
        Shell::new(
            Workspace::new(None),
            Localizer::new(&["en-US"]).unwrap(),
            Vec::new(),
            0,
            None,
            Settings::default(),
            Some(dir.join("config")),
        )
    }

    fn flushed(s: &mut Shell, frame_nr: u64) -> Vec<PathBuf> {
        let mut out = Vec::new();
        s.flush_system_recent(frame_nr, |p| out.extend_from_slice(p));
        out
    }

    #[test]
    fn opened_and_saved_files_reach_the_system_after_the_first_frame() {
        let d = tempfile::tempdir().unwrap();
        let (a, b) = (d.path().join("a.txt"), d.path().join("b.txt"));
        std::fs::write(&a, "a").unwrap();
        std::fs::write(&b, "b").unwrap();
        let (a, b) = (a.canonicalize().unwrap(), b.canonicalize().unwrap());
        let ctx = eframe::egui::Context::default();
        let mut s = shell(d.path());
        s.share_recent_with_system(&[]);
        s.open(&a);
        s.open(&b);
        s.open(&a);
        assert!(flushed(&mut s, 0).is_empty(), "nothing on the first frame");
        assert_eq!(
            flushed(&mut s, 1),
            [b.clone(), a.clone()],
            "a last: most recent"
        );
        assert!(flushed(&mut s, 2).is_empty(), "sent once");
        // Saving counts as using the file again.
        s.editor_mut().replace_range(0..0, "x");
        s.dispatch(MenuAction::Save, &ctx);
        assert_eq!(std::fs::read(&a).unwrap(), b"xa");
        assert_eq!(flushed(&mut s, 3), std::slice::from_ref(&a));
        // Open Recent's own list has them too.
        assert_eq!(s.recent.existing(), [a, b]);
    }

    #[test]
    fn restored_tabs_and_unshared_shells_send_nothing() {
        let d = tempfile::tempdir().unwrap();
        let a = d.path().join("a.txt");
        std::fs::write(&a, "a").unwrap();
        // Not shared (tests, portable mode): opening sends nothing.
        let mut s = shell(d.path());
        s.open(&a);
        assert!(flushed(&mut s, 1).is_empty());
        // Tabs open at start-up go to Open Recent only.
        let mut s = shell(d.path());
        s.share_recent_with_system(&[]);
        s.ws.open(&a).unwrap();
        s.init_recent();
        assert!(flushed(&mut s, 1).is_empty());
        assert_eq!(s.recent.existing(), [a.canonicalize().unwrap()]);
    }

    #[test]
    fn a_file_saved_in_the_last_frame_is_sent_at_exit() {
        let d = tempfile::tempdir().unwrap();
        let a = d.path().join("a.txt");
        std::fs::write(&a, "a").unwrap();
        let mut s = shell(d.path());
        s.share_recent_with_system(&[]);
        s.open(&a);
        // No frame follows: the exit hands it over, frame 0 or not.
        let mut out = Vec::new();
        s.flush_system_recent_now(|p| out.extend_from_slice(p));
        assert_eq!(out, [a.canonicalize().unwrap()]);
        assert!(flushed(&mut s, 1).is_empty(), "sent once");
    }

    /// The wait at exit never goes past the session end's deadline.
    #[test]
    fn the_exit_wait_fits_in_what_is_left() {
        use std::time::{Duration, Instant};
        let now = Instant::now();
        assert_eq!(recent_wait(now + Duration::from_secs(4), now), EXIT_WAIT);
        assert_eq!(
            recent_wait(now + Duration::from_millis(100), now),
            Duration::from_millis(100)
        );
        assert_eq!(
            recent_wait(now, now + Duration::from_secs(1)),
            Duration::ZERO
        );
    }

    #[test]
    fn files_named_on_the_command_line_are_sent() {
        let d = tempfile::tempdir().unwrap();
        let a = d.path().join("a.txt");
        std::fs::write(&a, "a").unwrap();
        let mut s = shell(d.path());
        s.share_recent_with_system(&[a.clone(), d.path().join("missing.txt")]);
        assert!(flushed(&mut s, 0).is_empty(), "nothing on the first frame");
        assert_eq!(flushed(&mut s, 1), [a.canonicalize().unwrap()]);
    }
}
