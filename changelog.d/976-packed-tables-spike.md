### Internal
- Spike of compressed Tree-sitter parse tables (ADR 0009 option b): the C#
  tables shrink from 7.07 MB to 0.37 MB in the binary and are inflated in
  about 3 ms on first use. Nothing in the app changed.

## Status
- #976 (spike): measured go for option b on macOS arm64 with C#, with the
  Windows and Linux builds still to prove; the prototype lives in
  `scripts/spike-976/` and is not built by the workspace. No UI strings, no
  new crates in the app.
