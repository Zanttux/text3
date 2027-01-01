//! The Set Up Text³ window: offered once on first start (#164, #295) and,
//! for the default apps alone, from Settings › General. On first start it
//! also asks, with one unticked check box, whether to check for updates
//! once a day. The platform work is in [`text3_app::defaults`].

use std::sync::mpsc::{Receiver, TryRecvError};

use text3_app::defaults::{self, Applied, Group, Support};
use text3_app::settings::UpdateChannel;

use super::{Shell, egui};

pub(super) struct DefaultApps {
    /// The default-apps part is shown.
    apps: bool,
    /// The first-start update question is shown.
    updates: bool,
    support: Support,
    /// Ticked groups, in [`Group::ALL`] order.
    chosen: [bool; 5],
    /// Whether Text³ already opens each group's main type (`None`: the
    /// platform does not say).
    current: [Option<bool>; 5],
    /// The result of the last attempt: (message, is error).
    outcome: Option<(String, bool)>,
    /// The user changed a tick (a late status then ticks nothing).
    touched: bool,
    /// Work running off the UI thread (`xdg-mime` starts a process per
    /// group, #319): the status query on opening, or applying.
    pending: Option<Receiver<Done>>,
    /// `pending` is an apply (its loss is reported as a failure).
    applying: bool,
    /// Unavailable because xdg-utils is not installed (Linux, #319).
    needs_xdg_utils: bool,
}

/// What the background work reports.
pub(super) enum Done {
    /// Whether Text³ is the default, per group.
    Current([Option<bool>; 5]),
    /// The result of applying, with the status afterwards.
    Applied(std::io::Result<Applied>, [Option<bool>; 5]),
}

/// The Set Up window's column width, text and controls included.
const SETUP_WIDTH: f32 = 460.0;

/// Run `work` on its own thread; the window polls the answer each frame.
/// Should no thread start, the channel closes and the window stops
/// waiting.
fn off_ui_thread(work: impl FnOnce() -> Done + Send + 'static) -> Receiver<Done> {
    let (tx, rx) = std::sync::mpsc::channel();
    let _ = std::thread::Builder::new()
        .name("text3-default-apps".into())
        .spawn(move || {
            let _ = tx.send(work());
        });
    rx
}

/// Whether an apply is running, also after its window was closed: a
/// status query from a reopened window waits for it instead of reading
/// half-applied defaults.
static APPLYING: std::sync::Mutex<bool> = std::sync::Mutex::new(false);
static APPLY_DONE: std::sync::Condvar = std::sync::Condvar::new();

fn applying_flag() -> std::sync::MutexGuard<'static, bool> {
    APPLYING
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Marks an apply as running until dropped: set on the UI thread before
/// the worker starts (no window for a query to slip in), dropped by the
/// worker when done, or with the closure if no thread could start.
struct ApplyRunning;

impl ApplyRunning {
    fn start() -> Self {
        *applying_flag() = true;
        ApplyRunning
    }
}

impl Drop for ApplyRunning {
    fn drop(&mut self) {
        *applying_flag() = false;
        APPLY_DONE.notify_all();
    }
}

/// Block until no apply is running.
fn wait_for_apply() {
    let mut running = applying_flag();
    while *running {
        running = APPLY_DONE
            .wait(running)
            .unwrap_or_else(std::sync::PoisonError::into_inner);
    }
}

impl Shell {
    /// First start: ask each question once. The default apps only where
    /// this copy can change them; the update question everywhere but the
    /// App Store build. A copy that cannot change defaults shows only the
    /// update question.
    pub fn offer_default_apps(&mut self) {
        let updates = !text3_app::STORE && !self.settings.updates_asked;
        let apps = !self.settings.default_apps_asked
            && defaults::current_exe()
                .is_ok_and(|exe| defaults::support(&exe) != Support::Unavailable);
        if apps || updates {
            self.open_setup(apps, updates);
        }
    }

    /// Settings › General › Default apps.
    pub(super) fn open_default_apps(&mut self) {
        self.open_setup(true, false);
    }

    fn open_setup(&mut self, apps: bool, updates: bool) {
        // Only the update question: no platform queries (on Linux they
        // start xdg-mime) at all.
        let (support, needs_xdg_utils, pending) = if apps {
            let exe = defaults::current_exe().ok();
            let support = exe
                .as_deref()
                .map_or(Support::Unavailable, defaults::support);
            let needs_xdg_utils = support == Support::Unavailable
                && exe.as_deref().is_some_and(defaults::needs_xdg_utils);
            // Asking whether Text³ is already the default starts xdg-mime
            // on Linux: off the UI thread, so the window opens at once
            // (#319).
            let pending = match exe {
                Some(exe) if support == Support::Direct => Some(off_ui_thread(move || {
                    wait_for_apply();
                    Done::Current(defaults::current_defaults(&exe))
                })),
                _ => None,
            };
            (support, needs_xdg_utils, pending)
        } else {
            (Support::Unavailable, false, None)
        };
        self.default_apps = Some(DefaultApps {
            apps,
            updates,
            support,
            chosen: Group::ALL.map(Group::preselected),
            current: [None; 5],
            outcome: None,
            touched: false,
            pending,
            applying: false,
            needs_xdg_utils,
        });
    }

    /// Take the background answer, if it has come.
    fn poll_default_apps(&self, state: &mut DefaultApps, ctx: &egui::Context) {
        let Some(rx) = &state.pending else {
            return;
        };
        let done = match rx.try_recv() {
            Ok(done) => done,
            Err(TryRecvError::Empty) => {
                ctx.request_repaint_after(std::time::Duration::from_millis(30));
                return;
            }
            Err(TryRecvError::Disconnected) => {
                // No answer: the worker could not start or stopped. A
                // status stays unknown; an apply must not fail silently.
                state.pending = None;
                if std::mem::take(&mut state.applying) {
                    let reason = self.t("default-apps-stopped", &[]);
                    state.outcome = Some((
                        self.t("default-apps-failed", &[("reason", reason.into())]),
                        true,
                    ));
                }
                return;
            }
        };
        state.pending = None;
        state.applying = false;
        match done {
            Done::Current(current) => {
                state.current = current;
                if !state.touched {
                    // Already ours stays ticked.
                    for (on, cur) in state.chosen.iter_mut().zip(current) {
                        *on |= cur == Some(true);
                    }
                }
            }
            Done::Applied(result, current) => {
                if result.is_ok() {
                    state.current = current;
                }
                state.outcome = Some(match result {
                    Ok(Applied::Set) => (self.t("default-apps-done", &[]), false),
                    Ok(Applied::OpenedSettings) => {
                        (self.t("default-apps-settings-opened", &[]), false)
                    }
                    Err(e) => (
                        self.t("default-apps-failed", &[("reason", e.to_string().into())]),
                        true,
                    ),
                });
            }
        }
    }

    /// Answering in any way (even closing) counts as asked.
    fn mark_default_apps_asked(&mut self) {
        if !self.settings.default_apps_asked {
            self.settings.default_apps_asked = true;
            self.save_settings();
        }
    }

    /// The window closed: each question it showed is answered.
    pub(super) fn setup_answered(&mut self, state: &DefaultApps) {
        if state.apps {
            self.mark_default_apps_asked();
        }
        if state.updates && !self.settings.updates_asked {
            self.settings.updates_asked = true;
            self.save_settings();
        }
    }

    /// The first-start check box: ticked turns daily checks on, on the
    /// channel this build came from; saved at once.
    fn set_check_updates(&mut self, on: bool) {
        self.settings.update_channel = if on {
            self.default_channel()
        } else {
            UpdateChannel::Off
        };
        self.settings.updates_asked = true;
        self.save_settings();
    }

    pub(super) fn default_apps_window(&mut self, ctx: &egui::Context) {
        let Some(mut state) = self.default_apps.take() else {
            return;
        };
        self.poll_default_apps(&mut state, ctx);
        let busy = state.pending.is_some();
        let l = |id: &str| self.t(id, &[]);
        // "Set Up Text³" when it asks about updates too; from Settings ›
        // Default apps it keeps its own title.
        let title = l(if state.updates {
            "setup-title"
        } else {
            "default-apps-title"
        });
        let body = match state.support {
            Support::Direct => l("default-apps-body"),
            Support::SystemSettings => l("default-apps-body-windows"),
            Support::Unavailable if state.needs_xdg_utils => l("default-apps-unavailable-xdg"),
            Support::Unavailable => l("default-apps-unavailable"),
        };
        let labels = Group::ALL.map(|g| {
            let examples: Vec<String> = g
                .extensions()
                .iter()
                .take(4)
                .map(|e| format!(".{e}"))
                .collect();
            (l(g.label_id()), examples.join(" "))
        });
        let already = l("default-apps-is-default");
        let apply_label = match state.support {
            Support::SystemSettings => l("default-apps-open-settings"),
            _ => l("default-apps-apply"),
        };
        let not_now = l("default-apps-not-now");
        let close_label = l("default-apps-close");
        let updates_label = l("first-run-check-updates");
        // A nightly build checks for nightlies: say so.
        let updates_detail = l(if self.default_channel() == UpdateChannel::Nightly {
            "first-run-check-updates-nightly-detail"
        } else {
            "first-run-check-updates-detail"
        });
        let updates_was = self.settings.update_channel != UpdateChannel::Off;
        let mut updates_on = updates_was;
        let muted = crate::theme::palette(ctx).muted;
        let mut open = true;
        let mut apply = false;
        let mut dismiss = false;
        let window_close = l("window-close");
        let (_, shown) = crate::floating::window(
            ctx,
            "text3-default-apps",
            &title,
            crate::floating::NOTICE,
            &mut open,
            &window_close,
            true,
            |ui| {
                ui.set_max_width(SETUP_WIDTH);
                if state.apps {
                    ui.label(body);
                    ui.add_space(8.0);
                }
                if state.apps && state.support == Support::Direct {
                    for (i, (label, examples)) in labels.iter().enumerate() {
                        ui.horizontal(|ui| {
                            if crate::barwidgets::check_box(ui, &mut state.chosen[i], label)
                                .changed()
                            {
                                state.touched = true;
                            }
                            ui.weak(examples);
                            if state.current[i] == Some(true) {
                                ui.weak(format!("· {already}"));
                            }
                        });
                    }
                    ui.add_space(8.0);
                }
                if let Some((msg, err)) = &state.outcome {
                    if *err {
                        ui.colored_label(ui.visuals().error_fg_color, msg);
                    } else {
                        ui.label(msg);
                    }
                    ui.add_space(4.0);
                }
                // The update question (#295): unticked, saved on toggle.
                if state.updates {
                    if state.apps {
                        ui.add_space(4.0);
                    }
                    let r = crate::barwidgets::check_box(ui, &mut updates_on, &updates_label);
                    // Top-down under the check box's text, like the
                    // details in Settings (#334, #340).
                    let indent = ui.spacing().icon_width + ui.spacing().icon_spacing;
                    super::detail_text_at(ui, &updates_detail, muted, indent);
                    let detail = updates_detail.clone();
                    ui.ctx()
                        .accesskit_node_builder(r.id, |n| n.set_description(detail));
                    ui.add_space(8.0);
                }
                // One row tall: a right-to-left layout on its own would take
                // all the height the window could grow to.
                let row = egui::vec2(ui.available_width(), ui.spacing().interact_size.y);
                ui.allocate_ui_with_layout(
                    row,
                    egui::Layout::right_to_left(egui::Align::Center),
                    |ui| {
                        if state.apps && state.support != Support::Unavailable {
                            let any = !busy
                                && (state.support != Support::Direct
                                    || state.chosen.contains(&true));
                            if ui
                                .add_enabled(any, egui::Button::new(&apply_label))
                                .clicked()
                            {
                                apply = true;
                            }
                        }
                        let done = state.outcome.as_ref().is_some_and(|(_, err)| !err);
                        let label = if done || !state.apps || state.support == Support::Unavailable
                        {
                            &close_label
                        } else {
                            &not_now
                        };
                        if ui.button(label).clicked() {
                            dismiss = true;
                        }
                    },
                );
            },
        );
        if apply {
            let groups: Vec<Group> = Group::ALL
                .into_iter()
                .zip(state.chosen)
                .filter_map(|(g, on)| on.then_some(g))
                .collect();
            // Applying starts programs (xdg-mime, the Settings app) and
            // writes files: off the UI thread too; the answer is polled.
            state.outcome = None;
            state.applying = true;
            let running = ApplyRunning::start();
            state.pending = Some(off_ui_thread(move || {
                let result = defaults::current_exe().and_then(|exe| {
                    let applied = defaults::apply(&exe, &groups)?;
                    drop(running);
                    Ok((applied, defaults::current_defaults(&exe)))
                });
                match result {
                    Ok((applied, current)) => Done::Applied(Ok(applied), current),
                    Err(e) => Done::Applied(Err(e), [None; 5]),
                }
            }));
            ctx.request_repaint();
            self.mark_default_apps_asked();
        }
        if updates_on != updates_was {
            self.set_check_updates(updates_on);
        }
        self.note_floating(super::Floating::DefaultApps, shown);
        if dismiss || !open {
            self.setup_answered(&state);
            self.focus_active();
        } else {
            self.default_apps = Some(state);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use text3_app::settings::Settings;
    use text3_app::workspace::Workspace;
    use text3_i18n::Localizer;

    struct Harness {
        shell: Shell,
        ctx: egui::Context,
        time: f64,
    }

    impl Harness {
        fn new() -> Self {
            Self::in_locale("en-US")
        }

        fn in_locale(locale: &str) -> Self {
            let shell = Shell::new(
                Workspace::new(None),
                Localizer::new(&[locale]).unwrap(),
                Vec::new(),
                0,
                None,
                Settings::default(),
                None,
            );
            let ctx = egui::Context::default();
            ctx.enable_accesskit();
            Self {
                shell,
                ctx,
                time: 0.0,
            }
        }

        fn frame(&mut self, events: Vec<egui::Event>) -> Option<egui::accesskit::TreeUpdate> {
            self.time += 0.05;
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1000.0, 700.0),
                )),
                time: Some(self.time),
                events,
                ..Default::default()
            };
            let shell = &mut self.shell;
            let mut out = self.ctx.run_ui(input, |ui| {
                let ctx = ui.ctx().clone();
                shell.default_apps_window(&ctx);
            });
            out.textures_delta.clear();
            out.platform_output.accesskit_update
        }

        /// The AccessKit node labelled `label` (buttons, check boxes) or
        /// with that value (text labels), if shown.
        fn find(&mut self, label: &str) -> Option<egui::accesskit::NodeId> {
            self.frame(Vec::new());
            let update = self.frame(Vec::new())?;
            update.nodes.into_iter().find_map(|(id, n)| {
                (n.label() == Some(label) || n.value() == Some(label)).then_some(id)
            })
        }

        /// Activate it as a screen reader would. (Pointer positions from
        /// the tree go stale once the window has settled.)
        fn click(&mut self, label: &str) {
            let target_node = self.find(label).unwrap_or_else(|| panic!("no {label:?}"));
            self.frame(vec![egui::Event::AccessKitActionRequest(
                egui::accesskit::ActionRequest {
                    action: egui::accesskit::Action::Click,
                    target_tree: egui::accesskit::TreeId::ROOT,
                    target_node,
                    data: None,
                },
            )]);
            self.frame(Vec::new());
        }
    }

    /// The window as each platform shows it (the test binary itself is
    /// not Text³.app, so the kind of support is set by hand).
    fn opened(support: Support) -> Harness {
        let mut h = Harness::new();
        h.shell.open_default_apps();
        let state = h.shell.default_apps.as_mut().unwrap();
        state.support = support;
        // Not what this computer has: it may lack xdg-utils (#1215).
        state.needs_xdg_utils = false;
        h
    }

    #[test]
    fn not_now_is_remembered_and_settings_reopen_it() {
        for (support, button) in [
            (Support::Direct, "default-apps-not-now"),
            (Support::SystemSettings, "default-apps-not-now"),
            (Support::Unavailable, "default-apps-close"),
        ] {
            let mut h = opened(support);
            if support == Support::Unavailable {
                let note = h.shell.t("default-apps-unavailable", &[]);
                assert!(h.find(&note).is_some());
            }
            let label = h.shell.t(button, &[]);
            h.click(&label);
            assert!(h.shell.default_apps.is_none(), "{support:?}: closed");
            assert!(h.shell.settings.default_apps_asked, "{support:?}");
            // Opened from Settings: the update question was not asked.
            assert!(!h.shell.settings.updates_asked, "{support:?}");
            // An answered offer is not made again.
            h.shell.settings.updates_asked = true;
            h.shell.offer_default_apps();
            assert!(h.shell.default_apps.is_none());
            // Settings › General still opens it.
            h.shell.open_default_apps();
            assert!(h.shell.default_apps.is_some());
        }
    }

    #[test]
    fn closing_the_window_counts_as_answered() {
        let mut h = opened(Support::Direct);
        // Ticking works from the keyboard and screen readers too.
        let md = h.shell.t(Group::Markdown.label_id(), &[]);
        h.click(&md);
        assert!(
            !h.shell.default_apps.as_ref().unwrap().chosen[1],
            "unticked"
        );
        assert!(!h.shell.settings.default_apps_asked, "not answered yet");
        // The window's × (#192).
        let close = h.shell.t("window-close", &[]);
        h.click(&close);
        assert!(h.shell.default_apps.is_none());
        assert!(h.shell.settings.default_apps_asked);
    }

    #[test]
    fn groups_shown_only_where_they_can_be_set() {
        let label = |h: &Harness| h.shell.t(Group::Markdown.label_id(), &[]);
        let mut h = opened(Support::Direct);
        let l = label(&h);
        assert!(h.find(&l).is_some(), "checkboxes on macOS and Linux");
        let mut h = opened(Support::SystemSettings);
        let l = label(&h);
        assert!(h.find(&l).is_none(), "Windows asks in its own Settings");
        let open = h.shell.t("default-apps-open-settings", &[]);
        assert!(h.find(&open).is_some());
    }

    /// The status comes from a background thread (#319): the window is
    /// there at once, Apply waits for the answer, and a group that is
    /// already Text³'s gets ticked unless the user changed ticks first.
    #[test]
    fn status_arrives_off_the_ui_thread() {
        for touch in [false, true] {
            let mut h = opened(Support::Direct);
            let (tx, rx) = std::sync::mpsc::channel();
            h.shell.default_apps.as_mut().unwrap().pending = Some(rx);
            let apply = h.shell.t("default-apps-apply", &[]);
            let md = h.shell.t(Group::Markdown.label_id(), &[]);
            if touch {
                h.click(&md);
            }
            // Waiting: the window shows, Apply does nothing yet.
            h.click(&apply);
            let s = h.shell.default_apps.as_ref().unwrap();
            assert!(s.outcome.is_none() && s.pending.is_some(), "busy");
            assert!(!s.chosen[4], "web not preselected");
            tx.send(Done::Current([
                None,
                Some(true),
                Some(false),
                Some(false),
                Some(true),
            ]))
            .unwrap();
            h.frame(Vec::new());
            let s = h.shell.default_apps.as_ref().unwrap();
            assert!(s.pending.is_none());
            assert_eq!(s.current[4], Some(true));
            assert_eq!(s.chosen[4], !touch, "already ours: ticked unless touched");
            assert_eq!(s.chosen[1], !touch, "the user's untick stands");
        }
    }

    /// Without xdg-mime (or any status) the window opens without waiting.
    #[test]
    fn nothing_pending_where_status_is_unknown() {
        for support in [Support::SystemSettings, Support::Unavailable] {
            let mut h = opened(support);
            let s = h.shell.default_apps.as_mut().unwrap();
            s.pending = None;
            let (tx, rx) = std::sync::mpsc::channel::<Done>();
            drop(tx);
            s.pending = Some(rx);
            h.frame(Vec::new());
            assert!(
                h.shell.default_apps.as_ref().unwrap().pending.is_none(),
                "a closed channel stops the wait"
            );
        }
    }

    /// An apply whose worker vanished is reported, not dropped.
    #[test]
    fn lost_apply_is_a_failure() {
        let mut h = opened(Support::Direct);
        let (tx, rx) = std::sync::mpsc::channel::<Done>();
        drop(tx);
        let s = h.shell.default_apps.as_mut().unwrap();
        s.pending = Some(rx);
        s.applying = true;
        h.frame(Vec::new());
        let s = h.shell.default_apps.as_ref().unwrap();
        assert!(s.pending.is_none() && !s.applying);
        assert!(matches!(s.outcome, Some((_, true))), "{:?}", s.outcome);
        let stopped = h.shell.t("default-apps-stopped", &[]);
        assert!(s.outcome.as_ref().unwrap().0.contains(&stopped));
    }

    /// A status query waits for a running apply, even one started from a
    /// window that has since closed.
    #[test]
    fn status_waits_for_a_running_apply() {
        let running = ApplyRunning::start();
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            wait_for_apply();
            let _ = tx.send(());
        });
        assert!(
            rx.recv_timeout(std::time::Duration::from_millis(100))
                .is_err(),
            "still applying"
        );
        drop(running);
        assert!(
            rx.recv_timeout(std::time::Duration::from_secs(5)).is_ok(),
            "released when the apply ends"
        );
    }

    /// Linux without xdg-utils says what to install (#319).
    #[test]
    fn missing_xdg_utils_is_explained() {
        let mut h = opened(Support::Unavailable);
        h.shell.default_apps.as_mut().unwrap().needs_xdg_utils = true;
        let note = h.shell.t("default-apps-unavailable-xdg", &[]);
        assert!(note.contains("xdg-utils"));
        assert!(h.find(&note).is_some());
        let close = h.shell.t("default-apps-close", &[]);
        assert!(h.find(&close).is_some());
        let apply = h.shell.t("default-apps-apply", &[]);
        assert!(h.find(&apply).is_none(), "nothing to apply");
    }

    /// The first-start window as each platform shows it, with both
    /// questions.
    fn first_run(support: Support) -> Harness {
        let mut h = Harness::new();
        h.shell.build = None;
        h.shell.open_setup(true, true);
        let state = h.shell.default_apps.as_mut().unwrap();
        state.support = support;
        // Not what this computer has: it may lack xdg-utils (#1215).
        state.needs_xdg_utils = false;
        h
    }

    /// First start (#295): one unticked check box under the file types,
    /// saved as soon as it is toggled; a nightly build turns on the
    /// nightly channel. Settings › Default apps does not ask it.
    #[test]
    fn first_run_asks_about_update_checks() {
        let mut h = first_run(Support::Direct);
        let title = h.shell.t("setup-title", &[]);
        assert_eq!(title, "Set Up Text³");
        assert!(h.find(&title).is_some(), "titled Set Up Text³");
        let stable_detail = h.shell.t("first-run-check-updates-detail", &[]);
        assert!(h.find(&stable_detail).is_some());
        let label = h.shell.t("first-run-check-updates", &[]);
        let md = h.shell.t(Group::Markdown.label_id(), &[]);
        assert!(h.find(&md).is_some(), "the default apps too");
        assert!(h.find(&label).is_some(), "found by its name");
        assert_eq!(h.shell.settings.update_channel, UpdateChannel::Off);
        h.click(&label);
        assert_eq!(h.shell.settings.update_channel, UpdateChannel::Stable);
        assert!(h.shell.settings.updates_asked, "saved on toggle");
        h.click(&label);
        assert_eq!(h.shell.settings.update_channel, UpdateChannel::Off);
        h.shell.build = Some(text3_app::update::Build {
            commit: "b34ca490123456789abcdef0123456789abcdef0",
            time: 0,
            nightly: true,
        });
        // A nightly build says it checks for untested nightlies.
        let nightly_detail = h.shell.t("first-run-check-updates-nightly-detail", &[]);
        assert!(nightly_detail.contains("nightly") && nightly_detail.contains("not tested"));
        assert!(h.find(&nightly_detail).is_some());
        assert!(h.find(&stable_detail).is_none());
        h.click(&label);
        assert_eq!(h.shell.settings.update_channel, UpdateChannel::Nightly);
        let not_now = h.shell.t("default-apps-not-now", &[]);
        h.click(&not_now);
        assert!(h.shell.default_apps.is_none());
        assert!(h.shell.settings.default_apps_asked && h.shell.settings.updates_asked);
        // Settings › Default apps: only the default apps, under their own
        // title.
        h.shell.open_default_apps();
        assert!(h.find(&label).is_none());
        let apps_title = h.shell.t("default-apps-title", &[]);
        assert_eq!(apps_title, "Open files with Text³");
        assert!(h.find(&apps_title).is_some());
        assert!(h.find(&title).is_none());
    }

    /// Closing without touching the check box answers both questions and
    /// leaves checks off.
    #[test]
    fn closing_answers_both_questions() {
        let mut h = first_run(Support::SystemSettings);
        let close = h.shell.t("window-close", &[]);
        h.click(&close);
        assert!(h.shell.default_apps.is_none());
        assert!(h.shell.settings.default_apps_asked && h.shell.settings.updates_asked);
        assert_eq!(h.shell.settings.update_channel, UpdateChannel::Off);
    }

    /// People who answered the default-apps offer before #295, and copies
    /// that cannot change defaults, see only the update question and Close.
    #[test]
    fn update_question_alone_is_asked_once() {
        if text3_app::STORE {
            return;
        }
        let mut h = Harness::new();
        h.shell.settings.default_apps_asked = true;
        h.shell.offer_default_apps();
        let s = h.shell.default_apps.as_ref().expect("asked once");
        assert!(!s.apps && s.updates);
        // No platform queries for a window without the default apps.
        assert_eq!(s.support, Support::Unavailable);
        assert_eq!(s.current, [None; 5]);
        let label = h.shell.t("first-run-check-updates", &[]);
        assert!(h.find(&label).is_some());
        for hidden in [
            h.shell.t("default-apps-body", &[]),
            h.shell.t("default-apps-unavailable", &[]),
            h.shell.t("default-apps-apply", &[]),
            h.shell.t("default-apps-not-now", &[]),
            h.shell.t(Group::Markdown.label_id(), &[]),
        ] {
            assert!(h.find(&hidden).is_none(), "{hidden}");
        }
        let close = h.shell.t("default-apps-close", &[]);
        h.click(&close);
        assert!(h.shell.default_apps.is_none());
        assert!(h.shell.settings.updates_asked);
        assert_eq!(h.shell.settings.update_channel, UpdateChannel::Off);
        h.shell.offer_default_apps();
        assert!(h.shell.default_apps.is_none(), "not asked again");
    }

    /// The update detail (#340, the #334 pattern): laid out top-down
    /// under the check box's text, so every wrapped line pushes the
    /// buttons down, wrapped inside the window's column, and the
    /// check box's accessible description.
    #[test]
    fn update_detail_sits_under_the_check_box_text() {
        use egui::accesskit::Role;
        for locale in ["en-US", "fi-FI", "de-DE"] {
            for nightly in [false, true] {
                let mut h = Harness::in_locale(locale);
                h.shell.build = nightly.then_some(text3_app::update::Build {
                    commit: "b34ca490123456789abcdef0123456789abcdef0",
                    time: 0,
                    nightly: true,
                });
                h.shell.open_setup(true, true);
                h.shell.default_apps.as_mut().unwrap().support = Support::Direct;
                let label = h.shell.t("first-run-check-updates", &[]);
                let detail = h.shell.t(
                    if nightly {
                        "first-run-check-updates-nightly-detail"
                    } else {
                        "first-run-check-updates-detail"
                    },
                    &[],
                );
                for _ in 0..3 {
                    h.frame(Vec::new());
                }
                let update = h.frame(Vec::new()).expect("tree");
                let node = |text: &str| {
                    update
                        .nodes
                        .iter()
                        .map(|(_, n)| n)
                        .find(|n| n.label() == Some(text) || n.value() == Some(text))
                        .unwrap_or_else(|| panic!("{locale}: {text:?} shown"))
                };
                let check = node(&label);
                assert_eq!(check.role(), Role::CheckBox);
                assert_eq!(check.description(), Some(detail.as_str()), "{locale}");
                let cb = check.bounds().unwrap();
                let d = node(&detail).bounds().unwrap();
                let style = h.ctx.style_of(h.ctx.theme());
                let indent = style.spacing.icon_width + style.spacing.icon_spacing;
                let ctx_msg = format!("{locale} nightly={nightly}: check {cb:?}, detail {d:?}");
                assert!(d.y0 >= cb.y1 - 0.5, "below the check box: {ctx_msg}");
                assert!(
                    (d.x0 - (cb.x0 + f64::from(indent))).abs() < 1.0,
                    "under the check box text: {ctx_msg}"
                );
                assert!(
                    d.x1 - cb.x0 <= f64::from(SETUP_WIDTH) + 0.5,
                    "inside the column: {ctx_msg}"
                );
                // Every wrapped line counts: the buttons start below it.
                let buttons_top = update
                    .nodes
                    .iter()
                    .map(|(_, n)| n)
                    .filter(|n| n.role() == Role::Button)
                    .filter_map(|n| n.bounds())
                    .filter(|b| b.y0 > d.y0)
                    .map(|b| b.y0)
                    .fold(f64::INFINITY, f64::min);
                assert!(buttons_top.is_finite(), "{ctx_msg}: buttons below");
                assert!(d.y1 <= buttons_top, "{ctx_msg}: buttons at {buttons_top}");
                if nightly {
                    assert!(d.height() > 30.0, "{ctx_msg}: wraps, or proves nothing");
                }
            }
        }
    }

    #[test]
    fn web_pages_are_not_preselected() {
        let mut h = Harness::new();
        h.shell.open_default_apps();
        let s = h.shell.default_apps.as_ref().unwrap();
        for (i, g) in Group::ALL.into_iter().enumerate() {
            if s.current[i] != Some(true) {
                assert_eq!(s.chosen[i], g.preselected(), "{g:?}");
            }
        }
    }
}
