### Fixed
- Holding or dragging the minimap with the mouse button pressed keeps
  the view steady under the pointer instead of jittering, in short and
  long documents.

## Status
- #402 (2026-12-03): minimap drag jitter, three causes. (1) The drag
  sent egui a scroll delta measured against this frame's offset, but
  egui applies a delta through its animation target a frame late, so
  deltas added up, overshot to the end and swung back and forth while
  the pointer was held still (all documents); the drag now sets an
  absolute offset. (2) The strip's top came from the content origin,
  which egui rounds to pixels, so it moved by part of a pixel with the
  offset and the drag (about 6 scroll points per strip point) turned
  that into a new offset each frame; the strip now takes its top from
  the scroll area's clip. (3) In documents longer than the strip the
  pointer was mapped through the strip's current window, which moves
  with the view; the mapping now depends on the pointer only and uses
  the real scroll range (text plus 4 end rows). Tests:
  `minimap_hold_still_keeps_the_view_still` (press and hold in a 100-
  and a 3000-line document at 1.0, 1.25 and 1.5 scale; failed before
  with the view swinging 955–1537) and
  `minimap_drag_is_stable_while_the_strip_scrolls` (fixed point,
  monotonic).
