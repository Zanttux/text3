# Editor fonts (#176)

Owner request (2026-11-28): the font choice was poor; offer the fonts that
Notepad++ and Sublime Text users like most.

## Survey (2026-11-28)
No neutral, methodical survey of editor fonts exists (the Stack Overflow
survey covers editors, not fonts). Roundups and forums agree on:

- **JetBrains Mono** and **Fira Code**: the most widely adopted free coding
  fonts; JetBrains Mono is the default of JetBrains IDEs.
- **Cascadia Code**: Microsoft's open font, default of Windows Terminal;
  Cascadia Mono ships with Windows 11.
- **Consolas**: Sublime Text's default on Windows and the usual Notepad++
  choice (Notepad++'s own default is Courier New). Windows only, not
  redistributable.
- **Menlo** (Sublime's macOS default), **Monaco**, **SF Mono** (macOS).
- Often named next: **Source Code Pro**, **Inconsolata**, **IBM Plex
  Mono**, **Hack**, **DejaVu Sans Mono**, **Ubuntu Mono**, **Lucida
  Console**.

Sources: [SitePoint, best free monospace fonts](https://www.sitepoint.com/best-monospace-fonts-for-developers/),
[Dracula, best free fonts for programming](https://draculatheme.com/blog/best-free-fonts-for-programming),
[Programming fonts in 2026 survey](https://github.fleetingtimer.workers.dev/cboone/reports/blob/main/fonts/programming-fonts-survey.md),
[Sublime forum: default font](https://forum.sublimetext.com/t/what-is-sublime-texts-default-font-face/9202),
[Sublime forum: Consolas](https://forum.sublimetext.com/t/strange-thing-about-the-default-consolas-font/33859).

## What Text³ does
- Ships six of them (regular weight, SIL Open Font License 1.1, licence
  file beside each): JetBrains Mono, Fira Code, Cascadia Code, Source Code
  Pro, IBM Plex Mono, Inconsolata. Hack is already egui's built-in
  monospace font (the default).
- They are separate files (`fonts/` next to the program,
  `Contents/Resources/fonts` in Text³.app, `/usr/share/text3/fonts` in the
  deb), not compiled in: start-up time and memory are unchanged until one
  is chosen; downloads grow by 1.8 MB.
- Download size (#198, measured 2026-11-29): the six files are 1.8 MB,
  0.86 MB compressed (tar.gz or zip -9), so each package grows by about
  0.86 MB. Packages on 2026-12-03 (#310) are 8.5–12.3 MB (largest: the
  Windows portable zip) against the 13.5 MB budget in bench/budgets.json.
  All six stay; Inconsolata is the variable font (347 KB) and its
  static Regular would save about 250 KB if room gets tight.
- Settings › Appearance › Font lists the recommended fonts that are available
  first (`text3_app::fonts::RECOMMENDED`), then every other installed
  monospaced font.
- Not bundled: Consolas, Menlo, Monaco, SF Mono, Lucida Console (system
  fonts whose licences forbid redistribution); they are listed when
  installed. SF Mono lives inside Terminal.app, not in the system font
  folders, so it is usually not found.

## Sources of the files
| File | Source | SHA-256 |
|---|---|---|
| JetBrainsMono-Regular.ttf | github.com/JetBrains/JetBrainsMono `fonts/ttf` (master) | e6fd0d7e91550b3ed2b735d4312474362c4716edc4fc0577a0f61ed782d5aed1 |
| FiraCode-Regular.ttf | github.com/tonsky/FiraCode release 6.2 `ttf/` | 5992ab9640e2df491b2f609467b1de60e8bc39b2c28db184342a0592d98f6117 |
| CascadiaCode-Regular.ttf | github.com/microsoft/cascadia-code release v2407.24 `ttf/static/` | c33ef522cdfeff99907fb54f3e97152bb18bfb9b56ec2fef4d4ceec51c8974a4 |
| SourceCodePro-Regular.ttf | github.com/adobe-fonts/source-code-pro branch `release`, `TTF/` | 74bd80d3e42a08517cd7e1108ba3d86f2da29ac0f3065be95e0357956ab9db37 |
| IBMPlexMono-Regular.ttf | github.com/google/fonts `ofl/ibmplexmono` | 6a3412f058c7d8dfd9170c41e85ade48e5156ecb89356110ca57a0a27734af46 |
| Inconsolata-Regular.ttf | github.com/google/fonts `ofl/inconsolata/Inconsolata[wdth,wght].ttf` (variable; default instance is Regular) | 23ded25b447074d00659392bf9b1123d89df55cb07b0ad9bfef3366d199b5fcb |

## Bold in the editor (#978)
Themes may ask for bold tokens (docs/THEMES.md). Options measured on
2026-12-25 against the six bundled fonts and egui's Hack:
- Bundle bold faces: +0.14-0.6 MB per font uncompressed (about +1.0 MB
  for the five static families, ~0.45 MB compressed), plus Hack Bold
  which egui does not ship (the default font would need a new embedded
  file in the binary); a family switch rebuilds the font set. Rejected:
  size against the 13.5 MB package budget, and system fonts would still
  need a fallback.
- System bold face: only for system fonts, bundled and default fonts
  have none; the face's advance may differ. Rejected as the only path.
- Variable `wght` axis: only Inconsolata is variable; not general.
- Synthetic (chosen): a second layout of the line with only the bold
  tokens visible, painted a fraction of a pixel to the right of the first.
  Same fonts, same advances, so columns are identical by construction
  (test); nothing is loaded or laid out unless the active theme sets bold
  and the row has a bold token. Measured (release, M-series Mac,
  `bold_bench` in view.rs): `line_job`+`bold_job` for 300k lines x 8 spans
  96-151 ms with no bold theme (the same as #936's 104-119 ms: the check is
  one OR of nine bytes), 179-233 ms with two bold keys; a fresh galley
  layout of the bold overlay costs about 15 us per row that has a bold
  token, only for visible rows and cached while the row is unchanged.

# Interface font (#185)
- The interface uses the system's own font: SF Pro on macOS
  (`/System/Library/Fonts/SFNS.ttf`), Segoe UI on Windows, Noto Sans or
  Cantarell on Linux (fixed paths, no font scan), else egui's built-in
  font. Files are memory-mapped (`text3_platform::map_file`), never read
  whole.
- Japanese, Korean and Simplified Chinese interfaces get their language's
  system CJK font before the first frame (Hiragino Sans, Apple SD Gothic
  Neo, Hiragino Sans GB; Yu Gothic/Meiryo, Malgun Gothic, Microsoft
  YaHei; Noto Sans CJK faces JP/KR/SC/TC), lowered by 0.2 of the font
  size onto the Latin baseline. Traditional Chinese and every other
  missing character come from egui's system font provider, which Text³
  installs with the interface language (not the system locale), so a
  Japanese interface on an English system gets Japanese glyph forms.
- Test: every character of every interface language has a glyph in that
  language's fonts (skipped, with a message, where the CJK font is
  missing).
