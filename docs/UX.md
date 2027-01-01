# UX specification
Default window: menu, optional compact toolbar, tabs, editor, status bar (line/column, selection, encoding, newline, syntax). Sidebar hidden by default. Command palette fuzzy search (Cmd/Ctrl+Shift+P) and Goto Anything (Cmd/Ctrl+T where Cmd/Ctrl+P prints: macOS since #535, Windows since #536; Ctrl+P on Linux until it can print: files, `:line`, `@symbol`, `#text`); File › Print… through the system print dialog and File › Export as PDF… through the system save dialog with the same options (macOS, Windows; docs/adr/0005-printing.md); discoverable menu equivalents. Windows familiar shortcuts Ctrl+N/O/S/F/H, macOS native Cmd equivalents; configurable conflicts. Keyboard-only operation, visible focus, accessible labels, high contrast, scaling 100–200%, screen reader and IME testing. No modal on startup, no sponsorship nag, no forced project. A second exception, asked for by the owner (#917): after an update (never on a first install) one non-blocking "Support Text³" note offers a GitHub star and, outside store builds, GitHub Sponsors; it is not shown in store builds (D69), appears once per new version, only when no other floating window is open, never takes focus from typing, and "Don't show this again" (or Settings › General › Show the support note after updates) turns it off for good. It does nothing until a link is clicked, and even then asks before leaving the app. About carries the same text and links. Store builds with a store to buy from (D69, #1262) instead offer "Support Text³…" in Help above About (and so in the palette) and as a link in About, never a shortcut, toolbar button or setting. It opens the same window with two equal amounts at the store's own prices, neither preselected, asked for only when the window opens; one status line, a polite live region, says loading, unreachable (with Try again), turned off, in progress, waiting for approval, failed or thanks, and cancelling says nothing. Focus goes to the first amount once the prices are there, unless the person has moved; the order is Try again, amounts, Star, Done, and Esc closes. Nothing of it shows without a store implementation. One exception, asked for by the owner (#164, #295): on first start Text³ asks once, in one non-blocking "Set Up Text³" window, whether to become the default app and (one unticked check box) whether to check for updates once a day; each answer is remembered and its question never appears again (Settings › General keeps both choices). A copy that cannot change default apps shows only the update question. An update found by the automatic check is a status-bar notice, never a dialog. First run opens scratch buffer; restore previous session by default with opt-out. The window comes back at its last size and place on every start, also with session restore off or a file opened from the system: maximized if it was, never full screen or minimized, shifted 24 points for each other running instance, and moved onto a connected screen when its place is gone; on Linux the window manager places it (size and maximized are kept). Quitting keeps unsaved and untitled tabs for the next start without prompts (hot exit, on by default, opt-out in Settings); closing a single tab still asks. Several running instances keep their own unsaved tabs; the last one to quit sets the tab order for the next start, and the others' tabs follow. Sponsor link in About, the one-time support note and website only (never in store builds). Error messages explain cause, preservation of edits and recovery path. Avoid mimicking Notepad++ branding or icons. Design tokens for spacing, typography, semantic colors; verify contrast. No claims of accessibility until tested.

## Design rules (quality gate G1, docs/QUALITY_GATES.md)
From the UI/UX audit of 2026-11-28 (#181). Every UI change is checked
against these before it is built.

1. **Tokens only.** Colours from `Palette`; spacing from 4/8/12/16/24;
   UI text in the system font at one body size (`strong` for titles,
   `muted` for secondary); monospace only for code, data and shortcuts. No
   colour, spacing or margin literals in feature code.
2. **Reuse components.** ToolBar, QuickPick, Modal with `dialog_buttons`,
   `setting_row`, status-bar segments. A new pattern needs a reason and
   an update to this file. Status bar (#549, `barwidgets::status_segment`):
   flat text segments, 8 px padding, no frames or dividers, `muted` text;
   a clickable one turns `text` on a hover fill, the press and open-menu
   fill is `border`, and in high contrast both are a 1 px `text` outline
   (`barwidgets::hover_shape`, also the + and × buttons). Left: macro
   recording, Ln/Col, selections, counts, the message, the update notice
   (accent text); right: indentation, encoding, line endings, language.
   Tab order is left to right; segments keep their ids as others come
   and go. In a narrow window the message elides, then hides; then the
   counts, the selections and the indentation hide; then the update
   notice elides and hides; then "● Recording macro" collapses to its
   "●" (named in full, full text in its tooltip); last the language and
   encoding elide.
   Ln/Col, encoding, line endings and language never hide, and a
   segment cut off by the window edge is not a Tab stop. An elided
   message or notice keeps its whole text as its accessible name (and
   in its tooltip), with no separate description: the transient message
   is complete only for screen readers and on hover. ToolBar (`barwidgets::toolbar`, #193): field
   (`field_width`), glyph toggles, status (elided), spacer, actions, ×
   (`close_button`, 24 px, named "Close …"); 30 px rows, a border line
   under the last. Transient bars (Find) close on Esc; panels (folder
   search, outline) return focus to the editor on Esc and stay open.
   Floating windows (`floating::window`, #192) are only for inspectors
   (a list with actions: Local History, Replace preview, the Recipe Editor
   of #1030, which asks before it closes with changes), Settings, About
   and Default apps, plus the one "chooser with preview" exception, the
   encoding chooser (its choice must be checked against the decoded
   preview; platform-order buttons, Return only when the preview decodes
   cleanly). Choose-one goes in a QuickPick (the palette); decisions go in
   a Modal. One window at a time; Esc and Cmd/Ctrl+W close it.
   Toolbar (#548, `toolbarview.rs`): the optional compact toolbar, one
   30 px `barwidgets::toolbar` row above the tabs (under the in-window
   menu bar, under the title bar on macOS), hidden by default (View ›
   Show › Toolbar, Settings › Toolbar, its context menu), in
   distraction-free mode and when empty. 28 × 24 px buttons 4 px apart
   with our own 16 px stroke icons (`icons.rs`: lines and Béziers, 1.5 px,
   2 px in high contrast, `muted` at rest, `text` on hover, checked on the
   selection fill, 40 % when disabled); every toolbar-placeable command has its own icon (#779). Separators are 1 × 16 px `border`
   lines. Too narrow: the end goes into a trailing More (⋯) menu, never a
   second row. Hover uses the shared hover shape (a `text` outline in high
   contrast). Tooltips give the label and the shortcut. Items are keymap
   command ids (`toolbar_items`, `|` separators, unknown ids kept);
   Settings › Toolbar is a list box with Move Up/Down, Remove, Add
   Command… (the palette's add mode), Add Separator and Reset to Default,
   drag to reorder, Alt+Up/Down and Delete. Toolbar appearance (#780):
   the context menu and Settings › Toolbar offer Show (Icons only,
   Icons and text, Text only) and Icon size (Small, Large). Defaults keep
   the 16 px icons and 28 × 24 px buttons; Large draws 24 px icons in the
   same row. Text buttons size to their labels and overflow into More.
   The selected action in Settings has Change Icon… (only our own drawings,
   named by command) and Reset Icon; separators have neither enabled.
   A pointer click leaves the
   keyboard focus where it was.
   Suggestion list (#465, `wordlist.rs`): word completion's only
   caret-anchored list. At most 8 rows (50 candidates) in the editor's
   monospace font, under the caret's row and lined up with the word (above
   when there is no room), in the menu frame with a `Palette.control` edge;
   rows show the word only, the selected one in `Palette::selection()`.
   The editor keeps focus: Up/Down (wrapping) and Page Up/Down move, Tab
   accepts, Return accepts only when opened with Complete Word or after
   Up/Down, Esc closes only the list. An AccessKit list box named
   "Suggestions" whose selected option the editor points at.
   Change marks (#466, `view.rs`, D55): the gutter's outer 3 px on the
   left (4 px in high contrast) mark every row of a line changed since
   the last commit: a solid bar for added lines, a striped one (3 px on,
   2 px off) for changed lines, both `Palette.accent`; lines deleted
   there are a right-pointing triangle (5 × 8 px, 7 px wide in high
   contrast) in `Palette.error` on the line boundary. Never `warning` or
   anything ochre. A folded row shows the strongest mark of the lines it
   hides; hovering a mark names it; the bookmark dot keeps 6 px from the
   edge. The marks show with line numbers off too. Keyboard and
   screen-reader users get the same from Edit › Go To › Next/Previous
   Change (a status-bar message such as "Change 3 of 7, lines 12 to 15,
   changed") and Tools › Compare › Compare with Committed Version.
   Silent outside a Git work tree; one check box in Settings › View.
   That page holds what is drawn in or around the text (#1157); Editor
   holds what typing does.
   A file another program changed (#1190) is checked when the window
   comes back and when a tab is activated, without a dialog: a tab with
   no unsaved changes is reloaded as one undo step and the message says
   so; otherwise one segment before the message says "Changed on disk"
   (menu: Revert to Saved, Compare with Saved Version, Keep My Version),
   "No longer on disk" (menu: Save, Save As…) or "Could not read from
   disk" (Save As…). It goes before auto-save's reason; one at a time.
   Without the status bar each new state is shown once as a message.
   Closing a tab whose file is gone, unreadable or different asks first.
   Revert to Saved is one undo step; with unsaved changes it asks first.
3. **Where things go.** Every command is in a menu and therefore in the
   palette. Settings hold persistent preferences only. Toggles show a
   checkmark, exclusive modes are radio items. At most about 15 items per
   menu level; group the rest into submenus (View: 15 since #548, with
   Show holding the window's parts and what is marked in the text, and
   Panes the focus commands; Go To: 11 since #1196). No
   feature toolbars; the one compact toolbar (rule 2) holds any menu
   command the user puts there.
4. **Dialogs only for real decisions** (data could be lost, or leaving
   the app). The title names the object; buttons are verbs, never
   Yes/No; platform button order; Esc cancels; Enter is the safe default
   and never the destructive one; the body says what is kept and how to
   recover.
5. **Wording.** Title Case (en-US) for menu items, buttons and window
   titles; sentence case for labels, check boxes, tooltips and messages.
   "…" only when more input follows. Curly quotes. No shortcuts, file
   paths or repository paths inside strings. One term per concept.
   Checked in CI for en-US (#196): `en_us_follows_the_wording_rules`
   (quotes, shortcuts, paths, percent sign) and `menu_labels_are_title_case`.
6. **Keyboard and screen reader.** Everything reachable with Tab or F6
   with a visible focus ring; every control has a localized accessible
   name (icon-only controls too); toggled, selected and expanded states
   are exposed; Esc closes the innermost transient UI and returns focus to
   the editor; every new view has an AccessKit test. Full screen on macOS:
   fn+F (AppKit's menu item) and Ctrl+Cmd+F; Esc leaves distraction-free
   mode but not ordinary full screen, because Esc is an editing key (#1067).
7. **No interruptions.** Nothing appears unasked at start-up or while
   typing (the exception above aside). Offers live in Settings, About or
   menus. Status messages are temporary and announced politely. One
   exception while typing (#465, D42): word suggestions in code,
   configuration and data files may appear after three letters (never in
   Markdown, plain text or untitled tabs, never during an IME composition,
   not again for a word after Esc); one check box in Settings › Editor
   turns them off, and Edit › Complete Word asks for them anywhere. One
   exception at start-up (#1245): a save that a crash or power loss cut
   short is told of, after the first frame and when no other dialog is
   open, one file at a time, newest first: Open Old Text (default; a new
   unsaved tab without a path), Later (Esc, the close shortcut, quitting),
   Delete Old Text (the only thing that removes the copy; it
   works once the dialog has been left alone for 0.7 s, so a double click
   or typing aimed elsewhere does not reach it). A restored tab's "changed
   on disk" notice waits for that look, at most 5 s; coming up by itself
   then, its Overwrite waits the same 0.7 s (not in the dialog the user's
   own Save raises). An ordinary save does not end the report: Delete Old
   Text does, and so does saving, after the dialog was shown, the restored
   tab that holds the newer unsaved text to that same file (not once that
   tab has taken the file's text again).
8. **States.** Every list or panel has a localized empty state saying what
   fills it; progress for anything over about 300 ms; errors give the
   cause, what was kept and the next step.
9. **Density and targets.** Click targets in the chrome are at least
   24×24 px at 100 %; tab bar and tool bars share one 30 px row height;
   side panels hidden by default; the editor keeps the most space. One
   exception, decided by the owner (#549): the status bar is one 24 px
   row, as in Sublime Text, so its targets are exactly the 24 px minimum.
10. **Platform and verification.** macOS: native menu bar, Settings… on
    Cmd+,. Windows and Linux: in-window menus. Follow the system's
    light, dark and high-contrast settings; on Linux as the settings
    portal reports them (#1239, see THEMES.md). Jumps (Find, Go to line,
    Ctrl/Cmd+End, a tab or list row brought into view) land at once
    (#520); only wheel and trackpad scrolling move smoothly, and
    progress spinners turn. Ctrl/Cmd with the wheel, and a pinch,
    change the zoom in the same whole steps as View › Zoom, only over
    the editor, the log viewer or the Markdown preview, with the line
    under the pointer kept in place; momentum never zooms (#1193). Before merging, check light, dark, high
    contrast, 200 % scale, the longest language (de or fi) and a CJK
    language. Claim nothing for an untested platform.

Keep: the command palette and Goto Anything as the model for every
chooser; message copy that states cause, what is kept and how to recover;
calm chrome (no toolbar or sidebar by default, one accent marker on the
active tab); the keyboard model (F6 regions: toolbar when shown, sidebar,
tabs, find, outline, panes, folder search, status bar; arrow keys in
lists and in the toolbar, shortcut editor with presets); safety in the interface (preview before Replace
All, confirmation before links, read-only large logs, local history).


## Multiple cursors (#1192)

Edit › Multiple Cursors: Add Cursor Above, Add Cursor Below, Add Cursors
to Line Ends; Select Next Occurrence, Skip to Next Occurrence, Select All
Occurrences (Cmd/Ctrl+Shift+L, unless the person or their preset already
bound that chord); Insert Text or Numbers…. Every one is also in the
palette and the shortcut settings; Add Cursors to Line Ends has no
default shortcut. Neither new command is greyed out.

- Select All Occurrences matches as Select Next does (the selection, else
  the word at the cursor; capital and small letters differ; inside words
  too) without overlaps. The primary selection stays and the view does not
  scroll.
- Add Cursors to Line Ends gives one cursor to every line the selections
  touch; a selection ending at column 0 leaves that line out.
- At most 10,000 cursors. Over that nothing changes, because a partial set
  would edit only some matches, and a status message says so.
- Folds hiding any part of a new selection open; column mode ends.
- The status bar's number of selections is announced politely; while the
  bar is hidden these two commands say it as a message.

## Matching bracket (#1196)

Go to Matching Bracket (Ctrl/Cmd+J) lands just before the other bracket of
the pair the outline shows, so a second press returns. With no bracket next
to the cursor it goes to the closing one of the pair around it. Select
Inside Brackets (Ctrl/Cmd+Shift+J) selects the text between. Strings and
comments are not told apart, as in the outline. Without a pair the status
bar says so and nothing moves. A shortcut already given to another command
stays with it.

## Addresses in the text (#1194)

Open Link… is in Tools after Choose Language… (Go To is full), in the
command palette and, with an address at the clicked place, first in the
right-click menu (after a spelling block). No default shortcut. Ctrl+click
(Cmd+click on macOS) with no other key, a single click without a drag,
places the cursor and asks; the pointer is a hand only while the key is
held over an address, with no underline or tooltip. Only `http://`,
`https://` and `mailto:`. An address ends at whitespace, anything that
does not show, `<`, `>`, `|`, quotes and a `]` or `)` it did not open,
loses trailing `.,;:!?` and unmatched `}`, and one over 2,048 characters is
not offered. The text and the Markdown preview share one check: only an
address that parses as a URL is opened, one that does not (and a `mailto:`
asking for an attachment) gets "This kind of link is not opened, for
safety." The question shows and opens the parsed address, has Cancel as
default, asks about the mail program for mail and, with a name before `@`,
a punycode host or great length, says above the address where it goes. The
command with no address says "No web or mail address at the cursor."; a
click elsewhere says nothing. With several cursors the primary one counts,
and column mode ends.

## Text commands of extensions (#1211)

Only in builds with `extension-code` (not released).

- Found in the command palette and in Tools › Extensions › Run Extension
  Command…, never in a toolbar or with a key of their own. A row is
  `Extension “Package”: Command`; built-in commands are listed first. Long
  names are cut, and two packages of one name add their ids.
- The selections are the input, or the whole document. All or nothing,
  one undo step, never recorded in a macro.
- A preview (Apply, Cancel) for the whole document, more than 1 MiB of
  input or an emptied text.
- One run at a time, recipes included. After 300 ms the progress window of
  recipes, announced; editing goes on. Esc or Cancel stops it, also with
  the keyboard in the editor. A change of the text or tab stops it.
- A result that ends behind a question (save, revert, encoding) changes
  nothing. The rows of an open palette or picker do not move.
- Errors are one line in the status bar. A module's own message is said as
  the module's.
- Rows are disabled for read-only documents and the log viewer. A file
  that is not UTF-8 gets the reason when the command is chosen.

## Keyboard in views without a caret (#216)

"Ctrl" is Cmd on macOS. On Mac laptops, Fn+Up/Down send Page Up/Down and
Fn+Left/Right send Home/End. Shift adds nothing here: these views have no
range selection. The editor's own keys are listed in the README.

Log viewer (the line area is a Tab/F6 stop named "Log lines"):

| Keys | Line area focused | Filter field focused |
|---|---|---|
| Page Up / Page Down | a screen less one line | the same |
| Up / Down | one line | (the field's) |
| Ctrl+Home / Ctrl+End (macOS also Cmd+Up/Down) | first / last line | (the field's caret) |

Paging up or going to the start turns Follow off; going to the end does
not turn it on.

CSV grid (selected cell; screen readers hear its row and column):

| Keys | Moves to |
|---|---|
| Page Up / Page Down | a screen of rows less one, same column |
| Home / End | first / last cell of the row |
| Ctrl+Up / Ctrl+Down | first / last row, same column |
| Ctrl+Home / Ctrl+End | first / last cell of the table |

Data tree (JSON, XML, YAML):

| Keys | Moves to |
|---|---|
| Page Up / Page Down | a screen of rows less one |
| Home / End (also with Ctrl) | first / last shown node |

Markdown preview (the preview or a link in it focused): Page Up/Down
scroll a screen less one line; Ctrl+Home/End (macOS also Cmd+Up/Down) go
to the top or bottom. The editor's caret does not move, and the preview
stays where it was until the caret moves.

Markdown preview with a screen reader (#443): only the blocks in view
are laid out; the rest of the document is plain text in reading order.
There, every heading is its own heading node (so moving by heading
reaches the whole document), and the blocks between two headings are
read as paragraphs of up to 32 blocks or about 4 KB of text each, split
between blocks (one longer block stays whole). Moving by paragraph is
coarser out of view than in view: a node per block made a 2 MiB
document cost over 11 ms a frame. Scrolled into view, every block is
its own node again, with links and task boxes.
