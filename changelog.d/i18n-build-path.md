### Internal
- The locale build script finds locales/ from the checkout being built, not the one it was first compiled in (a shared target directory broke builds after a worktree was removed).
