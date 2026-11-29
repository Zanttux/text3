### Editor
- Minimap (View › Minimap, or Settings › Editor › Show minimap; off by
  default): an 80-point strip at the right edge of each editor pane
  shows the document's shape in its syntax colours, with the part on
  screen outlined. Click or drag it to move through the file; the caret
  stays where it is. It is hidden in narrow panes, previews, data views,
  the log viewer, comparisons and distraction-free mode.

## Status
- Minimap (roadmap Could): `view.rs` `minimap_blocks` (rows from the rope
  through `Rows`, so folds and wrapping hold; ≤80 columns; tabs to the
  next stop; colours from `CharSpan`s, text colour beyond them; test) and
  `EditorView::minimap` (strip left of the floating scroll bar, text
  clipped at its edge, wrap and content width minus/plus 81 px, mesh
  cached by revision, first row, strip height, theme and spans; 3 px row
  pitch with 2 px blocks, chosen from screenshots; 60 % opacity, 100 % and
  a 2 px viewport border in high contrast; non-focusable click/drag
  scrolls centred; hidden from AccessKit, test). `Settings::minimap`,
  `MenuAction::Minimap` after Word Wrap. G2, release build, Apple M5,
  3 runs, median ui_ms_p95 off → on: type-50mb 4.5 → 4.4 ms, scroll-50mb
  1.8 → 2.4 ms (frame_ms_p95 17.0 both, the display rate);
  `scripts/bench/workloads.py --setting key=value` added for this. G1
  designer review: approve with changes, all done. Not checked on screen:
  light, high contrast, 200 %.
