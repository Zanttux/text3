### Settings
- Explanations under hot exit, local history and update checks are shown
  below each setting instead of only on hover, and screen readers read
  them (#190). Appearance has one Theme list: Match system, Light, Dark,
  High contrast and the bundled and your own themes, with an Open Themes
  Folder button. Match system follows the system's high-contrast setting
  (Windows high contrast; macOS Increase contrast and GTK high-contrast
  themes in dark mode).

## Status
- Settings (#190): `setting_detail` rows (muted, wrapped, AccessKit
  description; test); Appearance one Theme radio list in a scrolling pane,
  Open Themes Folder (creates the folder; NSWorkspace, explorer.exe or
  xdg-open; failures in the status bar); `text3_platform::high_contrast`
  (SPI_GETHIGHCONTRAST, accessibilityDisplayShouldIncreaseContrast,
  GTK_THEME) read at start, on focus regain and system theme change, which
  also reload user themes while Appearance is open. G1 designer review:
  approve with changes, all done; a light high-contrast palette is #246.
  Not checked on screen: Windows high contrast, de/fi wrapping at 200 %.
