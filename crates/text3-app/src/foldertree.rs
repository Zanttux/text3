//! The folder sidebar's file tree (roadmap: folder sidebar), without GUI
//! types: one folder listed at a time when it is expanded (no scan of the
//! whole tree), hidden entries and build folders skipped as in Find in
//! Folder and Go to Anything, folders first in natural order.

use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, channel};

use crate::filesearch::SKIP_DIRS;

/// At most this many entries of one folder are listed.
pub const MAX_ENTRIES: usize = 5000;

/// One file or folder in a listing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub name: String,
    pub path: PathBuf,
    pub dir: bool,
}

/// A folder's listing: its entries and how many more were left out.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Listing {
    pub entries: Vec<Entry>,
    pub more: usize,
}

/// Compare names the way people count: "file2" before "file10", case
/// ignored (ties broken by the exact name).
pub fn natural_cmp(a: &str, b: &str) -> Ordering {
    let (mut x, mut y) = (a.chars().peekable(), b.chars().peekable());
    loop {
        match (x.peek().copied(), y.peek().copied()) {
            (None, None) => return a.cmp(b),
            (None, _) => return Ordering::Less,
            (_, None) => return Ordering::Greater,
            (Some(c), Some(d)) if c.is_ascii_digit() && d.is_ascii_digit() => {
                let mut n = String::new();
                while let Some(c) = x.peek().copied().filter(char::is_ascii_digit) {
                    n.push(c);
                    x.next();
                }
                let mut m = String::new();
                while let Some(d) = y.peek().copied().filter(char::is_ascii_digit) {
                    m.push(d);
                    y.next();
                }
                let (n, m) = (n.trim_start_matches('0'), m.trim_start_matches('0'));
                let o = n.len().cmp(&m.len()).then_with(|| n.cmp(m));
                if o != Ordering::Equal {
                    return o;
                }
            }
            (Some(c), Some(d)) => {
                let o = c.to_lowercase().cmp(d.to_lowercase());
                if o != Ordering::Equal {
                    return o;
                }
                x.next();
                y.next();
            }
        }
    }
}

/// List one folder: folders first, then files, each in natural order;
/// hidden entries (names starting with `.`), the build folders of
/// [`SKIP_DIRS`] and symbolic links are left out; at most [`MAX_ENTRIES`].
pub fn list_dir(dir: &Path) -> std::io::Result<Listing> {
    let mut entries = Vec::new();
    for e in std::fs::read_dir(dir)? {
        let Ok(e) = e else { continue };
        let name = e.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') {
            continue;
        }
        let Ok(meta) = std::fs::symlink_metadata(e.path()) else {
            continue;
        };
        let dir = meta.is_dir();
        if (dir && SKIP_DIRS.contains(&name.as_str())) || !(dir || meta.is_file()) {
            continue;
        }
        entries.push(Entry {
            name,
            path: e.path(),
            dir,
        });
    }
    entries.sort_by(|a, b| {
        b.dir
            .cmp(&a.dir)
            .then_with(|| natural_cmp(&a.name, &b.name))
    });
    let more = entries.len().saturating_sub(MAX_ENTRIES);
    entries.truncate(MAX_ENTRIES);
    Ok(Listing { entries, more })
}

/// A folder's state in the tree.
#[derive(Debug)]
pub enum Dir {
    /// Being listed on a background thread since `since` (seconds).
    Loading {
        since: f64,
        rx: Receiver<std::io::Result<Listing>>,
    },
    Listed(Listing),
    Failed(String),
}

/// What a visible row shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RowKind {
    Entry(Entry),
    /// The folder above is still being listed.
    Loading,
    /// "… and N more" under a folder over [`MAX_ENTRIES`].
    More(usize),
    /// The folder above could not be read.
    Failed(String),
}

/// One visible row: its depth (1 for the root's children) and content.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub level: usize,
    pub kind: RowKind,
}

impl Row {
    pub fn entry(&self) -> Option<&Entry> {
        match &self.kind {
            RowKind::Entry(e) => Some(e),
            _ => None,
        }
    }
}

/// The tree under a root folder.
#[derive(Debug, Default)]
pub struct Tree {
    pub root: Option<PathBuf>,
    pub dirs: HashMap<PathBuf, Dir>,
    pub expanded: HashSet<PathBuf>,
    pub selected: Option<PathBuf>,
}

impl Tree {
    /// Show `root` (a new folder starts collapsed and unselected).
    pub fn set_root(&mut self, root: Option<PathBuf>) {
        if self.root == root {
            return;
        }
        *self = Tree {
            root,
            ..Tree::default()
        };
    }

    /// Start listing `dir` in the background unless it is listed or being
    /// listed. `wake` is called when the listing is ready.
    pub fn request(&mut self, dir: &Path, now: f64, wake: impl Fn() + Send + 'static) {
        if self.dirs.contains_key(dir) {
            return;
        }
        let (tx, rx) = channel();
        let path = dir.to_owned();
        let spawned = std::thread::Builder::new()
            .name("text3-sidebar".into())
            .spawn(move || {
                let _ = tx.send(list_dir(&path));
                wake();
            });
        let state = match spawned {
            Ok(_) => Dir::Loading { since: now, rx },
            Err(e) => Dir::Failed(e.to_string()),
        };
        self.dirs.insert(dir.to_owned(), state);
    }

    /// Collect finished listings. Returns whether any arrived.
    pub fn poll(&mut self) -> bool {
        let mut changed = false;
        for d in self.dirs.values_mut() {
            if let Dir::Loading { rx, .. } = d
                && let Ok(result) = rx.try_recv()
            {
                *d = match result {
                    Ok(l) => Dir::Listed(l),
                    Err(e) => Dir::Failed(e.to_string()),
                };
                changed = true;
            }
        }
        changed
    }

    /// Forget every listing (Refresh); expanded folders and the selection
    /// stay and are listed again.
    pub fn refresh(&mut self) {
        self.dirs.clear();
    }

    /// The folders to list for the visible rows: the root and every
    /// expanded folder that is shown.
    pub fn wanted(&self) -> Vec<PathBuf> {
        let Some(root) = &self.root else {
            return Vec::new();
        };
        let mut out = vec![root.clone()];
        let mut i = 0;
        while i < out.len() {
            if let Some(Dir::Listed(l)) = self.dirs.get(&out[i]) {
                for e in &l.entries {
                    if e.dir && self.expanded.contains(&e.path) {
                        out.push(e.path.clone());
                    }
                }
            }
            i += 1;
        }
        out
    }

    /// The rows on screen, top to bottom. `loading_after` hides the
    /// Loading row for listings younger than that many seconds.
    pub fn rows(&self, now: f64, loading_after: f64) -> Vec<Row> {
        let mut out = Vec::new();
        if let Some(root) = &self.root {
            self.push_rows(root, 1, now, loading_after, &mut out);
        }
        out
    }

    fn push_rows(&self, dir: &Path, level: usize, now: f64, after: f64, out: &mut Vec<Row>) {
        match self.dirs.get(dir) {
            None => {}
            Some(Dir::Loading { since, .. }) => {
                if now - since >= after {
                    out.push(Row {
                        level,
                        kind: RowKind::Loading,
                    });
                }
            }
            Some(Dir::Failed(e)) => out.push(Row {
                level,
                kind: RowKind::Failed(e.clone()),
            }),
            Some(Dir::Listed(l)) => {
                for e in &l.entries {
                    out.push(Row {
                        level,
                        kind: RowKind::Entry(e.clone()),
                    });
                    if e.dir && self.expanded.contains(&e.path) {
                        self.push_rows(&e.path, level + 1, now, after, out);
                    }
                }
                if l.more > 0 {
                    out.push(Row {
                        level,
                        kind: RowKind::More(l.more),
                    });
                }
            }
        }
    }

    /// An item was created, renamed, moved or trashed (#928): update the
    /// listings already held instead of listing again, so the rows stay
    /// where they are. `old` left its folder (a trashed or moved item),
    /// `new` arrived in its folder, `dir` tells whether it is a folder. A
    /// moved folder takes its listings and what is expanded under it
    /// along; the selection follows `new`, or, for an item that only left,
    /// goes to `select`.
    pub fn applied(
        &mut self,
        old: Option<&Path>,
        new: Option<&Path>,
        dir: bool,
        select: Option<PathBuf>,
    ) {
        if let Some(old) = old {
            if let Some(Dir::Listed(l)) = old.parent().and_then(|p| self.dirs.get_mut(p)) {
                l.entries.retain(|e| e.path != old);
            }
            let moved: Vec<PathBuf> = self
                .dirs
                .keys()
                .filter(|k| k.starts_with(old))
                .cloned()
                .collect();
            for k in moved {
                let listing = self.dirs.remove(&k);
                if let (Some(new), Ok(rest)) = (new, k.strip_prefix(old))
                    && let Some(Dir::Listed(mut l)) = listing
                {
                    let to = crate::fileops::join_rel(new, rest);
                    for e in &mut l.entries {
                        if let Ok(r) = e.path.strip_prefix(old) {
                            e.path = crate::fileops::join_rel(new, r);
                        }
                    }
                    self.dirs.insert(to, Dir::Listed(l));
                }
            }
            let open: Vec<PathBuf> = self
                .expanded
                .iter()
                .filter(|p| p.starts_with(old))
                .cloned()
                .collect();
            for p in open {
                self.expanded.remove(&p);
                if let Some(new) = new
                    && let Ok(rest) = p.strip_prefix(old)
                {
                    self.expanded.insert(crate::fileops::join_rel(new, rest));
                }
            }
        }
        if let Some(new) = new {
            let name = new
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            if let Some(Dir::Listed(l)) = new.parent().and_then(|p| self.dirs.get_mut(p))
                && !name.starts_with('.')
                && !l.entries.iter().any(|e| e.path == new)
            {
                l.entries.push(Entry {
                    name,
                    path: new.to_owned(),
                    dir,
                });
                l.entries.sort_by(|a, b| {
                    b.dir
                        .cmp(&a.dir)
                        .then_with(|| natural_cmp(&a.name, &b.name))
                });
            }
            self.selected = Some(new.to_owned());
        } else if self
            .selected
            .as_deref()
            .is_some_and(|s| old.is_some_and(|o| s.starts_with(o)))
        {
            self.selected = select;
        }
    }

    /// The row to select when the entry at `path` goes: the next visible
    /// entry of its folder, else the one before it, else its folder.
    pub fn neighbour(&self, path: &Path) -> Option<PathBuf> {
        let parent = path.parent()?;
        if let Some(Dir::Listed(l)) = self.dirs.get(parent) {
            let i = l.entries.iter().position(|e| e.path == path)?;
            if let Some(e) = l
                .entries
                .get(i + 1)
                .or_else(|| i.checked_sub(1).and_then(|j| l.entries.get(j)))
            {
                return Some(e.path.clone());
            }
        }
        (self.root.as_deref() != Some(parent)).then(|| parent.to_owned())
    }

    /// Expand the folders from the root down to `path` (a file or folder
    /// inside the root) and select it. Returns false when it is outside.
    pub fn reveal(&mut self, path: &Path) -> bool {
        let Some(root) = self.root.clone() else {
            return false;
        };
        let Ok(rel) = path.strip_prefix(&root) else {
            return false;
        };
        let mut at = root;
        let parts: Vec<_> = rel.components().collect();
        for (k, c) in parts.iter().enumerate() {
            at.push(c);
            if k + 1 < parts.len() {
                self.expanded.insert(at.clone());
            }
        }
        self.selected = Some(path.to_owned());
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn listed(dir: &Path, entries: &[(&str, bool)]) -> Dir {
        Dir::Listed(Listing {
            entries: entries
                .iter()
                .map(|(n, d)| Entry {
                    name: (*n).into(),
                    path: dir.join(n),
                    dir: *d,
                })
                .collect(),
            more: 0,
        })
    }

    #[test]
    fn applied_changes_keep_the_listings_and_follow_a_moved_folder() {
        let root = PathBuf::from("/p");
        let mut t = Tree::default();
        t.set_root(Some(root.clone()));
        t.dirs.insert(
            root.clone(),
            listed(&root, &[("a", true), ("z.txt", false)]),
        );
        t.dirs
            .insert(root.join("a"), listed(&root.join("a"), &[("x.rs", false)]));
        t.expanded.insert(root.join("a"));
        t.selected = Some(root.join("a/x.rs"));
        // Rename the folder a to b: its listing, what is open and the
        // selection under it come along.
        t.applied(Some(&root.join("a")), Some(&root.join("b")), true, None);
        let Some(Dir::Listed(top)) = t.dirs.get(&root) else {
            panic!()
        };
        let names: Vec<&str> = top.entries.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(names, ["b", "z.txt"]);
        assert!(
            matches!(t.dirs.get(&root.join("b")), Some(Dir::Listed(l)) if l.entries[0].path == root.join("b/x.rs"))
        );
        assert!(!t.dirs.contains_key(&root.join("a")));
        assert!(t.expanded.contains(&root.join("b")));
        assert_eq!(t.selected, Some(root.join("b")));
        // A trashed file leaves; the selection goes to the neighbour.
        t.selected = Some(root.join("z.txt"));
        let next = t.neighbour(&root.join("z.txt"));
        assert_eq!(next, Some(root.join("b")), "no next one: the one before");
        t.applied(Some(&root.join("z.txt")), None, false, next.clone());
        assert_eq!(t.selected, next);
        // A new hidden file is not listed.
        t.applied(None, Some(&root.join(".env")), false, None);
        let Some(Dir::Listed(top)) = t.dirs.get(&root) else {
            panic!()
        };
        assert_eq!(top.entries.len(), 1);
        // A new file goes in its place in natural order.
        t.applied(None, Some(&root.join("a2.txt")), false, None);
        let Some(Dir::Listed(top)) = t.dirs.get(&root) else {
            panic!()
        };
        assert_eq!(top.entries[1].name, "a2.txt");
    }

    #[test]
    fn natural_order() {
        let mut v = vec!["file10", "File2", "file1", "a", "B", "file02b"];
        v.sort_by(|a, b| natural_cmp(a, b));
        assert_eq!(v, ["a", "B", "file1", "File2", "file02b", "file10"]);
    }

    #[test]
    fn listing_skips_hidden_and_build_folders() {
        let d = tempfile::tempdir().unwrap();
        for f in ["b10.txt", "b2.txt", ".hidden"] {
            std::fs::write(d.path().join(f), "").unwrap();
        }
        for f in ["src", "node_modules", ".git", "Docs"] {
            std::fs::create_dir(d.path().join(f)).unwrap();
        }
        let l = list_dir(d.path()).unwrap();
        let names: Vec<&str> = l.entries.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(names, ["Docs", "src", "b2.txt", "b10.txt"]);
        assert_eq!(l.more, 0);
    }

    #[test]
    fn rows_follow_expansion_and_reveal() {
        let d = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(d.path().join("a/b")).unwrap();
        std::fs::write(d.path().join("a/b/x.rs"), "").unwrap();
        std::fs::write(d.path().join("top.md"), "").unwrap();
        let mut t = Tree::default();
        t.set_root(Some(d.path().to_owned()));
        let list_all = |t: &mut Tree| {
            for _ in 0..4 {
                for dir in t.wanted() {
                    t.request(&dir, 0.0, || {});
                }
                let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
                while t.dirs.values().any(|d| matches!(d, Dir::Loading { .. })) {
                    t.poll();
                    assert!(std::time::Instant::now() < deadline);
                }
            }
        };
        list_all(&mut t);
        let names = |t: &Tree| -> Vec<(usize, String)> {
            t.rows(10.0, 0.3)
                .iter()
                .filter_map(|r| r.entry().map(|e| (r.level, e.name.clone())))
                .collect()
        };
        assert_eq!(names(&t), [(1, "a".into()), (1, "top.md".into())]);
        assert!(t.reveal(&d.path().join("a/b/x.rs")));
        list_all(&mut t);
        assert_eq!(
            names(&t),
            [
                (1, "a".into()),
                (2, "b".into()),
                (3, "x.rs".into()),
                (1, "top.md".into())
            ]
        );
        assert_eq!(
            t.selected.as_deref(),
            Some(d.path().join("a/b/x.rs").as_path())
        );
        // Refresh keeps what is open and selected.
        t.refresh();
        list_all(&mut t);
        assert_eq!(names(&t).len(), 4);
        assert!(!t.reveal(Path::new("/elsewhere/file")));
    }
}
