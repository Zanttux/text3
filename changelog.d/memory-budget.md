### Documentation
- Memory budget defined on the app's own memory, with RSS still reported
  (docs/DECISIONS.md D34).

## Status
- D34 (2026-11-30): the idle memory budget (100 MiB) is judged on the app's
  own memory (macOS private footprint 59 MiB, Linux anonymous, Windows
  working set) on a GPU desktop; RSS stays reported. The roadmap start-up
  line is Done: Linux and Windows runs and typing p95 exist
  (BENCHMARKS.md, PERFORMANCE.md); a true cold start remains unmeasured.
