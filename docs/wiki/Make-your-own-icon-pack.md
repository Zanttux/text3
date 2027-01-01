# Make your own icon pack

An icon pack is a small text file that redraws Text³'s toolbar and tab
strip icons. Pick it in **Settings › Appearance › Icons**. Icons are
strokes (lines, polygons, curves and circles) on a 16 by 16 grid, drawn
in the theme's text colour, so a pack follows light, dark and high
contrast themes by itself. There are no images or SVG files.

An icon the pack does not have, or has wrong, is drawn by the built-in
icon. The Text³ mark (the app icon) is not an icon id and cannot be
replaced.

## Quick start

1. Open the settings folder (the folder that holds `themes`; see
   [[Make your own theme]]) and create a folder `icons`, and in it a
   folder for your pack, for example `outline-lite`.
2. In that folder create a file named `pack.icons` and copy the
   [complete example](#complete-example) into it.
3. Open **Settings › Appearance**. Your pack appears in the **Icons**
   list under its folder name. Choose it.
4. To see changes, choose **Text³ (default)** and then your pack again,
   or restart Text³. Only the chosen pack is read, once.

## The file

Lines starting with `#` and text after `#` are comments. Before the first
icon, `name = ...` and `author = ...` are optional notes. Each icon starts
with its id in brackets, followed by one stroke per line:

| Line | Meaning |
|---|---|
| `line x y x y ...` | A line through 2 to 32 points |
| `closed x y x y x y ...` | A closed shape through 3 to 32 points |
| `curve x1 y1 x2 y2 x3 y3 x4 y4` | A cubic Bézier: start, two control points, end |
| `circle x y r` | A circle with centre x, y and radius r (0.1 to 10) |

Coordinates are numbers from -2 to 18; the visible grid is 0 to 16, and
the built-in icons stay between 1 and 15. Strokes are 1.5 px wide (2 px in
high contrast) and never filled; widths in a pack are not used.

## Limits

* The file is at most 64 KB and UTF-8 text.
* At most 200 icons are read; later ones are skipped.
* An icon has at most 64 strokes.
* An icon with an error (a number that does not parse or is out of range,
  an unknown stroke, too many points, an id twice) is skipped and drawn
  by the built-in icon. Settings shows how many icons were skipped and
  the first problem with its line number. Ids that Text³ does not know
  are ignored.
* A pack that is too large, not UTF-8 or unreadable is not used at all;
  Settings says why.

## Icon ids

The toolbar icons use the command ids below. A toolbar button that you
changed with **Change icon** uses the pack's drawing of the icon you
picked. Three more ids are in the tab strip and one on the toolbar:
`tab.new` (the + button), `tab.pin`, `tab.read-only` and `toolbar.more`
(the ... overflow button).

**File**

`file.new`, `file.open`, `file.save`, `file.save-as`, `file.close-tab`, `file.reopen-tab`, `file.open-folder`, `file.reopen-encoding`, `file.save-encoding`, `file.local-history`, `file.clear-history`, `file.open-log`, `file.open-recent`, `file.save-all`, `file.revert`, `file.close-others`, `file.close-all`, `file.copy-path`, `file.print`, `file.export-pdf`, `file.reveal`, `file.rename`

**Edit**

`edit.undo`, `edit.redo`, `edit.cut`, `edit.copy`, `edit.paste`, `edit.select-all`, `edit.duplicate-line`, `edit.delete-line`, `edit.join-lines`, `edit.move-line-up`, `edit.move-line-down`, `edit.find`, `edit.find-next`, `edit.find-prev`, `edit.replace`, `edit.find-in-folder`, `edit.add-cursor-above`, `edit.add-cursor-below`, `edit.add-cursors-to-line-ends`, `edit.next-spelling-error`, `edit.prev-spelling-error`, `edit.go-to-line`, `edit.go-to-heading`, `edit.go-to-matching-bracket`, `edit.select-inside-brackets`, `edit.toggle-bookmark`, `edit.next-bookmark`, `edit.prev-bookmark`, `edit.next-change`, `edit.prev-change`, `edit.stage-change`, `edit.discard-change`, `edit.go-to-bookmark`, `edit.clear-bookmarks`, `edit.goto-anything`, `edit.select-next-occurrence`, `edit.skip-occurrence`, `edit.select-all-occurrences`, `edit.insert-at-cursors`, `edit.toggle-comment`, `edit.complete-word`, `edit.md-bold`, `edit.md-italic`, `edit.md-code`, `edit.md-link`, `edit.md-heading`, `edit.md-bullet`, `edit.md-numbered`, `edit.md-task`, `edit.md-quote`, `edit.indent`, `edit.outdent`

**View**

`view.zoom-in`, `view.zoom-out`, `view.zoom-reset`, `view.command-palette`, `view.markdown-source`, `view.markdown-split`, `view.markdown-preview`, `view.folder-sidebar`, `view.reveal-in-sidebar`, `view.log-follow`, `view.compare-ignore-whitespace`, `view.structured`, `view.fold`, `view.unfold`, `view.unfold-all`, `view.open-languages-folder`, `view.word-wrap`, `view.check-spelling`, `view.minimap`, `view.invisible-characters`, `view.indent-guides`, `view.column-guide`, `view.outline`, `view.distraction-free`, `view.split-editor`, `view.split-down`, `view.close-pane`, `view.focus-next-pane`, `view.focus-prev-pane`, `view.focus-next-region`, `view.focus-prev-region`, `view.toolbar`

**Tools**

`tools.json-validate`, `tools.json-format`, `tools.json-minify`, `tools.sort-lines`, `tools.sort-lines-desc`, `tools.sort-lines-natural`, `tools.sort-lines-ignoring-case`, `tools.unique-lines`, `tools.trim-trailing`, `tools.upper-case`, `tools.lower-case`, `tools.title-case`, `tools.camel-case`, `tools.pascal-case`, `tools.snake-case`, `tools.kebab-case`, `tools.constant-case`, `tools.base64-encode`, `tools.base64-decode`, `tools.url-encode`, `tools.url-decode`, `tools.timestamp-utc`, `tools.timestamp-local`, `tools.uuid-insert`, `tools.to-lf`, `tools.to-crlf`, `tools.indent-default`, `tools.indent-spaces`, `tools.indent-tabs`, `tools.indent-width-2`, `tools.indent-width-4`, `tools.indent-width-8`, `tools.indent-to-spaces`, `tools.indent-to-tabs`, `tools.indent-settings`, `tools.choose-language`, `tools.open-link`, `tools.compare`, `tools.run-recipe`, `tools.new-recipe`, `tools.edit-recipe`, `tools.copy-example-recipe`, `tools.save-recipe`, `tools.open-recipes-folder`, `tools.open-extensions-folder`, `tools.install-extension-folder`, `tools.install-extension-file`, `tools.manage-extensions`, `tools.run-extension-command` (only in builds that run extension code, not the released ones), `tools.export-settings`, `tools.import-settings`, `tools.vim-mode`, `tools.record-macro`, `tools.play-macro`, `tools.play-macro-times`, `tools.save-macro`, `tools.play-saved-macro`, `tools.delete-saved-macro`, `tools.compare-saved`, `tools.compare-clipboard`, `tools.compare-committed`, `tools.compare-file`, `tools.xml-validate`, `tools.xml-format`, `tools.yaml-validate`

**Window**

`window.next-tab`, `window.prev-tab`, `window.move-tab-left`, `window.move-tab-right`, `window.pin-tab`, `window.unpin-tab`

**App**

`app.quit`, `app.settings`, `app.check-updates`, `app.about`, `app.help`,
`app.keyboard-shortcuts`, `app.report-problem`, `app.support`
## Complete example

```
# A small complete icon pack: a few commands redrawn with thinner,
# squarer shapes. Every other icon stays the built-in one.
name = Outline Lite
author = Text³ example

[file.new]
closed 3.5 1.5 12.5 1.5 12.5 14.5 3.5 14.5
line 8 5 8 11
line 5 8 11 8

[file.open]
closed 1.5 3.5 6.5 3.5 8 5 14.5 5 14.5 13.5 1.5 13.5

[file.save]
closed 2.5 2.5 13.5 2.5 13.5 13.5 2.5 13.5
closed 5 2.5 11 2.5 11 6.5 5 6.5
circle 8 10.5 1.75

[edit.undo]
line 6.5 3.5 3 7 6.5 10.5
curve 3 7  9 7  14 7  14 10.5
line 14 10.5 14 13

[edit.find]
circle 6.75 6.75 4.5
line 10.2 10.2 14 14

[edit.copy]
closed 5.5 5.5 14 5.5 14 14 5.5 14
line 3 11 2 11 2 2 10 2 10 3

[tab.new]
line 3 8 13 8
line 8 3 8 13

[tab.pin]
circle 8 5 2.75
line 8 7.75 8 14

[tab.read-only]
line 5.5 6.5 5.5 3.5 7 2 9 2 10.5 3.5 10.5 6.5
closed 3.5 6.5 12.5 6.5 12.5 13.5 3.5 13.5

[toolbar.more]
circle 3.5 8 0.6
circle 8 8 0.6
circle 12.5 8 0.6
```
