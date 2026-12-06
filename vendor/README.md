# Patched dependencies

Crates here replace their crates.io release through `[patch.crates-io]`
in the workspace `Cargo.toml`. Each is the published crate, unchanged
except for the Text³ patch described below, plus its licence texts. They
are not workspace members: `cargo fmt`, `cargo clippy --workspace` and
`cargo test --workspace` do not cover them. Test a patch with
`cargo test -p <crate> --locked --lib`.

## eframe 0.37.0 (#650)

From crates.io (`~/.cargo/registry/src/*/eframe-0.37.0`: `src`, `data`,
`Cargo.toml`, `README.md`); `LICENSE-MIT` and `LICENSE-APACHE` from the
egui repository at tag `0.37.0`. The first commit of #650 is the
unchanged copy, so `git diff <that commit> -- vendor/eframe` shows the
whole patch:

- `src/native/same_frame.rs` (new) and its use in
  `src/native/wgpu_integration.rs`: on macOS a frame whose shapes,
  textures, window size, scale and clear colour equal the last frame
  presented is not tessellated, painted or presented again. Any window
  event other than input, a hidden window, a screenshot request or a
  surface error has the next frame painted. Every change is marked
  "Text³ patch (#650)".
- `src/native/mod.rs`: the module.
- `Cargo.toml`: the dev-dependency `directories` is removed (used only by
  the `persistence` feature's tests), so `cargo test -p eframe` runs from
  this workspace.

To update eframe: copy the new release over `vendor/eframe` in one
commit, apply the patch again in the next, update the version here and
in `Cargo.toml`, and run `cargo test -p eframe --locked --lib same_frame`.
Drop the patch (and this directory) if egui ships an equivalent.
