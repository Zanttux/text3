# Changelog

All notable changes are listed here. Versions follow Semantic Versioning.

## [Unreleased]

## [0.2.4] — 2026-12-03

### Fixed
- Holding or dragging the minimap with the mouse button pressed keeps
  the view steady under the pointer instead of jittering, in short and
  long documents.
- Mac App Store build: the program's built-in bundle id now matches the
  store app's id, which App Store validation rejected in 0.2.3
  (ITMS-90334, #400).

### Performance
- The find benchmark times the search alone: opening the find bar is
  measured separately, so a slow first frame on a CI runner no longer
  reads as a slow search.

### Documentation
- A user wiki: install, getting started, every keyboard shortcut and
  the Notepad++ preset, settings, making your own theme (with a complete
  example), languages, Markdown, large files and logs, comparison and
  data files, spell check, troubleshooting, building from source,
  contributing and translating, and an FAQ. The pages are written in
  `docs/wiki`, and the GitHub wiki is updated from there.

## [0.2.3] — 2026-12-02

### Security
- Signed macOS and Mac App Store builds are compiled before the signing keys are put on the build machine, so no dependency's build script or proc macro runs next to them.

### Packaging
- Windows: every build now checks that the installer and text3.exe carry
  the Text³ icon, so the installer cannot ship without one again.
- The app icon (Windows .ico, installer and Store logos, Linux icons,
  website favicon) now sits on a white rounded plate that fills the tile,
  and from 48 px up shows the lynx's head, paw and document larger, so
  it stays bold and readable on dark desktops and taskbars. The macOS
  icon is unchanged.
- The macOS disk image step retries `hdiutil convert` a few times when the runner reports the image as temporarily busy, instead of failing the release build.
- Windows signing job withdrawn for now; it returns once the owner allows
  SignPath's action for the repository (docs/RELEASE.md).
- Microsoft Store package (MSIX) for x64 and arm64, built in CI with the
  store flavour: no update check, no default-apps offer; Windows offers
  Text³ in Open with for the same file types as the installer, and
  `text3 FILE` works in terminals. Not in the store yet: the account,
  identity and price are the owner's.

### Documentation
- The team now has an advisory marketing and launch role; all public posts
  and spending stay the owner's decision.
- docs/PERFORMANCE.md shows where Text³'s memory goes after start-up
  (font atlas, spell checker, graphics driver, libraries), measured in the
  Linux and Windows test machines, with the fixes to make next.
- How the project is run is written down in docs/TEAM.md: a project
  manager session assigns work to developer, designer, QA and reviewer
  agents, with lightness and speed as the standing direction.
- The README shows Text³'s rank against other editors in every measured test on Windows, macOS and Linux, generated from the latest results by `scripts/bench/report.py`.
- Code signing policy (docs/CODE_SIGNING_POLICY.md): what gets signed, by
  whom, and the privacy statement; owner steps for Windows signing through
  SignPath Foundation in docs/RELEASE.md.
- Roadmap: shell integration marked done (it shipped with #78 and #164).
- Memory budget defined on the app's own memory, with RSS still reported
  (docs/DECISIONS.md D34).
- README and website screenshots retaken from the current build, with a
  new high-contrast shot; the log viewer shot shows a filter.

### Languages
- Syntax highlighting for 17 more languages (39 in all): Batch, CMake,
  Dart, Diff, Dockerfile, Elixir, Haskell, INI, Kotlin, Makefile,
  Objective-C, Perl, R, Scala, SQL, Swift and Zig. They are detected from
  file names (Makefile, Dockerfile, CMakeLists.txt, .editorconfig),
  extensions, shebangs and Markdown code fences, and can be chosen from
  the language menu in the status bar. Toggle Comment knows their comment
  markers.

### Folder sidebar
- View › Folder Sidebar (Cmd/Ctrl+Shift+B) shows the files of the project
  folder as a tree at the far left; File › Open Folder… chooses the folder.
  Hidden until you open it. Click a file to open it, a folder to expand it;
  the arrow keys, Return, Escape and typing a name work from the keyboard,
  and the right-click menu has Open in Other Pane, Copy File Path and Show
  in Finder/Explorer. View › Reveal Active File in Sidebar finds the current
  file. The sidebar, Find in Folder and Go to Anything share one project
  folder, remembered for the next start. Hidden files and build folders
  (node_modules, target …) are left out, as in Find in Folder. File › Local
  History and Clear Local History are now in a Local History submenu.

### Markdown
- Preview: images taller or wider than 4096 pixels show at their full size
  again; a tall narrow image no longer appears at half width.
- Mermaid timelines, mind maps and quadrant charts are drawn in the
  Markdown preview: periods with their events (and sections), a tree of
  ideas around the root, and labelled points on a four-quadrant plot.
  Screen readers hear the title or root and the counts, or each point
  with its position.

### Fixed
- Local History keeps the version a file had when you opened it: the first
  save stores that version as well as the saved one, so you can always go
  back to how the file was before you edited it. Copies stay byte-exact;
  how long versions are kept is unchanged.
- Settings: the section names on the left are left-aligned, and the list
  is as wide as the longest name in your language, so nothing is cut off.
- Settings › Keyboard Shortcuts: the shortcut and button columns line up
  across all menu groups and stay at the right edge; a long command name
  wraps onto a second line instead of pushing the keys aside.
- Windows: Open Windows Settings in the default-apps window opens
  Settings › Default apps on Text³'s page again.
- Windows: the title bar is repainted once the window is shown, which
  should bring back the minimize, maximize and close buttons that some
  PCs show only after switching to another window and back.
- Windows: `set TEXT3_DEBUG_TITLEBAR=1 && text3` in Command Prompt turns
  on the title bar report (the value `1 ` with a trailing space counts).
- Windows: the title bar stays dark when Text³ is dark and light when it
  is light. A change to any system setting turned it back to the
  system's app mode, so a dark Text³ on a light system could show a light
  title bar with nearly invisible title and window buttons.
- Windows: the first window opens fully on small or scaled screens (1024×768, or 1366×768 at 150 %): it moves inside the screen's work area (not under the taskbar), and gets smaller only when moving is not enough. Larger screens are unchanged.
- Linux: the Default apps window opens at once; checking which file types
  Text³ already opens, and applying your choice, no longer pause the
  window. `xdg-mime` is started from /usr/bin or /usr/local/bin only, and
  without it the window says to install xdg-utils.
- Settings: an explanation that wraps to several lines (such as the one
  under “Remember unsaved changes on exit”, or longer translations)
  pushes the next setting down instead of drawing over it.
- Windows: the installer window and its taskbar button show the Text³
  icon.
- Windows: installing or uninstalling no longer flashes a command prompt
  window for every file type Text³ registers, and "Open Windows
  Settings" in the default-apps window opens Settings again.
- Windows and Linux: Alt+F opens the File menu (Alt+E Edit, and so on, by
  the first free letter of each translated menu name) instead of typing
  "f"; an Alt+letter chord never types text. Shortcuts you assigned to
  Alt+letter keep working, and AltGr characters such as € still type.
- Solarized Light: body text on panels, toolbars and diagram cards is
  slightly darker, so it meets the 4.5:1 contrast minimum.
- Mermaid user journeys are drawn in the Markdown preview: the 1–5
  scores as a line over a scale, task cards with their score and actors,
  grouped under section headers with a coloured band.
- Mermaid Gantt charts are drawn in the Markdown preview (dates as
  YYYY-MM-DD): a date axis, tasks grouped by section, bars that show
  progress (tinted, solid when active, hatched when done), a dashed red
  border for critical tasks, and diamonds for milestones. Tasks can start
  after others and last days or weeks. Excluded days are noted, not
  applied.
- Mermaid entity relationship diagrams are drawn in the Markdown preview:
  entities with a type, name and key table, relationships in crow's-foot
  notation (solid for identifying, dashed for non-identifying) and their
  labels.
- Mermaid pie charts are drawn in the Markdown preview: slices clockwise
  from the top in theme colours with thin separators, a legend with
  percentages (and values with `showData`) beside the chart or below it
  in a narrow preview, and a title. Screen readers hear a summary such
  as "Pie chart, Pets. Dogs 79% (386), Cats 17% (85), …".
- Edit › Markdown formats Markdown source: Bold (Cmd/Ctrl+B), Italic
  (Cmd/Ctrl+I), Inline Code (Cmd/Ctrl+E), Link (Cmd/Ctrl+K: `[text]()`
  with the caret ready for the address), Heading (cycles # → ## → ### →
  none), Bulleted, Numbered and Task List, and Quote. Running a command
  again removes its formatting; a caret in a word formats the word; list
  commands replace another list marker; one undo step, also with several
  cursors. In other files the shortcuts do nothing.

### Editing
- Spell check for prose (macOS and Linux): misspelled words in Markdown,
  plain text and untitled tabs get a wavy underline; code and data files
  are not checked, nor code, links and front matter inside Markdown.
  Right-click a word for suggestions, Add to Dictionary or Ignore in This
  Document (for this session). View › Check Spelling turns it on or off
  per tab; Edit › Spelling › Next and Previous Spelling Error (F7 and
  Shift+F7; Cmd+; and Cmd+Shift+; on macOS) move through the mistakes and
  read them out with suggestions. Settings › Editor › Spelling language.
  macOS uses its own spell checker; Linux uses installed Hunspell
  dictionaries (for example the hunspell-en-us package). Nothing is
  downloaded or bundled. Windows follows later.
- Distraction-free mode (View › Distraction-Free Mode; F11, on macOS
  Ctrl+Cmd+Shift+F): full screen with only the text, in a centred column
  about 80 characters wide; tabs, status bar, side panels, menus in the
  window and line numbers are hidden. The find bar, the palette and
  dialogs still appear, status messages show briefly at the bottom, and
  Escape leaves once nothing else needs it. The Notepad++ preset's
  full-screen key does the same.
- Line bookmarks (Edit › Bookmarks): Toggle Bookmark (Cmd/Ctrl+F2), Next
  (F2) and Previous Bookmark (Shift+F2) with wrap-around, Go to
  Bookmark… (a filterable list of the marked lines) and Clear Bookmarks,
  with Notepad++'s keys. A dot beside the line number shows a bookmark.
  Bookmarks move with the text as you edit, disappear with a deleted
  line, and come back with the session.
- Insert Text or Numbers… (Edit › Multiple Cursors), like Notepad++'s
  Column Editor: puts the same text, or a number sequence, at every
  cursor in one step. `1` counts 1, 2, 3; `10+5` and `10-1` set the step;
  `001` keeps three digits; `0x0A` and `0b01` count in hexadecimal and
  binary; start with an apostrophe to insert a number as text. A line
  under the field shows what will be inserted, or why not.

### Fonts
- The interface uses your system's font (SF Pro, Segoe UI, Noto Sans or
  Cantarell) (#185). Japanese, Korean and Chinese interfaces use the
  system's font for that language from the first frame, with that
  language's character forms, and open faster.

### Settings
- Settings › General › Check for updates is now a choice: Off, Stable releases or Nightly builds (off by default; an earlier "once a day" setting becomes Stable releases). Nightly builds compares this build with the newest nightly and names its date. Text³ still only links to the download page and never downloads or installs anything by itself.
- An update found by the daily check appears in the status bar instead of a dialog at start-up; click it (or reach it with F6 and Tab) to open the download dialog. Check for Updates… still shows the dialog.
- First start asks once, in the "Set Up Text³" window, whether to check for updates once a day (unticked). People who already answered the default-apps question see it once; copies that cannot change default apps show only this question.
- The editor font list has a filter field (#198): type part of a name
  (case and spaces ignored), move with the arrow keys and press Return.
  Escape closes the list without closing Settings.
- Explanations under hot exit, local history and update checks are shown
  below each setting instead of only on hover, and screen readers read
  them (#190). Appearance has one Theme list: Match system, Light, Dark,
  High contrast and the bundled and your own themes, with an Open Themes
  Folder button. Match system follows the system's high-contrast setting
  (Windows high contrast; macOS Increase contrast and GTK high-contrast
  themes in dark mode).

### Releases
- Every release includes a software bill of materials (CycloneDX JSON)
  for each platform, and its notes list the changes from this file.

### Wording
- Interface text follows one style (#196): curly quotes and apostrophes,
  "Compare with Tab…" next to "Compare with File…", no space before the
  percent sign, no repository path in Settings. CI checks the English
  strings for these rules and menu items for Title Case.

### Windows
- Settings, About, Local History, the replace preview, the encoding
  chooser and the default-apps offer share one window style (#192): a
  title row with a larger close button, a soft shadow (none in high
  contrast), centred when they open, one at a time. Escape closes them
  (the encoding chooser cancels), and so does Close Tab (Cmd/Ctrl+W)
  while the window has focus. Compare with Tab… is now a quick-pick list
  with a filter. In the encoding chooser the arrow keys change the
  encoding, and Return opens only when the preview has no undecodable
  bytes.

### Tool bars
- The find bar, folder search, outline and the log, comparison and CSV
  bars share one look (#193): the same height as the tabs, a line below,
  fields that grow with the window, and one kind of close button with its
  own name ("Close find", "Close folder search", "Close outline"). The log
  filter's regular expression switch is the same ".*" toggle as in Find.
  Escape in folder search or the outline returns to the document and
  keeps the panel open. Follow Log and Ignore Whitespace in Comparison are
  also in the View menu.

### Themes
- A light high-contrast theme (#246): black on white with black edges,
  every text and syntax colour at least 7:1, and a selection colour that
  keeps them readable. Settings › Appearance lists High contrast light and
  High contrast dark. Match system picks the light one when the system's
  high-contrast setting is on in light mode (macOS Increase contrast,
  GTK, or a light Windows high-contrast scheme).
- The light and dark themes use neutral grays: a white document in light
  gray chrome, or near-black in dark gray, with the Text³ green as the
  accent (#191). Buttons and fields have a visible edge. High contrast
  and the bundled themes are unchanged; user themes may set `control`
  for button and field edges.

### Editor
- Minimap (View › Minimap, or Settings › Editor › Show minimap; off by
  default): an 80-point strip at the right edge of each editor pane
  shows the document's shape in its syntax colours, with the part on
  screen outlined. Click or drag it to move through the file; the caret
  stays where it is. It is hidden in narrow panes, previews, data views,
  the log viewer, comparisons and distraction-free mode.
- The line number of each caret's line is drawn brighter; open-fold
  markers appear while the pointer is over the line numbers (folded
  lines keep theirs) (#195). The tab close button is a 24 × 24 target in
  the same tab height. The CSV grid has a shaded header row and row
  number column, a full-width toolbar, and a Delimiter drop-down with
  names (Comma, Semicolon, Tab, Pipe); row numbers no longer clip past
  9,999.

### Log viewer and comparison
- The log viewer and file comparison open in tabs of their own instead of
  covering the current document (#187). The tab is named after the log
  (with a padlock: read-only) or the two compared files ("a.txt ↔
  b.txt"); several can be open, and opening the same log or pair again
  switches to its tab. Close them like any tab (×, Close Tab); the Close
  Viewer and Close Comparison buttons are gone, and Escape no longer
  closes a comparison. A comparison opens next to its file and closes
  with it. The status bar shows the log's encoding and line count or the
  number of changes. Find in a log tab goes to the filter field; commands
  that edit a document are disabled there.

### Status bar
- Click Ln/Col to go to a line (#194). The indentation item opens a menu
  for the current file: indent using spaces or tabs, tab width 2, 4 or 8,
  convert the indentation to spaces or tabs (one undo step), or go back to
  the default from `.editorconfig` and Settings. The same commands are in
  Tools › Indentation and the command palette. CSV and TSV files show
  CSV or TSV as their language instead of Plain Text.

### Menus
- Zoom In, Zoom Out and Actual Size moved into View › Zoom, so the View
  menu stays short with the new Minimap and Check Spelling items.
  Shortcuts are unchanged.
- Menus are shorter and show state (#188). Word Wrap, Outline,
  Structured View and Pin Tab have a checkmark; the Markdown modes and
  the line endings are a choice of one, with the current one checked
  (mixed line endings: none). Pin Tab and Unpin Tab are one item. Record
  Macro reads Stop Recording Macro while recording. Related commands
  moved into one level of submenus: File › Encoding; Edit › Lines and
  Multiple Cursors (Toggle Comment stays in Edit); View › Folding and
  Panes; Tools › Format & Validate, Sort & Clean Lines, Convert Case,
  Line Endings, Compare and Macros. Every command is still in the
  command palette, and shortcuts are unchanged.

### Dialogs
- Dialogs answer the keyboard: Escape cancels, Return picks the
  highlighted button, and the buttons are in your platform's order
  (Save on the right on macOS and Linux, on the left on Windows) (#186).
  Buttons that discard or overwrite are shown in red and are never the
  Return choice: confirming a revert, deleting history, replacing in
  files or opening a link from a document needs a click or Tab. A click
  outside a dialog no longer risks anything. Replace in files names the
  number of files and warns when local history is off.

### Accessibility
- Screen readers name the find bar's and folder search's controls:
  "Match case", "Whole word" and "Regular expression" are toggle buttons
  that say whether they are on, the arrows and the close button say what
  they do and their shortcut, and the fields keep their name after you
  type (#189). The result count is read out once you stop typing, and
  at once when you move between matches. Tooltips show shortcuts in your
  platform's notation.

### Keyboard
- Page Up/Down and the document start/end keys work in the log viewer,
  the CSV grid, the data tree and the Markdown preview (#216). The log's
  line area is now a keyboard stop (Tab, F6) with Up/Down for single
  lines; the CSV grid also has Home/End for the row's ends and Ctrl+Up/
  Down for the column's ends, as spreadsheets do. Keys per view are in
  docs/UX.md.

### Performance
- CI: the Windows limits for opening a 10 MB and a 100 MB file follow how much GitHub's software-painting Windows runners vary between runs, so a slow runner no longer fails a check that passes on rerun.
- Spell check no longer reads the visible lines on every frame when no
  dictionary matches the document language, or when the dictionary could
  not be loaded.
- Paging and moving the pointer in a text or Markdown file take less
  work per frame: spell check keeps what it found on each line and
  checks only the lines that come into view, instead of every visible
  line again on every frame.
- Smaller downloads and program file (macOS 46 → 41 MB), with the same features, languages and translations, and no slower.
- The Windows editor comparison keeps the keyboard on the editor it
  measures, reports a failed measurement instead of numbers when most
  keys never reach the screen, and shows where Text³'s own start-up time
  goes, with OpenGL and with wgpu (Direct3D).
- An empty window no longer loads the spell checker: it is loaded once a spell-checked tab shows its first word (about 4 MiB less memory for an empty window on Linux).
- Windows: registering Text³ with Explorer (by the installer, `text3
  --register`, or Open Windows Settings in Default apps) writes the
  registry directly instead of starting a program per key: about 80 ms
  instead of 2 s, and removing it takes about 85 ms instead of 1 s.
- Less memory for drawing text: the font atlas is at most 4096 pixels wide instead of as wide as the graphics card allows (about 3 MiB less on Linux). Preview images larger than that are scaled down to fit.
- Where Text³ presents without waiting for the display (macOS, and Windows when it falls back to Direct3D), frames that no input asked for, such as animations and background progress, are held to at most 120 per second; typed keys and mouse input are still drawn at once.
- CI: Windows gets its own limit for opening a 10 MB file, like its other frame-bound workloads: GitHub's Windows runners paint in software at about 200 ms per frame.
- Workload results name the renderer and graphics adapter that drew the window, to explain CI runners that paint far slower than others.
- The editor comparison now runs on macOS too, against TextEdit, CotEditor and Visual Studio Code: start-up, opening 10 MB and 100 MB files, typing and Page Down latency read back from the screen, and memory. The README scoreboard shows all three systems.
- macOS: Text³ presents each frame without waiting for the display, so typed text and Page Down reach the screen about a refresh sooner (typing in a 10 MB file 20.2 → 9.7 ms, Page Down 22.1 → 13.4 ms on an Apple M5, ahead of TextEdit).
- Typing in a spell-checked document no longer waits for the system's spell checker before the typed character is drawn: the word being typed is checked once the caret leaves it (it was never underlined while typing anyway).
- `scripts/bench/run-windows.ps1` runs the editor comparison on any Windows PC with one command: it downloads the Text³ nightly, the harness at the same commit and the pinned Notepad++, Sublime Text and VS Code builds, each checked against a SHA-256, and keeps Notepad's restored tabs.
- New editor comparison that goes beyond start-up: opening 10 MB and
  100 MB files, typing and Page Down latency measured on screen, and
  memory with the file open. It runs against Sublime Text, Visual Studio
  Code, gedit, GNOME Text Editor, Mousepad, Geany and Kate on Linux, and
  Notepad++, Sublime Text, Visual Studio Code and Notepad on Windows,
  every week on GitHub's runners ("Editor comparison" workflow). Results
  in docs/PERFORMANCE.md: Text³ opens files fastest or second fastest on
  Linux and Windows; typing latency without a GPU is still behind the GTK
  editors and Notepad (#292).
- Page Down and Page Up show the new page in the same frame instead of
  the next one (about 17 ms sooner at 60 Hz).
- Key presses reach the screen up to a frame sooner: one frame is queued
  for the display instead of two.
- Linux: Text³ draws with OpenGL, falling back to wgpu if OpenGL is not
  available. It starts sooner and uses less memory: in the test virtual
  machine the window shows in 123 ms instead of 227 ms, with 40 MiB less.
- Windows without a working graphics driver (virtual machines, remote
  desktops): typing appears on screen about 20 ms sooner.
- Opening a large file with word wrap on (the default) is finished much
  sooner: the wrapped rows of a 100 MB file are ready in about a tenth of
  the time.
- After opening a file, Text³ finishes its start-up work sooner: the
  spelling dictionary loads right after the first frame instead of half a
  second later, which used to draw one more frame then.
- Smaller downloads: release builds leave out the symbol table, about 12 %
  smaller (Linux binary 59.9 → 52.4 MB).
- Windows without OpenGL 2.0: after the first start Text³ remembers that it
  needs the Direct3D renderer, so later starts skip the failed OpenGL
  attempt (window about 30 ms sooner in the test VM). An update checks
  OpenGL again.
- Speed comparison on Windows with Notepad++ and Notepad
  (docs/BENCHMARKS.md): first window at the median Notepad++ 211 ms,
  Text³ 225 ms, Notepad 246 ms.
- Speed comparison on Linux with gedit, GNOME Text Editor, Mousepad, Geany
  and Kate (docs/BENCHMARKS.md): Text³ shows its window first (median
  183 ms); its memory under software rendering (189 MiB) is the second
  highest.
- Speed and memory over time (#179): the large-file measurements of every
  CI run on main are collected per commit (`scripts/bench/history.py`)
  and drawn in docs/PERFORMANCE.md. The website shows the comparison with
  other editors.
- Opening a file takes about half the memory it did: a 100 MB file
  peaked at 420 MiB and now at 221 MiB on macOS, and opens slightly
  faster. The text is decoded into the editor's buffer while the file
  is read instead of being held in memory twice (#220).

### Mac App Store
- About links to the privacy policy (PRIVACY.md) below the source-code
  link, on every build, in all 26 languages; it asks before leaving the
  app like the other links. App Review guideline 5.1.1(i) asks for this
  link inside the app (#226).
- Find in Folder and Goto Anything work on a folder you chose, also
  after a restart (#229): the store build keeps a security-scoped
  bookmark for the folder. For a folder it may not read yet, Find in
  Folder opens the open panel at that folder and Goto Anything offers
  "Choose Folder…". Other builds are unchanged.
- Store listing in all 26 interface languages (#225): name, subtitle,
  description, keywords, promotional text and release notes in
  `store/mas/<App Store code>/` (English source, Finnish draft, 24
  machine translations, D24), checked for completeness and App Store
  Connect's length limits by `scripts/store/check_metadata.py` in CI.
  `scripts/screenshots/shoot.py --mas` takes 2880×1800 screenshots with
  the interface in any language (`--locale`, `--all-locales`). Privacy
  ("Data Not Collected"), age rating, category and URLs are written down
  in docs/APP_STORE.md.

### Performance
- Find and Replace All no longer copy the whole document: the text is
  searched in pieces of about 1 MB that end at line breaks (whole-text
  search is kept for patterns that can match a line break). Finding in a
  100 MB file peaks at 427 MiB instead of 627 MiB, at the same speed
  (#210).
- Typing in a large file no longer rescans the whole text for its line
  endings on every keystroke: per-keystroke work in a 50 MB file drops
  from about 29 ms to 4 ms (Apple M5), so typing keeps up with a 60 Hz
  display (#206).
- Large-file workloads are measured (#206): `scripts/bench/workloads.py`
  has the app itself open 10–300 MB files, index and filter a 1 GB log,
  count matches in a 100 MB file, type into and scroll a 50 MB file
  through its own UI code (`TEXT3_BENCH`), with peak memory per
  workload. Results in docs/PERFORMANCE.md ("Large files"); CI runs a
  smaller set on Linux, Windows and macOS against `bench/budgets.json`.
- Large-file workloads measured on Ubuntu 24.04 ARM64 in a UTM virtual
  machine too, with a per-system table in docs/PERFORMANCE.md; the VM
  setup is in docs/TESTING.md (#206).
- Large-file workloads measured on Windows 11 ARM64 in a UTM virtual
  machine (native build with an open-source toolchain); all within the
  budgets except opening 100 MB, which the VM's slow memory dominates
  (#206).

### Fixed
- Windows: Text³ now starts on computers without OpenGL 2.0 (virtual
  machines, remote desktops, missing graphics drivers). Before, it closed
  without a window.
- The default-apps offer and dialogs with buttons no longer show a large
  empty area below their buttons.
- Linux .deb: list the libraries the window system loads at run time
  (xkbcommon-x11, EGL, Wayland) as dependencies, so Text³ no longer stops
  at start on minimal installs (#211).

### Changed
- Settings › Appearance is one short page: a Theme drop-down (the Text³
  themes, the bundled themes and your own, each with a colour sample
  except Match system),
  the editor Font and Font size, moved there from Editor, and one preview
  that shows the chosen theme, font and size together. Arrow keys move
  through the open theme list, and the theme changes when you press
  Return or click. Explanations under a setting no longer widen the
  window in long translations.
- Markdown files open with the source and the preview side by side. A file larger than 64 KiB, or a pane too narrow for two readable columns, shows the source alone; a file that grows past the limit while you edit switches to the source. A view you pick for a tab in View › Markdown stays for that tab.
- Windows: the title bar is now set from the theme Text³ draws, also
  under "Match system". Starting Text³ with `TEXT3_DEBUG_TITLEBAR=1`
  writes a report of the title bar's state to `text3-titlebar.txt` in
  the temporary folder, to help find why it looks wrong on some PCs.
- Word wrap now works in documents of any size the editor opens; before,
  documents over 1 million characters were shown unwrapped. Typing
  re-flows only the lines it changes, and re-flowing a large document for
  a new window width happens in the background.
- README and website screenshots retaken from a Text³ build; they no
  longer show the old name. `scripts/screenshots/shoot.py` retakes them
  with an empty config and sample files (#205).

### Added
- About window links to GitHub Sponsors ("Sponsor Text³ on GitHub"; not in
  store builds); the README and the website footer link there too, and the
  repository shows GitHub's Sponsor button.
- Spell check on Windows, with the languages Windows itself offers for
  spelling. Add to Dictionary adds the word to your Windows dictionary
  as well. Nothing is downloaded or bundled.
- Release builds: a `v*` tag also builds the Mac App Store package,
  signs it and uploads it to App Store Connect; a manual run of the
  Package workflow only validates it with Apple. Submitting for review
  stays manual (#79).
- Page Up and Page Down move every caret one screen (one row less, so a
  row stays in view), keeping the column, and the view scrolls with the
  caret; wrapped rows count as rows and folded lines are skipped. Shift
  selects. On the first or last row they go to the document start or
  end (#209).
- Ctrl+Home and Ctrl+End (Cmd+Up and Cmd+Down, or Cmd+Home and Cmd+End,
  on macOS) go to the start and end of the document; Shift selects and
  several cursors become one (#215). With the Notepad++ shortcut preset
  on macOS, Cmd+Shift+Up/Down move lines, as Ctrl+Shift+Up/Down do in
  Notepad++; Cmd+Shift+Home/End still select to the document ends.
- Macros record both. A recorded Page Up/Down replays as the number of
  lines the caret crossed (`page-down 20` in the `macros` file).
- App Store build: files you opened come back after a restart inside the
  sandbox. Open Recent, session restore and hot exit keep access through
  security-scoped bookmarks (`bookmarks` in the config folder). Other
  builds are unchanged (#79).

## [0.2.2] — 2026-11-28

First release under the name Text³.

### Performance
- Speed and lightness are measured against other editors and shown on
  GitHub (#179): `scripts/bench/compare.py` (same method for every app:
  launch through Launch Services until the first window, memory after
  idle, app size), results in `bench/results/`, docs/PERFORMANCE.md and
  its charts generated by `scripts/bench/report.py`. Package builds fail
  when a download outgrows `bench/budgets.json`.

### Security
- macOS builds published from main and tags are signed with a Developer
  ID and notarized by Apple (#174, D28): Text³ opens without the
  Privacy & Security › Open Anyway step. Pull-request builds stay
  unsigned; the signing secrets are reachable only from main and tags.

### Added (in preparation)
- Mac App Store support build (#79, docs/APP_STORE.md): `store` build
  flavour (sandboxed, no update check, no default-app offer), entitlements
  and `scripts/package-mas.sh` for a signed store package. Not in the
  store yet: price and review submission are pending.

### Changed
- macOS: Show in Finder asks Finder directly (NSWorkspace) instead of
  starting `open -R`; it also works in the sandboxed App Store build (#79).

### Added
- Default apps (#164): on first start Text³ offers to become the app
  that opens plain text, Markdown, source code, data and (unticked) web
  files; later from Settings › General › Choose file types…, or
  `text3 --default-apps[=plain,markdown,code,data,web]`. macOS and Linux
  set it directly; on Windows Text³ registers itself and opens Settings ›
  Default apps for you to confirm, and the installer offers the same on
  its last page.
- Six popular coding fonts ship with Text³ (#176): JetBrains Mono, Fira
  Code, Cascadia Code, Source Code Pro, IBM Plex Mono and Inconsolata
  (SIL OFL). Settings › Editor › Font lists the fonts Notepad++ and
  Sublime Text users like most first, including Consolas and Menlo when
  installed. The fonts are separate files, loaded only when chosen.
- The Windows installer speaks all 26 interface languages (#169) and
  picks the Windows display language without asking when it is one of
  them. Its texts are Inno Setup's translations (kept in
  packaging/windows/languages); the task names are machine translations
  awaiting review, like the interface's.

### Changed
- Settings, session and macro files are now written with `text3-` headers
  instead of the earlier headers (#171); files from earlier versions are
  still read. A 0.2.1 or earlier build started afterwards ignores these
  files.

### Fixed
- Website: deploys no longer fail now and then with "No artifacts named
  github-pages" (#170).
- macOS: the downloaded Text³.app no longer reports "damaged and can't be
  opened" (#166). The bundle is now sealed with an ad-hoc signature, so
  macOS treats it as an unsigned app that can be allowed once in System
  Settings › Privacy & Security › Open Anyway.
- Windows installer: the wizard artwork is no longer drawn upside down
  (#167); the BMPs are now written bottom-up as Inno Setup expects. The
  Welcome and Finished pages show a full-height panel with the mascot
  above the wordmark, the inner pages the mascot's head, as in the NSIS
  installers of Notepad++.
- macOS disk image: the window now has the same artwork panel on the
  left, and on white the app, an arrow and the Applications folder at a
  size that fits the window. The license, README, changelog and
  third-party notices are inside the app (Contents/Resources) instead of
  scattered below the window.

### Changed
- The editor is now named **Text³** ("Text Cubed"; owner decision D27). The window
  title, About, menus (including the macOS app menu), installer, Linux
  desktop entry, website and all 26 interface languages use the new name
  and the approved lynx artwork; the About window shows the lockup on a
  white plate instead of the old tagline, and the AI disclosure is a plain
  sentence instead of a slogan. The command is `text3`, the crates are
  `text3-*`, release files are named `text3-<version>-…`, the Linux
  desktop id is `io.github.zanttux.text3` and the project lives at
  github.com/Zanttux/text3.

### Added
- Goto Anything (Edit › Go to Anything…, Cmd/Ctrl+P in both shortcut
  presets), like Sublime Text's: one popup that fuzzy-finds open tabs,
  recent files and the files of the project folder (the Find in Folder
  folder if one was chosen, otherwise the active file's folder). Enter
  opens the file (an open tab is switched to, not reopened);
  Cmd/Ctrl+Enter opens it in the next pane of a split view; Escape
  closes. `name:12` or `name:12:5` opens the file at that line and
  column. A leading `:` goes to a line of the current file, `@` lists
  its symbols (Markdown headings; functions, classes, types and modules
  in Rust, Python, JavaScript, TypeScript/TSX, Go, C, C++, Java, C#,
  Ruby, PHP, Lua, Bash and PowerShell, from the syntax tree) and `#`
  lists the lines containing the text. The folder is listed in the
  background each time the popup opens, up to 50,000 files, skipping
  hidden files and folders (`.git` too), `node_modules`, `target`,
  `build`, `dist`, `__pycache__` and `venv`, never following symbolic
  links; `.gitignore` is not read. The listing stops when the popup
  closes. Up to 500 matches are shown. Screen readers hear the field's
  name and each option with its folder or line, and which is selected.
- Character and word count in the status bar, like Windows Notepad and
  Notepad++: "Characters: 3,456 · Words: 600" for the document, or
  "Characters: 12 of 3,456 · Words: 3 of 600" for the selection (all
  selections summed with multiple cursors). Click it (or press Enter on
  it) for a summary of characters with and without spaces, words, lines
  and bytes in the file's encoding, for the selection and the document.
  Characters are grapheme clusters, the unit the caret moves by (an
  accented letter or an emoji family is one; line breaks are not counted);
  words follow Unicode word boundaries, with each CJK ideograph and
  hiragana character counted as a word. Counting runs in the background
  and never slows typing; files over 8 MB show "—" until the summary is
  opened. Numbers use the language's digit grouping. Settings › Editor ›
  "Show the character and word count in the status bar" (on by default)
  hides it; the log viewer does not show it. The item is a keyboard stop
  in the status bar with a full spoken label.
- Start-up measurement for developers: with `TEXT3_MEASURE_STARTUP=<file>`
  Text³ appends its start-up timings (window, first frame, first frame
  with the opened file) to the file, and with `TEXT3_MEASURE_EXIT=1`
  exits after that frame. `scripts/measure-startup.py` runs repeated
  cold-ish and warm launches with a scratch profile and reports median,
  p95 and memory; results in docs/BENCHMARKS.md.
- Hot exit: quitting (window close, Cmd+Q / Alt+F4, File › Quit, and
  system logout or shutdown where it reaches the app) no longer asks about
  each unsaved tab. Every unsaved tab's text is written to the recovery
  folder and waited for, the session records untitled tabs too (with
  their selection, pins and split layout), and at the next start
  untitled tabs come back untitled and unsaved, edited files come back
  with the edits on top and marked unsaved. If a file changed on disk in
  the meantime, the tab shows your text and the external-change dialog
  opens; nothing is overwritten without your choice. A file that is gone
  keeps its tab (name struck through, "Not found on disk"); saving
  creates it again. Encoding and line endings are kept. Settings ›
  General › "Remember unsaved changes on exit" (on by default) turns it
  off; closing a single tab still asks. A tab that cannot be kept (over
  the snapshot size limit, read-only or full recovery folder) is asked
  about as before, with the reason in the status bar. Recovery snapshots
  now record the disk state the edits were based on, so crash recovery
  also detects files changed since the crash. Several instances can share
  the recovery folder: a starting instance no longer restores (and later
  overwrites) the unsaved tabs of one that is still running.
- A "+" button right after the last tab opens a new untitled tab, the
  same command as File › New Tab (#151). Its tooltip shows the shortcut
  (for example "New Tab (⌘N)"); when the tabs overflow, it stays at the
  right end of the strip and the new tab scrolls into view. It is a
  named button for screen readers and the last keyboard stop of the tab
  strip, after the last tab's close button. Double-clicking the empty
  part of the strip after the tabs also opens a new tab. The strip now
  scrolls the active tab into view whenever it changes.
- Keyboard focus moves between the parts of the window in a fixed order:
  tab strip, find bar, outline, each pane in turn, folder search, status
  bar, and round again. F6 goes to the next part and Shift+F6 to the
  previous one (View → Focus Next Region / Focus Previous Region; both
  can be changed in Settings → Keyboard shortcuts). Tab and Shift+Tab
  follow the same order past the first or last item of a part instead
  of egui's creation order, which never reached the document from the
  tab strip and looped inside the first tab. In the text editor Tab
  still indents; use F6, Escape or Ctrl+Tab to leave it. Escape from the
  tab strip or the status bar returns to the document (after closing a
  status-bar menu, focus stays on its button).
- The status bar's encoding, line ending and indentation are buttons
  like the language: encoding offers Reopen with Encoding and Save with
  Encoding, line ending converts to LF or CRLF, indentation opens the
  Editor settings. Tab moves through them left to right.
- Mermaid state and class diagrams in the Markdown preview, drawn
  natively with the same layered layout as flowcharts (no JavaScript,
  web view or network). `stateDiagram`/`stateDiagram-v2`: states with
  descriptions and `state "Long name" as id`, labelled transitions,
  start and end (`[*]`, per composite), composite states nested up to
  three deep as titled frames, `<<choice>>` (diamond), `<<fork>>` and
  `<<join>>` (bars), notes `left of`/`right of` (also multi-line
  `end note`; drawn as note boxes joined by a dotted line, one layer
  before or after the state), concurrent regions split by `--` (dashed
  frames inside the composite) and `direction`. `classDiagram`: classes
  with attribute and method compartments (`class A { ... }`,
  `A : +member`, `class A["Label"]`), visibility markers as written,
  `$` static (underlined) and `*` abstract (italic) members, method
  return types, generics `List~T~` shown as `List<T>`, annotations such
  as `<<interface>>`, inheritance, composition, aggregation,
  association, dependency, realization and plain links (solid or
  dashed, ends on either side), cardinalities, labels, `namespace`
  frames, notes and `direction`. Styling lines (`classDef`, `style`,
  `cssClass`, `class`) are ignored and `click`, `link` and `callback`
  never run. Other syntax (lollipop interfaces, history states, ...)
  shows the source with the usual note; the flowchart size limits
  apply. Flowcharts also gain two layout fixes: a node that only feeds
  a later node now sits just before it instead of at the top, and a
  self-link's label is drawn beside its loop instead of over it.

### Changed
- Tabs are a tab list for screen readers ("Open files"): each tab is a
  tab named by its file (", unsaved changes" when dirty) with its
  selected state, followed by its close button, now named "Close tab".
  The tab and its close button are the strip's only Tab stops.
- The Settings sections (General, Editor, Appearance, Keyboard
  shortcuts) are a tab list instead of toggle buttons: the selected
  section is the one Tab stop, Up/Down (Left/Right, Home/End) move
  between sections, Tab goes on into the section, which is a named tab
  panel. Opening Settings puts focus on the selected section.
- A Markdown preview is focusable as a whole ("Markdown Preview"), so a
  pane showing only the preview has a keyboard stop.
- Accessibility of the newer views, for keyboard and screen-reader users.
  The CSV grid is a table for screen readers: every cell has its row,
  column and header name and its value, and the active cell follows the
  selection; the JSON, XML and YAML trees are trees whose items say what
  the row shows, their level and whether they are expanded. In both,
  Shift+F10 or the Menu key opens the selected item's menu next to it
  with the first entry focused, and Escape or a menu action brings focus
  back. Trees also take Right (expand, then first child) and Left
  (collapse, then parent). Split panes are named "Pane 1 of 2: file",
  the active one says so, and each pane's editor carries its pane in its
  name. Mermaid diagrams in the preview are images with a short summary
  ("Flowchart. Nodes: 7, links: 8.") and the diagram source as their
  description. Inline editors, the macro and Go to Line prompts and the
  shortcut search field have names; each Change and Reset button in the
  Keyboard shortcuts settings names its command, and Change says when it
  is waiting for a key. Status-bar messages, the Notepad++ import result
  and field errors are announced when they appear. The keyboard focus
  of the grid and trees is drawn as a ring on the selected cell or row.
  New strings in all 26 languages.

### Fixed
- With an editor font chosen (Settings › Editor › Font), every start read
  all system font files in full to find it (about 600 MB on macOS) and
  memory use rose to about 530 MB for several seconds. Font files are
  now only mapped while their names are read: about 110 MB.
- The first window appears 20–35 ms sooner on macOS: it no longer waits
  for the system font list (the "+" button's tooltip is formatted only
  when it shows), and the menu bar is built right after the first frame.
  Inside Text³.app the Dock keeps the bundle's sharper icon.
- Character-level highlighting in Compare no longer depends on machine load for short lines (a 20 ms time limit sometimes produced no highlight).
- Check for Updates works again: it asked GitHub for the "latest release", which leaves out pre-releases, and every release is one, so it always said there were no releases. It now reads the release list and takes the newest versioned release (skipping drafts and `nightly`).
- With the in-window menu (Windows, Linux), Shift+F6, Shift+F3
  (Notepad++ preset) and Ctrl+Shift+Tab ran the command of the same key
  without Shift; Tab and function-key shortcuts now match their
  modifiers exactly. On macOS,
  Ctrl+Shift+Tab no longer also moves focus as Shift+Tab would.
- In the CSV grid, Shift+Tab from the last cell moves left instead of
  leaving the grid, and the Tab that moves focus into the grid no longer
  also moves the selection.
- Tab past the last cell of the CSV grid (Shift+Tab before the first)
  leaves the grid instead of staying there, and skips the column resize
  handles. Cells and tree labels are no longer separate Tab stops.
- Keyboard focus returns to the document after a command run from the
  command palette (it was lost, so typing went nowhere until a click).
- Turning on the structured view, or moving to a pane that shows one,
  puts keyboard focus in the grid or tree.

### Security
- Checked against Notepad++'s published security advisories (#157; the
  comparison is in docs/RISKS.md). Two gaps fixed:
  - On Windows, `text3 --register`/`--unregister` (also run by the
    installer) started `reg.exe`, and Show in Explorer started
    `explorer.exe`, by bare name, so a program of that name in the folder
    of `text3.exe` (for example a portable copy in Downloads) ran
    instead. Both now run from the Windows system folder by full path;
    on macOS Show in Finder runs `/usr/bin/open`.
  - A Markdown link or image pointing at a network path (`\\host\share\…`,
    `//host/…`) made Windows connect to that host, sending the user's
    sign-in credentials, as soon as the preview showed the image or the
    link was clicked. Such links and images are now refused like
    `file:` links. A `file://host/…` URL from Finder is no longer read
    as a relative path.

## [0.2.1] — 2026-11-27

Patch release with data-safety fixes found by the disk-full drill and a
fresh review (failed in-place saves of hard-linked files, partial macro
backups, structured-view edits after Revert or Reopen with Encoding),
plus the features merged since 0.2.0. Unsigned pre-release builds.

### Added
- Mermaid flowcharts in the Markdown preview, drawn natively (no
  JavaScript, web view or network): `flowchart`/`graph` in all four
  directions, rectangle, rounded, stadium, diamond and circle nodes,
  solid, dotted, thick and invisible links with labels (`|text|` or
  `-- text -->`), chains, `&` groups, quoted labels, `<br>` line breaks
  and `%%` comments. Layered layout; cycles and self-links are drawn;
  diagrams shrink to fit the preview and use the theme colours.
  `style`, `classDef`, `class`, `linkStyle` and `click` lines are
  ignored, so diagram links never open. Other diagram types and
  unsupported syntax show the source with a short note, as do
  diagrams over the size limits (16 KB of text, 150 nodes, 300 links).
  (#136)
- Mermaid in the Markdown preview, round two (still native, no
  JavaScript, web view or network): flowchart subgraphs
  (`subgraph id [title]` … `end`, nested up to three deep) drawn as
  titled frames that never overlap other nodes or frames, links to and
  from a subgraph (drawn to its frame), `<-->`, `--o`, `--x`, `o--o`
  and `x--x` link ends, and hexagon, cylinder, parallelogram, trapezoid
  and double-circle nodes. `sequenceDiagram`: participants and actors
  with `as` aliases, `->`, `-->`, `->>`, `-->>`, `-x`, `--x`, `-)` and
  `--)` messages, self-messages, notes (left of, right of, over one or
  two participants), `autonumber`, activation bars (`activate`,
  `deactivate`, `+`/`-`) and `loop`, `alt`/`else`, `opt`, `par`/`and`,
  `critical`/`option`, `break` and `rect` frames (rect colours are
  ignored). Limits: 50 participants, 500 messages and notes, blocks
  nested 8 deep. Other sequence syntax (`box`, `create`, `link`, ...)
  shows the source with the usual note. `direction` inside a subgraph
  is accepted and ignored.

- Editing in the CSV/TSV grid: double-click a cell, or select it and
  press Enter or F2, to edit it inline. Enter commits, Escape cancels,
  Tab commits and edits the next cell; arrow keys move the selection and
  Delete clears a cell. Right-click a cell or row number for Insert Row
  Below and Delete Row. Each change is one undoable edit of the text
  that replaces only that field's characters: other fields, their
  quoting, line endings (CRLF, LF, CR) and a missing final newline stay
  byte for byte. A value is quoted only when it holds the delimiter, a
  quote or a line break, or when the field was already quoted; inner
  quotes are doubled. A cell past the end of a short row is added with
  delimiters. Editing is off for read-only files and while a quote is
  unterminated. Inserting or deleting columns is not offered.

- Editing in the JSON tree: double-click a key or a scalar value, or
  select it and press Enter or F2, to edit it inline (Enter commits,
  Escape cancels). Values are typed as JSON (`42`, `true`, `null`,
  `"text"`); in a string, text without quotes is taken as the string and
  escaped. A value that is not JSON, or a key another member of the
  object already has, shows an inline error and changes nothing.
  Right-click a node for Edit Value, Rename Key, Add After, Add Inside
  and Delete; Up and Down move the selection and Delete removes the
  selected node. Each change is one undoable edit that touches only that
  node's characters: deleting removes exactly one adjacent comma and the
  whitespace between, adding copies the siblings' line ending,
  indentation and colon spacing (inline into an empty `{}` or `[]`), and
  numbers, escapes and formatting elsewhere stay byte for byte. New
  members are named `key` (made unique) and the name field opens
  straight away. Editing is off for read-only files; documents the
  validator rejects show the error instead of a tree.

- Editing in the XML tree, with the same interactions as the JSON tree:
  double-click an element or attribute name, an attribute value or an
  element's text (or select it and press Enter or F2) to edit it inline;
  Enter commits, Escape cancels, Up and Down move the selection and
  Delete removes the selected element or attribute. Right-click for
  Edit Value / Edit Text, Rename, Add Attribute, Add Child, Add After
  and Delete. Each change is one undoable edit that touches only that
  node's characters: an attribute keeps its quote style (`&`, `<` and
  the quote are escaped), text is escaped (`&`, `<`, `>`) and stays
  CDATA when it was and can, renaming an element changes its start and
  end tag together, deleting an element on its own line removes that
  line, and new elements (`<element/>`, renamed straight away) copy the
  siblings' line ending and indentation. Entity and character
  references, comments, the declaration, CRLF and indentation elsewhere
  stay byte for byte. Names follow the XML Name rules (at most one
  colon); an invalid name, a duplicate attribute or a change that would
  make the document invalid XML shows an inline error and changes
  nothing. Entities are still never expanded. Editing is off for
  read-only files.

- Editing in the YAML tree, with the same interactions as the JSON and
  XML trees: double-click a key or a scalar value (or press Enter or F2)
  to edit it inline, Up/Down/Delete keys, and Edit Value, Rename Key,
  Add After, Add Inside and Delete on right-click. Each change is one
  undoable edit of only that node's characters: a value keeps its quote
  style; a string stays a string, so typing `no`, `yes`, `null`, `1.0`,
  `:x`, `#x` or text with leading spaces over one writes it
  double-quoted (no Norway problem), while text typed over a number,
  boolean or null is kept as written when it is one plain value.
  Deleting a block mapping entry or sequence item removes its lines
  (nested lines and a comment on its last line included); new entries
  (`key: null`, `- null`) go on a new line at the same indentation with
  the same line ending. Comments, blank lines, indentation and CRLF
  elsewhere stay byte for byte, and every edit is checked by parsing the
  result again: anything but the expected tree is refused. Flow
  collections (`[…]`, `{…}`), scalars with an anchor or tag, aliases,
  block scalars (`|`, `>`), complex keys and documents after the first
  are shown but read-only, with the reason on hover; deleting the only
  entry of a collection is disabled. Aliases are still never expanded.
  Editing is off for read-only files.

### Fixed
- Editing a CSV grid or a JSON, XML or YAML tree right after Revert or Reopen with Encoding no longer applies positions from the previous text (which could merge cells or corrupt the file): every document now has its own revisions, so views built from the old text are rebuilt.
- Saving a hard-linked file (saved in place on Linux and macOS) on a
  full disk no longer leaves the file truncated: the old contents and
  modification time are written back, the temporary backup is removed
  and the error says the disk is full. Only if that also fails does the
  backup stay, and the error then names it.
- Saving macros over a file from a newer version no longer leaves a
  half-written `macros.N.bak` when the disk fills up; the backup is
  written through a temporary file.

### Changed
- Typing in large HTML, Markdown, PHP and JavaScript files no longer
  highlights the whole file again: each embedded language (scripts and
  styles, Markdown's inline text and fenced code, the HTML around PHP)
  is kept as its own syntax tree, parsed again only where an edit
  reaches it, and only the changed lines are highlighted, with the same
  colours as before. One keystroke in 512 KB went from 272 ms to 15 ms
  (Markdown), 66 ms to 3 ms (HTML) and 112 ms to 6 ms (PHP). After a
  typing pause the background check keeps the faster incremental state
  when it finds nothing to correct.
- Fenced code blocks, HTML blocks and inline HTML in Markdown are
  highlighted as a whole; before, their punctuation and brackets were
  left out of the embedded language (`()` and `{}` in a Rust fence were
  uncoloured).
- Automated disk-full drill (`TEXT3_FULL_DIR`) for saves, recovery
  snapshots, settings, session and macros, run in CI on a tiny
  filesystem on Linux, macOS and Windows.

## [0.2.0] — 2026-11-26

Milestone M2 (tabs, sessions, recovery, search): crash and conflict tests
in place and no known silent data loss. Unsigned pre-release builds for
Windows, macOS and Linux (installers and portable archives); machine
translations accepted for now (D24). Changes since 0.1.0:

### Added
- Syntax highlighting for PHP, Lua, PowerShell and Markdown source (22
  languages in total). PHP files highlight the HTML, JavaScript and CSS
  around `<?php … ?>`; Markdown source colours headings, emphasis
  markers, links, inline code, front matter and fenced code blocks in
  their own language. Detected by extension (`.php`, `.phtml`, `.lua`,
  `.ps1`, `.psm1`, `.psd1`, `.md`…), by shebang (`php`, `lua`, `pwsh`)
  or a leading `<?php`; also selectable in the status-bar language menu
  and recognised as code-fence tags in the Markdown preview. Folding
  follows the syntax: Markdown heading sections, lists and code fences,
  Lua blocks (with `end` kept visible), PowerShell and PHP blocks.
- Split panes can be resized: drag the line between two panes (the
  pointer turns into a resize cursor). A pane keeps at least 120 points
  where the window allows it. Double-click a divider to share that row or
  column evenly again. Adding or closing a pane keeps the other panes'
  proportions.
- The split layout is saved with the session: direction, nesting, which
  file each pane shows, the focused pane and the pane sizes come back on
  the next launch. Panes whose file did not reopen (or that showed an
  untitled document) are left out. Session files from earlier versions
  load as before without a split, a damaged layout is ignored, and
  earlier versions read new session files and simply open the files
  unsplit.
- The split editor holds up to four panes. View › Split Right (Ctrl/Cmd+\,
  formerly Split Editor) adds a pane beside the focused one and the new
  Split Down adds one below it; the first split sets the direction and a
  split the other way stacks panes inside that column or row (one level of
  nesting). Close Pane closes the focused pane, and Focus Next Pane / Focus
  Previous Pane move between panes (no default shortcuts; assign them in
  Settings). Panes start out sharing the space evenly. Split Right no
  longer toggles the split off: use Close Pane. Saved shortcuts for Split
  Editor keep working.
- Settings › Keyboard shortcuts › Import from Notepad++… reads a Notepad++
  `shortcuts.xml` (on Windows `%AppData%\Notepad++\shortcuts.xml`) and
  applies its changed shortcuts for the commands Text³ has (file, edit,
  search, case, comment, zoom and fold commands) as your own overrides.
  Removed shortcuts are removed; macros, run and plugin commands, unknown
  commands and keys are skipped and counted. A command that held an
  imported shortcut gives it up, and the summary reports imported,
  skipped and remaining conflicts. Files over 1 MiB or malformed XML are
  rejected without changing anything; entities are never expanded.
- Saved keyboard macros: Tools → Save Macro… stores the last recorded
  macro under a name (a macro with the same name is replaced), and Play
  Saved Macro… / Delete Saved Macro… pick one from a filtered list, also
  from the command palette. Playing is one undo step. Macros are kept in
  `macros` next to the settings, in a small versioned text format; damaged
  or oversized entries are skipped, never crashing the editor.
- Split editor: each pane shows its tab as the single editor would —
  Markdown source, preview or both, and the JSON/XML/YAML tree or CSV
  grid when the structured view is on. Clicking a preview or tree focuses
  its pane; links and image permissions work from either pane.
- Tools → Format XML re-indents element-only content with the tab's
  indentation as one undo step. Text, mixed content, CDATA,
  `xml:space="preserve"`, comments, tags and attributes stay exactly as
  written, and line endings are kept; malformed XML is reported in the
  status bar and nothing changes.

### Changed
- Syntax highlighting is incremental while typing. The background
  worker keeps the syntax tree of recently highlighted documents,
  re-parses only what an edit touched and, for languages without
  embedded languages, highlights again only the changed lines. A
  one-character edit in a 1 MB Rust file now takes about 12 ms instead
  of 174 ms, in a 512 KB JSON file about 3 ms instead of 81 ms (release
  build, Apple M5). HTML, JavaScript, Markdown and PHP (embedded
  languages) still highlight the whole file, but folds reuse the tree.
  In broken or ambiguous code an incremental parse can differ from a
  fresh one, so after a 300 ms pause in typing the document is analysed
  once more from scratch and the colours and folds settle on that
  result.

### Fixed
- Notepad++ shortcut preset: Mod+D was both Duplicate Line and Select
  Next Occurrence; it is Duplicate Line only, as in Notepad++. A test now
  checks that no two commands share a shortcut in any preset (#121).
- Windows release builds show `--help`, `--version`, `--register`,
  `--unregister` and CLI usage errors in the parent console. Output may
  appear after the shell prompt (normal Windows behaviour); GUI launches
  still do not open a console window.
- Right-clicking the right half of the last selected glyph preserves the
  selection. Double-clicking punctuation or whitespace between words
  selects that run instead of a neighbouring word (#113, #114).
- Windows: "Open with Text³" from Explorer failed for every file
  ("Windows cannot access the specified device, path or file"): the
  registered command used a `\\?\` path. Run the installer again (or
  `text3 --register`) to replace the old entries (#115).
- Clicking × on a tab only activated it instead of closing the document
  (since drag-to-reorder was added) (#110).
- Selecting text with the mouse started one character after the pointer:
  a drag now starts where the button went down (#112).
- Double-click selects the word under the pointer (or the run of spaces
  or punctuation), and triple-click the whole line with its line break
  (#113).
- Right-click in the editor opens a menu with Cut, Copy, Paste and Select
  All. Right-clicking inside the selection keeps it; elsewhere the caret
  moves to the pointer first (#114).

### Added
- Syntax-aware folding: for highlighted languages, fold markers follow
  the Tree-sitter syntax tree (functions, blocks, classes, objects,
  arrays, elements, multi-line comments) instead of indentation, so
  irregularly indented code folds correctly; closing brackets and tags
  stay visible. Plain text, Markdown and very large files still fold by
  indentation.
- Keyboard rectangular selection with Ctrl+Alt+Shift+Arrow (Control+Option+Shift
  on macOS): tab-expanded logical columns, whole graphemes and clamped short
  lines; typing replaces every selected row. Shift+Alt+Arrow keeps line duplication.
- macOS: Text³ appears in Finder's Open With for text, code and data
  files, and files opened from Finder or the Dock open in a tab, at launch
  and while running (#78, ADR 0003).
- Windows: the icon is embedded in text3.exe, so Explorer, shortcuts and
  pinned taskbar items show it.

## [0.1.0] — 2026-11-26

First tagged pre-release: milestone M1 (core editing, files, search,
Markdown, data views, packaging). Unsigned builds for Windows, macOS and
Linux (installers and portable archives). Machine translations are
accepted for now (D24). Changes since the start of the project:

### Added
- Project website (English) on GitHub Pages:
  https://zanttux.github.io/text3/ (#86).
- Embedded languages are highlighted: JavaScript and CSS inside HTML
  `<script>`/`<style>`, and CSS/HTML in tagged JavaScript templates (#101).
- Language detection from the first line when the file name says nothing
  (shebangs for shell, Python, Node, Ruby; XML declaration; HTML
  doctype), and a status-bar menu to choose the language of a tab by
  hand (#100).
- Installers and portable builds: Windows per-user setup (no admin rights,
  Start menu, optional Open With), macOS `.dmg`, Linux `.deb`, and portable
  archives that keep settings and data next to the program (#98).
- Themes: Classic (Notepad++ style), Solarized Light/Dark, Dracula, Nord,
  Gruvbox Dark, One Dark and Tomorrow Night, plus your own `.theme` files;
  chosen in Settings › Appearance with colour swatches (#85).
- Settings › Editor › Font: choose any installed monospaced font, with a
  preview; built-in fonts remain the fallback for missing characters
  (#83).
- Application icon: Text³.app (macOS), window and taskbar icon on all
  platforms, and the Linux desktop entry installed by `--register` (#90).
- `text3 --register` / `--unregister`: add Text³ to "Open With" for the
  current user — a desktop entry on Linux, Explorer "Edit with Text³"
  and Open With on Windows (no administrator rights, fully reversible).
  macOS Finder integration is not available yet (#78).
- Automatic unsigned pre-releases: every change on main is published as
  the `nightly` pre-release for Linux, Windows and macOS (D23).
- Markdown preview: images outside the document's folder (such as
  `../assets/a.png`) can be shown after allowing their folder for the
  session; before, they were always blocked.
- Log viewer: UTF-16 logs (with or without a byte order mark), as written
  by many Windows programs, are indexed, shown and filtered correctly.
- Replace in Files: replace the matches of a folder search in all result
  files after a confirmation. Open files change in their tab (undoable);
  other files are saved, with their previous contents in local history.
- Log viewer: logs in legacy encodings (Windows-1252, Windows-1251,
  Shift_JIS, …) are detected and shown correctly instead of with
  replacement characters; the encoding is shown in the header.
- View › Outline: a side panel with the headings of a Markdown document;
  the current section is highlighted and a click jumps to the heading.
- Encoding suggestions for non-UTF-8 files larger than 16 MB (guessed from
  the start of the file).
- Tools › Play Macro Multiple Times…: replay the recorded macro up to
  10 000 times as one undo step.
- Edit › Skip to Next Occurrence (Cmd/Ctrl+Shift+D): replace the newest
  occurrence selection with the next one.
- Window › Move Tab Left/Right (Ctrl+Shift+Page Up/Down): reorder tabs
  from the keyboard.
- Command line: `text3 --diff LEFT RIGHT` opens two files side by side;
  `--version` and `--help`; unknown options are reported instead of being
  opened as files (`--` ends options).
- Tools › Compare with File…: compare the current document with any file.
- Comparison: "Ignore whitespace" option, so indentation and line-ending
  differences no longer hide the real changes.
- Markdown preview: fenced code blocks are coloured by language
  (` ```rust `, ` ```py `, …) using the same highlighting as the editor.
- Packaging script and workflow: unsigned archives for Linux, Windows and
  macOS (Text³.app) with license, notices and checksums. Nothing is
  published automatically.
- `.editorconfig` files set indentation (indent_style, indent_size,
  tab_width) per file; the status bar shows the indentation in use. Other
  EditorConfig properties are not applied yet.
- Tabs: Close Other Tabs and Close All Tabs (pinned tabs and tabs with
  unsaved changes stay open), Copy File Path, and Show in Finder /
  Explorer / File Manager, in the tab context menu and the File menu.
- Enter keeps the current line's indentation, and the bracket matching
  the one next to the cursor is outlined.
- Indent and outdent lines: Tab with a multi-line selection indents it,
  Shift+Tab outdents; also Edit > Indent/Outdent Lines (Cmd/Ctrl+] and
  [). Edit > Toggle Line Comment (Cmd/Ctrl+/) for languages with line
  comments (// or #), placed at the block's common indentation.
- File > Open Recent (Cmd/Ctrl+Shift+E, the last 20 files), Save All
  (Cmd/Ctrl+Option/Alt+S) and Revert to Saved (asks first when there are
  unsaved changes). Files dropped onto the window open in tabs.
- Log viewer: lines are coloured by level (errors, warnings, debug) and
  Go to Line (Cmd/Ctrl+L) jumps to a line, also when filtering.
- Tools > Validate XML and Validate YAML report whether the document is
  well-formed and put the cursor on the first error.
- About Text³ (app menu on macOS, Help menu elsewhere): version,
  license, how Text³ is made and where the source is.
- Release tooling: cargo-deny policy (deny.toml) and a third-party notices
  generator (scripts/third-party-notices.py), both run in CI.
- UTF-16 files without a byte order mark are recognised and opened
  directly (and saved without one). For other files that are not UTF-8,
  Reopen with Encoding suggests an encoding guessed from the contents.
  The status bar names UTF-16 with a BOM as "UTF-16 LE BOM" / "BE BOM".
- Split editor (View > Split Editor, Cmd/Ctrl+\): two tabs side by side.
  The pane you work in is the active one (marked with a line on top), so
  menus and shortcuts act on it.
- Comparisons highlight the changed characters within changed lines.
- Replace All first shows the lines it would change, before and after,
  and replaces only when confirmed.
- Syntax highlighting for C, C++, C#, Go, HTML, Java, Ruby, TypeScript,
  TSX and XML (18 languages in total).
- Saving to a full disk, a read-only disk or a location without write
  permission now explains what happened in plain words and that the file
  on disk is unchanged.
- Tools > Compare with Saved Version and Compare with Clipboard show the
  current document side by side with the file on disk or the clipboard
  text; changes can be copied into the document one at a time.
- Macros: Tools > Start or Stop Macro Recording (Cmd/Ctrl+Shift+R)
  records typing, deleting, cursor keys and editing commands; Play Macro
  (Cmd/Ctrl+Shift+M) replays them at the current cursor, and each run
  undoes in one step.
- Select Next Occurrence (Cmd/Ctrl+D): selects the word at the caret,
  then adds the next occurrence of the selection as another cursor.
- With word wrap on, Home and End (Cmd+Left/Right on macOS) go to the
  start and end of the display row.
- Structured view for XML and YAML (View > Structured View): a read-only
  tree of elements, attributes and text, or of mappings and sequences,
  with the error position for invalid files. Nothing is expanded or
  fetched: XML entities other than the predefined ones and YAML aliases
  are shown as written, so entity-expansion attacks do nothing.
- Go to Line (Cmd/Ctrl+L, accepts `line` or `line:column`) and, in
  Markdown, Go to Heading (Cmd/Ctrl+Shift+O) with a filterable list of
  headings. The command palette list now scrolls through every command.
- Word wrap: long lines wrap at word boundaries to the window width (on
  by default; View > Word Wrap or Settings to turn it off). Up/Down move
  by display row. Documents over 1 M characters are not wrapped yet.
- Multiple cursors from the UI: Option/Alt+click adds or removes a
  cursor, Option/Alt+drag makes a rectangular (column) selection, Edit >
  Add Cursor Above/Below (Cmd+Option+Up/Down on macOS, Ctrl+Alt+Up/Down
  elsewhere) adds one at the same column, and Esc returns to one cursor.
- Tabs can be reordered by dragging and pinned (right-click a tab, or
  Window > Pin Tab). Pinned tabs stay at the front, show a pin instead of
  a close button, and are remembered in the session.
- Log viewer for large and growing files: File > Open in Log Viewer, and
  files of 256 MB or more open there automatically. Read-only; lines are
  read from disk as they scroll into view. Filter lines by text or
  regular expression, and Follow to keep showing the end as the file
  grows (a file that shrinks is read again from the start). Reading and
  filtering run in the background and stop when the viewer closes.
- Local history: each save keeps a copy of the file on this computer (up
  to 50 versions per file, 30 days, files up to 10 MB). File > Local
  History lists them; open a version in a new tab or restore it as one
  undoable edit. It can be turned off in Settings and cleared with File >
  Clear Local History.
- Update check: Text³ > Check for Updates (File menu on Windows/Linux)
  asks GitHub for the latest release and links to its download page.
  Settings can turn on a daily check; it is off by default. Text³ never
  downloads or installs updates by itself.
- 24 more UI languages: Czech, Danish, Dutch, French, German, Greek,
  Hungarian, Indonesian, Italian, Japanese, Korean, Norwegian Bokmål,
  Polish, Portuguese (Brazil and Portugal), Romanian, Russian, Simplified
  and Traditional Chinese, Spanish, Swedish, Turkish, Ukrainian and
  Vietnamese. They are machine translations by Claude and await review by
  native speakers; corrections are welcome. The language picker in
  Settings lists every language by its own name.
- Cargo workspace at 0.0.1 with pinned toolchain and CI for Linux, Windows
  and macOS.
- `text3-core`: rope document, grouped transactions, undo/redo, revision
  counter, save-point tracking, line-ending detection.
- `text3-io`: strict UTF-8 / UTF-8 BOM / UTF-16 BOM decoding with
  byte-exact re-encoding; atomic save that preserves permissions and
  symlinks and refuses to overwrite files changed on disk.
- Multi-cursor selections and grapheme-aware insert, Backspace, Delete
  and arrow movement (combining marks, emoji sequences, flags, CRLF move
  and delete as one unit).
- `text3-i18n`: Fluent localization with en-US and draft fi-FI, locale
  negotiation and resource consistency tests.

- MPL-2.0 license, security policy with private reporting, CODEOWNERS,
  Dependabot.

- First editor window (egui): open from the command line or File > Open,
  typing with IME support, mouse and keyboard selection, multi-line
  undo/redo, cut/copy/paste, Save and Save As with native dialogs, prompts
  for unsaved changes on close/new/open, external-change and read-only
  confirmations, status bar with position, line ending and encoding,
  light and dark themes from the brand tokens.

- Native macOS menu bar (Text³, File, Edit, Window) with standard
  shortcuts; restyled in-window menus on Windows and Linux.
- Cut, Copy and Paste work (system clipboard was not enabled before).
- macOS app bundle script (`scripts/macos-bundle.sh`).
- Find in Folder (Cmd/Ctrl+Shift+F): search the text files under a
  folder with the same options as Find; results stream in, grouped by
  file, and a click opens the file with the match selected. Hidden and
  build folders, binary and non-UTF-8 files and files over 10 MB are
  skipped; folder links are not followed. Stop cancels at once.
- Keyboard shortcuts are configurable in Settings: pick a preset (the default
  or Notepad++) and change or reset any command's shortcut by pressing
  the new keys. A shortcut taken from another command is reported.
  Menus, the command palette and the native macOS menu follow the keymap.
- Code folding by indentation, for any file type: click the ▾/▸ marker
  next to the line number, or use View > Fold / Unfold / Unfold All.
  Folds stay on their lines while you edit above them and open when the
  caret moves into them.
- Screen readers: the editor exposes the caret's line as its text value,
  with the caret and selection, so VoiceOver can read where you are
  (verified through the macOS accessibility API).
- High contrast appearance (Settings): black and white with a yellow
  accent and stronger outlines.
- Markdown preview shows local images (PNG, JPEG, GIF, WebP) from the
  document's folder, decoded in the background with size and memory
  limits. Remote images are never fetched; images outside the folder are
  not shown; each case gets a short note.
- Legacy encodings: files that are not UTF-8/UTF-16 open an encoding
  picker with a live preview (Windows-125x, ISO-8859-2/15, KOI8-R,
  Shift_JIS, EUC-JP, GB18030, Big5, EUC-KR). A file opens only if the
  chosen encoding reproduces its bytes exactly. File > Reopen with
  Encoding and Save with Encoding convert explicitly; saving refuses
  characters the encoding cannot hold and selects the first one.
- Markdown preview links: web links open in the browser after a
  confirmation, links to local files open in a tab, `#anchors` scroll to
  the heading, and javascript:, data:, file: and unknown schemes are never
  opened. Hovering a link shows its target.
- Structured View for CSV, TSV and JSON files (View menu, palette),
  read-only so the source stays authoritative: a CSV grid with delimiter
  detection and override, quoted fields with line breaks, and a warning
  for unterminated quotes; a collapsible JSON tree that shows keys and
  values exactly as written.
- Compare two tabs side by side (Tools > Compare With…, also in the
  command palette): changed, added and removed lines marked with −/+ and
  colour, a change count, and per-change buttons to copy a change to the
  left or right as one undoable edit. Applying is refused if either
  document changed since the comparison was computed.
- Tools menu (also in the command palette), acting on the selection or
  the whole document as one undoable edit: Validate / Format / Minify
  JSON (keeps duplicate keys, number spellings and escapes exactly; errors
  show line and column and move the caret there), sort lines, sort
  descending, remove duplicate lines, trim trailing whitespace, upper and
  lower case, convert line endings to LF or CRLF.
- Markdown source, split and preview modes for .md files (View menu,
  command palette, Cmd/Ctrl+Shift+V for split). CommonMark and GFM:
  headings, emphasis, strikethrough, inline code, links, task lists,
  nested lists, tables with alignment, quotes, code blocks, front matter.
  The preview follows the caret. Raw HTML is shown as text and never
  run; links are not opened yet; images show their alt text; Mermaid
  blocks show their source.
- Command palette (Cmd/Ctrl+Shift+P): fuzzy search over every menu
  command with its shortcut; arrow keys, Enter and Esc.
- Settings window (Cmd+, on macOS, File > Settings elsewhere): font size,
  tab width, spaces for Tab, light/dark/system appearance, session
  restore, UI language. Saved immediately to a versioned settings file.
- Zoom In/Out/Actual Size (Cmd/Ctrl + "+", "-", "0"; Cmd/Ctrl+= also
  zooms in), new View menu.
- macOS menu shortcuts use logical keys, so punctuation shortcuts work on
  non-US keyboard layouts.
- Syntax highlighting with Tree-sitter for Rust, Python, JavaScript,
  JSON, TOML, YAML, CSS and shell scripts, chosen by file extension and
  shown in the status bar. Highlighting runs on a background thread and
  is skipped for files over 8 MB. All syntax colours meet WCAG AA
  contrast on the editor background.
- Session restore: open files and the active tab return on the next
  launch when Text³ starts without file arguments (`TEXT3_NO_SESSION=1`
  disables it until a setting exists).
- Find and replace: Cmd/Ctrl+F, Find Next/Previous (Cmd/Ctrl+G,
  Shift+Cmd/Ctrl+G, Enter/Shift+Enter), Replace (Cmd+Option+F on macOS,
  Ctrl+H elsewhere). Match case, whole word and regular expressions with
  `$1` capture references. All matches are highlighted with a count;
  Replace All is one undo step. Regular expressions run in linear time.
- Tabs: open several files (command line, File > Open with multi-select),
  New Tab, Close Tab (Cmd/Ctrl+W), Reopen Closed Tab (Cmd/Ctrl+Shift+T),
  Next/Previous Tab (Ctrl+Tab / Ctrl+Shift+Tab), middle-click to close,
  unsaved marker per tab. Opening a file that is already open switches to
  it. Quitting asks about each unsaved tab in turn. Every crash-recovery
  snapshot is restored as its own tab.
- Line operations: move line up/down (Option/Alt+Up/Down), duplicate
  (Option/Alt+Shift+Down), delete (Cmd/Ctrl+Shift+K), also in the Edit
  menu. They work on every selected line and keep the file's line endings.
- Up/Down keep the caret's column across shorter lines.
- Word movement and deletion: Option+Arrow / Option+Backspace on macOS,
  Ctrl+Arrow / Ctrl+Backspace / Ctrl+Delete elsewhere.
- Crash recovery: unsaved text is checkpointed within 2 seconds of an
  edit and restored on the next launch; checkpoints are deleted on save
  or when changes are discarded.

### Fixed
- Windows: the window flickered and lagged while being moved; Text³ now
  draws with OpenGL on Windows (`TEXT3_RENDERER=wgpu` restores the
  previous renderer) (#95).
- Windows: starting Text³ no longer opens an extra console window
  (release builds use the GUI subsystem).
- macOS: the menu bar showed the executable's file name when the program
  was started outside the app bundle, e.g. with `cargo run`. The
  executable now carries an embedded Info.plist with the app's name.
- Regular-expression find and replace split CRLF line endings: `.` and
  `$` treated the CR as part of the line, so e.g. replacing `.*$` or
  trailing spaces left a bare LF. Line breaks are now `\r\n`-aware.
- Replace in Files used the pattern as edited after the search, not the
  one that produced the shown results; it now uses the search's own.
- Saving a hard-linked file could overwrite an existing
  `.NAME.text3-backup` (possibly the only good copy after an earlier
  failed save); a free backup name is chosen now.
- Replace in Files reads each file once (history gets exactly the
  replaced version) and leaves non-UTF-8 files alone.
- UTF-16 files without a BOM that contain only ASCII text opened as UTF-8
  with invisible NUL characters, so typed text was saved in the wrong
  encoding. They now open as UTF-16.
- Saving a file with several hard links (macOS, Linux) replaced it with a
  new file, so the other names kept the old contents. Such files are now
  overwritten in place, after a backup copy of the old contents is
  written next to them (removed when the save succeeds).
- Fewer whole-document copies on the UI thread: syntax highlighting got a
  copy on every keystroke (even for files too large to highlight), the
  comparison copied both documents every frame, and Go to Heading parsed
  the document every frame while open.
- Crash-recovery checkpoints copied the whole document on the UI thread;
  the copy now happens on the writer thread (large files no longer pause
  every few seconds while edited).
- Typing in the find field of a large document froze the window while
  the whole text was copied and searched on every keystroke. Documents
  over 1 M characters are now searched in the background; a newer search
  cancels the older one.
- A large file opened from the menu, or dropped onto the window, could get
  a log viewer that did not refresh while reading (it was given a stale
  UI context).
- The status bar copied and scanned the whole document every frame to
  show its line ending; large files used several times more memory and
  CPU than needed (147 MB file: 1.43 GB → 571 MB).
- Opening a file with a very long line (such as a multi-megabyte minified
  JSON file) crashed Text³ when word wrap was off or the file was too
  large to wrap: the GPU vertex buffer exceeded its limit. Long lines are
  now laid out only around the visible columns.
- With the native macOS menu, Cmd+A, Cmd+Z and clipboard shortcuts in
  the find bar or other text fields now act on that field, not on the
  document.
- Esc now closes the find bar after searching with Enter.

### Changed
- Settings has sections (General, Editor, Appearance, Keyboard shortcuts)
  in a larger, resizable window; keyboard shortcuts get the whole page,
  grouped by menu, with a search field (#84).
- README describes what works today and shows screenshots from a real
  build.
- Repository renamed (now github.com/Zanttux/text3).
- Wordmark set in a single colour.
