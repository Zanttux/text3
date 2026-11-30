### Markdown
- Mermaid timelines, mind maps and quadrant charts are drawn in the
  Markdown preview: periods with their events (and sections), a tree of
  ideas around the root, and labelled points on a four-quadrant plot.
  Screen readers hear the title or root and the counts, or each point
  with its position.

### Fixed
- Solarized Light: body text on panels, toolbars and diagram cards is
  slightly darker, so it meets the 4.5:1 contrast minimum.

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
- G1 designer review: approve with changes, all done (section names cut
  to one row with "…", full text on hover for cut chips, cards, section
  names and mind map labels; quadrant label backgrounds match their
  quadrant; label fallback stays inside the plot; quadrant labels muted
  only where 4.5:1, else text colour, tested in every theme; event text
  centred; strokes scaled). Neutral surfaces, colour only as accents from
  the 3:1 syntax set, labels and position carry the meaning. Checked on
  screen (macOS, debug build, 100 %) in dark, light and high-contrast;
  not checked at 200 % or on Windows/Linux.
- Fixed: Solarized Light's text on its surface colour was 4.39:1 (under
  4.5) everywhere the surface carries text; text #586e75 → #556a71
  (4.65:1 on the surface, 5.28:1 on the canvas). The bundled-themes test now
  also checks text on the surface (only Solarized Light failed), and the
  diagram colour test asks 4.5:1 on both backgrounds again.
