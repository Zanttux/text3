//! Running a text command of an extension package (#1211, ADR 0007):
//! the module is read, checked and run on its own thread, one call per
//! selection under one budget, and what comes back is made to fit the
//! document. No UI, and only with the `extension-code` feature.
//! Nothing here runs until the user picks a command: a run is a thread that
//! lives as long as it works, and the module goes with it.

use std::io::Read;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::time::{Instant, SystemTime};

use ropey::Rope;
pub use text3_sandbox::Limits;
use text3_sandbox::{Cancel, Context, Error, LineEnding, Outcome, Sandbox};

use crate::extinstall::{MANIFEST, MAX_MODULE, MODULE, open_plain};
use crate::recipes;

/// Characters kept of a module's error message.
pub const MESSAGE_CHARS: usize = 200;

/// Folders from the extensions folder down to a module.
const MODULE_DEPTH: usize = 3;

/// The limits of one command, all selections together.
pub fn limits() -> Limits {
    Limits {
        message_chars: MESSAGE_CHARS,
        ..Limits::default()
    }
}

/// Size and modification time of a file, `None` when it is not there.
pub type Stamp = Option<(u64, Option<SystemTime>)>;

/// The package as it was listed: where it is, and how its two files that
/// a run depends on looked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Listed {
    pub dir: PathBuf,
    pub manifest: Stamp,
    pub module: Stamp,
}

fn stamp(path: &Path) -> Stamp {
    let m = std::fs::symlink_metadata(path).ok()?;
    Some((m.len(), m.modified().ok()))
}

impl Listed {
    /// The package folder `dir` as it is now.
    pub fn look(dir: &Path) -> Option<Listed> {
        let listed = Listed {
            dir: dir.to_owned(),
            manifest: stamp(&dir.join(MANIFEST)),
            module: stamp(&dir.join(MODULE)),
        };
        listed.module.is_some().then_some(listed)
    }

    /// The module's bytes, if it is the file that was listed. They are read
    /// once: what is checked here is what runs.
    fn module_bytes(&self) -> Result<Vec<u8>, Failure> {
        if stamp(&self.dir.join(MANIFEST)) != self.manifest {
            return Err(Failure::Changed);
        }
        let file =
            open_plain(&self.dir.join(MODULE), MODULE_DEPTH).map_err(|_| Failure::Changed)?;
        let meta = file.metadata().map_err(|_| Failure::Changed)?;
        if Some((meta.len(), meta.modified().ok())) != self.module {
            return Err(Failure::Changed);
        }
        let mut bytes = Vec::new();
        file.take(MAX_MODULE as u64 + 1)
            .read_to_end(&mut bytes)
            .map_err(|_| Failure::Code)?;
        // It may have been written while it was read.
        if bytes.len() as u64 != meta.len() {
            return Err(Failure::Changed);
        }
        if bytes.len() > MAX_MODULE {
            return Err(Failure::Code);
        }
        Ok(bytes)
    }
}

/// For each range, whether it starts with the `\n` or ends with the `\r`
/// of a CRLF whose other half is outside it. That half is not the
/// command's to change.
pub fn halves(rope: &Rope, ranges: &[std::ops::Range<usize>]) -> Vec<(bool, bool)> {
    let is = |at: usize, c: char| at < rope.len_chars() && rope.char(at) == c;
    ranges
        .iter()
        .map(|r| {
            if r.is_empty() {
                return (false, false);
            }
            let head = r.start > 0 && is(r.start - 1, '\r') && is(r.start, '\n');
            let tail = is(r.end - 1, '\r') && is(r.end, '\n');
            (head, tail)
        })
        .collect()
}

/// Every line break of `text` as `to`.
fn with_breaks(text: &str, to: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\r' => {
                chars.next_if_eq(&'\n');
                out.push_str(to);
            }
            '\n' => out.push_str(to),
            c => out.push(c),
        }
    }
    out
}

/// One run of a command: owned, so that nothing is shared with the
/// document.
#[derive(Debug, Clone)]
pub struct Request {
    pub listed: Listed,
    /// The number of the command in the manifest.
    pub command: u8,
    /// The text of each selection, or of the whole document.
    pub inputs: Vec<String>,
    /// [`halves`] of the same ranges.
    pub halves: Vec<(bool, bool)>,
    /// The one input is the whole document.
    pub whole: bool,
    pub language: String,
    /// The document's one line ending; `None` for a mix, which is left as
    /// the command gives it.
    pub ending: Option<&'static str>,
    pub tab_width: u32,
    /// Changed lines worked out for the preview panel.
    pub preview_lines: usize,
    /// One budget for all calls together.
    pub limits: Limits,
    /// Counts the modules loaded: nothing but a run may make an engine.
    pub engines: Arc<AtomicUsize>,
}

/// What a finished run hands back.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Done {
    /// The new text of each input.
    pub after: Vec<String>,
    /// [`Request::inputs`] handed back, not copied.
    pub inputs: Vec<String>,
    /// The result is to be shown before it is applied.
    pub preview: bool,
    /// For the preview panel (empty without one).
    pub lines: Vec<(usize, String, String)>,
}

/// Why a run has no result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Failure {
    /// The module said no, in its own words (cleaned and capped).
    Message(String),
    /// More time, fuel or memory than a command may use.
    Limit,
    /// The text is larger than this many bytes.
    Input(usize),
    /// The result is larger than a command may give.
    Result,
    /// The module did not load or run.
    Code,
    /// The package is not the one that was listed.
    Changed,
    Cancelled,
}

fn failure(e: Error, limits: &Limits) -> Failure {
    match e {
        Error::OutOfFuel | Error::Timeout | Error::MemoryLimit | Error::StackOverflow => {
            Failure::Limit
        }
        Error::OutputTooLarge => Failure::Result,
        Error::InputTooLarge => Failure::Input(limits.input_bytes),
        Error::Cancelled => Failure::Cancelled,
        _ => Failure::Code,
    }
}

fn run(request: &Request, cancel: &Cancel) -> Result<Done, Failure> {
    let limits = &request.limits;
    // What the command gets of each input, and the halves kept from it.
    let parts: Vec<(&str, &str, &str)> = request
        .inputs
        .iter()
        .zip(&request.halves)
        .map(|(text, &(head, tail))| {
            let (head, rest) = text.split_at(usize::from(head));
            let (middle, tail) = rest.split_at(rest.len() - usize::from(tail));
            (head, middle, tail)
        })
        .collect();
    let bytes: usize = parts.iter().map(|p| p.1.len()).sum();
    if bytes > limits.input_bytes {
        return Err(Failure::Input(limits.input_bytes));
    }
    let start = Instant::now();
    let module = request.listed.module_bytes()?;
    request.engines.fetch_add(1, Ordering::Relaxed);
    let sandbox = Sandbox::load(&module, limits.clone()).map_err(|e| failure(e, limits))?;
    let ending = match request.ending {
        Some("\r\n") => LineEnding::CrLf,
        Some("\r") => LineEnding::Cr,
        _ => LineEnding::Lf,
    };
    let context = Context {
        language: &request.language,
        line_ending: ending,
        tab_width: request.tab_width,
    };
    let mut left = limits.clone();
    let mut after = Vec::with_capacity(parts.len());
    let mut emptied = false;
    for (head, text, tail) in parts {
        if text.is_empty() {
            after.push([head, tail].concat());
            continue;
        }
        left.time = limits.time.saturating_sub(start.elapsed());
        let (outcome, used) = sandbox
            .run_within(u32::from(request.command), text, &context, cancel, &left)
            .map_err(|e| failure(e, limits))?;
        left.fuel = left.fuel.saturating_sub(used);
        let new = match outcome {
            Outcome::Text(new) => new,
            Outcome::Message(m) => {
                return Err(Failure::Message(recipes::clean_label_within(
                    &m,
                    MESSAGE_CHARS,
                )));
            }
        };
        let new = match request.ending {
            Some(to) => with_breaks(&new, to),
            None => new,
        };
        // As it goes into the document.
        left.output_bytes = left
            .output_bytes
            .checked_sub(new.len())
            .ok_or(Failure::Result)?;
        emptied |= new.is_empty();
        after.push([head, &new, tail].concat());
    }
    let preview = emptied || recipes::needs_preview(request.whole, bytes);
    let lines = if preview && after != request.inputs {
        let (mut before, mut new) = (request.inputs.join("\n"), after.join("\n"));
        if request.ending == Some("\r") {
            // The preview's lines are split at line feeds.
            (before, new) = (before.replace('\r', "\n"), new.replace('\r', "\n"));
        }
        recipes::changed_lines(&before, &new, request.preview_lines)
    } else {
        Vec::new()
    };
    Ok(Done {
        after,
        inputs: Vec::new(),
        preview,
        lines,
    })
}

/// A command running on its own thread.
#[derive(Debug)]
pub struct Job {
    cancel: Cancel,
    rx: Receiver<Result<Done, Failure>>,
}

impl Job {
    pub fn start(request: Request) -> Job {
        Self::on_thread(move |cancel| {
            let mut request = request;
            let done = run(&request, cancel)?;
            Ok(Done {
                inputs: std::mem::take(&mut request.inputs),
                ..done
            })
        })
    }

    /// `work` on the job's thread. A panic in it, or a thread that cannot
    /// start, is [`Failure::Code`].
    pub fn on_thread(work: impl FnOnce(&Cancel) -> Result<Done, Failure> + Send + 'static) -> Job {
        let cancel = Cancel::new();
        let flag = cancel.clone();
        let (tx, rx) = channel();
        // A thread that cannot start drops the sender: a crash, then.
        let _ = std::thread::Builder::new()
            .name("text3-extcode".into())
            .spawn(move || {
                let done =
                    catch_unwind(AssertUnwindSafe(|| work(&flag))).unwrap_or(Err(Failure::Code));
                let _ = tx.send(done);
            });
        Job { cancel, rx }
    }

    /// End the run. [`Self::poll`] says so at once, also while the module
    /// is loading, which cannot be stopped: that result is dropped.
    pub fn cancel(&self) {
        self.cancel.cancel();
    }

    /// The result, once there is one.
    pub fn poll(&self) -> Option<Result<Done, Failure>> {
        if self.cancel.is_cancelled() {
            return Some(Err(Failure::Cancelled));
        }
        match self.rx.try_recv() {
            Ok(r) => Some(r),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => Some(Err(Failure::Code)),
        }
    }
}

#[cfg(test)]
#[path = "extcode_tests.rs"]
mod tests;
