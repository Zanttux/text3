### Performance
- Where Text³ presents without waiting for the display (macOS, and Windows when it falls back to Direct3D), frames that no input asked for, such as animations and background progress, are held to at most 120 per second; typed keys and mouse input are still drawn at once.

## Status
- Frame pacing (2026-12-01, #300 follow-up to #301): `shell/pacing.rs`, a non-input frame waits until 8.3 ms after the previous one started. On an Apple M5 no difference (log workload CPU 0.61-0.63 s either way); CI macOS log-filter times rose after #301 (medians ~750 → ~1400 ms on shared paravirtual runners, noisy), which this is meant to rule in or out.
