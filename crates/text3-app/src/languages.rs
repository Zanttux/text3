//! The user's `.language` files (#467): `<config>/languages/*.language`,
//! next to `themes`. Each file defines one language for the lightweight
//! lexer (format and parser in [`text3_language::user`], documented on the
//! wiki page docs/wiki/Make-your-own-language.md).
//!
//! Nothing here runs on the first frame unless the folder exists, and
//! then on a background thread (the shell starts it). The folder is read
//! again only when a file's size or modification time changed (checked
//! when the language menu opens) or a `.language` file there is saved
//! from Text³. Languages are owned (`Arc`), so a reload frees the old
//! ones once no tab uses them.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::SystemTime;

use text3_language::UserLanguage;
use text3_language::user::{self, ErrorKind, ParseError};

/// The folder in the settings folder.
pub const FOLDER: &str = "languages";
/// The file extension (`.lang` is GtkSourceView's XML format).
pub const EXTENSION: &str = "language";
/// Files read, in file name order.
pub const MAX_FILES: usize = 50;
/// Larger files are skipped and reported (this also bounds word lists).
pub const MAX_KB: u64 = 64;

/// A file that was not loaded, and why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileError {
    /// The parser's error, or [`ErrorKind::Name`] (line 0) for a missing
    /// name or one another language already has.
    Parse {
        file: String,
        error: ParseError,
    },
    TooLarge {
        file: String,
    },
    /// Not UTF-8 text.
    Encoding {
        file: String,
    },
    Read {
        file: String,
        reason: String,
    },
    /// Past the first [`MAX_FILES`] files.
    TooMany {
        file: String,
    },
}

impl FileError {
    pub fn file(&self) -> &str {
        match self {
            Self::Parse { file, .. }
            | Self::TooLarge { file }
            | Self::Encoding { file }
            | Self::Read { file, .. }
            | Self::TooMany { file } => file,
        }
    }
}

/// Name, size and modification time of each file read: when none
/// changed, the folder is not read again.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Stamp(Vec<(String, u64, Option<SystemTime>)>);

/// The result of reading the folder.
#[derive(Debug, Default)]
pub struct Loaded {
    /// In file name order, which decides between two files claiming one
    /// extension.
    pub languages: Vec<Arc<UserLanguage>>,
    /// The file name of each language.
    pub files: Vec<String>,
    pub errors: Vec<FileError>,
    pub stamp: Stamp,
}

type Entry = (PathBuf, String, std::io::Result<std::fs::Metadata>);

/// The `.language` files with their metadata, sorted: the first
/// [`MAX_FILES`], and the names of the rest. Directories, pipes and other
/// entries that are not files are left out (a pipe would block a read).
fn listing(dir: &Path) -> (Vec<Entry>, Vec<String>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return (Vec::new(), Vec::new());
    };
    let mut files: Vec<Entry> = entries
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == EXTENSION))
        .map(|p| {
            let name = p
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            let meta = std::fs::metadata(&p);
            (p, name, meta)
        })
        .filter(|(_, _, meta)| !matches!(meta, Ok(m) if !m.is_file()))
        .collect();
    files.sort_unstable_by(|a, b| a.0.cmp(&b.0));
    let rest = files
        .split_off(files.len().min(MAX_FILES))
        .into_iter()
        .map(|(_, name, _)| name)
        .collect();
    (files, rest)
}

fn stamp_of(files: &[Entry], rest: &[String]) -> Stamp {
    Stamp(
        files
            .iter()
            .map(|(_, name, meta)| match meta {
                Ok(m) => (name.clone(), m.len(), m.modified().ok()),
                Err(_) => (name.clone(), u64::MAX, None),
            })
            .chain(rest.iter().map(|name| (name.clone(), 0, None)))
            .collect(),
    )
}

/// The folder's stamp: one directory listing and a metadata call per
/// file, no reading. An absent folder has the empty stamp.
pub fn stamp(dir: &Path) -> Stamp {
    let (files, rest) = listing(dir);
    stamp_of(&files, &rest)
}

/// At most [`MAX_KB`] KB of `path` (one byte more tells that it is
/// larger), however large the file has become since it was listed.
fn read_bounded(path: &Path) -> std::io::Result<Vec<u8>> {
    use std::io::Read;
    let mut buf = Vec::new();
    std::fs::File::open(path)?
        .take(MAX_KB * 1024 + 1)
        .read_to_end(&mut buf)?;
    Ok(buf)
}

/// Read and parse every `.language` file in `dir`.
pub fn load(dir: &Path) -> Loaded {
    let (files, rest) = listing(dir);
    let mut out = Loaded {
        stamp: stamp_of(&files, &rest),
        ..Loaded::default()
    };
    for (path, file, meta) in files {
        let bytes = match meta.and_then(|_| read_bounded(&path)) {
            Ok(b) => b,
            Err(e) => {
                out.errors.push(FileError::Read {
                    file,
                    reason: e.to_string(),
                });
                continue;
            }
        };
        if bytes.len() as u64 > MAX_KB * 1024 {
            out.errors.push(FileError::TooLarge { file });
            continue;
        }
        let Ok(text) = String::from_utf8(bytes) else {
            out.errors.push(FileError::Encoding { file });
            continue;
        };
        match user::parse(&text) {
            Ok(lang) => {
                let taken = user::is_builtin_name(lang.name())
                    || out
                        .languages
                        .iter()
                        .any(|l| l.name().to_lowercase() == lang.name().to_lowercase());
                if taken {
                    out.errors.push(FileError::Parse {
                        file,
                        error: ParseError {
                            line: 0,
                            kind: ErrorKind::Name,
                        },
                    });
                } else {
                    out.languages.push(Arc::new(lang));
                    out.files.push(file);
                }
            }
            Err(error) => out.errors.push(FileError::Parse { file, error }),
        }
    }
    out.errors
        .extend(rest.into_iter().map(|file| FileError::TooMany { file }));
    out
}

/// Keep the loaded `Arc` of each language whose rules did not change, so
/// its documents are not highlighted again.
pub fn keep_unchanged(new: &mut [Arc<UserLanguage>], old: &[Arc<UserLanguage>]) {
    for n in new.iter_mut() {
        if let Some(o) = old.iter().find(|o| ***o == **n) {
            *n = o.clone();
        }
    }
}

/// Whether `path` is a `.language` file in `dir`.
pub fn is_language_file(dir: &Path, path: &Path) -> bool {
    if path.extension().is_none_or(|e| e != EXTENSION) {
        return false;
    }
    let Some(parent) = path.parent() else {
        return false;
    };
    parent == dir
        || std::fs::canonicalize(parent)
            .ok()
            .zip(std::fs::canonicalize(dir).ok())
            .is_some_and(|(a, b)| a == b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_folder_loads_nothing() {
        let t = tempfile::tempdir().unwrap();
        let d = t.path().join("languages");
        let l = load(&d);
        assert!(l.languages.is_empty() && l.errors.is_empty());
        assert_eq!(stamp(&d), Stamp::default());
    }

    #[test]
    fn loads_in_name_order_and_reports_bad_files() {
        let t = tempfile::tempdir().unwrap();
        let d = t.path();
        std::fs::write(d.join("b.language"), "name = Bee\nextensions = x").unwrap();
        std::fs::write(d.join("a.language"), "name = Ay\nextensions = x").unwrap();
        std::fs::write(d.join("c.language"), "name = SQL").unwrap();
        std::fs::write(d.join("d.language"), "name = ay").unwrap();
        std::fs::write(d.join("e.language"), "name = E\nbogus = 1").unwrap();
        std::fs::write(d.join("f.language"), "#".repeat(64 * 1024 + 1)).unwrap();
        std::fs::write(d.join("g.txt"), "name = Ignored").unwrap();
        let l = load(d);
        let names: Vec<&str> = l.languages.iter().map(|l| l.name()).collect();
        assert_eq!(names, ["Ay", "Bee"]);
        assert_eq!(l.files, ["a.language", "b.language"]);
        let name_error = |file: &str| FileError::Parse {
            file: file.into(),
            error: ParseError {
                line: 0,
                kind: ErrorKind::Name,
            },
        };
        assert_eq!(
            l.errors,
            vec![
                name_error("c.language"),
                name_error("d.language"),
                FileError::Parse {
                    file: "e.language".into(),
                    error: ParseError {
                        line: 2,
                        kind: ErrorKind::UnknownKey("bogus".into())
                    }
                },
                FileError::TooLarge {
                    file: "f.language".into()
                },
            ]
        );
        // The first file by name wins an extension.
        let p = Path::new("x/file.x");
        assert_eq!(user::detect(&l.languages, p).map(|l| l.name()), Some("Ay"));
    }

    #[test]
    fn at_most_fifty_files() {
        let t = tempfile::tempdir().unwrap();
        let d = t.path();
        for i in 0..55 {
            std::fs::write(d.join(format!("l{i:02}.language")), format!("name = L{i}")).unwrap();
        }
        let l = load(d);
        assert_eq!(l.languages.len(), MAX_FILES);
        // The rest are named, so saving one says why it did nothing.
        let over: Vec<_> = l.errors.iter().map(FileError::file).collect();
        assert_eq!(
            over,
            [
                "l50.language",
                "l51.language",
                "l52.language",
                "l53.language",
                "l54.language"
            ]
        );
        assert!(matches!(l.errors[0], FileError::TooMany { .. }));
    }

    #[test]
    fn the_stamp_changes_with_size_files_and_names() {
        let t = tempfile::tempdir().unwrap();
        let d = t.path();
        let empty = stamp(d);
        std::fs::write(d.join("a.language"), "name = A").unwrap();
        let one = stamp(d);
        assert_ne!(one, empty);
        assert_eq!(stamp(d), one, "nothing changed");
        assert_eq!(load(d).stamp, one);
        std::fs::write(d.join("a.language"), "name = AB").unwrap();
        assert_ne!(stamp(d), one);
        std::fs::remove_file(d.join("a.language")).unwrap();
        assert_eq!(stamp(d), empty);
    }

    /// Reloading frees the old languages: nothing is leaked (#467).
    #[test]
    fn reloading_frees_old_languages_and_keeps_unchanged_ones() {
        let t = tempfile::tempdir().unwrap();
        let d = t.path();
        std::fs::write(d.join("a.language"), "name = A\nkeywords = x").unwrap();
        std::fs::write(d.join("b.language"), "name = B").unwrap();
        let first = load(d).languages;
        let a_old = Arc::downgrade(&first[0]);
        let b_old = first[1].clone();
        std::fs::write(d.join("a.language"), "name = A\nkeywords = y").unwrap();
        let mut second = load(d).languages;
        keep_unchanged(&mut second, &first);
        assert!(Arc::ptr_eq(&second[1], &b_old), "unchanged B is kept");
        assert!(!Arc::ptr_eq(&second[0], &first[0]));
        drop(first);
        assert!(a_old.upgrade().is_none(), "the old A is freed");
    }

    #[test]
    fn language_files_are_recognised_by_folder_and_extension() {
        let t = tempfile::tempdir().unwrap();
        let d = t.path();
        assert!(is_language_file(d, &d.join("x.language")));
        assert!(!is_language_file(d, &d.join("x.theme")));
        assert!(!is_language_file(d, &d.join("sub").join("x.language")));
    }

    /// G6: only files are read, at most 64 KB + 1 byte of each, and text
    /// that is not UTF-8 is named as such.
    #[test]
    fn reads_are_bounded_to_files_and_utf8() {
        let t = tempfile::tempdir().unwrap();
        let d = t.path();
        std::fs::create_dir(d.join("folder.language")).unwrap();
        #[cfg(unix)]
        {
            let fifo = d.join("pipe.language");
            let made = std::process::Command::new("mkfifo").arg(&fifo).status();
            assert!(made.is_ok_and(|s| s.success()), "mkfifo");
        }
        std::fs::write(d.join("big.language"), vec![b'#'; 64 * 1024 + 1]).unwrap();
        std::fs::write(d.join("edge.language"), {
            let mut v = b"name = Edge\n".to_vec();
            v.resize(64 * 1024, b'#');
            v
        })
        .unwrap();
        std::fs::write(d.join("latin1.language"), b"name = Caf\xe9\n").unwrap();
        // Would block forever if the pipe were opened.
        let l = load(d);
        let names: Vec<&str> = l.languages.iter().map(|l| l.name()).collect();
        assert_eq!(names, ["Edge"], "exactly 64 KB is allowed");
        assert_eq!(
            l.errors,
            vec![
                FileError::TooLarge {
                    file: "big.language".into()
                },
                FileError::Encoding {
                    file: "latin1.language".into()
                },
            ]
        );
        assert_eq!(stamp(d), l.stamp);
    }

    /// The wiki page's example loads with the real parser and the key
    /// table lists exactly the parser's keys.
    #[test]
    fn wiki_language_page_matches_the_parser() {
        const PAGE: &str = include_str!("../../../docs/wiki/Make-your-own-language.md");
        let page = PAGE.replace("\r\n", "\n");
        let example = page
            .split("## Complete example")
            .nth(1)
            .and_then(|s| s.split("```ini\n").nth(1))
            .and_then(|s| s.split("```").next())
            .expect("the page has a complete example");
        let lang = user::parse(example).expect("the wiki example parses");
        assert_eq!(lang.name(), "Pascal");
        assert!(!user::is_builtin_name(lang.name()));
        let p = Path::new("demo.pas");
        let langs = [Arc::new(lang)];
        assert!(user::detect(&langs, p).is_some());
        // Every key in the table, in the parser's order.
        let table: Vec<&str> = page
            .lines()
            .filter_map(|l| l.strip_prefix("| `"))
            .filter_map(|l| l.split('`').next())
            .filter(|k| user::KEYS.contains(k))
            .collect();
        assert_eq!(table, user::KEYS, "key table on the wiki page");
        // The limits the page states.
        for limit in ["64 KB", "50"] {
            assert!(page.contains(limit), "{limit}");
        }
    }
}
