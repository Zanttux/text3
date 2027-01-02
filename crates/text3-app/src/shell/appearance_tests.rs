//! "Match system" with a portal that answers, is silent or changes
//! (#1239).

use std::path::Path;
use std::sync::mpsc;
use std::time::Duration;

use eframe::egui;
use text3_app::appearance;
use text3_app::settings::{Settings, ThemeChoice};
use text3_app::workspace::Workspace;
use text3_i18n::Localizer;
use text3_platform::appearance::{Appearance, Bus, Call, Connect, Message, Setting};

use super::{Dialog, Shell};
use crate::theme::{self, Palette};

const PORTAL: &str = ":1.7";

/// A portal whose messages the test sends.
struct Portal {
    messages: mpsc::Receiver<Message>,
    serial: u32,
}

impl Bus for Portal {
    fn subscribe(&mut self) -> bool {
        true
    }
    fn send(&mut self, _call: Call) -> Option<u32> {
        self.serial += 1;
        Some(self.serial)
    }
    fn receive(&mut self) -> Option<Message> {
        self.messages.recv().ok()
    }
}

/// The portal, its sender, and whether the thread has connected. The
/// serials of the first calls are 1 (owner), 2 (scheme), 3 (contrast).
fn portal() -> (Connect, mpsc::Sender<Message>, mpsc::Receiver<()>) {
    let (send, messages) = mpsc::channel();
    let (connected, connections) = mpsc::channel();
    let connect: Connect = Box::new(move || {
        let _ = connected.send(());
        Some(Box::new(Portal {
            messages,
            serial: 0,
        }) as Box<dyn Bus>)
    });
    (connect, send, connections)
}

struct App {
    ctx: egui::Context,
    shell: Shell,
    repaints: mpsc::Receiver<()>,
}

impl App {
    fn new(theme: ThemeChoice) -> Self {
        let settings = Settings {
            theme,
            ..Settings::default()
        };
        let mut shell = Shell::new(
            Workspace::new(None),
            Localizer::new(&["en-US"]).unwrap(),
            Vec::new(),
            0,
            None,
            settings,
            None,
        );
        // These tests supply a portal; the runner's own contrast setting
        // must not change what that portal asks the app to draw.
        shell.os_high_contrast = false;
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        theme::install(&ctx);
        let (repaint, repaints) = mpsc::channel();
        ctx.set_request_repaint_callback(move |info| {
            if info.delay.is_zero() {
                let _ = repaint.send(());
            }
        });
        Self {
            ctx,
            shell,
            repaints,
        }
    }

    /// As in `main`, before the first frame.
    fn start(theme: ThemeChoice, connect: Connect, state: Option<&Path>) -> Self {
        let mut app = Self::new(theme);
        app.shell
            .follow_system_appearance(connect, state.map(Path::to_path_buf));
        app.shell.apply_theme(&app.ctx);
        app
    }

    fn palette(&self) -> &'static Palette {
        theme::palette(&self.ctx)
    }

    fn frame(&mut self) -> egui::FullOutput {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(900.0, 700.0),
            )),
            focused: false,
            ..Default::default()
        };
        let shell = &mut self.shell;
        let mut out = self.ctx.run_ui(input, |ui| {
            eframe::App::ui(shell, ui, &mut eframe::Frame::_new_kittest());
        });
        out.textures_delta.clear();
        out
    }

    /// Wait for the thread to ask for a repaint that draws `want`. Another
    /// request can come first.
    fn woken_to(&mut self, want: &Palette) {
        let end = std::time::Instant::now() + Duration::from_secs(10);
        while self.palette() != want {
            let left = end.saturating_duration_since(std::time::Instant::now());
            self.repaints.recv_timeout(left).expect("a repaint");
            self.frame();
        }
    }

    /// Draw until nothing asks for another frame: only then does a new
    /// request reach the callback.
    fn settle(&mut self) {
        for _ in 0..8 {
            self.frame();
        }
        // A request that is taken but not drawn would hold back the next one
        // (#1328). The limit is for a frame that always asks for another.
        for _ in 0..100 {
            if self.repaints.try_recv().is_err() {
                return;
            }
            while self.repaints.try_recv().is_ok() {}
            self.frame();
        }
        panic!("the window does not settle");
    }
}

fn values(dark: Option<bool>, high_contrast: bool) -> Appearance {
    Appearance {
        dark,
        high_contrast,
    }
}

fn answer(to: u32, value: u32) -> Message {
    Message::Value {
        to,
        value: Some(value),
    }
}

#[test]
fn frame_0_is_drawn_from_the_kept_values() {
    let d = tempfile::tempdir().unwrap();
    let state = d.path().join("appearance");
    for (dark, high, want) in [
        (Some(true), false, &theme::DARK),
        (Some(false), false, &theme::LIGHT),
        (Some(true), true, &theme::HIGH_CONTRAST),
        (Some(false), true, &theme::LIGHT_HIGH_CONTRAST),
        // Without values: dark, as before.
        (None, false, &theme::DARK),
    ] {
        appearance::save(&state, values(dark, high)).unwrap();
        // The portal never answers.
        let (connect, _send, _) = portal();
        let app = App::start(ThemeChoice::System, connect, Some(&state));
        assert_eq!(app.palette(), want, "{dark:?} {high}");
    }
    std::fs::remove_file(&state).unwrap();
    let (connect, _send, _) = portal();
    let app = App::start(ThemeChoice::System, connect, Some(&state));
    assert_eq!(app.palette(), &theme::DARK);
}

#[test]
fn an_answer_is_drawn_and_kept() {
    let d = tempfile::tempdir().unwrap();
    let state = d.path().join("appearance");
    let (connect, send, _) = portal();
    let mut app = App::start(ThemeChoice::System, connect, Some(&state));
    app.settle();
    send.send(answer(2, 2)).unwrap();
    app.woken_to(&theme::LIGHT);
    // Written after the repaint is asked for, on the portal's thread.
    let end = std::time::Instant::now() + Duration::from_secs(10);
    while appearance::load(&state) != values(Some(false), false) {
        assert!(std::time::Instant::now() < end, "kept");
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn a_change_leaves_the_dialog_and_selection() {
    let (connect, send, _) = portal();
    let mut app = App::start(ThemeChoice::System, connect, None);
    app.shell
        .editor_mut()
        .replace_range(0..0, "some selected text");
    app.shell.editor_mut().select(5..13);
    app.shell.dialog = Some(Dialog::ConfirmRevert);
    app.settle();
    let selection = app.shell.editor().selected_text();
    assert_eq!(selection.as_deref(), Some("selected"));
    let focus = app.ctx.memory(|m| m.focused());
    assert!(focus.is_some());
    send.send(Message::Owner {
        to: 1,
        name: PORTAL.into(),
    })
    .unwrap();
    send.send(Message::Changed {
        sender: PORTAL.into(),
        setting: Setting::ColorScheme,
        value: Some(2),
    })
    .unwrap();
    app.woken_to(&theme::LIGHT);
    assert!(matches!(app.shell.dialog, Some(Dialog::ConfirmRevert)));
    assert_eq!(app.shell.editor().selected_text(), selection);
    assert_eq!(app.ctx.memory(|m| m.focused()), focus);
}

#[test]
fn contrast_alone_keeps_dark_when_the_scheme_is_unknown() {
    let (connect, send, _) = portal();
    let mut app = App::start(ThemeChoice::System, connect, None);
    app.settle();
    send.send(answer(3, 1)).unwrap();
    app.woken_to(&theme::HIGH_CONTRAST);
    app.settle();
    send.send(answer(2, 0)).unwrap();
    app.woken_to(&theme::LIGHT_HIGH_CONTRAST);
}

#[test]
fn gtk_high_contrast_follows_the_portal_scheme() {
    let d = tempfile::tempdir().unwrap();
    let state = d.path().join("appearance");
    appearance::save(&state, values(Some(true), false)).unwrap();
    let (connect, _send, _) = portal();
    let mut app = App::new(ThemeChoice::System);
    app.shell.os_high_contrast = true;
    app.shell.follow_system_appearance(connect, Some(state));
    app.shell.apply_theme(&app.ctx);
    // Windows decides this by its scheme's window colour.
    if !cfg!(windows) {
        assert_eq!(app.palette(), &theme::HIGH_CONTRAST);
    }
}

#[test]
fn an_explicit_theme_ignores_the_portal_until_match_system_is_picked() {
    let d = tempfile::tempdir().unwrap();
    let state = d.path().join("appearance");
    appearance::save(&state, values(Some(false), true)).unwrap();
    for (choice, want) in [
        (ThemeChoice::Dark, &theme::DARK),
        (ThemeChoice::Light, &theme::LIGHT),
        (ThemeChoice::HighContrast, &theme::HIGH_CONTRAST),
        (ThemeChoice::HighContrastLight, &theme::LIGHT_HIGH_CONTRAST),
    ] {
        let (connect, _send, connections) = portal();
        let mut app = App::start(choice, connect, Some(&state));
        app.frame();
        assert_eq!(app.palette(), want, "{choice:?}");
        assert!(
            connections.try_recv().is_err(),
            "not started for {choice:?}"
        );
        app.shell.settings.theme = ThemeChoice::System;
        app.frame();
        assert_eq!(app.palette(), &theme::LIGHT_HIGH_CONTRAST);
        connections
            .recv_timeout(Duration::from_secs(10))
            .expect("started when picked");
    }
}

#[test]
fn the_x11_title_bar_gets_the_variant_drawn() {
    let d = tempfile::tempdir().unwrap();
    let state = d.path().join("appearance");
    appearance::save(&state, values(Some(false), false)).unwrap();
    let (connect, _send, _) = portal();
    let mut app = App::start(ThemeChoice::System, connect, Some(&state));
    let out = app.frame();
    let sent = out
        .viewport_output
        .values()
        .flat_map(|v| &v.commands)
        .any(|c| *c == egui::ViewportCommand::SetTheme(egui::SystemTheme::Light));
    // Windows sets its title bar itself (#365).
    assert_eq!(sent, !cfg!(windows));
}

#[test]
fn without_a_portal_match_system_is_left_to_the_window_library() {
    let mut app = App::new(ThemeChoice::System);
    app.shell.apply_theme(&app.ctx);
    assert_eq!(
        app.ctx.options(|o| o.theme_preference),
        egui::ThemePreference::System
    );
}

/// Background threads (fonts, spelling) ask for a frame at any moment. One
/// that asks during the last frame the helper draws must not hide the
/// request the test waits for (#1328): egui passes on no second request
/// while the first is not drawn.
#[test]
fn a_request_while_settling_does_not_hide_the_next() {
    let (connect, send, _) = portal();
    let mut app = App::start(ThemeChoice::System, connect, None);
    let frames = std::sync::atomic::AtomicUsize::new(0);
    app.ctx.on_end_pass(
        "another thread",
        std::sync::Arc::new(move |ui| {
            if frames.fetch_add(1, std::sync::atomic::Ordering::Relaxed) == 7 {
                ui.ctx().request_repaint();
            }
        }),
    );
    app.settle();
    send.send(answer(2, 2)).unwrap();
    app.woken_to(&theme::LIGHT);
}
