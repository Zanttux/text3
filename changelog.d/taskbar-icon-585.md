### Changed
- Windows: a running Text³ window's taskbar button and Alt+Tab entry show the icon image drawn for that size (the face at 100 %, the head at 150 %) instead of a larger one shrunk to fit.

## Status
- Taskbar icon size (#585, found in the #321 VM check). `text3_platform::window_icon`: the big window icon (`WM_SETICON` `ICON_BIG`) is now the taskbar button's size, 24 px at 100 % scaled for the window's DPI (24/30/36/48 px at 100/125/150/200 %), instead of `SM_CXICON` (32/40/48/64 px). On the Windows 11 VM the taskbar and the Alt+Tab header both draw `ICON_BIG` scaled to their size (a red test big icon showed on both; with no big icon the taskbar showed a generic one), so the hinted .ico frames now reach them. Small icon (title bar), the loaders (`LoadIconWithScaleDown`, else `LoadImageW`), the re-load on `WM_DPICHANGED` and the first-frame timing are unchanged. The full effect needs #583's hinted 24 to 48 px frames.
