//! Default apps window (#164): offered once on first start and from
//! Settings › General. The platform work is in [`text3_app::defaults`].

use std::sync::mpsc::{Receiver, TryRecvError};

use text3_app::defaults::{self, Applied, Group, Support};

use super::{Shell, egui};

pub(super) struct DefaultApps {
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
    /// First start: offer once, unless this copy cannot change defaults.
    pub fn offer_default_apps(&mut self) {
        if self.settings.default_apps_asked {
            return;
        }
        let Ok(exe) = defaults::current_exe() else {
            return;
        };
        if defaults::support(&exe) == Support::Unavailable {
            return;
        }
        self.open_default_apps();
    }

    pub(super) fn open_default_apps(&mut self) {
        let exe = defaults::current_exe().ok();
        let support = exe
            .as_deref()
            .map_or(Support::Unavailable, defaults::support);
        let needs_xdg_utils = support == Support::Unavailable
            && exe.as_deref().is_some_and(defaults::needs_xdg_utils);
        // Asking whether Text³ is already the default starts xdg-mime on
        // Linux: off the UI thread, so the window opens at once (#319).
        let pending = match exe {
            Some(exe) if support == Support::Direct => Some(off_ui_thread(move || {
                wait_for_apply();
                Done::Current(defaults::current_defaults(&exe))
            })),
            _ => None,
        };
        self.default_apps = Some(DefaultApps {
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
    pub(super) fn mark_default_apps_asked(&mut self) {
        if !self.settings.default_apps_asked {
            self.settings.default_apps_asked = true;
            self.save_settings();
        }
    }

    pub(super) fn default_apps_window(&mut self, ctx: &egui::Context) {
        let Some(mut state) = self.default_apps.take() else {
            return;
        };
        self.poll_default_apps(&mut state, ctx);
        let busy = state.pending.is_some();
        let l = |id: &str| self.t(id, &[]);
        let title = l("default-apps-title");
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
                ui.set_max_width(460.0);
                ui.label(body);
                ui.add_space(8.0);
                if state.support == Support::Direct {
                    for (i, (label, examples)) in labels.iter().enumerate() {
                        ui.horizontal(|ui| {
                            if ui.checkbox(&mut state.chosen[i], label).changed() {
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
                // One row tall: a right-to-left layout on its own would take
                // all the height the window could grow to.
                let row = egui::vec2(ui.available_width(), ui.spacing().interact_size.y);
                ui.allocate_ui_with_layout(
                    row,
                    egui::Layout::right_to_left(egui::Align::Center),
                    |ui| {
                        if state.support != Support::Unavailable {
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
                        let label = if done || state.support == Support::Unavailable {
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
        self.note_floating(super::Floating::DefaultApps, shown);
        if dismiss || !open {
            self.mark_default_apps_asked();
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
            let shell = Shell::new(
                Workspace::new(None),
                Localizer::new(&["en-US"]).unwrap(),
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
        h.shell.default_apps.as_mut().unwrap().support = support;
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
            // An answered offer is not made again.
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
