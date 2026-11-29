### Themes
- A light high-contrast theme (#246): black on white with black edges,
  every text and syntax colour at least 7:1, and a selection colour that
  keeps them readable. Settings › Appearance lists High contrast light and
  High contrast dark. Match system picks the light one when the system's
  high-contrast setting is on in light mode (macOS Increase contrast,
  GTK, or a light Windows high-contrast scheme).

## Status
- Light high contrast (#246): `LIGHT_HIGH_CONTRAST`, `Palette::high_contrast`
  (shadows off, 1.5/2 px strokes in both themes, opaque selection via
  `Palette::selection`), dark HC gets its own syntax set (comment #9AA6AF,
  7.96:1); `ThemeChoice::HighContrastLight` ("high-contrast-light"; the old
  value stays dark); Match system chooses by appearance or, on Windows,
  by `GetSysColor(COLOR_WINDOW)` luminance. Tests: 7:1 for both HC
  palettes incl. selection, settings round trip. G1 designer review:
  approve with changes, all done except always-underlined links (nit).
  Not checked on screen.
