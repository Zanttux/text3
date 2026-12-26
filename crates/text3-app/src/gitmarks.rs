//! Change marks against the committed version (#466, ADR 0006): a
//! background thread finds the Git work tree a document's file is in,
//! reads the file's version in `HEAD` with Text³'s own read-only reader
//! ([`text3_io::git`]; the `git` program is never started) and diffs it
//! with the document once typing has paused for [`SETTLE_AFTER`].
//!
//! Nothing runs before the shell asks: no thread, no file-system call.
//! Outside a work tree, for untracked files or when `HEAD` cannot be read
//! the result is [`Outcome::None`] and nothing is shown.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::thread;

use text3_core::Revision;
use text3_io::TextEncoding;
use text3_io::git::{FileAt, ObjectId, Repo};
use text3_io::gitindex::{self, StageError};
use text3_tools::changes::{Change, changes};

pub use crate::syntax::SETTLE_AFTER;
use crate::workspace::TabId;

/// Documents larger than this get no marks (bytes).
pub const MAX_BYTES: usize = 2 << 20;
/// Documents with more lines than this get no marks.
pub const MAX_LINES: usize = 50_000;

/// Whether a document of `bytes` and `lines` is over the marks' limit.
pub fn too_large(bytes: usize, lines: usize) -> bool {
    bytes > MAX_BYTES || lines > MAX_LINES
}

/// The committed version of a file as text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Committed {
    /// Not in a work tree, untracked, no commit yet, or unreadable: the
    /// file has no committed version to show.
    None,
    /// The committed version is over [`MAX_BYTES`].
    TooLarge,
    Text(String),
}

fn read(repo: &Repo, commit: &ObjectId, rel: &[String], encoding: TextEncoding) -> Committed {
    match repo.file_at(commit, rel, MAX_BYTES) {
        Ok(FileAt::Blob(bytes)) => match text3_io::decode_as(&bytes, encoding) {
            Ok(text) => Committed::Text(text),
            Err(_) => Committed::None,
        },
        Ok(FileAt::TooLarge) => Committed::TooLarge,
        Ok(FileAt::Missing) | Err(_) => Committed::None,
    }
}

/// What a tab's marks are.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// No committed version (see [`Committed::None`]).
    None,
    /// The document or its committed version is over the limit.
    TooLarge,
    /// The changes since the commit, in line order (maybe none).
    Marks(Arc<Vec<Change>>),
}

/// A document to compare with its committed version.
#[derive(Debug)]
pub struct Job {
    pub tab: TabId,
    pub revision: Revision,
    pub path: PathBuf,
    pub encoding: TextEncoding,
    pub rope: ropey::Rope,
    /// The shell's `HEAD` generation: bumped after a save or when the
    /// window comes back (`HEAD` may have moved). A file whose committed
    /// version was looked up at an older generation is looked up again,
    /// whichever tab asks next.
    pub generation: u64,
    /// A command waits for it: do not wait for typing to pause.
    pub now: bool,
    /// Compare with Committed Version waits for the committed text, with
    /// its line breaks made this (the document's), if any.
    pub compare: Option<Option<&'static str>>,
}

/// A finished comparison.
#[derive(Debug)]
pub struct Done {
    pub tab: TabId,
    pub revision: Revision,
    pub outcome: Outcome,
    /// The committed text, for a job with [`Job::compare`].
    pub committed: Option<Committed>,
}

/// The background thread making marks.
#[derive(Debug)]
pub struct Worker {
    tx: Sender<Job>,
    rx: Receiver<Done>,
}

impl Worker {
    /// Start the thread; `wake` is called when results are ready.
    pub fn start(wake: impl Fn() + Send + 'static) -> Self {
        let (tx, jobs) = channel::<Job>();
        let (out, rx) = channel();
        let spawned = thread::Builder::new()
            .name("text3-changes".into())
            .spawn(move || run(jobs, out, wake));
        if let Err(e) = spawned {
            eprintln!("text3: change marks disabled: {e}");
        }
        Self { tx, rx }
    }

    /// A worker whose thread never started: every job is refused (what
    /// [`Worker::start`] gives when the system cannot make a thread).
    pub fn unavailable() -> Self {
        let (tx, _) = channel::<Job>();
        let (_, rx) = channel();
        Self { tx, rx }
    }

    /// Queue a document; a newer one for the same tab replaces it. False
    /// when there is no thread to read it (it could not start or has
    /// ended).
    pub fn submit(&self, job: Job) -> bool {
        self.tx.send(job).is_ok()
    }

    pub fn poll(&self) -> Vec<Done> {
        self.rx.try_iter().collect()
    }
}

/// What staging one change did (#929, ADR 0008).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StageResult {
    /// The change is now in the index.
    Staged,
    /// The index already holds this change.
    Already,
    /// The file has no entry in the index (or no work tree).
    NotCommitted,
    /// The file is not UTF-8 text (in the document or the index).
    Encoding,
    NoGit,
    Locked,
    Conflict,
    TooLarge,
    Failed(String),
}

impl From<StageError> for StageResult {
    fn from(e: StageError) -> Self {
        match e {
            StageError::NoGit => Self::NoGit,
            StageError::Locked => Self::Locked,
            StageError::Conflict => Self::Conflict,
            StageError::NotTracked => Self::NotCommitted,
            StageError::TooLarge => Self::TooLarge,
            StageError::Failed(r) => Self::Failed(r),
        }
    }
}

/// Write `change` (a change of `current` against `HEAD`) of the file at
/// `path` to the Git index, from the document's text, never touching the
/// file. Starts `git` (see [`gitindex`]): call from a worker thread.
pub fn stage(path: &Path, encoding: TextEncoding, current: &str, change: &Change) -> StageResult {
    if !matches!(encoding, TextEncoding::Utf8 | TextEncoding::Utf8Bom) {
        return StageResult::Encoding;
    }
    let Some((repo, rel)) = Repo::discover(path) else {
        return StageResult::NotCommitted;
    };
    let entry = match gitindex::read(&repo, &rel) {
        Ok(e) => e,
        Err(e) => return e.into(),
    };
    let Ok(index) = String::from_utf8(entry.bytes) else {
        return StageResult::Encoding;
    };
    let Some(text) = text3_tools::changes::staged_text(&index, current, change) else {
        return StageResult::Already;
    };
    match gitindex::write(&repo, &rel, &entry.mode, text.as_bytes()) {
        Ok(()) => StageResult::Staged,
        Err(e) => e.into(),
    }
}

/// [`stage`] on its own short-lived thread (the interface thread never
/// waits for Git); `wake` is called when the result is ready.
pub fn stage_in_background(
    path: PathBuf,
    encoding: TextEncoding,
    rope: ropey::Rope,
    change: Change,
    wake: impl FnOnce() + Send + 'static,
) -> Receiver<StageResult> {
    let (tx, rx) = channel();
    let spawned = thread::Builder::new()
        .name("text3-stage".into())
        .spawn(move || {
            let result = stage(&path, encoding, &rope.to_string(), &change);
            let _ = tx.send(result);
            wake();
        });
    if spawned.is_err() {
        let (tx, rx) = channel();
        let _ = tx.send(StageResult::Failed("no thread".into()));
        return rx;
    }
    rx
}

/// Committed versions kept on the worker (at most 2 MiB each).
const CACHE_MAX: usize = 8;

/// A file's committed version as last read.
struct Base {
    commit: Option<ObjectId>,
    text: Result<Arc<str>, Outcome>,
    /// The generation `HEAD` was last looked at in.
    generation: u64,
    /// When it was last used (for dropping the least recently used).
    used: u64,
}

/// The committed versions of the files asked about most recently.
#[derive(Default)]
struct Cache {
    files: HashMap<PathBuf, Base>,
    tick: u64,
}

impl Cache {
    fn put(&mut self, path: &Path, mut base: Base) {
        self.tick += 1;
        base.used = self.tick;
        if !self.files.contains_key(path) && self.files.len() >= CACHE_MAX {
            let oldest = self
                .files
                .iter()
                .min_by_key(|(_, b)| b.used)
                .map(|(p, _)| p.clone());
            if let Some(p) = oldest {
                self.files.remove(&p);
            }
        }
        self.files.insert(path.to_path_buf(), base);
    }
}

/// The committed version of `job`'s file: from `cache` when `HEAD` was
/// looked at in this generation; else `HEAD` is read again, and the file
/// only when the commit moved.
fn base_of(job: &Job, cache: &mut Cache) -> Result<Arc<str>, Outcome> {
    cache.tick += 1;
    let tick = cache.tick;
    if let Some(b) = cache.files.get_mut(&job.path)
        && b.generation >= job.generation
    {
        b.used = tick;
        return b.text.clone();
    }
    let Some((repo, rel)) = Repo::discover(&job.path) else {
        let base = Base {
            commit: None,
            text: Err(Outcome::None),
            generation: job.generation,
            used: 0,
        };
        cache.put(&job.path, base);
        return Err(Outcome::None);
    };
    let commit = repo.head().ok().flatten();
    if let Some(b) = cache.files.get_mut(&job.path)
        && b.commit.is_some()
        && b.commit == commit
    {
        b.generation = job.generation;
        b.used = tick;
        return b.text.clone();
    }
    let text = match &commit {
        None => Err(Outcome::None),
        Some(c) => match read(&repo, c, &rel, job.encoding) {
            Committed::Text(t) => Ok(Arc::from(t)),
            Committed::TooLarge => Err(Outcome::TooLarge),
            Committed::None => Err(Outcome::None),
        },
    };
    let base = Base {
        commit,
        text: text.clone(),
        generation: job.generation,
        used: 0,
    };
    cache.put(&job.path, base);
    text
}

/// The marks for one document, and its committed text when asked for.
fn compare(job: &Job, cache: &mut Cache) -> (Outcome, Option<Committed>) {
    let rope = &job.rope;
    if too_large(rope.len_bytes(), rope.len_lines()) {
        return (Outcome::TooLarge, job.compare.map(|_| Committed::TooLarge));
    }
    match base_of(job, cache) {
        Ok(base) => {
            let marks = Outcome::Marks(Arc::new(changes(&base, &rope.to_string())));
            let text = job.compare.map(|brk| {
                Committed::Text(match brk {
                    Some(b) => text3_tools::changes::with_line_breaks(&base, b),
                    None => base.to_string(),
                })
            });
            (marks, text)
        }
        Err(o) => {
            let text = job.compare.map(|_| match o {
                Outcome::TooLarge => Committed::TooLarge,
                _ => Committed::None,
            });
            (o, text)
        }
    }
}

fn run(jobs: Receiver<Job>, out: Sender<Done>, wake: impl Fn()) {
    let mut pending: HashMap<TabId, Job> = HashMap::new();
    let mut cache = Cache::default();
    let add = |pending: &mut HashMap<TabId, Job>, mut job: Job| {
        if let Some(old) = pending.remove(&job.tab) {
            job.now |= old.now;
            job.generation = job.generation.max(old.generation);
            job.compare = job.compare.or(old.compare);
        }
        pending.insert(job.tab, job);
    };
    loop {
        if pending.is_empty() {
            match jobs.recv() {
                Ok(j) => add(&mut pending, j),
                Err(_) => return,
            }
        }
        // Wait until typing pauses (at once when a command waits).
        loop {
            let wait = if pending.values().any(|j| j.now) {
                std::time::Duration::ZERO
            } else {
                SETTLE_AFTER
            };
            match jobs.recv_timeout(wait) {
                Ok(j) => add(&mut pending, j),
                Err(RecvTimeoutError::Timeout) => break,
                Err(RecvTimeoutError::Disconnected) => return,
            }
        }
        let mut batch: Vec<Job> = pending.drain().map(|(_, j)| j).collect();
        batch.sort_by_key(|j| !j.now);
        for job in batch {
            let (outcome, committed) = compare(&job, &mut cache);
            let sent = out.send(Done {
                tab: job.tab,
                revision: job.revision,
                outcome,
                committed,
            });
            if sent.is_err() {
                return;
            }
        }
        wake();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    fn job(tab: TabId, path: &Path, text: &str, now: bool) -> Job {
        Job {
            tab,
            revision: Revision(1),
            path: path.to_path_buf(),
            encoding: TextEncoding::Utf8,
            rope: ropey::Rope::from_str(text),
            generation: 0,
            now,
            compare: None,
        }
    }

    fn wait(w: &Worker) -> Vec<Done> {
        let until = Instant::now() + Duration::from_secs(5);
        loop {
            let got = w.poll();
            if !got.is_empty() || Instant::now() > until {
                return got;
            }
            thread::sleep(Duration::from_millis(5));
        }
    }

    /// The worker keeps the committed versions of at most `CACHE_MAX`
    /// files, dropping the least recently used.
    #[test]
    fn cache_keeps_the_most_recent_files() {
        let mut c = Cache::default();
        let base = || Base {
            commit: None,
            text: Err(Outcome::None),
            generation: 0,
            used: 0,
        };
        for i in 0..CACHE_MAX {
            c.put(Path::new(&format!("/f{i}")), base());
        }
        // f0 used again: f1 is now the oldest.
        c.tick += 1;
        if let Some(b) = c.files.get_mut(Path::new("/f0")) {
            b.used = c.tick;
        }
        c.put(Path::new("/new"), base());
        assert_eq!(c.files.len(), CACHE_MAX);
        assert!(c.files.contains_key(Path::new("/f0")));
        assert!(!c.files.contains_key(Path::new("/f1")));
    }

    /// Outside a repository the result is silent, and an over-limit
    /// document is never diffed.
    #[test]
    fn outside_a_repository_and_over_the_limit() {
        let dir = tempfile::tempdir().expect("temp dir");
        let p = dir.path().join("a.txt");
        std::fs::write(&p, "a\n").expect("write");
        let w = Worker::start(|| {});
        w.submit(job(1, &p, "a\nb\n", true));
        let got = wait(&w);
        assert_eq!(got.len(), 1);
        assert_eq!(got[0].outcome, Outcome::None);
        let big = "x\n".repeat(MAX_LINES + 1);
        w.submit(job(2, &p, &big, true));
        assert_eq!(wait(&w)[0].outcome, Outcome::TooLarge);
        assert!(too_large(MAX_BYTES + 1, 1) && !too_large(MAX_BYTES, MAX_LINES));
    }
}
