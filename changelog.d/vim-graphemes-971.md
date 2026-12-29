### Fixed
- Vim key mode moves and deletes whole visible characters, including combining marks and emoji sequences, with `h`, `l`, `x`, `X`, word motions and Visual selection.

## Status
- #971 review fix: an external selection whose endpoint cuts through a grapheme (including CRLF) stays exactly visible and cannot be changed by a Vim key; Escape dismisses it. Both selection directions are covered by an editor regression. G1 Codex design review against `docs/UX.md`: the selection remains visible and the existing Escape gesture dismisses it; no control, wording, or style changed. G4: no text outside the shown range is removed. No new dependency or locale string. The added fast path uses ASCII boundaries and falls back to Unicode grapheme segmentation elsewhere; it was written for Text³ from Unicode grapheme boundary behavior, with no copied implementation.

  G2 headless release comparison, macOS 27.2.1 arm64, `main` 7a4a4290 against 9f655b91 plus this review fix: `text3-core/examples/vim_motion_probe.rs` on three 4,096-character ASCII lines, 200 complete key sequences per batch, five batches per run, median nanoseconds per sequence; two alternating main/branch runs with separate build directories and no concurrent benchmarks. Results below retain every run (run 1, run 2); all final differences are within 5%. This measures the motion state machine, not GUI frame time.

  | Motion | main 1 | branch 1 | main 2 | branch 2 |
  |---|---:|---:|---:|---:|
  | `1000l` | 224,807 | 218,076 | 231,041 | 212,214 |
  | `1000h` | 261,553 | 259,095 | 268,526 | 254,785 |
  | `j` at column 1,024 | 203,551 | 201,318 | 207,324 | 201,342 |
  | `2j` at column 1,024 | 331,496 | 334,168 | 329,842 | 320,866 |

  The first probe before the ASCII fast path showed regressions of roughly 40% for counted horizontal motions and 90% for vertical motion. The initial #971 checks passed, except the locked workspace suite stopped at the sandbox-only `text3-io` mode-4755 permission test. For this follow-up, `scripts/check.sh` passed with a writable copy of Cargo's advisory database; the locked workspace suite passed outside the sandbox (the same `text3-io` test failed only inside it). No GUI run.
