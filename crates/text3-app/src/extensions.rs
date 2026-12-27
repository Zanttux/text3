//! Extension packages, step 1 (#942, ADR 0007): data only. A package is a
//! folder `<config>/extensions/<id>/` with a `package.toml` and the
//! folders `languages` (`.language` files), `themes` (`.theme` files) and
//! `recipes` (`.recipe` files). No code runs, nothing is fetched and no
//! path, URL or command in a manifest is ever followed: unknown manifest
//! keys are an error.
//!
//! The first frame costs one `metadata()` call on `extensions/`
//! ([`exists`]); the folder is listed and read on a background thread
//! only if it is there. Languages and themes use the parsers of the
//! user's own `.language` and `.theme` files; their size limits win when
//! lower than the package's. Recipes (#927) are checked to be readable
//! text and counted, never run (#943).
//!
//! Limits, G6: manifest 4 KB, 32 packages, 64 files per package, 256 KB
//! per file, folders two levels deep, and no symbolic links anywhere
//! (never followed; opened with `O_NOFOLLOW` where the system has it).

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::SystemTime;

use text3_app::languages::{self, FileError};
use text3_language::user;
use text3_language::{Lang, UserLanguage};

use crate::themes::{self, ThemeEntry, ThemeError};

/// The folder in the settings folder.
pub const FOLDER: &str = "extensions";
const MANIFEST: &str = "package.toml";
pub const MAX_PACKAGES: usize = 32;
pub const MAX_FILES: usize = 64;
pub const MAX_FILE_KB: u64 = 256;
pub const MAX_MANIFEST_KB: u64 = 4;
/// Recipe files read in one scan, together.
pub const MAX_RECIPE_MB: u64 = 4;
/// Entries looked at in one folder; more is an error, never a long read.
const MAX_ENTRIES: usize = 512;
const MAX_ID: usize = 32;
const MAX_NAME: usize = 40;
const MAX_VERSION: usize = 20;
const MAX_DESCRIPTION: usize = 120;
const MAX_AUTHOR: usize = 60;

/// The first frame's whole cost: is there an extensions folder?
pub fn exists(config_dir: &Path) -> bool {
    std::fs::symlink_metadata(config_dir.join(FOLDER))
        .is_ok_and(|m| m.is_dir() && !m.file_type().is_symlink())
}

/// What a limit counts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum What {
    Packages,
    Files,
    /// Megabytes of recipe files in one read.
    RecipeMb,
}

/// Why a package, or one of its files, was skipped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reason {
    /// `package.toml` is missing, unreadable or invalid.
    Manifest,
    /// The folder name is not `[a-z0-9-]`, at most 32 characters.
    BadId,
    Limit {
        max: usize,
        what: What,
    },
    /// A symbolic link, never followed.
    Link {
        file: String,
    },
    Language(FileError),
    Theme(ThemeError),
    /// A recipe file that is not UTF-8 text of at most 256 KB.
    Recipe {
        file: String,
    },
    /// A language that wants file types a bundled language handles.
    Claimed {
        name: String,
    },
    /// A language whose name another language already has.
    Clash {
        name: String,
    },
}

/// One line for the user: which package, and what.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtError {
    pub package: String,
    pub reason: Reason,
}

/// A loaded package's manifest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Manifest {
    pub name: String,
    pub version: String,
    pub description: String,
    pub author: String,
}

/// A language from a package, in package and file name order.
#[derive(Debug, Clone)]
pub struct PackageLanguage {
    pub package: String,
    pub file: String,
    pub language: Arc<UserLanguage>,
}

/// A package that loaded. The recipe list and the manifest's details are
/// kept for the recipe slice (#943); nothing shows them yet.
#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct Package {
    pub id: String,
    pub manifest: Manifest,
    /// Recipe files that are valid text. Listed only: running them is #943.
    pub recipes: Vec<String>,
}

/// The result of reading the folder.
#[derive(Debug, Default)]
pub struct Loaded {
    pub packages: Vec<Package>,
    pub languages: Vec<PackageLanguage>,
    pub themes: Vec<ThemeEntry>,
    pub errors: Vec<ExtError>,
    pub stamp: Stamp,
}

/// Name, size and modification time of everything the read would use.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Stamp(Vec<(PathBuf, u64, Option<SystemTime>)>);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Language,
    Theme,
    Recipe,
}

impl Kind {
    const ALL: [(Kind, &'static str, &'static str); 3] = [
        (Kind::Language, "languages", "language"),
        (Kind::Theme, "themes", "theme"),
        (Kind::Recipe, "recipes", "recipe"),
    ];
}

struct FileItem {
    kind: Kind,
    name: String,
    path: PathBuf,
}

struct PackageScan {
    id: String,
    manifest: PathBuf,
    files: Vec<FileItem>,
}

/// The folder as listed, before anything is read.
#[derive(Default)]
pub struct Scan {
    packages: Vec<PackageScan>,
    errors: Vec<ExtError>,
    stamp: Stamp,
}

impl Scan {
    pub fn stamp(&self) -> &Stamp {
        &self.stamp
    }
}

/// A folder name usable as a package id: `[a-z0-9-]`, 1 to 32 characters.
pub fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= MAX_ID
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

fn name_of(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// The entries of `dir`, sorted by name, and whether there were more than
/// [`MAX_ENTRIES`] (then none are returned: a hostile folder is not read
/// to its end). Unreadable folders give none.
fn sorted_entries(dir: &Path) -> (Vec<PathBuf>, bool) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return (Vec::new(), false);
    };
    let mut v: Vec<PathBuf> = rd
        .filter_map(Result::ok)
        .map(|e| e.path())
        .take(MAX_ENTRIES + 1)
        .collect();
    if v.len() > MAX_ENTRIES {
        return (Vec::new(), true);
    }
    v.sort_unstable();
    (v, false)
}

/// List `dir` (the extensions folder): metadata only, no file is opened.
/// Symbolic links are reported and skipped, as are folders deeper than
/// two levels, past 32 packages and past 64 files in a package.
pub fn scan(dir: &Path) -> Scan {
    let mut out = Scan::default();
    match std::fs::symlink_metadata(dir) {
        Ok(meta) if meta.file_type().is_symlink() => {
            out.errors.push(ExtError {
                package: FOLDER.to_owned(),
                reason: Reason::Link {
                    file: FOLDER.to_owned(),
                },
            });
            return out;
        }
        Ok(meta) if meta.is_dir() => {}
        _ => return out,
    }
    let (entries, truncated) = sorted_entries(dir);
    if truncated {
        out.errors.push(ExtError {
            package: FOLDER.to_owned(),
            reason: Reason::Limit {
                max: MAX_ENTRIES,
                what: What::Packages,
            },
        });
    }
    for path in entries {
        let id = name_of(&path);
        let Ok(meta) = std::fs::symlink_metadata(&path) else {
            continue;
        };
        if meta.file_type().is_symlink() {
            out.errors.push(ExtError {
                package: id.clone(),
                reason: Reason::Link { file: id },
            });
            continue;
        }
        if !meta.is_dir() {
            continue;
        }
        if !valid_id(&id) {
            out.errors.push(ExtError {
                package: id,
                reason: Reason::BadId,
            });
            continue;
        }
        if out.packages.len() >= MAX_PACKAGES {
            out.errors.push(ExtError {
                package: id,
                reason: Reason::Limit {
                    max: MAX_PACKAGES,
                    what: What::Packages,
                },
            });
            continue;
        }
        let pkg = scan_package(&id, &path, &mut out.errors, &mut out.stamp);
        out.packages.push(pkg);
    }
    out
}

fn scan_package(
    id: &str,
    dir: &Path,
    errors: &mut Vec<ExtError>,
    stamp: &mut Stamp,
) -> PackageScan {
    let manifest = dir.join(MANIFEST);
    match std::fs::symlink_metadata(&manifest) {
        Ok(m) => stamp.0.push((manifest.clone(), m.len(), m.modified().ok())),
        Err(_) => stamp.0.push((manifest.clone(), u64::MAX, None)),
    }
    let mut files = Vec::new();
    let mut over = false;
    for (kind, folder, ext) in Kind::ALL {
        let sub = dir.join(folder);
        match std::fs::symlink_metadata(&sub) {
            Ok(m) if m.file_type().is_symlink() => {
                errors.push(ExtError {
                    package: id.to_owned(),
                    reason: Reason::Link {
                        file: folder.to_owned(),
                    },
                });
                continue;
            }
            Ok(m) if m.is_dir() => {}
            _ => continue,
        }
        let (entries, truncated) = sorted_entries(&sub);
        if truncated {
            over = true;
            errors.push(ExtError {
                package: id.to_owned(),
                reason: Reason::Limit {
                    max: MAX_FILES,
                    what: What::Files,
                },
            });
            continue;
        }
        for path in entries {
            if over {
                break;
            }
            let name = name_of(&path);
            if path.extension().is_none_or(|e| e != ext) {
                continue;
            }
            let Ok(meta) = std::fs::symlink_metadata(&path) else {
                continue;
            };
            if meta.file_type().is_symlink() {
                errors.push(ExtError {
                    package: id.to_owned(),
                    reason: Reason::Link { file: name },
                });
                continue;
            }
            // Folders (depth 3), pipes and devices are not files.
            if !meta.is_file() {
                continue;
            }
            if files.len() >= MAX_FILES {
                // Listing stops here: the rest is not looked at.
                over = true;
                errors.push(ExtError {
                    package: id.to_owned(),
                    reason: Reason::Limit {
                        max: MAX_FILES,
                        what: What::Files,
                    },
                });
                break;
            }
            stamp
                .0
                .push((path.clone(), meta.len(), meta.modified().ok()));
            files.push(FileItem { kind, name, path });
        }
    }
    PackageScan {
        id: id.to_owned(),
        manifest,
        files,
    }
}

/// Folders from the extensions folder down to a manifest and to the files.
const MANIFEST_DEPTH: usize = 2;
const FILE_DEPTH: usize = 3;

/// Open `path` for reading if it is a regular file and not a link: no
/// following (`O_NOFOLLOW`) and no waiting on a pipe (`O_NONBLOCK`) on
/// Unix; the type is checked on the open handle. Its `depth` folders are
/// looked at again after the open, so one that became a link since the
/// listing is refused before anything is read.
fn open_plain(path: &Path, depth: usize) -> std::io::Result<std::fs::File> {
    let mut options = std::fs::OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NONBLOCK | libc::O_NOFOLLOW);
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        // FILE_FLAG_OPEN_REPARSE_POINT: a link is opened itself, not its
        // target, and its attributes on the handle give it away.
        options.custom_flags(0x0020_0000);
    }
    let f = options.open(path)?;
    let meta = f.metadata()?;
    if !meta.is_file() {
        return Err(std::io::Error::other("not a regular file"));
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        // FILE_ATTRIBUTE_REPARSE_POINT
        if meta.file_attributes() & 0x400 != 0 {
            return Err(std::io::Error::other("a link"));
        }
    }
    for dir in path.ancestors().skip(1).take(depth) {
        if !std::fs::symlink_metadata(dir)?.is_dir() {
            return Err(std::io::Error::other("a link"));
        }
    }
    Ok(f)
}

/// At most `max_kb` KB of `path`; one byte more tells that it is larger.
fn read_bounded(path: &Path, depth: usize, max_kb: u64) -> std::io::Result<Vec<u8>> {
    use std::io::Read;
    let mut buf = Vec::new();
    open_plain(path, depth)?
        .take(max_kb * 1024 + 1)
        .read_to_end(&mut buf)?;
    Ok(buf)
}

/// Parse `package.toml`, a strict subset of TOML: one `key = value` per
/// line, `#` comment lines, no tables, arrays or escapes. A value is plain
/// text to the end of the line (no ` #` comment after it, no quotes inside)
/// or the same inside one pair of double quotes (no backslash). Exact keys
/// only, each once; control, bidirectional and invisible characters are
/// refused. Anything else is an error, never read in some other way.
pub fn parse_manifest(text: &str) -> Option<Manifest> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let (mut format, mut name, mut version, mut description, mut author) =
        (None, None, None, None, None);
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (key, value) = line.split_once('=')?;
        let (key, value) = (key.trim(), value.trim());
        let value = if let Some(rest) = value.strip_prefix('"') {
            let inner = rest.strip_suffix('"')?;
            if inner.contains(['"', '\\']) {
                return None;
            }
            inner
        } else {
            if value.starts_with(['\'', '[', '{']) || value.contains(['"', '\\']) {
                return None;
            }
            if value.contains(" #") || value.contains("\t#") {
                return None;
            }
            value
        };
        if value
            .chars()
            .any(|c| c.is_control() || user::bidi_or_invisible(c))
        {
            return None;
        }
        let (slot, max) = match key {
            "format" => (&mut format, 1),
            "name" => (&mut name, MAX_NAME),
            "version" => (&mut version, MAX_VERSION),
            "description" => (&mut description, MAX_DESCRIPTION),
            "author" => (&mut author, MAX_AUTHOR),
            _ => return None,
        };
        if slot.is_some() || value.chars().count() > max {
            return None;
        }
        *slot = Some(value.to_owned());
    }
    if format.as_deref() != Some("1") {
        return None;
    }
    let (name, version): (String, String) = (name?, version?);
    if name.is_empty() || version.is_empty() {
        return None;
    }
    Some(Manifest {
        name,
        version,
        description: description.unwrap_or_default(),
        author: author.unwrap_or_default(),
    })
}

fn read_manifest(path: &Path) -> Option<Manifest> {
    let bytes = read_bounded(path, MANIFEST_DEPTH, MAX_MANIFEST_KB).ok()?;
    if bytes.len() as u64 > MAX_MANIFEST_KB * 1024 {
        return None;
    }
    parse_manifest(&String::from_utf8(bytes).ok()?)
}

/// Read a scan: manifests, then the files of each valid package. A broken
/// package or file never stops the others.
pub fn read(scan: Scan) -> Loaded {
    let mut out = Loaded {
        errors: scan.errors,
        stamp: scan.stamp,
        ..Loaded::default()
    };
    let mut recipe_bytes = 0;
    for pkg in scan.packages {
        let Some(manifest) = read_manifest(&pkg.manifest) else {
            out.errors.push(ExtError {
                package: pkg.id,
                reason: Reason::Manifest,
            });
            continue;
        };
        let mut recipes = Vec::new();
        for f in pkg.files {
            read_file(&pkg.id, f, &mut recipes, &mut recipe_bytes, &mut out);
        }
        out.packages.push(Package {
            id: pkg.id,
            manifest,
            recipes,
        });
    }
    out
}

/// List and read `dir`.
#[cfg(test)]
pub fn load(dir: &Path) -> Loaded {
    read(scan(dir))
}

/// A theme entry for a package, unless its name could mislead.
fn theme_entry(
    package: &str,
    stem: &str,
    t: (String, crate::theme::Palette),
) -> Result<ThemeEntry, ThemeError> {
    if t.0
        .chars()
        .any(|c| c.is_control() || user::bidi_or_invisible(c))
    {
        return Err(ThemeError::Parse {
            file: format!("{stem}.theme"),
            error: themes::ParseError::Name,
        });
    }
    Ok(themes::package_entry(package, stem, t))
}

/// Whether a bundled language already handles a file type the language
/// asks for (an extension or an exact file name): a package must not take
/// over files, say `rs` or `package.json`, from the built-in languages.
fn claims_bundled(lang: &UserLanguage) -> bool {
    lang.extensions()
        .iter()
        .any(|e| Lang::from_path(Path::new(&format!("x.{e}"))).is_some())
        || lang
            .filenames()
            .iter()
            .any(|f| Lang::from_path(Path::new(f)).is_some())
}

/// Read `path` as UTF-8 text in small pieces, keeping none: its length if
/// it is valid text of at most `max_kb` KB, else `None`.
fn utf8_len(path: &Path, max_kb: u64) -> std::io::Result<Option<u64>> {
    use std::io::Read;
    let mut f = open_plain(path, FILE_DEPTH)?.take(max_kb * 1024 + 1);
    let mut buf = [0u8; 8192];
    let (mut total, mut carry) = (0u64, 0usize);
    loop {
        let n = f.read(&mut buf[carry..])?;
        if n == 0 {
            return Ok((carry == 0 && total <= max_kb * 1024).then_some(total));
        }
        total += n as u64;
        let filled = carry + n;
        match std::str::from_utf8(&buf[..filled]) {
            Ok(_) => carry = 0,
            Err(e) if e.error_len().is_none() => {
                // A character cut by the end of the piece: keep its start.
                let valid = e.valid_up_to();
                buf.copy_within(valid..filled, 0);
                carry = filled - valid;
            }
            Err(_) => return Ok(None),
        }
    }
}

fn read_file(
    package: &str,
    f: FileItem,
    recipes: &mut Vec<String>,
    recipe_bytes: &mut u64,
    out: &mut Loaded,
) {
    let stem = f
        .path
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let mut errors = Vec::new();
    let mut fail = |reason: Reason| {
        errors.push(ExtError {
            package: package.to_owned(),
            reason,
        });
    };
    if themes::is_device_name(&stem) {
        let reason = "not a regular file".to_owned();
        fail(match f.kind {
            Kind::Language => Reason::Language(FileError::Read {
                file: f.name,
                reason,
            }),
            Kind::Theme => Reason::Theme(ThemeError::Read {
                file: f.name,
                reason,
            }),
            Kind::Recipe => Reason::Recipe { file: f.name },
        });
        out.errors.append(&mut errors);
        return;
    }
    match f.kind {
        Kind::Theme => match open_plain(&f.path, FILE_DEPTH) {
            Ok(file) => match themes::load_from(file, f.name.clone()) {
                Ok(t) => match theme_entry(package, &stem, t) {
                    Ok(entry) => out.themes.push(entry),
                    Err(e) => fail(Reason::Theme(e)),
                },
                Err(e) => fail(Reason::Theme(e)),
            },
            Err(e) => fail(Reason::Theme(ThemeError::Read {
                file: f.name,
                reason: e.to_string(),
            })),
        },
        Kind::Language => {
            let file = f.name;
            match read_bounded(&f.path, FILE_DEPTH, languages::MAX_KB) {
                Err(e) => fail(Reason::Language(FileError::Read {
                    file,
                    reason: e.to_string(),
                })),
                Ok(bytes) if bytes.len() as u64 > languages::MAX_KB * 1024 => {
                    fail(Reason::Language(FileError::TooLarge { file }));
                }
                Ok(bytes) => match String::from_utf8(bytes) {
                    Err(_) => fail(Reason::Language(FileError::Encoding { file })),
                    Ok(text) => match user::parse(&text) {
                        Ok(lang) => {
                            let name = lang.name().to_lowercase();
                            let taken = user::is_builtin_name(lang.name())
                                || out
                                    .languages
                                    .iter()
                                    .any(|l| l.language.name().to_lowercase() == name);
                            if taken {
                                fail(Reason::Clash {
                                    name: lang.name().to_owned(),
                                });
                            } else if claims_bundled(&lang) {
                                fail(Reason::Claimed {
                                    name: lang.name().to_owned(),
                                });
                            } else {
                                out.languages.push(PackageLanguage {
                                    package: package.to_owned(),
                                    file,
                                    language: Arc::new(lang),
                                });
                            }
                        }
                        Err(error) => fail(Reason::Language(FileError::Parse { file, error })),
                    },
                },
            }
        }
        Kind::Recipe => {
            let cap = MAX_RECIPE_MB * 1024 * 1024;
            if *recipe_bytes >= cap {
                // Past the total: the rest are not read.
                if !out.errors.iter().any(|e| {
                    e.package == package
                        && matches!(
                            e.reason,
                            Reason::Limit {
                                what: What::RecipeMb,
                                ..
                            }
                        )
                }) {
                    fail(Reason::Limit {
                        max: MAX_RECIPE_MB as usize,
                        what: What::RecipeMb,
                    });
                }
            } else {
                match utf8_len(&f.path, MAX_FILE_KB) {
                    Ok(Some(n)) if n <= cap - *recipe_bytes => {
                        *recipe_bytes += n;
                        recipes.push(f.name);
                    }
                    Ok(Some(_)) => {
                        // The file was checked, but accepting it would cross
                        // the total. Stop reading subsequent recipes.
                        *recipe_bytes = cap;
                        fail(Reason::Limit {
                            max: MAX_RECIPE_MB as usize,
                            what: What::RecipeMb,
                        });
                    }
                    _ => fail(Reason::Recipe { file: f.name }),
                }
            }
        }
    }
    out.errors.append(&mut errors);
}

/// The one theme file of the chosen id `ext:<package>/<stem>`, read
/// before the first frame like a chosen user theme: only that file, and
/// only when its package's manifest is valid. `None` for any other id.
pub fn chosen_theme(config_dir: Option<&Path>, id: Option<&str>) -> Option<ThemeEntry> {
    let (package, stem) = id?.strip_prefix("ext:")?.split_once('/')?;
    let plain = valid_id(package)
        && !stem.is_empty()
        && !stem.contains([':', '/', '\\'])
        && !themes::is_device_name(stem)
        && Path::new(stem)
            .file_name()
            .is_some_and(|n| n == std::ffi::OsStr::new(stem));
    if !plain {
        return None;
    }
    // The same listing as a full read, so the same caps and the same
    // refusal of links hold: the package and the file must be in it.
    // Only when a package theme is chosen; metadata only.
    let scan = scan(&config_dir?.join(FOLDER));
    let pkg = scan.packages.iter().find(|p| p.id == package)?;
    let item = pkg.files.iter().find(|f| {
        f.kind == Kind::Theme
            && f.path
                .file_stem()
                .is_some_and(|s| s == std::ffi::OsStr::new(stem))
    })?;
    read_manifest(&pkg.manifest)?;
    let file = open_plain(&item.path, FILE_DEPTH).ok()?;
    let theme = themes::load_from(file, item.name.clone()).ok()?;
    theme_entry(package, stem, theme).ok()
}

/// A language that clashes with one already loaded (the user's own), for
/// the shell to report after merging.
pub fn clash(package: &str, name: &str) -> ExtError {
    ExtError {
        package: package.to_owned(),
        reason: Reason::Clash {
            name: name.to_owned(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use text3_language::user::ErrorKind;

    const MANIFEST_OK: &str = "format = 1\nname = Demo\nversion = 1.0\n";

    fn pkg(root: &Path, id: &str) -> PathBuf {
        let d = root.join(id);
        fs::create_dir_all(&d).unwrap();
        fs::write(d.join(MANIFEST), MANIFEST_OK).unwrap();
        d
    }

    fn put(dir: &Path, sub: &str, file: &str, text: impl AsRef<[u8]>) {
        let d = dir.join(sub);
        fs::create_dir_all(&d).unwrap();
        fs::write(d.join(file), text).unwrap();
    }

    #[test]
    fn missing_folder_is_free_and_empty() {
        let t = tempfile::tempdir().unwrap();
        assert!(!exists(t.path()));
        let l = load(&t.path().join(FOLDER));
        assert!(l.packages.is_empty() && l.errors.is_empty());
        assert_eq!(l.stamp, Stamp::default());
    }

    #[test]
    fn loads_languages_themes_and_lists_recipes() {
        let t = tempfile::tempdir().unwrap();
        let d = pkg(t.path(), "demo");
        put(&d, "languages", "a.language", "name = Ay\nextensions = ay");
        put(&d, "themes", "night.theme", "name = Night\ndark = true");
        put(&d, "recipes", "r.recipe", "anything text");
        let l = load(t.path());
        assert!(l.errors.is_empty(), "{:?}", l.errors);
        assert_eq!(l.packages.len(), 1);
        assert_eq!(l.packages[0].manifest.name, "Demo");
        assert_eq!(l.packages[0].recipes, ["r.recipe"]);
        assert_eq!(l.languages[0].language.name(), "Ay");
        assert_eq!(l.themes[0].id, "ext:demo/night");
        assert_eq!(l.themes[0].name, "Night (demo)");
    }

    #[test]
    fn manifest_is_exact() {
        let ok = |s: &str| parse_manifest(s);
        assert!(ok("format = 1\nname = A\nversion = 1").is_some());
        assert!(ok("# c\nformat=1\nname=\"A B\"\nversion=2\nauthor=Me\ndescription=x").is_some());
        for bad in [
            "name = A\nversion = 1",
            "format = 2\nname = A\nversion = 1",
            "format = 1\nname = A\nversion = 1\nrun = x",
            "format = 1\nname = A\nversion = 1\nname = B",
            "format = 1\nname = A",
            "format = 1\nname =\nversion = 1",
            "format = 1\nname = A\nversion = 1\nx",
            &format!("format = 1\nname = {}\nversion = 1", "n".repeat(41)),
            &format!("format = 1\nname = A\nversion = {}", "1".repeat(21)),
            &format!(
                "format = 1\nname = A\nversion = 1\ndescription = {}",
                "d".repeat(121)
            ),
            &format!(
                "format = 1\nname = A\nversion = 1\nauthor = {}",
                "a".repeat(61)
            ),
            "format = 1\nname = A\u{7}\nversion = 1",
        ] {
            assert!(ok(bad).is_none(), "{bad:?}");
        }
    }

    #[test]
    fn ids_are_plain() {
        assert!(valid_id("my-pack-1"));
        for bad in ["", "My", "a_b", "a b", "..", "a.b", &"a".repeat(33), "ä"] {
            assert!(!valid_id(bad), "{bad:?}");
        }
        assert!(valid_id(&"a".repeat(32)));
    }

    #[test]
    fn hostile_manifests_skip_only_their_package() {
        let t = tempfile::tempdir().unwrap();
        let r = t.path();
        pkg(r, "good");
        // Huge: past 4 KB.
        let d = pkg(r, "huge");
        fs::write(
            d.join(MANIFEST),
            format!("{MANIFEST_OK}#{}", "x".repeat(5000)),
        )
        .unwrap();
        // Deeper than two levels is ignored data.
        let d = pkg(r, "deep");
        fs::create_dir_all(d.join("languages/a/b/c")).unwrap();
        fs::write(d.join("languages/a/b/c/x.language"), "name = Deep").unwrap();
        // Unknown key, non-UTF-8, missing.
        let d = pkg(r, "keys");
        fs::write(d.join(MANIFEST), format!("{MANIFEST_OK}command = rm\n")).unwrap();
        let d = pkg(r, "latin");
        fs::write(d.join(MANIFEST), b"format = 1\nname = Caf\xe9\nversion = 1").unwrap();
        fs::create_dir_all(r.join("nomanifest")).unwrap();
        // Bad ids.
        fs::create_dir_all(r.join("Bad_Id")).unwrap();
        fs::create_dir_all(r.join("a b")).unwrap();
        let l = load(r);
        let ids: Vec<_> = l.packages.iter().map(|p| p.id.as_str()).collect();
        assert_eq!(ids, ["deep", "good"]);
        assert!(l.languages.is_empty(), "depth 2 only");
        let bad = |id: &str| l.errors.iter().find(|e| e.package == id).map(|e| &e.reason);
        for id in ["huge", "keys", "latin", "nomanifest"] {
            assert_eq!(bad(id), Some(&Reason::Manifest), "{id}");
        }
        assert_eq!(bad("Bad_Id"), Some(&Reason::BadId));
        assert_eq!(bad("a b"), Some(&Reason::BadId));
    }

    #[test]
    fn caps_on_packages_files_and_sizes() {
        let t = tempfile::tempdir().unwrap();
        let r = t.path();
        for i in 0..34 {
            pkg(r, &format!("p{i:02}"));
        }
        let l = load(r);
        assert_eq!(l.packages.len(), MAX_PACKAGES);
        let over: Vec<_> = l
            .errors
            .iter()
            .filter(|e| {
                matches!(
                    e.reason,
                    Reason::Limit {
                        what: What::Packages,
                        ..
                    }
                )
            })
            .map(|e| e.package.as_str())
            .collect();
        assert_eq!(over, ["p32", "p33"]);

        let t = tempfile::tempdir().unwrap();
        let d = pkg(t.path(), "many");
        for i in 0..70 {
            put(&d, "recipes", &format!("r{i:02}.recipe"), "x");
        }
        let l = load(t.path());
        assert_eq!(l.packages[0].recipes.len(), MAX_FILES);
        let n = l
            .errors
            .iter()
            .filter(|e| {
                matches!(
                    e.reason,
                    Reason::Limit {
                        what: What::Files,
                        ..
                    }
                )
            })
            .count();
        assert_eq!(n, 1, "one line per package");

        let t = tempfile::tempdir().unwrap();
        let d = pkg(t.path(), "sizes");
        put(&d, "recipes", "ok.recipe", vec![b'x'; 256 * 1024]);
        put(&d, "recipes", "big.recipe", vec![b'x'; 256 * 1024 + 1]);
        put(&d, "recipes", "bin.recipe", b"\xff\xfe");
        put(&d, "languages", "big.language", "#".repeat(64 * 1024 + 1));
        put(&d, "themes", "big.theme", "#".repeat(64 * 1024 + 1));
        let l = load(t.path());
        assert_eq!(l.packages[0].recipes, ["ok.recipe"]);
        assert_eq!(l.errors.len(), 4, "{:?}", l.errors);
    }

    #[test]
    fn language_clashes_and_bad_files_are_reported() {
        let t = tempfile::tempdir().unwrap();
        let a = pkg(t.path(), "aa");
        put(&a, "languages", "x.language", "name = Same");
        put(&a, "languages", "sql.language", "name = SQL");
        put(&a, "languages", "bad.language", "name = B\nbogus = 1");
        let b = pkg(t.path(), "bb");
        put(&b, "languages", "y.language", "name = same");
        let l = load(t.path());
        assert_eq!(l.languages.len(), 1);
        assert_eq!(l.languages[0].package, "aa");
        let clashes: Vec<_> = l
            .errors
            .iter()
            .filter(|e| matches!(e.reason, Reason::Clash { .. }))
            .map(|e| e.package.as_str())
            .collect();
        assert_eq!(clashes, ["aa", "bb"], "built-in SQL and the later Same");
        assert!(l.errors.iter().any(|e| matches!(
            &e.reason,
            Reason::Language(FileError::Parse { error, .. })
                if error.kind == ErrorKind::UnknownKey("bogus".into())
        )));
    }

    #[cfg(unix)]
    #[test]
    fn symlinks_are_never_followed() {
        use std::os::unix::fs::symlink;
        let t = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        fs::write(outside.path().join("o.theme"), "name = Out").unwrap();
        fs::write(outside.path().join(MANIFEST), MANIFEST_OK).unwrap();
        fs::create_dir_all(outside.path().join("languages")).unwrap();
        fs::write(outside.path().join("languages/z.language"), "name = Z").unwrap();
        // A package that is a link.
        symlink(outside.path(), t.path().join("linked")).unwrap();
        let d = pkg(t.path(), "real");
        put(&d, "themes", "ok.theme", "name = Ok");
        symlink(
            outside.path().join("o.theme"),
            d.join("themes").join("evil.theme"),
        )
        .unwrap();
        // A folder link.
        symlink(outside.path().join("languages"), d.join("languages")).unwrap();
        // A manifest link.
        let m = pkg(t.path(), "manifestlink");
        fs::remove_file(m.join(MANIFEST)).unwrap();
        symlink(outside.path().join(MANIFEST), m.join(MANIFEST)).unwrap();
        let l = load(t.path());
        let ids: Vec<_> = l.packages.iter().map(|p| p.id.as_str()).collect();
        assert_eq!(ids, ["real"]);
        assert_eq!(l.themes.len(), 1);
        assert!(l.languages.is_empty());
        let links = l
            .errors
            .iter()
            .filter(|e| matches!(e.reason, Reason::Link { .. }))
            .count();
        assert_eq!(links, 3, "{:?}", l.errors);
        assert!(
            l.errors
                .iter()
                .any(|e| e.package == "manifestlink" && e.reason == Reason::Manifest)
        );
        // O_NOFOLLOW also stops a swap after the listing.
        assert!(open_plain(&d.join("themes/evil.theme"), FILE_DEPTH).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn a_folder_swapped_for_a_link_after_the_listing_is_not_read() {
        use std::os::unix::fs::symlink;
        // The category folder, the package folder and the root in turn.
        for swapped in ["demo/themes", "demo", ""] {
            let config = tempfile::tempdir().unwrap();
            let outside = tempfile::tempdir().unwrap();
            let root = config.path().join(FOLDER);
            for (dir, name) in [(root.as_path(), "Inside"), (outside.path(), "Outside")] {
                let p = pkg(dir, "demo");
                put(&p, "themes", "night.theme", &format!("name = {name}"));
            }
            let listed = scan(&root);
            let link = root.join(swapped);
            let link = link.components().collect::<PathBuf>();
            fs::rename(&link, config.path().join("moved")).unwrap();
            symlink(outside.path().join(swapped), &link).unwrap();
            let loaded = read(listed);
            assert!(loaded.themes.is_empty(), "{swapped:?}");
            assert!(!loaded.errors.is_empty(), "{swapped:?}");
        }
    }

    #[cfg(unix)]
    #[test]
    fn linked_extensions_root_does_not_load_outside_packages() {
        use std::os::unix::fs::symlink;
        let config = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        let package = pkg(outside.path(), "demo");
        put(&package, "themes", "night.theme", "name = Night");
        symlink(outside.path(), config.path().join(FOLDER)).unwrap();

        assert!(!exists(config.path()));
        let loaded = load(&config.path().join(FOLDER));
        assert!(loaded.packages.is_empty());
        assert!(loaded.themes.is_empty());
        assert_eq!(loaded.errors.len(), 1);
        assert_eq!(
            loaded.errors[0].reason,
            Reason::Link {
                file: FOLDER.to_owned()
            }
        );
        assert!(chosen_theme(Some(config.path()), Some("ext:demo/night")).is_none());
    }

    #[cfg(unix)]
    #[test]
    fn pipes_do_not_block() {
        let t = tempfile::tempdir().unwrap();
        let d = pkg(t.path(), "pipes");
        fs::create_dir_all(d.join("themes")).unwrap();
        let fifo = d.join("themes/p.theme");
        let made = std::process::Command::new("mkfifo").arg(&fifo).status();
        assert!(made.is_ok_and(|s| s.success()));
        let m = pkg(t.path(), "mfifo");
        fs::remove_file(m.join(MANIFEST)).unwrap();
        let made = std::process::Command::new("mkfifo")
            .arg(m.join(MANIFEST))
            .status();
        assert!(made.is_ok_and(|s| s.success()));
        let l = load(t.path());
        assert!(l.themes.is_empty());
        assert!(l.errors.iter().any(|e| e.package == "mfifo"));
    }

    #[test]
    fn stamp_changes_with_content_and_is_stable() {
        let t = tempfile::tempdir().unwrap();
        let d = pkg(t.path(), "s");
        put(&d, "themes", "a.theme", "name = A");
        let one = scan(t.path()).stamp().clone();
        assert_eq!(scan(t.path()).stamp(), &one);
        assert_eq!(load(t.path()).stamp, one);
        put(&d, "themes", "a.theme", "name = AB");
        assert_ne!(scan(t.path()).stamp(), &one);
    }

    #[test]
    fn chosen_theme_reads_only_its_file() {
        let t = tempfile::tempdir().unwrap();
        let cfg = t.path();
        let d = pkg(&cfg.join(FOLDER), "demo");
        put(&d, "themes", "night.theme", "name = Night");
        let e = chosen_theme(Some(cfg), Some("ext:demo/night")).unwrap();
        assert_eq!(e.name, "Night (demo)");
        for bad in [
            "user:x",
            "ext:demo",
            "ext:demo/../night",
            "ext:../demo/night",
            "ext:demo/missing",
            "ext:Demo/night",
            "ext:demo/NUL",
        ] {
            assert!(chosen_theme(Some(cfg), Some(bad)).is_none(), "{bad}");
        }
        assert!(chosen_theme(None, Some("ext:demo/night")).is_none());
    }

    #[test]
    fn labels_refuse_bidi_and_invisible_characters() {
        for c in ['\u{202E}', '\u{200B}', '\u{2066}', '\u{FEFF}', '\u{E0041}'] {
            for key in ["name", "version", "description", "author"] {
                let mut m = String::from("format = 1\nname = A\nversion = 1\n");
                if key == "name" || key == "version" {
                    m = m.replace(&format!("{key} = "), &format!("{key} = x{c}"));
                } else {
                    m.push_str(&format!("{key} = a{c}b\n"));
                }
                assert!(parse_manifest(&m).is_none(), "{key} {c:?}");
            }
        }
        // A theme whose name hides a reordering: skipped, and the label
        // shows the package id.
        let t = tempfile::tempdir().unwrap();
        let d = pkg(t.path(), "demo");
        put(&d, "themes", "evil.theme", "name = Night\u{202E}gnp\n");
        put(&d, "themes", "zw.theme", "name = Ni\u{200B}ght\n");
        put(&d, "themes", "ok.theme", "name = Night\n");
        let l = load(t.path());
        assert_eq!(l.themes.len(), 1);
        assert_eq!(l.themes[0].name, "Night (demo)");
        assert_eq!(l.errors.len(), 2, "{:?}", l.errors);
    }

    #[test]
    fn package_languages_cannot_take_over_bundled_files() {
        let t = tempfile::tempdir().unwrap();
        let d = pkg(t.path(), "demo");
        put(
            &d,
            "languages",
            "a.language",
            "name = Mine\nextensions = rs",
        );
        put(
            &d,
            "languages",
            "b.language",
            "name = Json2\nfilenames = package.json",
        );
        put(
            &d,
            "languages",
            "c.language",
            "name = Dock\nfilenames = Dockerfile",
        );
        put(
            &d,
            "languages",
            "d.language",
            "name = Fine\nextensions = zzz\nfilenames = my.conf2",
        );
        let l = load(t.path());
        let names: Vec<_> = l.languages.iter().map(|p| p.language.name()).collect();
        assert_eq!(names, ["Fine"]);
        let claimed = l
            .errors
            .iter()
            .filter(|e| matches!(e.reason, Reason::Claimed { .. }))
            .count();
        assert_eq!(claimed, 3, "{:?}", l.errors);
    }

    #[test]
    fn manifest_is_a_strict_subset_of_toml() {
        for bad in [
            "format = 1\nname = A # note\nversion = 1",
            "format = 1\nname = \"A\" # note\nversion = 1",
            "format = 1\nname = \"A\\n\"\nversion = 1",
            "format = 1\nname = 'A'\nversion = 1",
            "format = 1\nname = A \"b\"\nversion = 1",
            "format = 1\nname = \"A\nversion = 1",
            "format = 1\n[table]\nname = A\nversion = 1",
            "format = 1\nname = [A]\nversion = 1",
            "format = 1\nname = A\nversion = 1\nauthor = \"x\"y\"",
        ] {
            assert!(parse_manifest(bad).is_none(), "{bad:?}");
        }
        let m = parse_manifest("format = 1\nname = C# tools\nversion = 1").unwrap();
        assert_eq!(m.name, "C# tools", "a # inside a word is text");
    }

    #[test]
    fn recipes_have_a_total_cap_and_are_checked_in_pieces() {
        let t = tempfile::tempdir().unwrap();
        let d = pkg(t.path(), "demo");
        for i in 0..24 {
            put(
                &d,
                "recipes",
                &format!("r{i:02}.recipe"),
                vec![b'x'; 256 * 1024],
            );
        }
        let l = load(t.path());
        assert_eq!(l.packages[0].recipes.len(), 16, "4 MiB fits exactly");
        let over = l
            .errors
            .iter()
            .filter(|e| {
                matches!(
                    e.reason,
                    Reason::Limit {
                        what: What::RecipeMb,
                        ..
                    }
                )
            })
            .count();
        assert_eq!(over, 1);
        // A multi-byte character cut by the read piece is still valid.
        let t = tempfile::tempdir().unwrap();
        let d = pkg(t.path(), "demo");
        let mut text = "a".repeat(8191);
        text.push_str("ääää");
        put(&d, "recipes", "ok.recipe", &text);
        let mut bad = text.clone().into_bytes();
        bad.extend_from_slice(&[0xC3]);
        put(&d, "recipes", "cut.recipe", bad);
        let l = load(t.path());
        assert_eq!(l.packages[0].recipes, ["ok.recipe"]);
        assert_eq!(l.errors.len(), 1);
    }

    #[test]
    fn a_chosen_theme_follows_the_same_caps_and_link_rules() {
        let t = tempfile::tempdir().unwrap();
        let cfg = t.path();
        let d = pkg(&cfg.join(FOLDER), "demo");
        put(&d, "themes", "night.theme", "name = Night");
        for i in 0..MAX_FILES {
            put(
                &d,
                "languages",
                &format!("l{i:02}.language"),
                format!("name = L{i}"),
            );
        }
        // Languages are listed first, so the theme is file 65: not loaded.
        assert!(chosen_theme(Some(cfg), Some("ext:demo/night")).is_none());
        assert!(chosen_theme(Some(cfg), Some("ext:demo/a:b")).is_none());
        assert!(chosen_theme(Some(cfg), Some("ext:demo/a\\b")).is_none());
        #[cfg(unix)]
        {
            let t = tempfile::tempdir().unwrap();
            let cfg = t.path();
            let outside = tempfile::tempdir().unwrap();
            fs::write(outside.path().join("night.theme"), "name = Night").unwrap();
            let d = pkg(&cfg.join(FOLDER), "demo");
            std::os::unix::fs::symlink(outside.path(), d.join("themes")).unwrap();
            assert!(chosen_theme(Some(cfg), Some("ext:demo/night")).is_none());
        }
    }
}
