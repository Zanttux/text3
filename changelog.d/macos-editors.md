### Performance
- The editor comparison now runs on macOS too, against TextEdit, CotEditor and Visual Studio Code: start-up, opening 10 MB and 100 MB files, typing and Page Down latency read back from the screen, and memory. The README scoreboard shows all three systems.

## Status
- macOS editor comparison (2026-11-30): `scripts/bench/editors.py` Mac backend through `scripts/bench/mac-helper.swift` (line-based server: window list, process list and rusage through libproc, AX window placement, CGEvent keys, ScreenCaptureKit frames with display times for the Typometer loop). Needs Screen Recording and Accessibility. Each file is opened from an APFS clone in the scratch profile (TextEdit saves typed text in place). Sublime Text is skipped on macOS (no separate profile). First results on an Apple M5: Text³ 1st in start-up (280 ms) and 10 MB open (289 ms), 2nd in 100 MB open (584 vs TextEdit 565 ms), memory and Page Down, 3rd in typing (17.9 vs 16.8 ms, all four within one 120 Hz refresh).
