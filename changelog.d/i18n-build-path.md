### Internal
- The locale build script finds locales/ from the checkout being built, not the one it was first compiled in (a shared target directory broke builds after a worktree was removed).

## Status
- Build: the locale build script reads CARGO_MANIFEST_DIR at run time; a shared target directory no longer breaks after a worktree is removed.
