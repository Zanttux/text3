### Performance
- Linux: slightly less memory after start-up (0.4–0.8 MiB): Text³ gives back to the system the memory start-up used and freed.

## Status
- Idle memory (#309, part of): 5 s after the first frame, a short-lived thread calls `text3_platform::release_free_memory` (glibc `malloc_trim`, #577). Linux VM RSS 120.82 → 120.45 MiB with an empty window (5 runs, spreads 120.72–120.94 and 120.40–120.51; marginal) and 128.92 → 128.10 MiB with a 2000-line file (3 runs). New breakdown in docs/performance/idle-memory.md ("Where it goes now"):
  - Text³'s own heap is 2.5–3 MiB before the spell checker, measured on Linux (massif) and macOS (`heap`); spellbook adds 4.15 MiB on Linux once a tab has words. Windows has no heap breakdown.
  - The rest is the system and the graphics driver: Mesa 40 MiB in the Linux VM, about 60 MiB of the AMD OpenGL driver's on the owner's Windows PC (private 93 vs 32.5 MiB in the VM), 13.5 MiB of Metal on macOS.
  - macOS is at 40.5 MiB at 30 s with #673, which meets D45.
  - Proposed with numbers: a 128 px window icon on Linux (−0.19 MiB), deferring five Windows DLLs (up to 2.9 MiB of working set), and #292 for the driver share.
