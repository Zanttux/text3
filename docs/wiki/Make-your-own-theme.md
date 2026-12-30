# Make your own theme

A theme is a small text file that sets Text³'s colours. You can write
one in any text editor, Text³ included, and pick it in
**Settings › Appearance › Theme** like the bundled themes.

## Quick start

1. Open **Settings › Appearance** and click **Open Themes Folder**.
   Text³ creates the folder if it does not exist yet and opens it in
   your file manager.
2. In that folder, create a file whose name ends in `.theme`, for
   example `harbour-night.theme`.
3. Copy the [complete example](#complete-example) below into it and
   save it.
4. Go back to Text³. With **Settings › Appearance** open, Text³ reads
   the themes folder again each time its window becomes active. Your
   theme appears at the end of the **Settings › Appearance › Theme**
   list, under its `name`.
5. Choose it. Then change colours in the file and save it: the new
   colours show at once when you save the file in Text³, or when you
   return to the Text³ window after saving it in another editor. If the
   file has an error, the current look stays and the status bar and
   Settings show the file and line; fix it and save again.

## Where the themes folder is

The themes folder is `themes` inside your settings folder:

| System | Themes folder |
|---|---|
| Windows | `%APPDATA%\text3\themes` |
| macOS | `~/Library/Application Support/text3/themes` |
| Linux | `~/.config/text3/themes` (or `$XDG_CONFIG_HOME/text3/themes`) |
| Portable copy | `data\settings\themes` next to the program |

Hover over **Open Themes Folder** to see the exact path on your
computer. If you set `TEXT3_CONFIG_DIR`, the folder is `themes` inside
that folder.

## File format

- One setting per line: `key = value`. Spaces around `=` are optional.
- A line that starts with `#` is a comment. A comment can also follow a
  value after a space: `canvas = #1b2430   # editor background`.
- Colours are written `#RRGGBB`, six hexadecimal digits, for example
  `#1b2430`. Upper and lower case both work. Other forms, such as
  `#abc`, `rgb(…)` or colour names, are not accepted.
- `name` is required. Every other key is optional.
- The file must be UTF-8 text and at most 64 KB.
- Text³ reads up to 100 `.theme` files from the folder, in file name
  order.

| Key | Value | Meaning |
|---|---|---|
| `name` | text | The name shown in the theme list (up to 60 characters). Required. |
| `dark` | `true` or `false` | Whether the theme is dark. It decides which Text³ theme fills in the colours you leave out (Dark or Light), and whether controls, and the window title bar on Windows, are drawn for a dark or light background. Without this line the theme is dark. |

### Colour keys

| Key | What it colours |
|---|---|
| `canvas` | The editor background, and the background of text fields. |
| `surface` | Menus, panels, dialogs, the tab bar and the status bar. |
| `text` | Body text everywhere, and variables in code. |
| `muted` | Line numbers, hints and secondary text, and operators and punctuation in code. |
| `accent` | Links, and the selection (drawn as a see-through tint of this colour). |
| `border` | Separators, panel edges and window edges. |
| `control` | The edges of buttons, text fields and other controls. Without it, Text³ moves `border` (yours or the base theme's) toward `text` just far enough for 3:1 on `canvas` and `surface`, or uses `text` if even that is too faint; a file that sets none of these keeps the base theme's edges. |
| `error` | Error messages. |
| `warning` | Warnings, such as errors in theme files. |
| `keyword` | Keywords such as `if`, `fn` or `class`. |
| `string` | Strings. |
| `escape` | Escape sequences inside strings, such as `\n`. |
| `comment` | Comments. |
| `number` | Numbers and constants. |
| `function` | Function and method names. |
| `type` | Type and class names. |
| `tag` | Tags in HTML and XML. |
| `attribute` | Attributes in HTML and XML, and properties. |
| `tab-active` | The active tab's background. Without it: `canvas`. |
| `tab-inactive` | The other tabs' background. Without it: `surface`. |
| `tab-hover` | A tab under the pointer. Without it: no change. |
| `tab-accent` | The line on top of the active tab. Without it: `accent`. |
| `gutter` | The background of the line-number column. Without it: none, the canvas shows. |
| `line-number-active` | The line numbers of lines that hold the caret. Without it: `text`. |
| `current-line` | The background of lines that hold the caret. Without it: none. |
| `selection` | Selected text and highlighted list rows, as one solid colour. Without it: a see-through tint of `accent`. |
| `match` | Find matches in the text. Without it: a faint `warning`. A colour close to `canvas` also gets a thin outline in `warning`. |
| `match-current` | The find match the caret is on, also while it is selected. Without it: the same as `match`, and `selection` while it is selected. |
| `bracket-match` | The outline of a bracket pair. Without it: `muted`. |
| `sidebar` | The folder sidebar and the outline. Without it: `surface`. |
| `toolbar` | The toolbar row. Without it: the window background (`surface`). |
| `statusbar` | The status bar. Without it: `surface`. |
| `minimap` | The minimap strip. Without it: `surface`. |
| `minimap-view` | The box around the rows on screen in the minimap: outlined, with a faint fill. Without it: `text`, faint. |
| `diff-add` | Added lines in a comparison, as a tint. Without it: `accent`. |
| `diff-remove` | Removed lines in a comparison, as a tint. Without it: `error`. |
| `git-new` | The gutter bar of an added line. Without it: `accent`. |
| `git-modified` | The gutter stripe of a changed line. Without it: `accent`. |
| `git-deleted` | The gutter mark where lines were deleted. Without it: `error`. |
| `focus` | The keyboard focus ring. Without it: `accent`. A colour under 3:1 on the canvas, the surface or a selected row is not used; the ring stays as before. |

The keys from `tab-active` on are optional extras: a theme that leaves
them out looks exactly as it did before they existed. Colours with
see-through selection or match tints should still keep text readable:
`text` on `selection` and on `match` at least 4.5:1.

Any other key makes the file invalid.

## Font styles

The nine syntax keys (`keyword` to `attribute`) may add `bold`, `italic`
and `underline` after the colour, in any order. The colour is optional:
`comment = italic` keeps the colour the theme already has.

```ini
name = Styles
keyword = #569cd6 bold italic
comment = italic
tag = #569cd6 underline
```

Italic is drawn slanted and underline as a thin line in the token's
colour. Bold is drawn by thickening the letters of your editor font,
whichever it is, so text never moves sideways. Bold shows in the editor and
in the preview's code blocks, not in print. Fonts themselves are not part
of a theme: family and size stay in Settings › Appearance. Any other word
after a colour is an error naming the line.

## Readable colours

Text³ does not stop you from choosing colours that are hard to read.
**Settings › Appearance** shows a line under the theme when `text` is under
4.5:1, or `muted`, `line-number-active`, `control` or a syntax colour under
3:1, on `canvas`; it names the weakest one. Check the other colours with
any WCAG contrast checker. The
bundled themes, and the example below, follow these rules, and we
recommend them for your own:

- `text` on `canvas` and on `surface`: at least 4.5:1.
- `muted` on `canvas`: at least 3:1.
- Every syntax colour (`keyword` to `attribute`) on `canvas`: at least
  3:1.
- `control` on `canvas` and on `surface`: at least 3:1, so buttons and
  fields stay visible.
- `dark = true` only when `canvas` really is dark.

If you need more contrast than that, the Text³ themes High contrast
light and High contrast dark are made for it.

## Complete example

This theme sets every key. It is also in the repository as
[docs/wiki/examples/harbour-night.theme](https://github.com/Zanttux/text3/blob/main/docs/wiki/examples/harbour-night.theme),
and a test loads it with the same code Text³ uses, so it always works.

```ini
# Harbour Night: an example Text³ theme.
# Save it as harbour-night.theme in the themes folder.
name = Harbour Night
dark = true

# Window and text
canvas = #1b2430      # editor background
surface = #222d3b     # menus, panels, tab bar and status bar
text = #dce3ea        # body text
muted = #8b9bb0       # line numbers, hints, operators
accent = #6cb6ff      # selection (tinted) and links
border = #33404f      # separators and panel edges
control = #6b7a8c     # edges of buttons and fields
error = #ff8a80
warning = #f2c46d

# Syntax
keyword = #c792ea
string = #a5d6a7
escape = #ffcb8b
comment = #8a9aad
number = #f78c6c
function = #82aaff
type = #ffd479
tag = #ff9e9e
attribute = #9fd8e8

# Tabs and editor details (all optional)
tab-active = #1b2430      # active tab background (default: canvas)
tab-inactive = #1a222e    # other tabs (default: surface)
tab-hover = #263344       # tab under the pointer (default: none)
tab-accent = #6cb6ff      # line on the active tab (default: accent)
gutter = #1e2833          # line-number column (default: none)
line-number-active = #dce3ea  # numbers of caret lines (default: text)
current-line = #202c3a    # line with the caret (default: none)
selection = #2d4a6a       # selected text (default: accent, tinted)
match = #5a4a1e           # find matches (default: warning, tinted)
match-current = #8a6d1f   # the match find is on (default: match)
bracket-match = #8b9bb0   # outline of a bracket pair (default: muted)

# Sidebar, bars, minimap, marks and focus (all optional)
sidebar = #1a222e         # folder sidebar and outline (default: surface)
toolbar = #1a222e         # toolbar row (default: the window background)
statusbar = #1a222e       # status bar (default: surface)
minimap = #1a222e         # minimap strip (default: surface)
minimap-view = #6cb6ff    # rows on screen in the minimap (default: text, faint)
diff-add = #6cb6ff        # added lines in a comparison (default: accent)
diff-remove = #ff7b72     # removed lines in a comparison (default: error)
git-new = #6cb6ff         # gutter bar of an added line (default: accent)
git-modified = #6cb6ff    # gutter stripe of a changed line (default: accent)
git-deleted = #ff7b72     # gutter mark of deleted lines (default: error)
focus = #ffffff           # keyboard focus ring (default: accent)
```

## A short theme

You only need the colours you want to change. This light theme keeps
the Text³ Light colours and changes the background and two syntax
colours:

```ini
name = Paper Blue
dark = false
canvas = #f7f9fc
keyword = #1d4ed8
comment = #5b6573
```

## When a theme does not appear

If a file cannot be read, Text³ skips it and shows its name and the
reason under **Open Themes Folder**, in the language Text³ is shown in.
The reason names the first line with a problem (in English):

| Message | What to fix |
|---|---|
| `ocean.theme: the name is missing` | Add a `name = …` line with a name after the `=`. |
| `ocean.theme, line 7: expected key = value` | Line 7 has no `=`. Make it a `key = value` line, or start it with `#`. |
| `ocean.theme, line 7: “canvas” is not a #RRGGBB color` | Write the colour as `#` and six hexadecimal digits. |
| `ocean.theme, line 7: unknown key “backgrund”` | Check the spelling against the tables above. |
| `ocean.theme is larger than 64 KB` | Keep the file under 64 KB. |
| `ocean.theme is not UTF-8 text` | Save the file as UTF-8, for example with **File › Encoding › Save with Encoding…** in Text³ (choose UTF-8). |
| `ocean.theme was not read: only the first 100 theme files are read` | Remove files: only the first 100 by file name are read. |
| `ocean.theme could not be read: …` | Check that it is a file you may read. |

Also check that the file name ends in `.theme` (not `.theme.txt`; some
systems hide the last part of a file name).

## Import a TextMate or VS Code theme

Already have a theme in another editor? In **Settings › Appearance** click
**Import theme…** and choose a TextMate `.tmTheme` or a VS Code colour
theme `.json` (comments and trailing commas are fine). Text³ converts it
once into a normal `.theme` file in the themes folder, which then shows in
the Theme list. An existing file is never overwritten: if the name is
taken, `-2`, `-3` and so on are used.

The line under the button tells how many colours were written and how
many settings were not used: fonts, semantic tokens, icon themes,
`include`, token scopes Text³ has no key for, and the many other VS Code
interface colours. Bold, italic and underline come along, and so do the
side bar, status bar, minimap, change mark, comparison and focus colours.
A side bar or status bar colour on which the theme's text (under 4.5:1) or
line number colour (under 3:1) would be hard to read is left out, unless it is about as faint on the
editor background already. Colours with a transparency are blended
onto the editor background; the two comparison colours are written without
it, because Text³ draws them as a tint. If the theme has no side-bar, line-number or border
colour, Text³ picks one that fits the background. Check the result with
the contrast advice above, and open the file to adjust it. A file over
1 MiB, or one that is not a theme, is refused with a message. Check the
licence of the theme you import and credit its author.

## Share a theme

A theme is one small text file, so you can share it as it is.

The [theme gallery](https://text3.app/themes.html) shows themes people have
sent. There are two ways to add yours:

- Fill in the
  [Share a theme](https://github.com/Zanttux/text3/issues/new?template=share-theme.yml)
  form on GitHub.
- Or open a pull request that adds the file to the `themes` folder.

A maintainer looks at every theme before it is added, and removes one if its
author asks. The file must have:

- a name such as `harbour-night.theme`: a-z, 0-9 and hyphens
- two comment lines at the top, for example `# author: Your name` and
  `# licence: CC0-1.0` (or `CC-BY-4.0` or `MPL-2.0`)
- `name`, `dark`, `canvas`, `surface`, `text`, `muted`, `accent`, `border` and
  the nine code colours from `keyword` to `attribute`
- readable colours: `text` at least 4.5:1 on `canvas`, `surface`,
  `selection`, `match`, `current-line`, `tab-active`, `sidebar` and
  `statusbar`; `muted` at least 3:1 on `canvas`, `current-line`, `gutter`
  and `tab-inactive`; `line-number-active` at least 3:1 on `canvas`,
  `current-line` and `gutter`; the code colours at least 3:1 on `canvas`
  and `current-line`; and `control`, if you
  set it, at least 3:1 on `canvas` and `surface`
- a name no other theme has, and at most 8 KB

Send only a theme you made yourself. Colours copied from another app or
theme are not added, whatever its licence.
