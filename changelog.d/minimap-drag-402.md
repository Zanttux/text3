### Fixed
- Dragging the minimap with the mouse button held moves the view
  smoothly with the pointer instead of jittering or running away in
  long documents.

## Status
- #402 (2026-12-03): minimap drag jitter. Root cause: the drag mapped
  the pointer to a row through the strip's current window (`first`),
  but in documents longer than the strip that window moves with the
  view, so each frame's scroll shifted the window and the same pointer
  position mapped to a new target (drift of about one row per frame,
  with rounding of `first` making it jump back and forth). Not
  Windows-specific. The drag now inverts the view box's position in the
  strip from the pointer alone; regression test
  `minimap_drag_is_stable_while_the_strip_scrolls`.
