### Documentation
- Website: "Fast and light" now shows the current comparison with other editors as a table, the same ranks as the README, with the reason for each row where Text³ is third or lower; on phones, one card per system.

## Status
- Website comparison from data (#739): `scripts/bench/report.py` also writes `docs/performance/scoreboard.json` (covered by `--check`); `website/build.py` renders it as a table with ranks in text and the reasons with issue links, and stops if the file is missing; the hand-written Mac sentence is replaced by a neutral one; `pages.yml` no longer copies the 2026-11-28 `compare-window.svg`.
