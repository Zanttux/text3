### Packaging
- The app icon (Windows .ico, installer and Store logos, Linux icons,
  website favicon) now sits on a white rounded plate that fills the tile,
  and from 48 px up shows the lynx's head, paw and document larger, so
  it stays bold and readable on dark desktops and taskbars. The macOS
  icon is unchanged.

## Status
- #321 app icon on a plate (2026-12-01): `app_icon` in
  scripts/make-icons.py draws the mascot on a #FFFFFF plate with a
  #D4D4D4 rim (no recolouring); face at 16/24 px, head at 32 px, a new
  BUST crop (head, paw, document top, cut by the plate edge) from 48 px;
  the white HALO filter is gone. Chosen from five rendered variants
  (fuller crop with halo, plate, ink outline, crop plus outline, plate
  plus bust) on #1F1F1F and #F3F3F3. Changes text3-*.png, text3.ico, the
  MSIX logos, favicon-32 and icon-192; text3.icns, document icons, wizard
  and DMG art unchanged; write_ico untouched (#313). Not yet checked on a
  real Windows desktop at 100/150/200 % scaling.
