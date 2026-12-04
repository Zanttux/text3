//! File › Print… in the shell (#468, docs/adr/0005-printing.md). The tab
//! is taken as a snapshot (rope clone, selection, syntax colours), the
//! font and any missing highlighting are prepared on a thread, then the
//! system's print dialog opens as a sheet. Nothing here runs before the
//! user prints; while nothing is printing it costs one `Option` check per
//! frame.

use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};

use eframe::egui;
use text3_app::print::{Ink, PAGE_MARK, PAGES_MARK, Snapshot, Source};
use text3_app::syntax::{CharSpan, MAX_BYTES, to_char_spans};
use text3_language::{Highlighter, Language};
use text3_platform::print::{Destination, Job, Labels, Outcome, PrintFont};

use super::Shell;
use crate::menu::MenuAction;
use crate::theme;

/// Font size on paper (G1: about 80 columns next to the line numbers).
const POINTS: f64 = 10.0;

/// "Preparing … for printing…" shows when preparing takes longer.
const PREPARING_AFTER: Duration = Duration::from_millis(300);

/// A snapshot with its font, ready for the dialog.
struct Prepared {
    snap: Snapshot,
    font: PrintFont,
}

struct Preparing {
    rx: Receiver<Prepared>,
    since: Instant,
    name: String,
    shown: bool,
}

#[derive(Default)]
pub(super) struct PrintState {
    preparing: Option<Preparing>,
    /// The dialog is open (or the job runs); its outcome arrives here.
    running: Option<Receiver<Outcome>>,
    /// The name of the document in the dialog, for messages.
    name: String,
}

/// Syntax colours as printed: the Light theme's, on white (G1), with
/// plain text left out (it is the default ink).
fn print_colors(spans: &[CharSpan]) -> Vec<(std::ops::Range<usize>, [u8; 3])> {
    let p = &theme::LIGHT;
    spans
        .iter()
        .map(|s| (s.range.clone(), theme::syntax(p, s.style)))
        .filter(|(_, c)| *c != p.text)
        .map(|(r, c)| (r, [c.r(), c.g(), c.b()]))
        .collect()
}

/// Ink for text and line numbers: the Light theme's text and muted text.
pub(super) fn ink() -> Ink {
    let p = &theme::LIGHT;
    Ink {
        text: [p.text.r(), p.text.g(), p.text.b()],
        number: [p.muted.r(), p.muted.g(), p.muted.b()],
    }
}

/// The editor font's file data: the chosen family, else egui's built-in
/// monospace font (Hack), which is what the editor shows then.
fn font_data(family: Option<&str>) -> Option<(Vec<u8>, u32)> {
    if let Some(f) = family {
        return text3_app::fonts::load_family(f);
    }
    let defs = egui::FontDefinitions::default();
    let name = defs
        .families
        .get(&egui::FontFamily::Monospace)?
        .first()?
        .clone();
    let data = defs.font_data.get(&name)?;
    Some(((*data.font).as_ref().to_vec(), data.index))
}

impl Shell {
    /// Whether a print job is being prepared or its dialog is open.
    pub(super) fn printing(&self) -> bool {
        self.print.preparing.is_some() || self.print.running.is_some()
    }

    /// File › Print…: snapshot the active tab and prepare the job.
    pub(super) fn start_print(&mut self, ctx: &egui::Context) {
        if !crate::menu::PRINTS || self.printing() || self.ws.active().viewer {
            return;
        }
        let id = self.ws.active().id;
        // The spans shown are used when they belong to this text;
        // otherwise the thread highlights the snapshot itself.
        let current = !self.request_syntax(id);
        let ed = &self.ws.active().editor;
        let rope = ed.document().rope().clone();
        let selections = ed.selections().iter().map(|s| s.range()).collect();
        let name = self.name_of(ed);
        let (_, tab) = self.indent_of(id);
        let spans = current.then(|| self.spans.get(&id).map(|(_, s)| s.clone()));
        let lang = if rope.len_bytes() > MAX_BYTES {
            None
        } else {
            self.language(id, ed)
        };
        let page_label = self.t(
            "print-page-of",
            &[("page", PAGE_MARK.into()), ("pages", PAGES_MARK.into())],
        );
        let family = self.settings.editor_font.clone();
        let snap = Snapshot {
            rope,
            name: name.clone(),
            date: text3_platform::print::local_date().unwrap_or_default(),
            page_label,
            tab: tab.max(1),
            selections,
            colors: Vec::new(),
            ink: ink(),
        };
        let (tx, rx) = channel();
        let wake = ctx.clone();
        let spawned = std::thread::Builder::new()
            .name("text3-print".into())
            .spawn(move || prepare(snap, spans, lang, family, &tx, &wake));
        if spawned.is_err() {
            self.print_failed(&name, "no thread");
            return;
        }
        self.print.preparing = Some(Preparing {
            rx,
            since: Instant::now(),
            name,
            shown: false,
        });
        ctx.request_repaint_after(PREPARING_AFTER);
    }

    /// Each frame while printing: show "Preparing…" when it takes long,
    /// open the dialog when the job is ready, and keep the options the
    /// user left in it.
    pub(super) fn poll_print(&mut self, ctx: &egui::Context) {
        if let Some(p) = &mut self.print.preparing {
            match p.rx.try_recv() {
                Ok(job) => {
                    let p = self.print.preparing.take();
                    if p.as_ref().is_some_and(|p| p.shown) {
                        self.status = None;
                    }
                    self.open_print_dialog(job, ctx);
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {
                    if !p.shown && p.since.elapsed() >= PREPARING_AFTER {
                        p.shown = true;
                        let name = p.name.clone();
                        let msg = self.t("print-preparing", &[("name", name.into())]);
                        self.status = Some((msg, false));
                    }
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    let name = self
                        .print
                        .preparing
                        .take()
                        .map(|p| p.name)
                        .unwrap_or_default();
                    self.print_failed(&name, "preparing failed");
                }
            }
        }
        if let Some(rx) = &self.print.running
            && let Ok(outcome) = rx.try_recv()
        {
            self.print.running = None;
            if outcome.options != self.settings.print {
                self.settings.print = outcome.options;
                self.save_settings();
            }
        }
    }

    fn open_print_dialog(&mut self, job: Prepared, ctx: &egui::Context) {
        let name = job.snap.name.clone();
        let has_selection = job.snap.has_selection();
        let labels = Labels {
            job: name.clone(),
            options: [
                self.t("print-line-numbers", &[]),
                self.t("print-syntax-colors", &[]),
                self.t("print-header-footer", &[]),
            ],
            summary: self.t("app-name", &[]),
        };
        let (tx, rx): (Sender<Outcome>, _) = channel();
        let wake = ctx.clone();
        let done = Box::new(move |o: Outcome| {
            let _ = tx.send(o);
            wake.request_repaint();
        });
        let job = Job {
            source: Box::new(Source::new(job.snap)),
            font: job.font,
            options: self.settings.print,
            has_selection,
            labels,
        };
        match text3_platform::print::print(job, Destination::Dialog, done) {
            Ok(()) => {
                self.print.running = Some(rx);
                self.print.name = name;
            }
            Err(e) => self.print_failed(&name, e),
        }
    }

    fn print_failed(&mut self, name: &str, reason: &str) {
        let msg = self.t(
            "print-failed",
            &[
                ("name", name.to_owned().into()),
                ("reason", reason.to_owned().into()),
            ],
        );
        self.status = Some((msg, true));
    }

    /// The one-time notice for people who upgraded, the first time they
    /// press the Print shortcut (G1 addendum on #468): never for new
    /// installs, for Print from the menu or palette, or when they bound
    /// Go to Anything or Print themselves.
    pub(super) fn goto_moved_notice(&mut self) {
        if self.settings.goto_moved_notice {
            return;
        }
        self.settings.goto_moved_notice = true;
        let custom = |a: MenuAction| self.settings.keymap.custom.contains_key(a.command_id());
        if !custom(MenuAction::Print) && !custom(MenuAction::GotoAnything) {
            let keys = MenuAction::GotoAnything
                .shortcut(&self.settings.keymap)
                .map(|s| self.ctx.format_shortcut(&s))
                .unwrap_or_default();
            let msg = self.t("goto-anything-moved", &[("shortcut", keys.into())]);
            self.status = Some((msg, false));
        }
        self.save_settings();
    }
}

/// On the print thread: the font file and, when the tab's spans were not
/// current, the snapshot's highlighting.
fn prepare(
    mut snap: Snapshot,
    spans: Option<Option<Vec<CharSpan>>>,
    lang: Option<Language>,
    family: Option<String>,
    tx: &Sender<Prepared>,
    wake: &egui::Context,
) {
    let spans = match (spans, lang) {
        (Some(Some(s)), _) => s,
        (_, Some(lang)) => {
            let text = snap.rope.to_string();
            match Highlighter::new().analyze(lang, text, None, None) {
                Ok(syntax) => to_char_spans(syntax.text(), syntax.spans()),
                Err(_) => Vec::new(),
            }
        }
        _ => Vec::new(),
    };
    snap.colors = print_colors(&spans);
    let font = PrintFont {
        data: font_data(family.as_deref()),
        family,
        size: POINTS,
    };
    let _ = tx.send(Prepared { snap, font });
    wake.request_repaint();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dialogbuttons::contrast;

    /// G1 (#468): every colour printed on white paper reads at 4.5:1 or
    /// more: text, line numbers, header and footer, and every Light
    /// syntax colour.
    #[test]
    fn print_colours_contrast_on_white() {
        let white = egui::Color32::WHITE;
        let p = &theme::LIGHT;
        let c = &p.syntax;
        let mut all = vec![
            ("text", p.text),
            ("muted", p.muted),
            ("keyword", c.keyword),
            ("string", c.string),
            ("escape", c.escape),
            ("comment", c.comment),
            ("number", c.number),
            ("function", c.function),
            ("type", c.type_),
            ("tag", c.tag),
            ("attribute", c.attribute),
        ];
        let d = text3_platform::print::DECOR_RGB;
        all.push(("decor", egui::Color32::from_rgb(d[0], d[1], d[2])));
        for (name, colour) in all {
            let ratio = contrast(colour, white);
            assert!(ratio >= 4.5, "{name} {colour:?} is {ratio:.2}:1 on white");
        }
    }

    /// #540: the local-network purpose string in Info.plist is en-US's,
    /// and every language the bundle declares has its own (the bundle
    /// script writes them into `<code>.lproj/InfoPlist.strings`).
    #[test]
    fn local_network_purpose_string_in_every_bundle_language() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let plist = std::fs::read_to_string(root.join("packaging/macos/Info.plist")).unwrap();
        let ftl = |dir: &std::path::Path| {
            let text = std::fs::read_to_string(dir.join("main.ftl")).unwrap();
            text.lines()
                .find_map(|l| l.strip_prefix("macos-local-network-usage = "))
                .map(str::to_owned)
        };
        let en = ftl(&root.join("locales/en-US")).expect("en-US has it");
        let key = "<key>NSLocalNetworkUsageDescription</key><string>";
        let at = plist.find(key).expect("Info.plist has it") + key.len();
        let end = plist[at..].find("</string>").unwrap();
        assert_eq!(&plist[at..at + end], en);
        let codes = plist
            .split("<key>CFBundleLocalizations</key><array>")
            .nth(1)
            .and_then(|s| s.split("</array>").next())
            .unwrap();
        let codes: Vec<&str> = codes
            .split("<string>")
            .filter_map(|c| c.split("</string>").next())
            .filter(|c| !c.is_empty())
            .collect();
        assert_eq!(codes.len(), 26);
        for code in codes {
            let exact = root.join("locales").join(code.replace('_', "-"));
            let dir = if exact.is_dir() {
                exact
            } else {
                std::fs::read_dir(root.join("locales"))
                    .unwrap()
                    .filter_map(Result::ok)
                    .map(|e| e.path())
                    .find(|p| {
                        p.file_name()
                            .is_some_and(|n| n.to_string_lossy().starts_with(&format!("{code}-")))
                    })
                    .unwrap_or_else(|| panic!("no locale for {code}"))
            };
            let text = ftl(&dir).unwrap_or_else(|| panic!("{code}: no purpose string"));
            assert!(text.contains("Text³"), "{code}: {text}");
        }
    }

    #[test]
    fn plain_text_spans_are_left_out() {
        use text3_language::Style;
        let spans = vec![
            CharSpan {
                range: 0..2,
                style: Style::Keyword,
            },
            CharSpan {
                range: 3..4,
                style: Style::Variable,
            },
        ];
        let out = print_colors(&spans);
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].0, 0..2);
    }

    fn shell(settings: text3_app::settings::Settings) -> Shell {
        Shell::new(
            text3_app::workspace::Workspace::new(None),
            text3_i18n::Localizer::new(&["en-US"]).unwrap(),
            Vec::new(),
            0,
            None,
            settings,
            None,
        )
    }

    /// A settings file from before Mod+P printed (no notice key).
    fn upgraded() -> text3_app::settings::Settings {
        text3_app::settings::Settings::decode("text3-settings 1\nfont_size=14\n").unwrap()
    }

    /// G1 addendum (#468): shown once to people who upgraded, never to a
    /// new install, never twice, never with their own shortcut.
    #[test]
    fn goto_moved_notice_once_for_upgraders() {
        let mut s = shell(upgraded());
        // Shortcuts are written with the fonts' glyphs, loaded by a frame.
        s.ctx
            .run_ui(egui::RawInput::default(), |_| {})
            .textures_delta
            .clear();
        s.goto_moved_notice();
        let (msg, error) = s.status.clone().expect("the notice");
        assert!(!error);
        assert!(msg.contains("Go to Anything"), "{msg}");
        assert!(s.settings.goto_moved_notice);
        s.status = None;
        s.goto_moved_notice();
        assert_eq!(s.status, None, "shown twice");

        let mut fresh = shell(text3_app::settings::Settings::default());
        fresh.goto_moved_notice();
        assert_eq!(fresh.status, None, "shown to a new install");

        for id in ["file.print", "edit.goto-anything"] {
            let mut own = upgraded();
            own.keymap.custom.insert(id.to_owned(), None);
            let mut s = shell(own);
            s.goto_moved_notice();
            assert_eq!(s.status, None, "shown with an own shortcut for {id}");
            assert!(s.settings.goto_moved_notice);
        }
    }

    /// Print from the menu or palette (not its shortcut) never shows the
    /// notice; printing does not start in a viewer tab or where Text³
    /// cannot print.
    #[test]
    fn print_from_the_menu_shows_no_notice() {
        let mut s = shell(upgraded());
        s.print_keyed = false;
        // A log viewer tab: nothing starts.
        s.ws.active_mut().viewer = true;
        let ctx = egui::Context::default();
        s.dispatch(MenuAction::Print, &ctx);
        assert!(!s.printing());
        assert_eq!(s.status, None);
        assert!(!s.settings.goto_moved_notice);
    }

    #[test]
    fn the_editor_font_falls_back_to_the_built_in_one() {
        let (data, _) = font_data(None).expect("egui's monospace font");
        assert!(data.len() > 10_000);
    }
}
