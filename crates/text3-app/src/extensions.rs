//! Extension packages (#942, ADR 0007). A package is a folder
//! `<config>/extensions/<id>/` with a `package.toml` and the folders
//! `languages` (`.language` files), `themes` (`.theme` files) and
//! `recipes` (`.t3recipe.json` files). It may also declare text commands:
//! `api = 1`, `command.N` names and `code/commands.wasm` (#1209). Code runs
//! only in a build with `extension-code`, when a command is picked (#1211); nothing is fetched and no path, URL or program named in a
//! manifest is ever followed: unknown manifest keys are an error. The
//! module is only listed here (size and time), never read.
//!
//! The first frame costs one `metadata()` call on `extensions/`
//! ([`exists`]); the folder is listed and read on a background thread
//! only if it is there. Languages and themes use the parsers of the
//! user's own `.language` and `.theme` files; their size limits win when
//! lower than the package's. Recipes (#956) are parsed here and listed
//! with the user's own; one runs only when the user picks it.
//!
//! Limits, G6: manifest 4 KB, 32 packages, 64 files per package, 64 KB
//! per file, one module of 4 MB beside them, folders two levels deep, and no symbolic links anywhere
//! (never followed; opened with `O_NOFOLLOW` where the system has it).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::SystemTime;

#[cfg(feature = "extension-code")]
use text3_app::extcode::Listed;
use text3_app::extinstall::{self, CODE, KEPT, MANIFEST, MAX_MODULE, MODULE, open_plain};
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
pub const MAX_COMMANDS: u8 = 16;
pub const MAX_COMMAND_NAME: usize = 40;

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
    /// `api` names a version this Text³ does not know.
    Api,
    /// `api`, `command.N` and the module do not fit together.
    Commands,
    /// The module is missing or larger than its limit.
    Module,
    /// The module does not start as a WebAssembly module does.
    NotWasm,
    /// Something else than the module in `code/`.
    Code {
        file: String,
    },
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
    /// Its text commands by their number, 1 to [`MAX_COMMANDS`], in that
    /// order. Nothing runs them yet (#1209).
    pub commands: Vec<(u8, String)>,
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
    /// The package as it was listed, when its commands can be run (#1211).
    #[cfg(feature = "extension-code")]
    pub code: Option<Listed>,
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
    /// Whether the module is there and within its limit, or why what is
    /// in `code` cannot be used.
    module: Result<bool, Reason>,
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
    list(dir, true)
}

/// [`scan`]; without `code` the module is not looked for.
fn list(dir: &Path, code: bool) -> Scan {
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
        let mut pkg = scan_package(&id, &path, &mut out.errors, &mut out.stamp);
        if code {
            pkg.module = scan_code(&path, &mut out.stamp);
        }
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
        module: Ok(false),
    }
}

/// The `code` folder of a package: metadata only, the module is not
/// opened. Everything in it is stamped, so that a change is noticed.
fn scan_code(package: &Path, stamp: &mut Stamp) -> Result<bool, Reason> {
    // By the listed names: a disk that ignores case also opens `Code` as
    // `code`. An install refuses such a name, so it is said here too.
    let named = std::fs::read_dir(package).into_iter().flatten();
    let mut named: Vec<_> = named
        .filter_map(Result::ok)
        .take(MAX_ENTRIES + 1)
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|n| n.eq_ignore_ascii_case(CODE))
        .collect();
    named.sort_unstable();
    if let Some(other) = named.iter().find(|n| *n != CODE) {
        stamp.0.push((package.join(other), 0, None));
        return Err(Reason::Code {
            file: other.clone(),
        });
    }
    if named.is_empty() {
        return Ok(false);
    }
    let dir = package.join(CODE);
    let Ok(meta) = std::fs::symlink_metadata(&dir) else {
        return Ok(false);
    };
    let link = meta.file_type().is_symlink();
    stamp
        .0
        .push((dir.clone(), if link { u64::MAX } else { 0 }, None));
    if link {
        return Err(Reason::Link { file: CODE.into() });
    }
    if !meta.is_dir() {
        return Err(Reason::Code { file: CODE.into() });
    }
    let (entries, truncated) = sorted_entries(&dir);
    if truncated {
        return Err(Reason::Limit {
            max: MAX_FILES,
            what: What::Files,
        });
    }
    let mut found = Ok(false);
    for path in entries {
        let name = name_of(&path);
        // What macOS leaves in a folder.
        if name == ".DS_Store" || name.starts_with("._") {
            continue;
        }
        let Ok(meta) = std::fs::symlink_metadata(&path) else {
            continue;
        };
        stamp
            .0
            .push((path.clone(), meta.len(), meta.modified().ok()));
        let file = format!("{CODE}/{name}");
        let wrong = if meta.file_type().is_symlink() {
            Some(Reason::Link { file })
        } else if file != MODULE || !meta.is_file() {
            Some(Reason::Code { file })
        } else if meta.len() > MAX_MODULE as u64 {
            Some(Reason::Module)
        } else {
            None
        };
        // The first thing that is wrong is what is said.
        if found.is_ok() {
            found = wrong.map_or(Ok(true), Err);
        }
    }
    found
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
///
/// Text commands (#1209) are `api = 1` and `command.1` to `command.16`,
/// each a name of 1 to 40 characters; one without the other is an error.
#[cfg(test)]
pub fn parse_manifest(text: &str) -> Option<Manifest> {
    manifest_of(text).ok()
}

/// Whether anything of `s` is seen: not white space, a control or blank
/// Braille character, or one of Unicode's Default_Ignorable_Code_Point
/// (DerivedCoreProperties.txt).
fn shows(s: &str) -> bool {
    s.chars().any(|c| {
        !(c.is_whitespace()
            || c.is_control()
            || matches!(
                c,
                '\u{00AD}'
                    | '\u{034F}'
                    | '\u{061C}'
                    | '\u{115F}'..='\u{1160}'
                    | '\u{17B4}'..='\u{17B5}'
                    | '\u{180B}'..='\u{180F}'
                    | '\u{200B}'..='\u{200F}'
                    | '\u{202A}'..='\u{202E}'
                    | '\u{2060}'..='\u{206F}'
                    | '\u{2800}'
                    | '\u{3164}'
                    | '\u{FE00}'..='\u{FE0F}'
                    | '\u{FEFF}'
                    | '\u{FFA0}'
                    | '\u{FFF0}'..='\u{FFF8}'
                    | '\u{1BCA0}'..='\u{1BCA3}'
                    | '\u{1D173}'..='\u{1D17A}'
                    | '\u{E0000}'..='\u{E0FFF}'
            ))
    })
}

/// A mark that could seem to close the quotation marks a command name is
/// shown in, in any interface language. Apostrophes close none of them.
fn quotation_mark(c: char) -> bool {
    matches!(
        c,
        '"' | '\u{00AB}'
            | '\u{00BB}'
            | '\u{201C}'..='\u{201F}'
            | '\u{2033}'
            | '\u{2036}'
            | '\u{300C}'..='\u{300F}'
            | '\u{301D}'..='\u{301F}'
            | '\u{FF02}'
            | '\u{FF62}'..='\u{FF63}'
    )
}

/// The number and the shown name of a `command.N = name` line.
fn command(n: &str, value: &str) -> Option<(u8, String)> {
    let number = command_number(n)?;
    // Like other package text: what hides or looks blank is gone.
    let name = recipes::clean_label_within(&value.replace('\u{2800}', " "), MAX_COMMAND_NAME);
    let fits = value.chars().count() <= MAX_COMMAND_NAME;
    (fits && shows(&name) && !value.contains(quotation_mark)).then_some((number, name))
}

/// The `N` of `command.N`, written plainly: 1 to [`MAX_COMMANDS`].
fn command_number(n: &str) -> Option<u8> {
    (1..=MAX_COMMANDS).find(|i| i.to_string() == n)
}

/// [`parse_manifest`], saying why.
fn manifest_of(text: &str) -> Result<Manifest, Reason> {
    const BAD: Reason = Reason::Manifest;
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let (mut format, mut name, mut version, mut description, mut author) =
        (None, None, None, None, None);
    let mut api = None;
    let mut commands = BTreeMap::new();
    // What is wrong in a well-formed file is said at its end: another
    // `api` comes first, as a newer format may have keys unknown here.
    let (mut other_api, mut wrong) = (false, None);
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (key, value) = line.split_once('=').ok_or(BAD)?;
        let (key, value) = (key.trim(), value.trim());
        let value = if let Some(rest) = value.strip_prefix('"') {
            let inner = rest.strip_suffix('"').ok_or(BAD)?;
            if inner.contains(['"', '\\']) {
                return Err(BAD);
            }
            inner
        } else {
            if value.starts_with(['\'', '[', '{']) || value.contains(['"', '\\']) {
                return Err(BAD);
            }
            if value.contains(" #") || value.contains("\t#") {
                return Err(BAD);
            }
            value
        };
        if value
            .chars()
            .any(|c| c.is_control() || user::bidi_or_invisible(c))
        {
            return Err(BAD);
        }
        if key == "api" && value != "1" {
            other_api = true;
            continue;
        }
        if let Some(n) = key.strip_prefix("command.") {
            let new = command(n, value)
                .is_some_and(|(number, name)| commands.insert(number, name).is_none());
            if !new {
                wrong.get_or_insert(Reason::Commands);
            }
            continue;
        }
        let (slot, max) = match key {
            "api" => (&mut api, 1),
            "format" => (&mut format, 1),
            "name" => (&mut name, MAX_NAME),
            "version" => (&mut version, MAX_VERSION),
            "description" => (&mut description, MAX_DESCRIPTION),
            "author" => (&mut author, MAX_AUTHOR),
            _ => {
                wrong.get_or_insert(BAD);
                continue;
            }
        };
        let blank = !value.is_empty() && !shows(value);
        if slot.is_some() || value.chars().count() > max || blank {
            wrong.get_or_insert(BAD);
            continue;
        }
        *slot = Some(value.to_owned());
    }
    if other_api {
        return Err(Reason::Api);
    }
    if let Some(wrong) = wrong {
        return Err(wrong);
    }
    if format.as_deref() != Some("1") {
        return Err(BAD);
    }
    let (name, version): (String, String) = (name.ok_or(BAD)?, version.ok_or(BAD)?);
    if name.is_empty() || version.is_empty() {
        return Err(BAD);
    }
    if api.is_some() == commands.is_empty() {
        return Err(Reason::Commands);
    }
    Ok(Manifest {
        name,
        version,
        description: description.unwrap_or_default(),
        author: author.unwrap_or_default(),
        commands: commands.into_iter().collect(),
    })
}

fn read_manifest(path: &Path) -> Result<Manifest, Reason> {
    let bytes = read_bounded(path, MANIFEST_DEPTH, MAX_MANIFEST_KB)
        .ok()
        .filter(|b| b.len() as u64 <= MAX_MANIFEST_KB * 1024)
        .and_then(|b| String::from_utf8(b).ok());
    manifest_of(&bytes.ok_or(Reason::Manifest)?)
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
        let manifest = match read_manifest(&pkg.manifest) {
            Ok(manifest) => manifest,
            Err(reason) => {
                out.errors.push(ExtError {
                    package: pkg.id,
                    reason,
                });
                continue;
            }
        };
        // The commands and the module come together; the rest of the
        // package is used either way.
        let wrong = match pkg.module {
            Err(reason) => Some(reason),
            Ok(false) if !manifest.commands.is_empty() => Some(Reason::Module),
            Ok(true) if manifest.commands.is_empty() => Some(Reason::Commands),
            Ok(_) => None,
        };
        #[cfg(feature = "extension-code")]
        let code = (wrong.is_none() && !manifest.commands.is_empty())
            .then(|| listed(&pkg.manifest, &out.stamp))
            .flatten();
        if let Some(reason) = wrong {
            out.errors.push(ExtError {
                package: pkg.id.clone(),
                reason,
            });
        }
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
            #[cfg(feature = "extension-code")]
            code,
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

/// The package whose manifest is at `manifest`, with its two files as
/// the listing saw them: a run is refused when they changed since (#1211).
#[cfg(feature = "extension-code")]
fn listed(manifest: &Path, stamp: &Stamp) -> Option<Listed> {
    let dir = manifest.parent()?;
    let of = |path: &Path| {
        let found = stamp.0.iter().find(|(p, ..)| p == path);
        found.map(|(_, len, time)| (*len, *time))
    };
    Some(Listed {
        dir: dir.to_owned(),
        manifest: of(manifest),
        module: Some(of(&dir.join(MODULE))?),
    })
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
    if !package.manifest.commands.is_empty() && !starts_as_wasm(&dir.join(id).join(MODULE)) {
        return Err(Reason::NotWasm);
    }
    Ok(Info {
        languages: loaded.languages.len(),
        themes: loaded.themes.len(),
        recipes: package.recipes.len(),
        manifest: package.manifest,
        old_version: None,
    })
}

/// Whether the file starts as a WebAssembly module of version 1 does
/// (WebAssembly Core Specification 2.0, 5.5 "Modules": magic and version).
/// Nothing more is looked at, and only when a package is installed.
fn starts_as_wasm(module: &Path) -> bool {
    use std::io::Read;
    let mut start = [0; 8];
    open_plain(module, FILE_DEPTH)
        .and_then(|mut f| f.read_exact(&mut start))
        .is_ok_and(|()| start == *b"\0asm\x01\0\0\0")
}

/// The version of the package in `folder`, if its manifest is valid.
pub fn version_in(folder: &Path) -> Option<String> {
    read_manifest(&folder.join(MANIFEST))
        .ok()
        .map(|m| m.version)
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
    let scan = list(&config_dir?.join(FOLDER), false);
    let pkg = scan.packages.iter().find(|p| p.id == package)?;
    let item = pkg.files.iter().find(|f| {
        f.kind == Kind::Theme
            && f.path
                .file_stem()
                .is_some_and(|s| s == std::ffi::OsStr::new(stem))
    })?;
    read_manifest(&pkg.manifest).ok()?;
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

    /// The pictures of text3.app/extensions.html (#1325) show what the
    /// packages really do: website/samples.json is made here from the files
    /// of website/samples/<package>/ with the app's own colours and recipes.
    /// After a change: `TEXT3_WRITE_SAMPLES=1 cargo test -p text3-app
    /// --bin text3 the_website_samples`.
    #[test]
    fn the_website_samples_are_what_the_app_does() {
        use text3_language::{Highlighter, Language, Style as S};
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let read = |path: &Path| fs::read_to_string(path).unwrap().replace("\r\n", "\n");
        // The samples are ASCII, so these are all that JSON escapes.
        let json = |text: &str| {
            assert!(text.is_ascii() && !text.contains(['\t', '\r']), "{text}");
            let text = text.replace('\\', "\\\\").replace('"', "\\\"");
            format!("\"{}\"", text.replace('\n', "\\n"))
        };
        let l = load(&root.join("examples/extensions"));
        let langs: Vec<_> = l.languages.iter().map(|p| p.language.clone()).collect();
        let mut out = Vec::new();
        for p in l.packages.iter().filter(|p| p.counts[1] == 0) {
            let id = &p.id;
            let files: Vec<_> = fs::read_dir(root.join("website/samples").join(id))
                .unwrap_or_else(|_| panic!("{id}: no sample"))
                .map(|f| f.unwrap().path())
                .filter(|f| !f.file_name().unwrap().to_str().unwrap().starts_with('.'))
                .collect();
            let [file] = &files[..] else {
                panic!("{id}: one sample, not {files:?}")
            };
            let text = read(file);
            assert!(text.lines().all(|l| l.len() <= 34), "{id}: a long line");
            let name = file.file_name().unwrap().to_str().unwrap();
            if p.counts[0] == 0 {
                let stem = file.file_stem().unwrap().to_str().unwrap();
                let recipe = root.join(format!(
                    "examples/extensions/{id}/recipes/{stem}.t3recipe.json"
                ));
                let recipe = text3_tools::recipe::parse(&read(&recipe)).unwrap();
                let before = [text.clone()];
                let after =
                    text3_tools::recipe::run(&recipe, &before, &|_| "\n", &|| false).unwrap();
                assert_ne!(after, before, "{id}");
                out.push(format!(
                    "{}: {{\"recipe\": {}, \"before\": {}, \"after\": {}}}",
                    json(id),
                    json(&recipe.name),
                    json(&text),
                    json(&after[0])
                ));
                continue;
            }
            let lang = user::detect(&langs, Path::new(name)).expect(name).clone();
            let own = |p: &&PackageLanguage| p.language.name() == lang.name();
            assert_eq!(&l.languages.iter().find(own).unwrap().package, id);
            let syntax = Highlighter::new()
                .analyze(Language::User(lang.clone()), text.clone(), None, None)
                .unwrap();
            // Every byte's colour key, then the runs of one key in a line.
            let mut keys = vec![""; text.len()];
            for s in syntax.spans() {
                let key = match s.style {
                    S::Keyword => "keyword",
                    S::String => "string",
                    S::Escape => "escape",
                    S::Comment => "comment",
                    S::Number | S::Constant => "number",
                    S::Function => "function",
                    S::Type => "type",
                    _ => "",
                };
                keys[s.range.clone()].fill(key);
            }
            let mut at = 0;
            let mut lines = Vec::new();
            for line in text.lines() {
                let here = &keys[at..at + line.len()];
                let mut runs = Vec::new();
                let mut from = 0;
                for run in here.chunk_by(|a, b| a == b) {
                    let part = &line[from..from + run.len()];
                    runs.push(format!("[{}, {}]", json(run[0]), json(part)));
                    from += run.len();
                }
                lines.push(format!("  [{}]", runs.join(", ")));
                at += line.len() + 1;
            }
            assert!(keys.iter().any(|k| !k.is_empty()), "{id}: no colours");
            out.push(format!(
                "{}: {{\"file\": {}, \"language\": {}, \"lines\": [\n{}\n]}}",
                json(id),
                json(name),
                json(lang.name()),
                lines.join(",\n")
            ));
        }
        let made = format!("{{\n{}\n}}\n", out.join(",\n"));
        let path = root.join("website/samples.json");
        if std::env::var_os("TEXT3_WRITE_SAMPLES").is_some() {
            fs::write(&path, &made).unwrap();
        }
        assert!(read(&path) == made, "stale: see how to write it above");

        // The page draws them in the app's own light and dark colours.
        let css = read(&root.join("website/style.css"));
        for p in [&crate::theme::LIGHT, &crate::theme::DARK] {
            let s = &p.syntax;
            for (key, c) in [
                ("canvas", p.canvas),
                ("surface", p.surface),
                ("text", p.text),
                ("muted", p.muted),
                ("border", p.border),
                ("tab-accent", p.accent),
                ("keyword", s.keyword),
                ("string", s.string),
                ("escape", s.escape),
                ("comment", s.comment),
                ("number", s.number),
                ("function", s.function),
                ("type", s.type_),
            ] {
                let rule = format!("--p-{key}: #{:02x}{:02x}{:02x};", c.r(), c.g(), c.b());
                assert!(css.contains(&rule), "style.css: {rule}");
            }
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

    const WASM: &[u8] = b"\0asm\x01\0\0\0";
    const CODE_MANIFEST: &str =
        "format = 1\nname = Demo\nversion = 1.0\napi = 1\ncommand.1 = Shout\n";

    /// A package `demo` in `root` with one command and its module.
    fn code_pkg(root: &Path) -> PathBuf {
        let d = pkg(root, "demo");
        fs::write(d.join(MANIFEST), CODE_MANIFEST).unwrap();
        put(&d, "code", "commands.wasm", WASM);
        d
    }

    fn reasons(l: &Loaded) -> Vec<Reason> {
        l.errors.iter().map(|e| e.reason.clone()).collect()
    }

    #[test]
    fn commands_are_declared_by_number() {
        let text = "format = 1\r\nname = A\r\nversion = 1\r\n\
                    command.16 = Last one\r\ncommand.2 = \"Second  one\"\r\napi = 1\r\n";
        let m = manifest_of(text).unwrap();
        assert_eq!(
            m.commands,
            [(2, "Second one".to_owned()), (16, "Last one".to_owned())]
        );
        // Sixteen, the longest names, in characters of four bytes.
        let long = "\u{1F600}".repeat(MAX_COMMAND_NAME);
        let mut all = "format = 1\nname = A\nversion = 1\napi = 1\n".to_owned();
        for n in 1..=16 {
            all.push_str(&format!("command.{n} = {long}\n"));
        }
        assert!(all.len() < MAX_MANIFEST_KB as usize * 1024);
        let m = manifest_of(&all).unwrap();
        assert_eq!(m.commands.len(), 16);
        assert!(m.commands.iter().all(|(_, name)| *name == long));
        let data = manifest_of("format = 1\nname = A\nversion = 1").unwrap();
        assert!(data.commands.is_empty());
    }

    #[test]
    fn commands_that_do_not_fit_are_refused_with_their_reason() {
        let head = "format = 1\nname = A\nversion = 1\n";
        let of = |tail: &str| manifest_of(&format!("{head}{tail}")).unwrap_err();
        for api in ["2", "0", "", "1.0", "01"] {
            assert_eq!(
                of(&format!("api = {api}\ncommand.1 = X")),
                Reason::Api,
                "{api:?}"
            );
        }
        for tail in [
            "command.1 = X",
            "api = 1",
            "api = 1\ncommand.1 = X\ncommand.1 = Y",
            "api = 1\ncommand.0 = X",
            "api = 1\ncommand.17 = X",
            "api = 1\ncommand.01 = X",
            "api = 1\ncommand.+1 = X",
            "api = 1\ncommand. = X",
            "api = 1\ncommand.one = X",
            "api = 1\ncommand.1 =",
            "api = 1\ncommand.1 = \"\"",
            "api = 1\ncommand.1 = \"   \"",
            // Looks empty, though no rule calls it white space.
            "api = 1\ncommand.1 = \u{2800}\u{2800}",
            &format!("api = 1\ncommand.1 = {}", "n".repeat(41)),
            &format!("api = 1\ncommand.1 = {}", "\u{e9}".repeat(41)),
        ] {
            assert_eq!(of(tail), Reason::Commands, "{tail:?}");
        }
        for name in ["n".repeat(40), "\u{e9}".repeat(40), "\u{65e5}".repeat(40)] {
            assert!(manifest_of(&format!("{head}api = 1\ncommand.1 = {name}")).is_ok());
        }
        // As in every value: a character that reorders or hides.
        for c in [
            '\u{202E}',
            '\u{200B}',
            '\u{2066}',
            '\u{FEFF}',
            '\u{E0041}',
            '\u{7}',
        ] {
            assert_eq!(
                of(&format!("api = 1\ncommand.1 = a{c}b")),
                Reason::Manifest,
                "{c:?}"
            );
        }
        // No key asks for a permission, or for anything else.
        for key in ["permissions", "net", "fs.read", "commands", "api.1"] {
            let tail = format!("api = 1\ncommand.1 = X\n{key} = 1");
            assert_eq!(of(&tail), Reason::Manifest, "{key}");
        }
        assert_eq!(of("api = 1\napi = 1\ncommand.1 = X"), Reason::Manifest);
    }

    #[test]
    fn a_module_that_does_not_fit_is_reported_and_the_data_stays() {
        let t = tempfile::tempdir().unwrap();
        let d = code_pkg(t.path());
        put(&d, "themes", "night.theme", "name = Night");
        let l = load(t.path());
        assert!(l.errors.is_empty(), "{:?}", l.errors);
        assert_eq!(l.packages[0].manifest.commands.len(), 1);
        let module = d.join("code/commands.wasm");

        // Exactly the limit, then one byte more.
        let file = fs::File::create(&module).unwrap();
        file.set_len(extinstall::MAX_MODULE as u64).unwrap();
        assert!(load(t.path()).errors.is_empty());
        file.set_len(extinstall::MAX_MODULE as u64 + 1).unwrap();
        let l = load(t.path());
        assert_eq!(reasons(&l), [Reason::Module]);
        assert_eq!((l.packages.len(), l.themes.len()), (1, 1));

        fs::remove_file(&module).unwrap();
        assert_eq!(reasons(&load(t.path())), [Reason::Module]);
        fs::create_dir(&module).unwrap();
        let code = |file: &str| Reason::Code { file: file.into() };
        assert_eq!(reasons(&load(t.path())), [code("code/commands.wasm")]);
        fs::remove_dir(&module).unwrap();
        fs::write(&module, WASM).unwrap();

        put(&d, "code", "extra.wasm", WASM);
        assert_eq!(reasons(&load(t.path())), [code("code/extra.wasm")]);
        fs::remove_file(d.join("code/extra.wasm")).unwrap();
        // What macOS leaves in a folder is no file of the package.
        put(&d, "code", ".DS_Store", "x");
        put(&d, "code", "._commands.wasm", "x");
        assert!(load(t.path()).errors.is_empty());

        // The file without commands.
        fs::write(d.join(MANIFEST), MANIFEST_OK).unwrap();
        assert_eq!(reasons(&load(t.path())), [Reason::Commands]);
        fs::remove_dir_all(d.join("code")).unwrap();
        assert!(load(t.path()).errors.is_empty());
        fs::write(d.join("code"), "x").unwrap();
        assert_eq!(reasons(&load(t.path())), [code("code")]);
    }

    /// Exact names only, also where the disk ignores case.
    #[test]
    fn the_module_is_found_by_its_exact_name() {
        let other = Reason::Code {
            file: "code/Commands.WASM".into(),
        };
        for (dir, file, why) in [
            (
                "Code",
                "commands.wasm",
                Reason::Code {
                    file: "Code".into(),
                },
            ),
            ("code", "Commands.WASM", other),
        ] {
            let t = tempfile::tempdir().unwrap();
            let d = pkg(t.path(), "demo");
            fs::write(d.join(MANIFEST), CODE_MANIFEST).unwrap();
            put(&d, dir, file, WASM);
            let l = load(t.path());
            assert_eq!(reasons(&l), [why], "{dir}/{file}");
        }
    }

    #[cfg(unix)]
    #[test]
    fn listing_does_not_open_the_module() {
        use std::os::unix::fs::PermissionsExt;
        let t = tempfile::tempdir().unwrap();
        let d = code_pkg(t.path());
        let module = d.join("code/commands.wasm");
        fs::set_permissions(&module, fs::Permissions::from_mode(0o000)).unwrap();
        let l = load(t.path());
        assert!(l.errors.is_empty(), "{:?}", l.errors);
        assert_eq!(l.packages[0].manifest.commands.len(), 1);
    }

    #[cfg(unix)]
    #[test]
    fn a_link_for_the_code_folder_or_the_module_is_not_followed() {
        use std::os::unix::fs::symlink;
        for linked in ["code", "code/commands.wasm"] {
            let t = tempfile::tempdir().unwrap();
            let outside = tempfile::tempdir().unwrap();
            fs::write(outside.path().join("commands.wasm"), WASM).unwrap();
            let d = code_pkg(t.path());
            let at = d.join(linked);
            let target = if linked == "code" {
                fs::remove_dir_all(&at).unwrap();
                outside.path().to_owned()
            } else {
                fs::remove_file(&at).unwrap();
                outside.path().join("commands.wasm")
            };
            symlink(target, &at).unwrap();
            let l = load(t.path());
            assert_eq!(
                reasons(&l),
                [Reason::Link {
                    file: linked.into()
                }]
            );
        }
    }

    #[test]
    fn the_stamp_covers_the_module() {
        let t = tempfile::tempdir().unwrap();
        let d = code_pkg(t.path());
        let one = scan(t.path()).stamp().clone();
        assert_eq!(scan(t.path()).stamp(), &one);
        put(&d, "code", "commands.wasm", [WASM, b"\0"].concat());
        let two = scan(t.path()).stamp().clone();
        assert_ne!(two, one);
        put(&d, "code", "other", "x");
        let three = scan(t.path()).stamp().clone();
        assert_ne!(three, two);
        fs::remove_dir_all(d.join("code")).unwrap();
        assert_ne!(scan(t.path()).stamp(), &three);
    }

    /// Install looks at the module's first bytes; listing does not.
    #[test]
    fn a_copy_must_start_as_a_module_does() {
        let t = tempfile::tempdir().unwrap();
        let d = code_pkg(t.path());
        let info = check_copy(t.path(), "demo").unwrap();
        assert_eq!(info.manifest.commands, [(1, "Shout".to_owned())]);
        for bad in [
            &b""[..],
            b"\0asm",
            b"\0asm\x02\0\0\0",
            b"MZ\x90\0\x03\0\0\0",
            b"(module)",
        ] {
            put(&d, "code", "commands.wasm", bad);
            assert_eq!(
                check_copy(t.path(), "demo").unwrap_err(),
                Reason::NotWasm,
                "{bad:?}"
            );
            assert!(load(t.path()).errors.is_empty(), "{bad:?}");
        }
    }

    /// A data package too: an install would not take the folder, so the
    /// loader says why. Holds whether or not the disk ignores case.
    #[test]
    fn a_code_folder_in_other_letters_is_reported() {
        for (made, said) in [
            ("Code/", "Code"),
            ("CODE/", "CODE"),
            ("Code", "Code"),
            ("code/Commands.WASM", "code/Commands.WASM"),
        ] {
            let t = tempfile::tempdir().unwrap();
            let d = pkg(t.path(), "demo");
            put(&d, "themes", "night.theme", "name = Night");
            if let Some(folder) = made.strip_suffix('/') {
                fs::create_dir(d.join(folder)).unwrap();
            } else {
                fs::create_dir_all(d.join(made).parent().unwrap()).unwrap();
                fs::write(d.join(made), WASM).unwrap();
            }
            let l = load(t.path());
            let why = Reason::Code { file: said.into() };
            assert_eq!(reasons(&l), [why], "{made}");
            assert_eq!((l.packages.len(), l.themes.len()), (1, 1));
            assert_eq!(extinstall::hash_folder(&d), None, "{made}");
        }
    }

    /// Characters of Unicode's Default_Ignorable_Code_Point and the blank
    /// Braille pattern show nothing.
    #[test]
    fn a_shown_value_needs_a_character_that_shows() {
        let blanks = [
            "\u{FE0F}",
            "\u{FE00}",
            "\u{034F}",
            "\u{2800}",
            "\u{180B}",
            "\u{17B4}",
            "\u{1D173}",
            "\u{1BCA0}",
            "\u{FFF0}",
            "\u{E0100}",
            "\u{FE0F} \u{2800}",
        ];
        let text = |key: &str, value: &str| {
            let mut m = "format = 1\nname = A\nversion = 1\n".to_owned();
            match key {
                "name" | "version" => {
                    let old = format!("{key} = {}", if key == "name" { "A" } else { "1" });
                    m = m.replace(&old, &format!("{key} = {value}"));
                }
                _ => m.push_str(&format!("{key} = {value}\n")),
            }
            m
        };
        for blank in blanks {
            for key in ["name", "version", "author", "description"] {
                let of = manifest_of(&text(key, blank));
                assert_eq!(of.unwrap_err(), Reason::Manifest, "{key} {blank:?}");
                let shows = text(key, &format!("x{blank}"));
                assert!(manifest_of(&shows).is_ok(), "{key} {blank:?}");
            }
            let command = format!("{}api = 1\ncommand.1 = {blank}\n", text("author", "Me"));
            assert_eq!(
                manifest_of(&command).unwrap_err(),
                Reason::Commands,
                "{blank:?}"
            );
        }
        // Left out, or written as nothing: as before.
        assert!(manifest_of(&text("author", "")).is_ok());
    }

    #[test]
    fn a_command_name_cannot_close_its_quotation_marks() {
        let of = |name: &str| {
            manifest_of(&format!(
                "format = 1\nname = A\nversion = 1\napi = 1\ncommand.1 = {name}\n"
            ))
        };
        for mark in "\u{201C}\u{201D}\u{201E}\u{201F}\u{AB}\u{BB}\u{2033}\u{2036}\u{300C}\u{300D}\u{300E}\u{300F}\u{301D}\u{301E}\u{301F}\u{FF02}\u{FF62}\u{FF63}".chars() {
            let name = format!("Sort{mark}, Delete all");
            assert_eq!(of(&name).unwrap_err(), Reason::Commands, "{mark:?}");
        }
        // An apostrophe closes none of them; neither does a comma.
        for name in ["Don\u{2019}t sort", "Don't sort", "Sort, Delete all"] {
            assert!(of(name).is_ok(), "{name}");
        }
    }

    /// A newer format may well have keys unknown here: whatever else is in
    /// a well-formed manifest, another `api` is what is said.
    #[test]
    fn another_api_is_said_wherever_it_stands() {
        let head = "format = 1\nname = A\nversion = 1\n";
        for other in [
            "permissions = net",
            "command.17 = X",
            "command.1 = X\ncommand.1 = Y",
            "command.1 =",
            "name = B",
            "author = \u{2800}",
            &format!("description = {}", "d".repeat(121)),
        ] {
            for text in [
                format!("{head}{other}\napi = 2\n"),
                format!("{head}api = 2\n{other}\n"),
            ] {
                assert_eq!(manifest_of(&text).unwrap_err(), Reason::Api, "{text:?}");
            }
        }
        let newer = "api = 2\nformat = 2\n";
        assert_eq!(manifest_of(newer).unwrap_err(), Reason::Api);
        for broken in ["nonsense", "x = [1]", "name = \"A", "x = a\u{202E}b"] {
            for text in [
                format!("{head}{broken}\napi = 2\n"),
                format!("{head}api = 2\n{broken}\n"),
            ] {
                assert_eq!(
                    manifest_of(&text).unwrap_err(),
                    Reason::Manifest,
                    "{text:?}"
                );
            }
        }
    }
}
