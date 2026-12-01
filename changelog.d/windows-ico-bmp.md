### Fixed
- Windows: the installer window and its taskbar button show the Text³
  icon.

## Status
- #313 (2026-12-01): text3.ico stored every size PNG-compressed; the Inno
  Setup wizard's window/taskbar icon stayed empty (Explorer showed the
  icon). scripts/make-icons.py now writes 16–128 px as 32-bit DIBs with
  an AND mask and only 256 px as PNG (decoded with a small PNG reader, no
  new dependency); pixels checked against the source PNGs.
