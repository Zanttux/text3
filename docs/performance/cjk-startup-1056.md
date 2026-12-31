# CJK fonts at startup on macOS, #1056

What the CJK faces that #1041 sets up before the first frame cost in an
English interface: the ignored test `startup_cost_of_cjk_faces`, release
profile, headless, macOS 27.2, Apple M5, 2026-12-31. It finds and maps the
faces, sets the fonts up and runs one egui pass with one label.

| | Without CJK faces | With them (as shipped) | Difference |
|---|---|---|---|
| First set-up of a process, median of 10 processes | 0.58 ms | 0.72 ms | 0.14 ms |
| Later set-ups, median of 100 | 0.29 ms | 0.35 ms | 0.06 ms |
| Resident memory of one set-up, median of 10 | 3,728 KiB | 4,720 KiB | about 1 MB |

- The issue's 0.55 and 1.30 ms were from a debug build.
- The files are mapped, so the memory is at least partly pages of the font
  files that the system can take back. The split was not measured.
- The first process of each kind took 3.7 and 4.6 ms, one sample each. A
  start after a reboot, with the font files not in memory, was not measured.

With a window, #1041 measured its change against main in release
builds (changelog.d/cjk-1041.md): 20 alternating warm starts each, median
138.4 and 141.7 ms (+2.4 %), p95 147.9 and 151.8 ms, idle resident memory
+0.8 MiB. That is 3.3 ms, far more than the 0.14 ms here. Whether the rest
is the spread of the runs or work this test does not see is not known.

**Decision:** the faces stay where they are. The start with a window is
within G2's 5 % and the 250 ms budget, and the set-up itself is 0.14 ms, so
moving it can win little. Setting the faces up later means setting all fonts
again, with a new glyph atlas, at the first CJK character, in the middle of
typing with an input method, where a visible change of font is what #1041
removed.
