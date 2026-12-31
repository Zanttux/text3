//! Recipes in the app (#956, design #927): finding the recipe files, and
//! running one off the UI thread. Nothing here runs at start-up: the
//! folders are read when the palette or Tools › Recipes first needs them,
//! and a run is a thread that only exists while it works. No UI.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};
use std::time::{Duration, Instant};

use text3_tools::recipe::{self, Recipe, RecipeError, RunError};

use crate::editor::LineContext;

/// File name ending of a recipe.
pub const SUFFIX: &str = ".t3recipe.json";
/// Most recipe files read from one folder.
pub const MAX_FILES: usize = 200;
/// Whole document or more than this many bytes of input: the result is
/// shown in the preview panel before it is applied.
pub const PREVIEW_BYTES: usize = 1024 * 1024;
/// A run shows progress and Cancel only after this long (UX rule 8).
pub const PROGRESS_AFTER: Duration = Duration::from_millis(300);
/// Longest name in the palette and menu; longer ones elide in the middle.
pub const NAME_SHOWN: usize = 40;

/// A folder of recipes. `label` is the package name for a read-only
/// package folder (extension data packages, #942), `None` for the user's.
#[derive(Debug, Clone)]
pub struct Source {
    pub label: Option<String>,
    pub dir: PathBuf,
}

/// The user's folder under the config directory. The hook for package
/// recipes: the shell passes this and, once packages exist, their
/// `recipes/` folders as further [`Source`]s to [`list`].
pub fn user_dir(config_dir: &Path) -> PathBuf {
    config_dir.join("recipes")
}

/// A recipe built into the program (#1028). Nothing about it is read,
/// parsed or written until the recipe list or the copy command needs it.
#[derive(Debug, Clone, Copy)]
pub struct Example {
    /// File name (without [`SUFFIX`]) of a copy in the user's folder.
    pub slug: &'static str,
    /// Message id of its name.
    pub name_id: &'static str,
    /// The steps as they are written in the recipe file.
    steps: &'static [&'static str],
}

/// The built-in examples, in the order they are listed.
pub const EXAMPLES: &[Example] = &[
    Example {
        slug: "tidy-lines",
        name_id: "recipe-example-tidy-lines",
        steps: &[r#"{ "id": "lines.trim_trailing" }"#],
    },
    Example {
        slug: "unique-sorted-lines",
        name_id: "recipe-example-unique-sorted",
        steps: &[
            r#"{ "id": "lines.trim_trailing" }"#,
            r#"{ "id": "lines.sort" }"#,
            r#"{ "id": "lines.unique" }"#,
        ],
    },
    Example {
        slug: "base64-to-json",
        name_id: "recipe-example-base64-json",
        steps: &[
            r#"{ "id": "convert.base64_decode" }"#,
            r#"{ "id": "json.format", "args": { "indent": 2 } }"#,
        ],
    },
    Example {
        slug: "json-for-url",
        name_id: "recipe-example-json-url",
        steps: &[
            r#"{ "id": "json.minify" }"#,
            r#"{ "id": "convert.url_encode" }"#,
        ],
    },
    Example {
        slug: "spaces-and-lf",
        name_id: "recipe-example-spaces-lf",
        steps: &[
            r#"{ "id": "indent.convert", "args": { "to": "spaces", "indent": 4, "tab": 4 } }"#,
            r#"{ "id": "lines.convert_newlines", "args": { "to": "lf" } }"#,
        ],
    },
];

impl Example {
    /// The recipe file for this example under `name`.
    pub fn file_text(&self, name: &str) -> String {
        format!(
            "{{\n  \"version\": {},\n  \"name\": {},\n  \"steps\": [\n    {}\n  ]\n}}\n",
            recipe::VERSION,
            text3_tools::json::encode_string(name),
            self.steps.join(",\n    ")
        )
    }

    /// The list entry for this example under `name`.
    pub fn entry(&self, name: &str) -> Entry {
        let mut e = entry(PathBuf::new(), None, parse_text(&self.file_text(name)));
        e.example = true;
        e
    }

    /// Write a copy into `dir` (made when missing) as `slug`, `slug-2`…
    /// An existing file is never touched.
    ///
    /// # Errors
    ///
    /// The I/O error, or `AlreadyExists` when [`MAX_FILES`] names are taken.
    pub fn copy_to(&self, dir: &Path, name: &str) -> std::io::Result<PathBuf> {
        use std::io::Write;
        std::fs::create_dir_all(dir)?;
        for n in 1..=MAX_FILES {
            let path = dir.join(match n {
                1 => format!("{}{SUFFIX}", self.slug),
                _ => format!("{}-{n}{SUFFIX}", self.slug),
            });
            let mut file = match std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&path)
            {
                Ok(f) => f,
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e),
            };
            if let Err(e) = file.write_all(self.file_text(name).as_bytes()) {
                // Ours, made a moment ago: do not leave a broken recipe.
                drop(file);
                let _ = std::fs::remove_file(&path);
                return Err(e);
            }
            return Ok(path);
        }
        Err(std::io::ErrorKind::AlreadyExists.into())
    }
}

/// One recipe file found by [`list`], or a built-in example.
#[derive(Debug, Clone)]
pub struct Entry {
    pub path: PathBuf,
    /// The recipe's name, or the file name when the file is not valid.
    pub name: String,
    pub label: Option<String>,
    /// A built-in [`Example`]: the shell marks its name as one.
    pub example: bool,
    pub recipe: Result<Recipe, RecipeError>,
}

impl Entry {
    /// "Name", or "Name (package)" when it comes from a package.
    pub fn display(&self) -> String {
        match &self.label {
            Some(p) => format!("{} ({p})", self.name),
            None => self.name.clone(),
        }
    }

    /// [`Self::display`] with a long name cut: the package always shows
    /// whole, so a name cannot pass for another package's.
    pub fn short(&self) -> String {
        let name = elide(&self.name);
        match &self.label {
            Some(p) => format!("{name} ({p})"),
            None => name,
        }
    }
}

/// Read the recipe files of `sources` (sorted by name, user folder first
/// where names are equal). Files that are not regular files, are too large
/// or do not parse are listed with their error, so choosing one says why
/// it did not run. Reads every file, so call it only when it is needed.
pub fn list(sources: &[Source]) -> Vec<Entry> {
    let mut out = Vec::new();
    for src in sources {
        let Ok(dir) = std::fs::read_dir(&src.dir) else {
            continue;
        };
        let mut files: Vec<PathBuf> = dir
            .filter_map(Result::ok)
            .map(|e| e.path())
            .filter(|p| {
                p.file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n.ends_with(SUFFIX) && n.len() > SUFFIX.len())
            })
            .collect();
        files.sort();
        files.truncate(MAX_FILES);
        for path in files {
            let recipe = read(&path);
            out.push(entry(path, src.label.clone(), recipe));
        }
    }
    sort(&mut out);
    out
}

/// Read and validate one file, never more than the size limit.
pub(crate) fn read(path: &Path) -> Result<Recipe, RecipeError> {
    parse_bytes(&read_bytes(path)?)
}

/// The recipe in the bytes of a file.
pub(crate) fn parse_bytes(bytes: &[u8]) -> Result<Recipe, RecipeError> {
    parse_text(std::str::from_utf8(bytes).map_err(|_| RecipeError::Malformed)?)
}

/// One file's bytes, never more than the size limit.
pub(crate) fn read_bytes(path: &Path) -> Result<Vec<u8>, RecipeError> {
    use std::io::Read;
    // A FIFO or device must never be opened: that can block for ever.
    if !std::fs::metadata(path).is_ok_and(|m| m.is_file()) {
        return Err(RecipeError::Malformed);
    }
    let mut options = std::fs::OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NONBLOCK);
    }
    let file = options.open(path).map_err(|_| RecipeError::Malformed)?;
    if !file.metadata().is_ok_and(|m| m.is_file()) {
        return Err(RecipeError::Malformed);
    }
    let mut bytes = Vec::new();
    file.take(recipe::MAX_FILE_BYTES as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| RecipeError::Malformed)?;
    if bytes.len() > recipe::MAX_FILE_BYTES {
        return Err(RecipeError::TooLarge);
    }
    Ok(bytes)
}

fn parse_text(text: &str) -> Result<Recipe, RecipeError> {
    recipe::parse(text.strip_prefix('\u{feff}').unwrap_or(text))
}

/// The entry for a recipe file of an extension package (#942), from its
/// text: the package loader has read it under its own rules.
pub fn package_entry(path: PathBuf, package: &str, text: &str) -> Entry {
    entry(path, Some(package.to_owned()), parse_text(text))
}

fn entry(path: PathBuf, label: Option<String>, recipe: Result<Recipe, RecipeError>) -> Entry {
    let stem = path
        .file_name()
        .and_then(|n| n.to_str())
        .map(|n| n.trim_end_matches(SUFFIX).to_owned())
        .unwrap_or_default();
    let name = clean_label(&recipe.as_ref().map_or(stem, |r| r.name.clone()));
    Entry {
        path,
        name: if name.is_empty() { "?".into() } else { name },
        label,
        example: false,
        recipe,
    }
}

/// By name; the user's own before a package's of the same name.
pub fn sort(entries: &mut [Entry]) {
    entries.sort_by_cached_key(|e| (e.name.to_lowercase(), e.label.is_some()));
}

/// Longest label kept by [`clean_label`], in characters.
pub const LABEL_MAX: usize = 80;

/// `s` as safe status and menu text: control, bidirectional and invisible
/// characters dropped, white space collapsed to single spaces, at most
/// [`LABEL_MAX`] characters. A recipe name, file name or step id is user
/// data and must not reorder or hide what the notice says.
pub fn clean_label(s: &str) -> String {
    clean_label_within(s, LABEL_MAX)
}

/// [`clean_label`] for text that may be longer: at most `max` characters.
pub fn clean_label_within(s: &str, max: usize) -> String {
    let mut out = String::new();
    let mut gap = false;
    for c in s.chars() {
        if c.is_whitespace() {
            gap = !out.is_empty();
            continue;
        }
        if c.is_control() || hidden(c) {
            continue;
        }
        if gap {
            out.push(' ');
            gap = false;
        }
        out.push(c);
    }
    if out.chars().count() > max {
        out = out.chars().take(max - 1).collect::<String>() + "…";
    }
    out
}

/// Bidirectional controls, joiners, fillers, soft hyphen, tags, BOM.
fn hidden(c: char) -> bool {
    matches!(
        c,
        '\u{00AD}'
            | '\u{061C}'
            | '\u{115F}'
            | '\u{1160}'
            | '\u{180E}'
            | '\u{200B}'..='\u{200F}'
            | '\u{202A}'..='\u{202E}'
            | '\u{2060}'..='\u{2069}'
            | '\u{3164}'
            | '\u{FEFF}'
            | '\u{FFA0}'
            | '\u{E0000}'..='\u{E007F}'
    )
}

/// `name` cut to [`NAME_SHOWN`] characters with … in the middle.
pub fn elide(name: &str) -> String {
    elide_to(name, NAME_SHOWN)
}

/// `name` cut to `max` characters with … in the middle.
pub fn elide_to(name: &str, max: usize) -> String {
    let n = name.chars().count();
    if n <= max {
        return name.to_owned();
    }
    let keep = max - 1;
    let head = keep - keep / 2;
    let tail = keep / 2;
    let a: String = name.chars().take(head).collect();
    let b: String = name.chars().skip(n - tail).collect();
    format!("{a}…{b}")
}

/// Whether a run's result goes through the preview panel first: the whole
/// document, or more than [`PREVIEW_BYTES`] of input. A small selection is
/// applied directly, since undo is one step.
pub fn needs_preview(whole: bool, input_bytes: usize) -> bool {
    whole || input_bytes > PREVIEW_BYTES
}

/// What a finished run hands back.
#[derive(Debug, PartialEq, Eq)]
pub struct Done {
    pub after: Vec<String>,
    /// For the preview panel, made by the worker (empty without preview).
    pub lines: Vec<(usize, String, String)>,
}

/// Why a run has no result.
#[derive(Debug, PartialEq, Eq)]
pub enum Failure {
    Run(RunError),
    /// The worker thread died or could not start.
    Crashed,
}

/// A recipe running on its own thread.
#[derive(Debug)]
pub struct Job {
    started: Instant,
    cancel: Arc<AtomicBool>,
    rx: Receiver<Result<Done, Failure>>,
    pub steps: usize,
}

impl Job {
    /// Run `recipe` on each non-empty text of `inputs`; empty ones stay
    /// empty. `lines` is the rest of the document's line endings. With `preview_lines` the worker also works out that many
    /// changed lines. Nothing is shared with the document.
    pub fn start(
        recipe: Recipe,
        inputs: Vec<String>,
        lines: LineContext,
        preview_lines: Option<usize>,
    ) -> Job {
        Self::spawn(
            recipe,
            inputs,
            lines,
            preview_lines,
            Arc::new(AtomicBool::new(false)),
        )
    }

    fn spawn(
        recipe: Recipe,
        inputs: Vec<String>,
        context: LineContext,
        preview_lines: Option<usize>,
        cancel: Arc<AtomicBool>,
    ) -> Job {
        let flag = cancel.clone();
        let (tx, rx) = channel();
        let steps = recipe.steps.len();
        // A panic drops the sender: the receiver then reports a crash.
        let _ = std::thread::Builder::new()
            .name("text3-recipe".into())
            .spawn(move || {
                let stop = || flag.load(Ordering::Relaxed);
                let newline = |texts: &[String]| context.newline(texts);
                let out = recipe::run(&recipe, &inputs, &newline, &stop);
                let done = out.map_err(Failure::Run).map(|after| {
                    let lines = match preview_lines {
                        Some(max) if after != inputs => {
                            changed_lines(&inputs.join("\n"), &after.join("\n"), max)
                        }
                        _ => Vec::new(),
                    };
                    Done { after, lines }
                });
                let _ = tx.send(done);
            });
        Job {
            started: Instant::now(),
            cancel,
            rx,
            steps,
        }
    }

    /// Ask the run to stop; its result is then `Run(Cancelled)`.
    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::Relaxed);
    }

    /// Progress and Cancel are shown from this moment on.
    pub fn show_progress(&self) -> bool {
        self.started.elapsed() >= PROGRESS_AFTER
    }

    /// The result, once there is one. After [`Self::cancel`] it is never a
    /// text, even if the worker finished just before the click.
    pub fn poll(&self) -> Option<Result<Done, Failure>> {
        match self.rx.try_recv() {
            Ok(Ok(_)) if self.cancel.load(Ordering::Relaxed) => {
                Some(Err(Failure::Run(RunError::Cancelled)))
            }
            Ok(r) => Some(r),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => Some(Err(if self.cancel.load(Ordering::Relaxed) {
                Failure::Run(RunError::Cancelled)
            } else {
                Failure::Crashed
            })),
        }
    }
}

/// The recipe files read on a background thread.
#[derive(Debug)]
pub struct Listing {
    rx: Receiver<Vec<Entry>>,
}

impl Listing {
    /// Start reading `sources`; the UI thread never touches the folder.
    pub fn start(sources: Vec<Source>) -> Listing {
        let (tx, listing) = Listing::channel();
        let spawned = std::thread::Builder::new()
            .name("text3-recipes".into())
            .spawn({
                let tx = tx.clone();
                move || {
                    let _ = tx.send(list(&sources));
                }
            });
        if spawned.is_err() {
            let _ = tx.send(Vec::new());
        }
        listing
    }

    /// A listing that is ready when its sender sends it: [`Self::start`]'s
    /// own half, and how a test holds the loading state.
    pub fn channel() -> (Sender<Vec<Entry>>, Listing) {
        let (tx, rx) = channel();
        (tx, Listing { rx })
    }

    /// The list once it is read (an empty one if the reader died).
    pub fn poll(&self) -> Option<Vec<Entry>> {
        match self.rx.try_recv() {
            Ok(v) => Some(v),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => Some(Vec::new()),
        }
    }
}

/// Lines (0-based) of `before` that `after` changes, with both texts, for
/// the preview panel: the first `max`. Compared line by line by position;
/// when the line counts differ the rest counts as changed.
pub fn changed_lines(before: &str, after: &str, max: usize) -> Vec<(usize, String, String)> {
    let a: Vec<&str> = before.split('\n').collect();
    let b: Vec<&str> = after.split('\n').collect();
    let mut out = Vec::new();
    for i in 0..a.len().max(b.len()) {
        let (x, y) = (a.get(i).copied(), b.get(i).copied());
        if x != y {
            out.push((
                i,
                x.unwrap_or_default().trim_end_matches('\r').to_owned(),
                y.unwrap_or_default().trim_end_matches('\r').to_owned(),
            ));
            if out.len() == max {
                break;
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const B64: &str = r#"{"version":1,"name":"Decode","steps":[{"id":"convert.base64_decode"}]}"#;

    fn dir_with(files: &[(&str, &str)]) -> tempfile::TempDir {
        let d = tempfile::tempdir().unwrap();
        for (n, c) in files {
            std::fs::write(d.path().join(n), c).unwrap();
        }
        d
    }

    fn source(d: &tempfile::TempDir, label: Option<&str>) -> Source {
        Source {
            label: label.map(str::to_owned),
            dir: d.path().to_owned(),
        }
    }

    #[test]
    fn lists_valid_and_invalid_files_sorted() {
        let d = dir_with(&[
            ("b.t3recipe.json", B64),
            ("a.t3recipe.json", "{nope"),
            ("notes.txt", "x"),
            (".t3recipe.json", B64),
        ]);
        let l = list(&[source(&d, None)]);
        let names: Vec<_> = l.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(names, ["a", "Decode"]);
        assert!(l[0].recipe.is_err() && l[1].recipe.is_ok());
    }

    /// Every example parses, and turns its input into the expected text.
    #[test]
    fn examples_turn_input_into_output() {
        let cases = [
            ("tidy-lines", "b  \na\t\nb\n", "b\na\nb\n"),
            ("unique-sorted-lines", "b  \na\nb\n", "a\nb\n"),
            (
                "base64-to-json",
                "eyJhIjoxLCJiIjpbdHJ1ZV19",
                "{\n  \"a\": 1,\n  \"b\": [\n    true\n  ]\n}",
            ),
            (
                "json-for-url",
                "{\n  \"q\": \"a b\"\n}",
                "%7B%22q%22%3A%22a%20b%22%7D",
            ),
            ("spaces-and-lf", "if x:\r\n\ty\r\n", "if x:\n    y\n"),
        ];
        assert_eq!(cases.len(), EXAMPLES.len());
        for (ex, (slug, input, output)) in EXAMPLES.iter().zip(cases) {
            assert_eq!(ex.slug, slug);
            let e = ex.entry("Name");
            assert!(e.example);
            let recipe = e.recipe.unwrap_or_else(|x| panic!("{slug}: {x:?}"));
            assert_eq!(
                recipe::run(&recipe, &[input.to_owned()], &|_| "\n", &|| false).unwrap(),
                [output],
                "{slug}"
            );
        }
    }

    #[test]
    fn copying_an_example_never_overwrites() {
        let d = tempfile::tempdir().unwrap();
        let dir = d.path().join("recipes");
        let first = EXAMPLES[0].copy_to(&dir, "Say \"hi\"").unwrap();
        std::fs::write(&first, "mine").unwrap();
        let second = EXAMPLES[0].copy_to(&dir, "Say \"hi\"").unwrap();
        let third = EXAMPLES[0].copy_to(&dir, "Say \"hi\"").unwrap();
        assert_eq!(std::fs::read_to_string(&first).unwrap(), "mine");
        assert!(second.ends_with("tidy-lines-2.t3recipe.json"));
        assert!(third.ends_with("tidy-lines-3.t3recipe.json"));
        let parsed = read(&second).unwrap();
        assert_eq!(parsed.name, "Say \"hi\"");
        assert_eq!(Ok(parsed), EXAMPLES[0].entry("Say \"hi\"").recipe);
    }

    #[test]
    fn missing_folder_is_empty() {
        let l = list(&[Source {
            label: None,
            dir: PathBuf::from("/definitely/not/here"),
        }]);
        assert!(l.is_empty());
    }

    #[test]
    fn package_clash_shows_the_package() {
        let u = dir_with(&[("x.t3recipe.json", B64)]);
        let p = dir_with(&[("x.t3recipe.json", B64)]);
        let l = list(&[source(&u, None), source(&p, Some("Tools Pack"))]);
        assert_eq!(l.len(), 2);
        assert_eq!(l[0].display(), "Decode");
        assert_eq!(l[1].display(), "Decode (Tools Pack)");
    }

    #[test]
    fn oversized_file_is_listed_as_too_large() {
        let big = format!("{B64}{}", " ".repeat(recipe::MAX_FILE_BYTES));
        let d = dir_with(&[("big.t3recipe.json", &big)]);
        let l = list(&[source(&d, None)]);
        assert_eq!(l[0].recipe, Err(RecipeError::TooLarge));
    }

    #[test]
    fn long_names_elide_in_the_middle() {
        assert_eq!(elide("short"), "short");
        let e = elide(
            &"a".repeat(30)
                .chars()
                .chain("b".repeat(30).chars())
                .collect::<String>(),
        );
        assert_eq!(e.chars().count(), NAME_SHOWN);
        assert!(e.starts_with('a') && e.ends_with('b') && e.contains('…'));
    }

    #[test]
    fn preview_rule() {
        assert!(needs_preview(true, 3));
        assert!(!needs_preview(false, PREVIEW_BYTES));
        assert!(needs_preview(false, PREVIEW_BYTES + 1));
    }

    fn wait(job: &Job) -> Result<Done, Failure> {
        for _ in 0..2000 {
            if let Some(r) = job.poll() {
                return r;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        panic!("job did not finish");
    }

    #[test]
    fn job_runs_each_selection_and_keeps_empty_ones() {
        let r = recipe::parse(B64).unwrap();
        let job = Job::start(
            r,
            vec!["Zm9v".into(), String::new(), "YmFy".into()],
            LineContext::default(),
            Some(10),
        );
        let d = wait(&job).unwrap();
        assert_eq!(d.after, ["foo", "", "bar"]);
        assert_eq!(d.lines.len(), 2, "preview lines come from the worker");
    }

    #[test]
    fn one_failing_selection_fails_the_whole_run() {
        let r = recipe::parse(B64).unwrap();
        let job = Job::start(
            r,
            vec!["Zm9v".into(), "!!".into()],
            LineContext::default(),
            None,
        );
        assert!(matches!(
            wait(&job),
            Err(Failure::Run(RunError::Step { step: 1, .. }))
        ));
    }

    #[test]
    fn cancelled_run_gives_no_text() {
        let r = recipe::parse(B64).unwrap();
        let job = Job::spawn(
            r,
            vec!["Zm9v".into(); 50],
            LineContext::default(),
            None,
            Arc::new(AtomicBool::new(true)),
        );
        assert_eq!(wait(&job), Err(Failure::Run(RunError::Cancelled)));
    }

    #[test]
    fn cancel_wins_over_a_result_that_is_already_waiting() {
        let (tx, rx) = channel::<Result<Done, Failure>>();
        tx.send(Ok(Done {
            after: vec!["foo".into()],
            lines: Vec::new(),
        }))
        .unwrap();
        let job = Job {
            started: Instant::now(),
            cancel: Arc::new(AtomicBool::new(false)),
            rx,
            steps: 1,
        };
        job.cancel();
        assert_eq!(job.poll(), Some(Err(Failure::Run(RunError::Cancelled))));
    }

    #[test]
    fn a_dead_worker_is_a_crash_not_a_cancel() {
        let (tx, rx) = channel::<Result<Done, Failure>>();
        drop(tx);
        let job = Job {
            started: Instant::now(),
            cancel: Arc::new(AtomicBool::new(false)),
            rx,
            steps: 1,
        };
        assert_eq!(job.poll(), Some(Err(Failure::Crashed)));
        job.cancel();
        assert_eq!(job.poll(), Some(Err(Failure::Run(RunError::Cancelled))));
    }

    #[test]
    fn labels_lose_bidi_controls_and_newlines() {
        assert_eq!(clean_label("a\u{202E}b\nc\t d\u{200B}"), "ab c d");
        assert_eq!(clean_label("\u{202E}\n"), "");
        let long = clean_label(&"x".repeat(500));
        assert_eq!(long.chars().count(), LABEL_MAX);
        assert!(long.ends_with('…'));
    }

    #[test]
    fn listed_names_are_clean() {
        let d = dir_with(&[(
            "x.t3recipe.json",
            "{\"version\":1,\"name\":\"Ev\\u202Eil\\nname\",\"steps\":[{\"id\":\"text.upper_case\"}]}",
        )]);
        assert_eq!(list(&[source(&d, None)])[0].name, "Evil name");
    }

    #[cfg(unix)]
    #[test]
    fn a_fifo_is_listed_as_invalid_without_blocking() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("pipe.t3recipe.json");
        let made = std::process::Command::new("mkfifo").arg(&p).status();
        if !made.is_ok_and(|s| s.success()) {
            return; // no mkfifo here
        }
        let l = list(&[source(&d, None)]);
        assert_eq!(l.len(), 1);
        assert!(l[0].recipe.is_err());
    }

    #[test]
    fn the_listing_runs_in_the_background() {
        let d = dir_with(&[("a.t3recipe.json", B64)]);
        let l = Listing::start(vec![source(&d, None)]);
        for _ in 0..2000 {
            if let Some(v) = l.poll() {
                assert_eq!(v.len(), 1);
                return;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        panic!("listing did not finish");
    }

    #[test]
    fn changed_lines_reports_positions() {
        let c = changed_lines("a\nb\nc", "a\nB\nc\nd", 10);
        assert_eq!(
            c,
            [(1, "b".into(), "B".into()), (3, String::new(), "d".into())]
        );
        assert_eq!(changed_lines("a\nb", "A\nB", 1).len(), 1);
    }
}
