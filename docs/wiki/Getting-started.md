# Getting started

Shortcuts on this page are written for Windows and Linux; on macOS use
Cmd instead of Ctrl. All of them are listed on [[Keyboard shortcuts]].

## The first start

On the first start Text³ may show **Set Up Text³**. It asks once
whether Text³ should check for updates (the box starts unticked) and
offers to make Text³ the app that opens text files. You can change both
later in [[Settings]].

If you used an earlier version, Text³ copies its settings, themes,
macros and other data on the first start and leaves the old folders
unchanged.

## Open files

- **File › Open…** (Ctrl+O), or drag files onto the window.
- **File › Open Recent…** (Ctrl+Shift+E) lists the files you opened
  before. Type a few letters to filter.
- On macOS, right-click Text³ in the Dock for the files you opened or
  saved lately (as many as the recent items set in System Settings;
  none in portable mode). On Windows, right-click Text³ on the taskbar
  or in Start: the Jump List's Recent lists them when Text³ is set up
  for their file types (the installer's "Open with" task, Default apps,
  or the Microsoft Store version), not in the portable zip. On Linux
  they are added to the desktop's recent files (Files › Recent and the
  Recent list of file dialogs), unless File History is off in GNOME's
  Privacy settings; GNOME's dash and Ubuntu's dock have no recent-files
  menu.
- **Edit › Go To › Go to Anything…** (Ctrl+T; Cmd+T on macOS; Ctrl+P on Linux for now) finds a file among your tabs,
  recent files and the open folder by a few letters of its name. Start
  with `:` for a line (`:120`), `@` for a symbol such as a function,
  or `#` for text in the current file.
- **File › Open Folder…** shows a folder in the sidebar
  (**View › Show › Folder Sidebar**, Ctrl+Shift+B). Right-click a row (or
  press the Menu key) for **New File**, **New Folder**, **Rename** and
  **Move to Trash**; in the sidebar, F2 renames and Delete (Cmd+Backspace
  on macOS) moves to the Trash. The name turns into a field in the row:
  type a name, or a path from the project folder such as `docs/notes.md`
  to move the item there (the folder must exist). Enter applies, Esc
  cancels. Nothing is ever replaced or deleted for good: a name that is
  taken is refused, and **Move to Trash** uses the system's Trash or
  Recycle Bin (a folder asks first). Open tabs follow a rename with their
  unsaved changes. **Rename File** in the command palette does the same
  for the file you are editing.
- From a terminal: `text3 FILE…`. `text3 --help` lists all options.
  - `text3 notes.txt:12` opens the file at line 12, `notes.txt:12:5` also
    at column 5. A file that opens in the log viewer, or first asks for
    its encoding, opens at the start.
  - `some-command | text3 -` opens what the command prints as a new,
    unsaved document (UTF-8 or UTF-16, up to 256 MB).
  - `text3 --wait FILE` returns when you have closed the file, so that
    other programs can use Text³ as their editor. The window is separate
    from your other tabs, its files are not added to Open Recent, and
    closing it asks about unsaved changes.
  - For Git, use the line for your system:
    - Linux: `git config --global core.editor "text3 --wait"`
    - macOS:
      `git config --global core.editor "'/Applications/Text³.app/Contents/MacOS/text3' --wait"`
    - Windows, with your user name for NAME:
      `git config --global core.editor "'C:/Users/NAME/AppData/Local/Programs/Text3/text3.exe' --wait"`
  - On macOS and Windows `text3` in these commands is that same full
    path; the Microsoft Store version adds `text3` itself. The Mac App
    Store version may open only files you chose yourself, so it cannot be
    used this way.

Text³ opens UTF-8 and UTF-16 files directly. For other encodings, such
as Windows-1252 or Shift_JIS, it detects the encoding when it is sure,
or suggests one and shows a preview before opening. Text³ only uses an
encoding that reproduces the file exactly. See
**File › Encoding › Reopen with Encoding…**.

Files of 256 MB or more open in the log viewer; see
[[Large files and logs]].

## Tabs and panes

- Each file opens in a tab. Drag tabs to reorder them.
- **Window › Pin Tab** keeps a tab at the front.
- **File › Close Tab** (Ctrl+W) and **File › Reopen Closed Tab**
  (Ctrl+Shift+T).
- Ctrl+Tab and Ctrl+Shift+Tab move between tabs.
- **View › Panes › Split Right** and **View › Panes › Split Down** show
  two files side by side.

## Edit

Text³ has the usual editing commands, plus:

- Multiple cursors: **Edit › Multiple Cursors** (Alt+click adds a
  cursor; Option+click on macOS), and
  **Edit › Multiple Cursors › Select Next Occurrence** (Ctrl+D).
  **Select All Occurrences** (Ctrl+Shift+L) selects every one at once, and
  **Add Cursors to Line Ends** puts a cursor at the end of each selected
  line. Both stop at 10,000 cursors; past that nothing changes.
- Web and mail addresses in the text (`http://`, `https://`,
  `mailto:`): Ctrl+click one, or put the cursor on it and choose
  **Tools › Open Link…** (also in the right-click menu). Text³ always
  shows the address and asks before opening it, and says where it leads
  when a name before `@`, letters outside a–z or its length could hide
  that. An address that is not well formed is not opened.
- Line commands in **Edit › Lines**: indent and outdent, comment,
  duplicate, delete, move up and down, and join. **Join Lines** joins the
  selected lines, or the line and the next one, with one space between.
- **Edit › Lines › Toggle Line Comment** (Ctrl+/).
- Word completion: in code files a list suggests words after three
  letters (Tab accepts, Return after Up or Down, Esc closes);
  **Edit › Complete Word** (Ctrl+Space, also on macOS) asks for it
  anywhere, also in Markdown and plain text.
- **Edit › Bookmarks** marks lines to come back to.
- Keyboard macros in **Tools › Macros**.
- Text tools in the **Tools** menu: sort and clean lines, change case,
  line endings, indentation, and JSON, XML and YAML tools (see
  [[Compare, JSON and XML|Compare-JSON-and-XML]]).
- Code folding in **View › Folding**.
- **View › Show › Invisible Characters** marks what does not show by
  itself. The text and what you copy stay the same.
  - A dot is a space and an arrow is a tab.
  - A ring is a space that does not break the line, a small square is a
    space of another width.
  - A tick with a triangle is a character without a width, such as a
    zero-width space or a text direction mark.
  - **LF**, **CRLF** or **CR** ends each line, so mixed line endings are
    easy to find. **Tools › Line Endings** makes them all the same.

Every change can be undone, including text tools and Replace All.

## Find and replace

- **Edit › Find…** (Ctrl+F) opens the find bar. Its buttons turn on
  Match case, Whole word and Regular expression.
- **Edit › Replace…** replaces matches. Replace All first shows a
  preview of the changed lines.
- **Edit › Find in Folder…** (Ctrl+Shift+F) searches every file in a
  folder, and can replace in all of them after a confirmation. Files
  open in a tab change there and can be undone; other files are saved,
  and their previous contents are kept in local history when it is on.
  Files that `.gitignore` names, also when Git tracks them, and build
  folders such as `target` are left out, and the panel says how many;
  **Search ignored files** searches them too. **Go to Anything** follows
  the same choice. Hidden files are never searched.

## The command palette

**View › Command Palette…** (Ctrl+Shift+P) runs any menu command by
name. Type a few letters and press Return.

## The status bar

The status bar at the bottom shows the cursor position, the character
and word count, indentation, line endings, encoding and the file's
language. Click an item to change it: for example click the line
endings to convert them, or the language to choose how the file is
highlighted.

The column (Col) counts characters as you see them: an emoji such as
❤️ or 👨‍👩‍👧, or a letter with an accent, is one column, the same as one
press of an arrow key. **Go to Line** with a column (`12:5`) counts the
same way.

## Save

- **File › Save** (Ctrl+S), **File › Save As…** and
  **File › Save All**.
- Text³ saves exactly what you see: an unchanged file is saved byte for
  byte, and the encoding and line endings stay as they were unless you
  change them.
- If another program changed the file after you opened it, Text³ asks
  before overwriting it.
- If saving fails, for example because the disk is full, Text³ says why
  and leaves the file on disk unchanged. Use Save As to save elsewhere.
- **File › Revert to Saved** reloads the file from disk. **Edit › Undo** brings your text back.
- **File › Local History › Local History…** shows earlier saved
  versions of the file. You can open or restore any of them.

## Unsaved changes are kept

Text³ keeps a copy of unsaved text while you work. If Text³ or your
computer stops unexpectedly, the text comes back on the next start.

When you quit, unsaved and untitled tabs are kept for the next start
instead of Text³ asking about each one. You can turn this off with
**Settings › General › Remember unsaved changes on exit**.

To have files saved without asking, turn on
**Settings › General › Save files automatically**. See
[[Settings]] for when that happens and what is never replaced.
