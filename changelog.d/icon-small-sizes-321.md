### Changed
- Windows and Linux: the app icon reads cleaner at small sizes. At 16 to 24 px the tiny forehead marks that showed as grey specks are left out, and at 30 to 48 px (taskbar, desktop, Start) the ink lines are half a pixel heavier so they show as solid dark lines. Larger sizes and the macOS icon are unchanged.

## Status
- App icon small-size hinting (#321, designer's G1 round 2). `scripts/make-icons.py` `app_icon`: n <= 24 leaves out the #221E13 paths whose point box is under `DETAIL` = 50 master units (8 marks; the script stops if a retrace changes the count, `DETAIL_MARKS`); 30 <= n <= 48 strokes each #221E13 path in its own colour, `INK_WEIGHT` = 0.5 output px in master units, round joins. 64 px and up, `mac_icon`, crops, plate, ICO sizes and DIB storage unchanged (`text3.ico` stays 139 639 B). Regenerated: hicolor 16/24/32/48, `text3.ico`, MSIX Square44x44 16 to 48 (all three forms) and scale-100, `website/favicon-32.png`. New `scripts/test_make_icons.py`.
