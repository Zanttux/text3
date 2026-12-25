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
only where they are drawn. Bundled themes set none; their contrast
pairs for tabs, line numbers and brackets are in the AA test.

Font styles (#936): the nine syntax keys may add `bold`, `italic` and
`underline` after the colour (`keyword = #569cd6 bold italic`, or just
`comment = italic`). Italic is the font's synthetic slant, underline a
1 px line in the token colour. Bold (#978) is drawn by painting the bold
tokens a second time 4 % of the font size (at least 0.4 px) to the right:
the editor fonts have a regular face only, and this adds no font file,
no memory and no start-up work, and cannot change a column (advance
widths are those of the regular face). It works the same with every
editor font, system fonts included. Rows with no bold token, and every
theme without `bold`, lay out and draw exactly as before (no second job).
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

The user guide, with what every key colours, contrast advice, the error
messages and a complete example that a test loads: the wiki page
[Make your own theme](wiki/Make-your-own-theme.md).

Syntax colours apply to your own languages too: `.language` files in
the `languages` folder next to `themes` (#467). Their format, limits and
precedence are on the wiki page
[Make your own language](wiki/Make-your-own-language.md).
