### Changed
- Extend the editor-comparison harness with single-line JSON opening, typing and scrolling from the end, find activity in a 100 MB log, and 60-second idle CPU and macOS interrupt-wakeup accounting. Unsupported measurements are explicitly unavailable; no new performance results are claimed.

## Status
- Partial #783 implementation: original Codex implementation for Text³, using existing project benchmark methods and operating-system counters; no external code, assets or dependencies. Headless regression coverage and a display-free dry run added. Find first-match and count-completion timings remain explicitly unavailable without a semantic observer; CPU quiet is labelled only as a proxy. Historical reports and rankings are unchanged. GUI measurements have not been run.
