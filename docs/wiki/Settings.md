# Settings

Open Settings with **File › Settings…** on Windows and Linux, or
**Text³ › Settings…** on macOS. The shortcut is Ctrl+, (Cmd+, on macOS).

Settings has seven sections. Changes take effect at once and are saved
right away; only a new interface language waits until Text³ restarts.

## General

| Setting | Default | What it does |
|---|---|---|
| Language | Match system | The language of menus and windows. Takes effect after restarting Text³. See [[Languages]]. |
| Reopen files from the last session | On | When you start Text³ without naming a file, the files that were open last time open again. |
| Remember unsaved changes on exit | On | Quitting does not ask about each unsaved tab. Unsaved and untitled tabs come back with their text at the next start, even when reopening the last session's files is off. Closing a single tab still asks. |
| Save files automatically | Off | Saves a file that already has a name when you leave its tab or the window, when you close the tab or quit, and two seconds after you stop typing. See [Saving automatically](#saving-automatically). |
| Keep local history of saved files | On | Keeps up to 50 versions of each file for 30 days, on this computer only. Files over 10 MB are skipped. See **File › Local History › Local History…**. |
| Check for updates | Off | Off, Stable releases or Nightly builds. When on, Text³ asks github.com once a day whether a newer build exists on that channel. Nothing else is sent, and Text³ never downloads or installs anything itself. |
| Default apps | | **Choose file types…** lets you make Text³ the app that opens text, Markdown, code, data and web files when you double-click them. |

The paths for these settings are **Settings › General › Language**,
**Settings › General › Reopen files from the last session**,
**Settings › General › Remember unsaved changes on exit**,
**Settings › General › Save files automatically**,
**Settings › General › Keep local history of saved files** and
**Settings › General › Check for updates**.

Builds from an app store have no update check and no Default apps row:
the store updates the app, and the system manages default apps.

### Saving automatically

- Untitled tabs are not saved: they have no file yet.
- A file that another program changed or removed is never replaced or made
  again. Its tab shows **!** instead of the dot, and the status bar says why
  it was not saved. Click that text to save as usual: Text³ asks before it
  replaces a file that changed.
- A read-only file, a full disk or a missing permission shows the same way,
  and is tried again after your next change.
- A file over 10 MB is saved only when you leave it.
- Nothing is saved while a dialog or a window such as Settings is open.
- Local history keeps the text from before the first automatic save, and
  after that at most one automatic version of a file in ten minutes. A text
  that stayed in the file longer than that is kept as well. A save you
  make yourself is always kept.
- When the system shuts down, or ends Text³ itself (such as **Quit** in the
  macOS Dock), unsaved changes are kept for the next start instead.

## Editor

| Setting | Default | What it does |
|---|---|---|
| Tab width | 4 | Columns per indentation level, from 1 to 16. |
| Insert spaces when pressing Tab | Off | The Tab key inserts spaces instead of a tab character. |
| Wrap long lines | On | Long lines wrap to the window width. The same as **View › Word Wrap**. |
| Suggest words while typing in code | On | After three letters in a code, configuration or data file, a short list suggests words from your open tabs and the language’s keywords: Tab accepts, Esc closes. In Markdown and plain text, use **Edit › Complete Word**. |
| Close brackets and quotes automatically | On | In code, configuration and data files, typing `(`, `[`, `{` or a quote also puts in the closing one after the caret; type the closing one yourself and the caret goes past it, and Backspace between the two removes both. Not in comments and strings, before a word, for pasted text, or before the file is highlighted. In HTML, XML, JavaScript and TSX, and in the HTML parts of PHP files, typing the `>` of a tag also puts in its closing tag, unless the tag has one already or needs none, like `<br>`; Undo takes that away and leaves the `>`. Not in scripts and style sheets inside HTML, or while a macro is recorded. It looks at 20,000 characters before and after the tag. With text selected, typing a bracket or quote goes around it and the text stays selected. Off: they are typed as they are. |
| Spelling language | Automatic (your languages) | The languages spell check uses: by default the interface language, the system's languages and the regional format, at most three. See [[Spell check]]. |

The paths are **Settings › Editor › Tab width**,
**Settings › Editor › Insert spaces when pressing Tab**,
**Settings › Editor › Wrap long lines**,
**Settings › Editor › Suggest words while typing in code**,
**Settings › Editor › Close brackets and quotes automatically**
and **Settings › Editor › Spelling language**.

Tab width and spaces are the defaults for new and unconfigured files. A
file that is already indented keeps its own indentation: Text³ looks at
its first 1,000 lines and uses tabs or spaces (and the number of spaces)
like most of its indented lines do. If a folder has an `.editorconfig`
file, its `indent_style`, `indent_size` and `tab_width` apply to the
files in it before that. A single file can use other indentation from
**Tools › Indentation** or the status bar, which comes first.

## View

What is shown in and around the text.

| Setting | Default | What it does |
|---|---|---|
| Show minimap | Off | A small overview of the document at the right edge of each editor pane. The same as **View › Show › Minimap**. |
| Show invisible characters | Off | Marks spaces, tabs, line ends and characters without a width in the text. See [[Getting started|Getting-started]]. The same as **View › Show › Invisible Characters**. |
| Show indent guides | On | Thin lines at the start of indented lines show how deep each block is; the block the caret is in has a stronger line. The further rows of a wrapped line have none. In code, configuration and data files, not in Markdown and plain text. The same as **View › Show › Indent Guides**. |
| Show a column guide | Off | A thin line in the text after a column, to see which lines are long. It does not wrap or change them. The same as **View › Show › Column Guide**. |
| Guide column | 80 | Where the guide is, from 1 to 500. |
| Show color swatches | On | A bar of the colour under values such as `#e5a13b`, `rgb(…)` and `hsl(…)`: in CSS, in attributes and style sheets of HTML and XML, in strings of JavaScript and TypeScript, and where a string of a JSON, TOML or YAML file is a colour. Named colours have none. |
| Mark changed lines in the gutter | On | Marks the lines changed since the last commit, in files of a Git work tree. See [[Change marks]]. |
| Mark other places of the selected word | On | Select a whole word, for example with a double-click: the same word is outlined where it is in view. Capital and small letters differ. Hidden while Find shows its matches; not with several cursors or on very long lines. |
| Show the character and word count in the status bar | On | Click the count for character, word, line and byte counts. |

The paths are **Settings › View › Show minimap**,
**Settings › View › Show invisible characters**,
**Settings › View › Show indent guides**,
**Settings › View › Show a column guide**,
**Settings › View › Guide column**,
**Settings › View › Show color swatches**,
**Settings › View › Mark changed lines in the gutter**,
**Settings › View › Mark other places of the selected word**
and **Settings › View › Show the character and word count in the status bar**.

In an `.editorconfig` file, `max_line_length` moves the column guide for its
files, or hides it when it is `off`; the guide itself is turned on only here
or in the menu.

## Appearance

| Setting | Default | What it does |
|---|---|---|
| Theme | Match system | One list with the Text³ themes (Match system, Light, Dark, High contrast light, High contrast dark), then the bundled colour themes, then your own themes. Arrow keys move through the open list; Return or a click chooses. |
| Open Themes Folder | | Opens the folder for your own `.theme` files. Errors in those files are shown under this button. See [[Make your own theme]]. |
| Icons | Text³ (default) | The built-in icons, or an icon pack from the `icons` folder. See [[Make your own icon pack]]. |
| Show arrows to scroll the tabs | Off | When not all tabs fit, ‹ and › appear at the left of the tabs. Each click scrolls the row by one tab; hold to keep scrolling. They don't switch tabs. |
| Font | Built-in monospace | The editor font. Recommended monospaced fonts come first, then every other monospaced font installed on your computer. Type to filter the list. |
| Font size | 14 pt | From 8 to 40 points. |

A preview under these settings shows the chosen theme, font and size
together.

The paths are **Settings › Appearance › Theme**,
**Settings › Appearance › Open Themes Folder**,
**Settings › Appearance › Show arrows to scroll the tabs**,
**Settings › Appearance › Font** and
**Settings › Appearance › Font size**.

Match system follows your system's light, dark and high-contrast
settings. **View › Zoom › Zoom In** and
**View › Zoom › Zoom Out** change
the font size by one point, and **View › Zoom › Actual Size** sets it
back to 14 pt. Turning the mouse wheel with `Ctrl` (macOS: `Cmd`) held
changes the size too, one point a notch, over the editor, the log viewer
or the Markdown preview; the line under the pointer stays where it is.
On macOS a pinch on the trackpad does the same.

## Toolbar

The toolbar is one row of buttons above the tabs. It is hidden until you
turn it on here, with **View › Show › Toolbar**, or from its own context
menu (right-click it: **Customize Toolbar…** and **Hide Toolbar**, and on
a button **Remove from Toolbar**).

| Setting | Default | What it does |
|---|---|---|
| Show the toolbar | Off | Shows the row above the tabs. It is never shown in distraction-free mode, or when it has no items. |
| Toolbar items | New Tab, Open, Save (and Print where Text³ prints), Undo, Redo, Find, Replace, Word Wrap, Markdown Source and Preview | The commands on the toolbar, in order. Select one and use **Move Up**, **Move Down** and **Remove**, or drag it. **Add Command…** opens the command palette: every command can go on the toolbar, after the selected item. **Add Separator** adds a divider line. **Reset to Default** puts the default items back and discards your own list; it cannot be undone. |

The paths are **Settings › Toolbar › Show the toolbar** and
**Settings › Toolbar › Toolbar items**.

Commands with an icon show it; the others show their name. A button
shows the command's state: Word Wrap is pressed while it is on, and the
Markdown buttons are dimmed in other files. Hover a button for its name
and shortcut. Buttons that do not fit the window go into the **⋯** menu
at the end. With the keyboard, F6 reaches the toolbar; Left and Right
move between its buttons, Return or Space runs one, and Esc goes back
to the document. In the list, Up and Down select, Alt+Up and Alt+Down
move the selected item, and Delete removes it.

## Keyboard shortcuts

Choose the Text³ or Notepad++ preset, import your Notepad++ shortcuts,
and change any command's shortcut. See [[Keyboard shortcuts]].

## Extensions

Lists the installed extension packages with what each adds and its
SHA-256. Turn one or all of them off, or remove one. See
[[Extension packages]].

## Move settings to another computer

1. On the old computer, choose **Tools › Export Settings…** and save
   `text3-settings.zip`.
2. On the new one, choose **Tools › Import Settings…** and that file.
3. Check the list of what changes, and choose **Import**.

- The file holds the settings on these pages, your shortcuts, themes,
  languages, recipes and macros. Macros include the text typed while
  recording them.
- It does not hold recent files, the project folder, open files, unsaved
  text, your spell check words, extension packages or icon packs.
- Importing adds and replaces, and deletes nothing. The settings you have
  are first saved in the settings folder as `settings-before-import.zip`.
  To go back, import that file; what was added stays.
- A file has at most 256 parts and 8 MB. If your settings folder holds
  more, nothing is exported and Text³ says why. The same goes for a file
  whose name is not allowed on every system, such as `a:b.theme`: rename it.

## Where settings are stored

Settings are a small text file called `settings` in your settings
folder:

| System | Settings folder |
|---|---|
| Windows | `%APPDATA%\text3` |
| macOS | `~/Library/Application Support/text3` |
| Linux | `$XDG_CONFIG_HOME/text3`, usually `~/.config/text3` |

The same folder holds your own themes (`themes`), your spell check
words (`dictionary.txt`), saved macros (`macros`) and recent files
(`recent`).

Unsaved text kept for crash recovery and for the next start, the list
of open files (`session`) and local history are in a separate data
folder:

| System | Data folder |
|---|---|
| Windows | `%LOCALAPPDATA%\text3` |
| macOS | `~/Library/Application Support/text3` |
| Linux | `$XDG_DATA_HOME/text3`, usually `~/.local/share/text3` |

**Portable copies** keep everything in a `data` folder next to the
program instead (see [[Install]]). The **Microsoft Store** version keeps
everything in `%LOCALAPPDATA%\Packages\<package>\LocalState` (removed
when you uninstall it), and the **Mac App Store** version in
`~/Library/Containers/io.github.zanttux.text3/Data/Library/Application Support/text3`.

To use another settings folder, set the environment variable
`TEXT3_CONFIG_DIR` to its path before starting Text³. `TEXT3_RECOVERY_DIR`
does the same for the recovery folder.

Unknown or invalid lines in the settings file are ignored, so a hand
edit never stops Text³ from starting; the default is used instead.

If the settings file cannot be read as UTF-8 or its first line is not a
settings header Text³ knows (for example one written by a newer version),
Text³ uses the defaults and, before the next save replaces the file, copies
the old file to `settings.1.bak` in the same settings folder (or `settings.2.bak`,
and so on, so an earlier copy is never replaced). If that copy cannot be
written, the settings file is left as it was and the settings-save-failed
message is shown.
