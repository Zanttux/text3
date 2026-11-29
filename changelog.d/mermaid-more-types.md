### Markdown
- Mermaid timelines, mind maps and quadrant charts are drawn in the
  Markdown preview: periods with their events (and sections), a tree of
  ideas around the root, and labelled points on a four-quadrant plot.
  Screen readers hear the title or root and the counts, or each point
  with its position.

## Status
- Mermaid timeline, mindmap and quadrantChart (2026-11-30, STATUS
  "Smaller"): parsers in `text3-markdown::mermaid::{timeline, mindmap,
  quadrant}` (caps: 60 periods / 200 events / 20 sections; 150 nodes,
  depth 8; 100 points with x and y in 0–1). Point styles, `classDef`,
  `:::class` and `::icon()` are ignored; `timeline LR` and other options
  show the source. Mind map layout (`mindmap::layout`) is a deterministic
  two-sided tidy tree (tested for no overlaps). Drawing in preview.rs
  (`draw_timeline`, `draw_mindmap`, `draw_quadrant`); quadrant labels
  avoid each other (right, left, above, below). Accessible names via
  `chart_args` (5 new strings in 26 locales).
- G1: written by the implementing agent against UX.md and the earlier
  Mermaid slices (a separate designer agent could not be started from the
  worker): neutral surfaces, colour only as accents from the 3:1 syntax
  set, labels and position carry the meaning, sizes from the preview font.
  Checked on screen (macOS, debug build, 100 %) in dark, light and
  high-contrast; not checked at 200 % or on Windows/Linux.
- Found: Solarized Light's text on its surface colour is 4.39:1 (under
  4.5), affecting every diagram card and other surfaces; theme follow-up.
