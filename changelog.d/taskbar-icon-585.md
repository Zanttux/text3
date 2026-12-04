### Changed
- Windows: the taskbar button of a running, unpinned window shows the icon frame drawn for its size instead of a larger one scaled down (full effect together with the clearer small icon sizes).

## Status
- Taskbar icon size (#585, found in the #321 VM check). `text3_platform::window_icon`: the big window icon (`WM_SETICON` `ICON_BIG`) is now the taskbar button's size, 24 px at 100 % scaled for the window's DPI (24/30/36/48 px at 100/125/150/200 %), instead of `SM_CXICON` (32/40/48/64 px). On the Windows 11 VM the taskbar and the Alt+Tab header both draw `ICON_BIG` scaled to their size (a red test big icon showed on both; with no big icon the taskbar showed a generic one), so the hinted .ico frames now reach them. Small icon (title bar), the loaders (`LoadIconWithScaleDown`, else `LoadImageW`), the re-load on `WM_DPICHANGED` and the first-frame timing are unchanged. The full effect needs #583's hinted 24 to 48 px frames.
