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

/// Read `path`'s version in `HEAD`, decoded like the document. Blocks on
/// file reads: the shell calls it only for an explicit command.
pub fn committed(path: &Path, encoding: TextEncoding) -> Committed {
    let Some((repo, rel)) = Repo::discover(path) else {
        return Committed::None;
    };
    match repo.head() {
        Ok(Some(commit)) => read(&repo, &commit, &rel, encoding),
        _ => Committed::None,
    }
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
    /// Read `HEAD` again (after a save or when the window comes back):
    /// it may have moved.
    pub refresh: bool,
    /// A command waits for it: do not wait for typing to pause.
    pub now: bool,
}

/// A finished comparison.
#[derive(Debug)]
pub struct Done {
    pub tab: TabId,
    pub revision: Revision,
    pub outcome: Outcome,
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

    /// Queue a document; a newer one for the same tab replaces it.
    pub fn submit(&self, job: Job) {
        let _ = self.tx.send(job);
    }

    pub fn poll(&self) -> Vec<Done> {
        self.rx.try_iter().collect()
    }
}

/// A file's committed version as last read.
struct Base {
    commit: Option<ObjectId>,
    text: Result<Arc<str>, Outcome>,
}

/// The committed version of `job`'s file: read again only when `HEAD`
/// moved (or on the first look), else from `cache`.
fn base_of(job: &Job, cache: &mut HashMap<PathBuf, Base>) -> Result<Arc<str>, Outcome> {
    if !job.refresh
        && let Some(b) = cache.get(&job.path)
    {
        return b.text.clone();
    }
    let Some((repo, rel)) = Repo::discover(&job.path) else {
        cache.insert(
            job.path.clone(),
            Base {
                commit: None,
                text: Err(Outcome::None),
            },
        );
        return Err(Outcome::None);
    };
    let commit = repo.head().ok().flatten();
    if let Some(b) = cache.get(&job.path)
        && b.commit.is_some()
        && b.commit == commit
    {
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
    cache.insert(
        job.path.clone(),
        Base {
            commit,
            text: text.clone(),
        },
    );
    text
}

/// The marks for one document.
fn compare(job: &Job, cache: &mut HashMap<PathBuf, Base>) -> Outcome {
    let rope = &job.rope;
    if too_large(rope.len_bytes(), rope.len_lines()) {
        return Outcome::TooLarge;
    }
    match base_of(job, cache) {
        Ok(base) => Outcome::Marks(Arc::new(changes(&base, &rope.to_string()))),
        Err(o) => o,
    }
}

fn run(jobs: Receiver<Job>, out: Sender<Done>, wake: impl Fn()) {
    let mut pending: HashMap<TabId, Job> = HashMap::new();
    let mut cache: HashMap<PathBuf, Base> = HashMap::new();
    let add = |pending: &mut HashMap<TabId, Job>, mut job: Job| {
        if let Some(old) = pending.remove(&job.tab) {
            job.now |= old.now;
            job.refresh |= old.refresh;
            // Another file in the same tab (Save As): read it afresh.
            job.refresh |= old.path != job.path;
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
        // Files no tab asked about for a while are not kept: only the
        // ones in this batch and those asked about since start stay, up
        // to a few dozen.
        if cache.len() > 64 {
            cache.clear();
        }
        for job in batch {
            let outcome = compare(&job, &mut cache);
            let sent = out.send(Done {
                tab: job.tab,
                revision: job.revision,
                outcome,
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
            refresh: false,
            now,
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
