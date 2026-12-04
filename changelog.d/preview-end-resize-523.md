### Fixed
- Markdown preview: a preview scrolled to the end stays at the end when the window or pane gets shorter, taller or narrower, instead of cutting off the last paragraph below the view.

## Status
- Preview end through resizes (#523, found in the #518 real-app check). `preview::Layout::end_height` remembers the view's height while it shows the end; a frame whose view height differs keeps the #518 end state (`at_end`/`end`) and draws the end at the view's bottom (at the top's distance when it all fits) instead of where it was drawn, moving the offset there with the existing `move_by`/carry path. Headless test `preview_at_the_end_stays_at_the_end_through_resizes` shrinks, grows and changes the width at the end (last text stays the same distance above the bottom, within 1 pt) and checks the preview stops repainting afterwards. No GUI run.
