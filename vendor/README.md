# Patched dependencies

Text³ builds these crates from this folder instead of crates.io
(`[patch.crates-io]` in the workspace `Cargo.toml`). Each one is the
published source, unchanged except for the patch described here, so a
new upstream version can be compared and the patch moved over.

## eframe 0.37.0 (#742)

Source: crates.io `eframe` 0.37.0 (egui commit `3c6eb826`,
`crates/eframe`), MIT OR Apache-2.0 (licence texts beside it). The first
commit that added it holds the source unchanged; `git diff` against that
commit shows the patch. Every changed place is marked `Text³ patch (#742)`.

What the patch does, OpenGL (glow) renderer only:

- `src/glow_damage.rs` (new, public): a hook the application installs
  before `run_native`. Before each frame eframe tells it the frame's
  primitives, size, scale, clear color, the textures written before it
  (which texels) and the back buffer's age; the hook answers which
  rectangles to draw, or everything. Text³'s hook is `text3_app::damage`
  (tile hashes, tested there).
- `src/native/glow_integration.rs`: with a hook, the frame is not cleared
  before `update`; it is cleared and drawn only inside the hook's
  rectangles (scissor), the rest of the back buffer is kept, and the whole
  buffer is presented as before (`paint_damaged`). Without a hook nothing
  changes.
- GLX stays first, as upstream. Only when the application asks for it
  (`glow_damage::set_egl_for_software`) and an X11 system has no DRM
  render node (`/dev/dri/renderD*`, so Mesa can only draw in software),
  the window is made through EGL, and through GLX if that fails (egui
  #2541, the reason upstream prefers GLX). With Mesa's software
  rasteriser only EGL reports the back buffer's age; GLX reports 0
  ("unknown") and every frame would be drawn whole. Switching to EGL after
  GLX had found a software renderer was tried first: EGL then failed to
  start in the same process. Wayland (EGL), Windows (WGL) and macOS are
  unchanged.
- Texture writes in immediate viewports (drawn whole) are counted
  (`writes_elsewhere`), so the hook can draw other viewports whole after
  them; textures are shared.
- `glow_damage::renderer` and `is_software` name the OpenGL renderer and
  tell a software rasteriser (llvmpipe, softpipe, swrast); Text³ installs
  its hook only for those.
- `src/lib.rs`: `pub mod glow_damage`.

Why: without a GPU (virtual machines, remote desktops, computers without
a working driver) Mesa's llvmpipe rasterises each frame on the CPU, and
egui draws four frames for a typed key (press, release and the frame
after each). Drawing only the changed tiles cut a typed key from about
90 to 15 ms of CPU time in the Linux VM and its first frame from 9.5 to
2.6 ms (docs/BENCHMARKS.md "Damage-limited frames", #742).

Moving to a new eframe: copy the new crates.io source over
`vendor/eframe/` in one commit, then re-apply the marked changes (the
diff above) in the next; `cargo test -p text3-app damage` and the
screenshot comparison in docs/BENCHMARKS.md check the result. Drop the
patch when upstream eframe offers damage-limited drawing itself.
