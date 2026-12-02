### Packaging
- Windows: every build now checks that the installer and text3.exe carry
  the Text³ icon, so the installer cannot ship without one again.

## Status
- #313 Windows installer icon check (2026-12-02): text3.iss already set
  SetupIconFile and UninstallDisplayIcon; the missing icon came from the
  PNG-compressed small sizes, fixed by #320. New
  `scripts/check-windows-icon.py` (stdlib only) checks that text3.iss
  sets both, that the .ico named by SetupIconFile and text3.rc exists,
  and that it holds 16/32/48/256 px with sizes below 256 as bitmaps; given
  built files it reads the PE icon resources of the setup .exe and of
  text3.exe in the portable zip. Runs in CI (sources) and in the Package
  workflow's Windows job (built files). Verified on CI artifacts: the
  build of run 46853898100 (after #320) passes; the build of run
  46551624002 (before #320) fails with "PNG-compressed" for 16-128 px in
  both the installer and text3.exe. Not checked by eye on Windows:
  shortcuts and Apps & features use text3.exe's icon, which the check
  covers. No UI change, so no G1 review.
