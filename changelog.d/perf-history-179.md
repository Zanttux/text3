### Performance
- Speed and memory over time (#179): the large-file measurements of every
  CI run on main are collected per commit (`scripts/bench/history.py`)
  and drawn in docs/PERFORMANCE.md. The website shows the comparison with
  other editors.

## Status
- Performance history (#179): `scripts/bench/history.py` merges CI
  `workloads-<os>` artifacts of main into bench/results/history.json
  (medians per commit and system, survives artifact expiry); report.py
  draws five trend charts; the hand-written PERFORMANCE.md notes moved into
  the results file so regeneration keeps them; website "Fast and light"
  section with the comparison chart. Still open in #179: comparisons with
  other editors on Windows and Linux (throwaway CI runners).
