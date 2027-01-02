//! Text³ desktop entry point.
//!
//! Release builds on Windows use the GUI subsystem, so starting Text³ does
//! not open a console window. CLI commands that print and exit attach to
//! the parent's console; output the shell redirected to a file or pipe
//! stays there as UTF-8 bytes. Their console output may appear after the
//! shell prompt because the shell does not wait for GUI-subsystem
//! programs; this is normal Windows behaviour. Debug builds keep the console for development.

#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod barwidgets;
mod dialogbuttons;
mod diffview;
mod extensions;
mod find;
mod floating;
mod focus;
mod folderpanel;
mod guides;
mod iconpack;
mod icons;
mod imagecache;
mod invisibles;
mod itemlist;
mod logview;
mod mdparse;
mod menu;
mod pagekeys;
mod palette;
mod preview;
mod shell;
mod sidebar;
mod structured;
mod surface;
mod swatches;
mod tabstops;
mod theme;
mod theme_import;
mod themes;
mod toolbarview;
mod view;
mod wordlist;

use std::path::PathBuf;

use text3_app::session::Session;
use text3_app::settings::Settings;
use text3_app::workspace::{Preload, Workspace};
use text3_i18n::Localizer;
use text3_io::recovery::RecoveryStore;

fn main() -> eframe::Result {
    // TEXT3_MEASURE_STARTUP: start-up timings (text3_app::startprobe).
    text3_app::startprobe::start();
    let mut parsed = text3_app::cli::parse(std::env::args_os().skip(1));
    if let text3_app::cli::Parsed::Run(c) = &mut parsed {
        c.find_places(std::path::Path::exists);
    }
    let parsed = parsed;
    match &parsed {
        text3_app::cli::Parsed::Version
        | text3_app::cli::Parsed::Help
        | text3_app::cli::Parsed::Unknown(_)
        | text3_app::cli::Parsed::DiffNeedsTwo
        | text3_app::cli::Parsed::Register
        | text3_app::cli::Parsed::Unregister
        | text3_app::cli::Parsed::DefaultApps(_) => {
            text3_platform::attach_parent_console();
        }
        text3_app::cli::Parsed::Run(_) => {}
    }
    if parsed == text3_app::cli::Parsed::Version {
        println!("Text³ {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    let cli = match &parsed {
        text3_app::cli::Parsed::Run(c) => Some(c),
        _ => None,
    };
    let diff = cli.and_then(|c| c.diff.clone());
    let places = cli.map(|c| c.places.clone()).unwrap_or_default();
    // Another program waits for this process (#1131): a window of its own,
    // which neither takes nor leaves the session and the unsaved texts of
    // the usual one.
    let (waited_for, input) = cli.map_or((false, false), |c| (c.wait, c.input));
    let (large, mut paths): (Vec<PathBuf>, Vec<PathBuf>) = cli
        .map(|c| c.paths.clone())
        .unwrap_or_default()
        .into_iter()
        .partition(|p| shell::Shell::is_large(p));
    // Files named to edit, for the system's recent documents (#722);
    // not the --diff sides.
    let named = paths.clone();
    // Both sides of --diff open as tabs (so either can be edited).
    if let Some((l, r)) = &diff {
        paths.push(r.clone());
        paths.push(l.clone());
    }
    // The files load on a thread of their own while settings, recovery,
    // the window and its renderer are made; the app takes them when it is
    // built (#312). Not in the Mac App Store build: its file access comes
    // back with the bookmarks below, so they load when the app is built.
    // The Microsoft Store MSIX has no sandbox and preloads (#687).
    let preload = Preload::start(paths.clone(), text3_app::MAC_STORE);

    // First start after the update from an earlier version: copy its folders (once, never
    // overwriting, old folders untouched; text3_app::migrate). Only when
    // the editor starts: --help, --register and usage errors leave the
    // user's folders alone.
    let migrated = if cli.is_some() {
        text3_app::migrate::run(&text3_app::migrate::default_pairs())
    } else {
        0
    };

    let settings_dir = Settings::default_dir();
    // Where a Windows OpenGL fallback is remembered (see below).
    let renderer_file = settings_dir.as_ref().map(|d| d.join("renderer"));
    let chosen_renderer = renderer(renderer_file.as_deref());
    // Windows: the OpenGL driver loads on a helper thread while this one
    // reads the settings, opens the files and creates the window (#554);
    // a no-op elsewhere.
    let warm = warm_gl(
        cli.is_some(),
        !matches!(chosen_renderer, eframe::Renderer::Wgpu),
        text3_app::migrate::var("GL_WARM").as_deref(),
    );
    if warm {
        text3_platform::warm_opengl(text3_app::startprobe::mark);
    }
    let settings = settings_dir
        .as_deref()
        .map(Settings::load)
        .unwrap_or_default();
    text3_app::startprobe::mark("settings");

    // Language: macOS `-AppleLanguages` on the command line, then
    // TEXT3_LOCALE (or its earlier name), then the user's choice, then the
    // system. The first two last for this run only (#611).
    let requested = text3_app::cli::requested_languages(
        cli,
        text3_app::migrate::var("LOCALE"),
        settings.locale.clone(),
        sys_locale::get_locales(),
    );
    let refs: Vec<&str> = requested.iter().map(String::as_str).collect();
    let l10n = match Localizer::new(&refs) {
        Ok(l) => l,
        Err(e) => {
            // Embedded resources are checked by tests; this is a build bug.
            eprintln!("text3: localization resources are invalid: {e:?}");
            std::process::exit(2);
        }
    };

    // Help and usage errors need the localizer; print and exit.
    match &parsed {
        text3_app::cli::Parsed::Help => {
            println!(
                "{}\n{}",
                l10n.get("cli-help"),
                l10n.get("cli-help-integration")
            );
            return Ok(());
        }
        text3_app::cli::Parsed::Register
        | text3_app::cli::Parsed::Unregister
        | text3_app::cli::Parsed::DefaultApps(_)
            if text3_app::STORE =>
        {
            // Store builds: installing, Open With and defaults are handled
            // by the system and the store (the MSIX package declares the
            // file types).
            println!(
                "{}",
                l10n.get(if cfg!(windows) {
                    "cli-register-store-windows"
                } else {
                    "cli-register-macos"
                })
            );
            return Ok(());
        }
        text3_app::cli::Parsed::Register | text3_app::cli::Parsed::Unregister => {
            let register = parsed == text3_app::cli::Parsed::Register;
            std::process::exit(shell_registration(&l10n, register));
        }
        text3_app::cli::Parsed::DefaultApps(list) => {
            let code = default_apps_cli(
                &l10n,
                list.as_deref(),
                settings_dir.as_deref(),
                settings.clone(),
            );
            std::process::exit(code);
        }
        text3_app::cli::Parsed::Unknown(arg) => {
            let mut args = text3_i18n::FluentArgs::new();
            args.set("option", arg.as_str());
            // Bidi isolation marks are for GUI text; terminals show them.
            let msg = l10n
                .format("cli-unknown-option", Some(&args))
                .replace(['\u{2068}', '\u{2069}'], "");
            eprintln!("text3: {msg}\n\n{}", l10n.get("cli-help"));
            std::process::exit(2);
        }
        text3_app::cli::Parsed::DiffNeedsTwo => {
            eprintln!(
                "text3: {}\n\n{}",
                l10n.get("cli-diff-needs-two"),
                l10n.get("cli-help")
            );
            std::process::exit(2);
        }
        _ => {}
    }

    // Crash recovery. TEXT3_RECOVERY_DIR (or its earlier name) overrides
    // the location.
    let recovery_dir = text3_app::migrate::var_os("RECOVERY_DIR")
        .map(PathBuf::from)
        .or_else(|| {
            text3_app::settings::portable_root()
                .or_else(text3_app::settings::package_root)
                .map(|r| r.join("recovery"))
        })
        .or_else(RecoveryStore::default_dir);
    // The session file lives next to the recovery directory.
    let session_file = recovery_dir
        .as_ref()
        .and_then(|d| d.parent())
        .map(|d| d.join("session"));
    // The desktop's light or dark, for the next first frame (Linux).
    let appearance_file = recovery_dir
        .as_ref()
        .and_then(|d| d.parent())
        .map(|d| d.join("appearance"));
    // Local history lives next to the recovery directory too.
    let history = recovery_dir
        .as_ref()
        .and_then(|d| d.parent())
        .and_then(|d| {
            let dir = d.join("History");
            text3_io::history::HistoryStore::open(&dir)
                .inspect_err(|e| {
                    eprintln!("text3: local history disabled ({}): {e}", dir.display())
                })
                .ok()
        });
    let store = recovery_dir.and_then(|dir| match RecoveryStore::open(&dir) {
        Ok(s) => Some(s),
        Err(e) => {
            eprintln!("text3: recovery disabled ({}): {e}", dir.display());
            None
        }
    });
    // Mark this instance as running, so another one sharing the folder
    // leaves its snapshots alone.
    let (owner_lock, store) = match store {
        Some(s) => match s.claim_owner() {
            Ok((lock, owned)) => (Some(lock), Some(owned)),
            Err(e) => {
                eprintln!("text3: could not mark the recovery folder as in use: {e}");
                (None, Some(s))
            }
        },
        None => (None, None),
    };
    // The App Store build gets access to remembered files back first.
    if let Some(dir) = settings_dir.as_deref() {
        text3_app::bookmarks::restore(dir);
    }
    let snapshots = store
        .as_ref()
        .filter(|_| !waited_for)
        .and_then(|s| s.list().ok())
        .map(|l| l.into_iter().filter_map(Result::ok).collect())
        .unwrap_or_default();
    // The files named are added below, once the window exists.
    let (mut workspace, mut load_errors, restored) = Workspace::startup(store, snapshots, &[]);
    if !paths.is_empty() || !large.is_empty() {
        text3_app::startprobe::expect_text();
    }
    // The session puts the restored tabs back in order. Its files reopen
    // only with session restore on; tabs kept by hot exit come back anyway
    // (their text is in the recovery folder), so the session still orders
    // them and restores their selection. Its window lines are used on
    // every start, also with files named or session restore off (#421).
    let session = if text3_app::migrate::var_os("NO_SESSION").is_none() {
        session_file.as_deref().and_then(Session::load)
    } else {
        None
    };
    let mut split = None;
    if paths.is_empty()
        && !waited_for
        && !input
        && let Some(session) = &session
    {
        split = workspace.restore_session(session, settings.restore_session);
    }
    // Windows and macOS put the window back in its place; on Linux the
    // window manager places it (Wayland cannot be told where).
    let saved_window = session.and_then(|s| s.window);
    let others = workspace.other_instances();
    let start = text3_app::screenfit::start(saved_window, cfg!(any(windows, target_os = "macos")));
    // Other instances shift the window 24 points; Windows keeps the place
    // in pixels, shifted once the window is on its monitor (below, #433,
    // #448).
    #[cfg(not(windows))]
    let start = start.cascade(others, 1.0);

    // Before the event loop starts, so a file opened from Finder at launch
    // is not missed; the app wakes up itself once it is running.
    text3_platform::prepare_open_documents();
    text3_app::startprobe::mark("files");

    let mut viewport = eframe::egui::ViewportBuilder::default()
        .with_title("Text³")
        .with_app_id("text3")
        .with_inner_size(start.inner_size)
        .with_min_inner_size(text3_app::screenfit::MIN_INNER)
        .with_icon(app_icon());
    // In the builder, so the window does not jump on its first frame; a
    // maximized window gets its normal frame too, to return to. Windows
    // keeps the place in physical pixels, which egui cannot take before the
    // window exists: it is placed (and maximized) below, still hidden.
    if !cfg!(windows) {
        if let Some(pos) = start.outer_pos {
            viewport = viewport.with_position(pos);
        }
        if start.maximized {
            viewport = viewport.with_maximized(true);
        }
    }
    let options = eframe::NativeOptions {
        renderer: chosen_renderer,
        viewport,
        // Installed below with the interface language (#185).
        system_font_fallback: false,
        // One frame queued instead of eframe's two: a key press reaches the
        // screen a frame sooner. An editor gives the GPU little to do, so
        // throughput does not suffer (#290). macOS too: three drawables
        // cost a drawable's memory and added latency under continuous
        // input (#492, D44).
        wgpu_options: eframe::egui_wgpu::WgpuConfiguration {
            surface: eframe::egui_wgpu::SurfaceConfig {
                present_mode: wgpu_present_mode(),
                ..eframe::egui_wgpu::SurfaceConfig::LOW_LATENCY
            },
            ..Default::default()
        },
        ..Default::default()
    };
    // Windows: winit builds its keyboard-layout table (10 ms in the VM)
    // while the main thread waits for the OpenGL driver, instead of when
    // the window is shown with the first frame (#554); `keys_table` marks
    // it. Keys held down at that moment get release events, which egui
    // ignores. Done once the app is being built.
    let warm_keys = warm.then(|| text3_platform::warm_keyboard_layout(text3_app::startprobe::mark));
    // When measuring: the steps inside eframe too (#554).
    #[cfg(not(target_os = "macos"))]
    if text3_app::startprobe::active() {
        eframe::start_steps::set(text3_app::startprobe::step);
    }
    text3_app::startprobe::mark("options");
    // Linux and the BSDs under X11 where Mesa can only draw in software
    // (`x11gpu`): OpenGL through EGL, which tells the back buffer's age
    // (damage-limited frames, #742); GLX otherwise, and always with
    // TEXT3_GL_API=glx.
    #[cfg(all(unix, not(target_vendor = "apple")))]
    let damage = matches!(chosen_renderer, eframe::Renderer::Glow)
        && damage_wanted(text3_app::migrate::var("GL_DAMAGE").as_deref());
    #[cfg(all(unix, not(target_vendor = "apple")))]
    eframe::glow_damage::set_egl_for_software(
        (damage && text3_app::migrate::var("GL_API").as_deref() != Some("glx"))
            .then_some(text3_app::x11gpu::draws_in_software),
    );
    // Under X11 Text³ draws on the processor itself (#292, #1299);
    // TEXT3_RENDERER=glow asks for OpenGL, and so does VirtualGL (`vglrun`).
    #[cfg(all(unix, not(target_vendor = "apple")))]
    eframe::soft::set_painter(match text3_app::migrate::var("RENDERER").as_deref() {
        Some("cpu") => Some(cpu_painter),
        None if !text3_app::x11gpu::virtual_gl() => Some(cpu_painter),
        _ => None,
    });
    // To measure what a frame costs (scripts/bench/workloads.py).
    #[cfg(all(unix, not(target_vendor = "apple")))]
    eframe::soft::set_paced(text3_app::migrate::var("FRAME_PACE").as_deref() != Some("0"));
    // An X server that ends keeps the unsaved texts (#1305).
    #[cfg(all(unix, not(target_vendor = "apple"), not(target_os = "android")))]
    text3_app::xlost::install();
    let result = eframe::run_native(
        "Text³",
        options,
        Box::new(move |cc| {
            if let Some(keys) = warm_keys {
                keys.done();
            }
            // Before the shell (and its workload driver) is made.
            if text3_app::benchprobe::config().is_some() {
                text3_app::benchprobe::set_renderer(renderer_description(cc));
            }
            // eframe has created the window and the renderer.
            text3_app::startprobe::mark("window");
            #[cfg(all(unix, not(target_vendor = "apple")))]
            if damage
                && let Some(gl) = &cc.gl
                && eframe::glow_damage::is_software(&eframe::glow_damage::renderer(gl))
            {
                damage_limited_frames();
            }
            theme::install(&cc.egui_ctx);
            load_errors.extend(workspace.open_preloaded(preload));
            // Missing glyphs (CJK in a document, other scripts) come from the
            // system's fonts, picked for the interface language: Japanese
            // forms for a Japanese interface, not the system locale's.
            cc.egui_ctx.set_font_providers(vec![std::sync::Arc::new(
                egui_system_font_provider::SystemFontProvider::new()
                    .with_locale(Some(&l10n.locale())),
            )]);
            let mut shell = shell::Shell::new(
                workspace,
                l10n,
                load_errors,
                restored,
                session_file.filter(|_| !waited_for),
                settings,
                settings_dir,
            );
            shell.set_history(history);
            shell.set_owner_lock(owner_lock);
            shell.set_split(split);
            // Before the first frame, while the window is hidden.
            #[cfg(windows)]
            let start = place_window(cc, start, others);
            // A restored window keeps its place while its title bar is on
            // a screen; a shifted one (another instance) is kept inside.
            shell.set_window_start(start, saved_window, others == 0);
            shell.reveal_restored_carets();
            shell.show_restore_notes();
            // Linux only: other systems' themes reach egui by themselves.
            if let Some(portal) = text3_platform::appearance::system_portal() {
                shell.follow_system_appearance(portal, appearance_file);
            }
            // The chosen theme before the first frame: the window is
            // cleared with its canvas colour (`clear_color`), which wgpu
            // reads after the frame, so frame 0 is drawn in it.
            shell.apply_theme(&cc.egui_ctx);
            shell.start_editor_font(&cc.egui_ctx);
            shell.start_user_languages(&cc.egui_ctx);
            let wake = cc.egui_ctx.clone();
            text3_platform::on_opened_files(move || wake.request_repaint());
            // SIGTERM/SIGHUP quit as an outside quit (Unix, #616).
            let wake = cc.egui_ctx.clone();
            text3_platform::on_terminate(move || wake.request_repaint());
            if waited_for {
                shell.set_waited_for();
            }
            shell.init_recent();
            // Portable mode, benchmarks and runs with their own
            // configuration folder (scripts, test machines) leave no trace
            // in the system's recent documents (#722).
            if !waited_for
                && text3_app::settings::portable_root().is_none()
                && text3_app::benchprobe::config().is_none()
                && text3_app::migrate::var_os("CONFIG_DIR").is_none()
            {
                shell.share_recent_with_system(&named);
            }
            if migrated > 0 {
                shell.notify(shell.tr("migration-copied"));
            }
            // One log viewer at a time: the last large file named wins.
            if let Some(p) = large.last() {
                shell.open_large(p, &cc.egui_ctx);
            }
            if let Some((l, r)) = &diff {
                shell.compare_files(l, r);
            }
            shell.go_to_named(&places);
            if input {
                shell.open_input(std::io::stdin());
            }
            shell.install_menu(&cc.egui_ctx);
            if !waited_for {
                shell.auto_update_check(&cc.egui_ctx);
                shell.offer_default_apps();
                shell.offer_support_note();
            }
            text3_app::startprobe::mark("app");
            // On Windows also reachable at the end of the session (#603).
            Ok(shell::end_session::app(shell))
        }),
    );
    // Not a reason to try another renderer.
    #[cfg(all(unix, not(target_vendor = "apple"), not(target_os = "android")))]
    if result.is_err() {
        text3_app::xlost::end_if_lost();
    }
    #[cfg(not(target_os = "macos"))]
    if let Err(e) = &result
        && glow_fallback(gl_failed(e), text3_app::migrate::var("RENDERER").as_deref())
    {
        // No usable OpenGL (virtual machines, remote desktops, missing
        // drivers): winit makes one event loop per process, so start again
        // with wgpu (on Windows it falls back to Direct3D's software
        // adapter). The
        // owner lock went with the app closure when run_native returned.
        // Remembered for this version, so later starts skip the failed
        // OpenGL attempt (about 24 ms in the Windows VM); an update tries
        // OpenGL again.
        if let Some(f) = &renderer_file {
            if let Some(dir) = f.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            let _ = std::fs::write(f, remembered(env!("CARGO_PKG_VERSION")));
        }
        let relaunched = std::env::current_exe().is_ok_and(|exe| {
            let child = std::process::Command::new(exe)
                .args(std::env::args_os().skip(1))
                .env("TEXT3_RENDERER", "wgpu")
                .spawn();
            match child {
                // The program that waits, waits for this process (#1131).
                Ok(mut child) if waited_for => {
                    let status = child.wait();
                    std::process::exit(status.ok().and_then(|s| s.code()).unwrap_or(1));
                }
                child => child.is_ok(),
            }
        });
        if relaunched {
            return Ok(());
        }
    }
    result
}

/// Windows: put the new, still hidden window at its saved place, in
/// physical pixels (#421), then shift it for `others` running instances
/// in the scale of the monitor it is now on (#448). Returns the start as
/// placed.
#[cfg(windows)]
fn place_window(
    cc: &eframe::CreationContext<'_>,
    start: text3_app::screenfit::Start,
    others: usize,
) -> text3_app::screenfit::Start {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    let window_scale = || cc.egui_ctx.pixels_per_point();
    let Some(pos) = start.outer_pos else {
        return start;
    };
    let hwnd = match cc.window_handle().map(|h| h.as_raw()) {
        Ok(RawWindowHandle::Win32(h)) => h.hwnd.get(),
        _ => return start.cascade(others, window_scale()),
    };
    let px = |p: [f32; 2]| [p[0].round() as i32, p[1].round() as i32];
    let placed = text3_platform::place_window(hwnd, px(pos), start.maximized);
    if others == 0 {
        return start;
    }
    // The monitor the window is on now, not the window's own scale (the
    // primary monitor's, where eframe created it) and not the monitor at
    // the saved corner: that corner includes the invisible resize border,
    // so a window flush with a monitor's left or top edge has it on the
    // neighbouring monitor.
    let scale = placed
        .then(|| text3_platform::window_monitor_scale(hwnd))
        .flatten()
        .unwrap_or_else(window_scale);
    let shifted = start.cascade(others, scale);
    if shifted != start
        && let Some(to) = shifted.outer_pos
    {
        text3_platform::place_window(hwnd, px(to), shifted.maximized);
    }
    shifted
}

/// Damage-limited frames unless `TEXT3_GL_DAMAGE=0` (exactly `0`): to
/// compare with whole frames, and a way out should a driver keep the back
/// buffer differently than it says.
#[cfg_attr(not(all(unix, not(target_vendor = "apple"))), allow(dead_code))]
fn damage_wanted(switch: Option<&str>) -> bool {
    switch != Some("0")
}

/// OpenGL draws only what changed since the frame in the back buffer
/// (#742): without a GPU, Mesa's software rasteriser drew the whole window
/// for every frame, four a key. Only with a software rasteriser (llvmpipe,
/// softpipe, swrast; on Linux and the BSDs): a GPU draws a whole frame in
/// well under a millisecond, the tile hashes would only add CPU time.
/// Needs the back buffer's age (EGL, or GLX with the extension); without
/// it each frame is drawn whole as before.
#[cfg(all(unix, not(target_vendor = "apple")))]
fn damage_limited_frames() {
    let mut damage = text3_app::damage::Damage::default();
    eframe::glow_damage::set_hook(Some(Box::new(move |f| {
        damage.frame(&text3_app::damage::Frame {
            viewport: f.viewport_id,
            size_px: f.size_px,
            pixels_per_point: f.pixels_per_point,
            clear_color: f.clear_color,
            primitives: f.primitives,
            texture_updates: f.texture_updates,
            writes_elsewhere: f.writes_elsewhere,
            buffer_age: f.buffer_age,
        })
    })));
}

/// Draws the windows on the processor, if this X server can be drawn to like
/// that; OpenGL otherwise.
#[cfg(all(unix, not(target_vendor = "apple")))]
fn cpu_painter() -> Option<Box<dyn eframe::soft::Painter>> {
    Some(Box::new(text3_app::softpaint::SoftPaint::new()?))
}

/// An OpenGL error from starting the glow renderer.
#[cfg(not(target_os = "macos"))]
fn gl_failed(e: &eframe::Error) -> bool {
    matches!(
        e,
        eframe::Error::OpenGL(_) | eframe::Error::Glutin(_) | eframe::Error::NoGlutinConfigs(..)
    )
}

/// Start again with wgpu after an OpenGL failure, unless a renderer was
/// chosen with `TEXT3_RENDERER` (no restart loop).
#[cfg_attr(target_os = "macos", allow(dead_code))]
fn glow_fallback(gl_failed: bool, forced: Option<&str>) -> bool {
    gl_failed && forced.is_none()
}

/// Load the OpenGL driver ahead and, while it loads, winit's keyboard
/// tables (Windows, #554): only when the editor starts and draws with
/// OpenGL, and not with `TEXT3_GL_WARM=0` (to compare start-up times with
/// and without them; only exactly `0`). The keyboard tables wait for
/// glutin's helper window, which only the OpenGL renderer makes.
fn warm_gl(starts_editor: bool, glow: bool, switch: Option<&str>) -> bool {
    starts_editor && glow && switch != Some("0")
}

/// `--default-apps[=groups]`: prints the outcome, returns the exit code.
/// Counts as the answer to the first-start offer.
fn default_apps_cli(
    l10n: &Localizer,
    list: Option<&str>,
    settings_dir: Option<&std::path::Path>,
    mut settings: Settings,
) -> i32 {
    use text3_app::defaults;
    let plain = |s: String| s.replace(['\u{2068}', '\u{2069}'], "");
    let fmt = |id: &str, k: &str, v: String| {
        let mut a = text3_i18n::FluentArgs::new();
        a.set(k, v);
        plain(l10n.format(id, Some(&a)))
    };
    let groups = match list.map(defaults::parse_groups) {
        None => defaults::preselected(),
        Some(Ok(g)) if !g.is_empty() => g,
        Some(Ok(_)) => defaults::preselected(),
        Some(Err(bad)) => {
            eprintln!("text3: {}", fmt("cli-default-apps-unknown", "group", bad));
            return 2;
        }
    };
    let result = defaults::current_exe().and_then(|exe| defaults::apply(&exe, &groups));
    match result {
        Ok(applied) => {
            settings.default_apps_asked = true;
            if let Some(dir) = settings_dir {
                let _ = settings.save(dir);
            }
            match applied {
                defaults::Applied::Set => {
                    let names: Vec<&str> = groups.iter().map(|g| g.id()).collect();
                    println!("{}", fmt("cli-default-apps-set", "types", names.join(", ")));
                }
                defaults::Applied::OpenedSettings => {
                    println!("{}", l10n.get("default-apps-settings-opened"));
                }
            }
            0
        }
        Err(e) => {
            eprintln!(
                "text3: {}",
                fmt("default-apps-failed", "reason", e.to_string())
            );
            1
        }
    }
}

/// `--register` / `--unregister`: prints the outcome, returns the exit code.
fn shell_registration(l10n: &Localizer, register: bool) -> i32 {
    use text3_app::shellreg;
    let plain = |s: String| s.replace(['\u{2068}', '\u{2069}'], "");
    let fmt = |id: &str, k: &str, v: String| {
        let mut a = text3_i18n::FluentArgs::new();
        a.set(k, v);
        plain(l10n.format(id, Some(&a)))
    };
    if cfg!(target_os = "macos") {
        println!("{}", l10n.get("cli-register-macos"));
        return 0;
    }
    let exe = match std::env::current_exe().and_then(|p| p.canonicalize()) {
        // Windows canonical paths start with \\?\, which Explorer cannot
        // run (#115).
        Ok(p) => shellreg::plain_path(&p),
        Err(e) => {
            eprintln!(
                "text3: {}",
                fmt("cli-register-failed", "reason", e.to_string())
            );
            return 1;
        }
    };
    let result: std::io::Result<String> = if cfg!(windows) {
        shellreg::windows_apply(&exe, register).map(|()| String::new())
    } else if register {
        shellreg::register_freedesktop(&exe, None).map(|p| p.display().to_string())
    } else {
        shellreg::unregister_freedesktop(None).map(|_| String::new())
    };
    match result {
        Ok(place) if register => {
            println!("{}", fmt("cli-registered", "place", place));
            0
        }
        Ok(_) => {
            println!("{}", l10n.get("cli-unregistered"));
            0
        }
        Err(e) => {
            eprintln!(
                "text3: {}",
                fmt("cli-register-failed", "reason", e.to_string())
            );
            1
        }
    }
}

/// Window and taskbar icon: the T³ tile ([`ICON_PNG`], drawn by
/// scripts/make-icons.py).
/// Inside Text³.app the Dock already shows the bundle's icon (sharper
/// than this 256 px one); the empty icon tells eframe to leave it alone,
/// which also saves decoding the PNG and a 2 MB Dock image. On Windows
/// the window takes the executable's own icon at the sizes for its DPI
/// on the first frame, before it is shown (#529); a build without it
/// (cross-built) keeps this one.
fn app_icon() -> std::sync::Arc<eframe::egui::IconData> {
    if (cfg!(target_os = "macos")
        && std::env::current_exe()
            .is_ok_and(|exe| text3_app::settings::app_bundle_of(&exe).is_some()))
        || text3_platform::program_icon_embedded()
    {
        return std::sync::Arc::new(eframe::egui::IconData::default());
    }
    png_icon()
}

/// The window icon's PNG. Linux: 128 px, the most a window manager draws
/// a window's own icon at (title bar, switcher, taskbar; at most 64 pt at
/// 2x), as docks take the installed icon by app id; it keeps 192 KiB less
/// memory than 256 px and decodes in about a third of the time (#309).
/// macOS (the bare binary's Dock icon, magnified) and Windows (the large
/// icon when the executable's cannot be loaded, up to 256 px at high DPI):
/// 256 px.
#[cfg(target_os = "linux")]
const ICON_PNG: &[u8] = include_bytes!("../../../packaging/icons/text3-128.png");
#[cfg(not(target_os = "linux"))]
const ICON_PNG: &[u8] = include_bytes!("../../../packaging/icons/text3-256.png");

/// The window icon, decoded (empty if it cannot be). Windows also falls
/// back to it when the executable's icon cannot be loaded (#529).
fn png_icon() -> std::sync::Arc<eframe::egui::IconData> {
    let icon = image::load_from_memory(ICON_PNG)
        .map(|i| i.into_rgba8())
        .map_or_else(
            |_| eframe::egui::IconData::default(),
            |rgba| eframe::egui::IconData {
                width: rgba.width(),
                height: rgba.height(),
                rgba: rgba.into_raw(),
            },
        );
    std::sync::Arc::new(icon)
}

/// Windows and Linux use OpenGL (glow). Windows: wgpu flickers and lags
/// while the window is moved on some drivers (#95); Linux: see below.
/// macOS uses wgpu (Metal). `TEXT3_RENDERER=wgpu` or `glow` overrides
/// it where both are built in; without either, a wgpu fallback remembered
/// in `file` for this version is used.
fn renderer(file: Option<&std::path::Path>) -> eframe::Renderer {
    // Linux too since #290: in the comparison (Xvfb, Mesa) OpenGL started
    // about 100 ms sooner and used 40 MiB less memory than wgpu, which
    // loads every Vulkan driver installed.
    #[cfg(not(target_os = "macos"))]
    {
        match text3_app::migrate::var("RENDERER").as_deref() {
            Some("wgpu") => return eframe::Renderer::Wgpu,
            Some(_) => return eframe::Renderer::Glow,
            None => {}
        }
        let saved = file.and_then(|f| std::fs::read_to_string(f).ok());
        if saved.as_deref() == Some(remembered(env!("CARGO_PKG_VERSION")).as_str()) {
            return eframe::Renderer::Wgpu;
        }
        eframe::Renderer::Glow
    }
    #[cfg(target_os = "macos")]
    {
        let _ = file;
        eframe::Renderer::Wgpu
    }
}

/// Windows runs wgpu only when OpenGL failed: no usable graphics driver,
/// so Direct3D's software adapter (WARP) draws. Waiting for the display
/// there added about 20 ms per key press in the Windows VM (74 → 52 ms,
/// the same as Notepad); the desktop compositor still keeps the window
/// free of tearing. A software frame takes ~20 ms, so not waiting cannot
/// spin the CPU much faster than the display either (#290).
fn wgpu_present_mode() -> eframe::wgpu::PresentMode {
    // Windows and macOS: the desktop compositor prevents tearing either
    // way, and not waiting for the display saves a refresh per keystroke
    // (macOS: ProMotion drops the refresh rate while idle, D36).
    if cfg!(any(windows, target_os = "macos")) {
        eframe::wgpu::PresentMode::AutoNoVsync
    } else {
        eframe::wgpu::PresentMode::AutoVsync
    }
}

/// Which renderer and adapter drew the window, for the workload results
/// (#300): CI runners differ in their software adapters.
fn renderer_description(cc: &eframe::CreationContext<'_>) -> String {
    if let Some(rs) = &cc.wgpu_render_state {
        let i = rs.adapter.get_info();
        return format!("wgpu {:?} {} ({:?})", i.backend, i.name, i.device_type);
    }
    #[cfg(not(target_os = "macos"))]
    if cc.gl.is_some() {
        // The OpenGL renderer string needs an unsafe call; the binary has
        // none, so OpenGL is named without its driver.
        return "glow".into();
    }
    // Windows drawn on the processor (#292) have neither.
    if cfg!(all(unix, not(target_os = "macos"))) {
        return "cpu".into();
    }
    "?".into()
}

/// The `renderer` file's content after an OpenGL fallback in `version`.
#[cfg_attr(target_os = "macos", allow(dead_code))]
fn remembered(version: &str) -> String {
    format!("wgpu {version}\n")
}

#[cfg(test)]
mod icon_tests {
    /// #309: the embedded icon decodes (a wrong file would leave the window
    /// without one, silently) at the size its platform needs.
    #[test]
    fn window_icon_decodes_at_its_platform_size() {
        let icon = super::png_icon();
        let side = if cfg!(target_os = "linux") { 128 } else { 256 };
        assert_eq!((icon.width, icon.height), (side, side));
        assert_eq!(icon.rgba.len(), (side * side * 4) as usize);
    }
}

#[cfg(test)]
mod renderer_tests {
    use super::{damage_wanted, glow_fallback, remembered, warm_gl};

    #[test]
    fn a_remembered_fallback_belongs_to_one_version() {
        assert_eq!(remembered("0.2.2"), "wgpu 0.2.2\n");
        assert_ne!(remembered("0.2.2"), remembered("0.2.3"));
    }

    #[test]
    fn opengl_driver_loads_ahead_only_for_an_opengl_editor() {
        assert!(warm_gl(true, true, None));
        assert!(warm_gl(true, true, Some("1")));
        // TEXT3_GL_WARM=0 compares start-up without it.
        assert!(!warm_gl(true, true, Some("0")));
        // wgpu (remembered fallback, TEXT3_RENDERER=wgpu) has no use for it.
        assert!(!warm_gl(true, false, None));
        // --help, --register and the other commands start no window.
        assert!(!warm_gl(false, true, None));
    }

    /// #742: damage-limited frames unless TEXT3_GL_DAMAGE is exactly 0,
    /// and only for software rasterisers.
    #[test]
    fn damage_limited_frames_are_for_software_opengl() {
        assert!(damage_wanted(None));
        assert!(damage_wanted(Some("1")));
        assert!(!damage_wanted(Some("0")));
        #[cfg(not(target_os = "macos"))]
        {
            use eframe::glow_damage::is_software;
            assert!(is_software("llvmpipe (LLVM 20.1.2, 128 bits)"));
            assert!(is_software("softpipe"));
            assert!(is_software("Software Rasterizer"));
            assert!(!is_software("Mesa Intel(R) UHD Graphics 620 (KBL GT2)"));
            assert!(!is_software("NVIDIA GeForce RTX 3060/PCIe/SSE2"));
            assert!(!is_software(
                "AMD Radeon RX 6600 (radeonsi, navi23, LLVM 17.0.6, DRM 3.54)"
            ));
        }
    }

    #[test]
    fn opengl_failure_restarts_with_wgpu_once() {
        assert!(glow_fallback(true, None));
        // The restarted process has TEXT3_RENDERER=wgpu: no loop.
        assert!(!glow_fallback(true, Some("wgpu")));
        assert!(!glow_fallback(true, Some("glow")));
        assert!(!glow_fallback(false, None));
    }
}
