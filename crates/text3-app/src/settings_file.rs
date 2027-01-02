//! One file with the settings, shortcuts, themes, languages, recipes and
//! macros, for another computer (#1139): a `.zip` with the files as they
//! are in the settings folder, and `text3-settings` with the format's
//! version. It is read with the limits and the rules for names of an
//! extension package (`zipread`, `extinstall`), and holds only data.
//!
//! Importing adds and replaces, and never deletes. A write that fails is
//! put back.

use std::collections::BTreeMap;
use std::io::{self, Read as _};
use std::path::{Path, PathBuf};

use crate::extinstall::{Names, check_path};
use crate::macros::MacroStore;
use crate::settings::Settings;
use crate::zipread::{self, MAX_ENTRIES, MAX_TOTAL, Refused};

/// The name offered for an export.
pub const FILE_NAME: &str = "text3-settings.zip";
/// The present settings, saved before an import.
const BACKUP: &str = "settings-before-import";

const MARK: &str = "text3-settings";
const VERSION: u32 = 1;
const SETTINGS: &str = "settings";
const MACROS: &str = "macros";

/// What an import adds to or replaces, in the order it is told.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Themes,
    Languages,
    Recipes,
    Macros,
}

/// The folders in the settings folder, and the endings of their files.
const FOLDERS: [(Kind, &str, &str); 3] = [
    (Kind::Themes, "themes", ".theme"),
    (Kind::Languages, "languages", ".language"),
    (Kind::Recipes, "recipes", crate::recipes::SUFFIX),
];

/// The kind of the file at `path` in the archive.
fn kind_of(path: &str) -> Option<Kind> {
    let (folder, name) = path.split_once('/')?;
    FOLDERS
        .iter()
        .find(|(_, f, end)| *f == folder && !name.contains('/') && name.ends_with(end))
        .map(|(kind, ..)| *kind)
}

/// What one file holds.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Bundle {
    pub settings: Settings,
    pub macros: MacroStore,
    /// Themes, languages and recipes: `themes/name.theme` to its bytes.
    files: BTreeMap<String, Vec<u8>>,
}

/// Why the settings could not be gathered or packed.
#[derive(Debug)]
pub enum ExportError {
    /// An import would refuse it.
    Refused(Refused),
    Read(PathBuf, io::Error),
}

#[derive(Debug, PartialEq, Eq)]
pub enum ReadError {
    Refused(Refused),
    /// Not an exported settings file.
    Other,
    /// Exported by a later version of Text³.
    Newer,
}

impl From<Refused> for ReadError {
    fn from(r: Refused) -> Self {
        Self::Refused(r)
    }
}

/// `path` whole, but not more than `max` bytes; `None` when it is larger.
fn read_within(path: &Path, max: usize) -> io::Result<Option<Vec<u8>>> {
    let mut bytes = Vec::new();
    std::fs::File::open(path)?
        .take(max as u64 + 1)
        .read_to_end(&mut bytes)?;
    Ok((bytes.len() <= max).then_some(bytes))
}

impl Bundle {
    /// The present settings and the files in the settings folder `dir`.
    ///
    /// # Errors
    ///
    /// When a file cannot be read, or an import would refuse the result.
    pub fn collect(dir: &Path, settings: &Settings) -> Result<Self, ExportError> {
        let mut own = settings.clone();
        own.keep_own(&Settings::default());
        let mut out = Self {
            settings: own,
            macros: MacroStore::load_whole(dir)
                .map_err(|e| ExportError::Read(dir.join(MACROS), e))?,
            files: BTreeMap::new(),
        };
        let mut room = MAX_TOTAL;
        for (_, folder, end) in FOLDERS {
            let folder_path = dir.join(folder);
            let failed = |e| ExportError::Read(folder_path.clone(), e);
            let entries = match std::fs::read_dir(&folder_path) {
                Ok(entries) => entries,
                Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
                Err(e) => return Err(failed(e)),
            };
            for entry in entries {
                let path = entry.map_err(failed)?.path();
                let name = path.file_name().unwrap_or_default().to_string_lossy();
                if !name.ends_with(end) || name.starts_with('.') {
                    continue;
                }
                match std::fs::metadata(&path) {
                    Ok(m) if m.is_file() => {}
                    Ok(_) => continue,
                    // A link to nothing.
                    Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
                    Err(e) => return Err(ExportError::Read(path, e)),
                }
                if out.files.len() == MAX_ENTRIES {
                    return Err(ExportError::Refused(Refused::TooMany));
                }
                let key = format!("{folder}/{name}");
                let bytes = read_within(&path, room)
                    .map_err(|e| ExportError::Read(path, e))?
                    .ok_or(ExportError::Refused(Refused::TooBig))?;
                room -= bytes.len();
                out.files.insert(key, bytes);
            }
        }
        Ok(out)
    }

    pub fn has_macros(&self) -> bool {
        !self.macros.is_empty()
    }

    /// The archive.
    ///
    /// # Errors
    ///
    /// When [`Self::read`] would refuse it.
    pub fn to_zip(&self) -> Result<Vec<u8>, Refused> {
        let mark = format!("{MARK} {VERSION}\n");
        let (settings, macros) = (self.settings.encode(), self.macros.encode());
        let mut entries = vec![(MARK, mark.as_bytes()), (SETTINGS, settings.as_bytes())];
        if self.has_macros() {
            entries.push((MACROS, macros.as_bytes()));
        }
        entries.extend(self.files.iter().map(|(k, v)| (k.as_str(), v.as_slice())));
        if entries.len() > MAX_ENTRIES {
            return Err(Refused::TooMany);
        }
        if entries.iter().map(|(_, d)| d.len()).sum::<usize>() > MAX_TOTAL {
            return Err(Refused::TooBig);
        }
        let zip = pack(&entries);
        match Self::read(&zip) {
            Ok(_) => Ok(zip),
            Err(ReadError::Refused(r)) => Err(r),
            Err(_) => Err(Refused::Damaged),
        }
    }

    /// Read an exported file.
    ///
    /// # Errors
    ///
    /// When it is not one, is of a later version, or breaks a limit.
    pub fn read(zip: &[u8]) -> Result<Self, ReadError> {
        let mut names = Names::default();
        let entries = zipread::read(zip, |path, dir| {
            check_path(path)?;
            names.add(path, dir)
        })?;
        let text = |name: &str| {
            let entry = entries.iter().find(|e| e.path == name && !e.dir);
            entry.map(|e| std::str::from_utf8(&e.data).map_err(|_| ReadError::Other))
        };
        let mark = text(MARK).ok_or(ReadError::Other)??;
        let version = mark
            .lines()
            .next()
            .and_then(|l| l.trim_end().strip_prefix(MARK)?.trim().parse::<u32>().ok());
        match version {
            Some(1) => {}
            Some(2..) => return Err(ReadError::Newer),
            _ => return Err(ReadError::Other),
        }
        let settings = text(SETTINGS).ok_or(ReadError::Other)??;
        let mut out = Self {
            settings: Settings::decode(settings).ok_or(ReadError::Other)?,
            macros: match text(MACROS) {
                Some(t) => MacroStore::decode_whole(t?).ok_or(ReadError::Other)?,
                None => MacroStore::default(),
            },
            files: BTreeMap::new(),
        };
        for e in entries {
            let known = if e.dir {
                FOLDERS.iter().any(|(_, folder, _)| *folder == e.path)
            } else {
                [MARK, SETTINGS, MACROS].contains(&e.path.as_str()) || kind_of(&e.path).is_some()
            };
            if !known {
                return Err(Refused::Entry(e.path).into());
            }
            if e.path.contains('/') {
                out.files.insert(e.path, e.data);
            }
        }
        Ok(out)
    }
}

/// What importing a file does.
#[derive(Debug)]
pub struct Plan {
    /// The settings after it, with what is this computer's own.
    pub settings: Settings,
    macros: Option<MacroStore>,
    /// New or different files, by their path in the settings folder.
    files: Vec<(String, Vec<u8>)>,
    /// How many are added and how many replaced.
    pub counts: Vec<(Kind, usize, usize)>,
}

/// Why a file cannot be imported here.
#[derive(Debug)]
pub enum PlanError {
    TooManyMacros,
    /// With it, the settings could not be exported again.
    Refused(Refused),
}

/// An import that failed. What is named in `left` could not be put back.
#[derive(Debug)]
pub struct ApplyError {
    pub reason: io::Error,
    pub left: Vec<String>,
}

impl Plan {
    /// What importing `new` changes in `now`, the present settings as
    /// [`Bundle::collect`] gives them; `own` are the settings in use.
    ///
    /// # Errors
    ///
    /// When a limit would be passed.
    pub fn new(new: &Bundle, now: &Bundle, own: &Settings, dir: &Path) -> Result<Self, PlanError> {
        let mut settings = new.settings.clone();
        settings.keep_own(own);
        if settings.color_theme.is_some() && settings.color_theme == own.color_theme {
            // Not in use, so not told: not changed either.
            settings.theme = own.theme;
        }
        let mut all = now.clone();
        let mut counts = Vec::new();
        let mut files = Vec::new();
        for (kind, ..) in FOLDERS {
            let (mut added, mut replaced) = (0, 0);
            for (path, bytes) in &new.files {
                if kind_of(path) != Some(kind) {
                    continue;
                }
                let there = now
                    .files
                    .get_key_value(path)
                    .or_else(|| now.files.iter().find(|(p, _)| p.eq_ignore_ascii_case(path)))
                    // One file on this disk by another name.
                    .or_else(|| {
                        let real = std::fs::canonicalize(dir.join(path)).ok()?;
                        let same = |p: &str| std::fs::canonicalize(dir.join(p)).ok();
                        now.files
                            .iter()
                            .find(|(p, _)| same(p).as_ref() == Some(&real))
                    });
                match there {
                    Some((_, old)) if old == bytes => continue,
                    Some(_) => replaced += 1,
                    None => added += 1,
                }
                let path = there.map_or(path, |(p, _)| p);
                files.push((path.clone(), bytes.clone()));
                all.files.insert(path.clone(), bytes.clone());
            }
            counts.push((kind, added, replaced));
        }
        let mut macros = now.macros.clone();
        let (mut added, mut replaced) = (0, 0);
        for m in new.macros.sorted() {
            match now.macros.get(&m.name) {
                Some(old) if old == m => continue,
                Some(_) => replaced += 1,
                None => added += 1,
            }
            macros
                .insert(&m.name, &m.steps)
                .map_err(|_| PlanError::TooManyMacros)?;
        }
        counts.push((Kind::Macros, added, replaced));
        all.macros = macros.clone();
        all.settings = settings.clone();
        all.settings.keep_own(&Settings::default());
        all.to_zip().map_err(PlanError::Refused)?;
        counts.retain(|(_, added, replaced)| added + replaced > 0);
        Ok(Self {
            settings,
            macros: (added + replaced > 0).then_some(macros),
            files,
            counts,
        })
    }

    /// Whether nothing would change.
    pub fn is_empty(&self, own: &Settings) -> bool {
        self.counts.is_empty() && self.settings == *own
    }

    /// Write it all to the settings folder `dir`, the settings last. `now`
    /// is what [`Self::new`] compared with.
    ///
    /// # Errors
    ///
    /// When a write fails. What was written before it is put back.
    pub fn apply(&self, dir: &Path, now: &Bundle, own: &Settings) -> Result<(), ApplyError> {
        let mut done: Vec<&str> = Vec::new();
        let write = |path: &str, bytes: &[u8]| {
            let path = dir.join(path);
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent)?;
            }
            let old = std::fs::metadata(&path).ok().map(|m| m.permissions());
            let permissions = old.map(|p| text3_io::replacement_permissions(&path, p));
            // A link stays one: the file it leads to is changed.
            text3_io::write_linked(&path, bytes, permissions).map(drop)
        };
        let old_macros = std::fs::read(dir.join(MACROS)).ok();
        let mut all = || -> io::Result<()> {
            for (path, bytes) in &self.files {
                // Not told, so not replaced: it came since, or two of the
                // names are one file here.
                // A link to nothing holds nothing: it is written through.
                if !now.files.contains_key(path)
                    && !matches!(dir.join(path).try_exists(), Ok(false))
                {
                    let e = io::ErrorKind::AlreadyExists;
                    return Err(io::Error::new(e, format!("{path}: {e}")));
                }
                write(path, bytes)?;
                done.push(path);
            }
            if let Some(m) = &self.macros {
                m.save(dir)?;
                done.push(MACROS);
            }
            if self.settings != *own {
                self.settings.save(dir)?;
            }
            Ok(())
        };
        let Err(reason) = all() else {
            return Ok(());
        };
        let back = |path: &str| match now.files.get(path) {
            _ if path == MACROS && old_macros.is_some() => {
                write(path, old_macros.as_deref().unwrap_or_default())
            }
            Some(old) => write(path, old),
            // The file made, not a link that led to it.
            None => text3_io::resolve_target(&dir.join(path)).and_then(std::fs::remove_file),
        };
        done.retain(|path| back(path).is_err());
        let left = done.into_iter().map(str::to_owned).collect();
        Err(ApplyError { reason, left })
    }
}

/// The file chosen for an import; `None` when it is too large to be one.
///
/// # Errors
///
/// When it cannot be read.
pub fn read_file(path: &Path) -> io::Result<Option<Vec<u8>>> {
    // Stored, with room for the names and headers.
    read_within(path, MAX_TOTAL + 1024 * 1024)
}

fn backup_names(dir: &Path) -> impl Iterator<Item = PathBuf> + '_ {
    (1..=10_000).map(|n| {
        dir.join(match n {
            1 => format!("{BACKUP}.zip"),
            _ => format!("{BACKUP}-{n}.zip"),
        })
    })
}

/// The name [`back_up`] takes next.
pub fn backup_path(dir: &Path) -> PathBuf {
    let free = backup_names(dir).find(|p| !p.exists());
    free.unwrap_or_else(|| dir.to_owned())
}

/// Save `zip`, the present settings, in `dir` under a free name.
///
/// # Errors
///
/// When it cannot be written; nothing may be imported then.
pub fn back_up(dir: &Path, zip: &[u8]) -> io::Result<PathBuf> {
    std::fs::create_dir_all(dir)?;
    text3_io::write_new(dir, zip, None, backup_names(dir))
}

/// A `.zip` of stored files: APPNOTE.TXT 6.3.10, 4.3.7 (local header),
/// 4.3.12 (central directory) and 4.3.16 (end record). Names are UTF-8
/// (flag bit 11); the time is the format's first, so that the same
/// settings give the same file. The sizes are within [`MAX_TOTAL`].
fn pack(entries: &[(&str, &[u8])]) -> Vec<u8> {
    fn put(out: &mut Vec<u8>, fields: &[(u32, usize)]) {
        for (value, len) in fields {
            out.extend_from_slice(&value.to_le_bytes()[..*len]);
        }
    }
    let size = |n: usize| u32::try_from(n).unwrap_or(u32::MAX);
    let mut out = Vec::new();
    let mut directory = Vec::new();
    for (name, data) in entries {
        let at = size(out.len());
        // From "version needed" to the extra field's length.
        let shared = [
            (20, 2),
            (1 << 11, 2),
            (0, 2),
            (0, 2),
            (0x21, 2),
            (crc32fast::hash(data), 4),
            (size(data.len()), 4),
            (size(data.len()), 4),
            (size(name.len()), 2),
            (0, 2),
        ];
        put(&mut out, &[(0x0403_4b50, 4)]);
        put(&mut out, &shared);
        out.extend_from_slice(name.as_bytes());
        out.extend_from_slice(data);
        put(&mut directory, &[(0x0201_4b50, 4), (20, 2)]);
        put(&mut directory, &shared);
        // Comment, disk, attributes, and where the local header is.
        put(&mut directory, &[(0, 2), (0, 2), (0, 2), (0, 4), (at, 4)]);
        directory.extend_from_slice(name.as_bytes());
    }
    let (count, start) = (size(entries.len()), size(out.len()));
    let len = size(directory.len());
    out.append(&mut directory);
    put(
        &mut out,
        &[
            (0x0605_4b50, 4),
            (0, 2),
            (0, 2),
            (count, 2),
            (count, 2),
            (len, 4),
            (start, 4),
            (0, 2),
        ],
    );
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::editor::Command;

    fn write(dir: &Path, path: &str, text: &str) {
        let path = dir.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    fn read(dir: &Path, path: &str) -> String {
        std::fs::read_to_string(dir.join(path)).unwrap()
    }

    fn macros(list: &[(&str, &str)]) -> MacroStore {
        let mut m = MacroStore::default();
        for (name, text) in list {
            m.insert(name, &[Command::Insert((*text).into())]).unwrap();
        }
        m
    }

    fn bundle(files: &[(&str, &str)]) -> Bundle {
        let files = files.iter().map(|(k, v)| ((*k).into(), (*v).into()));
        Bundle {
            files: files.collect(),
            ..Bundle::default()
        }
    }

    /// Settings of another computer: something of every kind.
    fn other() -> (tempfile::TempDir, Settings) {
        let dir = tempfile::tempdir().unwrap();
        let d = dir.path();
        write(d, "themes/Öljy.theme", "name = Öljy\n");
        write(d, "themes/same.theme", "name = Same\n");
        write(d, "themes/notes.txt", "not a theme");
        write(d, "languages/a.language", "name = A\n");
        write(d, "recipes/r.t3recipe.json", "{}");
        write(d, "recent", "/home/me/secret.txt");
        write(d, "session", "/home/me/secret.txt");
        macros(&[("one", "1"), ("two", "2")]).save(d).unwrap();
        let settings = Settings {
            tab_width: 7,
            project_folder: Some("/home/me/secret".into()),
            last_update_check: 5,
            support_note_seen_version: Some("0.9.9".into()),
            ..Settings::default()
        };
        (dir, settings)
    }

    #[test]
    fn a_file_holds_everything_but_what_is_the_computers_own() {
        let (dir, settings) = other();
        let bundle = Bundle::collect(dir.path(), &settings).unwrap();
        let zip = bundle.to_zip().unwrap();
        assert_eq!(Bundle::read(&zip).unwrap(), bundle);
        let names: Vec<&str> = bundle.files.keys().map(String::as_str).collect();
        assert_eq!(
            names,
            [
                "languages/a.language",
                "recipes/r.t3recipe.json",
                "themes/same.theme",
                "themes/Öljy.theme",
            ]
        );
        assert_eq!((bundle.settings.tab_width, bundle.macros.len()), (7, 2));
        // Stored, so any of it would show.
        for own in [
            "secret",
            "home",
            "0.9.9",
            "not a theme",
            "last_update_check=5",
        ] {
            let found = zip.windows(own.len()).any(|w| w == own.as_bytes());
            assert!(!found, "{own}");
        }
        // The same settings, the same file.
        assert_eq!(bundle.to_zip().unwrap(), zip);
    }

    /// Another program reads the archive (`unzip` is on macOS and on the
    /// Linux CI machines).
    #[test]
    fn other_programs_read_the_archive() {
        let (dir, settings) = other();
        let zip = Bundle::collect(dir.path(), &settings)
            .and_then(|b| b.to_zip().map_err(ExportError::Refused))
            .unwrap();
        let path = dir.path().join(FILE_NAME);
        std::fs::write(&path, zip).unwrap();
        match std::process::Command::new("unzip")
            .arg("-tq")
            .arg(&path)
            .output()
        {
            Ok(out) => assert!(out.status.success(), "{out:?}"),
            Err(_) => eprintln!("skipped: no unzip"),
        }
    }

    #[test]
    fn an_import_adds_and_replaces_and_keeps_the_rest() {
        let (from, settings) = other();
        let new = Bundle::collect(from.path(), &settings).unwrap();
        let dir = tempfile::tempdir().unwrap();
        let d = dir.path();
        write(d, "themes/same.theme", "name = Same\n");
        write(d, "themes/mine.theme", "name = Mine\n");
        write(d, "languages/a.language", "name = Older\n");
        macros(&[("one", "mine"), ("three", "3")]).save(d).unwrap();
        let own = Settings {
            project_folder: Some("/here".into()),
            ..Settings::default()
        };
        let now = Bundle::collect(d, &own).unwrap();
        let plan = Plan::new(&new, &now, &own, d).unwrap();
        assert_eq!(
            plan.counts,
            [
                (Kind::Themes, 1, 0),
                (Kind::Languages, 0, 1),
                (Kind::Recipes, 1, 0),
                (Kind::Macros, 1, 1),
            ]
        );
        assert!(!plan.is_empty(&own));
        plan.apply(d, &now, &own).unwrap();
        assert_eq!(read(d, "themes/mine.theme"), "name = Mine\n");
        assert_eq!(read(d, "themes/Öljy.theme"), "name = Öljy\n");
        assert_eq!(read(d, "languages/a.language"), "name = A\n");
        assert_eq!(
            MacroStore::load(d).encode(),
            macros(&[("one", "1"), ("three", "3"), ("two", "2")]).encode()
        );
        let saved = Settings::load(d);
        assert_eq!(saved.tab_width, 7);
        assert_eq!(saved.project_folder, own.project_folder);
        // Once more: nothing is left to do.
        let now = Bundle::collect(d, &saved).unwrap();
        assert!(Plan::new(&new, &now, &saved, d).unwrap().is_empty(&saved));
    }

    /// The last write fails: everything is as it was.
    #[test]
    fn a_failed_import_is_put_back() {
        let (from, settings) = other();
        let new = Bundle::collect(from.path(), &settings).unwrap();
        let dir = tempfile::tempdir().unwrap();
        let d = dir.path();
        write(d, "languages/a.language", "name = Older\n");
        macros(&[("one", "mine")]).save(d).unwrap();
        // A folder where the settings file belongs.
        write(d, "settings/x", "");
        let own = Settings::default();
        let now = Bundle::collect(d, &own).unwrap();
        let plan = Plan::new(&new, &now, &own, d).unwrap();
        let e = plan.apply(d, &now, &own).unwrap_err();
        assert!(e.left.is_empty(), "{e:?}");
        assert_eq!(Bundle::collect(d, &own).unwrap(), now);
        assert!(!d.join("themes/Öljy.theme").exists());
    }

    #[test]
    fn what_is_not_a_settings_file_is_refused() {
        let ok = Settings::default().encode();
        let (ok, mark) = (ok.as_bytes(), &b"text3-settings 1\n"[..]);
        let read = |entries: &[(&str, &[u8])]| Bundle::read(&pack(entries));
        assert!(read(&[(MARK, mark), (SETTINGS, ok)]).is_ok());
        assert!(read(&[(MARK, mark), ("themes/", b""), (SETTINGS, ok)]).is_ok());
        assert_eq!(read(&[(SETTINGS, ok)]), Err(ReadError::Other));
        assert_eq!(read(&[(MARK, mark)]), Err(ReadError::Other));
        assert_eq!(
            read(&[(MARK, mark), (SETTINGS, b"other 1\n")]),
            Err(ReadError::Other)
        );
        // Whatever a later version puts in it.
        assert_eq!(
            read(&[(MARK, b"text3-settings 2\n"), ("new/x", b"")]),
            Err(ReadError::Newer)
        );
        assert_eq!(Bundle::read(b"PK"), Err(Refused::Damaged.into()));
        for bad in [
            "../x.theme",
            "/themes/x.theme",
            "themes/a/x.theme",
            "themes/nul.theme",
            "themes/x.exe",
            "recent",
            "themes/a:b.theme",
        ] {
            assert_eq!(
                read(&[(MARK, mark), (SETTINGS, ok), (bad, b"")]),
                Err(Refused::Entry(bad.into()).into()),
                "{bad}"
            );
        }
        let twice = [
            (MARK, mark),
            (SETTINGS, ok),
            ("themes/a.theme", &b""[..]),
            ("themes/A.theme", b""),
        ];
        assert!(matches!(
            read(&twice),
            Err(ReadError::Refused(Refused::Duplicate(_)))
        ));
    }

    /// Nothing is written that an import would refuse.
    #[test]
    fn an_export_has_the_limits_of_an_import() {
        let dir = tempfile::tempdir().unwrap();
        for i in 0..MAX_ENTRIES - 2 {
            write(dir.path(), &format!("themes/{i}.theme"), "x");
        }
        let export = || {
            Bundle::collect(dir.path(), &Settings::default())
                .and_then(|b| b.to_zip().map_err(ExportError::Refused))
        };
        assert!(Bundle::read(&export().unwrap()).is_ok());
        write(dir.path(), "recipes/one.t3recipe.json", "x");
        assert!(matches!(
            export(),
            Err(ExportError::Refused(Refused::TooMany))
        ));
        for i in 0..10 {
            std::fs::remove_file(dir.path().join(format!("themes/{i}.theme"))).unwrap();
        }
        write(
            dir.path(),
            "recipes/one.t3recipe.json",
            &"x".repeat(MAX_TOTAL),
        );
        assert!(matches!(
            export(),
            Err(ExportError::Refused(Refused::TooBig))
        ));
    }

    /// Names that are one file on this disk (`Ö` and `ö` on macOS and
    /// Windows): told as replaced, and there again after a failure.
    #[test]
    fn a_name_that_is_one_file_here_is_replaced_not_added() {
        let dir = tempfile::tempdir().unwrap();
        let d = dir.path();
        write(d, "themes/öljy.theme", "mine");
        let one_file = d.join("themes/Öljy.theme").exists();
        let own = Settings::default();
        let new = bundle(&[("themes/Öljy.theme", "new")]);
        let now = Bundle::collect(d, &own).unwrap();
        let plan = Plan::new(&new, &now, &own, d).unwrap();
        let expected = if one_file { (0, 1) } else { (1, 0) };
        assert_eq!(plan.counts, [(Kind::Themes, expected.0, expected.1)]);
        // Failing after it: the settings cannot be written.
        write(d, "settings/x", "");
        let mut plan = plan;
        plan.settings.tab_width = 9;
        assert!(plan.apply(d, &now, &own).unwrap_err().left.is_empty());
        assert_eq!(read(d, "themes/öljy.theme"), "mine");
        // Two new ones that are one file here: refused, nothing is left.
        let new = bundle(&[("themes/Ä.theme", "1"), ("themes/ä.theme", "2")]);
        let plan = Plan::new(&new, &now, &own, d).unwrap();
        if one_file {
            assert!(plan.apply(d, &now, &own).unwrap_err().left.is_empty());
            assert_eq!(Bundle::collect(d, &own).unwrap(), now);
        }
    }

    /// Never so much that the settings could not be exported again: the
    /// way back would be closed.
    #[test]
    fn an_import_stays_within_the_limits_of_an_export() {
        let dir = tempfile::tempdir().unwrap();
        for i in 0..100 {
            write(dir.path(), &format!("themes/{i}.theme"), "x");
        }
        let mut new = Bundle::default();
        for i in 0..200 {
            let name = format!("recipes/{i}.t3recipe.json");
            new.files.insert(name, b"x".to_vec());
        }
        let own = Settings::default();
        let now = Bundle::collect(dir.path(), &own).unwrap();
        assert!(matches!(
            Plan::new(&new, &now, &own, dir.path()),
            Err(PlanError::Refused(Refused::TooMany))
        ));
    }

    /// A theme kept elsewhere and linked here stays there.
    #[cfg(unix)]
    #[test]
    fn a_linked_file_is_changed_where_it_is() {
        let dir = tempfile::tempdir().unwrap();
        let d = dir.path();
        write(d, "elsewhere", "old");
        std::fs::create_dir(d.join("themes")).unwrap();
        std::os::unix::fs::symlink("../elsewhere", d.join("themes/x.theme")).unwrap();
        let own = Settings::default();
        let now = Bundle::collect(d, &own).unwrap();
        let plan = Plan::new(&bundle(&[("themes/x.theme", "new")]), &now, &own, d).unwrap();
        plan.apply(d, &now, &own).unwrap();
        assert_eq!(read(d, "elsewhere"), "new");
        assert!(d.join("themes/x.theme").is_symlink());
    }

    /// #1296: the app's own files, linked to where the user keeps them,
    /// are saved there, also while nothing is there yet; the links stay.
    #[cfg(unix)]
    #[test]
    fn linked_app_files_stay_links() {
        use std::os::unix::fs::symlink;
        let dir = tempfile::tempdir().unwrap();
        let d = dir.path();
        std::fs::create_dir(d.join("kept")).unwrap();
        let apps = d.join("apps");
        std::fs::create_dir(&apps).unwrap();
        let desktop = format!("apps/{}", crate::shellreg::DESKTOP_FILE);
        let links = [
            "settings",
            "macros",
            "bookmarks",
            "recent",
            "session",
            "appearance",
            &desktop,
        ];
        for name in links {
            let to = d.join("kept").join(name.rsplit('/').next().unwrap());
            symlink(to, d.join(name)).unwrap();
        }
        Settings::default().save(d).unwrap();
        MacroStore::default().save(d).unwrap();
        crate::bookmarks::Bookmarks::default().save(d).unwrap();
        crate::recent::Recent::default().save(d).unwrap();
        let session = crate::session::Session::default();
        session.save(&d.join("session")).unwrap();
        crate::appearance::save(&d.join("appearance"), Default::default()).unwrap();
        crate::shellreg::register_freedesktop(Path::new("/bin/text3"), Some(apps)).unwrap();
        for name in links {
            assert!(d.join(name).is_symlink(), "{name}");
            assert!(d.join(name).is_file(), "{name}");
        }
    }

    /// #1296: an import writes through a link to nothing yet, too.
    #[cfg(unix)]
    #[test]
    fn an_import_makes_what_a_dangling_link_names() {
        let dir = tempfile::tempdir().unwrap();
        let d = dir.path();
        std::fs::create_dir(d.join("themes")).unwrap();
        std::os::unix::fs::symlink("../elsewhere", d.join("themes/x.theme")).unwrap();
        let own = Settings::default();
        let now = Bundle::collect(d, &own).unwrap();
        let plan = Plan::new(&bundle(&[("themes/x.theme", "new")]), &now, &own, d).unwrap();
        plan.apply(d, &now, &own).unwrap();
        assert!(d.join("themes/x.theme").is_symlink());
        assert_eq!(read(d, "elsewhere"), "new");
    }

    /// #1296: an import that fails takes back the file it made through a
    /// link, and leaves the link.
    #[cfg(unix)]
    #[test]
    fn a_failed_import_keeps_the_link_and_removes_what_it_made() {
        let dir = tempfile::tempdir().unwrap();
        let d = dir.path();
        std::fs::create_dir(d.join("themes")).unwrap();
        std::os::unix::fs::symlink("../elsewhere", d.join("themes/x.theme")).unwrap();
        // Written after x, and cannot be: its folder is not there.
        std::os::unix::fs::symlink("../none/y", d.join("themes/y.theme")).unwrap();
        let own = Settings::default();
        let now = Bundle::collect(d, &own).unwrap();
        let new = bundle(&[("themes/x.theme", "new"), ("themes/y.theme", "new")]);
        let plan = Plan::new(&new, &now, &own, d).unwrap();
        let error = plan.apply(d, &now, &own).unwrap_err();
        assert_eq!(error.reason.kind(), io::ErrorKind::NotFound);
        assert!(error.left.is_empty(), "{:?}", error.left);
        assert!(d.join("themes/x.theme").is_symlink());
        assert!(!d.join("elsewhere").exists());
    }

    /// What cannot be read whole is not left out in silence.
    #[test]
    fn unreadable_macros_are_told() {
        let dir = tempfile::tempdir().unwrap();
        let text = "text3-macros 1\nmacro A\ninsert a\nend\nmacro B\nfuture-step\nend\n";
        write(dir.path(), "macros", text);
        assert!(matches!(
            Bundle::collect(dir.path(), &Settings::default()),
            Err(ExportError::Read(path, _)) if path.ends_with("macros")
        ));
        let settings = Settings::default().encode();
        let zip = pack(&[
            (MARK, b"text3-settings 1\n"),
            (SETTINGS, settings.as_bytes()),
            (MACROS, text.as_bytes()),
        ]);
        assert_eq!(Bundle::read(&zip), Err(ReadError::Other));
    }

    /// The Finder's and other hidden files are not a person's themes.
    #[test]
    fn hidden_files_are_left_out() {
        let dir = tempfile::tempdir().unwrap();
        write(dir.path(), "themes/._x.theme", "from https://example.com");
        let b = Bundle::collect(dir.path(), &Settings::default()).unwrap();
        assert!(b.files.is_empty());
    }

    /// A failure leaves no macros file where there was none.
    #[test]
    fn a_failed_import_leaves_no_macros() {
        let dir = tempfile::tempdir().unwrap();
        let d = dir.path();
        write(d, "settings/x", "");
        let own = Settings::default();
        let now = Bundle::collect(d, &own).unwrap();
        let mut new = bundle(&[]);
        new.macros = macros(&[("one", "1")]);
        new.settings.tab_width = 9;
        let plan = Plan::new(&new, &now, &own, d).unwrap();
        assert!(plan.apply(d, &now, &own).unwrap_err().left.is_empty());
        assert!(!d.join(MACROS).exists());
    }

    #[test]
    fn a_backup_never_replaces_one() {
        let dir = tempfile::tempdir().unwrap();
        let names: Vec<_> = (0..3)
            .map(|i| {
                let path = back_up(dir.path(), &[i]).unwrap();
                assert_eq!(std::fs::read(&path).unwrap(), [i]);
                path.file_name().unwrap().to_string_lossy().into_owned()
            })
            .collect();
        assert_eq!(
            names,
            [
                "settings-before-import.zip",
                "settings-before-import-2.zip",
                "settings-before-import-3.zip"
            ]
        );
    }
}
