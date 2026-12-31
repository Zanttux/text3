### Changed
- Copy and Cut without a selection now use each caret's whole line. Pasting a line copied this way inserts it above the current line while keeping the caret's column (#1191).

## Status
- #1191: Copy and Cut use each caret's line once, preserve its original line ending, and paste above the current line without moving the caret within it. Headless regression tests cover CRLF, the final line without a break, several carets, empty text, ordinary paste and focus loss. `scripts/check.sh` and 110 benchmark script tests passed; the locked workspace run reached the known sandbox-only `text3-io` mode assertion (requested 4755, observed 0755) after app and core tests passed. No GUI run, UI strings or dependencies changed. Delete Line on the empty last line still removes the break before it (#1201).
