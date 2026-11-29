### Fixed
- Windows: Text³ now starts on computers without OpenGL 2.0 (virtual
  machines, remote desktops, missing graphics drivers). Before, it closed
  without a window.

## Status
- Windows renderer fallback (2026-11-30): the Windows runtime smoke test in
  the Windows 11 ARM VM (UTM, no GPU driver, OpenGL 1.1 only) showed the
  nightly exiting at once with `egui_glow requires opengl 2.0+`. When glow
  fails to start and `TEXT3_RENDERER` is not set, main.rs starts the same
  executable again with `TEXT3_RENDERER=wgpu` (Direct3D, software adapter
  if needed); winit allows one event loop per process, so it can't retry
  in place. The owner lock is released before the restart.
- Verified in the VM with a release build (aarch64-pc-windows-gnullvm): the
  restarted process opens the window, typing and Ctrl+S keep CRLF, Ctrl+Q
  quits with no process left. The x86-64 nightly under emulation was the
  failing case.
