# Changelog

All notable changes are listed here. Versions follow Semantic Versioning.

## [Unreleased]

## [0.2.7] — 2026-12-28

File operations in the folder sidebar, an optional Vim key mode, recipes, Git changes in the gutter, theme import and extension packages (data only).

Thank you to the people who contributed code to this release: @jay23606 (Jay, #988), @Diego-Trigo-Iglesias (Diego Trigo, #1007), @vashisht-k (Vashisht Kalbhile, #1034, #1035) and @NeonKern3l (NeonKernel, #1036).

### Security
- Markdown preview: three images are decoded at a time, and decoded images
  are kept within a memory limit. Images out of view are dropped first and
  decoded again when you scroll back.
- Saving: the temporary file with the new content can be read only by its
  owner until it gets the original file's permissions.

### Added
- Vim key mode: `/` and `?` search (the matches are highlighted as you type, Enter jumps, Esc cancels), `n` and `N` step through them and wrap around the document, and the `:` command line runs `:w`, `:q`, `:wq` (also `:x`), `:e` (with or without a path) and `:42` (go to line). `:q` asks about unsaved changes like Close Tab; unknown commands say so in the status bar.
- Folder sidebar: New File, New Folder, Rename and Move to Trash on the row
  menu (right-click or the Menu key), F2 to rename and Delete (Cmd+Backspace
  on macOS) to move to the Trash, and Rename File in the command palette.
  The name is edited in the row; a path from the project folder moves the
  item there. Nothing is replaced or deleted for good: a taken name is
  refused, files go to the system Trash or Recycle Bin (a folder asks
  first), and if the system cannot, the item stays and you are told.
  Open tabs follow a rename or move with their unsaved changes, and local
  history comes along.
- Optional Vim key mode: choose Vim under Settings › Keyboard shortcuts › Key mode, or toggle it with the Vim Key Mode command (off by default). The status bar shows NORMAL, INSERT or VISUAL with the pending keys, the caret is a block in Normal and Visual mode and a bar in Insert mode, screen readers announce mode changes, and the layer steps aside while an input method is composing.
- Recipes can remove empty lines with the new `lines.remove_empty` step.
  Thanks to @vashisht-k (#1034).
- Recipes can reverse the order of lines with the new `lines.reverse` step.
  Thanks to @NeonKern3l (#1036).
- README and website: screenshots of Text³ on Windows and Linux.
- Website: links to the wiki in the header and the footer.
- Settings › Appearance tells when the chosen theme of your own is hard to
  read, and names the weakest colour and its contrast.
- Import theme also takes the side bar, status bar, minimap, change mark,
  comparison and focus colours, and bold, italic and underlined tokens,
  from a VS Code or TextMate theme. A side bar or status bar colour that
  would make its text hard to read is left out, as is any other colour the
  import takes for panels.
- Extension packages, step 1: a folder in `extensions/` with a `package.toml`, `.language`, `.theme` and `.t3recipe.json` files adds syntax languages, themes and recipes, listed as "Name (package)". Data only, no code runs. Tools › Open Extensions Folder opens it; there is no cost at start when the folder is absent.
- Recipes: run a chain of Smart Actions from the command palette ("Recipe: Name") or Tools › Recipes. They work on each selection, or the whole document, in one undo step, with a preview for the whole document and large input, and a Cancel for long runs. Tools › Recipes › Open Recipes Folder opens the folder; the new Recipes wiki page explains the file format.
- Edit › Go To › Stage Change and Discard Change, also in the editor's
  right-click menu when the caret is in a changed line and in the command
  palette. Discard puts the committed lines back as one undoable edit and
  does not write the file; Stage writes only that change into the Git
  index, from the text in the editor, and does not touch the file. The
  status bar says what happened and why when it could not (no `git`, index
  locked, merge conflicts, file not UTF-8).
- Settings › Appearance › Import theme… converts a TextMate `.tmTheme` or a
  VS Code colour theme `.json` once into a normal `.theme` file in the themes
  folder. It never overwrites a file, and says how many colours it wrote and
  how many settings were not used.
- Tools › Convert: Base64 Encode and Decode, URL Encode and Decode, Convert
  Timestamp (UTC) and (Local), and Insert UUID. They work on every selection
  (the whole document when nothing is selected), in one undo step; if any
  selection cannot be converted nothing changes and the status bar says why.
- About says how Text³ is funded and links to GitHub Sponsors and to starring the project on GitHub (store builds show only the star link). After an update, never on a first install, one non-blocking "Support Text³" note appears once per new version; "Don't show this again" or Settings › General › Show the support note after updates turns it off. Nothing is sent until a link is clicked (#917).
- Linux: the .deb installs an AppStream metainfo file, so software centres can show Text³ with a description in all 26 interface languages, screenshots, links and release history (#378).
- In a file that is part of a Git repository, lines changed since the last commit are marked at the left edge of the gutter as you type: a solid bar for added lines, a striped bar for changed lines and a small red triangle where lines were deleted. Edit › Go To › Next Change and Previous Change move between them and say where you are, and Tools › Compare › Compare with Committed Version shows the file next to its committed version. Text³ reads the repository itself and never runs Git or anything a repository configures. Settings › Editor › “Mark changed lines in the gutter” turns the marks off.
- Downloads for more platforms: the Package workflow now also builds Windows Arm64, Linux Arm64 and an Intel Mac package (signed and notarized like the Apple silicon one) natively on GitHub's runners. README and website list all six; the three new ones are built and tested in CI but not yet tried by a person.

### Themes
- Syntax colours in theme files can add `bold`, `italic` and `underline`, as in `keyword = #569cd6 italic` or `comment = italic`. Italic and underline are drawn; `bold` is read but draws as regular text until the editor fonts get a bold face. Older files look the same (#936).
- A chosen user theme file is read again when you save it in Text³ or when
  the window regains focus after another editor changed it, so edits show
  without choosing the theme again. A bad edit keeps the current look and
  the status bar and Settings show the error and its line.
- Icon packs (#937): one text file of strokes (lines, polygons, curves, circles on the 16 px grid) in `icons/<pack>/pack.icons` redraws the toolbar and tab icons. Choose it in Settings › Appearance › Icons. The strokes follow the theme's colours and widths; an icon the pack lacks or gets wrong is drawn by the built-in one. Limits: 64 KB, 200 icons, 64 strokes per icon. Guide with every icon id and a small example: the wiki page "Make your own icon pack".
- Theme files can set optional colours for the sidebar (`sidebar`), toolbar (`toolbar`), status bar (`statusbar`), minimap (`minimap`, `minimap-view`), comparison lines (`diff-add`, `diff-remove`), change marks in the gutter (`git-new`, `git-modified`, `git-deleted`) and the keyboard focus ring (`focus`). Files without them look as before (#935).
- Theme files can set optional colours for tabs (`tab-active`, `tab-inactive`, `tab-hover`, `tab-accent`), the line-number column (`gutter`, `line-number-active`), the caret line (`current-line`), selected text (`selection`), find matches (`match`, `match-current`) and bracket pairs (`bracket-match`). Files without them look as before (#934).

### Changed
- Keyboard shortcuts page: how Indent Lines and Outdent Lines work on Mac
  keyboards where `[` and `]` need Option.
- Linux software centres show screenshots of Text³ on Linux.
- Zig, R and PowerShell are highlighted by the small built-in lexer instead
  of Tree-sitter grammars, which makes Text³ smaller to download. Colours
  cover keywords, strings (Zig `\\` lines, R raw strings, PowerShell
  here-strings), comments and numbers; folding follows braces. These three
  languages no longer list symbols in Go to Anything (`@name`).
- The website at text3.app has a new design: a white page with the Text³ window as its first picture, the measured editor comparison set large, screenshots of what the editor does, and a Download section with one card per system that links the release's files directly. It follows the system's light or dark appearance, works on phones and loads nothing from other sites.

### Fixed
- Floating windows (Settings, About, the support note, Set Up) stay centred when the main window is resized or restored right after opening, until you move them yourself.
- Stage Change no longer uses a repository's own Git settings or hooks.
- An `.editorconfig` file with very complicated patterns, or a very large
  one, no longer slows down opening a file.
- Selected text is readable on a find match in every theme: a selected
  match has one colour behind the text instead of two mixed ones, and the
  current match has a thicker outline. One Dark, Solarized Dark and
  Solarized Light have their own selection colour.
- Recipes leave the document untouched if the selection changes while a background recipe runs.
- Spanish: the menus, the Settings window and the messages they show now
  address you with "tú" and use the same word for the same thing.
  Thanks to @Diego-Trigo-Iglesias (#1007).
- A very slow trackpad scroll up from the end of the Markdown preview now moves it, also while a long document is still being laid out.
- A bookmark on a changed line is easier to see: its dot no longer touches
  the change mark beside it, also in the high-contrast themes.
- Text on a find match is easier to read in Solarized Light, Solarized Dark,
  Nord and Tomorrow Night (at least 4.5:1). Matches in Text³'s own light,
  dark and high-contrast themes get the thin outline too.
- Find matches are easy to see in every bundled theme: the match gets a
  1 px outline where its fill is under 3:1 against the background (Classic,
  Solarized, Dracula, Nord, Gruvbox Dark, Tomorrow Night). Text colours are
  unchanged. Thanks to @jay23606 (#988).
- One Dark: text on a find match is readable (4.6:1, was 2.9:1). The match
  also gets a 1 px outline so it stays easy to see. Other themes are
  unchanged.
- Update check and support note: pre-release versions now compare numerically per SemVer, so `nightly.10` is newer than `nightly.9` (#925).
- Notepad++ preset on macOS: Replace is Cmd+Option+F, no longer Cmd+H (the
  system's Hide), and Fold and Unfold are Cmd+Option+Shift+F and
  Cmd+Option+Shift+U, which work on Finnish, German and other layouts where
  `[` and `]` need Option.
- Compare with Committed Version now says "Could not start reading the committed version." if the background reader cannot start, instead of doing nothing.
- Settings › Appearance › Theme: after the list closes, Up and Down move to the next or previous control again instead of staying on Theme.
- View › Markdown checks the mode actually shown in distraction-free mode when a split pane other than the first was focused.
- A text file that was once larger than 256 KiB shows the Markdown preview beside it when it is made smaller and saved as Markdown.
- Settings › Appearance › Font size shows its unit in the interface language, for example “пт” in Russian and “磅” in Simplified Chinese, instead of always “pt”.
- The Markdown preview no longer moves its last line by a pixel while a wheel glides to the end of a long document that is still being laid out: at the end, the end now stays exactly at the bottom of the view.
- Linux: when GTK 3 is installed after Text³ was used without it, the first Ctrl+P prints and says once that Go to Anything is now Ctrl+T, as it does after an upgrade. Without GTK 3, a key you set for Print… no longer swallows the key press.
- On a Mac, trackpad gestures (pinch, swipe, rotate, smart zoom) now end the short pacing wait between frames at once, like typing, clicking and scrolling already did.
- On macOS, removing a command's shortcut, or recording a new shortcut in Settings › Keyboard shortcuts, now really frees the key in the menu bar: the menu no longer keeps showing and answering to the old shortcut.
- Website: in the speed bars, a result in seconds is no longer compared as if it were in milliseconds (Linux, Open a 10 MB file showed Text³'s 1.1 s bar almost empty next to 750 ms).
- The website moves to its own address, https://text3.app/; the old GitHub Pages address redirects there (#913).
- The editor comparison now lists the long-line, find-in-100-MB and idle-CPU rows as "not measured yet" until a measured run exists, instead of leaving them out.
- A test now guards that, without a GPU, a typed key redraws only a small part of the window; what a key and a Page Down still cost is recorded in docs/BENCHMARKS.md (#874).
- The weekly editor comparison on Linux and Windows runners runs in two groups, so it finishes within the job time limit, and leaves a patch with the results, shown apart from local machines' rows (#775).
- Tree-sitter 0.27.3: the syntax tests no longer tolerate JavaScript's and
  TSX's comment placement or JavaScript's `<!--` line after an edit, which
  this version no longer reproduces; any such difference now fails them.
- The PDF export test no longer compiles its macOS wait out on other
  systems, so CodeQL should be able to read the whole file.

### Performance
- Large Markdown files with a syntax error (such as a half-typed table):
  after a typing pause, colours are checked from near the error on, not
  from the start of the file again.
- Typing in a large Markdown file on macOS keeps about half as much extra
  memory as before (2 MiB file: about 4 MiB instead of 9).
- Binary size: the cost of each Tree-sitter grammar in the release binary is now measured (all grammars 26.4 of 42.5 MB; C# alone 7.3 MB), with the options for shrinking it written up as a proposal.
- The Text³ download is about 8.4 MB smaller: the C++, TypeScript, TSX, Ruby and PHP grammars' tables are stored compressed and unpacked the first time a file of that language is opened (0.5 to 1.6 ms). Other languages and plain text are not affected.
- The Text³ download is about 6.7 MB smaller: the C# grammar's tables are stored compressed and unpacked the first time a C# file is opened (about 2.5 ms). Other languages and plain text are not affected.
- Typing in a large Markdown file keeps less memory when the machine is busy: each key sends the
  window only the colours it changed, not a new copy of the whole
  document's colours and folds, and the highlighter reuses its buffers
  between keys instead of making new ones.
- Linux: Text³ keeps its window icon at 128 px instead of 256 px, which
  uses 192 KiB less memory and decodes faster at start-up. It looks the
  same.
- In every language except English, Text³ uses about 0.5 MiB less memory and starts about half a millisecond sooner: it no longer keeps a second copy of the user interface's text in English alongside the translation.
- Typing in a huge Markdown paragraph is fast: a key in one paragraph of 2 MiB is analysed in 13 ms instead of about 370 ms (15 ms instead of 1.4 s when the paragraph is a single line). Large lists and quote sections gain too (a 2 MiB numbered list in a quote: 2.5 ms instead of 129 ms). Colours far from the cursor are settled when typing pauses, as before (#760).
- Large files open faster: the content check made while a file is read (it tells later whether another program changed the file) takes less than half the time. In a headless test on an Apple M5, a 100 MB file is open in 63 ms instead of 114 ms (part of #312).

### Website
- The website shows light-theme screenshots (split editor, find and replace, Markdown, CSV and the top image) to visitors whose system uses a light colour scheme; dark scheme visitors keep the dark ones. Only one of the two is downloaded.

### Documentation
- The README lists for each platform whether the download is signed, in the same words as the website: macOS is signed and notarized, Windows and Linux are not signed (#372).
- README: five lines on why Text³ exists and where other editors currently win (Linux without a GPU, memory, plugins), linked to docs/PERFORMANCE.md.
- README, website and store screenshots are retaken from the 0.2.6 build with the current interface and the T³ icon in the Windows title bar; the Windows screenshot script finds the right window again.
- The website and README now say that the Microsoft Store and Mac App Store versions are support builds (same features, buying one supports development) and that the free download is always on GitHub.

### Internal
- The Microsoft Store listing texts (name, short description, description, what's new, features, search terms, copyright) now live in `store/msstore/<language>/` next to the screenshots, and `scripts/store/check_metadata.py` (already run in CI for the Mac App Store texts) checks them against the Partner Center limits (#410).
- The Markdown preview's end-anchor tests also run at 1.25, 1.5 and 2.0
  pixels per point, and with a half-point trackpad scroll up from the end.
- The start-up measurement (`TEXT3_MEASURE_STARTUP`) also shows where the
  time goes while the window and OpenGL are set up, on Windows and Linux.

## [0.2.6] — 2026-12-21

Mac App Store build without private macOS window APIs (rejected 0.2.5 build); see Fixed below.

### Fixed
- Removed an unused private macOS window-blur API that caused Apple to
  reject the Mac App Store build (#849).
- Typing in a Markdown paragraph of 2 MiB (alone or inside a block quote) no longer parses all of it at every key: the inline text is parsed and coloured in a window around the cursor, and the rest is settled when typing pauses. A key went from about 1.1 s to about 0.36 s there; the rest is the block grammar. A paragraph that is one single huge line is still parsed whole (#760).

### Internal
- docs/TEAM.md: optional local-only sccache setup for agent worktrees, with the rules that keep release and benchmark builds clean (#776). Not yet measured; sccache was not installed.
- shell.rs split into 20 more modules under shell/ (dialogs, tab bar, panes, dispatch, file operations and others); no behaviour change (part of #772).
- docs/BENCHMARKS.md: the macOS idle probe now records the measured answer. Text³ does not redraw while idle (flat CPU time, 0–1 wakeups per 3 s, main thread parked in the run loop); the changed bands are the window server's recomposite (#757, #835).
- The Windows editor-comparison script prints a line per step and skips unpacking a download it already unpacked, so a cached run no longer looks hung for minutes (#777).
- Editor comparison on macOS: the window server's second composite of an idle window (bytes off by 1 or 2) no longer counts as a change, and a key has settled when the window stops changing rather than when frames stop coming; the long-line workloads measure Text³ again (#835).
- Editor comparison on macOS: the focus check reads the app that is in front now. The helper never ran its main run loop, so it kept reporting the app that was in front at its first question and failed every key workload with "another window took the keyboard". A run that does lose the keyboard names the app that took it (#807, #833).
- Editor comparison: a run that loses the keyboard names the app in front, so a run disturbed by someone using the machine says so (#807).

## [0.2.5] — 2026-12-14

### Internal
- The locale build script finds locales/ from the checkout being built, not the one it was first compiled in (a shared target directory broke builds after a worktree was removed).
- The settings window and the status bar move out of shell.rs into shell/settings_ui.rs and shell/status_bar.rs; the source-scanning tests (file dialogs, wiki settings ids) now read shell/ too (part of #772).
- Test modules of shell.rs move to their own files under shell/ (part of #772).

### Security
- serde_json 1.0.154 → 1.0.157: fixes RUSTSEC-2026-0649 (RawValue from a map skipped JSON validation) and RUSTSEC-2026-0650 (deeply nested input could overflow the stack).
- Windows: the title bar report (`TEXT3_DEBUG_TITLEBAR=1`) is always written to a new file of its own in the temporary folder; a link placed at its name can no longer make Text³ overwrite or add to another file.

### Changed
- Typing in a large Markdown document uses less memory: after typing 20 characters in 2 MiB on macOS, 72–84 MiB instead of 106–108 MiB.
- Large Markdown documents: typing in a long block quote whose paragraphs are separated by `>` lines stays fast (about 5 ms a key instead of 0.23 s in a 2 MiB quote) and uses far less memory.
- Large Markdown documents: after a pause in typing inside a large code block or list, the final check of its colours goes over that block only, not the whole document (about 0.2 s instead of 3 s in a 2 MiB document).
- The editor comparison tool stops with an error when Text³ is missing, instead of skipping it. On macOS it takes the `Text³.app` bundle (or the `text3` binary inside it) and says which path it expects.
- Large Markdown documents: typing in a long block inside a quote or list is highlighted only around the edit, as elsewhere in a large document, and a document that is one long loose numbered list opens about three times faster.
- Linux: where OpenGL is drawn in software through Mesa with no graphics device at all (X11 without a DRM render node, such as Xvfb or a virtual machine without a virtual GPU), typing redraws only the changed parts of the window: a key costs about a sixth of the CPU time it did and appears sooner. Virtual machines with a 2D-only virtual GPU (virtio-gpu without virgl, VirtualBox or VMware with 3D off) and VNC/RDP servers keep drawing whole frames for now.

### Fixed
- The Markdown preview measures its blocks again only when its own window's fonts change, not when fonts are installed in another window (#816).
- The CI check for damage-limited frames makes sure the window is active before it types, and reruns a session whose setup failed, so a failed window activation no longer shows up as a pixel difference (#813).
- Nothing user-visible: a preview test no longer fails now and then on a busy machine.
- Spelling underlines no longer jump for a moment on every keystroke: the frame that shows the typed character draws them where the words now are.
- After a large Markdown file opens in Split, the preview finishes measuring its blocks for the scroll bar in fewer frames, so the window goes idle sooner.
- Large Markdown files with a very long list, table or quote: typing stays quick and memory low, as in the rest of the file; before, the whole file was then analysed with full syntax trees (about 180 MiB at 2 MiB).
- macOS: a key, click or scroll that comes while the window waits to draw the frame after an input is handled at once instead of up to one display refresh later.
- macOS: the download is about 0.7 MB smaller; the app icon catalog no longer holds the same 1024 px image twice. The icon looks the same.
- Typing in a large fenced code block of a large Markdown document no longer recolours the rest of the block at every key while a bracket or comment is open.
- Extend the editor-comparison harness with single-line JSON opening, typing and scrolling from the end, find activity in a 100 MB log, and 60-second idle CPU and macOS interrupt-wakeup accounting. Unsupported measurements are explicitly unavailable; no new performance results are claimed.
- The website's "What it does" section is an even grid of six cards, each with its own small visual, instead of tilted screenshots.
- Redesigned the website with a dark hero band, a tilted editor preview with a typing demo, a strip of measured numbers, bar charts of the editor comparison (full table kept under "All numbers"), alternating feature rows with screenshot crops, scroll-in reveals and system dark mode. All motion is CSS only and off under reduced motion.
- Website footer shows the ProductsBoost listing badge.
- Dependency update pull requests are grouped and come monthly instead of one per crate each week; security updates still arrive immediately.
- Developers can run quiet local CI checks with `scripts/check.sh` and install a quick pre-push hook to catch failures before pushing (#771).
- Typing in a large file no longer rescans the whole text for the status bar's line-ending style after every key.
- The status bar's character and word count changes in the same frame as the key you type; before, it followed a screen refresh or more later.
- The status bar's line and column change in the same frame as the character you type or the caret you move; before, they followed a screen refresh later.
- Large Markdown files with a broken construct (a table the parser cannot make sense of) no longer jump to ten times the memory while you type; colours near the error are checked again when typing pauses.
- New Text³ icon: a T³ mark on an ochre tile replaces the lynx everywhere, on the app icon on every system (Dock, taskbar, Start, app grid), the icon of files that open in Text³, the About window, the installer and disk image, the Microsoft Store package and the website. On macOS 26 the icon follows the dark, tinted and clear looks. About shows the logo without a white box in dark themes. On Windows, files show their new icon right after setup or `text3 --register`, without signing out.
- Typing a table into a large Markdown file no longer makes it take ten times the memory while a row is half typed (2 MiB: 17 instead of 200 MiB).

### Fixed
- Windows: in a Korean or Chinese interface, Japanese kana are drawn with the Japanese font instead of the interface font's small, widely spaced kana, on screen and in Markdown prints.
- Linux: a temporary copy of the recent-files list left behind when Text³ quit in the middle of updating it is removed the next time the list is written.
- Windows: Japanese, Korean and Chinese text beside another CJK interface is drawn in the weight that matches it (lighter Korean and Chinese beside Japanese, a heavier Japanese beside Korean and Chinese).
- Spelling underlines no longer jump for a moment on every keystroke: the frame that shows the typed character draws them where the words now are.

### Changed
- The editor area is drawn one layer lighter: the window is cleared with the editor's background colour instead of being painted over with it, which saves work on computers that draw without a graphics driver.
- Website footer: the ProductsBoost badge has space above it instead of touching the text line.
- Every command added to the toolbar now has its own theme-aware stroke icon instead of a text label. Translated tooltips, accessible names and keyboard shortcuts are preserved (#779).
- Move Tab Left and Move Tab Right use horizontal arrows with shafts, distinct from the previous/next-tab chevrons.
- Chinese, Japanese and Korean text no longer sits low beside Latin text on Linux (Noto Sans CJK), on screen and in Markdown prints; a Korean interface on macOS lines Hangul up the same way.
- Linux: bold text and headings in a printed Markdown preview are bold with a light interface font too.
- Korean beside Japanese text (and Chinese or Japanese in a Korean interface) is drawn the same size and on the same line as the interface's own CJK text, in the preview and on paper.
- Markdown preview and its print: Korean beside Japanese or Chinese text (and simplified Chinese in a Japanese interface) is drawn with a font that has it, in its own width, instead of as boxes or squeezed.
- Printing a Markdown preview: Chinese, Japanese and Korean text keeps its full width on paper, in code blocks and inline code too.

### Changed
- Printing a Markdown preview: a wrapped line in a code block continues slightly indented, so it no longer looks like a new line.
- Linux on Wayland: choosing Quit while a print or save dialog was opening is no longer lost if that dialog fails to open; Text³ quits as asked. Export as PDF no longer waits for the window to be registered for a dialog it does not show.
- Printing: a document now takes the same number of pages on macOS, Linux and Windows. With Fira Code, IBM Plex Mono or Inconsolata, Windows printed one page more or fewer than the other systems.
- Typing after an unclosed `(` in a large JavaScript file no longer keeps the colours from updating for many seconds per key.
- Typing inside a large `<script>` (HTML or PHP) or Markdown fenced code block no longer colours the whole block again at every key: an HTML file with 1 MiB of JavaScript takes about as long per key as the same JavaScript on its own.
- Code with a syntax error in a Markdown fence (or other embedded code) is coloured the same wherever it sits in the file, including in a large file analysed in chunks. Right after lines are added or removed above it, its colours may still differ until the editor's re-check when typing pauses.
- Microsoft Store version: File › Export as PDF… is back. It was hidden by a limit meant only for the Mac App Store version. Files named at start-up also open sooner there, as in the other Windows builds.
- Windows Print and Export as PDF: a family emoji such as 👨‍👩‍👧 is drawn joined and within its two columns, no longer spilling into the text after it.
- Windows Print and Export as PDF: Inconsolata prints in its regular face, not its narrow, extra-light one.
- Large Markdown files: heading sections inside block quotes fold again, and front matter whose first line is indented is recognised.
- Packages: the third-party license notices that come with Text³ give each license text once, with the components it applies to, instead of once per component. Text³ takes 3 MB less space on disk on every platform; all license texts are unchanged.
- Windows: the first window appears sooner. The keyboard tables are prepared while the graphics driver loads, instead of when the window is first shown.
- PowerShell, Diff and Tsx files no longer need a re-check after every typing pause; only after a syntax error does the editor check the colours once more.
- Large Markdown files (from 256 KiB) take far less memory and are quicker to type in: a 2 MiB file needs about 26 MiB for its colours instead of 215 MiB, and a keystroke is recoloured in about 7 ms instead of 69 ms.
- The tab strip's pin, padlock and + now use the same outlined line style as the toolbar's icons. In high contrast they are drawn with thicker lines.
- R files no longer need a re-check after typing pauses, and a colouring mistake in R (a function's name keeping its colour after the definition changed) is fixed.
- Less processor time while typing in large files: syntax colouring no longer re-checks the whole file after every short pause. Code whose colours cannot change is not re-checked at all, and large files are re-checked only after a longer pause. On Linux, memory freed by syntax colouring is given back to the system.
- Markdown preview: opening a document with code blocks no longer stalls while the code colours are prepared; that work runs in the background. A code block can show without colours for a moment the first time its language appears in a session; nothing moves when the colours arrive. Code colours are prepared once per session and shared by the editor and the preview.
- The status bar is lighter and easier to scan: flat text instead of a row of framed buttons, 24 px tall. Where you are (line and column, selections, character and word count) is on the left, what the file is (indentation, encoding, line endings, language) on the right, and Tab goes through it left to right. In a narrow window the message shortens first, then the count, the selection count and the indentation make room, then the update notice shortens, "Recording macro" shrinks to its red dot, and last the language and encoding names shorten, so the bar always stays on one line and nothing is cut off. In high contrast, hovering a status-bar item, the new-tab button or a tab's close button draws an outline instead of a grey fill, so the text stays readable.
- Windows: the window appears sooner. The graphics card's OpenGL driver now loads while Text³ reads its settings and opens files, instead of afterwards.
- Markdown files up to 256 KB now open with the text and the preview side by side (before: up to 64 KB). Larger files still open as text only, with the preview a menu choice away for documents up to 2 MB.
- Windows: at 175 % scale the title bar and taskbar, and at 250 % and 300 % the taskbar, show an app icon image drawn for that size instead of a stretched neighbour.
- Windows: the taskbar button of a running, unpinned window shows the icon frame drawn for its size instead of a larger one scaled down (full effect together with the clearer small icon sizes).
- Windows: Text³ now carries an application manifest, so system dialogs such as the print dialog and message boxes use the current Windows style, and the window icons are scaled down smoothly at display scales the icon file has no image for.
- Markdown preview: an edit that changes the height of a paragraph above the part you are reading, or of a paragraph whose first lines are above the top of the preview, no longer moves what you are reading.
- The Tab key follows the file's own indentation: in a Rust or Python
  file indented with four spaces the status bar shows "Spaces: 4" and Tab
  inserts four spaces, and Makefiles and Go files indented with tabs stay
  on tabs. Tab characters are still drawn at the tab width from Settings.
  Files without indentation use the settings as before; `.editorconfig`
  or the status bar's indentation choice overrides the file.
- Quitting no longer freezes the window while unsaved changes or the local history copy of a just-saved file are still being written to a slow disk. The window keeps responding, and if the wait takes more than a moment the status bar says what Text³ is waiting for. Text is read-only meanwhile. If only the local history copy is left, Quit again quits at once. When Text³ is quit from outside (macOS Dock, signing out, shutting down), its window disappears at once instead of hanging on screen.
- Large Markdown files take much less memory: syntax colouring no longer keeps a separate syntax tree for every paragraph, heading and list item between edits, and parses the one you edit again when needed. With a 2 MiB Markdown file open, Text³'s own allocated memory goes from about 319 to 215 MiB.
- Less memory with several large files open: syntax colouring keeps its full working data for the files on screen and the one opened or edited last, and for the others only up to about 1 MiB of text in all. Three 2 MiB Markdown files now take about a third of the memory they did. In a large file that was let go, the first edit's colours come after a fresh analysis (about 1 s for 2 MiB of Markdown), even while you keep typing.
- Windows: the Text³ icon on the program file, shortcuts, taskbar pins, the installer, File Explorer and the Microsoft Store app stays sharp at 125 % and 150 % display scale. It now has its own 20, 30, 36 and 40 px images, so Windows no longer shrinks a larger picture into noise on a 150 % taskbar.
- CI: the speed checks for typing, scrolling and Page Down also record how much processor time the editor's own work took per frame, next to the time it took, to tell a busy editor from a waiting one. Report only; no new limit.
- Find, Go to Line, Ctrl/Cmd+End and other jumps now land at once instead of scrolling there over a fraction of a second; the tab strip, lists and side panels jump at once too. Mouse wheel and trackpad scrolling stay smooth.
- Word completion in SQL and in user-defined languages that ignore case: keywords follow the case you type (in capitals after two or more capitals, in lower case after two or more lower-case letters, otherwise as the language spells them; a `.language` file's own capitalisation is kept), and a keyword is not offered again when the document already has the same word in another case.
- macOS: a key press reaches the screen about 20 % sooner on 60 Hz external displays, because the frame Text³ draws right after a key no longer replaces the key's own frame before it is shown.
- The performance page is regenerated from its script without losing text: the note on how the find workload is timed is now part of the generator, and CI checks that the published page matches it.
- Benchmark notes now say which renderer each Windows and Linux test-VM result used; the Windows test VM has OpenGL since 2026-12-02.
- Set Up window: the update explanation now uses the same layout code as Settings; no visible change.
- The Edit menu is shorter (17 entries): Go to Anything…, Go to Line…, Go to Heading… and Next/Previous Spelling Error are in a new **Edit › Go To** submenu (the Spelling submenu is gone), Toggle Line Comment is in **Edit › Lines**, and Multiple Cursors sits next to Select All. Every shortcut is unchanged.
- Keyboard focus now shows as one clear ring in the theme's accent colour around the whole control: check boxes with their labels, buttons, lists, tabs, fields and the Markdown preview look the same everywhere. The ring appears when you use the keyboard and goes away when you click; text fields show it whenever you type in them.
- A check box whose label wraps onto a second line keeps its box beside the first line.

### Fixed
- Export as PDF writes the new PDF to the disk before it takes the chosen name, so a power loss or crash right after an export can no longer leave an empty or cut-off PDF in place of the old one. If the PDF cannot be written to the disk, the old file stays as it was. The wait happens in the background, so a slow USB drive or network share does not freeze the window.
- Linux: when Text³ is quit from outside and still has unsaved changes or a local history copy to write, its window now disappears at once on X11 and Wayland, as on Windows and macOS, instead of staying frozen on screen until the writes finish.
- Linux: Print and Export as PDF use the editor font (Hack and the fonts that ship with Text³) instead of the system's monospaced font, and place characters exactly, so pages look and break as on screen and on macOS.
- macOS: printing in Inconsolata uses its regular face, not its narrowest, lightest one.
- Print and Export as PDF: an emoji such as ❤️, 👍🏽 or a family emoji now takes two columns, so it no longer overlaps the text after it.
- Linux on Wayland: the Print dialog and the Export as PDF save dialog belong to the Text³ window (on GNOME and other compositors with xdg-foreign), as they already did on X11.

### Changed
- Linux: after a print dialog, an export or the Export as PDF dialog closes, Text³ gives back the memory GTK freed (about 1.2 MB of the 6.4 MB of private memory GTK keeps after the first print).
- Linux and macOS: pressing Ctrl+C in the terminal Text³ was started from no longer ends it on the spot. Text³ hides its window and keeps unsaved changes for the next start, as when you quit it. Press Ctrl+C again to end it at once.
- Export as PDF never puts the new PDF over a file that was created under the chosen name while the PDF was being written: the new PDF is kept beside it, and the status bar says so. A PDF that cannot be saved as a new file no longer leaves a hidden partial file behind, and a file made read-only during the export is not replaced.
- Linux and macOS: when Text³ is ended by the system or another program (for example when a session ends, a service manager stops it, or its terminal is closed), it no longer quits on the spot. It first hides its window, then keeps unsaved changes for the next start, as when you quit it yourself. A second such request still ends it at once.
- Windows: Export as PDF of a very large document (100 MB of text, about 25,000 pages) no longer fails, and large exports take a third of the time.
- Typing in a very long wrapped line where every key moves all the rows after it (minified JSON, a repeated sentence) stays fast: the rows past the view are wrapped over the next few frames instead of at once.
- Word wrap measures an emoji such as ❤️, 👍🏽, a family emoji, a flag or a keycap as two columns, as it is drawn, and never splits one between rows.
- The status bar's Col counts characters as you see them: an emoji sequence or a letter with an accent is one column. Go to Line with a column, and the line and column named by Validate JSON, XML or YAML, count the same way.
- Typing in a very long wrapped line (megabytes on one line) no longer waits for the whole line to be wrapped again: about 1 ms a key instead of about 30 ms for a 10 MB line.
- Automake `Makefile.am` and configure `Makefile.in` files are indented with tabs, like other Makefiles.
- Convert Indentation to Spaces keeps a tab where it is drawn instead of shrinking it to the indentation width.
- Convert Indentation to Tabs now also regroups lines that already start with tabs when the indentation width and the width tabs are drawn at differ: with 2-space indentation and tabs drawn 8 wide, a line starting with one tab gets 4 tabs, one per indentation level.
- View › Fold measures tabs at the width they are drawn, like the fold markers beside the lines.
- Undo or Redo of Convert Indentation updates the indentation shown in the status bar and used by the Tab key.
- Export as PDF over a file reached through a symbolic link replaces the real file and keeps the link (it failed on macOS). On Windows a new PDF is never lost when the old one could not be replaced, and an unfinished one stays hidden until it can be removed.
- Unsaved changes made just before opening Save As, Open or another file or folder dialog are now kept for recovery at once, so they come back even if the app crashes, the user signs out or the system restarts while the dialog is open.
- macOS: Text³ no longer quits with "Unknown option" when started with the system's language-testing options, such as `open -n Text³.app --args -AppleLanguages "(fi)"`. That option now also shows Text³ in the chosen language for that run, without changing the language setting.
- After changing the spelling language, right-clicking a misspelled word
  shows suggestions in the new language instead of the old one's.
- While syntax colours or the status bar's character and word counts are being worked out, the window no longer redraws itself about 60 times a second; it redraws once when the result is ready. A file whose highlighting fails now shows as plain text instead of keeping the window busy, and colours corrected after a pause in typing appear without pressing a key.
- Windows: signing out, restarting or shutting down no longer loses the last unsaved edits. Text³ now keeps them for the next start, as when you quit, and the shutdown screen says so while it does (a few seconds at most). When the installer closes Text³ for an update, unsaved changes are kept the same way (with “Remember unsaved changes on exit” off, Text³ asks about them first).
- Windows: the title bar shows Text³'s small icon images at the size for the display scale, instead of the large icon shrunk, and the window's icons follow it to a monitor with another scale.
- Markdown preview: a preview scrolled to the end stays at the end when the window or pane gets shorter, taller or narrower, instead of cutting off the last paragraph below the view.
- A very long line (several megabytes on one line) in a .txt or other spell-checked non-Markdown file no longer makes every frame slow and keeps the processor busy: on such lines only the words on screen are checked, and they are underlined at once also after a jump such as End.
- After choosing another language from the language menu, a file could keep the old language's colours and folds until the next key press; it now always takes the new language's. A tab no longer turns plain or opens its folds for a moment while it is highlighted again.
- Saving an edited `.language` file now recolours open files in that language at once, without a key press or a click.
- After Save As gives a file another language (an untitled tab saved as `.rs`, a `.rs` file saved as `.pas`), its colours and the keywords word completion suggests follow the new language at once instead of after the next edit.
- The status bar's language menu opens with the tab's current language in view, also when it is far down the list.
- Settings › Keyboard shortcuts now scrolls like the other pages. The scroll handle shows while the list is longer than the window, the last row comes fully into view, and the Change buttons line up with the right edge of the search field and the rows. In a narrow window, Reset goes under Change and long shortcuts wrap after "+", so command names keep whole words and the table never scrolls sideways.
- Markdown preview: task list boxes keep a sharp edge at larger text sizes, sit centred on their item's first line also when that line is taller than plain text (for example with inline code), and an empty task item is read out by screen readers as an empty task.
- Settings › Editor › Spelling language lists the dictionaries by language name, in that language like the interface language list ("Suomi", "Deutsch"), with the region only where two share a language ("English (United States)", "English (United Kingdom)"), instead of codes such as en_US. The combo box is announced as "Spelling language".
- Buttons, text fields and check boxes have clearly visible edges in every bundled theme (Classic, Solarized, Dracula, Nord, Gruvbox, One Dark, Tomorrow Night); their outlines were too faint to see. Separators and panel edges keep their soft colour.
- A theme of your own without a `control` colour now gets readable button and field edges, made from its `border` colour, instead of copying a faint border.
- Markdown preview: task list boxes look like the check boxes in Settings, at a size that follows the text size, centred on the first line of their item in every language and theme. Screen readers read each one as a read-only check box named by its item, checked or not.
- Windows: with monitors at different display scales, a second Text³ window opens 24 points down and right of the first on the monitor it was on, not twice or half as far.
- Settings stays inside a narrow main window: in a window narrower than Settings' usual width, Settings now fits within it instead of running past its edges. The section list, the page and the shortcut table give way, long names wrap or are shortened with "…" (the whole name shows on hover), and a page that still does not fit scrolls.
- Windows: switching between the light and dark theme no longer makes Text³ act as if the window lost and regained focus, which could drop a held key or modifier.
- Windows: a second Text³ window opens 24 points down and right of the first at any display scale (at 150 % it moved only two thirds of that), and a window on a very wide multi-monitor desktop (three or more 5K or 6K monitors) comes back at its place instead of the default one.
- In high contrast, check marks and the scroll handle are drawn in the theme's text colour, fully opaque, instead of gray.

### Performance
- Markdown preview: typing in a large document costs less per frame again. The preview's block positions are moved by the edit instead of being made again for every block.
- Markdown preview: an edit in a large document shows in the preview much sooner. Only the blocks around the edit are parsed again, not the whole document.
- Typing in a very large fenced code block in a large Markdown file (a whole script or log pasted in a fence) is fast again: only the code around the cursor is analysed again, not the whole block and document.
- Typing in very large files (over 256 KiB) no longer colours the whole surrounding block again after keys that change its structure, such as a bracket or a quote inside one huge function. Only the part around the cursor is coloured at once, and the rest catches up when typing pauses. In a 1 MiB JavaScript function a key took 35–46 ms instead of 55–113 ms (median).
- macOS: an idle Text³ window in front now gives back one of the two image buffers it is drawn into: 4 seconds after start-up, and later after 30 seconds with nothing drawn. That is about 10 MiB less memory for a window of the default size on a Retina display (footprint after start about 54 → 44 MiB) and up to about 56 MiB for a full-screen window on a 5K display. Nothing on screen changes. A key pressed within a fraction of a second after the buffer is given back reaches the screen about 2 ms later (median); keys later than that are not slower.
- Linux: slightly less memory after start-up (0.4–0.8 MiB): Text³ gives back to the system the memory start-up used and freed.
- Opening a very large file finishes its work sooner: Word Wrap lays out the rows of a file over 8 MB on several processor cores at once, and the line-ending style shown in the status bar is found while the file is read instead of in the first frame. In the Windows test virtual machine (4 cores) the rows of a 100 MB file are ready in 30 instead of 46 ms and the first frame is laid out in 12 instead of 19 ms; on an Apple M5 the rows take 5 instead of 15 ms.
- macOS: keys reach the editor about 3 ms sooner. Typing and moving around no longer wait while macOS searches the menus for a shortcut on every key press; keys with ⌘ or ⌃, function keys and keys you have given your own shortcut still go to the menus as before. Page Down on a 120 Hz built-in display now shows on screen in 10.0 ms instead of 14.2 ms (median).
- CI: a syntax test about closing a tab during highlighting no longer fails now and then on a slow machine.
- Large files with word wrap are ready sooner: wrapping a 100 MB file of short lines takes about a seventh of the time it did, the lines in view are wrapped at once, and the caret and the text in view stay in place when the rest of the file's wrapping arrives (also after Go to line or Page Down while it is still being wrapped, and when the window is resized).
- Typing in a Markdown file with one huge line (a few megabytes without a line break) no longer stalls each keystroke while spell check looks for code and links in it, and Next or Previous Spelling Error on a line of a hundred megabytes answers within a third of a second instead of freezing the window for seconds. When a search runs out of time it now says it is still looking (instead of “No spelling errors”), and pressing the shortcut again continues from where it stopped.
- macOS: while you work in another app, or the window is minimized or covered, Text³ gives back one of the two image buffers its window is drawn into: about 10 MiB for a window of the default size on a Retina display (memory footprint about 69 → 59 MiB), up to about 56 MiB for a full-screen window on a 5K display. Nothing on screen changes, and typing is as fast as before.
- Opening a large file at start-up is faster: the file loads while the window is being made, and its change-detection check runs beside the reading instead of after it. In the Windows test virtual machine a 100 MB file's window appears in 195 ms instead of 326 ms, and a large file opened from a running window shows about a third sooner.
- Typing near the end of a large Markdown file no longer stalls: each keystroke took about 35 ms at 1 MiB and 275 ms at 10 MiB, now under 2 ms. The first Ctrl/Cmd+End or Go to Line far down such a file no longer freezes a frame for 30 to 280 ms; spelling underlines there appear a few frames later instead, and underlines already shown stay in place while that happens.
- The Markdown preview of a large document no longer stalls when you jump to a heading (outline, Find, moving the caret in split view, a `#heading` link), press Ctrl/Cmd+End or resize the window with the view at the end: at 2 MiB these frames took 260 to 390 ms and now take under 4 ms. Its first frame no longer waits for the document to be read (65 ms at 2 MiB, now 17 ms as for a small document).
- The themes folder is no longer read before the first window appears: only the chosen theme's own file is read at start, and the full list loads in the background when Settings › Appearance opens.
- CI: the Markdown preview's repaint test no longer fails now and then on a slow machine; it waits for the background parse to finish, plus one stricter check.
- CI: the spelling check's tests no longer fail now and then on a busy machine; what they check is unchanged.
- With a screen reader on, a large Markdown preview responds to pointer moves, scrolling and typing in up to about half the time (documents with many headings).
- CI: the memory limit of the code-typing speed check is lower, and Linux and Windows get their own limits, so a memory regression shows up sooner.
- Smaller downloads: the macOS disk image is about a third smaller (LZMA compression), and the Linux package and portable archive are smaller too (xz compression). The Linux portable download is now a `.tar.xz` file; unpack it with `tar xf` as before. The Linux package is compressed with xz instead of zstd, so it also installs with older dpkg versions such as Debian 11's. The program itself is 0.7 MB smaller: its translations are stored compressed.
- Page Down and moving the pointer in a large file cost the editor less work per frame: each line on screen is looked up in the document once instead of six times.
- CI: the large-file speed check no longer fails at random on a slow shared runner. The first launch of a new build is a warm-up that is not counted, and a result near or over its limit is measured four more times before the check decides; every limit stays as it was.
- With a screen reader on, scrolling, resizing and typing in a large Markdown preview are several times faster: the text out of view is read out in passages of a few paragraphs, each heading still on its own, and that text is prepared in the background after an edit.
- Typing in a large Markdown document with the preview or the outline open no longer waits for them: the document is parsed in the background and they catch up a moment later. A keystroke in a 2 MiB document took about 62 ms and now takes about 1 ms.
- The Markdown preview lays out only what is on screen, so scrolling and moving the pointer over the preview of a large document stay fast: a frame with a 2 MiB document took about 165 ms and now takes under 1 ms.

### Packaging
- The Windows icon check (`scripts/check-windows-icon.py`) rejects malformed executables quickly and with a clear message, and reports a problem with the shared icon file once.
- `scripts/macos-bundle.sh` stops at once with a clear message when `cargo` is not on PATH, and the Mac App Store package script no longer hides a failed installer signature check.

### Added
- Customize the toolbar with icons, text or both, small or large icons, and a different built-in icon for each command. Use the toolbar context menu or Settings › Toolbar; appearance choices are remembered and the default look stays unchanged (#780).
- Every nightly and tagged release download carries a GitHub/Sigstore build attestation, including Windows and Linux packages, portable archives, macOS packages, SBOMs and checksums. Verify a file with `gh attestation verify <file> -R Zanttux/text3` (#781).
- Windows: a Markdown document prints and exports as its rendered preview. The print dialog, its classic fallback and the Export as PDF dialog offer "Markdown: Source / Preview", starting on what the tab shows.
- Linux: a Markdown document prints and exports as its rendered preview. The print dialog's Text³ tab and the Export as PDF dialog offer "Markdown: Source / Preview", starting on what the tab shows.
- Linux: files you open or save in Text³ appear in the desktop's recent files (Files › Recent and the Recent list of file dialogs), unless File History is off.
- Windows: the Jump List of Text³ (right-click it on the taskbar or in Start) lists the files you opened or saved lately under Recent.
- macOS: right-clicking Text³ in the Dock lists the files you opened or saved lately; choosing one opens it.
- Print and Export as PDF on macOS: a Markdown file can print its formatted preview. The print dialog and the Export as PDF dialog have a **Markdown: Source / Preview** choice, which starts on what the tab shows. The printed preview is black on white, code blocks wrap, links print their address, wide tables are drawn smaller, headings never end a page and tables repeat their header row on each page. Windows and Linux print the source for now.

### Changed
- The status message while a long document is prepared for printing no longer ends in "…".
- Linux: File › Print… and File › Export as PDF… through the system's GTK print dialog and file chooser, with Line numbers, Syntax colors and Header and footer, and Selection when text is selected. Ctrl+P prints, and Go to Anything moves to Ctrl+T, as on Windows. This needs GTK 3, which most desktops have; without it the commands are not shown and Ctrl+P stays Go to Anything.
- A toolbar: one row of buttons above the tabs for New Tab, Open, Save, Print (where Text³ prints), Undo, Redo, Find, Replace, Word Wrap and Markdown Source and Preview. It is hidden until you turn it on with **View › Show › Toolbar** or in **Settings › Toolbar**. Any command can go on it: add, remove and reorder buttons and separators in Settings › Toolbar (Add Command… picks from the command palette), or reset it to the default. Buttons show the command's state and shortcut, the ones that do not fit go into a ⋯ menu, a click leaves the typing focus in the document, and F6 and the arrow keys reach it from the keyboard.

### Changed
- The View menu is shorter (15 entries): Toolbar, Folder Sidebar, Outline and Minimap are in a new **View › Show** submenu, and Focus Next/Previous Region moved into **View › Panes**. Every shortcut is unchanged.
- Settings › Appearance › Show arrows to scroll the tabs (off by default). When the tabs don't all fit, ‹ and › at the left of the tab row scroll it by one tab; hold one to keep scrolling. They do not switch tabs, each is dimmed at its end, and screen readers and voice control find them by name.
- File › Export as PDF… (macOS and Windows) saves the document as a PDF through the system's save dialog, with the same options as printing: line numbers, syntax colors, header and footer, and, with text selected, “Selection only”. The PDF has real, selectable text and the file name as its title. An existing file is replaced only after the save dialog asks, and only once the new PDF is complete.
- File › Print… on Windows (Ctrl+P) opens the Windows print dialog with a live preview: the text wraps at the page width in the editor font at 10 pt on white paper, with line numbers, syntax colors, and a header (file name, date) and footer (page N of M). Three options in the dialog turn them off and are remembered; with text selected, "Text to print" can print just the selection, with its line numbers. Choose "Microsoft Print to PDF" there to save a PDF.

### Changed
- Windows: Ctrl+P now prints, as in Notepad and Notepad++; Go to Anything moves to Ctrl+T. People who upgrade see a one-time note the first time they press Ctrl+P. Linux keeps Ctrl+P for Go to Anything until it can print.
- File › Print… on macOS (Cmd+P) prints through the system print panel: the text wraps at the page width in the editor font at 10 pt on white paper, with line numbers, syntax colors and a header (file name, date) and footer (page N of M). Three check boxes in the panel turn them off and are remembered; "Selection only" prints just the selection with its line numbers. Windows and Linux follow.

### Changed
- macOS: Cmd+P now prints, as in other Mac apps; Go to Anything moves to Cmd+T. People who upgrade see a one-time note the first time they press Cmd+P. Windows and Linux keep Ctrl+P for Go to Anything until they can print.
- **Tools › Choose Syntax Language…** (also in the command palette): a list to filter by typing, opened on the tab's current choice, with Detect automatically, Plain Text and every bundled and user language, the same list as the status bar's language menu. The Detect automatically row shows what detection gives.
- Problems in your own `.theme` files are explained in your language under **Open Themes Folder** in Settings › Appearance, with the file and line, also for unknown keys, files that are not UTF-8 and files past the first 100.
- Word completion suggests the keywords, types, constants and functions of user-defined languages (`.language` files), and picks up their new words when the language is read again.
- Your own syntax highlighting: put a small `.language` file in the new `languages` folder next to `themes` and Text³ colours that language's keywords, types, constants, functions, strings, comments and numbers, folds its blocks and uses its line comment for Toggle Line Comment. Your file names and extensions win over the built-in ones (for example `.m` as MATLAB instead of Objective-C). Save the file from Text³ and open files are highlighted again at once; the status bar says whether it loaded. Click the language in the status bar for **Open Languages Folder** and a list of files that did not load and why. The wiki page “Make your own language” has the format and a complete example.
- Word completion. In code, configuration and data files a short list suggests matching words after three letters: words from the document, your other open tabs and the language's keywords. Tab accepts, Up and Down move (then Return accepts too), Esc closes. **Edit › Complete Word** (Ctrl+Space, also Ctrl on macOS; Ctrl+Enter in the Notepad++ preset) asks for suggestions anywhere, also in Markdown and plain text, and inserts a single match at once. With several cursors every cursor completes in one undo step. Turn the automatic list off in **Settings › Editor › Suggest words while typing in code**.
- Text³ remembers the window's size and place: it opens where you left it, maximized if it was. A full-screen or minimized window comes back at its normal size. If its screen is gone, the window opens on a connected one at the same size. A second copy opens a little down and to the right. On Linux the window manager places the window; its size and maximized state are kept.

### Documentation
- Put platform download buttons and project badges at the top of the README,
  refresh the Text³ social preview, and point new contributors to starting
  issues and Discussions. Plan Friday pre-releases when main has user-visible
  changes and CI is green; next planned release: v0.2.5 on 2026-12-11.
- Website: "Fast and light" now shows the current comparison with other editors as a table, the same ranks as the README, with the reason for each row where Text³ is third or lower; on phones, one card per system.
- The comparison with other editors (README, docs/PERFORMANCE.md) is measured again on macOS and Linux with the current code. Rows where Text³ is not first or second now say why, also on the scoreboard image, and each result shows how busy the machine was while it was measured.
- The wiki has a Print page: printing on macOS, Windows and Linux, Export as PDF, printing a Markdown file's preview, which fonts are printed, GTK 3 on Linux and the known limits.
- The competitor feature map in docs/PRODUCT.md now covers the five most
  used comparable editors (VS Code, Notepad++, Windows Notepad, TextEdit
  and Sublime Text), chosen from survey and download figures, with what
  users like most in each and whether Text³ has it today.
- CONTRIBUTING.md has a start path for new contributors (tools for macOS, Windows and Linux, build, checks, a good first issue), the changelog fragment rule, sections on reviewing translations and testing on Windows and Linux, and how pull requests are reviewed and merged (D41). The pull request template asks for a changelog fragment instead of a CHANGELOG.md edit.
- Decision D41: Claude reviews and merges contributors' pull requests
  through the usual gates, first response within 24 hours; the owner can
  veto.
- Mac App Store screenshots are retaken in all 26 languages from the
  current build.
- Microsoft Store screenshots are taken from a real Windows build: a
  documented procedure and scripts for the Windows 11 VM.
- The Mac App Store screenshots no longer show spell-check underlines in the Finnish set, and every screenshot is an opaque image of an App Store size. The README screenshots are in sRGB.
- The owner summary in docs/STATUS.md is current again (0.2.4, store
  status, Windows signing, owner-tested items).
- The testing notes record a hand check of the Microsoft Store package on Windows 11 before its first submission.
- The README and the website now open with the Markdown split view: source on the left, the preview with a Mermaid sequence diagram on the right, in the dark theme.
- docs/FUNDING.md gives the store price the owner set: 4.99 € in the Mac
  App Store and the Microsoft Store (D40).
- The privacy policy now covers the Microsoft Store and Mac App Store versions: they make no network connections, and it lists where each version keeps settings, recovery and local history and what uninstalling removes.

### Fixed
- Settings no longer grows wider on the General and Editor pages in languages with long labels, such as Greek, French or Spanish: long check-box labels and the language note now wrap onto a second line, and a page that is then too long scrolls instead of making the window taller. A thin scroll handle shows when a settings page continues below, and Tab scrolls the next setting into view.
- After a split view is restored at start-up, every pane shows its file
  with syntax colours right away, not only the pane that has focus.
- A file too large to highlight (over 8 MB) with a known language no
  longer keeps the window redrawing 60 times a second while idle.
- Saving and quitting right away no longer loses that save from local history: quitting waits up to 10 seconds for the copy to finish, and at least 2 more after keeping unsaved tabs.
- Clearing local history no longer briefly freezes the window, and a save made just before clearing no longer reappears in the cleared history.
- Windows: `text3 --version`, `--help`, `--register`, `--default-apps` and usage errors now reach a file or pipe they are redirected to (`text3 --version > out.txt`) as UTF-8 instead of being lost (PowerShell decodes piped output with its own output encoding); console output keeps showing every character in any code page.
- Edits to the theme you are using now show when you come back to Text³ with Settings › Appearance open; you no longer have to choose the theme again or restart.
- Reloading the themes folder (for example each time the window regains focus with Settings open) no longer uses a little more memory every time when the theme files have not changed.
- The right-click menu on a misspelled word opens at its full width:
  Add to Dictionary, Ignore in This Document and the suggestions stay
  on one line in every language instead of breaking in the middle of a
  word. A very long suggestion ends in "…" and is inserted whole.
- The Microsoft Store version no longer copies an earlier version's crash recovery, session and local history into a folder it never reads.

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
