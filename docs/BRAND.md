# Brand system — Text³

Public name **Text³** (U+00B3 SUPERSCRIPT THREE), spoken "Text Cubed".
ASCII technical name `text3` for paths, the CLI, package identifiers and
URLs (D27, D32). Positioning: a native,
free, open-source editor for everyday text and technical files. No
slogan, no three-part taglines, no generic AI marketing, no national
symbols. Never imply official Notepad++ affiliation. Avoid unverified
claims of speed, accessibility or AI provenance; AI involvement is
disclosed plainly (README, AI_POLICY, About).

## The mark (D49)
Owner decision 2026-12-06 (#721, #725): the lynx mascot is retired
everywhere; the identity is the **T³ mark**. An oblique ink T with cut
ends and a diagonal foot and a flat-topped white superscript three, on a
warm ochre plate with continuous corners. It is drawn in code by
`scripts/make-icons.py` (no traced artwork): every file below is generated
by it and is never edited by hand (`scripts/test_make_icons.py` checks
that the committed vector masters are what the script draws). The earlier
mascot, its traced lockups and the handoff reference stay in git history
only.

Rules:
- Keep the mark's proportions, slant, colours and the plate. No
  stretching, rotation, recolouring, outlines, glows or effects; no other
  letters or images on the plate.
- The three is white on ochre (2.2:1): decorative, it never carries
  meaning alone. Below 28 px the icon is the T alone; 28 to 48 px draw a
  larger, heavier three (hinted drawings, not scaled ones).
- Use the lockup (icon plus the "Text³" wordmark) above 180 px width,
  the icon alone below that. Clear space around either: at least 1/8 of
  the icon width.
- The wordmark is outlined Montserrat ExtraBold Italic (SIL OFL 1.1) with
  an ochre three; it is artwork, never live text, and the font is not
  shipped. On dark surfaces use `text3-lockup-dark.svg` (light wordmark);
  never put the lockup on ochre or green.
- The macOS 26 icon is layered (`packaging/macos/Text3.icon`, compiled to
  `Assets.car`): a deeper ochre plate in the dark appearance, and in the
  tinted and clear appearances the T turns white.

| File | Use |
|---|---|
| `assets/brand/text3-icon.svg` | Master on Apple's 1024 grid (824 plate, drop shadow): macOS 11–15 icon |
| `assets/brand/text3-icon-tile.svg` | Full tile (928 plate, no shadow): Windows, Linux, web, 64 px and up |
| `assets/brand/text3-icon-32.svg`, `text3-icon-16.svg` | Hinted small sizes: larger three at 28–48 px, the T alone up to 24 px |
| `assets/brand/text3-icon-dark.svg` | Dark-appearance plate, for previews and stores that ask for one |
| `assets/brand/text3-document.svg`, `text3-document-small.svg` | File icon: a white page with the mark (never the app identity) |
| `assets/brand/text3-lockup.svg`, `text3-lockup-dark.svg` | Lockup for light and dark backgrounds (README, website, social card) |
| `assets/brand/about-lockup.png`, `social-preview.png` | About dialog artwork (embedded), GitHub social preview |
| `assets/brand/macos-appearances/` | The six macOS 26 renditions, rendered by Icon Composer's ictool |
| `assets/brand/tokens.json` | Colours, roles and measured contrast |
| `packaging/icons/` | App tiles (Linux hicolor 16–512 and `text3.svg`, the window icon), `text3.ico`, `text3-document.ico`, `text3.icns`, `text3-document.icns` |
| `packaging/macos/Text3.icon`, `Assets.car` | macOS 26 icon source and its compiled catalog (`CFBundleIconName` Text3) |
| `packaging/windows/msix/Assets/`, `wizard-*.bmp`, `packaging/macos/dmg-background.tiff` | Store logos, installer and DMG artwork |
| `website/favicon.*`, `apple-touch-icon.png`, `icon-*.png` | Website icons and the web manifest's icons |

Platforms: macOS 26 reads `CFBundleIconName` (Assets.car), macOS 11–15
`CFBundleIconFile` (text3.icns); document types use text3-document.icns.
Windows: text3.exe carries the program icon (resource 1) and the file
icon (resource 2, the ProgID's `DefaultIcon` "text3.exe",-2); the .ico
holds every size Windows 11 asks for at 100 to 300 % scale, smaller ones
as bitmaps (#313, #321, #598, scripts/check-windows-icon.py); the Store
package has its own logos. Linux: the hicolor sizes and the scalable SVG
in the .deb, the 256 px tile from `text3 --register`.

## Colour and type
Tokens (`assets/brand/tokens.json`):

| Token | Value | Use |
|---|---|---|
| `ochre` | #E5A13B | Main brand colour: the icon plate, website highlights (the main button), the wordmark's three. A surface colour for the mark and marketing, never app chrome |
| `ochre-plate-top` / `-bottom` | #F0B24E / #D98F2A | Plate gradient (ink on them 8.2 / 5.8:1) |
| `ochre-plate-dark-top` / `-bottom` | #D2913A / #A9671B | macOS dark appearance |
| `ochre-text-light` | #865410 | Ochre as text or links on white (6.4:1). Plain ochre on white is 2.2:1: never text |
| `ochre-text-dark` | #E5A13B | Ochre text on dark #1A1A1A (7.9:1) |
| `ink` | #25251F | The T, the wordmark, body text (7:1 on ochre) |
| `white` | #FFFFFF | The superscript three on the plate; decorative only |
| `green` | #788B53 | Secondary accent. Never on or next to ochre (1.7:1) |
| `green-text-light` / `-dark` | #5E7040 / #A3B77A | The app's accent as text (focus, selection, links) |

Retired: paper #FFF7E5, meadow #D4E4B4 and the mascot's artwork palette.

Website and UI surfaces are neutral white #FFFFFF or light gray #F4F4F4
with #D4D4D4 borders. Text is ink on white; links use a darker green or
`ochre-text-light`, both meeting WCAG AA. System UI typography (Segoe
UI, system-ui, sans-serif); no bundled font files. The editor font stays
user-configurable.

The application's own colour themes (`crates/text3-app/src/theme.rs`,
#191) use the same neutral surfaces: light canvas #FFFFFF, chrome
#F4F4F4, borders #D4D4D4, control edges #8C8C8C; dark canvas #1A1A1A,
chrome #242424, borders #3D3D3D, control edges #727272. The accent stays
the brand green made readable as text: #5E7040 on light (5.4:1 on
white), #A3B77A on dark (7.1:1 on the chrome), tokens `green-text-light`
and `green-text-dark`. High contrast dark keeps black, white and yellow;
high contrast light (#246) is black on white with black edges and the
green darkened to #3B4A1F (9.6:1), selection #D6DFBF. Every
syntax foreground meets 4.5:1 on the editor canvas (tested). Never force
brand colours into syntax themes. The About dialog shows the lockup on a
white plate in every theme.

## Principles
- Every element has a job. No decorative gradients, glows or glossy
  effects, no generic SaaS illustrations.
- Follow platform conventions for menus, shortcuts, dialogs and focus.
- Design for long sessions: calm contrast, no motion without purpose.
- Marketing screenshots must come from real builds.
- Brand files are not cleared trademarks. The owner approves the final
  visual review and trademark/domain clearance before public cutover.
