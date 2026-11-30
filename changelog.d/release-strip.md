### Performance
- Smaller downloads: release builds leave out the symbol table, about 12 %
  smaller (Linux binary 59.9 → 52.4 MB).

## Status
- D35 (2026-11-30): `strip = "symbols"` in the release profile, new
  `profiling` profile with symbols. Cause: main's package job had failed
  since batch 4 (a076462): Linux binary 61.52 MB over the 60 MB budget
  after 17 more languages, so no nightly was published from a076462 to
  5e0859a. The batch PRs had not run the package workflow (its path filter
  skips code-only changes). Measured with `strip` on the aarch64 VM build:
  59.9 → 52.4 MB, gzip 15.6 → 14.4 MB.
- Package workflow now also runs on pull requests that change Cargo.toml,
  Cargo.lock, a crate manifest, the size budget or its script, so a size
  regression fails the PR instead of main.
