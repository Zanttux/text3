### Fixed
- The default-apps offer and dialogs with buttons no longer show a large
  empty area below their buttons.

## Status
- Linux runtime smoke test (STATUS "Next", 2026-11-30): `scripts/smoke/linux.sh`
  in the Ubuntu 24.04 ARM VM under Xvfb + openbox, release build of batch 3:
  window opens, typing "äö€ test" on a Finnish layout (setxkbmap fi) is
  saved as UTF-8, a CRLF file keeps CRLF, Ctrl+S saves ("Saved a.txt"),
  Ctrl+Q quits. Found and fixed: right-to-left button rows took the whole
  available height (default-apps window and `dialogbuttons::row`); now one
  row tall. Not covered: IME composition, in-window menu navigation by mouse
  (the first-start default-apps offer was in front), Wayland.
