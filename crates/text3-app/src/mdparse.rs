//! Markdown parsing off the UI thread (#435). The UI thread hands a
//! document snapshot tagged with its revision to a worker thread, which
//! parses it and sends the blocks back, then wakes the UI. Bursts of edits
//! collapse: of the snapshots waiting for a tab only the newest is parsed,
//! and tabs are served in the order they asked. Every finished parse is
//! sent, so under sustained typing the preview still moves on, a parse
//! behind; the UI ignores results older than what it shows.
//!
//! The worker also makes the layout's [`Digest`] of the blocks (with their
//! screen reader text while accessibility is on), and frees the models
//! the UI replaced: both cost the UI thread milliseconds at 1–2 MiB. For
//! the outline alone it sends only the headings, so no blocks are kept
//! for a document nobody previews.
//!
//! After an edit it parses only the blocks around it again, from the
//! text and blocks of the tab's model the UI still shows, and takes the
//! rest of the blocks and their digest from that model (#765): a whole
//! 2 MiB document took some 35 ms to parse, so the preview showed an
//! edit that much later.
//!
//! The thread starts with the first request, so nothing of this runs on
//! the first frame or for documents that never need it. Should it die (a
//! parser panic), [`MdParser::poll`] says so and the caller parses in
//! place again.

use std::collections::{HashMap, VecDeque};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};
use std::sync::{Arc, Weak};
use std::thread;

use text3_app::workspace::TabId;
use text3_core::Revision;
use text3_markdown::Block;

use crate::preview::{Digest, digest, digest_after};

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
    /// Only the headings are wanted.
    outline: bool,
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
    pub content: Content,
}

#[derive(Debug)]
pub enum Content {
    /// The blocks, for the preview.
    Model {
        blocks: Arc<Vec<Block>>,
        digest: Arc<Digest>,
    },
    /// The headings (level, title, 1-based line), for the outline.
    Outline(Vec<(u8, String, usize)>),
}

pub struct MdParser {
    tx: Sender<Msg>,
    rx: Receiver<Parsed>,
    /// Models come with their blocks' screen reader text.
    spoken: Arc<AtomicBool>,
}

impl MdParser {
    /// Start the worker; `wake` is called on the worker thread after each
    /// result is sent and when the thread ends (it asks the UI for a
    /// frame). `None` when no thread can be started: the caller parses in
    /// place.
    pub fn start(wake: impl Fn() + Send + 'static) -> Option<Self> {
        Self::spawn(wake, text3_markdown::parse, true)
    }

    /// [`Self::start`] with another parser, which parses every text whole
    /// (tests).
    #[cfg(test)]
    pub(crate) fn start_with(
        wake: impl Fn() + Send + 'static,
        parse: fn(&str) -> Vec<Block>,
    ) -> Option<Self> {
        Self::spawn(wake, parse, false)
    }

    /// Start the worker; with `again`, an edit's text is parsed only
    /// around the edit when it can be.
    fn spawn(
        wake: impl Fn() + Send + 'static,
        parse: fn(&str) -> Vec<Block>,
        again: bool,
    ) -> Option<Self> {
        let (tx, jobs) = channel::<Msg>();
        let (out, rx) = channel();
        let spoken = Arc::new(AtomicBool::new(false));
        let speak = spoken.clone();
        let spawned = thread::Builder::new()
            .name("text3-markdown".into())
            .spawn(move || {
                // Also when a parse panics, so the UI sees the loss.
                let _wake = OnDrop(&wake);
                run(&jobs, &out, &wake, parse, again.then(HashMap::new), &speak);
            });
        match spawned {
            Ok(_) => Some(Self { tx, rx, spoken }),
            Err(e) => {
                eprintln!("text3: background Markdown parsing unavailable: {e}");
                None
            }
        }
    }

    /// Queue tab `tab`'s text at `revision` for parsing, for its blocks or
    /// with `outline` its headings only. False when the worker is gone.
    #[must_use]
    pub fn submit(&self, tab: TabId, revision: Revision, rope: ropey::Rope, outline: bool) -> bool {
        self.tx
            .send(Msg::Parse(Job {
                tab,
                revision,
                rope,
                outline,
            }))
            .is_ok()
    }

    /// Whether the models parsed from now on come with the screen reader
    /// text of their blocks (accessibility is on, #443).
    pub fn speak(&self, on: bool) {
        self.spoken.store(on, Ordering::Relaxed);
    }

    /// Free `model` on the worker thread (freeing tens of thousands of
    /// blocks takes milliseconds); in place when the worker is gone.
    pub fn retire(&self, model: impl Send + 'static) {
        let _ = self.tx.send(Msg::Retire(Box::new(model)));
    }

    /// Results that arrived since the last call, oldest first; `None` once
    /// the worker is gone and everything it sent has been taken.
    pub fn poll(&self) -> Option<Vec<Parsed>> {
        let mut got = Vec::new();
        loop {
            match self.rx.try_recv() {
                Ok(p) => got.push(p),
                Err(TryRecvError::Empty) => return Some(got),
                Err(TryRecvError::Disconnected) if got.is_empty() => return None,
                Err(TryRecvError::Disconnected) => return Some(got),
            }
        }
    }
}

/// Calls the function when dropped.
struct OnDrop<'a>(&'a dyn Fn());

impl Drop for OnDrop<'_> {
    fn drop(&mut self) {
        (self.0)();
    }
}

/// Jobs waiting: the newest per tab and kind (a model, or the outline's
/// headings alone; one does not replace the other), in the order they
/// first asked.
#[derive(Default)]
struct Pending {
    order: VecDeque<(TabId, bool)>,
    jobs: HashMap<(TabId, bool), Job>,
}

impl Pending {
    fn take(&mut self, msg: Msg) {
        match msg {
            Msg::Parse(j) => {
                let key = (j.tab, j.outline);
                if !self.jobs.contains_key(&key) {
                    self.order.push_back(key);
                }
                self.jobs.insert(key, j);
            }
            Msg::Retire(model) => drop(model),
        }
    }

    /// Take every queued message; false when the UI side is gone.
    fn drain(&mut self, jobs: &Receiver<Msg>) -> bool {
        loop {
            match jobs.try_recv() {
                Ok(m) => self.take(m),
                Err(TryRecvError::Empty) => return true,
                Err(TryRecvError::Disconnected) => return false,
            }
        }
    }

    fn next(&mut self) -> Option<Job> {
        let key = self.order.pop_front()?;
        self.jobs.remove(&key)
    }
}

/// The last model made for a tab: the text it was parsed from (sharing
/// its pieces with the editor's) and, while the UI keeps the model, its
/// blocks and their digest, for parsing the next edit only around it.
struct Last {
    rope: ropey::Rope,
    blocks: Weak<Vec<Block>>,
    digest: Weak<Digest>,
}

impl Last {
    /// The blocks of `text` and their digest, made from this model's by
    /// parsing only around the edit; with the blocks parsed. `None` when
    /// the UI dropped the model or the whole text must be parsed.
    fn update(&self, text: &str, spoken: bool) -> Option<(Vec<Block>, Digest, Vec<Block>)> {
        let blocks = self.blocks.upgrade()?;
        let splice = text3_markdown::reparse(&text3_core::rope_text(&self.rope), &blocks, text)?;
        let new = splice.apply(&blocks);
        let digest = match self.digest.upgrade() {
            Some(old) => digest_after(&old, &splice, &new, spoken),
            None => digest(&new, spoken),
        };
        Some((new, digest, splice.blocks))
    }
}

fn run(
    jobs: &Receiver<Msg>,
    out: &Sender<Parsed>,
    wake: &dyn Fn(),
    parse: fn(&str) -> Vec<Block>,
    mut last: Option<HashMap<TabId, Last>>,
    spoken: &AtomicBool,
) {
    let mut pending = Pending::default();
    loop {
        if pending.order.is_empty() {
            match jobs.recv() {
                Ok(m) => pending.take(m),
                Err(_) => return,
            }
        }
        // The UI side is gone when the channel is. A closed tab's model
        // is retired here, so the forgetting below drops its text too.
        if !pending.drain(jobs) {
            return;
        }
        // Forget the texts of models the UI dropped (closed tabs too).
        if let Some(last) = &mut last {
            last.retain(|_, l| l.blocks.strong_count() > 0);
        }
        let Some(job) = pending.next() else {
            continue;
        };
        let text = text3_core::rope_text(&job.rope);
        // The blocks whose code grammars to prepare: those parsed.
        let (content, parsed) = if job.outline {
            drop(job.rope);
            (
                Content::Outline(text3_markdown::outline(&parse(&text))),
                None,
            )
        } else {
            let speak = spoken.load(Ordering::Relaxed);
            let (blocks, digest, parsed) = last
                .as_ref()
                .and_then(|l| l.get(&job.tab)?.update(&text, speak))
                .unwrap_or_else(|| {
                    let blocks = parse(&text);
                    let digest = digest(&blocks, speak);
                    (blocks, digest, Vec::new())
                });
            let (blocks, digest) = (Arc::new(blocks), Arc::new(digest));
            let parsed = if parsed.is_empty() {
                blocks.clone()
            } else {
                Arc::new(parsed)
            };
            if let Some(last) = &mut last {
                let model = Last {
                    rope: job.rope,
                    blocks: Arc::downgrade(&blocks),
                    digest: Arc::downgrade(&digest),
                };
                last.insert(job.tab, model);
            }
            (Content::Model { blocks, digest }, Some(parsed))
        };
        drop(text);
        let result = Parsed {
            tab: job.tab,
            revision: job.revision,
            content,
        };
        if out.send(result).is_err() {
            return;
        }
        wake();
        // Then the code blocks' grammars, compiled on the grammar thread
        // (once per language and process, #573), so the preview colours
        // them soon; it draws them in the text colour until then.
        if let Some(blocks) = parsed {
            text3_language::prepare(&crate::preview::code_langs(&blocks));
        }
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
            let got = p.poll().expect("worker alive");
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
        assert!(p.submit(3, Revision(7), "# Title\n\ntext\n".into(), false));
        let got = wait(&p);
        assert_eq!(got.len(), 1);
        assert_eq!((got[0].tab, got[0].revision), (3, Revision(7)));
        assert!(matches!(&got[0].content, Content::Model { blocks, .. } if blocks.len() == 2));
        assert_eq!(woken.load(Ordering::Relaxed), 1);
        assert!(p.submit(3, Revision(8), "# Title\n\ntext\n".into(), true));
        let got = wait(&p);
        assert!(
            matches!(&got[0].content, Content::Outline(o) if o == &[(1, "Title".to_owned(), 1)])
        );
        assert_eq!(woken.load(Ordering::Relaxed), 2);
    }

    /// A model's code blocks' grammars, and those their injections name
    /// (HTML: JavaScript and CSS), are compiled on the grammar thread once
    /// the model is sent, without a highlighter asking (#573). Checked
    /// through `compiled` only; another test in this binary compiling Zig
    /// or HTML first would let it pass without the worker, never fail it.
    #[test]
    fn model_code_grammars_are_compiled_after_the_model() {
        let p = MdParser::start(|| {}).unwrap();
        let md = "# Code\n\n> - ```zig\n>   const x: u8 = 1;\n>   ```\n\n```html\n<p>x</p>\n```\n";
        assert!(p.submit(1, Revision(1), md.into(), false));
        wait(&p);
        let start = Instant::now();
        while !(text3_language::compiled(text3_language::Lang::Zig)
            && text3_language::compiled(text3_language::Lang::Html))
        {
            assert!(start.elapsed() < Duration::from_secs(30), "not compiled");
            thread::sleep(Duration::from_millis(5));
        }
        for l in [text3_language::Lang::JavaScript, text3_language::Lang::Css] {
            assert!(text3_language::compiled(l), "{l:?} not compiled");
        }
    }

    /// While accessibility is on, models come with their blocks' screen
    /// reader text, made here instead of on the UI thread (#443).
    #[test]
    fn models_come_with_screen_reader_text_while_asked() {
        let p = MdParser::start(|| {}).unwrap();
        let spoken = |p: &MdParser, rev| {
            assert!(p.submit(1, Revision(rev), "# Title\n\ntext\n".into(), false));
            match &wait(p)[0].content {
                Content::Model { digest, .. } => digest.spoken().map(str::to_owned),
                Content::Outline(_) => panic!("no model"),
            }
        };
        assert_eq!(spoken(&p, 1), None);
        p.speak(true);
        assert_eq!(spoken(&p, 2).as_deref(), Some("Title\ntext"));
        p.speak(false);
        assert_eq!(spoken(&p, 3), None);
    }

    fn wait_for(p: &MdParser, mut done: impl FnMut(&[Parsed]) -> bool) -> Vec<Parsed> {
        let mut seen = Vec::new();
        while !done(&seen) {
            seen.extend(wait(p));
        }
        seen
    }

    /// A tab's outline job and model job are both answered: one does not
    /// replace the other while they wait (the outline panel and a first
    /// preview ask for the same tab at once, #387).
    #[test]
    fn outline_and_model_jobs_of_a_tab_both_run() {
        let p = MdParser::start(|| {}).unwrap();
        let big = "# Head\n\ntext\n\n".repeat(50_000);
        // Keeps the worker busy while the next two wait.
        assert!(p.submit(9, Revision(1), big.as_str().into(), false));
        assert!(p.submit(1, Revision(5), "# A\n".into(), true));
        assert!(p.submit(1, Revision(5), "# A\n".into(), false));
        let seen = wait_for(&p, |s| s.iter().filter(|r| r.tab == 1).count() == 2);
        let kinds: Vec<bool> = seen
            .iter()
            .filter(|r| r.tab == 1)
            .map(|r| matches!(r.content, Content::Outline(_)))
            .collect();
        assert_eq!(kinds, [true, false]);
    }

    /// Every finished parse is sent, in increasing revision order per tab,
    /// ending with the newest; bursts collapse to fewer parses; tabs are
    /// served in the order they first asked, so one tab's typing cannot
    /// starve another.
    #[test]
    fn newest_submission_wins_and_tabs_take_turns() {
        let p = MdParser::start(|| {}).unwrap();
        let big = "# Head\n\nSome *text* and a [link](x).\n\n".repeat(20_000);
        assert!(p.submit(1, Revision(1), big.as_str().into(), false));
        assert!(p.submit(2, Revision(100), "# Two\n".into(), false));
        for r in 2..=20 {
            assert!(p.submit(
                1,
                Revision(r),
                format!("{big}# Last {r}\n").as_str().into(),
                false
            ));
        }
        assert!(p.submit(3, Revision(200), "# Three\n".into(), false));
        let seen = wait_for(&p, |s| {
            [(1, 20), (2, 100), (3, 200)]
                .iter()
                .all(|&(t, r)| s.iter().any(|p| p.tab == t && p.revision.0 == r))
        });
        let revs = |tab| -> Vec<u64> {
            seen.iter()
                .filter(|p| p.tab == tab)
                .map(|p| p.revision.0)
                .collect()
        };
        let one = revs(1);
        assert!(one.windows(2).all(|w| w[0] < w[1]), "{one:?}");
        assert!(one.len() < 20, "bursts collapse: {one:?}");
        // Tab 2 asked before tab 1's later snapshots and tab 3 after them:
        // 2 is served before 1's newest, 3 after it.
        let at = |tab, rev| {
            seen.iter()
                .position(|p| p.tab == tab && p.revision.0 == rev)
                .unwrap()
        };
        assert!(at(2, 100) < at(1, 20));
        assert!(at(1, 20) < at(3, 200));
        thread::sleep(Duration::from_millis(50));
        assert_eq!(
            p.poll().map(|v| v.len()),
            Some(0),
            "nothing after the newest"
        );
    }

    /// A finished parse is sent even when a newer snapshot came in while
    /// it ran, so sustained typing still moves the preview on.
    #[test]
    fn results_are_sent_while_newer_snapshots_wait() {
        let p = MdParser::start(|| {}).unwrap();
        let big = "# Head\n\nSome *text* and a [link](x).\n\n".repeat(20_000);
        assert!(p.submit(1, Revision(1), big.as_str().into(), false));
        // Keep a newer snapshot waiting until two results are in.
        let mut r = 1;
        let mut got = Vec::new();
        let start = Instant::now();
        while got.len() < 2 {
            r += 1;
            assert!(p.submit(1, Revision(r), big.as_str().into(), false));
            got.extend(p.poll().unwrap());
            assert!(start.elapsed() < Duration::from_secs(20), "starved");
            thread::sleep(Duration::from_millis(5));
        }
    }

    /// A worker that dies (a parser panic) wakes the UI and is reported
    /// gone, so the caller can parse in place.
    #[test]
    fn a_dead_worker_is_reported() {
        let woken = Arc::new(AtomicUsize::new(0));
        let w = woken.clone();
        let p = MdParser::start_with(
            move || {
                w.fetch_add(1, Ordering::Relaxed);
            },
            |_| panic!("parser bug (expected by the test)"),
        )
        .unwrap();
        let _ = p.submit(1, Revision(1), "x".into(), false);
        let start = Instant::now();
        while p.poll().is_some() {
            assert!(start.elapsed() < Duration::from_secs(10), "still alive");
            thread::sleep(Duration::from_millis(2));
        }
        assert_eq!(woken.load(Ordering::Relaxed), 1);
        assert!(!p.submit(1, Revision(2), "x".into(), false));
    }

    fn model(p: &MdParser) -> (Arc<Vec<Block>>, Arc<Digest>) {
        match wait(p).pop().map(|r| r.content) {
            Some(Content::Model { blocks, digest }) => (blocks, digest),
            other => panic!("no model: {other:?}"),
        }
    }

    /// After an edit the worker parses only around it: the blocks equal
    /// a whole parse, and those after the edit are the model's own,
    /// moved by the lines the edit added (#765). With the model dropped
    /// by the UI the text is parsed whole again.
    #[test]
    fn an_edit_is_parsed_only_around_it() {
        let p = MdParser::start(|| {}).unwrap();
        let text: String = (0..200)
            .map(|i| format!("## Part {i}\n\nSome [text](https://x.org/{i}) here.\n\n"))
            .collect();
        assert!(p.submit(1, Revision(1), text.as_str().into(), false));
        let (old, old_digest) = model(&p);
        let at = text.find("Some [text](https://x.org/100)").unwrap();
        let edited = format!("{}New line.\n\n{}", &text[..at], &text[at..]);
        assert!(p.submit(1, Revision(2), edited.as_str().into(), false));
        let (new, digest) = model(&p);
        assert_eq!(*new, text3_markdown::parse(&edited));
        let full = crate::preview::digest(&new, false);
        assert!(digest.same_as(&full));
        assert!(Arc::ptr_eq(&old[399].kind, &new[400].kind), "parsed again");
        assert_eq!(new[400].line, old[399].line + 2);
        // The UI drops its model: the next text is parsed whole.
        drop((old, old_digest, new, digest));
        assert!(p.submit(1, Revision(3), text.as_str().into(), false));
        let (again, _) = model(&p);
        assert_eq!(*again, text3_markdown::parse(&text));
    }
}
