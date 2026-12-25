//! Recipes in the app (#956, design #927): finding the recipe files, and
//! running one off the UI thread. Nothing here runs at start-up: the
//! folders are read when the palette or Tools › Recipes first needs them,
//! and a run is a thread that only exists while it works. No UI.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::time::{Duration, Instant};

use text3_tools::recipe::{self, Recipe, RecipeError, RunError};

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

/// One recipe file found by [`list`].
#[derive(Debug, Clone)]
pub struct Entry {
    pub path: PathBuf,
    /// The recipe's name, or the file name when the file is not valid.
    pub name: String,
    pub label: Option<String>,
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
            let stem = path
                .file_name()
                .and_then(|n| n.to_str())
                .map(|n| n.trim_end_matches(SUFFIX).to_owned())
                .unwrap_or_default();
            let recipe = read(&path);
            let name = recipe.as_ref().map_or(stem, |r| r.name.clone());
            out.push(Entry {
                path,
                name,
                label: src.label.clone(),
                recipe,
            });
        }
    }
    out.sort_by_cached_key(|e| (e.name.to_lowercase(), e.label.is_some()));
    out
}

/// Read and validate one file, never more than the size limit.
fn read(path: &Path) -> Result<Recipe, RecipeError> {
    use std::io::Read;
    let file = std::fs::File::open(path).map_err(|_| RecipeError::Malformed)?;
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
    let text = std::str::from_utf8(&bytes).map_err(|_| RecipeError::Malformed)?;
    recipe::parse(text.strip_prefix('\u{feff}').unwrap_or(text))
}

/// `name` cut to [`NAME_SHOWN`] characters with … in the middle.
pub fn elide(name: &str) -> String {
    let n = name.chars().count();
    if n <= NAME_SHOWN {
        return name.to_owned();
    }
    let keep = NAME_SHOWN - 1;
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

/// A recipe running on its own thread.
#[derive(Debug)]
pub struct Job {
    started: Instant,
    cancel: Arc<AtomicBool>,
    rx: Receiver<Result<Vec<String>, RunError>>,
    pub steps: usize,
}

impl Job {
    /// Run `recipe` on each non-empty text of `inputs`; empty ones stay
    /// empty. Nothing is shared with the document.
    pub fn start(recipe: Recipe, inputs: Vec<String>) -> Job {
        Self::spawn(recipe, inputs, Arc::new(AtomicBool::new(false)))
    }

    fn spawn(recipe: Recipe, inputs: Vec<String>, cancel: Arc<AtomicBool>) -> Job {
        let flag = cancel.clone();
        let (tx, rx) = channel();
        let steps = recipe.steps.len();
        let spawned = std::thread::Builder::new()
            .name("text3-recipe".into())
            .spawn(move || {
                let stop = || flag.load(Ordering::Relaxed);
                let out: Result<Vec<String>, RunError> = inputs
                    .iter()
                    .map(|t| {
                        if t.is_empty() {
                            Ok(String::new())
                        } else {
                            recipe::run(&recipe, t, &stop)
                        }
                    })
                    .collect();
                let _ = tx.send(out);
            });
        // No thread: the run is reported as cancelled and nothing changes.
        let (cancel, rx) = if spawned.is_ok() {
            (cancel, rx)
        } else {
            let (tx, rx) = channel();
            let _ = tx.send(Err(RunError::Cancelled));
            (cancel, rx)
        };
        Job {
            started: Instant::now(),
            cancel,
            rx,
            steps,
        }
    }

    /// Ask the run to stop; its result is then [`RunError::Cancelled`].
    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::Relaxed);
    }

    /// Progress and Cancel are shown from this moment on.
    pub fn show_progress(&self) -> bool {
        self.started.elapsed() >= PROGRESS_AFTER
    }

    /// The result, once there is one.
    pub fn poll(&self) -> Option<Result<Vec<String>, RunError>> {
        match self.rx.try_recv() {
            Ok(r) => Some(r),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => Some(Err(RunError::Cancelled)),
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

    fn wait(job: &Job) -> Result<Vec<String>, RunError> {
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
        let job = Job::start(r, vec!["Zm9v".into(), String::new(), "YmFy".into()]);
        assert_eq!(wait(&job).unwrap(), ["foo", "", "bar"]);
    }

    #[test]
    fn one_failing_selection_fails_the_whole_run() {
        let r = recipe::parse(B64).unwrap();
        let job = Job::start(r, vec!["Zm9v".into(), "!!".into()]);
        assert!(matches!(wait(&job), Err(RunError::Step { step: 1, .. })));
    }

    #[test]
    fn cancelled_run_gives_no_text() {
        let r = recipe::parse(B64).unwrap();
        let job = Job::spawn(r, vec!["Zm9v".into(); 50], Arc::new(AtomicBool::new(true)));
        assert_eq!(wait(&job), Err(RunError::Cancelled));
    }

    #[test]
    fn cancel_after_start_is_honoured_or_finished() {
        let r = recipe::parse(B64).unwrap();
        let job = Job::start(r, vec!["Zm9v".into(); 50]);
        job.cancel();
        assert!(matches!(wait(&job), Err(RunError::Cancelled) | Ok(_)));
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
