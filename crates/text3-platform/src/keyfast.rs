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
//! - no menu item has it as a key equivalent without ⌘ and ⌃ (a user's
//!   own shortcut, such as F6 or a plain Escape), and with ⇧ or ⌥ held,
//!   no such item uses that modifier at all;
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
    /// The first character of `charactersIgnoringModifiers`.
    pub ch: Option<char>,
}

/// A menu key equivalent without ⌘ and ⌃: its key (lowercase) and
/// whether it needs ⇧ or ⌥.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PlainEquivalent {
    pub ch: Option<char>,
    pub shift: bool,
    pub option: bool,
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

/// ⇧Tab arrives as a back-tab character; menus name the key as Tab.
fn normalize(c: char) -> char {
    match c {
        '\u{19}' => '\t',
        c => c.to_lowercase().next().unwrap_or(c),
    }
}

/// Whether a key down can skip the menu search: no menu item could take
/// it (see the module comment). `composing`: the window has marked text.
pub(crate) fn skips_menu_search(key: Key, composing: bool, plain: &[PlainEquivalent]) -> bool {
    if composing || key.command || key.control {
        return false;
    }
    let Some(ch) = key.ch else {
        return false;
    };
    if key.function && !is_navigation(ch) {
        return false;
    }
    let ch = normalize(ch);
    !plain.iter().any(|p| {
        p.ch.map(normalize) == Some(ch) || (key.shift && p.shift) || (key.option && p.option)
    })
}

#[cfg(target_os = "macos")]
pub(crate) use macos::install;

#[cfg(target_os = "macos")]
mod macos {
    use std::cell::{Cell, RefCell};
    use std::ptr::NonNull;

    use block2::RcBlock;
    use objc2::rc::Retained;
    use objc2::runtime::AnyObject;
    use objc2::{MainThreadMarker, msg_send, sel};
    use objc2_app_kit::{
        NSApplication, NSEvent, NSEventMask, NSEventModifierFlags, NSMenu, NSWindow,
    };

    use super::{Key, PlainEquivalent, skips_menu_search};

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
            if send_to_window(event, mtm) {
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
        let key = Key {
            command: flags.contains(NSEventModifierFlags::Command),
            control: flags.contains(NSEventModifierFlags::Control),
            function: flags.contains(NSEventModifierFlags::Function),
            shift: flags.contains(NSEventModifierFlags::Shift),
            option: flags.contains(NSEventModifierFlags::Option),
            ch: event
                .charactersIgnoringModifiers()
                .and_then(|s| s.to_string().chars().next()),
        };
        let skip = PLAIN.with_borrow(|plain| skips_menu_search(key, composing(&window), plain));
        if skip {
            window.sendEvent(event);
        }
        skip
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

    const PAGE_DOWN: char = '\u{F72D}';
    const DOWN: char = '\u{F701}';
    const F6: char = '\u{F709}';

    fn plain(c: char) -> Key {
        Key {
            ch: Some(c),
            ..Key::default()
        }
    }

    /// Typing and navigation keys skip the search.
    #[test]
    fn plain_typing_and_navigation_skip_the_menu_search() {
        for c in ['a', 'Z', 'ä', ' ', '\r', '\t', '\u{1b}', '\u{7f}'] {
            assert!(skips_menu_search(plain(c), false, &[]), "{c:?}");
        }
        for c in [
            PAGE_DOWN, DOWN, '\u{F729}', '\u{F72B}', '\u{F72C}', '\u{F728}',
        ] {
            let k = Key {
                function: true,
                ..plain(c)
            };
            assert!(skips_menu_search(k, false, &[]), "{c:?}");
        }
        // ⇧ and ⌥ alone (capitals, ⌥ characters, selection by ⇧arrows).
        let k = Key {
            shift: true,
            function: true,
            ..plain(DOWN)
        };
        assert!(skips_menu_search(k, false, &[]));
        let k = Key {
            option: true,
            ..plain('e')
        };
        assert!(skips_menu_search(k, false, &[]));
    }

    /// ⌘ and ⌃ shortcuts, F-keys and fn+letter (Globe shortcuts, the
    /// Window menu's tiling items) still reach the menu; so do the ⌃
    /// keys of keyboard navigation and VoiceOver (⌃F2, ⌃⌥ …).
    #[test]
    fn shortcuts_and_function_keys_reach_the_menu() {
        let cmd = Key {
            command: true,
            ..plain('n')
        };
        assert!(!skips_menu_search(cmd, false, &[]));
        let ctrl_f2 = Key {
            control: true,
            function: true,
            ..plain('\u{F705}')
        };
        assert!(!skips_menu_search(ctrl_f2, false, &[]));
        let vo = Key {
            control: true,
            option: true,
            ..plain(DOWN)
        };
        assert!(!skips_menu_search(vo, false, &[]));
        let f6 = Key {
            function: true,
            ..plain(F6)
        };
        assert!(!skips_menu_search(f6, false, &[]));
        let globe_f = Key {
            function: true,
            ..plain('f')
        };
        assert!(!skips_menu_search(globe_f, false, &[]));
        // No character to judge by: the usual way.
        assert!(!skips_menu_search(Key::default(), false, &[]));
    }

    /// A user's shortcut without ⌘ or ⌃ is a menu key: it, and with ⇧ or
    /// ⌥ every key of that modifier, take the usual way.
    #[test]
    fn plain_menu_shortcuts_reach_the_menu() {
        let esc = PlainEquivalent {
            ch: Some('\u{1b}'),
            shift: false,
            option: false,
        };
        assert!(!skips_menu_search(
            plain('\u{1b}'),
            false,
            std::slice::from_ref(&esc)
        ));
        assert!(skips_menu_search(plain('a'), false, &[esc]));
        let shift_tab = PlainEquivalent {
            ch: Some('\t'),
            shift: true,
            option: false,
        };
        let backtab = Key {
            shift: true,
            ..plain('\u{19}')
        };
        assert!(!skips_menu_search(
            backtab,
            false,
            std::slice::from_ref(&shift_tab)
        ));
        let capital = Key {
            shift: true,
            ..plain('A')
        };
        assert!(!skips_menu_search(
            capital,
            false,
            std::slice::from_ref(&shift_tab)
        ));
        assert!(skips_menu_search(plain('a'), false, &[shift_tab]));
        let opt_x = PlainEquivalent {
            ch: Some('x'),
            shift: false,
            option: true,
        };
        let opt_e = Key {
            option: true,
            ..plain('e')
        };
        assert!(!skips_menu_search(opt_e, false, &[opt_x]));
        // Letters compare without case.
        let p = PlainEquivalent {
            ch: Some('q'),
            shift: false,
            option: false,
        };
        assert!(!skips_menu_search(plain('Q'), false, &[p]));
    }

    /// While an input method composes (Japanese, Chinese) or after a dead
    /// key (⌥E), every key goes the usual way, so the composition sees
    /// exactly what it saw before.
    #[test]
    fn composition_gets_every_key_the_usual_way() {
        for c in ['a', 'e', ' ', '\r', '\u{1b}', DOWN] {
            assert!(!skips_menu_search(plain(c), true, &[]), "{c:?}");
        }
        // The dead key itself starts no composition yet: ⌥E is a plain
        // key down for the menu and goes to the window as before.
        let dead = Key {
            option: true,
            ..plain('e')
        };
        assert!(skips_menu_search(dead, false, &[]));
    }
}
