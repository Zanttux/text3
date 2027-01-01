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
//! there only the modifier going down shows where the command fell.

use eframe::egui::{self, Event, Key, Modifiers, ViewportEvent, ViewportId};

use crate::menu::MenuAction;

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
    /// `chosen` runs only after this frame, which has the text before it,
    wait: bool,
    /// and waits for one frame only: typing on must not put it off.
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
        std::mem::take(&mut self.chosen)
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
        keys: Keys,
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
        if !all {
            at = cut(&raw.events, bound, keys);
            if self.chosen.iter().any(|(_, key)| *key) {
                let (before, after) = menu_cut(&raw.events, keys.command_down);
                self.wait = before > 0 && !self.waited;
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
pub(super) struct Keys {
    /// A prompt, dialog or text field has the keyboard: Enter, Tab and the
    /// arrows act too.
    pub field: bool,
    /// Vim keys are on: `/`, `?` and `:` open a prompt.
    pub vim: bool,
    /// And not in Insert mode: `n` and `N` move, or finish an operator.
    pub vim_step: bool,
    /// A command modifier was already held when the frame began.
    pub command_down: bool,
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
fn cut(events: &[Event], bound: &dyn Fn(Key, Modifiers) -> bool, keys: Keys) -> Option<usize> {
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
    let mut i = 0;
    while i < events.len() {
        let next = match &events[i] {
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
            // The key's own text stays with it.
            while types && matches!(events.get(i + 1), Some(Event::Text(_))) {
                i += 1;
            }
        }
        i += 1;
    }
    None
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

/// For a command the Mac's menu chose with a key: how many events come
/// before it, and where to end the frame that runs it if none do.
///
/// The menu keeps the key, so the command belongs to a time Cmd or Ctrl was
/// down: the first one begun in these events with nothing else in it. One
/// held from the frame before (`held`) counts when there is none.
fn menu_cut(events: &[Event], held: bool) -> (usize, Option<usize>) {
    let down = |e: &Event| match e {
        Event::ModifiersChanged(m) => Some(m.command || m.ctrl),
        _ => None,
    };
    let release = |from: usize| {
        events[from..]
            .iter()
            .position(|e| down(e) == Some(false))
            .map(|n| from + n)
    };
    let quiet = |from: usize| {
        !events[from..release(from).unwrap_or(events.len())]
            .iter()
            .any(|e| is_input(e) || matches!(e, Event::PointerButton { .. }))
    };
    let mut was = held;
    let mut presses = Vec::new();
    for (i, e) in events.iter().enumerate() {
        if let Some(now) = down(e) {
            if now && !was {
                presses.push(i);
            }
            was = now;
        }
    }
    let chosen = presses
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
        .unwrap_or(events.len());
    if let Some(last) = events[..chosen].iter().rposition(is_input) {
        return (last + 1, None);
    }
    let after = release(chosen).filter(|&up| events[up..].iter().any(is_input));
    (0, after)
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
}
