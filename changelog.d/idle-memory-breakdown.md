### Documentation
- docs/PERFORMANCE.md shows where Text³'s memory goes after start-up
  (font atlas, spell checker, graphics driver, libraries), measured in the
  Linux and Windows test machines, with the fixes to make next.

## Status
- #309 step 1 (2026-12-01): idle memory breakdown on 45a251b in the Linux
  VM (smaps, valgrind massif at idle, A/B builds) and the Windows VM
  (working set by module with the new `scripts/bench/wsmap.ps1`); macOS
  estimated, not measured. Text³'s own heap is small; the glyph atlas
  (16384 px wide, CPU and GPU copies) and the spell checker loaded for an
  empty window are the measurable app-side items (−3.5 and −4.2 MiB
  anonymous on Linux). Fix issues: #324 atlas, #325 spell checker,
  #326 macOS drawables, #327 Windows PC renderer. `report.py` includes
  the hand-written `docs/performance/idle-memory.md`.
