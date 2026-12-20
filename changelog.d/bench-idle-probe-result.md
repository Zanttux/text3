### Internal
- docs/BENCHMARKS.md: the macOS idle probe now records the measured answer. Text³ does not redraw while idle (flat CPU time, 0–1 wakeups per 3 s, main thread parked in the run loop); the changed bands are the window server's recomposite (#757, #835).

## Status
- Open question on idle redraws in the macOS probe closed: not Text³ (#757).
