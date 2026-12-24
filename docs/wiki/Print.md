# Print

Text³ prints through your system's own print dialog, so you choose the
printer, paper size, copies and pages as in any other app, and you see
the system's preview there. **Export as PDF…** saves the same pages as
a PDF file.

## Print a document

Choose File › **Print…** (Ctrl+P; Cmd+P on macOS). The dialog is:

- **macOS**: the system print panel, with a live preview. Text³'s own
  options are in the panel (click **Show Details** if you do not see
  them). The panel's own **PDF** button can also save a PDF.
- **Windows**: the Windows print dialog, with a live preview. Text³'s
  options are in the list of settings. Choose **Microsoft Print to PDF**
  as the printer to save a PDF.
- **Linux**: the GTK print dialog. Text³'s options are on its
  **Text³** tab. Printing on Linux needs GTK 3; see
  [GTK 3 on Linux](#gtk-3-on-linux) below.

Text³ prints a copy of the document as it was when you chose Print…,
so you can go on typing, or close the tab, while it prints. If you quit
while a document is still being sent to the printer, Text³ waits for
it; quit again to quit at once.

## What a printed page looks like

- The text in the editor font at 10 points, black or in syntax colours
  on white paper, whatever theme the editor uses.
- Long lines wrap at the page width, at the same places Word Wrap
  would break them; tabs line up at their tab stops.
- A line number before each line. A wrapped line has its number only
  on its first row.
- A header with the file name and the date, and a footer with
  "Page 2 of 5".

The pages always fit the paper you choose: pick another paper size or
orientation and Text³ lays the pages out again.

## Options

These options are in the print dialog and in the Export as PDF dialog.
Text³ remembers them for the next time.

- **Line numbers**: a number before each line.
- **Syntax colors**: code in the colours of the light theme. Off
  prints all text in black.
- **Header and footer**: the file name, date and page numbers.

With text selected you can print only the selection. Its lines keep
their own line numbers.

- macOS: **Selection** in the print panel.
- Windows: **Text to print** › **Selection**.
- Linux: **Selection** under the page range.
- Export as PDF: the **Selection only** check box.

## Export as PDF

File › **Export as PDF…** opens a save dialog with the options above.
It has no shortcut of its own; you can give it one in
**Settings › Keyboard shortcuts**.

- The PDF has real text you can select, copy and search, and the file
  name as its title.
- An existing PDF is replaced only after the save dialog has asked you,
  and only once the new PDF is complete. If something goes wrong, the
  old file stays as it was and the status bar says why.
- If a file with the chosen name appears while the PDF is being
  written, or (on Windows) another app holds the old PDF open, the new
  PDF is saved beside it as "name (2).pdf" and the status bar says so.
- A large export runs in the background. On macOS a progress panel
  shows it, with a Stop button; on Windows and Linux the status bar
  shows it, and Esc stops it. If you quit during an export, Text³
  waits until the PDF is saved; quit again to quit at once without it.
- **Windows** writes the PDF through its built-in **Microsoft Print to
  PDF** printer. If that printer is turned off or removed, Export as
  PDF says so: turn on "Microsoft Print to PDF" in **Turn Windows
  features on or off** in the Control Panel.
- The **Mac App Store** version is the only one without Export as
  PDF… for now; use the **PDF** button in its print panel instead. The
  Microsoft Store version has it, like every other Windows version.

## Markdown: source or preview

On macOS a Markdown file can print either its text or its formatted
preview (see [[Markdown]]). The print panel and the Export as PDF
dialog have a **Markdown:** choice with **Source** and **Preview**. It
starts on what the tab shows: **Source** when the tab shows only the
text, **Preview** when it shows the preview or both side by side. The
choice is not remembered.

The printed preview:

- is black on white; headings are bold and never the last line of a
  page;
- wraps code blocks, and colours them when **Syntax colors** is on;
- prints each link as its text followed by its address, and the links
  in an exported PDF can be clicked;
- fits images to the page width and never splits them; images from the
  web are not loaded, and a note is printed instead;
- draws a wide table smaller, down to 60 %, and cuts what still does
  not fit with "…"; a table that goes on to the next page repeats its
  header row;
- draws Mermaid diagrams as the preview does.

With **Preview**, **Line numbers** does not apply and the whole
document is printed, even with text selected. The choice is there for
Markdown files the preview can show (up to 2 MB).

On Windows and Linux a Markdown file prints its text for now.

## Fonts

Text³ prints in the editor font you chose in
**Settings › Appearance › Font**, at 10 points whatever the editor's
font size. Characters the font does not have, such as Chinese,
Japanese, Korean or emoji, come from the system's other fonts and are
placed in their columns; an emoji takes two columns, as in the editor.

On Linux, the built-in monospace font and the fonts that come with
Text³ print as they look on screen, even though they are not installed
on the system. Text³ hands them to the print system in memory; nothing
is installed or written to disk. If a font with the same name is also
installed on the system, the system chooses between the two.

A document takes the same number of pages on macOS and Linux. On
Windows, a document in Fira Code, IBM Plex Mono or Inconsolata can take
one page more or less, because Windows rounds the line height
differently.

## GTK 3 on Linux

Print… and Export as PDF… need GTK 3, which most desktops have. Without
it, they are not in the File menu and Ctrl+P stays Go to Anything; with
it, Ctrl+P prints and Go to Anything is Ctrl+T. A system with only
GTK 4 has no Print… yet. To add GTK 3 on Debian or Ubuntu, install the
`libgtk-3-0t64` package (Ubuntu 24.04, Debian 13 and later) or
`libgtk-3-0` (older releases), then start Text³ again. The Text³
package recommends it. The first time you then press Ctrl+P, it prints
and the status bar says once that Go to Anything is now Ctrl+T.

Text³ loads GTK the first time you print or export, not before, so
it costs nothing until then. After that GTK stays loaded until you quit
Text³: about 35 MB more memory, most of it library code shared with
other GTK apps.

On Wayland the print and save dialogs may open as separate windows
instead of being attached to the Text³ window, depending on the
desktop.

## Known limits

- Syntax colours are printed for files up to 8 MB, the same limit as
  in the editor. Larger files print in black.
- A long document is prepared before the print dialog opens; the
  status bar says "Preparing … for printing" when it takes a moment.
- In a PDF exported on macOS, some PDF readers other than Preview
  cannot copy every Chinese, Japanese or Korean character out of the
  text. The printed pages are not affected.
- Printing sends nothing over the network by itself. The system's
  print dialog may look for printers on your network and sends the job
  to the printer you choose. On macOS it may ask once to find devices
  on your local network; Text³ uses that for nothing else.
