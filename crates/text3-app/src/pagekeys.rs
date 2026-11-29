//! Page and edge keys for the views that have no caret: the log viewer,
//! the Markdown preview, the CSV grid and the data tree (#216). Each view
//! picks the keys it uses and what they mean there (docs/UX.md
//! "Keyboard"). The platform split for document edges is the editor's
//! (`crate::view::document_edge_mods`), so it is the same everywhere.

use eframe::egui::{self, Event, Key, Modifiers};

/// A navigation key, by meaning. Shift and Alt never match: none of these
/// views has range selection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Nav {
    Up,
    Down,
    PageUp,
    PageDown,
    /// Plain Home / End.
    Home,
    End,
    /// Ctrl+Home / Ctrl+End (Cmd+Home / Cmd+End on macOS).
    EdgeHome,
    EdgeEnd,
    /// Ctrl+Up / Ctrl+Down (Cmd+Up / Cmd+Down on macOS).
    EdgeUp,
    EdgeDown,
}

impl Nav {
    fn of(key: Key, m: &Modifiers) -> Option<Self> {
        if m.shift || m.alt {
            return None;
        }
        let edge_home_end = crate::view::document_edge_mods(m);
        let plain = !m.ctrl && !m.command && !m.mac_cmd;
        Some(match key {
            Key::ArrowUp if plain => Nav::Up,
            Key::ArrowDown if plain => Nav::Down,
            Key::ArrowUp if m.command => Nav::EdgeUp,
            Key::ArrowDown if m.command => Nav::EdgeDown,
            Key::PageUp if plain => Nav::PageUp,
            Key::PageDown if plain => Nav::PageDown,
            Key::Home if plain => Nav::Home,
            Key::End if plain => Nav::End,
            Key::Home if edge_home_end => Nav::EdgeHome,
            Key::End if edge_home_end => Nav::EdgeEnd,
            _ => return None,
        })
    }

    /// Document start/end as the editor reads them: Ctrl+Home/End, and on
    /// macOS also Cmd+Up/Down.
    pub fn document_edge(self) -> Option<bool> {
        match self {
            Nav::EdgeHome => Some(false),
            Nav::EdgeEnd => Some(true),
            Nav::EdgeUp if cfg!(target_os = "macos") => Some(false),
            Nav::EdgeDown if cfg!(target_os = "macos") => Some(true),
            _ => None,
        }
    }
}

/// Take the first pressed key this frame that means one of `wanted`;
/// it is removed from the input so nothing else acts on it.
pub fn take(ui: &egui::Ui, wanted: &[Nav]) -> Option<Nav> {
    take_where(ui, |n| wanted.contains(&n))
}

/// [`take`] with a predicate.
pub fn take_where(ui: &egui::Ui, wanted: impl Fn(Nav) -> bool) -> Option<Nav> {
    ui.input_mut(|i| {
        let at = i.events.iter().position(|e| match e {
            Event::Key {
                key,
                pressed: true,
                modifiers,
                ..
            } => Nav::of(*key, modifiers).is_some_and(&wanted),
            _ => false,
        })?;
        let Event::Key { key, modifiers, .. } = i.events.remove(at) else {
            return None;
        };
        Nav::of(key, &modifiers)
    })
}

/// Rows to move for a page: the rows that fit, less one so a row stays in
/// view (as in the editor), at least one.
pub fn page_rows(height: f32, row_h: f32) -> usize {
    if row_h <= 0.0 {
        return 1;
    }
    ((height / row_h).floor() as usize).saturating_sub(1).max(1)
}

/// Scroll the scroll area that `ui` is inside, at once (no animation):
/// a page is the visible height less one row; edges go to the ends.
pub fn scroll(ui: &egui::Ui, nav: Nav, row_h: f32) {
    let page = page_rows(ui.clip_rect().height(), row_h) as f32 * row_h;
    // A positive delta moves the content down, i.e. scrolls up.
    let dy = match nav {
        Nav::Up => row_h,
        Nav::Down => -row_h,
        Nav::PageUp => page,
        Nav::PageDown => -page,
        n => match n.document_edge() {
            Some(false) => f32::MAX / 4.0,
            Some(true) => -f32::MAX / 4.0,
            None => return,
        },
    };
    ui.scroll_with_delta_animation(egui::vec2(0.0, dy), egui::style::ScrollAnimation::none());
}

#[cfg(test)]
mod tests {
    use super::*;

    const NONE: Modifiers = Modifiers::NONE;

    #[test]
    fn keys_by_meaning() {
        let ctrl_or_cmd = Modifiers::COMMAND;
        assert_eq!(Nav::of(Key::PageDown, &NONE), Some(Nav::PageDown));
        assert_eq!(Nav::of(Key::Home, &NONE), Some(Nav::Home));
        assert_eq!(Nav::of(Key::Home, &ctrl_or_cmd), Some(Nav::EdgeHome));
        assert_eq!(Nav::of(Key::ArrowDown, &ctrl_or_cmd), Some(Nav::EdgeDown));
        assert_eq!(Nav::of(Key::PageDown, &Modifiers::SHIFT), None);
        assert_eq!(Nav::of(Key::PageDown, &ctrl_or_cmd), None);
        assert_eq!(Nav::of(Key::ArrowUp, &Modifiers::ALT), None);
        assert_eq!(Nav::EdgeEnd.document_edge(), Some(true));
        assert_eq!(
            Nav::EdgeUp.document_edge(),
            cfg!(target_os = "macos").then_some(false)
        );
        assert_eq!(Nav::PageUp.document_edge(), None);
    }

    #[test]
    fn page_keeps_one_row() {
        assert_eq!(page_rows(200.0, 20.0), 9);
        assert_eq!(page_rows(15.0, 20.0), 1);
        assert_eq!(page_rows(100.0, 0.0), 1);
    }
}
