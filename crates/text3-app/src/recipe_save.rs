//! Save Last Actions as Recipe… (#957): which Smart Actions made the text
//! as it is now, and writing them to the user's recipes folder. Kept in
//! memory only; nothing here runs unless a saveable action or the command
//! does. No UI.

use std::path::{Path, PathBuf};

use text3_core::Document;
use text3_tools::recipe::{self, Recipe, RecipeError, Step};

use crate::recipes::{self, MAX_FILES, SUFFIX};

/// Longest file name stem, in bytes.
const SLUG_BYTES: usize = 100;

/// Where a document is in its history. The upper half of a revision is the
/// document's own, so a reloaded file never continues the old one's run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Mark {
    document: u64,
    edit: Option<u64>,
}

/// The mark of `doc` as it is now.
pub fn mark(doc: &Document) -> Mark {
    Mark {
        document: doc.revision().0 >> 32,
        edit: doc.last_edit(),
    }
}

/// One saveable action: the step it is and the message id of its name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Action {
    pub step: Step,
    pub label: &'static str,
}

#[derive(Debug, Clone)]
struct Done {
    before: Mark,
    after: Mark,
    action: Action,
}

/// The saveable actions of one tab. A chain, not a log: each entry says
/// which history position it started from and which it made, so typing,
/// Undo and Redo need no hooks. Whatever else changes the text leaves the
/// document at a position no entry made. No limit of its own: an entry
/// lives no longer than its undo step, and dropping older ones would pass
/// the rest of a run off as all of it.
#[derive(Debug, Clone, Default)]
pub struct History(Vec<Done>);

impl History {
    /// `action` was run on `doc`, which was at `before`. An action that
    /// changed nothing is not remembered.
    pub fn record(&mut self, before: Mark, doc: &Document, action: Action) {
        let after = mark(doc);
        if after == before {
            return;
        }
        // Entries the new edit dropped from the history can never come back.
        self.0.retain(|d| {
            d.after.document == after.document
                && d.after.edit.and_then(|e| doc.is_applied(e)) == Some(true)
        });
        self.0.push(Done {
            before,
            after,
            action,
        });
    }

    /// The unbroken run of actions that ends at the text of `doc`, first
    /// action first.
    pub fn run(&self, doc: &Document) -> Vec<Action> {
        let mut at = mark(doc);
        let mut run = Vec::new();
        // From the newest: each step starts where an older one ended.
        for done in self.0.iter().rev() {
            if done.after == at {
                run.push(done.action.clone());
                at = done.before;
            }
        }
        run.reverse();
        run
    }
}

/// The name a recipe is saved under, `None` when nothing is left of it.
pub fn recipe_name(typed: &str) -> Option<String> {
    Some(recipes::clean_label(typed.trim())).filter(|n| !n.is_empty())
}

/// Why nothing was written.
#[derive(Debug)]
pub enum SaveError {
    /// The folder has [`MAX_FILES`] recipe files.
    Full,
    Io(std::io::Error),
}

impl From<std::io::Error> for SaveError {
    fn from(e: std::io::Error) -> Self {
        SaveError::Io(e)
    }
}

/// Write `steps` as the recipe `name` (from [`recipe_name`]) into `dir`,
/// atomically. Only a valid recipe of exactly that name is replaced;
/// otherwise a new file is made and no existing one is touched. A link
/// into `packages` is not followed: a package's recipe is not the user's.
///
/// # Errors
///
/// [`SaveError::Full`], or the I/O error; no file is changed then.
pub fn save(dir: &Path, packages: &Path, name: &str, steps: &[Step]) -> Result<PathBuf, SaveError> {
    let text = recipe::file_text(name, steps);
    let files = recipe_files(dir)?;
    for path in &files {
        if recipes::read(path).is_ok_and(|r| r.name == name) && replace(path, packages, &text)? {
            return Ok(path.clone());
        }
    }
    write_new(dir, files.len(), name, &text)
}

/// The recipe files in `dir` (made when missing), by name.
fn recipe_files(dir: &Path) -> std::io::Result<Vec<PathBuf>> {
    std::fs::create_dir_all(dir)?;
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir)?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.to_str().is_some_and(|p| p.ends_with(SUFFIX)))
        .collect();
    files.sort();
    Ok(files)
}

/// Whether `target`, a path without links, is a file of a package.
fn in_package(target: &Path, packages: &Path) -> bool {
    std::fs::canonicalize(packages).is_ok_and(|p| target.starts_with(p))
}

/// Write over the recipe at `path`; `false` when it is a package's.
fn replace(path: &Path, packages: &Path, text: &str) -> std::io::Result<bool> {
    // Through a link to the file it names, as Save does.
    let target = std::fs::canonicalize(path)?;
    if in_package(&target, packages) {
        return Ok(false);
    }
    let permissions = std::fs::metadata(&target)?.permissions();
    if permissions.readonly() {
        return Err(std::io::ErrorKind::PermissionDenied.into());
    }
    let permissions = text3_io::replacement_permissions(&target, permissions);
    text3_io::write_atomic(&target, text.as_bytes(), Some(permissions))?;
    Ok(true)
}

/// Write a new file named after the recipe; no existing one is touched.
fn write_new(dir: &Path, files: usize, name: &str, text: &str) -> Result<PathBuf, SaveError> {
    if files >= MAX_FILES {
        return Err(SaveError::Full);
    }
    let slug = slug(name);
    let names = (1..=MAX_FILES + 1).map(|n| match n {
        1 => dir.join(format!("{slug}{SUFFIX}")),
        _ => dir.join(format!("{slug}-{n}{SUFFIX}")),
    });
    Ok(text3_io::write_new(dir, text.as_bytes(), None, names)?)
}

/// A recipe file of the user's as it was read for editing (#1030).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Original {
    path: PathBuf,
    /// The recipe's name in it.
    name: String,
    bytes: Vec<u8>,
}

/// Why an edited recipe was not written.
#[derive(Debug)]
pub enum EditError {
    /// Another recipe of the user's has the name.
    Taken,
    /// The file is not as it was read.
    Changed,
    Save(SaveError),
}

impl<E: Into<SaveError>> From<E> for EditError {
    fn from(e: E) -> Self {
        EditError::Save(e.into())
    }
}

/// Read the recipe at `path` for editing. Without an [`Original`] it is a
/// package's behind a link: what is saved is a copy.
///
/// # Errors
///
/// Why the file is no recipe.
pub fn open(path: &Path, packages: &Path) -> Result<(Recipe, Option<Original>), RecipeError> {
    let bytes = recipes::read_bytes(path)?;
    let recipe = recipes::parse_bytes(&bytes)?;
    let theirs = std::fs::canonicalize(path).is_ok_and(|t| in_package(&t, packages));
    let original = (!theirs).then(|| Original {
        path: path.to_owned(),
        name: recipe.name.clone(),
        bytes,
    });
    Ok((recipe, original))
}

/// Write an edited recipe into `dir`, atomically: over `original`, the
/// file it was read from, or as a new file. No other recipe is touched, and
/// a file changed since then is only replaced with `overwrite`.
///
/// # Errors
///
/// [`EditError`]; no file is changed then.
pub fn save_edited(
    dir: &Path,
    packages: &Path,
    name: &str,
    steps: &[Step],
    original: Option<&Original>,
    overwrite: bool,
) -> Result<Original, EditError> {
    let text = recipe::file_text(name, steps);
    let files = recipe_files(dir)?;
    let own = original.map(|o| o.path.as_path());
    // Names that look the same are the same.
    let shown = |n: &str| recipes::clean_label_within(n.trim(), recipe::MAX_NAME_CHARS);
    // A name it had already is no news, also when a copy has it too.
    let kept = original.is_some_and(|o| shown(&o.name) == shown(name));
    let mut others = files.iter().filter(|p| Some(p.as_path()) != own);
    let taken =
        !kept && others.any(|p| recipes::read(p).is_ok_and(|r| shown(&r.name) == shown(name)));
    if taken {
        return Err(EditError::Taken);
    }
    let path = match original {
        Some(o) if std::fs::symlink_metadata(&o.path).is_ok() => {
            if !overwrite && recipes::read_bytes(&o.path).ok().as_ref() != Some(&o.bytes) {
                return Err(EditError::Changed);
            }
            if !replace(&o.path, packages, &text)? {
                return Err(std::io::Error::from(std::io::ErrorKind::PermissionDenied).into());
            }
            o.path.clone()
        }
        // Deleted meanwhile: the same file again.
        Some(o) => {
            text3_io::write_new(dir, text.as_bytes(), None, std::iter::once(o.path.clone()))?
        }
        None => write_new(dir, files.len(), name, &text)?,
    };
    let bytes = text.into_bytes();
    let name = name.to_owned();
    Ok(Original { path, name, bytes })
}

/// A file name stem for `name`: letters and digits in lower case, the rest
/// as single hyphens. `recipe` when nothing usable is left or Windows
/// keeps the name for a device.
fn slug(name: &str) -> String {
    let mut out = String::new();
    let mut gap = false;
    for c in name.chars().flat_map(char::to_lowercase) {
        if !c.is_alphanumeric() {
            gap = !out.is_empty();
            continue;
        }
        if out.len() + c.len_utf8() + usize::from(gap) > SLUG_BYTES {
            break;
        }
        if std::mem::take(&mut gap) {
            out.push('-');
        }
        out.push(c);
    }
    let device = matches!(out.as_str(), "con" | "prn" | "aux" | "nul")
        || out
            .strip_prefix("com")
            .or_else(|| out.strip_prefix("lpt"))
            .is_some_and(|n| n.chars().count() == 1 && n.chars().all(char::is_numeric));
    if out.is_empty() || device {
        "recipe".to_owned()
    } else {
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use text3_core::{Change, Transaction};

    const SORT: Action = Action {
        step: Step::SortLines { descending: false },
        label: "tools-sort-lines",
    };
    const UPPER: Action = Action {
        step: Step::UpperCase,
        label: "tools-upper-case",
    };

    fn edit(doc: &mut Document, text: &str) {
        doc.apply(&Transaction::single(Change::insert(0, text)))
            .unwrap();
    }

    fn act(h: &mut History, doc: &mut Document, action: Action) {
        let before = mark(doc);
        edit(doc, "a");
        h.record(before, doc, action);
    }

    #[test]
    fn a_run_follows_undo_and_redo_and_ends_at_any_other_edit() {
        let mut doc = Document::from_saved_text("x");
        let mut h = History::default();
        assert!(h.run(&doc).is_empty());
        act(&mut h, &mut doc, SORT);
        act(&mut h, &mut doc, UPPER);
        assert_eq!(h.run(&doc), [SORT, UPPER]);
        doc.undo();
        assert_eq!(h.run(&doc), [SORT]);
        doc.redo();
        assert_eq!(h.run(&doc), [SORT, UPPER]);
        // Typing ends the run; undoing the typing brings it back.
        edit(&mut doc, "t");
        assert!(h.run(&doc).is_empty());
        doc.undo();
        assert_eq!(h.run(&doc), [SORT, UPPER]);
        edit(&mut doc, "t");
        act(&mut h, &mut doc, SORT);
        assert_eq!(h.run(&doc), [SORT], "a new run after the typing");
        // The same text reloaded is another document.
        let mut other = Document::from_saved_text("x");
        edit(&mut other, "a");
        assert!(h.run(&other).is_empty());
    }

    /// However long the history, a run is whole or too long, never the
    /// end of one passed off as all of it.
    #[test]
    fn a_long_history_never_shortens_a_run() {
        let mut doc = Document::from_saved_text("x");
        let mut h = History::default();
        for _ in 0..300 {
            act(&mut h, &mut doc, SORT);
        }
        for _ in 0..240 {
            doc.undo();
        }
        assert_eq!(h.run(&doc).len(), 60);
    }

    #[test]
    fn an_action_that_changed_nothing_is_not_remembered() {
        let mut doc = Document::from_saved_text("x");
        let mut h = History::default();
        act(&mut h, &mut doc, SORT);
        h.record(mark(&doc), &doc, UPPER);
        assert_eq!(h.run(&doc), [SORT]);
    }

    #[test]
    fn a_slug_is_a_safe_file_name() {
        assert_eq!(slug("Tidy & sort: JSON"), "tidy-sort-json");
        assert_eq!(slug("Järjestä rivit"), "järjestä-rivit");
        for name in ["../..", "CON", "com1", "LPT²", "?"] {
            assert_eq!(slug(name), "recipe", "{name}");
        }
        assert_eq!(slug("console"), "console");
        assert!(slug(&"ö".repeat(80)).len() <= SLUG_BYTES);
    }

    fn folder() -> (tempfile::TempDir, PathBuf, PathBuf) {
        let d = tempfile::tempdir().unwrap();
        let recipes = d.path().join("recipes");
        let packages = d.path().join("extensions");
        (d, recipes, packages)
    }

    fn steps_of(path: &Path) -> Vec<Step> {
        recipes::read(path).unwrap().steps
    }

    #[test]
    fn only_a_valid_recipe_of_exactly_the_same_name_is_replaced() {
        let (_d, dir, packages) = folder();
        let first = save(&dir, &packages, "Mine", &[Step::UpperCase]).unwrap();
        assert_eq!(first, dir.join("mine.t3recipe.json"));
        let again = save(&dir, &packages, "Mine", &[Step::LowerCase]).unwrap();
        assert_eq!(again, first);
        assert_eq!(steps_of(&first), [Step::LowerCase]);
        // Another name with the same slug gets a file of its own.
        let other = save(&dir, &packages, "mine!", &[Step::UpperCase]).unwrap();
        assert_eq!(other, dir.join("mine-2.t3recipe.json"));
        assert_eq!(steps_of(&first), [Step::LowerCase]);
    }

    #[test]
    fn an_invalid_or_unrelated_file_is_never_overwritten() {
        let (_d, dir, packages) = folder();
        std::fs::create_dir_all(&dir).unwrap();
        // Not valid, though it names itself the same.
        let broken = r#"{"version":2,"name":"Mine","steps":[]}"#;
        std::fs::write(dir.join("mine.t3recipe.json"), broken).unwrap();
        let other = recipe::file_text("Other", &[Step::UpperCase]);
        std::fs::write(dir.join("mine-2.t3recipe.json"), &other).unwrap();
        let path = save(&dir, &packages, "Mine", &[Step::UpperCase]).unwrap();
        assert_eq!(path, dir.join("mine-3.t3recipe.json"));
        let read = |n: &str| std::fs::read_to_string(dir.join(n)).unwrap();
        assert_eq!(read("mine.t3recipe.json"), broken);
        assert_eq!(read("mine-2.t3recipe.json"), other);
    }

    #[cfg(unix)]
    #[test]
    fn a_link_keeps_its_target_and_a_package_is_never_written() {
        let (d, dir, packages) = folder();
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::create_dir_all(&packages).unwrap();
        let text = recipe::file_text("Linked", &[Step::UpperCase]);
        let own = d.path().join("dotfiles.json");
        let package = packages.join("p.t3recipe.json");
        std::fs::write(&own, &text).unwrap();
        std::fs::write(&package, recipe::file_text("Theirs", &[])).unwrap();
        let link = |to: &Path, name: &str| {
            std::os::unix::fs::symlink(to, dir.join(name)).unwrap();
        };
        link(&own, "linked.t3recipe.json");
        link(&package, "theirs.t3recipe.json");
        let path = save(&dir, &packages, "Linked", &[Step::LowerCase]).unwrap();
        assert!(path.symlink_metadata().unwrap().is_symlink());
        assert_eq!(steps_of(&own), [Step::LowerCase]);
        let new = save(&dir, &packages, "Theirs", &[Step::LowerCase]).unwrap();
        assert_eq!(new, dir.join("theirs-2.t3recipe.json"));
        assert!(steps_of(&package).is_empty());
    }

    #[test]
    fn a_read_only_recipe_is_not_replaced() {
        let (_d, dir, packages) = folder();
        let path = save(&dir, &packages, "Mine", &[Step::UpperCase]).unwrap();
        let mut permissions = std::fs::metadata(&path).unwrap().permissions();
        permissions.set_readonly(true);
        std::fs::set_permissions(&path, permissions.clone()).unwrap();
        let again = save(&dir, &packages, "Mine", &[Step::LowerCase]);
        assert!(matches!(again, Err(SaveError::Io(_))), "{again:?}");
        assert_eq!(steps_of(&path), [Step::UpperCase]);
        #[allow(clippy::permissions_set_readonly_false)]
        permissions.set_readonly(false);
        std::fs::set_permissions(&path, permissions).unwrap();
    }

    #[test]
    fn a_full_folder_takes_no_new_recipe_but_still_replaces() {
        let (_d, dir, packages) = folder();
        let mine = save(&dir, &packages, "Mine", &[Step::UpperCase]).unwrap();
        for n in 1..MAX_FILES {
            std::fs::write(dir.join(format!("x{n}{SUFFIX}")), "{").unwrap();
        }
        let new = save(&dir, &packages, "New", &[Step::UpperCase]);
        assert!(matches!(new, Err(SaveError::Full)), "{new:?}");
        assert!(!dir.join("new.t3recipe.json").exists());
        assert_eq!(
            save(&dir, &packages, "Mine", &[Step::LowerCase]).unwrap(),
            mine
        );
    }

    struct Folders {
        _d: tempfile::TempDir,
        dir: PathBuf,
        packages: PathBuf,
    }

    impl Folders {
        fn new() -> Self {
            let d = tempfile::tempdir().unwrap();
            let (dir, packages) = (d.path().join("recipes"), d.path().join("extensions"));
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::create_dir_all(&packages).unwrap();
            Folders {
                _d: d,
                dir,
                packages,
            }
        }

        fn put(&self, file: &str, name: &str) -> PathBuf {
            let path = self.dir.join(format!("{file}{SUFFIX}"));
            std::fs::write(&path, recipe::file_text(name, &[Step::UpperCase])).unwrap();
            path
        }

        fn open(&self, path: &Path) -> (Recipe, Option<Original>) {
            open(path, &self.packages).unwrap()
        }

        fn save(
            &self,
            name: &str,
            original: Option<&Original>,
            overwrite: bool,
        ) -> Result<Original, EditError> {
            let steps = [Step::LowerCase];
            save_edited(&self.dir, &self.packages, name, &steps, original, overwrite)
        }

        fn files(&self) -> usize {
            std::fs::read_dir(&self.dir).unwrap().count()
        }
    }

    fn step_of(path: &Path) -> Step {
        recipes::read(path).unwrap().steps.remove(0)
    }

    #[test]
    fn an_edited_recipe_keeps_its_file_also_when_renamed() {
        let f = Folders::new();
        let path = f.put("mine", "Mine");
        let (r, original) = f.open(&path);
        assert_eq!((r.name.as_str(), r.steps.len()), ("Mine", 1));
        let again = f.save("Other", original.as_ref(), false).unwrap();
        assert_eq!(recipes::read(&path).unwrap().name, "Other");
        assert_eq!((step_of(&path), f.files()), (Step::LowerCase, 1));
        // What was written is what the next save compares with.
        f.save("Mine", Some(&again), false).unwrap();
        // A new one gets a file of its own.
        let new = f.save("New", None, false).unwrap();
        assert!(new.path.ends_with("new.t3recipe.json"));
        assert_eq!(f.files(), 2);
    }

    #[test]
    fn a_taken_name_writes_nothing() {
        let f = Folders::new();
        let (a, b) = (f.put("a", "A"), f.put("b", " B "));
        let original = f.open(&a).1;
        for (original, overwrite) in [(original.as_ref(), true), (None, false)] {
            let r = f.save("B", original, overwrite);
            assert!(matches!(r, Err(EditError::Taken)), "{r:?}");
        }
        assert_eq!(
            (step_of(&a), step_of(&b)),
            (Step::UpperCase, Step::UpperCase)
        );
        assert_eq!(f.files(), 2);
        // Two copies of an example have one name: each can still be edited.
        let twin = f.put("a-2", "A");
        f.save("A", f.open(&twin).1.as_ref(), false).unwrap();
        assert_eq!(step_of(&a), Step::UpperCase);
        assert_eq!(step_of(&twin), Step::LowerCase);
    }

    #[test]
    fn a_file_changed_meanwhile_is_replaced_only_when_told() {
        let f = Folders::new();
        let path = f.put("a", "A");
        let original = f.open(&path).1;
        for other in ["not a recipe", &"x".repeat(recipe::MAX_FILE_BYTES + 1)] {
            std::fs::write(&path, other).unwrap();
            let r = f.save("A", original.as_ref(), false);
            assert!(matches!(r, Err(EditError::Changed)), "{r:?}");
            assert_eq!(std::fs::read_to_string(&path).unwrap(), other);
        }
        f.save("A", original.as_ref(), true).unwrap();
        assert_eq!(step_of(&path), Step::LowerCase);
        // Deleted: there is nothing to lose.
        std::fs::remove_file(&path).unwrap();
        f.save("A", original.as_ref(), false).unwrap();
        assert_eq!(step_of(&path), Step::LowerCase);
    }

    #[cfg(unix)]
    #[test]
    fn links_are_followed_but_never_into_a_package() {
        use std::os::unix::fs::symlink;
        let f = Folders::new();
        let text = recipe::file_text("P", &[Step::UpperCase]);
        let theirs = f.packages.join("p.t3recipe.json");
        std::fs::write(&theirs, &text).unwrap();
        let link = f.dir.join("p.t3recipe.json");
        symlink(&theirs, &link).unwrap();
        assert!(f.open(&link).1.is_none(), "a copy");
        // A link put there after the file was read.
        let path = f.put("a", "A");
        let original = f.open(&path).1;
        std::fs::remove_file(&path).unwrap();
        symlink(&theirs, &path).unwrap();
        std::fs::remove_file(&link).unwrap();
        assert!(f.save("A", original.as_ref(), true).is_err());
        assert_eq!(std::fs::read_to_string(&theirs).unwrap(), text);
        // A link to a file of the user's own stays a link.
        let real = f.dir.join("real.json");
        std::fs::write(&real, recipe::file_text("R", &[Step::UpperCase])).unwrap();
        let link = f.dir.join("r.t3recipe.json");
        symlink(&real, &link).unwrap();
        let original = f.open(&link).1;
        f.save("R", original.as_ref(), false).unwrap();
        assert_eq!(step_of(&real), Step::LowerCase);
        assert!(std::fs::symlink_metadata(&link).unwrap().is_symlink());
    }
}
