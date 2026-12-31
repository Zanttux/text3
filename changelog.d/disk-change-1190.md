### Changed
- A file that another program changed is noticed when you come back to the window or open its tab. A tab without unsaved changes is reloaded, and Undo brings the old text back. With unsaved changes your text stays and the status bar says **Changed on disk**, with Revert to Saved, Compare with Saved Version and Keep My Version. A deleted or unreadable file is told there too, and closing a tab asks first when its file is gone, unreadable or holds something else (#1190).
- **Revert to Saved** can now be undone (#1190).

## Status
- #1190: checked on focus and tab activation on a thread of its own, no watcher and no polling, nothing on the first frame. Files of 256 MiB and more are not read back into a tab; they are told as changed. A reload is always an undo step of its own. After an undone reload auto-save waits for a Save. Tested headlessly with real files; not tried by hand in the running app, with a screen reader or on a network disk, and start-up and typing were not measured.
