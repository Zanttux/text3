//! Macros (#1290): `q` and a name record the keys that follow, which act as
//! they are typed; `q` ends it, `@` and the name type them again.
//!
//! Only keys this machine takes can be typed again. A macro in which
//! anything else had a part (a search, the command line, the mouse, a
//! menu) would do something else than what was seen, so it is not kept.
//! The host plays a macro, key by key through [`super::Vim::feed`], as undo
//! is its own; it stops at the first key that [`super::Feed::failed`].

use std::collections::BTreeMap;
use std::rc::Rc;

use super::{Key, KeyCode, Vim};

/// The most keys one macro holds.
const MAX_KEYS: usize = 100_000;

/// A macro to play.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Play {
    pub keys: Rc<[Key]>,
    pub count: usize,
}

/// What to tell the user about a macro, with its name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Notice {
    /// It held something that cannot be played, and was not kept.
    NotKept(char),
    /// There is no such macro; `@`: none was played that `@@` could repeat.
    Missing(char),
    /// It ran for too long, or made too much text, and was ended.
    Ended,
}

#[derive(Debug)]
struct Recording {
    name: char,
    keys: Vec<Key>,
    /// Something had a part in it that is no key of the machine's.
    spoilt: bool,
}

#[derive(Debug, Default)]
pub(super) struct Macros {
    kept: BTreeMap<char, Rc<[Key]>>,
    recording: Option<Recording>,
    /// What `@@` plays.
    last: Option<char>,
    /// Keys come from a macro: they are not recorded again.
    playing: bool,
    /// The key just fed could not be carried out.
    pub(super) failed: bool,
}

impl Macros {
    /// A capital letter adds to the macro there is.
    pub(super) fn start(&mut self, name: char) {
        let lower = name.to_ascii_lowercase();
        let keys = match self.kept.get(&lower) {
            Some(keys) if name != lower => keys.to_vec(),
            _ => Vec::new(),
        };
        self.recording = Some(Recording {
            name: lower,
            keys,
            spoilt: false,
        });
    }

    /// `key` was fed; `asked`: it asked the host for a search or a line.
    pub(super) fn record(&mut self, key: Key, asked: bool) {
        // `None`: `key` was the `q` that ended it.
        let Some(rec) = &mut self.recording else {
            return;
        };
        if self.playing || matches!(key.code, KeyCode::SearchTo(_)) {
            return;
        }
        rec.spoilt |= asked || rec.keys.len() >= MAX_KEYS;
        if !rec.spoilt {
            rec.keys.push(key);
        }
    }

    pub(super) fn stop(&mut self) -> Option<Notice> {
        let rec = self.recording.take()?;
        if rec.spoilt {
            return Some(Notice::NotKept(rec.name));
        }
        if rec.keys.is_empty() {
            self.kept.remove(&rec.name);
        } else {
            self.kept.insert(rec.name, rec.keys.into());
        }
        None
    }

    pub(super) fn play(&mut self, name: char, count: usize) -> Result<Play, Notice> {
        let name = match name {
            '@' => self.last.ok_or(Notice::Missing('@'))?,
            c => c.to_ascii_lowercase(),
        };
        let keys = self.kept.get(&name).ok_or(Notice::Missing(name))?.clone();
        self.last = Some(name);
        Ok(Play { keys, count })
    }
}

impl Vim {
    /// The name of the macro being recorded.
    pub fn recording(&self) -> Option<char> {
        self.macros.recording.as_ref().map(|r| r.name)
    }

    /// Something other than a key fed here changed the text or the caret:
    /// the macro being recorded could not do it again.
    pub fn spoil_recording(&mut self) {
        if let Some(rec) = &mut self.macros.recording
            && !self.macros.playing
        {
            rec.spoilt = true;
        }
    }

    /// The host feeds the keys of a macro from now on, or no longer.
    pub fn set_playing(&mut self, playing: bool) {
        self.macros.playing = playing;
    }
}
