### Performance
- The find benchmark times the search alone: opening the find bar is
  measured separately, so a slow first frame on a CI runner no longer
  reads as a slow search.

## Status
- #371 (2026-12-02): macOS CI find-50mb find_ms failed four jobs at
  651–1167 ms (budget 450) with no code change. In 105 macOS workloads
  jobs of 2026-12-01/02 (315 runs) find_ms is bimodal: 294 runs median
  153 ms (p95 295), 21 runs at 1077–1250 ms, i.e. a fixed ~1 s stall,
  only on the 3-vCPU "Apple M1 (Virtual)" runners (0 of 15 runs on the
  5-vCPU M2 Pro ones) and on both runner images (20261123.0526.1 and
  20261130.0538.1). find_regex_ms stalled once in 315 runs. Plain and
  regex search use the same regex engine (the plain query is escaped),
  so no CPU-feature path; stalls hit runs 1–3 alike, so no first-run or
  page-cache effect. The plain find was the only timed search that
  started in the frame that opened the bar. The driver now opens the bar,
  waits five frames (`find_bar_ms`), then times both searches, and
  records frames and the longest frame per search. Apple M5, 10 runs:
  find_ms median 29.6 → 33.2 ms (p95 43.0 → 38.6), find_regex_ms 30.9 →
  28.3 ms, find_bar_ms 69.3 ms. New find_bar_ms limits, about 3x the
  medians: 210 ms shared (M5), Linux 380 (ubuntu 125.8), macOS 720 (M1
  runners 232-242), Windows 2650 (WARP, 856-877); find_ms and
  find_regex_ms limits unchanged.
