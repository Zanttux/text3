//! The X server is gone (#1305): the session was closed with
//! Ctrl+Alt+Backspace, or the server died. Nothing can be drawn or asked
//! any more, and the window library finds out in one of two ways: Xlib
//! calls its I/O error handler, after which the process must end, or a call
//! over XCB fails and winit panics. Either way the unsaved texts are written
//! first ([`crate::recovery::keep_all`]) and Text³ ends with exit code 1.
//! The session file, settings and local history are left as they were last
//! written, as after a crash.

use std::sync::Once;
use std::time::Duration;

use eframe::soft::{connection_lost, set_connection_lost_hook};

use crate::recovery::{Kept, keep_all};

/// The longest wait for the writes.
const LIMIT: Duration = Duration::from_secs(5);

/// Watch for the loss. Before the event loop is made.
pub fn install() {
    set_connection_lost_hook(end);
    let usual = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        if connection_lost() {
            end();
        }
        usual(info);
    }));
}

/// [`end`] if the server is gone: for an error that came back as a value.
pub fn end_if_lost() {
    if connection_lost() {
        end();
    }
}

/// Keep the unsaved texts, say what happened and end the process. A second
/// caller waits for the first.
fn end() {
    static ENDING: Once = Once::new();
    ENDING.call_once(|| {
        let kept = keep_all(LIMIT);
        // Not `eprintln!`, which panics when stderr is gone too.
        use std::io::Write as _;
        let _ = writeln!(std::io::stderr(), "{}", message(kept));
        text3_platform::exit_now(1);
    });
}

fn message(kept: Kept) -> String {
    let lost = "text3: the connection to the X server was lost";
    match kept {
        Kept::Ended => lost.to_owned(),
        Kept::Off => format!("{lost}; recovery is off, so unsaved changes are not kept"),
        Kept::But(0) => format!("{lost}; unsaved changes are kept for the next start"),
        Kept::But(n) => format!("{lost}; unsaved changes in {n} tabs could not be kept"),
    }
}
