### Changed
- The tab strip's pin, padlock and + now use the same outlined line style as the toolbar's icons. In high contrast they are drawn with thicker lines.

## Status
- #567: the New Tab +, the pinned tab's pin and the log tab's padlock moved from inline painting in `shell.rs` into `icons.rs` (`PLUS`, `PIN`, `PADLOCK`). They are drawn with `icons::paint` and `icons::stroke_width` like the toolbar's icons.
  - All chrome icons now have one drawing path and one style: 1.5 px strokes, 2 px in high contrast, no fills. The pin's head and the padlock's body were filled before and are outlined now.
  - Sizes are unchanged (the same allocations and 16 px grid geometry), and positions are unchanged within half a pixel: the icons now snap to whole pixels.
  - The new ignored test `tab_glyph_pictures` renders the strip headlessly before and after: a pinned tab, a log tab, the + plain and hovered, in four themes at 100 % and 200 %.
