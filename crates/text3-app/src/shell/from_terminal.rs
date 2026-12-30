//! What a terminal asks of the editor (#1131): `text3 FILE:12:5`,
//! `text3 --wait` and `text3 -`.

use std::io::Read;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, TryRecvError, channel};

use text3_io::recovery::Snapshot;

use super::*;

/// The longest standard input that is opened, in bytes: a file this long
/// goes to the log viewer, which reads from a file.
const MAX_INPUT: u64 = 256 * 1024 * 1024;

#[derive(Debug, PartialEq, Eq)]
enum InputError {
    TooLarge,
    /// Not UTF-8 or UTF-16, or it could not be read.
    Unreadable,
}

/// All of `input` as an unsaved text, or why not.
fn read_all(input: impl Read, max: u64) -> Result<Snapshot, InputError> {
    let mut bytes = Vec::new();
    input
        .take(max + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| InputError::Unreadable)?;
    if bytes.len() as u64 > max {
        return Err(InputError::TooLarge);
    }
    let (text, encoding) = text3_io::decode(&bytes).map_err(|_| InputError::Unreadable)?;
    Ok(Snapshot {
        path: None,
        encoding,
        text,
        base: None,
    })
}

/// `--wait` and `-` of this run.
#[derive(Default)]
pub(super) struct FromTerminal {
    /// `--wait`: some program waits for this process.
    pub waited_for: bool,
    /// The tabs the command line opened. The wait is over when they are
    /// closed, whatever else was opened in the window since.
    named: Vec<TabId>,
    /// Every file named has its tab, or was answered for in a dialog.
    all_named: bool,
    /// The window was asked to close; who then chose to stay is left alone.
    ended: bool,
    input: Option<Receiver<Result<Snapshot, InputError>>>,
}

impl Shell {
    /// Some program waits until the files are closed (`--wait`).
    pub fn set_waited_for(&mut self) {
        self.terminal.waited_for = true;
    }

    /// Read `input` to its end on a thread of its own and open it as an
    /// unsaved tab. The window is there meanwhile.
    pub fn open_input(&mut self, input: impl Read + Send + 'static) {
        let (tx, rx) = channel();
        let wake = self.ctx.clone();
        let started = std::thread::Builder::new()
            .name("text3-input".into())
            .spawn(move || {
                let _ = tx.send(read_all(input, MAX_INPUT));
                wake.request_repaint();
            });
        if started.is_ok() {
            self.terminal.input = Some(rx);
        }
    }

    /// Put the caret where `FILE:LINE:COLUMN` said (from 0). The file named
    /// last stays in front.
    pub fn go_to_named(&mut self, places: &[(PathBuf, usize, usize)]) {
        let front = self.ws.active().id;
        for (path, line, column) in places {
            let Some(i) = self.ws.position_of(path) else {
                continue;
            };
            self.ws.activate(i);
            self.go_to_line_column(*line, *column);
            let id = self.ws.active().id;
            self.active_view(id).reveal();
        }
        if let Some(i) = self.ws.position(front) {
            self.ws.activate(i);
        }
    }

    /// Each frame: open the input that came, and quit when the last text a
    /// waiting program is interested in was closed.
    pub(super) fn poll_terminal(&mut self, ctx: &egui::Context) {
        if let Some(rx) = &self.terminal.input {
            let came = match rx.try_recv() {
                Ok(r) => Some(r),
                Err(TryRecvError::Empty) => None,
                Err(TryRecvError::Disconnected) => Some(Err(InputError::Unreadable)),
            };
            if let Some(came) = came {
                self.terminal.input = None;
                match came {
                    Ok(text) => {
                        self.ws.open_unsaved(&text);
                        self.terminal.named.push(self.ws.active().id);
                        self.focus_active();
                    }
                    Err(e) => {
                        let message = match e {
                            InputError::TooLarge => self.t(
                                "input-too-large",
                                &[("size", ((MAX_INPUT >> 20) as i64).into())],
                            ),
                            InputError::Unreadable => self.t("input-unreadable", &[]),
                        };
                        self.dialog = Some(Dialog::Error(message));
                    }
                }
            }
        }
        if !self.terminal.waited_for {
            return;
        }
        // A dialog may still open or drop a named file (its encoding).
        if self.terminal.input.is_some()
            || self.dialog.is_some()
            || self.encoding_pick.is_some()
            || self.quit_wait.is_some()
        {
            return;
        }
        let tabs = self.ws.tabs();
        let named = &mut self.terminal.named;
        if !self.terminal.all_named {
            for t in tabs {
                if (t.viewer || t.editor.file().is_some()) && !named.contains(&t.id) {
                    named.push(t.id);
                }
            }
            // With none, wait for the first file opened by hand.
            self.terminal.all_named = !named.is_empty();
        }
        let closed = !named.is_empty() && !tabs.iter().any(|t| named.contains(&t.id));
        if closed && !self.terminal.ended && !self.allow_close {
            self.terminal.ended = true;
            self.request_quit(ctx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use text3_io::TextEncoding;

    #[test]
    fn input_keeps_its_line_ends_and_encoding() {
        let s = read_all(&b"a\r\nb\n"[..], 100).unwrap();
        assert_eq!((s.text.as_str(), s.path), ("a\r\nb\n", None));
        let s = read_all(&b"\xFF\xFEa\0"[..], 100).unwrap();
        assert_eq!(
            (s.text.as_str(), s.encoding),
            ("a", TextEncoding::Utf16LeBom)
        );
    }

    #[test]
    fn input_too_long_or_not_text_is_refused_whole() {
        assert!(read_all(&b"1234"[..], 4).is_ok());
        assert_eq!(read_all(&b"12345"[..], 4), Err(InputError::TooLarge));
        assert_eq!(read_all(&b"\xC3("[..], 4), Err(InputError::Unreadable));
        assert_eq!(
            read_all(std::io::repeat(b'a'), 1000),
            Err(InputError::TooLarge),
            "an endless input ends"
        );
    }

    fn shell(dir: &std::path::Path, files: &[&str]) -> (Shell, Vec<PathBuf>) {
        let mut ws = Workspace::new(None);
        let mut paths = Vec::new();
        for f in files {
            let p = dir.join(f);
            std::fs::write(&p, "one\ntwo\nthree\n").unwrap();
            ws.open(&p).unwrap();
            paths.push(p);
        }
        let l10n = Localizer::new(&["en-US"]).unwrap();
        let config = Some(dir.join("config"));
        let shell = Shell::new(ws, l10n, Vec::new(), 0, None, Settings::default(), config);
        (shell, paths)
    }

    #[test]
    fn a_named_place_is_gone_to_and_the_last_file_stays_in_front() {
        let d = tempfile::tempdir().unwrap();
        let (mut s, p) = shell(d.path(), &["a.txt", "b.txt"]);
        s.go_to_named(&[(p[0].clone(), 1, 2), (d.path().join("no"), 1, 1)]);
        assert_eq!(s.editor().file().unwrap().path, p[1]);
        assert_eq!(s.editor().selections().primary().head, 0);
        s.ws.activate(0);
        assert_eq!(s.editor().selections().primary().head, 6);
        // Past the end: the last line.
        s.go_to_named(&[(p[0].clone(), 99, 99)]);
        s.ws.activate(0);
        assert_eq!(s.editor().selections().primary().head, 14);
    }

    /// Polled as each frame does; whether the window was told to close.
    fn quits(s: &mut Shell) -> bool {
        let ctx = s.ctx.clone();
        for _ in 0..20 {
            s.poll_terminal(&ctx);
            s.poll_quit_wait(&ctx);
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        s.allow_close
    }

    #[test]
    fn waited_for_files_end_the_app_when_the_last_is_closed() {
        let d = tempfile::tempdir().unwrap();
        for waited_for in [true, false] {
            let (mut s, _) = shell(d.path(), &["a.txt", "b.txt"]);
            let ctx = s.ctx.clone();
            if waited_for {
                s.set_waited_for();
            }
            assert!(!quits(&mut s));
            s.dispatch(MenuAction::CloseTab, &ctx);
            assert!(!quits(&mut s), "one is still open");
            s.dispatch(MenuAction::CloseTab, &ctx);
            assert_eq!(quits(&mut s), waited_for);
        }
    }

    #[test]
    fn waiting_ends_with_the_named_files_whatever_else_is_open() {
        let d = tempfile::tempdir().unwrap();
        let (mut s, p) = shell(d.path(), &["a.txt"]);
        let other = d.path().join("other.txt");
        std::fs::write(&other, "x").unwrap();
        s.set_waited_for();
        assert!(!quits(&mut s));
        s.open(&other);
        s.ws.new_tab();
        s.editor_mut().replace_range(0..0, "note");
        let ctx = s.ctx.clone();
        s.ws.activate(s.ws.position_of(&p[0]).unwrap());
        s.dispatch(MenuAction::CloseTab, &ctx);
        assert!(!quits(&mut s), "the note is asked about first");
        assert!(matches!(s.dialog, Some(Dialog::Unsaved(Then::Quit))));
        // Who cancels stays, and is not asked again.
        s.dialog = None;
        assert!(!quits(&mut s) && s.dialog.is_none());
    }

    #[test]
    fn waited_for_files_are_not_remembered_as_recent() {
        let d = tempfile::tempdir().unwrap();
        for waited_for in [true, false] {
            let (mut s, _) = shell(d.path(), &["a.txt"]);
            if waited_for {
                s.set_waited_for();
            }
            s.init_recent();
            assert_eq!(s.recent.existing().is_empty(), waited_for);
        }
    }

    #[test]
    fn waiting_without_a_file_does_not_quit_by_itself() {
        let d = tempfile::tempdir().unwrap();
        let (mut s, _) = shell(d.path(), &[]);
        s.set_waited_for();
        assert!(!quits(&mut s));
    }

    /// Hot exit would keep the text for the next start, and the program
    /// that waits would go on without it.
    #[test]
    fn quitting_while_waited_for_asks_about_unsaved_text() {
        let d = tempfile::tempdir().unwrap();
        let (mut s, _) = shell(d.path(), &["a.txt"]);
        s.settings.hot_exit = true;
        s.ws = {
            let store = text3_io::recovery::RecoveryStore::open(d.path().join("r")).unwrap();
            let mut ws = Workspace::new(Some(store));
            ws.open(&d.path().join("a.txt")).unwrap();
            ws
        };
        s.set_waited_for();
        s.editor_mut().replace_range(0..0, "x");
        let ctx = s.ctx.clone();
        s.request_quit(&ctx);
        assert!(matches!(s.dialog, Some(Dialog::Unsaved(Then::Quit))));
        assert!(!s.allow_close);
    }

    #[test]
    fn input_opens_as_an_unsaved_tab() {
        let d = tempfile::tempdir().unwrap();
        let (mut s, _) = shell(d.path(), &[]);
        s.open_input(&b"from a pipe\r\n"[..]);
        for _ in 0..500 {
            let ctx = s.ctx.clone();
            s.poll_terminal(&ctx);
            if s.terminal.input.is_none() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        assert_eq!(s.ws.tabs().len(), 1, "in place of the empty tab");
        assert_eq!(s.editor().document().text(), "from a pipe\r\n");
        assert!(s.editor().document().is_dirty() && s.editor().file().is_none());
    }
}
