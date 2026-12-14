### Internal
- Editor comparison on macOS: the window server's second composite of an idle window (bytes off by 1 or 2) no longer counts as a change, and a key has settled when the window stops changing rather than when frames stop coming; the long-line workloads measure Text³ again (#835).

## Status
- #835: macOS editor comparison ignores the window server's ±1–2 recomposite of idle windows (`ROUNDING` in mac-helper.swift, recorded per run as `rounding`); Text³ `type-long-line-end` 39 of 40 keys missed → 0, timeouts 40 → 0; `scroll-long-line-end` passes. Cause shown with a bare Metal and a bare Core Animation window; Text³ draws nothing while idle (docs/BENCHMARKS.md).
