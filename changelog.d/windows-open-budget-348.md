### Performance
- CI: the Windows limits for opening a 10 MB and a 100 MB file follow how much GitHub's software-painting Windows runners vary between runs, so a slow runner no longer fails a check that passes on rerun.

## Status
- #348 Windows open budgets (2026-12-02): 105 windows-latest workload jobs of 2026-11-30 to 2026-12-02 split by runner kind (90 WARP, 15 faster adapter). open-10mb shown_ms medians: WARP 239.9 ms (p95 348.7, max 587.8), faster 84.4 ms; open-100mb: WARP 446.1 ms (p95 529.0, max 693.9), faster 332.7 ms. Open call unchanged (23.5 / 217 ms) and WARP medians equal before and after #323 (238.7 vs 241.9 ms): runner variance, not a regression; both over-limit commits passed on rerun. Windows limits: open-10mb 450 -> 720 ms (about 3x the WARP median), open-100mb 600 -> 900 ms (about 2x, half of it is CPU time); decision in PR.
