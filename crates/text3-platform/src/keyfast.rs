//! macOS: keys that cannot be a menu shortcut skip AppKit's menu search
//! (#649).
//!
//! `-[NSApplication sendEvent:]` looks for a menu key equivalent on every
//! key down, before the window gets the key. That search re-populates the
//! Window menu each time (it is `NSApp.windowsMenu`: AppKit rebuilds its
//! window list and tiling items, with window-server round trips), about
//! 3 ms per key on an Apple M5 (#492). A key-down local monitor sends the
//! keys that no menu item can take straight to the window instead
//! (`-[NSWindow sendEvent:]`, which is what `NSApplication` does after an
//! unsuccessful search) and drops them from `NSApplication`'s own
//! handling. The Window menu stays as it is.
//!
//! A key takes the short way only when all of these hold:
//! - no ⌘ and no ⌃ (every default shortcut has one; ⌃F2 and the other
//!   keyboard-navigation and VoiceOver keys have ⌃);
//! - fn only on a navigation key (arrows, Home, End, Page Up/Down,
//!   forward Delete): F1–F20 and fn+letter (the system's Globe shortcuts,
//!   the Window menu's tiling items) go the usual way;
//! - a character in the Basic Multilingual Plane (the dictation key's 🎤
//!   and anything else above U+FFFF goes the usual way);
//! - no menu item has it as a key equivalent without ⌘ and ⌃ (⌥↑ Move
//!   Line Up, F6, a user's plain Escape). A function or named key (Tab,
//!   Esc, Return, Enter, Space, Backspace, the U+F700 range) matches only
//!   with the same ⇧ and ⌥; a printable one by its character, and with ⇧
//!   held any printable item that uses ⇧ counts (⌥ is not compared:
//!   `charactersIgnoringModifiers` drops it). Items whose shortcut needs
//!   fn on a key that is not a navigation key (AppKit's fn+D Start
//!   Dictation, fn+E Emoji & Symbols) are ignored: fn+letter takes the
//!   usual way anyway;
//! - it is for Text³'s editor window, that window is the key window, no
//!   modal session runs (native panels and sheets keep their default and
//!   cancel buttons), and no text is being composed (marked text of an
//!   input method or a dead key: the composition gets every key the usual
//!   way).
//!
//! Everything else, and every key when the monitor cannot tell, goes
//! through `NSApplication` unchanged.

/// What the decision needs to know about one key down.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct Key {
    pub command: bool,
    pub control: bool,
    pub function: bool,
    pub shift: bool,
    pub option: bool,
    /// The first character of `charactersIgnoringModifiers` (`None`: none,
    /// or not a whole character in its first UTF-16 unit).
    pub ch: Option<char>,
}

/// A menu key equivalent without ⌘ and ⌃: its key and whether it needs
/// ⇧, ⌥ or fn.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct PlainEquivalent {
    pub ch: Option<char>,
    pub shift: bool,
    pub option: bool,
    pub function: bool,
}

/// AppKit's function-key characters (NSEvent.h) that are navigation,
/// not commands: the arrows, forward Delete, Home, End, Page Up and Page
/// Down. They carry the fn flag even without the fn key.
fn is_navigation(c: char) -> bool {
    matches!(
        c as u32,
        0xF700..=0xF703 | 0xF728 | 0xF729 | 0xF72B | 0xF72C | 0xF72D
    )
}

/// One spelling per key: ⇧Tab arrives as back-tab, Backspace as BS or
/// DEL, Enter as ETX or Return; letters compare without case.
fn normalize(c: char) -> char {
    match c {
        '\u{19}' => '\t',
        '\u{8}' => '\u{7f}',
        '\u{3}' => '\r',
        c => c.to_lowercase().next().unwrap_or(c),
    }
}

/// A function or named key (normalized): its menu item matches only with
/// the same ⇧ and ⌥.
fn is_named(c: char) -> bool {
    matches!(c as u32, 0xF700..=0xF8FF) || matches!(c, '\t' | '\u{1b}' | '\r' | ' ' | '\u{7f}')
}

/// Whether `p` is a menu shortcut for `key` (whose character is `ch`,
/// normalized).
fn takes(p: &PlainEquivalent, key: Key, ch: char) -> bool {
    let Some(pc) = p.ch.map(normalize) else {
        return false;
    };
    if p.function && !is_navigation(pc) {
        return false;
    }
    if is_named(pc) {
        pc == ch && p.shift == key.shift && p.option == key.option
    } else {
        pc == ch || (key.shift && p.shift)
    }
}

/// Whether a key down can skip the menu search: no menu item could take
/// it (see the module comment). `composing` (the window has marked text)
/// is asked last, only for a key that could skip.
pub(crate) fn skips_menu_search(
    key: Key,
    plain: &[PlainEquivalent],
    composing: impl FnOnce() -> bool,
) -> bool {
    if key.command || key.control {
        return false;
    }
    let Some(ch) = key.ch.filter(|&c| u32::from(c) <= 0xFFFF) else {
        return false;
    };
    if key.function && !is_navigation(ch) {
        return false;
    }
    let ch = normalize(ch);
    !plain.iter().any(|p| takes(p, key, ch)) && !composing()
}

/// One ⌘ menu key equivalent as far as the produced-character match needs
/// it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct CommandEquivalent {
    pub ch: char,
    pub shift: bool,
    pub option: bool,
}

/// What a ⌘ key down is: the character without modifiers (`base`, what
/// the key is on a US layout and what AppKit's menu search compares) and
/// the one the layout produces with ⌥ (`produced`, `NSEvent.characters`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct CommandKey {
    pub control: bool,
    pub function: bool,
    pub shift: bool,
    pub option: bool,
    pub base: char,
    pub produced: char,
}

/// A ⌘⌥ key that types a punctuation character on the user's layout
/// (⌥8 is `[` on a Finnish keyboard, ⌥5 on a German one) belongs to the
/// ⌘ menu item for that character, as on a US keyboard where the item's
/// ⌘[ needs no ⌥ (#916): AppKit's own search compares the key without ⌥
/// (`8`) and finds nothing. Returns the item to run. It never takes a key
/// that a ⌘⌥ item of the menu already has (Replace on ⌘⌥F), and only a
/// non-alphanumeric character counts: ⌥ letters (å, ß, dead keys) stay
/// typing and shortcuts.
pub(crate) fn produced_match(key: CommandKey, items: &[CommandEquivalent]) -> Option<usize> {
    if key.control || key.function || !key.option {
        return None;
    }
    let (base, produced) = (normalize(key.base), normalize(key.produced));
    if base == produced || produced.is_alphanumeric() || is_named(produced) || is_named(base) {
        return None;
    }
    if items
        .iter()
        .any(|i| i.option && normalize(i.ch) == base && i.shift == key.shift)
    {
        return None;
    }
    items
        .iter()
        .position(|i| !i.option && i.shift == key.shift && normalize(i.ch) == produced)
}

#[cfg(target_os = "macos")]
pub(crate) use macos::{clear_marked, install};

#[cfg(target_os = "macos")]
mod macos {
    use std::cell::{Cell, RefCell};
    use std::ptr::NonNull;

    use block2::RcBlock;
    use objc2::rc::Retained;
    use objc2::runtime::AnyObject;
    use objc2::{MainThreadMarker, Message, msg_send, sel};
    use objc2_app_kit::{
        NSApplication, NSEvent, NSEventMask, NSEventModifierFlags, NSMenu, NSWindow,
    };

    use super::{CommandEquivalent, CommandKey, Key, PlainEquivalent, skips_menu_search};

    thread_local! {
        /// The editor window's content view (an address, only compared).
        static VIEW: Cell<usize> = const { Cell::new(0) };
        /// The menu's key equivalents without ⌘ and ⌃, read when the menu
        /// was (re)built.
        static PLAIN: RefCell<Vec<PlainEquivalent>> = const { RefCell::new(Vec::new()) };
        /// The monitor, kept for the life of the app.
        static MONITOR: RefCell<Option<Retained<AnyObject>>> = const { RefCell::new(None) };
    }

    /// See [`crate::skip_menu_search_for_plain_keys`].
    pub(crate) fn install(content_view: usize) {
        let Some(mtm) = MainThreadMarker::new() else {
            return;
        };
        if content_view != 0 {
            VIEW.set(content_view);
        }
        let app = NSApplication::sharedApplication(mtm);
        let mut plain = Vec::new();
        if let Some(menu) = app.mainMenu() {
            plain_equivalents(&menu, &mut plain);
        }
        PLAIN.replace(plain);
        if VIEW.get() == 0 || MONITOR.with_borrow(Option::is_some) {
            return;
        }
        let handler = RcBlock::new(move |event: NonNull<NSEvent>| -> *mut NSEvent {
            // SAFETY: AppKit passes a valid NSEvent to a local monitor,
            // on the main thread, for the duration of the call.
            #[allow(unsafe_code)]
            let event = unsafe { event.as_ref() };
            if send_to_window(event, mtm) || run_produced(event, mtm) {
                // Handled: AppKit's own dispatch (the menu search) skips it.
                std::ptr::null_mut()
            } else {
                std::ptr::from_ref(event).cast_mut()
            }
        });
        // SAFETY: the block returns the event it was given, or null (the
        // documented way to drop an event); it is called on the main
        // thread only. The monitor object is kept below.
        #[allow(unsafe_code)]
        let monitor = unsafe {
            NSEvent::addLocalMonitorForEventsMatchingMask_handler(NSEventMask::KeyDown, &handler)
        };
        MONITOR.replace(monitor);
    }

    /// The key equivalent a caller gives the items it wants emptied (see
    /// [`clear_marked`]): a private-use character with all four modifiers,
    /// which no real shortcut uses.
    pub(crate) const MARK: &str = "\u{F8FF}";

    fn mark_mask() -> NSEventModifierFlags {
        NSEventModifierFlags::Shift
            | NSEventModifierFlags::Option
            | NSEventModifierFlags::Control
            | NSEventModifierFlags::Command
    }

    /// Empties the key equivalent (and modifier mask) of every item of
    /// `menu` and its submenus that carries the mark; returns how many.
    /// muda 0.22 cannot clear a key equivalent (#652): it ignores
    /// `set_accelerator(None)`, so items are marked through muda and
    /// emptied here.
    pub(crate) fn clear_marked_in(menu: &NSMenu) -> usize {
        let mut n = 0;
        for item in menu.itemArray().iter() {
            if item.keyEquivalent().to_string() == MARK
                && item.keyEquivalentModifierMask() == mark_mask()
            {
                item.setKeyEquivalent(&objc2_foundation::NSString::new());
                item.setKeyEquivalentModifierMask(NSEventModifierFlags::empty());
                n += 1;
            }
            if let Some(sub) = item.submenu() {
                n += clear_marked_in(&sub);
            }
        }
        n
    }

    /// [`clear_marked_in`] on the application's main menu.
    pub(crate) fn clear_marked() {
        let Some(mtm) = MainThreadMarker::new() else {
            return;
        };
        if let Some(menu) = NSApplication::sharedApplication(mtm).mainMenu() {
            clear_marked_in(&menu);
        }
    }

    /// Every item of `menu` and its submenus whose key equivalent has no
    /// ⌘ and no ⌃.
    fn plain_equivalents(menu: &NSMenu, out: &mut Vec<PlainEquivalent>) {
        for item in menu.itemArray().iter() {
            let key = item.keyEquivalent().to_string();
            let mask = item.keyEquivalentModifierMask();
            if !key.is_empty()
                && !mask.contains(NSEventModifierFlags::Command)
                && !mask.contains(NSEventModifierFlags::Control)
            {
                out.push(PlainEquivalent {
                    ch: key.chars().next(),
                    shift: mask.contains(NSEventModifierFlags::Shift),
                    option: mask.contains(NSEventModifierFlags::Option),
                    function: mask.contains(NSEventModifierFlags::Function),
                });
            }
            if let Some(sub) = item.submenu() {
                plain_equivalents(&sub, out);
            }
        }
    }

    /// Sends `event` to the editor window, skipping the menu search, when
    /// it can be (module comment); returns whether it did.
    fn send_to_window(event: &NSEvent, mtm: MainThreadMarker) -> bool {
        let Some(window) = event.window(mtm) else {
            return false;
        };
        if !is_editor_window(&window, mtm) {
            return false;
        }
        let flags = event.modifierFlags();
        let command = flags.contains(NSEventModifierFlags::Command);
        let control = flags.contains(NSEventModifierFlags::Control);
        if command || control {
            return false;
        }
        // The first UTF-16 unit, without copying the string; a surrogate
        // (a character above U+FFFF) is no `char` and takes the usual way.
        let ch = event
            .charactersIgnoringModifiers()
            .filter(|s| s.length() > 0)
            .and_then(|s| char::from_u32(u32::from(s.characterAtIndex(0))));
        let key = Key {
            command,
            control,
            function: flags.contains(NSEventModifierFlags::Function),
            shift: flags.contains(NSEventModifierFlags::Shift),
            option: flags.contains(NSEventModifierFlags::Option),
            ch,
        };
        let skip = PLAIN.with_borrow(|plain| skips_menu_search(key, plain, || composing(&window)));
        if skip {
            window.sendEvent(event);
        }
        skip
    }

    /// Runs the menu item a ⌘⌥ key types the character of (see
    /// [`super::produced_match`]); returns whether it did, so the event is
    /// dropped and the item runs once (AppKit's search found none for it).
    fn run_produced(event: &NSEvent, mtm: MainThreadMarker) -> bool {
        let flags = event.modifierFlags();
        if !flags.contains(NSEventModifierFlags::Command)
            || !flags.contains(NSEventModifierFlags::Option)
        {
            return false;
        }
        let first = |s: Option<Retained<objc2_foundation::NSString>>| {
            s.filter(|s| s.length() > 0)
                .and_then(|s| char::from_u32(u32::from(s.characterAtIndex(0))))
        };
        let (Some(base), Some(produced)) = (
            first(event.charactersIgnoringModifiers()),
            first(event.characters()),
        ) else {
            return false;
        };
        let Some(window) = event.window(mtm) else {
            return false;
        };
        if !is_editor_window(&window, mtm) || composing(&window) {
            return false;
        }
        let key = CommandKey {
            control: flags.contains(NSEventModifierFlags::Control),
            function: flags.contains(NSEventModifierFlags::Function),
            shift: flags.contains(NSEventModifierFlags::Shift),
            option: true,
            base,
            produced,
        };
        // Cheap exits first: a letter or digit produced needs no menu walk.
        if key.base == key.produced || key.produced.is_alphanumeric() {
            return false;
        }
        let Some(menu) = NSApplication::sharedApplication(mtm).mainMenu() else {
            return false;
        };
        let mut found = Vec::new();
        command_items(&menu, &mut found);
        let infos: Vec<CommandEquivalent> = found.iter().map(|f| f.1).collect();
        let Some(i) = super::produced_match(key, &infos) else {
            return false;
        };
        let (owner, index) = &found[i].0;
        if !owner.itemAtIndex(*index).is_some_and(|it| it.isEnabled()) {
            return false;
        }
        owner.performActionForItemAtIndex(*index);
        true
    }

    /// Every item with a ⌘ (no ⌃) key equivalent, with its menu and index.
    #[allow(clippy::type_complexity)]
    fn command_items(menu: &NSMenu, out: &mut Vec<((Retained<NSMenu>, isize), CommandEquivalent)>) {
        for (index, item) in menu.itemArray().iter().enumerate() {
            let key = item.keyEquivalent().to_string();
            let mask = item.keyEquivalentModifierMask();
            if let Some(ch) = key.chars().next().filter(|_| {
                mask.contains(NSEventModifierFlags::Command)
                    && !mask.contains(NSEventModifierFlags::Control)
            }) {
                let owner = menu.retain();
                out.push((
                    (owner, index as isize),
                    CommandEquivalent {
                        ch,
                        shift: mask.contains(NSEventModifierFlags::Shift),
                        option: mask.contains(NSEventModifierFlags::Option),
                    },
                ));
            }
            if let Some(sub) = item.submenu() {
                command_items(&sub, out);
            }
        }
    }

    /// The editor window, key, and no modal session.
    fn is_editor_window(window: &NSWindow, mtm: MainThreadMarker) -> bool {
        let view = VIEW.get();
        let ours = window
            .contentView()
            .is_some_and(|v| std::ptr::from_ref(&*v).addr() == view);
        let app = NSApplication::sharedApplication(mtm);
        let key = app.keyWindow().is_some_and(|k| std::ptr::eq(&*k, window));
        ours && key && app.modalWindow().is_none()
    }

    /// Whether the window's first responder has marked text (an input
    /// method's composition or a dead key). A responder that takes no text
    /// input has none.
    fn composing(window: &NSWindow) -> bool {
        let Some(responder) = window.firstResponder() else {
            return false;
        };
        let responder: &AnyObject = &responder;
        // SAFETY: `respondsToSelector:` is NSObject's; `hasMarkedText` is
        // NSTextInputClient's and returns a BOOL; it is only sent to a
        // responder that implements it, on the main thread.
        #[allow(unsafe_code)]
        unsafe {
            let has: bool = msg_send![responder, respondsToSelector: sel!(hasMarkedText)];
            if !has {
                return false;
            }
            msg_send![responder, hasMarkedText]
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn items() -> Vec<CommandEquivalent> {
        let e = |ch, shift, option| CommandEquivalent { ch, shift, option };
        vec![
            e(']', false, false), // Indent
            e('[', false, false), // Outdent
            e('f', false, true),  // Replace, ⌘⌥F
            e('s', false, true),  // Save All
            e('/', false, false), // Toggle Comment
        ]
    }

    fn cmd_opt(base: char, produced: char) -> CommandKey {
        CommandKey {
            control: false,
            function: false,
            shift: false,
            option: true,
            base,
            produced,
        }
    }

    /// #916: on a Finnish layout ⌘⌥8 types `[` and ⌘⌥9 `]`, on a German
    /// one ⌘⌥5 and ⌘⌥6; they run Outdent and Indent as ⌘[ and ⌘] do on a
    /// US keyboard.
    #[test]
    fn option_brackets_run_the_bracket_items() {
        let items = items();
        // Finnish.
        assert_eq!(produced_match(cmd_opt('8', '['), &items), Some(1));
        assert_eq!(produced_match(cmd_opt('9', ']'), &items), Some(0));
        // German.
        assert_eq!(produced_match(cmd_opt('5', '['), &items), Some(1));
        assert_eq!(produced_match(cmd_opt('6', ']'), &items), Some(0));
        // A German ⌘⌥7 types `|`, which no item has.
        assert_eq!(produced_match(cmd_opt('7', '|'), &items), None);
    }

    /// The US keyboard needs no ⌥; keys that really are ⌘⌥ items, letters
    /// typed with ⌥, ⌃ chords and a character without a ⌘ item are left to
    /// AppKit and the editor.
    #[test]
    fn option_keys_that_mean_something_else_are_left_alone() {
        let items = items();
        // No ⌥ held: AppKit's own search handles it.
        let plain = CommandKey {
            option: false,
            ..cmd_opt('[', '[')
        };
        assert_eq!(produced_match(plain, &items), None);
        // Base and produced are the same key.
        assert_eq!(produced_match(cmd_opt('[', '['), &items), None);
        // ⌘⌥F is Replace even where ⌥F types `ƒ`; ⌘⌥S is Save All (ß, §).
        assert_eq!(produced_match(cmd_opt('f', 'ƒ'), &items), None);
        assert_eq!(produced_match(cmd_opt('s', 'ß'), &items), None);
        // ⌥ letters (å on Finnish ⌥A) are letters, not shortcuts.
        assert_eq!(produced_match(cmd_opt('a', 'å'), &items), None);
        // A produced character no item has (Finnish ⌥2 is `@`).
        assert_eq!(produced_match(cmd_opt('2', '@'), &items), None);
        // ⌃ and fn chords.
        let control = CommandKey {
            control: true,
            ..cmd_opt('8', '[')
        };
        assert_eq!(produced_match(control, &items), None);
        let function = CommandKey {
            function: true,
            ..cmd_opt('8', '[')
        };
        assert_eq!(produced_match(function, &items), None);
        // Arrow keys and other named keys keep their meaning.
        assert_eq!(
            produced_match(cmd_opt('\u{F702}', '\u{F702}'), &items),
            None
        );
        // With ⇧ the item must also have it (none here does).
        let shifted = CommandKey {
            shift: true,
            ..cmd_opt('8', '[')
        };
        assert_eq!(produced_match(shifted, &items), None);
    }

    const UP: char = '\u{F700}';
    const DOWN: char = '\u{F701}';
    const F2: char = '\u{F705}';
    const F6: char = '\u{F709}';
    const F11: char = '\u{F70E}';
    const PAGE_DOWN: char = '\u{F72D}';

    fn plain(c: char) -> Key {
        Key {
            ch: Some(c),
            ..Key::default()
        }
    }

    fn eq(c: char, shift: bool, option: bool, function: bool) -> PlainEquivalent {
        PlainEquivalent {
            ch: Some(c),
            shift,
            option,
            function,
        }
    }

    /// The menu's items without ⌘ and ⌃ with the default macOS keymap:
    /// Move Line Up/Down (⌥↑ ⌥↓), Duplicate Line (⌥⇧↓), bookmarks (F2,
    /// ⇧F2), regions (F6, ⇧F6), Distraction-Free (F11), and what AppKit
    /// adds to an Edit menu: Start Dictation (fn D), Emoji & Symbols
    /// (fn E).
    fn defaults() -> Vec<PlainEquivalent> {
        vec![
            eq(UP, false, true, false),
            eq(DOWN, false, true, false),
            eq(DOWN, true, true, false),
            eq(F2, false, false, false),
            eq(F2, true, false, false),
            eq(F6, false, false, false),
            eq(F6, true, false, false),
            eq(F11, false, false, false),
            eq('d', false, false, true),
            eq('e', false, false, true),
        ]
    }

    fn fast(key: Key, plain: &[PlainEquivalent]) -> bool {
        skips_menu_search(key, plain, || false)
    }

    /// Typing, ⇧ and ⌥ characters and navigation (also ⇧ for selecting)
    /// skip the search with the default menu; the defaults' own keys and
    /// F-keys do not.
    #[test]
    fn default_keymap_leaves_typing_and_navigation_fast() {
        let d = defaults();
        let with = |c: char, shift: bool, option: bool, function: bool| Key {
            shift,
            option,
            function,
            ..plain(c)
        };
        for c in ['a', 'd', 'e', 'Z', 'ä', ' ', '\r', '\t', '\u{1b}', '\u{7f}'] {
            assert!(fast(plain(c), &d), "{c:?}");
        }
        for c in [
            UP, DOWN, PAGE_DOWN, '\u{F729}', '\u{F72B}', '\u{F72C}', '\u{F728}',
        ] {
            assert!(fast(with(c, false, false, true), &d), "{c:?}");
        }
        assert!(fast(with(DOWN, true, false, true), &d), "⇧↓");
        assert!(fast(with('A', true, false, false), &d), "⇧A");
        assert!(fast(with('!', true, false, false), &d), "⇧1");
        assert!(fast(with('2', false, true, false), &d), "⌥2");
        assert!(fast(with('e', false, true, false), &d), "⌥E dead key");
        // The defaults' own keys go to the menu.
        assert!(!fast(with(UP, false, true, true), &d), "⌥↑");
        assert!(!fast(with(DOWN, false, true, true), &d), "⌥↓");
        assert!(!fast(with(DOWN, true, true, true), &d), "⌥⇧↓");
        for (c, shift) in [
            (F2, false),
            (F2, true),
            (F6, false),
            (F6, true),
            (F11, false),
        ] {
            assert!(!fast(with(c, shift, false, true), &d), "{c:?} {shift}");
        }
        // fn+D, fn+E: the usual way, for the fn, not for every d or e.
        assert!(!fast(with('d', false, false, true), &d));
        assert!(!fast(with('e', false, false, true), &d));
    }

    /// ⌘ and ⌃ shortcuts and fn on other keys still reach the menu; so do
    /// the ⌃ keys of keyboard navigation and VoiceOver (⌃F2, ⌃⌥ …), keys
    /// above U+FFFF (the dictation key's 🎤) and keys without a character.
    #[test]
    fn shortcuts_and_function_keys_reach_the_menu() {
        let d = defaults();
        let cmd = Key {
            command: true,
            ..plain('n')
        };
        assert!(!fast(cmd, &[]));
        let ctrl_f2 = Key {
            control: true,
            function: true,
            ..plain(F2)
        };
        assert!(!fast(ctrl_f2, &[]));
        let vo = Key {
            control: true,
            option: true,
            ..plain(DOWN)
        };
        assert!(!fast(vo, &d));
        let globe_f = Key {
            function: true,
            ..plain('f')
        };
        assert!(!fast(globe_f, &[]));
        assert!(!fast(plain('🎤'), &[]));
        assert!(!fast(Key::default(), &[]));
    }

    /// A user's shortcut without ⌘ or ⌃: a named key matches with exactly
    /// its ⇧ and ⌥, a printable one by its character, and with ⇧ held a
    /// printable ⇧ shortcut sends every ⇧ key the usual way.
    #[test]
    fn plain_menu_shortcuts_reach_the_menu() {
        let esc = [eq('\u{1b}', false, false, false)];
        assert!(!fast(plain('\u{1b}'), &esc));
        let shift_esc = Key {
            shift: true,
            ..plain('\u{1b}')
        };
        assert!(fast(shift_esc, &esc), "⇧Esc is not Esc");
        assert!(fast(plain('a'), &esc));
        let shift_tab = [eq('\t', true, false, false)];
        let backtab = Key {
            shift: true,
            ..plain('\u{19}')
        };
        assert!(!fast(backtab, &shift_tab));
        assert!(fast(plain('\t'), &shift_tab), "Tab is not ⇧Tab");
        let capital = Key {
            shift: true,
            ..plain('A')
        };
        assert!(fast(capital, &shift_tab), "a named ⇧ key is no blanket");
        // Backspace and Enter in either spelling.
        assert!(!fast(plain('\u{8}'), &[eq('\u{7f}', false, false, false)]));
        assert!(!fast(plain('\r'), &[eq('\u{3}', false, false, false)]));
        // Printable: by character, case aside; ⌥ keeps the character.
        let q = [eq('q', false, false, false)];
        assert!(!fast(plain('Q'), &q));
        let opt_q = Key {
            option: true,
            ..plain('q')
        };
        assert!(!fast(opt_q, &q));
        assert!(fast(plain('w'), &q));
        // A printable ⇧ shortcut: every ⇧ key the usual way.
        let shift_bang = [eq('!', true, false, false)];
        assert!(!fast(capital, &shift_bang));
        assert!(fast(plain('a'), &shift_bang));
        // No blanket ⌥.
        let opt_x = [eq('x', false, true, false)];
        let opt_e = Key {
            option: true,
            ..plain('e')
        };
        assert!(fast(opt_e, &opt_x));
    }

    /// While an input method composes (Japanese, Chinese) or after a dead
    /// key (⌥E), every key goes the usual way, so the composition sees
    /// exactly what it saw before; the window is only asked for keys that
    /// could skip.
    #[test]
    fn composition_gets_every_key_the_usual_way() {
        for c in ['a', 'e', ' ', '\r', '\u{1b}', DOWN] {
            assert!(!skips_menu_search(plain(c), &[], || true), "{c:?}");
        }
        let cmd = Key {
            command: true,
            ..plain('a')
        };
        let asked = std::cell::Cell::new(false);
        assert!(!skips_menu_search(cmd, &[], || {
            asked.set(true);
            true
        }));
        assert!(!asked.get(), "⌘ keys never ask");
    }
}

#[cfg(all(test, target_os = "macos"))]
mod clear_tests {
    use objc2::MainThreadMarker;
    use objc2::rc::Retained;
    use objc2_app_kit::{NSEventModifierFlags, NSMenu, NSMenuItem};
    use objc2_foundation::NSString;

    use super::macos::{MARK, clear_marked_in};

    fn item(mtm: MainThreadMarker, key: &str, mask: NSEventModifierFlags) -> Retained<NSMenuItem> {
        let i = NSMenuItem::new(mtm);
        i.setKeyEquivalent(&NSString::from_str(key));
        i.setKeyEquivalentModifierMask(mask);
        i
    }

    /// #652: marked items (also in submenus) end with no key equivalent
    /// and no modifiers; others keep theirs.
    #[test]
    fn marked_items_lose_their_key_equivalent() {
        // SAFETY: a menu that is never attached to the application or an
        // event loop is only touched from this one thread.
        #[allow(unsafe_code)]
        let mtm = unsafe { MainThreadMarker::new_unchecked() };
        let all = NSEventModifierFlags::Shift
            | NSEventModifierFlags::Option
            | NSEventModifierFlags::Control
            | NSEventModifierFlags::Command;
        let menu = NSMenu::new(mtm);
        let sub = NSMenu::new(mtm);
        let keep = item(mtm, "s", NSEventModifierFlags::Command);
        let gone = item(mtm, MARK, all);
        let nested = item(mtm, MARK, all);
        let holder = NSMenuItem::new(mtm);
        sub.addItem(&nested);
        holder.setSubmenu(Some(&sub));
        menu.addItem(&keep);
        menu.addItem(&gone);
        menu.addItem(&holder);

        assert_eq!(clear_marked_in(&menu), 2);
        for i in [&gone, &nested] {
            assert_eq!(i.keyEquivalent().to_string(), "");
            assert_eq!(i.keyEquivalentModifierMask(), NSEventModifierFlags::empty());
        }
        assert_eq!(keep.keyEquivalent().to_string(), "s");
        assert_eq!(
            keep.keyEquivalentModifierMask(),
            NSEventModifierFlags::Command
        );
    }
}
