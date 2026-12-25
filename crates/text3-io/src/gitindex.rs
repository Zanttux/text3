//! Staging one file's text in the Git index (#929, ADR 0008).
//!
//! The only code in Text³ that starts the `git` program, and only when the
//! user asks to stage a change. It finds a real `git` first ([`git_path`]:
//! on macOS never the `/usr/bin/git` stub, which opens the Command Line
//! Tools install dialog) and kills a command after ten seconds. Three plumbing commands do the work, each
//! given the work tree with `-C`, never started inside it and never given
//! a shell: `ls-files -s` (the file's index entry), `cat-file blob` (its
//! staged bytes), `hash-object -w` (write the new blob) and `update-index
//! --cacheinfo` (point the entry at it). The file in the work tree is
//! never read or written.
//!
//! A downloaded repository's own configuration is untrusted (ADR 0006), so
//! every call clears the environment, turns `core.fsmonitor` off on the
//! command line (the repository setting that runs a program on index
//! access), passes `--no-filters` to `hash-object` (no clean filter runs)
//! and `--literal-pathspecs` (a file name is never a pattern). The plumbing
//! commands used run no hooks. The user's own global configuration is read
//! as for any Git use.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use crate::git::Repo;

/// Largest staged blob read or written (the change marks' limit).
pub const MAX_BYTES: usize = 2 << 20;

/// Why staging did not happen. The index is unchanged in every case.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StageError {
    /// The `git` program could not be started.
    NoGit,
    /// Another Git command holds `index.lock`.
    Locked,
    /// The file has unresolved merge conflicts.
    Conflict,
    /// The file is not in the index (untracked or newly added elsewhere).
    NotTracked,
    /// The staged version is over [`MAX_BYTES`].
    TooLarge,
    /// Anything else, with Git's first line of explanation.
    Failed(String),
}

/// A file's entry in the index.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub mode: String,
    pub id: String,
    pub bytes: Vec<u8>,
}

/// Longest a `git` command may run before it is killed.
const DEADLINE: Duration = Duration::from_secs(10);

/// Environment variables passed on: where Git finds the user's own
/// configuration and the system tools (nothing else is).
const ENV_ALLOW: &[&str] = &[
    "PATH",
    "HOME",
    "USERPROFILE",
    "HOMEDRIVE",
    "HOMEPATH",
    "APPDATA",
    "ProgramData",
    "SystemRoot",
    "TMPDIR",
    "TEMP",
    "DEVELOPER_DIR",
    "XDG_CONFIG_HOME",
    "GIT_CONFIG_GLOBAL",
];

static GIT: OnceLock<Option<PathBuf>> = OnceLock::new();

/// A real `git` program: on macOS the one in the active developer
/// directory or Homebrew, never the `/usr/bin/git` stub (it opens the
/// Command Line Tools install dialog when there is no Git); elsewhere the
/// first absolute `PATH` entry holding one.
fn resolve() -> Option<PathBuf> {
    #[cfg(target_os = "macos")]
    {
        let mut candidates = Vec::new();
        let dir = Command::new("/usr/bin/xcode-select")
            .arg("-p")
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| PathBuf::from(String::from_utf8_lossy(&o.stdout).trim()));
        if let Some(d) = dir.filter(|d| d.is_dir()) {
            candidates.push(d.join("usr/bin/git"));
        }
        candidates.push(PathBuf::from("/opt/homebrew/bin/git"));
        candidates.push(PathBuf::from("/usr/local/bin/git"));
        candidates.into_iter().find(|p| p.is_file())
    }
    #[cfg(not(target_os = "macos"))]
    {
        let name = if cfg!(windows) { "git.exe" } else { "git" };
        std::env::split_paths(&std::env::var_os("PATH")?)
            .filter(|d| d.is_absolute())
            .map(|d| d.join(name))
            .find(|p| p.is_file())
    }
}

/// The `git` program to run, found once. May run a short program
/// (macOS): never call it on the interface thread.
pub fn git_path() -> Option<&'static Path> {
    GIT.get_or_init(resolve).as_deref()
}

/// Whether a `git` program exists, once known (see [`probe_in_background`]).
pub fn known() -> Option<bool> {
    GIT.get().map(Option::is_some)
}

/// Look for the `git` program on a thread of its own (once); `wake` is
/// called when the answer is known.
pub fn probe_in_background(wake: impl FnOnce() + Send + 'static) {
    static STARTED: AtomicBool = AtomicBool::new(false);
    if GIT.get().is_some() || STARTED.swap(true, Ordering::SeqCst) {
        return;
    }
    let spawned = std::thread::Builder::new()
        .name("text3-git-probe".into())
        .spawn(move || {
            git_path();
            wake();
        });
    if spawned.is_err() {
        STARTED.store(false, Ordering::SeqCst);
    }
}

/// `path` without Windows' `\\?\` verbatim prefix, which Git does not
/// accept (`\\?\UNC\server\share` becomes `\\server\share`).
fn plain_path(path: &Path) -> PathBuf {
    let s = path.to_string_lossy();
    if let Some(rest) = s.strip_prefix(r"\\?\UNC\") {
        PathBuf::from(format!(r"\\{rest}"))
    } else if let Some(rest) = s.strip_prefix(r"\\?\") {
        PathBuf::from(rest)
    } else {
        path.to_path_buf()
    }
}

/// Run `cmd` (stdin, stdout and stderr are set here) to the end or kill it
/// at `deadline`; its output at most `max_out` bytes.
fn exec(
    mut cmd: Command,
    input: Option<&[u8]>,
    max_out: usize,
    deadline: Duration,
) -> Result<Vec<u8>, StageError> {
    cmd.stdin(if input.is_some() {
        Stdio::piped()
    } else {
        Stdio::null()
    })
    .stdout(Stdio::piped())
    .stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // CREATE_NO_WINDOW: no console window flashes up.
        cmd.creation_flags(0x0800_0000);
    }
    let mut child = cmd.spawn().map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            StageError::NoGit
        } else {
            StageError::Failed(e.to_string())
        }
    })?;
    let writer = input.map(|bytes| {
        let mut stdin = child.stdin.take();
        let bytes = bytes.to_vec();
        std::thread::spawn(move || {
            if let Some(s) = stdin.as_mut() {
                let _ = s.write_all(&bytes);
            }
        })
    });
    let reader = |pipe: Option<Box<dyn Read + Send>>, max: usize| {
        std::thread::spawn(move || {
            let mut out = Vec::new();
            if let Some(p) = pipe {
                let _ = p.take(max as u64 + 1).read_to_end(&mut out);
            }
            out
        })
    };
    let out = reader(
        child
            .stdout
            .take()
            .map(|p| Box::new(p) as Box<dyn Read + Send>),
        max_out,
    );
    let err = reader(
        child
            .stderr
            .take()
            .map(|p| Box::new(p) as Box<dyn Read + Send>),
        8 << 10,
    );
    let start = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(s)) => break Ok(s),
            Ok(None) if start.elapsed() >= deadline => {
                let _ = child.kill();
                let _ = child.wait();
                break Err(StageError::Failed("timed out".into()));
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(10)),
            Err(e) => break Err(StageError::Failed(e.to_string())),
        }
    };
    let out = out.join().unwrap_or_default();
    let err = err.join().unwrap_or_default();
    if let Some(w) = writer {
        let _ = w.join();
    }
    let status = status?;
    if out.len() > max_out {
        return Err(StageError::TooLarge);
    }
    if status.success() {
        return Ok(out);
    }
    let text = String::from_utf8_lossy(&err);
    if text.contains("index.lock") {
        return Err(StageError::Locked);
    }
    let first = text.lines().next().unwrap_or("").trim();
    Err(StageError::Failed(first.chars().take(200).collect()))
}

fn run(
    repo: &Repo,
    args: &[&str],
    input: Option<&[u8]>,
    max_out: usize,
) -> Result<Vec<u8>, StageError> {
    let git = git_path().ok_or(StageError::NoGit)?;
    let mut cmd = Command::new(git);
    cmd.env_clear();
    for key in ENV_ALLOW {
        if let Some(v) = std::env::var_os(key) {
            cmd.env(key, v);
        }
    }
    cmd.env("LC_ALL", "C")
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_OPTIONAL_LOCKS", "0")
        .arg("-C")
        .arg(plain_path(&repo.work_tree))
        .args([
            "-c",
            "core.fsmonitor=false",
            "--literal-pathspecs",
            "--no-pager",
        ])
        .args(args);
    exec(cmd, input, max_out, DEADLINE)
}

fn path_arg(rel: &[String]) -> String {
    rel.join("/")
}

/// The index entry of the file at `rel` in `repo` and its bytes.
pub fn read(repo: &Repo, rel: &[String]) -> Result<Entry, StageError> {
    let path = path_arg(rel);
    let list = run(repo, &["ls-files", "-s", "-z", "--", &path], None, 16 << 10)?;
    let text = String::from_utf8_lossy(&list);
    let mut found: Option<(String, String)> = None;
    for rec in text.split('\0').filter(|r| !r.is_empty()) {
        let (meta, name) = rec
            .split_once('\t')
            .ok_or_else(|| StageError::Failed("unexpected ls-files output".into()))?;
        if name != path {
            continue;
        }
        let mut f = meta.split(' ');
        let (mode, id, stage) = (f.next(), f.next(), f.next());
        match (mode, id, stage) {
            (Some(m), Some(i), Some("0")) if found.is_none() => {
                found = Some((m.to_owned(), i.to_owned()));
            }
            _ => return Err(StageError::Conflict),
        }
    }
    let (mode, id) = found.ok_or(StageError::NotTracked)?;
    if mode != "100644" && mode != "100755" {
        // Symbolic links and submodules are not text to stage.
        return Err(StageError::Failed("not a regular file".into()));
    }
    let bytes = run(repo, &["cat-file", "blob", &id], None, MAX_BYTES)?;
    Ok(Entry { mode, id, bytes })
}

/// Make the index entry of the file at `rel` hold `bytes`, keeping its
/// mode. Writes one blob into the object database and updates the index
/// entry; the work tree is not touched.
pub fn write(repo: &Repo, rel: &[String], mode: &str, bytes: &[u8]) -> Result<(), StageError> {
    if bytes.len() > MAX_BYTES {
        return Err(StageError::TooLarge);
    }
    let id = run(
        repo,
        &["hash-object", "-w", "-t", "blob", "--no-filters", "--stdin"],
        Some(bytes),
        256,
    )?;
    let id = String::from_utf8_lossy(&id).trim().to_owned();
    if id.is_empty() || !id.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(StageError::Failed("unexpected hash-object output".into()));
    }
    let path = path_arg(rel);
    run(
        repo,
        &["update-index", "--cacheinfo", mode, &id, &path],
        None,
        4 << 10,
    )?;
    Ok(())
}

/// Whether a `git` program exists (looks for it if not yet known: not on
/// the interface thread).
pub fn available() -> bool {
    git_path().is_some()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn git(dir: &Path, args: &[&str]) -> String {
        let out = Command::new("git")
            .arg("-C")
            .arg(dir)
            .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
            .args(["-c", "commit.gpgsign=false", "-c", "core.autocrlf=false"])
            .args(args)
            .output()
            .expect("run git");
        assert!(
            out.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8_lossy(&out.stdout).into_owned()
    }

    /// A repository with `name` committed as `text`.
    fn repo_with(text: &[u8]) -> Option<(tempfile::TempDir, std::path::PathBuf)> {
        if !available() {
            eprintln!("SKIPPED: git not found, the gitindex tests did not run");
            return None;
        }
        let dir = tempfile::tempdir().expect("temp dir");
        git(dir.path(), &["init", "-q"]);
        let file = dir.path().join("a.txt");
        std::fs::write(&file, text).expect("write");
        git(dir.path(), &["add", "a.txt"]);
        git(dir.path(), &["commit", "-q", "-m", "one"]);
        Some((dir, file))
    }

    #[test]
    fn read_and_write_the_index_entry() {
        let Some((dir, file)) = repo_with(b"a\r\nb\r\n") else {
            return;
        };
        let (repo, rel) = Repo::discover(&file).expect("work tree");
        let e = read(&repo, &rel).expect("entry");
        assert_eq!(e.bytes, b"a\r\nb\r\n");
        assert_eq!(e.mode, "100644");
        write(&repo, &rel, &e.mode, b"a\r\nB\r\n").expect("staged");
        assert_eq!(git(dir.path(), &["show", ":a.txt"]), "a\r\nB\r\n");
        // The file in the work tree was not touched.
        assert_eq!(std::fs::read(&file).expect("read"), b"a\r\nb\r\n");
        assert!(
            git(dir.path(), &["status", "--short"]).contains("MM")
                || git(dir.path(), &["status", "--short"]).contains("M ")
        );
    }

    #[test]
    fn untracked_locked_and_conflicted_files_are_refused() {
        let Some((dir, file)) = repo_with(b"a\n") else {
            return;
        };
        let other = dir.path().join("new.txt");
        std::fs::write(&other, "x\n").expect("write");
        let (repo, rel) = Repo::discover(&other).expect("work tree");
        assert_eq!(read(&repo, &rel), Err(StageError::NotTracked));

        let (repo, rel) = Repo::discover(&file).expect("work tree");
        std::fs::write(dir.path().join(".git/index.lock"), "").expect("lock");
        assert_eq!(
            write(&repo, &rel, "100644", b"b\n"),
            Err(StageError::Locked)
        );
        std::fs::remove_file(dir.path().join(".git/index.lock")).expect("unlock");

        // A merge conflict: both sides changed line one.
        git(dir.path(), &["checkout", "-q", "-b", "side"]);
        std::fs::write(&file, "side\n").expect("write");
        git(dir.path(), &["commit", "-q", "-am", "side"]);
        git(dir.path(), &["checkout", "-q", "-"]);
        std::fs::write(&file, "main\n").expect("write");
        git(dir.path(), &["commit", "-q", "-am", "main"]);
        let merge = Command::new("git")
            .arg("-C")
            .arg(dir.path())
            .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
            .args(["merge", "--no-edit", "side"])
            .output()
            .expect("merge");
        assert!(
            !merge.status.success(),
            "merge output: {} {}",
            String::from_utf8_lossy(&merge.stdout),
            String::from_utf8_lossy(&merge.stderr)
        );
        assert_eq!(read(&repo, &rel), Err(StageError::Conflict));
    }

    #[test]
    fn verbatim_prefixes_are_stripped() {
        assert_eq!(plain_path(Path::new(r"\\?\C:\a\b")), Path::new(r"C:\a\b"));
        assert_eq!(
            plain_path(Path::new(r"\\?\UNC\srv\share\a")),
            Path::new(r"\\srv\share\a")
        );
        assert_eq!(plain_path(Path::new("/a/b")), Path::new("/a/b"));
    }

    /// A command that never ends is killed at the deadline.
    #[cfg(unix)]
    #[test]
    fn a_slow_command_is_killed() {
        let mut cmd = Command::new("sleep");
        cmd.arg("30");
        let t = Instant::now();
        let r = exec(cmd, None, 16, Duration::from_millis(200));
        assert_eq!(r, Err(StageError::Failed("timed out".into())));
        assert!(t.elapsed() < Duration::from_secs(5));
    }
}
