//! "Match system" on Linux (#1239): the portal is followed on a thread of
//! its own, started only once Match system is drawn. The thread sleeps
//! until the portal speaks and is never joined, so neither start-up nor
//! quitting waits for it.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};

use eframe::egui;
use text3_app::appearance;
use text3_app::settings::ThemeChoice;
use text3_platform::appearance::{Appearance, Connect, follow};

use super::Shell;

const DARK: u8 = 1;
const LIGHT: u8 = 2;
const HIGH_CONTRAST: u8 = 4;

fn pack(a: Appearance) -> u8 {
    let scheme = match a.dark {
        Some(true) => DARK,
        Some(false) => LIGHT,
        None => 0,
    };
    scheme | if a.high_contrast { HIGH_CONTRAST } else { 0 }
}

fn unpack(bits: u8) -> Appearance {
    Appearance {
        dark: match bits & (DARK | LIGHT) {
            DARK => Some(true),
            LIGHT => Some(false),
            _ => None,
        },
        high_contrast: bits & HIGH_CONTRAST != 0,
    }
}

#[derive(Default)]
pub(super) struct SystemAppearance {
    /// Taken when the thread starts.
    waiting: Option<(Connect, Option<PathBuf>)>,
    /// The newest values, packed: however fast they change, a frame
    /// draws only what holds when it is made.
    seen: Arc<AtomicU8>,
}

impl SystemAppearance {
    pub(super) fn seen(&self) -> Appearance {
        unpack(self.seen.load(Ordering::Relaxed))
    }
}

impl Shell {
    /// Let Match system follow `portal`, keeping its values in the file
    /// `state` for the next first frame.
    pub(crate) fn follow_system_appearance(&mut self, portal: Connect, state: Option<PathBuf>) {
        self.appearance.waiting = Some((portal, state));
    }

    /// Start following, the first time Match system is to be drawn: the
    /// kept values at once, the portal's when it answers.
    pub(super) fn start_system_appearance(&mut self, ctx: &egui::Context) {
        if self.settings.theme != ThemeChoice::System || self.settings.color_theme.is_some() {
            return;
        }
        let Some((portal, state)) = self.appearance.waiting.take() else {
            return;
        };
        let kept = state.as_deref().map(appearance::load).unwrap_or_default();
        let seen = self.appearance.seen.clone();
        seen.store(pack(kept), Ordering::Relaxed);
        let ctx = ctx.clone();
        let spawned = std::thread::Builder::new()
            .name("appearance".to_owned())
            .spawn(move || {
                follow(portal, kept, |new| {
                    seen.store(pack(new), Ordering::Relaxed);
                    // Also wakes a window that is not focused.
                    ctx.request_repaint();
                    if let Some(path) = &state
                        && let Err(e) = appearance::save(path, new)
                    {
                        eprintln!("text3: system appearance not kept: {e}");
                    }
                });
            });
        if let Err(e) = spawned {
            eprintln!("text3: system appearance not followed: {e}");
        }
    }
}
