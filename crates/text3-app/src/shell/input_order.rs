//! Input applied in the order it was given (#1267).
//!
//! A slow frame gets everything typed since the last one at once. The shell
//! takes shortcuts before the editor or a field reads the text of the same
//! frame, and what a shortcut opens only then exists. So the frame's events
//! are cut where that matters: egui gets the part before the cut, the rest
//! is held, in order, ahead of any newer input, for a frame asked for at
//! once. Ordinary frames are not cut and allocate nothing.
//!
//! The Mac's own menu takes its key equivalents before they are events, so
//! there the modifier going down shows where a command fell, and the key's
//! release, which still arrives, which press of the modifier it was (#1268).

use eframe::egui::{self, Event, Key, Modifiers, ViewportEvent, ViewportId};

use crate::menu::MenuAction;
use text3_app::keymap::Keymap;

#[derive(Debug, Default)]
pub(super) struct InputOrder {
    /// Events for the coming frames.
    held: Vec<Event>,
    /// Files dropped after text that is still to be applied.
    files: Vec<egui::DroppedFileHandle>,
    /// The window was asked to close while input was held.
    close: bool,
    /// Events given to egui that no frame has read yet: a hidden window
    /// runs the hook but no frame, and eframe gives the hook the same
    /// events again, with the newer ones after them.
    unseen: usize,
    /// Commands from the Mac's menu that have not run yet.
    chosen: Vec<(MenuAction, bool)>,
    /// The last this many of `chosen` come after text of this frame.
    later: usize,
    /// `chosen` runs only after this frame, which has the text before it,
    wait: bool,
    /// and, with no certain place, waits for one frame only: typing on must
    /// not put it off.
    waited: bool,
}

impl InputOrder {
    /// Input or a close request waits for a later frame.
    pub(super) fn holding(&self) -> bool {
        !self.held.is_empty() || !self.files.is_empty() || self.close
    }

    /// Anything here needs another frame.
    pub(super) fn pending(&self) -> bool {
        self.holding() || !self.chosen.is_empty()
    }

    /// A frame has read what it was given.
    pub(super) fn frame_ran(&mut self) {
        self.unseen = 0;
    }

    /// New commands from the Mac's menu.
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub(super) fn choose(&mut self, chosen: Vec<(MenuAction, bool)>) {
        self.chosen.extend(chosen);
    }

    /// The menu commands to run in this frame.
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub(super) fn take_chosen(&mut self) -> Vec<(MenuAction, bool)> {
        self.waited = std::mem::take(&mut self.wait);
        if self.waited {
            return Vec::new();
        }
        let now = self.chosen.len().saturating_sub(self.later);
        self.chosen.drain(..now).collect()
    }

    /// Give `raw` the part of the input for this frame and hold the rest.
    ///
    /// `bound` says whether a command has this key. `all` gives everything:
    /// nothing may stay behind when the app is about to end. True when a
    /// close request was put off, which needs another frame.
    pub(super) fn split(
        &mut self,
        raw: &mut egui::RawInput,
        bound: &dyn Fn(Key, Modifiers) -> bool,
        keys: Keys<'_>,
        all: bool,
    ) -> bool {
        if raw.viewport_id != ViewportId::ROOT {
            return false;
        }
        // Nonzero: no frame read the last part; this window is hidden.
        let unseen = self.unseen.min(raw.events.len());
        let new_input = raw.events[unseen..].iter().any(is_input);
        if !self.held.is_empty() {
            let at = self.unseen.min(raw.events.len());
            raw.events.splice(at..at, self.held.drain(..));
        }
        if !self.files.is_empty() {
            let newer = std::mem::replace(&mut raw.dropped_files, std::mem::take(&mut self.files));
            raw.dropped_files.extend(newer);
        }
        let mut at = None;
        self.wait = false;
        self.later = 0;
        if !all {
            at = cut(&raw.events, bound, keys);
            if self.chosen.iter().any(|(_, key)| *key) {
                let places = keys.keymap.and_then(|keymap| {
                    places(&raw.events, keys.command_down, &self.chosen, keymap)
                });
                let (before, after, later) =
                    menu_cut(&raw.events, keys.command_down, places.as_deref());
                self.later = later;
                // A command with a known place waits for all the text before
                // it; typing on comes after it and cannot put it off.
                self.wait = before > 0 && (places.is_some() || !self.waited);
                let menu = if self.wait { Some(before) } else { after };
                at = at.into_iter().chain(menu).min();
            }
        }
        if let Some(at) = at.filter(|&at| at < raw.events.len()) {
            self.held = raw.events.split_off(at);
            // The part before the window lost the keyboard still has it.
            if let Some(focused) = self.held.iter().find_map(|e| match e {
                Event::WindowFocused(f) => Some(!f),
                _ => None,
            }) {
                raw.focused = focused;
            }
        }
        if !all && !raw.dropped_files.is_empty() && raw.events.iter().any(is_input) {
            self.files = std::mem::take(&mut raw.dropped_files);
        }
        // A close waits until the frame after the last of the input, which
        // must have read it before anything is asked or saved. In a hidden
        // window nothing reads it, so there only new input delays a close.
        let unread = if unseen > 0 {
            new_input
        } else {
            !self.held.is_empty() || !self.files.is_empty() || raw.events.iter().any(is_input)
        };
        let mut deferred = false;
        if !all && unread {
            if let Some(v) = raw.viewports.get_mut(&ViewportId::ROOT)
                && v.events.contains(&ViewportEvent::Close)
            {
                v.events.retain(|e| *e != ViewportEvent::Close);
                self.close = true;
                deferred = true;
            }
        } else if std::mem::take(&mut self.close) {
            raw.viewports
                .entry(ViewportId::ROOT)
                .or_default()
                .events
                .push(ViewportEvent::Close);
        }
        self.unseen = raw.events.len();
        deferred
    }
}

/// What the keyboard's state in this frame adds to [`cut`].
#[derive(Clone, Copy, Default)]
pub(super) struct Keys<'a> {
    /// A prompt, dialog or text field has the keyboard: Enter, Tab and the
    /// arrows act too.
    pub field: bool,
    /// Vim keys are on: `/`, `?` and `:` open a prompt.
    pub vim: bool,
    /// And not in Insert mode: `n` and `N` move, or finish an operator.
    pub vim_step: bool,
    /// A command modifier was already held when the frame began.
    pub command_down: bool,
    /// The shortcuts the menu's commands are chosen with.
    pub keymap: Option<&'a Keymap>,
}

/// A command the input is cut around.
#[derive(Clone, Copy)]
enum Command {
    Key(Key),
    Press(egui::PointerButton, egui::Pos2),
    Reader,
    /// Vim's `/`, `?`, `:`, `n` or `N`: only what follows it is cut off,
    /// as the shell answers it after the editor's part of the frame.
    Prompt,
}

/// Text, and what else the editor or a field applies itself.
fn is_input(e: &Event) -> bool {
    match e {
        Event::Text(_)
        | Event::Paste(_)
        | Event::PasteImage(_)
        | Event::Copy
        | Event::Cut
        | Event::Ime(egui::ImeEvent::Preedit { .. } | egui::ImeEvent::Commit(_)) => true,
        Event::Key { pressed, .. } => *pressed,
        _ => false,
    }
}

/// Cmd, Shift and their like, which egui reports as keys of their own.
fn is_modifier(key: Key) -> bool {
    use Key as K;
    matches!(
        key,
        K::ShiftLeft
            | K::ShiftRight
            | K::ControlLeft
            | K::ControlRight
            | K::AltLeft
            | K::AltRight
            | K::SuperLeft
            | K::SuperRight
    )
}

/// [`is_input`], but not the press of a modifier.
fn is_typed(e: &Event) -> bool {
    !matches!(e, Event::Key { key, .. } if is_modifier(*key)) && is_input(e)
}

/// [`is_typed`], a click or a screen reader's request: what a menu command
/// next to it must not change places with.
fn has_place(e: &Event) -> bool {
    is_typed(e)
        || matches!(
            e,
            Event::PointerButton { .. } | Event::AccessKitActionRequest(_)
        )
}

/// Whether this press does something other than edit at the caret.
fn is_command(
    key: Key,
    m: Modifiers,
    types: bool,
    bound: &dyn Fn(Key, Modifiers) -> bool,
    field: bool,
) -> bool {
    use Key as K;
    if bound(key, m) {
        return true;
    }
    if types {
        return false;
    }
    let moves = matches!(
        key,
        K::ArrowUp
            | K::ArrowDown
            | K::ArrowLeft
            | K::ArrowRight
            | K::Home
            | K::End
            | K::PageUp
            | K::PageDown
            | K::Enter
    );
    let edits = moves || matches!(key, K::Backspace | K::Delete | K::Insert);
    let function = key.name().len() > 1
        && key
            .name()
            .strip_prefix('F')
            .is_some_and(|n| n.bytes().all(|b| b.is_ascii_digit()));
    key == K::Escape
        || function
        || (field && (moves || key == K::Tab))
        || ((m.command || m.ctrl || m.alt || m.mac_cmd) && !edits)
}

/// Where this frame's events must end, if they are not to be applied in
/// one: before a command that follows input, and before input that follows
/// a command. A command is a shortcut, a pointer press or a request from a
/// screen reader.
///
/// Presses with no input between them share a frame when apart they would
/// be something else: a double click is two presses close in time, which a
/// later frame is not.
fn cut(events: &[Event], bound: &dyn Fn(Key, Modifiers) -> bool, keys: Keys<'_>) -> Option<usize> {
    if events.len() < 2 {
        return None;
    }
    // The end of the input so far.
    let mut input = 0;
    // The command so far, and whether its key was let go.
    let mut command: Option<(Command, bool)> = None;
    // Where the modifiers changed after it: the command's frame ends with
    // them as they were.
    let mut changed = None;
    // A modifier was pressed after it. A frame is read with the modifiers
    // it ends with, so the press waits for the next one even when nothing
    // follows: or a click before Shift went down would select.
    let mut pressed_after = false;
    let mut i = 0;
    while i < events.len() {
        let next = match &events[i] {
            // Neither input nor a command (#1294), and goes with the change
            // of the modifiers that follows it.
            Event::Key {
                key, pressed: true, ..
            } if is_modifier(*key) => {
                if command.is_some() {
                    changed.get_or_insert(i);
                    pressed_after = true;
                }
                None
            }
            Event::Key {
                key,
                pressed: true,
                modifiers: m,
                ..
            } => {
                // AltGr and Option type with a modifier held; Ctrl and Cmd
                // alone give no text, so text after them is not this key's.
                let types = (m.alt || !(m.command || m.ctrl || m.mac_cmd))
                    && matches!(events.get(i + 1), Some(Event::Text(_)));
                if is_command(*key, *m, types, bound, keys.field) {
                    Some((Command::Key(*key), types))
                } else {
                    // Input, like the text it may give.
                    if command.is_some() {
                        return Some(changed.unwrap_or(i));
                    }
                    input = i + 1;
                    None
                }
            }
            Event::PointerButton {
                pos,
                button,
                pressed: true,
                ..
            } => Some((Command::Press(*button, *pos), false)),
            Event::AccessKitActionRequest(_) => Some((Command::Reader, false)),
            Event::Key {
                key,
                pressed: false,
                ..
            } => {
                if let Some((Command::Key(k), released)) = &mut command {
                    *released |= k == key;
                }
                None
            }
            Event::ModifiersChanged(_) => {
                if command.is_some() {
                    changed.get_or_insert(i);
                }
                None
            }
            e if is_input(e) => {
                if command.is_some() {
                    return Some(changed.unwrap_or(i));
                }
                input = i + 1;
                if let Event::Text(t) = e
                    && ((keys.vim && matches!(t.as_str(), "/" | "?" | ":"))
                        || (keys.vim_step && matches!(t.as_str(), "n" | "N")))
                {
                    command = Some((Command::Prompt, false));
                }
                None
            }
            _ => None,
        };
        if let Some((key, types)) = next {
            match command {
                None if input > 0 => return Some(input),
                Some((last, released)) if changed.is_none() && joins(last, released, key) => {}
                Some(_) => return Some(changed.unwrap_or(i)),
                None => {}
            }
            command = Some((key, false));
            changed = None;
            pressed_after = false;
            // The key's own text stays with it.
            while types && matches!(events.get(i + 1), Some(Event::Text(_))) {
                i += 1;
            }
        }
        i += 1;
    }
    changed.filter(|_| pressed_after)
}

/// Whether the next command may share the last one's frame.
fn joins(last: Command, released: bool, next: Command) -> bool {
    match (last, next) {
        // A key held down repeats with no release in between.
        (Command::Key(a), Command::Key(b)) => a == b && !released,
        // The presses of a double or triple click.
        (Command::Press(a, at), Command::Press(b, to)) => {
            a == b && at.distance(to) <= egui::InputOptions::default().max_click_dist
        }
        // A screen reader acts on the tree it has seen: one frame's.
        (Command::Reader, Command::Reader) => true,
        _ => false,
    }
}

/// Whether Cmd or Ctrl is down from this event on, if it says.
fn command_down(e: &Event) -> Option<bool> {
    match e {
        Event::ModifiersChanged(m) => Some(m.command || m.ctrl),
        _ => None,
    }
}

/// For each command chosen from the Mac's menu, where Cmd or Ctrl went down
/// for it, when that is certain for all of them; else nothing.
///
/// The menu keeps the key's press, but its release arrives. A release with
/// no press is a command's: it belongs to the last time Cmd or Ctrl was
/// pressed in these events, with no input from that press to the release.
/// There must be as many as there are commands with that key, in their
/// order: a mouse choice, a repeating key and a release not yet here are
/// not told apart.
fn places(
    events: &[Event],
    held: bool,
    chosen: &[(MenuAction, bool)],
    keymap: &Keymap,
) -> Option<Vec<usize>> {
    let keys: Vec<Key> = chosen
        .iter()
        .map(|&(a, by_key)| Some(a.shortcut(keymap).filter(|_| by_key)?.logical_key))
        .collect::<Option<_>>()?;
    let mut releases: Vec<(Key, usize)> = Vec::new();
    // Keys whose press egui got.
    let mut pressed_keys: Vec<Key> = Vec::new();
    let mut was = held;
    // The press of Cmd or Ctrl a release can still belong to.
    let mut begun = None;
    for (i, e) in events.iter().enumerate() {
        if let Some(now) = command_down(e) {
            if now && !was {
                begun = Some(i);
            }
            was = now;
        } else if has_place(e) {
            // A press with other input in it is not a certain place.
            if was {
                releases.retain(|&(_, at)| Some(at) != begun);
            }
            begun = None;
        }
        if let Event::Key { key, pressed, .. } = e {
            if *pressed {
                pressed_keys.push(*key);
            } else if pressed_keys.contains(key) {
                pressed_keys.retain(|k| k != key);
            } else if let Some(at) = begun {
                releases.push((*key, at));
            }
        }
    }
    let mut places: Vec<usize> = Vec::with_capacity(keys.len());
    for (n, key) in keys.iter().enumerate() {
        let same = || releases.iter().filter(|(k, _)| k == key);
        if same().count() != keys.iter().filter(|k| *k == key).count() {
            return None;
        }
        let at = same()
            .nth(keys[..n].iter().filter(|k| *k == key).count())?
            .1;
        if places.last().is_some_and(|&last| at < last) {
            return None;
        }
        places.push(at);
    }
    Some(places)
}

/// For commands the Mac's menu chose with a key: how many events come before
/// the first, where to end the frame that runs it if none do, and how many
/// of the commands must stay for a later frame.
///
/// With `places` each command is where its key was, and those with nothing
/// typed or clicked between them run together. Without, all run together: the
/// menu keeps the key, so they belong to the first time Cmd or Ctrl was down that began in
/// these events with nothing else in it. One held from the frame before
/// (`held`) counts when there is none.
fn menu_cut(
    events: &[Event],
    held: bool,
    places: Option<&[usize]>,
) -> (usize, Option<usize>, usize) {
    let release = |from: usize| {
        events[from..]
            .iter()
            .position(|e| command_down(e) == Some(false))
            .map(|n| from + n)
    };
    let quiet = |from: usize| {
        !events[from..release(from).unwrap_or(events.len())]
            .iter()
            .any(|e| is_input(e) || matches!(e, Event::PointerButton { .. }))
    };
    let guess = || {
        let mut was = held;
        let mut presses = Vec::new();
        for (i, e) in events.iter().enumerate() {
            if let Some(now) = command_down(e) {
                if now && !was {
                    presses.push(i);
                }
                was = now;
            }
        }
        presses
            .iter()
            .copied()
            .find(|&p| quiet(p))
            .or_else(|| {
                if held {
                    Some(0)
                } else {
                    presses.last().copied()
                }
            })
            .unwrap_or(events.len())
    };
    let Some((first, places)) = places.and_then(|p| Some((*p.first()?, p))) else {
        let at = guess();
        if let Some(input) = events[..at].iter().rposition(is_input) {
            return (input + 1, None, 0);
        }
        let after = release(at).filter(|&up| events[up..].iter().any(is_input));
        return (0, after, 0);
    };
    let now = places
        .iter()
        .take_while(|&&p| !events[first..p].iter().any(has_place))
        .count();
    let (last, later) = (places[now - 1], places.len() - now);
    if let Some(last) = events[..first].iter().rposition(has_place) {
        return (last + 1, None, later);
    }
    let after = release(last).filter(|&up| events[up..].iter().any(is_input));
    (0, after, later)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn modifiers(m: Modifiers) -> Event {
        Event::ModifiersChanged(m)
    }

    fn text(t: &str) -> Event {
        Event::Text(t.into())
    }

    fn split(order: &mut InputOrder, events: Vec<Event>, all: bool) -> Vec<Event> {
        let mut raw = egui::RawInput {
            events,
            ..Default::default()
        };
        order.split(&mut raw, &|_, _| false, Keys::default(), all);
        order.frame_ran();
        raw.events
    }

    fn chose() -> InputOrder {
        let mut order = InputOrder::default();
        order.choose(vec![(MenuAction::New, true)]);
        order
    }

    /// The Mac's menu keeps the key: only Cmd going down shows where it was.
    #[test]
    fn a_menu_command_runs_between_the_text_typed_around_it() {
        let cmd = Modifiers::COMMAND;
        let all = vec![
            text("a"),
            modifiers(cmd),
            modifiers(Modifiers::NONE),
            text("b"),
        ];
        let mut order = chose();
        assert_eq!(split(&mut order, all.clone(), false), [all[0].clone()]);
        assert!(order.take_chosen().is_empty(), "a is not in the editor yet");
        assert_eq!(split(&mut order, Vec::new(), false), all[1..2]);
        assert_eq!(order.take_chosen().len(), 1);
        assert_eq!(split(&mut order, Vec::new(), false), all[2..]);
        assert!(!order.pending());

        // Chosen with no modifier (a function key, the mouse): the text
        // already there comes first.
        let mut order = chose();
        assert_eq!(split(&mut order, vec![text("a")], false), [text("a")]);
        assert!(order.take_chosen().is_empty());
        assert!(split(&mut order, Vec::new(), false).is_empty());
        assert_eq!(order.take_chosen().len(), 1);
    }

    #[test]
    fn nothing_is_held_when_the_app_is_ending() {
        let shortcut = Event::Key {
            key: Key::N,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::COMMAND,
        };
        let all = vec![text("a"), shortcut, text("b")];
        let mut order = InputOrder::default();
        assert_eq!(split(&mut order, all.clone(), false), [text("a")]);
        assert!(order.holding());
        assert_eq!(split(&mut order, vec![text("c")], true).len(), 3);
        assert!(!order.holding());
    }

    /// The part before the window lost the keyboard still has it, and the
    /// held part is ahead of newer input.
    #[test]
    fn held_input_stays_ahead_and_focus_follows_it() {
        let lost = Event::WindowFocused(false);
        let press = Event::PointerButton {
            pos: egui::Pos2::ZERO,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: Modifiers::NONE,
        };
        let mut order = InputOrder::default();
        let mut raw = egui::RawInput {
            events: vec![text("a"), press.clone(), lost.clone()],
            focused: false,
            ..Default::default()
        };
        order.split(&mut raw, &|_, _| false, Keys::default(), false);
        order.frame_ran();
        assert!(raw.focused);
        assert_eq!(
            split(&mut order, vec![text("z")], false),
            [press, lost],
            "then the newer text, which follows the press"
        );
        assert_eq!(split(&mut order, Vec::new(), false), [text("z")]);
    }

    /// Each part's last modifiers are those its events were given with, and
    /// a screen reader's request is a command too.
    #[test]
    fn modifiers_and_screen_reader_requests_stay_in_place() {
        let cmd = Modifiers::COMMAND;
        let key = |pressed| Event::Key {
            key: Key::N,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: cmd,
        };
        let all = vec![
            text("a"),
            modifiers(cmd),
            key(true),
            key(false),
            modifiers(Modifiers::NONE),
            text("b"),
        ];
        let mut order = InputOrder::default();
        assert_eq!(split(&mut order, all.clone(), false), all[..1]);
        assert_eq!(split(&mut order, Vec::new(), false), all[1..4]);
        assert_eq!(split(&mut order, Vec::new(), false), all[4..]);

        let click = Event::AccessKitActionRequest(egui::accesskit::ActionRequest {
            action: egui::accesskit::Action::Click,
            target_tree: egui::accesskit::TreeId::ROOT,
            target_node: egui::accesskit::NodeId(1),
            data: None,
        });
        let mut order = InputOrder::default();
        let first = split(&mut order, vec![text("a"), click.clone(), text("b")], false);
        assert_eq!(first, [text("a")]);
        assert_eq!(split(&mut order, Vec::new(), false), [click]);
        assert_eq!(split(&mut order, Vec::new(), false), [text("b")]);
    }

    /// Cmd held from the frame before, and a Cmd press that was not the
    /// menu's: the command still comes after the text typed before it.
    #[test]
    fn a_menu_command_is_not_run_ahead_of_earlier_text() {
        let down = modifiers(Modifiers::COMMAND);
        let up = modifiers(Modifiers::NONE);
        let mut order = chose();
        let mut raw = egui::RawInput {
            events: vec![up.clone(), text("a"), down.clone(), up.clone()],
            ..Default::default()
        };
        let keys = Keys {
            command_down: true,
            ..Keys::default()
        };
        order.split(&mut raw, &|_, _| false, keys, false);
        assert_eq!(raw.events, [up.clone(), text("a")]);
        assert!(order.take_chosen().is_empty());

        // Cmd+Left, which is not the menu's, then text, then Cmd+S.
        let left = Event::Key {
            key: Key::ArrowLeft,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::COMMAND,
        };
        let all = vec![
            down.clone(),
            left,
            up.clone(),
            text("a"),
            down.clone(),
            up.clone(),
        ];
        let mut order = chose();
        assert_eq!(split(&mut order, all.clone(), false), all[..4]);
        assert!(order.take_chosen().is_empty());
        assert_eq!(split(&mut order, Vec::new(), false), all[4..]);
        assert_eq!(order.take_chosen().len(), 1);
    }

    fn menu_keys() -> Keys<'static> {
        static KEYMAP: std::sync::LazyLock<Keymap> = std::sync::LazyLock::new(Keymap::default);
        Keys {
            keymap: Some(&KEYMAP),
            ..Keys::default()
        }
    }

    fn release(key: Key) -> Event {
        Event::Key {
            key,
            physical_key: None,
            pressed: false,
            repeat: false,
            modifiers: Modifiers::COMMAND,
        }
    }

    /// The frames `events` given in one take, and what runs in each.
    fn frames(
        chosen: &[(MenuAction, bool)],
        events: Vec<Event>,
    ) -> Vec<(Vec<Event>, Vec<MenuAction>)> {
        let mut order = InputOrder::default();
        order.choose(chosen.to_vec());
        let mut events = events;
        let mut frames = Vec::new();
        loop {
            let mut raw = egui::RawInput {
                events: std::mem::take(&mut events),
                ..Default::default()
            };
            order.split(&mut raw, &|_, _| false, menu_keys(), false);
            order.frame_ran();
            let ran = order.take_chosen().into_iter().map(|(a, _)| a).collect();
            frames.push((raw.events, ran));
            if !order.pending() {
                return frames;
            }
            assert!(frames.len() < 50);
        }
    }

    /// Each command's place among the text and the clicks (`^`): what came
    /// before it, then its name.
    fn story(chosen: &[(MenuAction, bool)], events: Vec<Event>) -> String {
        let all = events.clone();
        let mut story = String::new();
        let mut seen = Vec::new();
        for (events, ran) in frames(chosen, events) {
            for a in ran {
                story += &format!("[{a:?}]");
            }
            for e in &events {
                match e {
                    Event::Text(t) => story += t,
                    Event::PointerButton { pressed: true, .. } => story += "^",
                    _ => {}
                }
            }
            seen.extend(events);
        }
        assert_eq!(seen, all, "nothing lost, doubled or moved");
        story
    }

    /// A modifier as the Mac reports it: a key of its own, then the state.
    fn modifier(key: Key, pressed: bool, before: Modifiers, after: Modifiers) -> [Event; 2] {
        let event = Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: before,
        };
        [event, modifiers(after)]
    }

    /// A chord the menu took, with Shift too or not.
    fn menu_with(key: Key, shift: bool) -> Vec<Event> {
        let cmd = Modifiers::COMMAND;
        let (none, both) = (Modifiers::NONE, cmd.plus(Modifiers::SHIFT));
        let mut v = modifier(Key::SuperLeft, true, none, cmd).to_vec();
        if shift {
            v.extend(modifier(Key::ShiftLeft, true, cmd, both));
        }
        v.push(release(key));
        if shift {
            v.extend(modifier(Key::ShiftLeft, false, both, cmd));
        }
        v.extend(modifier(Key::SuperLeft, false, cmd, none));
        v
    }

    fn menu(key: Key) -> Vec<Event> {
        menu_with(key, false)
    }

    const SAVE: (MenuAction, bool) = (MenuAction::Save, true);
    const NEW: (MenuAction, bool) = (MenuAction::New, true);

    /// #1268. A command's frame comes before the text after it: the frame
    /// that runs it has none of that text.
    #[test]
    fn each_menu_command_has_its_own_place() {
        let a = || vec![text("a")];
        let b = || vec![text("b")];
        let c = || vec![text("c")];
        let all = [a(), menu(Key::S), b(), menu(Key::N), c()].concat();
        assert_eq!(story(&[SAVE, NEW], all), "a[Save]b[New]c");
        let all = [a(), menu(Key::S), b(), menu(Key::S), c()].concat();
        assert_eq!(story(&[SAVE, SAVE], all), "a[Save]b[Save]c");
        // With no text between them they share a frame.
        let all = [a(), menu(Key::S), menu(Key::N), b()].concat();
        assert_eq!(story(&[SAVE, NEW], all.clone()), "a[Save][New]b");
        assert!(
            frames(&[SAVE, NEW], all)
                .iter()
                .any(|(_, ran)| ran.len() == 2)
        );
        // Both keys in one hold of Cmd.
        let mut both = menu(Key::S);
        both.insert(3, release(Key::N));
        let all = [a(), both, b()].concat();
        assert_eq!(story(&[SAVE, NEW], all), "a[Save][New]b");
        // Cmd let go before the key.
        let tap = [
            modifier(Key::SuperLeft, true, Modifiers::NONE, Modifiers::COMMAND),
            modifier(Key::SuperLeft, false, Modifiers::COMMAND, Modifiers::NONE),
        ]
        .concat();
        let late = [tap.clone(), vec![release(Key::S)]].concat();
        let all = [tap, a(), late, b()].concat();
        assert_eq!(story(&[SAVE], all), "a[Save]b");
        // Shift's press is a key of its own, and not input.
        let save_as = (MenuAction::SaveAs, true);
        let all = [a(), menu_with(Key::S, true), b(), menu(Key::N), c()].concat();
        assert_eq!(story(&[save_as, NEW], all), "a[SaveAs]b[New]c");
    }

    /// #1294: egui reports Ctrl, Cmd and Shift as keys too. Their presses
    /// are neither input nor commands: a shortcut is one frame, and after
    /// text it is cut off whole.
    #[test]
    fn a_modifiers_own_press_cuts_nothing() {
        let (none, cmd) = (Modifiers::NONE, Modifiers::COMMAND);
        let both = cmd.plus(Modifiers::SHIFT);
        let key = |key, pressed, modifiers| Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers,
        };
        let plain = [
            modifier(Key::ControlLeft, true, none, cmd).to_vec(),
            vec![key(Key::S, true, cmd), key(Key::S, false, cmd)],
            modifier(Key::ControlLeft, false, cmd, none).to_vec(),
        ]
        .concat();
        let shifted = [
            modifier(Key::ControlLeft, true, none, cmd).to_vec(),
            modifier(Key::ShiftLeft, true, cmd, both).to_vec(),
            vec![key(Key::S, true, both), key(Key::S, false, both)],
            modifier(Key::ShiftLeft, false, both, cmd).to_vec(),
            modifier(Key::ControlLeft, false, cmd, none).to_vec(),
        ]
        .concat();
        let count = |events: Vec<Event>| {
            let frames = frames(&[], events.clone());
            let parts: Vec<Event> = frames.iter().flat_map(|(e, _)| e.clone()).collect();
            assert_eq!(parts, events, "nothing lost, doubled or moved");
            frames.len()
        };
        for chord in [plain, shifted] {
            assert_eq!(count(chord.clone()), 1);
            let after = [vec![text("a")], chord.clone()].concat();
            assert_eq!(count(after), 2);
            let twice = [chord.clone(), chord.clone()].concat();
            assert_eq!(count(twice), 2);
            let around = [vec![text("a")], chord, vec![text("b")]].concat();
            assert_eq!(count(around), 3);
        }
    }

    /// A click decides what a command acts on, so it keeps its place too.
    #[test]
    fn clicks_keep_their_place_among_the_menu_commands() {
        let click = || {
            [true, false].map(|pressed| Event::PointerButton {
                pos: egui::pos2(9.0, 9.0),
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            })
        };
        let b = || vec![text("b")];
        let all = [click().to_vec(), menu(Key::S)].concat();
        let ran = frames(&[SAVE], all.clone());
        assert_eq!(story(&[SAVE], all), "^[Save]");
        // In a later frame than the click, which that frame only then reads.
        assert!(ran[0].1.is_empty() && ran[0].0.len() >= 2, "{ran:?}");
        let all = [menu(Key::S), click().to_vec(), menu(Key::N)].concat();
        assert_eq!(story(&[SAVE, NEW], all), "[Save]^[New]");
        let all = [menu(Key::S), click().to_vec(), b(), menu(Key::S)].concat();
        assert_eq!(story(&[SAVE, SAVE], all), "[Save]^b[Save]");
        let all = [b(), click().to_vec(), menu(Key::S), b()].concat();
        assert_eq!(story(&[SAVE], all), "b^[Save]b");
    }

    /// What cannot be told apart runs as before, all at the first quiet Cmd.
    #[test]
    fn uncertain_menu_commands_run_together() {
        let around = |first: Key, second: Key| {
            [
                vec![text("a")],
                menu(first),
                vec![text("b")],
                menu(second),
                vec![text("c")],
            ]
            .concat()
        };
        let together = "a[Save][New]bc";
        // A mouse choice among them.
        let mouse = [SAVE, (MenuAction::New, false)];
        assert_eq!(story(&mouse, around(Key::S, Key::N)), together);
        // A release that is not the command's key, or none at all.
        assert_eq!(story(&[SAVE, NEW], around(Key::S, Key::M)), together);
        // The order of the releases is not that of the commands.
        assert_eq!(story(&[SAVE, NEW], around(Key::N, Key::S)), together);
        // A key held down repeats: more commands than releases.
        assert_eq!(
            story(&[SAVE, SAVE, SAVE], around(Key::S, Key::M)),
            "a[Save][Save][Save]bc"
        );
        // A release of a key whose press arrived is not a command's.
        let typed = vec![
            modifiers(Modifiers::NONE),
            Event::Key {
                key: Key::S,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            },
            text("s"),
            modifiers(Modifiers::COMMAND),
            release(Key::S),
            modifiers(Modifiers::NONE),
        ];
        assert_eq!(story(&[SAVE], typed), "s[Save]");
        // Cmd held from before: its release may be an earlier command's.
        let mut order = InputOrder::default();
        order.choose(vec![SAVE]);
        let mut raw = egui::RawInput {
            events: [
                vec![release(Key::S), modifiers(Modifiers::NONE), text("x")],
                menu(Key::M),
            ]
            .concat(),
            ..Default::default()
        };
        let keys = Keys {
            command_down: true,
            ..menu_keys()
        };
        order.split(&mut raw, &|_, _| false, keys, false);
        assert!(raw.events.contains(&text("x")));
        assert!(order.take_chosen().is_empty(), "the command comes after x");
    }

    /// Another shortcut before the command takes a frame of its own: the
    /// command still comes after the text typed before it.
    #[test]
    fn a_placed_command_waits_for_all_the_text_before_it() {
        let shortcut = Event::Key {
            key: Key::K,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::COMMAND,
        };
        let all = [
            vec![text("a"), modifiers(Modifiers::COMMAND), shortcut],
            vec![release(Key::K), modifiers(Modifiers::NONE), text("b")],
            menu(Key::S),
            vec![text("c")],
        ]
        .concat();
        assert_eq!(story(&[SAVE], all), "ab[Save]c");
    }
}
