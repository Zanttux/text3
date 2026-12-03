### Fixed
- Developers: `cargo test -p text3-platform` now builds on its own on macOS, not only as part of the whole workspace.

## Status
- Per-crate builds (#483, from the #482 review): text3-platform calls `NSArray::iter` (spell-check languages and guesses, open-file Apple Events) but did not list the objc2-foundation feature `NSEnumerator` that provides it; the workspace build only worked because another member enabled it through Cargo feature unification. The feature is now listed in crates/text3-platform/Cargo.toml (Cargo.lock unchanged; the app's resolved feature set and release binary are unchanged). CI's rust job gains a "per-crate check" step, `cargo check -p <crate> --all-targets --locked` once per library crate on all three runners, so a missing feature fails CI instead of only a local per-crate build. Checked on macOS: `cargo test -p <crate> --locked` and `cargo clippy -p <crate> --all-targets --locked -- -D warnings` for each of the eight crates.
