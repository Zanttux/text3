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
- GLX stays first, as upstream. Only when the application gives a function
  (`glow_damage::set_egl_for_software`) that says Mesa can only draw in
  software on this X11 system (Text³'s is `text3_app::x11gpu`: no DRM
  render node, or an X server that does not share it, #874), the window is
  made through EGL, and through GLX if that fails (egui #2541, the reason
  upstream prefers GLX). With Mesa's software rasteriser only EGL reports
  the back buffer's age; GLX reports 0 ("unknown") and every frame would be
  drawn whole. Switching to EGL after GLX had found a software renderer was
  tried first: EGL then failed to start in the same process. Wayland (EGL),
  Windows (WGL) and macOS are unchanged.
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

A second, separate patch, marked `Text³ patch (#554)`, only measures:
`src/start_steps.rs` (new, public) holds a function the application may
install before `run_native`, and `src/native/run.rs` and
`src/native/glow_integration.rs` call it when a step of the OpenGL start
or of a frame has finished. Text³ installs it only with
`TEXT3_MEASURE_STARTUP`; otherwise each step is one check of an unset
`OnceLock`. The order of work is unchanged.

A third patch, marked `Text³ patch (#292)`, lets the application draw the
windows itself under X11, without OpenGL:

- `src/soft.rs` (new, public): the trait `Painter` and `set_painter`, a
  function the application gives before `run_native` and eframe asks once
  the event loop is known to be X11. When it answers with a painter no
  OpenGL context is made; otherwise the OpenGL renderer runs as before.
  Text³'s is `text3_app::softpaint` with `text3_app::cpuraster`.
- `src/native/soft_integration.rs` (new): `glow_integration.rs` with its
  OpenGL context taken out. Moving to a new eframe: make it again from the
  new `glow_integration.rs`.
- `src/native/run.rs`, `mod.rs`, `src/lib.rs`: the choice between the two.

- Text³ patch (#1299): `soft::Pace` keeps the frames the application asks for
  to the monitor's refresh rate, as nothing waits for the monitor there;
  input is drawn at once. `soft::set_paced(false)` turns it off. Immediate
  child viewports are not paced (Text³ has none).

A fourth, marked `Text³ patch (#1305)`, is two lines in `src/soft.rs`: it
re-exports winit's `set_connection_lost_hook` and `connection_lost` (see
winit below), as Text³ does not depend on winit itself.

Moving to a new eframe: copy the new crates.io source over
`vendor/eframe/` in one commit, then re-apply the marked changes (the
diff above) in the next; `cargo test -p text3-app damage` and the
screenshot comparison in docs/BENCHMARKS.md check the result. Drop the
patch when upstream eframe offers damage-limited drawing itself.

## winit 0.30.13 (#849)

Source: the published crates.io archive
<https://static.crates.io/crates/winit/winit-0.30.13.crate>, upstream
<https://github.com/rust-windowing/winit> commit
`e9809ef54b18499bb4f2cac945719ecc2a61061b` (recorded in
`.cargo_vcs_info.json`). Before extraction, its SHA-256 was checked against
the existing registry entry in Text³'s `Cargo.lock`:
`a6755fa58a9f8350bd1e472d4c3fcc25f824ec358933bba33306d0b63df5978d`.
The complete published archive is retained as a separate Cargo dependency,
under the patched-dependency exception in docs/CLEAN_ROOM.md, as with D51's
eframe fork. Its Apache-2.0 `LICENSE`, original authors in both manifests
and upstream provenance remain unchanged.

Two macOS files differ, marked `Text³ patch (#849)`:

- `src/platform_impl/macos/ffi.rs`: remove the declarations for
  `CGSMainConnectionID` and `CGSSetWindowBackgroundBlurRadius` and their
  now-unused imports.
- `src/platform_impl/macos/window_delegate.rs`: make `set_blur` a no-op
  for both values of its argument. Text³ does not use window background
  blur; keeping the function preserves callers without importing private
  macOS symbols. Other platforms are unchanged.

Two X11 files differ, marked `Text³ patch (#1284)`:
`src/platform_impl/linux/x11/window.rs` keeps the X server's last answers
about a window's size, place and `_NET_WM_STATE`, and `event_processor.rs`
forgets them on every `ConfigureNotify`, `ReparentNotify`, `MapNotify`,
`UnmapNotify` and `PropertyNotify` of that window. egui asks for them several
times a frame; each question waited for the server, about ten times for a
typed key. Offer it upstream; drop it when winit or egui-winit keeps them.

Three X11 files carry `Text³ patch (#1305)`, so that an X server that
ends does not take unsaved text with it: `src/platform_impl/linux/mod.rs`
keeps the application's hook, Xlib's I/O error handler that calls it and
the question whether the connection is broken (a round trip over XCB);
`x11/xdisplay.rs` installs the handler when a hook is set, and
`src/platform/x11.rs` makes both public (`set_connection_lost_hook`,
`connection_lost`). Without a hook nothing changes. winit's `expect`s on a
dead connection stay: the application's panic hook asks
`connection_lost` before anything is printed.

This retains the already-locked version and dependency graph; the vendored
source occupies about 3 MiB on disk. It adds no dependency or runtime work.
Keeping the registry crate would retain the private API imports. Binary
size and start-up measurements are separate checks, not inferred here.

To update, verify the new published archive against its registry checksum,
compare its macOS implementation, and reapply only these changes if still
needed. Remove `vendor/winit` and its Cargo patch when the selected upstream
release no longer imports private macOS APIs for window blur (by removing
blur, implementing it entirely with public APIs, or offering a feature
flag that excludes those imports with Text³'s selected features).
