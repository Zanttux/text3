### Fonts
- The interface uses your system's font (SF Pro, Segoe UI, Noto Sans or
  Cantarell) (#185). Japanese, Korean and Chinese interfaces use the
  system's font for that language from the first frame, with that
  language's character forms, and open faster.

## Status
- Interface font (#185): `fonts::ui_face`/`cjk_face` (fixed paths,
  memory-mapped via `text3_platform::map_file`), installed with the
  editor font in one place; eframe's fallback off, egui_system_font_provider
  installed with the UI language; CJK y-offset 0.2 (screenshot-checked on
  macOS). Measured (BENCHMARKS.md): en unchanged, ja first frame 135 → 122 ms.
  Test: glyph coverage per locale. G1 designer review: approve with
  changes, all done (mmap, synchronous, no document scan, locale provider,
  one font install). Not checked: Windows/Linux rendering and offsets.
