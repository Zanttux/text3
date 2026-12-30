//! What Git would ignore in a folder: its `.gitignore` files and
//! `.git/info/exclude`, read without running Git (#1137). Only the names
//! decide: a file that Git tracks although a pattern names it counts as
//! ignored, and the person's own ignore file for all repositories
//! (`core.excludesFile`) is not read.

use std::cell::Cell;
use std::collections::HashMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Longer files are read up to here, at a line end.
const MAX_BYTES: u64 = 256 * 1024;
/// Patterns with wildcards kept from one file; those after are left out.
const MAX_GLOBS: usize = 2000;
const MAX_PATTERN: usize = 1024;
/// Work for one entry with all the patterns of a file; those that need
/// more count as no match.
const MAX_STEPS: u32 = 400_000;
/// How far up the repository of a folder is looked for.
const MAX_PARENTS: usize = 64;

/// Git compares without case where the system's folders do.
const FOLD: bool = cfg!(any(target_os = "macos", windows));

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Answer {
    /// The pattern's place in the file: the last that matches decides.
    at: usize,
    ignore: bool,
}

#[derive(Debug)]
struct Glob {
    pattern: Vec<u8>,
    answer: Answer,
    dir_only: bool,
    /// Compared with the path below the file's folder, not with the name.
    path: bool,
}

/// The last pattern for each text: for any entry and for folders only.
type Named = HashMap<Vec<u8>, [Option<Answer>; 2]>;

fn named(map: &Named, key: &[u8], is_dir: bool) -> Option<Answer> {
    let [any, dir] = map.get(key)?;
    let dir = dir.filter(|_| is_dir);
    [*any, dir].into_iter().flatten().max_by_key(|a| a.at)
}

/// The patterns of one file.
#[derive(Debug, Default)]
struct Rules {
    /// Plain names, the most common kind.
    names: Named,
    /// `*.ending`, the next: by what follows the last dot.
    endings: Named,
    globs: Vec<Glob>,
}

fn fold(b: u8) -> u8 {
    if FOLD { b.to_ascii_lowercase() } else { b }
}

/// `line` without the spaces at its end, unless a backslash is before one.
fn trim_spaces(line: &[u8]) -> &[u8] {
    let (mut i, mut end) = (0, 0);
    while i < line.len() {
        i += if line[i] == b'\\' { 2 } else { 1 };
        if line[(i - 1).min(line.len() - 1)] != b' ' || i > 1 && line[i - 2] == b'\\' {
            end = i.min(line.len());
        }
    }
    &line[..end]
}

impl Rules {
    fn parse(text: &[u8]) -> Self {
        let mut rules = Self::default();
        let text = text.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(text);
        for (at, line) in text.split(|&b| b == b'\n').enumerate() {
            let line = line.strip_suffix(b"\r").unwrap_or(line);
            if line.starts_with(b"#") {
                continue;
            }
            let line = trim_spaces(line);
            let (line, ignore) = match line.strip_prefix(b"!") {
                Some(rest) => (rest, false),
                None => (line, true),
            };
            let (line, dir_only) = match line.strip_suffix(b"/") {
                Some(rest) => (rest, true),
                None => (line, false),
            };
            if line.is_empty() || line.len() > MAX_PATTERN {
                continue;
            }
            let answer = Answer { at, ignore };
            let path = line.contains(&b'/');
            let line = line.strip_prefix(b"/").unwrap_or(line);
            let pattern: Vec<u8> = line.to_vec();
            let plain = |t: &[u8]| !path && !t.iter().any(|b| b"*?[\\".contains(b));
            let folded = |t: &[u8]| t.iter().map(|&b| fold(b)).collect();
            let ending = line.strip_prefix(b"*.");
            if plain(line) {
                let of = rules.names.entry(folded(line)).or_default();
                of[usize::from(dir_only)] = Some(answer);
            } else if let Some(end) = ending.filter(|e| plain(e) && !e.contains(&b'.')) {
                let of = rules.endings.entry(folded(end)).or_default();
                of[usize::from(dir_only)] = Some(answer);
            } else if rules.globs.len() < MAX_GLOBS {
                rules.globs.push(Glob {
                    pattern,
                    answer,
                    dir_only,
                    path,
                });
            }
        }
        rules
    }

    fn is_empty(&self) -> bool {
        self.names.is_empty() && self.endings.is_empty() && self.globs.is_empty()
    }

    /// Whether the last pattern that names the entry ignores it; `None`
    /// when none does.
    fn answer(&self, path: &[u8], name: &[u8], is_dir: bool) -> Option<bool> {
        let folded: Vec<u8>;
        let key = if FOLD {
            folded = name.to_ascii_lowercase();
            &folded[..]
        } else {
            name
        };
        let ending = key.iter().rposition(|&b| b == b'.').map(|i| &key[i + 1..]);
        let ending = ending.and_then(|e| named(&self.endings, e, is_dir));
        let name_is = named(&self.names, key, is_dir);
        let mut best = name_is.into_iter().chain(ending).max_by_key(|a| a.at);
        let steps = Cell::new(MAX_STEPS);
        for g in self.globs.iter().rev() {
            if best.is_some_and(|b| b.at > g.answer.at) {
                break;
            }
            if g.dir_only && !is_dir {
                continue;
            }
            let text = if g.path { path } else { name };
            // Most differ in the first character.
            let first = g.pattern.first().copied().unwrap_or_default();
            let other = text.first().is_none_or(|&t| fold(t) != fold(first));
            if other && !b"*?[\\".contains(&first) {
                continue;
            }
            if matches(&g.pattern, 0, text, &steps) {
                best = Some(g.answer);
                break;
            }
        }
        best.map(|a| a.ignore)
    }
}

/// The patterns that hold in a folder: its own and those of the folders
/// above it.
#[derive(Debug)]
struct Level {
    rules: Rules,
    /// Bytes of a [`Ignores`] path before the part below this folder.
    strip: usize,
    above: Option<Arc<Level>>,
}

/// What is ignored in one folder while a tree is walked.
#[derive(Debug, Clone, Default)]
pub struct Ignores {
    level: Option<Arc<Level>>,
    /// The folder's path below the topmost one, with `/` at its end.
    path: Vec<u8>,
}

fn read_rules(file: &Path) -> Rules {
    // Git does not follow a link here either.
    if !std::fs::symlink_metadata(file).is_ok_and(|m| m.is_file()) {
        return Rules::default();
    }
    let mut text = Vec::new();
    let read = std::fs::File::open(file).and_then(|f| f.take(MAX_BYTES).read_to_end(&mut text));
    if read.is_err() {
        return Rules::default();
    }
    if text.len() as u64 == MAX_BYTES {
        let whole = text.iter().rposition(|&b| b == b'\n').map_or(0, |i| i + 1);
        text.truncate(whole);
    }
    Rules::parse(&text)
}

/// Whether `path`, which a file in `dir` names, is on a disk or where `dir`
/// is. A share on another computer would be signed in to on Windows, only
/// because a folder with such a file is searched.
fn same_machine(dir: &Path, path: &Path) -> bool {
    use std::path::{Component, Prefix};
    let prefix = |p: &Path| match p.components().next() {
        Some(Component::Prefix(p)) => Some(p.as_os_str().to_owned()),
        _ => None,
    };
    match path.components().next() {
        Some(Component::Prefix(p)) => {
            matches!(p.kind(), Prefix::Disk(_) | Prefix::VerbatimDisk(_))
                || prefix(dir) == prefix(path)
        }
        _ => true,
    }
}

/// The repository's `info/exclude`. In another worktree `.git` is a file
/// that names the folder.
fn exclude_file(dir: &Path) -> Option<PathBuf> {
    let git = dir.join(".git");
    if std::fs::metadata(&git).ok()?.is_dir() {
        return Some(git.join("info/exclude"));
    }
    let short = |p: &Path| {
        let mut text = String::new();
        let file = std::fs::File::open(p).ok()?;
        file.take(4096).read_to_string(&mut text).ok()?;
        Some(text)
    };
    let own = dir.join(short(&git)?.strip_prefix("gitdir:")?.trim());
    if !same_machine(dir, &own) {
        return None;
    }
    let common = match short(&own.join("commondir")) {
        Some(c) => own.join(c.trim()),
        None => own,
    };
    if !same_machine(dir, &common) {
        return None;
    }
    Some(common.join("info/exclude"))
}

impl Ignores {
    /// For the entries of `root`. In a repository the files of the folders
    /// above it count too.
    pub fn at(root: &Path) -> Self {
        let mut above: Vec<&Path> = root.ancestors().take(MAX_PARENTS).collect();
        let top = above.iter().position(|d| d.join(".git").exists());
        above.truncate(top.map_or(1, |i| i + 1));
        let mut here = Self::default();
        for (i, dir) in above.iter().rev().enumerate() {
            if i > 0 {
                let name = dir.file_name().unwrap_or_default();
                here.path.extend(name.as_encoded_bytes());
                here.path.push(b'/');
            }
            here.read(dir, top.is_some() && i == 0, true);
        }
        here
    }

    fn read(&mut self, dir: &Path, repository: bool, own: bool) {
        if repository {
            // A repository in another one has rules of its own.
            *self = Self::default();
            if let Some(file) = exclude_file(dir) {
                self.push(read_rules(&file));
            }
        }
        if own {
            self.push(read_rules(&dir.join(".gitignore")));
        }
    }

    fn push(&mut self, rules: Rules) {
        if !rules.is_empty() {
            self.level = Some(Arc::new(Level {
                rules,
                strip: self.path.len(),
                above: self.level.take(),
            }));
        }
    }

    /// For the entries of `dir`, the folder `name` of this one.
    /// `repository` and `own`: it holds `.git` and `.gitignore`.
    pub fn enter(&self, dir: &Path, name: &str, repository: bool, own: bool) -> Self {
        let mut here = self.clone();
        here.path.extend(name.as_bytes());
        here.path.push(b'/');
        here.read(dir, repository, own);
        here
    }

    /// Whether Git ignores the entry `name` of this folder.
    pub fn ignored(&self, name: &str, is_dir: bool) -> bool {
        let Some(mut level) = self.level.as_ref() else {
            return false;
        };
        let mut path = Vec::with_capacity(self.path.len() + name.len());
        path.extend(&self.path);
        path.extend(name.as_bytes());
        loop {
            let below = &path[level.strip..];
            if let Some(ignore) = level.rules.answer(below, name.as_bytes(), is_dir) {
                return ignore;
            }
            match &level.above {
                Some(above) => level = above,
                None => return false,
            }
        }
    }
}

/// Count one step; false when there are none left.
fn step(steps: &Cell<u32>) -> bool {
    let left = steps.get().checked_sub(1);
    steps.set(left.unwrap_or_default());
    left.is_some()
}

/// Whether `pattern` from `p` on matches the whole of `text`.
fn matches(pattern: &[u8], mut p: usize, mut text: &[u8], steps: &Cell<u32>) -> bool {
    while let Some(&c) = pattern.get(p) {
        if !step(steps) {
            return false;
        }
        if c == b'*' {
            let stars = pattern[p..].iter().take_while(|&&b| b == b'*').count();
            let next = p + stars;
            // `**` as a whole part of the path stands for any folders.
            let part =
                (p == 0 || pattern[p - 1] == b'/') && pattern.get(next).is_none_or(|&b| b == b'/');
            if stars >= 2 && part {
                if next == pattern.len() {
                    return true;
                }
                // None, or up to any `/`.
                let mut rest = Some(text);
                while let Some(t) = rest {
                    if matches(pattern, next + 1, t, steps) {
                        return true;
                    }
                    rest = t.iter().position(|&b| b == b'/').map(|i| &t[i + 1..]);
                }
                return false;
            }
            let end = text.iter().position(|&b| b == b'/').unwrap_or(text.len());
            if next == pattern.len() {
                return end == text.len();
            }
            return (0..=end).any(|i| matches(pattern, next, &text[i..], steps));
        }
        let Some((&t, rest)) = text.split_first() else {
            return false;
        };
        let ok = match c {
            b'?' => t != b'/',
            b'[' => match class(pattern, p + 1, t, steps) {
                Some((within, end)) => {
                    p = end;
                    within && t != b'/'
                }
                None => false,
            },
            b'\\' => {
                p += 1;
                // As Git: a capital here matches no small letter.
                pattern.get(p) == Some(&fold(t))
            }
            c => fold(c) == fold(t),
        };
        if !ok {
            return false;
        }
        p += 1;
        text = rest;
    }
    text.is_empty()
}

/// Whether `t` is in the bracket expression whose inside starts at `p`,
/// and where its `]` is; `None` when it has none.
fn class(pattern: &[u8], mut p: usize, t: u8, steps: &Cell<u32>) -> Option<(bool, usize)> {
    let not = matches!(pattern.get(p), Some(b'!' | b'^'));
    p += usize::from(not);
    let first = p;
    let mut within = false;
    let cases = if FOLD {
        [t.to_ascii_lowercase(), t.to_ascii_uppercase()]
    } else {
        [t, t]
    };
    loop {
        if !step(steps) {
            return None;
        }
        let mut c = *pattern.get(p)?;
        if c == b']' && p > first {
            return Some((within != not, p));
        }
        if c == b'[' && pattern.get(p + 1) == Some(&b':') {
            // Longer than any name of a class with its `:`: not one.
            const LONGEST: usize = 16;
            let name = &pattern[p + 2..];
            if let Some(end) = name.iter().take(LONGEST).position(|&b| b == b']')
                && end > 0
                && name[end - 1] == b':'
            {
                let holds = named_class(&name[..end - 1])?;
                within |= cases.iter().any(holds);
                p += end + 3;
                continue;
            }
        }
        if c == b'\\' {
            p += 1;
            c = *pattern.get(p)?;
        }
        p += 1;
        let mut to = c;
        if pattern.get(p) == Some(&b'-') && pattern.get(p + 1).is_some_and(|&b| b != b']') {
            p += 1;
            to = pattern[p];
            if to == b'\\' {
                p += 1;
                to = *pattern.get(p)?;
            }
            p += 1;
        }
        // As Git: only a range has both cases of its letters, and its first
        // character counts even when the range is upside down.
        within |= c == cases[0] || to != c && cases.iter().any(|t| (c..=to).contains(t));
    }
}

fn named_class(name: &[u8]) -> Option<fn(&u8) -> bool> {
    Some(match name {
        b"alnum" => u8::is_ascii_alphanumeric,
        b"alpha" => u8::is_ascii_alphabetic,
        b"blank" => |c| matches!(c, b' ' | b'\t'),
        b"cntrl" => u8::is_ascii_control,
        b"digit" => u8::is_ascii_digit,
        b"graph" => u8::is_ascii_graphic,
        b"lower" => u8::is_ascii_lowercase,
        b"print" => |c| matches!(c, b' '..=b'~'),
        b"punct" => u8::is_ascii_punctuation,
        b"space" => |c| matches!(c, b' ' | b'\t'..=b'\r'),
        b"upper" => u8::is_ascii_uppercase,
        b"xdigit" => u8::is_ascii_hexdigit,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::{Command, Stdio};

    /// A repository without the person's own settings; `None` without Git,
    /// which CI has.
    fn repository() -> Option<tempfile::TempDir> {
        let made = make_repository();
        assert!(made.is_some() || std::env::var_os("CI").is_none(), "no git");
        made
    }

    fn make_repository() -> Option<tempfile::TempDir> {
        let dir = tempfile::tempdir().unwrap();
        let ok = git(dir.path()).args(["init", "-q"]).status();
        let fold = if FOLD { "true" } else { "false" };
        let set = ["config", "core.ignorecase", fold];
        ok.ok()?.success().then_some(())?;
        assert!(git(dir.path()).args(set).status().unwrap().success());
        Some(dir)
    }

    fn git(dir: &Path) -> Command {
        let none = if cfg!(windows) { "NUL" } else { "/dev/null" };
        let mut cmd = Command::new("git");
        cmd.current_dir(dir)
            .env("GIT_CONFIG_GLOBAL", none)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("XDG_CONFIG_HOME", dir.join("no-config"))
            .env("HOME", dir.join("no-home"))
            .env_remove("GIT_DIR")
            .env_remove("GIT_WORK_TREE")
            .env_remove("GIT_INDEX_FILE")
            .stderr(Stdio::null());
        cmd
    }

    fn write(root: &Path, rel: &str, text: &str) {
        let path = root.join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    /// Every entry below `root` but `.git`, and whether it or a folder above it is ignored.
    fn ours(root: &Path) -> Vec<(String, bool)> {
        fn walk(dir: &Path, rel: &str, here: &Ignores, all: bool, out: &mut Vec<(String, bool)>) {
            let mut names: Vec<_> = std::fs::read_dir(dir)
                .unwrap()
                .map(|e| e.unwrap().file_name().into_string().unwrap())
                .filter(|n| n != ".git")
                .collect();
            names.sort();
            for name in names {
                let path = dir.join(&name);
                let is_dir = path.is_dir();
                let gone = all || here.ignored(&name, is_dir);
                out.push((format!("{rel}{name}"), gone));
                if is_dir {
                    let own = path.join(".gitignore").exists();
                    let next = here.enter(&path, &name, false, own);
                    walk(&path, &format!("{rel}{name}/"), &next, gone, out);
                }
            }
        }
        let mut out = Vec::new();
        walk(root, "", &Ignores::at(root), false, &mut out);
        out
    }

    /// The same as Git answers.
    fn gits(root: &Path, entries: &[(String, bool)]) -> Vec<(String, bool)> {
        use std::io::Write;
        let mut child = git(root)
            .args(["check-ignore", "--no-index", "--stdin", "-z"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let input: String = entries.iter().map(|(p, _)| format!("{p}\0")).collect();
        let mut stdin = child.stdin.take().unwrap();
        let writer = std::thread::spawn(move || stdin.write_all(input.as_bytes()).unwrap());
        let out = child.wait_with_output().unwrap();
        writer.join().unwrap();
        let out = String::from_utf8(out.stdout).unwrap();
        let ignored: std::collections::HashSet<&str> = out.split('\0').collect();
        let answer = |(p, _): &(String, bool)| (p.clone(), ignored.contains(p.as_str()));
        entries.iter().map(answer).collect()
    }

    #[test]
    fn a_fixture_tree_has_gits_own_answers() {
        let Some(dir) = repository() else {
            eprintln!("skipped: no git");
            return;
        };
        let root = dir.path();
        write(
            root,
            ".gitignore",
            "\u{FEFF}# comment\n\\#sharp\n\\!bang\n*.log\n!keep.log\n/top\nout/\nnames\r\n\
             docs/*.txt\na/**/z\n**/deep/x\nmid/**\n!mid/in\n[a-c]1.?\n[!a-z]2\nend  \n\
             sp\\ \nq[[:digit:]]\nbroken[\nfoo**bar\nä*\nCase\nw/\n!w/kept\ntail\\",
        );
        write(root, ".git/info/exclude", "excluded\n*.tmp\n");
        write(
            root,
            "sub/.gitignore",
            "!*.log\n/only\n*.md\n!top\nsub2/x.md/\n",
        );
        for rel in [
            "#sharp",
            "!bang",
            "a.log",
            "keep.log",
            "top",
            "sub/top",
            "out/x",
            "sub/out",
            "names",
            "docs/a.txt",
            "docs/in/a.txt",
            "a/z",
            "a/b/z",
            "a/b/c/z",
            "b/a/z",
            "deep/x",
            "p/deep/x",
            "p/deep/q/x",
            "mid/in",
            "mid/other/in",
            "a1.c",
            "d1.c",
            "a1.cc",
            "A1.C",
            "12",
            "a2",
            "-2",
            "end",
            "sp",
            "q1",
            "qq",
            "broken[",
            "fooxbar",
            "foo/x/bar",
            "foobar",
            "äiti",
            "case",
            "CASE",
            "w/kept",
            "excluded",
            "sub/excluded",
            "sub/b.tmp",
            "sub/b.log",
            "sub/only",
            "sub/x/only",
            "sub/r.md",
            "sub/x/r.md",
            "sub/sub2/x.md",
            "tail",
            "plain",
            "sub/plain",
        ] {
            write(root, rel, "");
        }
        if !cfg!(windows) {
            write(root, "sp ", "");
        }
        let ours = ours(root);
        assert_eq!(ours, gits(root, &ours));
        assert!(ours.iter().filter(|e| e.1).count() > 20);
    }

    /// Patterns put together from the pieces that matter, on a small tree.
    #[test]
    fn made_up_patterns_have_gits_own_answers() {
        let Some(dir) = repository() else {
            eprintln!("skipped: no git");
            return;
        };
        let root = dir.path();
        for a in ["a", "b", "ab"] {
            for b in ["a", "b.c", "ba"] {
                for c in ["a", "ab", "c.b"] {
                    write(root, &format!("{a}/{b}/{c}"), "");
                }
            }
        }
        let pieces = [
            "a",
            "b",
            "ab",
            ".",
            "/",
            "/",
            "*",
            "**",
            "/**/",
            "?",
            "[ab]",
            "[!a]",
            "[^b.]",
            "[a-b]",
            "\\a",
            "[]a]",
            "[b-",
            "\\",
            "c",
            "A",
            "[A]",
            "\\B",
            "[A-B]",
            "[[:alpha:]]",
            "[[:upper:]]",
            "[[:x:]a]",
            "[[:a]",
        ];
        // More with TEXT3_IGNORE_ROUNDS, by hand.
        let rounds = std::env::var("TEXT3_IGNORE_ROUNDS").map_or(250, |n| n.parse().unwrap());
        let mut seed = 7u32;
        let mut next = |n: usize| {
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            (seed >> 16) as usize % n
        };
        for round in 0..rounds {
            let mut files = [String::new(), String::new()];
            for file in &mut files {
                for _ in 0..1 + next(4) {
                    if next(4) == 0 {
                        file.push('!');
                    }
                    for _ in 0..1 + next(5) {
                        file.push_str(pieces[next(pieces.len())]);
                    }
                    file.push('\n');
                }
            }
            write(root, ".gitignore", &files[0]);
            write(root, "a/.gitignore", &files[1]);
            let ours = ours(root);
            assert_eq!(ours, gits(root, &ours), "round {round}: {files:?}");
        }
    }

    #[test]
    fn folders_above_and_other_repositories() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        write(root, ".gitignore", "outside\n");
        write(root, "repo/.gitignore", "/sub/a\n*.o\n");
        write(root, "repo/.git/info/exclude", "b\n");
        write(root, "repo/sub/.gitignore", "c\n");
        let here = Ignores::at(&root.join("repo/sub"));
        for (name, gone) in [
            ("a", true),
            ("b", true),
            ("c", true),
            ("x.o", true),
            ("d", false),
        ] {
            assert_eq!(here.ignored(name, false), gone, "{name}");
        }
        assert!(!here.ignored("outside", false), "above the repository");
        // Without a repository only the folder's own file and those below.
        assert!(Ignores::at(root).ignored("outside", false));
        // A repository below starts over.
        write(root, "repo/sub/other/.git/info/exclude", "e\n");
        let other = here.enter(&root.join("repo/sub/other"), "other", true, false);
        assert!(!other.ignored("x.o", false) && other.ignored("e", false));
        // Another worktree reads the main one's.
        write(root, "main/.git/info/exclude", "f\n");
        write(root, "main/.git/worktrees/w/commondir", "../..\n");
        let names = format!("gitdir: {}\n", root.join("main/.git/worktrees/w").display());
        write(root, "w/.git", &names);
        assert!(Ignores::at(&root.join("w")).ignored("f", false));
    }

    /// Searching a folder must not sign in to another computer because a
    /// file in it names one.
    #[cfg(windows)]
    #[test]
    fn a_git_file_does_not_lead_to_a_share() {
        let dir = Path::new(r"C:\work");
        for (path, ok) in [
            (r"C:\other\.git", true),
            (r"D:\x", true),
            (r"\\?\C:\x", true),
            (r"\\server\share\x", false),
            (r"\\?\UNC\server\share\x", false),
            (r"\\.\pipe\x", false),
        ] {
            assert_eq!(same_machine(dir, Path::new(path)), ok, "{path}");
        }
        let share = Path::new(r"\\server\share\work");
        assert!(same_machine(share, Path::new(r"\\server\share\x")));
        assert!(!same_machine(share, Path::new(r"\\other\share\x")));
    }

    #[cfg(unix)]
    #[test]
    fn a_linked_git_folder_counts() {
        let dir = tempfile::tempdir().unwrap();
        write(dir.path(), "real/info/exclude", "x\n");
        std::fs::create_dir(dir.path().join("work")).unwrap();
        std::os::unix::fs::symlink("../real", dir.path().join("work/.git")).unwrap();
        assert!(Ignores::at(&dir.path().join("work")).ignored("x", false));
    }

    #[test]
    fn huge_and_hostile_files_are_bounded() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let star = "*a".repeat(200) + "\n";
        write(
            root,
            ".gitignore",
            &(star.repeat(100) + &"*.x*\n".repeat(200_000)),
        );
        let start = std::time::Instant::now();
        let here = Ignores::at(root);
        assert!(!here.ignored(&("a".repeat(250) + "b"), false));
        assert!(here.ignored("b.xy", false));
        assert!(start.elapsed() < std::time::Duration::from_secs(5));
        assert_eq!(here.level.unwrap().rules.globs.len(), MAX_GLOBS);
        let classes = format!("*[{}\n", "[:".repeat(500));
        write(root, ".gitignore", &classes.repeat(260));
        let here = Ignores::at(root);
        let start = std::time::Instant::now();
        assert!(!here.ignored(&"a".repeat(250), false));
        assert!(start.elapsed() < std::time::Duration::from_secs(1));
        // Cut at a line end: no half pattern.
        let long = "name\n".repeat(MAX_BYTES as usize / 5) + "whole\n";
        write(root, ".gitignore", &long);
        let here = Ignores::at(root);
        assert!(here.ignored("name", false) && !here.ignored("n", false));
        assert!(!here.ignored("whole", false));
    }
}
