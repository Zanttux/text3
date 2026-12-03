//! Markdown parsing off the UI thread (#435). The UI thread hands a
//! document snapshot tagged with its revision to a worker thread, which
//! parses it and sends the blocks back, then wakes the UI. Bursts of edits
//! collapse: of the snapshots waiting for a tab only the newest is parsed,
//! and a result superseded while it was parsed is dropped, not sent. The
//! UI keeps showing its last model until a newer one arrives and ignores
//! results older than what it shows.
//!
//! The worker also makes the layout's [`Digest`] of the blocks, and drops
//! the models the UI replaced: both cost the UI thread milliseconds at
//! 1–2 MiB.
//!
//! The thread starts with the first request, so nothing of this runs on
//! the first frame or for documents that never need it.

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};
use std::thread;

use text3_app::workspace::TabId;
use text3_core::Revision;
use text3_markdown::Block;

use crate::preview::{Digest, digest};

/// Documents at least this large are parsed again on the worker after an
/// edit; smaller ones parse on the UI thread within a millisecond or two,
/// so their preview follows the very keystroke.
pub const BACKGROUND_FROM: usize = 64 * 1024;

#[derive(Debug)]
struct Job {
    tab: TabId,
    revision: Revision,
    /// Converted to a string on the worker thread.
    rope: ropey::Rope,
}

enum Msg {
    Parse(Job),
    /// A model the UI no longer shows, to be freed here.
    Retire(Box<dyn Send>),
}

/// A parse result.
#[derive(Debug)]
pub struct Parsed {
    pub tab: TabId,
    pub revision: Revision,
    pub blocks: Arc<Vec<Block>>,
    pub digest: Arc<Digest>,
}

pub struct MdParser {
    tx: Sender<Msg>,
    rx: Receiver<Parsed>,
}

impl MdParser {
    /// Start the worker; `wake` is called on the worker thread after each
    /// result is sent (it asks the UI for a frame). `None` when no thread
    /// can be started: the caller parses in place.
    pub fn start(wake: impl Fn() + Send + 'static) -> Option<Self> {
        let (tx, jobs) = channel::<Msg>();
        let (out, rx) = channel();
        let spawned = thread::Builder::new()
            .name("text3-markdown".into())
            .spawn(move || run(&jobs, &out, &wake));
        match spawned {
            Ok(_) => Some(Self { tx, rx }),
            Err(e) => {
                eprintln!("text3: background Markdown parsing unavailable: {e}");
                None
            }
        }
    }

    /// Queue tab `tab`'s text at `revision` for parsing.
    pub fn submit(&self, tab: TabId, revision: Revision, rope: ropey::Rope) {
        let _ = self.tx.send(Msg::Parse(Job {
            tab,
            revision,
            rope,
        }));
    }

    /// Free `model` on the worker thread (freeing tens of thousands of
    /// blocks takes milliseconds).
    pub fn retire(&self, model: impl Send + 'static) {
        let _ = self.tx.send(Msg::Retire(Box::new(model)));
    }

    /// Results that arrived since the last call, oldest first.
    pub fn poll(&self) -> Vec<Parsed> {
        self.rx.try_iter().collect()
    }
}

/// Keep the newest job per tab; free retired models.
fn take(msg: Msg, pending: &mut HashMap<TabId, Job>) {
    match msg {
        Msg::Parse(j) => {
            pending.insert(j.tab, j);
        }
        Msg::Retire(model) => drop(model),
    }
}

/// Take every queued message.
fn drain(jobs: &Receiver<Msg>, pending: &mut HashMap<TabId, Job>) -> bool {
    loop {
        match jobs.try_recv() {
            Ok(m) => take(m, pending),
            Err(TryRecvError::Empty) => return true,
            Err(TryRecvError::Disconnected) => return false,
        }
    }
}

fn run(jobs: &Receiver<Msg>, out: &Sender<Parsed>, wake: &dyn Fn()) {
    let mut pending: HashMap<TabId, Job> = HashMap::new();
    loop {
        if pending.is_empty() {
            match jobs.recv() {
                Ok(m) => take(m, &mut pending),
                Err(_) => return,
            }
        }
        // The UI side is gone when the channel is (tab closes need no
        // message: their results are ignored).
        if !drain(jobs, &mut pending) {
            return;
        }
        let Some(&tab) = pending.keys().next() else {
            continue;
        };
        let Some(job) = pending.remove(&tab) else {
            continue;
        };
        let blocks = text3_markdown::parse(&job.rope.to_string());
        drop(job.rope);
        let digest = digest(&blocks);
        // A newer snapshot of the same tab came in meanwhile: this result
        // would be replaced at once, so it is not sent.
        if !drain(jobs, &mut pending) {
            return;
        }
        if pending.contains_key(&job.tab) {
            continue;
        }
        let parsed = Parsed {
            tab: job.tab,
            revision: job.revision,
            blocks: Arc::new(blocks),
            digest: Arc::new(digest),
        };
        if out.send(parsed).is_err() {
            return;
        }
        wake();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::{Duration, Instant};

    fn wait(p: &MdParser) -> Vec<Parsed> {
        let start = Instant::now();
        loop {
            let got = p.poll();
            if !got.is_empty() {
                return got;
            }
            assert!(start.elapsed() < Duration::from_secs(10), "no result");
            thread::sleep(Duration::from_millis(2));
        }
    }

    #[test]
    fn parses_in_the_background_and_wakes_the_ui() {
        let woken = Arc::new(AtomicUsize::new(0));
        let w = woken.clone();
        let p = MdParser::start(move || {
            w.fetch_add(1, Ordering::Relaxed);
        })
        .unwrap();
        p.submit(3, Revision(7), "# Title\n\ntext\n".into());
        let got = wait(&p);
        assert_eq!(got.len(), 1);
        assert_eq!((got[0].tab, got[0].revision), (3, Revision(7)));
        assert_eq!(got[0].blocks.len(), 2);
        assert_eq!(woken.load(Ordering::Relaxed), 1);
    }

    /// Of a burst of snapshots the newest is what comes back last, and an
    /// older one never follows it.
    #[test]
    fn newest_submission_wins() {
        let p = MdParser::start(|| {}).unwrap();
        let big = "# Head\n\nSome *text* and a [link](x).\n\n".repeat(20_000);
        p.submit(1, Revision(1), big.as_str().into());
        for r in 2..=20 {
            p.submit(1, Revision(r), format!("{big}# Last {r}\n").as_str().into());
        }
        let mut seen = Vec::new();
        loop {
            seen.extend(wait(&p).into_iter().map(|r| r.revision.0));
            if seen.last() == Some(&20) {
                break;
            }
        }
        assert!(seen.windows(2).all(|w| w[0] < w[1]), "{seen:?}");
        // Bursts collapse: far fewer parses than snapshots.
        assert!(seen.len() < 20, "{seen:?}");
        thread::sleep(Duration::from_millis(50));
        assert!(p.poll().is_empty(), "nothing after the newest");
    }
}
