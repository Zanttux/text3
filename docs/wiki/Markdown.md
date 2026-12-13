# Markdown

Text³ edits Markdown as text and shows a formatted preview beside it.
The text is always what gets saved: the preview never changes your
file.

## Source, split and preview

For a Markdown file (`.md`, `.markdown`, `.mdown`, `.mkd`), choose:

- **View › Markdown Source**: the text only.
- **View › Markdown Source and Preview**: the text and the preview side
  by side (Ctrl+Shift+V, Cmd+Shift+V on macOS).
- **View › Markdown Preview**: the preview only.

Text³ remembers the choice for each tab. Until you choose, a Markdown
file opens with the text and the preview side by side, except when it
is larger than about 256 KB of text or the window is too narrow for
both: then it opens as text only, and the preview is still a menu
choice away (for documents up to 2 MB).

To print the preview or export it as a PDF, see [[Print]].

## Formatting commands

**Edit › Markdown** has Bold (Ctrl+B), Italic (Ctrl+I), Inline Code
(Ctrl+E), Link (Ctrl+K), Heading, Bulleted List, Numbered List, Task
List and Quote. They add or remove the Markdown marks around the
selection or on the selected lines. Use Cmd instead of Ctrl on macOS.

## Find your way around

- **Edit › Go To › Go to Heading…** (Ctrl+Shift+O) jumps to a heading by a few
  letters of its text.
- **View › Show › Outline** shows all headings in a panel; click one to go
  there.

## What the preview shows

- CommonMark with GitHub's additions: tables, task lists,
  strikethrough and automatic links.
- Code blocks coloured by the language named after the opening
  ` ``` ` (see [[Languages]]).
- Images from the document's folder (PNG, JPEG, GIF and WebP). An
  image outside that folder is shown only after you choose
  **Show images from this folder**. Images from the web are never
  loaded; a note is shown instead.
- Mermaid diagrams, drawn by Text³ itself: flowcharts (with
  subgraphs), sequence, state, class and entity relationship diagrams,
  Gantt charts, pie charts, quadrant charts, user journeys, timelines
  and mind maps. Other diagram types, and diagrams Text³ cannot draw,
  show their source with a short note.

Documents larger than 2 MB are not previewed.

## Links

- Links to headings in the same document (`#heading`) scroll the
  preview there.
- Links to other files, relative to the document (`notes.md`), open
  that file in Text³.
- Links to web pages ask before opening them in your web browser.
- Some kinds of links are never opened, for safety.

Nothing in a Markdown document runs, and nothing is loaded from the
network.

## Print and export as PDF

On macOS, Windows and Linux, **File › Print…** and
**File › Export as PDF…** offer a **Markdown** choice for a Markdown
file: **Source** prints the text as you type it (with line numbers if
you like), **Preview** prints the formatted document. It starts on what the tab shows: Preview when you
see the preview (alone or beside the source), Source otherwise.

The printed preview is black text on white paper, whatever your theme.
Code blocks wrap instead of scrolling, a link prints its address after
its text, wide tables are drawn smaller (and cut, with "…", if they are
still too wide), and a heading is never the last line of a page. Images
fit the page and never break across pages; images from the web print
as their description. On Windows, links in a printed or exported PDF
are not clickable.

**Line numbers** does not apply to Preview. Where a dialog cannot turn
the box off for you (Windows, and Export as PDF… on Linux), it simply
has no effect. A selection does not apply to Preview either: the whole
document prints, also when the dialog offers to print the selection.

## Spell check

Spell check is on for Markdown files. Code blocks, inline code, front
matter, link addresses and HTML are not checked. See [[Spell check]].
