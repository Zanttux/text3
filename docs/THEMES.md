# Themes

Settings › Appearance › Theme is one list: the Text³ themes (light,
dark, high contrast, or following the system), then these bundled
themes, then your own. The page also has the editor font and size, and
one preview shows the chosen theme, font and size together:

| Theme | Based on | License of the original |
|---|---|---|
| Classic (Notepad++ style) | Text³'s own light scheme in the style of Notepad++'s default colours; no Notepad++ files are used | — |
| Solarized Light / Dark | Solarized by Ethan Schoonover | MIT |
| Dracula | Dracula Theme by Zeno Rocha and contributors | MIT |
| Nord | Nord by Arctic Ice Studio / Sven Greb | MIT |
| Gruvbox Dark | gruvbox by Pavel Pertsev (morhetz) | MIT |
| One Dark | One Dark from the Atom editor (GitHub) | MIT |
| Tomorrow Night | Tomorrow Theme by Chris Kempson | MIT |

The bundled themes re-create the published colour palettes; no theme files
are copied. A few colours are adjusted so that text has at least 4.5:1
contrast with the background (WCAG 2.2 AA) and syntax colours, comments
and line numbers at least 3:1, and control edges at least 3:1; a test
checks every bundled theme.

## Match system on Linux

Light or dark and high contrast come from the desktop's settings portal
(`org.freedesktop.appearance`, `color-scheme` and `contrast`), followed
while Text³ runs (#1239). `color-scheme` 1 is dark; 2, 0 and unknown
values are light, as GNOME's Light style reports 0. `contrast` 1 is high
contrast; `GTK_THEME` with `HighContrast` counts too. The first frame
uses the values of the last session, kept in the `appearance` file beside
the session. Without a session bus, a portal or the key, Text³ is dark, or light high
contrast with such a `GTK_THEME`.
A slow or restarting portal changes nothing. There is no fallback through
gsettings or desktop variables. Choosing another theme ignores both
values.

## Your own themes

Put `.theme` files in the `themes` folder inside Text³'s settings folder
(Settings › Appearance shows the path). Each line is `key = value`; lines
starting with `#` are comments.

```
name = My theme
dark = true
canvas = #1e1e1e      # editor background
surface = #252526     # panels and menus
text = #d4d4d4
muted = #8a8a8a       # line numbers, hints
accent = #4fc1ff      # selection, links
border = #3c3c3c      # separators and panel edges
control = #6e6e6e     # button and field edges (default: border, adjusted to 3:1)
error = #f48771
warning = #cca700
keyword = #569cd6
string = #ce9178
escape = #d7ba7d
comment = #6a9955
number = #b5cea8
function = #dcdcaa
type = #4ec9b0
tag = #569cd6
attribute = #9cdcfe
```

Optional extras (#934), each falling back to what the colour was before
the key existed, so older files and the bundled themes look the same:
`tab-active` (canvas), `tab-inactive` (surface), `tab-hover` (none),
`tab-accent` (accent), `gutter` (none), `line-number-active` (text),
`current-line` (none), `selection` (accent, tinted), `match` (warning,
tinted), `match-current` (match), `bracket-match` (muted). The palette grows by 11 optional colours (55 bytes), read
only where they are drawn. Bundled themes set none, except the `match` of One Dark, Solarized
Light and Dark, Nord and Tomorrow Night: the default tint put body text
under 4.5:1 on a match (#952, #965). A match whose fill is under 3:1 on
the canvas also gets a 1 px outline in `warning` (or `text`). The
bundled themes' contrast pairs are in the AA test.

Batch B (#935): `sidebar`, `statusbar`, `minimap` (all surface),
`toolbar` (the window background), `minimap-view` (text, faint),
`diff-add` / `git-new` / `git-modified` (accent), `diff-remove` /
`git-deleted` (error) and `focus` (accent; only used when it keeps 3:1 on
canvas, surface and selected rows). 11 more optional colours: 55 bytes,
22 keys and 110 bytes in all, read only where drawn, nothing computed
per frame. No `git-conflict`, `diff-change` or `scrollbar` key: nothing
in Text³ draws them. The VS Code/`.tmTheme` import maps its colours to
these keys (#969).

Font styles (#936): the nine syntax keys may add `bold`, `italic` and
`underline` after the colour (`keyword = #569cd6 bold italic`, or just
`comment = italic`). Italic is the font's synthetic slant, underline a
1 px line in the token colour. Bold is synthetic too (#978): each glyph
of a bold span is drawn a second time one physical pixel to the right
(1.5 from 27 px text, 13.5 pt on a 2x screen, and two from 31 px), in
the editor and in the
Markdown preview's code blocks. Printed code blocks keep italic and
underline but draw bold as regular. It uses the same face, so columns
cannot move, and it works with every editor font and fallback glyph with
no bold face to ship or load. The second quad goes into the row's own
mesh, right after the first, so selection recolours both; it is cut one
pixel before the next glyph, so letters do not run together. Colour emoji
are left as they are. Rows are made once and cached while egui keeps
them. A bold span is marked by text colour alpha 254.
Unset, nothing changes: the layout format is the same as before, so
galley caches and the typing path cost the same. Bundled themes set none.

`name` is required; missing colours come from the Text³ dark theme (or
the light one with `dark = false`). Files over 64 KB or not UTF-8,
unknown keys and colours that are not `#RRGGBB` are reported in Settings,
with the line and in the interface language, and the file is skipped;
only the first 100 files are read. At start only the chosen theme's
own file is read (nothing for a bundled theme), so the themes folder
costs the first frame nothing however many files it holds (#501). The
folder is read in the background each time Settings › Appearance is
shown, and again when the window becomes active while it is shown; the
full list and the errors appear a moment later.

Edits show without choosing the theme again (#933): saving the chosen
theme's file in Text³, or returning to the window after another editor
changed it, reads that file again in the background. A file with an error
keeps the current look and the error (file and line) appears in the status
bar and in Settings; fixing and saving it applies the colours. No watcher
runs and nothing is read for a bundled theme: the cost is one `stat` of the
chosen file when the window regains focus.

## Import a TextMate or VS Code theme

Settings › Appearance › Import theme… converts a TextMate `.tmTheme` or a
VS Code colour theme `.json` once into a normal `.theme` file in the
themes folder (#938). Nothing is read again at run time and the file is
yours to edit. A name that is taken is never overwritten: `-2`, `-3` and
so on are used. The result line says how many colours were written and
how many source settings were not used (fonts, semantic
tokens, icon themes, `include`, scopes with no key, other UI colours).
The tab, gutter, line-highlight, selection, find-match and bracket-match
colours map to the optional keys above, and so do the `sideBar`,
`statusBar`, `minimap`, gutter change, `diffEditor` and `focusBorder`
colours (#969; in a `.tmTheme` the change colours come from the
`markup.inserted`, `markup.changed` and `markup.deleted` scopes) and each
token's `fontStyle`. `sidebar` and `statusbar` are written only when the
imported `text` keeps 4.5:1 and `muted` 3:1 on them (the same holds for a
`surface` taken from the source; a colour that is fainter than that on the
canvas already needs 0.9 times its contrast there): VS Code has a text colour of its own
there, Text³ does not. Colours with alpha are blended over the canvas, not
dropped; `diff-add` and `diff-remove` are written without their alpha,
because the comparison draws them as a tint. The imported file is written in the format
the user-theme parser reads (a test loads it back); Text³ does not change
the other imported colours for contrast; Settings › Appearance names the
weakest colour of a user theme that is under 4.5:1 (`text`) or 3:1 (line
numbers, `control` and code colours) on the canvas (#966). Input is limited to
1 MiB, 32 levels of nesting, no DTD subset or entities; VS Code's
comments and trailing commas are accepted. The code runs only on the
click. It is written from the public format descriptions (clean room,
G10).

The user guide, with what every key colours, contrast advice, the error
messages and a complete example that a test loads: the wiki page
[Make your own theme](wiki/Make-your-own-theme.md).

## Icon packs (#937)

Settings › Appearance › Icons: the built-in icons (default) or a pack
from the `icons` folder next to `themes`. A pack is `icons/<pack>/pack.icons`,
one text file of the stroke primitives the built-in icons use (lines,
closed polygons, cubic Béziers and circles on the 16 px grid; no SVG or
image renderer). It follows the palette: strokes use the theme's text
colour and the code's width (1.5 px, 2 px in high contrast). Limits: 64 KB,
200 icons, 64 strokes per icon, 32 points per line, coordinates -2 to 18.
An icon with an error is skipped and drawn by the built-in one; Settings
shows the count and the first problem's line. A file that is too large,
not UTF-8 or unreadable gives a note and the built-in set. The ids are
the commands' ids (`MenuAction::command_id`) and `tab.new`, `tab.pin`,
`tab.read-only` and `toolbar.more`; the T³ mark is not an id (D49). The
sidebar has no file-type icons, so packs have none. At start only the
chosen pack's file is read (nothing when none is chosen); the folder is
listed on a background thread when Appearance is shown. A pack owns its
icons, so choosing another pack frees the old one (a test checks it).
Guide with the id list and an example that a test loads: the wiki page
[Make your own icon pack](wiki/Make-your-own-icon-pack.md). Reloading
when the file is saved follows the live-reload work for themes (#947).

Syntax colours apply to your own languages too: `.language` files in
the `languages` folder next to `themes` (#467). Their format, limits and
precedence are on the wiki page
[Make your own language](wiki/Make-your-own-language.md).

Extension packages (#942, ADR 0007) can carry `.theme` files too:
`extensions/<id>/themes/*.theme`, the same format and 64 KB limit. They
are listed in Settings › Appearance as "Name (package)" after the user
themes, with the id `ext:<id>/<file stem>`; a chosen package theme is read
from its one file before the first frame, like a chosen user theme. A
broken file or package is reported as "package: reason" under Open Themes
Folder and never blocks other themes. See the wiki page
[Extension packages](wiki/Extension-packages.md).
