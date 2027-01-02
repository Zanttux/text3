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
use text3_platform::print::{
    Decor, Destination, End, Item, Job, Labels, Outcome, Prelaid, PrintError, PrintFont,
    PrintOptions, PrintSource, Run, SaveChoice, SaveDialog,
};

use super::mdprint::{MdPrint, MdTaken};
use super::{MdMode, Shell};
use crate::menu::MenuAction;
use crate::theme;

/// Font size on paper (G1: about 80 columns next to the line numbers).
const POINTS: f64 = 10.0;

/// "Preparing … for printing" shows when preparing takes longer.
const PREPARING_AFTER: Duration = Duration::from_millis(300);

/// A snapshot laid out for the default paper, with its font, ready for
/// the dialog.
struct Prepared {
    source: JobSource,
    font: PrintFont,
    prelaid: Option<Prelaid>,
    /// Laid out as the preview (#532).
    preview: bool,
}

/// A job's content, taken from tab `id` when the command started.
pub(super) struct Taken {
    id: text3_app::workspace::TabId,
    snap: Snapshot,
    spans: Option<Option<Vec<CharSpan>>>,
    lang: Option<Language>,
    family: Option<String>,
    /// A Markdown document: what its preview prints from (#532).
    md: Option<MdTaken>,
    /// The Markdown choice starts on Preview: the tab shows its preview
    /// (Preview or Split mode; G1 on #532, not remembered).
    preview: bool,
}

/// What a job prints: the source, and for a Markdown document also its
/// preview, as the dialog's Markdown choice says (#532).
pub(super) struct JobSource {
    source: Source,
    md: Option<MdPrint>,
}

impl JobSource {
    #[cfg(test)]
    pub(super) fn new(snap: Snapshot, md: Option<MdPrint>) -> Self {
        Self {
            source: Source::new(snap),
            md,
        }
    }

    fn name(&self) -> &str {
        self.source.name()
    }

    fn has_selection(&self) -> bool {
        self.source.has_selection()
    }
}

impl PrintSource for JobSource {
    fn layout(
        &mut self,
        cols: usize,
        rows: usize,
        options: PrintOptions,
        selection_only: bool,
    ) -> usize {
        self.source.layout(cols, rows, options, selection_only)
    }

    fn decor(&self, page: usize, pages: usize) -> Decor {
        self.source.decor(page, pages)
    }

    fn rows(&self, page: usize, options: PrintOptions) -> Vec<Vec<Run>> {
        self.source.rows(page, options)
    }

    fn lay_out_drawn(&mut self, width: f64, height: f64, options: PrintOptions) -> Option<usize> {
        let md = self.md.as_mut().filter(|_| options.preview)?;
        Some(md.lay_out(width as f32, height as f32, options.syntax_colors))
    }

    fn items(&self, page: usize) -> Vec<Item> {
        self.md.as_ref().map_or_else(Vec::new, |m| m.items(page))
    }

    fn fonts(&self) -> Vec<PrintFont> {
        self.md.as_ref().map_or_else(Vec::new, MdPrint::fonts)
    }
}

/// The options as kept in the settings: the Markdown choice is not kept
/// (G1 on #532).
fn kept(o: PrintOptions) -> PrintOptions {
    PrintOptions {
        preview: false,
        ..o
    }
}

struct Preparing {
    rx: Receiver<Prepared>,
    since: Instant,
    name: String,
    /// The "Preparing…" message, while it is the one shown.
    shown: Option<String>,
}

/// An Export as PDF in progress (#537): written to `temp` beside
/// `target`, which it replaces once complete.
#[derive(Debug, Clone)]
pub(super) struct Export {
    /// The file to replace: the chosen one, through any symlinks (#613),
    /// so the link stays a link.
    target: std::path::PathBuf,
    /// The name the user chose, for messages.
    chosen: std::path::PathBuf,
    temp: std::path::PathBuf,
    /// Whether `target` existed when the export was planned (#618): a
    /// finished PDF is kept when it could not replace an existing file,
    /// or when a file of that name appeared during the export; for a new
    /// file that could not be made, it goes with its partial file.
    existed: bool,
    selection_only: bool,
    options: PrintOptions,
    /// How flushing the finished partial to the disk went (#660): set off
    /// the UI thread once the job has written it ([`flushing`]), before
    /// its outcome arrives; a failure means nothing is replaced.
    flushed: Flushed,
}

/// The result of flushing an export's partial file, shared with the
/// thread that does it.
type Flushed = std::sync::Arc<std::sync::OnceLock<Result<(), std::io::ErrorKind>>>;

/// How a finished partial file is flushed to the disk ([`flushing`]; tests
/// give one that fails).
type Flush = fn(&std::path::Path) -> std::io::Result<()>;

/// Wraps an export's `done` so that a printed outcome is sent only after
/// the partial file has been flushed to the disk (`flush`, #660), on a
/// thread of its own: on a slow volume (USB, SMB) that can take long, and
/// the platform may call `done` on the UI thread (macOS). The result goes
/// to `flushed`. If no thread can be started, `done` is dropped unsent,
/// which ends the export as failed (its partial goes, nothing is
/// replaced).
fn flushing(
    partial: std::path::PathBuf,
    flushed: Flushed,
    flush: Flush,
    done: Box<dyn FnOnce(Outcome) + Send>,
) -> Box<dyn FnOnce(Outcome) + Send> {
    Box::new(move |o: Outcome| {
        if o.end != End::Printed {
            return done(o);
        }
        let _ = std::thread::Builder::new()
            .name("text3-pdf-flush".into())
            .spawn(move || {
                let _ = flushed.set(flush(&partial).map_err(|e| e.kind()));
                done(o);
            });
    })
}

impl Export {
    /// The PDF's file name as the user chose it, for messages.
    fn pdf(&self) -> String {
        self.chosen
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default()
    }
}

/// A new partial file for an export into `target` (the file it resolves
/// to): the system's item-replacement folder on macOS (within the Mac App
/// Store sandbox's reach), else hidden beside the target with a unique
/// name. Creating it here makes a folder that cannot be written fail
/// before any work, with its reason.
fn new_partial(target: &std::path::Path) -> std::io::Result<std::path::PathBuf> {
    match text3_platform::print::partial_for(target) {
        Some(made) => made,
        None => text3_io::new_partial(target, ".pdf"),
    }
}

/// How a finished partial file is swapped in for a target, which existed
/// when planned or not ([`swap_in`]; tests give one that fails).
pub(super) type Swap<'a> =
    &'a dyn Fn(&std::path::Path, &std::path::Path, bool) -> std::io::Result<()>;

/// How many "name (n).pdf" a finished PDF that cannot replace its target
/// tries before it gives up.
const KEPT_NAMES: u32 = 100;

/// Swaps the finished partial file in for `target` with the system's own
/// call where there is one (it keeps the target's attributes and ACL),
/// else an atomic rename (text3-io, which keeps permissions). A target
/// that did not exist when planned (`existed` false) is moved in
/// exclusively: a file that appeared there gives `AlreadyExists` (#618).
/// Neither flushes the partial: the export has flushed it before
/// ([`flushing`], or in [`Shell::export_ended_with`]; #660, #681).
fn swap_in(
    partial: &std::path::Path,
    target: &std::path::Path,
    existed: bool,
) -> std::io::Result<()> {
    // macOS's own call opens a file whose group it cannot keep a little
    // wider, in the rare modes that allow that; the rename below does not.
    #[cfg(target_os = "macos")]
    if existed && text3_io::system_swap_would_widen(partial, target) {
        text3_io::replace_with_flushed(partial, target)?;
        // The system's folder for it, empty now; never the target's own.
        if let Some(dir) = partial.parent().filter(|d| Some(*d) != target.parent()) {
            let _ = std::fs::remove_dir(dir);
        }
        return Ok(());
    }
    match text3_platform::print::replace_file(partial, target, existed) {
        Some(done) => done,
        None => text3_io::replace_with_flushed(partial, target),
    }
}

/// Whether the file at `path` ends like a complete PDF.
fn pdf_complete(path: &std::path::Path) -> bool {
    use std::io::{Read, Seek, SeekFrom};
    let Ok(mut f) = std::fs::File::open(path) else {
        return false;
    };
    let len = f.metadata().map_or(0, |m| m.len());
    let mut tail = Vec::new();
    len > 8
        && f.seek(SeekFrom::Start(len.saturating_sub(1024)))
            .and_then(|_| f.read_to_end(&mut tail))
            .is_ok()
        && tail.windows(5).any(|w| w == b"%%EOF")
}

/// Whether `err` says another program holds the file (Windows sharing
/// and lock violations, a mapped file).
fn in_use(err: &std::io::Error) -> bool {
    cfg!(windows) && matches!(err.raw_os_error(), Some(32 | 33 | 1175 | 1224))
}

/// How long Quit waits for an export to finish before it quits anyway.
const QUIT_WAIT: Duration = Duration::from_secs(60);
/// How often a Quit that waits for the window's export (Linux on Wayland)
/// looks again.
const PARENTING_POLL: Duration = Duration::from_millis(5);

/// The suggested name for Export as PDF: the document's stem with `.pdf`
/// (G1 on #468: "Untitled.pdf" for an untitled tab, in its language).
pub(super) fn pdf_name(display: &str) -> String {
    let stem = std::path::Path::new(display)
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| display.to_owned());
    format!("{stem}.pdf")
}

#[derive(Default)]
pub(super) struct PrintState {
    preparing: Option<Preparing>,
    /// Export as PDF: chosen in the save dialog, waiting for its job.
    export_plan: Option<Export>,
    /// Export as PDF: the job is running.
    exporting: Option<Export>,
    /// The folder of the last export, for untitled tabs.
    last_folder: Option<std::path::PathBuf>,
    /// When Quit started waiting for an export (it waits at most
    /// [`QUIT_WAIT`]).
    quit_since: Option<Instant>,
    /// Partial files that could not be removed yet (the spooler still held
    /// them); retried at the next export (#613).
    stale: Vec<std::path::PathBuf>,
    /// The dialog is open (or the job runs); its outcome arrives here.
    running: Option<Receiver<Outcome>>,
    /// The running job's file name, for its messages.
    name: String,
    /// Quit was chosen while a job's pages were being made: quit when it
    /// ends, or at once on a second Quit.
    quit_after: bool,
    /// Quit was chosen while the window was being exported for a
    /// dialog's parent (Linux on Wayland): quit once that is done.
    quit_after_parenting: bool,
    /// Export as PDF's save dialog is open on the GTK thread (Linux): its
    /// choice arrives here, for the tab and text taken when it opened.
    choosing: Option<(Receiver<Option<SaveChoice>>, Taken)>,
}

/// Syntax colours as printed: the Light theme's, on white (G1), with
/// plain text left out (it is the default ink).
fn print_colors(spans: &[CharSpan]) -> Vec<(std::ops::Range<usize>, [u8; 3])> {
    let p = &theme::LIGHT;
    spans
        .iter()
        .map(|s| {
            (
                s.range.start as usize..s.range.end as usize,
                theme::syntax(p, s.style),
            )
        })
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
fn font_data(family: Option<&str>) -> Option<(text3_platform::print::FontBytes, u32)> {
    if let Some(f) = family {
        return text3_app::fonts::load_family(f).map(|(d, i)| {
            (
                std::sync::Arc::new(d) as text3_platform::print::FontBytes,
                i,
            )
        });
    }
    let defs = egui::FontDefinitions::default();
    let name = defs
        .families
        .get(&egui::FontFamily::Monospace)?
        .first()?
        .clone();
    let data = defs.font_data.get(&name)?;
    Some((data.font.clone(), data.index))
}

impl Shell {
    /// Whether a print job is being prepared or its dialog is open (also
    /// Export as PDF's save dialog on Linux, which does not block).
    pub(super) fn printing(&self) -> bool {
        self.print.preparing.is_some()
            || self.print.running.is_some()
            || self.print.choosing.is_some()
    }

    /// Whether [`Self::poll_print`] runs this frame: while printing, and
    /// while a Quit waits for the window's export for a dialog's parent
    /// (Linux on Wayland), which goes on even when the GTK task ended
    /// without its outcome (a panic there) and nothing prints any more
    /// (#667).
    pub(super) fn print_needs_poll(&self) -> bool {
        self.printing() || self.print.quit_after_parenting
    }

    /// File › Print…: snapshot the active tab and prepare the job.
    pub(super) fn start_print(&mut self, ctx: &egui::Context) {
        if !crate::menu::prints() || self.printing() || self.ws.active().viewer {
            return;
        }
        // The print dialog can be modal on this thread (Windows' fallback),
        // stopping checkpoints while it is open (#606).
        self.before_native_dialog();
        let taken = self.take_job(ctx);
        let options = PrintOptions {
            preview: taken.preview,
            ..self.settings.print
        };
        self.prepare_taken(ctx, taken, options);
    }

    /// File › Export as PDF… (#537): the system's save dialog with the
    /// options, then the same job as Print, written into a partial file,
    /// which replaces the chosen one once complete.
    pub(super) fn start_export(&mut self, ctx: &egui::Context) {
        if !crate::menu::exports() || self.printing() || self.ws.active().viewer {
            return;
        }
        let ed = &self.ws.active().editor;
        let selected = ed.selections().iter().any(|s| !s.range().is_empty());
        let folder = ed
            .file()
            .and_then(|f| f.path.parent().map(std::path::Path::to_path_buf))
            .or_else(|| self.print.last_folder.clone());
        // The save dialog is modal on this thread on macOS and Windows:
        // checkpoints first (#606). On Linux it runs on the GTK thread and
        // its choice arrives in a later frame (#538): the text exported
        // is taken now, from this tab.
        self.before_native_dialog();
        let taken = self.take_job(ctx);
        let dialog = SaveDialog {
            title: self.t("pdf-export-title", &[]),
            button: self.t("pdf-export-button", &[]),
            cancel: self.t("button-cancel", &[]),
            file_name: pdf_name(&self.display_name()),
            folder,
            labels: [
                self.t("print-line-numbers", &[]),
                self.t("print-syntax-colors", &[]),
                self.t("print-header-footer", &[]),
            ],
            options: PrintOptions {
                preview: taken.preview,
                ..self.settings.print
            },
            // G1: offered only with a selection, unticked every time and
            // never remembered.
            selection: selected.then(|| self.t("pdf-export-selection", &[])),
            markdown: taken.md.is_some().then(|| self.markdown_labels()),
            window: self.native_window.unwrap_or_default(),
        };
        let (tx, rx) = channel();
        let wake = ctx.clone();
        let shown = text3_platform::print::save_dialog_then(
            &dialog,
            Box::new(move |choice| {
                let _ = tx.send(choice);
                wake.request_repaint();
            }),
        );
        if !shown {
            return;
        }
        match rx.try_recv() {
            Ok(Some(choice)) => self.export_chosen(choice, taken, ctx),
            Ok(None) | Err(std::sync::mpsc::TryRecvError::Disconnected) => {}
            Err(std::sync::mpsc::TryRecvError::Empty) => self.print.choosing = Some((rx, taken)),
        }
    }

    /// The save dialog's choice: check the target, then prepare the job
    /// from what was taken when the dialog opened. A tab closed meanwhile
    /// is not exported.
    fn export_chosen(&mut self, choice: SaveChoice, taken: Taken, ctx: &egui::Context) {
        if self.ws.position(taken.id).is_none() {
            let pdf = choice
                .path
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            let msg = self.t("pdf-export-tab-closed", &[("pdf", pdf.into())]);
            self.status = Some((msg, true));
            return;
        }
        if kept(choice.options) != self.settings.print {
            self.settings.print = kept(choice.options);
            self.save_settings();
        }
        self.print.last_folder = choice.path.parent().map(std::path::Path::to_path_buf);
        let Some(plan) = self.plan_export(choice.path, choice.selection_only, choice.options)
        else {
            return;
        };
        self.print.export_plan = Some(plan.clone());
        if !self.prepare_taken(ctx, taken, choice.options) {
            self.print.export_plan = None;
            self.drop_partial(&plan);
        }
    }

    /// The export of a chosen path: the file it resolves to (resolved once,
    /// #613), checked, with its partial file made. `None` after showing why
    /// it cannot be written.
    pub(super) fn plan_export(
        &mut self,
        chosen: std::path::PathBuf,
        selection_only: bool,
        options: PrintOptions,
    ) -> Option<Export> {
        // Partial files an earlier export could not remove go now.
        retry_stale_partials(&mut self.print.stale);
        let target = text3_io::resolve_target(&chosen).unwrap_or_else(|_| chosen.clone());
        let plan = Export {
            existed: std::fs::symlink_metadata(&target).is_ok(),
            target,
            chosen,
            temp: std::path::PathBuf::new(),
            selection_only,
            options,
            flushed: Flushed::default(),
        };
        if let Err(reason) = self.check_target(&plan.target) {
            self.export_failed_with(&plan, reason);
            return None;
        }
        match new_partial(&plan.target) {
            Ok(temp) => Some(Export { temp, ..plan }),
            Err(e) => {
                self.export_failed(&plan, PrintError::Io(e.kind()));
                None
            }
        }
    }

    /// Why a PDF may not be written to `target`: it is a document open in
    /// a tab, it is read-only (as Save refuses it), or it is a folder, a
    /// pipe or other special file, or a link that loops, which the swap must
    /// never replace (#1296).
    fn check_target(&self, target: &std::path::Path) -> Result<(), &'static str> {
        let Ok(real) = text3_io::resolve_target(target) else {
            return Err("pdf-reason-other");
        };
        if std::fs::metadata(&real).is_ok_and(|m| !m.is_file()) {
            return Err("pdf-reason-other");
        }
        let same = |p: &std::path::Path| {
            p == target
                || match (std::fs::canonicalize(p), std::fs::canonicalize(&real)) {
                    (Ok(a), Ok(b)) => a == b,
                    _ => false,
                }
        };
        if self
            .ws
            .tabs()
            .iter()
            .any(|t| t.editor.file().is_some_and(|f| same(&f.path)))
        {
            return Err("pdf-reason-open");
        }
        if std::fs::metadata(&real).is_ok_and(|m| m.permissions().readonly()) {
            return Err("pdf-reason-denied");
        }
        Ok(())
    }

    /// Snapshots the active tab and prepares its job on a thread; false
    /// when the thread could not start (the failure is shown).
    /// What the active tab prints, taken now: its text, selection, name
    /// and highlighting (#635: an export's save dialog stays open on
    /// Linux while the user may switch tabs or edit).
    fn take_job(&mut self, ctx: &egui::Context) -> Taken {
        let id = self.ws.active().id;
        // The spans shown are used when they belong to this text;
        // otherwise the thread highlights the snapshot itself.
        let current = !self.request_syntax(ctx, id);
        let ed = &self.ws.active().editor;
        let rope = ed.document().rope().clone();
        let selections = ed.selections().iter().map(|s| s.range()).collect();
        let name = self.name_of(ed);
        let tab = self.tab_width_of(id);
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
        let snap = Snapshot {
            rope,
            name,
            date: text3_platform::print::local_date().unwrap_or_default(),
            page_label,
            tab: tab.max(1),
            selections,
            colors: Vec::new(),
            ink: ink(),
        };
        let md = self.take_markdown(id);
        let preview = md.is_some() && self.tab_md_mode(id, self.md_pane_width) != MdMode::Source;
        Taken {
            id,
            snap,
            spans,
            lang,
            family: self.settings.editor_font.clone(),
            md,
            preview,
        }
    }

    /// What tab `id`'s preview prints from (#532): for a Markdown document
    /// the preview shows, where the platform prints drawn pages.
    fn take_markdown(&mut self, id: text3_app::workspace::TabId) -> Option<MdTaken> {
        let ed = &self.ws.tabs()[self.ws.position(id)?].editor;
        let doc = ed.document();
        if !text3_platform::print::prints_preview()
            || !Self::is_markdown(ed)
            || doc.rope().len_bytes() > crate::preview::MAX_PREVIEW_BYTES
        {
            return None;
        }
        let rev = doc.revision();
        let blocks = self
            .md_cache
            .get(&id)
            .filter(|m| m.0 == rev)
            .map(|m| m.1.clone());
        let doc_dir = ed
            .file()
            .and_then(|f| f.path.parent().map(std::path::Path::to_path_buf));
        let messages = super::mdprint::SHOWN_MESSAGES
            .iter()
            .map(|m| ((*m).to_owned(), self.t(m, &[])))
            .collect();
        Some(MdTaken {
            blocks,
            fonts: self.ctx.fonts(|f| f.definitions().clone()),
            add_cjk: self.ui_fonts.cjk.is_none(),
            doc_dir,
            allowed: self.allowed_image_dirs.to_vec(),
            messages,
            locale: self.l10n.locale(),
        })
    }

    /// Prepares `taken`'s job on a thread; false when the thread could not
    /// start (the failure is shown).
    fn prepare_taken(&mut self, ctx: &egui::Context, taken: Taken, options: PrintOptions) -> bool {
        let Taken {
            snap,
            spans,
            lang,
            family,
            md,
            ..
        } = taken;
        let name = snap.name.clone();
        let (tx, rx) = channel();
        let wake = ctx.clone();
        let spawned = std::thread::Builder::new()
            .name("text3-print".into())
            .spawn(move || prepare(snap, spans, lang, family, md, options, &tx, &wake));
        if spawned.is_err() {
            self.print_failed(&name);
            return false;
        }
        self.print.preparing = Some(Preparing {
            rx,
            since: Instant::now(),
            name,
            shown: None,
        });
        ctx.request_repaint_after(PREPARING_AFTER);
        true
    }

    /// Each frame while printing: show "Preparing…" when it takes long,
    /// open the dialog when the job is ready, and keep the options the
    /// user left in it.
    pub(super) fn poll_print(&mut self, ctx: &egui::Context) {
        if self.print.quit_after_parenting {
            if text3_platform::print::parenting() {
                ctx.request_repaint_after(PARENTING_POLL);
            } else {
                self.print.quit_after_parenting = false;
                self.request_quit(ctx);
                return;
            }
        }
        if let Some((rx, _)) = &self.print.choosing {
            match rx.try_recv() {
                Ok(choice) => {
                    let taken = self.print.choosing.take().map(|(_, t)| t);
                    if let (Some(choice), Some(taken)) = (choice, taken) {
                        self.export_chosen(choice, taken, ctx);
                    }
                    return;
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => self.print.choosing = None,
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
            }
        }
        if let Some(p) = &mut self.print.preparing {
            match p.rx.try_recv() {
                Ok(job) => {
                    // Clear "Preparing…" only if it is still what shows
                    // (the one-time shortcut notice must stay).
                    let shown = self.print.preparing.take().and_then(|p| p.shown);
                    if shown.is_some() && self.status.as_ref().map(|(m, _)| m) == shown.as_ref() {
                        self.status = None;
                    }
                    match self.print.export_plan.take() {
                        Some(plan) => self.run_export(job, plan, ctx),
                        None => self.open_print_dialog(job, ctx),
                    }
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {
                    // Never over another message (the one-time notice).
                    if p.shown.is_none()
                        && p.since.elapsed() >= PREPARING_AFTER
                        && self.status.is_none()
                    {
                        let name = p.name.clone();
                        let msg = self.t("print-preparing", &[("name", name.into())]);
                        if let Some(p) = &mut self.print.preparing {
                            p.shown = Some(msg.clone());
                        }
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
                    match self.print.export_plan.take() {
                        Some(plan) => self.export_failed(&plan, PrintError::Failed),
                        None => self.print_failed(&name),
                    }
                }
            }
        }
        // Quit has waited long enough for an export: it goes on (the
        // partial file goes).
        if self.print.quit_after
            && self.print.exporting.is_some()
            && self
                .print
                .quit_since
                .is_some_and(|t| t.elapsed() >= QUIT_WAIT)
        {
            self.request_quit(ctx);
            return;
        }
        // A job whose sender is gone without an outcome (the system's
        // thread ended) failed: Print must not stay disabled.
        let ended = self
            .print
            .running
            .as_ref()
            .and_then(|rx| match rx.try_recv() {
                Ok(outcome) => Some(outcome),
                Err(std::sync::mpsc::TryRecvError::Disconnected) => Some(Outcome {
                    end: End::Failed,
                    pages: 0,
                    options: self.settings.print,
                }),
                Err(std::sync::mpsc::TryRecvError::Empty) => None,
            });
        if let Some(outcome) = ended {
            self.print.running = None;
            if let Some(plan) = self.print.exporting.take() {
                self.export_ended(&plan, outcome.end);
                self.print.quit_since = None;
                if std::mem::take(&mut self.print.quit_after) {
                    self.request_quit(ctx);
                }
                return;
            }
            if kept(outcome.options) != self.settings.print {
                self.settings.print = kept(outcome.options);
                self.save_settings();
            }
            let name = std::mem::take(&mut self.print.name);
            match outcome.end {
                End::Failed | End::PrinterProblem => self.print_failed(&name),
                End::RetryClassic => self.retry_classic(name, ctx),
                End::Printed | End::Cancelled => {}
            }
            if std::mem::take(&mut self.print.quit_after) {
                self.request_quit(ctx);
            }
        }
    }

    /// Quit waits while a printed job's pages are being made (the job lives
    /// in this process) and goes on when the job ends; a second Quit goes
    /// on at once. An open print dialog does not hold Quit up. Returns
    /// whether it waits.
    pub(super) fn quit_waits_for_print(&mut self) -> bool {
        // Linux on Wayland: the GTK thread is exporting the window for a
        // dialog's parent (once, about a millisecond): the window stays
        // until that is done, then Quit goes on (`poll_print`, #637).
        if text3_platform::print::parenting() {
            self.print.quit_after_parenting = true;
            self.ctx.request_repaint_after(PARENTING_POLL);
            return true;
        }
        if self.print.running.is_none() {
            return false;
        }
        // An export waits (at most QUIT_WAIT) while it is written; a second
        // Quit, or the time-out, quits and the partial file goes.
        if let Some(plan) = &self.print.exporting {
            let waited_out = self
                .print
                .quit_since
                .is_some_and(|t| t.elapsed() >= QUIT_WAIT);
            if self.print.quit_after || waited_out {
                self.print.quit_after = false;
                // The spooler job goes first, synchronously; then the file.
                text3_platform::print::abort_export();
                let plan = plan.clone();
                self.drop_partial(&plan);
                return false;
            }
            let pdf = plan.pdf();
            self.print.quit_after = true;
            self.print.quit_since = Some(Instant::now());
            let msg = self.t("print-quit-waiting-export", &[("pdf", pdf.into())]);
            self.status = Some((msg, false));
            self.ctx.request_repaint_after(QUIT_WAIT);
            return true;
        }
        if std::mem::take(&mut self.print.quit_after) {
            return false;
        }
        if !text3_platform::print::making() {
            return false;
        }
        self.print.quit_after = true;
        let name = self.print.name.clone();
        let msg = self.t("print-quit-waiting", &[("name", name.into())]);
        self.status = Some((msg, false));
        true
    }

    /// Where the dialog's outcome goes: a callback for the platform and the
    /// receiver the frame polls.
    fn outcome_channel(
        ctx: &egui::Context,
    ) -> (Box<dyn FnOnce(Outcome) + Send>, Receiver<Outcome>) {
        let (tx, rx): (Sender<Outcome>, _) = channel();
        let wake = ctx.clone();
        let done = Box::new(move |o: Outcome| {
            let _ = tx.send(o);
            wake.request_repaint();
        });
        (done, rx)
    }

    /// The modern dialog could not be shown (Windows): the same job with
    /// the classic dialog, here on the UI thread.
    fn retry_classic(&mut self, name: String, ctx: &egui::Context) {
        let (done, rx) = Self::outcome_channel(ctx);
        match text3_platform::print::retry_classic(self.native_window.unwrap_or_default(), done) {
            Ok(()) => {
                self.print.running = Some(rx);
                self.print.name = name;
            }
            Err(_) => self.print_failed(&name),
        }
    }

    fn open_print_dialog(&mut self, job: Prepared, ctx: &egui::Context) {
        let name = job.source.name().to_owned();
        let has_selection = job.source.has_selection();
        let labels = Labels {
            job: name.clone(),
            options: [
                self.t("print-line-numbers", &[]),
                self.t("print-syntax-colors", &[]),
                self.t("print-header-footer", &[]),
            ],
            summary: self.t("app-name", &[]),
            range: [
                self.t("print-range", &[]),
                self.t("print-range-all", &[]),
                self.t("print-range-selection", &[]),
            ],
            markdown: self.markdown_labels(),
        };
        let (done, rx) = Self::outcome_channel(ctx);
        let markdown = job.source.md.is_some();
        let job = Job {
            source: Box::new(job.source),
            font: job.font,
            options: PrintOptions {
                preview: job.preview,
                ..self.settings.print
            },
            has_selection,
            markdown,
            labels,
            prelaid: job.prelaid,
            window: self.native_window.unwrap_or_default(),
        };
        match text3_platform::print::print(job, Destination::Dialog, done) {
            Ok(()) => {
                self.print.running = Some(rx);
                self.print.name = name;
            }
            Err(_) => self.print_failed(&name),
        }
    }

    /// Starts the export's job, into its partial file.
    fn run_export(&mut self, job: Prepared, plan: Export, ctx: &egui::Context) {
        let name = job.source.name().to_owned();
        let has_selection = job.source.has_selection();
        let (done, rx) = Self::outcome_channel(ctx);
        let done = flushing(
            plan.temp.clone(),
            plan.flushed.clone(),
            text3_platform::print::flush_file,
            done,
        );
        let markdown = job.source.md.is_some();
        let job = Job {
            source: Box::new(job.source),
            font: job.font,
            options: plan.options,
            has_selection,
            markdown,
            // The PDF's title is the document's name, as in its header.
            labels: Labels {
                job: name.clone(),
                ..Labels::default()
            },
            prelaid: job.prelaid,
            window: self.native_window.unwrap_or_default(),
        };
        let to = Destination::Export {
            path: plan.temp.clone(),
            selection_only: plan.selection_only,
        };
        match text3_platform::print::print(job, to, done) {
            Ok(()) => {
                self.print.running = Some(rx);
                self.print.name = name;
                // macOS shows its own progress panel.
                if !cfg!(target_os = "macos") {
                    let msg = self.t("pdf-exporting", &[("pdf", plan.pdf().into())]);
                    self.status = Some((msg, false));
                }
                self.print.exporting = Some(plan);
            }
            Err(e) => self.export_failed(&plan, e),
        }
    }

    /// The export's job ended: the complete file replaces the chosen one
    /// (with the system's own call, else atomically via text3-io);
    /// otherwise the partial file goes. A finished PDF that cannot replace
    /// a file another program holds is kept under a free name.
    pub(super) fn export_ended(&mut self, plan: &Export, end: End) {
        self.export_ended_with(plan, end, &swap_in);
    }

    /// [`Self::export_ended`] with the swap given (tests inject failures).
    pub(super) fn export_ended_with(&mut self, plan: &Export, end: End, swap: Swap<'_>) {
        let shown = self.t("pdf-exporting", &[("pdf", plan.pdf().into())]);
        if self.status.as_ref().map(|(m, _)| m) == Some(&shown) {
            self.status = None;
        }
        match end {
            // A run that says it printed but left no complete PDF failed.
            End::Printed if !pdf_complete(&plan.temp) => {
                return self.export_failed(plan, PrintError::Failed);
            }
            End::Printed => {}
            End::Cancelled => return self.drop_partial(plan),
            End::Failed | End::RetryClassic => {
                return self.export_failed(plan, PrintError::Failed);
            }
            End::PrinterProblem => return self.export_failed_with(plan, "pdf-reason-printer"),
        }
        // Flushed off the UI thread before the outcome came ([`flushing`]);
        // an export ended by hand (tests) is flushed here. A PDF that is
        // not on the disk replaces nothing (#660).
        let flushed = match plan.flushed.get() {
            Some(done) => *done,
            None => text3_platform::print::flush_file(&plan.temp).map_err(|e| e.kind()),
        };
        if let Err(kind) = flushed {
            return self.export_failed(plan, PrintError::Io(kind));
        }
        let present = std::fs::symlink_metadata(&plan.target).is_ok();
        // A file of that name appeared while the PDF was written: it is
        // someone else's and is never replaced (#618).
        if !plan.existed && present {
            return self.keep_finished_with(plan, None, "pdf-export-appeared", swap);
        }
        // Made read-only while the PDF was written: refused, as at the
        // start (check_target) and as Save refuses it.
        if present && std::fs::metadata(&plan.target).is_ok_and(|m| m.permissions().readonly()) {
            return self.export_failed_with(plan, "pdf-reason-denied");
        }
        match swap(&plan.temp, &plan.target, plan.existed) {
            Ok(()) => {
                let msg = self.t("pdf-exported", &[("pdf", plan.pdf().into())]);
                self.status = Some((msg, false));
            }
            // A file that appeared between the check and the swap, or
            // after Windows removed the target (1176/1177): the swap never
            // replaces a file that was not there when planned.
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                self.keep_finished_with(plan, Some(&e), "pdf-export-appeared", swap);
            }
            // Another program holds the target, or Windows removed it but
            // could not move the new file in (ReplaceFileW 1176): the
            // finished PDF is kept, never deleted (#613).
            Err(e) if plan.existed && (in_use(&e) || !plan.target.exists()) => {
                self.keep_finished_with(plan, Some(&e), "pdf-export-in-use", swap);
            }
            // Nothing of the user's is at stake (the target is untouched,
            // or it never existed): the partial file goes (#618).
            Err(e) => self.export_failed(plan, PrintError::Io(e.kind())),
        }
    }

    /// A finished PDF that could not replace the target: moved to the
    /// target's name when the target is gone, else kept beside it under the
    /// first free "name (n).pdf" (each tried with the exclusive swap, at
    /// most [`KEPT_NAMES`]). If even that fails, the partial file goes
    /// while the target is still there; with the target gone it stays (it
    /// may be the only copy). The message then says the PDF was not saved.
    #[cfg(test)]
    pub(super) fn keep_finished(&mut self, plan: &Export, err: &std::io::Error) {
        self.keep_finished_with(plan, Some(err), "pdf-export-in-use", &swap_in);
    }

    /// [`Self::keep_finished`] with the message for a kept PDF (`kept_id`,
    /// with `pdf` and `kept`) and the swap given.
    fn keep_finished_with(
        &mut self,
        plan: &Export,
        err: Option<&std::io::Error>,
        kept_id: &str,
        swap: Swap<'_>,
    ) {
        let gone = std::fs::symlink_metadata(&plan.target).is_err();
        if gone && swap(&plan.temp, &plan.target, false).is_ok() {
            let msg = self.t("pdf-exported", &[("pdf", plan.pdf().into())]);
            self.status = Some((msg, false));
            return;
        }
        let stem = plan
            .target
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        for n in 2..2 + KEPT_NAMES {
            let name = format!("{stem} ({n}).pdf");
            let kept = plan.target.with_file_name(&name);
            // Taken names are passed over without trying the swap (which
            // would still refuse them: it is exclusive).
            if std::fs::symlink_metadata(&kept).is_ok() {
                continue;
            }
            match swap(&plan.temp, &kept, false) {
                Ok(()) => {
                    let msg = self.t(
                        kept_id,
                        &[("pdf", plan.pdf().into()), ("kept", name.into())],
                    );
                    self.status = Some((msg, true));
                    return;
                }
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(_) => break,
            }
        }
        // Not the only copy while the target is there: it goes (#618).
        if std::fs::symlink_metadata(&plan.target).is_ok() {
            self.drop_partial(plan);
        }
        let kind = err.map_or(std::io::ErrorKind::Other, std::io::Error::kind);
        let reason = self.t(pdf_reason(PrintError::Io(kind)), &[]);
        let msg = self.t(
            "pdf-export-failed",
            &[("pdf", plan.pdf().into()), ("reason", reason.into())],
        );
        self.status = Some((msg, true));
    }

    /// Removes an export's partial file; one the spooler still holds is
    /// retried at the next export.
    fn drop_partial(&mut self, plan: &Export) {
        if !remove_partial(plan) {
            self.print.stale.push(plan.temp.clone());
        }
    }

    /// "… was not saved: reason." The partial file goes; the chosen file
    /// is never touched.
    pub(super) fn export_failed(&mut self, plan: &Export, e: PrintError) {
        self.export_failed_with(plan, pdf_reason(e));
    }

    fn export_failed_with(&mut self, plan: &Export, reason: &str) {
        self.drop_partial(plan);
        let reason = self.t(reason, &[]);
        let msg = self.t(
            "pdf-export-failed",
            &[("pdf", plan.pdf().into()), ("reason", reason.into())],
        );
        self.status = Some((msg, true));
    }

    /// Esc stops a running export on Windows and Linux (macOS has its
    /// progress panel), only when nothing else wants Esc: a dialog, menu, palette,
    /// floating window, the find bar or a text field come first.
    pub(super) fn export_escape(&mut self, ctx: &egui::Context) {
        if cfg!(target_os = "macos")
            || self.print.exporting.is_none()
            || !ctx.input(|i| i.key_pressed(egui::Key::Escape))
        {
            return;
        }
        let busy = self.dialog.is_some()
            || self.palette.open
            || self.find.open
            || !self.open_floating().is_empty()
            || egui::Popup::is_any_open(ctx)
            || self.text_field_focused(ctx)
            || self.words_list_open(ctx);
        if busy {
            return;
        }
        ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape));
        text3_platform::print::cancel();
    }

    /// The Markdown choice's label, name and items (#532).
    fn markdown_labels(&self) -> [String; 4] {
        [
            self.t("print-markdown-label", &[]),
            self.t("print-markdown", &[]),
            self.t("print-markdown-source", &[]),
            self.t("print-markdown-preview", &[]),
        ]
    }

    fn print_failed(&mut self, name: &str) {
        let msg = self.t("print-failed", &[("name", name.to_owned().into())]);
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

/// Removes an export's partial file, and on macOS its item-replacement
/// folder (only when empty, and never the target's own folder), best
/// effort. Returns whether the partial file is gone.
fn remove_partial(plan: &Export) -> bool {
    let path = &plan.temp;
    if path.as_os_str().is_empty() {
        return true;
    }
    let removed = match std::fs::remove_file(path) {
        Ok(()) => true,
        Err(e) => e.kind() == std::io::ErrorKind::NotFound,
    };
    if cfg!(target_os = "macos")
        && let Some(dir) = path.parent()
        && Some(dir) != plan.target.parent()
    {
        let _ = std::fs::remove_dir(dir);
    }
    removed
}

/// Removes the partial files that could not be removed before; keeps those
/// still held.
fn retry_stale_partials(stale: &mut Vec<std::path::PathBuf>) {
    stale.retain(
        |p| matches!(std::fs::remove_file(p), Err(e) if e.kind() != std::io::ErrorKind::NotFound),
    );
}

/// The message id of why an export failed.
pub(super) fn pdf_reason(e: PrintError) -> &'static str {
    use std::io::ErrorKind as K;
    match e {
        PrintError::NoPdfPrinter => "pdf-reason-no-printer",
        PrintError::Io(K::PermissionDenied | K::ReadOnlyFilesystem) => "pdf-reason-denied",
        PrintError::Io(K::StorageFull | K::QuotaExceeded) => "pdf-reason-full",
        _ => "pdf-reason-other",
    }
}

/// On the preparing thread: the font file, the snapshot's highlighting
/// when the tab's spans were not current, and the layout for the default
/// paper (a 100 MB file takes about 0.4 s), so the dialog opens on it.
#[allow(clippy::too_many_arguments)]
fn prepare(
    mut snap: Snapshot,
    spans: Option<Option<Vec<CharSpan>>>,
    lang: Option<Language>,
    family: Option<String>,
    md: Option<MdTaken>,
    options: PrintOptions,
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
    let md = md.map(|m| MdPrint::new(m, snap.rope.clone()));
    let mut source = JobSource {
        source: Source::new(snap),
        md,
    };
    let preview = options.preview && source.md.is_some();
    if source.md.is_some() && !preview {
        // The preview's blocks are drawn here too, off the UI thread, so
        // choosing Preview in the panel only puts them on pages (#666
        // review, G2).
        let drawn = PrintOptions {
            preview: true,
            ..options
        };
        let _ = text3_platform::print::lay_out_for_default_paper(&mut source, &font, drawn);
    }
    let prelaid = text3_platform::print::lay_out_for_default_paper(&mut source, &font, options);
    let _ = tx.send(Prepared {
        source,
        font,
        prelaid,
        preview,
    });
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

        // A new install where Mod+P prints; elsewhere a new install keeps
        // the notice for when printing comes (#536, #538).
        if text3_platform::print::available() {
            let mut fresh = shell(text3_app::settings::Settings::default());
            fresh.goto_moved_notice();
            assert_eq!(fresh.status, None, "shown to a new install");
        }

        for id in ["file.print", "edit.goto-anything"] {
            let mut own = upgraded();
            own.keymap.custom.insert(id.to_owned(), None);
            let mut s = shell(own);
            s.goto_moved_notice();
            assert_eq!(s.status, None, "shown with an own shortcut for {id}");
            assert!(s.settings.goto_moved_notice);
        }
    }

    /// #557 review: an open print dialog does not hold Quit up; only a
    /// job whose pages are being made does (a second Quit then goes on).
    #[test]
    fn quit_does_not_wait_for_an_open_dialog() {
        let mut s = shell(upgraded());
        let (_tx, rx) = channel();
        s.print.running = Some(rx);
        assert!(!text3_platform::print::making());
        assert!(!s.quit_waits_for_print());
        assert!(!s.print.quit_after);
        assert_eq!(s.status, None);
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
    fn print_snapshot_uses_drawn_tab_width() {
        let mut s = shell(upgraded());
        s.settings.tab_width = 2;
        s.editor_mut()
            .execute(text3_app::Command::Insert("    spaces\nab\tword\n".into()));
        let taken = s.take_job(&egui::Context::default());
        assert_eq!(taken.snap.tab, 2);
    }

    /// #537 (G1 on #468): the suggested name is the stem with `.pdf`, the
    /// partial file lies hidden beside the target, and each failure has
    /// its own reason.
    #[test]
    fn export_names_and_reasons() {
        use std::io::ErrorKind as K;
        assert_eq!(pdf_name("notes.md"), "notes.pdf");
        assert_eq!(pdf_name("main.rs"), "main.pdf");
        assert_eq!(pdf_name("Untitled"), "Untitled.pdf");
        assert_eq!(pdf_name("Makefile"), "Makefile.pdf");
        assert_eq!(pdf_name("archive.tar.gz"), "archive.tar.pdf");
        assert_eq!(
            pdf_reason(PrintError::NoPdfPrinter),
            "pdf-reason-no-printer"
        );
        assert_eq!(
            pdf_reason(PrintError::Io(K::PermissionDenied)),
            "pdf-reason-denied"
        );
        assert_eq!(
            pdf_reason(PrintError::Io(K::StorageFull)),
            "pdf-reason-full"
        );
        assert_eq!(pdf_reason(PrintError::Failed), "pdf-reason-other");
        let s = shell(upgraded());
        for id in [
            "pdf-reason-no-printer",
            "pdf-reason-denied",
            "pdf-reason-full",
            "pdf-reason-other",
            "pdf-reason-open",
            "pdf-reason-printer",
        ] {
            assert_ne!(s.t(id, &[]), id, "{id} is a message");
        }
        let args = [("pdf", "a.pdf".into()), ("kept", "a (2).pdf".into())];
        for id in ["pdf-export-in-use", "print-quit-waiting-export"] {
            assert_ne!(s.t(id, &args), id, "{id} is a message");
        }
    }

    /// #1260: the PDF swap opens the target to nobody new when its group
    /// cannot be kept. Files under /private/tmp get the group `wheel`; the
    /// folder's group is changed after, so the partial file gets another.
    #[cfg(target_os = "macos")]
    #[test]
    fn a_swap_over_a_file_of_a_group_that_cannot_be_kept_widens_nothing() {
        use std::io::Write;
        use std::os::unix::fs::{MetadataExt, PermissionsExt, chown};
        let out = std::process::Command::new("/usr/bin/id").arg("-G").output();
        let groups = String::from_utf8(out.unwrap().stdout).unwrap();
        let groups: Vec<u32> = groups
            .split_whitespace()
            .map(|g| g.parse().unwrap())
            .collect();
        for (mode, narrowed) in [(0o640, 0o600), (0o664, 0o644), (0o604, 0o600)] {
            let d = tempfile::tempdir_in("/private/tmp").unwrap();
            let target = d.path().join("theirs.pdf");
            std::fs::write(&target, "old").unwrap();
            std::fs::set_permissions(&target, std::fs::Permissions::from_mode(mode)).unwrap();
            let meta = std::fs::metadata(&target).unwrap();
            if groups.contains(&meta.gid()) {
                let why = "SKIPPED: no group the user cannot give";
                writeln!(std::io::stderr(), "{why}").unwrap();
                return;
            }
            chown(d.path(), None, Some(groups[0])).unwrap();
            let partial = text3_io::new_partial(&target, ".pdf").unwrap();
            std::fs::write(&partial, "new").unwrap();
            super::swap_in(&partial, &target, true).unwrap();
            let after = std::fs::metadata(&target).unwrap();
            assert_eq!(std::fs::read(&target).unwrap(), b"new");
            assert_ne!(after.gid(), meta.gid());
            assert_eq!(after.mode() & 0o7777, narrowed, "{mode:o}");
        }
        // The system's folder for the partial file goes with it.
        let d = tempfile::tempdir_in("/private/tmp").unwrap();
        let target = d.path().join("theirs.pdf");
        std::fs::write(&target, "old").unwrap();
        std::fs::set_permissions(&target, std::fs::Permissions::from_mode(0o604)).unwrap();
        chown(d.path(), None, Some(groups[0])).unwrap();
        let partial = super::new_partial(&target).unwrap();
        assert_ne!(partial.parent(), target.parent());
        std::fs::write(&partial, "new").unwrap();
        super::swap_in(&partial, &target, true).unwrap();
        assert!(!partial.parent().unwrap().exists());
    }

    /// #537 review: a complete PDF replaces the target and says so; an
    /// incomplete one fails and leaves the target; a cancel removes the
    /// partial file quietly.
    #[test]
    fn export_ends_replace_fail_or_cancel() {
        let d = tempfile::tempdir().unwrap();
        let target = d.path().join("notes.pdf");
        std::fs::write(&target, b"old").unwrap();
        let mut s = shell(upgraded());
        let plan = |temp: &std::path::Path| Export {
            target: target.clone(),
            chosen: target.clone(),
            temp: temp.to_owned(),
            existed: true,
            selection_only: false,
            options: PrintOptions::default(),
            flushed: Flushed::default(),
        };
        let partial = text3_io::new_partial(&target, ".pdf").unwrap();
        std::fs::write(&partial, b"%PDF-1.7 pages %%EOF\n").unwrap();
        s.export_ended(&plan(&partial), End::Printed);
        assert_eq!(std::fs::read(&target).unwrap(), b"%PDF-1.7 pages %%EOF\n");
        assert!(!partial.exists());
        let (msg, error) = s.status.clone().unwrap();
        assert!(!error && msg.contains("notes.pdf"), "{msg}");

        let partial = text3_io::new_partial(&target, ".pdf").unwrap();
        std::fs::write(&partial, b"%PDF-1.7 half").unwrap();
        s.export_ended(&plan(&partial), End::Printed);
        assert_eq!(std::fs::read(&target).unwrap(), b"%PDF-1.7 pages %%EOF\n");
        assert!(!partial.exists());
        assert!(s.status.clone().unwrap().1, "an error");

        s.status = None;
        let partial = text3_io::new_partial(&target, ".pdf").unwrap();
        s.export_ended(&plan(&partial), End::Cancelled);
        assert!(!partial.exists());
        assert_eq!(s.status, None);
        assert_eq!(
            std::fs::read_dir(d.path()).unwrap().count(),
            1,
            "only the target is left"
        );
    }

    /// #613: a symlinked target is resolved once; the real file is
    /// replaced and the link stays a link; messages use the chosen name.
    #[cfg(unix)]
    #[test]
    fn export_through_a_symlink_replaces_the_real_file() {
        let d = tempfile::tempdir().unwrap();
        let real = d.path().join("real.pdf");
        std::fs::write(&real, b"old").unwrap();
        let link = d.path().join("link.pdf");
        std::os::unix::fs::symlink(&real, &link).unwrap();
        let mut s = shell(upgraded());
        let plan = s
            .plan_export(link.clone(), false, PrintOptions::default())
            .expect("a plan");
        assert_eq!(plan.target, real);
        std::fs::write(&plan.temp, b"%PDF-1.7 new %%EOF\n").unwrap();
        s.export_ended(&plan, End::Printed);
        assert!(
            std::fs::symlink_metadata(&link)
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert_eq!(std::fs::read(&real).unwrap(), b"%PDF-1.7 new %%EOF\n");
        let (msg, error) = s.status.clone().unwrap();
        assert!(!error && msg.contains("link.pdf"), "{msg}");
    }

    /// #1296: a link that leads to a folder, or back to itself, takes no
    /// PDF: nothing is made, and the link and the folder stay.
    #[cfg(unix)]
    #[test]
    fn export_refuses_a_link_to_a_folder_and_a_loop() {
        let d = tempfile::tempdir().unwrap();
        let folder = d.path().join("folder");
        std::fs::create_dir(&folder).unwrap();
        std::fs::write(folder.join("kept"), b"old").unwrap();
        let mut s = shell(upgraded());
        for (name, to) in [("folder.pdf", "folder"), ("loop.pdf", "loop.pdf")] {
            let link = d.path().join(name);
            std::os::unix::fs::symlink(to, &link).unwrap();
            let plan = s.plan_export(link.clone(), false, PrintOptions::default());
            assert!(plan.is_none(), "{name}");
            assert_eq!(std::fs::read_link(&link).unwrap().to_str(), Some(to));
            let (msg, error) = s.status.clone().unwrap();
            assert!(error && msg.contains(name), "{msg}");
        }
        assert_eq!(std::fs::read(folder.join("kept")).unwrap(), b"old");
        assert_eq!(std::fs::read_dir(d.path()).unwrap().count(), 3);
    }

    /// #1296: a pipe takes no PDF, through a link or not, as Save refuses it.
    #[cfg(unix)]
    #[test]
    fn export_refuses_a_pipe() {
        let d = tempfile::tempdir().unwrap();
        let pipe = d.path().join("pipe.pdf");
        let made = std::process::Command::new("mkfifo").arg(&pipe).status();
        assert!(made.is_ok_and(|s| s.success()), "mkfifo");
        let link = d.path().join("link.pdf");
        std::os::unix::fs::symlink("pipe.pdf", &link).unwrap();
        let mut s = shell(upgraded());
        for chosen in [link, pipe] {
            let plan = s.plan_export(chosen.clone(), false, PrintOptions::default());
            assert!(plan.is_none(), "{}", chosen.display());
            assert!(s.status.clone().unwrap().1);
        }
        assert_eq!(std::fs::read_dir(d.path()).unwrap().count(), 2);
    }

    /// #1296: through a dangling link the PDF is made where the link leads.
    #[cfg(unix)]
    #[test]
    fn export_through_a_dangling_link_makes_the_file() {
        let d = tempfile::tempdir().unwrap();
        let other = d.path().join("other");
        std::fs::create_dir(&other).unwrap();
        let link = d.path().join("link.pdf");
        std::os::unix::fs::symlink("other/made.pdf", &link).unwrap();
        let mut s = shell(upgraded());
        let plan = s
            .plan_export(link.clone(), false, PrintOptions::default())
            .expect("a plan");
        std::fs::write(&plan.temp, b"%PDF-1.7 new %%EOF\n").unwrap();
        s.export_ended(&plan, End::Printed);
        assert!(std::fs::symlink_metadata(&link).unwrap().is_symlink());
        let made = std::fs::read(other.join("made.pdf")).unwrap();
        assert_eq!(made, b"%PDF-1.7 new %%EOF\n");
    }

    /// #613: a finished PDF that could not replace the target is never
    /// lost: with the target gone (ReplaceFileW 1176) it takes the target's
    /// name; with the target held it is kept beside it.
    #[test]
    fn a_finished_pdf_is_kept_when_it_cannot_replace() {
        let d = tempfile::tempdir().unwrap();
        let target = d.path().join("notes.pdf");
        let mut s = shell(upgraded());
        let plan = s
            .plan_export(target.clone(), false, PrintOptions::default())
            .expect("a plan");
        std::fs::write(&plan.temp, b"%PDF new").unwrap();
        let held = std::io::Error::from_raw_os_error(32);
        s.keep_finished(&plan, &held);
        assert_eq!(
            std::fs::read(&target).unwrap(),
            b"%PDF new",
            "took the name"
        );
        assert!(!s.status.clone().unwrap().1);

        let plan = s
            .plan_export(target.clone(), false, PrintOptions::default())
            .expect("a plan");
        std::fs::write(&plan.temp, b"%PDF newer").unwrap();
        s.keep_finished(&plan, &held);
        assert_eq!(std::fs::read(&target).unwrap(), b"%PDF new", "untouched");
        let kept = d.path().join("notes (2).pdf");
        assert_eq!(std::fs::read(&kept).unwrap(), b"%PDF newer");
        let (msg, error) = s.status.clone().unwrap();
        assert!(error && msg.contains("notes (2).pdf"), "{msg}");
    }

    /// A failing swap: `code` as the OS error.
    fn failing(
        code: i32,
    ) -> impl Fn(&std::path::Path, &std::path::Path, bool) -> std::io::Result<()> {
        move |_, _, _| Err(std::io::Error::from_raw_os_error(code))
    }

    /// #618: a finished PDF that cannot become a new file (no permission,
    /// another volume, a full disk) goes with its partial file; nothing is
    /// left behind and the message says it was not saved.
    #[test]
    fn a_new_pdf_that_cannot_be_moved_in_leaves_nothing() {
        // Access denied, not the same device, disk full.
        let codes = if cfg!(windows) {
            [5, 17, 112]
        } else {
            [13, 18, 28]
        };
        let reasons = ["pdf-reason-denied", "pdf-reason-other", "pdf-reason-full"];
        for (code, reason) in codes.into_iter().zip(reasons) {
            let d = tempfile::tempdir().unwrap();
            let target = d.path().join("notes.pdf");
            let mut s = shell(upgraded());
            let plan = s
                .plan_export(target.clone(), false, PrintOptions::default())
                .expect("a plan");
            assert!(!plan.existed);
            std::fs::write(&plan.temp, b"%PDF-1.7 new %%EOF\n").unwrap();
            s.export_ended_with(&plan, End::Printed, &failing(code));
            assert!(!plan.temp.exists(), "no partial file is left ({code})");
            assert!(!target.exists());
            assert_eq!(std::fs::read_dir(d.path()).unwrap().count(), 0);
            assert!(s.print.stale.is_empty());
            let (msg, error) = s.status.clone().unwrap();
            assert!(error && msg.contains(&s.t(reason, &[])), "{code}: {msg}");
        }
    }

    /// #618: an existing target is never touched by a failed swap; the
    /// partial file goes.
    #[test]
    fn a_failed_swap_leaves_an_existing_target() {
        let d = tempfile::tempdir().unwrap();
        let target = d.path().join("notes.pdf");
        std::fs::write(&target, b"old").unwrap();
        let mut s = shell(upgraded());
        let plan = s
            .plan_export(target.clone(), false, PrintOptions::default())
            .expect("a plan");
        assert!(plan.existed);
        std::fs::write(&plan.temp, b"%PDF-1.7 new %%EOF\n").unwrap();
        let full = if cfg!(windows) { 112 } else { 28 };
        s.export_ended_with(&plan, End::Printed, &failing(full));
        assert_eq!(std::fs::read(&target).unwrap(), b"old");
        assert!(!plan.temp.exists());
        let (msg, error) = s.status.clone().unwrap();
        assert!(error && msg.contains(&s.t("pdf-reason-full", &[])), "{msg}");
    }

    /// #660: the partial is flushed off the UI thread before a printed
    /// outcome is sent; a flush that fails (an I/O error) is a failed export: the
    /// user's old PDF stays, a new name gets no file, the partial goes and
    /// the message says it was not saved. Other outcomes are not flushed.
    #[test]
    fn a_failed_flush_keeps_the_old_pdf() {
        // A disk that fails the flush (EIO).
        fn eio(_: &std::path::Path) -> std::io::Result<()> {
            Err(std::io::Error::other("input/output error"))
        }
        for existed in [true, false] {
            let d = tempfile::tempdir().unwrap();
            let target = d.path().join("notes.pdf");
            if existed {
                std::fs::write(&target, b"old").unwrap();
            }
            let mut s = shell(upgraded());
            let plan = s
                .plan_export(target.clone(), false, PrintOptions::default())
                .expect("a plan");
            assert_eq!(plan.existed, existed);
            std::fs::write(&plan.temp, b"%PDF-1.7 new %%EOF\n").unwrap();
            let (tx, rx) = channel();
            let done = Box::new(move |o: Outcome| tx.send(o).unwrap());
            let done = flushing(plan.temp.clone(), plan.flushed.clone(), eio, done);
            done(Outcome {
                end: End::Printed,
                pages: 1,
                options: PrintOptions::default(),
            });
            let outcome = rx.recv_timeout(Duration::from_secs(10)).expect("sent");
            assert_eq!(plan.flushed.get(), Some(&Err(std::io::ErrorKind::Other)));
            s.export_ended(&plan, outcome.end);
            assert!(!plan.temp.exists(), "no partial file is left");
            if existed {
                assert_eq!(std::fs::read(&target).unwrap(), b"old");
            } else {
                assert!(!target.exists());
            }
            let (msg, error) = s.status.clone().unwrap();
            assert!(
                error && msg.contains(&s.t("pdf-reason-other", &[])),
                "{msg}"
            );
        }

        // A working flush, then the swap; a cancel is never flushed.
        let d = tempfile::tempdir().unwrap();
        let target = d.path().join("notes.pdf");
        let mut s = shell(upgraded());
        let plan = s
            .plan_export(target.clone(), false, PrintOptions::default())
            .expect("a plan");
        std::fs::write(&plan.temp, b"%PDF-1.7 new %%EOF\n").unwrap();
        let (tx, rx) = channel();
        let send = tx.clone();
        let done = Box::new(move |o: Outcome| send.send(o).unwrap());
        let cancelled = flushing(plan.temp.clone(), plan.flushed.clone(), eio, done);
        cancelled(Outcome {
            end: End::Cancelled,
            pages: 0,
            options: PrintOptions::default(),
        });
        assert_eq!(rx.recv().unwrap().end, End::Cancelled);
        assert_eq!(plan.flushed.get(), None);
        let done = Box::new(move |o: Outcome| tx.send(o).unwrap());
        let done = flushing(
            plan.temp.clone(),
            plan.flushed.clone(),
            text3_platform::print::flush_file,
            done,
        );
        done(Outcome {
            end: End::Printed,
            pages: 1,
            options: PrintOptions::default(),
        });
        let outcome = rx.recv_timeout(Duration::from_secs(10)).expect("sent");
        assert_eq!(plan.flushed.get(), Some(&Ok(())));
        s.export_ended(&plan, outcome.end);
        assert_eq!(std::fs::read(&target).unwrap(), b"%PDF-1.7 new %%EOF\n");
    }

    /// #618: a file that appears at a new PDF's name during the export is
    /// never replaced, whether it is there at the end or appears during
    /// the swap; the PDF is kept beside it.
    #[test]
    fn a_file_that_appeared_during_the_export_is_kept() {
        let d = tempfile::tempdir().unwrap();
        let target = d.path().join("notes.pdf");
        let mut s = shell(upgraded());
        let plan = s
            .plan_export(target.clone(), false, PrintOptions::default())
            .expect("a plan");
        std::fs::write(&plan.temp, b"%PDF-1.7 new %%EOF\n").unwrap();
        std::fs::write(&target, b"theirs").unwrap();
        s.export_ended(&plan, End::Printed);
        assert_eq!(std::fs::read(&target).unwrap(), b"theirs");
        let kept = d.path().join("notes (2).pdf");
        assert_eq!(std::fs::read(&kept).unwrap(), b"%PDF-1.7 new %%EOF\n");
        let said = s.t(
            "pdf-export-appeared",
            &[
                ("pdf", "notes.pdf".into()),
                ("kept", "notes (2).pdf".into()),
            ],
        );
        assert_eq!(s.status, Some((said, true)));

        // Appears between the check and the swap.
        let target = d.path().join("other.pdf");
        let plan = s
            .plan_export(target.clone(), false, PrintOptions::default())
            .expect("a plan");
        std::fs::write(&plan.temp, b"%PDF-1.7 newer %%EOF\n").unwrap();
        let racing = |p: &std::path::Path, t: &std::path::Path, existed: bool| {
            if t == target {
                std::fs::write(t, b"theirs").unwrap();
                return Err(std::io::ErrorKind::AlreadyExists.into());
            }
            swap_in(p, t, existed)
        };
        s.export_ended_with(&plan, End::Printed, &racing);
        assert_eq!(std::fs::read(&target).unwrap(), b"theirs");
        let kept = d.path().join("other (2).pdf");
        assert_eq!(std::fs::read(&kept).unwrap(), b"%PDF-1.7 newer %%EOF\n");
    }

    /// #618 review: a finished PDF that cannot be kept beside a target
    /// that is still there goes with its partial file; with the target
    /// gone it stays (the only copy). Taken names are passed over without
    /// trying the swap (#660).
    #[test]
    fn a_pdf_that_cannot_be_kept_goes_only_while_the_target_is_there() {
        let d = tempfile::tempdir().unwrap();
        let target = d.path().join("notes.pdf");
        std::fs::write(&target, b"old").unwrap();
        std::fs::write(d.path().join("notes (2).pdf"), b"taken").unwrap();
        let mut s = shell(upgraded());
        let plan = s
            .plan_export(target.clone(), false, PrintOptions::default())
            .expect("a plan");
        std::fs::write(&plan.temp, b"%PDF-1.7 new %%EOF\n").unwrap();
        let tried = std::cell::RefCell::new(Vec::new());
        let no_kept = |p: &std::path::Path, t: &std::path::Path, existed: bool| {
            tried.borrow_mut().push(t.to_owned());
            if t.ends_with("notes (2).pdf") {
                return swap_in(p, t, existed);
            }
            Err(std::io::Error::from_raw_os_error(13))
        };
        let held = std::io::Error::from_raw_os_error(32);
        s.keep_finished_with(&plan, Some(&held), "pdf-export-in-use", &no_kept);
        assert_eq!(*tried.borrow(), [d.path().join("notes (3).pdf")]);
        assert_eq!(std::fs::read(&target).unwrap(), b"old");
        assert_eq!(
            std::fs::read(d.path().join("notes (2).pdf")).unwrap(),
            b"taken"
        );
        assert!(!plan.temp.exists(), "not the only copy: it goes");
        assert!(s.status.clone().unwrap().1);

        std::fs::remove_file(&target).unwrap();
        let plan = s
            .plan_export(target.clone(), false, PrintOptions::default())
            .expect("a plan");
        std::fs::write(&plan.temp, b"%PDF-1.7 new %%EOF\n").unwrap();
        s.keep_finished_with(&plan, Some(&held), "pdf-export-in-use", &failing(13));
        assert!(plan.temp.exists(), "the only copy stays");
        assert!(!target.exists());
        let _ = std::fs::remove_file(&plan.temp);
    }

    /// #618 review: after Windows removed the target (1176) a file that
    /// took its name is never replaced; the PDF is kept beside it.
    #[test]
    fn a_file_that_took_a_removed_targets_name_is_kept() {
        let d = tempfile::tempdir().unwrap();
        let target = d.path().join("notes.pdf");
        std::fs::write(&target, b"old").unwrap();
        let mut s = shell(upgraded());
        let plan = s
            .plan_export(target.clone(), false, PrintOptions::default())
            .expect("a plan");
        std::fs::write(&plan.temp, b"%PDF-1.7 new %%EOF\n").unwrap();
        let first = std::cell::Cell::new(true);
        let swap = |p: &std::path::Path, t: &std::path::Path, existed: bool| {
            if first.replace(false) {
                std::fs::write(t, b"theirs").unwrap();
                return Err(std::io::ErrorKind::AlreadyExists.into());
            }
            swap_in(p, t, existed)
        };
        s.export_ended_with(&plan, End::Printed, &swap);
        assert_eq!(std::fs::read(&target).unwrap(), b"theirs");
        let kept = d.path().join("notes (2).pdf");
        assert_eq!(std::fs::read(&kept).unwrap(), b"%PDF-1.7 new %%EOF\n");
        assert!(s.status.clone().unwrap().1);
    }

    /// #618: a target made read-only during the export is refused, as at
    /// the start; it stays as it was.
    #[cfg(unix)]
    #[test]
    fn a_target_made_read_only_during_the_export_is_refused() {
        use std::os::unix::fs::PermissionsExt;
        let d = tempfile::tempdir().unwrap();
        let target = d.path().join("notes.pdf");
        std::fs::write(&target, b"old").unwrap();
        let mut s = shell(upgraded());
        let plan = s
            .plan_export(target.clone(), false, PrintOptions::default())
            .expect("a plan");
        std::fs::write(&plan.temp, b"%PDF-1.7 new %%EOF\n").unwrap();
        std::fs::set_permissions(&target, std::fs::Permissions::from_mode(0o444)).unwrap();
        s.export_ended(&plan, End::Printed);
        assert_eq!(std::fs::read(&target).unwrap(), b"old");
        assert!(!plan.temp.exists());
        let (msg, error) = s.status.clone().unwrap();
        assert!(
            error && msg.contains(&s.t("pdf-reason-denied", &[])),
            "{msg}"
        );
    }

    /// #667: a Quit that waited for the window's export for a dialog's
    /// parent goes on once that is over, even when the GTK task ended
    /// without its outcome (a panic) and nothing prints any more: the
    /// frame still polls, and the flag does not outlive it to quit at the
    /// next print.
    #[test]
    fn a_quit_waiting_for_parenting_is_not_lost() {
        let ctx = egui::Context::default();
        let mut s = shell(upgraded());
        s.print.quit_after_parenting = true;
        assert!(!s.printing());
        assert!(s.print_needs_poll(), "polled although nothing prints");
        s.poll_print(&ctx);
        assert!(!s.print.quit_after_parenting);
        assert!(!s.print_needs_poll());
        assert!(s.quit_recorded, "the Quit went on");
    }

    /// #537 review: Quit waits while an export is written and says so; a
    /// second Quit quits and removes the partial file.
    #[test]
    fn quit_waits_for_an_export_once() {
        let d = tempfile::tempdir().unwrap();
        let target = d.path().join("notes.pdf");
        let partial = text3_io::new_partial(&target, ".pdf").unwrap();
        let mut s = shell(upgraded());
        let (_tx, rx) = channel();
        s.print.running = Some(rx);
        s.print.exporting = Some(Export {
            chosen: target.clone(),
            target,
            temp: partial.clone(),
            existed: true,
            selection_only: false,
            options: PrintOptions::default(),
            flushed: Flushed::default(),
        });
        assert!(s.quit_waits_for_print());
        let (msg, _) = s.status.clone().unwrap();
        assert!(msg.contains("notes.pdf"), "{msg}");
        assert!(partial.exists());
        assert!(!s.quit_waits_for_print(), "a second Quit quits");
        assert!(!partial.exists());
    }

    /// #537 review: a target that is open in a tab or read-only is refused
    /// before anything is written.
    #[test]
    fn export_refuses_an_open_or_read_only_target() {
        let d = tempfile::tempdir().unwrap();
        let open = d.path().join("open.txt");
        std::fs::write(&open, "text").unwrap();
        let mut s = shell(upgraded());
        s.open(&open);
        assert_eq!(s.check_target(&open), Err("pdf-reason-open"));
        let ro = d.path().join("ro.pdf");
        std::fs::write(&ro, b"%PDF").unwrap();
        let mut perms = std::fs::metadata(&ro).unwrap().permissions();
        perms.set_readonly(true);
        std::fs::set_permissions(&ro, perms.clone()).unwrap();
        assert_eq!(s.check_target(&ro), Err("pdf-reason-denied"));
        #[allow(clippy::permissions_set_readonly_false)]
        perms.set_readonly(false);
        std::fs::set_permissions(&ro, perms).unwrap();
        assert_eq!(s.check_target(&d.path().join("new.pdf")), Ok(()));
    }

    /// #537 review (Windows): Esc stops an export only when nothing else
    /// wants it.
    #[cfg(windows)]
    #[test]
    fn esc_stops_an_export_only_when_free() {
        let mut s = shell(upgraded());
        s.print.exporting = Some(Export {
            target: "x.pdf".into(),
            chosen: "x.pdf".into(),
            temp: std::path::PathBuf::new(),
            existed: true,
            selection_only: false,
            options: PrintOptions::default(),
            flushed: Flushed::default(),
        });
        let esc = || egui::RawInput {
            events: vec![egui::Event::Key {
                key: egui::Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }],
            ..Default::default()
        };
        let ctx = s.ctx.clone();
        for (palette, left) in [(true, true), (false, false)] {
            s.palette.open = palette;
            ctx.run_ui(esc(), |ui| {
                s.export_escape(ui.ctx());
                let pressed = ui.input(|i| i.key_pressed(egui::Key::Escape));
                assert_eq!(pressed, left, "palette open: {palette}");
            })
            .textures_delta
            .clear();
        }
    }

    /// Export as PDF… does not start in a viewer tab (no dialog opens).
    #[test]
    fn export_does_not_start_in_a_viewer_tab() {
        let mut s = shell(upgraded());
        s.ws.active_mut().viewer = true;
        let ctx = egui::Context::default();
        s.dispatch(MenuAction::ExportPdf, &ctx);
        assert!(!s.printing());
        assert!(s.print.export_plan.is_none());
    }

    /// The Linux save dialog stays open while the user works (#635): the
    /// export is of the tab and text taken when it opened, not of the tab
    /// active or the text edited since; a tab closed meanwhile is not
    /// exported.
    #[test]
    fn an_open_save_dialog_exports_the_text_it_was_opened_for() {
        use text3_app::Command;
        use text3_platform::print::PrintSource;
        let dir = tempfile::tempdir().unwrap();
        let mut s = shell(upgraded());
        s.editor_mut().execute(Command::Insert("alpha text".into()));
        let ctx = egui::Context::default();
        let choice = || SaveChoice {
            path: dir.path().join("out.pdf"),
            options: PrintOptions::default(),
            selection_only: false,
        };
        // The dialog opens on the first tab; the user then edits it and
        // switches to another tab with other text.
        let (tx, rx) = channel();
        let taken = s.take_job(&ctx);
        s.print.choosing = Some((rx, taken));
        assert!(s.printing());
        s.editor_mut().execute(Command::Insert(" edited".into()));
        let i = s.ws.new_tab();
        s.ws.activate(i);
        s.editor_mut().execute(Command::Insert("beta text".into()));
        tx.send(Some(choice())).unwrap();
        s.poll_print(&ctx);
        let job = s
            .print
            .preparing
            .take()
            .expect("prepared")
            .rx
            .recv_timeout(Duration::from_secs(30))
            .expect("a job");
        let mut source = job.source;
        let options = PrintOptions::default();
        source.layout(80, 50, options, false);
        let text: String = source
            .rows(0, options)
            .iter()
            .flatten()
            .map(|r| r.text.as_str())
            .collect();
        assert!(text.contains("alpha text"), "{text}");
        assert!(!text.contains("edited") && !text.contains("beta"), "{text}");
        if let Some(plan) = s.print.export_plan.take() {
            remove_partial(&plan);
        }

        // The tab is closed before the choice comes: nothing is exported.
        let (tx, rx) = channel();
        let taken = s.take_job(&ctx);
        s.print.choosing = Some((rx, taken));
        let i = s.ws.active_index();
        s.ws.close(i);
        tx.send(Some(choice())).unwrap();
        s.poll_print(&ctx);
        assert!(s.print.preparing.is_none() && s.print.export_plan.is_none());
        let (msg, error) = s.status.clone().expect("a message");
        assert!(
            error && msg.contains("out.pdf") && msg.contains("closed"),
            "{msg}"
        );
        assert!(!s.printing());
    }

    /// A job whose thread ended without an outcome failed: Print is not
    /// left disabled.
    #[test]
    fn a_job_gone_without_an_outcome_fails() {
        let mut s = shell(upgraded());
        let ctx = egui::Context::default();
        let (tx, rx) = channel::<Outcome>();
        s.print.running = Some(rx);
        s.print.name = "a.txt".into();
        drop(tx);
        s.poll_print(&ctx);
        assert!(!s.printing());
        assert!(s.status.as_ref().is_some_and(|(_, error)| *error));
    }

    #[test]
    fn the_editor_font_falls_back_to_the_built_in_one() {
        let (data, _) = font_data(None).expect("egui's monospace font");
        assert!((*data).as_ref().len() > 10_000);
    }
}
