### Fixed
- Vim key mode moves and deletes whole visible characters, including combining marks and emoji sequences, with `h`, `l`, `x`, `X`, word motions and Visual selection.

## Status
- #971: Vim motions, `x`/`X`, operators and the inclusive Visual head use grapheme cluster boundaries. Headless core and editor regressions cover combining marks, flags, ZWJ emoji, counts and both Visual directions. G1 designer review approved the existing presentation; no new UI strings or dependencies. `scripts/check.sh` passed; the locked workspace suite stopped at the known sandbox-only `text3-io` mode-4755 permission test (also fails alone). No GUI run.
