//! Extension packages, step 1 (#942, ADR 0007): data only. A package is a
//! folder `<config>/extensions/<id>/` with a `package.toml` and the
//! folders `languages` (`.language` files), `themes` (`.theme` files) and
//! `recipes` (`.t3recipe.json` files). No code runs, nothing is fetched and no
//! path, URL or command in a manifest is ever followed: unknown manifest
//! keys are an error.
//!
//! The first frame costs one `metadata()` call on `extensions/`
//! ([`exists`]); the folder is listed and read on a background thread
//! only if it is there. Languages and themes use the parsers of the
//! user's own `.language` and `.theme` files; their size limits win when
//! lower than the package's. Recipes (#956) are parsed here and listed
//! with the user's own; one runs only when the user picks it.
//!
//! Limits, G6: manifest 4 KB, 32 packages, 64 files per package, 64 KB
//! per file, folders two levels deep, and no symbolic links anywhere
//! (never followed; opened with `O_NOFOLLOW` where the system has it).

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::SystemTime;

use text3_app::extinstall::{self, KEPT, MANIFEST, open_plain};
pub use text3_app::extinstall::{FOLDER, MAX_PACKAGES, valid_id};
use text3_app::languages::{self, FileError};
use text3_app::recipes;
use text3_app::settings::ExtensionsOff;
use text3_language::user;
use text3_language::{Lang, UserLanguage};

use crate::themes::{self, ThemeEntry, ThemeError};

pub const MAX_FILES: usize = 64;
pub const MAX_FILE_KB: u64 = 64;
pub const MAX_MANIFEST_KB: u64 = 4;
/// Recipe files read in one scan, together.
pub const MAX_RECIPE_MB: u64 = 4;
/// Entries looked at in one folder; more is an error, never a long read.
const MAX_ENTRIES: usize = 512;
const MAX_NAME: usize = 40;
const MAX_VERSION: usize = 20;
pub const MAX_DESCRIPTION: usize = 120;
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
    /// Megabytes of a package being installed.
    Mb,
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
    /// A recipe file that is not UTF-8 text of at most 64 KB.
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

/// A package whose manifest is valid, turned off or not.
#[derive(Debug, Clone)]
pub struct Package {
    pub id: String,
    pub manifest: Manifest,
    /// Its recipes for the palette, invalid ones too: picking one says why.
    pub recipes: Vec<recipes::Entry>,
    /// Its files by kind: languages, themes, recipes.
    pub counts: [usize; 3],
    /// Over the files, when [`Options::hash`] asked for it: `None` inside
    /// when an install would not take the folder as it is.
    pub hash: Option<Option<extinstall::Hash>>,
}

/// A folder that is no package Text³ can use (#945).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Broken {
    /// The folder's name.
    pub package: String,
    /// It is a plain folder with a valid id, so Remove can take it.
    pub removable: bool,
}

/// How to read the packages.
#[derive(Debug, Clone, Default)]
pub struct Options {
    /// Packages turned off: only the manifest is used.
    pub off: ExtensionsOff,
    /// Hash each package, for the settings page.
    pub hash: bool,
}

/// The result of reading the folder.
#[derive(Debug, Default)]
pub struct Loaded {
    pub packages: Vec<Package>,
    pub broken: Vec<Broken>,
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
        (Kind::Language, "languages", ".language"),
        (Kind::Theme, "themes", ".theme"),
        (Kind::Recipe, "recipes", recipes::SUFFIX),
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
    dir: PathBuf,
    packages: Vec<PackageScan>,
    errors: Vec<ExtError>,
    stamp: Stamp,
}

impl Scan {
    pub fn stamp(&self) -> &Stamp {
        &self.stamp
    }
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
    let mut out = Scan {
        dir: dir.to_owned(),
        ..Scan::default()
    };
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
        let mut id = name_of(&path);
        // A replacement that stopped half way (#943): the kept copy is the
        // package until `<id>` is there.
        if let Some(stem) = id.strip_suffix(KEPT).filter(|s| valid_id(s)) {
            if extinstall::folder_of(dir, stem).as_deref() != Some(&*path) {
                continue;
            }
            id = stem.to_owned();
        }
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
            if !name.ends_with(ext) || name.len() == ext.len() {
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
pub fn read(scan: Scan, options: &Options) -> Loaded {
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
        let counts = Kind::ALL.map(|(k, ..)| pkg.files.iter().filter(|f| f.kind == k).count());
        let hash = pkg
            .manifest
            .parent()
            .filter(|_| options.hash)
            .map(extinstall::hash_folder);
        let mut found = Vec::new();
        if !options.off.has(&pkg.id) {
            for f in pkg.files {
                read_file(&pkg.id, f, &mut found, &mut recipe_bytes, &mut out);
            }
        }
        out.packages.push(Package {
            id: pkg.id,
            manifest,
            recipes: found,
            counts,
            hash,
        });
    }
    for e in &out.errors {
        let known = out.packages.iter().any(|p| p.id == e.package)
            || out.broken.iter().any(|b| b.package == e.package);
        if !known {
            let removable = valid_id(&e.package)
                && extinstall::folder_of(&scan.dir, &e.package)
                    .and_then(|p| std::fs::symlink_metadata(p).ok())
                    .is_some_and(|m| m.is_dir());
            out.broken.push(Broken {
                package: e.package.clone(),
                removable,
            });
        }
    }
    out
}

/// What the install dialog says about a copy that passed.
#[derive(Debug, Clone)]
pub struct Info {
    pub manifest: Manifest,
    pub languages: usize,
    pub themes: usize,
    pub recipes: usize,
    /// The version installed now, when another one is and it can be read.
    pub old_version: Option<String>,
}

/// Judge the copy of the package `id`, alone in `dir`, with the loader:
/// whatever start-up would only skip refuses the whole package (#943).
pub fn check_copy(dir: &Path, id: &str) -> Result<Info, Reason> {
    let mut loaded = load(dir);
    if let Some(e) = loaded.errors.into_iter().next() {
        return Err(e.reason);
    }
    let package = loaded.packages.pop().filter(|p| p.id == id);
    let package = package.ok_or(Reason::Manifest)?;
    if let Some(bad) = package.recipes.iter().find(|r| r.recipe.is_err()) {
        return Err(Reason::Recipe {
            file: name_of(&bad.path),
        });
    }
    Ok(Info {
        languages: loaded.languages.len(),
        themes: loaded.themes.len(),
        recipes: package.recipes.len(),
        manifest: package.manifest,
        old_version: None,
    })
}

/// The version of the package in `folder`, if its manifest is valid.
pub fn version_in(folder: &Path) -> Option<String> {
    read_manifest(&folder.join(MANIFEST)).map(|m| m.version)
}

/// List and read `dir`.
pub fn load(dir: &Path) -> Loaded {
    read(scan(dir), &Options::default())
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

/// A recipe file's text: UTF-8, at most [`MAX_FILE_KB`].
fn recipe_text(path: &Path) -> Option<String> {
    let bytes = read_bounded(path, FILE_DEPTH, MAX_FILE_KB).ok()?;
    if bytes.len() as u64 > MAX_FILE_KB * 1024 {
        return None;
    }
    String::from_utf8(bytes).ok()
}

fn read_file(
    package: &str,
    f: FileItem,
    found: &mut Vec<recipes::Entry>,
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
                    Ok(mut entry) => {
                        // Here, not for the theme read before the first
                        // frame (#966).
                        entry.low_contrast = themes::low_contrast(entry.palette);
                        out.themes.push(entry);
                    }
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
                match recipe_text(&f.path) {
                    Some(text) if text.len() as u64 <= cap - *recipe_bytes => {
                        *recipe_bytes += text.len() as u64;
                        found.push(recipes::package_entry(f.path, package, &text));
                    }
                    Some(_) => {
                        // The file was checked, but accepting it would cross
                        // the total. Stop reading subsequent recipes.
                        *recipe_bytes = cap;
                        fail(Reason::Limit {
                            max: MAX_RECIPE_MB as usize,
                            what: What::RecipeMb,
                        });
                    }
                    None => fail(Reason::Recipe { file: f.name }),
                }
            }
        }
    }
    out.errors.append(&mut errors);
}

/// The package of the theme id `ext:<package>/<stem>`.
pub fn theme_package(id: &str) -> Option<&str> {
    Some(id.strip_prefix("ext:")?.split_once('/')?.0)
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

    /// `examples/extensions/server-config` (#1013): the package people
    /// copy gives each kind of file its language and colours. Other `.conf` files are left alone.
    #[test]
    fn the_example_package_colours_server_files() {
        use text3_language::{Highlighter, Language, Style};
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/extensions");
        let l = load(&dir);
        let langs: Vec<_> = l.languages.iter().map(|p| p.language.clone()).collect();
        let of = |name: &str| user::detect(&langs, Path::new(name)).map(|l| l.name());
        for (name, lang) in [
            ("etc/nginx/nginx.conf", Some("Nginx")),
            ("site.nginx", Some("Nginx")),
            (".htaccess", Some("Apache")),
            ("httpd.conf", Some("Apache")),
            ("apache2.conf", Some("Apache")),
            (".env", Some("Dotenv")),
            (".env.local", Some("Dotenv")),
            (".env.example", Some("Dotenv")),
            ("prod.env", Some("Dotenv")),
            ("my.conf", None),
            ("environment", None),
        ] {
            assert_eq!(of(name), lang, "{name}");
        }
        let analyze = |name: &str, text: &str| {
            let lang = user::detect(&langs, Path::new(name)).unwrap().clone();
            Highlighter::new()
                .analyze(Language::User(lang), text.to_owned(), None, None)
                .unwrap()
        };
        let nginx = "server {  # main\n  listen 80;\n  return 301 \"https://a\";\n  \
                     set_real_ip_from $host;\n  gzip on;\n}\n";
        for (file, text, styled) in [
            (
                "nginx.conf",
                nginx,
                &[
                    ("server", Style::Keyword),
                    ("# main", Style::Comment),
                    ("listen", Style::Function),
                    ("80", Style::Number),
                    ("\"https://a\"", Style::String),
                    ("host", Style::Type),
                ][..],
            ),
            (
                ".htaccess",
                "# Site\n<IfModule mod_rewrite.c>\nrewriteengine On\nErrorDocument 404 \"no\"\n",
                &[
                    ("# Site", Style::Comment),
                    ("IfModule", Style::Keyword),
                    ("rewriteengine", Style::Function),
                    ("\"no\"", Style::String),
                ],
            ),
            (
                ".env",
                "# Keys\nexport NAME=\"a b\"\nOTHER='c'\n",
                &[
                    ("# Keys", Style::Comment),
                    ("export", Style::Keyword),
                    ("\"a b\"", Style::String),
                    ("'c'", Style::String),
                ],
            ),
        ] {
            let syntax = analyze(file, text);
            for (word, style) in styled {
                assert!(
                    syntax
                        .spans()
                        .iter()
                        .any(|s| &text[s.range.clone()] == *word && s.style == *style),
                    "{file}: {word}"
                );
            }
        }
        let styles = |file: &str, text: &str, word: &str| {
            let syntax = analyze(file, text);
            let spans = syntax.spans().iter();
            spans
                .filter(|s| text[s.range.clone()].contains(word))
                .map(|s| s.style)
                .collect::<Vec<_>>()
        };
        let name = "server_name a.example;\n";
        assert_eq!(styles("nginx.conf", name, "server_name"), [Style::Function]);
        let path = "include /etc/nginx/mime.types;\nroot /srv/user/http;\n";
        for word in ["types", "user", "http"] {
            assert_eq!(styles("nginx.conf", path, word), [], "{word} in a path");
        }
        let key = "KEY=\"-----BEGIN\nexport\n-----END\"\nexport A=1\n";
        assert_eq!(styles(".env", key, "BEGIN\nexport"), [Style::String]);
        assert_eq!(
            styles(".env", key, "export"),
            [Style::String, Style::Keyword]
        );
        assert_eq!(of(".env.prod"), Some("Dotenv"));
        for (file, value) in [
            (".env", "PASSWORD=abc#123\nCOLOR=#ff0000\n"),
            (
                ".htaccess",
                "RewriteRule ^old$ /page#top [NE] # no comment\n",
            ),
            ("nginx.conf", "return 301 https://x.example/#/a;\n"),
        ] {
            let comment = analyze(file, value).spans().to_vec();
            assert!(comment.iter().all(|s| s.style != Style::Comment), "{file}");
        }
        assert_eq!(styles(".env", "A=1 # why\n", "# why"), [Style::Comment]);
        let folds = analyze("nginx.conf", nginx).folds().to_vec();
        assert!(folds.len() == 1 && folds[0] == (0..5), "{folds:?}");
    }

    /// The packages of text3.app/extensions.html (#1146), packed as the
    /// website packs them: each installs without a report, and the SHA-256
    /// on the page is the one shown before installing.
    #[cfg(not(windows))] // Python is not `python3` there.
    #[test]
    fn the_website_packages_install() {
        let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../website/extensions.py");
        let t = tempfile::tempdir().unwrap();
        let zips = t.path().join("zips");
        let out = std::process::Command::new("python3")
            .arg("-B")
            .arg(script)
            .arg(&zips)
            .output()
            .expect("python3");
        assert!(out.status.success(), "{out:?}");
        let listed = String::from_utf8(out.stdout).unwrap();
        assert!(listed.lines().count() >= 5, "{listed}");
        for line in listed.lines() {
            let (hash, id) = line.split_once(' ').unwrap();
            let config = t.path().join(id);
            fs::create_dir(&config).unwrap();
            let zip = extinstall::Source::Archive(zips.join(format!("{id}.zip")));
            let ready = extinstall::prepare(&config, &zip, check_copy).unwrap();
            let shown: String = ready.hash.iter().map(|b| format!("{b:02x}")).collect();
            assert_eq!((ready.id.as_str(), shown.as_str()), (id, hash));
            extinstall::commit(ready).unwrap();
            let l = load(&config.join(FOLDER));
            assert!(l.errors.is_empty(), "{id}: {:?}", l.errors);
        }
    }

    /// The example packages install from their folders, on every system
    /// (what each `.zip` holds is tested above).
    #[test]
    fn the_example_folders_install() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/extensions");
        for (id, counts) in [
            ("api-and-cloud", (3, 0, 0)),
            ("ledger-themes", (0, 2, 0)),
            ("list-tools", (0, 0, 5)),
            ("log-files", (1, 0, 0)),
            ("server-config", (3, 0, 0)),
            ("style-sheets", (2, 0, 0)),
        ] {
            let t = tempfile::tempdir().unwrap();
            let folder = extinstall::Source::Folder(dir.join(id));
            let ready = extinstall::prepare(t.path(), &folder, check_copy).unwrap();
            let m = &ready.meta;
            assert_eq!((m.languages, m.themes, m.recipes), counts, "{id}");
            assert_eq!(extinstall::hash_folder(&dir.join(id)), Some(ready.hash));
        }
    }

    /// Every example package loads beside the others, and its languages
    /// colour a sample.
    #[test]
    fn the_example_packages_do_what_they_say() {
        use text3_language::{Highlighter, Language, Style};
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/extensions");
        let l = load(&dir);
        assert!(l.errors.is_empty(), "{:?}", l.errors);
        let langs: Vec<_> = l.languages.iter().map(|p| p.language.clone()).collect();
        for (file, text, styled) in [
            (
                "a.proto",
                "// Who\nmessage User {\n  optional string name = 1;\n}\n",
                &[
                    ("// Who", Style::Comment),
                    ("message", Style::Keyword),
                    ("string", Style::Type),
                    ("1", Style::Number),
                ][..],
            ),
            (
                "a.graphql",
                "\"\"\"\nA \"user\"\n\"\"\"\ntype User {\n  id: ID! # key\n}\n",
                &[
                    ("\"\"\"\nA \"user\"\n\"\"\"", Style::String),
                    ("type", Style::Keyword),
                    ("ID", Style::Type),
                    ("# key", Style::Comment),
                ],
            ),
            (
                "main.tf",
                "variable \"zone\" {\n  type = string // one\n  default = lower(\"A\")\n}\n",
                &[
                    ("variable", Style::Keyword),
                    ("\"zone\"", Style::String),
                    ("string", Style::Type),
                    ("// one", Style::Comment),
                    ("lower", Style::Function),
                ],
            ),
            (
                "app.log",
                "2026-12-30 ERROR it's \"down\"\nWARN slow\nInfo up\ndebug x\n",
                &[
                    ("ERROR", Style::Keyword),
                    ("\"down\"", Style::String),
                    ("WARN", Style::Type),
                    ("Info", Style::Function),
                    ("debug", Style::Constant),
                ],
            ),
            (
                "a.scss",
                "@use \"a\"; // it's\n@mixin m($x: 1px) {\n  background: url(http://a.example/b.png);\n  width: math.div($x, 2) !default;\n  .menu-to { color: null; }\n}\n",
                &[
                    ("use", Style::Keyword),
                    ("\"a\"", Style::String),
                    ("// it's", Style::Comment),
                    ("mixin", Style::Keyword),
                    ("background", Style::Type),
                    ("div", Style::Function),
                    ("default", Style::Keyword),
                    ("null", Style::Constant),
                ],
            ),
            (
                "a.sass",
                "=box\n  margin-top: 2px\n  // why\n  @include wide\n",
                &[
                    ("margin-top", Style::Type),
                    ("// why", Style::Comment),
                    ("include", Style::Keyword),
                ],
            ),
            (
                "a.less",
                "@import (reference) \"a\";\n.m() when (default()) {\n  color: darken(@c, 10%); /* it's */\n}\n",
                &[
                    ("import", Style::Keyword),
                    ("reference", Style::Keyword),
                    ("when", Style::Keyword),
                    ("color", Style::Type),
                    ("darken", Style::Function),
                    ("/* it's */", Style::Comment),
                ],
            ),
        ] {
            let lang = user::detect(&langs, Path::new(file)).expect(file).clone();
            let syntax = Highlighter::new()
                .analyze(Language::User(lang), text.to_owned(), None, None)
                .unwrap();
            for (word, style) in styled {
                let mut spans = syntax.spans().iter();
                assert!(
                    spans.any(|s| &text[s.range.clone()] == *word && s.style == *style),
                    "{file}: {word}"
                );
            }
        }
        // An address is no comment, and a class is no keyword for a part of
        // its name.
        let scss = user::detect(&langs, Path::new("a.scss")).unwrap().clone();
        let text = "a { b: url(http://a.example/b.png); }\n.menu-to {}\n";
        let syntax = Highlighter::new()
            .analyze(Language::User(scss), text.to_owned(), None, None)
            .unwrap();
        assert!(syntax.spans().is_empty(), "{:?}", syntax.spans());
        for (file, input, output) in [
            ("clean-list", "b \n\na\nb\n", "b\na\n"),
            ("numbered-list", "file10\n\nfile2\n", "file2\nfile10\n"),
            ("newest-first", "1\n\n2\n", "2\n1\n"),
            ("variable-names", "api key\napiKey\n", "API_KEY\n"),
            ("url-to-json", "%7B%22a%22%3A1%7D", "{\n  \"a\": 1\n}"),
        ] {
            let path = dir.join(format!("list-tools/recipes/{file}.t3recipe.json"));
            let recipe = text3_tools::recipe::parse(&fs::read_to_string(path).unwrap()).unwrap();
            let input = [input.to_owned()];
            let got = text3_tools::recipe::run(&recipe, &input, &|_| "\n", &|| false).unwrap();
            assert_eq!(got, [output], "{file}");
        }
    }

    /// The wiki's minimal package (#945) installs as written.
    #[test]
    fn the_wiki_example_is_a_valid_package() {
        let page = include_str!("../../../docs/wiki/Extension-packages.md");
        let section = page.split("## A minimal package").nth(1).unwrap();
        let section = section.split("\n## ").next().unwrap();
        let t = tempfile::tempdir().unwrap();
        let folder = t.path().join("my-first-pack");
        // "`path`:", then the file's text in a fence.
        let parts: Vec<&str> = section.split("```").collect();
        for [name, text] in parts.as_chunks().0 {
            let name = name.trim_end().strip_suffix("`:").unwrap();
            let file = folder.join(name.rsplit('`').next().unwrap());
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, text.trim_start()).unwrap();
        }
        let info = check_copy(t.path(), "my-first-pack").unwrap();
        assert_eq!((info.languages, info.themes, info.recipes), (1, 1, 0));
        assert_eq!(info.manifest.name, "My first pack");
    }

    /// A package that is off (#945): its files are counted, not read.
    #[test]
    fn a_package_that_is_off_has_only_its_manifest_read() {
        let t = tempfile::tempdir().unwrap();
        for id in ["on", "off"] {
            let themes = pkg(t.path(), id).join("themes");
            fs::create_dir(&themes).unwrap();
            fs::write(themes.join("bad.theme"), "?").unwrap();
        }
        let mut options = Options::default();
        options.off.ids.insert("off".into());
        let l = read(scan(t.path()), &options);
        assert_eq!(l.packages.len(), 2);
        assert!(l.packages.iter().all(|p| p.counts == [0, 1, 0]));
        let wrong: Vec<_> = l.errors.iter().map(|e| e.package.as_str()).collect();
        assert_eq!(wrong, ["on"]);
        assert!(l.broken.is_empty());
    }

    const MANIFEST_OK: &str = "format = 1\nname = Demo\nversion = 1.0\n";

    fn pkg(root: &Path, id: &str) -> PathBuf {
        let d = root.join(id);
        fs::create_dir_all(&d).unwrap();
        fs::write(d.join(MANIFEST), MANIFEST_OK).unwrap();
        d
    }

    const TIDY: &str = r#"{"version":1,"name":"Tidy","steps":[{"id":"lines.trim_trailing"}]}"#;

    fn names(l: &Loaded) -> Vec<&str> {
        l.packages[0].recipes.iter().map(|e| &e.name[..]).collect()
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

    /// #943: a replacement that stopped half way.
    #[test]
    fn a_kept_copy_loads_only_while_the_package_is_missing() {
        let t = tempfile::tempdir().unwrap();
        // The user's own copy is not a package.
        pkg(t.path(), "mine.old");
        let l = load(t.path());
        assert!(l.packages.is_empty());
        assert_eq!(l.errors[0].reason, Reason::BadId);
        fs::remove_dir_all(t.path().join("mine.old")).unwrap();
        let d = pkg(t.path(), &format!("demo{KEPT}"));
        put(&d, "themes", "night.theme", "name = Night\ndark = true");
        let l = load(t.path());
        assert!(l.errors.is_empty(), "{:?}", l.errors);
        assert_eq!(l.themes[0].id, "ext:demo/night");
        pkg(t.path(), "demo");
        let l = load(t.path());
        assert!(l.errors.is_empty() && l.themes.is_empty());
        assert_eq!(l.packages.len(), 1);
    }

    #[test]
    fn loads_languages_themes_and_lists_recipes() {
        let t = tempfile::tempdir().unwrap();
        let d = pkg(t.path(), "demo");
        put(&d, "languages", "a.language", "name = Ay\nextensions = ay");
        put(&d, "themes", "night.theme", "name = Night\ndark = true");
        put(&d, "recipes", "r.t3recipe.json", TIDY);
        let l = load(t.path());
        assert!(l.errors.is_empty(), "{:?}", l.errors);
        assert_eq!(l.packages.len(), 1);
        assert_eq!(l.packages[0].manifest.name, "Demo");
        assert_eq!(l.packages[0].recipes[0].display(), "Tidy (demo)");
        assert!(l.packages[0].recipes[0].recipe.is_ok());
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
            put(&d, "recipes", &format!("r{i:02}.t3recipe.json"), "x");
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
        put(&d, "recipes", "ok.t3recipe.json", vec![b'x'; 64 * 1024]);
        put(
            &d,
            "recipes",
            "big.t3recipe.json",
            vec![b'x'; 64 * 1024 + 1],
        );
        put(&d, "recipes", "bin.t3recipe.json", b"\xff\xfe");
        put(&d, "languages", "big.language", "#".repeat(64 * 1024 + 1));
        put(&d, "themes", "big.theme", "#".repeat(64 * 1024 + 1));
        let l = load(t.path());
        assert_eq!(names(&l), ["ok"]);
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
                put(&p, "themes", "night.theme", format!("name = {name}"));
            }
            let listed = scan(&root);
            let link = root.join(swapped);
            let link = link.components().collect::<PathBuf>();
            fs::rename(&link, config.path().join("moved")).unwrap();
            symlink(outside.path().join(swapped), &link).unwrap();
            let loaded = read(listed, &Options::default());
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
    fn recipes_have_a_total_cap() {
        let t = tempfile::tempdir().unwrap();
        // 4 MB of recipes fit: one full package of 64 KB files.
        for id in ["a", "b"] {
            let d = pkg(t.path(), id);
            for i in 0..MAX_FILES {
                put(
                    &d,
                    "recipes",
                    &format!("r{i:02}.t3recipe.json"),
                    vec![b'x'; 64 * 1024],
                );
            }
        }
        let l = load(t.path());
        let counts: Vec<_> = l.packages.iter().map(|p| p.recipes.len()).collect();
        assert_eq!(counts, [MAX_FILES, 0]);
        let over: Vec<_> = l
            .errors
            .iter()
            .map(|e| (&e.package[..], &e.reason))
            .collect();
        let limit = Reason::Limit {
            max: MAX_RECIPE_MB as usize,
            what: What::RecipeMb,
        };
        assert_eq!(over, [("b", &limit)], "one line");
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
