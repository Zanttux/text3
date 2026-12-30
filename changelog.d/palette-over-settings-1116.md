### Fixed
- The command palette, the in-window menu or a question opened from them over
  Settings (or another floating window) gives the keyboard back to that
  window, not to the text behind it (#1116).
- Esc in the command palette or the in-window menu over Settings closes the
  palette or the menu, not Settings (#1116).
- Find… chosen with the mouse from the in-window menu while Settings is open
  has the keyboard in the Find field (#1116).

## Status
- #1116: one way back (`leave_overlay`, `return_home`) for the palette, the
  in-window menu and dialogs. Headless tests; not tried on Windows or Linux.
