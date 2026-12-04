### Changed
- The performance page is regenerated from its script without losing text: the note on how the find workload is timed is now part of the generator, and CI checks that the published page matches it.

## Status
- PERFORMANCE.md regeneration (#490): the #371 sentence (find bar drawn before the first search, `find_frame_max_ms`) moved from the hand-edited page into `scripts/bench/report.py`, so `python3 scripts/bench/report.py` on main leaves `docs/PERFORMANCE.md` and every chart unchanged. `report.py --check` generates into a scratch directory and lists any committed file that differs; `scripts/bench/test_report.py` runs it in CI's existing bench unittest step (no new job). Text that is not generated belongs in `docs/performance/*.md`, which report.py includes.
