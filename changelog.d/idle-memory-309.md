### Performance
- Linux: about 0.4–0.8 MiB less memory after start-up. Text³ gives the memory start-up used and freed back to the system.

## Status
- Idle memory (#309, part of): 5 s after the first frame, a short-lived thread calls `text3_platform::release_free_memory` (glibc `malloc_trim`, #577). Linux VM RSS 123.7 → 123.3 MB with an empty window and 132.0 → 131.2 MB with a 2000-line file. New breakdown in docs/performance/idle-memory.md ("Where it goes now"):
  - Text³'s own heap is 2.5–3 MiB on every system (macOS `heap`; Linux massif).
  - The rest is the system and the graphics driver: Mesa 40 MiB in the Linux VM, about 60 MiB of the AMD OpenGL driver's on the owner's Windows PC (private 93 vs 32.5 MiB in the VM), 13.5 MiB of Metal on macOS.
  - macOS is at 40.5 MiB at 30 s with #673, which meets D45.
  - Proposed with numbers: a 128 px window icon on Linux (−0.19 MiB), deferring five Windows DLLs (up to 2.9 MiB of working set), and #292 for the driver share.
