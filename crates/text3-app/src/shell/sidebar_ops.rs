//! Folder sidebar file operations (#928): new file and folder, rename and
//! move, move to the system trash. Data safety first: nothing is replaced
//! (`fileops` fails when the target exists), nothing is deleted for good
//! (the system trash or an error that says the item was not deleted), and
//! open tabs follow a rename with their unsaved edits.

use std::path::PathBuf;

use text3_app::fileops::{self, OpError};

use super::*;

impl Shell {
    /// The system's name for its trash, in the interface language.
    pub(super) fn bin_name(&self) -> String {
        let key = if cfg!(target_os = "macos") {
            "sidebar-bin-macos"
        } else if cfg!(windows) {
            "sidebar-bin-windows"
        } else {
            "sidebar-bin-other"
        };
        self.t(key, &[])
    }

    /// The words under the name field for `e`; `fail` is the message for
    /// a failure of the system itself.
    fn op_message(&self, e: &OpError, name: &str, fail: &str) -> String {
        let name: FluentValue<'_> = name.to_owned().into();
        match e {
            OpError::Empty | OpError::Invalid => self.t("sidebar-err-invalid", &[]),
            OpError::Outside => self.t("sidebar-err-outside", &[]),
            OpError::Exists => self.t("sidebar-err-exists", &[("name", name)]),
            OpError::Io(io) => self.t(fail, &[("name", name), ("reason", io.to_string().into())]),
        }
    }

    /// Enter in the name field of a rename or move.
    pub(super) fn sidebar_rename(&mut self, from: PathBuf, input: String) {
        let Some(root) = self.folder.root.clone() else {
            return;
        };
        let base = from
            .parent()
            .map_or_else(|| root.clone(), Path::to_path_buf);
        let shown = input.trim().to_owned();
        let to = match fileops::resolve(&root, &base, &input) {
            Ok(to) => to,
            Err(e) => {
                let m = self.op_message(&e, &shown, "sidebar-err-rename");
                self.sidebar.fail(m);
                return;
            }
        };
        if to == from {
            self.sidebar.finish();
            return;
        }
        let dir = std::fs::symlink_metadata(&from).is_ok_and(|m| m.is_dir());
        // Looked at before the change: afterwards the old path is gone.
        let hit = self.ws.tabs_under(&from);
        let old_real = from.canonicalize().ok();
        if let Err(e) = fileops::rename(&from, &to) {
            let m = self.op_message(&e, &shown, "sidebar-err-rename");
            self.sidebar.fail(m);
            return;
        }
        self.ws.retarget_tabs(&hit, &from, &to);
        for log in self.logs.values_mut() {
            if let Some(n) = fileops::retarget(&log.path, &from, &to) {
                log.path = n;
            }
        }
        self.carry_history(old_real, &to);
        self.sidebar.tree.applied(Some(&from), Some(&to), dir, None);
        self.sidebar.finish();
        let name = to.strip_prefix(&root).unwrap_or(&to).display().to_string();
        self.status = Some((self.t("sidebar-renamed", &[("name", name.into())]), false));
    }

    /// Local history follows a renamed file or folder: its versions are
    /// copied (the old ones stay), off the UI thread and in order with the
    /// other history work.
    fn carry_history(&mut self, old_real: Option<PathBuf>, new: &Path) {
        let (Some(store), Some(old), Ok(new)) =
            (self.history.clone(), old_real, new.canonicalize())
        else {
            return;
        };
        let previous = self.history_job.take();
        self.history_job = history_thread("text3-history-carry", move || {
            if let Some(previous) = previous {
                let _ = previous.join();
            }
            if let Err(e) = store.carry(&old, &new) {
                eprintln!("text3: local history not moved: {e}");
            }
        });
    }

    /// Enter in the name field of a new file or folder.
    pub(super) fn sidebar_create(&mut self, dir: PathBuf, folder: bool, input: String) {
        let Some(root) = self.folder.root.clone() else {
            return;
        };
        let shown = input.trim().to_owned();
        let made = fileops::resolve(&root, &dir, &input).and_then(|path| {
            if folder {
                fileops::create_dir(&path)?;
            } else {
                fileops::create_file(&path)?;
            }
            Ok(path)
        });
        let path = match made {
            Ok(p) => p,
            Err(e) => {
                let m = self.op_message(&e, &shown, "sidebar-err-create");
                self.sidebar.fail(m);
                return;
            }
        };
        self.sidebar.tree.applied(None, Some(&path), folder, None);
        self.sidebar.finish();
        let name = path
            .strip_prefix(&root)
            .unwrap_or(&path)
            .display()
            .to_string();
        self.status = Some((self.t("sidebar-created", &[("name", name.into())]), false));
        if !folder {
            self.open(&path);
            self.focus_active();
        }
    }

    /// Delete or Move to Trash on a row: a file goes at once (the trash
    /// keeps it), a folder asks once, saying how much is in it.
    pub(super) fn sidebar_trash_request(&mut self, path: PathBuf, dir: bool) {
        if dir {
            let count = fileops::count_items(&path, 100_000);
            self.dialog = Some(Dialog::ConfirmTrash(path, count));
        } else {
            self.sidebar_trash(&path);
        }
    }

    /// Move `path` to the system trash. When the system cannot, nothing is
    /// changed and a dialog says the item was not deleted; there is no
    /// other way to remove it.
    pub(super) fn sidebar_trash(&mut self, path: &Path) {
        let dir = std::fs::symlink_metadata(path).is_ok_and(|m| m.is_dir());
        let hit = self.ws.tabs_under(path);
        let next = self.sidebar.tree.neighbour(path);
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        match (self.trash)(path) {
            Ok(()) => {
                // Open tabs keep their text; saving makes the file again.
                self.ws.mark_tabs_missing(&hit);
                self.sidebar.tree.applied(Some(path), None, dir, next);
                let bin = self.bin_name();
                self.status = Some((
                    self.t(
                        "sidebar-trashed",
                        &[("name", name.into()), ("bin", bin.into())],
                    ),
                    false,
                ));
            }
            Err(e) => {
                let bin = self.bin_name();
                let m = self.t(
                    "sidebar-err-trash",
                    &[
                        ("name", name.into()),
                        ("bin", bin.into()),
                        ("reason", e.to_string().into()),
                    ],
                );
                self.dialog = Some(Dialog::Error(m));
            }
        }
    }

    /// Rename File needs a file inside the open project folder: the
    /// sidebar renames only there, and a file elsewhere must not switch the
    /// project folder.
    pub(super) fn can_rename_active_file(&self) -> bool {
        let (Some(root), Some(f)) = (self.folder.root.as_ref(), self.editor().file()) else {
            return false;
        };
        f.path.starts_with(root) && !self.ws.active().viewer
    }

    /// Rename File (palette): the active tab's file, in the sidebar's name
    /// field (shown if hidden), the same code path as F2 there.
    pub(super) fn rename_active_file(&mut self) {
        if !self.can_rename_active_file() {
            return;
        }
        let Some(path) = self.editor().file().map(|f| f.path.clone()) else {
            return;
        };
        self.reveal_in_sidebar();
        self.sidebar.begin_rename(&path, false);
    }
}
