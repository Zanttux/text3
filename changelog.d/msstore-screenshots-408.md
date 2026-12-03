### Documentation
- Microsoft Store screenshots are taken from a real Windows build: a
  documented procedure and scripts for the Windows 11 VM.

## Status
- #408 (2026-12-03): Microsoft Store screenshots from the v0.2.4 arm64
  MSIX (store build `text3.exe`, SHA-256 checked on the Mac and in the
  VM) in the Windows 11 VM at 1920×1080, 100 %: eight scenes of the
  listing plan (#406) in `store/msstore/en-US/screenshots/`.
  `scripts/screenshots/windows-scenes.py` writes the sample files of
  shoot.py and per-scene config and session; `shoot-windows.ps1` runs in
  the desktop session, maximises the window with the taskbar on
  auto-hide and captures the window with `PrintWindow` (a screen copy
  would include the unactivated VM's "Activate Windows" notice).
  Procedure in docs/TESTING.md.
  Found on the way: in a restored split only the focused pane is
  syntax-highlighted until the other pane has had focus once.
