//! `.editorconfig` support (https://editorconfig.org) for indentation:
//! `indent_style`, `indent_size` and `tab_width`. Other properties are
//! read but not applied (end of line, charset and whitespace trimming would
//! change file bytes; Text³ keeps files as they are).
//!
//! Files are searched from the document's folder upwards until one says
//! `root = true`; nearer files win, later sections win within a file.

use std::cell::Cell;
use std::path::Path;

/// Largest `.editorconfig` read; a larger one is ignored.
const MAX_BYTES: u64 = 128 << 10;
/// Longest section name matched (as other EditorConfig readers).
const MAX_GLOB: usize = 1024;
/// Match steps for all sections of all files of one lookup. Files come with
/// downloaded folders, and a pattern can be written to take forever; past
/// this many steps nothing matches. A real file needs a few thousand.
const MAX_STEPS: u32 = 50_000;

/// Indentation for a file as configured.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Indent {
    /// `Some(true)` for tabs, `Some(false)` for spaces.
    pub tabs: Option<bool>,
    /// Columns per indentation level.
    pub size: Option<usize>,
}

impl Indent {
    /// The text one indentation level inserts, falling back to the
    /// editor settings for anything not configured.
    pub fn text(self, fallback_tabs: bool, fallback_width: usize) -> String {
        if self.tabs.unwrap_or(fallback_tabs) {
            "\t".to_owned()
        } else {
            " ".repeat(self.size.unwrap_or(fallback_width).clamp(1, 16))
        }
    }

    pub fn is_empty(self) -> bool {
        self.tabs.is_none() && self.size.is_none()
    }

    /// This configuration with what it leaves open taken from the file's
    /// own indentation (#563): `.editorconfig` first, then the guess, then
    /// (later, by the caller) the editor settings. A guessed width only
    /// applies when the file indents with spaces.
    pub fn or_guess(self, guess: Option<text3_core::indent::IndentGuess>) -> Indent {
        use text3_core::indent::IndentGuess;
        let tabs = self.tabs.or(match guess {
            Some(IndentGuess::Tabs) => Some(true),
            Some(IndentGuess::Spaces(_)) => Some(false),
            None => None,
        });
        let size = match (tabs, guess) {
            (Some(false), Some(IndentGuess::Spaces(w))) => self.size.or(w),
            _ => self.size,
        };
        Indent { tabs, size }
    }
}

/// Match an EditorConfig section glob against a path relative to the
/// config file's folder (with `/` separators). Supports `*`, `**`, `?`,
/// `{a,b}` and `[abc]`/`[!abc]`. A glob without `/` matches the file name
/// in any folder.
#[cfg(test)]
fn glob_matches(glob: &str, rel_path: &str) -> bool {
    glob_matches_in(glob, rel_path, &Cell::new(MAX_STEPS))
}

fn glob_matches_in(glob: &str, rel_path: &str, steps: &Cell<u32>) -> bool {
    let glob = glob.trim();
    if glob.len() > MAX_GLOB {
        return false;
    }
    if glob.contains('/') {
        let glob = glob.trim_start_matches('/').as_bytes();
        matches(glob, rel_path.as_bytes(), steps)
    } else {
        let name = rel_path.rsplit('/').next().unwrap_or(rel_path);
        matches(glob.as_bytes(), name.as_bytes(), steps)
    }
}

/// Each call takes one of `steps` and is one pattern byte shorter than its
/// caller's, so both the time and the depth are bounded.
fn matches(p: &[u8], s: &[u8], steps: &Cell<u32>) -> bool {
    let Some(left) = steps.get().checked_sub(1) else {
        return false;
    };
    steps.set(left);
    let matches = |p: &[u8], s: &[u8]| matches(p, s, steps);
    match p.first() {
        None => s.is_empty(),
        Some(b'*') if p.get(1) == Some(&b'*') => {
            let rest = &p[2..];
            (0..=s.len()).any(|i| matches(rest, &s[i..]))
        }
        Some(b'*') => {
            let rest = &p[1..];
            (0..=s.len())
                .take_while(|&i| i == 0 || s[i - 1] != b'/')
                .any(|i| matches(rest, &s[i..]))
        }
        Some(b'?') => !s.is_empty() && s[0] != b'/' && matches(&p[1..], &s[1..]),
        Some(b'{') => {
            let Some(close) = p.iter().position(|&c| c == b'}') else {
                return !s.is_empty() && s[0] == b'{' && matches(&p[1..], &s[1..]);
            };
            let rest = &p[close + 1..];
            p[1..close].split(|&c| c == b',').any(|alt| {
                let mut q = alt.to_vec();
                q.extend_from_slice(rest);
                matches(&q, s)
            })
        }
        Some(b'[') => {
            let Some(close) = p.iter().skip(1).position(|&c| c == b']').map(|i| i + 1) else {
                return !s.is_empty() && s[0] == b'[' && matches(&p[1..], &s[1..]);
            };
            let Some(&c) = s.first() else { return false };
            let (negate, set) = match p[1..close].strip_prefix(b"!") {
                Some(rest) => (true, rest),
                None => (false, &p[1..close]),
            };
            (set.contains(&c) != negate) && matches(&p[close + 1..], &s[1..])
        }
        Some(&c) => s.first() == Some(&c) && matches(&p[1..], &s[1..]),
    }
}

/// Apply one `.editorconfig` file's text to `indent` for `rel_path`.
/// Returns whether the file declares `root = true`.
#[cfg(test)]
fn apply(text: &str, rel_path: &str, indent: &mut Indent) -> bool {
    apply_in(text, rel_path, indent, &Cell::new(MAX_STEPS))
}

fn apply_in(text: &str, rel_path: &str, indent: &mut Indent, steps: &Cell<u32>) -> bool {
    let mut root = false;
    let mut active = false;
    let mut found = Indent::default();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
            continue;
        }
        if let Some(sec) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            active = glob_matches_in(sec, rel_path, steps);
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        let (k, v) = (k.trim().to_ascii_lowercase(), v.trim().to_ascii_lowercase());
        if k == "root" && !active {
            root = v == "true";
            continue;
        }
        if !active {
            continue;
        }
        match k.as_str() {
            "indent_style" => {
                found.tabs = match v.as_str() {
                    "tab" => Some(true),
                    "space" => Some(false),
                    _ => found.tabs,
                }
            }
            "indent_size" if v != "tab" => found.size = v.parse().ok().or(found.size),
            "tab_width" if found.size.is_none() => found.size = v.parse().ok(),
            _ => {}
        }
    }
    // Nearer files (applied first) win over farther ones.
    indent.tabs = indent.tabs.or(found.tabs);
    indent.size = indent.size.or(found.size);
    root
}

/// Indentation configured for `path` by `.editorconfig` files in its
/// folder and above.
pub fn indent_for(path: &Path) -> Indent {
    let mut indent = Indent::default();
    let steps = Cell::new(MAX_STEPS);
    let Some(mut dir) = path.parent() else {
        return indent;
    };
    loop {
        let cfg = dir.join(".editorconfig");
        // Only a regular file of a sensible size: a pipe would block.
        if let Ok(bytes) = text3_io::git::read_small(&cfg, MAX_BYTES)
            && let Ok(text) = String::from_utf8(bytes)
            && let Ok(rel) = path.strip_prefix(dir)
        {
            let rel = rel.to_string_lossy().replace('\\', "/");
            if apply_in(&text, &rel, &mut indent, &steps) {
                break;
            }
        }
        match dir.parent() {
            Some(p) => dir = p,
            None => break,
        }
    }
    indent
}

#[cfg(test)]
mod tests {
    use super::*;
    use text3_core::indent::IndentGuess;

    #[test]
    fn editorconfig_comes_before_the_guess() {
        let none = Indent::default();
        let spaces2 = Some(IndentGuess::Spaces(Some(2)));
        let ind = |tabs, size| Indent { tabs, size };
        // Nothing configured: the guess.
        assert_eq!(none.or_guess(spaces2), ind(Some(false), Some(2)));
        assert_eq!(
            none.or_guess(Some(IndentGuess::Tabs)),
            ind(Some(true), None)
        );
        assert_eq!(
            none.or_guess(Some(IndentGuess::Spaces(None))),
            ind(Some(false), None)
        );
        assert_eq!(none.or_guess(None), none);
        // Configured tabs: a guessed space width does not apply.
        assert_eq!(
            ind(Some(true), None).or_guess(spaces2),
            ind(Some(true), None)
        );
        // Configured spaces without a size: the guessed width.
        assert_eq!(
            ind(Some(false), None).or_guess(spaces2),
            ind(Some(false), Some(2))
        );
        // Configured size wins over the guessed one.
        assert_eq!(
            ind(None, Some(4)).or_guess(spaces2),
            ind(Some(false), Some(4))
        );
        assert_eq!(
            ind(None, Some(4)).or_guess(Some(IndentGuess::Tabs)),
            ind(Some(true), Some(4))
        );
    }

    #[test]
    fn globs() {
        assert!(glob_matches("*", "src/main.rs"));
        assert!(glob_matches("*.rs", "src/main.rs"));
        assert!(!glob_matches("*.rs", "src/main.py"));
        assert!(glob_matches("*.{js,ts}", "a/b.ts"));
        assert!(glob_matches("Makefile", "sub/Makefile"));
        assert!(glob_matches("src/*.rs", "src/main.rs"));
        assert!(!glob_matches("src/*.rs", "src/x/main.rs"));
        assert!(glob_matches("src/**.rs", "src/x/main.rs"));
        assert!(glob_matches("file?.txt", "file1.txt"));
        assert!(glob_matches("[Mm]akefile", "makefile"));
        assert!(!glob_matches("[!M]akefile", "Makefile"));
    }

    #[test]
    fn later_sections_and_nearer_files_win() {
        let cfg = "root = true\n\n[*]\nindent_style = space\nindent_size = 4\n\n[Makefile]\nindent_style = tab\n\n[*.{yml,yaml}]\nindent_size = 2\n";
        let mut i = Indent::default();
        assert!(apply(cfg, "Makefile", &mut i));
        assert_eq!(
            i,
            Indent {
                tabs: Some(true),
                size: Some(4)
            }
        );
        let mut i = Indent::default();
        apply(cfg, "ci/x.yml", &mut i);
        assert_eq!(i.text(true, 8), "  ");
        // A nearer file set the size already: a farther one cannot change it.
        let mut i = Indent {
            tabs: None,
            size: Some(3),
        };
        apply(cfg, "a.rs", &mut i);
        assert_eq!(
            i,
            Indent {
                tabs: Some(false),
                size: Some(3)
            }
        );
    }

    /// Patterns written to take forever, or to nest deeply, end at once;
    /// the sections after them no longer match.
    #[test]
    fn hostile_patterns_are_bounded() {
        let name = "a".repeat(200);
        let start = std::time::Instant::now();
        assert!(!glob_matches(&"*a".repeat(500), &format!("{name}b")));
        assert!(!glob_matches(&"{a,a}".repeat(200), &format!("{name}b")));
        assert!(!glob_matches(&"**c".repeat(300), &format!("{name}/b")));
        assert!(!glob_matches(&"{".repeat(1024), "b"));
        assert!(!glob_matches(&"*".repeat(MAX_GLOB + 1), "a"));
        let many = format!("[{}]\nindent_size = 3\n", "*a".repeat(500)).repeat(100);
        let mut i = Indent::default();
        apply(&many, &format!("{name}b"), &mut i);
        assert!(i.is_empty());
        assert!(start.elapsed() < std::time::Duration::from_secs(5));
    }

    /// A long real-world style file stays far inside the step limit.
    #[test]
    fn an_ordinary_large_file_works() {
        let cfg = "[*.{js,ts,jsx,tsx,json,yml,yaml,html,css}]\nindent_size = 2\n".repeat(200);
        let steps = Cell::new(MAX_STEPS);
        let mut i = Indent::default();
        apply_in(&cfg, "src/some/folder/component.test.css", &mut i, &steps);
        assert_eq!(i.size, Some(2));
        assert!(steps.get() > 0, "steps left");
    }

    #[test]
    fn a_huge_file_or_a_pipe_is_ignored() {
        let d = tempfile::tempdir().unwrap();
        let cfg = d.path().join(".editorconfig");
        let mut text = "root = true\n[*]\nindent_size = 2\n".to_owned();
        std::fs::write(&cfg, &text).unwrap();
        assert_eq!(indent_for(&d.path().join("a.txt")).size, Some(2));
        text.push_str(&"#\n".repeat(MAX_BYTES as usize / 2));
        std::fs::write(&cfg, &text).unwrap();
        assert_eq!(indent_for(&d.path().join("a.txt")).size, None);
        #[cfg(unix)]
        {
            std::fs::remove_file(&cfg).unwrap();
            let made = std::process::Command::new("mkfifo").arg(&cfg).status();
            if made.is_ok_and(|s| s.success()) {
                assert_eq!(indent_for(&d.path().join("a.txt")).size, None);
            }
        }
    }

    #[test]
    fn walks_up_until_root() {
        let d = tempfile::tempdir().unwrap();
        let sub = d.path().join("proj/src");
        std::fs::create_dir_all(&sub).unwrap();
        std::fs::write(d.path().join(".editorconfig"), "[*]\nindent_style = tab\n").unwrap();
        std::fs::write(
            d.path().join("proj/.editorconfig"),
            "root = true\n[*.rs]\nindent_size = 2\n",
        )
        .unwrap();
        let i = indent_for(&sub.join("main.rs"));
        assert_eq!(
            i,
            Indent {
                tabs: None,
                size: Some(2)
            },
            "root stops the walk"
        );
        assert_eq!(i.text(false, 4), "  ");
        assert!(indent_for(&d.path().join("x.txt")).tabs == Some(true));
    }
}
