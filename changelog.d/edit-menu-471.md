### Changed
- The Edit menu is shorter (17 entries): Go to Anything…, Go to Line…, Go to Heading… and Next/Previous Spelling Error are in a new **Edit › Go To** submenu (the Spelling submenu is gone), Toggle Line Comment is in **Edit › Lines**, and Multiple Cursors sits next to Select All. Every shortcut is unchanged.

## Status
- Edit menu regrouped (#471, G1 design decision on the issue): `GO_TO_ITEMS` replaces `SPELLING_ITEMS`, `LINE_ITEMS` gains Toggle Line Comment after Outdent Lines, Complete Word (#465) sits directly before Lines ▸. `menu-go-to` in all 26 locales replaces `menu-spelling`. The menu test keeps its 20/10 limits with no exception and caps Edit at 17. In-window submenu titles now expose their expanded state to screen readers (`edit_go_to_submenu_holds_go_to_line`). No shortcut, preset, Notepad++ import or native accelerator changed. Wiki and STATUS menu paths follow.
