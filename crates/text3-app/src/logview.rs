//! Read-only viewer for large or growing files: background indexing and
//! filtering (both cancellable), lines read from disk only when visible,
//! and following a file as it grows.

use crate::surface::Surface;
use eframe::egui;
use eframe::egui::{Pos2, Vec2};
use std::fs::{File, Metadata};
use std::io::{self, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};

use text3_core::search::{Matcher, Query};
use text3_io::logfile::{self, CHUNK, LineIndex};
use text3_io::open_loadable;

/// Bytes of a line shown (and searched); longer lines are cut.
const MAX_LINE: usize = 16 * 1024;
const POLL: Duration = Duration::from_millis(500);

fn open_regular(path: &Path) -> io::Result<File> {
    let file = open_loadable(path)?;
    if file.metadata()?.is_file() {
        Ok(file)
    } else {
        Err(io::Error::other("not a file"))
    }
}

/// A growing file keeps its identity; a replacement needs fresh offsets.
fn same_file(opened: &Metadata, path: &Metadata) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        opened.dev() == path.dev() && opened.ino() == path.ino()
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        opened.creation_time() == path.creation_time()
    }
}

enum Msg {
    Index {
        epoch: u64,
        starts: Vec<u64>,
        end: u64,
        done: bool,
    },
    Filter {
        epoch: u64,
        lines: Vec<usize>,
        done_bytes: u64,
        finished: bool,
    },
    IndexError {
        epoch: u64,
        job: Arc<AtomicBool>,
        error: String,
        /// The path was not a regular file: what is there next is read anew.
        special: bool,
    },
    FilterError {
        epoch: u64,
        job: Arc<AtomicBool>,
        error: String,
    },
}

struct Filter {
    matcher: Matcher,
    lines: Vec<usize>,
    /// Bytes of the file the filter has covered (always a line start).
    done: u64,
    /// Indexed length and completeness when the last pass started.
    scanned: (u64, bool),
    running: Option<Arc<AtomicBool>>,
    /// Wait for a regular file before retrying a failed scan.
    failed: bool,
}

pub struct LogView {
    /// What the last frame drew: the rows' place, their scroll offset,
    /// height and digit width, to keep a row in place over a zoom (#1193).
    drawn: Option<(Surface, Vec2, f32, f32)>,
    /// The pointer of a zoom step, for the next frame shown.
    zoom_at: Option<Pos2>,
    pub path: PathBuf,
    file: File,
    /// The path no longer refers to the displayed file; reopen when regular.
    file_stale: bool,
    index: LineIndex,
    len: u64,
    epoch: u64,
    tx: Sender<Msg>,
    rx: Receiver<Msg>,
    indexing: Option<Arc<AtomicBool>>,
    filter: Option<Filter>,
    pub query: String,
    pub regex: bool,
    pub follow: bool,
    pub bad_pattern: bool,
    /// A line to scroll to on the next frame (Go to Line).
    pub jump: Option<usize>,
    pub error: Option<String>,
    /// Display encoding, detected from the start of the file.
    pub encoding: &'static logfile::Encoding,
    last_poll: Instant,
    ctx: egui::Context,
}

impl Drop for LogView {
    fn drop(&mut self) {
        self.cancel_all();
    }
}

fn spawn_index(
    path: PathBuf,
    from: u64,
    epoch: u64,
    enc: &'static logfile::Encoding,
    tx: Sender<Msg>,
    ctx: egui::Context,
) -> Arc<AtomicBool> {
    let cancel = Arc::new(AtomicBool::new(false));
    let stop = cancel.clone();
    let _ = std::thread::Builder::new()
        .name("text3-log-index".into())
        .spawn(move || {
            let run = || -> std::io::Result<()> {
                let mut f = open_loadable(&path)?;
                f.seek(SeekFrom::Start(from))?;
                let mut buf = vec![0; CHUNK];
                let mut end = from;
                let mut last = Instant::now();
                let mut pending = Vec::new();
                loop {
                    if stop.load(Ordering::Relaxed) {
                        return Ok(());
                    }
                    let mut n = f.read(&mut buf)?;
                    // UTF-16: index whole units only; an odd byte is read
                    // again with the next chunk.
                    if logfile::unit(enc) == 2 && n % 2 == 1 {
                        n -= 1;
                        f.seek(SeekFrom::Current(-1))?;
                        if n == 0 {
                            // Half a unit at the end of a growing file.
                            let _ = tx.send(Msg::Index {
                                epoch,
                                starts: std::mem::take(&mut pending),
                                end,
                                done: true,
                            });
                            ctx.request_repaint();
                            return Ok(());
                        }
                    }
                    if n > 0 {
                        pending.extend(logfile::starts_in_enc(&buf[..n], end, enc));
                        end += n as u64;
                    }
                    if n == 0 || last.elapsed() > Duration::from_millis(100) {
                        let starts = std::mem::take(&mut pending);
                        let _ = tx.send(Msg::Index {
                            epoch,
                            starts,
                            end,
                            done: n == 0,
                        });
                        ctx.request_repaint();
                        last = Instant::now();
                    }
                    if n == 0 {
                        return Ok(());
                    }
                }
            };
            if let Err(e) = run() {
                let _ = tx.send(Msg::IndexError {
                    epoch,
                    job: stop,
                    special: e.kind() == io::ErrorKind::InvalidInput,
                    error: e.to_string(),
                });
                ctx.request_repaint();
            }
        });
    cancel
}

#[allow(clippy::too_many_arguments)]
fn spawn_filter(
    path: PathBuf,
    from: u64,
    first_line: usize,
    len: u64,
    include_partial: bool,
    enc: &'static logfile::Encoding,
    matcher: Matcher,
    epoch: u64,
    tx: Sender<Msg>,
    ctx: egui::Context,
) -> Arc<AtomicBool> {
    let cancel = Arc::new(AtomicBool::new(false));
    let stop = cancel.clone();
    let _ = std::thread::Builder::new()
        .name("text3-log-filter".into())
        .spawn(move || {
            let run = || -> std::io::Result<()> {
                let mut f = open_loadable(&path)?;
                f.seek(SeekFrom::Start(from))?;
                let mut done_bytes = from;
                let finished = logfile::filter_lines(
                    f,
                    first_line,
                    len,
                    MAX_LINE,
                    include_partial,
                    enc,
                    &stop,
                    |l| matcher.find_in_str(l).next().is_some(),
                    |lines, pos| {
                        done_bytes = from + pos;
                        let _ = tx.send(Msg::Filter {
                            epoch,
                            lines,
                            done_bytes,
                            finished: false,
                        });
                        ctx.request_repaint();
                    },
                )?;
                if finished {
                    let _ = tx.send(Msg::Filter {
                        epoch,
                        lines: Vec::new(),
                        done_bytes,
                        finished: true,
                    });
                    ctx.request_repaint();
                }
                Ok(())
            };
            if let Err(e) = run() {
                let _ = tx.send(Msg::FilterError {
                    epoch,
                    job: stop,
                    error: e.to_string(),
                });
                ctx.request_repaint();
            }
        });
    cancel
}

impl LogView {
    pub fn open(path: &Path, ctx: &egui::Context) -> std::io::Result<Self> {
        let mut file = open_regular(path)?;
        let meta = file.metadata()?;
        let mut head = Vec::new();
        (&mut file).take(64 * 1024).read_to_end(&mut head)?;
        let encoding = logfile::detect(&head);
        let (tx, rx) = channel();
        let mut v = Self {
            drawn: None,
            zoom_at: None,
            path: path.to_owned(),
            file,
            file_stale: false,
            index: LineIndex::default(),
            len: meta.len(),
            epoch: 0,
            tx,
            rx,
            indexing: None,
            filter: None,
            query: String::new(),
            regex: false,
            follow: false,
            bad_pattern: false,
            jump: None,
            error: None,
            encoding,
            last_poll: Instant::now(),
            ctx: ctx.clone(),
        };
        v.indexing = Some(spawn_index(
            v.path.clone(),
            0,
            0,
            v.encoding,
            v.tx.clone(),
            ctx.clone(),
        ));
        Ok(v)
    }

    fn cancel_all(&mut self) {
        if let Some(c) = self.indexing.take() {
            c.store(true, Ordering::Relaxed);
        }
        if let Some(c) = self.filter.as_mut().and_then(|f| f.running.take()) {
            c.store(true, Ordering::Relaxed);
        }
    }

    /// Where the last frame drew the rows.
    pub fn surface(&self) -> Option<Surface> {
        self.drawn.map(|d| d.0)
    }

    /// The font size changes this frame: keep the row at `pos` there.
    pub fn zoom_at(&mut self, pos: Pos2) {
        self.zoom_at = Some(pos);
    }

    /// The scroll offset that draws what was under the pointer of a zoom
    /// there again, at the new row height and digit width.
    pub fn take_zoom(&mut self, row_h: f32, char_w: f32) -> Option<Vec2> {
        let pos = self.zoom_at.take()?;
        let (surface, offset, old_h, old_w) = self.drawn?;
        let at = pos - surface.rect.min;
        let y = (offset.y + at.y) / old_h * row_h - at.y;
        let x = (offset.x + at.x) * (char_w / old_w) - at.x;
        let end = self.rows() as f32 * row_h - surface.rect.height();
        let x = if offset.x > 0.0 { x.max(0.0) } else { 0.0 };
        Some(Vec2::new(x, y.min(end).max(0.0)))
    }

    /// Note where this frame drew the rows.
    pub fn note_drawn(&mut self, surface: Surface, offset: Vec2, row_h: f32, char_w: f32) {
        self.drawn = Some((surface, offset, row_h, char_w));
    }

    pub fn line_count(&self) -> usize {
        self.index.line_count()
    }

    /// Whether the first indexing pass has finished.
    pub fn indexed(&self) -> bool {
        self.indexing.is_none()
    }

    /// Whether the filter has gone through the whole indexed file.
    pub fn filter_finished(&self) -> bool {
        self.filter
            .as_ref()
            .is_some_and(|f| f.running.is_none() && f.scanned.1 && f.scanned.0 == self.index.end())
    }

    /// Indexing progress 0..=100 while the first pass runs.
    pub fn progress(&self) -> Option<u8> {
        (self.indexing.is_some() && self.len > 0)
            .then(|| (self.index.end().min(self.len) * 100 / self.len) as u8)
    }

    /// Matching lines so far and whether the filter is still running.
    pub fn matches(&self) -> Option<(usize, bool)> {
        self.filter
            .as_ref()
            .map(|f| (f.lines.len(), f.running.is_some()))
    }

    /// Start over: the file shrank or was replaced.
    fn reset(&mut self) {
        self.cancel_all();
        self.epoch += 1;
        self.index = LineIndex::default();
        match open_regular(&self.path) {
            Ok(f) => {
                self.file = f;
                self.file_stale = false;
            }
            Err(_) => self.file_stale = true,
        }
        if let Some(f) = &mut self.filter {
            f.lines.clear();
            f.done = 0;
            f.scanned = (0, false);
        }
        self.indexing = Some(spawn_index(
            self.path.clone(),
            0,
            self.epoch,
            self.encoding,
            self.tx.clone(),
            self.ctx.clone(),
        ));
    }

    /// Apply a new filter text (empty clears it).
    pub fn set_query(&mut self) {
        if let Some(c) = self.filter.take().and_then(|f| f.running) {
            c.store(true, Ordering::Relaxed);
        }
        self.bad_pattern = false;
        if self.query.is_empty() {
            return;
        }
        let q = Query {
            pattern: self.query.clone(),
            regex: self.regex,
            case_sensitive: false,
            whole_word: false,
        };
        match q.compile() {
            Ok(Some(matcher)) => {
                self.filter = Some(Filter {
                    matcher,
                    lines: Vec::new(),
                    done: 0,
                    scanned: (0, false),
                    running: None,
                    failed: false,
                });
            }
            Ok(None) => {}
            Err(_) => self.bad_pattern = true,
        }
    }

    /// Process worker messages, watch the file, and keep the filter up to
    /// date with the indexed part.
    pub fn tick(&mut self) {
        while let Ok(msg) = self.rx.try_recv() {
            match msg {
                Msg::Index {
                    epoch,
                    starts,
                    end,
                    done,
                } if epoch == self.epoch => {
                    if end >= self.index.end() {
                        self.index.append(&starts, end);
                    }
                    self.len = self.len.max(end);
                    if done {
                        self.indexing = None;
                    }
                }
                Msg::Filter {
                    epoch,
                    lines,
                    done_bytes,
                    finished,
                } if epoch == self.epoch => {
                    if let Some(f) = &mut self.filter {
                        for l in lines {
                            // The partial last line may be reported twice.
                            if f.lines.last() != Some(&l) {
                                f.lines.push(l);
                            }
                        }
                        f.done = done_bytes;
                        if finished {
                            f.running = None;
                        }
                    }
                }
                Msg::IndexError {
                    epoch,
                    job,
                    error,
                    special,
                } if epoch == self.epoch
                    && self.indexing.as_ref().is_some_and(|c| Arc::ptr_eq(c, &job)) =>
                {
                    self.indexing = None;
                    self.file_stale |= special;
                    self.error = Some(error);
                }
                Msg::FilterError { epoch, job, error } if epoch == self.epoch => {
                    if let Some(f) = &mut self.filter
                        && f.running.as_ref().is_some_and(|c| Arc::ptr_eq(c, &job))
                    {
                        f.running = None;
                        f.scanned = (0, false);
                        f.failed = true;
                        self.error = Some(error);
                    }
                }
                _ => {}
            }
        }
        if self.last_poll.elapsed() >= POLL {
            self.last_poll = Instant::now();
            if let Ok(meta) = std::fs::metadata(&self.path) {
                if meta.is_file() {
                    let replaced = self.file_stale
                        || self
                            .file
                            .metadata()
                            .is_ok_and(|opened| !same_file(&opened, &meta));
                    // While the new file cannot be read, the lines of the
                    // old one stay.
                    if replaced && open_regular(&self.path).is_ok() {
                        self.reset();
                    }
                } else {
                    self.file_stale = true;
                }
                if meta.is_file()
                    && !self.file_stale
                    && let Some(f) = &mut self.filter
                {
                    f.failed = false;
                }
                let len = meta.len();
                if len < self.index.end() {
                    self.reset();
                } else if len > self.index.end() && self.indexing.is_none() {
                    self.indexing = Some(spawn_index(
                        self.path.clone(),
                        self.index.end(),
                        self.epoch,
                        self.encoding,
                        self.tx.clone(),
                        self.ctx.clone(),
                    ));
                }
                self.len = len;
            } else {
                self.file_stale = true;
            }
        }
        let indexed = self.index.end();
        let complete = self.indexing.is_none();
        if let Some(f) = &mut self.filter
            && f.running.is_none()
            && !f.failed
            && (indexed > f.scanned.0 || (complete && !f.scanned.1))
            && let Some(first_line) = self.index.line_at(f.done)
        {
            f.scanned = (indexed, complete);
            f.running = Some(spawn_filter(
                self.path.clone(),
                f.done,
                first_line,
                indexed - f.done,
                complete,
                self.encoding,
                f.matcher.clone(),
                self.epoch,
                self.tx.clone(),
                self.ctx.clone(),
            ));
        }
        if self.indexing.is_some() || self.filter.as_ref().is_some_and(|f| f.running.is_some()) {
            self.ctx.request_repaint_after(Duration::from_millis(100));
        } else {
            self.ctx.request_repaint_after(POLL);
        }
    }

    /// Rows shown: all lines, or only matching lines when filtering.
    pub fn rows(&self) -> usize {
        match &self.filter {
            Some(f) => f.lines.len(),
            None => self.index.line_count(),
        }
    }

    /// The display row of document line `line` (with a filter: the first
    /// matching line at or after it).
    pub fn row_of_line(&self, line: usize) -> usize {
        match &self.filter {
            Some(f) => f.lines.partition_point(|&l| l < line),
            None => line,
        }
    }

    /// (line number, text, cut) for display rows.
    pub fn row_lines(&mut self, rows: std::ops::Range<usize>) -> Vec<(usize, String, bool)> {
        let lines: Vec<usize> = match &self.filter {
            Some(f) => f.lines.get(rows).map(<[usize]>::to_vec).unwrap_or_default(),
            None => rows.collect(),
        };
        let mut out = Vec::with_capacity(lines.len());
        for l in lines {
            match logfile::read_lines(
                &mut self.file,
                &self.index,
                l..l + 1,
                MAX_LINE,
                self.encoding,
            ) {
                Ok(mut v) if !v.is_empty() => {
                    let (text, cut) = v.remove(0);
                    out.push((l, text, cut));
                }
                Ok(_) => {}
                Err(e) => {
                    self.error = Some(e.to_string());
                    break;
                }
            }
        }
        out
    }
}

#[cfg(all(test, unix))]
mod special_file_tests {
    use super::*;
    use std::sync::mpsc;

    fn make_fifo(path: &Path) {
        assert!(
            std::process::Command::new("/usr/bin/mkfifo")
                .arg(path)
                .status()
                .expect("run mkfifo")
                .success()
        );
    }

    fn wait_for(view: &mut LogView, ready: impl Fn(&LogView) -> bool) {
        let deadline = Instant::now() + Duration::from_secs(5);
        while Instant::now() < deadline {
            view.tick();
            if ready(view) {
                return;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        panic!("log worker did not reach the expected state");
    }

    #[test]
    fn open_refuses_fifo_promptly_and_opens_regular_file() {
        let dir = tempfile::tempdir().unwrap();
        let fifo = dir.path().join("pipe");
        make_fifo(&fifo);
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let result = LogView::open(&fifo, &egui::Context::default())
                .err()
                .map(|e| e.kind());
            let _ = tx.send(result);
        });
        assert_eq!(
            rx.recv_timeout(Duration::from_secs(5))
                .expect("LogView::open waited on a FIFO"),
            Some(std::io::ErrorKind::InvalidInput)
        );

        let regular = dir.path().join("app.log");
        std::fs::write(&regular, b"first\nsecond\n").unwrap();
        let mut view = LogView::open(&regular, &egui::Context::default()).unwrap();
        assert_eq!(view.len, 13);
        view.file.rewind().unwrap();
        let mut bytes = Vec::new();
        view.file.read_to_end(&mut bytes).unwrap();
        assert_eq!(bytes, b"first\nsecond\n");
    }

    /// A log that cannot be read any more keeps the lines already shown
    /// (review of #1112).
    #[test]
    fn an_unreadable_log_keeps_its_lines() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("app.log");
        std::fs::write(&path, b"first\nsecond\n").unwrap();
        let mut view = LogView::open(&path, &egui::Context::default()).unwrap();
        wait_for(&mut view, |v| v.indexed() && v.line_count() == 2);

        let mut log = std::fs::OpenOptions::new()
            .append(true)
            .open(&path)
            .unwrap();
        std::io::Write::write_all(&mut log, b"third\n").unwrap();
        let mode = |m| std::fs::set_permissions(&path, PermissionsExt::from_mode(m)).unwrap();
        mode(0o000);
        if File::open(&path).is_ok() {
            return; // root reads everything
        }
        view.last_poll = Instant::now() - POLL;
        wait_for(&mut view, |v| v.error.is_some());
        for _ in 0..3 {
            view.last_poll = Instant::now() - POLL;
            view.tick();
            std::thread::sleep(Duration::from_millis(20));
            view.tick();
        }
        assert_eq!(view.row_lines(0..2)[1].1, "second");

        mode(0o644);
        view.last_poll = Instant::now() - POLL;
        wait_for(&mut view, |v| v.indexed() && v.line_count() == 3);
        assert_eq!(view.row_lines(0..3)[2].1, "third");
    }

    #[test]
    fn longer_replacement_reindexes_lines_and_filter() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("app.log");
        std::fs::write(&path, b"a\nb\n").unwrap();
        let mut view = LogView::open(&path, &egui::Context::default()).unwrap();
        wait_for(&mut view, |v| v.indexed() && v.line_count() == 2);
        view.query = "z".into();
        view.set_query();
        wait_for(&mut view, LogView::filter_finished);
        assert_eq!(view.matches(), Some((0, false)));

        let replacement = dir.path().join("replacement");
        std::fs::write(&replacement, b"abcdef\nz\n").unwrap();
        std::fs::rename(replacement, &path).unwrap();
        view.last_poll = Instant::now() - POLL;
        wait_for(&mut view, |v| {
            v.indexed() && v.line_count() == 2 && v.filter_finished()
        });
        assert_eq!(view.row_lines(0..1)[0].1, "z");
        view.query.clear();
        view.set_query();
        assert_eq!(view.row_lines(0..2)[0].1, "abcdef");
        assert_eq!(view.row_lines(0..2)[1].1, "z");
    }

    #[test]
    fn indexing_recovers_after_regular_file_becomes_fifo_then_regular_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("app.log");
        std::fs::write(&path, b"first\nsecond\n").unwrap();
        let mut view = LogView::open(&path, &egui::Context::default()).unwrap();
        wait_for(&mut view, |v| v.indexed() && v.line_count() == 2);

        std::fs::remove_file(&path).unwrap();
        make_fifo(&path);
        view.last_poll = Instant::now() - POLL;
        wait_for(&mut view, |v| {
            v.indexed() && v.line_count() == 0 && v.error.is_some()
        });
        assert!(view.progress().is_none());

        std::fs::remove_file(&path).unwrap();
        std::fs::write(&path, b"restored\nthird\n").unwrap();
        wait_for(&mut view, |v| {
            v.indexed() && v.line_count() == 2 && v.index.end() == 15
        });
        assert_eq!(view.row_lines(0..2)[0].1, "restored");
    }

    #[test]
    fn indexing_reopens_empty_file_after_fifo_replacement() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("app.log");
        std::fs::write(&path, b"").unwrap();
        let mut view = LogView::open(&path, &egui::Context::default()).unwrap();
        wait_for(&mut view, |v| v.indexed() && v.index.end() == 0);

        std::fs::remove_file(&path).unwrap();
        make_fifo(&path);
        view.last_poll = Instant::now() - POLL;
        view.tick();
        assert!(view.file_stale);

        std::fs::remove_file(&path).unwrap();
        std::fs::write(&path, b"restored\n").unwrap();
        view.last_poll = Instant::now() - POLL;
        wait_for(&mut view, |v| v.indexed() && v.index.end() == 9);
        assert_eq!(view.row_lines(0..1)[0].1, "restored");
    }

    #[test]
    fn indexing_reopens_empty_file_when_worker_finishes_before_poll() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("app.log");
        std::fs::write(&path, b"").unwrap();
        let mut view = LogView::open(&path, &egui::Context::default()).unwrap();
        wait_for(&mut view, |v| v.indexed() && v.index.end() == 0);

        std::fs::remove_file(&path).unwrap();
        make_fifo(&path);
        std::fs::remove_file(&path).unwrap();
        std::fs::write(&path, b"restored\n").unwrap();
        view.indexing = Some(spawn_index(
            path.clone(),
            0,
            view.epoch,
            view.encoding,
            view.tx.clone(),
            view.ctx.clone(),
        ));
        let worker_msg = view
            .rx
            .recv_timeout(Duration::from_secs(5))
            .expect("index worker did not read the restored file");
        assert!(matches!(
            worker_msg,
            Msg::Index {
                end: 9,
                done: true,
                ..
            }
        ));
        view.tx.send(worker_msg).unwrap();
        view.last_poll = Instant::now() - POLL;
        wait_for(&mut view, |v| v.indexed() && v.index.end() == 9);
        assert_eq!(view.index.end(), 9);
        assert_eq!(view.row_lines(0..1)[0].1, "restored");
    }

    #[test]
    fn index_error_reopens_equal_length_restoration_before_next_poll() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("app.log");
        std::fs::write(&path, b"old\n").unwrap();
        let mut view = LogView::open(&path, &egui::Context::default()).unwrap();
        wait_for(&mut view, |v| v.indexed() && v.line_count() == 1);

        std::fs::remove_file(&path).unwrap();
        make_fifo(&path);
        view.indexing = Some(spawn_index(
            path.clone(),
            view.index.end(),
            view.epoch,
            view.encoding,
            view.tx.clone(),
            view.ctx.clone(),
        ));
        let worker_msg = view
            .rx
            .recv_timeout(Duration::from_secs(5))
            .expect("index worker did not reject the FIFO");
        assert!(matches!(worker_msg, Msg::IndexError { .. }));
        std::fs::remove_file(&path).unwrap();
        std::fs::write(&path, b"new\n").unwrap();
        view.tx.send(worker_msg).unwrap();
        view.last_poll = Instant::now();
        view.tick();
        assert!(view.file_stale);

        view.last_poll = Instant::now() - POLL;
        wait_for(&mut view, |v| v.indexed() && !v.file_stale);
        assert_eq!(view.index.end(), 4);
        assert_eq!(view.row_lines(0..1)[0].1, "new");
    }

    #[test]
    fn filtering_recovers_after_regular_file_becomes_fifo_then_regular_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("app.log");
        std::fs::write(&path, b"match one\nother\n").unwrap();
        let mut view = LogView::open(&path, &egui::Context::default()).unwrap();
        wait_for(&mut view, |v| v.indexed() && v.line_count() == 2);

        std::fs::remove_file(&path).unwrap();
        make_fifo(&path);
        view.query = "match".into();
        view.set_query();
        view.last_poll = Instant::now();
        view.tick();
        wait_for(&mut view, |v| {
            v.matches() == Some((0, false)) && v.error.is_some()
        });
        assert!(!view.filter_finished());

        view.last_poll = Instant::now() - POLL;
        view.tick();
        std::fs::remove_file(&path).unwrap();
        std::fs::write(&path, b"other\nmatch again\n").unwrap();
        wait_for(&mut view, |v| {
            v.filter_finished() && v.matches() == Some((1, false))
        });
        assert_eq!(view.row_lines(0..1)[0].1, "match again");
    }
}
